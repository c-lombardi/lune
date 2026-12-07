/// Which failed queue saves are only logged: a busy
/// [`Save::TrackChanged`](session_state_contracts::Save::TrackChanged) is
/// repeated at the next track change, so only a second one in a row is shown.
/// Any other failure is shown, such as the save on quitting, which nothing
/// repeats.
#[derive(Default)]
pub(crate) struct QueueSaveFailures {
    pub(crate) failed_before: bool,
}

impl QueueSaveFailures {
    pub(crate) fn saved(&mut self) {
        self.failed_before = false;
    }

    pub(crate) fn is_quiet(&mut self, save: &session_state_contracts::Save, busy: bool) -> bool {
        let quiet =
            *save == session_state_contracts::Save::TrackChanged && busy && !self.failed_before;
        self.failed_before = true;
        quiet
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use session_state_contracts::Save;

    #[test]
    fn only_a_first_busy_save_at_a_track_change_fails_quietly() {
        // (save, busy, quiet): each row follows the ones before it.
        let rows = [
            (Save::TrackChanged, true, true),
            (Save::TrackChanged, true, false),
            (Save::TrackChanged, true, false),
            (Save::TrackChanged, false, false),
        ];
        let mut failures = QueueSaveFailures::default();
        for (i, (save, busy, quiet)) in rows.into_iter().enumerate() {
            assert_eq!(failures.is_quiet(&save, busy), quiet, "row {i}");
        }
        failures.saved();
        assert!(failures.is_quiet(&Save::TrackChanged, true));

        for save in [Save::Cursor, Save::Queue] {
            let mut failures = QueueSaveFailures::default();
            assert!(!failures.is_quiet(&save, true));
        }
        let mut failures = QueueSaveFailures::default();
        assert!(!failures.is_quiet(&Save::Cursor, true));
        assert!(
            !failures.is_quiet(&Save::TrackChanged, true),
            "after another failure"
        );
    }
}
