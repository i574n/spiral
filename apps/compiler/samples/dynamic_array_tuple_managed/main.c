#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
typedef struct {
    int refc;
    uint32_t len;
    int32_t ptr[];
} Array0;
typedef struct {
    Array0 * v0;
    Array0 * v1;
} Tuple0;
static inline void ArrayDecrefBody0(Array0 * x){
    (void)x;
}
static void ArrayDecref0(Array0 * x){
    if (x != NULL && --(x->refc) == 0) { ArrayDecrefBody0(x); free(x); }
}
static Array0 * ArrayCreate0(uint32_t len, bool init_at_zero){
    uint32_t size = sizeof(Array0) + sizeof(int32_t) * len;
    Array0 * x = malloc(size);
    if (init_at_zero) { memset(x,0,size); }
    x->refc = 1;
    x->len = len;
    return x;
}
static Array0 * ArrayLit0(uint32_t len, int32_t * ptr){
    Array0 * x = ArrayCreate0(len, false);
    memcpy(x->ptr, ptr, sizeof(int32_t) * len);
    return x;
}
static inline void AssignArray0(int32_t * a, int32_t b){
    *a = b;
}
static void method0(Array0 * v0){
    int32_t v1 = 3l;
    DynamicArrayReserve0(v0,v1);
    ArrayDecref0(v0);
    return ;
}
static int32_t method1(Array0 * v0){
    int32_t v1 = DynamicArrayRefCount0(v0);
    ArrayDecref0(v0);
    return v1;
}
static inline Tuple0 TupleCreate0(Array0 * v0, Array0 * v1){
    Tuple0 x;
    x.v0 = v0; x.v1 = v1;
    return x;
}
static Tuple0 method2(Array0 * v0){
    if ((v0) != NULL) { (v0)->refc++; }
    return TupleCreate0(v0, v0);
}
static int32_t method5(Array0 * v0, Array0 * v1){
    int32_t v2 = DynamicArrayRefCount0(v0);
    int32_t v3 = v1->ptr[0l];
    int32_t v4 = v2 + v3;
    int32_t v5 = v0->ptr[0l];
    ArrayDecref0(v0);
    int32_t v6 = v4 + v5;
    return v6;
}
static int32_t method4(Array0 * v0, Array0 * v1){
    int32_t v2 = DynamicArrayCapacity0(v1);
    if ((v0) != NULL) { (v0)->refc++; }
    int32_t v3 = method5(v0, v1);
    ArrayDecref0(v0); ArrayDecref0(v1);
    int32_t v4 = v2 + v3;
    return v4;
}
static int32_t method3(Array0 * v0, Array0 * v1){
    return method4(v1, v0);
}
static int32_t method6(Array0 * v0){
    int32_t v1 = DynamicArrayRefCount0(v0);
    ArrayDecref0(v0);
    return v1;
}
static int32_t spiral_int_main(void){
    int32_t n_v0 = 1l;
    Array0 * xs_v1 = ArrayCreate0(n_v0, true);
    AssignArray0(&(xs_v1->ptr[0l]), 7l);
    if ((xs_v1) != NULL) { (xs_v1)->refc++; }
    method0(xs_v1);
    if ((xs_v1) != NULL) { (xs_v1)->refc++; }
    int32_t refs_before_v2 = method1(xs_v1);
    if ((xs_v1) != NULL) { (xs_v1)->refc++; }
    Array0 * pair_v3; Array0 * pair_v4;
    Tuple0 tmp0 = method2(xs_v1);
    pair_v3 = tmp0.v0; pair_v4 = tmp0.v1;
    if ((pair_v3) != NULL) { (pair_v3)->refc++; } if ((pair_v4) != NULL) { (pair_v4)->refc++; }
    int32_t observed_v5 = method3(pair_v3, pair_v4);
    if ((xs_v1) != NULL) { (xs_v1)->refc++; }
    ArrayDecref0(pair_v3); ArrayDecref0(pair_v4);
    int32_t refs_after_v6 = method6(xs_v1);
    ArrayDecref0(xs_v1);
    int32_t v7 = observed_v5 + refs_before_v2;
    int32_t v8 = v7 + refs_after_v6;
    int32_t v9 = v8 - 28l;
    return v9;
}
int32_t main(){
    int32_t spiral_result = spiral_int_main();
    if (fflush(stdout) != 0 || ferror(stdout)) { return 1; }
    return spiral_result;
}
