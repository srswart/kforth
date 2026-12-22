#include "runtime.h"
#include <stdio.h>
extern int32_t kf_entry_v1(struct context *, const int32_t *, int32_t *, uint32_t);

extern const struct { uint64_t steps; uint8_t finite, services; } kf_command_policy_v2;
extern void kf_command_begin_v2(bool finite, uint64_t steps);

int main(void) {
    struct context ctx = {0};
    kf_init(&ctx);
    kf_begin(&ctx, true, kf_command_policy_v2.services);
    kf_command_begin_v2(kf_command_policy_v2.finite, kf_command_policy_v2.steps);
    int32_t result;
    int32_t status = kf_end(&ctx, kf_entry_v1(&ctx, NULL, &result, 0));
    if (status) fprintf(stderr, "byte %u: %s\n", ctx.site, ctx.error);
    if (status && ctx.has_caller) fprintf(stderr, "called at byte %u\n", ctx.caller);
    kf_state_delete_v1(ctx.state);
    if (status) return 101;
    if (ctx.used == 0) return printf("%d\n", result) < 0;
    if (fwrite(ctx.output, 1, ctx.used, stdout) != ctx.used || fflush(stdout)) return 1;
    return fprintf(stderr, "result: %d\n", result) < 0;
}
