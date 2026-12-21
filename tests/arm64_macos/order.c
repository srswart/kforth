// Test interposer around the real compiled worker entry. A timeout in the parent catches no overlap.
#include "runtime.h"
#include <pthread.h>
#include <stdio.h>
#include <stdlib.h>

extern const char *kf_real_worker(struct state *, kf_word, int32_t, int32_t *);
static pthread_mutex_t lock = PTHREAD_MUTEX_INITIALIZER;
static pthread_cond_t changed = PTHREAD_COND_INITIALIZER;
static int arrived, finished;
static pthread_t first_thread;

const char *kf_run_worker(struct state *s, kf_word word, int32_t arg, int32_t *result) {
    const char *order = getenv("KF_PARITY_FIRST");
    if (!order) return kf_real_worker(s, word, arg, result);
    if (arg != 10 && arg != 20) abort();
    pthread_mutex_lock(&lock);
    if (++arrived == 1) first_thread = pthread_self();
    else if (pthread_equal(first_thread, pthread_self())) abort();
    pthread_cond_broadcast(&changed);
    while (arrived < 2 || (arg != atoi(order) && !finished))
        pthread_cond_wait(&changed, &lock);
    pthread_mutex_unlock(&lock);
    const char *reason = kf_real_worker(s, word, arg, result);
    pthread_mutex_lock(&lock);
    fprintf(stderr, "completed %d\n", arg);
    ++finished;
    pthread_cond_broadcast(&changed);
    pthread_mutex_unlock(&lock);
    return reason;
}
