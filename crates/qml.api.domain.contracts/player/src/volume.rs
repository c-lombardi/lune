/// The output level and whether it is muted.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Volume {
    pub level: f64,
    pub muted: bool,
}

impl Volume {
    /// Choosing a level unmutes, so the change is heard. A non-finite level
    /// changes nothing.
    pub fn set_level(&mut self, level: f64) {
        if level.is_finite() {
            self.level = level.clamp(0.0, 1.0);
            self.muted = false;
        }
    }

    pub fn toggle_mute(&mut self) {
        self.muted = !self.muted;
    }

    /// The level the output plays at.
    pub fn output(self) -> f64 {
        if self.muted { 0.0 } else { self.level }
    }
}
