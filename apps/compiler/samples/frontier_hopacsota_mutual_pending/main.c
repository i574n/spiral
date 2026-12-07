#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
static bool is_even0(int32_t v0);
static bool is_odd1(int32_t v0){
    bool v1 = v0 == 0l;
    if (v1){
        return false;
    } else {
        int32_t v2 = v0 - 1l;
        return is_even0(v2);
    }
}
static bool is_even0(int32_t v0){
    bool v1 = v0 == 0l;
    if (v1){
        return true;
    } else {
        int32_t v2 = v0 - 1l;
        return is_odd1(v2);
    }
}
static int32_t spiral_int_main(void){
    int32_t n_v0 = 10l;
    bool v1 = is_even0(n_v0);
    if (v1){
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
