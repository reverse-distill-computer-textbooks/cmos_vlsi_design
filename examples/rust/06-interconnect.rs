fn elmore(l: f64,r: f64,c: f64) -> f64 { (r*l)*(c*l)/2.0 }
fn main() {
    let a=elmore(100.0,0.1,0.2e-15);
    let b=elmore(200.0,0.1,0.2e-15);
    assert!((b/a-4.0).abs()<1e-12 && (a*1e12-0.1).abs()<1e-12);
    println!("Elmore line estimate (ps): {:.1}, {:.1}",a*1e12,b*1e12);
}
