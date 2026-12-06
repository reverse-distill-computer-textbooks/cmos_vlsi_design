fn nand(a: bool,b: bool) -> bool {
    let up = !a || !b;
    let down = a && b;
    assert_ne!(up,down);
    up
}
fn main() {
    for a in [false,true] {
        for b in [false,true] { assert_eq!(nand(a,b), !(a && b)); }
    }
    println!("All four inputs enable exactly one of the NAND supply paths.");
}
