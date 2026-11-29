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
fn peaks_are_linear_and_never_negative() {
    let peak = |value| Gains::from_tags(&[entry("any", "REPLAYGAIN_TRACK_PEAK", value)]).track_peak;
    assert_eq!(peak("0.988525"), Some(0.988_525));
    assert_eq!(peak(" 1.2 "), Some(1.2));
    assert_eq!(peak("0"), Some(0.0));
    assert_eq!(peak("-0.5"), None);
    assert_eq!(peak("inf"), None);
}

#[test]
fn r128_gains_are_in_256ths_of_a_db_against_minus_23_lufs() {
    assert_eq!(track_gain(&[("R128_TRACK_GAIN", "-512")]), Some(3.0));
    assert_eq!(track_gain(&[("R128_TRACK_GAIN", "0")]), Some(5.0));
    assert_eq!(track_gain(&[("r128_track_gain", " 256 ")]), Some(6.0));
    assert_eq!(track_gain(&[("R128_TRACK_GAIN", "1.5")]), None);
    assert_eq!(track_gain(&[("R128_TRACK_GAIN", "40000")]), None);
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

fn play(mode: ReplayGainMode, gains: &Gains) -> f32 {
    ReplayGain {
        mode,
        preamp_db: 0.0,
        untagged_db: 0.0,
    }
    .gain(gains, false)
}

#[test]
fn the_preamp_raises_a_tagged_gain_before_its_peak_limits_it() {
    let preamped = |preamp_db, gains: &Gains| {
        ReplayGain {
            mode: ReplayGainMode::Track,
            preamp_db,
            untagged_db: 0.0,
        }
        .gain(gains, false)
    };
    let quiet = track_only(Some(-20.0), None);
    assert!((preamped(10.0, &quiet) - 10f32.powf(-0.5)).abs() < 1e-6);
    assert!((preamped(-20.0, &quiet) - 0.01).abs() < 1e-6);
    let peaked = track_only(Some(-20.0), Some(4.0));
    assert!(
        (preamped(20.0, &peaked) - 0.25).abs() < 1e-6,
        "limited by peak"
    );
    assert_eq!(
        preamped(20.0, &Gains::default()),
        1.0,
        "not for untagged tracks"
    );
    let settings = Settings {
        replaygain: ReplayGainMode::Track,
        replaygain_preamp_db: 20.0,
        ..Settings::default()
    };
    assert!((gain_source(&settings).gain(&quiet, false) - 1.0).abs() < 1e-6);
}

#[test]
fn a_track_without_either_gain_plays_at_the_untagged_preamp_unless_replaygain_is_off() {
    let untagged = |mode, gains: &Gains| {
        ReplayGain {
            mode,
            preamp_db: 10.0,
            untagged_db: -6.0,
        }
        .gain(gains, false)
    };
    let half = 10f32.powf(-0.3);
    let peak_only = track_only(None, Some(4.0));
    for mode in [
        ReplayGainMode::Track,
        ReplayGainMode::Album,
        ReplayGainMode::ByOrder,
    ] {
        assert!(
            (untagged(mode, &Gains::default()) - half).abs() < 1e-6,
            "{mode:?}"
        );
        assert!((untagged(mode, &peak_only) - half).abs() < 1e-6, "{mode:?}");
    }
    assert_eq!(untagged(ReplayGainMode::Off, &Gains::default()), 1.0);
    let tagged = track_only(Some(0.0), None);
    assert!((untagged(ReplayGainMode::Track, &tagged) - 10f32.powf(0.5)).abs() < 1e-5);
    let settings = |replaygain| Settings {
        replaygain,
        replaygain_untagged_db: -6.0,
        ..Settings::default()
    };
    let source = |replaygain| gain_source(&settings(replaygain));
    assert!((source(ReplayGainMode::Album).gain(&Gains::default(), false) - half).abs() < 1e-6);
    assert_eq!(
        source(ReplayGainMode::Off).gain(&Gains::default(), false),
        1.0
    );
}

#[test]
fn a_preamp_is_clamped_and_one_that_isnt_a_number_is_0_db() {
    let cases = [
        (0.0, 0.0),
        (-6.5, -6.5),
        (20.0, 20.0),
        (20.5, 20.0),
        (-100.0, -20.0),
        (f32::INFINITY, 0.0),
        (f32::NEG_INFINITY, 0.0),
        (f32::NAN, 0.0),
    ];
    for (db, expected) in cases {
        assert_eq!(clamp_preamp(db), expected, "{db}");
    }
}

#[test]
fn by_playback_order_plays_album_gain_in_order_and_track_gain_shuffled() {
    let gains = Gains {
        track_gain: Some(-20.0),
        album_gain: Some(-40.0),
        ..Gains::default()
    };
    let by_order = ReplayGain {
        mode: ReplayGainMode::ByOrder,
        preamp_db: 0.0,
        untagged_db: 0.0,
    };
    assert!((by_order.gain(&gains, false) - 0.01).abs() < 1e-6);
    assert!((by_order.gain(&gains, true) - 0.1).abs() < 1e-6);
    let album_only = Gains {
        track_gain: None,
        ..gains
    };
    assert!(
        (by_order.gain(&album_only, true) - 0.01).abs() < 1e-6,
        "falls back"
    );
    for mode in [ReplayGainMode::Track, ReplayGainMode::Album] {
        let source = ReplayGain {
            mode,
            preamp_db: 0.0,
            untagged_db: 0.0,
        };
        assert_eq!(
            source.gain(&gains, true),
            source.gain(&gains, false),
            "{mode:?}"
        );
    }
}

#[test]
fn a_gain_is_the_tagged_db_limited_by_its_peak() {
    let cases = [
        (track_only(Some(0.0), None), 1.0),
        (track_only(Some(-20.0), None), 0.1),
        (track_only(Some(20.0), None), 10.0),
        (track_only(Some(20.0), Some(0.5)), 2.0),
        (track_only(Some(-6.0), Some(2.0)), 0.5),
        (track_only(Some(6.0), Some(0.0)), 10f32.powf(0.3)),
        (track_only(None, Some(0.5)), 1.0),
        (Gains::default(), 1.0),
    ];
    for (gains, expected) in cases {
        let gain = play(ReplayGainMode::Track, &gains);
        assert!((gain - expected).abs() < 1e-5, "{gains:?}: {gain}");
    }
}

#[test]
fn each_mode_plays_its_own_gain_with_its_peak_or_falls_back_to_the_other() {
    use ReplayGainMode::{Album, Off, Track};
    // Track: -20 dB (0.1), peak 20 limits to 0.05. Album: +20 dB (10), peak 0.5 limits to 2.
    let both = Gains {
        track_gain: Some(-20.0),
        track_peak: Some(20.0),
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
    let cases = [
        (Track, both, 0.05),
        (Album, both, 2.0),
        (Track, album, 2.0),
        (Album, track, 0.05),
        (Track, track, 0.05),
        (Album, album, 2.0),
        (Off, both, 1.0),
        (
            Track,
            Gains {
                track_gain: None,
                album_gain: None,
                ..both
            },
            1.0,
        ),
    ];
    for (mode, gains, expected) in cases {
        let gain = play(mode, &gains);
        assert!((gain - expected).abs() < 1e-5, "{mode:?} {gains:?}: {gain}");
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
    assert!((gain(ReplayGainMode::Track) - 0.1).abs() < 1e-6);
    assert!((gain(ReplayGainMode::Album) - 0.01).abs() < 1e-6);
}

#[test]
fn a_modes_index_round_trips_and_an_unknown_one_is_off() {
    for (i, mode) in ReplayGainMode::ALL.into_iter().enumerate() {
        assert_eq!(mode.index(), i);
        assert_eq!(ReplayGainMode::from_index(i), mode);
    }
    assert_eq!(
        ReplayGainMode::from_index(ReplayGainMode::ALL.len()),
        ReplayGainMode::Off
    );
}

fn arb_gains() -> impl Strategy<Value = Gains> {
    let gain = prop::option::of(-60.0f32..60.0);
    let peak = prop::option::of(0.0f32..4.0);
    (gain.clone(), peak.clone(), gain, peak).prop_map(
        |(track_gain, track_peak, album_gain, album_peak)| Gains {
            track_gain,
            track_peak,
            album_gain,
            album_peak,
        },
    )
}

fn arb_mode() -> impl Strategy<Value = ReplayGainMode> {
    prop::sample::select(&ReplayGainMode::ALL[..])
}

proptest! {
    #[test]
    fn a_gain_is_finite_positive_and_never_clips_at_its_peak(
        gains in arb_gains(),
        mode in arb_mode(),
        preamp_db in PREAMP_DB,
        untagged_db in PREAMP_DB,
        shuffled in any::<bool>(),
    ) {
        prop_assert_eq!(Unity.gain(&gains, shuffled), 1.0);
        let gain = ReplayGain { mode, preamp_db, untagged_db }.gain(&gains, shuffled);
        prop_assert!(gain.is_finite() && gain > 0.0, "{}", gain);
        let track = (gains.track_gain, gains.track_peak);
        let album = (gains.album_gain, gains.album_peak);
        let album_first = match mode {
            ReplayGainMode::Off | ReplayGainMode::Track => false,
            ReplayGainMode::Album => true,
            ReplayGainMode::ByOrder => !shuffled,
        };
        let order = if album_first { [album, track] } else { [track, album] };
        let chosen = (mode != ReplayGainMode::Off)
            .then(|| order.into_iter().find(|(db, _)| db.is_some()))
            .flatten();
        match chosen {
            Some((_, Some(peak))) => prop_assert!(gain * peak <= 1.0 + 1e-6, "{} at peak {}", gain, peak),
            Some(_) => {}
            None if mode == ReplayGainMode::Off => prop_assert_eq!(gain, 1.0),
            None => prop_assert!((gain - 10f32.powf(untagged_db / 20.0)).abs() < 1e-6),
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
