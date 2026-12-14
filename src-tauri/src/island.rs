//! Persistent, top-anchored audio controls for displays with a physical notch.

use std::ptr::NonNull;
use std::sync::Mutex;
use std::time::Instant;

mod motion;

use block2::RcBlock;
use objc2_app_kit::NSApplicationDidChangeScreenParametersNotification;
use objc2_foundation::{
    NSNotification, NSNotificationCenter, NSOperationQueue, NSRunLoop, NSRunLoopCommonModes,
    NSTimer,
};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager, WebviewWindow};

use crate::{platform::{self, Notch}, popover};
use motion::{Size, Spring};

const EVENT: &str = "island:state";
const WING_WIDTH: f64 = 42.0;
const RIM_HEIGHT: f64 = 9.0;
const SCREEN_BOTTOM_MARGIN: f64 = 24.0;

#[derive(Clone, Copy, Default, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    #[default]
    Compact,
    Preview,
    Expanded,
}

#[derive(Clone, Copy, Default)]
struct Layout {
    notch: Option<Notch>,
    mode: Mode,
}

#[derive(Default)]
pub struct State {
    layout: Mutex<Layout>,
    motion: Mutex<Motion>,
}

#[derive(Default)]
struct Motion {
    spring: Option<Spring>,
    last_frame: Option<Instant>,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Presentation {
    mode: Mode,
    header_height: f64,
    compact_width: f64,
    panel_width: f64,
    panel_max_height: f64,
}

impl Layout {
    fn presentation(self) -> Option<Presentation> {
        self.notch.map(|notch| Presentation {
            mode: self.mode,
            header_height: notch.height + RIM_HEIGHT,
            compact_width: notch.width + 2.0 * WING_WIDTH,
            panel_width: popover::WIDTH,
            panel_max_height: (notch.screen_height - notch.height - RIM_HEIGHT - SCREEN_BOTTOM_MARGIN)
                .min(720.0),
        })
    }

    fn size(self, view: &Presentation, body: popover::BodyHeight) -> Size {
        let (width, height) = match self.mode {
            Mode::Compact => (view.compact_width, 0.0),
            Mode::Preview => (view.panel_width, body.preview),
            Mode::Expanded => (view.panel_width, body.full),
        };
        Size { width, height: view.header_height + height.min(view.panel_max_height) }
    }
}

fn resize(app: &AppHandle, window: &WebviewWindow, layout: Layout, animate: bool) {
    let (Some(notch), Some(view)) = (layout.notch, layout.presentation()) else { return };
    let size = layout.size(&view, popover::body_height(app));
    let state = app.state::<State>();
    let mut motion = state.motion.lock().unwrap();
    if !animate || platform::reduce_motion() || motion.spring.is_none() {
        motion.spring = Some(Spring::at(size));
        drop(motion);
        notch.resize(window, size.width, size.height);
        return;
    }
    let changed = motion.spring.as_mut().is_some_and(|spring| spring.retarget(size));
    if !changed || motion.last_frame.is_some() {
        return;
    }
    motion.last_frame = Some(Instant::now());
    drop(motion);

    let handle = app.clone();
    let frame = RcBlock::new(move |timer: NonNull<NSTimer>| {
        if !render_frame(&handle) {
            // The timer is owned by the main run loop while this block runs.
            unsafe { timer.as_ref() }.invalidate();
        }
    });
    // This timer runs only while the island is moving, at the notch display's refresh rate.
    unsafe {
        let timer = NSTimer::timerWithTimeInterval_repeats_block(notch.frame_interval, true, &frame);
        NSRunLoop::mainRunLoop().addTimer_forMode(&timer, NSRunLoopCommonModes);
    }
}

fn render_frame(app: &AppHandle) -> bool {
    let state = app.state::<State>();
    let layout = *state.layout.lock().unwrap();
    let mut motion = state.motion.lock().unwrap();
    let now = Instant::now();
    let (Some(notch), Some(view), Some(window), Some(previous)) = (
        layout.notch, layout.presentation(), app.get_webview_window(popover::LABEL), motion.last_frame,
    ) else {
        motion.last_frame = None;
        return false;
    };
    let Some(spring) = motion.spring.as_mut() else {
        motion.last_frame = None;
        return false;
    };
    let (size, finished) = spring.step(now.duration_since(previous).as_secs_f64());
    motion.last_frame = (!finished).then_some(now);
    drop(motion);

    // Never let the receding edge expose the physical housing or clip the battery wings.
    notch.resize(&window, size.width.max(view.compact_width), size.height.max(view.header_height));
    !finished
}

pub fn start(app: &AppHandle) {
    refresh_displays(app);
    let handle = app.clone();
    let changed = RcBlock::new(move |_: NonNull<NSNotification>| refresh_displays(&handle));
    // The notification center retains this observer for the app's lifetime.
    unsafe {
        NSNotificationCenter::defaultCenter().addObserverForName_object_queue_usingBlock(
            Some(NSApplicationDidChangeScreenParametersNotification),
            None,
            Some(&NSOperationQueue::mainQueue()),
            &changed,
        );
    }
}

fn refresh_displays(app: &AppHandle) {
    let Some(window) = app.get_webview_window(popover::LABEL) else { return };
    let state = app.state::<State>();
    let notch = Notch::find();
    let layout = {
        let mut layout = state.layout.lock().unwrap();
        if layout.notch == notch { return; }
        layout.notch = notch;
        layout.mode = Mode::Compact;
        *layout
    };
    let _ = app.emit_to(popover::LABEL, EVENT, layout.presentation());
    if notch.is_some() {
        let _ = window.set_focusable(false);
        platform::join_all_spaces(&window);
        platform::prepare_island_window(&window);
        resize(app, &window, layout, false);
        platform::order_island_front(&window);
        platform::release_island_focus(&window);
    } else {
        let _ = window.hide();
        let _ = window.set_focusable(true);
        platform::restore_floating_window(&window);
        let body = popover::body_height(app);
        popover::set_height(app, &window, body.full, Some(body.preview));
    }
}

pub fn presentation(app: &AppHandle) -> Option<Presentation> {
    app.state::<State>().layout.lock().unwrap().presentation()
}

pub fn mode(app: &AppHandle) -> Option<Mode> {
    let state = app.state::<State>();
    let layout = state.layout.lock().unwrap();
    layout.notch.map(|_| layout.mode)
}

pub fn set_mode(app: &AppHandle, next: Mode) -> bool {
    let Some(window) = app.get_webview_window(popover::LABEL) else { return false };
    let state = app.state::<State>();
    let (layout, previous) = {
        let mut layout = state.layout.lock().unwrap();
        if layout.notch.is_none() { return false; }
        let previous = layout.mode;
        if previous == next || (next == Mode::Preview && previous != Mode::Compact) { return true; }
        layout.mode = next;
        (*layout, previous)
    };
    let _ = app.emit_to(popover::LABEL, EVENT, layout.presentation());
    let _ = window.set_focusable(next == Mode::Expanded);
    resize(app, &window, layout, true);
    if next == Mode::Expanded {
        let _ = window.set_focus();
    } else if next == Mode::Compact {
        platform::release_island_focus(&window);
    }
    if previous == Mode::Compact {
        popover::emit_shown(app);
    }
    true
}

pub fn update_body_height(app: &AppHandle, window: &WebviewWindow) -> bool {
    let layout = *app.state::<State>().layout.lock().unwrap();
    if layout.notch.is_none() { return false; }
    if layout.mode != Mode::Compact {
        resize(app, window, layout, true);
    }
    true
}
