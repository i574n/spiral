#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
static int32_t spiral_int_main(void){
    int32_t a_v0 = 43l;
    int32_t b_v1 = 15l;
    int32_t shift_v2 = 2l;
    int32_t left_shift_v3 = 5l;
    int32_t and_value_v4 = a_v0 & b_v1;
    int32_t or_value_v5 = a_v0 | b_v1;
    int32_t xor_value_v6 = a_v0 ^ b_v1;
    int32_t complement_value_v7 = ~a_v0;
    int32_t complement_byte_v8 = complement_value_v7 & 255l;
    int32_t left_value_v9 = 1l << left_shift_v3;
    int32_t right_value_v10 = 168l >> shift_v2;
    int32_t v11 = and_value_v4 - 11l;
    int32_t v12 = right_value_v10 + v11;
    int32_t v13 = or_value_v5 - 47l;
    int32_t v14 = v12 + v13;
    int32_t v15 = xor_value_v6 - 36l;
    int32_t v16 = v14 + v15;
    int32_t v17 = complement_byte_v8 - 212l;
    int32_t v18 = v16 + v17;
    int32_t v19 = left_value_v9 - 32l;
    int32_t v20 = v18 + v19;
    return v20;
}
int32_t main(){
    int32_t spiral_result = spiral_int_main();
    if (fflush(stdout) != 0 || ferror(stdout)) { return 1; }
    return spiral_result;
}
