// Command entry for the private generated-word ABI.
#include <stdint.h>
#include <stdio.h>

struct context;
extern int32_t kf_entry_v1(struct context *, const int32_t *, int32_t *, uint32_t);

int main(void) {
    int32_t result = 0;
    if (kf_entry_v1(NULL, NULL, &result, 0)) return 101;
    printf("%d\n", result);
    return 0;
}
