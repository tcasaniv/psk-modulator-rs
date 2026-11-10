pub type Symbol = (f32, f32);

/// Mapea bits a símbolos BPSK antipodales:
/// Bit 1 -> +1.0 (Fase 0°)
/// Bit 0 -> -1.0 (Fase 180°)
pub fn map_bits_to_bpsk(bits: &[u8]) -> Vec<Symbol> {
    bits.iter()
        .map(|&b| if b != 0 { (1.0, 0.0) } else { (-1.0, 0.0) })
        .collect()
}

/// Mapea pares de bits (dibits) a constelación QPSK con codificación Gray:
/// 00 -> (+sqrt(2)/2, +sqrt(2)/2)  [Fase 45°]
/// 01 -> (-sqrt(2)/2, +sqrt(2)/2)  [Fase 135°]
/// 11 -> (-sqrt(2)/2, -sqrt(2)/2)  [Fase 225°]
/// 10 -> (+sqrt(2)/2, -sqrt(2)/2)  [Fase 315°]
pub fn map_bits_to_qpsk(bits: &[u8]) -> Vec<Symbol> {
    let inv_sqrt2 = std::f32::consts::FRAC_1_SQRT_2;
    let mut symbols = Vec::with_capacity((bits.len() + 1) / 2);

    for chunk in bits.chunks(2) {
        let b0 = chunk[0] != 0;
        let b1 = if chunk.len() > 1 { chunk[1] != 0 } else { false };

        let (i, q) = match (b0, b1) {
            (false, false) => (inv_sqrt2, inv_sqrt2),
            (false, true) => (-inv_sqrt2, inv_sqrt2),
            (true, true) => (-inv_sqrt2, -inv_sqrt2),
            (true, false) => (inv_sqrt2, -inv_sqrt2),
        };
        symbols.push((i, q));
    }
    symbols
}
