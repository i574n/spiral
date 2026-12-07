#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
static int32_t picked0(int32_t v0){
    return v0;
}
static int32_t spiral_int_main(void){
    int32_t x_v0 = 5l;
    int32_t v1 = picked0(x_v0);
    int32_t v2 = v1 + 1l;
    return v2;
}
int32_t main(){
    int32_t spiral_result = spiral_int_main();
    if (fflush(stdout) != 0 || ferror(stdout)) { return 1; }
    return spiral_result;
}
