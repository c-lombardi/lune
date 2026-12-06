use super::Gains;
use crate::contracts::GainSource;

/// Plays every track as it is.
pub struct Unity;

impl GainSource for Unity {
    fn gain(&self, _: &Gains, _: bool) -> f32 {
        1.0
    }
}
