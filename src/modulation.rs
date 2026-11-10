use crate::constellation::{map_bits_to_bpsk, map_bits_to_qpsk};
use crate::filter::{filter_symbols_rrc, PulseShapingFilter};
use std::f32::consts::PI;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PskMode {
    Bpsk,
    Qpsk,
}

#[derive(Debug, Clone)]
pub struct PskConfig {
    pub baud_rate: f32,
    pub sample_rate: u32,
    pub mode: PskMode,
    pub filter: PulseShapingFilter,
    pub center_freq_hz: f32, // Offset IF en Hz
}

impl Default for PskConfig {
    fn default() -> Self {
        Self {
            baud_rate: 2400.0,
            sample_rate: 48000,
            mode: PskMode::Bpsk,
            filter: PulseShapingFilter::RootRaisedCosine {
                alpha: 0.35,
                filter_span_symbols: 6,
            },
            center_freq_hz: 0.0,
        }
    }
}

pub fn modulate_bpsk(bits: &[u8], config: &PskConfig) -> Vec<(f32, f32)> {
    let symbols = map_bits_to_bpsk(bits);
    process_symbols(&symbols, config)
}

pub fn modulate_bpsk_bytes(bytes: &[u8], config: &PskConfig) -> Vec<(f32, f32)> {
    let mut bits = Vec::with_capacity(bytes.len() * 8);
    for &byte in bytes {
        for bit_idx in (0..8).rev() {
            bits.push((byte >> bit_idx) & 1);
        }
    }
    modulate_bpsk(&bits, config)
}

pub fn modulate_qpsk(bits: &[u8], config: &PskConfig) -> Vec<(f32, f32)> {
    let symbols = map_bits_to_qpsk(bits);
    process_symbols(&symbols, config)
}

pub fn modulate_qpsk_bytes(bytes: &[u8], config: &PskConfig) -> Vec<(f32, f32)> {
    let mut bits = Vec::with_capacity(bytes.len() * 8);
    for &byte in bytes {
        for bit_idx in (0..8).rev() {
            bits.push((byte >> bit_idx) & 1);
        }
    }
    modulate_qpsk(&bits, config)
}

fn process_symbols(symbols: &[(f32, f32)], config: &PskConfig) -> Vec<(f32, f32)> {
    let sps = ((config.sample_rate as f32) / config.baud_rate).round().max(1.0) as usize;

    let mut baseband = match config.filter {
        PulseShapingFilter::None => {
            let mut iq = Vec::with_capacity(symbols.len() * sps);
            for &(i, q) in symbols {
                for _ in 0..sps {
                    iq.push((i, q));
                }
            }
            iq
        }
        PulseShapingFilter::RootRaisedCosine { alpha, filter_span_symbols } => {
            filter_symbols_rrc(symbols, sps, alpha, filter_span_symbols)
        }
    };

    // Aplicar rotación de portadora IF si se requiere
    if config.center_freq_hz.abs() > 1e-4 {
        let phase_inc = 2.0 * PI * config.center_freq_hz / (config.sample_rate as f32);
        for (idx, (i, q)) in baseband.iter_mut().enumerate() {
            let phase = (idx as f32) * phase_inc;
            let cos_p = phase.cos();
            let sin_p = phase.sin();
            let rot_i = *i * cos_p - *q * sin_p;
            let rot_q = *i * sin_p + *q * cos_p;
            *i = rot_i;
            *q = rot_q;
        }
    }

    baseband
}
