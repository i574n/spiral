#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
// m1
// a1
// c1
// a2
// b1
// m2
static int32_t leaf_c1(){
    return 0l;
}
static int32_t slow_a0(){
    int32_t v0 = leaf_c1();
    return v0;
}
static int32_t fast_b2(){
    return 0l;
}
static int32_t spiral_int_main(void){
    int32_t a_v0 = slow_a0();
    int32_t b_v1 = fast_b2();
    int32_t v2 = a_v0 + b_v1;
    return v2;
}
int32_t main(){
    int32_t spiral_result = spiral_int_main();
    if (fflush(stdout) != 0 || ferror(stdout)) { return 1; }
    return spiral_result;
}
