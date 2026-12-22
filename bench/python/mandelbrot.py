"""Fixed-point Mandelbrot (Q12), mirroring kf/mandelbrot.kf. Pass --par for two processes."""
import sys

SIZE = 800
MAXIT = 600


def muldiv(a, b, c):
    p = a * b
    return p // c if p >= 0 else -(-p // c)  # truncate toward zero, as kforth and Rust do


def pixel(cx, cy):
    zr = zi = n = 0
    while n < MAXIT and muldiv(zr, zr, 4096) + muldiv(zi, zi, 4096) <= 16384:
        n += 1
        r = muldiv(zr, zr, 4096) - muldiv(zi, zi, 4096) + cx
        zi = muldiv(zr, zi, 2048) + cy
        zr = r
    return n


def band(k):
    total = 0
    for y in range(k, SIZE, 2):
        cy = muldiv(y, 10240, SIZE) - 5120
        for x in range(SIZE):
            total += pixel(muldiv(x, 10240, SIZE) - 8192, cy)
    return total


if __name__ == "__main__":
    if "--par" in sys.argv:
        from multiprocessing import Pool

        with Pool(2) as pool:
            print(sum(pool.map(band, [0, 1])))
    else:
        print(band(0) + band(1))
