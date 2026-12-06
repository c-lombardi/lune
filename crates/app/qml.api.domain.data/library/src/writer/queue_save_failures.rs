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
