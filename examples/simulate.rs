use rust_hdl::prelude::*;
use chiptune_hdl::chiptune::ChiptuneCore;

/// Full chiptune simulation — 3-channel musical phrase
///
///   Ch.A: Melody (square, envelope-controlled)
///   Ch.B: Bass (square, fixed volume)
///   Ch.C: Percussion (noise + tone)
///
/// Clock: 1.79 MHz (AY-3-8910 standard), ~40ms total → manageable VCD
/// Output: chiptune_sim.vcd
fn main() {
    let mut uut = ChiptuneCore::default();
    uut.connect_all();

    const CLK_HZ: u64 = 1_789_772;
    const CYCLE: u64 = 1_000_000_000_000 / CLK_HZ; // ~559 ps
    const US: u64 = 1_000_000; // 1 μs in ps

    // AY tone periods for notes at 1.79 MHz: period = Fclk / (16 * Fnote)
    const C4: u64 = 427;
    const D4: u64 = 380;
    const E4: u64 = 339;
    const G4: u64 = 285;
    const A4: u64 = 254;
    const C3: u64 = 854;
    const E3: u64 = 678;
    const G3: u64 = 570;

    // 8 notes × 5ms = 40ms total (~71,600 cycles)
    let melody   = [C4, E4, G4, A4, G4, E4, D4, C4];
    let bass     = [C3, C3, E3, E3, G3, G3, C3, C3];
    let env_sh   = [0b1100_u64, 0b1110, 0b1000, 0b1010,
                    0b1100,     0b1110, 0b1000, 0b1010];
    const NOTE_US: u64 = 5_000; // 5 ms per note

    let mut sim = simple_sim!(ChiptuneCore, clock, CLK_HZ, ep, {
        let mut x = ep.init()?;

        // --- Ch.A: melody + envelope ---
        x.tone_en_a.next = true;
        x.noise_en_a.next = false;
        x.env_mode_a.next = true;
        x.env_period.next = 800_u64.into();

        // --- Ch.B: bass, fixed vol ---
        x.tone_en_b.next = true;
        x.noise_en_b.next = false;
        x.env_mode_b.next = false;
        x.fixed_vol_b.next = 10_u64.into();

        // --- Ch.C: off initially ---
        x.tone_en_c.next = false;
        x.noise_en_c.next = false;
        x.env_mode_c.next = false;
        x.fixed_vol_c.next = 0_u64.into();
        x.noise_period.next = 7_u64.into();

        x = ep.wait(5 * CYCLE, x)?;

        // === 8 notes ===
        for i in 0..8_usize {
            // Melody & bass
            x.tone_period_a.next = melody[i].into();
            x.tone_period_b.next = bass[i].into();

            // Envelope trigger
            x.env_shape.next = env_sh[i].into();
            x.env_trigger.next = true;
            x = ep.wait(CYCLE, x)?;
            x.env_trigger.next = false;

            // Percussion on even beats
            if i % 2 == 0 {
                x.noise_en_c.next = true;
                x.tone_en_c.next = (i % 4 == 0);  // tone+noise on beat 0,4
                x.tone_period_c.next = 80_u64.into();
                x.fixed_vol_c.next = 15_u64.into();
            }

            // Play first 60% of note
            x = ep.wait(NOTE_US * US * 6 / 10, x)?;

            // Percussion decay
            x.fixed_vol_c.next = 2_u64.into();
            x = ep.wait(NOTE_US * US * 2 / 10, x)?;

            // Percussion off, gap
            x.fixed_vol_c.next = 0_u64.into();
            x.noise_en_c.next = false;
            x.tone_en_c.next = false;
            x = ep.wait(NOTE_US * US * 2 / 10, x)?;
        }

        // === Ending: decay ===
        x.tone_period_a.next = C4.into();
        x.tone_period_b.next = C3.into();
        x.env_shape.next = 0b1001_u64.into(); // \___ decay to hold
        x.env_period.next = 1500_u64.into();
        x.env_trigger.next = true;
        x = ep.wait(CYCLE, x)?;
        x.env_trigger.next = false;
        x.env_mode_b.next = true;
        x = ep.wait(NOTE_US * US * 2, x)?;

        ep.done(x)
    });

    let total_time = (NOTE_US * 10 + 100) * US;

    println!("=== Chiptune HDL Simulation ===");
    println!("  Clock:     {:.3} MHz", CLK_HZ as f64 / 1e6);
    println!("  Duration:  ~{} ms", total_time / (1000 * US));
    println!("  Cycles:    ~{}", total_time / CYCLE);

    sim.run_to_file(Box::new(uut), total_time, "chiptune_sim.vcd").unwrap();

    let size = std::fs::metadata("chiptune_sim.vcd").unwrap().len();
    println!("\n  Output:    chiptune_sim.vcd ({:.1} MB)", size as f64 / 1_048_576.0);

    // Generate Verilog
    let mut uut2 = ChiptuneCore::default();
    uut2.connect_all();
    let verilog = generate_verilog(&uut2);
    std::fs::write("chiptune_core.v", &verilog).unwrap();
    println!("  Verilog:   chiptune_core.v ({} bytes)", verilog.len());
    println!("\n  View: gtkwave chiptune_sim.vcd");
}
