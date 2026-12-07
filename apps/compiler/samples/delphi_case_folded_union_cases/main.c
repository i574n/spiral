#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
typedef struct {
    int tag;
    union {
    };
} US_shout;
static inline void US_shout_incref_body(US_shout * x){
    switch (x->tag) {
    }
}
static inline void US_shout_decref_body(US_shout * x){
    switch (x->tag) {
    }
}
void US_shout_incref(US_shout * x){ US_shout_incref_body(x); }
void US_shout_decref(US_shout * x){ US_shout_decref_body(x); }
US_shout US_shout_Foo() { // Foo
    US_shout x;
    x.tag = 0;
    return x;
}
US_shout US_shout_FOO() { // FOO
    US_shout x;
    x.tag = 1;
    return x;
}
US_shout US_shout_Bar() { // Bar
    US_shout x;
    x.tag = 2;
    return x;
}
static int32_t spiral_int_main(void){
    US_shout a_v0 = US_shout_Foo();
    US_shout b_v1 = US_shout_FOO();
    int32_t v4;
    switch (a_v0.tag) {
        case 2: { // Bar
            v4 = 100l;
            break;
        }
        case 1: { // FOO
            v4 = 10l;
            break;
        }
        default: { // Foo
            v4 = 1l;
            break;
        }
    }
    int32_t v7;
    switch (b_v1.tag) {
        case 2: { // Bar
            v7 = 100l;
            break;
        }
        case 1: { // FOO
            v7 = 10l;
            break;
        }
        default: { // Foo
            v7 = 1l;
            break;
        }
    }
    int32_t v8 = v4 + v7;
    return v8;
}
int32_t main(){
    int32_t spiral_result = spiral_int_main();
    if (fflush(stdout) != 0 || ferror(stdout)) { return 1; }
    return spiral_result;
}
