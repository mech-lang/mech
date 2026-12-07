
/private/tmp/mech-polybench-goal/anchored-row-groups/all-entry/jacobi-2d/original/worker:	file format mach-o arm64

Disassembly of section __TEXT,__text:

000000010003aa80 <_mech_compact_numeric_5>:
10003aa80: d503237f    	pacibsp
10003aa84: a9bf7bfd    	stp	x29, x30, [sp, #-16]!
10003aa88: 910003fd    	mov	x29, sp
10003aa8c: fc1f0fee    	str	d14, [sp, #-16]!
10003aa90: 6dbf37ec    	stp	d12, d13, [sp, #-16]!
10003aa94: 6dbf2fea    	stp	d10, d11, [sp, #-16]!
10003aa98: 6dbf27e8    	stp	d8, d9, [sp, #-16]!
10003aa9c: d10183ff    	sub	sp, sp, #96
10003aaa0: f940102b    	ldr	x11, [x1, #32]
10003aaa4: f9400023    	ldr	x3, [x1]
10003aaa8: f9400420    	ldr	x0, [x1, #8]
10003aaac: f9400824    	ldr	x4, [x1, #16]
10003aab0: f9400c27    	ldr	x7, [x1, #24]
10003aab4: f9401428    	ldr	x8, [x1, #40]
10003aab8: f9401821    	ldr	x1, [x1, #48]
10003aabc: f10000ff    	cmp	x7, #0
10003aac0: 540000c0    	b.eq	0x10003aad8 <_mech_compact_numeric_5+0x58>
10003aac4: f10004ff    	cmp	x7, #1
10003aac8: 54002da0    	b.eq	0x10003b07c <_mech_compact_numeric_5+0x5fc>
10003aacc: f10008ff    	cmp	x7, #2
10003aad0: 540055c1    	b.ne	0x10003b588 <_mech_compact_numeric_5+0xb08>
10003aad4: 14000003    	b	0x10003aae0 <_mech_compact_numeric_5+0x60>
10003aad8: f100007f    	cmp	x3, #0
10003aadc: 54000601    	b.ne	0x10003ab9c <_mech_compact_numeric_5+0x11c>
10003aae0: eb00011f    	cmp	x8, x0
10003aae4: 54000100    	b.eq	0x10003ab04 <_mech_compact_numeric_5+0x84>
10003aae8: d2800001    	mov	x1, #0
10003aaec: f861690c    	ldr	x12, [x8, x1]
10003aaf0: f821680c    	str	x12, [x0, x1]
10003aaf4: 91002021    	add	x1, x1, #8
10003aaf8: d283840d    	mov	x13, #7200
10003aafc: eb0d003f    	cmp	x1, x13
10003ab00: 54ffff63    	b.lo	0x10003aaec <_mech_compact_numeric_5+0x6c>
10003ab04: d2800e01    	mov	x1, #112
10003ab08: 4f00e400    	movi.16b	v0, #0
10003ab0c: 6f046411    	mvni.4s	v17, #128, lsl #24
10003ab10: ad404c14    	ldp	q20, q19, [x0]
10003ab14: ad414810    	ldp	q16, q18, [x0, #32]
10003ab18: d1000421    	sub	x1, x1, #1
10003ab1c: 91010000    	add	x0, x0, #64
10003ab20: 4e935a93    	uzp2.4s	v19, v20, v19
10003ab24: 4e311e73    	and.16b	v19, v19, v17
10003ab28: 4e925a10    	uzp2.4s	v16, v16, v18
10003ab2c: 4e311e10    	and.16b	v16, v16, v17
10003ab30: 6eb06670    	umax.4s	v16, v19, v16
10003ab34: 6eb06400    	umax.4s	v0, v0, v16
10003ab38: b5fffec1    	cbnz	x1, 0x10003ab10 <_mech_compact_numeric_5+0x90>
10003ab3c: ad404813    	ldp	q19, q18, [x0]
10003ab40: 4e925a72    	uzp2.4s	v18, v19, v18
10003ab44: 4e311e51    	and.16b	v17, v18, v17
10003ab48: 6eb16411    	umax.4s	v17, v0, v17
10003ab4c: 12b00200    	mov	w0, #2146435071
10003ab50: 4e040c12    	dup.4s	v18, w0
10003ab54: 6eb23631    	cmhi.4s	v17, v17, v18
10003ab58: 6eb1a630    	umaxp.4s	v16, v17, v17
10003ab5c: 4e083e00    	mov.d	x0, v16[0]
10003ab60: f100001f    	cmp	x0, #0
10003ab64: 9a9f07e0    	cset	x0, ne
10003ab68: 53001c00    	uxtb	w0, w0
10003ab6c: 7100001f    	cmp	w0, #0
10003ab70: 540028a1    	b.ne	0x10003b084 <_mech_compact_numeric_5+0x604>
10003ab74: 52926080    	mov	w0, #37636
10003ab78: 72a00020    	movk	w0, #1, lsl #16
10003ab7c: d2801321    	mov	x1, #153
10003ab80: 910183ff    	add	sp, sp, #96
10003ab84: 6cc127e8    	ldp	d8, d9, [sp], #16
10003ab88: 6cc12fea    	ldp	d10, d11, [sp], #16
10003ab8c: 6cc137ec    	ldp	d12, d13, [sp], #16
10003ab90: fc4107ee    	ldr	d14, [sp], #16
10003ab94: a8c17bfd    	ldp	x29, x30, [sp], #16
10003ab98: d65f0fff    	retab
10003ab9c: f100797f    	cmp	x11, #30
10003aba0: 54002721    	b.ne	0x10003b084 <_mech_compact_numeric_5+0x604>
10003aba4: 3cc08101    	ldur	q1, [x8, #8]
10003aba8: 3cc18102    	ldur	q2, [x8, #24]
10003abac: 3cc28103    	ldur	q3, [x8, #40]
10003abb0: 3cc38104    	ldur	q4, [x8, #56]
10003abb4: 3cc48105    	ldur	q5, [x8, #72]
10003abb8: 3cc58106    	ldur	q6, [x8, #88]
10003abbc: 3cc68107    	ldur	q7, [x8, #104]
10003abc0: 3cc78110    	ldur	q16, [x8, #120]
10003abc4: 3cc88111    	ldur	q17, [x8, #136]
10003abc8: 3cc98112    	ldur	q18, [x8, #152]
10003abcc: 3cca8114    	ldur	q20, [x8, #168]
10003abd0: 3ccb8117    	ldur	q23, [x8, #184]
10003abd4: 3ccc8119    	ldur	q25, [x8, #200]
10003abd8: 3ccd811c    	ldur	q28, [x8, #216]
10003abdc: d28001c5    	mov	x5, #14
10003abe0: 9103e086    	add	x6, x4, #248
10003abe4: 9103c107    	add	x7, x8, #240
10003abe8: 91078108    	add	x8, x8, #480
10003abec: d2933341    	mov	x1, #39322
10003abf0: f2b33321    	movk	x1, #39321, lsl #16
10003abf4: f2d33321    	movk	x1, #39321, lsl #32
10003abf8: f2e7f921    	movk	x1, #16329, lsl #48
10003abfc: 4e080c20    	dup.2d	v0, x1
10003ac00: 3cc080ec    	ldur	q12, [x7, #8]
10003ac04: 3dc000fe    	ldr	q30, [x7]
10003ac08: 3dc004fd    	ldr	q29, [x7, #16]
10003ac0c: 3cc0811f    	ldur	q31, [x8, #8]
10003ac10: 4e7ed59e    	fadd.2d	v30, v12, v30
10003ac14: 4e7dd7de    	fadd.2d	v30, v30, v29
10003ac18: 4e7fd7de    	fadd.2d	v30, v30, v31
10003ac1c: 4e61d7de    	fadd.2d	v30, v30, v1
10003ac20: 6e7edc1e    	fmul.2d	v30, v0, v30
10003ac24: 3d8000de    	str	q30, [x6]
10003ac28: 3cc180eb    	ldur	q11, [x7, #24]
10003ac2c: 3dc008fe    	ldr	q30, [x7, #32]
10003ac30: 3cc1811f    	ldur	q31, [x8, #24]
10003ac34: 4e7dd561    	fadd.2d	v1, v11, v29
10003ac38: 4e7ed421    	fadd.2d	v1, v1, v30
10003ac3c: 4e7fd43f    	fadd.2d	v31, v1, v31
10003ac40: 4e62d7ff    	fadd.2d	v31, v31, v2
10003ac44: 6e7fdc1f    	fmul.2d	v31, v0, v31
10003ac48: 3d8004df    	str	q31, [x6, #16]
10003ac4c: 3cc280ea    	ldur	q10, [x7, #40]
10003ac50: 3dc00cff    	ldr	q31, [x7, #48]
10003ac54: 3cc28101    	ldur	q1, [x8, #40]
10003ac58: 4e7ed542    	fadd.2d	v2, v10, v30
10003ac5c: 4e7fd442    	fadd.2d	v2, v2, v31
10003ac60: 4e61d441    	fadd.2d	v1, v2, v1
10003ac64: 4e63d421    	fadd.2d	v1, v1, v3
10003ac68: 6e61dc01    	fmul.2d	v1, v0, v1
10003ac6c: 3d8008c1    	str	q1, [x6, #32]
10003ac70: 3cc380e9    	ldur	q9, [x7, #56]
10003ac74: 3dc010e1    	ldr	q1, [x7, #64]
10003ac78: 3cc38102    	ldur	q2, [x8, #56]
10003ac7c: 4e7fd523    	fadd.2d	v3, v9, v31
10003ac80: 4e61d463    	fadd.2d	v3, v3, v1
10003ac84: 4e62d462    	fadd.2d	v2, v3, v2
10003ac88: 4e64d442    	fadd.2d	v2, v2, v4
10003ac8c: 6e62dc02    	fmul.2d	v2, v0, v2
10003ac90: 3d800cc2    	str	q2, [x6, #48]
10003ac94: 3cc480e8    	ldur	q8, [x7, #72]
10003ac98: 3dc014e2    	ldr	q2, [x7, #80]
10003ac9c: 3cc48103    	ldur	q3, [x8, #72]
10003aca0: 4e61d501    	fadd.2d	v1, v8, v1
10003aca4: 4e62d421    	fadd.2d	v1, v1, v2
10003aca8: 4e63d421    	fadd.2d	v1, v1, v3
10003acac: 4e65d421    	fadd.2d	v1, v1, v5
10003acb0: 6e61dc01    	fmul.2d	v1, v0, v1
10003acb4: 3d8010c1    	str	q1, [x6, #64]
10003acb8: 3cc580ff    	ldur	q31, [x7, #88]
10003acbc: 3dc018e1    	ldr	q1, [x7, #96]
10003acc0: 3cc58103    	ldur	q3, [x8, #88]
10003acc4: 4e62d7e2    	fadd.2d	v2, v31, v2
10003acc8: 4e61d442    	fadd.2d	v2, v2, v1
10003accc: 4e63d442    	fadd.2d	v2, v2, v3
10003acd0: 4e66d442    	fadd.2d	v2, v2, v6
10003acd4: 6e62dc02    	fmul.2d	v2, v0, v2
10003acd8: 3d8014c2    	str	q2, [x6, #80]
10003acdc: 3cc680fe    	ldur	q30, [x7, #104]
10003ace0: 3dc01ce2    	ldr	q2, [x7, #112]
10003ace4: 3cc68103    	ldur	q3, [x8, #104]
10003ace8: 4e61d7c1    	fadd.2d	v1, v30, v1
10003acec: 4e62d421    	fadd.2d	v1, v1, v2
10003acf0: 4e63d421    	fadd.2d	v1, v1, v3
10003acf4: 4e67d421    	fadd.2d	v1, v1, v7
10003acf8: 6e61dc01    	fmul.2d	v1, v0, v1
10003acfc: 3d8018c1    	str	q1, [x6, #96]
10003ad00: 3cc780fd    	ldur	q29, [x7, #120]
10003ad04: 3dc020e1    	ldr	q1, [x7, #128]
10003ad08: 3cc78103    	ldur	q3, [x8, #120]
10003ad0c: 4e62d7a2    	fadd.2d	v2, v29, v2
10003ad10: 4e61d442    	fadd.2d	v2, v2, v1
10003ad14: 4e63d442    	fadd.2d	v2, v2, v3
10003ad18: 4e70d442    	fadd.2d	v2, v2, v16
10003ad1c: 6e62dc02    	fmul.2d	v2, v0, v2
10003ad20: 3d801cc2    	str	q2, [x6, #112]
10003ad24: 3cc880fb    	ldur	q27, [x7, #136]
10003ad28: 3dc024e2    	ldr	q2, [x7, #144]
10003ad2c: 3cc88103    	ldur	q3, [x8, #136]
10003ad30: 4e61d761    	fadd.2d	v1, v27, v1
10003ad34: 4e62d421    	fadd.2d	v1, v1, v2
10003ad38: 4e63d421    	fadd.2d	v1, v1, v3
10003ad3c: 4e71d421    	fadd.2d	v1, v1, v17
10003ad40: 6e61dc01    	fmul.2d	v1, v0, v1
10003ad44: 3d8020c1    	str	q1, [x6, #128]
10003ad48: 3cc980fa    	ldur	q26, [x7, #152]
10003ad4c: 3dc028e1    	ldr	q1, [x7, #160]
10003ad50: 3cc98103    	ldur	q3, [x8, #152]
10003ad54: 4e62d742    	fadd.2d	v2, v26, v2
10003ad58: 4e61d442    	fadd.2d	v2, v2, v1
10003ad5c: 4e63d442    	fadd.2d	v2, v2, v3
10003ad60: 4e72d442    	fadd.2d	v2, v2, v18
10003ad64: 6e62dc02    	fmul.2d	v2, v0, v2
10003ad68: 3d8024c2    	str	q2, [x6, #144]
10003ad6c: 3cca80f8    	ldur	q24, [x7, #168]
10003ad70: 3dc02ce2    	ldr	q2, [x7, #176]
10003ad74: 3cca8103    	ldur	q3, [x8, #168]
10003ad78: 4e61d701    	fadd.2d	v1, v24, v1
10003ad7c: 4e62d421    	fadd.2d	v1, v1, v2
10003ad80: 4e63d421    	fadd.2d	v1, v1, v3
10003ad84: 4e74d421    	fadd.2d	v1, v1, v20
10003ad88: 6e61dc01    	fmul.2d	v1, v0, v1
10003ad8c: 3d8028c1    	str	q1, [x6, #160]
10003ad90: 3ccb80f6    	ldur	q22, [x7, #184]
10003ad94: 3dc030e1    	ldr	q1, [x7, #192]
10003ad98: 3ccb8103    	ldur	q3, [x8, #184]
10003ad9c: 4e62d6c2    	fadd.2d	v2, v22, v2
10003ada0: 4e61d442    	fadd.2d	v2, v2, v1
10003ada4: 4e63d442    	fadd.2d	v2, v2, v3
10003ada8: 4e77d442    	fadd.2d	v2, v2, v23
10003adac: 6e62dc02    	fmul.2d	v2, v0, v2
10003adb0: 3d802cc2    	str	q2, [x6, #176]
10003adb4: 3ccc80f5    	ldur	q21, [x7, #200]
10003adb8: 3dc034e2    	ldr	q2, [x7, #208]
10003adbc: 3ccc8103    	ldur	q3, [x8, #200]
10003adc0: 4e61d6a1    	fadd.2d	v1, v21, v1
10003adc4: 4e62d421    	fadd.2d	v1, v1, v2
10003adc8: 4e63d421    	fadd.2d	v1, v1, v3
10003adcc: 4e79d421    	fadd.2d	v1, v1, v25
10003add0: 6e61dc01    	fmul.2d	v1, v0, v1
10003add4: 3d8030c1    	str	q1, [x6, #192]
10003add8: 3ccd80f3    	ldur	q19, [x7, #216]
10003addc: 3dc038e1    	ldr	q1, [x7, #224]
10003ade0: 3ccd8103    	ldur	q3, [x8, #216]
10003ade4: 4e62d662    	fadd.2d	v2, v19, v2
10003ade8: 4e61d441    	fadd.2d	v1, v2, v1
10003adec: 4e63d421    	fadd.2d	v1, v1, v3
10003adf0: 4e7cd421    	fadd.2d	v1, v1, v28
10003adf4: 6e61dc01    	fmul.2d	v1, v0, v1
10003adf8: 3d8034c1    	str	q1, [x6, #208]
10003adfc: 9103c0c9    	add	x9, x6, #240
10003ae00: 9103c0ea    	add	x10, x7, #240
10003ae04: 3ccf80e1    	ldur	q1, [x7, #248]
10003ae08: 3dc00142    	ldr	q2, [x10]
10003ae0c: 3dc00543    	ldr	q3, [x10, #16]
10003ae10: 3ccf8104    	ldur	q4, [x8, #248]
10003ae14: 4e62d422    	fadd.2d	v2, v1, v2
10003ae18: 4e63d442    	fadd.2d	v2, v2, v3
10003ae1c: 4e64d442    	fadd.2d	v2, v2, v4
10003ae20: 4e6cd442    	fadd.2d	v2, v2, v12
10003ae24: 6e62dc02    	fmul.2d	v2, v0, v2
10003ae28: 3d800122    	str	q2, [x9]
10003ae2c: d2802101    	mov	x1, #264
10003ae30: 3ce168e2    	ldr	q2, [x7, x1]
10003ae34: 3dc00944    	ldr	q4, [x10, #32]
10003ae38: d2802101    	mov	x1, #264
10003ae3c: 3ce16905    	ldr	q5, [x8, x1]
10003ae40: 4e63d443    	fadd.2d	v3, v2, v3
10003ae44: 4e64d463    	fadd.2d	v3, v3, v4
10003ae48: 4e65d463    	fadd.2d	v3, v3, v5
10003ae4c: 4e6bd463    	fadd.2d	v3, v3, v11
10003ae50: 6e63dc03    	fmul.2d	v3, v0, v3
10003ae54: 3d800523    	str	q3, [x9, #16]
10003ae58: d2802301    	mov	x1, #280
10003ae5c: 3ce168e3    	ldr	q3, [x7, x1]
10003ae60: 3dc00d45    	ldr	q5, [x10, #48]
10003ae64: d2802301    	mov	x1, #280
10003ae68: 3ce16906    	ldr	q6, [x8, x1]
10003ae6c: 4e64d464    	fadd.2d	v4, v3, v4
10003ae70: 4e65d484    	fadd.2d	v4, v4, v5
10003ae74: 4e66d484    	fadd.2d	v4, v4, v6
10003ae78: 4e6ad484    	fadd.2d	v4, v4, v10
10003ae7c: 6e64dc04    	fmul.2d	v4, v0, v4
10003ae80: 3d800924    	str	q4, [x9, #32]
10003ae84: d2802501    	mov	x1, #296
10003ae88: 3ce168e4    	ldr	q4, [x7, x1]
10003ae8c: 3dc01146    	ldr	q6, [x10, #64]
10003ae90: d2802501    	mov	x1, #296
10003ae94: 3ce16907    	ldr	q7, [x8, x1]
10003ae98: 4e65d485    	fadd.2d	v5, v4, v5
10003ae9c: 4e66d4a5    	fadd.2d	v5, v5, v6
10003aea0: 4e67d4a5    	fadd.2d	v5, v5, v7
10003aea4: 4e69d4a5    	fadd.2d	v5, v5, v9
10003aea8: 6e65dc05    	fmul.2d	v5, v0, v5
10003aeac: 3d800d25    	str	q5, [x9, #48]
10003aeb0: d2802701    	mov	x1, #312
10003aeb4: 3ce168e5    	ldr	q5, [x7, x1]
10003aeb8: 3dc01547    	ldr	q7, [x10, #80]
10003aebc: d2802701    	mov	x1, #312
10003aec0: 3ce16910    	ldr	q16, [x8, x1]
10003aec4: 4e66d4a6    	fadd.2d	v6, v5, v6
10003aec8: 4e67d4c6    	fadd.2d	v6, v6, v7
10003aecc: 4e70d4c6    	fadd.2d	v6, v6, v16
10003aed0: 4e68d4c6    	fadd.2d	v6, v6, v8
10003aed4: 6e66dc06    	fmul.2d	v6, v0, v6
10003aed8: 3d801126    	str	q6, [x9, #64]
10003aedc: d2802901    	mov	x1, #328
10003aee0: 3ce168e6    	ldr	q6, [x7, x1]
10003aee4: 3dc01950    	ldr	q16, [x10, #96]
10003aee8: d2802901    	mov	x1, #328
10003aeec: 3ce16911    	ldr	q17, [x8, x1]
10003aef0: 4e67d4c7    	fadd.2d	v7, v6, v7
10003aef4: 4e70d4e7    	fadd.2d	v7, v7, v16
10003aef8: 4e71d4e7    	fadd.2d	v7, v7, v17
10003aefc: 4e7fd4e7    	fadd.2d	v7, v7, v31
10003af00: 6e67dc07    	fmul.2d	v7, v0, v7
10003af04: 3d801527    	str	q7, [x9, #80]
10003af08: d2802b01    	mov	x1, #344
10003af0c: 3ce168e7    	ldr	q7, [x7, x1]
10003af10: 3dc01d51    	ldr	q17, [x10, #112]
10003af14: d2802b01    	mov	x1, #344
10003af18: 3ce16912    	ldr	q18, [x8, x1]
10003af1c: 4e70d4f0    	fadd.2d	v16, v7, v16
10003af20: 4e71d610    	fadd.2d	v16, v16, v17
10003af24: 4e72d610    	fadd.2d	v16, v16, v18
10003af28: 4e7ed610    	fadd.2d	v16, v16, v30
10003af2c: 6e70dc10    	fmul.2d	v16, v0, v16
10003af30: 3d801930    	str	q16, [x9, #96]
10003af34: d2802d01    	mov	x1, #360
10003af38: 3ce168f0    	ldr	q16, [x7, x1]
10003af3c: 3dc02152    	ldr	q18, [x10, #128]
10003af40: d2802d01    	mov	x1, #360
10003af44: 3ce16914    	ldr	q20, [x8, x1]
10003af48: 4e71d611    	fadd.2d	v17, v16, v17
10003af4c: 4e72d631    	fadd.2d	v17, v17, v18
10003af50: 4e74d631    	fadd.2d	v17, v17, v20
10003af54: 4e7dd631    	fadd.2d	v17, v17, v29
10003af58: 6e71dc11    	fmul.2d	v17, v0, v17
10003af5c: 3d801d31    	str	q17, [x9, #112]
10003af60: d2802f01    	mov	x1, #376
10003af64: 3ce168f1    	ldr	q17, [x7, x1]
10003af68: 3dc02554    	ldr	q20, [x10, #144]
10003af6c: d2802f01    	mov	x1, #376
10003af70: 3ce16917    	ldr	q23, [x8, x1]
10003af74: 4e72d632    	fadd.2d	v18, v17, v18
10003af78: 4e74d652    	fadd.2d	v18, v18, v20
10003af7c: 4e77d652    	fadd.2d	v18, v18, v23
10003af80: 4e7bd652    	fadd.2d	v18, v18, v27
10003af84: 6e72dc12    	fmul.2d	v18, v0, v18
10003af88: 3d802132    	str	q18, [x9, #128]
10003af8c: d2803101    	mov	x1, #392
10003af90: 3ce168f2    	ldr	q18, [x7, x1]
10003af94: 3dc02957    	ldr	q23, [x10, #160]
10003af98: d2803101    	mov	x1, #392
10003af9c: 3ce16919    	ldr	q25, [x8, x1]
10003afa0: 4e74d654    	fadd.2d	v20, v18, v20
10003afa4: 4e77d694    	fadd.2d	v20, v20, v23
10003afa8: 4e79d694    	fadd.2d	v20, v20, v25
10003afac: 4e7ad694    	fadd.2d	v20, v20, v26
10003afb0: 6e74dc14    	fmul.2d	v20, v0, v20
10003afb4: 3d802534    	str	q20, [x9, #144]
10003afb8: d2803301    	mov	x1, #408
10003afbc: 3ce168f4    	ldr	q20, [x7, x1]
10003afc0: 3dc02d59    	ldr	q25, [x10, #176]
10003afc4: d2803301    	mov	x1, #408
10003afc8: 3ce1691a    	ldr	q26, [x8, x1]
10003afcc: 4e77d697    	fadd.2d	v23, v20, v23
10003afd0: 4e79d6f7    	fadd.2d	v23, v23, v25
10003afd4: 4e7ad6f7    	fadd.2d	v23, v23, v26
10003afd8: 4e78d6f7    	fadd.2d	v23, v23, v24
10003afdc: 6e77dc17    	fmul.2d	v23, v0, v23
10003afe0: 3d802937    	str	q23, [x9, #160]
10003afe4: d2803501    	mov	x1, #424
10003afe8: 3ce168f7    	ldr	q23, [x7, x1]
10003afec: 3dc03158    	ldr	q24, [x10, #192]
10003aff0: d2803501    	mov	x1, #424
10003aff4: 3ce1691a    	ldr	q26, [x8, x1]
10003aff8: 4e79d6f9    	fadd.2d	v25, v23, v25
10003affc: 4e78d739    	fadd.2d	v25, v25, v24
10003b000: 4e7ad739    	fadd.2d	v25, v25, v26
10003b004: 4e76d736    	fadd.2d	v22, v25, v22
10003b008: 6e76dc16    	fmul.2d	v22, v0, v22
10003b00c: 3d802d36    	str	q22, [x9, #176]
10003b010: d2803701    	mov	x1, #440
10003b014: 3ce168f9    	ldr	q25, [x7, x1]
10003b018: 3dc03556    	ldr	q22, [x10, #208]
10003b01c: d2803701    	mov	x1, #440
10003b020: 3ce1691a    	ldr	q26, [x8, x1]
10003b024: 4e78d738    	fadd.2d	v24, v25, v24
10003b028: 4e76d718    	fadd.2d	v24, v24, v22
10003b02c: 4e7ad718    	fadd.2d	v24, v24, v26
10003b030: 4e75d715    	fadd.2d	v21, v24, v21
10003b034: 6e75dc15    	fmul.2d	v21, v0, v21
10003b038: 3d803135    	str	q21, [x9, #192]
10003b03c: d2803901    	mov	x1, #456
10003b040: 3ce168fc    	ldr	q28, [x7, x1]
10003b044: 3dc03955    	ldr	q21, [x10, #224]
10003b048: d2803901    	mov	x1, #456
10003b04c: 3ce16918    	ldr	q24, [x8, x1]
10003b050: 4e76d796    	fadd.2d	v22, v28, v22
10003b054: 4e75d6d5    	fadd.2d	v21, v22, v21
10003b058: 4e78d6b5    	fadd.2d	v21, v21, v24
10003b05c: 4e73d6b3    	fadd.2d	v19, v21, v19
10003b060: 6e73dc13    	fmul.2d	v19, v0, v19
10003b064: 3d803533    	str	q19, [x9, #208]
10003b068: d10004a5    	sub	x5, x5, #1
10003b06c: 910780c6    	add	x6, x6, #480
10003b070: 910780e7    	add	x7, x7, #480
10003b074: 91078108    	add	x8, x8, #480
10003b078: b5ffdc45    	cbnz	x5, 0x10003ac00 <_mech_compact_numeric_5+0x180>
10003b07c: f100797f    	cmp	x11, #30
10003b080: 540000c0    	b.eq	0x10003b098 <_mech_compact_numeric_5+0x618>
10003b084: d28000a5    	mov	x5, #5
10003b088: f9000045    	str	x5, [x2]
10003b08c: 52926060    	mov	w0, #37635
10003b090: 72a00020    	movk	w0, #1, lsl #16
10003b094: 14000144    	b	0x10003b5a4 <_mech_compact_numeric_5+0xb24>
10003b098: 3cc08092    	ldur	q18, [x4, #8]
10003b09c: 3cc18094    	ldur	q20, [x4, #24]
10003b0a0: 3cc28096    	ldur	q22, [x4, #40]
10003b0a4: 3cc38098    	ldur	q24, [x4, #56]
10003b0a8: 3cc4809a    	ldur	q26, [x4, #72]
10003b0ac: 3cc5809c    	ldur	q28, [x4, #88]
10003b0b0: 3cc6809e    	ldur	q30, [x4, #104]
10003b0b4: 3cc78080    	ldur	q0, [x4, #120]
10003b0b8: 3cc88081    	ldur	q1, [x4, #136]
10003b0bc: 3cc98082    	ldur	q2, [x4, #152]
10003b0c0: 3cca8083    	ldur	q3, [x4, #168]
10003b0c4: 3ccb8084    	ldur	q4, [x4, #184]
10003b0c8: 3ccc8085    	ldur	q5, [x4, #200]
10003b0cc: 3ccd8086    	ldur	q6, [x4, #216]
10003b0d0: d28001c5    	mov	x5, #14
10003b0d4: 9103e006    	add	x6, x0, #248
10003b0d8: 9103c087    	add	x7, x4, #240
10003b0dc: 91078088    	add	x8, x4, #480
10003b0e0: d2933349    	mov	x9, #39322
10003b0e4: f2b33329    	movk	x9, #39321, lsl #16
10003b0e8: f2d33329    	movk	x9, #39321, lsl #32
10003b0ec: f2e7f929    	movk	x9, #16329, lsl #48
10003b0f0: 4e080d30    	dup.2d	v16, x9
10003b0f4: 3cc080ea    	ldur	q10, [x7, #8]
10003b0f8: 3dc000f3    	ldr	q19, [x7]
10003b0fc: 3dc004f1    	ldr	q17, [x7, #16]
10003b100: 3cc08115    	ldur	q21, [x8, #8]
10003b104: 4e73d553    	fadd.2d	v19, v10, v19
10003b108: 4e71d673    	fadd.2d	v19, v19, v17
10003b10c: 4e75d673    	fadd.2d	v19, v19, v21
10003b110: 4e72d672    	fadd.2d	v18, v19, v18
10003b114: 6e72de12    	fmul.2d	v18, v16, v18
10003b118: 3d8000d2    	str	q18, [x6]
10003b11c: 3cc180eb    	ldur	q11, [x7, #24]
10003b120: 3dc008f2    	ldr	q18, [x7, #32]
10003b124: 3cc18113    	ldur	q19, [x8, #24]
10003b128: 4e71d571    	fadd.2d	v17, v11, v17
10003b12c: 4e72d631    	fadd.2d	v17, v17, v18
10003b130: 4e73d631    	fadd.2d	v17, v17, v19
10003b134: 4e74d631    	fadd.2d	v17, v17, v20
10003b138: 6e71de11    	fmul.2d	v17, v16, v17
10003b13c: 3d8004d1    	str	q17, [x6, #16]
10003b140: 3cc280ec    	ldur	q12, [x7, #40]
10003b144: 3dc00cf1    	ldr	q17, [x7, #48]
10003b148: 3cc28113    	ldur	q19, [x8, #40]
10003b14c: 4e72d592    	fadd.2d	v18, v12, v18
10003b150: 4e71d652    	fadd.2d	v18, v18, v17
10003b154: 4e73d652    	fadd.2d	v18, v18, v19
10003b158: 4e76d652    	fadd.2d	v18, v18, v22
10003b15c: 6e72de12    	fmul.2d	v18, v16, v18
10003b160: 3d8008d2    	str	q18, [x6, #32]
10003b164: 3cc380ed    	ldur	q13, [x7, #56]
10003b168: 3dc010f2    	ldr	q18, [x7, #64]
10003b16c: 3cc38113    	ldur	q19, [x8, #56]
10003b170: 4e71d5b1    	fadd.2d	v17, v13, v17
10003b174: 4e72d631    	fadd.2d	v17, v17, v18
10003b178: 4e73d631    	fadd.2d	v17, v17, v19
10003b17c: 4e78d631    	fadd.2d	v17, v17, v24
10003b180: 6e71de11    	fmul.2d	v17, v16, v17
10003b184: 3d800cd1    	str	q17, [x6, #48]
10003b188: 3cc480ee    	ldur	q14, [x7, #72]
10003b18c: 3dc014f1    	ldr	q17, [x7, #80]
10003b190: 3cc48113    	ldur	q19, [x8, #72]
10003b194: 4e72d5d2    	fadd.2d	v18, v14, v18
10003b198: 4e71d652    	fadd.2d	v18, v18, v17
10003b19c: 4e73d652    	fadd.2d	v18, v18, v19
10003b1a0: 4e7ad652    	fadd.2d	v18, v18, v26
10003b1a4: 6e72de12    	fmul.2d	v18, v16, v18
10003b1a8: 3d8010d2    	str	q18, [x6, #64]
10003b1ac: 3cc580e7    	ldur	q7, [x7, #88]
10003b1b0: 3dc018f2    	ldr	q18, [x7, #96]
10003b1b4: 3cc58113    	ldur	q19, [x8, #88]
10003b1b8: 4e71d4f1    	fadd.2d	v17, v7, v17
10003b1bc: 4e72d631    	fadd.2d	v17, v17, v18
10003b1c0: 4e73d631    	fadd.2d	v17, v17, v19
10003b1c4: 4e7cd631    	fadd.2d	v17, v17, v28
10003b1c8: 6e71de11    	fmul.2d	v17, v16, v17
10003b1cc: 3d8014d1    	str	q17, [x6, #80]
10003b1d0: 3cc680ff    	ldur	q31, [x7, #104]
10003b1d4: 3dc01cf3    	ldr	q19, [x7, #112]
10003b1d8: 3cc68111    	ldur	q17, [x8, #104]
10003b1dc: 4e72d7f2    	fadd.2d	v18, v31, v18
10003b1e0: 4e73d652    	fadd.2d	v18, v18, v19
10003b1e4: 4e71d651    	fadd.2d	v17, v18, v17
10003b1e8: 4e7ed631    	fadd.2d	v17, v17, v30
10003b1ec: 6e71de11    	fmul.2d	v17, v16, v17
10003b1f0: 3d8018d1    	str	q17, [x6, #96]
10003b1f4: 3cc780f1    	ldur	q17, [x7, #120]
10003b1f8: 3dc020f2    	ldr	q18, [x7, #128]
10003b1fc: 3cc78114    	ldur	q20, [x8, #120]
10003b200: 4e73d633    	fadd.2d	v19, v17, v19
10003b204: 4e72d673    	fadd.2d	v19, v19, v18
10003b208: 4e74d673    	fadd.2d	v19, v19, v20
10003b20c: 4e60d673    	fadd.2d	v19, v19, v0
10003b210: 6e73de13    	fmul.2d	v19, v16, v19
10003b214: 3d801cd3    	str	q19, [x6, #112]
10003b218: 3cc880fd    	ldur	q29, [x7, #136]
10003b21c: 3dc024f4    	ldr	q20, [x7, #144]
10003b220: 3cc88113    	ldur	q19, [x8, #136]
10003b224: 4e72d7b2    	fadd.2d	v18, v29, v18
10003b228: 4e74d652    	fadd.2d	v18, v18, v20
10003b22c: 4e73d652    	fadd.2d	v18, v18, v19
10003b230: 4e61d652    	fadd.2d	v18, v18, v1
10003b234: 6e72de12    	fmul.2d	v18, v16, v18
10003b238: 3d8020d2    	str	q18, [x6, #128]
10003b23c: 3cc980f3    	ldur	q19, [x7, #152]
10003b240: 3dc028f5    	ldr	q21, [x7, #160]
10003b244: 3cc98116    	ldur	q22, [x8, #152]
10003b248: 4e74d674    	fadd.2d	v20, v19, v20
10003b24c: 4e75d694    	fadd.2d	v20, v20, v21
10003b250: 4e76d694    	fadd.2d	v20, v20, v22
10003b254: 4e62d694    	fadd.2d	v20, v20, v2
10003b258: 6e74de14    	fmul.2d	v20, v16, v20
10003b25c: 3d8024d4    	str	q20, [x6, #144]
10003b260: 3cca80fb    	ldur	q27, [x7, #168]
10003b264: 3dc02cf4    	ldr	q20, [x7, #176]
10003b268: 3cca8116    	ldur	q22, [x8, #168]
10003b26c: 4e75d775    	fadd.2d	v21, v27, v21
10003b270: 4e74d6b5    	fadd.2d	v21, v21, v20
10003b274: 4e76d6b5    	fadd.2d	v21, v21, v22
10003b278: 4e63d6b5    	fadd.2d	v21, v21, v3
10003b27c: 6e75de15    	fmul.2d	v21, v16, v21
10003b280: 3d8028d5    	str	q21, [x6, #160]
10003b284: 3ccb80f5    	ldur	q21, [x7, #184]
10003b288: 3dc030f6    	ldr	q22, [x7, #192]
10003b28c: 3ccb8117    	ldur	q23, [x8, #184]
10003b290: 4e74d6b8    	fadd.2d	v24, v21, v20
10003b294: 4e76d718    	fadd.2d	v24, v24, v22
10003b298: 4e77d717    	fadd.2d	v23, v24, v23
10003b29c: 4e64d6f7    	fadd.2d	v23, v23, v4
10003b2a0: 6e77de17    	fmul.2d	v23, v16, v23
10003b2a4: 3d802cd7    	str	q23, [x6, #176]
10003b2a8: 3ccc80f9    	ldur	q25, [x7, #200]
10003b2ac: 3dc034f8    	ldr	q24, [x7, #208]
10003b2b0: 3ccc8117    	ldur	q23, [x8, #200]
10003b2b4: 4e76d736    	fadd.2d	v22, v25, v22
10003b2b8: 4e78d6d6    	fadd.2d	v22, v22, v24
10003b2bc: 4e77d6d6    	fadd.2d	v22, v22, v23
10003b2c0: 4e65d6d6    	fadd.2d	v22, v22, v5
10003b2c4: 6e76de16    	fmul.2d	v22, v16, v22
10003b2c8: 3d8030d6    	str	q22, [x6, #192]
10003b2cc: 3ccd80f7    	ldur	q23, [x7, #216]
10003b2d0: 3dc038fa    	ldr	q26, [x7, #224]
10003b2d4: 3ccd811c    	ldur	q28, [x8, #216]
10003b2d8: 4e78d6f8    	fadd.2d	v24, v23, v24
10003b2dc: 4e7ad718    	fadd.2d	v24, v24, v26
10003b2e0: 4e7cd718    	fadd.2d	v24, v24, v28
10003b2e4: 4e66d718    	fadd.2d	v24, v24, v6
10003b2e8: 6e78de18    	fmul.2d	v24, v16, v24
10003b2ec: 3d8034d8    	str	q24, [x6, #208]
10003b2f0: 9103c0c9    	add	x9, x6, #240
10003b2f4: 9103c0ea    	add	x10, x7, #240
10003b2f8: 3ccf80f2    	ldur	q18, [x7, #248]
10003b2fc: 3dc0015a    	ldr	q26, [x10]
10003b300: 3dc00558    	ldr	q24, [x10, #16]
10003b304: 3ccf811c    	ldur	q28, [x8, #248]
10003b308: 4e7ad65a    	fadd.2d	v26, v18, v26
10003b30c: 4e78d75a    	fadd.2d	v26, v26, v24
10003b310: 4e7cd75a    	fadd.2d	v26, v26, v28
10003b314: 4e6ad75a    	fadd.2d	v26, v26, v10
10003b318: 6e7ade1a    	fmul.2d	v26, v16, v26
10003b31c: 3d80013a    	str	q26, [x9]
10003b320: d2802101    	mov	x1, #264
10003b324: 3ce168f4    	ldr	q20, [x7, x1]
10003b328: 3dc0095a    	ldr	q26, [x10, #32]
10003b32c: d2802101    	mov	x1, #264
10003b330: 3ce1691c    	ldr	q28, [x8, x1]
10003b334: 4e78d69e    	fadd.2d	v30, v20, v24
10003b338: 4e7ad7de    	fadd.2d	v30, v30, v26
10003b33c: 4e7cd7dc    	fadd.2d	v28, v30, v28
10003b340: 4e6bd79c    	fadd.2d	v28, v28, v11
10003b344: 6e7cde1c    	fmul.2d	v28, v16, v28
10003b348: 3d80053c    	str	q28, [x9, #16]
10003b34c: d2802301    	mov	x1, #280
10003b350: 3ce168f6    	ldr	q22, [x7, x1]
10003b354: 3dc00d5c    	ldr	q28, [x10, #48]
10003b358: d2802301    	mov	x1, #280
10003b35c: 3ce1691e    	ldr	q30, [x8, x1]
10003b360: 4e7ad6da    	fadd.2d	v26, v22, v26
10003b364: 4e7cd75a    	fadd.2d	v26, v26, v28
10003b368: 4e7ed75a    	fadd.2d	v26, v26, v30
10003b36c: 4e6cd75a    	fadd.2d	v26, v26, v12
10003b370: 6e7ade1a    	fmul.2d	v26, v16, v26
10003b374: 3d80093a    	str	q26, [x9, #32]
10003b378: d2802501    	mov	x1, #296
10003b37c: 3ce168f8    	ldr	q24, [x7, x1]
10003b380: 3dc0115e    	ldr	q30, [x10, #64]
10003b384: d2802501    	mov	x1, #296
10003b388: 3ce16900    	ldr	q0, [x8, x1]
10003b38c: 4e7cd71c    	fadd.2d	v28, v24, v28
10003b390: 4e7ed79c    	fadd.2d	v28, v28, v30
10003b394: 4e60d79c    	fadd.2d	v28, v28, v0
10003b398: 4e6dd79c    	fadd.2d	v28, v28, v13
10003b39c: 6e7cde1c    	fmul.2d	v28, v16, v28
10003b3a0: 3d800d3c    	str	q28, [x9, #48]
10003b3a4: d2802701    	mov	x1, #312
10003b3a8: 3ce168fa    	ldr	q26, [x7, x1]
10003b3ac: 3dc01540    	ldr	q0, [x10, #80]
10003b3b0: d2802701    	mov	x1, #312
10003b3b4: 3ce16901    	ldr	q1, [x8, x1]
10003b3b8: 4e7ed75c    	fadd.2d	v28, v26, v30
10003b3bc: 4e60d79c    	fadd.2d	v28, v28, v0
10003b3c0: 4e61d79c    	fadd.2d	v28, v28, v1
10003b3c4: 4e6ed79c    	fadd.2d	v28, v28, v14
10003b3c8: 6e7cde1c    	fmul.2d	v28, v16, v28
10003b3cc: 3d80113c    	str	q28, [x9, #64]
10003b3d0: d2802901    	mov	x1, #328
10003b3d4: 3ce168fc    	ldr	q28, [x7, x1]
10003b3d8: 3dc01941    	ldr	q1, [x10, #96]
10003b3dc: d2802901    	mov	x1, #328
10003b3e0: 3ce1691e    	ldr	q30, [x8, x1]
10003b3e4: 4e60d780    	fadd.2d	v0, v28, v0
10003b3e8: 4e61d400    	fadd.2d	v0, v0, v1
10003b3ec: 4e7ed41e    	fadd.2d	v30, v0, v30
10003b3f0: 4e67d7de    	fadd.2d	v30, v30, v7
10003b3f4: 6e7ede1e    	fmul.2d	v30, v16, v30
10003b3f8: 3d80153e    	str	q30, [x9, #80]
10003b3fc: d2802b01    	mov	x1, #344
10003b400: 3ce168fe    	ldr	q30, [x7, x1]
10003b404: 3dc01d42    	ldr	q2, [x10, #112]
10003b408: d2802b01    	mov	x1, #344
10003b40c: 3ce16900    	ldr	q0, [x8, x1]
10003b410: 4e61d7c1    	fadd.2d	v1, v30, v1
10003b414: 4e62d421    	fadd.2d	v1, v1, v2
10003b418: 4e60d420    	fadd.2d	v0, v1, v0
10003b41c: 4e7fd41f    	fadd.2d	v31, v0, v31
10003b420: 6e7fde1f    	fmul.2d	v31, v16, v31
10003b424: 3d80193f    	str	q31, [x9, #96]
10003b428: d2802d01    	mov	x1, #360
10003b42c: 3ce168e0    	ldr	q0, [x7, x1]
10003b430: 3dc0215f    	ldr	q31, [x10, #128]
10003b434: d2802d01    	mov	x1, #360
10003b438: 3ce16901    	ldr	q1, [x8, x1]
10003b43c: 4e62d402    	fadd.2d	v2, v0, v2
10003b440: 4e7fd442    	fadd.2d	v2, v2, v31
10003b444: 4e61d441    	fadd.2d	v1, v2, v1
10003b448: 4e71d421    	fadd.2d	v1, v1, v17
10003b44c: 6e61de01    	fmul.2d	v1, v16, v1
10003b450: 3d801d21    	str	q1, [x9, #112]
10003b454: d2802f01    	mov	x1, #376
10003b458: 3ce168e1    	ldr	q1, [x7, x1]
10003b45c: 3dc02543    	ldr	q3, [x10, #144]
10003b460: d2802f01    	mov	x1, #376
10003b464: 3ce16902    	ldr	q2, [x8, x1]
10003b468: 4e7fd424    	fadd.2d	v4, v1, v31
10003b46c: 4e63d484    	fadd.2d	v4, v4, v3
10003b470: 4e62d482    	fadd.2d	v2, v4, v2
10003b474: 4e7dd442    	fadd.2d	v2, v2, v29
10003b478: 6e62de02    	fmul.2d	v2, v16, v2
10003b47c: 3d802122    	str	q2, [x9, #128]
10003b480: d2803101    	mov	x1, #392
10003b484: 3ce168e2    	ldr	q2, [x7, x1]
10003b488: 3dc02944    	ldr	q4, [x10, #160]
10003b48c: d2803101    	mov	x1, #392
10003b490: 3ce16905    	ldr	q5, [x8, x1]
10003b494: 4e63d443    	fadd.2d	v3, v2, v3
10003b498: 4e64d463    	fadd.2d	v3, v3, v4
10003b49c: 4e65d463    	fadd.2d	v3, v3, v5
10003b4a0: 4e73d463    	fadd.2d	v3, v3, v19
10003b4a4: 6e63de03    	fmul.2d	v3, v16, v3
10003b4a8: 3d802523    	str	q3, [x9, #144]
10003b4ac: d2803301    	mov	x1, #408
10003b4b0: 3ce168e3    	ldr	q3, [x7, x1]
10003b4b4: 3dc02d45    	ldr	q5, [x10, #176]
10003b4b8: d2803301    	mov	x1, #408
10003b4bc: 3ce16906    	ldr	q6, [x8, x1]
10003b4c0: 4e64d464    	fadd.2d	v4, v3, v4
10003b4c4: 4e65d484    	fadd.2d	v4, v4, v5
10003b4c8: 4e66d484    	fadd.2d	v4, v4, v6
10003b4cc: 4e7bd484    	fadd.2d	v4, v4, v27
10003b4d0: 6e64de04    	fmul.2d	v4, v16, v4
10003b4d4: 3d802924    	str	q4, [x9, #160]
10003b4d8: d2803501    	mov	x1, #424
10003b4dc: 3ce168e4    	ldr	q4, [x7, x1]
10003b4e0: 3dc03146    	ldr	q6, [x10, #192]
10003b4e4: d2803501    	mov	x1, #424
10003b4e8: 3ce16907    	ldr	q7, [x8, x1]
10003b4ec: 4e65d485    	fadd.2d	v5, v4, v5
10003b4f0: 4e66d4a5    	fadd.2d	v5, v5, v6
10003b4f4: 4e67d4a5    	fadd.2d	v5, v5, v7
10003b4f8: 4e75d4a5    	fadd.2d	v5, v5, v21
10003b4fc: 6e65de05    	fmul.2d	v5, v16, v5
10003b500: 3d802d25    	str	q5, [x9, #176]
10003b504: d2803701    	mov	x1, #440
10003b508: 3ce168e5    	ldr	q5, [x7, x1]
10003b50c: 3dc03547    	ldr	q7, [x10, #208]
10003b510: d2803701    	mov	x1, #440
10003b514: 3ce16911    	ldr	q17, [x8, x1]
10003b518: 4e66d4a6    	fadd.2d	v6, v5, v6
10003b51c: 4e67d4c6    	fadd.2d	v6, v6, v7
10003b520: 4e71d4c6    	fadd.2d	v6, v6, v17
10003b524: 4e79d4c6    	fadd.2d	v6, v6, v25
10003b528: 6e66de06    	fmul.2d	v6, v16, v6
10003b52c: 3d803126    	str	q6, [x9, #192]
10003b530: d2803901    	mov	x1, #456
10003b534: 3ce168e6    	ldr	q6, [x7, x1]
10003b538: 3dc03951    	ldr	q17, [x10, #224]
10003b53c: d2803901    	mov	x1, #456
10003b540: 3ce16913    	ldr	q19, [x8, x1]
10003b544: 4e67d4c7    	fadd.2d	v7, v6, v7
10003b548: 4e71d4e7    	fadd.2d	v7, v7, v17
10003b54c: 4e73d4e7    	fadd.2d	v7, v7, v19
10003b550: 4e77d4e7    	fadd.2d	v7, v7, v23
10003b554: 6e67de07    	fmul.2d	v7, v16, v7
10003b558: 3d803527    	str	q7, [x9, #208]
10003b55c: d10004a5    	sub	x5, x5, #1
10003b560: 910780c6    	add	x6, x6, #480
10003b564: 910780e7    	add	x7, x7, #480
10003b568: 91078108    	add	x8, x8, #480
10003b56c: b5ffdc45    	cbnz	x5, 0x10003b0f4 <_mech_compact_numeric_5+0x674>
10003b570: f100007f    	cmp	x3, #0
10003b574: 54000120    	b.eq	0x10003b598 <_mech_compact_numeric_5+0xb18>
10003b578: d2800007    	mov	x7, #0
10003b57c: d1000463    	sub	x3, x3, #1
10003b580: aa0003e8    	mov	x8, x0
10003b584: 17fffd4e    	b	0x10003aabc <_mech_compact_numeric_5+0x3c>
10003b588: d2801260    	mov	x0, #147
10003b58c: f9000040    	str	x0, [x2]
10003b590: d2800080    	mov	x0, #4
10003b594: 14000004    	b	0x10003b5a4 <_mech_compact_numeric_5+0xb24>
10003b598: d28011e0    	mov	x0, #143
10003b59c: f9000040    	str	x0, [x2]
10003b5a0: d2800020    	mov	x0, #1
10003b5a4: f9400041    	ldr	x1, [x2]
10003b5a8: 910183ff    	add	sp, sp, #96
10003b5ac: 6cc127e8    	ldp	d8, d9, [sp], #16
10003b5b0: 6cc12fea    	ldp	d10, d11, [sp], #16
10003b5b4: 6cc137ec    	ldp	d12, d13, [sp], #16
10003b5b8: fc4107ee    	ldr	d14, [sp], #16
10003b5bc: a8c17bfd    	ldp	x29, x30, [sp], #16
10003b5c0: d65f0fff    	retab
		...
