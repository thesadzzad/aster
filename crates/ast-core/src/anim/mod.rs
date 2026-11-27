//! Animation.
//!
//! Everything that moves is one of these. They are pure functions of time,
//! so the frame loop can advance them without knowing what they are.

pub mod curve;
pub mod spring;

pub use curve::Curve;
pub use spring::{Spring, Tween};

/// Something that is currently moving.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Animation {
    /// The Dynamic Island's size.
    IslandSize(Spring),
    /// A window's open or close progress, from 0 to 1.
    Window(Spring),
    /// A plain value moving between two points.
    Value(Tween),
}

impl Animation {
    /// Advance by `dt` seconds. Returns true while still moving.
    pub fn tick(&mut self, dt: f32) -> bool {
        match self {
            Animation::IslandSize(spring) | Animation::Window(spring) => spring.tick(dt),
            Animation::Value(tween) => tween.tick(dt),
        }
    }

    /// Whether the animation has finished.
    pub fn is_settled(&self) -> bool {
        match self {
            Animation::IslandSize(spring) | Animation::Window(spring) => spring.is_settled(),
            Animation::Value(tween) => tween.is_finished(),
        }
    }

    /// The current value.
    pub fn value(&self) -> f32 {
        match self {
            Animation::IslandSize(spring) | Animation::Window(spring) => spring.value,
            Animation::Value(tween) => tween.value(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn island_settles() {
        let mut animation = Animation::IslandSize(Spring::island());
        if let Animation::IslandSize(spring) = &mut animation {
            spring.retarget(1.0);
        }
        for _ in 0..600 {
            animation.tick(1.0 / 60.0);
        }
        assert!(animation.is_settled());
        assert!((animation.value() - 1.0).abs() < 0.01);
    }

    #[test]
    fn window_animation_settles() {
        let mut animation = Animation::Window(Spring::new(0.0, 18.0));
        if let Animation::Window(spring) = &mut animation {
            spring.retarget(1.0);
        }
        for _ in 0..600 {
            animation.tick(1.0 / 60.0);
        }
        assert!(animation.is_settled());
    }
}
