fn out(a: bool,b: bool,c: bool,stuck: Option<bool>) -> bool {
    stuck.unwrap_or(!(a && b)) && c
}
fn main() {
    let mut detect=vec![];
    for a in [false,true] {
        for b in [false,true] {
            for c in [false,true] {
                if out(a,b,c,None)!=out(a,b,c,Some(true)) { detect.push((a,b,c)); }
            }
        }
    }
    assert_eq!(detect,vec![(true,true,true)]);
    assert_eq!(out(true,true,false,None),out(true,true,false,Some(true)));
    println!("Stuck-high is excited and observed only at {detect:?}");
}
