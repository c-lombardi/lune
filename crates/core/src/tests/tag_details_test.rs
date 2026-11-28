use std::borrow::Cow;

use lofty::TextEncoding;
use lofty::ape::ApeItem;
use lofty::id3::v2::{
    AttachedPictureFrame, BinaryFrame, CommentFrame, ExtendedTextFrame, FrameId, KeyValueFrame,
    PopularimeterFrame, PrivateFrame, TextInformationFrame, UniqueFileIdentifierFrame,
};
use lofty::iff::aiff::Comment;
use lofty::mp4::Atom;
use lofty::picture::{MimeType, PictureType};
use proptest::prelude::*;

use super::*;

fn listed(list: impl FnOnce(&mut Entries)) -> Vec<(String, String, Option<String>, Option<usize>)> {
    let mut entries = Entries::new();
    list(&mut entries);
    entries
        .into_vec()
        .into_iter()
        .map(|e| (e.tag, e.key, e.value, e.bytes))
        .collect()
}

fn text(tag: &str, key: &str, value: &str) -> (String, String, Option<String>, Option<usize>) {
    (tag.to_owned(), key.to_owned(), Some(value.to_owned()), None)
}

fn binary(tag: &str, key: &str, bytes: usize) -> (String, String, Option<String>, Option<usize>) {
    (tag.to_owned(), key.to_owned(), None, Some(bytes))
}

fn id(name: &'static str) -> FrameId<'static> {
    FrameId::new(name).unwrap()
}

#[test]
fn id3v2_frames_are_listed_by_their_own_ids_with_every_value() {
    let mut tag = Id3v2Tag::new();
    let frames: Vec<Frame<'static>> = vec![
        TextInformationFrame::new(id("TIT2"), TextEncoding::UTF8, "Song").into(),
        TextInformationFrame::new(id("TPE1"), TextEncoding::UTF8, "A\0B").into(),
        ExtendedTextFrame::new(TextEncoding::UTF8, "MY OWN KEY", "mine").into(),
        CommentFrame::new(TextEncoding::UTF8, *b"eng", "", "Nice").into(),
        KeyValueFrame::new(
            id("TIPL"),
            TextEncoding::UTF8,
            vec![(Cow::Borrowed("producer"), Cow::Borrowed("P"))],
        )
        .into(),
        PopularimeterFrame::new("me@example.com", 196, 7).into(),
        UniqueFileIdentifierFrame::new("http://musicbrainz.org", b"abc-123".to_vec()).into(),
        UniqueFileIdentifierFrame::new("other", vec![0xFF, 0xFE]).into(),
        PrivateFrame::new("WM/Provider", vec![1, 2, 3]).into(),
        BinaryFrame::new(id("MCDI"), vec![0; 5]).into(),
        AttachedPictureFrame::new(
            TextEncoding::UTF8,
            Picture::unchecked(vec![1, 2])
                .pic_type(PictureType::CoverFront)
                .build(),
        )
        .into(),
    ];
    for frame in frames {
        tag.insert(frame);
    }

    let mut entries = listed(|e| e.id3v2(Some(&tag)));
    entries.sort();
    let name = "ID3v2.4";
    let mut expected = vec![
        text(name, "TIT2", "Song"),
        text(name, "TPE1", "A"),
        text(name, "TPE1", "B"),
        text(name, "TXXX:MY OWN KEY", "mine"),
        text(name, "COMM::eng", "Nice"),
        text(name, "TIPL:producer", "P"),
        text(name, "POPM:me@example.com", "rating 196, play count 7"),
        text(name, "UFID:http://musicbrainz.org", "abc-123"),
        binary(name, "UFID:other", 2),
        binary(name, "PRIV:WM/Provider", 3),
        binary(name, "MCDI", 5),
    ];
    expected.sort();
    assert_eq!(entries, expected, "pictures are listed apart");
}

#[test]
fn vorbis_comments_keep_unknown_keys_repeated_keys_and_the_vendor() {
    let mut tag = VorbisComments::new();
    tag.set_vendor("reference libFLAC 1.4.3".to_owned());
    tag.push("ARTIST".to_owned(), "A".to_owned());
    tag.push("ARTIST".to_owned(), "B".to_owned());
    tag.push("DISCOGS_RELEASE_ID".to_owned(), "42".to_owned());

    let name = "Vorbis comments";
    assert_eq!(
        listed(|e| e.vorbis(Some(&tag))),
        [
            text(name, "Vendor", "reference libFLAC 1.4.3"),
            text(name, "ARTIST", "A"),
            text(name, "ARTIST", "B"),
            text(name, "DISCOGS_RELEASE_ID", "42"),
        ]
    );
}

#[test]
fn mp4_atoms_are_named_by_their_codes_and_freeform_names() {
    let mut tag = Ilst::new();
    tag.insert(Atom::new(
        AtomIdent::Fourcc(*b"\xA9nam"),
        AtomData::UTF8("Song".to_owned()),
    ));
    tag.insert(Atom::new(
        AtomIdent::Freeform {
            mean: Cow::Borrowed("com.apple.iTunes"),
            name: Cow::Borrowed("MOOD"),
        },
        AtomData::UTF8("calm".to_owned()),
    ));
    tag.insert(Atom::new(
        AtomIdent::Fourcc(*b"trkn"),
        AtomData::Unknown {
            code: lofty::mp4::DataType::Reserved,
            data: vec![0, 0, 0, 3, 0, 12, 0, 0],
        },
    ));
    tag.insert(Atom::new(
        AtomIdent::Fourcc(*b"tmpo"),
        AtomData::UnsignedInteger(120),
    ));
    tag.insert(Atom::new(AtomIdent::Fourcc(*b"cpil"), AtomData::Bool(true)));
    tag.insert(Atom::new(
        AtomIdent::Fourcc(*b"xid "),
        AtomData::Unknown {
            code: lofty::mp4::DataType::Reserved,
            data: vec![9; 4],
        },
    ));

    let mut entries = listed(|e| e.ilst(Some(&tag)));
    entries.sort();
    let mut expected = vec![
        text("MP4", "©nam", "Song"),
        text("MP4", "----:com.apple.iTunes:MOOD", "calm"),
        text("MP4", "trkn", "3/12"),
        text("MP4", "tmpo", "120"),
        text("MP4", "cpil", "true"),
        binary("MP4", "xid ", 4),
    ];
    expected.sort();
    assert_eq!(entries, expected);
}

#[test]
fn track_and_disc_atoms_show_a_total_only_when_there_is_one() {
    assert_eq!(
        number_pair("disk", &[0, 0, 0, 1, 0, 2]).as_deref(),
        Some("1/2")
    );
    assert_eq!(
        number_pair("trkn", &[0, 0, 0, 3, 0, 0]).as_deref(),
        Some("3")
    );
    assert_eq!(number_pair("trkn", &[0, 0, 0, 3]).as_deref(), Some("3"));
    assert_eq!(number_pair("trkn", &[0, 0, 1]), None, "too short");
    assert_eq!(number_pair("xid ", &[0, 0, 0, 3]), None, "another atom");
}

#[test]
fn ape_items_keep_text_and_size_binary_ones() {
    let mut tag = ApeTag::new();
    tag.insert(ApeItem::new("Title".to_owned(), ItemValue::Text("Song".to_owned())).unwrap());
    tag.insert(
        ApeItem::new(
            "Cover Art (Front)".to_owned(),
            ItemValue::Binary(vec![0; 8]),
        )
        .unwrap(),
    );

    let mut entries = listed(|e| e.ape(Some(&tag)));
    entries.sort();
    assert_eq!(
        entries,
        [
            binary("APE", "Cover Art (Front)", 8),
            text("APE", "Title", "Song")
        ]
    );
}

#[test]
fn id3v1_fields_are_listed_with_the_genre_by_name() {
    let tag = Id3v1Tag {
        title: Some("Song".to_owned()),
        year: Some(1999),
        track_number: Some(4),
        genre: Some(17),
        ..Id3v1Tag::default()
    };
    let unknown_genre = Id3v1Tag {
        genre: Some(250),
        ..Id3v1Tag::default()
    };

    assert_eq!(
        listed(|e| e.id3v1(Some(&tag))),
        [
            text("ID3v1", "Title", "Song"),
            text("ID3v1", "Year", "1999"),
            text("ID3v1", "Track", "4"),
            text("ID3v1", "Genre", "Rock"),
        ]
    );
    assert_eq!(
        listed(|e| e.id3v1(Some(&unknown_genre))),
        [text("ID3v1", "Genre", "250")]
    );
}

#[test]
fn riff_info_and_aiff_text_chunks_are_listed() {
    let mut riff = RiffInfoList::new();
    riff.insert("INAM".to_owned(), "Song".to_owned());
    let aiff = AiffTextChunks {
        name: Some("Song".to_owned()),
        annotations: Some(vec!["one".to_owned(), "two".to_owned()]),
        comments: Some(vec![Comment {
            text: "said".to_owned(),
            ..Comment::default()
        }]),
        ..AiffTextChunks::default()
    };

    assert_eq!(
        listed(|e| e.riff_info(Some(&riff))),
        [text("RIFF INFO", "INAM", "Song")]
    );
    assert_eq!(
        listed(|e| e.aiff_text(Some(&aiff))),
        [
            text("AIFF text", "NAME", "Song"),
            text("AIFF text", "ANNO", "one"),
            text("AIFF text", "ANNO", "two"),
            text("AIFF text", "COMT", "said"),
        ]
    );
}

#[test]
fn a_file_without_tags_lists_nothing() {
    let entries = listed(|e| {
        e.id3v2(None);
        e.id3v1(None);
        e.ape(None);
        e.vorbis(None);
        e.ilst(None);
        e.riff_info(None);
        e.aiff_text(None);
    });
    assert!(entries.is_empty());
}

#[test]
fn a_picture_is_described_without_its_bytes() {
    let png = [
        &[0x89, b'P', b'N', b'G', b'\r', b'\n', 0x1A, b'\n'][..],
        &[0, 0, 0, 13],
        b"IHDR",
        &600u32.to_be_bytes(),
        &400u32.to_be_bytes(),
        &[8, 2, 0, 0, 0],
    ]
    .concat();
    let picture = Picture::unchecked(png.clone())
        .pic_type(PictureType::CoverFront)
        .mime_type(MimeType::Png)
        .description("front")
        .build();
    let unreadable = Picture::unchecked(vec![1, 2, 3]).build();
    // Its frame header's precision times its component count overflows a u8.
    let malformed_jpeg = Picture::unchecked(vec![
        0xFF, 0xD8, 0xFF, 0xE0, 0x00, 0x02, 0xFF, 0xC0, 0x00, 0x08, 0xFF, 0x00, 0x01, 0x00, 0x01,
        0xFF,
    ])
    .mime_type(MimeType::Jpeg)
    .build();

    assert_eq!(
        PictureInfo::of(&picture),
        PictureInfo {
            kind: "Front Cover".to_owned(),
            mime: Some("image/png".to_owned()),
            description: Some("front".to_owned()),
            width: Some(600),
            height: Some(400),
            bytes: png.len(),
        }
    );
    let info = PictureInfo::of(&unreadable);
    assert_eq!((info.width, info.height, info.bytes), (None, None, 3));
    let info = PictureInfo::of(&malformed_jpeg);
    assert_eq!(
        (info.mime.as_deref(), info.width, info.height, info.bytes),
        (Some("image/jpeg"), Some(1), Some(1), 16)
    );
}

#[test]
fn a_jpeg_size_comes_from_its_first_frame_header_before_the_scan() {
    const SOI: [u8; 2] = [0xFF, 0xD8];
    const APP0: [u8; 6] = [0xFF, 0xE0, 0x00, 0x04, 0xAA, 0xBB];
    // 8-bit precision, height 400, width 600, 3 components.
    let sof = |marker: u8| [0xFF, marker, 0x00, 0x11, 8, 0x01, 0x90, 0x02, 0x58, 3];
    const SOS: [u8; 4] = [0xFF, 0xDA, 0x00, 0x0C];
    let cases = [
        (
            "baseline",
            [&SOI[..], &APP0, &sof(0xC0)].concat(),
            Some((600, 400)),
        ),
        (
            "progressive",
            [&SOI[..], &APP0, &sof(0xC2)].concat(),
            Some((600, 400)),
        ),
        (
            "frame header first",
            [&SOI[..], &sof(0xC0)].concat(),
            Some((600, 400)),
        ),
        (
            "lossless frame only",
            [&SOI[..], &APP0, &sof(0xC3)].concat(),
            None,
        ),
        (
            "scan first",
            [&SOI[..], &APP0, &SOS, &sof(0xC0)].concat(),
            None,
        ),
        (
            "cut short",
            [&SOI[..], &APP0, &sof(0xC0)[..7]].concat(),
            None,
        ),
        // lofty's own reader underflows on this length.
        (
            "length under 2",
            [&SOI[..], &APP0, &[0xFF, 0xE1, 0x00, 0x01]].concat(),
            None,
        ),
        ("no marker", [&SOI[..], &APP0, &[0x00, 0xC0]].concat(), None),
    ];
    for (name, data, size) in cases {
        assert_eq!(jpeg_size(&data), size, "{name}");
    }
}

#[test]
fn picture_kinds_have_their_id3v2_names_and_unnamed_ones_their_number() {
    let kinds = [
        (PictureType::CoverFront, "Front Cover"),
        (PictureType::Icon, "File Icon"),
        (PictureType::BrightFish, "Bright Fish"),
        (PictureType::Undefined(42), "Type 42"),
    ];
    for (kind, name) in kinds {
        let picture = Picture::unchecked(vec![1]).pic_type(kind).build();
        assert_eq!(PictureInfo::of(&picture).kind, name);
    }
}

#[test]
fn missing_values_are_left_out_of_the_json() {
    let details = TrackDetails {
        file_type: "Flac".to_owned(),
        properties: AudioProperties {
            duration_ms: 1000,
            ..AudioProperties::default()
        },
        tags: vec![TagEntry {
            tag: "ID3v2.4".to_owned(),
            key: "CHAP".to_owned(),
            value: None,
            bytes: None,
        }],
        pictures: Vec::new(),
    };
    assert_eq!(
        serde_json::to_string(&details).unwrap(),
        r#"{"file_type":"Flac","properties":{"duration_ms":1000},"tags":[{"tag":"ID3v2.4","key":"CHAP"}],"pictures":[]}"#
    );
}

fn arb_entry() -> impl Strategy<Value = TagEntry> {
    (
        any::<String>(),
        any::<String>(),
        any::<Option<String>>(),
        any::<Option<usize>>(),
    )
        .prop_map(|(tag, key, value, bytes)| TagEntry {
            tag,
            key,
            value,
            bytes,
        })
}

fn arb_details() -> impl Strategy<Value = TrackDetails> {
    let properties = (
        any::<u64>(),
        any::<[Option<u32>; 4]>(),
        any::<Option<u8>>(),
        any::<Option<u8>>(),
    )
        .prop_map(
            |(duration_ms, [overall, audio, rate, mask], bit_depth, channels)| AudioProperties {
                duration_ms,
                overall_bitrate_kbps: overall,
                audio_bitrate_kbps: audio,
                sample_rate: rate,
                bit_depth,
                channels,
                channel_mask: mask,
            },
        );
    let picture = (
        any::<String>(),
        any::<Option<String>>(),
        any::<Option<String>>(),
        any::<Option<u32>>(),
        any::<Option<u32>>(),
        any::<usize>(),
    )
        .prop_map(
            |(kind, mime, description, width, height, bytes)| PictureInfo {
                kind,
                mime,
                description,
                width,
                height,
                bytes,
            },
        );
    (
        any::<String>(),
        properties,
        prop::collection::vec(arb_entry(), 0..8),
        prop::collection::vec(picture, 0..3),
    )
        .prop_map(|(file_type, properties, tags, pictures)| TrackDetails {
            file_type,
            properties,
            tags,
            pictures,
        })
}

proptest! {
    #[test]
    fn details_round_trip_through_json(details in arb_details()) {
        let json = serde_json::to_string(&details).unwrap();
        prop_assert_eq!(serde_json::from_str::<TrackDetails>(&json).unwrap(), details);
    }

    #[test]
    fn any_jpeg_or_png_header_is_described_without_panicking(
        png in any::<bool>(),
        rest in prop::collection::vec(any::<u8>(), 0..64),
    ) {
        let start: &[u8] = if png { b"\x89PNG\r\n\x1a\n" } else { &[0xFF, 0xD8, 0xFF] };
        let picture = Picture::unchecked([start, &rest].concat()).build();
        prop_assert_eq!(PictureInfo::of(&picture).bytes, start.len() + rest.len());
    }
}
