include!("build/lib.rs");
fn main() {
    for amount in 0..=255u64 {
        for first in 0..=amount {
            let (left,right) = split(amount, first);
            assert_eq!(left,first);
            assert_eq!(right,remaining(amount,first));
            assert_eq!(transfer(amount,0,first),(right,left));
            assert_eq!(transfer(amount,u64::MAX-first,first),(right,u64::MAX));
        }
    }
    assert_eq!(split(u64::MAX,0),(0,u64::MAX));
    assert_eq!(transfer(u64::MAX,0,u64::MAX),(0,u64::MAX));
}
