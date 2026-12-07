#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
typedef struct UH_ev_yes UH_ev_yes;
static void UH_ev_yes_decref(UH_ev_yes * x);
typedef struct UH_ev_no UH_ev_no;
static void UH_ev_no_decref(UH_ev_no * x);
struct UH_ev_yes {
    int refc;
    int tag;
    union {
        struct {
            UH_ev_no * v0;
        } case1; // NotNo
    };
};
struct UH_ev_no {
    int refc;
    int tag;
    union {
        struct {
            UH_ev_yes * v0;
        } case3; // NotYes
    };
};
static inline void UH_ev_yes_decref_body(UH_ev_yes * x){
    switch (x->tag) {
        case 1: {
            UH_ev_no_decref(x->case1.v0);
            break;
        }
    }
}
static void UH_ev_yes_decref(UH_ev_yes * x){
    if (x != NULL && --(x->refc) == 0) { UH_ev_yes_decref_body(x); free(x); }
}
UH_ev_yes * UH_ev_yes_Eps() { // Eps
    static UH_ev_yes x = { .refc = 1073741823, .tag = 0 };
    return &x;
}
UH_ev_yes * UH_ev_yes_NotNo(UH_ev_no * v0) { // NotNo
    UH_ev_yes * x = malloc(sizeof(UH_ev_yes));
    x->tag = 1;
    x->refc = 1;
    x->case1.v0 = v0;
    return x;
}
static inline void UH_ev_no_decref_body(UH_ev_no * x){
    switch (x->tag) {
        case 3: {
            UH_ev_yes_decref(x->case3.v0);
            break;
        }
    }
}
static void UH_ev_no_decref(UH_ev_no * x){
    if (x != NULL && --(x->refc) == 0) { UH_ev_no_decref_body(x); free(x); }
}
UH_ev_no * UH_ev_no_Never() { // Never
    static UH_ev_no x = { .refc = 1073741823, .tag = 2 };
    return &x;
}
UH_ev_no * UH_ev_no_NotYes(UH_ev_yes * v0) { // NotYes
    UH_ev_no * x = malloc(sizeof(UH_ev_no));
    x->tag = 3;
    x->refc = 1;
    x->case3.v0 = v0;
    return x;
}
static int32_t yes_depth0(UH_ev_yes * v0);
static int32_t no_depth1(UH_ev_no * v0){
    switch (v0->tag) {
        case 2: { // Never
            UH_ev_no_decref(v0);
            return 2l;
            break;
        }
        default: { // NotYes
            UH_ev_yes * v1 = v0->case3.v0;
            if ((v1) != NULL) { (v1)->refc += 2; }
            UH_ev_no_decref(v0);
            int32_t v2 = yes_depth0(v1);
            UH_ev_yes_decref(v1);
            int32_t v3 = 1l + v2;
            return v3;
            break;
        }
    }
}
static int32_t yes_depth0(UH_ev_yes * v0){
    switch (v0->tag) {
        case 0: { // Eps
            UH_ev_yes_decref(v0);
            return 1l;
            break;
        }
        default: { // NotNo
            UH_ev_no * v1 = v0->case1.v0;
            if ((v1) != NULL) { (v1)->refc += 2; }
            UH_ev_yes_decref(v0);
            int32_t v2 = no_depth1(v1);
            UH_ev_no_decref(v1);
            int32_t v3 = 1l + v2;
            return v3;
            break;
        }
    }
}
static int32_t spiral_int_main(void){
    UH_ev_no * v0 = UH_ev_no_Never();
    if ((v0) != NULL) { (v0)->refc++; }
    UH_ev_yes * v1 = UH_ev_yes_NotNo(v0);
    if ((v1) != NULL) { (v1)->refc++; }
    UH_ev_no_decref(v0);
    UH_ev_no * v2 = UH_ev_no_NotYes(v1);
    if ((v2) != NULL) { (v2)->refc++; }
    UH_ev_yes_decref(v1);
    UH_ev_yes * v_v3 = UH_ev_yes_NotNo(v2);
    UH_ev_no_decref(v2);
    return yes_depth0(v_v3);
}
int32_t main(){
    int32_t spiral_result = spiral_int_main();
    if (fflush(stdout) != 0 || ferror(stdout)) { return 1; }
    return spiral_result;
}
