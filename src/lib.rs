pub mod constellation;
pub mod filter;
pub mod modulation;
pub mod output;

pub use constellation::{map_bits_to_bpsk, map_bits_to_qpsk, Symbol};
pub use filter::{design_rrc_filter, filter_symbols_rrc, PulseShapingFilter};
pub use modulation::{
    modulate_bpsk, modulate_bpsk_bytes, modulate_qpsk, modulate_qpsk_bytes, PskConfig, PskMode,
};
pub use output::{write_iq_raw_f32, write_iq_wav};

#[cfg(feature = "wasm")]
use wasm_bindgen::prelude::*;

#[cfg(feature = "wasm")]
#[wasm_bindgen]
pub fn modulate_bpsk_wasm(
    bits: &[u8],
    baud_rate: f32,
    sample_rate: u32,
    rrc_alpha: f32,
) -> Vec<f32> {
    let config = PskConfig {
        baud_rate,
        sample_rate,
        mode: PskMode::Bpsk,
        filter: PulseShapingFilter::RootRaisedCosine {
            alpha: rrc_alpha,
            filter_span_symbols: 6,
        },
        center_freq_hz: 0.0,
    };
    let iq = modulate_bpsk(bits, &config);
    let mut out = Vec::with_capacity(iq.len() * 2);
    for (i, q) in iq {
        out.push(i);
        out.push(q);
    }
    out
}

#[cfg(feature = "wasm")]
#[wasm_bindgen]
pub fn modulate_qpsk_wasm(
    bits: &[u8],
    baud_rate: f32,
    sample_rate: u32,
    rrc_alpha: f32,
) -> Vec<f32> {
    let config = PskConfig {
        baud_rate,
        sample_rate,
        mode: PskMode::Qpsk,
        filter: PulseShapingFilter::RootRaisedCosine {
            alpha: rrc_alpha,
            filter_span_symbols: 6,
        },
        center_freq_hz: 0.0,
    };
    let iq = modulate_qpsk(bits, &config);
    let mut out = Vec::with_capacity(iq.len() * 2);
    for (i, q) in iq {
        out.push(i);
        out.push(q);
    }
    out
}
