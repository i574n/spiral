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
static int32_t method0(Array0 * v0, int32_t v1){
    int32_t v2 = v0->len;
    ArrayDecref0(v0);
    int32_t v3 = v1 + v2;
    int32_t v4 = v3 - 11757l;
    return v4;
}
static int32_t spiral_int_main(void){
    Array0 * xs_v0 = ArrayLit0(4, (int32_t []){3l,5l,7l,11l});
    int32_t i_v1 = 3l;
    int32_t v2 = xs_v0->ptr[0l];
    int32_t v3 = xs_v0->ptr[1l];
    int32_t v4 = 10l * v3;
    int32_t v5 = v2 + v4;
    int32_t v6 = xs_v0->ptr[2l];
    int32_t v7 = 100l * v6;
    int32_t v8 = v5 + v7;
    int32_t v9 = xs_v0->ptr[i_v1];
    int32_t v10 = 1000l * v9;
    int32_t weighted_v11 = v8 + v10;
    return method0(xs_v0, weighted_v11);
}
int32_t main(){
    int32_t spiral_result = spiral_int_main();
    if (fflush(stdout) != 0 || ferror(stdout)) { return 1; }
    return spiral_result;
}
