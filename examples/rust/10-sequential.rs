fn slack(period: i32,long: [i32;3],short:[i32;3]) -> (i32,i32) {
    (period-long.iter().sum::<i32>(),short[0]+short[1]-short[2])
}
fn main() {
    assert_eq!(slack(500,[80,360,30],[20,10,45]),(30,-15));
    assert_eq!(slack(550,[80,360,30],[20,10,45]),(80,-15));
    assert_eq!(slack(500,[80,375,30],[20,25,45]),(15,0));
    println!("Adding period helps setup, not hold, in the zero-skew model.");
}
