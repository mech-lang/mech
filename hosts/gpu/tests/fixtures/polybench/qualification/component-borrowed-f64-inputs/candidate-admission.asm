10003c580 pacibsp
10003c584 stp x29, x30, [sp, #-0x10]!
10003c588 mov x29, sp
10003c58c stp x27, x28, [sp, #-0x10]!
10003c590 stp x25, x26, [sp, #-0x10]!
10003c594 stp x23, x24, [sp, #-0x10]!
10003c598 stp x21, x22, [sp, #-0x10]!
10003c59c stp x19, x20, [sp, #-0x10]!
10003c5a0 stp d8, d9, [sp, #-0x10]!
10003c5a4 sub sp, sp, #0xf0
10003c5a8 mov x22, x2
10003c5ac mov x23, x0
10003c5b0 ldr x28, [x1]
10003c5b4 ldr x0, [x1, #0x8]
10003c5b8 ldr x27, [x1, #0x10]
10003c5bc ldr x26, [x1, #0x18]
10003c5c0 mul x3, x27, x26
10003c5c4 umulh x2, x27, x26
10003c5c8 cmp x2, #0x0
10003c5cc cset x4, ne
10003c5d0 mov w2, #0x9403             ; =37891
10003c5d4 movk w2, #0x1, lsl #16
10003c5d8 uxtb w4, w4
10003c5dc cmp w4, #0x0
10003c5e0 ccmp x0, x3, #0x0, eq
10003c5e4 b.ne 0x10003d388 <_mech_compact_borrowed_f64_inputs_v1+0xe08>
10003c5e8 mov w2, #0x9403             ; =37891
10003c5ec movk w2, #0x1, lsl #16
10003c5f0 cmp x27, #0x0
10003c5f4 b.eq 0x10003d390 <_mech_compact_borrowed_f64_inputs_v1+0xe10>
10003c5f8 mov w2, #0x9403             ; =37891
10003c5fc movk w2, #0x1, lsl #16
10003c600 cmp x26, #0x0
10003c604 b.eq 0x10003d398 <_mech_compact_borrowed_f64_inputs_v1+0xe18>
10003c608 ldr x21, [x1, #0x40]
10003c60c ldr x0, [x1, #0x48]
10003c610 ldr x3, [x1, #0x50]
10003c614 ldr x4, [x1, #0x58]
10003c618 mov x5, #0x1                ; =1
10003c61c mov w2, #0x9403             ; =37891
10003c620 movk w2, #0x1, lsl #16
10003c624 cmp x0, x26
10003c628 ccmp x3, x26, #0x0, eq
10003c62c ccmp x4, x5, #0x0, eq
10003c630 b.ne 0x10003d3a0 <_mech_compact_borrowed_f64_inputs_v1+0xe20>
10003c634 ldr x19, [x1, #0x20]
10003c638 ldr x0, [x1, #0x28]
10003c63c ldr x3, [x1, #0x30]
10003c640 ldr x4, [x1, #0x38]
10003c644 mov x5, #0x1                ; =1
10003c648 mov w2, #0x9403             ; =37891
10003c64c movk w2, #0x1, lsl #16
10003c650 cmp x0, x27
10003c654 ccmp x3, x27, #0x0, eq
10003c658 ccmp x4, x5, #0x0, eq
10003c65c b.ne 0x10003d3a8 <_mech_compact_borrowed_f64_inputs_v1+0xe28>
10003c660 mov w2, #0x9403             ; =37891
10003c664 movk w2, #0x1, lsl #16
10003c668 mov x0, #0xffffffff         ; =4294967295
10003c66c cmp x27, x0
10003c670 b.hi 0x10003d3b0 <_mech_compact_borrowed_f64_inputs_v1+0xe30>
10003c674 ldr x25, [x1, #0x80]
10003c678 ldr x0, [x1, #0x88]
10003c67c ldr x3, [x1, #0x90]
10003c680 ldr x4, [x1, #0x98]
10003c684 mov x5, #0x1                ; =1
10003c688 mov w2, #0x9403             ; =37891
10003c68c movk w2, #0x1, lsl #16
10003c690 cmp x0, x27
10003c694 ccmp x3, x27, #0x0, eq
10003c698 ccmp x4, x5, #0x0, eq
10003c69c b.ne 0x10003d3b8 <_mech_compact_borrowed_f64_inputs_v1+0xe38>
10003c6a0 ldr x20, [x1, #0x60]
10003c6a4 ldr x0, [x1, #0x68]
10003c6a8 ldr x3, [x1, #0x70]
10003c6ac ldr x4, [x1, #0x78]
10003c6b0 mov x24, x1
10003c6b4 mov x1, #0x1                ; =1
10003c6b8 mov w2, #0x9403             ; =37891
10003c6bc movk w2, #0x1, lsl #16
10003c6c0 cmp x0, x26
10003c6c4 ccmp x3, x26, #0x0, eq
10003c6c8 ccmp x4, x1, #0x0, eq
10003c6cc b.ne 0x10003d3c0 <_mech_compact_borrowed_f64_inputs_v1+0xe40>
10003c6d0 mov w2, #0x9403             ; =37891
10003c6d4 movk w2, #0x1, lsl #16
10003c6d8 mov x0, #0xffffffff         ; =4294967295
10003c6dc cmp x26, x0
10003c6e0 b.hi 0x10003d3c8 <_mech_compact_borrowed_f64_inputs_v1+0xe48>
10003c6e4 adrp x3, 0x100004000 <__RNCINvMs0_NtNtCsgirOGyZpP7g_3std4sync4onceNtB8_4Once15call_once_forceNCINvMNtBa_9once_lockINtB1b_8OnceLockjE10initializeNCINvB1a_11get_or_initNCNvNtNtNtCstlmcjI6hCd_4main15compact_runtime10zero_pages8platform7reserve0E0zE0E0B2q_+0x2c>
10003c6e8 add x3, x3, #0xd30
10003c6ec mov x0, x23
10003c6f0 mov x1, x27
10003c6f4 mov x2, x26
