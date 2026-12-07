#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
typedef struct {
    int refc;
    uint32_t len;
    char ptr[];
} Array0;
typedef Array0 String;
typedef struct {
    int refc;
    String * v1;
    int32_t v0;
} Heap0;
typedef struct {
    int refc;
    Heap0 * v0;
    Heap0 * v1;
} Heap1;
typedef struct {
    int refc;
    Heap1 * v0;
    int32_t v1;
} Heap2;
typedef struct {
    int tag;
    union {
        struct {
            Heap2 * v0;
        } case1; // Held
    };
} US_slot;
typedef struct {
    int refc;
    US_slot v0;
} Heap3;
typedef struct {
    int tag;
    union {
        struct {
            Heap3 * v0;
        } case1; // Box
    };
} US_wrap;
typedef struct {
    int refc;
    US_wrap v0;
} Heap4;
typedef struct {
    int refc;
    uint32_t len;
    Heap4 * ptr[];
} Array1;
static inline void ArrayDecrefBody0(Array0 * x){
    (void)x;
}
static void ArrayDecref0(Array0 * x){
    if (x != NULL && --(x->refc) == 0) { ArrayDecrefBody0(x); free(x); }
}
static Array0 * ArrayCreate0(uint32_t len, bool init_at_zero){
    uint32_t size = sizeof(Array0) + sizeof(char) * len;
    Array0 * x = malloc(size);
    if (init_at_zero) { memset(x,0,size); }
    x->refc = 1;
    x->len = len;
    return x;
}
static Array0 * ArrayLit0(uint32_t len, char * ptr){
    Array0 * x = ArrayCreate0(len, false);
    memcpy(x->ptr, ptr, sizeof(char) * len);
    return x;
}
static inline void StringDecref(String * x){
    return ArrayDecref0(x);
}
static inline String * StringLit(uint32_t len, char * ptr){
    return ArrayLit0(len, ptr);
}
static inline void HeapDecrefBody0(Heap0 * x){
    StringDecref(x->v1);
}
static void HeapDecref0(Heap0 * x){
    if (x != NULL && --(x->refc) == 0) { HeapDecrefBody0(x); free(x); }
}
static Heap0 * HeapCreate0(int32_t v0, String * v1){
    Heap0 * x = malloc(sizeof(Heap0));
    x->refc = 1;
    x->v0 = v0; x->v1 = v1;
    return x;
}
static inline void HeapDecrefBody1(Heap1 * x){
    HeapDecref0(x->v0); HeapDecref0(x->v1);
}
static void HeapDecref1(Heap1 * x){
    if (x != NULL && --(x->refc) == 0) { HeapDecrefBody1(x); free(x); }
}
static Heap1 * HeapCreate1(Heap0 * v0, Heap0 * v1){
    Heap1 * x = malloc(sizeof(Heap1));
    x->refc = 1;
    x->v0 = v0; x->v1 = v1;
    return x;
}
static inline void HeapDecrefBody2(Heap2 * x){
    HeapDecref1(x->v0);
}
static void HeapDecref2(Heap2 * x){
    if (x != NULL && --(x->refc) == 0) { HeapDecrefBody2(x); free(x); }
}
static Heap2 * HeapCreate2(Heap1 * v0, int32_t v1){
    Heap2 * x = malloc(sizeof(Heap2));
    x->refc = 1;
    x->v0 = v0; x->v1 = v1;
    return x;
}
static inline void US_slot_incref_body(US_slot * x){
    switch (x->tag) {
        case 1: {
            if ((x->case1.v0) != NULL) { (x->case1.v0)->refc++; }
            break;
        }
    }
}
static inline void US_slot_decref_body(US_slot * x){
    switch (x->tag) {
        case 1: {
            HeapDecref2(x->case1.v0);
            break;
        }
    }
}
void US_slot_incref(US_slot * x){ US_slot_incref_body(x); }
void US_slot_decref(US_slot * x){ US_slot_decref_body(x); }
US_slot US_slot_None() { // None
    US_slot x;
    x.tag = 0;
    return x;
}
US_slot US_slot_Held(Heap2 * v0) { // Held
    US_slot x;
    x.tag = 1;
    x.case1.v0 = v0;
    return x;
}
static inline void HeapDecrefBody3(Heap3 * x){
    US_slot_decref(&(x->v0));
}
static void HeapDecref3(Heap3 * x){
    if (x != NULL && --(x->refc) == 0) { HeapDecrefBody3(x); free(x); }
}
static Heap3 * HeapCreate3(US_slot v0){
    Heap3 * x = malloc(sizeof(Heap3));
    x->refc = 1;
    x->v0 = v0;
    return x;
}
static inline void US_wrap_incref_body(US_wrap * x){
    switch (x->tag) {
        case 1: {
            if ((x->case1.v0) != NULL) { (x->case1.v0)->refc++; }
            break;
        }
    }
}
static inline void US_wrap_decref_body(US_wrap * x){
    switch (x->tag) {
        case 1: {
            HeapDecref3(x->case1.v0);
            break;
        }
    }
}
void US_wrap_incref(US_wrap * x){ US_wrap_incref_body(x); }
void US_wrap_decref(US_wrap * x){ US_wrap_decref_body(x); }
US_wrap US_wrap_Absent() { // Absent
    US_wrap x;
    x.tag = 0;
    return x;
}
US_wrap US_wrap_Box(Heap3 * v0) { // Box
    US_wrap x;
    x.tag = 1;
    x.case1.v0 = v0;
    return x;
}
static inline void HeapDecrefBody4(Heap4 * x){
    US_wrap_decref(&(x->v0));
}
static void HeapDecref4(Heap4 * x){
    if (x != NULL && --(x->refc) == 0) { HeapDecrefBody4(x); free(x); }
}
static Heap4 * HeapCreate4(US_wrap v0){
    Heap4 * x = malloc(sizeof(Heap4));
    x->refc = 1;
    x->v0 = v0;
    return x;
}
static inline void ArrayDecrefBody1(Array1 * x){
    uint32_t len = x->len;
    Heap4 * * ptr = x->ptr;
    for (uint32_t i=0; i < len; i++){
        Heap4 * v = ptr[i];
        HeapDecref4(v);
    }
}
static void ArrayDecref1(Array1 * x){
    if (x != NULL && --(x->refc) == 0) { ArrayDecrefBody1(x); free(x); }
}
static Array1 * ArrayCreate1(uint32_t len, bool init_at_zero){
    uint32_t size = sizeof(Array1) + sizeof(Heap4 *) * len;
    Array1 * x = malloc(size);
    if (init_at_zero) { memset(x,0,size); }
    x->refc = 1;
    x->len = len;
    return x;
}
static Array1 * ArrayLit1(uint32_t len, Heap4 * * ptr){
    Array1 * x = ArrayCreate1(len, false);
    memcpy(x->ptr, ptr, sizeof(Heap4 *) * len);
        for (uint32_t i=0; i < len; i++){
            Heap4 * v = ptr[i];
            if ((v) != NULL) { (v)->refc++; }
        }
    return x;
}
static inline void AssignArray0(Heap4 * * a, Heap4 * b){
    if ((b) != NULL) { (b)->refc++; }
    HeapDecref4(*a);
    *a = b;
}
static int32_t score0(US_wrap v0){
    switch (v0.tag) {
        case 0: { // Absent
            US_wrap_decref(&(v0));
            return 1l;
            break;
        }
        default: { // Box
            Heap3 * v1 = v0.case1.v0;
            if ((v1) != NULL) { (v1)->refc++; }
            US_wrap_decref(&(v0));
            US_slot v2 = v1->v0;
            US_slot_incref(&(v2));
            HeapDecref3(v1);
            switch (v2.tag) {
                case 1: { // Held
                    Heap2 * v3 = v2.case1.v0;
                    if ((v3) != NULL) { (v3)->refc++; }
                    US_slot_decref(&(v2));
                    Heap1 * v4; int32_t v5;
                    v4 = v3->v0; v5 = v3->v1;
                    if ((v4) != NULL) { (v4)->refc++; }
                    HeapDecref2(v3);
                    Heap0 * v6; Heap0 * v7;
                    v6 = v4->v0; v7 = v4->v1;
                    if ((v6) != NULL) { (v6)->refc++; } if ((v7) != NULL) { (v7)->refc++; }
                    HeapDecref1(v4);
                    int32_t v8; String * v9;
                    v8 = v6->v0; v9 = v6->v1;
                    if ((v9) != NULL) { (v9)->refc++; }
                    HeapDecref0(v6);
                    int32_t v10; String * v11;
                    v10 = v7->v0; v11 = v7->v1;
                    if ((v11) != NULL) { (v11)->refc++; }
                    HeapDecref0(v7);
                    bool v12 = v8 == 7l;
                    bool v14;
                    if (v12){
                        bool v13 = strcmp(v9->ptr, "hi") == 0;
                        v14 = v13;
                    } else {
                        v14 = false;
                    }
                    StringDecref(v9);
                    bool v16;
                    if (v14){
                        bool v15 = v10 == 4l;
                        v16 = v15;
                    } else {
                        v16 = false;
                    }
                    bool v18;
                    if (v16){
                        bool v17 = strcmp(v11->ptr, "yo") == 0;
                        v18 = v17;
                    } else {
                        v18 = false;
                    }
                    StringDecref(v11);
                    bool v20;
                    if (v18){
                        bool v19 = v5 == 2l;
                        v20 = v19;
                    } else {
                        v20 = false;
                    }
                    if (v20){
                        return 0l;
                    } else {
                        return 1l;
                    }
                    break;
                }
                default: { // None
                    US_slot_decref(&(v2));
                    return 1l;
                    break;
                }
            }
            break;
        }
    }
}
static int32_t score_b1(US_wrap v0){
    switch (v0.tag) {
        case 0: { // Absent
            US_wrap_decref(&(v0));
            return 1l;
            break;
        }
        default: { // Box
            Heap3 * v1 = v0.case1.v0;
            if ((v1) != NULL) { (v1)->refc++; }
            US_wrap_decref(&(v0));
            US_slot v2 = v1->v0;
            US_slot_incref(&(v2));
            HeapDecref3(v1);
            switch (v2.tag) {
                case 1: { // Held
                    Heap2 * v3 = v2.case1.v0;
                    if ((v3) != NULL) { (v3)->refc++; }
                    US_slot_decref(&(v2));
                    Heap1 * v4; int32_t v5;
                    v4 = v3->v0; v5 = v3->v1;
                    if ((v4) != NULL) { (v4)->refc++; }
                    HeapDecref2(v3);
                    Heap0 * v6; Heap0 * v7;
                    v6 = v4->v0; v7 = v4->v1;
                    if ((v6) != NULL) { (v6)->refc++; } if ((v7) != NULL) { (v7)->refc++; }
                    HeapDecref1(v4);
                    int32_t v8; String * v9;
                    v8 = v6->v0; v9 = v6->v1;
                    if ((v9) != NULL) { (v9)->refc++; }
                    HeapDecref0(v6);
                    int32_t v10; String * v11;
                    v10 = v7->v0; v11 = v7->v1;
                    if ((v11) != NULL) { (v11)->refc++; }
                    HeapDecref0(v7);
                    bool v12 = v8 == 8l;
                    bool v14;
                    if (v12){
                        bool v13 = strcmp(v9->ptr, "ok") == 0;
                        v14 = v13;
                    } else {
                        v14 = false;
                    }
                    StringDecref(v9);
                    bool v16;
                    if (v14){
                        bool v15 = v10 == 5l;
                        v16 = v15;
                    } else {
                        v16 = false;
                    }
                    bool v18;
                    if (v16){
                        bool v17 = strcmp(v11->ptr, "no") == 0;
                        v18 = v17;
                    } else {
                        v18 = false;
                    }
                    StringDecref(v11);
                    bool v20;
                    if (v18){
                        bool v19 = v5 == 9l;
                        v20 = v19;
                    } else {
                        v20 = false;
                    }
                    if (v20){
                        return 0l;
                    } else {
                        return 1l;
                    }
                    break;
                }
                default: { // None
                    US_slot_decref(&(v2));
                    return 1l;
                    break;
                }
            }
            break;
        }
    }
}
static int32_t spiral_int_main(void){
    int32_t a0_v0 = 7l;
    String * b0_v1 = StringLit(3, "hi");
    if ((b0_v1) != NULL) { (b0_v1)->refc++; }
    Heap0 * left_heap_v2 = HeapCreate0(a0_v0, b0_v1);
    StringDecref(b0_v1);
    int32_t c0_v3 = 4l;
    String * d0_v4 = StringLit(3, "yo");
    if ((d0_v4) != NULL) { (d0_v4)->refc++; }
    Heap0 * right_heap_v5 = HeapCreate0(c0_v3, d0_v4);
    if ((left_heap_v2) != NULL) { (left_heap_v2)->refc++; } if ((right_heap_v5) != NULL) { (right_heap_v5)->refc++; }
    StringDecref(d0_v4);
    Heap1 * inner_v6 = HeapCreate1(left_heap_v2, right_heap_v5);
    HeapDecref0(left_heap_v2); HeapDecref0(right_heap_v5);
    int32_t e0_v7 = 2l;
    if ((inner_v6) != NULL) { (inner_v6)->refc++; }
    Heap2 * outer_v8 = HeapCreate2(inner_v6, e0_v7);
    if ((outer_v8) != NULL) { (outer_v8)->refc++; }
    HeapDecref1(inner_v6);
    US_slot v9 = US_slot_Held(outer_v8);
    US_slot_incref(&(v9));
    HeapDecref2(outer_v8);
    Heap3 * box_v10 = HeapCreate3(v9);
    if ((box_v10) != NULL) { (box_v10)->refc++; }
    US_slot_decref(&(v9));
    US_wrap v11 = US_wrap_Box(box_v10);
    US_wrap_incref(&(v11));
    HeapDecref3(box_v10);
    Heap4 * first_v12 = HeapCreate4(v11);
    US_wrap_decref(&(v11));
    int32_t a1_v13 = 8l;
    String * b1_v14 = StringLit(3, "ok");
    if ((b1_v14) != NULL) { (b1_v14)->refc++; }
    Heap0 * left_heap_b_v15 = HeapCreate0(a1_v13, b1_v14);
    StringDecref(b1_v14);
    int32_t c1_v16 = 5l;
    String * d1_v17 = StringLit(3, "no");
    if ((d1_v17) != NULL) { (d1_v17)->refc++; }
    Heap0 * right_heap_b_v18 = HeapCreate0(c1_v16, d1_v17);
    if ((left_heap_b_v15) != NULL) { (left_heap_b_v15)->refc++; } if ((right_heap_b_v18) != NULL) { (right_heap_b_v18)->refc++; }
    StringDecref(d1_v17);
    Heap1 * inner_b_v19 = HeapCreate1(left_heap_b_v15, right_heap_b_v18);
    HeapDecref0(left_heap_b_v15); HeapDecref0(right_heap_b_v18);
    int32_t e1_v20 = 9l;
    if ((inner_b_v19) != NULL) { (inner_b_v19)->refc++; }
    Heap2 * outer_b_v21 = HeapCreate2(inner_b_v19, e1_v20);
    if ((outer_b_v21) != NULL) { (outer_b_v21)->refc++; }
    HeapDecref1(inner_b_v19);
    US_slot v22 = US_slot_Held(outer_b_v21);
    US_slot_incref(&(v22));
    HeapDecref2(outer_b_v21);
    Heap3 * box_b_v23 = HeapCreate3(v22);
    if ((box_b_v23) != NULL) { (box_b_v23)->refc++; }
    US_slot_decref(&(v22));
    US_wrap v24 = US_wrap_Box(box_b_v23);
    US_wrap_incref(&(v24));
    HeapDecref3(box_b_v23);
    Heap4 * second_v25 = HeapCreate4(v24);
    US_wrap_decref(&(v24));
    Array1 * values_v26 = ArrayCreate1(2l, true);
    AssignArray0(&(values_v26->ptr[0l]), first_v12);
    HeapDecref4(first_v12);
    AssignArray0(&(values_v26->ptr[1l]), second_v25);
    HeapDecref4(second_v25);
    Heap4 * loaded0_v27 = values_v26->ptr[0l];
    if ((loaded0_v27) != NULL) { (loaded0_v27)->refc++; }
    Heap4 * loaded1_v28 = values_v26->ptr[1l];
    if ((loaded1_v28) != NULL) { (loaded1_v28)->refc++; }
    ArrayDecref1(values_v26);
    US_wrap opened0_v29 = loaded0_v27->v0;
    US_wrap_incref(&(opened0_v29));
    HeapDecref4(loaded0_v27);
    US_wrap opened1_v30 = loaded1_v28->v0;
    US_wrap_incref(&(opened0_v29)); US_wrap_incref(&(opened1_v30));
    HeapDecref4(loaded1_v28);
    int32_t s0_v31 = score0(opened0_v29);
    US_wrap_incref(&(opened1_v30));
    US_wrap_decref(&(opened0_v29));
    int32_t s1_v32 = score_b1(opened1_v30);
    US_wrap_decref(&(opened1_v30));
    bool v33 = s0_v31 == 0l;
    bool v35;
    if (v33){
        bool v34 = s1_v32 == 0l;
        v35 = v34;
    } else {
        v35 = false;
    }
    if (v35){
        return 0l;
    } else {
        return 1l;
    }
}
int32_t main(){
    int32_t spiral_result = spiral_int_main();
    if (fflush(stdout) != 0 || ferror(stdout)) { return 1; }
    return spiral_result;
}
