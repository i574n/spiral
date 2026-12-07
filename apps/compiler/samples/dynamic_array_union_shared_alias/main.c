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
    int tag;
    union {
        struct {
            Array0 * v0;
        } case1; // Values
    };
} US_payload;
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
static inline void US_payload_incref_body(US_payload * x){
    switch (x->tag) {
        case 1: {
            if ((x->case1.v0) != NULL) { (x->case1.v0)->refc++; }
            break;
        }
    }
}
static inline void US_payload_decref_body(US_payload * x){
    switch (x->tag) {
        case 1: {
            ArrayDecref0(x->case1.v0);
            break;
        }
    }
}
void US_payload_incref(US_payload * x){ US_payload_incref_body(x); }
void US_payload_decref(US_payload * x){ US_payload_decref_body(x); }
US_payload US_payload_Empty() { // Empty
    US_payload x;
    x.tag = 0;
    return x;
}
US_payload US_payload_Values(Array0 * v0) { // Values
    US_payload x;
    x.tag = 1;
    x.case1.v0 = v0;
    return x;
}
static int32_t bump0(US_payload v0){
    switch (v0.tag) {
        case 0: { // Empty
            US_payload_decref(&(v0));
            return 0l;
            break;
        }
        default: { // Values
            Array0 * v1 = v0.case1.v0;
            if ((v1) != NULL) { (v1)->refc++; }
            US_payload_decref(&(v0));
            int32_t v2 = v1->ptr[0l];
            int32_t v3 = v2 + 1l;
            AssignArray0(&(v1->ptr[0l]), v3);
            ArrayDecref0(v1);
            return 0l;
            break;
        }
    }
}
static int32_t score1(US_payload v0){
    switch (v0.tag) {
        case 0: { // Empty
            US_payload_decref(&(v0));
            return 0l;
            break;
        }
        default: { // Values
            Array0 * v1 = v0.case1.v0;
            if ((v1) != NULL) { (v1)->refc++; }
            US_payload_decref(&(v0));
            int32_t v2 = v1->len;
            int32_t v3 = v1->ptr[0l];
            int32_t v4 = v2 + v3;
            int32_t v5 = v1->ptr[1l];
            ArrayDecref0(v1);
            int32_t v6 = v4 + v5;
            return v6;
            break;
        }
    }
}
static int32_t spiral_int_main(void){
    int32_t n_v0 = 2l;
    Array0 * values_v1 = ArrayCreate0(n_v0, true);
    AssignArray0(&(values_v1->ptr[0l]), 4l);
    AssignArray0(&(values_v1->ptr[1l]), 5l);
    if ((values_v1) != NULL) { (values_v1)->refc++; }
    US_payload x_v2 = US_payload_Values(values_v1);
    US_payload_incref(&(x_v2));
    int32_t bumped_v3 = bump0(x_v2);
    if ((values_v1) != NULL) { (values_v1)->refc++; }
    US_payload_decref(&(x_v2));
    US_payload x_v4 = US_payload_Values(values_v1);
    US_payload_incref(&(x_v4));
    ArrayDecref0(values_v1);
    int32_t v5 = score1(x_v4);
    US_payload_decref(&(x_v4));
    int32_t v6 = v5 + bumped_v3;
    int32_t v7 = v6 - 12l;
    return v7;
}
int32_t main(){
    int32_t spiral_result = spiral_int_main();
    if (fflush(stdout) != 0 || ferror(stdout)) { return 1; }
    return spiral_result;
}
