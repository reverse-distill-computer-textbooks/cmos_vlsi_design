fn ids(vgs: f64,vds: f64,vt: f64,beta: f64) -> f64 {
    let ov = (vgs-vt).max(0.0);
    let v = vds.min(ov);
    beta*(ov*v-v*v/2.0)
}
fn main() {
    assert_eq!(ids(0.2,0.9,0.3,2.0),0.0);
    assert!((ids(0.9,0.6,0.3,2.0)-0.36).abs()<1e-12);
    assert!((ids(0.9,0.8,0.3,2.0)-0.36).abs()<1e-12);
    assert!(ids(0.9,0.2,0.3,2.0)<0.36);
    println!("Ideal current rises and saturates at {:.3}",ids(0.9,0.8,0.3,2.0));
}
