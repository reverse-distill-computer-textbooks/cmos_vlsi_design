fn total(initial: u64,unit: u64,n: u64) -> u64 { initial+unit*n }
fn main() {
    assert!(total(1000,4,1000)<total(6000,2,1000));
    assert_eq!(total(1000,4,2500),total(6000,2,2500));
    assert!(total(1000,4,5000)>total(6000,2,5000));
    println!("Break-even volume in the illustrative cost model: 2500");
}
