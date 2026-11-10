# psk-modulator

[![Crates.io](https://img.shields.io/crates/v/psk-modulator.svg)](https://crates.io/crates/psk-modulator)
[![Documentation](https://docs.rs/psk-modulator/badge.svg)](https://docs.rs/psk-modulator)
[![License: GPL-3.0](https://img.shields.io/badge/License-GPL--3.0-blue.svg)](LICENSE)

High-performance digital Phase Shift Keying (BPSK, QPSK) baseband I/Q modulator with Root-Raised Cosine (RRC) pulse shaping in Rust for Software Defined Radio (SDR).

[Leer en Español](README_es.md)

## Features
- **Schemes:** BPSK (antipodal $\pm 1$) and QPSK (Gray-coded dibits).
- **Pulse Shaping:** Root-Raised Cosine (RRC) FIR filter with customizable roll-off factor ($\alpha \in [0.1, 1.0]$) and symbol span.
- **Inputs:** Bit arrays, byte sequences, or ASCII strings.
- **Outputs:** Analytic complex $(I, Q)$ pairs, WAV I/Q, and raw float32 streams.
- **CLI Tool:** `psk-cli` for generation from terminal.
- **WebAssembly Support:** Compatible with `wasm32-unknown-unknown`.

## CLI Usage

```bash
# Modulate text with QPSK at 2400 baud and RRC filter (alpha=0.35)
psk-cli -m qpsk -b 2400 --alpha 0.35 -t "TEST PACKET" -o qpsk_test.wav

# Modulate BPSK without pulse shaping
psk-cli -m bpsk -b 1200 --no-filter --hex DEAD -o bpsk_raw.wav
```

## License
GPL-3.0-or-later. Part of the [Signals SDR](https://github.com/tcasaniv/signals-sdr) suite.
