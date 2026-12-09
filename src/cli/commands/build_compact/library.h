#ifndef PACKAGE_MACRO_H
#define PACKAGE_MACRO_H

#include <stddef.h>
#include <stdint.h>

#if defined(__cplusplus)
extern "C" {
#define PACKAGE_MACRO_ALIGN(N) alignas(N)
#else
#define PACKAGE_MACRO_ALIGN(N) _Alignas(N)
#endif

typedef struct PACKAGE_NAME_context_v1 PACKAGE_NAME_context_v1;
enum {
    PACKAGE_MACRO_RESULT_SIZE_V1 = 128,
    PACKAGE_MACRO_RESULT_ALIGNMENT_V1 = 16
};
typedef struct {
    PACKAGE_MACRO_ALIGN(PACKAGE_MACRO_RESULT_ALIGNMENT_V1)
    unsigned char private_storage[PACKAGE_MACRO_RESULT_SIZE_V1];
} PACKAGE_NAME_result_v1;

typedef struct {
    const uint8_t *data;
    size_t len;
    size_t capacity;
} PACKAGE_NAME_loan_v1;

typedef struct {
    uint64_t class_code;
    uint64_t native_status;
    uint64_t native_origin;
} PACKAGE_NAME_status_v1;

enum {
    PACKAGE_MACRO_OK = 0,
    PACKAGE_MACRO_ARGUMENT = 1,
    PACKAGE_MACRO_BINDING = 2,
    PACKAGE_MACRO_RESOURCE_OVERFLOW = 3,
    PACKAGE_MACRO_WORK_LIMIT = 4,
    PACKAGE_MACRO_STACK_LIMIT = 5,
    PACKAGE_MACRO_ALLOCATION = 6,
    PACKAGE_MACRO_NATIVE = 7,
    PACKAGE_MACRO_RESULT = 8
};

PACKAGE_NAME_status_v1 PACKAGE_NAME_context_create_v1(uint64_t work_per_call,
    uint64_t live_memory_bytes, uint64_t native_stack_bytes, PACKAGE_NAME_context_v1 **out);
/* PACKAGE_LEVEL_CONSTRUCTOR */
void PACKAGE_NAME_context_destroy_v1(PACKAGE_NAME_context_v1 *context);
PACKAGE_NAME_status_v1 PACKAGE_NAME_result_init_v1(PACKAGE_NAME_result_v1 *result);
PACKAGE_NAME_loan_v1 PACKAGE_NAME_result_view_v1(const PACKAGE_NAME_result_v1 *result);
PACKAGE_NAME_status_v1 PACKAGE_NAME_result_release_v1(PACKAGE_NAME_result_v1 *result);
PACKAGE_NAME_status_v1 PACKAGE_NAME_invoke_v1(const PACKAGE_NAME_context_v1 *context,
    PACKAGE_NAME_loan_v1 input, PACKAGE_NAME_loan_v1 prefix, PACKAGE_NAME_result_v1 *result);

#undef PACKAGE_MACRO_ALIGN
#ifdef __cplusplus
}
#endif
#endif
