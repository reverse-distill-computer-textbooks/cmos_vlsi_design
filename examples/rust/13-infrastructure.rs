fn budget(v: f64,i: f64,r: f64,ambient: f64,p: f64,theta: f64) -> (f64,f64) {
    (v-i*r,ambient+p*theta)
}
fn main() {
    let (v,t)=budget(1.0,2.0,0.025,25.0,2.0,25.0);
    let (vv,tt)=budget(1.0,2.0,0.0125,25.0,2.0,25.0);
    assert!((v-0.95).abs()<1e-12 && t==75.0);
    assert!(vv>v && t==tt);
    println!("Steady-state supply {v:.3} V and junction {t} °C");
}
