#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
static int32_t spiral_int_main(void){
    return 3l;
}
int32_t main(){
    int32_t spiral_result = spiral_int_main();
    if (fflush(stdout) != 0 || ferror(stdout)) { return 1; }
    return spiral_result;
}
