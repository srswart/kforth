// Sieve below one million, repeated 30 times, mirroring kf/sieve.kf.
fn main() {
    let limit: usize = std::hint::black_box(1_000_000);
    let reps = 30;
    let mut flags = vec![0u8; limit];
    let mut total = 0i32;
    for _ in 0..reps {
        for f in flags.iter_mut() {
            *f = 0;
        }
        let mut i = 2;
        while i * i < limit {
            if flags[i] == 0 {
                let mut j = i * i;
                while j < limit {
                    flags[j] = 1;
                    j += i;
                }
            }
            i += 1;
        }
        for i in 2..limit {
            if flags[i] == 0 {
                total += 1;
            }
        }
    }
    println!("{total}");
}
