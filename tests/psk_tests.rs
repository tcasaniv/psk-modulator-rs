use psk_modulator::*;

#[test]
fn test_bpsk_constellation_mapping() {
    let bits = vec![1, 0, 1, 1];
    let symbols = map_bits_to_bpsk(&bits);
    assert_eq!(symbols.len(), 4);
    assert_eq!(symbols[0], (1.0, 0.0));
    assert_eq!(symbols[1], (-1.0, 0.0));
    assert_eq!(symbols[2], (1.0, 0.0));
    assert_eq!(symbols[3], (1.0, 0.0));
}

#[test]
fn test_qpsk_constellation_mapping() {
    let bits = vec![0, 0, 0, 1, 1, 1, 1, 0];
    let symbols = map_bits_to_qpsk(&bits);
    assert_eq!(symbols.len(), 4);

    let inv_sqrt2 = std::f32::consts::FRAC_1_SQRT_2;
    assert!((symbols[0].0 - inv_sqrt2).abs() < 1e-5 && (symbols[0].1 - inv_sqrt2).abs() < 1e-5);
    assert!((symbols[1].0 - (-inv_sqrt2)).abs() < 1e-5 && (symbols[1].1 - inv_sqrt2).abs() < 1e-5);
    assert!((symbols[2].0 - (-inv_sqrt2)).abs() < 1e-5 && (symbols[2].1 - (-inv_sqrt2)).abs() < 1e-5);
    assert!((symbols[3].0 - inv_sqrt2).abs() < 1e-5 && (symbols[3].1 - (-inv_sqrt2)).abs() < 1e-5);
}

#[test]
fn test_rrc_filter_design() {
    let taps = design_rrc_filter(8, 0.35, 6);
    assert_eq!(taps.len(), 6 * 8 + 1);
    let energy: f32 = taps.iter().map(|&x| x * x).sum();
    assert!((energy - 1.0).abs() < 1e-4);
}

#[test]
fn test_bpsk_rrc_modulation_length() {
    let bits = vec![1, 0, 1, 0];
    let config = PskConfig {
        baud_rate: 1000.0,
        sample_rate: 8000, // 8 sps
        mode: PskMode::Bpsk,
        filter: PulseShapingFilter::RootRaisedCosine {
            alpha: 0.35,
            filter_span_symbols: 4,
        },
        center_freq_hz: 0.0,
    };
    let iq = modulate_bpsk(&bits, &config);
    // 4 symbols * 8 sps = 32 samples
    assert_eq!(iq.len(), 32);
}
