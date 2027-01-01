
/private/tmp/mech-polybench-goal/layout-and-row-groups/all-entry/jacobi-2d/original/worker:	file format mach-o arm64

Disassembly of section __TEXT,__text:

000000010003aa80 <_mech_compact_numeric_5>:
10003aa80: d503237f    	pacibsp
10003aa84: a9bf7bfd    	stp	x29, x30, [sp, #-16]!
10003aa88: 910003fd    	mov	x29, sp
10003aa8c: fc1f0fec    	str	d12, [sp, #-16]!
10003aa90: 6dbf2fea    	stp	d10, d11, [sp, #-16]!
10003aa94: 6dbf27e8    	stp	d8, d9, [sp, #-16]!
10003aa98: d10183ff    	sub	sp, sp, #96
10003aa9c: f9401029    	ldr	x9, [x1, #32]
10003aaa0: f9400023    	ldr	x3, [x1]
10003aaa4: f9400420    	ldr	x0, [x1, #8]
10003aaa8: f9400824    	ldr	x4, [x1, #16]
10003aaac: f9400c27    	ldr	x7, [x1, #24]
10003aab0: f9401428    	ldr	x8, [x1, #40]
10003aab4: f9401821    	ldr	x1, [x1, #48]
10003aab8: f10000ff    	cmp	x7, #0
10003aabc: 540000c0    	b.eq	0x10003aad4 <_mech_compact_numeric_5+0x54>
10003aac0: f10004ff    	cmp	x7, #1
10003aac4: 54002d40    	b.eq	0x10003b06c <_mech_compact_numeric_5+0x5ec>
10003aac8: f10008ff    	cmp	x7, #2
10003aacc: 54005521    	b.ne	0x10003b570 <_mech_compact_numeric_5+0xaf0>
10003aad0: 14000003    	b	0x10003aadc <_mech_compact_numeric_5+0x5c>
10003aad4: f100007f    	cmp	x3, #0
10003aad8: 540005e1    	b.ne	0x10003ab94 <_mech_compact_numeric_5+0x114>
10003aadc: eb00011f    	cmp	x8, x0
10003aae0: 54000100    	b.eq	0x10003ab00 <_mech_compact_numeric_5+0x80>
10003aae4: d2800001    	mov	x1, #0
10003aae8: f8616909    	ldr	x9, [x8, x1]
10003aaec: f8216809    	str	x9, [x0, x1]
10003aaf0: 91002021    	add	x1, x1, #8
10003aaf4: d2838409    	mov	x9, #7200
10003aaf8: eb09003f    	cmp	x1, x9
10003aafc: 54ffff63    	b.lo	0x10003aae8 <_mech_compact_numeric_5+0x68>
10003ab00: d2800e01    	mov	x1, #112
10003ab04: 4f00e400    	movi.16b	v0, #0
10003ab08: 6f046410    	mvni.4s	v16, #128, lsl #24
10003ab0c: ad404c14    	ldp	q20, q19, [x0]
10003ab10: ad414412    	ldp	q18, q17, [x0, #32]
10003ab14: d1000421    	sub	x1, x1, #1
10003ab18: 91010000    	add	x0, x0, #64
10003ab1c: 4e935a93    	uzp2.4s	v19, v20, v19
10003ab20: 4e301e73    	and.16b	v19, v19, v16
10003ab24: 4e915a51    	uzp2.4s	v17, v18, v17
10003ab28: 4e301e31    	and.16b	v17, v17, v16
10003ab2c: 6eb16671    	umax.4s	v17, v19, v17
10003ab30: 6eb16400    	umax.4s	v0, v0, v17
10003ab34: b5fffec1    	cbnz	x1, 0x10003ab0c <_mech_compact_numeric_5+0x8c>
10003ab38: ad404412    	ldp	q18, q17, [x0]
10003ab3c: 4e915a51    	uzp2.4s	v17, v18, v17
10003ab40: 4e301e30    	and.16b	v16, v17, v16
10003ab44: 6eb06410    	umax.4s	v16, v0, v16
10003ab48: 12b0020c    	mov	w12, #2146435071
10003ab4c: 4e040d91    	dup.4s	v17, w12
10003ab50: 6eb13610    	cmhi.4s	v16, v16, v17
10003ab54: 6eb0a610    	umaxp.4s	v16, v16, v16
10003ab58: 4e083e0d    	mov.d	x13, v16[0]
10003ab5c: f10001bf    	cmp	x13, #0
10003ab60: 9a9f07e0    	cset	x0, ne
10003ab64: 53001c0e    	uxtb	w14, w0
10003ab68: 710001df    	cmp	w14, #0
10003ab6c: 54002841    	b.ne	0x10003b074 <_mech_compact_numeric_5+0x5f4>
10003ab70: 52926080    	mov	w0, #37636
10003ab74: 72a00020    	movk	w0, #1, lsl #16
10003ab78: d2801321    	mov	x1, #153
10003ab7c: 910183ff    	add	sp, sp, #96
10003ab80: 6cc127e8    	ldp	d8, d9, [sp], #16
10003ab84: 6cc12fea    	ldp	d10, d11, [sp], #16
10003ab88: fc4107ec    	ldr	d12, [sp], #16
10003ab8c: a8c17bfd    	ldp	x29, x30, [sp], #16
10003ab90: d65f0fff    	retab
10003ab94: f100793f    	cmp	x9, #30
10003ab98: 540026e1    	b.ne	0x10003b074 <_mech_compact_numeric_5+0x5f4>
10003ab9c: 3cc08100    	ldur	q0, [x8, #8]
10003aba0: 3cc18101    	ldur	q1, [x8, #24]
10003aba4: 3cc28102    	ldur	q2, [x8, #40]
10003aba8: 3cc38103    	ldur	q3, [x8, #56]
10003abac: 3cc48104    	ldur	q4, [x8, #72]
10003abb0: 3cc58105    	ldur	q5, [x8, #88]
10003abb4: 3cc68106    	ldur	q6, [x8, #104]
10003abb8: 3cc78107    	ldur	q7, [x8, #120]
10003abbc: 3cc88110    	ldur	q16, [x8, #136]
10003abc0: 3cc98111    	ldur	q17, [x8, #152]
10003abc4: 3cca8112    	ldur	q18, [x8, #168]
10003abc8: 3ccb8115    	ldur	q21, [x8, #184]
10003abcc: 3ccc8117    	ldur	q23, [x8, #200]
10003abd0: 3ccd811a    	ldur	q26, [x8, #216]
10003abd4: d28001c5    	mov	x5, #14
10003abd8: 9103e086    	add	x6, x4, #248
10003abdc: 9103c107    	add	x7, x8, #240
10003abe0: 91078108    	add	x8, x8, #480
10003abe4: d2933341    	mov	x1, #39322
10003abe8: f2b33321    	movk	x1, #39321, lsl #16
10003abec: f2d33321    	movk	x1, #39321, lsl #32
10003abf0: f2e7f921    	movk	x1, #16329, lsl #48
10003abf4: 4e080c3c    	dup.2d	v28, x1
10003abf8: 3cc080ec    	ldur	q12, [x7, #8]
10003abfc: 3dc000fb    	ldr	q27, [x7]
10003ac00: 3dc004f9    	ldr	q25, [x7, #16]
10003ac04: 3cc0811d    	ldur	q29, [x8, #8]
10003ac08: 4e7bd59b    	fadd.2d	v27, v12, v27
10003ac0c: 4e79d77b    	fadd.2d	v27, v27, v25
10003ac10: 4e7dd77b    	fadd.2d	v27, v27, v29
10003ac14: 4e60d77b    	fadd.2d	v27, v27, v0
10003ac18: 6e7bdf9b    	fmul.2d	v27, v28, v27
10003ac1c: 3d8000db    	str	q27, [x6]
10003ac20: 3cc180eb    	ldur	q11, [x7, #24]
10003ac24: 3dc008fb    	ldr	q27, [x7, #32]
10003ac28: 3cc1811d    	ldur	q29, [x8, #24]
10003ac2c: 4e79d57e    	fadd.2d	v30, v11, v25
10003ac30: 4e7bd7de    	fadd.2d	v30, v30, v27
10003ac34: 4e7dd7dd    	fadd.2d	v29, v30, v29
10003ac38: 4e61d7bd    	fadd.2d	v29, v29, v1
10003ac3c: 6e7ddf9d    	fmul.2d	v29, v28, v29
10003ac40: 3d8004dd    	str	q29, [x6, #16]
10003ac44: 3cc280ea    	ldur	q10, [x7, #40]
10003ac48: 3dc00cfd    	ldr	q29, [x7, #48]
10003ac4c: 3cc2811e    	ldur	q30, [x8, #40]
10003ac50: 4e7bd55b    	fadd.2d	v27, v10, v27
10003ac54: 4e7dd77b    	fadd.2d	v27, v27, v29
10003ac58: 4e7ed77b    	fadd.2d	v27, v27, v30
10003ac5c: 4e62d77b    	fadd.2d	v27, v27, v2
10003ac60: 6e7bdf9b    	fmul.2d	v27, v28, v27
10003ac64: 3d8008db    	str	q27, [x6, #32]
10003ac68: 3cc380e9    	ldur	q9, [x7, #56]
10003ac6c: 3dc010fe    	ldr	q30, [x7, #64]
10003ac70: 3cc3811f    	ldur	q31, [x8, #56]
10003ac74: 4e7dd53d    	fadd.2d	v29, v9, v29
10003ac78: 4e7ed7bd    	fadd.2d	v29, v29, v30
10003ac7c: 4e7fd7bd    	fadd.2d	v29, v29, v31
10003ac80: 4e63d7bd    	fadd.2d	v29, v29, v3
10003ac84: 6e7ddf9d    	fmul.2d	v29, v28, v29
10003ac88: 3d800cdd    	str	q29, [x6, #48]
10003ac8c: 3cc480e8    	ldur	q8, [x7, #72]
10003ac90: 3dc014fd    	ldr	q29, [x7, #80]
10003ac94: 3cc4811f    	ldur	q31, [x8, #72]
10003ac98: 4e7ed51e    	fadd.2d	v30, v8, v30
10003ac9c: 4e7dd7de    	fadd.2d	v30, v30, v29
10003aca0: 4e7fd7de    	fadd.2d	v30, v30, v31
10003aca4: 4e64d7de    	fadd.2d	v30, v30, v4
10003aca8: 6e7edf9e    	fmul.2d	v30, v28, v30
10003acac: 3d8010de    	str	q30, [x6, #64]
10003acb0: 3cc580fe    	ldur	q30, [x7, #88]
10003acb4: 3dc018e0    	ldr	q0, [x7, #96]
10003acb8: 3cc5811f    	ldur	q31, [x8, #88]
10003acbc: 4e7dd7c1    	fadd.2d	v1, v30, v29
10003acc0: 4e60d421    	fadd.2d	v1, v1, v0
10003acc4: 4e7fd43f    	fadd.2d	v31, v1, v31
10003acc8: 4e65d7ff    	fadd.2d	v31, v31, v5
10003accc: 6e7fdf9f    	fmul.2d	v31, v28, v31
10003acd0: 3d8014df    	str	q31, [x6, #80]
10003acd4: 3cc680ff    	ldur	q31, [x7, #104]
10003acd8: 3dc01ce1    	ldr	q1, [x7, #112]
10003acdc: 3cc68102    	ldur	q2, [x8, #104]
10003ace0: 4e60d7e0    	fadd.2d	v0, v31, v0
10003ace4: 4e61d400    	fadd.2d	v0, v0, v1
10003ace8: 4e62d400    	fadd.2d	v0, v0, v2
10003acec: 4e66d400    	fadd.2d	v0, v0, v6
10003acf0: 6e60df80    	fmul.2d	v0, v28, v0
10003acf4: 3d8018c0    	str	q0, [x6, #96]
10003acf8: 3cc780fd    	ldur	q29, [x7, #120]
10003acfc: 3dc020e0    	ldr	q0, [x7, #128]
10003ad00: 3cc78102    	ldur	q2, [x8, #120]
10003ad04: 4e61d7a1    	fadd.2d	v1, v29, v1
10003ad08: 4e60d421    	fadd.2d	v1, v1, v0
10003ad0c: 4e62d421    	fadd.2d	v1, v1, v2
10003ad10: 4e67d421    	fadd.2d	v1, v1, v7
10003ad14: 6e61df81    	fmul.2d	v1, v28, v1
10003ad18: 3d801cc1    	str	q1, [x6, #112]
10003ad1c: 3cc880fb    	ldur	q27, [x7, #136]
10003ad20: 3dc024e1    	ldr	q1, [x7, #144]
10003ad24: 3cc88102    	ldur	q2, [x8, #136]
10003ad28: 4e60d760    	fadd.2d	v0, v27, v0
10003ad2c: 4e61d400    	fadd.2d	v0, v0, v1
10003ad30: 4e62d400    	fadd.2d	v0, v0, v2
10003ad34: 4e70d400    	fadd.2d	v0, v0, v16
10003ad38: 6e60df80    	fmul.2d	v0, v28, v0
10003ad3c: 3d8020c0    	str	q0, [x6, #128]
10003ad40: 3cc980f9    	ldur	q25, [x7, #152]
10003ad44: 3dc028e0    	ldr	q0, [x7, #160]
10003ad48: 3cc98102    	ldur	q2, [x8, #152]
10003ad4c: 4e61d721    	fadd.2d	v1, v25, v1
10003ad50: 4e60d421    	fadd.2d	v1, v1, v0
10003ad54: 4e62d421    	fadd.2d	v1, v1, v2
10003ad58: 4e71d421    	fadd.2d	v1, v1, v17
10003ad5c: 6e61df81    	fmul.2d	v1, v28, v1
10003ad60: 3d8024c1    	str	q1, [x6, #144]
10003ad64: 3cca80f8    	ldur	q24, [x7, #168]
10003ad68: 3dc02ce1    	ldr	q1, [x7, #176]
10003ad6c: 3cca8102    	ldur	q2, [x8, #168]
10003ad70: 4e60d700    	fadd.2d	v0, v24, v0
10003ad74: 4e61d400    	fadd.2d	v0, v0, v1
10003ad78: 4e62d400    	fadd.2d	v0, v0, v2
10003ad7c: 4e72d400    	fadd.2d	v0, v0, v18
10003ad80: 6e60df80    	fmul.2d	v0, v28, v0
10003ad84: 3d8028c0    	str	q0, [x6, #160]
10003ad88: 3ccb80f6    	ldur	q22, [x7, #184]
10003ad8c: 3dc030e0    	ldr	q0, [x7, #192]
10003ad90: 3ccb8102    	ldur	q2, [x8, #184]
10003ad94: 4e61d6c1    	fadd.2d	v1, v22, v1
10003ad98: 4e60d421    	fadd.2d	v1, v1, v0
10003ad9c: 4e62d421    	fadd.2d	v1, v1, v2
10003ada0: 4e75d421    	fadd.2d	v1, v1, v21
10003ada4: 6e61df81    	fmul.2d	v1, v28, v1
10003ada8: 3d802cc1    	str	q1, [x6, #176]
10003adac: 3ccc80f4    	ldur	q20, [x7, #200]
10003adb0: 3dc034e1    	ldr	q1, [x7, #208]
10003adb4: 3ccc8102    	ldur	q2, [x8, #200]
10003adb8: 4e60d680    	fadd.2d	v0, v20, v0
10003adbc: 4e61d400    	fadd.2d	v0, v0, v1
10003adc0: 4e62d400    	fadd.2d	v0, v0, v2
10003adc4: 4e77d400    	fadd.2d	v0, v0, v23
10003adc8: 6e60df80    	fmul.2d	v0, v28, v0
10003adcc: 3d8030c0    	str	q0, [x6, #192]
10003add0: 3ccd80f3    	ldur	q19, [x7, #216]
10003add4: 3dc038e0    	ldr	q0, [x7, #224]
10003add8: 3ccd8102    	ldur	q2, [x8, #216]
10003addc: 4e61d661    	fadd.2d	v1, v19, v1
10003ade0: 4e60d420    	fadd.2d	v0, v1, v0
10003ade4: 4e62d400    	fadd.2d	v0, v0, v2
10003ade8: 4e7ad400    	fadd.2d	v0, v0, v26
10003adec: 6e60df80    	fmul.2d	v0, v28, v0
10003adf0: 3d8034c0    	str	q0, [x6, #208]
10003adf4: 3ccf80e0    	ldur	q0, [x7, #248]
10003adf8: 3dc03ce1    	ldr	q1, [x7, #240]
10003adfc: 3dc040e2    	ldr	q2, [x7, #256]
10003ae00: 3ccf8103    	ldur	q3, [x8, #248]
10003ae04: 4e61d401    	fadd.2d	v1, v0, v1
10003ae08: 4e62d421    	fadd.2d	v1, v1, v2
10003ae0c: 4e63d421    	fadd.2d	v1, v1, v3
10003ae10: 4e6cd421    	fadd.2d	v1, v1, v12
10003ae14: 6e61df81    	fmul.2d	v1, v28, v1
10003ae18: 3d803cc1    	str	q1, [x6, #240]
10003ae1c: d2802101    	mov	x1, #264
10003ae20: 3ce168e1    	ldr	q1, [x7, x1]
10003ae24: 3dc044e3    	ldr	q3, [x7, #272]
10003ae28: d2802101    	mov	x1, #264
10003ae2c: 3ce16904    	ldr	q4, [x8, x1]
10003ae30: 4e62d422    	fadd.2d	v2, v1, v2
10003ae34: 4e63d442    	fadd.2d	v2, v2, v3
10003ae38: 4e64d442    	fadd.2d	v2, v2, v4
10003ae3c: 4e6bd442    	fadd.2d	v2, v2, v11
10003ae40: 6e62df82    	fmul.2d	v2, v28, v2
10003ae44: 3d8040c2    	str	q2, [x6, #256]
10003ae48: d2802301    	mov	x1, #280
10003ae4c: 3ce168e2    	ldr	q2, [x7, x1]
10003ae50: 3dc048e4    	ldr	q4, [x7, #288]
10003ae54: d2802301    	mov	x1, #280
10003ae58: 3ce16905    	ldr	q5, [x8, x1]
10003ae5c: 4e63d443    	fadd.2d	v3, v2, v3
10003ae60: 4e64d463    	fadd.2d	v3, v3, v4
10003ae64: 4e65d463    	fadd.2d	v3, v3, v5
10003ae68: 4e6ad463    	fadd.2d	v3, v3, v10
10003ae6c: 6e63df83    	fmul.2d	v3, v28, v3
10003ae70: 3d8044c3    	str	q3, [x6, #272]
10003ae74: d2802501    	mov	x1, #296
10003ae78: 3ce168e3    	ldr	q3, [x7, x1]
10003ae7c: 3dc04ce5    	ldr	q5, [x7, #304]
10003ae80: d2802501    	mov	x1, #296
10003ae84: 3ce16906    	ldr	q6, [x8, x1]
10003ae88: 4e64d464    	fadd.2d	v4, v3, v4
10003ae8c: 4e65d484    	fadd.2d	v4, v4, v5
10003ae90: 4e66d484    	fadd.2d	v4, v4, v6
10003ae94: 4e69d484    	fadd.2d	v4, v4, v9
10003ae98: 6e64df84    	fmul.2d	v4, v28, v4
10003ae9c: 3d8048c4    	str	q4, [x6, #288]
10003aea0: d2802701    	mov	x1, #312
10003aea4: 3ce168e4    	ldr	q4, [x7, x1]
10003aea8: 3dc050e6    	ldr	q6, [x7, #320]
10003aeac: d2802701    	mov	x1, #312
10003aeb0: 3ce16907    	ldr	q7, [x8, x1]
10003aeb4: 4e65d485    	fadd.2d	v5, v4, v5
10003aeb8: 4e66d4a5    	fadd.2d	v5, v5, v6
10003aebc: 4e67d4a5    	fadd.2d	v5, v5, v7
10003aec0: 4e68d4a5    	fadd.2d	v5, v5, v8
10003aec4: 6e65df85    	fmul.2d	v5, v28, v5
10003aec8: 3d804cc5    	str	q5, [x6, #304]
10003aecc: d2802901    	mov	x1, #328
10003aed0: 3ce168e5    	ldr	q5, [x7, x1]
10003aed4: 3dc054e7    	ldr	q7, [x7, #336]
10003aed8: d2802901    	mov	x1, #328
10003aedc: 3ce16910    	ldr	q16, [x8, x1]
10003aee0: 4e66d4a6    	fadd.2d	v6, v5, v6
10003aee4: 4e67d4c6    	fadd.2d	v6, v6, v7
10003aee8: 4e70d4c6    	fadd.2d	v6, v6, v16
10003aeec: 4e7ed4c6    	fadd.2d	v6, v6, v30
10003aef0: 6e66df86    	fmul.2d	v6, v28, v6
10003aef4: 3d8050c6    	str	q6, [x6, #320]
10003aef8: d2802b01    	mov	x1, #344
10003aefc: 3ce168e6    	ldr	q6, [x7, x1]
10003af00: 3dc058f0    	ldr	q16, [x7, #352]
10003af04: d2802b01    	mov	x1, #344
10003af08: 3ce16911    	ldr	q17, [x8, x1]
10003af0c: 4e67d4c7    	fadd.2d	v7, v6, v7
10003af10: 4e70d4e7    	fadd.2d	v7, v7, v16
10003af14: 4e71d4e7    	fadd.2d	v7, v7, v17
10003af18: 4e7fd4e7    	fadd.2d	v7, v7, v31
10003af1c: 6e67df87    	fmul.2d	v7, v28, v7
10003af20: 3d8054c7    	str	q7, [x6, #336]
10003af24: d2802d01    	mov	x1, #360
10003af28: 3ce168e7    	ldr	q7, [x7, x1]
10003af2c: 3dc05cf1    	ldr	q17, [x7, #368]
10003af30: d2802d01    	mov	x1, #360
10003af34: 3ce16912    	ldr	q18, [x8, x1]
10003af38: 4e70d4f0    	fadd.2d	v16, v7, v16
10003af3c: 4e71d610    	fadd.2d	v16, v16, v17
10003af40: 4e72d610    	fadd.2d	v16, v16, v18
10003af44: 4e7dd610    	fadd.2d	v16, v16, v29
10003af48: 6e70df90    	fmul.2d	v16, v28, v16
10003af4c: 3d8058d0    	str	q16, [x6, #352]
10003af50: d2802f01    	mov	x1, #376
10003af54: 3ce168f0    	ldr	q16, [x7, x1]
10003af58: 3dc060f2    	ldr	q18, [x7, #384]
10003af5c: d2802f01    	mov	x1, #376
10003af60: 3ce16915    	ldr	q21, [x8, x1]
10003af64: 4e71d611    	fadd.2d	v17, v16, v17
10003af68: 4e72d631    	fadd.2d	v17, v17, v18
10003af6c: 4e75d631    	fadd.2d	v17, v17, v21
10003af70: 4e7bd631    	fadd.2d	v17, v17, v27
10003af74: 6e71df91    	fmul.2d	v17, v28, v17
10003af78: 3d805cd1    	str	q17, [x6, #368]
10003af7c: d2803101    	mov	x1, #392
10003af80: 3ce168f1    	ldr	q17, [x7, x1]
10003af84: 3dc064f5    	ldr	q21, [x7, #400]
10003af88: d2803101    	mov	x1, #392
10003af8c: 3ce16917    	ldr	q23, [x8, x1]
10003af90: 4e72d632    	fadd.2d	v18, v17, v18
10003af94: 4e75d652    	fadd.2d	v18, v18, v21
10003af98: 4e77d652    	fadd.2d	v18, v18, v23
10003af9c: 4e79d652    	fadd.2d	v18, v18, v25
10003afa0: 6e72df92    	fmul.2d	v18, v28, v18
10003afa4: 3d8060d2    	str	q18, [x6, #384]
10003afa8: d2803301    	mov	x1, #408
10003afac: 3ce168f2    	ldr	q18, [x7, x1]
10003afb0: 3dc068f7    	ldr	q23, [x7, #416]
10003afb4: d2803301    	mov	x1, #408
10003afb8: 3ce16919    	ldr	q25, [x8, x1]
10003afbc: 4e75d655    	fadd.2d	v21, v18, v21
10003afc0: 4e77d6b5    	fadd.2d	v21, v21, v23
10003afc4: 4e79d6b5    	fadd.2d	v21, v21, v25
10003afc8: 4e78d6b5    	fadd.2d	v21, v21, v24
10003afcc: 6e75df95    	fmul.2d	v21, v28, v21
10003afd0: 3d8064d5    	str	q21, [x6, #400]
10003afd4: d2803501    	mov	x1, #424
10003afd8: 3ce168f5    	ldr	q21, [x7, x1]
10003afdc: 3dc06cf8    	ldr	q24, [x7, #432]
10003afe0: d2803501    	mov	x1, #424
10003afe4: 3ce16919    	ldr	q25, [x8, x1]
10003afe8: 4e77d6b7    	fadd.2d	v23, v21, v23
10003afec: 4e78d6f7    	fadd.2d	v23, v23, v24
10003aff0: 4e79d6f7    	fadd.2d	v23, v23, v25
10003aff4: 4e76d6f6    	fadd.2d	v22, v23, v22
10003aff8: 6e76df96    	fmul.2d	v22, v28, v22
10003affc: 3d8068d6    	str	q22, [x6, #416]
10003b000: d2803701    	mov	x1, #440
10003b004: 3ce168f7    	ldr	q23, [x7, x1]
10003b008: 3dc070f6    	ldr	q22, [x7, #448]
10003b00c: d2803701    	mov	x1, #440
10003b010: 3ce16919    	ldr	q25, [x8, x1]
10003b014: 4e78d6f8    	fadd.2d	v24, v23, v24
10003b018: 4e76d718    	fadd.2d	v24, v24, v22
10003b01c: 4e79d718    	fadd.2d	v24, v24, v25
10003b020: 4e74d714    	fadd.2d	v20, v24, v20
10003b024: 6e74df94    	fmul.2d	v20, v28, v20
10003b028: 3d806cd4    	str	q20, [x6, #432]
10003b02c: d2803901    	mov	x1, #456
10003b030: 3ce168fa    	ldr	q26, [x7, x1]
10003b034: 3dc074f4    	ldr	q20, [x7, #464]
10003b038: d2803901    	mov	x1, #456
10003b03c: 3ce16918    	ldr	q24, [x8, x1]
10003b040: 4e76d756    	fadd.2d	v22, v26, v22
10003b044: 4e74d6d4    	fadd.2d	v20, v22, v20
10003b048: 4e78d694    	fadd.2d	v20, v20, v24
10003b04c: 4e73d693    	fadd.2d	v19, v20, v19
10003b050: 6e73df93    	fmul.2d	v19, v28, v19
10003b054: 3d8070d3    	str	q19, [x6, #448]
10003b058: d10004a5    	sub	x5, x5, #1
10003b05c: 910780c6    	add	x6, x6, #480
10003b060: 910780e7    	add	x7, x7, #480
10003b064: 91078108    	add	x8, x8, #480
10003b068: b5ffdc85    	cbnz	x5, 0x10003abf8 <_mech_compact_numeric_5+0x178>
10003b06c: f100793f    	cmp	x9, #30
10003b070: 540000c0    	b.eq	0x10003b088 <_mech_compact_numeric_5+0x608>
10003b074: d28000a1    	mov	x1, #5
10003b078: f9000041    	str	x1, [x2]
10003b07c: 52926060    	mov	w0, #37635
10003b080: 72a00020    	movk	w0, #1, lsl #16
10003b084: 14000142    	b	0x10003b58c <_mech_compact_numeric_5+0xb0c>
10003b088: 3cc08091    	ldur	q17, [x4, #8]
10003b08c: 3cc18092    	ldur	q18, [x4, #24]
10003b090: 3cc28094    	ldur	q20, [x4, #40]
10003b094: 3cc38096    	ldur	q22, [x4, #56]
10003b098: 3cc48098    	ldur	q24, [x4, #72]
10003b09c: 3cc5809a    	ldur	q26, [x4, #88]
10003b0a0: 3cc6809c    	ldur	q28, [x4, #104]
10003b0a4: 3cc7809e    	ldur	q30, [x4, #120]
10003b0a8: 3cc88080    	ldur	q0, [x4, #136]
10003b0ac: 3cc98081    	ldur	q1, [x4, #152]
10003b0b0: 3cca8082    	ldur	q2, [x4, #168]
10003b0b4: 3ccb8083    	ldur	q3, [x4, #184]
10003b0b8: 3ccc8084    	ldur	q4, [x4, #200]
10003b0bc: 3ccd8085    	ldur	q5, [x4, #216]
10003b0c0: d28001c5    	mov	x5, #14
10003b0c4: 9103e006    	add	x6, x0, #248
10003b0c8: 9103c087    	add	x7, x4, #240
10003b0cc: 91078088    	add	x8, x4, #480
10003b0d0: d293334a    	mov	x10, #39322
10003b0d4: f2b3332a    	movk	x10, #39321, lsl #16
10003b0d8: f2d3332a    	movk	x10, #39321, lsl #32
10003b0dc: f2e7f92a    	movk	x10, #16329, lsl #48
10003b0e0: 4e080d50    	dup.2d	v16, x10
10003b0e4: 3cc080ec    	ldur	q12, [x7, #8]
10003b0e8: 3dc000e7    	ldr	q7, [x7]
10003b0ec: 3dc004e6    	ldr	q6, [x7, #16]
10003b0f0: 3cc08113    	ldur	q19, [x8, #8]
10003b0f4: 4e67d587    	fadd.2d	v7, v12, v7
10003b0f8: 4e66d4e7    	fadd.2d	v7, v7, v6
10003b0fc: 4e73d4e7    	fadd.2d	v7, v7, v19
10003b100: 4e71d4e7    	fadd.2d	v7, v7, v17
10003b104: 6e67de07    	fmul.2d	v7, v16, v7
10003b108: 3d8000c7    	str	q7, [x6]
10003b10c: 3cc180eb    	ldur	q11, [x7, #24]
10003b110: 3dc008e7    	ldr	q7, [x7, #32]
10003b114: 3cc18111    	ldur	q17, [x8, #24]
10003b118: 4e66d573    	fadd.2d	v19, v11, v6
10003b11c: 4e67d673    	fadd.2d	v19, v19, v7
10003b120: 4e71d671    	fadd.2d	v17, v19, v17
10003b124: 4e72d631    	fadd.2d	v17, v17, v18
10003b128: 6e71de11    	fmul.2d	v17, v16, v17
10003b12c: 3d8004d1    	str	q17, [x6, #16]
10003b130: 3cc280e8    	ldur	q8, [x7, #40]
10003b134: 3dc00cf1    	ldr	q17, [x7, #48]
10003b138: 3cc28112    	ldur	q18, [x8, #40]
10003b13c: 4e67d513    	fadd.2d	v19, v8, v7
10003b140: 4e71d673    	fadd.2d	v19, v19, v17
10003b144: 4e72d672    	fadd.2d	v18, v19, v18
10003b148: 4e74d652    	fadd.2d	v18, v18, v20
10003b14c: 6e72de12    	fmul.2d	v18, v16, v18
10003b150: 3d8008d2    	str	q18, [x6, #32]
10003b154: 3cc380e9    	ldur	q9, [x7, #56]
10003b158: 3dc010f2    	ldr	q18, [x7, #64]
10003b15c: 3cc38113    	ldur	q19, [x8, #56]
10003b160: 4e71d531    	fadd.2d	v17, v9, v17
10003b164: 4e72d631    	fadd.2d	v17, v17, v18
10003b168: 4e73d631    	fadd.2d	v17, v17, v19
10003b16c: 4e76d631    	fadd.2d	v17, v17, v22
10003b170: 6e71de11    	fmul.2d	v17, v16, v17
10003b174: 3d800cd1    	str	q17, [x6, #48]
10003b178: 3cc480ea    	ldur	q10, [x7, #72]
10003b17c: 3dc014f1    	ldr	q17, [x7, #80]
10003b180: 3cc48113    	ldur	q19, [x8, #72]
10003b184: 4e72d552    	fadd.2d	v18, v10, v18
10003b188: 4e71d652    	fadd.2d	v18, v18, v17
10003b18c: 4e73d652    	fadd.2d	v18, v18, v19
10003b190: 4e78d652    	fadd.2d	v18, v18, v24
10003b194: 6e72de12    	fmul.2d	v18, v16, v18
10003b198: 3d8010d2    	str	q18, [x6, #64]
10003b19c: 3cc580e7    	ldur	q7, [x7, #88]
10003b1a0: 3dc018f2    	ldr	q18, [x7, #96]
10003b1a4: 3cc58113    	ldur	q19, [x8, #88]
10003b1a8: 4e71d4f1    	fadd.2d	v17, v7, v17
10003b1ac: 4e72d631    	fadd.2d	v17, v17, v18
10003b1b0: 4e73d631    	fadd.2d	v17, v17, v19
10003b1b4: 4e7ad631    	fadd.2d	v17, v17, v26
10003b1b8: 6e71de11    	fmul.2d	v17, v16, v17
10003b1bc: 3d8014d1    	str	q17, [x6, #80]
10003b1c0: 3cc680e6    	ldur	q6, [x7, #104]
10003b1c4: 3dc01cf1    	ldr	q17, [x7, #112]
10003b1c8: 3cc68113    	ldur	q19, [x8, #104]
10003b1cc: 4e72d4d2    	fadd.2d	v18, v6, v18
10003b1d0: 4e71d652    	fadd.2d	v18, v18, v17
10003b1d4: 4e73d652    	fadd.2d	v18, v18, v19
10003b1d8: 4e7cd652    	fadd.2d	v18, v18, v28
10003b1dc: 6e72de12    	fmul.2d	v18, v16, v18
10003b1e0: 3d8018d2    	str	q18, [x6, #96]
10003b1e4: 3cc780ff    	ldur	q31, [x7, #120]
10003b1e8: 3dc020f2    	ldr	q18, [x7, #128]
10003b1ec: 3cc78113    	ldur	q19, [x8, #120]
10003b1f0: 4e71d7f1    	fadd.2d	v17, v31, v17
10003b1f4: 4e72d631    	fadd.2d	v17, v17, v18
10003b1f8: 4e73d631    	fadd.2d	v17, v17, v19
10003b1fc: 4e7ed631    	fadd.2d	v17, v17, v30
10003b200: 6e71de11    	fmul.2d	v17, v16, v17
10003b204: 3d801cd1    	str	q17, [x6, #112]
10003b208: 3cc880fd    	ldur	q29, [x7, #136]
10003b20c: 3dc024f1    	ldr	q17, [x7, #144]
10003b210: 3cc88113    	ldur	q19, [x8, #136]
10003b214: 4e72d7b2    	fadd.2d	v18, v29, v18
10003b218: 4e71d652    	fadd.2d	v18, v18, v17
10003b21c: 4e73d652    	fadd.2d	v18, v18, v19
10003b220: 4e60d652    	fadd.2d	v18, v18, v0
10003b224: 6e72de12    	fmul.2d	v18, v16, v18
10003b228: 3d8020d2    	str	q18, [x6, #128]
10003b22c: 3cc980fb    	ldur	q27, [x7, #152]
10003b230: 3dc028f2    	ldr	q18, [x7, #160]
10003b234: 3cc98113    	ldur	q19, [x8, #152]
10003b238: 4e71d771    	fadd.2d	v17, v27, v17
10003b23c: 4e72d631    	fadd.2d	v17, v17, v18
10003b240: 4e73d631    	fadd.2d	v17, v17, v19
10003b244: 4e61d631    	fadd.2d	v17, v17, v1
10003b248: 6e71de11    	fmul.2d	v17, v16, v17
10003b24c: 3d8024d1    	str	q17, [x6, #144]
10003b250: 3cca80f9    	ldur	q25, [x7, #168]
10003b254: 3dc02cf1    	ldr	q17, [x7, #176]
10003b258: 3cca8113    	ldur	q19, [x8, #168]
10003b25c: 4e72d732    	fadd.2d	v18, v25, v18
10003b260: 4e71d652    	fadd.2d	v18, v18, v17
10003b264: 4e73d652    	fadd.2d	v18, v18, v19
10003b268: 4e62d652    	fadd.2d	v18, v18, v2
10003b26c: 6e72de12    	fmul.2d	v18, v16, v18
10003b270: 3d8028d2    	str	q18, [x6, #160]
10003b274: 3ccb80f7    	ldur	q23, [x7, #184]
10003b278: 3dc030f2    	ldr	q18, [x7, #192]
10003b27c: 3ccb8113    	ldur	q19, [x8, #184]
10003b280: 4e71d6f1    	fadd.2d	v17, v23, v17
10003b284: 4e72d631    	fadd.2d	v17, v17, v18
10003b288: 4e73d631    	fadd.2d	v17, v17, v19
10003b28c: 4e63d631    	fadd.2d	v17, v17, v3
10003b290: 6e71de11    	fmul.2d	v17, v16, v17
10003b294: 3d802cd1    	str	q17, [x6, #176]
10003b298: 3ccc80f5    	ldur	q21, [x7, #200]
10003b29c: 3dc034f4    	ldr	q20, [x7, #208]
10003b2a0: 3ccc8113    	ldur	q19, [x8, #200]
10003b2a4: 4e72d6b2    	fadd.2d	v18, v21, v18
10003b2a8: 4e74d652    	fadd.2d	v18, v18, v20
10003b2ac: 4e73d652    	fadd.2d	v18, v18, v19
10003b2b0: 4e64d652    	fadd.2d	v18, v18, v4
10003b2b4: 6e72de12    	fmul.2d	v18, v16, v18
10003b2b8: 3d8030d2    	str	q18, [x6, #192]
10003b2bc: 3ccd80f3    	ldur	q19, [x7, #216]
10003b2c0: 3dc038f6    	ldr	q22, [x7, #224]
10003b2c4: 3ccd8118    	ldur	q24, [x8, #216]
10003b2c8: 4e74d674    	fadd.2d	v20, v19, v20
10003b2cc: 4e76d694    	fadd.2d	v20, v20, v22
10003b2d0: 4e78d694    	fadd.2d	v20, v20, v24
10003b2d4: 4e65d694    	fadd.2d	v20, v20, v5
10003b2d8: 6e74de14    	fmul.2d	v20, v16, v20
10003b2dc: 3d8034d4    	str	q20, [x6, #208]
10003b2e0: 3ccf80f1    	ldur	q17, [x7, #248]
10003b2e4: 3dc03cf6    	ldr	q22, [x7, #240]
10003b2e8: 3dc040f4    	ldr	q20, [x7, #256]
10003b2ec: 3ccf8118    	ldur	q24, [x8, #248]
10003b2f0: 4e76d636    	fadd.2d	v22, v17, v22
10003b2f4: 4e74d6d6    	fadd.2d	v22, v22, v20
10003b2f8: 4e78d6d6    	fadd.2d	v22, v22, v24
10003b2fc: 4e6cd6d6    	fadd.2d	v22, v22, v12
10003b300: 6e76de16    	fmul.2d	v22, v16, v22
10003b304: 3d803cd6    	str	q22, [x6, #240]
10003b308: d2802101    	mov	x1, #264
10003b30c: 3ce168f2    	ldr	q18, [x7, x1]
10003b310: 3dc044f6    	ldr	q22, [x7, #272]
10003b314: d2802101    	mov	x1, #264
10003b318: 3ce16918    	ldr	q24, [x8, x1]
10003b31c: 4e74d65a    	fadd.2d	v26, v18, v20
10003b320: 4e76d75a    	fadd.2d	v26, v26, v22
10003b324: 4e78d758    	fadd.2d	v24, v26, v24
10003b328: 4e6bd718    	fadd.2d	v24, v24, v11
10003b32c: 6e78de18    	fmul.2d	v24, v16, v24
10003b330: 3d8040d8    	str	q24, [x6, #256]
10003b334: d2802301    	mov	x1, #280
10003b338: 3ce168f4    	ldr	q20, [x7, x1]
10003b33c: 3dc048f8    	ldr	q24, [x7, #288]
10003b340: d2802301    	mov	x1, #280
10003b344: 3ce1691a    	ldr	q26, [x8, x1]
10003b348: 4e76d696    	fadd.2d	v22, v20, v22
10003b34c: 4e78d6d6    	fadd.2d	v22, v22, v24
10003b350: 4e7ad6d6    	fadd.2d	v22, v22, v26
10003b354: 4e68d6d6    	fadd.2d	v22, v22, v8
10003b358: 6e76de16    	fmul.2d	v22, v16, v22
10003b35c: 3d8044d6    	str	q22, [x6, #272]
10003b360: d2802501    	mov	x1, #296
10003b364: 3ce168f6    	ldr	q22, [x7, x1]
10003b368: 3dc04cfa    	ldr	q26, [x7, #304]
10003b36c: d2802501    	mov	x1, #296
10003b370: 3ce1691c    	ldr	q28, [x8, x1]
10003b374: 4e78d6d8    	fadd.2d	v24, v22, v24
10003b378: 4e7ad718    	fadd.2d	v24, v24, v26
10003b37c: 4e7cd718    	fadd.2d	v24, v24, v28
10003b380: 4e69d718    	fadd.2d	v24, v24, v9
10003b384: 6e78de18    	fmul.2d	v24, v16, v24
10003b388: 3d8048d8    	str	q24, [x6, #288]
10003b38c: d2802701    	mov	x1, #312
10003b390: 3ce168f8    	ldr	q24, [x7, x1]
10003b394: 3dc050fc    	ldr	q28, [x7, #320]
10003b398: d2802701    	mov	x1, #312
10003b39c: 3ce1691e    	ldr	q30, [x8, x1]
10003b3a0: 4e7ad71a    	fadd.2d	v26, v24, v26
10003b3a4: 4e7cd75a    	fadd.2d	v26, v26, v28
10003b3a8: 4e7ed75a    	fadd.2d	v26, v26, v30
10003b3ac: 4e6ad75a    	fadd.2d	v26, v26, v10
10003b3b0: 6e7ade1a    	fmul.2d	v26, v16, v26
10003b3b4: 3d804cda    	str	q26, [x6, #304]
10003b3b8: d2802901    	mov	x1, #328
10003b3bc: 3ce168fa    	ldr	q26, [x7, x1]
10003b3c0: 3dc054fe    	ldr	q30, [x7, #336]
10003b3c4: d2802901    	mov	x1, #328
10003b3c8: 3ce16900    	ldr	q0, [x8, x1]
10003b3cc: 4e7cd75c    	fadd.2d	v28, v26, v28
10003b3d0: 4e7ed79c    	fadd.2d	v28, v28, v30
10003b3d4: 4e60d79c    	fadd.2d	v28, v28, v0
10003b3d8: 4e67d79c    	fadd.2d	v28, v28, v7
10003b3dc: 6e7cde1c    	fmul.2d	v28, v16, v28
10003b3e0: 3d8050dc    	str	q28, [x6, #320]
10003b3e4: d2802b01    	mov	x1, #344
10003b3e8: 3ce168fc    	ldr	q28, [x7, x1]
10003b3ec: 3dc058e0    	ldr	q0, [x7, #352]
10003b3f0: d2802b01    	mov	x1, #344
10003b3f4: 3ce16901    	ldr	q1, [x8, x1]
10003b3f8: 4e7ed79e    	fadd.2d	v30, v28, v30
10003b3fc: 4e60d7de    	fadd.2d	v30, v30, v0
10003b400: 4e61d7de    	fadd.2d	v30, v30, v1
10003b404: 4e66d7de    	fadd.2d	v30, v30, v6
10003b408: 6e7ede1e    	fmul.2d	v30, v16, v30
10003b40c: 3d8054de    	str	q30, [x6, #336]
10003b410: d2802d01    	mov	x1, #360
10003b414: 3ce168fe    	ldr	q30, [x7, x1]
10003b418: 3dc05ce1    	ldr	q1, [x7, #368]
10003b41c: d2802d01    	mov	x1, #360
10003b420: 3ce16902    	ldr	q2, [x8, x1]
10003b424: 4e60d7c0    	fadd.2d	v0, v30, v0
10003b428: 4e61d400    	fadd.2d	v0, v0, v1
10003b42c: 4e62d400    	fadd.2d	v0, v0, v2
10003b430: 4e7fd41f    	fadd.2d	v31, v0, v31
10003b434: 6e7fde1f    	fmul.2d	v31, v16, v31
10003b438: 3d8058df    	str	q31, [x6, #352]
10003b43c: d2802f01    	mov	x1, #376
10003b440: 3ce168e0    	ldr	q0, [x7, x1]
10003b444: 3dc060ff    	ldr	q31, [x7, #384]
10003b448: d2802f01    	mov	x1, #376
10003b44c: 3ce16902    	ldr	q2, [x8, x1]
10003b450: 4e61d401    	fadd.2d	v1, v0, v1
10003b454: 4e7fd421    	fadd.2d	v1, v1, v31
10003b458: 4e62d421    	fadd.2d	v1, v1, v2
10003b45c: 4e7dd43d    	fadd.2d	v29, v1, v29
10003b460: 6e7dde1d    	fmul.2d	v29, v16, v29
10003b464: 3d805cdd    	str	q29, [x6, #368]
10003b468: d2803101    	mov	x1, #392
10003b46c: 3ce168e1    	ldr	q1, [x7, x1]
10003b470: 3dc064fd    	ldr	q29, [x7, #400]
10003b474: d2803101    	mov	x1, #392
10003b478: 3ce16902    	ldr	q2, [x8, x1]
10003b47c: 4e7fd43f    	fadd.2d	v31, v1, v31
10003b480: 4e7dd7ff    	fadd.2d	v31, v31, v29
10003b484: 4e62d7ff    	fadd.2d	v31, v31, v2
10003b488: 4e7bd7ff    	fadd.2d	v31, v31, v27
10003b48c: 6e7fde1f    	fmul.2d	v31, v16, v31
10003b490: 3d8060df    	str	q31, [x6, #384]
10003b494: d2803301    	mov	x1, #408
10003b498: 3ce168e2    	ldr	q2, [x7, x1]
10003b49c: 3dc068ff    	ldr	q31, [x7, #416]
10003b4a0: d2803301    	mov	x1, #408
10003b4a4: 3ce16903    	ldr	q3, [x8, x1]
10003b4a8: 4e7dd444    	fadd.2d	v4, v2, v29
10003b4ac: 4e7fd484    	fadd.2d	v4, v4, v31
10003b4b0: 4e63d483    	fadd.2d	v3, v4, v3
10003b4b4: 4e79d463    	fadd.2d	v3, v3, v25
10003b4b8: 6e63de03    	fmul.2d	v3, v16, v3
10003b4bc: 3d8064c3    	str	q3, [x6, #400]
10003b4c0: d2803501    	mov	x1, #424
10003b4c4: 3ce168e3    	ldr	q3, [x7, x1]
10003b4c8: 3dc06ce5    	ldr	q5, [x7, #432]
10003b4cc: d2803501    	mov	x1, #424
10003b4d0: 3ce16904    	ldr	q4, [x8, x1]
10003b4d4: 4e7fd47f    	fadd.2d	v31, v3, v31
10003b4d8: 4e65d7ff    	fadd.2d	v31, v31, v5
10003b4dc: 4e64d7ff    	fadd.2d	v31, v31, v4
10003b4e0: 4e77d7ff    	fadd.2d	v31, v31, v23
10003b4e4: 6e7fde1f    	fmul.2d	v31, v16, v31
10003b4e8: 3d8068df    	str	q31, [x6, #416]
10003b4ec: d2803701    	mov	x1, #440
10003b4f0: 3ce168e4    	ldr	q4, [x7, x1]
10003b4f4: 3dc070e6    	ldr	q6, [x7, #448]
10003b4f8: d2803701    	mov	x1, #440
10003b4fc: 3ce16907    	ldr	q7, [x8, x1]
10003b500: 4e65d485    	fadd.2d	v5, v4, v5
10003b504: 4e66d4a5    	fadd.2d	v5, v5, v6
10003b508: 4e67d4a5    	fadd.2d	v5, v5, v7
10003b50c: 4e75d4a5    	fadd.2d	v5, v5, v21
10003b510: 6e65de05    	fmul.2d	v5, v16, v5
10003b514: 3d806cc5    	str	q5, [x6, #432]
10003b518: d2803901    	mov	x1, #456
10003b51c: 3ce168e5    	ldr	q5, [x7, x1]
10003b520: 3dc074e7    	ldr	q7, [x7, #464]
10003b524: d2803901    	mov	x1, #456
10003b528: 3ce16915    	ldr	q21, [x8, x1]
10003b52c: 4e66d4a6    	fadd.2d	v6, v5, v6
10003b530: 4e67d4c6    	fadd.2d	v6, v6, v7
10003b534: 4e75d4c6    	fadd.2d	v6, v6, v21
10003b538: 4e73d4c6    	fadd.2d	v6, v6, v19
10003b53c: 6e66de06    	fmul.2d	v6, v16, v6
10003b540: 3d8070c6    	str	q6, [x6, #448]
10003b544: d10004a5    	sub	x5, x5, #1
10003b548: 910780c6    	add	x6, x6, #480
10003b54c: 910780e7    	add	x7, x7, #480
10003b550: 91078108    	add	x8, x8, #480
10003b554: b5ffdc85    	cbnz	x5, 0x10003b0e4 <_mech_compact_numeric_5+0x664>
10003b558: f100007f    	cmp	x3, #0
10003b55c: 54000120    	b.eq	0x10003b580 <_mech_compact_numeric_5+0xb00>
10003b560: d2800007    	mov	x7, #0
10003b564: d1000463    	sub	x3, x3, #1
10003b568: aa0003e8    	mov	x8, x0
10003b56c: 17fffd53    	b	0x10003aab8 <_mech_compact_numeric_5+0x38>
10003b570: d2801260    	mov	x0, #147
10003b574: f9000040    	str	x0, [x2]
10003b578: d2800080    	mov	x0, #4
10003b57c: 14000004    	b	0x10003b58c <_mech_compact_numeric_5+0xb0c>
10003b580: d28011e0    	mov	x0, #143
10003b584: f9000040    	str	x0, [x2]
10003b588: d2800020    	mov	x0, #1
10003b58c: f9400041    	ldr	x1, [x2]
10003b590: 910183ff    	add	sp, sp, #96
10003b594: 6cc127e8    	ldp	d8, d9, [sp], #16
10003b598: 6cc12fea    	ldp	d10, d11, [sp], #16
10003b59c: fc4107ec    	ldr	d12, [sp], #16
10003b5a0: a8c17bfd    	ldp	x29, x30, [sp], #16
10003b5a4: d65f0fff    	retab
		...
