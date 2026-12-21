// Test-only scalar host. Keep the store between calls and expose the committed output bytes.
#include "runtime.h"
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

extern uint8_t hits[];
extern const size_t hit_count;

extern const struct entry { kf_word run; size_t arity, results; } entries[];
extern const size_t entry_count;
extern const bool kf_command_meter;

int main(void) {
    struct context ctx = {0};
    kf_init(&ctx);
    const char *path = getenv("KF_PARITY_TRACE");
    FILE *trace = path ? fopen(path, "wb") : NULL;
    if (path && !trace) return 2;
    unsigned index, arity;
    while (scanf("%u%u", &index, &arity) == 2) {
        if (index >= entry_count || arity != entries[index].arity) return 2;
        int32_t *args = calloc(arity + 1, sizeof(*args)), result = 0;
        if (!args) return 2;
        for (unsigned i = 0; i < arity; ++i) if (scanf("%d", &args[i]) != 1) return 2;
        kf_begin(&ctx, true, kf_command_meter);
        int status = kf_end(&ctx, entries[index].run(&ctx, args, &result, 0));
        free(args);
        if (trace) {
            if (fwrite(hits, 1, hit_count, trace) != hit_count) return 2;
            memset(hits, 0, hit_count);
        }
        if (status) printf("trap 0\n");
        else {
            if (entries[index].results) printf("%d ", result);
            else printf("void ");
            printf("%zu\n", ctx.used);
            if (fwrite(ctx.output, 1, ctx.used, stdout) != ctx.used) return 2;
        }
    }
    if (trace && fclose(trace)) return 2;
    kf_state_delete_v1(ctx.state);
    return ferror(stdin) || ferror(stdout);
}
