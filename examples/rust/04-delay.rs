fn estimate(r: f64,c: f64) -> f64 { std::f64::consts::LN_2*r*c }
fn main() {
    let ps = estimate(2000.0,10e-15)*1e12;
    assert!(13.0<ps && ps<14.0);
    assert!((estimate(4000.0,5e-15)-estimate(2000.0,10e-15)).abs()<1e-22);
    let balanced = 4.0 + 4.0;
    let unbalanced = 2.0 + 8.0;
    assert!(balanced<unbalanced);
    println!("t50 (ps): {ps:.3}");
}
