#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
typedef struct {
    int refc;
    uint32_t len;
    char ptr[];
} Array0;
typedef Array0 String;
typedef struct Fun0 Fun0;
struct Fun0{
    int refc;
    void (*decref_fptr)(Fun0 *);
    int32_t (*fptr)(Fun0 *, int32_t);
};
typedef struct Closure0 Closure0;
struct Closure0 {
    Fun0 base;
    String * v0;
};
static inline void ArrayDecrefBody0(Array0 * x){
    (void)x;
}
static void ArrayDecref0(Array0 * x){
    if (x != NULL && --(x->refc) == 0) { ArrayDecrefBody0(x); free(x); }
}
static Array0 * ArrayCreate0(uint32_t len, bool init_at_zero){
    uint32_t size = sizeof(Array0) + sizeof(char) * len;
    Array0 * x = malloc(size);
    if (init_at_zero) { memset(x,0,size); }
    x->refc = 1;
    x->len = len;
    return x;
}
static Array0 * ArrayLit0(uint32_t len, char * ptr){
    Array0 * x = ArrayCreate0(len, false);
    memcpy(x->ptr, ptr, sizeof(char) * len);
    return x;
}
static inline void StringDecref(String * x){
    return ArrayDecref0(x);
}
static inline String * StringLit(uint32_t len, char * ptr){
    return ArrayLit0(len, ptr);
}
static inline void ClosureDecrefBody0(Closure0 * x){
    StringDecref(x->v0);
}
static void ClosureDecref0(Fun0 * self){
    Closure0 * x = (Closure0 *) self;
    if (x != NULL && --(x->base.refc) == 0) { ClosureDecrefBody0(x); free(x); }
}
static int32_t f_c0(Fun0 * self, int32_t v1){
    Closure0 * x = (Closure0 *) self;
    String * v0 = x->v0;
    int32_t v2 = v0->len-1;
    int32_t v3 = v2 + v1;
    return v3;
}
static Fun0 * ClosureCreate0(String * v0){
    Closure0 * x = malloc(sizeof(Closure0));
    x->base.refc = 1;
    x->base.decref_fptr = ClosureDecref0;
    x->base.fptr = f_c0;
    x->v0 = v0;
    return &x->base;
}
static int32_t apply1(Fun0 * v0, int32_t v1){
    int32_t tmp0 = v0->fptr(v0, v1);
    (v0)->decref_fptr(v0);
    return tmp0;
}
static int32_t method0(Fun0 * v0, int32_t v1){
    if ((v0) != NULL) { (v0)->refc++; }
    int32_t v2 = apply1(v0, v1);
    (v0)->decref_fptr(v0);
    int32_t v3 = v2 + 1l;
    return v3;
}
static int32_t method2(Fun0 * v0, int32_t v1){
    if ((v0) != NULL) { (v0)->refc++; }
    int32_t v2 = apply1(v0, v1);
    (v0)->decref_fptr(v0);
    int32_t v3 = v2 + 2l;
    return v3;
}
static int32_t spiral_int_main(void){
    String * name_v0 = StringLit(4, "abc");
    if ((name_v0) != NULL) { (name_v0)->refc++; }
    Fun0 * g_v1 = ClosureCreate0(name_v0);
    StringDecref(name_v0);
    int32_t x_v2 = 16l;
    if ((g_v1) != NULL) { (g_v1)->refc++; }
    int32_t v3 = method0(g_v1, x_v2);
    int32_t x_v4 = 17l;
    if ((g_v1) != NULL) { (g_v1)->refc++; }
    int32_t v5 = method2(g_v1, x_v4);
    (g_v1)->decref_fptr(g_v1);
    int32_t v6 = v3 + v5;
    return v6;
}
int32_t main(){
    int32_t spiral_result = spiral_int_main();
    if (fflush(stdout) != 0 || ferror(stdout)) { return 1; }
    return spiral_result;
}
