#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
typedef struct UH_list_segment_vocalic UH_list_segment_vocalic;
static void UH_list_segment_vocalic_decref(UH_list_segment_vocalic * x);
typedef struct {
    int tag;
    union {
        struct {
            int32_t v0;
        } case1; // Vowel
    };
} US_segment_vocalic;
struct UH_list_segment_vocalic {
    int refc;
    int tag;
    union {
        struct {
            US_segment_vocalic v0;
            UH_list_segment_vocalic * v1;
        } case1; // Cons
    };
};
static inline void US_segment_vocalic_incref_body(US_segment_vocalic * x){
    switch (x->tag) {
    }
}
static inline void US_segment_vocalic_decref_body(US_segment_vocalic * x){
    switch (x->tag) {
    }
}
void US_segment_vocalic_incref(US_segment_vocalic * x){ US_segment_vocalic_incref_body(x); }
void US_segment_vocalic_decref(US_segment_vocalic * x){ US_segment_vocalic_decref_body(x); }
US_segment_vocalic US_segment_vocalic_Vowel(int32_t v0) { // Vowel
    US_segment_vocalic x;
    x.tag = 1;
    x.case1.v0 = v0;
    return x;
}
static inline void UH_list_segment_vocalic_decref_body(UH_list_segment_vocalic * x){
    switch (x->tag) {
        case 1: {
            UH_list_segment_vocalic_decref(x->case1.v1);
            break;
        }
    }
}
static void UH_list_segment_vocalic_decref(UH_list_segment_vocalic * x){
    while (x != NULL && --(x->refc) == 0) {
        UH_list_segment_vocalic * next = NULL;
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
UH_list_segment_vocalic * UH_list_segment_vocalic_Nil() { // Nil
    static UH_list_segment_vocalic x = { .refc = 1073741823, .tag = 0 };
    return &x;
}
UH_list_segment_vocalic * UH_list_segment_vocalic_Cons(US_segment_vocalic v0, UH_list_segment_vocalic * v1) { // Cons
    UH_list_segment_vocalic * x = malloc(sizeof(UH_list_segment_vocalic));
    x->tag = 1;
    x->refc = 1;
    x->case1.v0 = v0; x->case1.v1 = v1;
    return x;
}
static bool method0(UH_list_segment_vocalic * v0, UH_list_segment_vocalic * v1){
    while (1) {
        switch (v1->tag == v0->tag ? v1->tag : -1) {
            case 1: { // Cons
                US_segment_vocalic v2 = v1->case1.v0; UH_list_segment_vocalic * v3 = v1->case1.v1;
                US_segment_vocalic v4 = v0->case1.v0; UH_list_segment_vocalic * v5 = v0->case1.v1;
                if ((v3) != NULL) { (v3)->refc++; } if ((v5) != NULL) { (v5)->refc++; }
                UH_list_segment_vocalic_decref(v0); UH_list_segment_vocalic_decref(v1);
                bool v9;
                switch (v2.tag == v4.tag ? v2.tag : -1) {
                    case 1: { // Vowel
                        int32_t v6 = v2.case1.v0;
                        int32_t v7 = v4.case1.v0;
                        bool v8 = v6 == v7;
                        v9 = v8;
                        break;
                    }
                    default: {
                        v9 = false;
                    }
                }
                if (v9){
                    {
                        UH_list_segment_vocalic * tmp0 = v5;
                        UH_list_segment_vocalic * tmp1 = v3;
                        v0 = tmp0;
                        v1 = tmp1;
                    }
                    continue;
                } else {
                    UH_list_segment_vocalic_decref(v3); UH_list_segment_vocalic_decref(v5);
                    return false;
                }
                break;
            }
            case 0: { // Nil
                UH_list_segment_vocalic_decref(v0); UH_list_segment_vocalic_decref(v1);
                return true;
                break;
            }
            default: {
                UH_list_segment_vocalic_decref(v0); UH_list_segment_vocalic_decref(v1);
                return false;
            }
        }
    }
}
static int32_t spiral_int_main(void){
    int32_t v0 = 1l;
    US_segment_vocalic a_v1 = US_segment_vocalic_Vowel(v0);
    int32_t v2 = 1l;
    US_segment_vocalic b_v3 = US_segment_vocalic_Vowel(v2);
    int32_t v4 = 2l;
    US_segment_vocalic c_v5 = US_segment_vocalic_Vowel(v4);
    UH_list_segment_vocalic * v6 = UH_list_segment_vocalic_Nil();
    if ((v6) != NULL) { (v6)->refc++; }
    UH_list_segment_vocalic * v7 = UH_list_segment_vocalic_Cons(c_v5, v6);
    if ((v7) != NULL) { (v7)->refc++; }
    UH_list_segment_vocalic_decref(v6);
    UH_list_segment_vocalic * x_v8 = UH_list_segment_vocalic_Cons(a_v1, v7);
    UH_list_segment_vocalic_decref(v7);
    UH_list_segment_vocalic * v9 = UH_list_segment_vocalic_Nil();
    if ((v9) != NULL) { (v9)->refc++; }
    UH_list_segment_vocalic * v10 = UH_list_segment_vocalic_Cons(c_v5, v9);
    if ((v10) != NULL) { (v10)->refc++; }
    UH_list_segment_vocalic_decref(v9);
    UH_list_segment_vocalic * y_v11 = UH_list_segment_vocalic_Cons(b_v3, v10);
    UH_list_segment_vocalic_decref(v10);
    UH_list_segment_vocalic * v12 = UH_list_segment_vocalic_Nil();
    if ((v12) != NULL) { (v12)->refc++; }
    UH_list_segment_vocalic * z_v13 = UH_list_segment_vocalic_Cons(a_v1, v12);
    UH_list_segment_vocalic_decref(v12);
    bool v17;
    switch (a_v1.tag == b_v3.tag ? a_v1.tag : -1) {
        case 1: { // Vowel
            int32_t v14 = a_v1.case1.v0;
            int32_t v15 = b_v3.case1.v0;
            bool v16 = v14 == v15;
            v17 = v16;
            break;
        }
        default: {
            v17 = false;
        }
    }
    bool v23;
    if (v17){
        bool v21;
        switch (a_v1.tag == c_v5.tag ? a_v1.tag : -1) {
            case 1: { // Vowel
                int32_t v18 = a_v1.case1.v0;
                int32_t v19 = c_v5.case1.v0;
                bool v20 = v18 == v19;
                v21 = v20;
                break;
            }
            default: {
                v21 = false;
            }
        }
        bool v22 = v21 == false;
        v23 = v22;
    } else {
        v23 = false;
    }
    bool v30;
    if (v23){
        bool v27;
        switch (a_v1.tag == b_v3.tag ? a_v1.tag : -1) {
            case 1: { // Vowel
                int32_t v24 = a_v1.case1.v0;
                int32_t v25 = b_v3.case1.v0;
                bool v26 = v24 == v25;
                v27 = v26;
                break;
            }
            default: {
                v27 = false;
            }
        }
        if (v27){
            if ((x_v8) != NULL) { (x_v8)->refc++; } if ((y_v11) != NULL) { (y_v11)->refc++; }
            v30 = method0(y_v11, x_v8);
        } else {
            v30 = false;
        }
    } else {
        v30 = false;
    }
    UH_list_segment_vocalic_decref(y_v11);
    bool v38;
    if (v30){
        bool v34;
        switch (a_v1.tag == c_v5.tag ? a_v1.tag : -1) {
            case 1: { // Vowel
                int32_t v31 = a_v1.case1.v0;
                int32_t v32 = c_v5.case1.v0;
                bool v33 = v31 == v32;
                v34 = v33;
                break;
            }
            default: {
                v34 = false;
            }
        }
        bool v36;
        if (v34){
            if ((x_v8) != NULL) { (x_v8)->refc++; } if ((z_v13) != NULL) { (z_v13)->refc++; }
            v36 = method0(z_v13, x_v8);
        } else {
            v36 = false;
        }
        bool v37 = v36 == false;
        v38 = v37;
    } else {
        v38 = false;
    }
    UH_list_segment_vocalic_decref(x_v8); UH_list_segment_vocalic_decref(z_v13);
    if (v38){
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
