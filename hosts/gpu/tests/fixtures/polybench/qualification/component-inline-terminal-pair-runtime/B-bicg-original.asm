
/private/tmp/mech-polybench-optimization/inline-terminal-pair-runtime-scoped/focused/arm/whole/arm/bicg/original/worker:	file format mach-o arm64

Disassembly of section __TEXT,__text:

0000000100004dac <_mech_compact_free>:
100004dac: b40002a0    	cbz	x0, 0x100004e00 <_mech_compact_free+0x54>
100004db0: b40004a1    	cbz	x1, 0x100004e44 <_mech_compact_free+0x98>
100004db4: f9400028    	ldr	x8, [x1]
100004db8: b5000468    	cbnz	x8, 0x100004e44 <_mech_compact_free+0x98>
100004dbc: f9401428    	ldr	x8, [x1, #40]
100004dc0: f9400429    	ldr	x9, [x1, #8]
100004dc4: f100053f    	cmp	x9, #1
100004dc8: 54000240    	b.eq	0x100004e10 <_mech_compact_free+0x64>
100004dcc: b50003c9    	cbnz	x9, 0x100004e44 <_mech_compact_free+0x98>
100004dd0: f1004d1f    	cmp	x8, #19
100004dd4: 54000381    	b.ne	0x100004e44 <_mech_compact_free+0x98>
100004dd8: f9400c08    	ldr	x8, [x0, #24]
100004ddc: eb01011f    	cmp	x8, x1
100004de0: 54000321    	b.ne	0x100004e44 <_mech_compact_free+0x98>
100004de4: f9000c1f    	str	xzr, [x0, #24]
100004de8: f9400c29    	ldr	x9, [x1, #24]
100004dec: f9402c0a    	ldr	x10, [x0, #88]
100004df0: cb090d49    	sub	x9, x10, x9, lsl #3
100004df4: f9002c09    	str	x9, [x0, #88]
100004df8: d2800000    	mov	x0, #0
100004dfc: d65f03c0    	ret
100004e00: 52928068    	mov	w8, #37891
100004e04: 72a00028    	movk	w8, #1, lsl #16
100004e08: aa0803e0    	mov	x0, x8
100004e0c: d65f03c0    	ret
100004e10: f100511f    	cmp	x8, #20
100004e14: 54000181    	b.ne	0x100004e44 <_mech_compact_free+0x98>
100004e18: b2400028    	orr	x8, x1, #0x1
100004e1c: f9401409    	ldr	x9, [x0, #40]
100004e20: eb08013f    	cmp	x9, x8
100004e24: 54000101    	b.ne	0x100004e44 <_mech_compact_free+0x98>
100004e28: f900141f    	str	xzr, [x0, #40]
100004e2c: f9400c29    	ldr	x9, [x1, #24]
100004e30: f9402c0a    	ldr	x10, [x0, #88]
100004e34: cb090d49    	sub	x9, x10, x9, lsl #3
100004e38: f9002c09    	str	x9, [x0, #88]
100004e3c: d2800000    	mov	x0, #0
100004e40: d65f03c0    	ret
100004e44: 1400e2f3    	b	0x10003da10 <__RNvNtCstlmcjI6hCd_4main15compact_runtime19release_final_owner>

0000000100006390 <_mech_compact_allocate_owned_inline_f64_output_pair>:
100006390: b4000700    	cbz	x0, 0x100006470 <_mech_compact_allocate_owned_inline_f64_output_pair+0xe0>
100006394: d1000428    	sub	x8, x1, #1
100006398: f101c51f    	cmp	x8, #113
10000639c: 540006e8    	b.hi	0x100006478 <_mech_compact_allocate_owned_inline_f64_output_pair+0xe8>
1000063a0: d1000448    	sub	x8, x2, #1
1000063a4: f101c51f    	cmp	x8, #113
1000063a8: 54000688    	b.hi	0x100006478 <_mech_compact_allocate_owned_inline_f64_output_pair+0xe8>
1000063ac: d37df029    	lsl	x9, x1, #3
1000063b0: d37df04a    	lsl	x10, x2, #3
1000063b4: 11003d28    	add	w8, w9, #15
1000063b8: 927c190b    	and	x11, x8, #0x7f0
1000063bc: 8b0b0148    	add	x8, x10, x11
1000063c0: 9101c108    	add	x8, x8, #112
1000063c4: f9400c0c    	ldr	x12, [x0, #24]
1000063c8: f940140d    	ldr	x13, [x0, #40]
1000063cc: f110011f    	cmp	x8, #1024
1000063d0: fa409980    	ccmp	x12, #0, #0, ls
1000063d4: fa4009a0    	ccmp	x13, #0, #0, eq
1000063d8: 54000501    	b.ne	0x100006478 <_mech_compact_allocate_owned_inline_f64_output_pair+0xe8>
1000063dc: f9401008    	ldr	x8, [x0, #32]
1000063e0: b40004c8    	cbz	x8, 0x100006478 <_mech_compact_allocate_owned_inline_f64_output_pair+0xe8>
1000063e4: 370004a8    	tbnz	w8, #0, 0x100006478 <_mech_compact_allocate_owned_inline_f64_output_pair+0xe8>
1000063e8: 900001ec    	adrp	x12, 0x100042000 <__RNvNtCstlmcjI6hCd_4main9automatic3run+0x5c>
1000063ec: 3dc2c580    	ldr	q0, [x12, #2832]
1000063f0: 3c830d00    	str	q0, [x8, #48]!
1000063f4: 9101c10c    	add	x12, x8, #112
1000063f8: 8b0b018b    	add	x11, x12, x11
1000063fc: a901050c    	stp	x12, x1, [x8, #16]
100006400: 9000020c    	adrp	x12, 0x100046000 <__RNvNtCstlmcjI6hCd_4main9automatic3run+0x84>
100006404: 3dc07d80    	ldr	q0, [x12, #496]
100006408: 5280002c    	mov	w12, #1
10000640c: 4e080d81    	dup.2d	v1, x12
100006410: ad010500    	stp	q0, q1, [x8, #32]
100006414: a904090b    	stp	x11, x2, [x8, #64]
100006418: 9000020b    	adrp	x11, 0x100046000 <__RNvNtCstlmcjI6hCd_4main9automatic3run+0x9c>
10000641c: 3dc08160    	ldr	q0, [x11, #512]
100006420: 3d801500    	str	q0, [x8, #80]
100006424: f900311f    	str	xzr, [x8, #96]
100006428: 5280004b    	mov	w11, #2
10000642c: 3901a10b    	strb	w11, [x8, #104]
100006430: f9000c08    	str	x8, [x0, #24]
100006434: 9100c50c    	add	x12, x8, #49
100006438: f900140c    	str	x12, [x0, #40]
10000643c: 3cc38000    	ldur	q0, [x0, #56]
100006440: 4e080d61    	dup.2d	v1, x11
100006444: a945b00b    	ldp	x11, x12, [x0, #88]
100006448: 8b090149    	add	x9, x10, x9
10000644c: 8b09016a    	add	x10, x11, x9
100006450: 4e181d21    	mov.d	v1[1], x9
100006454: 4ee18400    	add.2d	v0, v0, v1
100006458: 3c838000    	stur	q0, [x0, #56]
10000645c: eb0c015f    	cmp	x10, x12
100006460: 9a8c8149    	csel	x9, x10, x12, hi
100006464: a905a40a    	stp	x10, x9, [x0, #88]
100006468: aa0803e0    	mov	x0, x8
10000646c: d65f03c0    	ret
100006470: d2800000    	mov	x0, #0
100006474: d65f03c0    	ret
100006478: 1400de11    	b	0x10003dcbc <__RNvNtNtCstlmcjI6hCd_4main15compact_runtime15f64_output_pair24allocate_owned_pair_slow>
