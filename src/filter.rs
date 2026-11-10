use std::f32::consts::PI;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PulseShapingFilter {
    None,
    RootRaisedCosine {
        alpha: f32, // Factor de roll-off (típicamente 0.35 a 0.5)
        filter_span_symbols: usize, // Típicamente 4 a 8 símbolos
    },
}

/// Diseña los coeficientes de un filtro FIR Root-Raised Cosine (RRC)
pub fn design_rrc_filter(sps: usize, alpha: f32, span_symbols: usize) -> Vec<f32> {
    let num_taps = span_symbols * sps + 1;
    let mut taps = Vec::with_capacity(num_taps);
    let half = (num_taps / 2) as i32;

    for i in -half..=half {
        let t = (i as f32) / (sps as f32);

        let val = if t == 0.0 {
            1.0 - alpha + (4.0 * alpha / PI)
        } else if alpha != 0.0 && (4.0 * alpha * t).abs() == 1.0 {
            (alpha / (2.0f32.sqrt())) * (
                (1.0 + 2.0 / PI) * (PI / (4.0 * alpha)).sin() +
                (1.0 - 2.0 / PI) * (PI / (4.0 * alpha)).cos()
            )
        } else {
            let num = (PI * t * (1.0 - alpha)).sin() + 4.0 * alpha * t * (PI * t * (1.0 + alpha)).cos();
            let den = PI * t * (1.0 - (4.0 * alpha * t) * (4.0 * alpha * t));
            num / den
        };
        taps.push(val);
    }

    // Normalizar energía
    let energy: f32 = taps.iter().map(|&x| x * x).sum();
    let norm = energy.sqrt();
    if norm > 1e-6 {
        for tap in &mut taps {
            *tap /= norm;
        }
    }

    taps
}

/// Aplica sobremuestreo y filtrado RRC a una secuencia de símbolos (I, Q)
pub fn filter_symbols_rrc(
    symbols: &[(f32, f32)],
    sps: usize,
    alpha: f32,
    span_symbols: usize,
) -> Vec<(f32, f32)> {
    let taps = design_rrc_filter(sps, alpha, span_symbols);
    let num_symbols = symbols.len();
    let total_samples = num_symbols * sps;

    // Sobremuestreo con ceros (Upsampling)
    let mut upsampled_i = vec![0.0f32; total_samples];
    let mut upsampled_q = vec![0.0f32; total_samples];
    for (idx, &(i, q)) in symbols.iter().enumerate() {
        upsampled_i[idx * sps] = i;
        upsampled_q[idx * sps] = q;
    }

    // Convolución FIR directa
    let half_taps = taps.len() / 2;
    let mut out = Vec::with_capacity(total_samples);

    for n in 0..total_samples {
        let mut sum_i = 0.0f32;
        let mut sum_q = 0.0f32;

        for (k, &tap) in taps.iter().enumerate() {
            let sample_idx = n as isize + half_taps as isize - k as isize;
            if sample_idx >= 0 && (sample_idx as usize) < total_samples {
                let idx = sample_idx as usize;
                sum_i += tap * upsampled_i[idx];
                sum_q += tap * upsampled_q[idx];
            }
        }
        out.push((sum_i, sum_q));
    }

    out
}
