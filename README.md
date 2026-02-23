# chiptune-hdl

A 3-channel chiptune sound generator written in [rust-hdl](https://github.com/samitbasu/rust-hdl), inspired by the **AY-3-8910** and **SID** sound chips.

Synthesizes to Verilog for FPGA deployment and includes a cycle-accurate simulation with VCD waveform output.

## Architecture

```
                   ┌─────────────────────────────────────────────┐
                   │              ChiptuneCore                   │
                   │                                             │
  tone_period_a ──►│  ┌──────────┐                               │
                   │  │ SquareOsc│──┐    ┌────────────┐          │
                   │  │   (A)    │  ├───►│ChannelMixer│──► out_a │
                   │  └──────────┘  │    │    (A)     │          │
                   │                │    └─────┬──────┘          │
  tone_period_b ──►│  ┌──────────┐  │          │                 │
                   │  │ SquareOsc│──┤    ┌─────┴──────┐          │
                   │  │   (B)    │  ├───►│ChannelMixer│──► out_b │
                   │  └──────────┘  │    │    (B)     │          │
                   │                │    └─────┬──────┘          │
  tone_period_c ──►│  ┌──────────┐  │          │           ┌───┐ │
                   │  │ SquareOsc│──┤    ┌─────┴──────┐    │ Σ ├─┼► out_mix
                   │  │   (C)    │  ├───►│ChannelMixer│──►─┤   │ │
                   │  └──────────┘  │    │    (C)     │    └───┘ │
                   │                │    └─────┬──────┘          │
   noise_period ──►│  ┌──────────┐  │          │                 │
                   │  │ NoiseGen │──┘          │                 │
                   │  │(17b LFSR)│             │                 │
                   │  └──────────┘             │                 │
                   │                           │                 │
    env_period ───►│  ┌───────────┐            │                 │
    env_shape ────►│  │EnvelopeGen│────────────┘                 │
    env_trigger ──►│  │ (4b amp)  │                              │
                   │  └───────────┘                              │
                   └─────────────────────────────────────────────┘
```

## Modules

| Module | File | Description |
|--------|------|-------------|
| `SquareOsc` | `src/square.rs` | 12-bit period square wave oscillator |
| `NoiseGen` | `src/noise.rs` | 17-bit LFSR noise generator (XOR taps at bit 0 and 3) |
| `EnvelopeGen` | `src/envelope.rs` | 16-bit period envelope with all 16 AY-3-8910 shapes |
| `ChannelMixer` | `src/mixer.rs` | Per-channel tone/noise gating + volume control (8-bit output) |
| `ChiptuneCore` | `src/chiptune.rs` | Top-level: 3 channels + noise + envelope + mixer |

## Features

- **3 independent square wave channels** — 12-bit tone period (0–4095)
- **Shared noise generator** — 17-bit LFSR with 5-bit period, AY-3-8910 compatible polynomial
- **Shared envelope generator** — 16-bit period, all 16 shape codes (8 distinct waveforms)
- **Per-channel mixer** — independent tone/noise enable, envelope or fixed volume select
- **Outputs** — 8-bit per channel + 10-bit mixed sum
- **Verilog generation** — `generate_verilog()` produces synthesizable Verilog for FPGA targets

### Envelope Shapes

All 16 AY-3-8910 envelope shapes are supported:

```
Shape  Hex   Waveform    Shape  Hex   Waveform
─────  ────  ────────    ─────  ────  ────────
0–3    0x00  \___        8      0x08  \\\\
4–7    0x04  /___        9      0x09  \___
                         10     0x0A  \/\/
                         11     0x0B  \‾‾‾
                         12     0x0C  ////
                         13     0x0D  /‾‾‾
                         14     0x0E  /\/\
                         15     0x0F  /___
```

## Quick Start

```bash
# Run tests (9 tests: synthesis, square, noise, envelope shapes)
cargo test

# Run full simulation (3-channel musical phrase, outputs VCD + Verilog)
cargo run --release --example simulate

# View waveforms
gtkwave chiptune_sim.vcd
```

## Simulation

The included `examples/simulate.rs` plays a short musical phrase:

- **Ch.A** — Melody: C4 → E4 → G4 → A4 → G4 → E4 → D4 → C4 (envelope-controlled)
- **Ch.B** — Bass: root notes (fixed volume)
- **Ch.C** — Percussion: noise + tone hits with volume decay
- **Ending** — `\___` envelope fade-out on all channels

Clock: 1.79 MHz (AY standard) / Duration: ~50 ms / ~89,600 cycles

Generated files:

| File | Description |
|------|-------------|
| `chiptune_sim.vcd` | Full waveform trace (viewable in GTKWave / Surfer) |
| `chiptune_core.v` | Synthesizable Verilog (~870 lines) |

## Tests

```
test chiptune_core_synthesizes     ... ok   # Verilog generation
test square_wave_basic             ... ok   # Square wave oscillation
test noise_produces_output         ... ok   # LFSR randomness
test noise_period_zero_not_stuck   ... ok   # LFSR seed with period=0
test envelope_ramp_up              ... ok   # Sawtooth up (0x0C)
test envelope_shape_09_hold_at_zero ... ok  # \___ hold at 0
test envelope_shape_0b_hold_at_max  ... ok  # \‾‾‾ hold at 15
test envelope_shape_0d_hold_at_max  ... ok  # /‾‾‾ hold at 15
test envelope_shape_0f_hold_at_zero ... ok  # /___ hold at 0
```

## Requirements

- Rust 2021 edition
- [rust-hdl](https://crates.io/crates/rust-hdl) 0.46

## License

MIT
