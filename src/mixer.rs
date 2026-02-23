use rust_hdl::prelude::*;

/// Channel mixer: combines tone/noise gating with volume.
///
/// Gating: output = (tone_in | !tone_en) & (noise_in | !noise_en)
/// Enable bits are active-high (internally inverted to match AY behavior).
/// Volume: either fixed 4-bit or envelope 4-bit, scaled to 8-bit output.
#[derive(LogicBlock, Default)]
pub struct ChannelMixer {
    pub tone_in: Signal<In, Bit>,
    pub noise_in: Signal<In, Bit>,
    pub tone_enable: Signal<In, Bit>,
    pub noise_enable: Signal<In, Bit>,
    pub env_mode: Signal<In, Bit>,
    pub fixed_vol: Signal<In, Bits<4>>,
    pub env_amplitude: Signal<In, Bits<4>>,
    pub out: Signal<Out, Bits<8>>,

    tone_pass: Signal<Local, Bit>,
    noise_pass: Signal<Local, Bit>,
    gate: Signal<Local, Bit>,
    vol: Signal<Local, Bits<4>>,
    vol_wide: Signal<Local, Bits<8>>,
}

impl Logic for ChannelMixer {
    #[hdl_gen]
    fn update(&mut self) {
        self.tone_pass.next = self.tone_in.val() | !self.tone_enable.val();
        self.noise_pass.next = self.noise_in.val() | !self.noise_enable.val();
        self.gate.next = self.tone_pass.val() & self.noise_pass.val();

        if self.env_mode.val() {
            self.vol.next = self.env_amplitude.val();
        } else {
            self.vol.next = self.fixed_vol.val();
        }

        self.vol_wide.next = bit_cast::<8, 4>(self.vol.val());

        if self.gate.val() {
            // vol * 17: maps 0..15 → 0..255
            self.out.next = (self.vol_wide.val() << 4) | self.vol_wide.val();
        } else {
            self.out.next = 0_u64.into();
        }
    }
}
