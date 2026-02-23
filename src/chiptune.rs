use rust_hdl::prelude::*;

use crate::envelope::EnvelopeGen;
use crate::mixer::ChannelMixer;
use crate::noise::NoiseGen;
use crate::square::SquareOsc;

#[derive(LogicBlock, Default)]
pub struct ChiptuneCore {
    pub clock: Signal<In, Clock>,

    pub tone_period_a: Signal<In, Bits<12>>,
    pub tone_period_b: Signal<In, Bits<12>>,
    pub tone_period_c: Signal<In, Bits<12>>,
    pub noise_period: Signal<In, Bits<5>>,

    pub tone_en_a: Signal<In, Bit>,
    pub tone_en_b: Signal<In, Bit>,
    pub tone_en_c: Signal<In, Bit>,
    pub noise_en_a: Signal<In, Bit>,
    pub noise_en_b: Signal<In, Bit>,
    pub noise_en_c: Signal<In, Bit>,

    pub env_mode_a: Signal<In, Bit>,
    pub env_mode_b: Signal<In, Bit>,
    pub env_mode_c: Signal<In, Bit>,
    pub fixed_vol_a: Signal<In, Bits<4>>,
    pub fixed_vol_b: Signal<In, Bits<4>>,
    pub fixed_vol_c: Signal<In, Bits<4>>,

    pub env_period: Signal<In, Bits<16>>,
    pub env_shape: Signal<In, Bits<4>>,
    pub env_trigger: Signal<In, Bit>,

    pub out_a: Signal<Out, Bits<8>>,
    pub out_b: Signal<Out, Bits<8>>,
    pub out_c: Signal<Out, Bits<8>>,
    pub out_mix: Signal<Out, Bits<10>>,

    sq_a: SquareOsc,
    sq_b: SquareOsc,
    sq_c: SquareOsc,
    noise: NoiseGen,
    envelope: EnvelopeGen,
    mix_a: ChannelMixer,
    mix_b: ChannelMixer,
    mix_c: ChannelMixer,

    a_wide: Signal<Local, Bits<10>>,
    b_wide: Signal<Local, Bits<10>>,
    c_wide: Signal<Local, Bits<10>>,
}

impl Logic for ChiptuneCore {
    #[hdl_gen]
    fn update(&mut self) {
        // Clock
        self.sq_a.clock.next = self.clock.val();
        self.sq_b.clock.next = self.clock.val();
        self.sq_c.clock.next = self.clock.val();
        self.noise.clock.next = self.clock.val();
        self.envelope.clock.next = self.clock.val();
        // Tone periods
        self.sq_a.period.next = self.tone_period_a.val();
        self.sq_b.period.next = self.tone_period_b.val();
        self.sq_c.period.next = self.tone_period_c.val();

        // Noise
        self.noise.period.next = self.noise_period.val();

        // Envelope
        self.envelope.period.next = self.env_period.val();
        self.envelope.shape.next = self.env_shape.val();
        self.envelope.trigger.next = self.env_trigger.val();

        // Channel A
        self.mix_a.tone_in.next = self.sq_a.out.val();
        self.mix_a.noise_in.next = self.noise.out.val();
        self.mix_a.tone_enable.next = self.tone_en_a.val();
        self.mix_a.noise_enable.next = self.noise_en_a.val();
        self.mix_a.env_mode.next = self.env_mode_a.val();
        self.mix_a.fixed_vol.next = self.fixed_vol_a.val();
        self.mix_a.env_amplitude.next = self.envelope.amplitude.val();

        // Channel B
        self.mix_b.tone_in.next = self.sq_b.out.val();
        self.mix_b.noise_in.next = self.noise.out.val();
        self.mix_b.tone_enable.next = self.tone_en_b.val();
        self.mix_b.noise_enable.next = self.noise_en_b.val();
        self.mix_b.env_mode.next = self.env_mode_b.val();
        self.mix_b.fixed_vol.next = self.fixed_vol_b.val();
        self.mix_b.env_amplitude.next = self.envelope.amplitude.val();

        // Channel C
        self.mix_c.tone_in.next = self.sq_c.out.val();
        self.mix_c.noise_in.next = self.noise.out.val();
        self.mix_c.tone_enable.next = self.tone_en_c.val();
        self.mix_c.noise_enable.next = self.noise_en_c.val();
        self.mix_c.env_mode.next = self.env_mode_c.val();
        self.mix_c.fixed_vol.next = self.fixed_vol_c.val();
        self.mix_c.env_amplitude.next = self.envelope.amplitude.val();

        // Outputs
        self.out_a.next = self.mix_a.out.val();
        self.out_b.next = self.mix_b.out.val();
        self.out_c.next = self.mix_c.out.val();

        // Mixed sum
        self.a_wide.next = bit_cast::<10, 8>(self.mix_a.out.val());
        self.b_wide.next = bit_cast::<10, 8>(self.mix_b.out.val());
        self.c_wide.next = bit_cast::<10, 8>(self.mix_c.out.val());
        self.out_mix.next = self.a_wide.val() + self.b_wide.val() + self.c_wide.val();
    }
}
