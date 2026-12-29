//! Springs for glass that moves. Pure state on a clock the host passes in, so it
//! works on every platform with `--no-default-features` and in tests.

use std::time::{Duration, Instant};

/// How a value moves to its target.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spring {
    /// Seconds one swing would take with no damping: lower is quicker.
    pub response: f32,
    /// `1.0` arrives without passing the target; lower values bounce.
    pub damping: f32,
}

impl Spring {
    pub const fn new(response: f32, damping: f32) -> Self {
        Self { response, damping }
    }

    /// How far from the target, and how fast, after `time` seconds for a value that
    /// was `offset` away and moving at `velocity` a second.
    pub fn step(self, offset: f32, velocity: f32, time: f32) -> (f32, f32) {
        let natural = std::f32::consts::TAU / self.response.max(0.01);
        let damping = self.damping.clamp(0.05, 1.0);
        let decay = damping * natural;
        let left = (-decay * time).exp();
        let push = velocity + decay * offset;
        if damping > 0.999 {
            return (
                (offset + push * time) * left,
                (velocity - decay * push * time) * left,
            );
        }
        let swing = natural * (1.0 - damping * damping).sqrt();
        let (sin, cos) = (swing * time).sin_cos();
        let side = push / swing;
        (
            (offset * cos + side * sin) * left,
            (velocity * cos - (decay * side + swing * offset) * sin) * left,
        )
    }
}

/// A value on a [`Spring`]. A new target keeps the speed it already has, so a change
/// of mind halfway does not jerk.
#[derive(Clone, Copy, Debug)]
pub struct Sprung {
    spring: Spring,
    target: f32,
    offset: f32,
    velocity: f32,
    since: Instant,
}

/// How many responses a spring that does not bounce takes to be within a hundredth.
const RESTS_AFTER: f32 = 1.2;

impl Sprung {
    /// At rest at `value`.
    pub fn new(value: f32, spring: Spring, now: Instant) -> Self {
        Self {
            spring,
            target: value,
            offset: 0.0,
            velocity: 0.0,
            since: now,
        }
    }

    /// Heads for `target` from wherever it is at `now`.
    pub fn to(&mut self, target: f32, now: Instant) {
        let (value, velocity) = self.at(now);
        self.offset = value - target;
        self.velocity = velocity;
        self.target = target;
        self.since = now;
    }

    /// The value and its speed a second at `now`.
    pub fn at(&self, now: Instant) -> (f32, f32) {
        if self.rests(now) {
            return (self.target, 0.0);
        }
        let time = now.saturating_duration_since(self.since).as_secs_f32();
        let (offset, velocity) = self.spring.step(self.offset, self.velocity, time);
        (self.target + offset, velocity)
    }

    /// Whether it has arrived, and the host can stop asking for frames.
    pub fn rests(&self, now: Instant) -> bool {
        let still = self.offset == 0.0 && self.velocity == 0.0;
        still || now.saturating_duration_since(self.since) >= self.lasts()
    }

    fn lasts(&self) -> Duration {
        let slow = (1.0 / self.spring.damping.clamp(0.05, 1.0)).max(1.0);
        Duration::from_secs_f32(self.spring.response.max(0.01) * RESTS_AFTER * slow.min(4.0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SPRINGS: [Spring; 3] = [
        Spring::new(0.3, 0.6),
        Spring::new(0.4, 0.85),
        Spring::new(0.25, 1.0),
    ];

    #[test]
    fn a_step_matches_the_equation_of_motion() {
        for spring in SPRINGS {
            let natural = std::f64::consts::TAU / f64::from(spring.response);
            let (mut offset, mut velocity) = (-1.0_f64, 3.0_f64);
            let dt = 1e-5;
            for _ in 0..20_000 {
                let pull = -natural * natural * offset
                    - 2.0 * f64::from(spring.damping) * natural * velocity;
                velocity += pull * dt;
                offset += velocity * dt;
            }
            let (x, v) = spring.step(-1.0, 3.0, 0.2);
            assert!((f64::from(x) - offset).abs() < 2e-3, "{x} {offset}");
            assert!((f64::from(v) - velocity).abs() < 3e-2, "{v} {velocity}");
        }
    }

    #[test]
    fn it_arrives_and_rests_without_a_visible_jump() {
        let start = Instant::now();
        for spring in SPRINGS {
            let mut value = Sprung::new(0.0, spring, start);
            assert!(value.rests(start));
            value.to(1.0, start);
            assert!(!value.rests(start));
            let end = start + value.lasts();
            let (before, _) = value.at(end - Duration::from_micros(10));
            assert!((before - 1.0).abs() < 0.01, "{spring:?} {before}");
            assert!(value.rests(end));
            assert_eq!(value.at(end), (1.0, 0.0));
        }
    }

    #[test]
    fn a_new_target_keeps_the_place_and_the_speed() {
        let start = Instant::now();
        let mut value = Sprung::new(0.0, SPRINGS[0], start);
        value.to(1.0, start);
        let turn = start + Duration::from_millis(60);
        let before = value.at(turn);
        value.to(0.0, turn);
        let after = value.at(turn);
        assert!((before.0 - after.0).abs() < 1e-5);
        assert!((before.1 - after.1).abs() < 1e-4);
        assert!(before.1 > 0.0);
    }

    #[test]
    fn only_a_damping_below_one_passes_the_target() {
        let start = Instant::now();
        let peak = |spring| {
            let mut value = Sprung::new(0.0, spring, start);
            value.to(1.0, start);
            (0..600)
                .map(|ms| value.at(start + Duration::from_millis(ms)).0)
                .fold(0.0, f32::max)
        };
        assert!(peak(SPRINGS[0]) > 1.05);
        assert!(peak(SPRINGS[2]) <= 1.0);
    }
}
