use std::collections::HashSet;

use lune_core::{Playlist, Queue};

/// Where some tracks are listed, to say what deleting them takes out.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Listed {
    /// How many of the tracks are in a playlist, and in how many playlists.
    pub in_playlists: usize,
    pub playlists: usize,
    pub queued: usize,
}

impl Listed {
    pub fn of(track_ids: &[i64], playlists: &[Playlist], queue: &Queue) -> Self {
        let tracks: HashSet<i64> = track_ids.iter().copied().collect();
        let mut in_playlists = HashSet::new();
        let mut holding = 0;
        for playlist in playlists {
            let mut held = false;
            for &id in playlist.track_ids.iter().filter(|id| tracks.contains(id)) {
                in_playlists.insert(id);
                held = true;
            }
            holding += usize::from(held);
        }
        let queued: HashSet<i64> = queue
            .items()
            .iter()
            .map(|item| item.track_id)
            .filter(|id| tracks.contains(id))
            .collect();
        Self {
            in_playlists: in_playlists.len(),
            playlists: holding,
            queued: queued.len(),
        }
    }

    /// Whether deleting the tracks takes anything out of the queue or a playlist.
    pub fn any(&self) -> bool {
        self.in_playlists > 0 || self.queued > 0
    }

    /// What deleting the tracks takes them out of, if anything.
    pub fn summary(&self) -> Option<String> {
        let from_playlists = format!(
            "{} track(s) will be taken out of {} playlist(s)",
            self.in_playlists, self.playlists
        );
        match (self.in_playlists > 0, self.queued > 0) {
            (true, true) => Some(format!(
                "{from_playlists}, and {} out of the queue.",
                self.queued
            )),
            (true, false) => Some(format!("{from_playlists}.")),
            (false, true) => Some(format!(
                "{} track(s) will be taken out of the queue.",
                self.queued
            )),
            (false, false) => None,
        }
    }
}
