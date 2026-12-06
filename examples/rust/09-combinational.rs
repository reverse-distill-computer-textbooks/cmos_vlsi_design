#[derive(Default)]
struct DynamicNand(Option<bool>);
impl DynamicNand {
    fn precharge(&mut self) { self.0=Some(true); }
    fn evaluate(&mut self,a: bool,b: bool) -> bool {
        let v=self.0.expect("precharge first") && !(a && b);
        self.0=Some(v);
        v
    }
}
fn main() {
    let mut gate=DynamicNand::default();
    gate.precharge();
    assert!(gate.evaluate(false,true));
    assert!(!gate.evaluate(true,true));
    assert!(!gate.evaluate(false,true));
    gate.precharge();
    assert!(gate.evaluate(false,true));
    println!("Discharged dynamic node needs precharge to return high.");
}
