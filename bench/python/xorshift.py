"""100 million xorshift32 steps, mirroring kf/xorshift.kf."""
M = 0xFFFFFFFF


def main():
    x = 2463534242
    total = 0
    for _ in range(100_000_000):
        x ^= (x << 13) & M
        x ^= x >> 17
        x ^= (x << 5) & M
        total += x
    total &= M
    print(total - (1 << 32) if total >= 1 << 31 else total)


main()
