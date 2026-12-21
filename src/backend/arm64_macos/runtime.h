#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>

struct state;
struct literal { const uint8_t *bytes; size_t len; };
struct context {
    struct state *state; /* first pointer argument to the resource ABI */
    uint8_t output[8192];
    size_t used;
    const char *error;
    uint32_t site, caller;
    bool contract, has_caller;
};
typedef int32_t (*kf_word)(struct context *, const int32_t *, int32_t *, uint32_t);

extern const int32_t kf_cells[], kf_buffers[];
extern const struct literal kf_literals[];
extern const size_t kf_cell_count, kf_buffer_count, kf_literal_count;
struct state *kf_state_new_v1(const int32_t *, size_t, const int32_t *, size_t, const struct literal *, size_t);
void kf_state_delete_v1(struct state *);
void kf_begin_v1(struct state *, bool snapshot, bool meter);
int64_t kf_end_v1(struct state *, bool success);
const char *kf_reason_v1(const struct state *);

void kf_init(struct context *);
void kf_begin(struct context *, bool snapshot, bool meter);
int32_t kf_end(struct context *, int32_t status);
int32_t kf_resource_failed(struct context *, uint32_t site);
