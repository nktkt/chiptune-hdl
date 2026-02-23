use rust_hdl::prelude::*;

/// Noise generator using 17-bit LFSR (AY-3-8910 compatible)
///
/// Taps at bits 0 and 3 (XOR feedback).
/// The `period` register controls noise frequency division.
/// Period=0 is treated as valid (clocks every cycle, same as period=0 on AY).
#[derive(LogicBlock, Default)]
pub struct NoiseGen {
    pub clock: Signal<In, Clock>,
    pub period: Signal<In, Bits<5>>,
    pub out: Signal<Out, Bit>,

    counter: DFF<Bits<5>>,
    lfsr: DFF<Bits<17>>,
    bit0: Signal<Local, Bit>,
    bit3: Signal<Local, Bit>,
    feedback: Signal<Local, Bit>,
    shifted: Signal<Local, Bits<17>>,
}

impl Logic for NoiseGen {
    #[hdl_gen]
    fn update(&mut self) {
        dff_setup!(self, clock, counter, lfsr);

        self.counter.d.next = self.counter.q.val();
        self.lfsr.d.next = self.lfsr.q.val();
        self.bit0.next = self.lfsr.q.val().get_bit(0);
        self.bit3.next = self.lfsr.q.val().get_bit(3);
        self.feedback.next = self.bit0.val() ^ self.bit3.val();
        self.shifted.next = self.lfsr.q.val() >> 1;

        // Shift LFSR when counter reaches period
        if self.counter.q.val() >= self.period.val() {
            self.counter.d.next = 0_u64.into();
            if self.feedback.val() {
                self.lfsr.d.next = self.shifted.val() | (1_u64 << 16);
            } else {
                self.lfsr.d.next = self.shifted.val();
            }
        } else {
            self.counter.d.next = self.counter.q.val() + 1_u64;
        }

        // FIX BUG1: LFSR zero-seed AFTER shift logic so initialization wins
        if self.lfsr.q.val() == 0_u64 {
            self.lfsr.d.next = 0x1FFFF_u64.into();
        }

        self.out.next = self.lfsr.q.val().get_bit(0);
    }
}
