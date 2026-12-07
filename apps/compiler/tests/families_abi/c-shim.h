#include <stdlib.h>
#define spiral_abi_libc_abs abs
#define spiral_abi_libc_llabs llabs

#ifndef SPIRAL_ABI_EXTERNAL_CALLBACK_C_SHIM_H
#define SPIRAL_ABI_EXTERNAL_CALLBACK_C_SHIM_H

#include <stdint.h>
#include <stdlib.h>

static int spiral_libc_compare_i32_c(const void *left_value, const void *right_value) {
    const int32_t left = *(const int32_t *)left_value;
    const int32_t right = *(const int32_t *)right_value;
    return (left > right) - (left < right);
}

static int32_t spiral_abi_libc_qsort3_pack(int32_t first, int32_t second, int32_t third) {
    int32_t values[3] = {first, second, third};
    qsort(values, 3, sizeof(int32_t), spiral_libc_compare_i32_c);
    return values[0] * 100 + values[1] * 10 + values[2];
}

#endif

#ifndef SPIRAL_ABI_EXTERNAL_CONST_BUFFER_C_SHIM_H
#define SPIRAL_ABI_EXTERNAL_CONST_BUFFER_C_SHIM_H
#define spiral_abi_libc_memcmp(left, right, count) \
    (((count) < 0 || (uint32_t)(count) > (left)->len || (uint32_t)(count) > (right)->len) \
        ? (abort(), 0) \
        : memcmp((left)->ptr, (right)->ptr, (size_t)(count)))
#endif

#ifndef SPIRAL_ABI_EXTERNAL_MUTABLE_BUFFER_C_SHIM_H
#define SPIRAL_ABI_EXTERNAL_MUTABLE_BUFFER_C_SHIM_H
#define spiral_abi_libc_memset(array, byte_value, count) \
    (((count) < 0 || (uint32_t)(count) > (array)->len) \
        ? (abort(), 0) \
        : (memset((array)->ptr, (byte_value), (size_t)(count)), (count)))
#endif

#ifndef SPIRAL_ABI_EXTERNAL_STRING_C_SHIM_H
#define SPIRAL_ABI_EXTERNAL_STRING_C_SHIM_H
#include <stdint.h>
#include <string.h>
#define spiral_abi_libc_strlen(value) ((int32_t)strlen((value)->ptr))
#endif

#include <complex.h>
#include <stdint.h>
#include <stdlib.h>

static int32_t spiral_abi_libm_cabs_pack(int32_t real_value, int32_t imaginary_value) {
    double complex value = (double)real_value + (double)imaginary_value * I;
    double magnitude = cabs(value);
    if (!(magnitude >= 0.0) || magnitude > (double)INT32_MAX) abort();
    int32_t result = (int32_t)magnitude;
    if ((double)result != magnitude) abort();
    return result;
}

#include <stdlib.h>
static inline int spiral_abi_libc_div_pack(int numerator, int denominator) {
    div_t result = div(numerator, denominator);
    return result.quot * 10 + result.rem;
}

#include <stdlib.h>
#include <stdint.h>
static inline int64_t spiral_abi_libc_lldiv_pack(int64_t numerator, int64_t denominator) {
    lldiv_t result = lldiv((long long)numerator, (long long)denominator);
    return (int64_t)(result.quot * (long long)denominator + result.rem);
}
