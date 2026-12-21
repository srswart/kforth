
fn main() {
    use std::io::Write;
    let batches: u32 = std::env::args().nth(1).unwrap().parse().unwrap();
    let batch = std::hint::black_box(kf_batch as fn());
    batch();
    std::io::stdout().flush().unwrap();
    let start = std::time::Instant::now();
    for _ in 0..batches {
        batch();
        std::io::stdout().flush().unwrap();
    }
    eprintln!("{}", start.elapsed().as_nanos());
}
