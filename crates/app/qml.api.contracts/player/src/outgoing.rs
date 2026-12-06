use crate::AudioOutput;

/// What the audio output has to do after a call.
///
/// The API decides; the bridge hands these instructions over, so a QML call
/// reaches the slice for its decisions and the engine only through the
/// bridge. Nothing here names an engine type.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Outgoing {
    /// Starts (or replaces) the entry at this slot.
    pub play: Option<u64>,
    /// Starts the entry at this slot, at this many seconds.
    pub play_from: Option<(u64, f64)>,
    /// Stops playback.
    pub stop: bool,
    /// Pauses or resumes, whichever the output is not doing.
    pub toggle_pause: bool,
    /// What plays next may have changed.
    pub queue_changed: bool,
    /// The gain of the playing track may have changed.
    pub regain: bool,
    /// Moves the output to this position.
    pub seek: Option<f64>,
    /// Plays at this level (0.0 to 1.0); the OS display and media keys show
    /// it too.
    pub volume: Option<f64>,
}

impl Outgoing {
    /// Carries out every instruction, in the order a call needs them.
    ///
    /// The order is part of this contract, not of the bridge:
    ///
    /// 1. the level, so whatever follows is heard at it, and the OS shows it;
    /// 2. the seek, on the output that is open, or kept for the one that will
    ///    open;
    /// 3. the entry to start, from the current position first, then from the
    ///    beginning;
    /// 4. the stop;
    /// 5. the pause;
    /// 6. the queue's news, after the new entry started, so the engine
    ///    re-checks what follows it;
    /// 7. the gain, after the queue or shuffle settled.
    pub fn apply(&self, output: &mut dyn AudioOutput) {
        if let Some(level) = self.volume {
            output.set_volume(level);
        }
        if let Some(seconds) = self.seek {
            output.seek(seconds);
        }
        if let Some((slot, seconds)) = self.play_from {
            output.play_from(slot, seconds);
        }
        if let Some(slot) = self.play {
            output.play(slot);
        }
        if self.stop {
            output.stop();
        }
        if self.toggle_pause {
            output.toggle_pause();
        }
        if self.queue_changed {
            output.queue_changed();
        }
        if self.regain {
            output.regain();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct Calls(Vec<String>);

    impl AudioOutput for Calls {
        fn play(&mut self, slot: u64) {
            self.0.push(format!("play {slot}"));
        }

        fn play_from(&mut self, slot: u64, seconds: f64) {
            self.0.push(format!("play_from {slot} {seconds}"));
        }

        fn stop(&mut self) {
            self.0.push("stop".into());
        }

        fn toggle_pause(&mut self) {
            self.0.push("toggle_pause".into());
        }

        fn queue_changed(&mut self) {
            self.0.push("queue_changed".into());
        }

        fn regain(&mut self) {
            self.0.push("regain".into());
        }

        fn seek(&mut self, seconds: f64) {
            self.0.push(format!("seek {seconds}"));
        }

        fn set_volume(&mut self, level: f64) {
            self.0.push(format!("volume {level}"));
        }
    }

    #[test]
    fn every_instruction_runs_in_the_contracts_order() {
        let outgoing = Outgoing {
            volume: Some(0.4),
            seek: Some(1.5),
            play_from: Some((2, 2.0)),
            play: Some(3),
            stop: true,
            toggle_pause: true,
            queue_changed: true,
            regain: true,
        };
        let mut calls = Calls::default();
        outgoing.apply(&mut calls);
        assert_eq!(
            calls.0,
            [
                "volume 0.4",
                "seek 1.5",
                "play_from 2 2",
                "play 3",
                "stop",
                "toggle_pause",
                "queue_changed",
                "regain",
            ]
        );
    }

    #[test]
    fn an_empty_outgoing_touches_nothing() {
        let mut calls = Calls::default();
        Outgoing::default().apply(&mut calls);
        assert!(calls.0.is_empty());
    }
}
