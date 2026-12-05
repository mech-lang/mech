10003c480 pacibsp
10003c484 stp x29, x30, [sp, #-0x10]!
10003c488 mov x29, sp
10003c48c stp x27, x28, [sp, #-0x10]!
10003c490 stp x25, x26, [sp, #-0x10]!
10003c494 stp x23, x24, [sp, #-0x10]!
10003c498 stp x21, x22, [sp, #-0x10]!
10003c49c stp x19, x20, [sp, #-0x10]!
10003c4a0 stp d8, d9, [sp, #-0x10]!
10003c4a4 sub sp, sp, #0x10
10003c4a8 mov x27, x2
10003c4ac stur x0, [sp]
10003c4b0 ldr x21, [x1]
10003c4b4 ldr x11, [x1, #0x8]
10003c4b8 ldr x12, [x1, #0x10]
10003c4bc ldr x20, [x1, #0x18]
10003c4c0 ldr x19, [x1, #0x20]
10003c4c4 ldr x10, [x1, #0x28]
10003c4c8 mul x8, x20, x19
10003c4cc umulh x13, x20, x19
10003c4d0 cmp x13, #0x0
10003c4d4 cset x13, ne
10003c4d8 mov w3, #0x9403             ; =37891
10003c4dc movk w3, #0x1, lsl #16
10003c4e0 uxtb w13, w13
10003c4e4 cmp w13, #0x0
10003c4e8 b.ne 0x10003d4e0 <_mech_compact_closed_v2+0x1060>
10003c4ec mov x14, #0xfffffffffffffff ; =1152921504606846975
10003c4f0 mov w3, #0x9403             ; =37891
10003c4f4 movk w3, #0x1, lsl #16
10003c4f8 cmp x8, x11
10003c4fc ccmp x11, x12, #0x2, eq
10003c500 ccmp x11, x14, #0x2, ls
10003c504 b.hi 0x10003d4e0 <_mech_compact_closed_v2+0x1060>
10003c508 lsl x0, x11, #3
10003c50c adds x0, x21, x0
10003c510 cset x0, hs
10003c514 cmp x11, #0x0
10003c518 cset x2, eq
10003c51c cmp x21, #0x0
10003c520 cset x3, ne
10003c524 orr w2, w2, w3
10003c528 and x3, x21, #0x7
10003c52c cmp x3, #0x0
10003c530 cset x3, eq
10003c534 and w2, w2, w3
10003c538 uxtb w0, w0
10003c53c cmp w0, #0x0
10003c540 cset x0, eq
10003c544 and w0, w2, w0
10003c548 mov w3, #0x9403             ; =37891
10003c54c movk w3, #0x1, lsl #16
10003c550 uxtb w0, w0
10003c554 cbz x0, 0x10003d424 <_mech_compact_closed_v2+0xfa4>
10003c558 mov w3, #0x9403             ; =37891
10003c55c movk w3, #0x1, lsl #16
10003c560 cmp x10, #0x0
10003c564 b.ne 0x10003d430 <_mech_compact_closed_v2+0xfb0>
10003c568 mov w3, #0x9403             ; =37891
10003c56c movk w3, #0x1, lsl #16
10003c570 cmp x20, #0x0
10003c574 b.eq 0x10003d43c <_mech_compact_closed_v2+0xfbc>
10003c578 mov w3, #0x9403             ; =37891
10003c57c movk w3, #0x1, lsl #16
10003c580 cmp x19, #0x0
10003c584 b.eq 0x10003d448 <_mech_compact_closed_v2+0xfc8>
10003c588 ldr x23, [x1, #0x60]
10003c58c ldr x2, [x1, #0x68]
10003c590 ldr x0, [x1, #0x70]
10003c594 ldr x5, [x1, #0x78]
10003c598 ldr x6, [x1, #0x80]
10003c59c ldr x4, [x1, #0x88]
10003c5a0 mov x8, #0x1                ; =1
10003c5a4 mov x7, #0x0                ; =0
10003c5a8 mov w3, #0x9403             ; =37891
10003c5ac movk w3, #0x1, lsl #16
10003c5b0 cmp x2, x19
10003c5b4 ccmp x5, x19, #0x0, eq
10003c5b8 ccmp x6, x8, #0x0, eq
10003c5bc ccmp x0, x19, #0x0, eq
10003c5c0 ccmp x4, x7, #0x0, hs
10003c5c4 b.ne 0x10003d454 <_mech_compact_closed_v2+0xfd4>
10003c5c8 lsl x26, x19, #3
10003c5cc adds x0, x23, x26
10003c5d0 cset x4, hs
10003c5d4 and x0, x23, #0x7
10003c5d8 mov x2, #0x0                ; =0
10003c5dc mov w5, #0x0                ; =0
10003c5e0 mov w3, #0x9403             ; =37891
10003c5e4 movk w3, #0x1, lsl #16
10003c5e8 uxtb w4, w4
10003c5ec uxtb w5, w5
10003c5f0 cmp x0, #0x0
10003c5f4 ccmp x23, x2, #0x4, eq
10003c5f8 ccmp w4, w5, #0x0, ne
10003c5fc b.ne 0x10003d460 <_mech_compact_closed_v2+0xfe0>
10003c600 ldr x22, [x1, #0x30]
10003c604 ldr x2, [x1, #0x38]
10003c608 ldr x0, [x1, #0x40]
10003c60c ldr x5, [x1, #0x48]
10003c610 ldr x6, [x1, #0x50]
10003c614 ldr x4, [x1, #0x58]
10003c618 mov x8, #0x1                ; =1
10003c61c mov x7, #0x0                ; =0
10003c620 mov w3, #0x9403             ; =37891
10003c624 movk w3, #0x1, lsl #16
10003c628 cmp x2, x20
10003c62c ccmp x5, x20, #0x0, eq
10003c630 ccmp x6, x8, #0x0, eq
10003c634 ccmp x0, x20, #0x0, eq
10003c638 ccmp x4, x7, #0x0, hs
10003c63c b.ne 0x10003d46c <_mech_compact_closed_v2+0xfec>
10003c640 lsl x0, x20, #3
10003c644 adds x2, x22, x0
10003c648 cset x5, hs
10003c64c and x2, x22, #0x7
10003c650 mov x4, #0x0                ; =0
10003c654 mov w6, #0x0                ; =0
10003c658 mov w3, #0x9403             ; =37891
10003c65c movk w3, #0x1, lsl #16
10003c660 uxtb w5, w5
10003c664 uxtb w6, w6
10003c668 cmp x2, #0x0
10003c66c ccmp x22, x4, #0x4, eq
10003c670 ccmp w5, w6, #0x0, ne
10003c674 b.ne 0x10003d478 <_mech_compact_closed_v2+0xff8>
10003c678 mov w3, #0x9403             ; =37891
10003c67c movk w3, #0x1, lsl #16
10003c680 mov x2, #0xffffffff         ; =4294967295
10003c684 cmp x20, x2
10003c688 b.hi 0x10003d484 <_mech_compact_closed_v2+0x1004>
10003c68c ldr x25, [x1, #0xc0]
10003c690 ldr x4, [x1, #0xc8]
10003c694 ldr x2, [x1, #0xd0]
10003c698 ldr x6, [x1, #0xd8]
10003c69c ldr x7, [x1, #0xe0]
10003c6a0 ldr x5, [x1, #0xe8]
10003c6a4 mov x9, #0x1                ; =1
10003c6a8 mov x8, #0x0                ; =0
10003c6ac mov w3, #0x9403             ; =37891
10003c6b0 movk w3, #0x1, lsl #16
10003c6b4 cmp x4, x20
10003c6b8 ccmp x6, x20, #0x0, eq
10003c6bc ccmp x7, x9, #0x0, eq
10003c6c0 ccmp x2, x20, #0x0, eq
10003c6c4 ccmp x5, x8, #0x0, hs
10003c6c8 b.ne 0x10003d490 <_mech_compact_closed_v2+0x1010>
10003c6cc adds x4, x25, x0
10003c6d0 cset x7, hs
10003c6d4 and x5, x25, #0x7
10003c6d8 mov x6, #0x0                ; =0
10003c6dc mov w8, #0x0                ; =0
10003c6e0 mov w3, #0x9403             ; =37891
10003c6e4 movk w3, #0x1, lsl #16
10003c6e8 uxtb w4, w7
10003c6ec uxtb w7, w8
10003c6f0 cmp x5, #0x0
10003c6f4 ccmp x25, x6, #0x4, eq
10003c6f8 ccmp w4, w7, #0x0, ne
10003c6fc b.ne 0x10003d49c <_mech_compact_closed_v2+0x101c>
10003c700 ldr x24, [x1, #0x90]
10003c704 ldr x11, [x1, #0x98]
10003c708 ldr x10, [x1, #0xa0]
10003c70c ldr x13, [x1, #0xa8]
10003c710 ldr x14, [x1, #0xb0]
10003c714 ldr x12, [x1, #0xb8]
10003c718 mov x28, x1
10003c71c mov x0, #0x1                ; =1
10003c720 mov x15, #0x0               ; =0
10003c724 mov w3, #0x9403             ; =37891
10003c728 movk w3, #0x1, lsl #16
10003c72c cmp x11, x19
10003c730 ccmp x13, x19, #0x0, eq
10003c734 ccmp x14, x0, #0x0, eq
10003c738 ccmp x10, x19, #0x0, eq
10003c73c ccmp x12, x15, #0x0, hs
10003c740 b.ne 0x10003d4a8 <_mech_compact_closed_v2+0x1028>
10003c744 adds x0, x24, x26
10003c748 cset x2, hs
10003c74c and x0, x24, #0x7
10003c750 mov x1, #0x0                ; =0
10003c754 mov w4, #0x0                ; =0
10003c758 mov w3, #0x9403             ; =37891
10003c75c movk w3, #0x1, lsl #16
10003c760 uxtb w2, w2
10003c764 uxtb w4, w4
10003c768 cmp x0, #0x0
10003c76c ccmp x24, x1, #0x4, eq
10003c770 ccmp w2, w4, #0x0, ne
10003c774 b.ne 0x10003d4b4 <_mech_compact_closed_v2+0x1034>
10003c778 mov w3, #0x9403             ; =37891
10003c77c movk w3, #0x1, lsl #16
10003c780 mov x0, #0xffffffff         ; =4294967295
10003c784 cmp x19, x0
10003c788 b.hi 0x10003d4c4 <_mech_compact_closed_v2+0x1044>
10003c78c adrp x3, 0x100004000 <__RNvNtNtNtCstlmcjI6hCd_4main15compact_runtime10zero_pages8platform7reserve+0xc>
10003c790 add x3, x3, #0xb44
10003c794 ldur x0, [sp]
10003c798 mov x1, x20
10003c79c mov x2, x19
