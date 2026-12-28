
/private/tmp/mech-polybench-unroll/all-entry/2mm/original/worker:	file format mach-o arm64

Disassembly of section __TEXT,__text:

000000010003f800 <_mech_compact_borrowed_f64_packet_v1>:
10003f800: d503237f    	pacibsp
10003f804: a9bf7bfd    	stp	x29, x30, [sp, #-16]!
10003f808: 910003fd    	mov	x29, sp
10003f80c: f81f0ffb    	str	x27, [sp, #-16]!
10003f810: a9bf6bf9    	stp	x25, x26, [sp, #-16]!
10003f814: a9bf63f7    	stp	x23, x24, [sp, #-16]!
10003f818: a9bf5bf5    	stp	x21, x22, [sp, #-16]!
10003f81c: a9bf53f3    	stp	x19, x20, [sp, #-16]!
10003f820: fc1f0fee    	str	d14, [sp, #-16]!
10003f824: 6dbf37ec    	stp	d12, d13, [sp, #-16]!
10003f828: 6dbf2fea    	stp	d10, d11, [sp, #-16]!
10003f82c: 6dbf27e8    	stp	d8, d9, [sp, #-16]!
10003f830: d10483ff    	sub	sp, sp, #288
10003f834: aa0203f9    	mov	x25, x2
10003f838: aa0003fa    	mov	x26, x0
10003f83c: f9400036    	ldr	x22, [x1]
10003f840: f9400420    	ldr	x0, [x1, #8]
10003f844: 3cc18020    	ldur	q0, [x1, #24]
10003f848: f9401833    	ldr	x19, [x1, #48]
10003f84c: f9401c22    	ldr	x2, [x1, #56]
10003f850: 3cc48021    	ldur	q1, [x1, #72]
10003f854: f9403034    	ldr	x20, [x1, #96]
10003f858: f9403423    	ldr	x3, [x1, #104]
10003f85c: 3cc78022    	ldur	q2, [x1, #120]
10003f860: f9404835    	ldr	x21, [x1, #144]
10003f864: f9404c24    	ldr	x4, [x1, #152]
10003f868: 3cca8023    	ldur	q3, [x1, #168]
10003f86c: f9406038    	ldr	x24, [x1, #192]
10003f870: f9406437    	ldr	x23, [x1, #200]
10003f874: aa0103fb    	mov	x27, x1
10003f878: 9c00a7c4    	ldr	q4, 0x100040d70 <_mech_compact_borrowed_f64_packet_v1+0x1570>
10003f87c: 6e241c00    	eor.16b	v0, v0, v4
10003f880: 9c00a804    	ldr	q4, 0x100040d80 <_mech_compact_borrowed_f64_packet_v1+0x1580>
10003f884: 6e241c21    	eor.16b	v1, v1, v4
10003f888: 4ea11c00    	orr.16b	v0, v0, v1
10003f88c: 9c00a821    	ldr	q1, 0x100040d90 <_mech_compact_borrowed_f64_packet_v1+0x1590>
10003f890: 6e211c41    	eor.16b	v1, v2, v1
10003f894: 4ea11c00    	orr.16b	v0, v0, v1
10003f898: 9c00a841    	ldr	q1, 0x100040da0 <_mech_compact_borrowed_f64_packet_v1+0x15a0>
10003f89c: 6e211c61    	eor.16b	v1, v3, v1
10003f8a0: 4ea11c00    	orr.16b	v0, v0, v1
10003f8a4: d2802c01    	mov	x1, #352
10003f8a8: ca010000    	eor	x0, x0, x1
10003f8ac: d2803181    	mov	x1, #396
10003f8b0: ca010041    	eor	x1, x2, x1
10003f8b4: aa010000    	orr	x0, x0, x1
10003f8b8: d2803601    	mov	x1, #432
10003f8bc: ca010061    	eor	x1, x3, x1
10003f8c0: aa010000    	orr	x0, x0, x1
10003f8c4: d2790481    	eor	x1, x4, #0x180
10003f8c8: aa010000    	orr	x0, x0, x1
10003f8cc: 4e080c01    	dup.2d	v1, x0
10003f8d0: 4ea11c00    	orr.16b	v0, v0, v1
10003f8d4: 6ea0a400    	umaxp.4s	v0, v0, v0
10003f8d8: 4e083c00    	mov.d	x0, v0[0]
10003f8dc: b500a420    	cbnz	x0, 0x100040d60 <_mech_compact_borrowed_f64_packet_v1+0x1560>
10003f8e0: d2803001    	mov	x1, #384
10003f8e4: b0fffe22    	adrp	x2, 0x100004000 <_mech_compact_generic_borrowed_product+0x3778>
10003f8e8: 911ef042    	add	x2, x2, #1980
10003f8ec: aa1a03e0    	mov	x0, x26
10003f8f0: d63f0040    	blr	x2
10003f8f4: aa0103e9    	mov	x9, x1
10003f8f8: b400a2c0    	cbz	x0, 0x100040d50 <_mech_compact_borrowed_f64_packet_v1+0x1550>
10003f8fc: d2800102    	mov	x2, #8
10003f900: 4f00e400    	movi.16b	v0, #0
10003f904: 9106c263    	add	x3, x19, #432
10003f908: 9e670301    	fmov	d1, x24
10003f90c: 4e080421    	dup.2d	v1, v1[0]
10003f910: 910003e4    	mov	x4, sp
10003f914: 9e6702e2    	fmov	d2, x23
10003f918: 4e080442    	dup.2d	v2, v2[0]
10003f91c: aa0003e5    	mov	x5, x0
10003f920: fd4002dc    	ldr	d28, [x22]
10003f924: 9102c2c1    	add	x1, x22, #176
10003f928: 4d40843c    	ld1.d	{ v28 }[1], [x1]
10003f92c: ad401a64    	ldp	q4, q6, [x19]
10003f930: 4fc49383    	fmul.2d	v3, v28, v4[0]
10003f934: 4e63d403    	fadd.2d	v3, v0, v3
10003f938: 4fc49b84    	fmul.2d	v4, v28, v4[1]
10003f93c: 4e64d404    	fadd.2d	v4, v0, v4
10003f940: 4fc69385    	fmul.2d	v5, v28, v6[0]
10003f944: 4e65d405    	fadd.2d	v5, v0, v5
10003f948: 4fc69b86    	fmul.2d	v6, v28, v6[1]
10003f94c: 4e66d406    	fadd.2d	v6, v0, v6
10003f950: ad414a70    	ldp	q16, q18, [x19, #32]
10003f954: 4fd09387    	fmul.2d	v7, v28, v16[0]
10003f958: 4e67d407    	fadd.2d	v7, v0, v7
10003f95c: 4fd09b90    	fmul.2d	v16, v28, v16[1]
10003f960: 4e70d410    	fadd.2d	v16, v0, v16
10003f964: 4fd29391    	fmul.2d	v17, v28, v18[0]
10003f968: 4e71d411    	fadd.2d	v17, v0, v17
10003f96c: 4fd29b92    	fmul.2d	v18, v28, v18[1]
10003f970: 4e72d412    	fadd.2d	v18, v0, v18
10003f974: ad425a74    	ldp	q20, q22, [x19, #64]
10003f978: 4fd49393    	fmul.2d	v19, v28, v20[0]
10003f97c: 4e73d413    	fadd.2d	v19, v0, v19
10003f980: 4fd49b94    	fmul.2d	v20, v28, v20[1]
10003f984: 4e74d414    	fadd.2d	v20, v0, v20
10003f988: 4fd69395    	fmul.2d	v21, v28, v22[0]
10003f98c: 4e75d415    	fadd.2d	v21, v0, v21
10003f990: 4fd69b96    	fmul.2d	v22, v28, v22[1]
10003f994: 4e76d416    	fadd.2d	v22, v0, v22
10003f998: ad436a78    	ldp	q24, q26, [x19, #96]
10003f99c: 4fd89397    	fmul.2d	v23, v28, v24[0]
10003f9a0: 4e77d417    	fadd.2d	v23, v0, v23
10003f9a4: 4fd89b98    	fmul.2d	v24, v28, v24[1]
10003f9a8: 4e78d418    	fadd.2d	v24, v0, v24
10003f9ac: 4fda9399    	fmul.2d	v25, v28, v26[0]
10003f9b0: 4e79d419    	fadd.2d	v25, v0, v25
10003f9b4: 4fda9b9a    	fmul.2d	v26, v28, v26[1]
10003f9b8: 4e7ad41a    	fadd.2d	v26, v0, v26
10003f9bc: 3dc0227d    	ldr	q29, [x19, #128]
10003f9c0: 4fdd939b    	fmul.2d	v27, v28, v29[0]
10003f9c4: 4e7bd41b    	fadd.2d	v27, v0, v27
10003f9c8: 4fdd9b9c    	fmul.2d	v28, v28, v29[1]
10003f9cc: 4e7cd41c    	fadd.2d	v28, v0, v28
10003f9d0: 910022c1    	add	x1, x22, #8
10003f9d4: fd4006dd    	ldr	d29, [x22, #8]
10003f9d8: 9102c021    	add	x1, x1, #176
10003f9dc: 4d40843d    	ld1.d	{ v29 }[1], [x1]
10003f9e0: 91024261    	add	x1, x19, #144
10003f9e4: ad40783f    	ldp	q31, q30, [x1]
10003f9e8: 4fdf93a8    	fmul.2d	v8, v29, v31[0]
10003f9ec: 4e68d463    	fadd.2d	v3, v3, v8
10003f9f0: 4fdf9bbf    	fmul.2d	v31, v29, v31[1]
10003f9f4: 4e7fd484    	fadd.2d	v4, v4, v31
10003f9f8: 4fde93bf    	fmul.2d	v31, v29, v30[0]
10003f9fc: 4e7fd4a5    	fadd.2d	v5, v5, v31
10003fa00: 4fde9bbe    	fmul.2d	v30, v29, v30[1]
10003fa04: 4e7ed4c6    	fadd.2d	v6, v6, v30
10003fa08: ad41783f    	ldp	q31, q30, [x1, #32]
10003fa0c: 4fdf93a8    	fmul.2d	v8, v29, v31[0]
10003fa10: 4e68d4e7    	fadd.2d	v7, v7, v8
10003fa14: 4fdf9bbf    	fmul.2d	v31, v29, v31[1]
10003fa18: 4e7fd610    	fadd.2d	v16, v16, v31
10003fa1c: 4fde93bf    	fmul.2d	v31, v29, v30[0]
10003fa20: 4e7fd631    	fadd.2d	v17, v17, v31
10003fa24: 4fde9bbe    	fmul.2d	v30, v29, v30[1]
10003fa28: 4e7ed652    	fadd.2d	v18, v18, v30
10003fa2c: ad42783f    	ldp	q31, q30, [x1, #64]
10003fa30: 4fdf93a8    	fmul.2d	v8, v29, v31[0]
10003fa34: 4e68d673    	fadd.2d	v19, v19, v8
10003fa38: 4fdf9bbf    	fmul.2d	v31, v29, v31[1]
10003fa3c: 4e7fd694    	fadd.2d	v20, v20, v31
10003fa40: 4fde93bf    	fmul.2d	v31, v29, v30[0]
10003fa44: 4e7fd6b5    	fadd.2d	v21, v21, v31
10003fa48: 4fde9bbe    	fmul.2d	v30, v29, v30[1]
10003fa4c: 4e7ed6d6    	fadd.2d	v22, v22, v30
10003fa50: ad43783f    	ldp	q31, q30, [x1, #96]
10003fa54: 4fdf93a8    	fmul.2d	v8, v29, v31[0]
10003fa58: 4e68d6f7    	fadd.2d	v23, v23, v8
10003fa5c: 4fdf9bbf    	fmul.2d	v31, v29, v31[1]
10003fa60: 4e7fd718    	fadd.2d	v24, v24, v31
10003fa64: 4fde93bf    	fmul.2d	v31, v29, v30[0]
10003fa68: 4e7fd739    	fadd.2d	v25, v25, v31
10003fa6c: 4fde9bbe    	fmul.2d	v30, v29, v30[1]
10003fa70: 4e7ed75a    	fadd.2d	v26, v26, v30
10003fa74: 3dc0467e    	ldr	q30, [x19, #272]
10003fa78: 4fde93bf    	fmul.2d	v31, v29, v30[0]
10003fa7c: 4e7fd77b    	fadd.2d	v27, v27, v31
10003fa80: 4fde9bbd    	fmul.2d	v29, v29, v30[1]
10003fa84: 4e7dd79c    	fadd.2d	v28, v28, v29
10003fa88: 910042c1    	add	x1, x22, #16
10003fa8c: fd400add    	ldr	d29, [x22, #16]
10003fa90: 9102c021    	add	x1, x1, #176
10003fa94: 4d40843d    	ld1.d	{ v29 }[1], [x1]
10003fa98: 91048261    	add	x1, x19, #288
10003fa9c: ad40783f    	ldp	q31, q30, [x1]
10003faa0: 4fdf93a8    	fmul.2d	v8, v29, v31[0]
10003faa4: 4e68d463    	fadd.2d	v3, v3, v8
10003faa8: 4fdf9bbf    	fmul.2d	v31, v29, v31[1]
10003faac: 4e7fd484    	fadd.2d	v4, v4, v31
10003fab0: 4fde93bf    	fmul.2d	v31, v29, v30[0]
10003fab4: 4e7fd4a5    	fadd.2d	v5, v5, v31
10003fab8: 4fde9bbe    	fmul.2d	v30, v29, v30[1]
10003fabc: 4e7ed4c6    	fadd.2d	v6, v6, v30
10003fac0: ad41783f    	ldp	q31, q30, [x1, #32]
10003fac4: 4fdf93a8    	fmul.2d	v8, v29, v31[0]
10003fac8: 4e68d4e7    	fadd.2d	v7, v7, v8
10003facc: 4fdf9bbf    	fmul.2d	v31, v29, v31[1]
10003fad0: 4e7fd610    	fadd.2d	v16, v16, v31
10003fad4: 4fde93bf    	fmul.2d	v31, v29, v30[0]
10003fad8: 4e7fd631    	fadd.2d	v17, v17, v31
10003fadc: 4fde9bbe    	fmul.2d	v30, v29, v30[1]
10003fae0: 4e7ed652    	fadd.2d	v18, v18, v30
10003fae4: ad42783f    	ldp	q31, q30, [x1, #64]
10003fae8: 4fdf93a8    	fmul.2d	v8, v29, v31[0]
10003faec: 4e68d673    	fadd.2d	v19, v19, v8
10003faf0: 4fdf9bbf    	fmul.2d	v31, v29, v31[1]
10003faf4: 4e7fd694    	fadd.2d	v20, v20, v31
10003faf8: 4fde93bf    	fmul.2d	v31, v29, v30[0]
10003fafc: 4e7fd6b5    	fadd.2d	v21, v21, v31
10003fb00: 4fde9bbe    	fmul.2d	v30, v29, v30[1]
10003fb04: 4e7ed6d6    	fadd.2d	v22, v22, v30
10003fb08: ad43783f    	ldp	q31, q30, [x1, #96]
10003fb0c: 4fdf93a8    	fmul.2d	v8, v29, v31[0]
10003fb10: 4e68d6f7    	fadd.2d	v23, v23, v8
10003fb14: 4fdf9bbf    	fmul.2d	v31, v29, v31[1]
10003fb18: 4e7fd718    	fadd.2d	v24, v24, v31
10003fb1c: 4fde93bf    	fmul.2d	v31, v29, v30[0]
10003fb20: 4e7fd739    	fadd.2d	v25, v25, v31
10003fb24: 4fde9bbe    	fmul.2d	v30, v29, v30[1]
10003fb28: 4e7ed75a    	fadd.2d	v26, v26, v30
10003fb2c: 3dc06a7e    	ldr	q30, [x19, #416]
10003fb30: 4fde93bf    	fmul.2d	v31, v29, v30[0]
10003fb34: 4e7fd77b    	fadd.2d	v27, v27, v31
10003fb38: 4fde9bbd    	fmul.2d	v29, v29, v30[1]
10003fb3c: 4e7dd79c    	fadd.2d	v28, v28, v29
10003fb40: 910062c1    	add	x1, x22, #24
10003fb44: fd400edd    	ldr	d29, [x22, #24]
10003fb48: 9102c021    	add	x1, x1, #176
10003fb4c: 4d40843d    	ld1.d	{ v29 }[1], [x1]
10003fb50: ad40787f    	ldp	q31, q30, [x3]
10003fb54: 4fdf93a8    	fmul.2d	v8, v29, v31[0]
10003fb58: 4e68d463    	fadd.2d	v3, v3, v8
10003fb5c: 4fdf9bbf    	fmul.2d	v31, v29, v31[1]
10003fb60: 4e7fd484    	fadd.2d	v4, v4, v31
10003fb64: 4fde93bf    	fmul.2d	v31, v29, v30[0]
10003fb68: 4e7fd4a5    	fadd.2d	v5, v5, v31
10003fb6c: 4fde9bbe    	fmul.2d	v30, v29, v30[1]
10003fb70: 4e7ed4c6    	fadd.2d	v6, v6, v30
10003fb74: ad41787f    	ldp	q31, q30, [x3, #32]
10003fb78: 4fdf93a8    	fmul.2d	v8, v29, v31[0]
10003fb7c: 4e68d4e7    	fadd.2d	v7, v7, v8
10003fb80: 4fdf9bbf    	fmul.2d	v31, v29, v31[1]
10003fb84: 4e7fd610    	fadd.2d	v16, v16, v31
10003fb88: 4fde93bf    	fmul.2d	v31, v29, v30[0]
10003fb8c: 4e7fd631    	fadd.2d	v17, v17, v31
10003fb90: 4fde9bbe    	fmul.2d	v30, v29, v30[1]
10003fb94: 4e7ed652    	fadd.2d	v18, v18, v30
10003fb98: ad42787f    	ldp	q31, q30, [x3, #64]
10003fb9c: 4fdf93a8    	fmul.2d	v8, v29, v31[0]
10003fba0: 4e68d673    	fadd.2d	v19, v19, v8
10003fba4: 4fdf9bbf    	fmul.2d	v31, v29, v31[1]
10003fba8: 4e7fd694    	fadd.2d	v20, v20, v31
10003fbac: 4fde93bf    	fmul.2d	v31, v29, v30[0]
10003fbb0: 4e7fd6b5    	fadd.2d	v21, v21, v31
10003fbb4: 4fde9bbe    	fmul.2d	v30, v29, v30[1]
10003fbb8: 4e7ed6d6    	fadd.2d	v22, v22, v30
10003fbbc: ad43787f    	ldp	q31, q30, [x3, #96]
10003fbc0: 4fdf93a8    	fmul.2d	v8, v29, v31[0]
10003fbc4: 4e68d6f7    	fadd.2d	v23, v23, v8
10003fbc8: 4fdf9bbf    	fmul.2d	v31, v29, v31[1]
10003fbcc: 4e7fd718    	fadd.2d	v24, v24, v31
10003fbd0: 4fde93bf    	fmul.2d	v31, v29, v30[0]
10003fbd4: 4e7fd739    	fadd.2d	v25, v25, v31
10003fbd8: 4fde9bbe    	fmul.2d	v30, v29, v30[1]
10003fbdc: 4e7ed75a    	fadd.2d	v26, v26, v30
10003fbe0: 3dc08e7e    	ldr	q30, [x19, #560]
10003fbe4: 4fde93bf    	fmul.2d	v31, v29, v30[0]
10003fbe8: 4e7fd77b    	fadd.2d	v27, v27, v31
10003fbec: 4fde9bbd    	fmul.2d	v29, v29, v30[1]
10003fbf0: 4e7dd79c    	fadd.2d	v28, v28, v29
10003fbf4: 910082c1    	add	x1, x22, #32
10003fbf8: fd4012dd    	ldr	d29, [x22, #32]
10003fbfc: 9102c021    	add	x1, x1, #176
10003fc00: 4d40843d    	ld1.d	{ v29 }[1], [x1]
10003fc04: 91090261    	add	x1, x19, #576
10003fc08: ad40783f    	ldp	q31, q30, [x1]
10003fc0c: 4fdf93a8    	fmul.2d	v8, v29, v31[0]
10003fc10: 4e68d463    	fadd.2d	v3, v3, v8
10003fc14: 4fdf9bbf    	fmul.2d	v31, v29, v31[1]
10003fc18: 4e7fd484    	fadd.2d	v4, v4, v31
10003fc1c: 4fde93bf    	fmul.2d	v31, v29, v30[0]
10003fc20: 4e7fd4a5    	fadd.2d	v5, v5, v31
10003fc24: 4fde9bbe    	fmul.2d	v30, v29, v30[1]
10003fc28: 4e7ed4c6    	fadd.2d	v6, v6, v30
10003fc2c: ad41783f    	ldp	q31, q30, [x1, #32]
10003fc30: 4fdf93a8    	fmul.2d	v8, v29, v31[0]
10003fc34: 4e68d4e7    	fadd.2d	v7, v7, v8
10003fc38: 4fdf9bbf    	fmul.2d	v31, v29, v31[1]
10003fc3c: 4e7fd610    	fadd.2d	v16, v16, v31
10003fc40: 4fde93bf    	fmul.2d	v31, v29, v30[0]
10003fc44: 4e7fd631    	fadd.2d	v17, v17, v31
10003fc48: 4fde9bbe    	fmul.2d	v30, v29, v30[1]
10003fc4c: 4e7ed652    	fadd.2d	v18, v18, v30
10003fc50: ad42783f    	ldp	q31, q30, [x1, #64]
10003fc54: 4fdf93a8    	fmul.2d	v8, v29, v31[0]
10003fc58: 4e68d673    	fadd.2d	v19, v19, v8
10003fc5c: 4fdf9bbf    	fmul.2d	v31, v29, v31[1]
10003fc60: 4e7fd694    	fadd.2d	v20, v20, v31
10003fc64: 4fde93bf    	fmul.2d	v31, v29, v30[0]
10003fc68: 4e7fd6b5    	fadd.2d	v21, v21, v31
10003fc6c: 4fde9bbe    	fmul.2d	v30, v29, v30[1]
10003fc70: 4e7ed6d6    	fadd.2d	v22, v22, v30
10003fc74: ad437828    	ldp	q8, q30, [x1, #96]
10003fc78: 4fc893bf    	fmul.2d	v31, v29, v8[0]
10003fc7c: 4e7fd6ff    	fadd.2d	v31, v23, v31
10003fc80: 4fc89bb7    	fmul.2d	v23, v29, v8[1]
10003fc84: 4e77d717    	fadd.2d	v23, v24, v23
10003fc88: 4fde93b8    	fmul.2d	v24, v29, v30[0]
10003fc8c: 4e78d738    	fadd.2d	v24, v25, v24
10003fc90: 4fde9bb9    	fmul.2d	v25, v29, v30[1]
10003fc94: 4e79d759    	fadd.2d	v25, v26, v25
10003fc98: 3dc0b27e    	ldr	q30, [x19, #704]
10003fc9c: 4fde93ba    	fmul.2d	v26, v29, v30[0]
10003fca0: 4e7ad77a    	fadd.2d	v26, v27, v26
10003fca4: 4fde9bbb    	fmul.2d	v27, v29, v30[1]
10003fca8: 4e7bd79b    	fadd.2d	v27, v28, v27
10003fcac: 9100a2c1    	add	x1, x22, #40
10003fcb0: fd4016c8    	ldr	d8, [x22, #40]
10003fcb4: 9102c021    	add	x1, x1, #176
10003fcb8: 4d408428    	ld1.d	{ v8 }[1], [x1]
10003fcbc: 910b4261    	add	x1, x19, #720
10003fcc0: ad40703d    	ldp	q29, q28, [x1]
10003fcc4: 4fdd911e    	fmul.2d	v30, v8, v29[0]
10003fcc8: 4e7ed47e    	fadd.2d	v30, v3, v30
10003fccc: 4fdd9903    	fmul.2d	v3, v8, v29[1]
10003fcd0: 4e63d483    	fadd.2d	v3, v4, v3
10003fcd4: 4fdc9104    	fmul.2d	v4, v8, v28[0]
10003fcd8: 4e64d4a4    	fadd.2d	v4, v5, v4
10003fcdc: 4fdc9905    	fmul.2d	v5, v8, v28[1]
10003fce0: 4e65d4c5    	fadd.2d	v5, v6, v5
10003fce4: ad417026    	ldp	q6, q28, [x1, #32]
10003fce8: 4fc6911d    	fmul.2d	v29, v8, v6[0]
10003fcec: 4e7dd4fd    	fadd.2d	v29, v7, v29
10003fcf0: 4fc69906    	fmul.2d	v6, v8, v6[1]
10003fcf4: 4e66d606    	fadd.2d	v6, v16, v6
10003fcf8: 4fdc9107    	fmul.2d	v7, v8, v28[0]
10003fcfc: 4e67d627    	fadd.2d	v7, v17, v7
10003fd00: 4fdc9910    	fmul.2d	v16, v8, v28[1]
10003fd04: 4e70d650    	fadd.2d	v16, v18, v16
10003fd08: ad422431    	ldp	q17, q9, [x1, #64]
10003fd0c: 4fd1911c    	fmul.2d	v28, v8, v17[0]
10003fd10: 4e7cd67c    	fadd.2d	v28, v19, v28
10003fd14: 4fd19911    	fmul.2d	v17, v8, v17[1]
10003fd18: 4e71d691    	fadd.2d	v17, v20, v17
10003fd1c: 4fc99112    	fmul.2d	v18, v8, v9[0]
10003fd20: 4e72d6b2    	fadd.2d	v18, v21, v18
10003fd24: 4fc99913    	fmul.2d	v19, v8, v9[1]
10003fd28: 4e73d6d3    	fadd.2d	v19, v22, v19
10003fd2c: ad435834    	ldp	q20, q22, [x1, #96]
10003fd30: 4fd49115    	fmul.2d	v21, v8, v20[0]
10003fd34: 4e75d7ff    	fadd.2d	v31, v31, v21
10003fd38: 4fd49914    	fmul.2d	v20, v8, v20[1]
10003fd3c: 4e74d6f4    	fadd.2d	v20, v23, v20
10003fd40: 4fd69115    	fmul.2d	v21, v8, v22[0]
10003fd44: 4e75d715    	fadd.2d	v21, v24, v21
10003fd48: 4fd69916    	fmul.2d	v22, v8, v22[1]
10003fd4c: 4e76d736    	fadd.2d	v22, v25, v22
10003fd50: 3dc0d678    	ldr	q24, [x19, #848]
10003fd54: 4fd89117    	fmul.2d	v23, v8, v24[0]
10003fd58: 4e77d757    	fadd.2d	v23, v26, v23
10003fd5c: 4fd89918    	fmul.2d	v24, v8, v24[1]
10003fd60: 4e78d77b    	fadd.2d	v27, v27, v24
10003fd64: 9100c2c1    	add	x1, x22, #48
10003fd68: fd401ac8    	ldr	d8, [x22, #48]
10003fd6c: 9102c021    	add	x1, x1, #176
10003fd70: 4d408428    	ld1.d	{ v8 }[1], [x1]
10003fd74: 910d8261    	add	x1, x19, #864
10003fd78: ad406039    	ldp	q25, q24, [x1]
10003fd7c: 4fd9911a    	fmul.2d	v26, v8, v25[0]
10003fd80: 4e7ad7da    	fadd.2d	v26, v30, v26
10003fd84: 4fd9991e    	fmul.2d	v30, v8, v25[1]
10003fd88: 4e7ed47e    	fadd.2d	v30, v3, v30
10003fd8c: 4fd89103    	fmul.2d	v3, v8, v24[0]
10003fd90: 4e63d483    	fadd.2d	v3, v4, v3
10003fd94: 4fd89904    	fmul.2d	v4, v8, v24[1]
10003fd98: 4e64d4a4    	fadd.2d	v4, v5, v4
10003fd9c: ad416025    	ldp	q5, q24, [x1, #32]
10003fda0: 4fc59119    	fmul.2d	v25, v8, v5[0]
10003fda4: 4e79d7b9    	fadd.2d	v25, v29, v25
10003fda8: 4fc5991d    	fmul.2d	v29, v8, v5[1]
10003fdac: 4e7dd4dd    	fadd.2d	v29, v6, v29
10003fdb0: 4fd89105    	fmul.2d	v5, v8, v24[0]
10003fdb4: 4e65d4e5    	fadd.2d	v5, v7, v5
10003fdb8: 4fd89906    	fmul.2d	v6, v8, v24[1]
10003fdbc: 4e66d606    	fadd.2d	v6, v16, v6
10003fdc0: ad424027    	ldp	q7, q16, [x1, #64]
10003fdc4: 4fc79118    	fmul.2d	v24, v8, v7[0]
10003fdc8: 4e78d798    	fadd.2d	v24, v28, v24
10003fdcc: 4fc7991c    	fmul.2d	v28, v8, v7[1]
10003fdd0: 4e7cd63c    	fadd.2d	v28, v17, v28
10003fdd4: 4fd09107    	fmul.2d	v7, v8, v16[0]
10003fdd8: 4e67d647    	fadd.2d	v7, v18, v7
10003fddc: 4fd09910    	fmul.2d	v16, v8, v16[1]
10003fde0: 4e70d670    	fadd.2d	v16, v19, v16
10003fde4: ad434c31    	ldp	q17, q19, [x1, #96]
10003fde8: 4fd19112    	fmul.2d	v18, v8, v17[0]
10003fdec: 4e72d7ff    	fadd.2d	v31, v31, v18
10003fdf0: 4fd19911    	fmul.2d	v17, v8, v17[1]
10003fdf4: 4e71d691    	fadd.2d	v17, v20, v17
10003fdf8: 4fd39112    	fmul.2d	v18, v8, v19[0]
10003fdfc: 4e72d6b2    	fadd.2d	v18, v21, v18
10003fe00: 4fd39913    	fmul.2d	v19, v8, v19[1]
10003fe04: 4e73d6d3    	fadd.2d	v19, v22, v19
10003fe08: 3dc0fa74    	ldr	q20, [x19, #992]
10003fe0c: 4fd49115    	fmul.2d	v21, v8, v20[0]
10003fe10: 4e75d6f7    	fadd.2d	v23, v23, v21
10003fe14: 4fd49914    	fmul.2d	v20, v8, v20[1]
10003fe18: 4e74d77b    	fadd.2d	v27, v27, v20
10003fe1c: 9100e2c1    	add	x1, x22, #56
10003fe20: fd401ec8    	ldr	d8, [x22, #56]
10003fe24: 9102c021    	add	x1, x1, #176
10003fe28: 4d408428    	ld1.d	{ v8 }[1], [x1]
10003fe2c: 910fc261    	add	x1, x19, #1008
10003fe30: ad405035    	ldp	q21, q20, [x1]
10003fe34: 4fd59116    	fmul.2d	v22, v8, v21[0]
10003fe38: 4e76d756    	fadd.2d	v22, v26, v22
10003fe3c: 4fd5991a    	fmul.2d	v26, v8, v21[1]
10003fe40: 4e7ad7da    	fadd.2d	v26, v30, v26
10003fe44: 4fd4911e    	fmul.2d	v30, v8, v20[0]
10003fe48: 4e7ed47e    	fadd.2d	v30, v3, v30
10003fe4c: 4fd49903    	fmul.2d	v3, v8, v20[1]
10003fe50: 4e63d483    	fadd.2d	v3, v4, v3
10003fe54: ad411034    	ldp	q20, q4, [x1, #32]
10003fe58: 4fd49115    	fmul.2d	v21, v8, v20[0]
10003fe5c: 4e75d735    	fadd.2d	v21, v25, v21
10003fe60: 4fd49919    	fmul.2d	v25, v8, v20[1]
10003fe64: 4e79d7b9    	fadd.2d	v25, v29, v25
10003fe68: 4fc4911d    	fmul.2d	v29, v8, v4[0]
10003fe6c: 4e7dd4bd    	fadd.2d	v29, v5, v29
10003fe70: 4fc49904    	fmul.2d	v4, v8, v4[1]
10003fe74: 4e64d4c4    	fadd.2d	v4, v6, v4
10003fe78: ad421426    	ldp	q6, q5, [x1, #64]
10003fe7c: 4fc69114    	fmul.2d	v20, v8, v6[0]
10003fe80: 4e74d714    	fadd.2d	v20, v24, v20
10003fe84: 4fc69918    	fmul.2d	v24, v8, v6[1]
10003fe88: 4e78d798    	fadd.2d	v24, v28, v24
10003fe8c: 4fc5911c    	fmul.2d	v28, v8, v5[0]
10003fe90: 4e7cd4fc    	fadd.2d	v28, v7, v28
10003fe94: 4fc59905    	fmul.2d	v5, v8, v5[1]
10003fe98: 4e65d605    	fadd.2d	v5, v16, v5
10003fe9c: ad434026    	ldp	q6, q16, [x1, #96]
10003fea0: 4fc69107    	fmul.2d	v7, v8, v6[0]
10003fea4: 4e67d7ff    	fadd.2d	v31, v31, v7
10003fea8: 4fc69906    	fmul.2d	v6, v8, v6[1]
10003feac: 4e66d626    	fadd.2d	v6, v17, v6
10003feb0: 4fd09107    	fmul.2d	v7, v8, v16[0]
10003feb4: 4e67d647    	fadd.2d	v7, v18, v7
10003feb8: 4fd09910    	fmul.2d	v16, v8, v16[1]
10003febc: 4e70d673    	fadd.2d	v19, v19, v16
10003fec0: 3dc11e70    	ldr	q16, [x19, #1136]
10003fec4: 4fd09111    	fmul.2d	v17, v8, v16[0]
10003fec8: 4e71d6f7    	fadd.2d	v23, v23, v17
10003fecc: 4fd09910    	fmul.2d	v16, v8, v16[1]
10003fed0: 4e70d77b    	fadd.2d	v27, v27, v16
10003fed4: 910102c1    	add	x1, x22, #64
10003fed8: fd4022c8    	ldr	d8, [x22, #64]
10003fedc: 9102c021    	add	x1, x1, #176
10003fee0: 4d408428    	ld1.d	{ v8 }[1], [x1]
10003fee4: 91120261    	add	x1, x19, #1152
10003fee8: ad404031    	ldp	q17, q16, [x1]
10003feec: 4fd19112    	fmul.2d	v18, v8, v17[0]
10003fef0: 4e72d6d2    	fadd.2d	v18, v22, v18
10003fef4: 4fd19916    	fmul.2d	v22, v8, v17[1]
10003fef8: 4e76d756    	fadd.2d	v22, v26, v22
10003fefc: 4fd0911a    	fmul.2d	v26, v8, v16[0]
10003ff00: 4e7ad7da    	fadd.2d	v26, v30, v26
10003ff04: 4fd0991e    	fmul.2d	v30, v8, v16[1]
10003ff08: 4e7ed47e    	fadd.2d	v30, v3, v30
10003ff0c: ad410c30    	ldp	q16, q3, [x1, #32]
10003ff10: 4fd09111    	fmul.2d	v17, v8, v16[0]
10003ff14: 4e71d6b1    	fadd.2d	v17, v21, v17
10003ff18: 4fd09915    	fmul.2d	v21, v8, v16[1]
10003ff1c: 4e75d735    	fadd.2d	v21, v25, v21
10003ff20: 4fc39119    	fmul.2d	v25, v8, v3[0]
10003ff24: 4e79d7b9    	fadd.2d	v25, v29, v25
10003ff28: 4fc3991d    	fmul.2d	v29, v8, v3[1]
10003ff2c: 4e7dd49d    	fadd.2d	v29, v4, v29
10003ff30: ad420c24    	ldp	q4, q3, [x1, #64]
10003ff34: 4fc49110    	fmul.2d	v16, v8, v4[0]
10003ff38: 4e70d690    	fadd.2d	v16, v20, v16
10003ff3c: 4fc49914    	fmul.2d	v20, v8, v4[1]
10003ff40: 4e74d714    	fadd.2d	v20, v24, v20
10003ff44: 4fc39118    	fmul.2d	v24, v8, v3[0]
10003ff48: 4e78d798    	fadd.2d	v24, v28, v24
10003ff4c: 4fc3991c    	fmul.2d	v28, v8, v3[1]
10003ff50: 4e7cd4bc    	fadd.2d	v28, v5, v28
10003ff54: ad431423    	ldp	q3, q5, [x1, #96]
10003ff58: 4fc39104    	fmul.2d	v4, v8, v3[0]
10003ff5c: 4e64d7ff    	fadd.2d	v31, v31, v4
10003ff60: 4fc39903    	fmul.2d	v3, v8, v3[1]
10003ff64: 4e63d4c3    	fadd.2d	v3, v6, v3
10003ff68: 4fc59104    	fmul.2d	v4, v8, v5[0]
10003ff6c: 4e64d4e4    	fadd.2d	v4, v7, v4
10003ff70: 4fc59905    	fmul.2d	v5, v8, v5[1]
10003ff74: 4e65d673    	fadd.2d	v19, v19, v5
10003ff78: 3dc14265    	ldr	q5, [x19, #1280]
10003ff7c: 4fc59106    	fmul.2d	v6, v8, v5[0]
10003ff80: 4e66d6f7    	fadd.2d	v23, v23, v6
10003ff84: 4fc59905    	fmul.2d	v5, v8, v5[1]
10003ff88: 4e65d77b    	fadd.2d	v27, v27, v5
10003ff8c: 910122cf    	add	x15, x22, #72
10003ff90: fd4026c5    	ldr	d5, [x22, #72]
10003ff94: 9102c1ef    	add	x15, x15, #176
10003ff98: 4d4085e5    	ld1.d	{ v5 }[1], [x15]
10003ff9c: 9114426f    	add	x15, x19, #1296
10003ffa0: ad4019e7    	ldp	q7, q6, [x15]
10003ffa4: 4fc790ae    	fmul.2d	v14, v5, v7[0]
10003ffa8: 4e6ed652    	fadd.2d	v18, v18, v14
10003ffac: 4fc798a7    	fmul.2d	v7, v5, v7[1]
10003ffb0: 4e67d6d6    	fadd.2d	v22, v22, v7
10003ffb4: 4fc690a7    	fmul.2d	v7, v5, v6[0]
10003ffb8: 4e67d75a    	fadd.2d	v26, v26, v7
10003ffbc: 4fc698a6    	fmul.2d	v6, v5, v6[1]
10003ffc0: 4e66d7de    	fadd.2d	v30, v30, v6
10003ffc4: ad4119e7    	ldp	q7, q6, [x15, #32]
10003ffc8: 4fc790ad    	fmul.2d	v13, v5, v7[0]
10003ffcc: 4e6dd631    	fadd.2d	v17, v17, v13
10003ffd0: 4fc798a7    	fmul.2d	v7, v5, v7[1]
10003ffd4: 4e67d6b5    	fadd.2d	v21, v21, v7
10003ffd8: 4fc690a7    	fmul.2d	v7, v5, v6[0]
10003ffdc: 4e67d739    	fadd.2d	v25, v25, v7
10003ffe0: 4fc698a6    	fmul.2d	v6, v5, v6[1]
10003ffe4: 4e66d7bd    	fadd.2d	v29, v29, v6
10003ffe8: ad4219e7    	ldp	q7, q6, [x15, #64]
10003ffec: 4fc790ac    	fmul.2d	v12, v5, v7[0]
10003fff0: 4e6cd610    	fadd.2d	v16, v16, v12
10003fff4: 4fc798a7    	fmul.2d	v7, v5, v7[1]
10003fff8: 4e67d694    	fadd.2d	v20, v20, v7
10003fffc: 4fc690a7    	fmul.2d	v7, v5, v6[0]
100040000: 4e67d718    	fadd.2d	v24, v24, v7
100040004: 4fc698a6    	fmul.2d	v6, v5, v6[1]
100040008: 4e66d79c    	fadd.2d	v28, v28, v6
10004000c: ad4319e7    	ldp	q7, q6, [x15, #96]
100040010: 4fc790ab    	fmul.2d	v11, v5, v7[0]
100040014: 4e6bd7ff    	fadd.2d	v31, v31, v11
100040018: 4fc798a7    	fmul.2d	v7, v5, v7[1]
10004001c: 4e67d463    	fadd.2d	v3, v3, v7
100040020: 4fc690a7    	fmul.2d	v7, v5, v6[0]
100040024: 4e67d484    	fadd.2d	v4, v4, v7
100040028: 4fc698a6    	fmul.2d	v6, v5, v6[1]
10004002c: 4e66d673    	fadd.2d	v19, v19, v6
100040030: 3dc16666    	ldr	q6, [x19, #1424]
100040034: 4fc690a7    	fmul.2d	v7, v5, v6[0]
100040038: 4e67d6f7    	fadd.2d	v23, v23, v7
10004003c: 4fc698a5    	fmul.2d	v5, v5, v6[1]
100040040: 4e65d77b    	fadd.2d	v27, v27, v5
100040044: 910142cb    	add	x11, x22, #80
100040048: fd402ac5    	ldr	d5, [x22, #80]
10004004c: 9102c16b    	add	x11, x11, #176
100040050: 4d408565    	ld1.d	{ v5 }[1], [x11]
100040054: 9116826b    	add	x11, x19, #1440
100040058: ad401967    	ldp	q7, q6, [x11]
10004005c: 4fc790aa    	fmul.2d	v10, v5, v7[0]
100040060: 4e6ad652    	fadd.2d	v18, v18, v10
100040064: 4fc798a7    	fmul.2d	v7, v5, v7[1]
100040068: 4e67d6d6    	fadd.2d	v22, v22, v7
10004006c: 4fc690a7    	fmul.2d	v7, v5, v6[0]
100040070: 4e67d75a    	fadd.2d	v26, v26, v7
100040074: 4fc698a6    	fmul.2d	v6, v5, v6[1]
100040078: 4e66d7de    	fadd.2d	v30, v30, v6
10004007c: ad411967    	ldp	q7, q6, [x11, #32]
100040080: 4fc790a9    	fmul.2d	v9, v5, v7[0]
100040084: 4e69d631    	fadd.2d	v17, v17, v9
100040088: 4fc798a7    	fmul.2d	v7, v5, v7[1]
10004008c: 4e67d6b5    	fadd.2d	v21, v21, v7
100040090: 4fc690a7    	fmul.2d	v7, v5, v6[0]
100040094: 4e67d739    	fadd.2d	v25, v25, v7
100040098: 4fc698a6    	fmul.2d	v6, v5, v6[1]
10004009c: 4e66d7bd    	fadd.2d	v29, v29, v6
1000400a0: ad421967    	ldp	q7, q6, [x11, #64]
1000400a4: 4fc790a8    	fmul.2d	v8, v5, v7[0]
1000400a8: 4e68d610    	fadd.2d	v16, v16, v8
1000400ac: 4fc798a7    	fmul.2d	v7, v5, v7[1]
1000400b0: 4e67d694    	fadd.2d	v20, v20, v7
1000400b4: 4fc690a7    	fmul.2d	v7, v5, v6[0]
1000400b8: 4e67d718    	fadd.2d	v24, v24, v7
1000400bc: 4fc698a6    	fmul.2d	v6, v5, v6[1]
1000400c0: 4e66d79c    	fadd.2d	v28, v28, v6
1000400c4: ad431968    	ldp	q8, q6, [x11, #96]
1000400c8: 4fc890a7    	fmul.2d	v7, v5, v8[0]
1000400cc: 4e67d7e7    	fadd.2d	v7, v31, v7
1000400d0: 4fc898bf    	fmul.2d	v31, v5, v8[1]
1000400d4: 4e7fd47f    	fadd.2d	v31, v3, v31
1000400d8: 4fc690a3    	fmul.2d	v3, v5, v6[0]
1000400dc: 4e63d483    	fadd.2d	v3, v4, v3
1000400e0: 4fc698a4    	fmul.2d	v4, v5, v6[1]
1000400e4: 4e64d673    	fadd.2d	v19, v19, v4
1000400e8: 3dc18a64    	ldr	q4, [x19, #1568]
1000400ec: 4fc490a6    	fmul.2d	v6, v5, v4[0]
1000400f0: 4e66d6f7    	fadd.2d	v23, v23, v6
1000400f4: 4fc498a4    	fmul.2d	v4, v5, v4[1]
1000400f8: 4e64d77b    	fadd.2d	v27, v27, v4
1000400fc: 910162c7    	add	x7, x22, #88
100040100: fd402ec8    	ldr	d8, [x22, #88]
100040104: 9102c0e7    	add	x7, x7, #176
100040108: 4d4084e8    	ld1.d	{ v8 }[1], [x7]
10004010c: 9118c267    	add	x7, x19, #1584
100040110: ad4010e5    	ldp	q5, q4, [x7]
100040114: 4fc59106    	fmul.2d	v6, v8, v5[0]
100040118: 4e66d646    	fadd.2d	v6, v18, v6
10004011c: 4fc59912    	fmul.2d	v18, v8, v5[1]
100040120: 4e72d6d2    	fadd.2d	v18, v22, v18
100040124: 4fc49116    	fmul.2d	v22, v8, v4[0]
100040128: 4e76d756    	fadd.2d	v22, v26, v22
10004012c: 4fc4991a    	fmul.2d	v26, v8, v4[1]
100040130: 4e7ad7da    	fadd.2d	v26, v30, v26
100040134: ad4178e4    	ldp	q4, q30, [x7, #32]
100040138: 4fc49105    	fmul.2d	v5, v8, v4[0]
10004013c: 4e65d625    	fadd.2d	v5, v17, v5
100040140: 4fc49911    	fmul.2d	v17, v8, v4[1]
100040144: 4e71d6b1    	fadd.2d	v17, v21, v17
100040148: 4fde9115    	fmul.2d	v21, v8, v30[0]
10004014c: 4e75d735    	fadd.2d	v21, v25, v21
100040150: 4fde9919    	fmul.2d	v25, v8, v30[1]
100040154: 4e79d7b9    	fadd.2d	v25, v29, v25
100040158: ad4274fe    	ldp	q30, q29, [x7, #64]
10004015c: 4fde9104    	fmul.2d	v4, v8, v30[0]
100040160: 4e64d604    	fadd.2d	v4, v16, v4
100040164: 4fde9910    	fmul.2d	v16, v8, v30[1]
100040168: 4e70d690    	fadd.2d	v16, v20, v16
10004016c: 4fdd9114    	fmul.2d	v20, v8, v29[0]
100040170: 4e74d714    	fadd.2d	v20, v24, v20
100040174: 4fdd9918    	fmul.2d	v24, v8, v29[1]
100040178: 4e78d798    	fadd.2d	v24, v28, v24
10004017c: ad4374fc    	ldp	q28, q29, [x7, #96]
100040180: 4fdc911e    	fmul.2d	v30, v8, v28[0]
100040184: 4e7ed4e7    	fadd.2d	v7, v7, v30
100040188: 4fdc991c    	fmul.2d	v28, v8, v28[1]
10004018c: 4e7cd7fc    	fadd.2d	v28, v31, v28
100040190: 4fdd911e    	fmul.2d	v30, v8, v29[0]
100040194: 4e7ed463    	fadd.2d	v3, v3, v30
100040198: 4fdd991d    	fmul.2d	v29, v8, v29[1]
10004019c: 4e7dd673    	fadd.2d	v19, v19, v29
1000401a0: 3dc1ae7d    	ldr	q29, [x19, #1712]
1000401a4: 4fdd911e    	fmul.2d	v30, v8, v29[0]
1000401a8: 4e7ed6f7    	fadd.2d	v23, v23, v30
1000401ac: 4fdd991d    	fmul.2d	v29, v8, v29[1]
1000401b0: 4e7dd77b    	fadd.2d	v27, v27, v29
1000401b4: 910182c6    	add	x6, x22, #96
1000401b8: fd4032dd    	ldr	d29, [x22, #96]
1000401bc: 9102c0c6    	add	x6, x6, #176
1000401c0: 4d4084dd    	ld1.d	{ v29 }[1], [x6]
1000401c4: 911b0266    	add	x6, x19, #1728
1000401c8: ad4078df    	ldp	q31, q30, [x6]
1000401cc: 4fdf93a8    	fmul.2d	v8, v29, v31[0]
1000401d0: 4e68d4c6    	fadd.2d	v6, v6, v8
1000401d4: 4fdf9bbf    	fmul.2d	v31, v29, v31[1]
1000401d8: 4e7fd652    	fadd.2d	v18, v18, v31
1000401dc: 4fde93bf    	fmul.2d	v31, v29, v30[0]
1000401e0: 4e7fd6d6    	fadd.2d	v22, v22, v31
1000401e4: 4fde9bbe    	fmul.2d	v30, v29, v30[1]
1000401e8: 4e7ed75a    	fadd.2d	v26, v26, v30
1000401ec: ad4178df    	ldp	q31, q30, [x6, #32]
1000401f0: 4fdf93a8    	fmul.2d	v8, v29, v31[0]
1000401f4: 4e68d4a5    	fadd.2d	v5, v5, v8
1000401f8: 4fdf9bbf    	fmul.2d	v31, v29, v31[1]
1000401fc: 4e7fd631    	fadd.2d	v17, v17, v31
100040200: 4fde93bf    	fmul.2d	v31, v29, v30[0]
100040204: 4e7fd6b5    	fadd.2d	v21, v21, v31
100040208: 4fde9bbe    	fmul.2d	v30, v29, v30[1]
10004020c: 4e7ed739    	fadd.2d	v25, v25, v30
100040210: ad4278df    	ldp	q31, q30, [x6, #64]
100040214: 4fdf93a8    	fmul.2d	v8, v29, v31[0]
100040218: 4e68d484    	fadd.2d	v4, v4, v8
10004021c: 4fdf9bbf    	fmul.2d	v31, v29, v31[1]
100040220: 4e7fd610    	fadd.2d	v16, v16, v31
100040224: 4fde93bf    	fmul.2d	v31, v29, v30[0]
100040228: 4e7fd694    	fadd.2d	v20, v20, v31
10004022c: 4fde9bbe    	fmul.2d	v30, v29, v30[1]
100040230: 4e7ed718    	fadd.2d	v24, v24, v30
100040234: ad4378df    	ldp	q31, q30, [x6, #96]
100040238: 4fdf93a8    	fmul.2d	v8, v29, v31[0]
10004023c: 4e68d4e7    	fadd.2d	v7, v7, v8
100040240: 4fdf9bbf    	fmul.2d	v31, v29, v31[1]
100040244: 4e7fd79c    	fadd.2d	v28, v28, v31
100040248: 4fde93bf    	fmul.2d	v31, v29, v30[0]
10004024c: 4e7fd463    	fadd.2d	v3, v3, v31
100040250: 4fde9bbe    	fmul.2d	v30, v29, v30[1]
100040254: 4e7ed673    	fadd.2d	v19, v19, v30
100040258: 3dc1d27e    	ldr	q30, [x19, #1856]
10004025c: 4fde93bf    	fmul.2d	v31, v29, v30[0]
100040260: 4e7fd6f7    	fadd.2d	v23, v23, v31
100040264: 4fde9bbd    	fmul.2d	v29, v29, v30[1]
100040268: 4e7dd77b    	fadd.2d	v27, v27, v29
10004026c: 9101a2c1    	add	x1, x22, #104
100040270: fd4036dd    	ldr	d29, [x22, #104]
100040274: 9102c021    	add	x1, x1, #176
100040278: 4d40843d    	ld1.d	{ v29 }[1], [x1]
10004027c: 911d4261    	add	x1, x19, #1872
100040280: ad40783f    	ldp	q31, q30, [x1]
100040284: 4fdf93a8    	fmul.2d	v8, v29, v31[0]
100040288: 4e68d4c6    	fadd.2d	v6, v6, v8
10004028c: 4fdf9bbf    	fmul.2d	v31, v29, v31[1]
100040290: 4e7fd652    	fadd.2d	v18, v18, v31
100040294: 4fde93bf    	fmul.2d	v31, v29, v30[0]
100040298: 4e7fd6d6    	fadd.2d	v22, v22, v31
10004029c: 4fde9bbe    	fmul.2d	v30, v29, v30[1]
1000402a0: 4e7ed75a    	fadd.2d	v26, v26, v30
1000402a4: ad41783f    	ldp	q31, q30, [x1, #32]
1000402a8: 4fdf93a8    	fmul.2d	v8, v29, v31[0]
1000402ac: 4e68d4a5    	fadd.2d	v5, v5, v8
1000402b0: 4fdf9bbf    	fmul.2d	v31, v29, v31[1]
1000402b4: 4e7fd631    	fadd.2d	v17, v17, v31
1000402b8: 4fde93bf    	fmul.2d	v31, v29, v30[0]
1000402bc: 4e7fd6b5    	fadd.2d	v21, v21, v31
1000402c0: 4fde9bbe    	fmul.2d	v30, v29, v30[1]
1000402c4: 4e7ed739    	fadd.2d	v25, v25, v30
1000402c8: ad42783f    	ldp	q31, q30, [x1, #64]
1000402cc: 4fdf93a8    	fmul.2d	v8, v29, v31[0]
1000402d0: 4e68d484    	fadd.2d	v4, v4, v8
1000402d4: 4fdf9bbf    	fmul.2d	v31, v29, v31[1]
1000402d8: 4e7fd610    	fadd.2d	v16, v16, v31
1000402dc: 4fde93bf    	fmul.2d	v31, v29, v30[0]
1000402e0: 4e7fd694    	fadd.2d	v20, v20, v31
1000402e4: 4fde9bbe    	fmul.2d	v30, v29, v30[1]
1000402e8: 4e7ed718    	fadd.2d	v24, v24, v30
1000402ec: ad43783f    	ldp	q31, q30, [x1, #96]
1000402f0: 4fdf93a8    	fmul.2d	v8, v29, v31[0]
1000402f4: 4e68d4e7    	fadd.2d	v7, v7, v8
1000402f8: 4fdf9bbf    	fmul.2d	v31, v29, v31[1]
1000402fc: 4e7fd79c    	fadd.2d	v28, v28, v31
100040300: 4fde93bf    	fmul.2d	v31, v29, v30[0]
100040304: 4e7fd463    	fadd.2d	v3, v3, v31
100040308: 4fde9bbe    	fmul.2d	v30, v29, v30[1]
10004030c: 4e7ed673    	fadd.2d	v19, v19, v30
100040310: 3dc1f67e    	ldr	q30, [x19, #2000]
100040314: 4fde93bf    	fmul.2d	v31, v29, v30[0]
100040318: 4e7fd6f7    	fadd.2d	v23, v23, v31
10004031c: 4fde9bbd    	fmul.2d	v29, v29, v30[1]
100040320: 4e7dd77b    	fadd.2d	v27, v27, v29
100040324: 9101c2c1    	add	x1, x22, #112
100040328: fd403add    	ldr	d29, [x22, #112]
10004032c: 9102c021    	add	x1, x1, #176
100040330: 4d40843d    	ld1.d	{ v29 }[1], [x1]
100040334: 911f8261    	add	x1, x19, #2016
100040338: ad40783f    	ldp	q31, q30, [x1]
10004033c: 4fdf93a8    	fmul.2d	v8, v29, v31[0]
100040340: 4e68d4c6    	fadd.2d	v6, v6, v8
100040344: 4fdf9bbf    	fmul.2d	v31, v29, v31[1]
100040348: 4e7fd652    	fadd.2d	v18, v18, v31
10004034c: 4fde93bf    	fmul.2d	v31, v29, v30[0]
100040350: 4e7fd6d6    	fadd.2d	v22, v22, v31
100040354: 4fde9bbe    	fmul.2d	v30, v29, v30[1]
100040358: 4e7ed75a    	fadd.2d	v26, v26, v30
10004035c: ad41783f    	ldp	q31, q30, [x1, #32]
100040360: 4fdf93a8    	fmul.2d	v8, v29, v31[0]
100040364: 4e68d4a5    	fadd.2d	v5, v5, v8
100040368: 4fdf9bbf    	fmul.2d	v31, v29, v31[1]
10004036c: 4e7fd631    	fadd.2d	v17, v17, v31
100040370: 4fde93bf    	fmul.2d	v31, v29, v30[0]
100040374: 4e7fd6b5    	fadd.2d	v21, v21, v31
100040378: 4fde9bbe    	fmul.2d	v30, v29, v30[1]
10004037c: 4e7ed739    	fadd.2d	v25, v25, v30
100040380: ad42783f    	ldp	q31, q30, [x1, #64]
100040384: 4fdf93a8    	fmul.2d	v8, v29, v31[0]
100040388: 4e68d484    	fadd.2d	v4, v4, v8
10004038c: 4fdf9bbf    	fmul.2d	v31, v29, v31[1]
100040390: 4e7fd610    	fadd.2d	v16, v16, v31
100040394: 4fde93bf    	fmul.2d	v31, v29, v30[0]
100040398: 4e7fd694    	fadd.2d	v20, v20, v31
10004039c: 4fde9bbe    	fmul.2d	v30, v29, v30[1]
1000403a0: 4e7ed718    	fadd.2d	v24, v24, v30
1000403a4: ad43783f    	ldp	q31, q30, [x1, #96]
1000403a8: 4fdf93a8    	fmul.2d	v8, v29, v31[0]
1000403ac: 4e68d4e7    	fadd.2d	v7, v7, v8
1000403b0: 4fdf9bbf    	fmul.2d	v31, v29, v31[1]
1000403b4: 4e7fd79c    	fadd.2d	v28, v28, v31
1000403b8: 4fde93bf    	fmul.2d	v31, v29, v30[0]
1000403bc: 4e7fd463    	fadd.2d	v3, v3, v31
1000403c0: 4fde9bbe    	fmul.2d	v30, v29, v30[1]
1000403c4: 4e7ed673    	fadd.2d	v19, v19, v30
1000403c8: 3dc21a7e    	ldr	q30, [x19, #2144]
1000403cc: 4fde93bf    	fmul.2d	v31, v29, v30[0]
1000403d0: 4e7fd6f7    	fadd.2d	v23, v23, v31
1000403d4: 4fde9bbd    	fmul.2d	v29, v29, v30[1]
1000403d8: 4e7dd77b    	fadd.2d	v27, v27, v29
1000403dc: 9101e2c1    	add	x1, x22, #120
1000403e0: fd403edd    	ldr	d29, [x22, #120]
1000403e4: 9102c021    	add	x1, x1, #176
1000403e8: 4d40843d    	ld1.d	{ v29 }[1], [x1]
1000403ec: 9121c261    	add	x1, x19, #2160
1000403f0: ad40783f    	ldp	q31, q30, [x1]
1000403f4: 4fdf93a8    	fmul.2d	v8, v29, v31[0]
1000403f8: 4e68d4c6    	fadd.2d	v6, v6, v8
1000403fc: 4fdf9bbf    	fmul.2d	v31, v29, v31[1]
100040400: 4e7fd652    	fadd.2d	v18, v18, v31
100040404: 4fde93bf    	fmul.2d	v31, v29, v30[0]
100040408: 4e7fd6d6    	fadd.2d	v22, v22, v31
10004040c: 4fde9bbe    	fmul.2d	v30, v29, v30[1]
100040410: 4e7ed75a    	fadd.2d	v26, v26, v30
100040414: ad41783f    	ldp	q31, q30, [x1, #32]
100040418: 4fdf93a8    	fmul.2d	v8, v29, v31[0]
10004041c: 4e68d4a5    	fadd.2d	v5, v5, v8
100040420: 4fdf9bbf    	fmul.2d	v31, v29, v31[1]
100040424: 4e7fd631    	fadd.2d	v17, v17, v31
100040428: 4fde93bf    	fmul.2d	v31, v29, v30[0]
10004042c: 4e7fd6b5    	fadd.2d	v21, v21, v31
100040430: 4fde9bbe    	fmul.2d	v30, v29, v30[1]
100040434: 4e7ed739    	fadd.2d	v25, v25, v30
100040438: ad42783f    	ldp	q31, q30, [x1, #64]
10004043c: 4fdf93a8    	fmul.2d	v8, v29, v31[0]
100040440: 4e68d484    	fadd.2d	v4, v4, v8
100040444: 4fdf9bbf    	fmul.2d	v31, v29, v31[1]
100040448: 4e7fd610    	fadd.2d	v16, v16, v31
10004044c: 4fde93bf    	fmul.2d	v31, v29, v30[0]
100040450: 4e7fd694    	fadd.2d	v20, v20, v31
100040454: 4fde9bbe    	fmul.2d	v30, v29, v30[1]
100040458: 4e7ed718    	fadd.2d	v24, v24, v30
10004045c: ad43783f    	ldp	q31, q30, [x1, #96]
100040460: 4fdf93a8    	fmul.2d	v8, v29, v31[0]
100040464: 4e68d4e7    	fadd.2d	v7, v7, v8
100040468: 4fdf9bbf    	fmul.2d	v31, v29, v31[1]
10004046c: 4e7fd79c    	fadd.2d	v28, v28, v31
100040470: 4fde93bf    	fmul.2d	v31, v29, v30[0]
100040474: 4e7fd463    	fadd.2d	v3, v3, v31
100040478: 4fde9bbe    	fmul.2d	v30, v29, v30[1]
10004047c: 4e7ed673    	fadd.2d	v19, v19, v30
100040480: 3dc23e7e    	ldr	q30, [x19, #2288]
100040484: 4fde93bf    	fmul.2d	v31, v29, v30[0]
100040488: 4e7fd6f7    	fadd.2d	v23, v23, v31
10004048c: 4fde9bbd    	fmul.2d	v29, v29, v30[1]
100040490: 4e7dd77b    	fadd.2d	v27, v27, v29
100040494: 910202c1    	add	x1, x22, #128
100040498: fd4042dd    	ldr	d29, [x22, #128]
10004049c: 9102c021    	add	x1, x1, #176
1000404a0: 4d40843d    	ld1.d	{ v29 }[1], [x1]
1000404a4: 91240261    	add	x1, x19, #2304
1000404a8: ad40783f    	ldp	q31, q30, [x1]
1000404ac: 4fdf93a8    	fmul.2d	v8, v29, v31[0]
1000404b0: 4e68d4c6    	fadd.2d	v6, v6, v8
1000404b4: 4fdf9bbf    	fmul.2d	v31, v29, v31[1]
1000404b8: 4e7fd652    	fadd.2d	v18, v18, v31
1000404bc: 4fde93bf    	fmul.2d	v31, v29, v30[0]
1000404c0: 4e7fd6d6    	fadd.2d	v22, v22, v31
1000404c4: 4fde9bbe    	fmul.2d	v30, v29, v30[1]
1000404c8: 4e7ed75a    	fadd.2d	v26, v26, v30
1000404cc: ad41783f    	ldp	q31, q30, [x1, #32]
1000404d0: 4fdf93a8    	fmul.2d	v8, v29, v31[0]
1000404d4: 4e68d4a5    	fadd.2d	v5, v5, v8
1000404d8: 4fdf9bbf    	fmul.2d	v31, v29, v31[1]
1000404dc: 4e7fd631    	fadd.2d	v17, v17, v31
1000404e0: 4fde93bf    	fmul.2d	v31, v29, v30[0]
1000404e4: 4e7fd6b5    	fadd.2d	v21, v21, v31
1000404e8: 4fde9bbe    	fmul.2d	v30, v29, v30[1]
1000404ec: 4e7ed739    	fadd.2d	v25, v25, v30
1000404f0: ad42783f    	ldp	q31, q30, [x1, #64]
1000404f4: 4fdf93a8    	fmul.2d	v8, v29, v31[0]
1000404f8: 4e68d484    	fadd.2d	v4, v4, v8
1000404fc: 4fdf9bbf    	fmul.2d	v31, v29, v31[1]
100040500: 4e7fd610    	fadd.2d	v16, v16, v31
100040504: 4fde93bf    	fmul.2d	v31, v29, v30[0]
100040508: 4e7fd694    	fadd.2d	v20, v20, v31
10004050c: 4fde9bbe    	fmul.2d	v30, v29, v30[1]
100040510: 4e7ed718    	fadd.2d	v24, v24, v30
100040514: ad43783f    	ldp	q31, q30, [x1, #96]
100040518: 4fdf93a8    	fmul.2d	v8, v29, v31[0]
10004051c: 4e68d4e7    	fadd.2d	v7, v7, v8
100040520: 4fdf9bbf    	fmul.2d	v31, v29, v31[1]
100040524: 4e7fd79c    	fadd.2d	v28, v28, v31
100040528: 4fde93bf    	fmul.2d	v31, v29, v30[0]
10004052c: 4e7fd463    	fadd.2d	v3, v3, v31
100040530: 4fde9bbe    	fmul.2d	v30, v29, v30[1]
100040534: 4e7ed673    	fadd.2d	v19, v19, v30
100040538: 3dc2627e    	ldr	q30, [x19, #2432]
10004053c: 4fde93bf    	fmul.2d	v31, v29, v30[0]
100040540: 4e7fd6f7    	fadd.2d	v23, v23, v31
100040544: 4fde9bbd    	fmul.2d	v29, v29, v30[1]
100040548: 4e7dd77b    	fadd.2d	v27, v27, v29
10004054c: 910222c1    	add	x1, x22, #136
100040550: fd4046dd    	ldr	d29, [x22, #136]
100040554: 9102c021    	add	x1, x1, #176
100040558: 4d40843d    	ld1.d	{ v29 }[1], [x1]
10004055c: 91264261    	add	x1, x19, #2448
100040560: ad40783f    	ldp	q31, q30, [x1]
100040564: 4fdf93a8    	fmul.2d	v8, v29, v31[0]
100040568: 4e68d4c6    	fadd.2d	v6, v6, v8
10004056c: 4fdf9bbf    	fmul.2d	v31, v29, v31[1]
100040570: 4e7fd652    	fadd.2d	v18, v18, v31
100040574: 4fde93bf    	fmul.2d	v31, v29, v30[0]
100040578: 4e7fd6d6    	fadd.2d	v22, v22, v31
10004057c: 4fde9bbe    	fmul.2d	v30, v29, v30[1]
100040580: 4e7ed75a    	fadd.2d	v26, v26, v30
100040584: ad41783f    	ldp	q31, q30, [x1, #32]
100040588: 4fdf93a8    	fmul.2d	v8, v29, v31[0]
10004058c: 4e68d4a5    	fadd.2d	v5, v5, v8
100040590: 4fdf9bbf    	fmul.2d	v31, v29, v31[1]
100040594: 4e7fd631    	fadd.2d	v17, v17, v31
100040598: 4fde93bf    	fmul.2d	v31, v29, v30[0]
10004059c: 4e7fd6b5    	fadd.2d	v21, v21, v31
1000405a0: 4fde9bbe    	fmul.2d	v30, v29, v30[1]
1000405a4: 4e7ed739    	fadd.2d	v25, v25, v30
1000405a8: ad42783f    	ldp	q31, q30, [x1, #64]
1000405ac: 4fdf93a8    	fmul.2d	v8, v29, v31[0]
1000405b0: 4e68d484    	fadd.2d	v4, v4, v8
1000405b4: 4fdf9bbf    	fmul.2d	v31, v29, v31[1]
1000405b8: 4e7fd610    	fadd.2d	v16, v16, v31
1000405bc: 4fde93bf    	fmul.2d	v31, v29, v30[0]
1000405c0: 4e7fd694    	fadd.2d	v20, v20, v31
1000405c4: 4fde9bbe    	fmul.2d	v30, v29, v30[1]
1000405c8: 4e7ed718    	fadd.2d	v24, v24, v30
1000405cc: ad43783f    	ldp	q31, q30, [x1, #96]
1000405d0: 4fdf93a8    	fmul.2d	v8, v29, v31[0]
1000405d4: 4e68d4e7    	fadd.2d	v7, v7, v8
1000405d8: 4fdf9bbf    	fmul.2d	v31, v29, v31[1]
1000405dc: 4e7fd79c    	fadd.2d	v28, v28, v31
1000405e0: 4fde93bf    	fmul.2d	v31, v29, v30[0]
1000405e4: 4e7fd463    	fadd.2d	v3, v3, v31
1000405e8: 4fde9bbe    	fmul.2d	v30, v29, v30[1]
1000405ec: 4e7ed673    	fadd.2d	v19, v19, v30
1000405f0: 3dc2867e    	ldr	q30, [x19, #2576]
1000405f4: 4fde93bf    	fmul.2d	v31, v29, v30[0]
1000405f8: 4e7fd6f7    	fadd.2d	v23, v23, v31
1000405fc: 4fde9bbd    	fmul.2d	v29, v29, v30[1]
100040600: 4e7dd77b    	fadd.2d	v27, v27, v29
100040604: 910242c1    	add	x1, x22, #144
100040608: fd404add    	ldr	d29, [x22, #144]
10004060c: 9102c021    	add	x1, x1, #176
100040610: 4d40843d    	ld1.d	{ v29 }[1], [x1]
100040614: 91288261    	add	x1, x19, #2592
100040618: ad40783f    	ldp	q31, q30, [x1]
10004061c: 4fdf93a8    	fmul.2d	v8, v29, v31[0]
100040620: 4e68d4c6    	fadd.2d	v6, v6, v8
100040624: 4fdf9bbf    	fmul.2d	v31, v29, v31[1]
100040628: 4e7fd652    	fadd.2d	v18, v18, v31
10004062c: 4fde93bf    	fmul.2d	v31, v29, v30[0]
100040630: 4e7fd6d6    	fadd.2d	v22, v22, v31
100040634: 4fde9bbe    	fmul.2d	v30, v29, v30[1]
100040638: 4e7ed75a    	fadd.2d	v26, v26, v30
10004063c: ad41783f    	ldp	q31, q30, [x1, #32]
100040640: 4fdf93a8    	fmul.2d	v8, v29, v31[0]
100040644: 4e68d4a5    	fadd.2d	v5, v5, v8
100040648: 4fdf9bbf    	fmul.2d	v31, v29, v31[1]
10004064c: 4e7fd631    	fadd.2d	v17, v17, v31
100040650: 4fde93bf    	fmul.2d	v31, v29, v30[0]
100040654: 4e7fd6b5    	fadd.2d	v21, v21, v31
100040658: 4fde9bbe    	fmul.2d	v30, v29, v30[1]
10004065c: 4e7ed739    	fadd.2d	v25, v25, v30
100040660: ad42783f    	ldp	q31, q30, [x1, #64]
100040664: 4fdf93a8    	fmul.2d	v8, v29, v31[0]
100040668: 4e68d484    	fadd.2d	v4, v4, v8
10004066c: 4fdf9bbf    	fmul.2d	v31, v29, v31[1]
100040670: 4e7fd610    	fadd.2d	v16, v16, v31
100040674: 4fde93bf    	fmul.2d	v31, v29, v30[0]
100040678: 4e7fd694    	fadd.2d	v20, v20, v31
10004067c: 4fde9bbe    	fmul.2d	v30, v29, v30[1]
100040680: 4e7ed718    	fadd.2d	v24, v24, v30
100040684: ad43783f    	ldp	q31, q30, [x1, #96]
100040688: 4fdf93a8    	fmul.2d	v8, v29, v31[0]
10004068c: 4e68d4e7    	fadd.2d	v7, v7, v8
100040690: 4fdf9bbf    	fmul.2d	v31, v29, v31[1]
100040694: 4e7fd79c    	fadd.2d	v28, v28, v31
100040698: 4fde93bf    	fmul.2d	v31, v29, v30[0]
10004069c: 4e7fd463    	fadd.2d	v3, v3, v31
1000406a0: 4fde9bbe    	fmul.2d	v30, v29, v30[1]
1000406a4: 4e7ed673    	fadd.2d	v19, v19, v30
1000406a8: 3dc2aa7e    	ldr	q30, [x19, #2720]
1000406ac: 4fde93bf    	fmul.2d	v31, v29, v30[0]
1000406b0: 4e7fd6f7    	fadd.2d	v23, v23, v31
1000406b4: 4fde9bbd    	fmul.2d	v29, v29, v30[1]
1000406b8: 4e7dd77b    	fadd.2d	v27, v27, v29
1000406bc: 910262c1    	add	x1, x22, #152
1000406c0: fd404edd    	ldr	d29, [x22, #152]
1000406c4: 9102c021    	add	x1, x1, #176
1000406c8: 4d40843d    	ld1.d	{ v29 }[1], [x1]
1000406cc: 912ac261    	add	x1, x19, #2736
1000406d0: ad40783f    	ldp	q31, q30, [x1]
1000406d4: 4fdf93a8    	fmul.2d	v8, v29, v31[0]
1000406d8: 4e68d4c6    	fadd.2d	v6, v6, v8
1000406dc: 4fdf9bbf    	fmul.2d	v31, v29, v31[1]
1000406e0: 4e7fd652    	fadd.2d	v18, v18, v31
1000406e4: 4fde93bf    	fmul.2d	v31, v29, v30[0]
1000406e8: 4e7fd6d6    	fadd.2d	v22, v22, v31
1000406ec: 4fde9bbe    	fmul.2d	v30, v29, v30[1]
1000406f0: 4e7ed75a    	fadd.2d	v26, v26, v30
1000406f4: ad41783f    	ldp	q31, q30, [x1, #32]
1000406f8: 4fdf93a8    	fmul.2d	v8, v29, v31[0]
1000406fc: 4e68d4a5    	fadd.2d	v5, v5, v8
100040700: 4fdf9bbf    	fmul.2d	v31, v29, v31[1]
100040704: 4e7fd631    	fadd.2d	v17, v17, v31
100040708: 4fde93bf    	fmul.2d	v31, v29, v30[0]
10004070c: 4e7fd6b5    	fadd.2d	v21, v21, v31
100040710: 4fde9bbe    	fmul.2d	v30, v29, v30[1]
100040714: 4e7ed739    	fadd.2d	v25, v25, v30
100040718: ad42783f    	ldp	q31, q30, [x1, #64]
10004071c: 4fdf93a8    	fmul.2d	v8, v29, v31[0]
100040720: 4e68d484    	fadd.2d	v4, v4, v8
100040724: 4fdf9bbf    	fmul.2d	v31, v29, v31[1]
100040728: 4e7fd610    	fadd.2d	v16, v16, v31
10004072c: 4fde93bf    	fmul.2d	v31, v29, v30[0]
100040730: 4e7fd694    	fadd.2d	v20, v20, v31
100040734: 4fde9bbe    	fmul.2d	v30, v29, v30[1]
100040738: 4e7ed718    	fadd.2d	v24, v24, v30
10004073c: ad43783f    	ldp	q31, q30, [x1, #96]
100040740: 4fdf93a8    	fmul.2d	v8, v29, v31[0]
100040744: 4e68d4e7    	fadd.2d	v7, v7, v8
100040748: 4fdf9bbf    	fmul.2d	v31, v29, v31[1]
10004074c: 4e7fd79c    	fadd.2d	v28, v28, v31
100040750: 4fde93bf    	fmul.2d	v31, v29, v30[0]
100040754: 4e7fd463    	fadd.2d	v3, v3, v31
100040758: 4fde9bbe    	fmul.2d	v30, v29, v30[1]
10004075c: 4e7ed673    	fadd.2d	v19, v19, v30
100040760: 3dc2ce7e    	ldr	q30, [x19, #2864]
100040764: 4fde93bf    	fmul.2d	v31, v29, v30[0]
100040768: 4e7fd6f7    	fadd.2d	v23, v23, v31
10004076c: 4fde9bbd    	fmul.2d	v29, v29, v30[1]
100040770: 4e7dd77b    	fadd.2d	v27, v27, v29
100040774: 910282c1    	add	x1, x22, #160
100040778: fd4052dd    	ldr	d29, [x22, #160]
10004077c: 9102c021    	add	x1, x1, #176
100040780: 4d40843d    	ld1.d	{ v29 }[1], [x1]
100040784: 912d0261    	add	x1, x19, #2880
100040788: ad40783f    	ldp	q31, q30, [x1]
10004078c: 4fdf93a8    	fmul.2d	v8, v29, v31[0]
100040790: 4e68d4c6    	fadd.2d	v6, v6, v8
100040794: 4fdf9bbf    	fmul.2d	v31, v29, v31[1]
100040798: 4e7fd652    	fadd.2d	v18, v18, v31
10004079c: 4fde93bf    	fmul.2d	v31, v29, v30[0]
1000407a0: 4e7fd6d6    	fadd.2d	v22, v22, v31
1000407a4: 4fde9bbe    	fmul.2d	v30, v29, v30[1]
1000407a8: 4e7ed75a    	fadd.2d	v26, v26, v30
1000407ac: ad41783f    	ldp	q31, q30, [x1, #32]
1000407b0: 4fdf93a8    	fmul.2d	v8, v29, v31[0]
1000407b4: 4e68d4a5    	fadd.2d	v5, v5, v8
1000407b8: 4fdf9bbf    	fmul.2d	v31, v29, v31[1]
1000407bc: 4e7fd631    	fadd.2d	v17, v17, v31
1000407c0: 4fde93bf    	fmul.2d	v31, v29, v30[0]
1000407c4: 4e7fd6b5    	fadd.2d	v21, v21, v31
1000407c8: 4fde9bbe    	fmul.2d	v30, v29, v30[1]
1000407cc: 4e7ed739    	fadd.2d	v25, v25, v30
1000407d0: ad427828    	ldp	q8, q30, [x1, #64]
1000407d4: 4fc893bf    	fmul.2d	v31, v29, v8[0]
1000407d8: 4e7fd49f    	fadd.2d	v31, v4, v31
1000407dc: 4fc89ba4    	fmul.2d	v4, v29, v8[1]
1000407e0: 4e64d604    	fadd.2d	v4, v16, v4
1000407e4: 4fde93b0    	fmul.2d	v16, v29, v30[0]
1000407e8: 4e70d690    	fadd.2d	v16, v20, v16
1000407ec: 4fde9bb4    	fmul.2d	v20, v29, v30[1]
1000407f0: 4e74d714    	fadd.2d	v20, v24, v20
1000407f4: ad436028    	ldp	q8, q24, [x1, #96]
1000407f8: 4fc893be    	fmul.2d	v30, v29, v8[0]
1000407fc: 4e7ed4fe    	fadd.2d	v30, v7, v30
100040800: 4fc89ba7    	fmul.2d	v7, v29, v8[1]
100040804: 4e67d787    	fadd.2d	v7, v28, v7
100040808: 4fd893bc    	fmul.2d	v28, v29, v24[0]
10004080c: 4e7cd463    	fadd.2d	v3, v3, v28
100040810: 4fd89bb8    	fmul.2d	v24, v29, v24[1]
100040814: 4e78d673    	fadd.2d	v19, v19, v24
100040818: 3dc2f278    	ldr	q24, [x19, #3008]
10004081c: 4fd893bc    	fmul.2d	v28, v29, v24[0]
100040820: 4e7cd6f7    	fadd.2d	v23, v23, v28
100040824: 4fd89bb8    	fmul.2d	v24, v29, v24[1]
100040828: 4e78d778    	fadd.2d	v24, v27, v24
10004082c: 9102a2c1    	add	x1, x22, #168
100040830: fd4056db    	ldr	d27, [x22, #168]
100040834: 9102c021    	add	x1, x1, #176
100040838: 4d40843b    	ld1.d	{ v27 }[1], [x1]
10004083c: 912f4261    	add	x1, x19, #3024
100040840: ad407028    	ldp	q8, q28, [x1]
100040844: 4fc8937d    	fmul.2d	v29, v27, v8[0]
100040848: 4e7dd4dd    	fadd.2d	v29, v6, v29
10004084c: 4fc89b66    	fmul.2d	v6, v27, v8[1]
100040850: 4e66d646    	fadd.2d	v6, v18, v6
100040854: 4fdc9372    	fmul.2d	v18, v27, v28[0]
100040858: 4e72d6d2    	fadd.2d	v18, v22, v18
10004085c: 4fdc9b76    	fmul.2d	v22, v27, v28[1]
100040860: 4e76d756    	fadd.2d	v22, v26, v22
100040864: ad416828    	ldp	q8, q26, [x1, #32]
100040868: 4fc8937c    	fmul.2d	v28, v27, v8[0]
10004086c: 4e7cd4bc    	fadd.2d	v28, v5, v28
100040870: 4fc89b65    	fmul.2d	v5, v27, v8[1]
100040874: 4e65d625    	fadd.2d	v5, v17, v5
100040878: 4fda9371    	fmul.2d	v17, v27, v26[0]
10004087c: 4e71d6b1    	fadd.2d	v17, v21, v17
100040880: 4fda9b75    	fmul.2d	v21, v27, v26[1]
100040884: 4e75d735    	fadd.2d	v21, v25, v21
100040888: ad42643a    	ldp	q26, q25, [x1, #64]
10004088c: 4fda9368    	fmul.2d	v8, v27, v26[0]
100040890: 4e68d7ff    	fadd.2d	v31, v31, v8
100040894: 4fda9b7a    	fmul.2d	v26, v27, v26[1]
100040898: 4e7ad484    	fadd.2d	v4, v4, v26
10004089c: 4fd9937a    	fmul.2d	v26, v27, v25[0]
1000408a0: 4e7ad610    	fadd.2d	v16, v16, v26
1000408a4: 4fd99b79    	fmul.2d	v25, v27, v25[1]
1000408a8: 4e79d694    	fadd.2d	v20, v20, v25
1000408ac: ad436428    	ldp	q8, q25, [x1, #96]
1000408b0: 4fc8937a    	fmul.2d	v26, v27, v8[0]
1000408b4: 4e7ad7da    	fadd.2d	v26, v30, v26
1000408b8: 4fc89b7e    	fmul.2d	v30, v27, v8[1]
1000408bc: 4e7ed4fe    	fadd.2d	v30, v7, v30
1000408c0: 4fd99367    	fmul.2d	v7, v27, v25[0]
1000408c4: 4e67d463    	fadd.2d	v3, v3, v7
1000408c8: 4fd99b67    	fmul.2d	v7, v27, v25[1]
1000408cc: 4e67d667    	fadd.2d	v7, v19, v7
1000408d0: 3dc31679    	ldr	q25, [x19, #3152]
1000408d4: 4fd99373    	fmul.2d	v19, v27, v25[0]
1000408d8: 4e73d6f3    	fadd.2d	v19, v23, v19
1000408dc: 4fd99b7b    	fmul.2d	v27, v27, v25[1]
1000408e0: 4e7bd71b    	fadd.2d	v27, v24, v27
1000408e4: 6e7ddc3d    	fmul.2d	v29, v1, v29
1000408e8: 6e66dc26    	fmul.2d	v6, v1, v6
1000408ec: ad00189d    	stp	q29, q6, [x4]
1000408f0: 6e72dc3d    	fmul.2d	v29, v1, v18
1000408f4: 6e76dc26    	fmul.2d	v6, v1, v22
1000408f8: ad01189d    	stp	q29, q6, [x4, #32]
1000408fc: 6e7cdc3c    	fmul.2d	v28, v1, v28
100040900: 6e65dc3d    	fmul.2d	v29, v1, v5
100040904: ad02749c    	stp	q28, q29, [x4, #64]
100040908: 6e71dc3d    	fmul.2d	v29, v1, v17
10004090c: 6e75dc25    	fmul.2d	v5, v1, v21
100040910: ad03149d    	stp	q29, q5, [x4, #96]
100040914: 6e7fdc3f    	fmul.2d	v31, v1, v31
100040918: 6e64dc24    	fmul.2d	v4, v1, v4
10004091c: ad04109f    	stp	q31, q4, [x4, #128]
100040920: 6e70dc3f    	fmul.2d	v31, v1, v16
100040924: 6e74dc24    	fmul.2d	v4, v1, v20
100040928: ad05109f    	stp	q31, q4, [x4, #160]
10004092c: 6e7adc24    	fmul.2d	v4, v1, v26
100040930: 6e7edc25    	fmul.2d	v5, v1, v30
100040934: ad061484    	stp	q4, q5, [x4, #192]
100040938: 6e63dc23    	fmul.2d	v3, v1, v3
10004093c: 6e67dc24    	fmul.2d	v4, v1, v7
100040940: ad071083    	stp	q3, q4, [x4, #224]
100040944: 6e73dc23    	fmul.2d	v3, v1, v19
100040948: 6e7bdc24    	fmul.2d	v4, v1, v27
10004094c: ad081083    	stp	q3, q4, [x4, #256]
100040950: 3cc003e6    	ldur	q6, [sp]
100040954: ad400e84    	ldp	q4, q3, [x20]
100040958: 4fc490c5    	fmul.2d	v5, v6, v4[0]
10004095c: 4e65d41f    	fadd.2d	v31, v0, v5
100040960: 4fc498c4    	fmul.2d	v4, v6, v4[1]
100040964: 4e64d409    	fadd.2d	v9, v0, v4
100040968: 4fc390c4    	fmul.2d	v4, v6, v3[0]
10004096c: 4e64d408    	fadd.2d	v8, v0, v4
100040970: 4fc398c3    	fmul.2d	v3, v6, v3[1]
100040974: 4e63d40a    	fadd.2d	v10, v0, v3
100040978: ad410e84    	ldp	q4, q3, [x20, #32]
10004097c: 4fc490c5    	fmul.2d	v5, v6, v4[0]
100040980: 4e65d419    	fadd.2d	v25, v0, v5
100040984: 4fc498c4    	fmul.2d	v4, v6, v4[1]
100040988: 4e64d41c    	fadd.2d	v28, v0, v4
10004098c: 4fc390c4    	fmul.2d	v4, v6, v3[0]
100040990: 4e64d41b    	fadd.2d	v27, v0, v4
100040994: 4fc398c3    	fmul.2d	v3, v6, v3[1]
100040998: 4e63d41e    	fadd.2d	v30, v0, v3
10004099c: ad420e84    	ldp	q4, q3, [x20, #64]
1000409a0: 4fc490c5    	fmul.2d	v5, v6, v4[0]
1000409a4: 4e65d414    	fadd.2d	v20, v0, v5
1000409a8: 4fc498c4    	fmul.2d	v4, v6, v4[1]
1000409ac: 4e64d416    	fadd.2d	v22, v0, v4
1000409b0: 4fc390c4    	fmul.2d	v4, v6, v3[0]
1000409b4: 4e64d415    	fadd.2d	v21, v0, v4
1000409b8: 4fc398c3    	fmul.2d	v3, v6, v3[1]
1000409bc: 4e63d418    	fadd.2d	v24, v0, v3
1000409c0: ad430e84    	ldp	q4, q3, [x20, #96]
1000409c4: 4fc490c5    	fmul.2d	v5, v6, v4[0]
1000409c8: 4e65d410    	fadd.2d	v16, v0, v5
1000409cc: 4fc498c4    	fmul.2d	v4, v6, v4[1]
1000409d0: 4e64d412    	fadd.2d	v18, v0, v4
1000409d4: 4fc390c4    	fmul.2d	v4, v6, v3[0]
1000409d8: 4e64d411    	fadd.2d	v17, v0, v4
1000409dc: 4fc398c3    	fmul.2d	v3, v6, v3[1]
1000409e0: 4e63d413    	fadd.2d	v19, v0, v3
1000409e4: ad440e84    	ldp	q4, q3, [x20, #128]
1000409e8: 4fc490c5    	fmul.2d	v5, v6, v4[0]
1000409ec: 4e65d417    	fadd.2d	v23, v0, v5
1000409f0: 4fc498c4    	fmul.2d	v4, v6, v4[1]
1000409f4: 4e64d41a    	fadd.2d	v26, v0, v4
1000409f8: 4fc390c4    	fmul.2d	v4, v6, v3[0]
1000409fc: 4e64d41d    	fadd.2d	v29, v0, v4
100040a00: 4fc398c3    	fmul.2d	v3, v6, v3[1]
100040a04: 4e63d407    	fadd.2d	v7, v0, v3
100040a08: ad452e84    	ldp	q4, q11, [x20, #160]
100040a0c: 4fc490c3    	fmul.2d	v3, v6, v4[0]
100040a10: 4e63d403    	fadd.2d	v3, v0, v3
100040a14: 4fc498c4    	fmul.2d	v4, v6, v4[1]
100040a18: 4e64d405    	fadd.2d	v5, v0, v4
100040a1c: 4fcb90c4    	fmul.2d	v4, v6, v11[0]
100040a20: 4e64d404    	fadd.2d	v4, v0, v4
100040a24: 4fcb98c6    	fmul.2d	v6, v6, v11[1]
100040a28: 4e66d406    	fadd.2d	v6, v0, v6
100040a2c: 91004086    	add	x6, x4, #16
100040a30: 91030287    	add	x7, x20, #192
100040a34: d2800228    	mov	x8, #17
100040a38: 3dc000cb    	ldr	q11, [x6]
100040a3c: ad4030ed    	ldp	q13, q12, [x7]
100040a40: 4fcd916e    	fmul.2d	v14, v11, v13[0]
100040a44: 4e6ed7ff    	fadd.2d	v31, v31, v14
100040a48: 4fcd996d    	fmul.2d	v13, v11, v13[1]
100040a4c: 4e6dd529    	fadd.2d	v9, v9, v13
100040a50: 4fcc916d    	fmul.2d	v13, v11, v12[0]
100040a54: 4e6dd508    	fadd.2d	v8, v8, v13
100040a58: 4fcc996c    	fmul.2d	v12, v11, v12[1]
100040a5c: 4e6cd54a    	fadd.2d	v10, v10, v12
100040a60: ad4130ed    	ldp	q13, q12, [x7, #32]
100040a64: 4fcd916e    	fmul.2d	v14, v11, v13[0]
100040a68: 4e6ed739    	fadd.2d	v25, v25, v14
100040a6c: 4fcd996d    	fmul.2d	v13, v11, v13[1]
100040a70: 4e6dd79c    	fadd.2d	v28, v28, v13
100040a74: 4fcc916d    	fmul.2d	v13, v11, v12[0]
100040a78: 4e6dd77b    	fadd.2d	v27, v27, v13
100040a7c: 4fcc996c    	fmul.2d	v12, v11, v12[1]
100040a80: 4e6cd7de    	fadd.2d	v30, v30, v12
100040a84: ad4230ed    	ldp	q13, q12, [x7, #64]
100040a88: 4fcd916e    	fmul.2d	v14, v11, v13[0]
100040a8c: 4e6ed694    	fadd.2d	v20, v20, v14
100040a90: 4fcd996d    	fmul.2d	v13, v11, v13[1]
100040a94: 4e6dd6d6    	fadd.2d	v22, v22, v13
100040a98: 4fcc916d    	fmul.2d	v13, v11, v12[0]
100040a9c: 4e6dd6b5    	fadd.2d	v21, v21, v13
100040aa0: 4fcc996c    	fmul.2d	v12, v11, v12[1]
100040aa4: 4e6cd718    	fadd.2d	v24, v24, v12
100040aa8: ad4330ed    	ldp	q13, q12, [x7, #96]
100040aac: 4fcd916e    	fmul.2d	v14, v11, v13[0]
100040ab0: 4e6ed610    	fadd.2d	v16, v16, v14
100040ab4: 4fcd996d    	fmul.2d	v13, v11, v13[1]
100040ab8: 4e6dd652    	fadd.2d	v18, v18, v13
100040abc: 4fcc916d    	fmul.2d	v13, v11, v12[0]
100040ac0: 4e6dd631    	fadd.2d	v17, v17, v13
100040ac4: 4fcc996c    	fmul.2d	v12, v11, v12[1]
100040ac8: 4e6cd673    	fadd.2d	v19, v19, v12
100040acc: ad4430ed    	ldp	q13, q12, [x7, #128]
100040ad0: 4fcd916e    	fmul.2d	v14, v11, v13[0]
100040ad4: 4e6ed6f7    	fadd.2d	v23, v23, v14
100040ad8: 4fcd996d    	fmul.2d	v13, v11, v13[1]
100040adc: 4e6dd75a    	fadd.2d	v26, v26, v13
100040ae0: 4fcc916d    	fmul.2d	v13, v11, v12[0]
100040ae4: 4e6dd7bd    	fadd.2d	v29, v29, v13
100040ae8: 4fcc996c    	fmul.2d	v12, v11, v12[1]
100040aec: 4e6cd4e7    	fadd.2d	v7, v7, v12
100040af0: ad4530ed    	ldp	q13, q12, [x7, #160]
100040af4: 4fcd916e    	fmul.2d	v14, v11, v13[0]
100040af8: 4e6ed463    	fadd.2d	v3, v3, v14
100040afc: 4fcd996d    	fmul.2d	v13, v11, v13[1]
100040b00: 4e6dd4a5    	fadd.2d	v5, v5, v13
100040b04: 4fcc916d    	fmul.2d	v13, v11, v12[0]
100040b08: 4e6dd484    	fadd.2d	v4, v4, v13
100040b0c: 4fcc996b    	fmul.2d	v11, v11, v12[1]
100040b10: 4e6bd4c6    	fadd.2d	v6, v6, v11
100040b14: d1000508    	sub	x8, x8, #1
100040b18: 910040c6    	add	x6, x6, #16
100040b1c: 910300e7    	add	x7, x7, #192
100040b20: b5fff8c8    	cbnz	x8, 0x100040a38 <_mech_compact_borrowed_f64_packet_v1+0x1238>
100040b24: ad402eac    	ldp	q12, q11, [x21]
100040b28: 4ec91bed    	uzp1.2d	v13, v31, v9
100040b2c: 6e6cdc4c    	fmul.2d	v12, v2, v12
100040b30: 4e6cd5ac    	fadd.2d	v12, v13, v12
100040b34: 4eca190d    	uzp1.2d	v13, v8, v10
100040b38: 6e6bdc4b    	fmul.2d	v11, v2, v11
100040b3c: 4e6bd5ab    	fadd.2d	v11, v13, v11
100040b40: ad002cac    	stp	q12, q11, [x5]
100040b44: ad462eac    	ldp	q12, q11, [x21, #192]
100040b48: 4ec95bff    	uzp2.2d	v31, v31, v9
100040b4c: 6e6cdc49    	fmul.2d	v9, v2, v12
100040b50: 4e69d7ff    	fadd.2d	v31, v31, v9
100040b54: 4eca5908    	uzp2.2d	v8, v8, v10
100040b58: 6e6bdc49    	fmul.2d	v9, v2, v11
100040b5c: 4e69d508    	fadd.2d	v8, v8, v9
100040b60: ad0620bf    	stp	q31, q8, [x5, #192]
100040b64: ad417ea8    	ldp	q8, q31, [x21, #32]
100040b68: 4edc1b29    	uzp1.2d	v9, v25, v28
100040b6c: 6e68dc48    	fmul.2d	v8, v2, v8
100040b70: 4e68d528    	fadd.2d	v8, v9, v8
100040b74: 4ede1b69    	uzp1.2d	v9, v27, v30
100040b78: 6e7fdc5f    	fmul.2d	v31, v2, v31
100040b7c: 4e7fd53f    	fadd.2d	v31, v9, v31
100040b80: ad017ca8    	stp	q8, q31, [x5, #32]
100040b84: ad477ea8    	ldp	q8, q31, [x21, #224]
100040b88: 4edc5b3c    	uzp2.2d	v28, v25, v28
100040b8c: 6e68dc59    	fmul.2d	v25, v2, v8
100040b90: 4e79d79c    	fadd.2d	v28, v28, v25
100040b94: 4ede5b7b    	uzp2.2d	v27, v27, v30
100040b98: 6e7fdc5e    	fmul.2d	v30, v2, v31
100040b9c: 4e7ed77b    	fadd.2d	v27, v27, v30
100040ba0: ad076cbc    	stp	q28, q27, [x5, #224]
100040ba4: ad426ebc    	ldp	q28, q27, [x21, #64]
100040ba8: 4ed61a9e    	uzp1.2d	v30, v20, v22
100040bac: 6e7cdc5c    	fmul.2d	v28, v2, v28
100040bb0: 4e7cd7dc    	fadd.2d	v28, v30, v28
100040bb4: 4ed81abe    	uzp1.2d	v30, v21, v24
100040bb8: 6e7bdc5b    	fmul.2d	v27, v2, v27
100040bbc: 4e7bd7db    	fadd.2d	v27, v30, v27
100040bc0: ad026cbc    	stp	q28, q27, [x5, #64]
100040bc4: ad486ebc    	ldp	q28, q27, [x21, #256]
100040bc8: 4ed65a9e    	uzp2.2d	v30, v20, v22
100040bcc: 6e7cdc5c    	fmul.2d	v28, v2, v28
100040bd0: 4e7cd7dc    	fadd.2d	v28, v30, v28
100040bd4: 4ed85abe    	uzp2.2d	v30, v21, v24
100040bd8: 6e7bdc5b    	fmul.2d	v27, v2, v27
100040bdc: 4e7bd7db    	fadd.2d	v27, v30, v27
100040be0: ad086cbc    	stp	q28, q27, [x5, #256]
100040be4: ad436ebc    	ldp	q28, q27, [x21, #96]
100040be8: 4ed21a1e    	uzp1.2d	v30, v16, v18
100040bec: 6e7cdc5c    	fmul.2d	v28, v2, v28
100040bf0: 4e7cd7dc    	fadd.2d	v28, v30, v28
100040bf4: 4ed31a3e    	uzp1.2d	v30, v17, v19
100040bf8: 6e7bdc5b    	fmul.2d	v27, v2, v27
100040bfc: 4e7bd7db    	fadd.2d	v27, v30, v27
100040c00: ad036cbc    	stp	q28, q27, [x5, #96]
100040c04: ad496ebc    	ldp	q28, q27, [x21, #288]
100040c08: 4ed25a1e    	uzp2.2d	v30, v16, v18
100040c0c: 6e7cdc5c    	fmul.2d	v28, v2, v28
100040c10: 4e7cd7dc    	fadd.2d	v28, v30, v28
100040c14: 4ed35a3e    	uzp2.2d	v30, v17, v19
100040c18: 6e7bdc5b    	fmul.2d	v27, v2, v27
100040c1c: 4e7bd7db    	fadd.2d	v27, v30, v27
100040c20: ad096cbc    	stp	q28, q27, [x5, #288]
100040c24: ad446ebc    	ldp	q28, q27, [x21, #128]
100040c28: 4eda1afe    	uzp1.2d	v30, v23, v26
100040c2c: 6e7cdc5c    	fmul.2d	v28, v2, v28
100040c30: 4e7cd7dc    	fadd.2d	v28, v30, v28
100040c34: 4ec71bbe    	uzp1.2d	v30, v29, v7
100040c38: 6e7bdc5b    	fmul.2d	v27, v2, v27
100040c3c: 4e7bd7db    	fadd.2d	v27, v30, v27
100040c40: ad046cbc    	stp	q28, q27, [x5, #128]
100040c44: ad4a6ebc    	ldp	q28, q27, [x21, #320]
100040c48: 4eda5afa    	uzp2.2d	v26, v23, v26
100040c4c: 6e7cdc5c    	fmul.2d	v28, v2, v28
100040c50: 4e7cd75a    	fadd.2d	v26, v26, v28
100040c54: 4ec75bbc    	uzp2.2d	v28, v29, v7
100040c58: 6e7bdc5b    	fmul.2d	v27, v2, v27
100040c5c: 4e7bd79b    	fadd.2d	v27, v28, v27
100040c60: ad0a6cba    	stp	q26, q27, [x5, #320]
100040c64: ad456eba    	ldp	q26, q27, [x21, #160]
100040c68: 4ec5187c    	uzp1.2d	v28, v3, v5
100040c6c: 6e7adc5a    	fmul.2d	v26, v2, v26
100040c70: 4e7ad79a    	fadd.2d	v26, v28, v26
100040c74: 4ec6189c    	uzp1.2d	v28, v4, v6
100040c78: 6e7bdc5b    	fmul.2d	v27, v2, v27
100040c7c: 4e7bd79b    	fadd.2d	v27, v28, v27
100040c80: ad056cba    	stp	q26, q27, [x5, #160]
100040c84: ad4b6eba    	ldp	q26, q27, [x21, #352]
100040c88: 4ec5587c    	uzp2.2d	v28, v3, v5
100040c8c: 6e7adc5a    	fmul.2d	v26, v2, v26
100040c90: 4e7ad79a    	fadd.2d	v26, v28, v26
100040c94: 4ec6589c    	uzp2.2d	v28, v4, v6
100040c98: 6e7bdc5b    	fmul.2d	v27, v2, v27
100040c9c: 4e7bd79b    	fadd.2d	v27, v28, v27
100040ca0: ad0b6cba    	stp	q26, q27, [x5, #352]
100040ca4: d1000442    	sub	x2, x2, #1
100040ca8: 910582d6    	add	x22, x22, #352
100040cac: 910600a5    	add	x5, x5, #384
100040cb0: 910602b5    	add	x21, x21, #384
100040cb4: b5ff6362    	cbnz	x2, 0x10003f920 <_mech_compact_borrowed_f64_packet_v1+0x120>
100040cb8: aa1903e2    	mov	x2, x25
100040cbc: f9000040    	str	x0, [x2]
100040cc0: d2803000    	mov	x0, #384
100040cc4: f9000440    	str	x0, [x2, #8]
100040cc8: f9000840    	str	x0, [x2, #16]
100040ccc: d2800200    	mov	x0, #16
100040cd0: f9000c40    	str	x0, [x2, #24]
100040cd4: d2800300    	mov	x0, #24
100040cd8: f9001040    	str	x0, [x2, #32]
100040cdc: aa0903e1    	mov	x1, x9
100040ce0: f9001441    	str	x1, [x2, #40]
100040ce4: d2800001    	mov	x1, #0
100040ce8: aa0103e0    	mov	x0, x1
100040cec: 910483ff    	add	sp, sp, #288
100040cf0: 6cc127e8    	ldp	d8, d9, [sp], #16
100040cf4: 6cc12fea    	ldp	d10, d11, [sp], #16
100040cf8: 6cc137ec    	ldp	d12, d13, [sp], #16
100040cfc: fc4107ee    	ldr	d14, [sp], #16
100040d00: a8c153f3    	ldp	x19, x20, [sp], #16
100040d04: a8c15bf5    	ldp	x21, x22, [sp], #16
100040d08: a8c163f7    	ldp	x23, x24, [sp], #16
100040d0c: a8c16bf9    	ldp	x25, x26, [sp], #16
100040d10: f84107fb    	ldr	x27, [sp], #16
100040d14: a8c17bfd    	ldp	x29, x30, [sp], #16
100040d18: d65f0fff    	retab
100040d1c: 97ffecd9    	bl	0x10003c080 <_mech_compact_generic_borrowed_product>
100040d20: 910483ff    	add	sp, sp, #288
100040d24: 6cc127e8    	ldp	d8, d9, [sp], #16
100040d28: 6cc12fea    	ldp	d10, d11, [sp], #16
100040d2c: 6cc137ec    	ldp	d12, d13, [sp], #16
100040d30: fc4107ee    	ldr	d14, [sp], #16
100040d34: a8c153f3    	ldp	x19, x20, [sp], #16
100040d38: a8c15bf5    	ldp	x21, x22, [sp], #16
100040d3c: a8c163f7    	ldp	x23, x24, [sp], #16
100040d40: a8c16bf9    	ldp	x25, x26, [sp], #16
100040d44: f84107fb    	ldr	x27, [sp], #16
100040d48: a8c17bfd    	ldp	x29, x30, [sp], #16
100040d4c: d65f0fff    	retab
100040d50: aa1a03e0    	mov	x0, x26
100040d54: aa1b03e1    	mov	x1, x27
100040d58: aa1903e2    	mov	x2, x25
100040d5c: 17fffff0    	b	0x100040d1c <_mech_compact_borrowed_f64_packet_v1+0x151c>
100040d60: aa1903e2    	mov	x2, x25
100040d64: aa1a03e0    	mov	x0, x26
100040d68: aa1b03e1    	mov	x1, x27
100040d6c: 17ffffec    	b	0x100040d1c <_mech_compact_borrowed_f64_packet_v1+0x151c>
100040d70: 00000010    	udf	#16
100040d74: 00000000    	udf	#0
100040d78: 00000016    	udf	#22
100040d7c: 00000000    	udf	#0
100040d80: 00000016    	udf	#22
100040d84: 00000000    	udf	#0
100040d88: 00000012    	udf	#18
100040d8c: 00000000    	udf	#0
100040d90: 00000012    	udf	#18
100040d94: 00000000    	udf	#0
100040d98: 00000018    	udf	#24
100040d9c: 00000000    	udf	#0
100040da0: 00000010    	udf	#16
100040da4: 00000000    	udf	#0
100040da8: 00000018    	udf	#24
100040dac: 00000000    	udf	#0
