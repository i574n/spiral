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
        } case0; // Circle
        struct {
            int32_t v0;
        } case1; // Square
        struct {
            int32_t v0;
        } case2; // Tri
    };
} US_shape;
static inline void US_shape_incref_body(US_shape * x){
    switch (x->tag) {
    }
}
static inline void US_shape_decref_body(US_shape * x){
    switch (x->tag) {
    }
}
void US_shape_incref(US_shape * x){ US_shape_incref_body(x); }
void US_shape_decref(US_shape * x){ US_shape_decref_body(x); }
US_shape US_shape_Circle(int32_t v0) { // Circle
    US_shape x;
    x.tag = 0;
    x.case0.v0 = v0;
    return x;
}
US_shape US_shape_Square(int32_t v0) { // Square
    US_shape x;
    x.tag = 1;
    x.case1.v0 = v0;
    return x;
}
US_shape US_shape_Tri(int32_t v0) { // Tri
    US_shape x;
    x.tag = 2;
    x.case2.v0 = v0;
    return x;
}
US_shape US_shape_Dot() { // Dot
    US_shape x;
    x.tag = 3;
    return x;
}
static US_shape pick0(int32_t v0){
    bool v1 = v0 == 0l;
    if (v1){
        return US_shape_Circle(5l);
    } else {
        bool v3 = v0 == 1l;
        if (v3){
            return US_shape_Square(4l);
        } else {
            bool v5 = v0 == 2l;
            if (v5){
                return US_shape_Tri(7l);
            } else {
                return US_shape_Dot();
            }
        }
    }
}
static int32_t measure1(US_shape v0, int32_t v1){
    switch (v0.tag) {
        case 0: { // Circle
            int32_t v2 = v0.case0.v0;
            int32_t v3 = v2 * 3l;
            return v3;
            break;
        }
        default: {
            int32_t v4 = v1 * v1;
            bool v5 = v4 > 3l;
            switch (v0.tag) {
                case 3: { // Dot
                    return v4;
                    break;
                }
                case 1: { // Square
                    int32_t v6 = v0.case1.v0;
                    if (v5){
                        int32_t v7 = v6 * v6;
                        return v7;
                    } else {
                        return v6;
                    }
                    break;
                }
                default: { // Tri
                    int32_t v9 = v0.case2.v0;
                    if (v5){
                        int32_t v10 = v9 * 2l;
                        return v10;
                    } else {
                        return v9;
                    }
                    break;
                }
            }
        }
    }
}
static int32_t measure_tri2(US_shape v0, int32_t v1){
    switch (v0.tag) {
        case 0: { // Circle
            int32_t v2 = v0.case0.v0;
            return v2;
            break;
        }
        case 3: { // Dot
            return 0l;
            break;
        }
        case 1: { // Square
            int32_t v3 = v0.case1.v0;
            return v3;
            break;
        }
        default: {
            int32_t v4 = v1 + 2l;
            switch (v0.tag) {
                default: { // Tri
                    int32_t v5 = v0.case2.v0;
                    int32_t v6 = v5 * v4;
                    return v6;
                    break;
                }
            }
        }
    }
}
static int32_t spiral_int_main(void){
    int32_t a_v0 = 0l;
    US_shape s_v1 = pick0(a_v0);
    int32_t v2 = measure1(s_v1, a_v0);
    int32_t k_v3 = a_v0 + 1l;
    US_shape s_v4 = pick0(k_v3);
    int32_t v5 = measure1(s_v4, k_v3);
    int32_t v6 = v2 + v5;
    int32_t k_v7 = a_v0 + 2l;
    US_shape s_v8 = pick0(k_v7);
    int32_t v9 = measure1(s_v8, k_v7);
    int32_t v10 = v6 + v9;
    int32_t k_v11 = a_v0 + 3l;
    US_shape s_v12 = pick0(k_v11);
    int32_t v13 = measure1(s_v12, k_v11);
    int32_t narrowed_v14 = v10 + v13;
    US_shape s_v15 = pick0(k_v7);
    int32_t v16 = measure_tri2(s_v15, a_v0);
    int32_t v17 = narrowed_v14 + v16;
    US_shape s_v18 = pick0(a_v0);
    int32_t v19 = measure_tri2(s_v18, a_v0);
    int32_t v20 = v17 + v19;
    return v20;
}
int32_t main(){
    int32_t spiral_result = spiral_int_main();
    if (fflush(stdout) != 0 || ferror(stdout)) { return 1; }
    return spiral_result;
}
