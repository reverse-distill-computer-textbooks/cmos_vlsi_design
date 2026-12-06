fn energy(bits: &[u8],capacitance: f64,voltage: f64) -> f64 {
    let charges=bits.windows(2).filter(|p| p[0]==0 && p[1]==1).count();
    charges as f64*capacitance*voltage*voltage
}
fn main() {
    let trace=[0,1,1,0,1,0];
    let e=energy(&trace,1e-15,1.0);
    assert_eq!(e,2e-15);
    assert_eq!(energy(&[1,1,1],1e-15,1.0),0.0);
    assert!((energy(&trace,1e-15,0.8)/e-0.64).abs()<1e-12);
    println!("Charging-only energy (fJ): {}",e/1e-15);
}
