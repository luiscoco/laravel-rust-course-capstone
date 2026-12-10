pub struct Budget {
    remaining: u8,
}
impl Budget {
    pub fn new(steps: u8) -> Self {
        Self { remaining: steps }
    }
    pub fn spend(&mut self) -> bool {
        if self.remaining == 0 {
            return false;
        }
        self.remaining -= 1;
        true
    }
}
#[test]
fn budget_stops() {
    let mut b = Budget::new(1);
    assert!(b.spend());
    assert!(!b.spend());
}
