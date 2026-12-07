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
        struct {
            int32_t v0;
        } case2; // Mark
    };
} US_wrap;
typedef struct {
    int refc;
    uint32_t len;
    US_wrap ptr[];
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
US_wrap US_wrap_Mark(int32_t v0) { // Mark
    US_wrap x;
    x.tag = 2;
    x.case2.v0 = v0;
    return x;
}
static inline void ArrayDecrefBody1(Array1 * x){
    uint32_t len = x->len;
    US_wrap * ptr = x->ptr;
    for (uint32_t i=0; i < len; i++){
        US_wrap v = ptr[i];
        US_wrap_decref(&(v));
    }
}
static void ArrayDecref1(Array1 * x){
    if (x != NULL && --(x->refc) == 0) { ArrayDecrefBody1(x); free(x); }
}
static Array1 * ArrayCreate1(uint32_t len, bool init_at_zero){
    uint32_t size = sizeof(Array1) + sizeof(US_wrap) * len;
    Array1 * x = malloc(size);
    if (init_at_zero) { memset(x,0,size); }
    x->refc = 1;
    x->len = len;
    return x;
}
static Array1 * ArrayLit1(uint32_t len, US_wrap * ptr){
    Array1 * x = ArrayCreate1(len, false);
    memcpy(x->ptr, ptr, sizeof(US_wrap) * len);
        for (uint32_t i=0; i < len; i++){
            US_wrap v = ptr[i];
            US_wrap_incref(&(v));
        }
    return x;
}
static inline void AssignArray0(US_wrap * a, US_wrap b){
    US_wrap_incref(&(b));
    US_wrap_decref(&(*a));
    *a = b;
}
static int32_t score0(US_wrap v0){
    switch (v0.tag) {
        case 0: { // Absent
            US_wrap_decref(&(v0));
            return 1l;
            break;
        }
        case 1: { // Box
            Heap3 * v3 = v0.case1.v0;
            if ((v3) != NULL) { (v3)->refc++; }
            US_wrap_decref(&(v0));
            US_slot v4 = v3->v0;
            US_slot_incref(&(v4));
            HeapDecref3(v3);
            switch (v4.tag) {
                case 1: { // Held
                    Heap2 * v5 = v4.case1.v0;
                    if ((v5) != NULL) { (v5)->refc++; }
                    US_slot_decref(&(v4));
                    Heap1 * v6; int32_t v7;
                    v6 = v5->v0; v7 = v5->v1;
                    if ((v6) != NULL) { (v6)->refc++; }
                    HeapDecref2(v5);
                    Heap0 * v8; Heap0 * v9;
                    v8 = v6->v0; v9 = v6->v1;
                    if ((v8) != NULL) { (v8)->refc++; } if ((v9) != NULL) { (v9)->refc++; }
                    HeapDecref1(v6);
                    int32_t v10; String * v11;
                    v10 = v8->v0; v11 = v8->v1;
                    if ((v11) != NULL) { (v11)->refc++; }
                    HeapDecref0(v8);
                    int32_t v12; String * v13;
                    v12 = v9->v0; v13 = v9->v1;
                    if ((v13) != NULL) { (v13)->refc++; }
                    HeapDecref0(v9);
                    bool v14 = v10 == 7l;
                    bool v16;
                    if (v14){
                        bool v15 = strcmp(v11->ptr, "hi") == 0;
                        v16 = v15;
                    } else {
                        v16 = false;
                    }
                    StringDecref(v11);
                    bool v18;
                    if (v16){
                        bool v17 = v12 == 4l;
                        v18 = v17;
                    } else {
                        v18 = false;
                    }
                    bool v20;
                    if (v18){
                        bool v19 = strcmp(v13->ptr, "yo") == 0;
                        v20 = v19;
                    } else {
                        v20 = false;
                    }
                    StringDecref(v13);
                    bool v22;
                    if (v20){
                        bool v21 = v7 == 2l;
                        v22 = v21;
                    } else {
                        v22 = false;
                    }
                    if (v22){
                        return 0l;
                    } else {
                        return 1l;
                    }
                    break;
                }
                default: { // None
                    US_slot_decref(&(v4));
                    return 1l;
                    break;
                }
            }
            break;
        }
        default: { // Mark
            US_wrap_decref(&(v0));
            return 1l;
            break;
        }
    }
}
static int32_t spiral_int_main(void){
    int32_t n_v0 = 7l;
    String * word_v1 = StringLit(3, "hi");
    if ((word_v1) != NULL) { (word_v1)->refc++; }
    Heap0 * left_heap_v2 = HeapCreate0(n_v0, word_v1);
    StringDecref(word_v1);
    int32_t m_v3 = 4l;
    String * other_v4 = StringLit(3, "yo");
    if ((other_v4) != NULL) { (other_v4)->refc++; }
    Heap0 * right_heap_v5 = HeapCreate0(m_v3, other_v4);
    if ((left_heap_v2) != NULL) { (left_heap_v2)->refc++; } if ((right_heap_v5) != NULL) { (right_heap_v5)->refc++; }
    StringDecref(other_v4);
    Heap1 * inner_v6 = HeapCreate1(left_heap_v2, right_heap_v5);
    HeapDecref0(left_heap_v2); HeapDecref0(right_heap_v5);
    int32_t mark_v7 = 2l;
    if ((inner_v6) != NULL) { (inner_v6)->refc++; }
    Heap2 * outer_v8 = HeapCreate2(inner_v6, mark_v7);
    HeapDecref1(inner_v6);
    bool on_v9 = true;
    US_slot held_v12;
    if (on_v9){
        if ((outer_v8) != NULL) { (outer_v8)->refc++; }
        held_v12 = US_slot_Held(outer_v8);
    } else {
        held_v12 = US_slot_None();
    }
    US_slot_incref(&(held_v12));
    HeapDecref2(outer_v8);
    Heap3 * box_v13 = HeapCreate3(held_v12);
    US_slot_decref(&(held_v12));
    bool use_box_v14 = true;
    US_wrap wrapped_v17;
    if (use_box_v14){
        if ((box_v13) != NULL) { (box_v13)->refc++; }
        wrapped_v17 = US_wrap_Box(box_v13);
    } else {
        wrapped_v17 = US_wrap_Mark(1l);
    }
    HeapDecref3(box_v13);
    int32_t tag_v18 = 3l;
    Array1 * values_v19 = ArrayCreate1(3l, true);
    AssignArray0(&(values_v19->ptr[0l]), wrapped_v17);
    US_wrap_decref(&(wrapped_v17));
    US_wrap v20 = US_wrap_Mark(tag_v18);
    AssignArray0(&(values_v19->ptr[1l]), v20);
    US_wrap_decref(&(v20));
    US_wrap v21 = US_wrap_Absent();
    AssignArray0(&(values_v19->ptr[2l]), v21);
    US_wrap_decref(&(v21));
    US_wrap x_v22 = values_v19->ptr[0l];
    US_wrap_incref(&(x_v22));US_wrap_incref(&(x_v22));
    int32_t box_score_v23 = score0(x_v22);
    US_wrap_decref(&(x_v22));
    US_wrap x_v24 = values_v19->ptr[1l];
    US_wrap_incref(&(x_v24));US_wrap_incref(&(x_v24));
    int32_t mark_score_v25 = score0(x_v24);
    US_wrap_decref(&(x_v24));
    US_wrap x_v26 = values_v19->ptr[2l];
    US_wrap_incref(&(x_v26));US_wrap_incref(&(x_v26));
    ArrayDecref1(values_v19);
    int32_t absent_score_v27 = score0(x_v26);
    US_wrap_decref(&(x_v26));
    bool v28 = box_score_v23 == 0l;
    bool v30;
    if (v28){
        bool v29 = mark_score_v25 == 1l;
        v30 = v29;
    } else {
        v30 = false;
    }
    bool v32;
    if (v30){
        bool v31 = absent_score_v27 == 1l;
        v32 = v31;
    } else {
        v32 = false;
    }
    if (v32){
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
