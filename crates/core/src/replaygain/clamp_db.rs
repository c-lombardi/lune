use std::ops::RangeInclusive;

/// Into `range`; a value that isn't a number is 0 dB.
pub fn clamp_db(db: f32, range: &RangeInclusive<f32>) -> f32 {
    if db.is_finite() {
        db.clamp(*range.start(), *range.end())
    } else {
        0.0
    }
}
