// Test host: two checked entry points, one persistent store, bounded binary frames.
#include "runtime.h"
#include <stdio.h>
#include <stdlib.h>

#define MAX_BODY (1u << 20)
extern int32_t scorer_handle(struct context *, const int32_t *, int32_t *, uint32_t);
extern int32_t scorer_status(struct context *, const int32_t *, int32_t *, uint32_t);
extern int64_t kf_import_v1(struct state *, const uint8_t *, size_t);
extern int64_t kf_export_v1(struct state *, uint32_t, uint8_t *, size_t);

static int request(struct context *ctx, uint8_t *bytes, size_t size) {
    kf_begin(ctx, true, true);
    int64_t input = kf_import_v1(ctx->state, bytes, size);
    int32_t arg = (int32_t)input, reply = 0;
    int status = input < 0 ? kf_resource_failed(ctx, 0) : scorer_handle(ctx, &arg, &reply, 0);
    int64_t length = 0;
    if (!status) {
        length = kf_export_v1(ctx->state, (uint32_t)reply, bytes, MAX_BODY);
        if (length < 0) status = kf_resource_failed(ctx, 0);
    }
    if (kf_end(ctx, status)) return 1;
    kf_begin(ctx, true, true);
    int32_t http_status;
    if (kf_end(ctx, scorer_status(ctx, NULL, &http_status, 0))) return 1;
    uint32_t header[2] = {(uint32_t)http_status, (uint32_t)length};
    return fwrite(header, sizeof(header), 1, stdout) != 1 ||
           fwrite(bytes, 1, (size_t)length, stdout) != (size_t)length;
}

int main(int argc, char **argv) {
    struct context ctx = {0};
    uint8_t *bytes = malloc(MAX_BODY);
    if (!bytes) return 2;
    kf_init(&ctx);
    int status = 0;
    for (int i = 1; i < argc; ++i) {
        FILE *file = fopen(argv[i], "rb");
        if (!file) { status = 2; break; }
        size_t size = fread(bytes, 1, MAX_BODY, file);
        int oversized = fgetc(file) != EOF;
        int failed = ferror(file);
        fclose(file);
        if (oversized || failed) { status = 2; break; }
        if (request(&ctx, bytes, size)) {
            if (ctx.error) fprintf(stderr, "byte %u: %s\n", ctx.site, ctx.error);
            status = 1;
            break;
        }
    }
    kf_state_delete_v1(ctx.state);
    free(bytes);
    return status;
}
