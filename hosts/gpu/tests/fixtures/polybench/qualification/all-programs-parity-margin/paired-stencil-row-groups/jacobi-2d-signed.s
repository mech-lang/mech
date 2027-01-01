
/private/tmp/mech-polybench-goal/signed-row-addresses/all-entry/jacobi-2d/original/worker:	file format mach-o arm64

Disassembly of section __TEXT,__text:

000000010003ab80 <_mech_compact_numeric_5>:
10003ab80: d503237f    	pacibsp
10003ab84: a9bf7bfd    	stp	x29, x30, [sp, #-16]!
10003ab88: 910003fd    	mov	x29, sp
10003ab8c: fc1f0fec    	str	d12, [sp, #-16]!
10003ab90: 6dbf2fea    	stp	d10, d11, [sp, #-16]!
10003ab94: 6dbf27e8    	stp	d8, d9, [sp, #-16]!
10003ab98: d10183ff    	sub	sp, sp, #96
10003ab9c: f940102c    	ldr	x12, [x1, #32]
10003aba0: f9400023    	ldr	x3, [x1]
10003aba4: f9400420    	ldr	x0, [x1, #8]
10003aba8: f9400824    	ldr	x4, [x1, #16]
10003abac: f9400c27    	ldr	x7, [x1, #24]
10003abb0: f9401428    	ldr	x8, [x1, #40]
10003abb4: f9401821    	ldr	x1, [x1, #48]
10003abb8: f10000ff    	cmp	x7, #0
10003abbc: 540000c0    	b.eq	0x10003abd4 <_mech_compact_numeric_5+0x54>
10003abc0: f10004ff    	cmp	x7, #1
10003abc4: 54002a60    	b.eq	0x10003b110 <_mech_compact_numeric_5+0x590>
10003abc8: f10008ff    	cmp	x7, #2
10003abcc: 54004f61    	b.ne	0x10003b5b8 <_mech_compact_numeric_5+0xa38>
10003abd0: 14000003    	b	0x10003abdc <_mech_compact_numeric_5+0x5c>
10003abd4: f100007f    	cmp	x3, #0
10003abd8: 540005e1    	b.ne	0x10003ac94 <_mech_compact_numeric_5+0x114>
10003abdc: eb00011f    	cmp	x8, x0
10003abe0: 54000100    	b.eq	0x10003ac00 <_mech_compact_numeric_5+0x80>
10003abe4: d2800001    	mov	x1, #0
10003abe8: f8616903    	ldr	x3, [x8, x1]
10003abec: f8216803    	str	x3, [x0, x1]
10003abf0: 91002021    	add	x1, x1, #8
10003abf4: d2838403    	mov	x3, #7200
10003abf8: eb03003f    	cmp	x1, x3
10003abfc: 54ffff63    	b.lo	0x10003abe8 <_mech_compact_numeric_5+0x68>
10003ac00: d2800e01    	mov	x1, #112
10003ac04: 4f00e400    	movi.16b	v0, #0
10003ac08: 6f04641e    	mvni.4s	v30, #128, lsl #24
10003ac0c: ad400402    	ldp	q2, q1, [x0]
10003ac10: ad417c1d    	ldp	q29, q31, [x0, #32]
10003ac14: d1000421    	sub	x1, x1, #1
10003ac18: 91010000    	add	x0, x0, #64
10003ac1c: 4e815841    	uzp2.4s	v1, v2, v1
10003ac20: 4e3e1c21    	and.16b	v1, v1, v30
10003ac24: 4e9f5bbd    	uzp2.4s	v29, v29, v31
10003ac28: 4e3e1fbd    	and.16b	v29, v29, v30
10003ac2c: 6ebd643d    	umax.4s	v29, v1, v29
10003ac30: 6ebd6400    	umax.4s	v0, v0, v29
10003ac34: b5fffec1    	cbnz	x1, 0x10003ac0c <_mech_compact_numeric_5+0x8c>
10003ac38: ad407c01    	ldp	q1, q31, [x0]
10003ac3c: 4e9f583f    	uzp2.4s	v31, v1, v31
10003ac40: 4e3e1ffe    	and.16b	v30, v31, v30
10003ac44: 6ebe641e    	umax.4s	v30, v0, v30
10003ac48: 12b00200    	mov	w0, #2146435071
10003ac4c: 4e040c1f    	dup.4s	v31, w0
10003ac50: 6ebf37de    	cmhi.4s	v30, v30, v31
10003ac54: 6ebea7dc    	umaxp.4s	v28, v30, v30
10003ac58: 4e083f80    	mov.d	x0, v28[0]
10003ac5c: f100001f    	cmp	x0, #0
10003ac60: 9a9f07e0    	cset	x0, ne
10003ac64: 53001c00    	uxtb	w0, w0
10003ac68: 7100001f    	cmp	w0, #0
10003ac6c: 54002561    	b.ne	0x10003b118 <_mech_compact_numeric_5+0x598>
10003ac70: 52926080    	mov	w0, #37636
10003ac74: 72a00020    	movk	w0, #1, lsl #16
10003ac78: d2801321    	mov	x1, #153
10003ac7c: 910183ff    	add	sp, sp, #96
10003ac80: 6cc127e8    	ldp	d8, d9, [sp], #16
10003ac84: 6cc12fea    	ldp	d10, d11, [sp], #16
10003ac88: fc4107ec    	ldr	d12, [sp], #16
10003ac8c: a8c17bfd    	ldp	x29, x30, [sp], #16
10003ac90: d65f0fff    	retab
10003ac94: f100799f    	cmp	x12, #30
10003ac98: 54002401    	b.ne	0x10003b118 <_mech_compact_numeric_5+0x598>
10003ac9c: 3cc08101    	ldur	q1, [x8, #8]
10003aca0: 3cc18102    	ldur	q2, [x8, #24]
10003aca4: 3cc28103    	ldur	q3, [x8, #40]
10003aca8: 3cc38104    	ldur	q4, [x8, #56]
10003acac: 3cc48105    	ldur	q5, [x8, #72]
10003acb0: 3cc58106    	ldur	q6, [x8, #88]
10003acb4: 3cc68107    	ldur	q7, [x8, #104]
10003acb8: 3cc78110    	ldur	q16, [x8, #120]
10003acbc: 3cc88111    	ldur	q17, [x8, #136]
10003acc0: 3cc98112    	ldur	q18, [x8, #152]
10003acc4: 3cca8113    	ldur	q19, [x8, #168]
10003acc8: 3ccb8114    	ldur	q20, [x8, #184]
10003accc: 3ccc8115    	ldur	q21, [x8, #200]
10003acd0: 3ccd8116    	ldur	q22, [x8, #216]
10003acd4: d28001c5    	mov	x5, #14
10003acd8: 9103e086    	add	x6, x4, #248
10003acdc: 9103c107    	add	x7, x8, #240
10003ace0: 91078108    	add	x8, x8, #480
10003ace4: d2933341    	mov	x1, #39322
10003ace8: f2b33321    	movk	x1, #39321, lsl #16
10003acec: f2d33321    	movk	x1, #39321, lsl #32
10003acf0: f2e7f921    	movk	x1, #16329, lsl #48
10003acf4: 4e080c20    	dup.2d	v0, x1
10003acf8: 3cc080f7    	ldur	q23, [x7, #8]
10003acfc: 3dc000f8    	ldr	q24, [x7]
10003ad00: 3dc004f9    	ldr	q25, [x7, #16]
10003ad04: 3cc0811a    	ldur	q26, [x8, #8]
10003ad08: 4e78d6f8    	fadd.2d	v24, v23, v24
10003ad0c: 4e79d718    	fadd.2d	v24, v24, v25
10003ad10: 4e7ad718    	fadd.2d	v24, v24, v26
10003ad14: 4e61d701    	fadd.2d	v1, v24, v1
10003ad18: 6e61dc01    	fmul.2d	v1, v0, v1
10003ad1c: 3d8000c1    	str	q1, [x6]
10003ad20: 3cc180f8    	ldur	q24, [x7, #24]
10003ad24: 3dc008e1    	ldr	q1, [x7, #32]
10003ad28: 3cc1811a    	ldur	q26, [x8, #24]
10003ad2c: 4e79d719    	fadd.2d	v25, v24, v25
10003ad30: 4e61d739    	fadd.2d	v25, v25, v1
10003ad34: 4e7ad739    	fadd.2d	v25, v25, v26
10003ad38: 4e62d722    	fadd.2d	v2, v25, v2
10003ad3c: 6e62dc02    	fmul.2d	v2, v0, v2
10003ad40: 3d8004c2    	str	q2, [x6, #16]
10003ad44: 3cc280f9    	ldur	q25, [x7, #40]
10003ad48: 3dc00ce2    	ldr	q2, [x7, #48]
10003ad4c: 3cc2811a    	ldur	q26, [x8, #40]
10003ad50: 4e61d721    	fadd.2d	v1, v25, v1
10003ad54: 4e62d421    	fadd.2d	v1, v1, v2
10003ad58: 4e7ad421    	fadd.2d	v1, v1, v26
10003ad5c: 4e63d421    	fadd.2d	v1, v1, v3
10003ad60: 6e61dc01    	fmul.2d	v1, v0, v1
10003ad64: 3d8008c1    	str	q1, [x6, #32]
10003ad68: 3cc380fa    	ldur	q26, [x7, #56]
10003ad6c: 3dc010e1    	ldr	q1, [x7, #64]
10003ad70: 3cc38103    	ldur	q3, [x8, #56]
10003ad74: 4e62d742    	fadd.2d	v2, v26, v2
10003ad78: 4e61d442    	fadd.2d	v2, v2, v1
10003ad7c: 4e63d442    	fadd.2d	v2, v2, v3
10003ad80: 4e64d442    	fadd.2d	v2, v2, v4
10003ad84: 6e62dc02    	fmul.2d	v2, v0, v2
10003ad88: 3d800cc2    	str	q2, [x6, #48]
10003ad8c: 3cc480fb    	ldur	q27, [x7, #72]
10003ad90: 3dc014e2    	ldr	q2, [x7, #80]
10003ad94: 3cc48103    	ldur	q3, [x8, #72]
10003ad98: 4e61d761    	fadd.2d	v1, v27, v1
10003ad9c: 4e62d421    	fadd.2d	v1, v1, v2
10003ada0: 4e63d421    	fadd.2d	v1, v1, v3
10003ada4: 4e65d421    	fadd.2d	v1, v1, v5
10003ada8: 6e61dc01    	fmul.2d	v1, v0, v1
10003adac: 3d8010c1    	str	q1, [x6, #64]
10003adb0: 3cc580fc    	ldur	q28, [x7, #88]
10003adb4: 3dc018e1    	ldr	q1, [x7, #96]
10003adb8: 3cc58103    	ldur	q3, [x8, #88]
10003adbc: 4e62d782    	fadd.2d	v2, v28, v2
10003adc0: 4e61d442    	fadd.2d	v2, v2, v1
10003adc4: 4e63d442    	fadd.2d	v2, v2, v3
10003adc8: 4e66d442    	fadd.2d	v2, v2, v6
10003adcc: 6e62dc02    	fmul.2d	v2, v0, v2
10003add0: 3d8014c2    	str	q2, [x6, #80]
10003add4: 3cc680fd    	ldur	q29, [x7, #104]
10003add8: 3dc01ce2    	ldr	q2, [x7, #112]
10003addc: 3cc68103    	ldur	q3, [x8, #104]
10003ade0: 4e61d7a1    	fadd.2d	v1, v29, v1
10003ade4: 4e62d421    	fadd.2d	v1, v1, v2
10003ade8: 4e63d421    	fadd.2d	v1, v1, v3
10003adec: 4e67d421    	fadd.2d	v1, v1, v7
10003adf0: 6e61dc01    	fmul.2d	v1, v0, v1
10003adf4: 3d8018c1    	str	q1, [x6, #96]
10003adf8: 3cc780fe    	ldur	q30, [x7, #120]
10003adfc: 3dc020e1    	ldr	q1, [x7, #128]
10003ae00: 3cc78103    	ldur	q3, [x8, #120]
10003ae04: 4e62d7c2    	fadd.2d	v2, v30, v2
10003ae08: 4e61d442    	fadd.2d	v2, v2, v1
10003ae0c: 4e63d442    	fadd.2d	v2, v2, v3
10003ae10: 4e70d442    	fadd.2d	v2, v2, v16
10003ae14: 6e62dc02    	fmul.2d	v2, v0, v2
10003ae18: 3d801cc2    	str	q2, [x6, #112]
10003ae1c: 3cc880ff    	ldur	q31, [x7, #136]
10003ae20: 3dc024e2    	ldr	q2, [x7, #144]
10003ae24: 3cc88103    	ldur	q3, [x8, #136]
10003ae28: 4e61d7e1    	fadd.2d	v1, v31, v1
10003ae2c: 4e62d421    	fadd.2d	v1, v1, v2
10003ae30: 4e63d421    	fadd.2d	v1, v1, v3
10003ae34: 4e71d421    	fadd.2d	v1, v1, v17
10003ae38: 6e61dc01    	fmul.2d	v1, v0, v1
10003ae3c: 3d8020c1    	str	q1, [x6, #128]
10003ae40: 3cc980e8    	ldur	q8, [x7, #152]
10003ae44: 3dc028e1    	ldr	q1, [x7, #160]
10003ae48: 3cc98103    	ldur	q3, [x8, #152]
10003ae4c: 4e62d502    	fadd.2d	v2, v8, v2
10003ae50: 4e61d442    	fadd.2d	v2, v2, v1
10003ae54: 4e63d442    	fadd.2d	v2, v2, v3
10003ae58: 4e72d442    	fadd.2d	v2, v2, v18
10003ae5c: 6e62dc02    	fmul.2d	v2, v0, v2
10003ae60: 3d8024c2    	str	q2, [x6, #144]
10003ae64: 3cca80e9    	ldur	q9, [x7, #168]
10003ae68: 3dc02ce2    	ldr	q2, [x7, #176]
10003ae6c: 3cca8103    	ldur	q3, [x8, #168]
10003ae70: 4e61d521    	fadd.2d	v1, v9, v1
10003ae74: 4e62d421    	fadd.2d	v1, v1, v2
10003ae78: 4e63d421    	fadd.2d	v1, v1, v3
10003ae7c: 4e73d421    	fadd.2d	v1, v1, v19
10003ae80: 6e61dc01    	fmul.2d	v1, v0, v1
10003ae84: 3d8028c1    	str	q1, [x6, #160]
10003ae88: 3ccb80ea    	ldur	q10, [x7, #184]
10003ae8c: 3dc030e1    	ldr	q1, [x7, #192]
10003ae90: 3ccb8103    	ldur	q3, [x8, #184]
10003ae94: 4e62d542    	fadd.2d	v2, v10, v2
10003ae98: 4e61d442    	fadd.2d	v2, v2, v1
10003ae9c: 4e63d442    	fadd.2d	v2, v2, v3
10003aea0: 4e74d442    	fadd.2d	v2, v2, v20
10003aea4: 6e62dc02    	fmul.2d	v2, v0, v2
10003aea8: 3d802cc2    	str	q2, [x6, #176]
10003aeac: 3ccc80eb    	ldur	q11, [x7, #200]
10003aeb0: 3dc034e2    	ldr	q2, [x7, #208]
10003aeb4: 3ccc8103    	ldur	q3, [x8, #200]
10003aeb8: 4e61d561    	fadd.2d	v1, v11, v1
10003aebc: 4e62d421    	fadd.2d	v1, v1, v2
10003aec0: 4e63d421    	fadd.2d	v1, v1, v3
10003aec4: 4e75d421    	fadd.2d	v1, v1, v21
10003aec8: 6e61dc01    	fmul.2d	v1, v0, v1
10003aecc: 3d8030c1    	str	q1, [x6, #192]
10003aed0: 3ccd80ec    	ldur	q12, [x7, #216]
10003aed4: 3dc038e1    	ldr	q1, [x7, #224]
10003aed8: 3ccd8103    	ldur	q3, [x8, #216]
10003aedc: 4e62d582    	fadd.2d	v2, v12, v2
10003aee0: 4e61d441    	fadd.2d	v1, v2, v1
10003aee4: 4e63d421    	fadd.2d	v1, v1, v3
10003aee8: 4e76d421    	fadd.2d	v1, v1, v22
10003aeec: 6e61dc01    	fmul.2d	v1, v0, v1
10003aef0: 3d8034c1    	str	q1, [x6, #208]
10003aef4: 9103c0c9    	add	x9, x6, #240
10003aef8: 9103c0ea    	add	x10, x7, #240
10003aefc: 9103c10b    	add	x11, x8, #240
10003af00: 3cc08141    	ldur	q1, [x10, #8]
10003af04: 3dc00142    	ldr	q2, [x10]
10003af08: 3dc00543    	ldr	q3, [x10, #16]
10003af0c: 3cc08164    	ldur	q4, [x11, #8]
10003af10: 4e62d422    	fadd.2d	v2, v1, v2
10003af14: 4e63d442    	fadd.2d	v2, v2, v3
10003af18: 4e64d442    	fadd.2d	v2, v2, v4
10003af1c: 4e77d442    	fadd.2d	v2, v2, v23
10003af20: 6e62dc02    	fmul.2d	v2, v0, v2
10003af24: 3d800122    	str	q2, [x9]
10003af28: 3cc18142    	ldur	q2, [x10, #24]
10003af2c: 3dc00944    	ldr	q4, [x10, #32]
10003af30: 3cc18165    	ldur	q5, [x11, #24]
10003af34: 4e63d443    	fadd.2d	v3, v2, v3
10003af38: 4e64d463    	fadd.2d	v3, v3, v4
10003af3c: 4e65d463    	fadd.2d	v3, v3, v5
10003af40: 4e78d463    	fadd.2d	v3, v3, v24
10003af44: 6e63dc03    	fmul.2d	v3, v0, v3
10003af48: 3d800523    	str	q3, [x9, #16]
10003af4c: 3cc28143    	ldur	q3, [x10, #40]
10003af50: 3dc00d45    	ldr	q5, [x10, #48]
10003af54: 3cc28166    	ldur	q6, [x11, #40]
10003af58: 4e64d464    	fadd.2d	v4, v3, v4
10003af5c: 4e65d484    	fadd.2d	v4, v4, v5
10003af60: 4e66d484    	fadd.2d	v4, v4, v6
10003af64: 4e79d484    	fadd.2d	v4, v4, v25
10003af68: 6e64dc04    	fmul.2d	v4, v0, v4
10003af6c: 3d800924    	str	q4, [x9, #32]
10003af70: 3cc38144    	ldur	q4, [x10, #56]
10003af74: 3dc01146    	ldr	q6, [x10, #64]
10003af78: 3cc38167    	ldur	q7, [x11, #56]
10003af7c: 4e65d485    	fadd.2d	v5, v4, v5
10003af80: 4e66d4a5    	fadd.2d	v5, v5, v6
10003af84: 4e67d4a5    	fadd.2d	v5, v5, v7
10003af88: 4e7ad4a5    	fadd.2d	v5, v5, v26
10003af8c: 6e65dc05    	fmul.2d	v5, v0, v5
10003af90: 3d800d25    	str	q5, [x9, #48]
10003af94: 3cc48145    	ldur	q5, [x10, #72]
10003af98: 3dc01547    	ldr	q7, [x10, #80]
10003af9c: 3cc48170    	ldur	q16, [x11, #72]
10003afa0: 4e66d4a6    	fadd.2d	v6, v5, v6
10003afa4: 4e67d4c6    	fadd.2d	v6, v6, v7
10003afa8: 4e70d4c6    	fadd.2d	v6, v6, v16
10003afac: 4e7bd4c6    	fadd.2d	v6, v6, v27
10003afb0: 6e66dc06    	fmul.2d	v6, v0, v6
10003afb4: 3d801126    	str	q6, [x9, #64]
10003afb8: 3cc58146    	ldur	q6, [x10, #88]
10003afbc: 3dc01950    	ldr	q16, [x10, #96]
10003afc0: 3cc58171    	ldur	q17, [x11, #88]
10003afc4: 4e67d4c7    	fadd.2d	v7, v6, v7
10003afc8: 4e70d4e7    	fadd.2d	v7, v7, v16
10003afcc: 4e71d4e7    	fadd.2d	v7, v7, v17
10003afd0: 4e7cd4e7    	fadd.2d	v7, v7, v28
10003afd4: 6e67dc07    	fmul.2d	v7, v0, v7
10003afd8: 3d801527    	str	q7, [x9, #80]
10003afdc: 3cc68147    	ldur	q7, [x10, #104]
10003afe0: 3dc01d51    	ldr	q17, [x10, #112]
10003afe4: 3cc68172    	ldur	q18, [x11, #104]
10003afe8: 4e70d4f0    	fadd.2d	v16, v7, v16
10003afec: 4e71d610    	fadd.2d	v16, v16, v17
10003aff0: 4e72d610    	fadd.2d	v16, v16, v18
10003aff4: 4e7dd610    	fadd.2d	v16, v16, v29
10003aff8: 6e70dc10    	fmul.2d	v16, v0, v16
10003affc: 3d801930    	str	q16, [x9, #96]
10003b000: 3cc78150    	ldur	q16, [x10, #120]
10003b004: 3dc02152    	ldr	q18, [x10, #128]
10003b008: 3cc78173    	ldur	q19, [x11, #120]
10003b00c: 4e71d611    	fadd.2d	v17, v16, v17
10003b010: 4e72d631    	fadd.2d	v17, v17, v18
10003b014: 4e73d631    	fadd.2d	v17, v17, v19
10003b018: 4e7ed631    	fadd.2d	v17, v17, v30
10003b01c: 6e71dc11    	fmul.2d	v17, v0, v17
10003b020: 3d801d31    	str	q17, [x9, #112]
10003b024: 3cc88151    	ldur	q17, [x10, #136]
10003b028: 3dc02553    	ldr	q19, [x10, #144]
10003b02c: 3cc88174    	ldur	q20, [x11, #136]
10003b030: 4e72d632    	fadd.2d	v18, v17, v18
10003b034: 4e73d652    	fadd.2d	v18, v18, v19
10003b038: 4e74d652    	fadd.2d	v18, v18, v20
10003b03c: 4e7fd652    	fadd.2d	v18, v18, v31
10003b040: 6e72dc12    	fmul.2d	v18, v0, v18
10003b044: 3d802132    	str	q18, [x9, #128]
10003b048: 3cc98152    	ldur	q18, [x10, #152]
10003b04c: 3dc02954    	ldr	q20, [x10, #160]
10003b050: 3cc98175    	ldur	q21, [x11, #152]
10003b054: 4e73d653    	fadd.2d	v19, v18, v19
10003b058: 4e74d673    	fadd.2d	v19, v19, v20
10003b05c: 4e75d673    	fadd.2d	v19, v19, v21
10003b060: 4e68d673    	fadd.2d	v19, v19, v8
10003b064: 6e73dc13    	fmul.2d	v19, v0, v19
10003b068: 3d802533    	str	q19, [x9, #144]
10003b06c: 3cca8153    	ldur	q19, [x10, #168]
10003b070: 3dc02d55    	ldr	q21, [x10, #176]
10003b074: 3cca8176    	ldur	q22, [x11, #168]
10003b078: 4e74d674    	fadd.2d	v20, v19, v20
10003b07c: 4e75d694    	fadd.2d	v20, v20, v21
10003b080: 4e76d694    	fadd.2d	v20, v20, v22
10003b084: 4e69d694    	fadd.2d	v20, v20, v9
10003b088: 6e74dc14    	fmul.2d	v20, v0, v20
10003b08c: 3d802934    	str	q20, [x9, #160]
10003b090: 3ccb8154    	ldur	q20, [x10, #184]
10003b094: 3dc03156    	ldr	q22, [x10, #192]
10003b098: 3ccb8177    	ldur	q23, [x11, #184]
10003b09c: 4e75d695    	fadd.2d	v21, v20, v21
10003b0a0: 4e76d6b5    	fadd.2d	v21, v21, v22
10003b0a4: 4e77d6b5    	fadd.2d	v21, v21, v23
10003b0a8: 4e6ad6b5    	fadd.2d	v21, v21, v10
10003b0ac: 6e75dc15    	fmul.2d	v21, v0, v21
10003b0b0: 3d802d35    	str	q21, [x9, #176]
10003b0b4: 3ccc8155    	ldur	q21, [x10, #200]
10003b0b8: 3dc03557    	ldr	q23, [x10, #208]
10003b0bc: 3ccc8178    	ldur	q24, [x11, #200]
10003b0c0: 4e76d6b6    	fadd.2d	v22, v21, v22
10003b0c4: 4e77d6d6    	fadd.2d	v22, v22, v23
10003b0c8: 4e78d6d6    	fadd.2d	v22, v22, v24
10003b0cc: 4e6bd6d6    	fadd.2d	v22, v22, v11
10003b0d0: 6e76dc16    	fmul.2d	v22, v0, v22
10003b0d4: 3d803136    	str	q22, [x9, #192]
10003b0d8: 3ccd8156    	ldur	q22, [x10, #216]
10003b0dc: 3dc03958    	ldr	q24, [x10, #224]
10003b0e0: 3ccd8179    	ldur	q25, [x11, #216]
10003b0e4: 4e77d6d7    	fadd.2d	v23, v22, v23
10003b0e8: 4e78d6f7    	fadd.2d	v23, v23, v24
10003b0ec: 4e79d6f7    	fadd.2d	v23, v23, v25
10003b0f0: 4e6cd6f7    	fadd.2d	v23, v23, v12
10003b0f4: 6e77dc17    	fmul.2d	v23, v0, v23
10003b0f8: 3d803537    	str	q23, [x9, #208]
10003b0fc: d10004a5    	sub	x5, x5, #1
10003b100: 910780c6    	add	x6, x6, #480
10003b104: 910780e7    	add	x7, x7, #480
10003b108: 91078108    	add	x8, x8, #480
10003b10c: b5ffdf65    	cbnz	x5, 0x10003acf8 <_mech_compact_numeric_5+0x178>
10003b110: f100799f    	cmp	x12, #30
10003b114: 540000c0    	b.eq	0x10003b12c <_mech_compact_numeric_5+0x5ac>
10003b118: d28000a0    	mov	x0, #5
10003b11c: f9000040    	str	x0, [x2]
10003b120: 52926060    	mov	w0, #37635
10003b124: 72a00020    	movk	w0, #1, lsl #16
10003b128: 1400012b    	b	0x10003b5d4 <_mech_compact_numeric_5+0xa54>
10003b12c: 3cc08080    	ldur	q0, [x4, #8]
10003b130: 3cc18081    	ldur	q1, [x4, #24]
10003b134: 3cc28082    	ldur	q2, [x4, #40]
10003b138: 3cc38083    	ldur	q3, [x4, #56]
10003b13c: 3cc48084    	ldur	q4, [x4, #72]
10003b140: 3cc58085    	ldur	q5, [x4, #88]
10003b144: 3cc68086    	ldur	q6, [x4, #104]
10003b148: 3cc78087    	ldur	q7, [x4, #120]
10003b14c: 3cc88090    	ldur	q16, [x4, #136]
10003b150: 3cc98091    	ldur	q17, [x4, #152]
10003b154: 3cca8092    	ldur	q18, [x4, #168]
10003b158: 3ccb8093    	ldur	q19, [x4, #184]
10003b15c: 3ccc8094    	ldur	q20, [x4, #200]
10003b160: 3ccd8095    	ldur	q21, [x4, #216]
10003b164: d28001c5    	mov	x5, #14
10003b168: 9103e006    	add	x6, x0, #248
10003b16c: 9103c087    	add	x7, x4, #240
10003b170: 91078089    	add	x9, x4, #480
10003b174: d2933341    	mov	x1, #39322
10003b178: f2b33321    	movk	x1, #39321, lsl #16
10003b17c: f2d33321    	movk	x1, #39321, lsl #32
10003b180: f2e7f921    	movk	x1, #16329, lsl #48
10003b184: 4e080c3a    	dup.2d	v26, x1
10003b188: 3cc080f7    	ldur	q23, [x7, #8]
10003b18c: 3dc000f8    	ldr	q24, [x7]
10003b190: 3dc004f9    	ldr	q25, [x7, #16]
10003b194: 3cc0813b    	ldur	q27, [x9, #8]
10003b198: 4e78d6f8    	fadd.2d	v24, v23, v24
10003b19c: 4e79d718    	fadd.2d	v24, v24, v25
10003b1a0: 4e7bd718    	fadd.2d	v24, v24, v27
10003b1a4: 4e60d718    	fadd.2d	v24, v24, v0
10003b1a8: 6e78df58    	fmul.2d	v24, v26, v24
10003b1ac: 3d8000d8    	str	q24, [x6]
10003b1b0: 3cc180f8    	ldur	q24, [x7, #24]
10003b1b4: 3dc008fb    	ldr	q27, [x7, #32]
10003b1b8: 3cc1813c    	ldur	q28, [x9, #24]
10003b1bc: 4e79d719    	fadd.2d	v25, v24, v25
10003b1c0: 4e7bd739    	fadd.2d	v25, v25, v27
10003b1c4: 4e7cd739    	fadd.2d	v25, v25, v28
10003b1c8: 4e61d739    	fadd.2d	v25, v25, v1
10003b1cc: 6e79df59    	fmul.2d	v25, v26, v25
10003b1d0: 3d8004d9    	str	q25, [x6, #16]
10003b1d4: 3cc280f9    	ldur	q25, [x7, #40]
10003b1d8: 3dc00cfc    	ldr	q28, [x7, #48]
10003b1dc: 3cc2813d    	ldur	q29, [x9, #40]
10003b1e0: 4e7bd73b    	fadd.2d	v27, v25, v27
10003b1e4: 4e7cd77b    	fadd.2d	v27, v27, v28
10003b1e8: 4e7dd77b    	fadd.2d	v27, v27, v29
10003b1ec: 4e62d77b    	fadd.2d	v27, v27, v2
10003b1f0: 6e7bdf5b    	fmul.2d	v27, v26, v27
10003b1f4: 3d8008db    	str	q27, [x6, #32]
10003b1f8: 3cc380fb    	ldur	q27, [x7, #56]
10003b1fc: 3dc010fd    	ldr	q29, [x7, #64]
10003b200: 3cc3813e    	ldur	q30, [x9, #56]
10003b204: 4e7cd77c    	fadd.2d	v28, v27, v28
10003b208: 4e7dd79c    	fadd.2d	v28, v28, v29
10003b20c: 4e7ed79c    	fadd.2d	v28, v28, v30
10003b210: 4e63d79c    	fadd.2d	v28, v28, v3
10003b214: 6e7cdf5c    	fmul.2d	v28, v26, v28
10003b218: 3d800cdc    	str	q28, [x6, #48]
10003b21c: 3cc480fc    	ldur	q28, [x7, #72]
10003b220: 3dc014fe    	ldr	q30, [x7, #80]
10003b224: 3cc4813f    	ldur	q31, [x9, #72]
10003b228: 4e7dd79d    	fadd.2d	v29, v28, v29
10003b22c: 4e7ed7bd    	fadd.2d	v29, v29, v30
10003b230: 4e7fd7bd    	fadd.2d	v29, v29, v31
10003b234: 4e64d7bd    	fadd.2d	v29, v29, v4
10003b238: 6e7ddf5d    	fmul.2d	v29, v26, v29
10003b23c: 3d8010dd    	str	q29, [x6, #64]
10003b240: 3cc580fd    	ldur	q29, [x7, #88]
10003b244: 3dc018ff    	ldr	q31, [x7, #96]
10003b248: 3cc58120    	ldur	q0, [x9, #88]
10003b24c: 4e7ed7be    	fadd.2d	v30, v29, v30
10003b250: 4e7fd7de    	fadd.2d	v30, v30, v31
10003b254: 4e60d7de    	fadd.2d	v30, v30, v0
10003b258: 4e65d7de    	fadd.2d	v30, v30, v5
10003b25c: 6e7edf5e    	fmul.2d	v30, v26, v30
10003b260: 3d8014de    	str	q30, [x6, #80]
10003b264: 3cc680fe    	ldur	q30, [x7, #104]
10003b268: 3dc01ce0    	ldr	q0, [x7, #112]
10003b26c: 3cc68121    	ldur	q1, [x9, #104]
10003b270: 4e7fd7df    	fadd.2d	v31, v30, v31
10003b274: 4e60d7ff    	fadd.2d	v31, v31, v0
10003b278: 4e61d7ff    	fadd.2d	v31, v31, v1
10003b27c: 4e66d7ff    	fadd.2d	v31, v31, v6
10003b280: 6e7fdf5f    	fmul.2d	v31, v26, v31
10003b284: 3d8018df    	str	q31, [x6, #96]
10003b288: 3cc780ff    	ldur	q31, [x7, #120]
10003b28c: 3dc020e1    	ldr	q1, [x7, #128]
10003b290: 3cc78122    	ldur	q2, [x9, #120]
10003b294: 4e60d7e0    	fadd.2d	v0, v31, v0
10003b298: 4e61d400    	fadd.2d	v0, v0, v1
10003b29c: 4e62d400    	fadd.2d	v0, v0, v2
10003b2a0: 4e67d400    	fadd.2d	v0, v0, v7
10003b2a4: 6e60df40    	fmul.2d	v0, v26, v0
10003b2a8: 3d801cc0    	str	q0, [x6, #112]
10003b2ac: 3cc880f6    	ldur	q22, [x7, #136]
10003b2b0: 3dc024e0    	ldr	q0, [x7, #144]
10003b2b4: 3cc88122    	ldur	q2, [x9, #136]
10003b2b8: 4e61d6c1    	fadd.2d	v1, v22, v1
10003b2bc: 4e60d421    	fadd.2d	v1, v1, v0
10003b2c0: 4e62d421    	fadd.2d	v1, v1, v2
10003b2c4: 4e70d421    	fadd.2d	v1, v1, v16
10003b2c8: 6e61df41    	fmul.2d	v1, v26, v1
10003b2cc: 3d8020c1    	str	q1, [x6, #128]
10003b2d0: 3cc980e8    	ldur	q8, [x7, #152]
10003b2d4: 3dc028e1    	ldr	q1, [x7, #160]
10003b2d8: 3cc98122    	ldur	q2, [x9, #152]
10003b2dc: 4e60d500    	fadd.2d	v0, v8, v0
10003b2e0: 4e61d400    	fadd.2d	v0, v0, v1
10003b2e4: 4e62d400    	fadd.2d	v0, v0, v2
10003b2e8: 4e71d400    	fadd.2d	v0, v0, v17
10003b2ec: 6e60df40    	fmul.2d	v0, v26, v0
10003b2f0: 3d8024c0    	str	q0, [x6, #144]
10003b2f4: 3cca80e9    	ldur	q9, [x7, #168]
10003b2f8: 3dc02ce0    	ldr	q0, [x7, #176]
10003b2fc: 3cca8122    	ldur	q2, [x9, #168]
10003b300: 4e61d521    	fadd.2d	v1, v9, v1
10003b304: 4e60d421    	fadd.2d	v1, v1, v0
10003b308: 4e62d421    	fadd.2d	v1, v1, v2
10003b30c: 4e72d421    	fadd.2d	v1, v1, v18
10003b310: 6e61df41    	fmul.2d	v1, v26, v1
10003b314: 3d8028c1    	str	q1, [x6, #160]
10003b318: 3ccb80ea    	ldur	q10, [x7, #184]
10003b31c: 3dc030e1    	ldr	q1, [x7, #192]
10003b320: 3ccb8122    	ldur	q2, [x9, #184]
10003b324: 4e60d540    	fadd.2d	v0, v10, v0
10003b328: 4e61d400    	fadd.2d	v0, v0, v1
10003b32c: 4e62d400    	fadd.2d	v0, v0, v2
10003b330: 4e73d400    	fadd.2d	v0, v0, v19
10003b334: 6e60df40    	fmul.2d	v0, v26, v0
10003b338: 3d802cc0    	str	q0, [x6, #176]
10003b33c: 3ccc80eb    	ldur	q11, [x7, #200]
10003b340: 3dc034e0    	ldr	q0, [x7, #208]
10003b344: 3ccc8122    	ldur	q2, [x9, #200]
10003b348: 4e61d561    	fadd.2d	v1, v11, v1
10003b34c: 4e60d421    	fadd.2d	v1, v1, v0
10003b350: 4e62d421    	fadd.2d	v1, v1, v2
10003b354: 4e74d421    	fadd.2d	v1, v1, v20
10003b358: 6e61df41    	fmul.2d	v1, v26, v1
10003b35c: 3d8030c1    	str	q1, [x6, #192]
10003b360: 3ccd80ec    	ldur	q12, [x7, #216]
10003b364: 3dc038e1    	ldr	q1, [x7, #224]
10003b368: 3ccd8122    	ldur	q2, [x9, #216]
10003b36c: 4e60d580    	fadd.2d	v0, v12, v0
10003b370: 4e61d400    	fadd.2d	v0, v0, v1
10003b374: 4e62d400    	fadd.2d	v0, v0, v2
10003b378: 4e75d400    	fadd.2d	v0, v0, v21
10003b37c: 6e60df40    	fmul.2d	v0, v26, v0
10003b380: 3d8034c0    	str	q0, [x6, #208]
10003b384: 9103c0c8    	add	x8, x6, #240
10003b388: 9103c0ea    	add	x10, x7, #240
10003b38c: 9103c12b    	add	x11, x9, #240
10003b390: 3cc08140    	ldur	q0, [x10, #8]
10003b394: 3dc00141    	ldr	q1, [x10]
10003b398: 3dc00542    	ldr	q2, [x10, #16]
10003b39c: 3cc08163    	ldur	q3, [x11, #8]
10003b3a0: 4e61d401    	fadd.2d	v1, v0, v1
10003b3a4: 4e62d421    	fadd.2d	v1, v1, v2
10003b3a8: 4e63d421    	fadd.2d	v1, v1, v3
10003b3ac: 4e77d421    	fadd.2d	v1, v1, v23
10003b3b0: 6e61df41    	fmul.2d	v1, v26, v1
10003b3b4: 3d800101    	str	q1, [x8]
10003b3b8: 3cc18141    	ldur	q1, [x10, #24]
10003b3bc: 3dc00943    	ldr	q3, [x10, #32]
10003b3c0: 3cc18164    	ldur	q4, [x11, #24]
10003b3c4: 4e62d422    	fadd.2d	v2, v1, v2
10003b3c8: 4e63d442    	fadd.2d	v2, v2, v3
10003b3cc: 4e64d442    	fadd.2d	v2, v2, v4
10003b3d0: 4e78d442    	fadd.2d	v2, v2, v24
10003b3d4: 6e62df42    	fmul.2d	v2, v26, v2
10003b3d8: 3d800502    	str	q2, [x8, #16]
10003b3dc: 3cc28142    	ldur	q2, [x10, #40]
10003b3e0: 3dc00d44    	ldr	q4, [x10, #48]
10003b3e4: 3cc28165    	ldur	q5, [x11, #40]
10003b3e8: 4e63d443    	fadd.2d	v3, v2, v3
10003b3ec: 4e64d463    	fadd.2d	v3, v3, v4
10003b3f0: 4e65d463    	fadd.2d	v3, v3, v5
10003b3f4: 4e79d463    	fadd.2d	v3, v3, v25
10003b3f8: 6e63df43    	fmul.2d	v3, v26, v3
10003b3fc: 3d800903    	str	q3, [x8, #32]
10003b400: 3cc38143    	ldur	q3, [x10, #56]
10003b404: 3dc01145    	ldr	q5, [x10, #64]
10003b408: 3cc38166    	ldur	q6, [x11, #56]
10003b40c: 4e64d464    	fadd.2d	v4, v3, v4
10003b410: 4e65d484    	fadd.2d	v4, v4, v5
10003b414: 4e66d484    	fadd.2d	v4, v4, v6
10003b418: 4e7bd484    	fadd.2d	v4, v4, v27
10003b41c: 6e64df44    	fmul.2d	v4, v26, v4
10003b420: 3d800d04    	str	q4, [x8, #48]
10003b424: 3cc48144    	ldur	q4, [x10, #72]
10003b428: 3dc01546    	ldr	q6, [x10, #80]
10003b42c: 3cc48167    	ldur	q7, [x11, #72]
10003b430: 4e65d485    	fadd.2d	v5, v4, v5
10003b434: 4e66d4a5    	fadd.2d	v5, v5, v6
10003b438: 4e67d4a5    	fadd.2d	v5, v5, v7
10003b43c: 4e7cd4a5    	fadd.2d	v5, v5, v28
10003b440: 6e65df45    	fmul.2d	v5, v26, v5
10003b444: 3d801105    	str	q5, [x8, #64]
10003b448: 3cc58145    	ldur	q5, [x10, #88]
10003b44c: 3dc01947    	ldr	q7, [x10, #96]
10003b450: 3cc58170    	ldur	q16, [x11, #88]
10003b454: 4e66d4a6    	fadd.2d	v6, v5, v6
10003b458: 4e67d4c6    	fadd.2d	v6, v6, v7
10003b45c: 4e70d4c6    	fadd.2d	v6, v6, v16
10003b460: 4e7dd4c6    	fadd.2d	v6, v6, v29
10003b464: 6e66df46    	fmul.2d	v6, v26, v6
10003b468: 3d801506    	str	q6, [x8, #80]
10003b46c: 3cc68146    	ldur	q6, [x10, #104]
10003b470: 3dc01d50    	ldr	q16, [x10, #112]
10003b474: 3cc68171    	ldur	q17, [x11, #104]
10003b478: 4e67d4c7    	fadd.2d	v7, v6, v7
10003b47c: 4e70d4e7    	fadd.2d	v7, v7, v16
10003b480: 4e71d4e7    	fadd.2d	v7, v7, v17
10003b484: 4e7ed4e7    	fadd.2d	v7, v7, v30
10003b488: 6e67df47    	fmul.2d	v7, v26, v7
10003b48c: 3d801907    	str	q7, [x8, #96]
10003b490: 3cc78147    	ldur	q7, [x10, #120]
10003b494: 3dc02151    	ldr	q17, [x10, #128]
10003b498: 3cc78172    	ldur	q18, [x11, #120]
10003b49c: 4e70d4f0    	fadd.2d	v16, v7, v16
10003b4a0: 4e71d610    	fadd.2d	v16, v16, v17
10003b4a4: 4e72d610    	fadd.2d	v16, v16, v18
10003b4a8: 4e7fd610    	fadd.2d	v16, v16, v31
10003b4ac: 6e70df50    	fmul.2d	v16, v26, v16
10003b4b0: 3d801d10    	str	q16, [x8, #112]
10003b4b4: 3cc88150    	ldur	q16, [x10, #136]
10003b4b8: 3dc02552    	ldr	q18, [x10, #144]
10003b4bc: 3cc88173    	ldur	q19, [x11, #136]
10003b4c0: 4e71d611    	fadd.2d	v17, v16, v17
10003b4c4: 4e72d631    	fadd.2d	v17, v17, v18
10003b4c8: 4e73d631    	fadd.2d	v17, v17, v19
10003b4cc: 4e76d631    	fadd.2d	v17, v17, v22
10003b4d0: 6e71df51    	fmul.2d	v17, v26, v17
10003b4d4: 3d802111    	str	q17, [x8, #128]
10003b4d8: 3cc98151    	ldur	q17, [x10, #152]
10003b4dc: 3dc02953    	ldr	q19, [x10, #160]
10003b4e0: 3cc98174    	ldur	q20, [x11, #152]
10003b4e4: 4e72d632    	fadd.2d	v18, v17, v18
10003b4e8: 4e73d652    	fadd.2d	v18, v18, v19
10003b4ec: 4e74d652    	fadd.2d	v18, v18, v20
10003b4f0: 4e68d652    	fadd.2d	v18, v18, v8
10003b4f4: 6e72df52    	fmul.2d	v18, v26, v18
10003b4f8: 3d802512    	str	q18, [x8, #144]
10003b4fc: 3cca8152    	ldur	q18, [x10, #168]
10003b500: 3dc02d54    	ldr	q20, [x10, #176]
10003b504: 3cca8175    	ldur	q21, [x11, #168]
10003b508: 4e73d653    	fadd.2d	v19, v18, v19
10003b50c: 4e74d673    	fadd.2d	v19, v19, v20
10003b510: 4e75d673    	fadd.2d	v19, v19, v21
10003b514: 4e69d673    	fadd.2d	v19, v19, v9
10003b518: 6e73df53    	fmul.2d	v19, v26, v19
10003b51c: 3d802913    	str	q19, [x8, #160]
10003b520: 3ccb8153    	ldur	q19, [x10, #184]
10003b524: 3dc03155    	ldr	q21, [x10, #192]
10003b528: 3ccb8176    	ldur	q22, [x11, #184]
10003b52c: 4e74d674    	fadd.2d	v20, v19, v20
10003b530: 4e75d694    	fadd.2d	v20, v20, v21
10003b534: 4e76d694    	fadd.2d	v20, v20, v22
10003b538: 4e6ad694    	fadd.2d	v20, v20, v10
10003b53c: 6e74df54    	fmul.2d	v20, v26, v20
10003b540: 3d802d14    	str	q20, [x8, #176]
10003b544: 3ccc8154    	ldur	q20, [x10, #200]
10003b548: 3dc03556    	ldr	q22, [x10, #208]
10003b54c: 3ccc8177    	ldur	q23, [x11, #200]
10003b550: 4e75d695    	fadd.2d	v21, v20, v21
10003b554: 4e76d6b5    	fadd.2d	v21, v21, v22
10003b558: 4e77d6b5    	fadd.2d	v21, v21, v23
10003b55c: 4e6bd6b5    	fadd.2d	v21, v21, v11
10003b560: 6e75df55    	fmul.2d	v21, v26, v21
10003b564: 3d803115    	str	q21, [x8, #192]
10003b568: 3ccd8155    	ldur	q21, [x10, #216]
10003b56c: 3dc03957    	ldr	q23, [x10, #224]
10003b570: 3ccd8178    	ldur	q24, [x11, #216]
10003b574: 4e76d6b6    	fadd.2d	v22, v21, v22
10003b578: 4e77d6d6    	fadd.2d	v22, v22, v23
10003b57c: 4e78d6d6    	fadd.2d	v22, v22, v24
10003b580: 4e6cd6d6    	fadd.2d	v22, v22, v12
10003b584: 6e76df56    	fmul.2d	v22, v26, v22
10003b588: 3d803516    	str	q22, [x8, #208]
10003b58c: d10004a5    	sub	x5, x5, #1
10003b590: 910780c6    	add	x6, x6, #480
10003b594: 910780e7    	add	x7, x7, #480
10003b598: 91078129    	add	x9, x9, #480
10003b59c: b5ffdf65    	cbnz	x5, 0x10003b188 <_mech_compact_numeric_5+0x608>
10003b5a0: f100007f    	cmp	x3, #0
10003b5a4: 54000120    	b.eq	0x10003b5c8 <_mech_compact_numeric_5+0xa48>
10003b5a8: d2800007    	mov	x7, #0
10003b5ac: d1000463    	sub	x3, x3, #1
10003b5b0: aa0003e8    	mov	x8, x0
10003b5b4: 17fffd81    	b	0x10003abb8 <_mech_compact_numeric_5+0x38>
10003b5b8: d2801260    	mov	x0, #147
10003b5bc: f9000040    	str	x0, [x2]
10003b5c0: d2800080    	mov	x0, #4
10003b5c4: 14000004    	b	0x10003b5d4 <_mech_compact_numeric_5+0xa54>
10003b5c8: d28011e0    	mov	x0, #143
10003b5cc: f9000040    	str	x0, [x2]
10003b5d0: d2800020    	mov	x0, #1
10003b5d4: f9400041    	ldr	x1, [x2]
10003b5d8: 910183ff    	add	sp, sp, #96
10003b5dc: 6cc127e8    	ldp	d8, d9, [sp], #16
10003b5e0: 6cc12fea    	ldp	d10, d11, [sp], #16
10003b5e4: fc4107ec    	ldr	d12, [sp], #16
10003b5e8: a8c17bfd    	ldp	x29, x30, [sp], #16
10003b5ec: d65f0fff    	retab
		...
