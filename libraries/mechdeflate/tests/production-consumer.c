#include "mechdeflate.h"
#include <assert.h>
#include <inttypes.h>
#include <limits.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#define ZLIB_CONST
#include <zlib.h>

static const uint64_t work = UINT64_C(1) << 62;
static const uint64_t backing = UINT64_C(1) << 27;
static const uint64_t stack = UINT64_C(1) << 22;
static const mechdeflate_loan_v1 empty = {0};

static void ok(mechdeflate_status_v1 status) {
    if (status.class_code != MECHDEFLATE_OK) {
        fprintf(stderr, "status %" PRIu64 "/%" PRIu64 "/%" PRIu64 "\n",
                status.class_code, status.native_status, status.native_origin);
        abort();
    }
}

static mechdeflate_context_v1 *create(uint32_t level, uint64_t budget, uint64_t memory,
                                     uint64_t native_stack) {
    mechdeflate_context_v1 *ctx = NULL;
    if (level) {
        ok(mechdeflate_context_create_level_v1(level, budget, memory, native_stack, &ctx));
    } else {
        ok(mechdeflate_context_create_v1(budget, memory, native_stack, &ctx));
    }
    assert(ctx);
    return ctx;
}

static void verify(mechdeflate_loan_v1 output, mechdeflate_loan_v1 input,
                   mechdeflate_loan_v1 prefix) {
    assert(output.len > prefix.len && output.len <= output.capacity);
    if (prefix.len) {
        assert(memcmp(output.data, prefix.data, prefix.len) == 0);
    }
    assert(input.len < UINT_MAX && output.len - prefix.len <= UINT_MAX);
    uint8_t *bytes = malloc(input.len + 1);
    assert(bytes);
    z_stream stream = {0};
    assert(inflateInit2(&stream, -MAX_WBITS) == Z_OK);
    stream.next_in = (const Bytef *)(output.data + prefix.len);
    stream.avail_in = (uInt)(output.len - prefix.len);
    stream.next_out = bytes;
    stream.avail_out = (uInt)(input.len + 1);
    assert(inflate(&stream, Z_FINISH) == Z_STREAM_END);
    assert(stream.avail_in == 0 && stream.total_out == input.len);
    if (input.len) {
        assert(memcmp(bytes, input.data, input.len) == 0);
    }
    assert(inflateEnd(&stream) == Z_OK);
    free(bytes);
}

/* A second valid stream is still an overwrite of the previous result.
   Snapshot initialized bytes only. Capacity may contain uninitialized data. */
static uint8_t *save_initialized_bytes(mechdeflate_loan_v1 prior) {
    assert(prior.len > 0 && prior.len <= prior.capacity && prior.data != NULL);
    uint8_t *saved = malloc(prior.len);
    assert(saved != NULL);
    memcpy(saved, prior.data, prior.len);
    return saved;
}

static void same_bytes(const mechdeflate_result_v1 *slot, const uint8_t *saved, size_t len) {
    const mechdeflate_loan_v1 view = mechdeflate_result_view_v1(slot);
    assert(view.data != NULL && view.len == len && view.capacity >= len);
    assert(memcmp(view.data, saved, len) == 0);
}

/* Use only independent loans here. A successful result replacement may
   retire a previous result used as a prefix. Test that alias separately. */
static mechdeflate_status_v1 invoke(mechdeflate_context_v1 *ctx, mechdeflate_loan_v1 input,
                                    mechdeflate_loan_v1 prefix, mechdeflate_result_v1 *slot) {
    uint8_t *bytes = input.len ? save_initialized_bytes(input) : NULL;
    uint8_t *start = prefix.len ? save_initialized_bytes(prefix) : NULL;
    const mechdeflate_status_v1 status = mechdeflate_invoke_v1(ctx, input, prefix, slot);
    if (input.len) assert(memcmp(input.data, bytes, input.len) == 0);
    if (prefix.len) assert(memcmp(prefix.data, start, prefix.len) == 0);
    free(bytes);
    free(start);
    return status;
}

static void check(mechdeflate_context_v1 *ctx, mechdeflate_result_v1 *slot,
                  mechdeflate_loan_v1 input, mechdeflate_loan_v1 prefix) {
    ok(invoke(ctx, input, prefix, slot));
    verify(mechdeflate_result_view_v1(slot), input, prefix);
}

static void compare_fresh(uint32_t level, mechdeflate_loan_v1 input, mechdeflate_loan_v1 prefix,
                          const mechdeflate_result_v1 *reused) {
    const mechdeflate_loan_v1 expected = mechdeflate_result_view_v1(reused);
    uint8_t *saved = save_initialized_bytes(expected);
    mechdeflate_context_v1 *fresh = create(level, work, backing, stack);
    mechdeflate_result_v1 result;
    ok(mechdeflate_result_init_v1(&result));
    check(fresh, &result, input, prefix);
    same_bytes(&result, saved, expected.len);
    mechdeflate_context_destroy_v1(fresh);
    same_bytes(&result, saved, expected.len);
    ok(mechdeflate_result_release_v1(&result));
    same_bytes(reused, saved, expected.len);
    free(saved);
}

static void same(const mechdeflate_result_v1 *slot, mechdeflate_loan_v1 prior) {
    const mechdeflate_loan_v1 actual = mechdeflate_result_view_v1(slot);
    assert(actual.data == prior.data && actual.len == prior.len && actual.capacity == prior.capacity);
}

static int refused(mechdeflate_status_v1 status, uint64_t expected) {
    return status.class_code == expected && status.native_status == 0 && status.native_origin == 0;
}

static int backing_denial(mechdeflate_status_v1 status) {
    /* Native faults retain the original compact runtime status and source site. */
    const uint64_t native_allocation = UINT64_C(0x19402);
    return refused(status, MECHDEFLATE_ALLOCATION) ||
           (status.class_code == MECHDEFLATE_NATIVE && status.native_status == native_allocation);
}

/* Search the actual contract and heap boundaries outside the timed workers. */
static uint64_t threshold(uint32_t level, mechdeflate_loan_v1 input, int work_limit) {
    uint64_t low = 0, high = work_limit ? work : backing;
    mechdeflate_result_v1 result;
    ok(mechdeflate_result_init_v1(&result));
    while (high - low > 1) {
        const uint64_t middle = low + (high - low) / 2;
        mechdeflate_context_v1 *ctx = create(level, work_limit ? middle : work,
                                            work_limit ? backing : middle, stack);
        const mechdeflate_status_v1 status = invoke(ctx, input, empty, &result);
        if (status.class_code == MECHDEFLATE_OK) {
            verify(mechdeflate_result_view_v1(&result), input, empty);
            high = middle;
        } else {
            assert(work_limit ? refused(status, MECHDEFLATE_WORK_LIMIT) : backing_denial(status));
            assert(mechdeflate_result_view_v1(&result).len == 0);
            low = middle;
        }
        mechdeflate_context_destroy_v1(ctx);
        ok(mechdeflate_result_release_v1(&result));
    }
    printf("level %u, %zu input bytes, %s boundary %" PRIu64 "\n",
           level, input.len, work_limit ? "work" : "backing", high);
    return high;
}

/* A six-byte input takes the short stored-block arm at both levels. Use
   the live result itself as the next output prefix, even on refusal. */
static void check_short_prefix(uint32_t level, uint64_t required_stack) {
    const uint8_t small[] = {0, 3, 0, 10, 255, 3};
    const uint8_t seed[64] = {24, 0, 7, 14};
    const mechdeflate_loan_v1 input = {small, sizeof small, sizeof small};
    const mechdeflate_loan_v1 prefix = {seed, 4, sizeof seed};
    mechdeflate_result_v1 result;
    ok(mechdeflate_result_init_v1(&result));
    mechdeflate_context_v1 *ctx = create(level, UINT64_MAX, backing, required_stack);
    check(ctx, &result, input, prefix);
    const mechdeflate_loan_v1 prior = mechdeflate_result_view_v1(&result);
    uint8_t saved[sizeof seed];
    assert(prior.len <= sizeof saved);
    memcpy(saved, prior.data, prior.len);

    mechdeflate_context_v1 *short_stack = create(level, UINT64_MAX, backing, required_stack - 1);
    assert(refused(mechdeflate_invoke_v1(short_stack, input, prior, &result),
                   MECHDEFLATE_STACK_LIMIT));
    mechdeflate_context_destroy_v1(short_stack);
    same(&result, prior);
    assert(memcmp(prior.data, saved, prior.len) == 0);
    ok(mechdeflate_invoke_v1(ctx, input, prior, &result));
    verify(mechdeflate_result_view_v1(&result), input,
           (mechdeflate_loan_v1){saved, prior.len, sizeof saved});
    ok(mechdeflate_result_release_v1(&result));
    mechdeflate_context_destroy_v1(ctx);

    /* This covers the terminal lease but cannot fund the ordinary registry.
       A leased slot must stay busy while its prior view is borrowed. */
    ctx = create(level, UINT64_MAX, 512, required_stack);
    const mechdeflate_status_v1 status = invoke(ctx, input, prefix, &result);
    if (status.class_code == MECHDEFLATE_OK) {
        const mechdeflate_loan_v1 lease = mechdeflate_result_view_v1(&result);
        verify(lease, input, prefix);
        assert(lease.capacity == sizeof seed);
        memcpy(saved, lease.data, lease.len);
        assert(refused(mechdeflate_invoke_v1(ctx, input, lease, &result),
                       MECHDEFLATE_ALLOCATION));
        same(&result, lease);
        same_bytes(&result, saved, lease.len);
        verify(lease, input, prefix);
        ok(mechdeflate_result_release_v1(&result));
        check(ctx, &result, input, prefix);
        same_bytes(&result, saved, lease.len);
        printf("level %u terminal lease verified\n", level);
    } else {
        assert(refused(status, MECHDEFLATE_ALLOCATION));
        assert(mechdeflate_result_view_v1(&result).len == 0);
    }
    mechdeflate_context_destroy_v1(ctx);
    ok(mechdeflate_result_release_v1(&result));
}

static void check_limits(uint32_t level, mechdeflate_loan_v1 input, uint64_t required_stack) {
    assert(required_stack > 1 && required_stack <= stack);
    check_short_prefix(level, required_stack);
    mechdeflate_result_v1 result;
    ok(mechdeflate_result_init_v1(&result));
    const uint64_t budget = threshold(level, input, 1);
    assert(budget > 1);
    mechdeflate_context_v1 *ctx = create(level, budget - 1, backing, stack);
    check(ctx, &result, empty, empty);
    mechdeflate_loan_v1 prior = mechdeflate_result_view_v1(&result);
    uint8_t *saved = save_initialized_bytes(prior);
    const mechdeflate_status_v1 denied = invoke(ctx, input, empty, &result);
    assert(refused(denied, MECHDEFLATE_WORK_LIMIT));
    same(&result, prior);
    assert(memcmp(saved, prior.data, prior.len) == 0);
    verify(prior, empty, empty);
    check(ctx, &result, empty, empty);
    same_bytes(&result, saved, prior.len);
    free(saved);
    mechdeflate_context_destroy_v1(ctx);
    ok(mechdeflate_result_release_v1(&result));

    /* Read the stack requirement from this entry's published contract. The
       same initialized result must survive both refusals and an exact retry. */
    ctx = create(level, budget, backing, required_stack);
    check(ctx, &result, input, empty);
    prior = mechdeflate_result_view_v1(&result);
    saved = save_initialized_bytes(prior);
    mechdeflate_context_v1 *short_stack = create(level, budget, backing, required_stack - 1);
    assert(refused(invoke(short_stack, input, empty, &result),
                   MECHDEFLATE_STACK_LIMIT));
    mechdeflate_context_destroy_v1(short_stack);
    same(&result, prior);
    assert(memcmp(saved, prior.data, prior.len) == 0);
    verify(prior, input, empty);

    mechdeflate_context_v1 *short_memory = create(level, budget, 1, required_stack);
    assert(refused(invoke(short_memory, input, empty, &result),
                   MECHDEFLATE_ALLOCATION));
    mechdeflate_context_destroy_v1(short_memory);
    same(&result, prior);
    assert(memcmp(saved, prior.data, prior.len) == 0);
    verify(prior, input, empty);
    check(ctx, &result, input, empty);
    same_bytes(&result, saved, prior.len);
    free(saved);
    printf("level %u stack boundary %" PRIu64 "\n", level, required_stack);
    mechdeflate_context_destroy_v1(ctx);
    ok(mechdeflate_result_release_v1(&result));

    ctx = create(level, work, threshold(level, input, 0), stack);
    check(ctx, &result, input, empty);
    prior = mechdeflate_result_view_v1(&result);
    saved = save_initialized_bytes(prior);
    const mechdeflate_status_v1 failed = invoke(ctx, input, empty, &result);
    assert(backing_denial(failed));
    same(&result, prior);
    assert(memcmp(saved, prior.data, prior.len) == 0);
    verify(prior, input, empty);
    /* With the old output still live the same denial must be repeatable,
       including the original native site when a native allocation failed. */
    const mechdeflate_status_v1 again = invoke(ctx, input, empty, &result);
    assert(again.class_code == failed.class_code && again.native_status == failed.native_status &&
           again.native_origin == failed.native_origin);
    same(&result, prior);
    same_bytes(&result, saved, prior.len);
    printf("level %u backing denial %" PRIu64 "/%" PRIu64 "/%" PRIu64 "\n",
           level, failed.class_code, failed.native_status, failed.native_origin);
    ok(mechdeflate_result_release_v1(&result));
    check(ctx, &result, input, empty);
    same_bytes(&result, saved, prior.len);
    free(saved);
    mechdeflate_context_destroy_v1(ctx);
    ok(mechdeflate_result_release_v1(&result));
}

int main(int argc, char **argv) {
    if (argc != 3) {
        fprintf(stderr, "usage: %s LEVEL6_STACK_BYTES LEVEL12_STACK_BYTES\n", argv[0]);
        return 2;
    }
    uint8_t prefix_data[64] = {24, 0, 7, 14};
    uint8_t small[80] = {0, 3, 0, 10, 255, 3};
    uint8_t literals[256], repeated[4096], bytes[200003];
    memset(repeated, 'm', sizeof repeated);
    for (size_t i = 0; i < sizeof literals; ++i) {
        literals[i] = (uint8_t)i;
    }
    for (size_t i = 0; i < sizeof bytes; ++i) {
        if (i >= 32767 && (i / 32767) % 3 != 2) {
            bytes[i] = bytes[i - 32767];
        } else {
            bytes[i] = (uint8_t)((i * 193 + i / 77) % 253);
        }
    }
    const mechdeflate_loan_v1 prefix = {prefix_data, 4, sizeof prefix_data};
    const mechdeflate_loan_v1 cases[] = {
        {0}, {small, 6, sizeof small}, {literals, sizeof literals, sizeof literals},
        {repeated, sizeof repeated, sizeof repeated}, {bytes, sizeof bytes, sizeof bytes},
    };
    uint8_t saved_prefix[sizeof prefix_data], saved_small[sizeof small], saved_bytes[sizeof bytes];
    memcpy(saved_prefix, prefix_data, sizeof prefix_data);
    memcpy(saved_small, small, sizeof small);
    memcpy(saved_bytes, bytes, sizeof bytes);

    mechdeflate_context_v1 *def = create(0, work, backing, stack);
    mechdeflate_context_v1 *l6 = create(6, work, backing, stack);
    mechdeflate_context_v1 *l12 = create(12, work, backing, stack);
    mechdeflate_context_v1 *invalid = def;
    assert(mechdeflate_context_create_level_v1(7, work, backing, stack, &invalid).class_code ==
           MECHDEFLATE_ARGUMENT && invalid == NULL);

    mechdeflate_result_v1 a, b, c;
    ok(mechdeflate_result_init_v1(&a));
    ok(mechdeflate_result_init_v1(&b));
    ok(mechdeflate_result_init_v1(&c));
    check(def, &c, cases[4], prefix);
    for (size_t i = 0; i < sizeof cases / sizeof cases[0]; ++i) {
        check(l6, &a, cases[i], prefix);
        compare_fresh(6, cases[i], prefix, &a);
        const mechdeflate_loan_v1 prior = mechdeflate_result_view_v1(&a);
        uint8_t *snapshot = save_initialized_bytes(prior);
        check(l12, &b, cases[i], prefix);
        compare_fresh(12, cases[i], prefix, &b);
        same(&a, prior);
        same_bytes(&a, snapshot, prior.len);
        free(snapshot);
        verify(prior, cases[i], prefix);
    }
    const mechdeflate_loan_v1 explicit12 = mechdeflate_result_view_v1(&b);
    const mechdeflate_loan_v1 default12 = mechdeflate_result_view_v1(&c);
    assert(default12.len == explicit12.len &&
           memcmp(default12.data, explicit12.data, explicit12.len) == 0);

    const mechdeflate_loan_v1 prior = mechdeflate_result_view_v1(&a);
    uint8_t *saved = save_initialized_bytes(prior);
    const mechdeflate_loan_v1 invalid_inputs[] = {
        {small, 2, 1}, {NULL, 1, 1}, {(const uint8_t *)&a, 1, sizeof a},
    };
    for (size_t i = 0; i < sizeof invalid_inputs / sizeof invalid_inputs[0]; ++i) {
        assert(mechdeflate_invoke_v1(l6, invalid_inputs[i], prior, &a).class_code ==
               MECHDEFLATE_ARGUMENT);
        same(&a, prior);
        assert(memcmp(prior.data, saved, prior.len) == 0);
    }
    ok(mechdeflate_invoke_v1(l6, cases[1], prior, &a));
    verify(mechdeflate_result_view_v1(&a), cases[1],
           (mechdeflate_loan_v1){saved, prior.len, prior.len});
    free(saved);

    mechdeflate_context_destroy_v1(def);
    mechdeflate_context_destroy_v1(l6);
    mechdeflate_context_destroy_v1(l12);
    verify(mechdeflate_result_view_v1(&b), cases[4], prefix);
    ok(mechdeflate_result_release_v1(&a));
    ok(mechdeflate_result_release_v1(&b));
    ok(mechdeflate_result_release_v1(&c));
    check_limits(6, cases[4], strtoull(argv[1], NULL, 10));
    check_limits(12, cases[4], strtoull(argv[2], NULL, 10));
    assert(memcmp(saved_prefix, prefix_data, sizeof prefix_data) == 0);
    assert(memcmp(saved_small, small, sizeof small) == 0);
    assert(memcmp(saved_bytes, bytes, sizeof bytes) == 0);
    for (size_t i = 0; i < sizeof literals; ++i) assert(literals[i] == (uint8_t)i);
    for (size_t i = 0; i < sizeof repeated; ++i) assert(repeated[i] == 'm');
    puts("Two-level public C11 consumer passed");
}
