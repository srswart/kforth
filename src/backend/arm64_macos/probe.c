// Each tuple is one fresh language invocation. CLI/protocol errors are process failures.
#include "runtime.h"
#include <errno.h>
#include <stdio.h>
#include <stdlib.h>

struct probe { kf_word run; size_t inputs, outputs; };
extern const struct probe kf_probes[];
extern const size_t kf_probe_count;

static bool number(const char **cursor, int32_t *value) {
    const char *begin = *cursor;
    char *end;
    errno = 0;
    long n = strtol(begin, &end, 10);
    if (errno || begin == end || n < INT32_MIN || n > INT32_MAX) return false;
    *value = (int32_t)n;
    *cursor = end;
    return true;
}

static bool tuple(const char *text, int32_t *fields, size_t count) {
    for (size_t i = 0; i < count; ++i) {
        if (i && *text++ != ',') return false;
        if (!number(&text, fields + i)) return false;
    }
    return *text == '\0';
}

int main(int argc, char **argv) {
    if (argc < 3) return 2;
    const char *text = argv[1];
    int32_t id;
    if (!number(&text, &id) || *text || id < 0 || (size_t)id >= kf_probe_count) return 2;
    const struct probe *probe = &kf_probes[id];
    int32_t *fields = calloc(probe->inputs + 1, sizeof(*fields));
    int32_t *result = calloc(probe->outputs + 1, sizeof(*result));
    if (!fields || !result) return 2;
    int status = 0;
    for (int arg = 2; arg < argc; ++arg) {
        if (!tuple(argv[arg], fields, probe->inputs)) { status = 2; break; }
        struct context ctx = {0};
        kf_init(&ctx);
        kf_begin(&ctx, false, true);
        if (kf_end(&ctx, probe->run(&ctx, fields, result, 0))) {
            if (ctx.contract) printf("trap contract %u %u\n", ctx.site, ctx.caller);
            else printf("trap %s\n", ctx.error);
        } else {
            putchar('[');
            for (size_t i = 0; i < probe->outputs; ++i) printf("%s%d", i ? "," : "", result[i]);
            puts("]");
        }
        kf_state_delete_v1(ctx.state);
    }
    free(fields);
    free(result);
    return status;
}
