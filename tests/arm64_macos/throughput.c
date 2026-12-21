#include <stdlib.h>
#include <time.h>

static uint64_t now_ns(void) {
    struct timespec t;
    if (clock_gettime(CLOCK_MONOTONIC, &t)) abort();
    return (uint64_t)t.tv_sec * 1000000000 + t.tv_nsec;
}

int main(int argc, char **argv) {
    if (argc != 2) return 2;
    unsigned batches = (unsigned)strtoul(argv[1], NULL, 10);
    if (kf_batch() || fflush(stdout)) return 1;
    uint64_t start = now_ns();
    for (unsigned i = 0; i < batches; ++i) {
        if (kf_batch() || fflush(stdout)) return 1;
    }
    fprintf(stderr, "%llu\n", (unsigned long long)(now_ns() - start));
    return 0;
}
