#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
typedef struct UH_var_succ_zero UH_var_succ_zero;
static void UH_var_succ_zero_decref(UH_var_succ_zero * x);
typedef struct UH_term_succ_zero UH_term_succ_zero;
static void UH_term_succ_zero_decref(UH_term_succ_zero * x);
struct UH_var_succ_zero {
    int refc;
    int tag;
    union {
        struct {
            UH_var_succ_zero * v0;
        } case1; // VS
    };
};
struct UH_term_succ_zero {
    int refc;
    int tag;
    union {
        struct {
            UH_var_succ_zero * v0;
        } case0; // Var
        struct {
            UH_term_succ_zero * v0;
        } case1; // Lam
        struct {
            UH_term_succ_zero * v0;
            UH_term_succ_zero * v1;
        } case2; // App
    };
};
static inline void UH_var_succ_zero_decref_body(UH_var_succ_zero * x){
    switch (x->tag) {
        case 1: {
            UH_var_succ_zero_decref(x->case1.v0);
            break;
        }
    }
}
static void UH_var_succ_zero_decref(UH_var_succ_zero * x){
    while (x != NULL && --(x->refc) == 0) {
        UH_var_succ_zero * next = NULL;
        switch (x->tag) {
            case 1: {
                next = x->case1.v0;
                break;
            }
        }
        free(x);
        x = next;
    }
}
UH_var_succ_zero * UH_var_succ_zero_VZ() { // VZ
    static UH_var_succ_zero x = { .refc = 1073741823, .tag = 0 };
    return &x;
}
UH_var_succ_zero * UH_var_succ_zero_VS(UH_var_succ_zero * v0) { // VS
    UH_var_succ_zero * x = malloc(sizeof(UH_var_succ_zero));
    x->tag = 1;
    x->refc = 1;
    x->case1.v0 = v0;
    return x;
}
static inline void UH_term_succ_zero_decref_body(UH_term_succ_zero * x){
    switch (x->tag) {
        case 0: {
            UH_var_succ_zero_decref(x->case0.v0);
            break;
        }
        case 1: {
            UH_term_succ_zero_decref(x->case1.v0);
            break;
        }
        case 2: {
            UH_term_succ_zero_decref(x->case2.v0); UH_term_succ_zero_decref(x->case2.v1);
            break;
        }
    }
}
static void UH_term_succ_zero_decref(UH_term_succ_zero * x){
    while (x != NULL && --(x->refc) == 0) {
        UH_term_succ_zero * next = NULL;
        switch (x->tag) {
            case 0: {
                UH_var_succ_zero_decref(x->case0.v0);
                break;
            }
            case 1: {
                next = x->case1.v0;
                break;
            }
            case 2: {
                UH_term_succ_zero_decref(x->case2.v0);
                next = x->case2.v1;
                break;
            }
        }
        free(x);
        x = next;
    }
}
UH_term_succ_zero * UH_term_succ_zero_Var(UH_var_succ_zero * v0) { // Var
    UH_term_succ_zero * x = malloc(sizeof(UH_term_succ_zero));
    x->tag = 0;
    x->refc = 1;
    x->case0.v0 = v0;
    return x;
}
UH_term_succ_zero * UH_term_succ_zero_Lam(UH_term_succ_zero * v0) { // Lam
    UH_term_succ_zero * x = malloc(sizeof(UH_term_succ_zero));
    x->tag = 1;
    x->refc = 1;
    x->case1.v0 = v0;
    return x;
}
UH_term_succ_zero * UH_term_succ_zero_App(UH_term_succ_zero * v0, UH_term_succ_zero * v1) { // App
    UH_term_succ_zero * x = malloc(sizeof(UH_term_succ_zero));
    x->tag = 2;
    x->refc = 1;
    x->case2.v0 = v0; x->case2.v1 = v1;
    return x;
}
static int32_t size2(UH_term_succ_zero * v0);
static int32_t size3(UH_term_succ_zero * v0){
    switch (v0->tag) {
        case 2: { // App
            UH_term_succ_zero * v5 = v0->case2.v0; UH_term_succ_zero * v6 = v0->case2.v1;
            if ((v5) != NULL) { (v5)->refc += 2; } if ((v6) != NULL) { (v6)->refc++; }
            UH_term_succ_zero_decref(v0);
            int32_t v7 = size3(v5);
            UH_term_succ_zero_decref(v5);
            int32_t v8 = 1l + v7;
            if ((v6) != NULL) { (v6)->refc++; }
            int32_t v9 = size3(v6);
            UH_term_succ_zero_decref(v6);
            int32_t v10 = v8 + v9;
            return v10;
            break;
        }
        case 1: { // Lam
            UH_term_succ_zero * v2 = v0->case1.v0;
            if ((v2) != NULL) { (v2)->refc += 2; }
            UH_term_succ_zero_decref(v0);
            int32_t v3 = size2(v2);
            UH_term_succ_zero_decref(v2);
            int32_t v4 = 1l + v3;
            return v4;
            break;
        }
        default: { // Var
            UH_term_succ_zero_decref(v0);
            return 1l;
            break;
        }
    }
}
static int32_t size2(UH_term_succ_zero * v0){
    switch (v0->tag) {
        case 2: { // App
            UH_term_succ_zero * v5 = v0->case2.v0; UH_term_succ_zero * v6 = v0->case2.v1;
            if ((v5) != NULL) { (v5)->refc += 2; } if ((v6) != NULL) { (v6)->refc++; }
            UH_term_succ_zero_decref(v0);
            int32_t v7 = size3(v5);
            UH_term_succ_zero_decref(v5);
            int32_t v8 = 1l + v7;
            if ((v6) != NULL) { (v6)->refc++; }
            int32_t v9 = size3(v6);
            UH_term_succ_zero_decref(v6);
            int32_t v10 = v8 + v9;
            return v10;
            break;
        }
        case 1: { // Lam
            UH_term_succ_zero * v2 = v0->case1.v0;
            if ((v2) != NULL) { (v2)->refc += 2; }
            UH_term_succ_zero_decref(v0);
            int32_t v3 = size2(v2);
            UH_term_succ_zero_decref(v2);
            int32_t v4 = 1l + v3;
            return v4;
            break;
        }
        default: { // Var
            UH_term_succ_zero_decref(v0);
            return 1l;
            break;
        }
    }
}
static int32_t size1(UH_term_succ_zero * v0){
    switch (v0->tag) {
        case 2: { // App
            UH_term_succ_zero * v5 = v0->case2.v0; UH_term_succ_zero * v6 = v0->case2.v1;
            if ((v5) != NULL) { (v5)->refc += 2; } if ((v6) != NULL) { (v6)->refc++; }
            UH_term_succ_zero_decref(v0);
            int32_t v7 = size1(v5);
            UH_term_succ_zero_decref(v5);
            int32_t v8 = 1l + v7;
            if ((v6) != NULL) { (v6)->refc++; }
            int32_t v9 = size1(v6);
            UH_term_succ_zero_decref(v6);
            int32_t v10 = v8 + v9;
            return v10;
            break;
        }
        case 1: { // Lam
            UH_term_succ_zero * v2 = v0->case1.v0;
            if ((v2) != NULL) { (v2)->refc += 2; }
            UH_term_succ_zero_decref(v0);
            int32_t v3 = size2(v2);
            UH_term_succ_zero_decref(v2);
            int32_t v4 = 1l + v3;
            return v4;
            break;
        }
        default: { // Var
            UH_term_succ_zero_decref(v0);
            return 1l;
            break;
        }
    }
}
static int32_t size0(UH_term_succ_zero * v0){
    switch (v0->tag) {
        case 2: { // App
            UH_term_succ_zero * v5 = v0->case2.v0; UH_term_succ_zero * v6 = v0->case2.v1;
            if ((v5) != NULL) { (v5)->refc += 2; } if ((v6) != NULL) { (v6)->refc++; }
            UH_term_succ_zero_decref(v0);
            int32_t v7 = size1(v5);
            UH_term_succ_zero_decref(v5);
            int32_t v8 = 1l + v7;
            if ((v6) != NULL) { (v6)->refc++; }
            int32_t v9 = size1(v6);
            UH_term_succ_zero_decref(v6);
            int32_t v10 = v8 + v9;
            return v10;
            break;
        }
        case 1: { // Lam
            UH_term_succ_zero * v2 = v0->case1.v0;
            if ((v2) != NULL) { (v2)->refc += 2; }
            UH_term_succ_zero_decref(v0);
            int32_t v3 = size2(v2);
            UH_term_succ_zero_decref(v2);
            int32_t v4 = 1l + v3;
            return v4;
            break;
        }
        default: { // Var
            UH_term_succ_zero_decref(v0);
            return 1l;
            break;
        }
    }
}
static int32_t spiral_int_main(void){
    UH_var_succ_zero * v0 = UH_var_succ_zero_VZ();
    if ((v0) != NULL) { (v0)->refc++; }
    UH_term_succ_zero * v1 = UH_term_succ_zero_Var(v0);
    UH_var_succ_zero_decref(v0);
    UH_var_succ_zero * v2 = UH_var_succ_zero_VZ();
    if ((v2) != NULL) { (v2)->refc++; }
    UH_var_succ_zero * v3 = UH_var_succ_zero_VS(v2);
    if ((v3) != NULL) { (v3)->refc++; }
    UH_var_succ_zero_decref(v2);
    UH_term_succ_zero * v4 = UH_term_succ_zero_Var(v3);
    if ((v4) != NULL) { (v4)->refc++; }
    UH_var_succ_zero_decref(v3);
    UH_term_succ_zero * v5 = UH_term_succ_zero_Lam(v4);
    if ((v1) != NULL) { (v1)->refc++; } if ((v5) != NULL) { (v5)->refc++; }
    UH_term_succ_zero_decref(v4);
    UH_term_succ_zero * v6 = UH_term_succ_zero_App(v1, v5);
    if ((v6) != NULL) { (v6)->refc++; }
    UH_term_succ_zero_decref(v1); UH_term_succ_zero_decref(v5);
    UH_term_succ_zero * t_v7 = UH_term_succ_zero_Lam(v6);
    UH_term_succ_zero_decref(v6);
    return size0(t_v7);
}
int32_t main(){
    int32_t spiral_result = spiral_int_main();
    if (fflush(stdout) != 0 || ferror(stdout)) { return 1; }
    return spiral_result;
}
