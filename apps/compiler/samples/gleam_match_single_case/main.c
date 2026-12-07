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
            int32_t v2;
        } case0; // Step
    };
} US_step;
static inline void US_step_incref_body(US_step * x){
    switch (x->tag) {
    }
}
static inline void US_step_decref_body(US_step * x){
    switch (x->tag) {
    }
}
void US_step_incref(US_step * x){ US_step_incref_body(x); }
void US_step_decref(US_step * x){ US_step_decref_body(x); }
US_step US_step_Step(int32_t v0, int32_t v1, int32_t v2) { // Step
    US_step x;
    x.tag = 0;
    x.case0.v0 = v0; x.case0.v1 = v1; x.case0.v2 = v2;
    return x;
}
static int32_t walk0(int32_t v0){
    bool v1 = v0 > 2l;
    US_step v6;
    if (v1){
        int32_t v2 = v0 + 1l;
        int32_t v3 = v0 + 2l;
        v6 = US_step_Step(v0, v2, v3);
    } else {
        v6 = US_step_Step(0l, 1l, 2l);
    }
    switch (v6.tag) {
        default: { // Step
            int32_t v7 = v6.case0.v0; int32_t v8 = v6.case0.v1; int32_t v9 = v6.case0.v2;
            int32_t v10 = v8 * v9;
            int32_t v11 = v7 + v10;
            return v11;
            break;
        }
    }
}
static int32_t spiral_int_main(void){
    int32_t n_v0 = 5l;
    int32_t v1 = walk0(n_v0);
    int32_t x_v2 = n_v0 - 4l;
    int32_t v3 = walk0(x_v2);
    int32_t v4 = v1 + v3;
    return v4;
}
int32_t main(){
    int32_t spiral_result = spiral_int_main();
    if (fflush(stdout) != 0 || ferror(stdout)) { return 1; }
    return spiral_result;
}
