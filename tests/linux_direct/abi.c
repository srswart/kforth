#include "runtime.h"
#include <string.h>

extern int32_t kf_entry_v1(struct context *, const int32_t *, int32_t *, uint32_t);
static kf_word const entry = kf_entry_v1;

int main(int argc, char **argv) {
    struct context ctx = {0};
    int32_t result = -12345, input = 0;
    kf_init(&ctx);
    kf_begin(&ctx, false, false);
    int32_t status = entry(&ctx, &input, &result, 10);
    if (argc == 2 && strcmp(argv[1], "wrong-status") == 0) status = result;
    kf_state_delete_v1(ctx.state);
    return status != 0 || result != 49;
}
