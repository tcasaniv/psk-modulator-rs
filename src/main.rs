use clap::{Parser, ValueEnum};
use psk_modulator::{modulate_bpsk, modulate_bpsk_bytes, modulate_qpsk, modulate_qpsk_bytes, write_iq_raw_f32, write_iq_wav, PskConfig, PskMode, PulseShapingFilter};
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, ValueEnum)]
enum CliPskMode {
    Bpsk,
    Qpsk,
}

#[derive(Parser, Debug)]
#[command(
    name = "psk-cli",
    version = "0.1.0",
    about = "Digital BPSK and QPSK I/Q baseband modulator with RRC pulse shaping for SDR"
)]
struct Args {
    #[arg(short = 'm', long = "mode", value_enum, default_value = "bpsk")]
    mode: CliPskMode,

    #[arg(short = 'b', long = "baud", default_value_t = 2400.0)]
    baud_rate: f32,

    #[arg(short = 'r', long = "rate", default_value_t = 48000)]
    sample_rate: u32,

    #[arg(long = "alpha", default_value_t = 0.35)]
    rrc_alpha: f32,

    #[arg(long = "no-filter")]
    no_filter: bool,

    #[arg(long = "if-freq", default_value_t = 0.0)]
    center_freq_hz: f32,

    #[arg(short = 't', long = "text")]
    text_data: Option<String>,

    #[arg(long = "hex")]
    hex_data: Option<String>,

    #[arg(short = 'o', long = "output")]
    output: PathBuf,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();
    let mode = match args.mode {
        CliPskMode::Bpsk => PskMode::Bpsk,
        CliPskMode::Qpsk => PskMode::Qpsk,
    };

    let filter = if args.no_filter {
        PulseShapingFilter::None
    } else {
        PulseShapingFilter::RootRaisedCosine {
            alpha: args.rrc_alpha,
            filter_span_symbols: 6,
        }
    };

    let config = PskConfig {
        baud_rate: args.baud_rate,
        sample_rate: args.sample_rate,
        mode,
        filter,
        center_freq_hz: args.center_freq_hz,
    };

    let iq = if let Some(hex) = args.hex_data {
        let clean = hex.trim_start_matches("0x").replace(" ", "");
        let bytes: Vec<u8> = (0..clean.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&clean[i..i + 2], 16).unwrap_or(0))
            .collect();
        match mode {
            PskMode::Bpsk => modulate_bpsk_bytes(&bytes, &config),
            PskMode::Qpsk => modulate_qpsk_bytes(&bytes, &config),
        }
    } else if let Some(txt) = args.text_data {
        match mode {
            PskMode::Bpsk => modulate_bpsk_bytes(txt.as_bytes(), &config),
            PskMode::Qpsk => modulate_qpsk_bytes(txt.as_bytes(), &config),
        }
    } else {
        let bits = vec![1, 0, 1, 0, 1, 0, 1, 0];
        match mode {
            PskMode::Bpsk => modulate_bpsk(&bits, &config),
            PskMode::Qpsk => modulate_qpsk(&bits, &config),
        }
    };

    if args.output.extension().map_or(false, |ext| ext == "wav") {
        write_iq_wav(&args.output, &iq, args.sample_rate)?;
    } else {
        write_iq_raw_f32(&args.output, &iq)?;
    }
    println!("Wrote {} PSK IQ samples to {:?}", iq.len(), args.output);

    Ok(())
}
