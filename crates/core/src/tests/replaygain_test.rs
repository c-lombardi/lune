use proptest::prelude::*;

use super::*;

fn entry(tag: &str, key: &str, value: &str) -> TagEntry {
    TagEntry {
        tag: tag.to_owned(),
        key: key.to_owned(),
        value: Some(value.to_owned()),
        bytes: None,
    }
}

fn track_gain(entries: &[(&str, &str)]) -> Option<f32> {
    let tags: Vec<_> = entries
        .iter()
        .map(|(key, value)| entry("any", key, value))
        .collect();
    Gains::from_tags(&tags).track_gain
}

#[test]
fn each_formats_key_is_read_whatever_its_case() {
    for key in [
        "REPLAYGAIN_TRACK_GAIN",
        "replaygain_track_gain",
        "TXXX:REPLAYGAIN_TRACK_GAIN",
        "TXXX:replaygain_track_gain",
        "----:com.apple.iTunes:replaygain_track_gain",
        "----:com.apple.iTunes:REPLAYGAIN_TRACK_GAIN",
    ] {
        assert_eq!(track_gain(&[(key, "-6.20 dB")]), Some(-6.2), "{key}");
    }
    for key in [
        "TXXX:OTHER:REPLAYGAIN_TRACK_GAIN",
        "COMM:REPLAYGAIN_TRACK_GAIN",
    ] {
        assert_eq!(track_gain(&[(key, "-6.20 dB")]), None, "{key}");
    }
}

#[test]
fn gains_parse_with_or_without_a_sign_or_unit() {
    let cases = [
        ("-6.20 dB", Some(-6.2)),
        ("+3.1dB", Some(3.1)),
        ("2", Some(2.0)),
        ("  -1.5 DB ", Some(-1.5)),
        ("0.00 db", Some(0.0)),
        ("dB", None),
        ("", None),
        ("loud", None),
        ("inf dB", None),
        ("NaN", None),
        ("-6,20 dB", None),
        ("-64 dB", Some(-64.0)),
        ("+64 dB", Some(64.0)),
        ("+64.5 dB", None),
        ("+80 dB", None),
        ("-3e38 dB", None),
    ];
    for (value, expected) in cases {
        assert_eq!(
            track_gain(&[("REPLAYGAIN_TRACK_GAIN", value)]),
            expected,
            "{value:?}"
        );
    }
}

#[test]
fn peaks_are_linear_and_within_reason() {
    let peak = |value| Gains::from_tags(&[entry("any", "REPLAYGAIN_TRACK_PEAK", value)]).track_peak;
    assert_eq!(peak("0.988525"), Some(0.988_525));
    assert_eq!(peak(" 1.2 "), Some(1.2));
    assert_eq!(peak("0"), Some(0.0));
    assert_eq!(peak("-0.5"), None);
    assert_eq!(peak("inf"), None);
    assert_eq!(peak("10"), Some(10.0));
    assert_eq!(peak("10.5"), None);
    assert_eq!(peak("32767"), None);
}

#[test]
fn r128_gains_are_in_256ths_of_a_db_against_minus_23_lufs() {
    assert_eq!(track_gain(&[("R128_TRACK_GAIN", "-512")]), Some(3.0));
    assert_eq!(track_gain(&[("R128_TRACK_GAIN", "0")]), Some(5.0));
    assert_eq!(track_gain(&[("r128_track_gain", " 256 ")]), Some(6.0));
    assert_eq!(track_gain(&[("R128_TRACK_GAIN", "1.5")]), None);
    assert_eq!(track_gain(&[("R128_TRACK_GAIN", "40000")]), None);
    assert_eq!(track_gain(&[("R128_TRACK_GAIN", "15104")]), Some(64.0));
    assert_eq!(track_gain(&[("R128_TRACK_GAIN", "-20000")]), None);
    let album = Gains::from_tags(&[entry("any", "R128_ALBUM_GAIN", "-1280")]);
    assert_eq!((album.album_gain, album.album_peak), (Some(0.0), None));
}

#[test]
fn replaygain_wins_over_r128_and_the_first_readable_value_wins() {
    assert_eq!(
        track_gain(&[("R128_TRACK_GAIN", "0"), ("REPLAYGAIN_TRACK_GAIN", "-1 dB")]),
        Some(-1.0)
    );
    assert_eq!(
        track_gain(&[("REPLAYGAIN_TRACK_GAIN", "junk"), ("R128_TRACK_GAIN", "0")]),
        Some(5.0)
    );
    assert_eq!(
        track_gain(&[
            ("TXXX:REPLAYGAIN_TRACK_GAIN", "-1 dB"),
            ("REPLAYGAIN_TRACK_GAIN", "-2 dB"),
        ]),
        Some(-1.0)
    );
    assert_eq!(
        track_gain(&[
            ("REPLAYGAIN_TRACK_GAIN", "junk"),
            ("REPLAYGAIN_TRACK_GAIN", "-2 dB")
        ]),
        Some(-2.0)
    );
}

#[test]
fn every_field_is_read_from_its_own_key() {
    let tags = [
        entry("any", "REPLAYGAIN_TRACK_GAIN", "-1 dB"),
        entry("any", "REPLAYGAIN_TRACK_PEAK", "0.5"),
        entry("any", "REPLAYGAIN_ALBUM_GAIN", "-2 dB"),
        entry("any", "REPLAYGAIN_ALBUM_PEAK", "0.75"),
    ];
    assert_eq!(
        Gains::from_tags(&tags),
        Gains {
            track_gain: Some(-1.0),
            track_peak: Some(0.5),
            album_gain: Some(-2.0),
            album_peak: Some(0.75),
        }
    );
    assert_eq!(Gains::from_tags(&[]), Gains::default());
}

fn track_only(track_gain: Option<f32>, track_peak: Option<f32>) -> Gains {
    Gains {
        track_gain,
        track_peak,
        ..Gains::default()
    }
}

fn source(preferred: PreferredGain, preamp_db: f32, untagged_db: f32) -> ReplayGain {
    ReplayGain {
        preferred,
        preamp_db,
        untagged_db,
    }
}

fn play(preferred: PreferredGain, gains: &Gains) -> f32 {
    source(preferred, 0.0, 0.0).gain(gains, false)
}

fn close(gain: f32, expected: f32) -> bool {
    (gain - expected).abs() < 1e-5
}

#[test]
fn a_gain_is_the_tagged_db_never_past_full_scale_at_its_peak_or_unity_without_one() {
    let cases = [
        (track_only(Some(0.0), None), 1.0),
        (track_only(Some(-20.0), None), 0.1),
        (track_only(Some(20.0), None), 1.0),
        (track_only(Some(20.0), Some(0.5)), 2.0),
        (track_only(Some(20.0), Some(0.0)), 1.0),
        (track_only(Some(-6.0), Some(2.0)), 0.5),
        (track_only(Some(60.0), Some(0.0001)), 10f32.powf(1.2)),
        (track_only(Some(60.0), Some(1e-40)), 10f32.powf(1.2)),
        (track_only(None, Some(0.5)), 1.0),
        (Gains::default(), 1.0),
    ];
    for (gains, expected) in cases {
        let gain = play(PreferredGain::Track, &gains);
        assert!(close(gain, expected), "{gains:?}: {gain}");
    }
}

#[test]
fn the_preamp_raises_a_tagged_gain_only_as_far_as_its_peak_allows() {
    let preamped =
        |preamp_db, gains: &Gains| source(PreferredGain::Track, preamp_db, 0.0).gain(gains, false);
    let quiet = track_only(Some(-20.0), None);
    assert!(close(preamped(10.0, &quiet), 10f32.powf(-0.5)));
    assert!(close(preamped(-20.0, &quiet), 0.01));
    assert!(close(preamped(30.0, &quiet), 1.0), "no peak: unity at most");
    let peaked = track_only(Some(-20.0), Some(0.125));
    assert!(close(preamped(20.0, &peaked), 1.0));
    assert!(close(preamped(40.0, &peaked), 8.0), "limited by peak");
    assert_eq!(
        preamped(20.0, &Gains::default()),
        1.0,
        "not for untagged tracks"
    );
    let settings = Settings {
        replaygain: ReplayGainMode::Track,
        replaygain_preamp_db: 10.0,
        ..Settings::default()
    };
    assert!(close(
        gain_source(&settings).gain(&quiet, false),
        10f32.powf(-0.5)
    ));
}

#[test]
fn a_track_without_either_gain_plays_at_the_untagged_gain_unless_replaygain_is_off() {
    let half = 10f32.powf(-0.3);
    for preferred in [
        PreferredGain::Track,
        PreferredGain::Album,
        PreferredGain::ByOrder,
    ] {
        let untagged = source(preferred, 10.0, -6.0);
        for gains in [Gains::default(), track_only(None, Some(0.5))] {
            assert!(
                close(untagged.gain(&gains, false), half),
                "{preferred:?} {gains:?}"
            );
        }
        assert!(close(
            untagged.gain(&track_only(Some(-10.0), None), false),
            1.0
        ));
    }
    let settings = |replaygain| Settings {
        replaygain,
        replaygain_untagged_db: -6.0,
        ..Settings::default()
    };
    let gain = |replaygain| gain_source(&settings(replaygain)).gain(&Gains::default(), false);
    assert!(close(gain(ReplayGainMode::Album), half));
    assert_eq!(gain(ReplayGainMode::Off), 1.0);
}

#[test]
fn a_db_setting_is_clamped_to_its_range_and_one_that_isnt_a_number_is_0_db() {
    let cases = [
        (0.0, 0.0, 0.0),
        (-6.5, -6.5, -6.5),
        (20.0, 20.0, 0.0),
        (20.5, 20.0, 0.0),
        (-100.0, -20.0, -20.0),
        (f32::INFINITY, 0.0, 0.0),
        (f32::NEG_INFINITY, 0.0, 0.0),
        (f32::NAN, 0.0, 0.0),
    ];
    for (db, preamp, untagged) in cases {
        assert_eq!(clamp_db(db, &PREAMP_DB), preamp, "{db}");
        assert_eq!(clamp_db(db, &UNTAGGED_DB), untagged, "{db}");
    }
}

#[test]
fn by_playback_order_plays_album_gain_in_order_and_track_gain_shuffled() {
    let gains = Gains {
        track_gain: Some(-20.0),
        album_gain: Some(-40.0),
        ..Gains::default()
    };
    let by_order = source(PreferredGain::ByOrder, 0.0, 0.0);
    assert!(close(by_order.gain(&gains, false), 0.01));
    assert!(close(by_order.gain(&gains, true), 0.1));
    let album_only = Gains {
        track_gain: None,
        ..gains
    };
    assert!(close(by_order.gain(&album_only, true), 0.01), "falls back");
    for preferred in [PreferredGain::Track, PreferredGain::Album] {
        let fixed = source(preferred, 0.0, 0.0);
        assert_eq!(
            fixed.gain(&gains, true),
            fixed.gain(&gains, false),
            "{preferred:?}"
        );
    }
}

#[test]
fn each_choice_plays_its_own_gain_with_its_peak_or_falls_back_to_the_other() {
    use PreferredGain::{Album, Track};
    // Track: 0 dB (1), its peak 4 limits it to 0.25. Album: +20 dB (10),
    // its peak 0.5 limits it to 2.
    let both = Gains {
        track_gain: Some(0.0),
        track_peak: Some(4.0),
        album_gain: Some(20.0),
        album_peak: Some(0.5),
    };
    let track = Gains {
        album_gain: None,
        ..both
    };
    let album = Gains {
        track_gain: None,
        ..both
    };
    let neither = Gains {
        track_gain: None,
        album_gain: None,
        ..both
    };
    let cases = [
        (Track, both, 0.25),
        (Album, both, 2.0),
        (Track, album, 2.0),
        (Album, track, 0.25),
        (Track, track, 0.25),
        (Album, album, 2.0),
        (Track, neither, 1.0),
    ];
    for (preferred, gains, expected) in cases {
        let gain = play(preferred, &gains);
        assert!(close(gain, expected), "{preferred:?} {gains:?}: {gain}");
    }
}

#[test]
fn the_setting_picks_the_source() {
    let gains = Gains {
        track_gain: Some(-20.0),
        album_gain: Some(-40.0),
        ..Gains::default()
    };
    let gain = |replaygain| {
        let settings = Settings {
            replaygain,
            ..Settings::default()
        };
        gain_source(&settings).gain(&gains, false)
    };
    assert_eq!(Settings::default().replaygain, ReplayGainMode::Off);
    assert_eq!(gain(ReplayGainMode::Off), 1.0);
    assert!(close(gain(ReplayGainMode::Track), 0.1));
    assert!(close(gain(ReplayGainMode::Album), 0.01));
    assert!(close(gain(ReplayGainMode::ByOrder), 0.01));
}

#[test]
fn a_modes_index_round_trips_and_an_unknown_one_is_off() {
    for (i, mode) in ReplayGainMode::ALL.into_iter().enumerate() {
        assert_eq!(mode.index(), i);
        assert_eq!(ReplayGainMode::from_index(i), mode);
        assert_eq!(mode.preferred().is_none(), mode == ReplayGainMode::Off);
    }
    assert_eq!(
        ReplayGainMode::from_index(ReplayGainMode::ALL.len()),
        ReplayGainMode::Off
    );
}

/// Mostly plausible values, and any finite one: a gain stored by an older
/// reader, or a peak tag that is wrong.
fn arb_gains() -> impl Strategy<Value = Gains> {
    use prop::num::f32::{NORMAL, POSITIVE, SUBNORMAL, ZERO};
    let gain = prop::option::of(prop_oneof![-60.0f32..60.0, NORMAL | SUBNORMAL | ZERO]);
    let peak = prop::option::of(prop_oneof![
        0.0f32..4.0,
        POSITIVE | NORMAL | SUBNORMAL | ZERO
    ]);
    (gain.clone(), peak.clone(), gain, peak).prop_map(
        |(track_gain, track_peak, album_gain, album_peak)| Gains {
            track_gain,
            track_peak,
            album_gain,
            album_peak,
        },
    )
}

fn arb_preferred() -> impl Strategy<Value = PreferredGain> {
    prop::sample::select(vec![
        PreferredGain::Track,
        PreferredGain::Album,
        PreferredGain::ByOrder,
    ])
}

proptest! {
    /// Full scale is never passed except as a peak tag allows: the chosen
    /// gain's peak, or 1.0 without one. No tag raises a track by more than
    /// `MAX_GAIN_DB`.
    #[test]
    fn a_gain_is_finite_and_never_clips_or_boosts_past_the_cap(
        gains in arb_gains(),
        preferred in arb_preferred(),
        preamp_db in PREAMP_DB,
        untagged_db in UNTAGGED_DB,
        shuffled in any::<bool>(),
    ) {
        prop_assert_eq!(Unity.gain(&gains, shuffled), 1.0);
        let gain = source(preferred, preamp_db, untagged_db).gain(&gains, shuffled);
        prop_assert!(gain.is_finite() && gain >= 0.0, "{}", gain);
        prop_assert!(gain <= 10f32.powf(MAX_GAIN_DB / 20.0) * (1.0 + 1e-6), "{}", gain);
        let track = (gains.track_gain, gains.track_peak);
        let album = (gains.album_gain, gains.album_peak);
        let album_first = match preferred {
            PreferredGain::Track => false,
            PreferredGain::Album => true,
            PreferredGain::ByOrder => !shuffled,
        };
        let order = if album_first { [album, track] } else { [track, album] };
        match order.into_iter().find(|(db, _)| db.is_some()) {
            Some((_, Some(peak))) if peak > 0.0 => {
                prop_assert!(gain * peak <= 1.0 + 1e-5, "{} at peak {}", gain, peak);
            }
            Some(_) => prop_assert!(gain <= 1.0 + 1e-6, "{} without a peak", gain),
            None => prop_assert!(close(gain, 10f32.powf(untagged_db / 20.0))),
        }
    }

    #[test]
    fn any_tag_value_reads_as_finite_or_nothing(key in "[A-Za-z0-9_:. -]{0,40}", value in any::<String>()) {
        let gains = Gains::from_tags(&[entry("any", &key, &value)]);
        for field in [gains.track_gain, gains.track_peak, gains.album_gain, gains.album_peak] {
            prop_assert!(field.is_none_or(f32::is_finite));
        }
    }

    #[test]
    fn a_written_gain_reads_back(gain in -60.0f32..60.0, unit in prop::sample::select(vec!["", " dB", "dB"])) {
        let written = format!("{gain:+.2}{unit}");
        let read = track_gain(&[("REPLAYGAIN_TRACK_GAIN", &written)]).unwrap();
        prop_assert!((read - gain).abs() <= 0.005 + f32::EPSILON * 60.0, "{written} read as {read}");
    }
}
