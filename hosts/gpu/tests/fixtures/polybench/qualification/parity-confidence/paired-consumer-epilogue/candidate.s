
/private/tmp/mech-polybench-paired-consumer-epilogue/all-entry/2mm/original/worker:	file format mach-o arm64

Disassembly of section __TEXT,__text:

0000000100040380 <_mech_compact_borrowed_f64_packet_v1>:
100040380: d503237f    	pacibsp
100040384: a9bf7bfd    	stp	x29, x30, [sp, #-16]!
100040388: 910003fd    	mov	x29, sp
10004038c: f81f0ffb    	str	x27, [sp, #-16]!
100040390: a9bf6bf9    	stp	x25, x26, [sp, #-16]!
100040394: a9bf63f7    	stp	x23, x24, [sp, #-16]!
100040398: a9bf5bf5    	stp	x21, x22, [sp, #-16]!
10004039c: a9bf53f3    	stp	x19, x20, [sp, #-16]!
1000403a0: fc1f0fe8    	str	d8, [sp, #-16]!
1000403a4: d10483ff    	sub	sp, sp, #288
1000403a8: aa0203f9    	mov	x25, x2
1000403ac: aa0003fa    	mov	x26, x0
1000403b0: f9400036    	ldr	x22, [x1]
1000403b4: f9400420    	ldr	x0, [x1, #8]
1000403b8: 3cc18020    	ldur	q0, [x1, #24]
1000403bc: f9401833    	ldr	x19, [x1, #48]
1000403c0: f9401c22    	ldr	x2, [x1, #56]
1000403c4: 3cc48021    	ldur	q1, [x1, #72]
1000403c8: f9403034    	ldr	x20, [x1, #96]
1000403cc: f9403423    	ldr	x3, [x1, #104]
1000403d0: 3cc78022    	ldur	q2, [x1, #120]
1000403d4: f9404835    	ldr	x21, [x1, #144]
1000403d8: f9404c24    	ldr	x4, [x1, #152]
1000403dc: 3cca8023    	ldur	q3, [x1, #168]
1000403e0: f9406038    	ldr	x24, [x1, #192]
1000403e4: f9406437    	ldr	x23, [x1, #200]
1000403e8: aa0103fb    	mov	x27, x1
1000403ec: 9c004a24    	ldr	q4, 0x100040d30 <_mech_compact_borrowed_f64_packet_v1+0x9b0>
1000403f0: 6e241c00    	eor.16b	v0, v0, v4
1000403f4: 9c004a64    	ldr	q4, 0x100040d40 <_mech_compact_borrowed_f64_packet_v1+0x9c0>
1000403f8: 6e241c21    	eor.16b	v1, v1, v4
1000403fc: 4ea11c00    	orr.16b	v0, v0, v1
100040400: 9c004a81    	ldr	q1, 0x100040d50 <_mech_compact_borrowed_f64_packet_v1+0x9d0>
100040404: 6e211c41    	eor.16b	v1, v2, v1
100040408: 4ea11c00    	orr.16b	v0, v0, v1
10004040c: 9c004aa1    	ldr	q1, 0x100040d60 <_mech_compact_borrowed_f64_packet_v1+0x9e0>
100040410: 6e211c61    	eor.16b	v1, v3, v1
100040414: 4ea11c00    	orr.16b	v0, v0, v1
100040418: d2802c01    	mov	x1, #352
10004041c: ca010000    	eor	x0, x0, x1
100040420: d2803181    	mov	x1, #396
100040424: ca010041    	eor	x1, x2, x1
100040428: aa010000    	orr	x0, x0, x1
10004042c: d2803601    	mov	x1, #432
100040430: ca010061    	eor	x1, x3, x1
100040434: aa010000    	orr	x0, x0, x1
100040438: d2790481    	eor	x1, x4, #0x180
10004043c: aa010000    	orr	x0, x0, x1
100040440: 4e080c01    	dup.2d	v1, x0
100040444: 4ea11c00    	orr.16b	v0, v0, v1
100040448: 6ea0a400    	umaxp.4s	v0, v0, v0
10004044c: 4e083c00    	mov.d	x0, v0[0]
100040450: b5004640    	cbnz	x0, 0x100040d18 <_mech_compact_borrowed_f64_packet_v1+0x998>
100040454: d2803001    	mov	x1, #384
100040458: b0fffe22    	adrp	x2, 0x100005000 <_mech_compact_generic_borrowed_product+0x376c>
10004045c: 910cf042    	add	x2, x2, #828
100040460: aa1a03e0    	mov	x0, x26
100040464: d63f0040    	blr	x2
100040468: aa0103e8    	mov	x8, x1
10004046c: b40044e0    	cbz	x0, 0x100040d08 <_mech_compact_borrowed_f64_packet_v1+0x988>
100040470: d2800102    	mov	x2, #8
100040474: 4f00e400    	movi.16b	v0, #0
100040478: 9e670301    	fmov	d1, x24
10004047c: 4e080421    	dup.2d	v1, v1[0]
100040480: 910003e3    	mov	x3, sp
100040484: 9e6702e2    	fmov	d2, x23
100040488: 4e080442    	dup.2d	v2, v2[0]
10004048c: aa0003e4    	mov	x4, x0
100040490: fd4002db    	ldr	d27, [x22]
100040494: 9102c2c1    	add	x1, x22, #176
100040498: 4d40843b    	ld1.d	{ v27 }[1], [x1]
10004049c: ad400e64    	ldp	q4, q3, [x19]
1000404a0: 4fc49365    	fmul.2d	v5, v27, v4[0]
1000404a4: 4e65d406    	fadd.2d	v6, v0, v5
1000404a8: 4fc49b64    	fmul.2d	v4, v27, v4[1]
1000404ac: 4e64d411    	fadd.2d	v17, v0, v4
1000404b0: 4fc39364    	fmul.2d	v4, v27, v3[0]
1000404b4: 4e64d410    	fadd.2d	v16, v0, v4
1000404b8: 4fc39b63    	fmul.2d	v3, v27, v3[1]
1000404bc: 4e63d412    	fadd.2d	v18, v0, v3
1000404c0: ad410e64    	ldp	q4, q3, [x19, #32]
1000404c4: 4fc49365    	fmul.2d	v5, v27, v4[0]
1000404c8: 4e65d413    	fadd.2d	v19, v0, v5
1000404cc: 4fc49b64    	fmul.2d	v4, v27, v4[1]
1000404d0: 4e64d416    	fadd.2d	v22, v0, v4
1000404d4: 4fc39364    	fmul.2d	v4, v27, v3[0]
1000404d8: 4e64d419    	fadd.2d	v25, v0, v4
1000404dc: 4fc39b63    	fmul.2d	v3, v27, v3[1]
1000404e0: 4e63d41c    	fadd.2d	v28, v0, v3
1000404e4: ad421e64    	ldp	q4, q7, [x19, #64]
1000404e8: 4fc49363    	fmul.2d	v3, v27, v4[0]
1000404ec: 4e63d403    	fadd.2d	v3, v0, v3
1000404f0: 4fc49b64    	fmul.2d	v4, v27, v4[1]
1000404f4: 4e64d405    	fadd.2d	v5, v0, v4
1000404f8: 4fc79364    	fmul.2d	v4, v27, v7[0]
1000404fc: 4e64d404    	fadd.2d	v4, v0, v4
100040500: 4fc79b67    	fmul.2d	v7, v27, v7[1]
100040504: 4e67d407    	fadd.2d	v7, v0, v7
100040508: ad436275    	ldp	q21, q24, [x19, #96]
10004050c: 4fd59374    	fmul.2d	v20, v27, v21[0]
100040510: 4e74d414    	fadd.2d	v20, v0, v20
100040514: 4fd59b75    	fmul.2d	v21, v27, v21[1]
100040518: 4e75d417    	fadd.2d	v23, v0, v21
10004051c: 4fd89375    	fmul.2d	v21, v27, v24[0]
100040520: 4e75d415    	fadd.2d	v21, v0, v21
100040524: 4fd89b78    	fmul.2d	v24, v27, v24[1]
100040528: 4e78d418    	fadd.2d	v24, v0, v24
10004052c: 3dc0227d    	ldr	q29, [x19, #128]
100040530: 4fdd937a    	fmul.2d	v26, v27, v29[0]
100040534: 4e7ad41a    	fadd.2d	v26, v0, v26
100040538: 4fdd9b7b    	fmul.2d	v27, v27, v29[1]
10004053c: 4e7bd41b    	fadd.2d	v27, v0, v27
100040540: 910022c5    	add	x5, x22, #8
100040544: 91024266    	add	x6, x19, #144
100040548: d28002a7    	mov	x7, #21
10004054c: fd4000bd    	ldr	d29, [x5]
100040550: 9102c0a1    	add	x1, x5, #176
100040554: 4d40843d    	ld1.d	{ v29 }[1], [x1]
100040558: ad4078df    	ldp	q31, q30, [x6]
10004055c: 4fdf93a8    	fmul.2d	v8, v29, v31[0]
100040560: 4e68d4c6    	fadd.2d	v6, v6, v8
100040564: 4fdf9bbf    	fmul.2d	v31, v29, v31[1]
100040568: 4e7fd631    	fadd.2d	v17, v17, v31
10004056c: 4fde93bf    	fmul.2d	v31, v29, v30[0]
100040570: 4e7fd610    	fadd.2d	v16, v16, v31
100040574: 4fde9bbe    	fmul.2d	v30, v29, v30[1]
100040578: 4e7ed652    	fadd.2d	v18, v18, v30
10004057c: ad4178df    	ldp	q31, q30, [x6, #32]
100040580: 4fdf93a8    	fmul.2d	v8, v29, v31[0]
100040584: 4e68d673    	fadd.2d	v19, v19, v8
100040588: 4fdf9bbf    	fmul.2d	v31, v29, v31[1]
10004058c: 4e7fd6d6    	fadd.2d	v22, v22, v31
100040590: 4fde93bf    	fmul.2d	v31, v29, v30[0]
100040594: 4e7fd739    	fadd.2d	v25, v25, v31
100040598: 4fde9bbe    	fmul.2d	v30, v29, v30[1]
10004059c: 4e7ed79c    	fadd.2d	v28, v28, v30
1000405a0: ad4278df    	ldp	q31, q30, [x6, #64]
1000405a4: 4fdf93a8    	fmul.2d	v8, v29, v31[0]
1000405a8: 4e68d463    	fadd.2d	v3, v3, v8
1000405ac: 4fdf9bbf    	fmul.2d	v31, v29, v31[1]
1000405b0: 4e7fd4a5    	fadd.2d	v5, v5, v31
1000405b4: 4fde93bf    	fmul.2d	v31, v29, v30[0]
1000405b8: 4e7fd484    	fadd.2d	v4, v4, v31
1000405bc: 4fde9bbe    	fmul.2d	v30, v29, v30[1]
1000405c0: 4e7ed4e7    	fadd.2d	v7, v7, v30
1000405c4: ad4378df    	ldp	q31, q30, [x6, #96]
1000405c8: 4fdf93a8    	fmul.2d	v8, v29, v31[0]
1000405cc: 4e68d694    	fadd.2d	v20, v20, v8
1000405d0: 4fdf9bbf    	fmul.2d	v31, v29, v31[1]
1000405d4: 4e7fd6f7    	fadd.2d	v23, v23, v31
1000405d8: 4fde93bf    	fmul.2d	v31, v29, v30[0]
1000405dc: 4e7fd6b5    	fadd.2d	v21, v21, v31
1000405e0: 4fde9bbe    	fmul.2d	v30, v29, v30[1]
1000405e4: 4e7ed718    	fadd.2d	v24, v24, v30
1000405e8: 3dc020de    	ldr	q30, [x6, #128]
1000405ec: 4fde93bf    	fmul.2d	v31, v29, v30[0]
1000405f0: 4e7fd75a    	fadd.2d	v26, v26, v31
1000405f4: 4fde9bbd    	fmul.2d	v29, v29, v30[1]
1000405f8: 4e7dd77b    	fadd.2d	v27, v27, v29
1000405fc: d10004e7    	sub	x7, x7, #1
100040600: 910020a5    	add	x5, x5, #8
100040604: 910240c6    	add	x6, x6, #144
100040608: b5fffa27    	cbnz	x7, 0x10004054c <_mech_compact_borrowed_f64_packet_v1+0x1cc>
10004060c: 6e66dc26    	fmul.2d	v6, v1, v6
100040610: 6e71dc31    	fmul.2d	v17, v1, v17
100040614: ad004466    	stp	q6, q17, [x3]
100040618: 6e70dc26    	fmul.2d	v6, v1, v16
10004061c: 6e72dc30    	fmul.2d	v16, v1, v18
100040620: ad014066    	stp	q6, q16, [x3, #32]
100040624: 6e73dc26    	fmul.2d	v6, v1, v19
100040628: 6e76dc30    	fmul.2d	v16, v1, v22
10004062c: ad024066    	stp	q6, q16, [x3, #64]
100040630: 6e79dc26    	fmul.2d	v6, v1, v25
100040634: 6e7cdc30    	fmul.2d	v16, v1, v28
100040638: ad034066    	stp	q6, q16, [x3, #96]
10004063c: 6e63dc23    	fmul.2d	v3, v1, v3
100040640: 6e65dc25    	fmul.2d	v5, v1, v5
100040644: ad041463    	stp	q3, q5, [x3, #128]
100040648: 6e64dc23    	fmul.2d	v3, v1, v4
10004064c: 6e67dc24    	fmul.2d	v4, v1, v7
100040650: ad051063    	stp	q3, q4, [x3, #160]
100040654: 6e74dc23    	fmul.2d	v3, v1, v20
100040658: 6e77dc24    	fmul.2d	v4, v1, v23
10004065c: ad061063    	stp	q3, q4, [x3, #192]
100040660: 6e75dc23    	fmul.2d	v3, v1, v21
100040664: 6e78dc24    	fmul.2d	v4, v1, v24
100040668: ad071063    	stp	q3, q4, [x3, #224]
10004066c: 6e7adc23    	fmul.2d	v3, v1, v26
100040670: 6e7bdc24    	fmul.2d	v4, v1, v27
100040674: ad081063    	stp	q3, q4, [x3, #256]
100040678: d2800005    	mov	x5, #0
10004067c: 3cc003f2    	ldur	q18, [sp]
100040680: 8b050e86    	add	x6, x20, x5, lsl #3
100040684: ad401cc5    	ldp	q5, q7, [x6]
100040688: 4fc59244    	fmul.2d	v4, v18, v5[0]
10004068c: 4e64d404    	fadd.2d	v4, v0, v4
100040690: 4fc59a45    	fmul.2d	v5, v18, v5[1]
100040694: 4e65d405    	fadd.2d	v5, v0, v5
100040698: 4fc79246    	fmul.2d	v6, v18, v7[0]
10004069c: 4e66d406    	fadd.2d	v6, v0, v6
1000406a0: 4fc79a47    	fmul.2d	v7, v18, v7[1]
1000406a4: 4e67d407    	fadd.2d	v7, v0, v7
1000406a8: ad414cd0    	ldp	q16, q19, [x6, #32]
1000406ac: 4fd09243    	fmul.2d	v3, v18, v16[0]
1000406b0: 4e63d403    	fadd.2d	v3, v0, v3
1000406b4: 4fd09a50    	fmul.2d	v16, v18, v16[1]
1000406b8: 4e70d410    	fadd.2d	v16, v0, v16
1000406bc: 4fd39251    	fmul.2d	v17, v18, v19[0]
1000406c0: 4e71d411    	fadd.2d	v17, v0, v17
1000406c4: 4fd39a52    	fmul.2d	v18, v18, v19[1]
1000406c8: 4e72d412    	fadd.2d	v18, v0, v18
1000406cc: 3cc103f3    	ldur	q19, [sp, #16]
1000406d0: ad4650d5    	ldp	q21, q20, [x6, #192]
1000406d4: 4fd59276    	fmul.2d	v22, v19, v21[0]
1000406d8: 4e76d484    	fadd.2d	v4, v4, v22
1000406dc: 4fd59a75    	fmul.2d	v21, v19, v21[1]
1000406e0: 4e75d4a5    	fadd.2d	v5, v5, v21
1000406e4: 4fd49275    	fmul.2d	v21, v19, v20[0]
1000406e8: 4e75d4c6    	fadd.2d	v6, v6, v21
1000406ec: 4fd49a74    	fmul.2d	v20, v19, v20[1]
1000406f0: 4e74d4e7    	fadd.2d	v7, v7, v20
1000406f4: ad4750d5    	ldp	q21, q20, [x6, #224]
1000406f8: 4fd59276    	fmul.2d	v22, v19, v21[0]
1000406fc: 4e76d463    	fadd.2d	v3, v3, v22
100040700: 4fd59a75    	fmul.2d	v21, v19, v21[1]
100040704: 4e75d610    	fadd.2d	v16, v16, v21
100040708: 4fd49275    	fmul.2d	v21, v19, v20[0]
10004070c: 4e75d631    	fadd.2d	v17, v17, v21
100040710: 4fd49a73    	fmul.2d	v19, v19, v20[1]
100040714: 4e73d652    	fadd.2d	v18, v18, v19
100040718: 3cc203f3    	ldur	q19, [sp, #32]
10004071c: ad4c50d5    	ldp	q21, q20, [x6, #384]
100040720: 4fd59276    	fmul.2d	v22, v19, v21[0]
100040724: 4e76d484    	fadd.2d	v4, v4, v22
100040728: 4fd59a75    	fmul.2d	v21, v19, v21[1]
10004072c: 4e75d4a5    	fadd.2d	v5, v5, v21
100040730: 4fd49275    	fmul.2d	v21, v19, v20[0]
100040734: 4e75d4c6    	fadd.2d	v6, v6, v21
100040738: 4fd49a74    	fmul.2d	v20, v19, v20[1]
10004073c: 4e74d4e7    	fadd.2d	v7, v7, v20
100040740: ad4d50d5    	ldp	q21, q20, [x6, #416]
100040744: 4fd59276    	fmul.2d	v22, v19, v21[0]
100040748: 4e76d463    	fadd.2d	v3, v3, v22
10004074c: 4fd59a75    	fmul.2d	v21, v19, v21[1]
100040750: 4e75d610    	fadd.2d	v16, v16, v21
100040754: 4fd49275    	fmul.2d	v21, v19, v20[0]
100040758: 4e75d631    	fadd.2d	v17, v17, v21
10004075c: 4fd49a73    	fmul.2d	v19, v19, v20[1]
100040760: 4e73d652    	fadd.2d	v18, v18, v19
100040764: 3cc303f3    	ldur	q19, [sp, #48]
100040768: ad5250d5    	ldp	q21, q20, [x6, #576]
10004076c: 4fd59276    	fmul.2d	v22, v19, v21[0]
100040770: 4e76d484    	fadd.2d	v4, v4, v22
100040774: 4fd59a75    	fmul.2d	v21, v19, v21[1]
100040778: 4e75d4a5    	fadd.2d	v5, v5, v21
10004077c: 4fd49275    	fmul.2d	v21, v19, v20[0]
100040780: 4e75d4c6    	fadd.2d	v6, v6, v21
100040784: 4fd49a74    	fmul.2d	v20, v19, v20[1]
100040788: 4e74d4e7    	fadd.2d	v7, v7, v20
10004078c: ad5350d5    	ldp	q21, q20, [x6, #608]
100040790: 4fd59276    	fmul.2d	v22, v19, v21[0]
100040794: 4e76d463    	fadd.2d	v3, v3, v22
100040798: 4fd59a75    	fmul.2d	v21, v19, v21[1]
10004079c: 4e75d610    	fadd.2d	v16, v16, v21
1000407a0: 4fd49275    	fmul.2d	v21, v19, v20[0]
1000407a4: 4e75d631    	fadd.2d	v17, v17, v21
1000407a8: 4fd49a73    	fmul.2d	v19, v19, v20[1]
1000407ac: 4e73d652    	fadd.2d	v18, v18, v19
1000407b0: 3cc403f4    	ldur	q20, [sp, #64]
1000407b4: ad584cd5    	ldp	q21, q19, [x6, #768]
1000407b8: 4fd59296    	fmul.2d	v22, v20, v21[0]
1000407bc: 4e76d484    	fadd.2d	v4, v4, v22
1000407c0: 4fd59a95    	fmul.2d	v21, v20, v21[1]
1000407c4: 4e75d4a5    	fadd.2d	v5, v5, v21
1000407c8: 4fd39295    	fmul.2d	v21, v20, v19[0]
1000407cc: 4e75d4c6    	fadd.2d	v6, v6, v21
1000407d0: 4fd39a93    	fmul.2d	v19, v20, v19[1]
1000407d4: 4e73d4e7    	fadd.2d	v7, v7, v19
1000407d8: ad5954d6    	ldp	q22, q21, [x6, #800]
1000407dc: 4fd69293    	fmul.2d	v19, v20, v22[0]
1000407e0: 4e73d473    	fadd.2d	v19, v3, v19
1000407e4: 4fd69a83    	fmul.2d	v3, v20, v22[1]
1000407e8: 4e63d610    	fadd.2d	v16, v16, v3
1000407ec: 4fd59283    	fmul.2d	v3, v20, v21[0]
1000407f0: 4e63d631    	fadd.2d	v17, v17, v3
1000407f4: 4fd59a83    	fmul.2d	v3, v20, v21[1]
1000407f8: 4e63d652    	fadd.2d	v18, v18, v3
1000407fc: 3cc503f4    	ldur	q20, [sp, #80]
100040800: ad5e54d6    	ldp	q22, q21, [x6, #960]
100040804: 4fd69283    	fmul.2d	v3, v20, v22[0]
100040808: 4e63d483    	fadd.2d	v3, v4, v3
10004080c: 4fd69a84    	fmul.2d	v4, v20, v22[1]
100040810: 4e64d4a4    	fadd.2d	v4, v5, v4
100040814: 4fd59285    	fmul.2d	v5, v20, v21[0]
100040818: 4e65d4c5    	fadd.2d	v5, v6, v5
10004081c: 4fd59a86    	fmul.2d	v6, v20, v21[1]
100040820: 4e66d4e6    	fadd.2d	v6, v7, v6
100040824: ad5f54d6    	ldp	q22, q21, [x6, #992]
100040828: 4fd69287    	fmul.2d	v7, v20, v22[0]
10004082c: 4e67d667    	fadd.2d	v7, v19, v7
100040830: 4fd69a93    	fmul.2d	v19, v20, v22[1]
100040834: 4e73d610    	fadd.2d	v16, v16, v19
100040838: 4fd59293    	fmul.2d	v19, v20, v21[0]
10004083c: 4e73d631    	fadd.2d	v17, v17, v19
100040840: 4fd59a93    	fmul.2d	v19, v20, v21[1]
100040844: 4e73d652    	fadd.2d	v18, v18, v19
100040848: 3cc603f3    	ldur	q19, [sp, #96]
10004084c: 911200c7    	add	x7, x6, #1152
100040850: ad4050f5    	ldp	q21, q20, [x7]
100040854: 4fd59276    	fmul.2d	v22, v19, v21[0]
100040858: 4e76d463    	fadd.2d	v3, v3, v22
10004085c: 4fd59a75    	fmul.2d	v21, v19, v21[1]
100040860: 4e75d484    	fadd.2d	v4, v4, v21
100040864: 4fd49275    	fmul.2d	v21, v19, v20[0]
100040868: 4e75d4a5    	fadd.2d	v5, v5, v21
10004086c: 4fd49a74    	fmul.2d	v20, v19, v20[1]
100040870: 4e74d4c6    	fadd.2d	v6, v6, v20
100040874: ad4150f5    	ldp	q21, q20, [x7, #32]
100040878: 4fd59276    	fmul.2d	v22, v19, v21[0]
10004087c: 4e76d4e7    	fadd.2d	v7, v7, v22
100040880: 4fd59a75    	fmul.2d	v21, v19, v21[1]
100040884: 4e75d610    	fadd.2d	v16, v16, v21
100040888: 4fd49275    	fmul.2d	v21, v19, v20[0]
10004088c: 4e75d631    	fadd.2d	v17, v17, v21
100040890: 4fd49a73    	fmul.2d	v19, v19, v20[1]
100040894: 4e73d652    	fadd.2d	v18, v18, v19
100040898: 3cc703f3    	ldur	q19, [sp, #112]
10004089c: ad4650f5    	ldp	q21, q20, [x7, #192]
1000408a0: 4fd59276    	fmul.2d	v22, v19, v21[0]
1000408a4: 4e76d463    	fadd.2d	v3, v3, v22
1000408a8: 4fd59a75    	fmul.2d	v21, v19, v21[1]
1000408ac: 4e75d484    	fadd.2d	v4, v4, v21
1000408b0: 4fd49275    	fmul.2d	v21, v19, v20[0]
1000408b4: 4e75d4a5    	fadd.2d	v5, v5, v21
1000408b8: 4fd49a74    	fmul.2d	v20, v19, v20[1]
1000408bc: 4e74d4c6    	fadd.2d	v6, v6, v20
1000408c0: ad4750f5    	ldp	q21, q20, [x7, #224]
1000408c4: 4fd59276    	fmul.2d	v22, v19, v21[0]
1000408c8: 4e76d4e7    	fadd.2d	v7, v7, v22
1000408cc: 4fd59a75    	fmul.2d	v21, v19, v21[1]
1000408d0: 4e75d610    	fadd.2d	v16, v16, v21
1000408d4: 4fd49275    	fmul.2d	v21, v19, v20[0]
1000408d8: 4e75d631    	fadd.2d	v17, v17, v21
1000408dc: 4fd49a73    	fmul.2d	v19, v19, v20[1]
1000408e0: 4e73d652    	fadd.2d	v18, v18, v19
1000408e4: 3cc803f3    	ldur	q19, [sp, #128]
1000408e8: ad4c50f5    	ldp	q21, q20, [x7, #384]
1000408ec: 4fd59276    	fmul.2d	v22, v19, v21[0]
1000408f0: 4e76d463    	fadd.2d	v3, v3, v22
1000408f4: 4fd59a75    	fmul.2d	v21, v19, v21[1]
1000408f8: 4e75d484    	fadd.2d	v4, v4, v21
1000408fc: 4fd49275    	fmul.2d	v21, v19, v20[0]
100040900: 4e75d4a5    	fadd.2d	v5, v5, v21
100040904: 4fd49a74    	fmul.2d	v20, v19, v20[1]
100040908: 4e74d4c6    	fadd.2d	v6, v6, v20
10004090c: ad4d50f5    	ldp	q21, q20, [x7, #416]
100040910: 4fd59276    	fmul.2d	v22, v19, v21[0]
100040914: 4e76d4e7    	fadd.2d	v7, v7, v22
100040918: 4fd59a75    	fmul.2d	v21, v19, v21[1]
10004091c: 4e75d610    	fadd.2d	v16, v16, v21
100040920: 4fd49275    	fmul.2d	v21, v19, v20[0]
100040924: 4e75d631    	fadd.2d	v17, v17, v21
100040928: 4fd49a73    	fmul.2d	v19, v19, v20[1]
10004092c: 4e73d652    	fadd.2d	v18, v18, v19
100040930: 3cc903f3    	ldur	q19, [sp, #144]
100040934: ad5250f5    	ldp	q21, q20, [x7, #576]
100040938: 4fd59276    	fmul.2d	v22, v19, v21[0]
10004093c: 4e76d463    	fadd.2d	v3, v3, v22
100040940: 4fd59a75    	fmul.2d	v21, v19, v21[1]
100040944: 4e75d484    	fadd.2d	v4, v4, v21
100040948: 4fd49275    	fmul.2d	v21, v19, v20[0]
10004094c: 4e75d4a5    	fadd.2d	v5, v5, v21
100040950: 4fd49a74    	fmul.2d	v20, v19, v20[1]
100040954: 4e74d4c6    	fadd.2d	v6, v6, v20
100040958: ad5350f5    	ldp	q21, q20, [x7, #608]
10004095c: 4fd59276    	fmul.2d	v22, v19, v21[0]
100040960: 4e76d4e7    	fadd.2d	v7, v7, v22
100040964: 4fd59a75    	fmul.2d	v21, v19, v21[1]
100040968: 4e75d610    	fadd.2d	v16, v16, v21
10004096c: 4fd49275    	fmul.2d	v21, v19, v20[0]
100040970: 4e75d631    	fadd.2d	v17, v17, v21
100040974: 4fd49a73    	fmul.2d	v19, v19, v20[1]
100040978: 4e73d652    	fadd.2d	v18, v18, v19
10004097c: 3cca03f3    	ldur	q19, [sp, #160]
100040980: ad5850f5    	ldp	q21, q20, [x7, #768]
100040984: 4fd59276    	fmul.2d	v22, v19, v21[0]
100040988: 4e76d463    	fadd.2d	v3, v3, v22
10004098c: 4fd59a75    	fmul.2d	v21, v19, v21[1]
100040990: 4e75d484    	fadd.2d	v4, v4, v21
100040994: 4fd49275    	fmul.2d	v21, v19, v20[0]
100040998: 4e75d4a5    	fadd.2d	v5, v5, v21
10004099c: 4fd49a74    	fmul.2d	v20, v19, v20[1]
1000409a0: 4e74d4c6    	fadd.2d	v6, v6, v20
1000409a4: ad5950f5    	ldp	q21, q20, [x7, #800]
1000409a8: 4fd59276    	fmul.2d	v22, v19, v21[0]
1000409ac: 4e76d4e7    	fadd.2d	v7, v7, v22
1000409b0: 4fd59a75    	fmul.2d	v21, v19, v21[1]
1000409b4: 4e75d610    	fadd.2d	v16, v16, v21
1000409b8: 4fd49275    	fmul.2d	v21, v19, v20[0]
1000409bc: 4e75d631    	fadd.2d	v17, v17, v21
1000409c0: 4fd49a73    	fmul.2d	v19, v19, v20[1]
1000409c4: 4e73d652    	fadd.2d	v18, v18, v19
1000409c8: 3ccb03f3    	ldur	q19, [sp, #176]
1000409cc: ad5e50f5    	ldp	q21, q20, [x7, #960]
1000409d0: 4fd59276    	fmul.2d	v22, v19, v21[0]
1000409d4: 4e76d463    	fadd.2d	v3, v3, v22
1000409d8: 4fd59a75    	fmul.2d	v21, v19, v21[1]
1000409dc: 4e75d484    	fadd.2d	v4, v4, v21
1000409e0: 4fd49275    	fmul.2d	v21, v19, v20[0]
1000409e4: 4e75d4a5    	fadd.2d	v5, v5, v21
1000409e8: 4fd49a74    	fmul.2d	v20, v19, v20[1]
1000409ec: 4e74d4c6    	fadd.2d	v6, v6, v20
1000409f0: ad5f50f5    	ldp	q21, q20, [x7, #992]
1000409f4: 4fd59276    	fmul.2d	v22, v19, v21[0]
1000409f8: 4e76d4e7    	fadd.2d	v7, v7, v22
1000409fc: 4fd59a75    	fmul.2d	v21, v19, v21[1]
100040a00: 4e75d610    	fadd.2d	v16, v16, v21
100040a04: 4fd49275    	fmul.2d	v21, v19, v20[0]
100040a08: 4e75d631    	fadd.2d	v17, v17, v21
100040a0c: 4fd49a73    	fmul.2d	v19, v19, v20[1]
100040a10: 4e73d652    	fadd.2d	v18, v18, v19
100040a14: 3ccc03f3    	ldur	q19, [sp, #192]
100040a18: 912400c6    	add	x6, x6, #2304
100040a1c: ad4050d5    	ldp	q21, q20, [x6]
100040a20: 4fd59276    	fmul.2d	v22, v19, v21[0]
100040a24: 4e76d463    	fadd.2d	v3, v3, v22
100040a28: 4fd59a75    	fmul.2d	v21, v19, v21[1]
100040a2c: 4e75d484    	fadd.2d	v4, v4, v21
100040a30: 4fd49275    	fmul.2d	v21, v19, v20[0]
100040a34: 4e75d4a5    	fadd.2d	v5, v5, v21
100040a38: 4fd49a74    	fmul.2d	v20, v19, v20[1]
100040a3c: 4e74d4c6    	fadd.2d	v6, v6, v20
100040a40: ad4150d5    	ldp	q21, q20, [x6, #32]
100040a44: 4fd59276    	fmul.2d	v22, v19, v21[0]
100040a48: 4e76d4e7    	fadd.2d	v7, v7, v22
100040a4c: 4fd59a75    	fmul.2d	v21, v19, v21[1]
100040a50: 4e75d610    	fadd.2d	v16, v16, v21
100040a54: 4fd49275    	fmul.2d	v21, v19, v20[0]
100040a58: 4e75d631    	fadd.2d	v17, v17, v21
100040a5c: 4fd49a73    	fmul.2d	v19, v19, v20[1]
100040a60: 4e73d652    	fadd.2d	v18, v18, v19
100040a64: 3ccd03f3    	ldur	q19, [sp, #208]
100040a68: ad4650d5    	ldp	q21, q20, [x6, #192]
100040a6c: 4fd59276    	fmul.2d	v22, v19, v21[0]
100040a70: 4e76d463    	fadd.2d	v3, v3, v22
100040a74: 4fd59a75    	fmul.2d	v21, v19, v21[1]
100040a78: 4e75d484    	fadd.2d	v4, v4, v21
100040a7c: 4fd49275    	fmul.2d	v21, v19, v20[0]
100040a80: 4e75d4a5    	fadd.2d	v5, v5, v21
100040a84: 4fd49a74    	fmul.2d	v20, v19, v20[1]
100040a88: 4e74d4c6    	fadd.2d	v6, v6, v20
100040a8c: ad4750d5    	ldp	q21, q20, [x6, #224]
100040a90: 4fd59276    	fmul.2d	v22, v19, v21[0]
100040a94: 4e76d4e7    	fadd.2d	v7, v7, v22
100040a98: 4fd59a75    	fmul.2d	v21, v19, v21[1]
100040a9c: 4e75d610    	fadd.2d	v16, v16, v21
100040aa0: 4fd49275    	fmul.2d	v21, v19, v20[0]
100040aa4: 4e75d631    	fadd.2d	v17, v17, v21
100040aa8: 4fd49a73    	fmul.2d	v19, v19, v20[1]
100040aac: 4e73d652    	fadd.2d	v18, v18, v19
100040ab0: 3cce03f3    	ldur	q19, [sp, #224]
100040ab4: ad4c50d5    	ldp	q21, q20, [x6, #384]
100040ab8: 4fd59276    	fmul.2d	v22, v19, v21[0]
100040abc: 4e76d463    	fadd.2d	v3, v3, v22
100040ac0: 4fd59a75    	fmul.2d	v21, v19, v21[1]
100040ac4: 4e75d484    	fadd.2d	v4, v4, v21
100040ac8: 4fd49275    	fmul.2d	v21, v19, v20[0]
100040acc: 4e75d4a5    	fadd.2d	v5, v5, v21
100040ad0: 4fd49a74    	fmul.2d	v20, v19, v20[1]
100040ad4: 4e74d4c6    	fadd.2d	v6, v6, v20
100040ad8: ad4d50d5    	ldp	q21, q20, [x6, #416]
100040adc: 4fd59276    	fmul.2d	v22, v19, v21[0]
100040ae0: 4e76d4e7    	fadd.2d	v7, v7, v22
100040ae4: 4fd59a75    	fmul.2d	v21, v19, v21[1]
100040ae8: 4e75d610    	fadd.2d	v16, v16, v21
100040aec: 4fd49275    	fmul.2d	v21, v19, v20[0]
100040af0: 4e75d631    	fadd.2d	v17, v17, v21
100040af4: 4fd49a73    	fmul.2d	v19, v19, v20[1]
100040af8: 4e73d652    	fadd.2d	v18, v18, v19
100040afc: 3ccf03f3    	ldur	q19, [sp, #240]
100040b00: ad5250d5    	ldp	q21, q20, [x6, #576]
100040b04: 4fd59276    	fmul.2d	v22, v19, v21[0]
100040b08: 4e76d463    	fadd.2d	v3, v3, v22
100040b0c: 4fd59a75    	fmul.2d	v21, v19, v21[1]
100040b10: 4e75d484    	fadd.2d	v4, v4, v21
100040b14: 4fd49275    	fmul.2d	v21, v19, v20[0]
100040b18: 4e75d4a5    	fadd.2d	v5, v5, v21
100040b1c: 4fd49a74    	fmul.2d	v20, v19, v20[1]
100040b20: 4e74d4c6    	fadd.2d	v6, v6, v20
100040b24: ad5350d5    	ldp	q21, q20, [x6, #608]
100040b28: 4fd59276    	fmul.2d	v22, v19, v21[0]
100040b2c: 4e76d4e7    	fadd.2d	v7, v7, v22
100040b30: 4fd59a75    	fmul.2d	v21, v19, v21[1]
100040b34: 4e75d610    	fadd.2d	v16, v16, v21
100040b38: 4fd49275    	fmul.2d	v21, v19, v20[0]
100040b3c: 4e75d631    	fadd.2d	v17, v17, v21
100040b40: 4fd49a73    	fmul.2d	v19, v19, v20[1]
100040b44: 4e73d652    	fadd.2d	v18, v18, v19
100040b48: 3dc043f6    	ldr	q22, [sp, #256]
100040b4c: ad584cd4    	ldp	q20, q19, [x6, #768]
100040b50: 4fd492d5    	fmul.2d	v21, v22, v20[0]
100040b54: 4e75d463    	fadd.2d	v3, v3, v21
100040b58: 4fd49ad4    	fmul.2d	v20, v22, v20[1]
100040b5c: 4e74d484    	fadd.2d	v4, v4, v20
100040b60: 4fd392d4    	fmul.2d	v20, v22, v19[0]
100040b64: 4e74d4a5    	fadd.2d	v5, v5, v20
100040b68: 4fd39ad3    	fmul.2d	v19, v22, v19[1]
100040b6c: 4e73d4c6    	fadd.2d	v6, v6, v19
100040b70: ad595cd4    	ldp	q20, q23, [x6, #800]
100040b74: 4fd492d3    	fmul.2d	v19, v22, v20[0]
100040b78: 4e73d4f3    	fadd.2d	v19, v7, v19
100040b7c: 4fd49ac7    	fmul.2d	v7, v22, v20[1]
100040b80: 4e67d614    	fadd.2d	v20, v16, v7
100040b84: 4fd792c7    	fmul.2d	v7, v22, v23[0]
100040b88: 4e67d635    	fadd.2d	v21, v17, v7
100040b8c: 4fd79ac7    	fmul.2d	v7, v22, v23[1]
100040b90: 4e67d656    	fadd.2d	v22, v18, v7
100040b94: 3dc047f7    	ldr	q23, [sp, #272]
100040b98: ad5e48d0    	ldp	q16, q18, [x6, #960]
100040b9c: 4fd092e7    	fmul.2d	v7, v23, v16[0]
100040ba0: 4e67d467    	fadd.2d	v7, v3, v7
100040ba4: 4fd09ae3    	fmul.2d	v3, v23, v16[1]
100040ba8: 4e63d491    	fadd.2d	v17, v4, v3
100040bac: 4fd292e3    	fmul.2d	v3, v23, v18[0]
100040bb0: 4e63d4b0    	fadd.2d	v16, v5, v3
100040bb4: 4fd29ae3    	fmul.2d	v3, v23, v18[1]
100040bb8: 4e63d4d2    	fadd.2d	v18, v6, v3
100040bbc: ad5f18c4    	ldp	q4, q6, [x6, #992]
100040bc0: 4fc492e3    	fmul.2d	v3, v23, v4[0]
100040bc4: 4e63d663    	fadd.2d	v3, v19, v3
100040bc8: 4fc49ae4    	fmul.2d	v4, v23, v4[1]
100040bcc: 4e64d685    	fadd.2d	v5, v20, v4
100040bd0: 4fc692e4    	fmul.2d	v4, v23, v6[0]
100040bd4: 4e64d6a4    	fadd.2d	v4, v21, v4
100040bd8: 4fc69ae6    	fmul.2d	v6, v23, v6[1]
100040bdc: 4e66d6c6    	fadd.2d	v6, v22, v6
100040be0: 8b050ea1    	add	x1, x21, x5, lsl #3
100040be4: ad404c3f    	ldp	q31, q19, [x1]
100040be8: 4ed118f4    	uzp1.2d	v20, v7, v17
100040bec: 6e7fdc5f    	fmul.2d	v31, v2, v31
100040bf0: 4e7fd69f    	fadd.2d	v31, v20, v31
100040bf4: 4ed21a14    	uzp1.2d	v20, v16, v18
100040bf8: 6e73dc53    	fmul.2d	v19, v2, v19
100040bfc: 4e73d693    	fadd.2d	v19, v20, v19
100040c00: 8b050c86    	add	x6, x4, x5, lsl #3
100040c04: ad004cdf    	stp	q31, q19, [x6]
100040c08: ad464c3f    	ldp	q31, q19, [x1, #192]
100040c0c: 4ed158e7    	uzp2.2d	v7, v7, v17
100040c10: 6e7fdc5f    	fmul.2d	v31, v2, v31
100040c14: 4e7fd4ff    	fadd.2d	v31, v7, v31
100040c18: 4ed25a07    	uzp2.2d	v7, v16, v18
100040c1c: 6e73dc50    	fmul.2d	v16, v2, v19
100040c20: 4e70d4e7    	fadd.2d	v7, v7, v16
100040c24: ad061cdf    	stp	q31, q7, [x6, #192]
100040c28: ad411c3f    	ldp	q31, q7, [x1, #32]
100040c2c: 4ec51870    	uzp1.2d	v16, v3, v5
100040c30: 6e7fdc5f    	fmul.2d	v31, v2, v31
100040c34: 4e7fd61f    	fadd.2d	v31, v16, v31
100040c38: 4ec61890    	uzp1.2d	v16, v4, v6
100040c3c: 6e67dc47    	fmul.2d	v7, v2, v7
100040c40: 4e67d607    	fadd.2d	v7, v16, v7
100040c44: ad011cdf    	stp	q31, q7, [x6, #32]
100040c48: ad471c3f    	ldp	q31, q7, [x1, #224]
100040c4c: 4ec55863    	uzp2.2d	v3, v3, v5
100040c50: 6e7fdc5f    	fmul.2d	v31, v2, v31
100040c54: 4e7fd47f    	fadd.2d	v31, v3, v31
100040c58: 4ec65883    	uzp2.2d	v3, v4, v6
100040c5c: 6e67dc44    	fmul.2d	v4, v2, v7
100040c60: 4e64d463    	fadd.2d	v3, v3, v4
100040c64: ad070cdf    	stp	q31, q3, [x6, #224]
100040c68: 910020a5    	add	x5, x5, #8
100040c6c: f10060bf    	cmp	x5, #24
100040c70: 54ffd063    	b.lo	0x10004067c <_mech_compact_borrowed_f64_packet_v1+0x2fc>
100040c74: d1000442    	sub	x2, x2, #1
100040c78: 910582d6    	add	x22, x22, #352
100040c7c: 91060084    	add	x4, x4, #384
100040c80: 910602b5    	add	x21, x21, #384
100040c84: b5ffc062    	cbnz	x2, 0x100040490 <_mech_compact_borrowed_f64_packet_v1+0x110>
100040c88: aa1903e2    	mov	x2, x25
100040c8c: f9000040    	str	x0, [x2]
100040c90: d2803000    	mov	x0, #384
100040c94: f9000440    	str	x0, [x2, #8]
100040c98: f9000840    	str	x0, [x2, #16]
100040c9c: d2800200    	mov	x0, #16
100040ca0: f9000c40    	str	x0, [x2, #24]
100040ca4: d2800300    	mov	x0, #24
100040ca8: f9001040    	str	x0, [x2, #32]
100040cac: aa0803e1    	mov	x1, x8
100040cb0: f9001441    	str	x1, [x2, #40]
100040cb4: d2800001    	mov	x1, #0
100040cb8: aa0103e0    	mov	x0, x1
100040cbc: 910483ff    	add	sp, sp, #288
100040cc0: fc4107e8    	ldr	d8, [sp], #16
100040cc4: a8c153f3    	ldp	x19, x20, [sp], #16
100040cc8: a8c15bf5    	ldp	x21, x22, [sp], #16
100040ccc: a8c163f7    	ldp	x23, x24, [sp], #16
100040cd0: a8c16bf9    	ldp	x25, x26, [sp], #16
100040cd4: f84107fb    	ldr	x27, [sp], #16
100040cd8: a8c17bfd    	ldp	x29, x30, [sp], #16
100040cdc: d65f0fff    	retab
100040ce0: 97ffefc8    	bl	0x10003cc00 <_mech_compact_generic_borrowed_product>
100040ce4: 910483ff    	add	sp, sp, #288
100040ce8: fc4107e8    	ldr	d8, [sp], #16
100040cec: a8c153f3    	ldp	x19, x20, [sp], #16
100040cf0: a8c15bf5    	ldp	x21, x22, [sp], #16
100040cf4: a8c163f7    	ldp	x23, x24, [sp], #16
100040cf8: a8c16bf9    	ldp	x25, x26, [sp], #16
100040cfc: f84107fb    	ldr	x27, [sp], #16
100040d00: a8c17bfd    	ldp	x29, x30, [sp], #16
100040d04: d65f0fff    	retab
100040d08: aa1a03e0    	mov	x0, x26
100040d0c: aa1b03e1    	mov	x1, x27
100040d10: aa1903e2    	mov	x2, x25
100040d14: 17fffff3    	b	0x100040ce0 <_mech_compact_borrowed_f64_packet_v1+0x960>
100040d18: aa1903e2    	mov	x2, x25
100040d1c: aa1a03e0    	mov	x0, x26
100040d20: aa1b03e1    	mov	x1, x27
100040d24: 17ffffef    	b	0x100040ce0 <_mech_compact_borrowed_f64_packet_v1+0x960>
		...
100040d30: 00000010    	udf	#16
100040d34: 00000000    	udf	#0
100040d38: 00000016    	udf	#22
100040d3c: 00000000    	udf	#0
100040d40: 00000016    	udf	#22
100040d44: 00000000    	udf	#0
100040d48: 00000012    	udf	#18
100040d4c: 00000000    	udf	#0
100040d50: 00000012    	udf	#18
100040d54: 00000000    	udf	#0
100040d58: 00000018    	udf	#24
100040d5c: 00000000    	udf	#0
100040d60: 00000010    	udf	#16
100040d64: 00000000    	udf	#0
100040d68: 00000018    	udf	#24
100040d6c: 00000000    	udf	#0
