#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
typedef struct Fun0 Fun0;
struct Fun0{
    int refc;
    void (*decref_fptr)(Fun0 *);
    int32_t (*fptr)(Fun0 *, int32_t);
};
typedef struct Closure0 Closure0;
struct Closure0 {
    Fun0 base;
    int32_t v0;
};
typedef struct Closure1 Closure1;
struct Closure1 {
    Fun0 base;
    int32_t v0;
};
static inline void ClosureDecrefBody0(Closure0 * x){
    (void)x;
}
static void ClosureDecref0(Fun0 * self){
    Closure0 * x = (Closure0 *) self;
    if (x != NULL && --(x->base.refc) == 0) { ClosureDecrefBody0(x); free(x); }
}
static int32_t a_c0(Fun0 * self, int32_t v1){
    Closure0 * x = (Closure0 *) self;
    int32_t v0 = x->v0;
    int32_t v2 = v1 + v0;
    return v2;
}
static Fun0 * ClosureCreate0(int32_t v0){
    Closure0 * x = malloc(sizeof(Closure0));
    x->base.refc = 1;
    x->base.decref_fptr = ClosureDecref0;
    x->base.fptr = a_c0;
    x->v0 = v0;
    return &x->base;
}
static inline void ClosureDecrefBody1(Closure1 * x){
    (void)x;
}
static void ClosureDecref1(Fun0 * self){
    Closure1 * x = (Closure1 *) self;
    if (x != NULL && --(x->base.refc) == 0) { ClosureDecrefBody1(x); free(x); }
}
static int32_t b_c1(Fun0 * self, int32_t v1){
    Closure1 * x = (Closure1 *) self;
    int32_t v0 = x->v0;
    int32_t v2 = v1 + v0;
    return v2;
}
static Fun0 * ClosureCreate1(int32_t v0){
    Closure1 * x = malloc(sizeof(Closure1));
    x->base.refc = 1;
    x->base.decref_fptr = ClosureDecref1;
    x->base.fptr = b_c1;
    x->v0 = v0;
    return &x->base;
}
static int32_t method0(Fun0 * v0){
    int32_t tmp0 = v0->fptr(v0, 40l);
    (v0)->decref_fptr(v0);
    return tmp0;
}
static int32_t spiral_int_main(void){
    int32_t left_bias_v0 = 2l;
    int32_t right_bias_v1 = 3l;
    bool flag_v2 = true;
    Fun0 * g_v5;
    if (flag_v2){
        g_v5 = ClosureCreate0(left_bias_v0);
    } else {
        g_v5 = ClosureCreate1(right_bias_v1);
    }
    return method0(g_v5);
}
int32_t main(){
    int32_t spiral_result = spiral_int_main();
    if (fflush(stdout) != 0 || ferror(stdout)) { return 1; }
    return spiral_result;
}
