# psk-modulator (Español)

[![Crates.io](https://img.shields.io/crates/v/psk-modulator.svg)](https://crates.io/crates/psk-modulator)
[![Documentation](https://docs.rs/psk-modulator/badge.svg)](https://docs.rs/psk-modulator)
[![Licencia: GPL-3.0](https://img.shields.io/badge/License-GPL--3.0-blue.svg)](LICENSE)

Modulador digital en banda base I/Q para Modulación por Desplazamiento de Fase (BPSK, QPSK) con filtro conformado de pulso Raíz de Coseno Alzado (RRC) en Rust para Radio Definida por Software (SDR).

## Características
- **Esquemas:** BPSK antipodal ($0^\circ, 180^\circ$) y QPSK de 4 fases con codificación Gray.
- **Conformado de Pulso:** Filtro FIR Root-Raised Cosine (RRC) configurable con factor de exceso de ancho de banda ($\alpha$) y longitud de símbolos.
- **CLI:** Herramienta de línea de comandos `psk-cli`.
- **WebAssembly:** Soporte nativo para `wasm32-unknown-unknown`.

## Licencia
GPL-3.0-or-later. Desarrollado como parte de [Signals SDR](https://github.com/tcasaniv/signals-sdr).
