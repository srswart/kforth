"""Sieve below one million, repeated 30 times, mirroring kf/sieve.kf loop for loop."""
LIMIT = 1_000_000
REPS = 30


def main():
    flags = bytearray(LIMIT)
    total = 0
    for _ in range(REPS):
        for i in range(LIMIT):
            flags[i] = 0
        i = 2
        while i * i < LIMIT:
            if flags[i] == 0:
                j = i * i
                while j < LIMIT:
                    flags[j] = 1
                    j += i
            i += 1
        for i in range(2, LIMIT):
            if flags[i] == 0:
                total += 1
    print(total)


main()
