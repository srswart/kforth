#include "runtime.h"
#include <stdio.h>
#include <string.h>

static int32_t fail(struct context *ctx, uint32_t site, const char *reason) {
    ctx->error = reason;
    ctx->site = site;
    return 1;
}

int32_t kf_zero_divisor(struct context *ctx, uint32_t site) {
    return fail(ctx, site, "division by zero");
}

int32_t kf_bad_shift(struct context *ctx, uint32_t site) {
    return fail(ctx, site, "shift count must be in 0..31");
}

static int32_t append(struct context *ctx, const void *bytes, size_t count, uint32_t site) {
    if (count > sizeof(ctx->output) - ctx->used)
        return fail(ctx, site, "output exceeds 8 KiB");
    memcpy(ctx->output + ctx->used, bytes, count);
    ctx->used += count;
    return 0;
}

int32_t kf_number(struct context *ctx, int32_t value, uint32_t site) {
    char bytes[16]; // Signed i32, a space and the terminator.
    int count = snprintf(bytes, sizeof(bytes), "%d ", value);
    return append(ctx, bytes, (size_t)count, site);
}

int32_t kf_emit(struct context *ctx, uint32_t scalar, uint32_t site) {
    if (scalar > 0x10ffff || (scalar >= 0xd800 && scalar <= 0xdfff))
        return fail(ctx, site, "EMIT requires a Unicode scalar");
    uint8_t bytes[4];
    size_t count;
    if (scalar < 0x80) {
        count = 1;
        bytes[0] = scalar;
    } else {
        if (scalar < 0x800) count = 2;
        else if (scalar < 0x10000) count = 3;
        else count = 4;
        for (size_t i = count - 1; i > 0; --i) {
            bytes[i] = 0x80 | (scalar & 0x3f);
            scalar >>= 6;
        }
        static const uint8_t prefix[] = {0, 0, 0xc0, 0xe0, 0xf0};
        bytes[0] = prefix[count] | scalar;
    }
    return append(ctx, bytes, count, site);
}

#ifdef __linux__
#define KF_RUNTIME_ABI kf_linux_runtime_abi_v1
#else
#define KF_RUNTIME_ABI kf_arm64_runtime_abi_v1
#endif
extern void KF_RUNTIME_ABI(void);

void kf_init(struct context *ctx) {
    KF_RUNTIME_ABI();
    ctx->state = kf_state_new_v1(kf_cells, kf_cell_count, kf_buffers, kf_buffer_count,
                                 kf_literals, kf_literal_count);
}

void kf_begin(struct context *ctx, bool snapshot, bool meter) {
    ctx->used = 0;
    ctx->error = NULL;
    ctx->site = ctx->caller = 0;
    ctx->contract = ctx->has_caller = false;
    kf_begin_v1(ctx->state, snapshot, meter);
}

struct location {
    uint32_t site, caller;
    bool contract, has_caller;
};
extern bool kf_take_location_v1(struct state *, struct location *);
extern void kf_worker_location_v1(struct state *, const struct location *);

int32_t kf_resource_failed(struct context *ctx, uint32_t site) {
    struct location loc = {0};
    if (kf_take_location_v1(ctx->state, &loc)) {
        site = loc.site;
        ctx->contract = loc.contract;
        ctx->caller = loc.caller;
        ctx->has_caller = loc.has_caller;
    }
    return fail(ctx, site, kf_reason_v1(ctx->state));
}

int32_t kf_end(struct context *ctx, int32_t status) {
    if (kf_end_v1(ctx->state, status == 0) < 0) return kf_resource_failed(ctx, ctx->site);
    return status;
}

int32_t kf_contract_failed(struct context *ctx, uint32_t site, bool post) {
    ctx->contract = true;
    return fail(ctx, site, post ? "postcondition failed" : "precondition failed");
}

int32_t kf_record_call(struct context *ctx, uint32_t site) {
    if (ctx->contract && !ctx->has_caller) {
        ctx->caller = site;
        ctx->has_caller = true;
    }
    return 1;
}

const char *kf_run_worker(struct state *state, kf_word word, int32_t arg, int32_t *result) {
    struct context child = {.state = state};
    if (!word(&child, &arg, result, 0)) return NULL;
    struct location loc = {child.site, child.caller, child.contract, child.has_caller};
    kf_worker_location_v1(state, &loc);
    return child.error;
}
