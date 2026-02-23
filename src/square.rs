use rust_hdl::prelude::*;

#[derive(LogicBlock, Default)]
pub struct SquareOsc {
    pub clock: Signal<In, Clock>,
    pub period: Signal<In, Bits<12>>,
    pub out: Signal<Out, Bit>,

    counter: DFF<Bits<12>>,
    toggle: DFF<Bit>,
}

impl Logic for SquareOsc {
    #[hdl_gen]
    fn update(&mut self) {
        dff_setup!(self, clock, counter, toggle);

        self.counter.d.next = self.counter.q.val();
        self.toggle.d.next = self.toggle.q.val();

        if self.period.val() == 0_u64 {
            self.counter.d.next = 0_u64.into();
            self.toggle.d.next = true;
        } else if self.counter.q.val() >= self.period.val() {
            self.counter.d.next = 0_u64.into();
            self.toggle.d.next = !self.toggle.q.val();
        } else {
            self.counter.d.next = self.counter.q.val() + 1_u64;
        }

        self.out.next = self.toggle.q.val();
    }
}
