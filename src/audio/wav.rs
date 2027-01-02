//! WAV is deliberately separate from capture so the upload encoding can change.
use std::path::Path;

pub fn read(path: &Path) -> Result<Vec<i16>, Box<dyn std::error::Error + Send + Sync>> {
    let reader = hound::WavReader::open(path)?;
    let spec = reader.spec();
    if spec.channels != 1
        || spec.sample_rate != super::recorder::RATE
        || spec.bits_per_sample != 16
        || spec.sample_format != hound::SampleFormat::Int
    {
        return Err("The recording must be a 16 kHz mono signed 16-bit PCM WAV".into());
    }
    Ok(reader.into_samples::<i16>().collect::<Result<_, _>>()?)
}

/// Encodes mono i16 PCM at the supplied sample rate, without changing samples.
pub fn encode(pcm: &[i16], rate: u32) -> Vec<u8> {
    let len = (pcm.len() * 2) as u32;
    let mut out = Vec::with_capacity(44 + len as usize);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + len).to_le_bytes());
    out.extend_from_slice(b"WAVEfmt ");
    out.extend_from_slice(&16_u32.to_le_bytes());
    out.extend_from_slice(&1_u16.to_le_bytes());
    out.extend_from_slice(&1_u16.to_le_bytes());
    out.extend_from_slice(&rate.to_le_bytes());
    out.extend_from_slice(&(rate * 2).to_le_bytes());
    out.extend_from_slice(&2_u16.to_le_bytes());
    out.extend_from_slice(&16_u16.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&len.to_le_bytes());
    for sample in pcm {
        out.extend_from_slice(&sample.to_le_bytes());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recordings_survive_a_round_trip_and_other_formats_are_refused() {
        let path = std::env::temp_dir().join(format!("wispx-wav-{}.wav", std::process::id()));
        let pcm = [0, 1, -1, i16::MAX, i16::MIN];
        std::fs::write(&path, encode(&pcm, 16_000)).expect("write");
        assert_eq!(read(&path).expect("read"), pcm);
        std::fs::write(&path, encode(&pcm, 48_000)).expect("write");
        assert!(read(&path).is_err());
        std::fs::remove_file(&path).expect("remove");
        assert!(read(&path).is_err());
    }
}
