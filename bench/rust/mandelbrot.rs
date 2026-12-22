// Fixed-point Mandelbrot (Q12), mirroring kf/mandelbrot.kf operation for operation.
const SIZE: i32 = 800;
const MAXIT: i32 = 600;

fn muldiv(a: i32, b: i32, c: i32) -> i32 {
    (a as i64 * b as i64 / c as i64) as i32
}

fn pixel(cx: i32, cy: i32) -> i32 {
    let (mut zr, mut zi, mut n) = (0i32, 0i32, 0i32);
    while n < MAXIT && muldiv(zr, zr, 4096) + muldiv(zi, zi, 4096) <= 16384 {
        n += 1;
        let r = muldiv(zr, zr, 4096) - muldiv(zi, zi, 4096) + cx;
        zi = muldiv(zr, zi, 2048) + cy;
        zr = r;
    }
    n
}

fn coord(v: i32) -> i32 {
    muldiv(v, 10240, SIZE)
}

pub fn band(k: i32) -> i32 {
    let mut sum = 0i32;
    let mut y = k;
    while y < SIZE {
        let cy = coord(y) - 5120;
        for x in 0..SIZE {
            sum = sum.wrapping_add(pixel(coord(x) - 8192, cy));
        }
        y += 2;
    }
    sum
}

fn main() {
    let parallel = std::env::args().any(|a| a == "--par");
    let total = if parallel {
        std::thread::scope(|s| {
            let a = s.spawn(|| band(0));
            let b = s.spawn(|| band(1));
            a.join().unwrap().wrapping_add(b.join().unwrap())
        })
    } else {
        band(std::hint::black_box(0)).wrapping_add(band(std::hint::black_box(1)))
    };
    println!("{total}");
}
