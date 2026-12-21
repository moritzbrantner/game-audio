//! The kira backend decodes the clip formats the manifest accepts: Ogg Vorbis and PCM WAV.
//! kira's `ogg` and `wav` features only enable the containers; without the `vorbis` and `pcm`
//! codecs every clip fails with "unsupported audio codec".
#![cfg(all(feature = "kira", not(target_arch = "wasm32")))]

use std::io::Cursor;

use kira::sound::static_sound::StaticSoundData;

/// A mono 16-bit PCM WAV of `samples` at `rate` Hz.
fn wav(rate: u32, samples: &[i16]) -> Vec<u8> {
    let data_len = (samples.len() * 2) as u32;
    let mut out = Vec::new();
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + data_len).to_le_bytes());
    out.extend_from_slice(b"WAVEfmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes()); // PCM
    out.extend_from_slice(&1u16.to_le_bytes()); // mono
    out.extend_from_slice(&rate.to_le_bytes());
    out.extend_from_slice(&(rate * 2).to_le_bytes());
    out.extend_from_slice(&2u16.to_le_bytes());
    out.extend_from_slice(&16u16.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_len.to_le_bytes());
    for s in samples {
        out.extend_from_slice(&s.to_le_bytes());
    }
    out
}

#[test]
fn decodes_pcm_wav() {
    let samples: Vec<i16> = (0..4410)
        .map(|i| ((i as f32 * 0.06).sin() * 12000.0) as i16)
        .collect();
    let data = StaticSoundData::from_cursor(Cursor::new(wav(44_100, &samples)))
        .expect("a PCM WAV decodes");
    assert_eq!(data.sample_rate, 44_100);
    assert_eq!(data.frames.len(), samples.len());
}

#[test]
fn decodes_ogg_vorbis() {
    // Kenney's Impact Sounds "impact-soft-medium-000" (CC0), 5.3 kB.
    let bytes = include_bytes!("fixtures/impact.ogg").to_vec();
    let data =
        StaticSoundData::from_cursor(Cursor::new(bytes)).expect("an Ogg Vorbis clip decodes");
    assert!(data.frames.len() > 100, "{} frames", data.frames.len());
}
