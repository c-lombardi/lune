use domain_player_contracts::{NowPlaying, PlayerDomain, RepeatMode, Selection, Source, Track};
use library_player_preferences_queue_track_properties_format::{album, artist};

/// The player's rules over the queue's rows, the repeat button, and the
/// current track.
pub struct StandardPlayerDomain;

impl PlayerDomain for StandardPlayerDomain {
    fn selection(&self, source: &str, rows: &[i32]) -> Option<Selection> {
        Some(Selection::new(
            Source::from_name(source)?,
            rows.iter().copied(),
        ))
    }

    fn repeat(&self, repeat: RepeatMode) -> RepeatMode {
        repeat.next()
    }

    fn seek_to(&self, seconds: f64) -> Option<f64> {
        seconds.is_finite().then(|| seconds.max(0.0))
    }

    fn seek_by(&self, position: f64, seconds: f64, duration: f64) -> Option<f64> {
        let target = (position + seconds).clamp(0.0, duration.max(0.0));
        target.is_finite().then_some(target)
    }

    fn now_playing(&self, track: Option<&Track>) -> Option<NowPlaying> {
        let track = track?;
        Some(NowPlaying {
            track_id: track.id,
            title: track.title.clone(),
            artist: artist(track.artist.as_deref().unwrap_or_default()),
            album: album(&track.album),
            duration_secs: track.duration_ms as f64 / 1000.0,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn track(id: i64, artist: Option<&str>, album: &str, duration_ms: u64) -> Track {
        Track {
            id,
            title: format!("Track {id}"),
            artist: artist.map(str::to_owned),
            album: album.to_owned(),
            duration_ms,
            art_id: Some(7),
        }
    }

    #[test]
    fn a_selection_is_sorted_and_without_repeats() {
        let selection = StandardPlayerDomain
            .selection("view", &[4, -1, 2, 4, 0])
            .unwrap();
        assert_eq!(selection.source, Source::View);
        assert_eq!(selection.rows, [0, 2, 4]);
    }

    #[test]
    fn a_list_qml_does_not_know_is_not_a_selection() {
        assert_eq!(StandardPlayerDomain.selection("playlist", &[0]), None);
        assert_eq!(StandardPlayerDomain.selection("", &[0]), None);
    }

    #[test]
    fn the_repeat_button_steps_off_all_one_and_off() {
        assert_eq!(
            StandardPlayerDomain.repeat(RepeatMode::Off),
            RepeatMode::All
        );
        assert_eq!(
            StandardPlayerDomain.repeat(RepeatMode::All),
            RepeatMode::One
        );
        assert_eq!(
            StandardPlayerDomain.repeat(RepeatMode::One),
            RepeatMode::Off
        );
    }

    #[test]
    fn repeat_indexes_are_the_ones_qml_reads() {
        for (mode, index) in [
            (RepeatMode::Off, 0),
            (RepeatMode::All, 1),
            (RepeatMode::One, 2),
        ] {
            assert_eq!(mode.index(), index);
            assert_eq!(RepeatMode::from_index(i64::from(index)), mode);
        }
        assert_eq!(RepeatMode::from_index(3), RepeatMode::Off);
        assert_eq!(RepeatMode::from_index(-1), RepeatMode::Off);
    }

    #[test]
    fn a_seek_to_a_number_starts_at_zero_at_the_earliest() {
        assert_eq!(StandardPlayerDomain.seek_to(42.5), Some(42.5));
        assert_eq!(StandardPlayerDomain.seek_to(-3.0), Some(0.0));
        for seconds in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            assert_eq!(StandardPlayerDomain.seek_to(seconds), None, "{seconds}");
        }
    }

    #[test]
    fn a_seek_by_stays_inside_the_track() {
        let domain = StandardPlayerDomain;
        assert_eq!(domain.seek_by(10.0, 5.0, 60.0), Some(15.0));
        assert_eq!(domain.seek_by(10.0, -30.0, 60.0), Some(0.0));
        assert_eq!(domain.seek_by(10.0, 300.0, 60.0), Some(60.0));
        // A track the library cannot say the length of has nowhere past its
        // start to go.
        assert_eq!(domain.seek_by(0.0, 5.0, 0.0), Some(0.0));
        assert_eq!(domain.seek_by(f64::NAN, 5.0, 60.0), None);
    }

    #[test]
    fn no_track_is_nothing_to_show() {
        assert_eq!(StandardPlayerDomain.now_playing(None), None);
    }

    #[test]
    fn a_track_without_tags_shows_placeholders() {
        let view = StandardPlayerDomain
            .now_playing(Some(&track(3, None, "", 2500)))
            .unwrap();
        assert_eq!(view.track_id, 3);
        assert_eq!(view.artist, artist(""));
        assert_eq!(view.album, album(""));
        assert_eq!(view.duration_secs, 2.5);
    }

    #[test]
    fn tag_text_is_shown_as_is() {
        let view = StandardPlayerDomain
            .now_playing(Some(&track(4, Some("A Band"), "An Album", 0)))
            .unwrap();
        assert_eq!(view.title, "Track 4");
        assert_eq!(view.artist, "A Band");
        assert_eq!(view.album, "An Album");
        assert_eq!(view.duration_secs, 0.0);
    }

    mod volume {
        use domain_player_contracts::Volume;

        fn unmuted(level: f64) -> Volume {
            Volume {
                level,
                muted: false,
            }
        }

        #[test]
        fn muting_silences_output_and_unmuting_restores_the_level() {
            let mut volume = unmuted(0.6);
            volume.toggle_mute();
            assert_eq!(volume.output(), 0.0);
            volume.toggle_mute();
            assert_eq!(volume, unmuted(0.6));
            assert_eq!(volume.output(), 0.6);
        }

        #[test]
        fn choosing_a_level_while_muted_unmutes_at_that_level() {
            let mut volume = unmuted(0.6);
            volume.toggle_mute();
            volume.set_level(0.3);
            assert_eq!(volume, unmuted(0.3));
            assert_eq!(volume.output(), 0.3);
        }

        #[test]
        fn muting_at_zero_stays_silent_either_way() {
            let mut volume = unmuted(0.0);
            volume.toggle_mute();
            assert_eq!(volume.output(), 0.0);
            volume.toggle_mute();
            assert_eq!(volume, unmuted(0.0));
        }

        #[test]
        fn levels_are_clamped_and_a_non_finite_level_changes_nothing() {
            let mut volume = unmuted(0.5);
            volume.set_level(1.5);
            assert_eq!(volume, unmuted(1.0));
            volume.set_level(-0.2);
            assert_eq!(volume, unmuted(0.0));
            volume.set_level(0.4);
            volume.toggle_mute();
            let muted = volume;
            for level in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
                volume.set_level(level);
                assert_eq!(volume, muted, "{level}");
            }
        }
    }
}
