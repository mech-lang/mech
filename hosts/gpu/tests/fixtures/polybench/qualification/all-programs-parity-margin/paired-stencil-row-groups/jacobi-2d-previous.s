
/private/tmp/mech-polybench-margin/paired-stencil-final/all-entry/jacobi-2d/original/worker:	file format mach-o arm64

Disassembly of section __TEXT,__text:

000000010003af00 <_mech_compact_numeric_5>:
10003af00: d503237f    	pacibsp
10003af04: a9bf7bfd    	stp	x29, x30, [sp, #-16]!
10003af08: 910003fd    	mov	x29, sp
10003af0c: d10183ff    	sub	sp, sp, #96
10003af10: f9401023    	ldr	x3, [x1, #32]
10003af14: f9400029    	ldr	x9, [x1]
10003af18: f9400420    	ldr	x0, [x1, #8]
10003af1c: f9400824    	ldr	x4, [x1, #16]
10003af20: f9400c27    	ldr	x7, [x1, #24]
10003af24: f9401428    	ldr	x8, [x1, #40]
10003af28: f9401825    	ldr	x5, [x1, #48]
10003af2c: f10000ff    	cmp	x7, #0
10003af30: 540000c0    	b.eq	0x10003af48 <_mech_compact_numeric_5+0x48>
10003af34: f10004ff    	cmp	x7, #1
10003af38: 54001ba0    	b.eq	0x10003b2ac <_mech_compact_numeric_5+0x3ac>
10003af3c: f10008ff    	cmp	x7, #2
10003af40: 54003241    	b.ne	0x10003b588 <_mech_compact_numeric_5+0x688>
10003af44: 14000003    	b	0x10003af50 <_mech_compact_numeric_5+0x50>
10003af48: f100013f    	cmp	x9, #0
10003af4c: 54000581    	b.ne	0x10003affc <_mech_compact_numeric_5+0xfc>
10003af50: eb00011f    	cmp	x8, x0
10003af54: 54000100    	b.eq	0x10003af74 <_mech_compact_numeric_5+0x74>
10003af58: d2800001    	mov	x1, #0
10003af5c: f8616903    	ldr	x3, [x8, x1]
10003af60: f8216803    	str	x3, [x0, x1]
10003af64: 91002021    	add	x1, x1, #8
10003af68: d2838403    	mov	x3, #7200
10003af6c: eb03003f    	cmp	x1, x3
10003af70: 54ffff63    	b.lo	0x10003af5c <_mech_compact_numeric_5+0x5c>
10003af74: d2800e01    	mov	x1, #112
10003af78: 4f00e400    	movi.16b	v0, #0
10003af7c: 6f046401    	mvni.4s	v1, #128, lsl #24
10003af80: ad401005    	ldp	q5, q4, [x0]
10003af84: ad410803    	ldp	q3, q2, [x0, #32]
10003af88: d1000421    	sub	x1, x1, #1
10003af8c: 91010000    	add	x0, x0, #64
10003af90: 4e8458a4    	uzp2.4s	v4, v5, v4
10003af94: 4e211c84    	and.16b	v4, v4, v1
10003af98: 4e825862    	uzp2.4s	v2, v3, v2
10003af9c: 4e211c42    	and.16b	v2, v2, v1
10003afa0: 6ea26482    	umax.4s	v2, v4, v2
10003afa4: 6ea26400    	umax.4s	v0, v0, v2
10003afa8: b5fffec1    	cbnz	x1, 0x10003af80 <_mech_compact_numeric_5+0x80>
10003afac: ad400803    	ldp	q3, q2, [x0]
10003afb0: 4e825862    	uzp2.4s	v2, v3, v2
10003afb4: 4e211c41    	and.16b	v1, v2, v1
10003afb8: 6ea16400    	umax.4s	v0, v0, v1
10003afbc: 12b00200    	mov	w0, #2146435071
10003afc0: 4e040c01    	dup.4s	v1, w0
10003afc4: 6ea13400    	cmhi.4s	v0, v0, v1
10003afc8: 6ea0a400    	umaxp.4s	v0, v0, v0
10003afcc: 4e083c00    	mov.d	x0, v0[0]
10003afd0: f100001f    	cmp	x0, #0
10003afd4: 9a9f07e0    	cset	x0, ne
10003afd8: 53001c00    	uxtb	w0, w0
10003afdc: 7100001f    	cmp	w0, #0
10003afe0: 540016a1    	b.ne	0x10003b2b4 <_mech_compact_numeric_5+0x3b4>
10003afe4: 52926080    	mov	w0, #37636
10003afe8: 72a00020    	movk	w0, #1, lsl #16
10003afec: d2801321    	mov	x1, #153
10003aff0: 910183ff    	add	sp, sp, #96
10003aff4: a8c17bfd    	ldp	x29, x30, [sp], #16
10003aff8: d65f0fff    	retab
10003affc: f100787f    	cmp	x3, #30
10003b000: 540015a1    	b.ne	0x10003b2b4 <_mech_compact_numeric_5+0x3b4>
10003b004: 3cc08101    	ldur	q1, [x8, #8]
10003b008: 3cc18103    	ldur	q3, [x8, #24]
10003b00c: 3cc28104    	ldur	q4, [x8, #40]
10003b010: 3cc38107    	ldur	q7, [x8, #56]
10003b014: 3cc48114    	ldur	q20, [x8, #72]
10003b018: 3cc58117    	ldur	q23, [x8, #88]
10003b01c: 3cc68116    	ldur	q22, [x8, #104]
10003b020: 3cc78115    	ldur	q21, [x8, #120]
10003b024: 3cc88113    	ldur	q19, [x8, #136]
10003b028: 3cc98105    	ldur	q5, [x8, #152]
10003b02c: 3cca8106    	ldur	q6, [x8, #168]
10003b030: 3ccb8112    	ldur	q18, [x8, #184]
10003b034: 3ccc8111    	ldur	q17, [x8, #200]
10003b038: 3ccd8110    	ldur	q16, [x8, #216]
10003b03c: d2800385    	mov	x5, #28
10003b040: 9103e086    	add	x6, x4, #248
10003b044: 9103c107    	add	x7, x8, #240
10003b048: 91078108    	add	x8, x8, #480
10003b04c: d2933341    	mov	x1, #39322
10003b050: f2b33321    	movk	x1, #39321, lsl #16
10003b054: f2d33321    	movk	x1, #39321, lsl #32
10003b058: f2e7f921    	movk	x1, #16329, lsl #48
10003b05c: 4e080c22    	dup.2d	v2, x1
10003b060: 3cc080e0    	ldur	q0, [x7, #8]
10003b064: 3dc000f9    	ldr	q25, [x7]
10003b068: 3dc004f8    	ldr	q24, [x7, #16]
10003b06c: 3cc0811a    	ldur	q26, [x8, #8]
10003b070: 4e79d419    	fadd.2d	v25, v0, v25
10003b074: 4e78d739    	fadd.2d	v25, v25, v24
10003b078: 4e7ad739    	fadd.2d	v25, v25, v26
10003b07c: 4e61d721    	fadd.2d	v1, v25, v1
10003b080: 6e61dc41    	fmul.2d	v1, v2, v1
10003b084: 3d8000c1    	str	q1, [x6]
10003b088: 3cc180e1    	ldur	q1, [x7, #24]
10003b08c: 3dc008f9    	ldr	q25, [x7, #32]
10003b090: 3cc1811a    	ldur	q26, [x8, #24]
10003b094: 4e78d438    	fadd.2d	v24, v1, v24
10003b098: 4e79d718    	fadd.2d	v24, v24, v25
10003b09c: 4e7ad718    	fadd.2d	v24, v24, v26
10003b0a0: 4e63d703    	fadd.2d	v3, v24, v3
10003b0a4: 6e63dc43    	fmul.2d	v3, v2, v3
10003b0a8: 3d8004c3    	str	q3, [x6, #16]
10003b0ac: 3cc280e3    	ldur	q3, [x7, #40]
10003b0b0: 3dc00cf8    	ldr	q24, [x7, #48]
10003b0b4: 3cc2811a    	ldur	q26, [x8, #40]
10003b0b8: 4e79d479    	fadd.2d	v25, v3, v25
10003b0bc: 4e78d739    	fadd.2d	v25, v25, v24
10003b0c0: 4e7ad739    	fadd.2d	v25, v25, v26
10003b0c4: 4e64d724    	fadd.2d	v4, v25, v4
10003b0c8: 6e64dc44    	fmul.2d	v4, v2, v4
10003b0cc: 3d8008c4    	str	q4, [x6, #32]
10003b0d0: 3cc380e4    	ldur	q4, [x7, #56]
10003b0d4: 3dc010f9    	ldr	q25, [x7, #64]
10003b0d8: 3cc3811a    	ldur	q26, [x8, #56]
10003b0dc: 4e78d498    	fadd.2d	v24, v4, v24
10003b0e0: 4e79d718    	fadd.2d	v24, v24, v25
10003b0e4: 4e7ad718    	fadd.2d	v24, v24, v26
10003b0e8: 4e67d707    	fadd.2d	v7, v24, v7
10003b0ec: 6e67dc47    	fmul.2d	v7, v2, v7
10003b0f0: 3d800cc7    	str	q7, [x6, #48]
10003b0f4: 3cc480e7    	ldur	q7, [x7, #72]
10003b0f8: 3dc014f8    	ldr	q24, [x7, #80]
10003b0fc: 3cc4811a    	ldur	q26, [x8, #72]
10003b100: 4e79d4f9    	fadd.2d	v25, v7, v25
10003b104: 4e78d739    	fadd.2d	v25, v25, v24
10003b108: 4e7ad739    	fadd.2d	v25, v25, v26
10003b10c: 4e74d734    	fadd.2d	v20, v25, v20
10003b110: 6e74dc54    	fmul.2d	v20, v2, v20
10003b114: 3d8010d4    	str	q20, [x6, #64]
10003b118: 3cc580f4    	ldur	q20, [x7, #88]
10003b11c: 3dc018f9    	ldr	q25, [x7, #96]
10003b120: 3cc5811a    	ldur	q26, [x8, #88]
10003b124: 4e78d698    	fadd.2d	v24, v20, v24
10003b128: 4e79d718    	fadd.2d	v24, v24, v25
10003b12c: 4e7ad718    	fadd.2d	v24, v24, v26
10003b130: 4e77d717    	fadd.2d	v23, v24, v23
10003b134: 6e77dc57    	fmul.2d	v23, v2, v23
10003b138: 3d8014d7    	str	q23, [x6, #80]
10003b13c: 3cc680f7    	ldur	q23, [x7, #104]
10003b140: 3dc01cf8    	ldr	q24, [x7, #112]
10003b144: 3cc6811a    	ldur	q26, [x8, #104]
10003b148: 4e79d6f9    	fadd.2d	v25, v23, v25
10003b14c: 4e78d739    	fadd.2d	v25, v25, v24
10003b150: 4e7ad739    	fadd.2d	v25, v25, v26
10003b154: 4e76d736    	fadd.2d	v22, v25, v22
10003b158: 6e76dc56    	fmul.2d	v22, v2, v22
10003b15c: 3d8018d6    	str	q22, [x6, #96]
10003b160: 3cc780f6    	ldur	q22, [x7, #120]
10003b164: 3dc020f9    	ldr	q25, [x7, #128]
10003b168: 3cc7811a    	ldur	q26, [x8, #120]
10003b16c: 4e78d6d8    	fadd.2d	v24, v22, v24
10003b170: 4e79d718    	fadd.2d	v24, v24, v25
10003b174: 4e7ad718    	fadd.2d	v24, v24, v26
10003b178: 4e75d715    	fadd.2d	v21, v24, v21
10003b17c: 6e75dc55    	fmul.2d	v21, v2, v21
10003b180: 3d801cd5    	str	q21, [x6, #112]
10003b184: 3cc880f5    	ldur	q21, [x7, #136]
10003b188: 3dc024f8    	ldr	q24, [x7, #144]
10003b18c: 3cc8811a    	ldur	q26, [x8, #136]
10003b190: 4e79d6b9    	fadd.2d	v25, v21, v25
10003b194: 4e78d739    	fadd.2d	v25, v25, v24
10003b198: 4e7ad739    	fadd.2d	v25, v25, v26
10003b19c: 4e73d733    	fadd.2d	v19, v25, v19
10003b1a0: 6e73dc53    	fmul.2d	v19, v2, v19
10003b1a4: 3d8020d3    	str	q19, [x6, #128]
10003b1a8: 3cc980f3    	ldur	q19, [x7, #152]
10003b1ac: 3dc028f9    	ldr	q25, [x7, #160]
10003b1b0: 3cc9811a    	ldur	q26, [x8, #152]
10003b1b4: 4e78d678    	fadd.2d	v24, v19, v24
10003b1b8: 4e79d718    	fadd.2d	v24, v24, v25
10003b1bc: 4e7ad718    	fadd.2d	v24, v24, v26
10003b1c0: 4e65d718    	fadd.2d	v24, v24, v5
10003b1c4: 6e78dc58    	fmul.2d	v24, v2, v24
10003b1c8: 3d8024d8    	str	q24, [x6, #144]
10003b1cc: 3cca80f8    	ldur	q24, [x7, #168]
10003b1d0: 3dc02cfa    	ldr	q26, [x7, #176]
10003b1d4: 3cca811b    	ldur	q27, [x8, #168]
10003b1d8: 4e79d719    	fadd.2d	v25, v24, v25
10003b1dc: 4e7ad739    	fadd.2d	v25, v25, v26
10003b1e0: 4e7bd739    	fadd.2d	v25, v25, v27
10003b1e4: 4e66d739    	fadd.2d	v25, v25, v6
10003b1e8: 6e79dc59    	fmul.2d	v25, v2, v25
10003b1ec: 3d8028d9    	str	q25, [x6, #160]
10003b1f0: 3ccb80f9    	ldur	q25, [x7, #184]
10003b1f4: 3dc030fb    	ldr	q27, [x7, #192]
10003b1f8: 3ccb811c    	ldur	q28, [x8, #184]
10003b1fc: 4e7ad73a    	fadd.2d	v26, v25, v26
10003b200: 4e7bd75a    	fadd.2d	v26, v26, v27
10003b204: 4e7cd75a    	fadd.2d	v26, v26, v28
10003b208: 4e72d752    	fadd.2d	v18, v26, v18
10003b20c: 6e72dc52    	fmul.2d	v18, v2, v18
10003b210: 3d802cd2    	str	q18, [x6, #176]
10003b214: 3ccc80f2    	ldur	q18, [x7, #200]
10003b218: 3dc034fa    	ldr	q26, [x7, #208]
10003b21c: 3ccc811c    	ldur	q28, [x8, #200]
10003b220: 4e7bd65b    	fadd.2d	v27, v18, v27
10003b224: 4e7ad77b    	fadd.2d	v27, v27, v26
10003b228: 4e7cd77b    	fadd.2d	v27, v27, v28
10003b22c: 4e71d771    	fadd.2d	v17, v27, v17
10003b230: 6e71dc51    	fmul.2d	v17, v2, v17
10003b234: 3d8030d1    	str	q17, [x6, #192]
10003b238: 3ccd80f1    	ldur	q17, [x7, #216]
10003b23c: 3dc038fb    	ldr	q27, [x7, #224]
10003b240: 3ccd811c    	ldur	q28, [x8, #216]
10003b244: 4e7ad63a    	fadd.2d	v26, v17, v26
10003b248: 4e7bd75a    	fadd.2d	v26, v26, v27
10003b24c: 4e7cd75a    	fadd.2d	v26, v26, v28
10003b250: 4e70d750    	fadd.2d	v16, v26, v16
10003b254: 6e70dc50    	fmul.2d	v16, v2, v16
10003b258: 3d8034d0    	str	q16, [x6, #208]
10003b25c: d10004a5    	sub	x5, x5, #1
10003b260: 9103c0c6    	add	x6, x6, #240
10003b264: 9103c0e7    	add	x7, x7, #240
10003b268: 9103c108    	add	x8, x8, #240
10003b26c: b4000205    	cbz	x5, 0x10003b2ac <_mech_compact_numeric_5+0x3ac>
10003b270: 4eb11e30    	mov.16b	v16, v17
10003b274: 4eb21e51    	mov.16b	v17, v18
10003b278: 4eb91f32    	mov.16b	v18, v25
10003b27c: 4eb81f06    	mov.16b	v6, v24
10003b280: 4eb31e65    	mov.16b	v5, v19
10003b284: 4eb51eb3    	mov.16b	v19, v21
10003b288: 4eb61ed5    	mov.16b	v21, v22
10003b28c: 4eb71ef6    	mov.16b	v22, v23
10003b290: 4eb41e97    	mov.16b	v23, v20
10003b294: 4ea71cf4    	mov.16b	v20, v7
10003b298: 4ea41c87    	mov.16b	v7, v4
10003b29c: 4ea31c64    	mov.16b	v4, v3
10003b2a0: 4ea11c23    	mov.16b	v3, v1
10003b2a4: 4ea01c01    	mov.16b	v1, v0
10003b2a8: 17ffff6e    	b	0x10003b060 <_mech_compact_numeric_5+0x160>
10003b2ac: f100787f    	cmp	x3, #30
10003b2b0: 540000c0    	b.eq	0x10003b2c8 <_mech_compact_numeric_5+0x3c8>
10003b2b4: d28000a0    	mov	x0, #5
10003b2b8: f9000040    	str	x0, [x2]
10003b2bc: 52926060    	mov	w0, #37635
10003b2c0: 72a00020    	movk	w0, #1, lsl #16
10003b2c4: 140000b8    	b	0x10003b5a4 <_mech_compact_numeric_5+0x6a4>
10003b2c8: 3cc08096    	ldur	q22, [x4, #8]
10003b2cc: 3cc18095    	ldur	q21, [x4, #24]
10003b2d0: 3cc28081    	ldur	q1, [x4, #40]
10003b2d4: 3cc38082    	ldur	q2, [x4, #56]
10003b2d8: 3cc48083    	ldur	q3, [x4, #72]
10003b2dc: 3cc58094    	ldur	q20, [x4, #88]
10003b2e0: 3cc68086    	ldur	q6, [x4, #104]
10003b2e4: 3cc78084    	ldur	q4, [x4, #120]
10003b2e8: 3cc88085    	ldur	q5, [x4, #136]
10003b2ec: 3cc98087    	ldur	q7, [x4, #152]
10003b2f0: 3cca8093    	ldur	q19, [x4, #168]
10003b2f4: 3ccb8092    	ldur	q18, [x4, #184]
10003b2f8: 3ccc8091    	ldur	q17, [x4, #200]
10003b2fc: 3ccd8090    	ldur	q16, [x4, #216]
10003b300: d2800385    	mov	x5, #28
10003b304: 9103e006    	add	x6, x0, #248
10003b308: 9103c087    	add	x7, x4, #240
10003b30c: 91078088    	add	x8, x4, #480
10003b310: d2933341    	mov	x1, #39322
10003b314: f2b33321    	movk	x1, #39321, lsl #16
10003b318: f2d33321    	movk	x1, #39321, lsl #32
10003b31c: f2e7f921    	movk	x1, #16329, lsl #48
10003b320: 4e080c20    	dup.2d	v0, x1
10003b324: 3cc080fd    	ldur	q29, [x7, #8]
10003b328: 3dc000fe    	ldr	q30, [x7]
10003b32c: 3dc004ff    	ldr	q31, [x7, #16]
10003b330: 3cc08117    	ldur	q23, [x8, #8]
10003b334: 4e7ed7be    	fadd.2d	v30, v29, v30
10003b338: 4e7fd7de    	fadd.2d	v30, v30, v31
10003b33c: 4e77d7de    	fadd.2d	v30, v30, v23
10003b340: 4e76d7de    	fadd.2d	v30, v30, v22
10003b344: 6e7edc1e    	fmul.2d	v30, v0, v30
10003b348: 3d8000de    	str	q30, [x6]
10003b34c: 3cc180fe    	ldur	q30, [x7, #24]
10003b350: 3dc008f6    	ldr	q22, [x7, #32]
10003b354: 3cc18117    	ldur	q23, [x8, #24]
10003b358: 4e7fd7df    	fadd.2d	v31, v30, v31
10003b35c: 4e76d7ff    	fadd.2d	v31, v31, v22
10003b360: 4e77d7ff    	fadd.2d	v31, v31, v23
10003b364: 4e75d7ff    	fadd.2d	v31, v31, v21
10003b368: 6e7fdc1f    	fmul.2d	v31, v0, v31
10003b36c: 3d8004df    	str	q31, [x6, #16]
10003b370: 3cc280ff    	ldur	q31, [x7, #40]
10003b374: 3dc00cf5    	ldr	q21, [x7, #48]
10003b378: 3cc28117    	ldur	q23, [x8, #40]
10003b37c: 4e76d7f6    	fadd.2d	v22, v31, v22
10003b380: 4e75d6d6    	fadd.2d	v22, v22, v21
10003b384: 4e77d6d6    	fadd.2d	v22, v22, v23
10003b388: 4e61d6c1    	fadd.2d	v1, v22, v1
10003b38c: 6e61dc01    	fmul.2d	v1, v0, v1
10003b390: 3d8008c1    	str	q1, [x6, #32]
10003b394: 3cc380e1    	ldur	q1, [x7, #56]
10003b398: 3dc010f6    	ldr	q22, [x7, #64]
10003b39c: 3cc38117    	ldur	q23, [x8, #56]
10003b3a0: 4e75d435    	fadd.2d	v21, v1, v21
10003b3a4: 4e76d6b5    	fadd.2d	v21, v21, v22
10003b3a8: 4e77d6b5    	fadd.2d	v21, v21, v23
10003b3ac: 4e62d6a2    	fadd.2d	v2, v21, v2
10003b3b0: 6e62dc02    	fmul.2d	v2, v0, v2
10003b3b4: 3d800cc2    	str	q2, [x6, #48]
10003b3b8: 3cc480e2    	ldur	q2, [x7, #72]
10003b3bc: 3dc014f5    	ldr	q21, [x7, #80]
10003b3c0: 3cc48117    	ldur	q23, [x8, #72]
10003b3c4: 4e76d456    	fadd.2d	v22, v2, v22
10003b3c8: 4e75d6d6    	fadd.2d	v22, v22, v21
10003b3cc: 4e77d6d6    	fadd.2d	v22, v22, v23
10003b3d0: 4e63d6c3    	fadd.2d	v3, v22, v3
10003b3d4: 6e63dc03    	fmul.2d	v3, v0, v3
10003b3d8: 3d8010c3    	str	q3, [x6, #64]
10003b3dc: 3cc580e3    	ldur	q3, [x7, #88]
10003b3e0: 3dc018f6    	ldr	q22, [x7, #96]
10003b3e4: 3cc58117    	ldur	q23, [x8, #88]
10003b3e8: 4e75d475    	fadd.2d	v21, v3, v21
10003b3ec: 4e76d6b5    	fadd.2d	v21, v21, v22
10003b3f0: 4e77d6b5    	fadd.2d	v21, v21, v23
10003b3f4: 4e74d6b4    	fadd.2d	v20, v21, v20
10003b3f8: 6e74dc14    	fmul.2d	v20, v0, v20
10003b3fc: 3d8014d4    	str	q20, [x6, #80]
10003b400: 3cc680f4    	ldur	q20, [x7, #104]
10003b404: 3dc01cf5    	ldr	q21, [x7, #112]
10003b408: 3cc68117    	ldur	q23, [x8, #104]
10003b40c: 4e76d696    	fadd.2d	v22, v20, v22
10003b410: 4e75d6d6    	fadd.2d	v22, v22, v21
10003b414: 4e77d6d6    	fadd.2d	v22, v22, v23
10003b418: 4e66d6c6    	fadd.2d	v6, v22, v6
10003b41c: 6e66dc06    	fmul.2d	v6, v0, v6
10003b420: 3d8018c6    	str	q6, [x6, #96]
10003b424: 3cc780e6    	ldur	q6, [x7, #120]
10003b428: 3dc020f6    	ldr	q22, [x7, #128]
10003b42c: 3cc78117    	ldur	q23, [x8, #120]
10003b430: 4e75d4d5    	fadd.2d	v21, v6, v21
10003b434: 4e76d6b5    	fadd.2d	v21, v21, v22
10003b438: 4e77d6b5    	fadd.2d	v21, v21, v23
10003b43c: 4e64d6a4    	fadd.2d	v4, v21, v4
10003b440: 6e64dc04    	fmul.2d	v4, v0, v4
10003b444: 3d801cc4    	str	q4, [x6, #112]
10003b448: 3cc880e4    	ldur	q4, [x7, #136]
10003b44c: 3dc024f5    	ldr	q21, [x7, #144]
10003b450: 3cc88117    	ldur	q23, [x8, #136]
10003b454: 4e76d496    	fadd.2d	v22, v4, v22
10003b458: 4e75d6d6    	fadd.2d	v22, v22, v21
10003b45c: 4e77d6d6    	fadd.2d	v22, v22, v23
10003b460: 4e65d6c5    	fadd.2d	v5, v22, v5
10003b464: 6e65dc05    	fmul.2d	v5, v0, v5
10003b468: 3d8020c5    	str	q5, [x6, #128]
10003b46c: 3cc980e5    	ldur	q5, [x7, #152]
10003b470: 3dc028f6    	ldr	q22, [x7, #160]
10003b474: 3cc98117    	ldur	q23, [x8, #152]
10003b478: 4e75d4b5    	fadd.2d	v21, v5, v21
10003b47c: 4e76d6b5    	fadd.2d	v21, v21, v22
10003b480: 4e77d6b5    	fadd.2d	v21, v21, v23
10003b484: 4e67d6a7    	fadd.2d	v7, v21, v7
10003b488: 6e67dc07    	fmul.2d	v7, v0, v7
10003b48c: 3d8024c7    	str	q7, [x6, #144]
10003b490: 3cca80e7    	ldur	q7, [x7, #168]
10003b494: 3dc02cf5    	ldr	q21, [x7, #176]
10003b498: 3cca8117    	ldur	q23, [x8, #168]
10003b49c: 4e76d4f6    	fadd.2d	v22, v7, v22
10003b4a0: 4e75d6d6    	fadd.2d	v22, v22, v21
10003b4a4: 4e77d6d6    	fadd.2d	v22, v22, v23
10003b4a8: 4e73d6d3    	fadd.2d	v19, v22, v19
10003b4ac: 6e73dc13    	fmul.2d	v19, v0, v19
10003b4b0: 3d8028d3    	str	q19, [x6, #160]
10003b4b4: 3ccb80f3    	ldur	q19, [x7, #184]
10003b4b8: 3dc030f6    	ldr	q22, [x7, #192]
10003b4bc: 3ccb8117    	ldur	q23, [x8, #184]
10003b4c0: 4e75d675    	fadd.2d	v21, v19, v21
10003b4c4: 4e76d6b5    	fadd.2d	v21, v21, v22
10003b4c8: 4e77d6b5    	fadd.2d	v21, v21, v23
10003b4cc: 4e72d6b2    	fadd.2d	v18, v21, v18
10003b4d0: 6e72dc12    	fmul.2d	v18, v0, v18
10003b4d4: 3d802cd2    	str	q18, [x6, #176]
10003b4d8: 3ccc80f2    	ldur	q18, [x7, #200]
10003b4dc: 3dc034f5    	ldr	q21, [x7, #208]
10003b4e0: 3ccc8117    	ldur	q23, [x8, #200]
10003b4e4: 4e76d656    	fadd.2d	v22, v18, v22
10003b4e8: 4e75d6d6    	fadd.2d	v22, v22, v21
10003b4ec: 4e77d6d6    	fadd.2d	v22, v22, v23
10003b4f0: 4e71d6d1    	fadd.2d	v17, v22, v17
10003b4f4: 6e71dc11    	fmul.2d	v17, v0, v17
10003b4f8: 3d8030d1    	str	q17, [x6, #192]
10003b4fc: 3ccd80f1    	ldur	q17, [x7, #216]
10003b500: 3dc038f6    	ldr	q22, [x7, #224]
10003b504: 3ccd8117    	ldur	q23, [x8, #216]
10003b508: 4e75d635    	fadd.2d	v21, v17, v21
10003b50c: 4e76d6b5    	fadd.2d	v21, v21, v22
10003b510: 4e77d6b5    	fadd.2d	v21, v21, v23
10003b514: 4e70d6b0    	fadd.2d	v16, v21, v16
10003b518: 6e70dc10    	fmul.2d	v16, v0, v16
10003b51c: 3d8034d0    	str	q16, [x6, #208]
10003b520: d10004a5    	sub	x5, x5, #1
10003b524: 9103c0c6    	add	x6, x6, #240
10003b528: 9103c0e7    	add	x7, x7, #240
10003b52c: 9103c108    	add	x8, x8, #240
10003b530: b4000205    	cbz	x5, 0x10003b570 <_mech_compact_numeric_5+0x670>
10003b534: 4ebd1fb6    	mov.16b	v22, v29
10003b538: 4ebe1fd5    	mov.16b	v21, v30
10003b53c: 4eb11e30    	mov.16b	v16, v17
10003b540: 4eb21e51    	mov.16b	v17, v18
10003b544: 4eb31e72    	mov.16b	v18, v19
10003b548: 4ea71cf3    	mov.16b	v19, v7
10003b54c: 4ea51ca7    	mov.16b	v7, v5
10003b550: 4ea41c85    	mov.16b	v5, v4
10003b554: 4ea61cc4    	mov.16b	v4, v6
10003b558: 4eb41e86    	mov.16b	v6, v20
10003b55c: 4ea31c74    	mov.16b	v20, v3
10003b560: 4ea21c43    	mov.16b	v3, v2
10003b564: 4ea11c22    	mov.16b	v2, v1
10003b568: 4ebf1fe1    	mov.16b	v1, v31
10003b56c: 17ffff6e    	b	0x10003b324 <_mech_compact_numeric_5+0x424>
10003b570: f100013f    	cmp	x9, #0
10003b574: 54000120    	b.eq	0x10003b598 <_mech_compact_numeric_5+0x698>
10003b578: d2800007    	mov	x7, #0
10003b57c: d1000529    	sub	x9, x9, #1
10003b580: aa0003e8    	mov	x8, x0
10003b584: 17fffe6a    	b	0x10003af2c <_mech_compact_numeric_5+0x2c>
10003b588: d280126d    	mov	x13, #147
10003b58c: f900004d    	str	x13, [x2]
10003b590: d2800080    	mov	x0, #4
10003b594: 14000004    	b	0x10003b5a4 <_mech_compact_numeric_5+0x6a4>
10003b598: d28011e0    	mov	x0, #143
10003b59c: f9000040    	str	x0, [x2]
10003b5a0: d2800020    	mov	x0, #1
10003b5a4: f9400041    	ldr	x1, [x2]
10003b5a8: 910183ff    	add	sp, sp, #96
10003b5ac: a8c17bfd    	ldp	x29, x30, [sp], #16
10003b5b0: d65f0fff    	retab
		...
