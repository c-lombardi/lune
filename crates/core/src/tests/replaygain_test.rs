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

proptest! {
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
