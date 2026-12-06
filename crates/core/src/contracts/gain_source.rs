use crate::replaygain::Gains;

/// Chooses the linear gain each track plays at.
pub trait GainSource: Send + Sync {
    /// `shuffled`: whether the queue plays in shuffled order.
    fn gain(&self, gains: &Gains, shuffled: bool) -> f32;
}
