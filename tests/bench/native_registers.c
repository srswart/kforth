#include "runtime.h"
#include <stdio.h>
#include <string.h>

extern int32_t kf_entry_v1(struct context *, const int32_t *, int32_t *, uint32_t);
extern int32_t mixed(struct context *, const int32_t *, int32_t *, uint32_t);
extern int32_t signed_route(struct context *, const int32_t *, int32_t *, uint32_t);
extern int32_t unsigned_route(struct context *, const int32_t *, int32_t *, uint32_t);
extern int32_t shared_flag(struct context *, const int32_t *, int32_t *, uint32_t);

#define SENTINEL UINT64_C(0x8765432189abcdef)
#define KEEP(n,reg) register uint64_t r##n __asm__(reg) = SENTINEL + n
static int call_checked(kf_word fn, struct context *ctx, const int32_t *args,
                        int32_t expected, const char *fault) {
    kf_word volatile entry = fn;
    int32_t result = -123456;
    kf_begin(ctx, false, true);
#if defined(__x86_64__)
    KEEP(0,"rbx"); KEEP(1,"r12"); KEEP(2,"r13"); KEEP(3,"r14"); KEEP(4,"r15");
#define LIVE "+r"(r0),"+r"(r1),"+r"(r2),"+r"(r3),"+r"(r4)
#else
    KEEP(0,"x19"); KEEP(1,"x20"); KEEP(2,"x21"); KEEP(3,"x22"); KEEP(4,"x23");
    KEEP(5,"x24"); KEEP(6,"x25"); KEEP(7,"x26"); KEEP(8,"x27"); KEEP(9,"x28");
#define LIVE "+r"(r0),"+r"(r1),"+r"(r2),"+r"(r3),"+r"(r4),"+r"(r5),"+r"(r6),"+r"(r7),"+r"(r8),"+r"(r9)
#endif
    __asm__ volatile("" : LIVE);
    int32_t status = entry(ctx,args,&result,10);
    __asm__ volatile("" : LIVE);
    if (r0!=SENTINEL || r1!=SENTINEL+1 || r2!=SENTINEL+2 || r3!=SENTINEL+3 || r4!=SENTINEL+4)
        return 2;
#if !defined(__x86_64__)
    if (r5!=SENTINEL+5 || r6!=SENTINEL+6 || r7!=SENTINEL+7 || r8!=SENTINEL+8 || r9!=SENTINEL+9)
        return 2;
#endif
    int bad = fault ? (status==0 || result!=-123456 || !ctx->error || !strstr(ctx->error,fault))
                    : (status!=0 || result!=expected);
    if (bad) fprintf(stderr,"status %d, result %d, expected %d, fault %s\n",status,result,expected,ctx->error?ctx->error:"none");
    kf_end(ctx,status);
    return bad;
}

int main(void) {
    struct context ctx={0};
    kf_init(&ctx);
    int32_t args[]={1,2,3,4,5,6,7,8,9,10,11,12};
    int rc=call_checked(kf_entry_v1,&ctx,args,66,NULL);
    if(rc) return rc;
    args[11]=0;
    rc=call_checked(kf_entry_v1,&ctx,args,0,"division by zero");
    if(rc) return rc;
    args[0]=5;
    rc=call_checked(mixed,&ctx,args,31,NULL);
    if(rc) return rc;
    args[0]=-1;
    rc=call_checked(mixed,&ctx,args,0,"precondition failed");
    if(rc) return rc;
    for(int i=0;i<2;i++) {
        args[0]=i?1:-1; args[1]=i?-1:1;
        if ((rc=call_checked(signed_route,&ctx,args,i?37:73,NULL))) return rc;
        if ((rc=call_checked(unsigned_route,&ctx,args,i?73:37,NULL))) return rc;
        if ((rc=call_checked(shared_flag,&ctx,args,i?0:4,NULL))) return rc;
    }
    kf_state_delete_v1(ctx.state);
    return 0;
}
