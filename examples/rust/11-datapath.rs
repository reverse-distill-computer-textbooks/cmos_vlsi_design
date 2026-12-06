fn prefix_add(a: u8,b: u8) -> u8 {
    let mut p:[bool;4]=std::array::from_fn(|i| (a^b)&(1<<i)!=0);
    let mut g:[bool;4]=std::array::from_fn(|i| (a&b)&(1<<i)!=0);
    let original=p;
    for d in [1,2] {
        let (old,pr)=(g,p);
        for i in d..4 {
            g[i]=old[i] || (pr[i] && old[i-d]);
            p[i]=pr[i] && pr[i-d];
        }
    }
    let carries=[false,g[0],g[1],g[2]];
    let mut sum=u8::from(g[3])<<4;
    for i in 0..4 { sum|=u8::from(original[i]^carries[i])<<i; }
    sum
}
fn main() {
    for a in 0..16 { for b in 0..16 { assert_eq!(prefix_add(a,b),a+b); } }
    println!("Verified all 256 four-bit operand pairs, including carry-out.");
}
