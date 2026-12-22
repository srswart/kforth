"""Sum of gcd(i, j) for 1 <= i, j <= 4000, mirroring kf/gcdsum.kf."""
LIMIT = 4000


def gcd(a, b):
    while b:
        a, b = b, a % b
    return a


def main():
    total = 0
    for i in range(1, LIMIT + 1):
        for j in range(1, LIMIT + 1):
            total += gcd(j, i)
    print(total)


main()
