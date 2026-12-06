fn path_sigma(n: f64,shared: f64,local: f64) -> f64 {
    ((n*shared).powi(2)+n*local.powi(2)).sqrt()
}
fn main() {
    assert_eq!(path_sigma(4.0,0.0,2.0),4.0);
    assert_eq!(path_sigma(4.0,2.0,0.0),8.0);
    assert!(path_sigma(4.0,2.0,2.0)>8.0);
    println!("One correlated, one independent component: {} ps",path_sigma(4.0,2.0,2.0));
}
