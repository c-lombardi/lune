//! Real, playable audio fixtures for `--self-test`: twelve two-second WAV
//! tracks in three albums, tagged so the scanner reads them like any other
//! music. Dev-only, behind the `synthetic` feature.

use std::fs;
use std::path::Path;

/// Title, artist, album, track number, year, and the tone's frequency.
const TRACKS: [(&str, &str, &str, u32, i32, f32); 12] = [
    ("Glass Wing", "Kestrel", "Migration", 1, 2019, 220.0),
    ("Northbound", "Kestrel", "Migration", 2, 2019, 247.0),
    ("Salt Flat", "Kestrel", "Migration", 3, 2019, 262.0),
    ("Dawn Chorus", "Kestrel", "Migration", 4, 2019, 294.0),
    (
        "Harbor Lights",
        "Neon Harbor",
        "Static Tide",
        1,
        2021,
        330.0,
    ),
    ("Undertow", "Neon Harbor", "Static Tide", 2, 2021, 349.0),
    ("Signal Fire", "Neon Harbor", "Static Tide", 3, 2021, 392.0),
    ("Low Beam", "Neon Harbor", "Static Tide", 4, 2021, 415.0),
    (
        "Paper Lanterns",
        "Glass Rivers",
        "Paper Lanterns",
        1,
        2023,
        440.0,
    ),
    (
        "Winter Ferry",
        "Glass Rivers",
        "Paper Lanterns",
        2,
        2023,
        466.0,
    ),
    (
        "Neon Rain",
        "Glass Rivers",
        "Paper Lanterns",
        3,
        2023,
        494.0,
    ),
    (
        "Last Crossing",
        "Glass Rivers",
        "Paper Lanterns",
        4,
        2023,
        523.0,
    ),
];

/// How many files [`write`] makes: what a scanned library of them holds.
pub const TRACK_COUNT: usize = TRACKS.len();

/// Writes the fixtures into `folder`, making it if needed, and returns how
/// many files it wrote. An existing file of the same name is replaced.
pub fn write(folder: &Path) -> std::io::Result<usize> {
    fs::create_dir_all(folder)?;
    for (title, artist, album, track, year, frequency) in TRACKS {
        let path = folder.join(format!("{track:02} {title}.wav"));
        let bytes = wav(title, artist, album, track, year, frequency);
        fs::write(&path, bytes)?;
    }
    Ok(TRACK_COUNT)
}

/// 16-bit mono PCM at 44.1 kHz, two seconds, with a short fade so the tone
/// starts and stops without a click.
fn wav(title: &str, artist: &str, album: &str, track: u32, year: i32, frequency: f32) -> Vec<u8> {
    const RATE: u32 = 44_100;
    const FRAMES: u32 = 2 * RATE;
    const FADE: f32 = 0.05;
    const AMPLITUDE: f32 = 0.18;

    let mut data = Vec::with_capacity(FRAMES as usize * 2);
    for frame in 0..FRAMES {
        let time = frame as f32 / RATE as f32;
        let fade_in = (time / FADE).min(1.0);
        let fade_out = ((2.0 - time) / FADE).min(1.0);
        let sample =
            (std::f32::consts::TAU * frequency * time).sin() * AMPLITUDE * fade_in.min(fade_out);
        let sample = (sample * f32::from(i16::MAX)).round() as i16;
        data.extend_from_slice(&sample.to_le_bytes());
    }

    let info = info_chunk(&[
        (b"INAM", title),
        (b"IART", artist),
        (b"IPRD", album),
        (b"ICRD", &year.to_string()),
        (b"ITRK", &track.to_string()),
    ]);

    let mut out = Vec::with_capacity(44 + data.len() + info.len());
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&[0; 4]);
    out.extend_from_slice(b"WAVE");
    let mut format = Vec::with_capacity(16);
    format.extend_from_slice(&1u16.to_le_bytes()); // PCM
    format.extend_from_slice(&1u16.to_le_bytes()); // mono
    format.extend_from_slice(&RATE.to_le_bytes());
    format.extend_from_slice(&(RATE * 2).to_le_bytes());
    format.extend_from_slice(&2u16.to_le_bytes());
    format.extend_from_slice(&16u16.to_le_bytes());
    push_chunk(&mut out, b"fmt ", &format);
    push_chunk(&mut out, b"data", &data);
    out.extend_from_slice(&info);
    let size = u32::try_from(out.len() - 8).unwrap_or(u32::MAX);
    out[4..8].copy_from_slice(&size.to_le_bytes());
    out
}

/// A `LIST` chunk of `INFO` entries, each padded to an even length.
fn info_chunk(entries: &[(&[u8; 4], &str)]) -> Vec<u8> {
    let mut body = Vec::new();
    body.extend_from_slice(b"INFO");
    for (id, text) in entries {
        let mut value = text.as_bytes().to_vec();
        value.push(0);
        push_chunk(&mut body, id, &value);
    }
    let mut out = Vec::new();
    push_chunk(&mut out, b"LIST", &body);
    out
}

fn push_chunk(out: &mut Vec<u8>, id: &[u8; 4], body: &[u8]) {
    out.extend_from_slice(id);
    let size = u32::try_from(body.len()).unwrap_or(u32::MAX);
    out.extend_from_slice(&size.to_le_bytes());
    out.extend_from_slice(body);
    if body.len() % 2 == 1 {
        out.push(0);
    }
}

#[cfg(test)]
#[path = "tests/fixtures_test.rs"]
mod tests;
