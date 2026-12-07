use std::sync::Arc;

use lune_core::{Library, Playlist};
use session_state_contracts::Save;

use super::queue_save_failures::QueueSaveFailures;
use crate::contracts::SessionSaves;

/// What the library writer keeps between saves, and how it writes a batch.
pub struct Saver {
    /// What is stored, so a save rewrites only what changed.
    saved_playlists: Vec<Playlist>,
    failures: QueueSaveFailures,
    /// The queue to save, and where a failed save is shown.
    session: Arc<dyn SessionSaves>,
}

impl Saver {
    pub fn new(library: &Library, session: Arc<dyn SessionSaves>) -> Self {
        let saved_playlists = library.playlists().unwrap_or_else(|err| {
            tracing::warn!(%err, "the first playlist save rewrites them all");
            Vec::new()
        });
        Self {
            saved_playlists,
            failures: QueueSaveFailures::default(),
            session,
        }
    }

    pub fn write(&mut self, library: &mut Library, batch: &[Save]) {
        for save in batch {
            if let Save::Play(track_id, at) = *save
                && let Err(err) = library.record_play(track_id, at)
            {
                tracing::error!(%err, "could not record a play");
            }
        }
        let playlists = batch.iter().rev().find_map(|save| match save {
            Save::Playlists(playlists) => Some(playlists),
            _ => None,
        });
        if let Some(playlists) = playlists {
            match library.save_playlists(&self.saved_playlists, playlists) {
                Ok(()) => self.saved_playlists = playlists.clone(),
                Err(err) => {
                    self.session
                        .report(&format!("The playlists could not be saved: {err}"));
                }
            }
        }
        // The most a save in the batch asks for covers the others.
        let Some(save) = [Save::Queue, Save::Cursor, Save::TrackChanged]
            .into_iter()
            .find(|save| batch.contains(save))
        else {
            return;
        };
        // Copied out of the session first: the database can be busy for
        // seconds (a scan), and the output buffer handler and the UI need
        // the queue meanwhile.
        let result = if save == Save::Queue {
            let snapshot = self.session.snapshot();
            library.save_queue(&snapshot)
        } else {
            let cursor = self.session.cursor();
            library.save_queue_cursor(&cursor)
        };
        match result {
            Ok(()) => self.failures.saved(),
            Err(err) if self.failures.is_quiet(&save, err.is_busy()) => {
                tracing::warn!(%err, "could not save the queue position");
            }
            Err(err) => self
                .session
                .report(&format!("The queue could not be saved: {err}")),
        }
    }
}

#[cfg(test)]
#[path = "saver_test.rs"]
mod tests;
