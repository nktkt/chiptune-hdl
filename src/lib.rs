pub mod chiptune;
pub mod envelope;
pub mod mixer;
pub mod noise;
pub mod square;

#[cfg(test)]
mod tests {
    use rust_hdl::prelude::*;
    use crate::chiptune::ChiptuneCore;

    // 10 MHz clock → period = 100 ns = 100_000 ps
    const CLK_HZ: u64 = 10_000_000;
    const CYCLE: u64 = 100_000;

    #[test]
    fn chiptune_core_synthesizes() {
        let mut uut = ChiptuneCore::default();
        uut.connect_all();
        let vlog = generate_verilog(&uut);
        assert!(!vlog.is_empty(), "Verilog generation should produce output");
        println!("Verilog generated: {} bytes", vlog.len());
    }

    #[test]
    fn square_wave_basic() {
        use crate::square::SquareOsc;
        let mut uut = SquareOsc::default();
        uut.connect_all();
        let mut sim = simple_sim!(SquareOsc, clock, CLK_HZ, ep, {
            let mut x = ep.init()?;

            x.period.next = 4_u64.into();
            x = ep.wait(100 * CYCLE, x)?;

            let mut transitions = 0_u32;
            let mut prev = x.out.val();
            for _ in 0..200 {
                x = ep.wait(CYCLE, x)?;
                let cur = x.out.val();
                if cur != prev {
                    transitions += 1;
                    prev = cur;
                }
            }
            assert!(transitions > 10, "Square wave should oscillate, got {} transitions", transitions);

            ep.done(x)
        });

        sim.run_to_file(Box::new(uut), 500 * CYCLE, "square_wave.vcd").unwrap();
    }

    #[test]
    fn noise_produces_output() {
        use crate::noise::NoiseGen;
        let mut uut = NoiseGen::default();
        uut.connect_all();
        let mut sim = simple_sim!(NoiseGen, clock, CLK_HZ, ep, {
            let mut x = ep.init()?;

            x.period.next = 2_u64.into();
            x = ep.wait(50 * CYCLE, x)?;

            let mut ones = 0_u32;
            let mut zeros = 0_u32;
            for _ in 0..500 {
                x = ep.wait(CYCLE, x)?;
                if x.out.val() {
                    ones += 1;
                } else {
                    zeros += 1;
                }
            }
            assert!(ones > 50, "Noise should produce high bits, got {}", ones);
            assert!(zeros > 50, "Noise should produce low bits, got {}", zeros);

            ep.done(x)
        });

        sim.run_to_file(Box::new(uut), 700 * CYCLE, "noise.vcd").unwrap();
    }

    // BUG1 regression: noise with period=0 must not get stuck
    #[test]
    fn noise_period_zero_not_stuck() {
        use crate::noise::NoiseGen;
        let mut uut = NoiseGen::default();
        uut.connect_all();
        let mut sim = simple_sim!(NoiseGen, clock, CLK_HZ, ep, {
            let mut x = ep.init()?;

            x.period.next = 0_u64.into();
            x = ep.wait(10 * CYCLE, x)?;

            let mut ones = 0_u32;
            let mut zeros = 0_u32;
            for _ in 0..500 {
                x = ep.wait(CYCLE, x)?;
                if x.out.val() {
                    ones += 1;
                } else {
                    zeros += 1;
                }
            }
            // With a working LFSR, both values must appear
            assert!(ones > 30, "period=0: noise should produce highs, got {}", ones);
            assert!(zeros > 30, "period=0: noise should produce lows, got {}", zeros);

            ep.done(x)
        });

        sim.run_to_file(Box::new(uut), 700 * CYCLE, "noise_p0.vcd").unwrap();
    }

    #[test]
    fn envelope_ramp_up() {
        use crate::envelope::EnvelopeGen;
        let mut uut = EnvelopeGen::default();
        uut.connect_all();
        let mut sim = simple_sim!(EnvelopeGen, clock, CLK_HZ, ep, {
            let mut x = ep.init()?;

            // Shape 0x0C = CONT + ATT = continuous sawtooth up ////
            x.shape.next = 0b1100_u64.into();
            x.period.next = 5_u64.into();
            x.trigger.next = true;
            x = ep.wait(CYCLE, x)?;
            x.trigger.next = false;
            x = ep.wait(CYCLE, x)?;

            let mut max_amp: u64 = 0;
            for _ in 0..500 {
                x = ep.wait(CYCLE, x)?;
                let amp: u64 = x.amplitude.val().into();
                if amp > max_amp {
                    max_amp = amp;
                }
            }
            assert!(max_amp >= 14, "Envelope should ramp up to near 15, got {}", max_amp);

            ep.done(x)
        });

        sim.run_to_file(Box::new(uut), 700 * CYCLE, "envelope.vcd").unwrap();
    }

    // BUG2 regression: shape 0x09 (\___) must hold at 0, not loop
    #[test]
    fn envelope_shape_09_hold_at_zero() {
        use crate::envelope::EnvelopeGen;
        let mut uut = EnvelopeGen::default();
        uut.connect_all();
        let mut sim = simple_sim!(EnvelopeGen, clock, CLK_HZ, ep, {
            let mut x = ep.init()?;

            // Shape 0x09 = CONT + HOLD, ATT=0 → \___
            x.shape.next = 0b1001_u64.into();
            x.period.next = 2_u64.into();
            x.trigger.next = true;
            x = ep.wait(CYCLE, x)?;
            x.trigger.next = false;

            // Wait enough cycles for the full 32-step envelope to complete
            // period=2 → 3 clocks per step, 32 steps = 96 clocks
            x = ep.wait(150 * CYCLE, x)?;

            // Now we should be in hold state. Sample for many cycles.
            let mut saw_nonzero = false;
            for _ in 0..200 {
                x = ep.wait(CYCLE, x)?;
                let amp: u64 = x.amplitude.val().into();
                if amp > 0 {
                    saw_nonzero = true;
                }
            }
            assert!(!saw_nonzero, "Shape 0x09: should hold at 0 after ramp, but saw nonzero");

            ep.done(x)
        });

        sim.run_to_file(Box::new(uut), 500 * CYCLE, "env_09.vcd").unwrap();
    }

    // BUG3 regression: shape 0x0B (\‾‾‾) must hold at 15
    #[test]
    fn envelope_shape_0b_hold_at_max() {
        use crate::envelope::EnvelopeGen;
        let mut uut = EnvelopeGen::default();
        uut.connect_all();
        let mut sim = simple_sim!(EnvelopeGen, clock, CLK_HZ, ep, {
            let mut x = ep.init()?;

            // Shape 0x0B = CONT + ALT + HOLD, ATT=0 → \‾‾‾
            x.shape.next = 0b1011_u64.into();
            x.period.next = 2_u64.into();
            x.trigger.next = true;
            x = ep.wait(CYCLE, x)?;
            x.trigger.next = false;

            // Wait for envelope to complete
            x = ep.wait(150 * CYCLE, x)?;

            // Should be holding at 15
            let mut all_max = true;
            for _ in 0..100 {
                x = ep.wait(CYCLE, x)?;
                let amp: u64 = x.amplitude.val().into();
                if amp != 15 {
                    all_max = false;
                }
            }
            assert!(all_max, "Shape 0x0B: should hold at 15 after ramp");

            ep.done(x)
        });

        sim.run_to_file(Box::new(uut), 500 * CYCLE, "env_0b.vcd").unwrap();
    }

    // BUG3 regression: shape 0x0F (/___) must hold at 0
    #[test]
    fn envelope_shape_0f_hold_at_zero() {
        use crate::envelope::EnvelopeGen;
        let mut uut = EnvelopeGen::default();
        uut.connect_all();
        let mut sim = simple_sim!(EnvelopeGen, clock, CLK_HZ, ep, {
            let mut x = ep.init()?;

            // Shape 0x0F = CONT + ATT + ALT + HOLD → /___
            x.shape.next = 0b1111_u64.into();
            x.period.next = 2_u64.into();
            x.trigger.next = true;
            x = ep.wait(CYCLE, x)?;
            x.trigger.next = false;

            x = ep.wait(150 * CYCLE, x)?;

            let mut saw_nonzero = false;
            for _ in 0..100 {
                x = ep.wait(CYCLE, x)?;
                let amp: u64 = x.amplitude.val().into();
                if amp > 0 {
                    saw_nonzero = true;
                }
            }
            assert!(!saw_nonzero, "Shape 0x0F: should hold at 0 after ramp");

            ep.done(x)
        });

        sim.run_to_file(Box::new(uut), 500 * CYCLE, "env_0f.vcd").unwrap();
    }

    // BUG2 regression: shape 0x0D (/‾‾‾) must hold at 15
    #[test]
    fn envelope_shape_0d_hold_at_max() {
        use crate::envelope::EnvelopeGen;
        let mut uut = EnvelopeGen::default();
        uut.connect_all();
        let mut sim = simple_sim!(EnvelopeGen, clock, CLK_HZ, ep, {
            let mut x = ep.init()?;

            // Shape 0x0D = CONT + ATT + HOLD → /‾‾‾
            x.shape.next = 0b1101_u64.into();
            x.period.next = 2_u64.into();
            x.trigger.next = true;
            x = ep.wait(CYCLE, x)?;
            x.trigger.next = false;

            x = ep.wait(150 * CYCLE, x)?;

            let mut all_max = true;
            for _ in 0..100 {
                x = ep.wait(CYCLE, x)?;
                let amp: u64 = x.amplitude.val().into();
                if amp != 15 {
                    all_max = false;
                }
            }
            assert!(all_max, "Shape 0x0D: should hold at 15 after ramp");

            ep.done(x)
        });

        sim.run_to_file(Box::new(uut), 500 * CYCLE, "env_0d.vcd").unwrap();
    }
}
