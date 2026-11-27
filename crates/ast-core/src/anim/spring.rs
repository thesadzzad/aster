//! A critically damped spring.
//!
//! This is what the Dynamic Island uses. Apple's island does not bounce, so
//! the damping ratio is exactly 1.0 — the spring reaches its target as fast
//! as possible without overshooting.
//!
//! # Why the maths is done analytically
//!
//! The obvious way to animate a spring is to step it: work out the
//! acceleration, add it to the velocity, add the velocity to the position,
//! repeat. That is wrong here, because the result depends on how often you
//! step it. A 144Hz screen would animate differently from a 60Hz one.
//!
//! Instead this solves the spring equation for the exact time elapsed. The
//! same animation at 30, 60, or 144 frames per second lands in the same
//! place at the same moment.

use crate::anim::curve::Curve;

/// The smallest distance that still counts as moving.
const POSITION_EPSILON: f32 = 0.001;

/// The smallest speed that still counts as moving.
const VELOCITY_EPSILON: f32 = 0.01;

/// A spring that moves a value towards a target.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Spring {
    /// Where the value is now.
    pub value: f32,
    /// Where the value is going.
    pub target: f32,
    /// How fast the value is moving, in units per second.
    pub velocity: f32,
    /// The angular frequency. Higher is faster.
    pub omega: f32,
}

impl Spring {
    /// The Dynamic Island's morph.
    ///
    /// `omega` of 18 with critical damping: it settles in about a quarter of
    /// a second, with no overshoot.
    pub const fn island() -> Self {
        Self {
            value: 0.0,
            target: 0.0,
            velocity: 0.0,
            omega: 18.0,
        }
    }

    /// A spring with a given starting value and speed.
    pub const fn new(value: f32, omega: f32) -> Self {
        Self {
            value,
            target: value,
            velocity: 0.0,
            omega,
        }
    }

    /// Move the target.
    ///
    /// The velocity is kept, so an animation that is interrupted continues
    /// from where it was instead of jumping back to the start.
    pub fn retarget(&mut self, target: f32) {
        self.target = target;
    }

    /// Advance by `dt` seconds.
    ///
    /// Returns true while the spring is still moving.
    pub fn tick(&mut self, dt: f32) -> bool {
        if !dt.is_finite() || dt <= 0.0 {
            return !self.is_settled();
        }
        if self.is_settled() {
            self.value = self.target;
            self.velocity = 0.0;
            return false;
        }

        let omega = if self.omega > 0.0 { self.omega } else { 1.0 };

        // The exact solution of a critically damped spring:
        //
        //   x(t) = target + (A + B*t) * e^(-omega*t)
        //   A    = x0 - target
        //   B    = v0 + omega * A
        //
        // where x0 and v0 are the position and velocity at the start of
        // this step.
        //
        // Because this is solved for the exact time elapsed rather than
        // stepped, the animation runs at the same speed whatever the frame
        // rate. There is no clamp on dt: the solution is stable for any
        // step, and a long stall simply lands on the target.
        let displacement = self.value - self.target;
        let b = self.velocity + omega * displacement;
        let decay = (-omega * dt).exp();

        self.value = self.target + (displacement + b * dt) * decay;
        self.velocity = (b - omega * (displacement + b * dt)) * decay;

        if self.is_settled() {
            self.value = self.target;
            self.velocity = 0.0;
            return false;
        }
        true
    }

    /// Whether the spring has arrived.
    pub fn is_settled(&self) -> bool {
        (self.value - self.target).abs() < POSITION_EPSILON
            && self.velocity.abs() < VELOCITY_EPSILON
    }
}

/// A value that moves from one point to another over a fixed time.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tween {
    pub from: f32,
    pub to: f32,
    /// How long it has been running, in seconds.
    pub elapsed: f32,
    /// How long it takes in total, in seconds.
    pub duration: f32,
    pub curve: Curve,
}

impl Tween {
    /// A state change: a toggle, a checkbox.
    pub const DURATION_STATE: f32 = 0.150;
    /// A panel or the Dynamic Island.
    pub const DURATION_PANEL: f32 = 0.250;
    /// A window opening or closing.
    pub const DURATION_WINDOW: f32 = 0.400;
    /// When the user asked for less motion.
    pub const DURATION_REDUCED: f32 = 0.050;

    pub fn new(from: f32, to: f32, duration: f32, curve: Curve) -> Self {
        Self {
            from,
            to,
            elapsed: 0.0,
            duration,
            curve,
        }
    }

    /// Advance by `dt` seconds. Returns true while still running.
    pub fn tick(&mut self, dt: f32) -> bool {
        if !dt.is_finite() || dt <= 0.0 {
            return !self.is_finished();
        }
        self.elapsed += dt;
        if self.elapsed >= self.duration {
            self.elapsed = self.duration;
            return false;
        }
        true
    }

    /// Where the value is now.
    pub fn value(&self) -> f32 {
        if self.duration <= 0.0 {
            return self.to;
        }
        let progress = (self.elapsed / self.duration).clamp(0.0, 1.0);
        self.from + (self.to - self.from) * self.curve.apply(progress)
    }

    pub fn is_finished(&self) -> bool {
        self.elapsed >= self.duration
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spring_settles() {
        let mut spring = Spring::new(0.0, 18.0);
        spring.retarget(100.0);
        let mut time = 0.0;
        while spring.tick(1.0 / 60.0) && time < 5.0 {
            time += 1.0 / 60.0;
        }
        assert!(spring.is_settled(), "did not settle after {time}s");
        assert!((spring.value - 100.0).abs() < 0.01);
    }

    #[test]
    fn spring_never_overshoots() {
        let mut spring = Spring::new(0.0, 18.0);
        spring.retarget(100.0);
        let mut highest = 0.0f32;
        for _ in 0..600 {
            spring.tick(1.0 / 60.0);
            highest = highest.max(spring.value);
        }
        assert!(
            highest <= 100.0 + 0.01,
            "overshot to {highest} past the target of 100"
        );
    }

    #[test]
    fn spring_retarget_keeps_velocity() {
        let mut spring = Spring::new(0.0, 18.0);
        spring.retarget(100.0);
        for _ in 0..10 {
            spring.tick(1.0 / 60.0);
        }
        let velocity = spring.velocity;
        assert!(velocity > 0.0, "the spring should be moving");
        spring.retarget(0.0);
        assert_eq!(spring.velocity, velocity, "velocity was reset");
    }

    #[test]
    fn spring_is_frame_rate_independent() {
        // The same elapsed time must give the same place, whether it arrives
        // in one step or many. This is the property that makes the island
        // feel the same on a 60Hz screen and a 144Hz one.
        for &step in &[1.0 / 144.0, 1.0 / 60.0, 1.0 / 30.0] {
            let mut big = Spring::new(0.0, 18.0);
            big.retarget(100.0);
            big.tick(0.5);

            let mut small = Spring::new(0.0, 18.0);
            small.retarget(100.0);
            let mut elapsed = 0.0;
            while elapsed + step <= 0.5 + f32::EPSILON {
                small.tick(step);
                elapsed += step;
            }
            // The last step may fall short, so close the gap.
            let remainder = 0.5 - elapsed;
            if remainder > 0.0 {
                small.tick(remainder);
            }

            assert!(
                (big.value - small.value).abs() < 0.5,
                "at {step}s per step: one big step gave {} and many small steps gave {}",
                big.value,
                small.value
            );
        }
    }

    #[test]
    fn spring_ignores_a_long_stall() {
        let mut spring = Spring::new(0.0, 18.0);
        spring.retarget(100.0);
        spring.tick(10.0);
        assert!(spring.value.is_finite());
        assert!(spring.value <= 100.01);
    }

    #[test]
    fn spring_zero_omega_still_works() {
        let mut spring = Spring::new(0.0, 0.0);
        spring.retarget(100.0);
        spring.tick(1.0 / 60.0);
        assert!(spring.value.is_finite());
    }

    #[test]
    fn tween_reaches_its_target() {
        let mut tween = Tween::new(0.0, 10.0, Tween::DURATION_WINDOW, Curve::Standard);
        let mut time = 0.0;
        while tween.tick(1.0 / 60.0) && time < 2.0 {
            time += 1.0 / 60.0;
        }
        assert!((tween.value() - 10.0).abs() < 0.001);
    }

    #[test]
    fn tween_of_zero_duration_jumps() {
        let mut tween = Tween::new(0.0, 10.0, 0.0, Curve::Linear);
        assert!(!tween.tick(0.016));
        assert_eq!(tween.value(), 10.0);
    }
}
