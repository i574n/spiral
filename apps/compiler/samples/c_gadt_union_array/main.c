#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
typedef struct {
    int tag;
    union {
        struct {
            int32_t v0;
            int32_t v1;
        } case0; // Living
    };
} US_vitality_alive;
typedef struct {
    int refc;
    uint32_t len;
    US_vitality_alive ptr[];
} Array0;
static inline void US_vitality_alive_incref_body(US_vitality_alive * x){
    switch (x->tag) {
    }
}
static inline void US_vitality_alive_decref_body(US_vitality_alive * x){
    switch (x->tag) {
    }
}
void US_vitality_alive_incref(US_vitality_alive * x){ US_vitality_alive_incref_body(x); }
void US_vitality_alive_decref(US_vitality_alive * x){ US_vitality_alive_decref_body(x); }
US_vitality_alive US_vitality_alive_Living(int32_t v0, int32_t v1) { // Living
    US_vitality_alive x;
    x.tag = 0;
    x.case0.v0 = v0; x.case0.v1 = v1;
    return x;
}
static inline void ArrayDecrefBody0(Array0 * x){
    (void)x;
}
static void ArrayDecref0(Array0 * x){
    if (x != NULL && --(x->refc) == 0) { ArrayDecrefBody0(x); free(x); }
}
static Array0 * ArrayCreate0(uint32_t len, bool init_at_zero){
    uint32_t size = sizeof(Array0) + sizeof(US_vitality_alive) * len;
    Array0 * x = malloc(size);
    if (init_at_zero) { memset(x,0,size); }
    x->refc = 1;
    x->len = len;
    return x;
}
static Array0 * ArrayLit0(uint32_t len, US_vitality_alive * ptr){
    Array0 * x = ArrayCreate0(len, false);
    memcpy(x->ptr, ptr, sizeof(US_vitality_alive) * len);
    return x;
}
static int32_t spiral_int_main(void){
    int32_t n_v0 = 3l;
    Array0 * xs_v1 = ArrayCreate0(n_v0, true);
    ArrayDecref0(xs_v1);
    return 0l;
}
int32_t main(){
    int32_t spiral_result = spiral_int_main();
    if (fflush(stdout) != 0 || ferror(stdout)) { return 1; }
    return spiral_result;
}
