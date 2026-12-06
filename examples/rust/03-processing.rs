fn yield_fraction(area: f64,density: f64) -> f64 { (-area*density).exp() }
fn main() {
    let y = yield_fraction(1.0,0.4);
    let twice = yield_fraction(2.0,0.4);
    assert_eq!(yield_fraction(1.0,0.0),1.0);
    assert!((twice-y*y).abs()<1e-12 && twice<y);
    println!("Modeled yields: {y:.3}, {twice:.3}");
}
