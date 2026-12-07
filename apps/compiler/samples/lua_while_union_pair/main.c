#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
typedef struct UH_list_i32 UH_list_i32;
static void UH_list_i32_decref(UH_list_i32 * x);
typedef struct {
    int refc;
    uint32_t len;
    int32_t ptr[];
} Array0;
typedef struct {
    int refc;
    int32_t v0;
} Mut0;
typedef struct {
    int refc;
    int32_t v0;
} Mut1;
struct UH_list_i32 {
    int refc;
    int tag;
    union {
        struct {
            UH_list_i32 * v1;
            int32_t v0;
        } case1; // Cons
    };
};
typedef struct {
    int refc;
    UH_list_i32 * v0;
} Mut2;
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
static inline void MutDecrefBody0(Mut0 * x){
    (void)x;
}
static void MutDecref0(Mut0 * x){
    if (x != NULL && --(x->refc) == 0) { MutDecrefBody0(x); free(x); }
}
static Mut0 * MutCreate0(int32_t v0){
    Mut0 * x = malloc(sizeof(Mut0));
    x->refc = 1;
    x->v0 = v0;
    return x;
}
static bool method_while0(Mut0 * v0){
    int32_t v1 = v0->v0;
    bool v2 = v1 < 3l;
    return v2;
}
static inline void AssignArray0(int32_t * a, int32_t b){
    *a = b;
}
static inline void AssignMut0(int32_t * a0, int32_t b0){
    *a0 = b0;
}
static inline void MutDecrefBody1(Mut1 * x){
    (void)x;
}
static void MutDecref1(Mut1 * x){
    if (x != NULL && --(x->refc) == 0) { MutDecrefBody1(x); free(x); }
}
static Mut1 * MutCreate1(int32_t v0){
    Mut1 * x = malloc(sizeof(Mut1));
    x->refc = 1;
    x->v0 = v0;
    return x;
}
static inline void UH_list_i32_decref_body(UH_list_i32 * x){
    switch (x->tag) {
        case 1: {
            UH_list_i32_decref(x->case1.v1);
            break;
        }
    }
}
static void UH_list_i32_decref(UH_list_i32 * x){
    while (x != NULL && --(x->refc) == 0) {
        UH_list_i32 * next = NULL;
        switch (x->tag) {
            case 1: {
                next = x->case1.v1;
                break;
            }
        }
        free(x);
        x = next;
    }
}
UH_list_i32 * UH_list_i32_Nil() { // Nil
    static UH_list_i32 x = { .refc = 1073741823, .tag = 0 };
    return &x;
}
UH_list_i32 * UH_list_i32_Cons(int32_t v0, UH_list_i32 * v1) { // Cons
    UH_list_i32 * x = malloc(sizeof(UH_list_i32));
    x->tag = 1;
    x->refc = 1;
    x->case1.v0 = v0; x->case1.v1 = v1;
    return x;
}
static inline void MutDecrefBody2(Mut2 * x){
    UH_list_i32_decref(x->v0);
}
static void MutDecref2(Mut2 * x){
    if (x != NULL && --(x->refc) == 0) { MutDecrefBody2(x); free(x); }
}
static Mut2 * MutCreate2(UH_list_i32 * v0){
    Mut2 * x = malloc(sizeof(Mut2));
    x->refc = 1;
    x->v0 = v0;
    return x;
}
static bool method_while1(Mut1 * v0){
    int32_t v1 = v0->v0;
    bool v2 = v1 < 4l;
    return v2;
}
static inline void AssignMut1(UH_list_i32 * * a0, UH_list_i32 * b0){
    if ((b0) != NULL) { (b0)->refc++; }
    UH_list_i32_decref(*a0);
    *a0 = b0;
}
static int32_t spiral_int_main(void){
    Array0 * v0 = ArrayCreate0(3l, true);
    Mut0 * v1 = MutCreate0(0l);
    while (method_while0(v1)){
        int32_t v3 = v1->v0;
        int32_t v4 = v3 * 5l;
        AssignArray0(&(v0->ptr[v3]), v4);
        int32_t v5 = v3 + 1l;
        AssignMut0(&(v1->v0), v5);
    }
    MutDecref0(v1);
    Mut1 * v6 = MutCreate1(0l);
    Mut1 * v7 = MutCreate1(0l);
    UH_list_i32 * v8 = UH_list_i32_Nil();
    if ((v8) != NULL) { (v8)->refc++; }
    Mut2 * v9 = MutCreate2(v8);
    UH_list_i32_decref(v8);
    while (method_while1(v6)){
        int32_t v11 = v6->v0;
        int32_t v12 = v11 % 2l;
        bool v13 = v12 == 1l;
        if (v13){
            int32_t v14 = v7->v0;
            int32_t v15 = v14 + 1l;
            AssignMut0(&(v7->v0), v15);
        } else {
        }
        UH_list_i32 * v16 = v9->v0;
        if ((v16) != NULL) { (v16)->refc += 2; }
        UH_list_i32 * v17 = UH_list_i32_Cons(v11, v16);
        UH_list_i32_decref(v16);
        AssignMut1(&(v9->v0), v17);
        UH_list_i32_decref(v17);
        int32_t v18 = v11 + 1l;
        AssignMut0(&(v6->v0), v18);
    }
    MutDecref1(v6);
    UH_list_i32 * v19 = v9->v0;
    if ((v19) != NULL) { (v19)->refc++; }
    MutDecref2(v9);
    int32_t v38;
    switch (v19->tag) {
        case 1: { // Cons
            int32_t v20 = v19->case1.v0; UH_list_i32 * v21 = v19->case1.v1;
            if ((v21) != NULL) { (v21)->refc++; }
            switch (v21->tag) {
                case 1: { // Cons
                    int32_t v22 = v21->case1.v0; UH_list_i32 * v23 = v21->case1.v1;
                    if ((v23) != NULL) { (v23)->refc++; }
                    UH_list_i32_decref(v21);
                    switch (v23->tag) {
                        case 1: { // Cons
                            int32_t v24 = v23->case1.v0; UH_list_i32 * v25 = v23->case1.v1;
                            if ((v25) != NULL) { (v25)->refc++; }
                            UH_list_i32_decref(v23);
                            switch (v25->tag) {
                                case 1: { // Cons
                                    int32_t v26 = v25->case1.v0; UH_list_i32 * v27 = v25->case1.v1;
                                    if ((v27) != NULL) { (v27)->refc++; }
                                    UH_list_i32_decref(v25);
                                    switch (v27->tag) {
                                        case 0: { // Nil
                                            UH_list_i32_decref(v27);
                                            int32_t v28 = v20 * 64l;
                                            int32_t v29 = v22 * 16l;
                                            int32_t v30 = v28 + v29;
                                            int32_t v31 = v24 * 4l;
                                            int32_t v32 = v30 + v31;
                                            int32_t v33 = v32 + v26;
                                            v38 = v33;
                                            break;
                                        }
                                        default: {
                                            UH_list_i32_decref(v27);
                                            v38 = -1l;
                                        }
                                    }
                                    break;
                                }
                                default: {
                                    UH_list_i32_decref(v25);
                                    v38 = -1l;
                                }
                            }
                            break;
                        }
                        default: {
                            UH_list_i32_decref(v23);
                            v38 = -1l;
                        }
                    }
                    break;
                }
                default: {
                    UH_list_i32_decref(v21);
                    v38 = -1l;
                }
            }
            break;
        }
        default: {
            v38 = -1l;
        }
    }
    UH_list_i32_decref(v19);
    int32_t v39 = v7->v0;
    MutDecref1(v7);
    int32_t v40 = v38 + v39;
    int32_t v41 = v0->ptr[2l];
    int32_t v42 = v40 + v41;
    int32_t v43 = v0->ptr[1l];
    ArrayDecref0(v0);
    int32_t v44 = v42 - v43;
    return v44;
}
int32_t main(){
    int32_t spiral_result = spiral_int_main();
    if (fflush(stdout) != 0 || ferror(stdout)) { return 1; }
    return spiral_result;
}
