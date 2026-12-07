#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
static int32_t spiral_int_main(void){
    int32_t x_v0 = 5l;
    (void)0;
    int32_t v1 = x_v0 + 2l;
    return v1;
}
int32_t main(){
    int32_t spiral_result = spiral_int_main();
    if (fflush(stdout) != 0 || ferror(stdout)) { return 1; }
    return spiral_result;
}
