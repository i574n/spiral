#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
typedef struct {
    int tag;
    union {
    };
} US_compass;
static inline void US_compass_incref_body(US_compass * x){
    switch (x->tag) {
    }
}
static inline void US_compass_decref_body(US_compass * x){
    switch (x->tag) {
    }
}
void US_compass_incref(US_compass * x){ US_compass_incref_body(x); }
void US_compass_decref(US_compass * x){ US_compass_decref_body(x); }
US_compass US_compass_Northward() { // Northward
    US_compass x;
    x.tag = 0;
    return x;
}
US_compass US_compass_Eastward() { // Eastward
    US_compass x;
    x.tag = 1;
    return x;
}
US_compass US_compass_Southward() { // Southward
    US_compass x;
    x.tag = 2;
    return x;
}
US_compass US_compass_Westward() { // Westward
    US_compass x;
    x.tag = 3;
    return x;
}
static int32_t spiral_int_main(void){
    US_compass d_v0 = US_compass_Southward();
    int32_t t_v1 = d_v0.tag;
    bool v2 = t_v1 == 2l;
    if (v2){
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
