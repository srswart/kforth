// 100 million xorshift32 steps, mirroring kf/xorshift.kf.
fn main() {
    let rounds: i32 = std::hint::black_box(100_000_000);
    let mut x: u32 = 2463534242;
    let mut sum = 0u32;
    for _ in 0..rounds {
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        sum = sum.wrapping_add(x);
    }
    println!("{}", sum as i32);
}
