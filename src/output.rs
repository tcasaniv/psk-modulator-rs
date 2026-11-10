use hound::{WavSpec, WavWriter};
use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::Path;

pub fn write_iq_wav<P: AsRef<Path>>(
    path: P,
    iq_samples: &[(f32, f32)],
    sample_rate: u32,
) -> Result<(), Box<dyn std::error::Error>> {
    let spec = WavSpec {
        channels: 2,
        sample_rate,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };
    let mut writer = WavWriter::create(path, spec)?;
    for &(i, q) in iq_samples {
        let i_clamped = i.clamp(-1.0, 1.0);
        let q_clamped = q.clamp(-1.0, 1.0);
        writer.write_sample((i_clamped * 32767.0).round() as i16)?;
        writer.write_sample((q_clamped * 32767.0).round() as i16)?;
    }
    writer.finalize()?;
    Ok(())
}

pub fn write_iq_raw_f32<P: AsRef<Path>>(
    path: P,
    iq_samples: &[(f32, f32)],
) -> Result<(), Box<dyn std::error::Error>> {
    let file = File::create(path)?;
    let mut writer = BufWriter::new(file);
    for &(i, q) in iq_samples {
        writer.write_all(&i.to_le_bytes())?;
        writer.write_all(&q.to_le_bytes())?;
    }
    writer.flush()?;
    Ok(())
}
