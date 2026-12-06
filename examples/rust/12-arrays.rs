struct Ring { slots: Vec<i32>, head: usize,size: usize }
impl Ring {
    fn new(n: usize) -> Self {
        assert!(n>0);
        Self{slots:vec![0;n],head:0,size:0}
    }
    fn push(&mut self,x: i32) -> bool {
        let n=self.slots.len();
        if self.size==n { return false; }
        self.slots[(self.head+self.size)%n]=x;
        self.size+=1;
        true
    }
    fn pop(&mut self) -> Option<i32> {
        if self.size==0 { return None; }
        let out=self.slots[self.head];
        self.head=(self.head+1)%self.slots.len();
        self.size-=1;
        Some(out)
    }
}
fn main() {
    let mut q=Ring::new(2);
    assert_eq!(q.pop(),None);
    assert!(q.push(1) && q.push(2) && !q.push(3));
    assert_eq!(q.pop(),Some(1));
    assert!(q.push(3));
    assert_eq!([q.pop(),q.pop(),q.pop()],[Some(2),Some(3),None]);
    println!("Capacity, wraparound and arrival-order delivery verified.");
}
