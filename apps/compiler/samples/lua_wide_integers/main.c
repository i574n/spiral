#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
static uint64_t lcg0(uint64_t v0, uint64_t v1, int32_t v2, uint64_t v3){
    while (1) {
        bool v4 = v2 == 0l;
        if (v4){
            return v3;
        } else {
            int32_t v5 = v2 - 1l;
            uint64_t v6 = v3 * v0;
            uint64_t v7 = v6 + v1;
            {
                uint64_t tmp0 = v0;
                uint64_t tmp1 = v1;
                int32_t tmp2 = v5;
                uint64_t tmp3 = v7;
                v0 = tmp0;
                v1 = tmp1;
                v2 = tmp2;
                v3 = tmp3;
            }
            continue;
        }
    }
}
static int32_t spiral_int_main(void){
    uint64_t seed0_v0 = 42ull;
    uint64_t multiplier_v1 = 6364136223846793005ull;
    uint64_t increment_v2 = 1442695040888963407ull;
    int32_t steps_v3 = 1000l;
    uint64_t seed_v4 = lcg0(multiplier_v1, increment_v2, steps_v3, seed0_v0);
    printf("lcg %llu\n", (unsigned long long)seed_v4);
    int64_t big_v5 = 9223372036854775807ll;
    int64_t small_v6 = -9223372036854775807ll;
    uint64_t top_v7 = 18446744073709551615ull;
    int64_t v8 = small_v6 - 1ll;
    uint64_t v9 = top_v7 + 2ull;
    printf("max %lld min %lld wrap %llu\n", (long long)big_v5, (long long)v8, (unsigned long long)v9);
    int64_t a_v10 = -9007199254740993ll;
    int64_t b_v11 = 7ll;
    int64_t v12 = a_v10 / b_v11;
    int64_t v13 = a_v10 % b_v11;
    printf("div %lld mod %lld\n", (long long)v12, (long long)v13);
    int64_t v14 = a_v10 >> 3l;
    uint64_t v15 = seed_v4 >> 60l;
    printf("shl %lld shr %lld ushr %llu\n", (long long)4611686018427387904ll, (long long)v14, (unsigned long long)v15);
    uint64_t v16 = seed_v4 & 18446744069414584320ull;
    int64_t v17 = a_v10 | 255ll;
    uint64_t v18 = seed_v4 ^ multiplier_v1;
    printf("and %llu or %lld xor %llu\n", (unsigned long long)v16, (long long)v17, (unsigned long long)v18);
    double f_v19 = 1E+18;
    int64_t g_v20 = (int64_t)f_v19;
    uint32_t h_v21 = (uint32_t)seed_v4;
    double k_v22 = (double)a_v10;
    bool v23 = k_v22 < 0.0;
    int32_t negative_v24;
    if (v23){
        negative_v24 = 1l;
    } else {
        negative_v24 = 0l;
    }
    printf("conv %lld %u %d\n", (long long)g_v20, (unsigned)h_v21, (int)negative_v24);
    bool v25 = seed_v4 > multiplier_v1;
    if (v25){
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
