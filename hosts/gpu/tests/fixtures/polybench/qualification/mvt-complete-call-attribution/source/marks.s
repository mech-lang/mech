.text
.p2align 2
.globl _pb_mark_0
.no_dead_strip _pb_mark_0
_pb_mark_0:
sub sp, sp, #160
stp x16, x17, [sp]
isb
mrs x17, cntvct_el0
adrp x16, _pb_ticks@PAGE
add x16, x16, _pb_ticks@PAGEOFF
str x17, [x16, #0]
ldp x16, x17, [sp]
add sp, sp, #160
.long 0xa9bf7bfd
.globl _pb_mark_0_return
_pb_mark_0_return:
nop
.globl _pb_mark_1
.no_dead_strip _pb_mark_1
_pb_mark_1:
sub sp, sp, #160
stp x16, x17, [sp]
isb
mrs x17, cntvct_el0
adrp x16, _pb_ticks@PAGE
add x16, x16, _pb_ticks@PAGEOFF
str x17, [x16, #8]
ldp x16, x17, [sp]
add sp, sp, #160
.long 0xaa1303e2
.globl _pb_mark_1_return
_pb_mark_1_return:
nop
.globl _pb_mark_2
.no_dead_strip _pb_mark_2
_pb_mark_2:
sub sp, sp, #160
stp x16, x17, [sp]
isb
mrs x17, cntvct_el0
adrp x16, _pb_ticks@PAGE
add x16, x16, _pb_ticks@PAGEOFF
str x17, [x16, #16]
ldp x16, x17, [sp]
add sp, sp, #160
.long 0xf84303e3
.globl _pb_mark_2_return
_pb_mark_2_return:
nop
.globl _pb_mark_3
.no_dead_strip _pb_mark_3
_pb_mark_3:
sub sp, sp, #160
stp x16, x17, [sp]
isb
mrs x17, cntvct_el0
adrp x16, _pb_ticks@PAGE
add x16, x16, _pb_ticks@PAGEOFF
str x17, [x16, #24]
ldp x16, x17, [sp]
add sp, sp, #160
.long 0xf9400044
.globl _pb_mark_3_return
_pb_mark_3_return:
nop
.globl _pb_mark_4
.no_dead_strip _pb_mark_4
_pb_mark_4:
sub sp, sp, #160
stp x16, x17, [sp]
isb
mrs x17, cntvct_el0
adrp x16, _pb_ticks@PAGE
add x16, x16, _pb_ticks@PAGEOFF
str x17, [x16, #32]
ldp x16, x17, [sp]
add sp, sp, #160
.long 0x910703ff
.globl _pb_mark_4_return
_pb_mark_4_return:
nop
