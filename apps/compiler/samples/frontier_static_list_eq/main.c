#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
static int32_t spiral_int_main(void){
    char x_v0 = 'x';
    bool v1 = x_v0 == ' ';
    bool v3;
    if (v1){
        v3 = true;
    } else {
        bool v2 = x_v0 == '/';
        v3 = v2;
    }
    if (v3){
        return 1l;
    } else {
        return 0l;
    }
}
int32_t main(){
    int32_t spiral_result = spiral_int_main();
    if (fflush(stdout) != 0 || ferror(stdout)) { return 1; }
    return spiral_result;
}
