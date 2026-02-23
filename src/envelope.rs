use rust_hdl::prelude::*;

/// Envelope generator (AY-3-8910 style, 16 amplitude levels)
///
/// Shape register: CONT(3) | ATT(2) | ALT(1) | HOLD(0)
///
/// All 16 shapes (matching AY-3-8910 datasheet):
///   0x00-0x03: \___   (decay, then 0)
///   0x04-0x07: /___   (attack, then 0)
///   0x08:      \\\\   (continuous sawtooth down)
///   0x09:      \___   (decay, hold at 0)
///   0x0A:      \/\/   (triangle down-up)
///   0x0B:      \‾‾‾   (decay, hold at 15)
///   0x0C:      ////   (continuous sawtooth up)
///   0x0D:      /‾‾‾   (attack, hold at 15)
///   0x0E:      /\/\   (triangle up-down)
///   0x0F:      /___   (attack, hold at 0)
#[derive(LogicBlock, Default)]
pub struct EnvelopeGen {
    pub clock: Signal<In, Clock>,
    pub period: Signal<In, Bits<16>>,
    pub shape: Signal<In, Bits<4>>,
    pub trigger: Signal<In, Bit>,
    pub amplitude: Signal<Out, Bits<4>>,

    div_counter: DFF<Bits<16>>,
    step: DFF<Bits<5>>,
    holding: DFF<Bit>,
    env_tick: Signal<Local, Bit>,
    att: Signal<Local, Bit>,
    alt: Signal<Local, Bit>,
    hold_bit: Signal<Local, Bit>,
    cont: Signal<Local, Bit>,
    in_second: Signal<Local, Bit>,
    half_step: Signal<Local, Bits<4>>,
    ramp_up: Signal<Local, Bits<4>>,
    ramp_down: Signal<Local, Bits<4>>,
    first_up: Signal<Local, Bit>,
    hold_val_high: Signal<Local, Bit>,
}

impl Logic for EnvelopeGen {
    #[hdl_gen]
    fn update(&mut self) {
        dff_setup!(self, clock, div_counter, step, holding);

        self.div_counter.d.next = self.div_counter.q.val();
        self.step.d.next = self.step.q.val();
        self.holding.d.next = self.holding.q.val();
        self.env_tick.next = false;

        // Clock divider for envelope rate
        if self.div_counter.q.val() >= self.period.val() {
            self.div_counter.d.next = 0_u64.into();
            self.env_tick.next = true;
        } else {
            self.div_counter.d.next = self.div_counter.q.val() + 1_u64;
        }

        // FIX BUG4: Trigger AFTER divider so it takes absolute priority.
        // Trigger restarts envelope and suppresses any env_tick this cycle.
        if self.trigger.val() {
            self.div_counter.d.next = 0_u64.into();
            self.step.d.next = 0_u64.into();
            self.holding.d.next = false;
            self.env_tick.next = false;
        }

        // Advance step on each envelope tick (unless holding or triggered)
        if self.env_tick.val() & !self.holding.q.val() {
            if self.step.q.val() < 31_u64 {
                self.step.d.next = self.step.q.val() + 1_u64;
            } else {
                // FIX BUG2: Only loop when CONT=1 AND HOLD=0
                if self.shape.val().get_bit(3) & !self.shape.val().get_bit(0) {
                    self.step.d.next = 0_u64.into();
                } else {
                    self.holding.d.next = true;
                }
            }
        }

        // Decode shape bits
        self.cont.next = self.shape.val().get_bit(3);
        self.att.next = self.shape.val().get_bit(2);
        self.alt.next = self.shape.val().get_bit(1);
        self.hold_bit.next = self.shape.val().get_bit(0);
        self.in_second.next = self.step.q.val().get_bit(4);
        self.half_step.next = self.step.q.val().get_bits::<4>(0);
        self.ramp_up.next = self.half_step.val();
        self.ramp_down.next = 15_u64 - self.half_step.val();
        self.first_up.next = self.att.val();
        // FIX BUG3: Hold value determined by ATT ^ ALT, not ATT alone
        self.hold_val_high.next = self.att.val() ^ self.alt.val();

        // Default
        self.amplitude.next = 0_u64.into();

        if !self.in_second.val() {
            // First half (steps 0..15): initial ramp direction
            if self.first_up.val() {
                self.amplitude.next = self.ramp_up.val();
            } else {
                self.amplitude.next = self.ramp_down.val();
            }
        } else {
            // Second half (steps 16..31)
            if !self.cont.val() {
                // CONT=0: output 0
                self.amplitude.next = 0_u64.into();
            } else if self.hold_bit.val() {
                // CONT=1, HOLD=1: hold at value determined by ATT^ALT
                if self.hold_val_high.val() {
                    self.amplitude.next = 15_u64.into();
                } else {
                    self.amplitude.next = 0_u64.into();
                }
            } else if self.att.val() ^ self.alt.val() {
                // CONT=1, HOLD=0: alternating/repeating ramp
                self.amplitude.next = self.ramp_up.val();
            } else {
                self.amplitude.next = self.ramp_down.val();
            }
        }
    }
}
