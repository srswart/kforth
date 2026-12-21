// Integer command shim for the private generated-word ABI.
#include <stdint.h>
#include <stdio.h>
#include <string.h>

struct context {
    uint8_t output[8192];
    size_t used;
    const char *error;
    uint32_t site;
};

extern int32_t kf_entry_v1(struct context *, const int32_t *, int32_t *, uint32_t);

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

int main(void) {
    struct context ctx = {0};
    int32_t result;
    if (kf_entry_v1(&ctx, NULL, &result, 0)) {
        fprintf(stderr, "byte %u: %s\n", ctx.site, ctx.error);
        return 101;
    }
    if (ctx.used == 0) return printf("%d\n", result) < 0;
    if (fwrite(ctx.output, 1, ctx.used, stdout) != ctx.used || fflush(stdout)) return 1;
    return fprintf(stderr, "result: %d\n", result) < 0;
}
