#include "runtime.h"
#include <string.h>

extern int32_t kf_entry_v1(struct context *, const int32_t *, int32_t *, uint32_t);
static kf_word volatile entry = kf_entry_v1;

int main(int argc, char **argv) {
    struct context ctx = {0};
    int32_t result = -12345, input = 0;
    kf_init(&ctx);
    kf_begin(&ctx, false, false);
#if defined(__x86_64__)
    register uintptr_t saved __asm__("r12");
#else
    register uintptr_t saved __asm__("x19");
#endif
    saved = UINT64_C(0x1234567887654321);
    __asm__ volatile("" : "+r"(saved));
    int32_t status = entry(&ctx, &input, &result, 10);
    __asm__ volatile("" : "+r"(saved));
    if (argc == 2 && strcmp(argv[1], "wrong-status") == 0) status = result;
    kf_state_delete_v1(ctx.state);
    return status != 0 || result != 49 || saved != UINT64_C(0x1234567887654321);
}
