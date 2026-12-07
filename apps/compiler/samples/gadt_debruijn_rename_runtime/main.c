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
typedef struct Fun0 Fun0;
struct Fun0{
    int refc;
    void (*decref_fptr)(Fun0 *);
    UH_var_succ_zero * (*fptr)(Fun0 *, UH_var_succ_zero *);
};
typedef struct Closure0 Closure0;
struct Closure0 {
    Fun0 base;
};
typedef struct Fun1 Fun1;
struct Fun1{
    int refc;
    void (*decref_fptr)(Fun1 *);
    UH_var_succ_zero * (*fptr)(Fun1 *, UH_var_succ_zero *);
};
typedef struct Closure1 Closure1;
struct Closure1 {
    Fun1 base;
    Fun0 * v0;
};
typedef struct Fun2 Fun2;
struct Fun2{
    int refc;
    void (*decref_fptr)(Fun2 *);
    UH_var_succ_zero * (*fptr)(Fun2 *, UH_var_succ_zero *);
};
typedef struct Closure2 Closure2;
struct Closure2 {
    Fun2 base;
    Fun1 * v0;
};
typedef struct Closure3 Closure3;
struct Closure3 {
    Fun2 base;
    Fun2 * v0;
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
static inline void ClosureDecrefBody0(Closure0 * x){
    (void)x;
}
static void ClosureDecref0(Fun0 * self){
    Closure0 * x = (Closure0 *) self;
    if (x != NULL && --(x->base.refc) == 0) { ClosureDecrefBody0(x); free(x); }
}
static UH_var_succ_zero * closure0(Fun0 * self, UH_var_succ_zero * v0){
    return UH_var_succ_zero_VS(v0);
}
static Fun0 * ClosureCreate0(){
    Closure0 * x = malloc(sizeof(Closure0));
    x->base.refc = 1;
    x->base.decref_fptr = ClosureDecref0;
    x->base.fptr = closure0;
    return &x->base;
}
static inline void ClosureDecrefBody1(Closure1 * x){
    (x->v0)->decref_fptr(x->v0);
}
static void ClosureDecref1(Fun1 * self){
    Closure1 * x = (Closure1 *) self;
    if (x != NULL && --(x->base.refc) == 0) { ClosureDecrefBody1(x); free(x); }
}
static UH_var_succ_zero * closure1(Fun1 * self, UH_var_succ_zero * v1){
    Closure1 * x = (Closure1 *) self;
    Fun0 * v0 = x->v0;
    switch (v1->tag) {
        case 1: { // VS
            UH_var_succ_zero * inner_v3 = v1->case1.v0;
            if ((inner_v3) != NULL) { (inner_v3)->refc += 2; }
            UH_var_succ_zero_decref(v1);
            UH_var_succ_zero * v4 = v0->fptr(v0, inner_v3);
            UH_var_succ_zero_decref(inner_v3);
            return UH_var_succ_zero_VS(v4);
            break;
        }
        default: { // VZ
            UH_var_succ_zero_decref(v1);
            return UH_var_succ_zero_VZ();
            break;
        }
    }
}
static Fun1 * ClosureCreate1(Fun0 * v0){
    Closure1 * x = malloc(sizeof(Closure1));
    x->base.refc = 1;
    x->base.decref_fptr = ClosureDecref1;
    x->base.fptr = closure1;
    x->v0 = v0;
    return &x->base;
}
static inline void ClosureDecrefBody2(Closure2 * x){
    (x->v0)->decref_fptr(x->v0);
}
static void ClosureDecref2(Fun2 * self){
    Closure2 * x = (Closure2 *) self;
    if (x != NULL && --(x->base.refc) == 0) { ClosureDecrefBody2(x); free(x); }
}
static UH_var_succ_zero * closure2(Fun2 * self, UH_var_succ_zero * v1){
    Closure2 * x = (Closure2 *) self;
    Fun1 * v0 = x->v0;
    switch (v1->tag) {
        case 1: { // VS
            UH_var_succ_zero * inner_v3 = v1->case1.v0;
            if ((inner_v3) != NULL) { (inner_v3)->refc += 2; }
            UH_var_succ_zero_decref(v1);
            UH_var_succ_zero * v4 = v0->fptr(v0, inner_v3);
            UH_var_succ_zero_decref(inner_v3);
            return UH_var_succ_zero_VS(v4);
            break;
        }
        default: { // VZ
            UH_var_succ_zero_decref(v1);
            return UH_var_succ_zero_VZ();
            break;
        }
    }
}
static Fun2 * ClosureCreate2(Fun1 * v0){
    Closure2 * x = malloc(sizeof(Closure2));
    x->base.refc = 1;
    x->base.decref_fptr = ClosureDecref2;
    x->base.fptr = closure2;
    x->v0 = v0;
    return &x->base;
}
static inline void ClosureDecrefBody3(Closure3 * x){
    (x->v0)->decref_fptr(x->v0);
}
static void ClosureDecref3(Fun2 * self){
    Closure3 * x = (Closure3 *) self;
    if (x != NULL && --(x->base.refc) == 0) { ClosureDecrefBody3(x); free(x); }
}
static UH_var_succ_zero * closure3(Fun2 * self, UH_var_succ_zero * v1){
    Closure3 * x = (Closure3 *) self;
    Fun2 * v0 = x->v0;
    switch (v1->tag) {
        case 1: { // VS
            UH_var_succ_zero * inner_v3 = v1->case1.v0;
            if ((inner_v3) != NULL) { (inner_v3)->refc += 2; }
            UH_var_succ_zero_decref(v1);
            UH_var_succ_zero * v4 = v0->fptr(v0, inner_v3);
            UH_var_succ_zero_decref(inner_v3);
            return UH_var_succ_zero_VS(v4);
            break;
        }
        default: { // VZ
            UH_var_succ_zero_decref(v1);
            return UH_var_succ_zero_VZ();
            break;
        }
    }
}
static Fun2 * ClosureCreate3(Fun2 * v0){
    Closure3 * x = malloc(sizeof(Closure3));
    x->base.refc = 1;
    x->base.decref_fptr = ClosureDecref3;
    x->base.fptr = closure3;
    x->v0 = v0;
    return &x->base;
}
static UH_term_succ_zero * rename4(Fun2 * v0, UH_term_succ_zero * v1);
static UH_term_succ_zero * rename5(Fun2 * v0, UH_term_succ_zero * v1){
    switch (v1->tag) {
        case 2: { // App
            UH_term_succ_zero * v9 = v1->case2.v0; UH_term_succ_zero * v10 = v1->case2.v1;
            if ((v0) != NULL) { (v0)->refc++; } if ((v9) != NULL) { (v9)->refc += 2; } if ((v10) != NULL) { (v10)->refc++; }
            UH_term_succ_zero_decref(v1);
            UH_term_succ_zero * v11 = rename5(v0, v9);
            if ((v0) != NULL) { (v0)->refc++; } if ((v10) != NULL) { (v10)->refc++; }
            UH_term_succ_zero_decref(v9);
            UH_term_succ_zero * v12 = rename5(v0, v10);
            (v0)->decref_fptr(v0); UH_term_succ_zero_decref(v10);
            return UH_term_succ_zero_App(v11, v12);
            break;
        }
        case 1: { // Lam
            UH_term_succ_zero * v5 = v1->case1.v0;
            if ((v0) != NULL) { (v0)->refc++; } if ((v5) != NULL) { (v5)->refc++; }
            UH_term_succ_zero_decref(v1);
            Fun2 * v6 = ClosureCreate3(v0);
            if ((v5) != NULL) { (v5)->refc++; } if ((v6) != NULL) { (v6)->refc++; }
            (v0)->decref_fptr(v0);
            UH_term_succ_zero * v7 = rename4(v6, v5);
            UH_term_succ_zero_decref(v5); (v6)->decref_fptr(v6);
            return UH_term_succ_zero_Lam(v7);
            break;
        }
        default: { // Var
            UH_var_succ_zero * v2 = v1->case0.v0;
            if ((v2) != NULL) { (v2)->refc += 2; }
            UH_term_succ_zero_decref(v1);
            UH_var_succ_zero * v3 = v0->fptr(v0, v2);
            (v0)->decref_fptr(v0); UH_var_succ_zero_decref(v2);
            return UH_term_succ_zero_Var(v3);
            break;
        }
    }
}
static UH_term_succ_zero * rename4(Fun2 * v0, UH_term_succ_zero * v1){
    switch (v1->tag) {
        case 2: { // App
            UH_term_succ_zero * v9 = v1->case2.v0; UH_term_succ_zero * v10 = v1->case2.v1;
            if ((v0) != NULL) { (v0)->refc++; } if ((v9) != NULL) { (v9)->refc += 2; } if ((v10) != NULL) { (v10)->refc++; }
            UH_term_succ_zero_decref(v1);
            UH_term_succ_zero * v11 = rename5(v0, v9);
            if ((v0) != NULL) { (v0)->refc++; } if ((v10) != NULL) { (v10)->refc++; }
            UH_term_succ_zero_decref(v9);
            UH_term_succ_zero * v12 = rename5(v0, v10);
            (v0)->decref_fptr(v0); UH_term_succ_zero_decref(v10);
            return UH_term_succ_zero_App(v11, v12);
            break;
        }
        case 1: { // Lam
            UH_term_succ_zero * v5 = v1->case1.v0;
            if ((v0) != NULL) { (v0)->refc++; } if ((v5) != NULL) { (v5)->refc++; }
            UH_term_succ_zero_decref(v1);
            Fun2 * v6 = ClosureCreate3(v0);
            if ((v5) != NULL) { (v5)->refc++; } if ((v6) != NULL) { (v6)->refc++; }
            (v0)->decref_fptr(v0);
            UH_term_succ_zero * v7 = rename4(v6, v5);
            UH_term_succ_zero_decref(v5); (v6)->decref_fptr(v6);
            return UH_term_succ_zero_Lam(v7);
            break;
        }
        default: { // Var
            UH_var_succ_zero * v2 = v1->case0.v0;
            if ((v2) != NULL) { (v2)->refc += 2; }
            UH_term_succ_zero_decref(v1);
            UH_var_succ_zero * v3 = v0->fptr(v0, v2);
            (v0)->decref_fptr(v0); UH_var_succ_zero_decref(v2);
            return UH_term_succ_zero_Var(v3);
            break;
        }
    }
}
static UH_term_succ_zero * rename3(Fun1 * v0, UH_term_succ_zero * v1){
    switch (v1->tag) {
        case 2: { // App
            UH_term_succ_zero * v9 = v1->case2.v0; UH_term_succ_zero * v10 = v1->case2.v1;
            if ((v0) != NULL) { (v0)->refc++; } if ((v9) != NULL) { (v9)->refc += 2; } if ((v10) != NULL) { (v10)->refc++; }
            UH_term_succ_zero_decref(v1);
            UH_term_succ_zero * v11 = rename3(v0, v9);
            if ((v0) != NULL) { (v0)->refc++; } if ((v10) != NULL) { (v10)->refc++; }
            UH_term_succ_zero_decref(v9);
            UH_term_succ_zero * v12 = rename3(v0, v10);
            (v0)->decref_fptr(v0); UH_term_succ_zero_decref(v10);
            return UH_term_succ_zero_App(v11, v12);
            break;
        }
        case 1: { // Lam
            UH_term_succ_zero * v5 = v1->case1.v0;
            if ((v0) != NULL) { (v0)->refc++; } if ((v5) != NULL) { (v5)->refc++; }
            UH_term_succ_zero_decref(v1);
            Fun2 * v6 = ClosureCreate2(v0);
            if ((v5) != NULL) { (v5)->refc++; } if ((v6) != NULL) { (v6)->refc++; }
            (v0)->decref_fptr(v0);
            UH_term_succ_zero * v7 = rename4(v6, v5);
            UH_term_succ_zero_decref(v5); (v6)->decref_fptr(v6);
            return UH_term_succ_zero_Lam(v7);
            break;
        }
        default: { // Var
            UH_var_succ_zero * v2 = v1->case0.v0;
            if ((v2) != NULL) { (v2)->refc += 2; }
            UH_term_succ_zero_decref(v1);
            UH_var_succ_zero * v3 = v0->fptr(v0, v2);
            (v0)->decref_fptr(v0); UH_var_succ_zero_decref(v2);
            return UH_term_succ_zero_Var(v3);
            break;
        }
    }
}
static UH_term_succ_zero * rename2(Fun1 * v0, UH_term_succ_zero * v1){
    switch (v1->tag) {
        case 2: { // App
            UH_term_succ_zero * v9 = v1->case2.v0; UH_term_succ_zero * v10 = v1->case2.v1;
            if ((v0) != NULL) { (v0)->refc++; } if ((v9) != NULL) { (v9)->refc += 2; } if ((v10) != NULL) { (v10)->refc++; }
            UH_term_succ_zero_decref(v1);
            UH_term_succ_zero * v11 = rename3(v0, v9);
            if ((v0) != NULL) { (v0)->refc++; } if ((v10) != NULL) { (v10)->refc++; }
            UH_term_succ_zero_decref(v9);
            UH_term_succ_zero * v12 = rename3(v0, v10);
            (v0)->decref_fptr(v0); UH_term_succ_zero_decref(v10);
            return UH_term_succ_zero_App(v11, v12);
            break;
        }
        case 1: { // Lam
            UH_term_succ_zero * v5 = v1->case1.v0;
            if ((v0) != NULL) { (v0)->refc++; } if ((v5) != NULL) { (v5)->refc++; }
            UH_term_succ_zero_decref(v1);
            Fun2 * v6 = ClosureCreate2(v0);
            if ((v5) != NULL) { (v5)->refc++; } if ((v6) != NULL) { (v6)->refc++; }
            (v0)->decref_fptr(v0);
            UH_term_succ_zero * v7 = rename4(v6, v5);
            UH_term_succ_zero_decref(v5); (v6)->decref_fptr(v6);
            return UH_term_succ_zero_Lam(v7);
            break;
        }
        default: { // Var
            UH_var_succ_zero * v2 = v1->case0.v0;
            if ((v2) != NULL) { (v2)->refc += 2; }
            UH_term_succ_zero_decref(v1);
            UH_var_succ_zero * v3 = v0->fptr(v0, v2);
            (v0)->decref_fptr(v0); UH_var_succ_zero_decref(v2);
            return UH_term_succ_zero_Var(v3);
            break;
        }
    }
}
static UH_term_succ_zero * rename1(Fun0 * v0, UH_term_succ_zero * v1){
    switch (v1->tag) {
        case 2: { // App
            UH_term_succ_zero * v9 = v1->case2.v0; UH_term_succ_zero * v10 = v1->case2.v1;
            if ((v0) != NULL) { (v0)->refc++; } if ((v9) != NULL) { (v9)->refc += 2; } if ((v10) != NULL) { (v10)->refc++; }
            UH_term_succ_zero_decref(v1);
            UH_term_succ_zero * v11 = rename1(v0, v9);
            if ((v0) != NULL) { (v0)->refc++; } if ((v10) != NULL) { (v10)->refc++; }
            UH_term_succ_zero_decref(v9);
            UH_term_succ_zero * v12 = rename1(v0, v10);
            (v0)->decref_fptr(v0); UH_term_succ_zero_decref(v10);
            return UH_term_succ_zero_App(v11, v12);
            break;
        }
        case 1: { // Lam
            UH_term_succ_zero * v5 = v1->case1.v0;
            if ((v0) != NULL) { (v0)->refc++; } if ((v5) != NULL) { (v5)->refc++; }
            UH_term_succ_zero_decref(v1);
            Fun1 * v6 = ClosureCreate1(v0);
            if ((v5) != NULL) { (v5)->refc++; } if ((v6) != NULL) { (v6)->refc++; }
            (v0)->decref_fptr(v0);
            UH_term_succ_zero * v7 = rename2(v6, v5);
            UH_term_succ_zero_decref(v5); (v6)->decref_fptr(v6);
            return UH_term_succ_zero_Lam(v7);
            break;
        }
        default: { // Var
            UH_var_succ_zero * v2 = v1->case0.v0;
            if ((v2) != NULL) { (v2)->refc += 2; }
            UH_term_succ_zero_decref(v1);
            UH_var_succ_zero * v3 = v0->fptr(v0, v2);
            (v0)->decref_fptr(v0); UH_var_succ_zero_decref(v2);
            return UH_term_succ_zero_Var(v3);
            break;
        }
    }
}
static UH_term_succ_zero * rename0(Fun0 * v0, UH_term_succ_zero * v1){
    switch (v1->tag) {
        case 2: { // App
            UH_term_succ_zero * v9 = v1->case2.v0; UH_term_succ_zero * v10 = v1->case2.v1;
            if ((v0) != NULL) { (v0)->refc++; } if ((v9) != NULL) { (v9)->refc += 2; } if ((v10) != NULL) { (v10)->refc++; }
            UH_term_succ_zero_decref(v1);
            UH_term_succ_zero * v11 = rename1(v0, v9);
            if ((v0) != NULL) { (v0)->refc++; } if ((v10) != NULL) { (v10)->refc++; }
            UH_term_succ_zero_decref(v9);
            UH_term_succ_zero * v12 = rename1(v0, v10);
            (v0)->decref_fptr(v0); UH_term_succ_zero_decref(v10);
            return UH_term_succ_zero_App(v11, v12);
            break;
        }
        case 1: { // Lam
            UH_term_succ_zero * v5 = v1->case1.v0;
            if ((v0) != NULL) { (v0)->refc++; } if ((v5) != NULL) { (v5)->refc++; }
            UH_term_succ_zero_decref(v1);
            Fun1 * v6 = ClosureCreate1(v0);
            if ((v5) != NULL) { (v5)->refc++; } if ((v6) != NULL) { (v6)->refc++; }
            (v0)->decref_fptr(v0);
            UH_term_succ_zero * v7 = rename2(v6, v5);
            UH_term_succ_zero_decref(v5); (v6)->decref_fptr(v6);
            return UH_term_succ_zero_Lam(v7);
            break;
        }
        default: { // Var
            UH_var_succ_zero * v2 = v1->case0.v0;
            if ((v2) != NULL) { (v2)->refc += 2; }
            UH_term_succ_zero_decref(v1);
            UH_var_succ_zero * v3 = v0->fptr(v0, v2);
            (v0)->decref_fptr(v0); UH_var_succ_zero_decref(v2);
            return UH_term_succ_zero_Var(v3);
            break;
        }
    }
}
static int32_t size8(UH_term_succ_zero * v0);
static int32_t size9(UH_term_succ_zero * v0){
    switch (v0->tag) {
        case 2: { // App
            UH_term_succ_zero * v5 = v0->case2.v0; UH_term_succ_zero * v6 = v0->case2.v1;
            if ((v5) != NULL) { (v5)->refc += 2; } if ((v6) != NULL) { (v6)->refc++; }
            UH_term_succ_zero_decref(v0);
            int32_t v7 = size9(v5);
            UH_term_succ_zero_decref(v5);
            int32_t v8 = 1l + v7;
            if ((v6) != NULL) { (v6)->refc++; }
            int32_t v9 = size9(v6);
            UH_term_succ_zero_decref(v6);
            int32_t v10 = v8 + v9;
            return v10;
            break;
        }
        case 1: { // Lam
            UH_term_succ_zero * v2 = v0->case1.v0;
            if ((v2) != NULL) { (v2)->refc += 2; }
            UH_term_succ_zero_decref(v0);
            int32_t v3 = size8(v2);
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
static int32_t size8(UH_term_succ_zero * v0){
    switch (v0->tag) {
        case 2: { // App
            UH_term_succ_zero * v5 = v0->case2.v0; UH_term_succ_zero * v6 = v0->case2.v1;
            if ((v5) != NULL) { (v5)->refc += 2; } if ((v6) != NULL) { (v6)->refc++; }
            UH_term_succ_zero_decref(v0);
            int32_t v7 = size9(v5);
            UH_term_succ_zero_decref(v5);
            int32_t v8 = 1l + v7;
            if ((v6) != NULL) { (v6)->refc++; }
            int32_t v9 = size9(v6);
            UH_term_succ_zero_decref(v6);
            int32_t v10 = v8 + v9;
            return v10;
            break;
        }
        case 1: { // Lam
            UH_term_succ_zero * v2 = v0->case1.v0;
            if ((v2) != NULL) { (v2)->refc += 2; }
            UH_term_succ_zero_decref(v0);
            int32_t v3 = size8(v2);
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
static int32_t size7(UH_term_succ_zero * v0){
    switch (v0->tag) {
        case 2: { // App
            UH_term_succ_zero * v5 = v0->case2.v0; UH_term_succ_zero * v6 = v0->case2.v1;
            if ((v5) != NULL) { (v5)->refc += 2; } if ((v6) != NULL) { (v6)->refc++; }
            UH_term_succ_zero_decref(v0);
            int32_t v7 = size7(v5);
            UH_term_succ_zero_decref(v5);
            int32_t v8 = 1l + v7;
            if ((v6) != NULL) { (v6)->refc++; }
            int32_t v9 = size7(v6);
            UH_term_succ_zero_decref(v6);
            int32_t v10 = v8 + v9;
            return v10;
            break;
        }
        case 1: { // Lam
            UH_term_succ_zero * v2 = v0->case1.v0;
            if ((v2) != NULL) { (v2)->refc += 2; }
            UH_term_succ_zero_decref(v0);
            int32_t v3 = size8(v2);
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
static int32_t size6(UH_term_succ_zero * v0){
    switch (v0->tag) {
        case 2: { // App
            UH_term_succ_zero * v5 = v0->case2.v0; UH_term_succ_zero * v6 = v0->case2.v1;
            if ((v5) != NULL) { (v5)->refc += 2; } if ((v6) != NULL) { (v6)->refc++; }
            UH_term_succ_zero_decref(v0);
            int32_t v7 = size7(v5);
            UH_term_succ_zero_decref(v5);
            int32_t v8 = 1l + v7;
            if ((v6) != NULL) { (v6)->refc++; }
            int32_t v9 = size7(v6);
            UH_term_succ_zero_decref(v6);
            int32_t v10 = v8 + v9;
            return v10;
            break;
        }
        case 1: { // Lam
            UH_term_succ_zero * v2 = v0->case1.v0;
            if ((v2) != NULL) { (v2)->refc += 2; }
            UH_term_succ_zero_decref(v0);
            int32_t v3 = size8(v2);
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
    Fun0 * ren_v8 = ClosureCreate0();
    if ((t_v7) != NULL) { (t_v7)->refc++; } if ((ren_v8) != NULL) { (ren_v8)->refc++; }
    UH_term_succ_zero * weakened_v9 = rename0(ren_v8, t_v7);
    UH_term_succ_zero_decref(t_v7); (ren_v8)->decref_fptr(ren_v8);
    return size6(weakened_v9);
}
int32_t main(){
    int32_t spiral_result = spiral_int_main();
    if (fflush(stdout) != 0 || ferror(stdout)) { return 1; }
    return spiral_result;
}
