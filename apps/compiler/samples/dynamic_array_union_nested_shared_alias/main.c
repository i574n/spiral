#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
typedef struct {
    int refc;
    uint32_t len;
    int32_t ptr[];
} Array1;
typedef struct {
    int refc;
    uint32_t len;
    Array1 * ptr[];
} Array0;
typedef struct {
    int tag;
    union {
        struct {
            Array0 * v0;
        } case1; // Nested
    };
} US_payload;
static inline void ArrayDecrefBody1(Array1 * x){
    (void)x;
}
static void ArrayDecref1(Array1 * x){
    if (x != NULL && --(x->refc) == 0) { ArrayDecrefBody1(x); free(x); }
}
static Array1 * ArrayCreate1(uint32_t len, bool init_at_zero){
    uint32_t size = sizeof(Array1) + sizeof(int32_t) * len;
    Array1 * x = malloc(size);
    if (init_at_zero) { memset(x,0,size); }
    x->refc = 1;
    x->len = len;
    return x;
}
static Array1 * ArrayLit1(uint32_t len, int32_t * ptr){
    Array1 * x = ArrayCreate1(len, false);
    memcpy(x->ptr, ptr, sizeof(int32_t) * len);
    return x;
}
static inline void ArrayDecrefBody0(Array0 * x){
    uint32_t len = x->len;
    Array1 * * ptr = x->ptr;
    for (uint32_t i=0; i < len; i++){
        Array1 * v = ptr[i];
        ArrayDecref1(v);
    }
}
static void ArrayDecref0(Array0 * x){
    if (x != NULL && --(x->refc) == 0) { ArrayDecrefBody0(x); free(x); }
}
static Array0 * ArrayCreate0(uint32_t len, bool init_at_zero){
    uint32_t size = sizeof(Array0) + sizeof(Array1 *) * len;
    Array0 * x = malloc(size);
    if (init_at_zero) { memset(x,0,size); }
    x->refc = 1;
    x->len = len;
    return x;
}
static Array0 * ArrayLit0(uint32_t len, Array1 * * ptr){
    Array0 * x = ArrayCreate0(len, false);
    memcpy(x->ptr, ptr, sizeof(Array1 *) * len);
        for (uint32_t i=0; i < len; i++){
            Array1 * v = ptr[i];
            if ((v) != NULL) { (v)->refc++; }
        }
    return x;
}
static inline void AssignArray0(int32_t * a, int32_t b){
    *a = b;
}
static inline void AssignArray1(Array1 * * a, Array1 * b){
    if ((b) != NULL) { (b)->refc++; }
    ArrayDecref1(*a);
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
US_payload US_payload_Nested(Array0 * v0) { // Nested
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
        default: { // Nested
            Array0 * v1 = v0.case1.v0;
            if ((v1) != NULL) { (v1)->refc++; }
            US_payload_decref(&(v0));
            Array1 * v2 = v1->ptr[0l];
            if ((v2) != NULL) { (v2)->refc++; }
            ArrayDecref0(v1);
            int32_t v3 = v2->ptr[0l];
            int32_t v4 = v3 + 1l;
            AssignArray0(&(v2->ptr[0l]), v4);
            ArrayDecref1(v2);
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
        default: { // Nested
            Array0 * v1 = v0.case1.v0;
            if ((v1) != NULL) { (v1)->refc++; }
            US_payload_decref(&(v0));
            Array1 * v2 = v1->ptr[0l];
            if ((v2) != NULL) { (v2)->refc++; }
            Array1 * v3 = v1->ptr[1l];
            if ((v3) != NULL) { (v3)->refc++; }
            ArrayDecref0(v1);
            int32_t v4 = v2->ptr[0l];
            int32_t v5 = v2->ptr[1l];
            ArrayDecref1(v2);
            int32_t v6 = v4 + v5;
            int32_t v7 = v3->ptr[0l];
            int32_t v8 = v6 + v7;
            int32_t v9 = v3->ptr[1l];
            ArrayDecref1(v3);
            int32_t v10 = v8 + v9;
            return v10;
            break;
        }
    }
}
static int32_t spiral_int_main(void){
    int32_t n_v0 = 2l;
    Array0 * outer_v1 = ArrayCreate0(n_v0, true);
    Array1 * left_v2 = ArrayCreate1(n_v0, true);
    Array1 * right_v3 = ArrayCreate1(n_v0, true);
    AssignArray0(&(left_v2->ptr[0l]), 3l);
    AssignArray0(&(left_v2->ptr[1l]), 4l);
    AssignArray0(&(right_v3->ptr[0l]), 5l);
    AssignArray0(&(right_v3->ptr[1l]), 6l);
    AssignArray1(&(outer_v1->ptr[0l]), left_v2);
    ArrayDecref1(left_v2);
    AssignArray1(&(outer_v1->ptr[1l]), right_v3);
    if ((outer_v1) != NULL) { (outer_v1)->refc++; }
    ArrayDecref1(right_v3);
    US_payload x_v4 = US_payload_Nested(outer_v1);
    US_payload_incref(&(x_v4));
    int32_t bump_result_v5 = bump0(x_v4);
    if ((outer_v1) != NULL) { (outer_v1)->refc++; }
    US_payload_decref(&(x_v4));
    US_payload x_v6 = US_payload_Nested(outer_v1);
    US_payload_incref(&(x_v6));
    ArrayDecref0(outer_v1);
    int32_t v7 = score1(x_v6);
    US_payload_decref(&(x_v6));
    int32_t v8 = v7 + bump_result_v5;
    int32_t v9 = v8 - 19l;
    return v9;
}
int32_t main(){
    int32_t spiral_result = spiral_int_main();
    if (fflush(stdout) != 0 || ferror(stdout)) { return 1; }
    return spiral_result;
}
