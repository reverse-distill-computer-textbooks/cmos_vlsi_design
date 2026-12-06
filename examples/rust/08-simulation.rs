fn euler(steps: u32) -> f64 {
    let mut v = 0.0;
    for _ in 0..steps { v += (1.0-v)/f64::from(steps); }
    v
}
fn main() {
    let exact=1.0-(-1.0_f64).exp();
    assert!((euler(64)-exact).abs() < (euler(16)-exact).abs());
    assert!((euler(128)-exact).abs()<0.002);
    println!("Euler versus exact: {} {exact}",euler(128));
}
