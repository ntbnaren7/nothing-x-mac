//! An underdamped spring. Retargeting keeps the current position and velocity.

const FREQUENCY: f64 = 20.0;
const DAMPING: f64 = 0.83;
const POSITION_TOLERANCE: f64 = 0.15;
const VELOCITY_TOLERANCE: f64 = 5.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Size {
    pub width: f64,
    pub height: f64,
}

struct Axis {
    position: f64,
    velocity: f64,
    target: f64,
}

impl Axis {
    fn at(position: f64) -> Self {
        Self { position, velocity: 0.0, target: position }
    }

    fn step(&mut self, seconds: f64) -> bool {
        // Solve the spring at the elapsed time so dropped frames cannot
        // change its trajectory or make it unstable.
        let decay = FREQUENCY * DAMPING;
        let oscillation = FREQUENCY * (1.0 - DAMPING * DAMPING).sqrt();
        let displacement = self.position - self.target;
        let amplitude = (self.velocity + decay * displacement) / oscillation;
        let (sin, cos) = (oscillation * seconds).sin_cos();
        let envelope = (-decay * seconds).exp();
        let wave = displacement * cos + amplitude * sin;
        self.position = self.target + envelope * wave;
        self.velocity = envelope * (oscillation * (amplitude * cos - displacement * sin) - decay * wave);
        if (self.position - self.target).abs() <= POSITION_TOLERANCE
            && self.velocity.abs() <= VELOCITY_TOLERANCE
        {
            self.position = self.target;
            self.velocity = 0.0;
            true
        } else {
            false
        }
    }
}

pub struct Spring {
    width: Axis,
    height: Axis,
}

impl Spring {
    pub fn at(size: Size) -> Self {
        Self { width: Axis::at(size.width), height: Axis::at(size.height) }
    }

    pub fn retarget(&mut self, size: Size) -> bool {
        let changed = self.width.target != size.width || self.height.target != size.height;
        self.width.target = size.width;
        self.height.target = size.height;
        changed
    }

    pub fn step(&mut self, seconds: f64) -> (Size, bool) {
        let width_finished = self.width.step(seconds);
        let height_finished = self.height.step(seconds);
        (Size { width: self.width.position, height: self.height.position }, width_finished && height_finished)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_interrupted_expansion_keeps_its_position_and_velocity() {
        let compact = Size { width: 263.0, height: 41.0 };
        let mut spring = Spring::at(compact);
        assert!(spring.retarget(Size { width: 416.0, height: 580.0 }));
        let (in_flight, _) = spring.step(0.07);
        let velocity = spring.height.velocity;
        assert!(velocity > 0.0);

        assert!(spring.retarget(compact));
        assert_eq!(spring.height.velocity, velocity);
        assert_eq!(spring.step(0.0).0, in_flight);
        assert!(spring.step(0.001).0.height > in_flight.height);
        assert_eq!(spring.step(1.0), (compact, true));
    }

    #[test]
    fn a_dropped_frame_keeps_the_same_trajectory() {
        let from = Size { width: 263.0, height: 41.0 };
        let to = Size { width: 416.0, height: 360.0 };
        let mut single = Spring::at(from);
        let mut multiple = Spring::at(from);
        single.retarget(to);
        multiple.retarget(to);
        let (one, _) = single.step(0.1);
        multiple.step(0.02);
        let (two, _) = multiple.step(0.08);
        assert!((one.width - two.width).abs() < 1e-8);
        assert!((one.height - two.height).abs() < 1e-8);
    }
}
