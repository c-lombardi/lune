//! Everything a file's tags hold, read from each format's own tag types:
//! lofty's generic `Tag` keeps only the keys it has a name for.

use lofty::ape::ApeTag;
use lofty::file::FileType;
use lofty::id3::v1::{GENRES, Id3v1Tag};
use lofty::id3::v2::{Frame, Id3v2Tag, Id3v2Version};
use lofty::iff::aiff::AiffTextChunks;
use lofty::iff::wav::RiffInfoList;
use lofty::mp4::{AtomData, AtomIdent, Ilst};
use lofty::ogg::tag::VorbisComments;
use lofty::picture::{Picture, PictureInformation, PictureType};
use lofty::properties::FileProperties;
use lofty::tag::ItemValue;
use serde::{Deserialize, Serialize};

/// Stored as JSON in `track_tags`; its shape is that of the track's
/// `reader_version`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct TrackDetails {
    pub file_type: String,
    pub properties: AudioProperties,
    pub tags: Vec<TagEntry>,
    pub pictures: Vec<PictureInfo>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AudioProperties {
    pub duration_ms: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub overall_bitrate_kbps: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub audio_bitrate_kbps: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sample_rate: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bit_depth: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channels: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channel_mask: Option<u32>,
}

/// One value of one key. A key with several values has an entry for each.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TagEntry {
    /// Which of the file's tags it is in, such as `ID3v2.4` or `Vorbis comments`.
    pub tag: String,
    /// The format's own name for it, such as `TPE1`, `TXXX:MOOD`, or `©nam`.
    /// In an ID3v2.2 or 2.3 tag, the ID3v2.4 name lofty reads the frame as
    /// (`TYER` is `TDRC`); a frame it can't upgrade keeps its own.
    pub key: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
    /// For binary data, which isn't stored: its size. Neither this nor
    /// `value` is set for an ID3v2 frame shown by name only, such as a chapter.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bytes: Option<usize>,
}

/// An embedded picture. The image itself isn't stored here.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PictureInfo {
    pub kind: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mime: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub width: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub height: Option<u32>,
    pub bytes: usize,
}

impl AudioProperties {
    pub(crate) fn of(props: &FileProperties) -> Self {
        Self {
            duration_ms: u64::try_from(props.duration().as_millis()).unwrap_or(u64::MAX),
            overall_bitrate_kbps: props.overall_bitrate().filter(|&kbps| kbps > 0),
            audio_bitrate_kbps: props.audio_bitrate().filter(|&kbps| kbps > 0),
            sample_rate: props.sample_rate(),
            bit_depth: props.bit_depth(),
            channels: props.channels(),
            channel_mask: props.channel_mask().map(|mask| mask.bits()),
        }
    }
}

impl PictureInfo {
    pub(crate) fn of(picture: &Picture) -> Self {
        let size = image_size(picture);
        Self {
            kind: picture_kind(picture.pic_type()),
            mime: picture.mime_type().map(|m| m.as_str().to_owned()),
            description: picture
                .description()
                .filter(|d| !d.is_empty())
                .map(str::to_owned),
            width: size.map(|(w, _)| w).filter(|&w| w > 0),
            height: size.map(|(_, h)| h).filter(|&h| h > 0),
            bytes: picture.data().len(),
        }
    }
}

/// Width and height. JPEG is read here because lofty 0.25.5 overflows (a
/// panic in debug builds) on some malformed JPEG headers.
fn image_size(picture: &Picture) -> Option<(u32, u32)> {
    let data = picture.data();
    if data.starts_with(&[0xFF, 0xD8, 0xFF]) {
        return jpeg_size(data);
    }
    PictureInformation::from_picture(picture)
        .ok()
        .map(|info| (info.width, info.height))
}

/// From the first baseline or progressive frame header (SOF0 or SOF2) before
/// the scan, as lofty reads it. Each segment is a marker, then a length that
/// counts itself.
fn jpeg_size(data: &[u8]) -> Option<(u32, u32)> {
    let be16 = |at: usize| Some(u16::from_be_bytes([*data.get(at)?, *data.get(at + 1)?]));
    let mut at = 2;
    loop {
        if *data.get(at)? != 0xFF {
            return None;
        }
        let marker = *data.get(at + 1)?;
        let len = usize::from(be16(at + 2)?);
        match marker {
            0xC0 | 0xC2 => {
                let height = be16(at + 5)?;
                let width = be16(at + 7)?;
                return Some((u32::from(width), u32::from(height)));
            }
            0xDA => return None,
            _ if len < 2 => return None,
            _ => at += 2 + len,
        }
    }
}

/// Collects [`TagEntry`]s for one tag at a time.
pub(crate) struct Entries {
    entries: Vec<TagEntry>,
}

impl Entries {
    pub(crate) fn new() -> Self {
        Self {
            entries: Vec::new(),
        }
    }

    pub(crate) fn into_vec(self) -> Vec<TagEntry> {
        self.entries
    }

    fn push(
        &mut self,
        tag: &str,
        key: impl Into<String>,
        value: Option<String>,
        bytes: Option<usize>,
    ) {
        self.entries.push(TagEntry {
            tag: tag.to_owned(),
            key: key.into(),
            value,
            bytes,
        });
    }

    fn text(&mut self, tag: &str, key: impl Into<String>, value: &str) {
        self.push(tag, key, Some(value.to_owned()), None);
    }

    fn binary(&mut self, tag: &str, key: impl Into<String>, bytes: usize) {
        self.push(tag, key, None, Some(bytes));
    }

    /// ID3v2.4 separates several values of a text frame with NUL.
    fn id3_text(&mut self, tag: &str, key: &str, value: &str) {
        for part in value.split('\0') {
            self.text(tag, key, part);
        }
    }

    pub(crate) fn id3v2(&mut self, tag: Option<&Id3v2Tag>) {
        let Some(tag) = tag else { return };
        let name = match tag.original_version() {
            Id3v2Version::V2 => "ID3v2.2",
            Id3v2Version::V3 => "ID3v2.3",
            Id3v2Version::V4 => "ID3v2.4",
        };
        for frame in tag {
            let id = frame.id_str();
            match frame {
                Frame::Text(f) => self.id3_text(name, id, &f.value),
                Frame::UserText(f) => {
                    self.id3_text(name, &format!("{id}:{}", f.description), &f.content)
                }
                Frame::Comment(f) => {
                    let key = format!("{id}:{}:{}", f.description, lang(f.language));
                    self.text(name, key, &f.content);
                }
                Frame::UnsynchronizedText(f) => {
                    let key = format!("{id}:{}:{}", f.description, lang(f.language));
                    self.text(name, key, &f.content);
                }
                Frame::Url(f) => self.text(name, id, f.url()),
                Frame::UserUrl(f) => self.text(name, format!("{id}:{}", f.description), &f.content),
                Frame::KeyValue(f) => {
                    for (key, value) in f.key_value_pairs.iter() {
                        self.text(name, format!("{id}:{key}"), value);
                    }
                }
                Frame::Popularimeter(f) => {
                    let value = format!("rating {}, play count {}", f.rating, f.counter);
                    self.text(name, format!("{id}:{}", f.email), &value);
                }
                Frame::UniqueFileIdentifier(f) => match std::str::from_utf8(&f.identifier) {
                    Ok(text) => self.text(name, format!("{id}:{}", f.owner), text),
                    Err(_) => self.binary(name, format!("{id}:{}", f.owner), f.identifier.len()),
                },
                Frame::Timestamp(f) => self.text(name, id, &f.timestamp.to_string()),
                Frame::Private(f) => {
                    self.binary(name, format!("{id}:{}", f.owner), f.private_data.len())
                }
                Frame::Binary(f) => self.binary(name, id, f.data.len()),
                // Listed under the file's pictures.
                Frame::Picture(_) => {}
                _ => self.push(name, id, None, None),
            }
        }
    }

    pub(crate) fn id3v1(&mut self, tag: Option<&Id3v1Tag>) {
        let Some(tag) = tag else { return };
        const NAME: &str = "ID3v1";
        let fields = [
            ("Title", tag.title.clone()),
            ("Artist", tag.artist.clone()),
            ("Album", tag.album.clone()),
            ("Year", tag.year.map(|y| y.to_string())),
            ("Comment", tag.comment.clone()),
            ("Track", tag.track_number.map(|n| n.to_string())),
            (
                "Genre",
                tag.genre.map(|g| {
                    GENRES
                        .get(usize::from(g))
                        .map_or_else(|| g.to_string(), |name| (*name).to_owned())
                }),
            ),
        ];
        for (key, value) in fields {
            if let Some(value) = value {
                self.text(NAME, key, &value);
            }
        }
    }

    pub(crate) fn ape(&mut self, tag: Option<&ApeTag>) {
        let Some(tag) = tag else { return };
        for item in tag {
            self.item_value("APE", item.key(), item.value());
        }
    }

    pub(crate) fn vorbis(&mut self, tag: Option<&VorbisComments>) {
        let Some(tag) = tag else { return };
        const NAME: &str = "Vorbis comments";
        if !tag.vendor().is_empty() {
            self.text(NAME, "Vendor", tag.vendor());
        }
        for (key, value) in tag.items() {
            self.text(NAME, key, value);
        }
    }

    pub(crate) fn ilst(&mut self, tag: Option<&Ilst>) {
        let Some(tag) = tag else { return };
        const NAME: &str = "MP4";
        for atom in tag {
            let key = match atom.ident() {
                // Four-character codes are Latin-1: `©nam` starts with 0xA9.
                AtomIdent::Fourcc(code) => code.iter().map(|&b| char::from(b)).collect(),
                AtomIdent::Freeform { mean, name } => format!("----:{mean}:{name}"),
            };
            for data in atom.data() {
                match data {
                    AtomData::UTF8(text) | AtomData::UTF16(text) => self.text(NAME, &key, text),
                    AtomData::SignedInteger(n) => self.text(NAME, &key, &n.to_string()),
                    AtomData::UnsignedInteger(n) => self.text(NAME, &key, &n.to_string()),
                    AtomData::Bool(b) => self.text(NAME, &key, &b.to_string()),
                    AtomData::Unknown { data, .. } => match number_pair(&key, data) {
                        Some(text) => self.text(NAME, &key, &text),
                        None => self.binary(NAME, &key, data.len()),
                    },
                    // Listed under the file's pictures.
                    AtomData::Picture(_) => {}
                }
            }
        }
    }

    pub(crate) fn riff_info(&mut self, tag: Option<&RiffInfoList>) {
        let Some(tag) = tag else { return };
        for (key, value) in tag {
            self.text("RIFF INFO", key, value);
        }
    }

    pub(crate) fn aiff_text(&mut self, tag: Option<&AiffTextChunks>) {
        let Some(tag) = tag else { return };
        const NAME: &str = "AIFF text";
        let single = [
            ("NAME", &tag.name),
            ("AUTH", &tag.author),
            ("(c) ", &tag.copyright),
        ];
        for (key, value) in single {
            if let Some(value) = value {
                self.text(NAME, key, value);
            }
        }
        for annotation in tag.annotations.iter().flatten() {
            self.text(NAME, "ANNO", annotation);
        }
        for comment in tag.comments.iter().flatten() {
            self.text(NAME, "COMT", &comment.text);
        }
    }

    fn item_value(&mut self, tag: &str, key: &str, value: &ItemValue) {
        match value {
            ItemValue::Text(text) | ItemValue::Locator(text) => self.text(tag, key, text),
            ItemValue::Binary(data) => self.binary(tag, key, data.len()),
        }
    }
}

/// Stored, so it doesn't follow lofty's `Debug` output.
pub(crate) fn file_type_name(file_type: FileType) -> &'static str {
    match file_type {
        FileType::Aac => "Aac",
        FileType::Aiff => "Aiff",
        FileType::Ape => "Ape",
        FileType::Flac => "Flac",
        FileType::Mpeg => "Mpeg",
        FileType::Mp4 => "Mp4",
        FileType::Mpc => "Mpc",
        FileType::Opus => "Opus",
        FileType::Vorbis => "Vorbis",
        FileType::Speex => "Speex",
        FileType::Wav => "Wav",
        FileType::WavPack => "WavPack",
        FileType::Custom(name) => name,
        _ => "Unknown",
    }
}

/// The ID3v2 name for each picture type, which the other formats share.
fn picture_kind(kind: PictureType) -> String {
    let name = match kind {
        PictureType::Other => "Other",
        PictureType::Icon => "File Icon",
        PictureType::OtherIcon => "Other File Icon",
        PictureType::CoverFront => "Front Cover",
        PictureType::CoverBack => "Back Cover",
        PictureType::Leaflet => "Leaflet",
        PictureType::Media => "Media",
        PictureType::LeadArtist => "Lead Artist",
        PictureType::Artist => "Artist",
        PictureType::Conductor => "Conductor",
        PictureType::Band => "Band",
        PictureType::Composer => "Composer",
        PictureType::Lyricist => "Lyricist",
        PictureType::RecordingLocation => "Recording Location",
        PictureType::DuringRecording => "During Recording",
        PictureType::DuringPerformance => "During Performance",
        PictureType::ScreenCapture => "Screen Capture",
        PictureType::BrightFish => "Bright Fish",
        PictureType::Illustration => "Illustration",
        PictureType::BandLogo => "Band Logo",
        PictureType::PublisherLogo => "Publisher Logo",
        other => return format!("Type {}", other.as_u8()),
    };
    name.to_owned()
}

fn lang(code: [u8; 3]) -> String {
    code.iter().map(|&b| char::from(b)).collect()
}

/// `trkn` and `disk` hold the number and the total as big-endian 16-bit
/// integers after two padding bytes.
fn number_pair(key: &str, data: &[u8]) -> Option<String> {
    if key != "trkn" && key != "disk" {
        return None;
    }
    let number = u16::from_be_bytes([*data.get(2)?, *data.get(3)?]);
    let total = match (data.get(4), data.get(5)) {
        (Some(&hi), Some(&lo)) => u16::from_be_bytes([hi, lo]),
        _ => 0,
    };
    Some(if total > 0 {
        format!("{number}/{total}")
    } else {
        number.to_string()
    })
}

#[cfg(test)]
#[path = "tests/tag_details_test.rs"]
mod tests;
