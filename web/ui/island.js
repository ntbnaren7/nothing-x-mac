const PREVIEW_DELAY_MS = 155;
const DISMISS_DELAY_MS = 175;
const RESET_DELAY_MS = 440;

export function islandBattery({ connected, battery }) {
  if (!connected) return null;
  const parts = [battery.left, battery.right, battery.stereo].filter(Boolean);
  if (parts.length) {
    const level = Math.min(...parts.map((part) => part.level));
    const label = parts.length > 1 ? 'Lowest earbud battery'
      : battery.stereo ? 'Headphone battery' : battery.left ? 'Left earbud battery' : 'Right earbud battery';
    return { level, label };
  }
  return battery.case ? { level: battery.case.level, label: 'Case battery' } : null;
}

export function createIsland({ api, views, initial }) {
  const shell = document.getElementById('island-shell');
  const panel = document.getElementById('panel');
  const trigger = document.getElementById('island-trigger');
  const battery = document.getElementById('island-battery');
  let presentation = null;
  let snapshot;
  let hoverTimer;
  let resetTimer;

  function request(mode) {
    clearTimeout(hoverTimer);
    api.setIslandMode(mode);
  }

  function render(state) {
    snapshot = state;
    const charge = islandBattery(state);
    trigger.dataset.connected = String(state.connected);
    trigger.dataset.noise = state.connected ? state.noiseMode ?? '' : '';
    trigger.classList.toggle('low-battery', Boolean(charge && charge.level <= 20));
    battery.textContent = charge ? `${charge.level}%` : '—';

    const action = presentation?.mode === 'expanded' ? 'Collapse Nothing X' : 'Open Nothing X';
    const device = state.connected ? state.name : '';
    const detail = charge ? `${charge.label} ${charge.level}%` : '';
    trigger.setAttribute('aria-label', [action, device, detail].filter(Boolean).join(', '));
  }

  function update(next) {
    const previous = presentation;
    presentation = next;
    clearTimeout(hoverTimer);
    clearTimeout(resetTimer);
    shell.classList.toggle('physical-notch', Boolean(next));
    trigger.hidden = !next;
    panel.inert = next?.mode === 'compact';
    if (next) {
      shell.dataset.mode = next.mode;
      shell.style.setProperty('--island-header', `${next.headerHeight}px`);
      shell.style.setProperty('--island-compact', `${next.compactWidth}px`);
      shell.style.setProperty('--island-panel', `${next.panelWidth}px`);
      shell.style.setProperty('--island-panel-max-height', `${next.panelMaxHeight ?? 720}px`);
      trigger.setAttribute('aria-expanded', String(next.mode !== 'compact'));
      if (next.mode === 'compact' && previous?.mode !== 'compact') {
        resetTimer = setTimeout(views.reset, RESET_DELAY_MS);
      }
      if (next.mode !== 'compact' && previous?.mode === 'compact') views.reset();
      if (next.mode === 'preview' && !shell.matches(':hover')) {
        hoverTimer = setTimeout(() => request('compact'), DISMISS_DELAY_MS);
      }
      if (next.mode === 'expanded' && previous?.mode !== 'expanded') {
        // A click on an existing control pins the preview without stealing
        // focus from that control.
        if (!panel.contains(document.activeElement)) trigger.focus({ preventScroll: true });
      }
    } else {
      delete shell.dataset.mode;
    }
    if (snapshot) render(snapshot);
  }

  shell.addEventListener('pointerenter', (event) => {
    clearTimeout(hoverTimer);
    if (event.pointerType === 'mouse' && presentation?.mode === 'compact') {
      hoverTimer = setTimeout(() => request('preview'), PREVIEW_DELAY_MS);
    }
  });
  shell.addEventListener('pointerleave', () => {
    clearTimeout(hoverTimer);
    if (presentation?.mode === 'preview') {
      hoverTimer = setTimeout(() => request('compact'), DISMISS_DELAY_MS);
    }
  });
  trigger.addEventListener('click', () => {
    if (presentation) request(presentation.mode === 'expanded' ? 'compact' : 'expanded');
  });
  panel.addEventListener('pointerdown', (event) => {
    if (event.button === 0 && presentation?.mode === 'preview') request('expanded');
  }, { capture: true });

  update(initial);
  api.onIsland(update);
  return { render };
}
