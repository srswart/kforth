// Sum of gcd(i, j) for 1 <= i, j <= 4000, mirroring kf/gcdsum.kf.
fn gcd(mut a: i32, mut b: i32) -> i32 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

fn main() {
    let limit: i32 = std::hint::black_box(4000);
    let mut sum = 0i32;
    for i in 1..=limit {
        for j in 1..=limit {
            sum = sum.wrapping_add(gcd(j, i));
        }
    }
    println!("{sum}");
}
