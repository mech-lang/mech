
/private/tmp/mech-polybench-connected-register-products/all-entry/2mm/original/worker:	file format mach-o arm64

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
1000403a0: 6dbf3fee    	stp	d14, d15, [sp, #-16]!
1000403a4: 6dbf37ec    	stp	d12, d13, [sp, #-16]!
1000403a8: 6dbf2fea    	stp	d10, d11, [sp, #-16]!
1000403ac: 6dbf27e8    	stp	d8, d9, [sp, #-16]!
1000403b0: d10043ff    	sub	sp, sp, #16
1000403b4: aa0203f9    	mov	x25, x2
1000403b8: aa0003fa    	mov	x26, x0
1000403bc: f9400036    	ldr	x22, [x1]
1000403c0: f9400420    	ldr	x0, [x1, #8]
1000403c4: 3cc18020    	ldur	q0, [x1, #24]
1000403c8: f9401833    	ldr	x19, [x1, #48]
1000403cc: f9401c22    	ldr	x2, [x1, #56]
1000403d0: 3cc48021    	ldur	q1, [x1, #72]
1000403d4: f9403034    	ldr	x20, [x1, #96]
1000403d8: f9403423    	ldr	x3, [x1, #104]
1000403dc: 3cc78022    	ldur	q2, [x1, #120]
1000403e0: f9404835    	ldr	x21, [x1, #144]
1000403e4: f9404c24    	ldr	x4, [x1, #152]
1000403e8: 3cca8023    	ldur	q3, [x1, #168]
1000403ec: f9406038    	ldr	x24, [x1, #192]
1000403f0: f9406437    	ldr	x23, [x1, #200]
1000403f4: aa0103fb    	mov	x27, x1
1000403f8: 9c004a44    	ldr	q4, 0x100040d40 <_mech_compact_borrowed_f64_packet_v1+0x9c0>
1000403fc: 6e241c00    	eor.16b	v0, v0, v4
100040400: 9c004a84    	ldr	q4, 0x100040d50 <_mech_compact_borrowed_f64_packet_v1+0x9d0>
100040404: 6e241c21    	eor.16b	v1, v1, v4
100040408: 4ea11c00    	orr.16b	v0, v0, v1
10004040c: 9c004aa1    	ldr	q1, 0x100040d60 <_mech_compact_borrowed_f64_packet_v1+0x9e0>
100040410: 6e211c41    	eor.16b	v1, v2, v1
100040414: 4ea11c00    	orr.16b	v0, v0, v1
100040418: 9c004ac1    	ldr	q1, 0x100040d70 <_mech_compact_borrowed_f64_packet_v1+0x9f0>
10004041c: 6e211c61    	eor.16b	v1, v3, v1
100040420: 4ea11c00    	orr.16b	v0, v0, v1
100040424: d2802c01    	mov	x1, #352
100040428: ca010000    	eor	x0, x0, x1
10004042c: d2803181    	mov	x1, #396
100040430: ca010041    	eor	x1, x2, x1
100040434: aa010000    	orr	x0, x0, x1
100040438: d2803601    	mov	x1, #432
10004043c: ca010061    	eor	x1, x3, x1
100040440: aa010000    	orr	x0, x0, x1
100040444: d2790481    	eor	x1, x4, #0x180
100040448: aa010000    	orr	x0, x0, x1
10004044c: 4e080c01    	dup.2d	v1, x0
100040450: 4ea11c00    	orr.16b	v0, v0, v1
100040454: 6ea0a400    	umaxp.4s	v0, v0, v0
100040458: 4e083c00    	mov.d	x0, v0[0]
10004045c: b5004660    	cbnz	x0, 0x100040d28 <_mech_compact_borrowed_f64_packet_v1+0x9a8>
100040460: d2803001    	mov	x1, #384
100040464: b0fffe22    	adrp	x2, 0x100005000 <_mech_compact_generic_borrowed_product+0x3778>
100040468: 910cf042    	add	x2, x2, #828
10004046c: aa1a03e0    	mov	x0, x26
100040470: d63f0040    	blr	x2
100040474: aa0103e8    	mov	x8, x1
100040478: b4004500    	cbz	x0, 0x100040d18 <_mech_compact_borrowed_f64_packet_v1+0x998>
10004047c: d2800102    	mov	x2, #8
100040480: 4f00e400    	movi.16b	v0, #0
100040484: 9e670301    	fmov	d1, x24
100040488: 4e080422    	dup.2d	v2, v1[0]
10004048c: 3c8003e2    	stur	q2, [sp]
100040490: 9e6702e1    	fmov	d1, x23
100040494: 4e080422    	dup.2d	v2, v1[0]
100040498: aa0003e3    	mov	x3, x0
10004049c: fd4002c3    	ldr	d3, [x22]
1000404a0: 9102c2c1    	add	x1, x22, #176
1000404a4: 4d408423    	ld1.d	{ v3 }[1], [x1]
1000404a8: ad400664    	ldp	q4, q1, [x19]
1000404ac: 4fc49065    	fmul.2d	v5, v3, v4[0]
1000404b0: 4e65d405    	fadd.2d	v5, v0, v5
1000404b4: 4fc49864    	fmul.2d	v4, v3, v4[1]
1000404b8: 4e64d410    	fadd.2d	v16, v0, v4
1000404bc: 4fc19064    	fmul.2d	v4, v3, v1[0]
1000404c0: 4e64d411    	fadd.2d	v17, v0, v4
1000404c4: 4fc19861    	fmul.2d	v1, v3, v1[1]
1000404c8: 4e61d412    	fadd.2d	v18, v0, v1
1000404cc: ad410664    	ldp	q4, q1, [x19, #32]
1000404d0: 4fc49066    	fmul.2d	v6, v3, v4[0]
1000404d4: 4e66d413    	fadd.2d	v19, v0, v6
1000404d8: 4fc49864    	fmul.2d	v4, v3, v4[1]
1000404dc: 4e64d415    	fadd.2d	v21, v0, v4
1000404e0: 4fc19064    	fmul.2d	v4, v3, v1[0]
1000404e4: 4e64d418    	fadd.2d	v24, v0, v4
1000404e8: 4fc19861    	fmul.2d	v1, v3, v1[1]
1000404ec: 4e61d41b    	fadd.2d	v27, v0, v1
1000404f0: ad420664    	ldp	q4, q1, [x19, #64]
1000404f4: 4fc49066    	fmul.2d	v6, v3, v4[0]
1000404f8: 4e66d41f    	fadd.2d	v31, v0, v6
1000404fc: 4fc49864    	fmul.2d	v4, v3, v4[1]
100040500: 4e64d414    	fadd.2d	v20, v0, v4
100040504: 4fc19064    	fmul.2d	v4, v3, v1[0]
100040508: 4e64d416    	fadd.2d	v22, v0, v4
10004050c: 4fc19861    	fmul.2d	v1, v3, v1[1]
100040510: 4e61d417    	fadd.2d	v23, v0, v1
100040514: ad430664    	ldp	q4, q1, [x19, #96]
100040518: 4fc49066    	fmul.2d	v6, v3, v4[0]
10004051c: 4e66d419    	fadd.2d	v25, v0, v6
100040520: 4fc49864    	fmul.2d	v4, v3, v4[1]
100040524: 4e64d41a    	fadd.2d	v26, v0, v4
100040528: 4fc19064    	fmul.2d	v4, v3, v1[0]
10004052c: 4e64d41c    	fadd.2d	v28, v0, v4
100040530: 4fc19861    	fmul.2d	v1, v3, v1[1]
100040534: 4e61d41d    	fadd.2d	v29, v0, v1
100040538: 3dc02261    	ldr	q1, [x19, #128]
10004053c: 4fc19064    	fmul.2d	v4, v3, v1[0]
100040540: 4e64d41e    	fadd.2d	v30, v0, v4
100040544: 4fc19861    	fmul.2d	v1, v3, v1[1]
100040548: 4e61d408    	fadd.2d	v8, v0, v1
10004054c: 910022c4    	add	x4, x22, #8
100040550: 91024265    	add	x5, x19, #144
100040554: d28002a6    	mov	x6, #21
100040558: fd400083    	ldr	d3, [x4]
10004055c: 9102c081    	add	x1, x4, #176
100040560: 4d408423    	ld1.d	{ v3 }[1], [x1]
100040564: ad4004a4    	ldp	q4, q1, [x5]
100040568: 4fc49066    	fmul.2d	v6, v3, v4[0]
10004056c: 4e66d4a5    	fadd.2d	v5, v5, v6
100040570: 4fc49864    	fmul.2d	v4, v3, v4[1]
100040574: 4e64d610    	fadd.2d	v16, v16, v4
100040578: 4fc19064    	fmul.2d	v4, v3, v1[0]
10004057c: 4e64d631    	fadd.2d	v17, v17, v4
100040580: 4fc19861    	fmul.2d	v1, v3, v1[1]
100040584: 4e61d652    	fadd.2d	v18, v18, v1
100040588: ad4104a4    	ldp	q4, q1, [x5, #32]
10004058c: 4fc49066    	fmul.2d	v6, v3, v4[0]
100040590: 4e66d673    	fadd.2d	v19, v19, v6
100040594: 4fc49864    	fmul.2d	v4, v3, v4[1]
100040598: 4e64d6b5    	fadd.2d	v21, v21, v4
10004059c: 4fc19064    	fmul.2d	v4, v3, v1[0]
1000405a0: 4e64d718    	fadd.2d	v24, v24, v4
1000405a4: 4fc19861    	fmul.2d	v1, v3, v1[1]
1000405a8: 4e61d77b    	fadd.2d	v27, v27, v1
1000405ac: ad4204a4    	ldp	q4, q1, [x5, #64]
1000405b0: 4fc49066    	fmul.2d	v6, v3, v4[0]
1000405b4: 4e66d7ff    	fadd.2d	v31, v31, v6
1000405b8: 4fc49864    	fmul.2d	v4, v3, v4[1]
1000405bc: 4e64d694    	fadd.2d	v20, v20, v4
1000405c0: 4fc19064    	fmul.2d	v4, v3, v1[0]
1000405c4: 4e64d6d6    	fadd.2d	v22, v22, v4
1000405c8: 4fc19861    	fmul.2d	v1, v3, v1[1]
1000405cc: 4e61d6f7    	fadd.2d	v23, v23, v1
1000405d0: ad4304a4    	ldp	q4, q1, [x5, #96]
1000405d4: 4fc49066    	fmul.2d	v6, v3, v4[0]
1000405d8: 4e66d739    	fadd.2d	v25, v25, v6
1000405dc: 4fc49864    	fmul.2d	v4, v3, v4[1]
1000405e0: 4e64d75a    	fadd.2d	v26, v26, v4
1000405e4: 4fc19064    	fmul.2d	v4, v3, v1[0]
1000405e8: 4e64d79c    	fadd.2d	v28, v28, v4
1000405ec: 4fc19861    	fmul.2d	v1, v3, v1[1]
1000405f0: 4e61d7bd    	fadd.2d	v29, v29, v1
1000405f4: 3dc020a1    	ldr	q1, [x5, #128]
1000405f8: 4fc19064    	fmul.2d	v4, v3, v1[0]
1000405fc: 4e64d7de    	fadd.2d	v30, v30, v4
100040600: 4fc19861    	fmul.2d	v1, v3, v1[1]
100040604: 4e61d508    	fadd.2d	v8, v8, v1
100040608: d10004c6    	sub	x6, x6, #1
10004060c: 91002084    	add	x4, x4, #8
100040610: 910240a5    	add	x5, x5, #144
100040614: b5fffa26    	cbnz	x6, 0x100040558 <_mech_compact_borrowed_f64_packet_v1+0x1d8>
100040618: 3cc003e1    	ldur	q1, [sp]
10004061c: 6e65dc23    	fmul.2d	v3, v1, v5
100040620: 6e70dc24    	fmul.2d	v4, v1, v16
100040624: 6e71dc25    	fmul.2d	v5, v1, v17
100040628: 6e72dc26    	fmul.2d	v6, v1, v18
10004062c: 6e73dc27    	fmul.2d	v7, v1, v19
100040630: 6e75dc30    	fmul.2d	v16, v1, v21
100040634: 6e78dc31    	fmul.2d	v17, v1, v24
100040638: 6e7bdc32    	fmul.2d	v18, v1, v27
10004063c: 6e7fdc33    	fmul.2d	v19, v1, v31
100040640: 6e74dc34    	fmul.2d	v20, v1, v20
100040644: 6e76dc35    	fmul.2d	v21, v1, v22
100040648: 6e77dc36    	fmul.2d	v22, v1, v23
10004064c: 6e79dc37    	fmul.2d	v23, v1, v25
100040650: 6e7adc38    	fmul.2d	v24, v1, v26
100040654: 6e7cdc39    	fmul.2d	v25, v1, v28
100040658: 6e7ddc3a    	fmul.2d	v26, v1, v29
10004065c: 6e7edc3b    	fmul.2d	v27, v1, v30
100040660: 6e68dc3c    	fmul.2d	v28, v1, v8
100040664: d2800007    	mov	x7, #0
100040668: d37df0e4    	lsl	x4, x7, #3
10004066c: 8b070e85    	add	x5, x20, x7, lsl #3
100040670: ad4004be    	ldp	q30, q1, [x5]
100040674: 4fde907d    	fmul.2d	v29, v3, v30[0]
100040678: 4e7dd41d    	fadd.2d	v29, v0, v29
10004067c: 4fde987e    	fmul.2d	v30, v3, v30[1]
100040680: 4e7ed41e    	fadd.2d	v30, v0, v30
100040684: 4fc1907f    	fmul.2d	v31, v3, v1[0]
100040688: 4e7fd41f    	fadd.2d	v31, v0, v31
10004068c: 4fc19861    	fmul.2d	v1, v3, v1[1]
100040690: 4e61d408    	fadd.2d	v8, v0, v1
100040694: ad4104aa    	ldp	q10, q1, [x5, #32]
100040698: 4fca9069    	fmul.2d	v9, v3, v10[0]
10004069c: 4e69d409    	fadd.2d	v9, v0, v9
1000406a0: 4fca986a    	fmul.2d	v10, v3, v10[1]
1000406a4: 4e6ad40a    	fadd.2d	v10, v0, v10
1000406a8: 4fc1906b    	fmul.2d	v11, v3, v1[0]
1000406ac: 4e6bd40b    	fadd.2d	v11, v0, v11
1000406b0: 4fc19861    	fmul.2d	v1, v3, v1[1]
1000406b4: 4e61d40c    	fadd.2d	v12, v0, v1
1000406b8: ad4604ad    	ldp	q13, q1, [x5, #192]
1000406bc: 4fcd908e    	fmul.2d	v14, v4, v13[0]
1000406c0: 4e6ed7bd    	fadd.2d	v29, v29, v14
1000406c4: 4fcd988d    	fmul.2d	v13, v4, v13[1]
1000406c8: 4e6dd7de    	fadd.2d	v30, v30, v13
1000406cc: 4fc1908d    	fmul.2d	v13, v4, v1[0]
1000406d0: 4e6dd7ff    	fadd.2d	v31, v31, v13
1000406d4: 4fc19881    	fmul.2d	v1, v4, v1[1]
1000406d8: 4e61d508    	fadd.2d	v8, v8, v1
1000406dc: ad4704ad    	ldp	q13, q1, [x5, #224]
1000406e0: 4fcd908e    	fmul.2d	v14, v4, v13[0]
1000406e4: 4e6ed529    	fadd.2d	v9, v9, v14
1000406e8: 4fcd988d    	fmul.2d	v13, v4, v13[1]
1000406ec: 4e6dd54a    	fadd.2d	v10, v10, v13
1000406f0: 4fc1908d    	fmul.2d	v13, v4, v1[0]
1000406f4: 4e6dd56b    	fadd.2d	v11, v11, v13
1000406f8: 4fc19881    	fmul.2d	v1, v4, v1[1]
1000406fc: 4e61d58c    	fadd.2d	v12, v12, v1
100040700: ad4c04ad    	ldp	q13, q1, [x5, #384]
100040704: 4fcd90ae    	fmul.2d	v14, v5, v13[0]
100040708: 4e6ed7bd    	fadd.2d	v29, v29, v14
10004070c: 4fcd98ad    	fmul.2d	v13, v5, v13[1]
100040710: 4e6dd7de    	fadd.2d	v30, v30, v13
100040714: 4fc190ad    	fmul.2d	v13, v5, v1[0]
100040718: 4e6dd7ff    	fadd.2d	v31, v31, v13
10004071c: 4fc198a1    	fmul.2d	v1, v5, v1[1]
100040720: 4e61d508    	fadd.2d	v8, v8, v1
100040724: ad4d04ad    	ldp	q13, q1, [x5, #416]
100040728: 4fcd90ae    	fmul.2d	v14, v5, v13[0]
10004072c: 4e6ed529    	fadd.2d	v9, v9, v14
100040730: 4fcd98ad    	fmul.2d	v13, v5, v13[1]
100040734: 4e6dd54a    	fadd.2d	v10, v10, v13
100040738: 4fc190ad    	fmul.2d	v13, v5, v1[0]
10004073c: 4e6dd56b    	fadd.2d	v11, v11, v13
100040740: 4fc198a1    	fmul.2d	v1, v5, v1[1]
100040744: 4e61d58c    	fadd.2d	v12, v12, v1
100040748: ad5204ad    	ldp	q13, q1, [x5, #576]
10004074c: 4fcd90ce    	fmul.2d	v14, v6, v13[0]
100040750: 4e6ed7bd    	fadd.2d	v29, v29, v14
100040754: 4fcd98cd    	fmul.2d	v13, v6, v13[1]
100040758: 4e6dd7de    	fadd.2d	v30, v30, v13
10004075c: 4fc190cd    	fmul.2d	v13, v6, v1[0]
100040760: 4e6dd7ff    	fadd.2d	v31, v31, v13
100040764: 4fc198c1    	fmul.2d	v1, v6, v1[1]
100040768: 4e61d508    	fadd.2d	v8, v8, v1
10004076c: ad5304ad    	ldp	q13, q1, [x5, #608]
100040770: 4fcd90ce    	fmul.2d	v14, v6, v13[0]
100040774: 4e6ed529    	fadd.2d	v9, v9, v14
100040778: 4fcd98cd    	fmul.2d	v13, v6, v13[1]
10004077c: 4e6dd54a    	fadd.2d	v10, v10, v13
100040780: 4fc190cd    	fmul.2d	v13, v6, v1[0]
100040784: 4e6dd56b    	fadd.2d	v11, v11, v13
100040788: 4fc198c1    	fmul.2d	v1, v6, v1[1]
10004078c: 4e61d58c    	fadd.2d	v12, v12, v1
100040790: ad5804ad    	ldp	q13, q1, [x5, #768]
100040794: 4fcd90ee    	fmul.2d	v14, v7, v13[0]
100040798: 4e6ed7bd    	fadd.2d	v29, v29, v14
10004079c: 4fcd98ed    	fmul.2d	v13, v7, v13[1]
1000407a0: 4e6dd7de    	fadd.2d	v30, v30, v13
1000407a4: 4fc190ed    	fmul.2d	v13, v7, v1[0]
1000407a8: 4e6dd7ff    	fadd.2d	v31, v31, v13
1000407ac: 4fc198e1    	fmul.2d	v1, v7, v1[1]
1000407b0: 4e61d508    	fadd.2d	v8, v8, v1
1000407b4: ad5904ad    	ldp	q13, q1, [x5, #800]
1000407b8: 4fcd90ee    	fmul.2d	v14, v7, v13[0]
1000407bc: 4e6ed529    	fadd.2d	v9, v9, v14
1000407c0: 4fcd98ed    	fmul.2d	v13, v7, v13[1]
1000407c4: 4e6dd54a    	fadd.2d	v10, v10, v13
1000407c8: 4fc190ed    	fmul.2d	v13, v7, v1[0]
1000407cc: 4e6dd56b    	fadd.2d	v11, v11, v13
1000407d0: 4fc198e1    	fmul.2d	v1, v7, v1[1]
1000407d4: 4e61d58c    	fadd.2d	v12, v12, v1
1000407d8: ad5e04ad    	ldp	q13, q1, [x5, #960]
1000407dc: 4fcd920e    	fmul.2d	v14, v16, v13[0]
1000407e0: 4e6ed7bd    	fadd.2d	v29, v29, v14
1000407e4: 4fcd9a0d    	fmul.2d	v13, v16, v13[1]
1000407e8: 4e6dd7de    	fadd.2d	v30, v30, v13
1000407ec: 4fc1920d    	fmul.2d	v13, v16, v1[0]
1000407f0: 4e6dd7ff    	fadd.2d	v31, v31, v13
1000407f4: 4fc19a01    	fmul.2d	v1, v16, v1[1]
1000407f8: 4e61d508    	fadd.2d	v8, v8, v1
1000407fc: ad5f04ad    	ldp	q13, q1, [x5, #992]
100040800: 4fcd920e    	fmul.2d	v14, v16, v13[0]
100040804: 4e6ed529    	fadd.2d	v9, v9, v14
100040808: 4fcd9a0d    	fmul.2d	v13, v16, v13[1]
10004080c: 4e6dd54a    	fadd.2d	v10, v10, v13
100040810: 4fc1920d    	fmul.2d	v13, v16, v1[0]
100040814: 4e6dd56b    	fadd.2d	v11, v11, v13
100040818: 4fc19a01    	fmul.2d	v1, v16, v1[1]
10004081c: 4e61d58c    	fadd.2d	v12, v12, v1
100040820: 911200a6    	add	x6, x5, #1152
100040824: ad4004cd    	ldp	q13, q1, [x6]
100040828: 4fcd922e    	fmul.2d	v14, v17, v13[0]
10004082c: 4e6ed7bd    	fadd.2d	v29, v29, v14
100040830: 4fcd9a2d    	fmul.2d	v13, v17, v13[1]
100040834: 4e6dd7de    	fadd.2d	v30, v30, v13
100040838: 4fc1922d    	fmul.2d	v13, v17, v1[0]
10004083c: 4e6dd7ff    	fadd.2d	v31, v31, v13
100040840: 4fc19a21    	fmul.2d	v1, v17, v1[1]
100040844: 4e61d508    	fadd.2d	v8, v8, v1
100040848: ad4104cd    	ldp	q13, q1, [x6, #32]
10004084c: 4fcd922e    	fmul.2d	v14, v17, v13[0]
100040850: 4e6ed529    	fadd.2d	v9, v9, v14
100040854: 4fcd9a2d    	fmul.2d	v13, v17, v13[1]
100040858: 4e6dd54a    	fadd.2d	v10, v10, v13
10004085c: 4fc1922d    	fmul.2d	v13, v17, v1[0]
100040860: 4e6dd56b    	fadd.2d	v11, v11, v13
100040864: 4fc19a21    	fmul.2d	v1, v17, v1[1]
100040868: 4e61d58c    	fadd.2d	v12, v12, v1
10004086c: ad4604cd    	ldp	q13, q1, [x6, #192]
100040870: 4fcd924e    	fmul.2d	v14, v18, v13[0]
100040874: 4e6ed7bd    	fadd.2d	v29, v29, v14
100040878: 4fcd9a4d    	fmul.2d	v13, v18, v13[1]
10004087c: 4e6dd7de    	fadd.2d	v30, v30, v13
100040880: 4fc1924d    	fmul.2d	v13, v18, v1[0]
100040884: 4e6dd7ff    	fadd.2d	v31, v31, v13
100040888: 4fc19a41    	fmul.2d	v1, v18, v1[1]
10004088c: 4e61d508    	fadd.2d	v8, v8, v1
100040890: ad4704cd    	ldp	q13, q1, [x6, #224]
100040894: 4fcd924e    	fmul.2d	v14, v18, v13[0]
100040898: 4e6ed529    	fadd.2d	v9, v9, v14
10004089c: 4fcd9a4d    	fmul.2d	v13, v18, v13[1]
1000408a0: 4e6dd54a    	fadd.2d	v10, v10, v13
1000408a4: 4fc1924d    	fmul.2d	v13, v18, v1[0]
1000408a8: 4e6dd56b    	fadd.2d	v11, v11, v13
1000408ac: 4fc19a41    	fmul.2d	v1, v18, v1[1]
1000408b0: 4e61d58c    	fadd.2d	v12, v12, v1
1000408b4: ad4c04cd    	ldp	q13, q1, [x6, #384]
1000408b8: 4fcd926e    	fmul.2d	v14, v19, v13[0]
1000408bc: 4e6ed7bd    	fadd.2d	v29, v29, v14
1000408c0: 4fcd9a6d    	fmul.2d	v13, v19, v13[1]
1000408c4: 4e6dd7de    	fadd.2d	v30, v30, v13
1000408c8: 4fc1926d    	fmul.2d	v13, v19, v1[0]
1000408cc: 4e6dd7ff    	fadd.2d	v31, v31, v13
1000408d0: 4fc19a61    	fmul.2d	v1, v19, v1[1]
1000408d4: 4e61d508    	fadd.2d	v8, v8, v1
1000408d8: ad4d04cd    	ldp	q13, q1, [x6, #416]
1000408dc: 4fcd926e    	fmul.2d	v14, v19, v13[0]
1000408e0: 4e6ed529    	fadd.2d	v9, v9, v14
1000408e4: 4fcd9a6d    	fmul.2d	v13, v19, v13[1]
1000408e8: 4e6dd54a    	fadd.2d	v10, v10, v13
1000408ec: 4fc1926d    	fmul.2d	v13, v19, v1[0]
1000408f0: 4e6dd56b    	fadd.2d	v11, v11, v13
1000408f4: 4fc19a61    	fmul.2d	v1, v19, v1[1]
1000408f8: 4e61d58c    	fadd.2d	v12, v12, v1
1000408fc: ad5204cd    	ldp	q13, q1, [x6, #576]
100040900: 4fcd928e    	fmul.2d	v14, v20, v13[0]
100040904: 4e6ed7bd    	fadd.2d	v29, v29, v14
100040908: 4fcd9a8d    	fmul.2d	v13, v20, v13[1]
10004090c: 4e6dd7de    	fadd.2d	v30, v30, v13
100040910: 4fc1928d    	fmul.2d	v13, v20, v1[0]
100040914: 4e6dd7ff    	fadd.2d	v31, v31, v13
100040918: 4fc19a81    	fmul.2d	v1, v20, v1[1]
10004091c: 4e61d508    	fadd.2d	v8, v8, v1
100040920: ad5304cd    	ldp	q13, q1, [x6, #608]
100040924: 4fcd928e    	fmul.2d	v14, v20, v13[0]
100040928: 4e6ed529    	fadd.2d	v9, v9, v14
10004092c: 4fcd9a8d    	fmul.2d	v13, v20, v13[1]
100040930: 4e6dd54a    	fadd.2d	v10, v10, v13
100040934: 4fc1928d    	fmul.2d	v13, v20, v1[0]
100040938: 4e6dd56b    	fadd.2d	v11, v11, v13
10004093c: 4fc19a81    	fmul.2d	v1, v20, v1[1]
100040940: 4e61d58c    	fadd.2d	v12, v12, v1
100040944: ad5804cd    	ldp	q13, q1, [x6, #768]
100040948: 4fcd92ae    	fmul.2d	v14, v21, v13[0]
10004094c: 4e6ed7bd    	fadd.2d	v29, v29, v14
100040950: 4fcd9aad    	fmul.2d	v13, v21, v13[1]
100040954: 4e6dd7de    	fadd.2d	v30, v30, v13
100040958: 4fc192ad    	fmul.2d	v13, v21, v1[0]
10004095c: 4e6dd7ff    	fadd.2d	v31, v31, v13
100040960: 4fc19aa1    	fmul.2d	v1, v21, v1[1]
100040964: 4e61d508    	fadd.2d	v8, v8, v1
100040968: ad5904cd    	ldp	q13, q1, [x6, #800]
10004096c: 4fcd92ae    	fmul.2d	v14, v21, v13[0]
100040970: 4e6ed529    	fadd.2d	v9, v9, v14
100040974: 4fcd9aad    	fmul.2d	v13, v21, v13[1]
100040978: 4e6dd54a    	fadd.2d	v10, v10, v13
10004097c: 4fc192ad    	fmul.2d	v13, v21, v1[0]
100040980: 4e6dd56b    	fadd.2d	v11, v11, v13
100040984: 4fc19aa1    	fmul.2d	v1, v21, v1[1]
100040988: 4e61d58c    	fadd.2d	v12, v12, v1
10004098c: ad5e04cd    	ldp	q13, q1, [x6, #960]
100040990: 4fcd92ce    	fmul.2d	v14, v22, v13[0]
100040994: 4e6ed7bd    	fadd.2d	v29, v29, v14
100040998: 4fcd9acd    	fmul.2d	v13, v22, v13[1]
10004099c: 4e6dd7de    	fadd.2d	v30, v30, v13
1000409a0: 4fc192cd    	fmul.2d	v13, v22, v1[0]
1000409a4: 4e6dd7ff    	fadd.2d	v31, v31, v13
1000409a8: 4fc19ac1    	fmul.2d	v1, v22, v1[1]
1000409ac: 4e61d508    	fadd.2d	v8, v8, v1
1000409b0: ad5f04cd    	ldp	q13, q1, [x6, #992]
1000409b4: 4fcd92ce    	fmul.2d	v14, v22, v13[0]
1000409b8: 4e6ed529    	fadd.2d	v9, v9, v14
1000409bc: 4fcd9acd    	fmul.2d	v13, v22, v13[1]
1000409c0: 4e6dd54a    	fadd.2d	v10, v10, v13
1000409c4: 4fc192cd    	fmul.2d	v13, v22, v1[0]
1000409c8: 4e6dd56b    	fadd.2d	v11, v11, v13
1000409cc: 4fc19ac1    	fmul.2d	v1, v22, v1[1]
1000409d0: 4e61d58c    	fadd.2d	v12, v12, v1
1000409d4: 912400a5    	add	x5, x5, #2304
1000409d8: ad4004ad    	ldp	q13, q1, [x5]
1000409dc: 4fcd92ee    	fmul.2d	v14, v23, v13[0]
1000409e0: 4e6ed7bd    	fadd.2d	v29, v29, v14
1000409e4: 4fcd9aed    	fmul.2d	v13, v23, v13[1]
1000409e8: 4e6dd7de    	fadd.2d	v30, v30, v13
1000409ec: 4fc192ed    	fmul.2d	v13, v23, v1[0]
1000409f0: 4e6dd7ff    	fadd.2d	v31, v31, v13
1000409f4: 4fc19ae1    	fmul.2d	v1, v23, v1[1]
1000409f8: 4e61d508    	fadd.2d	v8, v8, v1
1000409fc: ad4104ad    	ldp	q13, q1, [x5, #32]
100040a00: 4fcd92ee    	fmul.2d	v14, v23, v13[0]
100040a04: 4e6ed529    	fadd.2d	v9, v9, v14
100040a08: 4fcd9aed    	fmul.2d	v13, v23, v13[1]
100040a0c: 4e6dd54a    	fadd.2d	v10, v10, v13
100040a10: 4fc192ed    	fmul.2d	v13, v23, v1[0]
100040a14: 4e6dd56b    	fadd.2d	v11, v11, v13
100040a18: 4fc19ae1    	fmul.2d	v1, v23, v1[1]
100040a1c: 4e61d58c    	fadd.2d	v12, v12, v1
100040a20: ad4604ad    	ldp	q13, q1, [x5, #192]
100040a24: 4fcd930e    	fmul.2d	v14, v24, v13[0]
100040a28: 4e6ed7bd    	fadd.2d	v29, v29, v14
100040a2c: 4fcd9b0d    	fmul.2d	v13, v24, v13[1]
100040a30: 4e6dd7de    	fadd.2d	v30, v30, v13
100040a34: 4fc1930d    	fmul.2d	v13, v24, v1[0]
100040a38: 4e6dd7ff    	fadd.2d	v31, v31, v13
100040a3c: 4fc19b01    	fmul.2d	v1, v24, v1[1]
100040a40: 4e61d508    	fadd.2d	v8, v8, v1
100040a44: ad4704ad    	ldp	q13, q1, [x5, #224]
100040a48: 4fcd930e    	fmul.2d	v14, v24, v13[0]
100040a4c: 4e6ed529    	fadd.2d	v9, v9, v14
100040a50: 4fcd9b0d    	fmul.2d	v13, v24, v13[1]
100040a54: 4e6dd54a    	fadd.2d	v10, v10, v13
100040a58: 4fc1930d    	fmul.2d	v13, v24, v1[0]
100040a5c: 4e6dd56b    	fadd.2d	v11, v11, v13
100040a60: 4fc19b01    	fmul.2d	v1, v24, v1[1]
100040a64: 4e61d58c    	fadd.2d	v12, v12, v1
100040a68: ad4c04ad    	ldp	q13, q1, [x5, #384]
100040a6c: 4fcd932e    	fmul.2d	v14, v25, v13[0]
100040a70: 4e6ed7bd    	fadd.2d	v29, v29, v14
100040a74: 4fcd9b2d    	fmul.2d	v13, v25, v13[1]
100040a78: 4e6dd7de    	fadd.2d	v30, v30, v13
100040a7c: 4fc1932d    	fmul.2d	v13, v25, v1[0]
100040a80: 4e6dd7ff    	fadd.2d	v31, v31, v13
100040a84: 4fc19b21    	fmul.2d	v1, v25, v1[1]
100040a88: 4e61d508    	fadd.2d	v8, v8, v1
100040a8c: ad4d04ad    	ldp	q13, q1, [x5, #416]
100040a90: 4fcd932e    	fmul.2d	v14, v25, v13[0]
100040a94: 4e6ed529    	fadd.2d	v9, v9, v14
100040a98: 4fcd9b2d    	fmul.2d	v13, v25, v13[1]
100040a9c: 4e6dd54a    	fadd.2d	v10, v10, v13
100040aa0: 4fc1932d    	fmul.2d	v13, v25, v1[0]
100040aa4: 4e6dd56b    	fadd.2d	v11, v11, v13
100040aa8: 4fc19b21    	fmul.2d	v1, v25, v1[1]
100040aac: 4e61d58c    	fadd.2d	v12, v12, v1
100040ab0: ad5204ad    	ldp	q13, q1, [x5, #576]
100040ab4: 4fcd934e    	fmul.2d	v14, v26, v13[0]
100040ab8: 4e6ed7bd    	fadd.2d	v29, v29, v14
100040abc: 4fcd9b4d    	fmul.2d	v13, v26, v13[1]
100040ac0: 4e6dd7de    	fadd.2d	v30, v30, v13
100040ac4: 4fc1934d    	fmul.2d	v13, v26, v1[0]
100040ac8: 4e6dd7ff    	fadd.2d	v31, v31, v13
100040acc: 4fc19b41    	fmul.2d	v1, v26, v1[1]
100040ad0: 4e61d508    	fadd.2d	v8, v8, v1
100040ad4: ad5304ad    	ldp	q13, q1, [x5, #608]
100040ad8: 4fcd934e    	fmul.2d	v14, v26, v13[0]
100040adc: 4e6ed529    	fadd.2d	v9, v9, v14
100040ae0: 4fcd9b4d    	fmul.2d	v13, v26, v13[1]
100040ae4: 4e6dd54a    	fadd.2d	v10, v10, v13
100040ae8: 4fc1934d    	fmul.2d	v13, v26, v1[0]
100040aec: 4e6dd56b    	fadd.2d	v11, v11, v13
100040af0: 4fc19b41    	fmul.2d	v1, v26, v1[1]
100040af4: 4e61d58c    	fadd.2d	v12, v12, v1
100040af8: ad5804ad    	ldp	q13, q1, [x5, #768]
100040afc: 4fcd936e    	fmul.2d	v14, v27, v13[0]
100040b00: 4e6ed7bd    	fadd.2d	v29, v29, v14
100040b04: 4fcd9b6d    	fmul.2d	v13, v27, v13[1]
100040b08: 4e6dd7de    	fadd.2d	v30, v30, v13
100040b0c: 4fc1936d    	fmul.2d	v13, v27, v1[0]
100040b10: 4e6dd7ff    	fadd.2d	v31, v31, v13
100040b14: 4fc19b61    	fmul.2d	v1, v27, v1[1]
100040b18: 4e61d508    	fadd.2d	v8, v8, v1
100040b1c: ad5904ae    	ldp	q14, q1, [x5, #800]
100040b20: 4fce936d    	fmul.2d	v13, v27, v14[0]
100040b24: 4e6dd52d    	fadd.2d	v13, v9, v13
100040b28: 4fce9b69    	fmul.2d	v9, v27, v14[1]
100040b2c: 4e69d54e    	fadd.2d	v14, v10, v9
100040b30: 4fc19369    	fmul.2d	v9, v27, v1[0]
100040b34: 4e69d56f    	fadd.2d	v15, v11, v9
100040b38: 4fc19b61    	fmul.2d	v1, v27, v1[1]
100040b3c: 4e61d581    	fadd.2d	v1, v12, v1
100040b40: ad5e30aa    	ldp	q10, q12, [x5, #960]
100040b44: 4fca9389    	fmul.2d	v9, v28, v10[0]
100040b48: 4e69d7a9    	fadd.2d	v9, v29, v9
100040b4c: 4fca9b9d    	fmul.2d	v29, v28, v10[1]
100040b50: 4e7dd7cb    	fadd.2d	v11, v30, v29
100040b54: 4fcc939d    	fmul.2d	v29, v28, v12[0]
100040b58: 4e7dd7ea    	fadd.2d	v10, v31, v29
100040b5c: 4fcc9b9d    	fmul.2d	v29, v28, v12[1]
100040b60: 4e7dd50c    	fadd.2d	v12, v8, v29
100040b64: ad5f20be    	ldp	q30, q8, [x5, #992]
100040b68: 4fde939d    	fmul.2d	v29, v28, v30[0]
100040b6c: 4e7dd5bd    	fadd.2d	v29, v13, v29
100040b70: 4fde9b9e    	fmul.2d	v30, v28, v30[1]
100040b74: 4e7ed5df    	fadd.2d	v31, v14, v30
100040b78: 4fc8939e    	fmul.2d	v30, v28, v8[0]
100040b7c: 4e7ed5fe    	fadd.2d	v30, v15, v30
100040b80: 4fc89b88    	fmul.2d	v8, v28, v8[1]
100040b84: 4e68d428    	fadd.2d	v8, v1, v8
100040b88: 3ce46aa1    	ldr	q1, [x21, x4]
100040b8c: 910008e1    	add	x1, x7, #2
100040b90: d37df021    	lsl	x1, x1, #3
100040b94: 3ce16aad    	ldr	q13, [x21, x1]
100040b98: 4ecb192e    	uzp1.2d	v14, v9, v11
100040b9c: 6e61dc41    	fmul.2d	v1, v2, v1
100040ba0: 4e61d5c1    	fadd.2d	v1, v14, v1
100040ba4: 4ecc194e    	uzp1.2d	v14, v10, v12
100040ba8: 6e6ddc4d    	fmul.2d	v13, v2, v13
100040bac: 4e6dd5cd    	fadd.2d	v13, v14, v13
100040bb0: 8b070c61    	add	x1, x3, x7, lsl #3
100040bb4: ad003421    	stp	q1, q13, [x1]
100040bb8: 910060e1    	add	x1, x7, #24
100040bbc: d37df024    	lsl	x4, x1, #3
100040bc0: 3ce46aa1    	ldr	q1, [x21, x4]
100040bc4: 910068e4    	add	x4, x7, #26
100040bc8: d37df084    	lsl	x4, x4, #3
100040bcc: 3ce46aad    	ldr	q13, [x21, x4]
100040bd0: 4ecb5929    	uzp2.2d	v9, v9, v11
100040bd4: 6e61dc41    	fmul.2d	v1, v2, v1
100040bd8: 4e61d521    	fadd.2d	v1, v9, v1
100040bdc: 4ecc5949    	uzp2.2d	v9, v10, v12
100040be0: 6e6ddc4a    	fmul.2d	v10, v2, v13
100040be4: 4e6ad529    	fadd.2d	v9, v9, v10
100040be8: 8b010c61    	add	x1, x3, x1, lsl #3
100040bec: ad002421    	stp	q1, q9, [x1]
100040bf0: 910010e1    	add	x1, x7, #4
100040bf4: d37df024    	lsl	x4, x1, #3
100040bf8: 3ce46aa1    	ldr	q1, [x21, x4]
100040bfc: 910018e4    	add	x4, x7, #6
100040c00: d37df084    	lsl	x4, x4, #3
100040c04: 3ce46aa9    	ldr	q9, [x21, x4]
100040c08: 4edf1baa    	uzp1.2d	v10, v29, v31
100040c0c: 6e61dc41    	fmul.2d	v1, v2, v1
100040c10: 4e61d541    	fadd.2d	v1, v10, v1
100040c14: 4ec81bca    	uzp1.2d	v10, v30, v8
100040c18: 6e69dc49    	fmul.2d	v9, v2, v9
100040c1c: 4e69d549    	fadd.2d	v9, v10, v9
100040c20: 8b010c61    	add	x1, x3, x1, lsl #3
100040c24: ad002421    	stp	q1, q9, [x1]
100040c28: 910070e1    	add	x1, x7, #28
100040c2c: d37df024    	lsl	x4, x1, #3
100040c30: 3ce46aa1    	ldr	q1, [x21, x4]
100040c34: 910078e4    	add	x4, x7, #30
100040c38: d37df084    	lsl	x4, x4, #3
100040c3c: 3ce46aa9    	ldr	q9, [x21, x4]
100040c40: 4edf5bbd    	uzp2.2d	v29, v29, v31
100040c44: 6e61dc5f    	fmul.2d	v31, v2, v1
100040c48: 4e7fd7bd    	fadd.2d	v29, v29, v31
100040c4c: 4ec85bde    	uzp2.2d	v30, v30, v8
100040c50: 6e69dc5f    	fmul.2d	v31, v2, v9
100040c54: 4e7fd7de    	fadd.2d	v30, v30, v31
100040c58: 8b010c61    	add	x1, x3, x1, lsl #3
100040c5c: ad00783d    	stp	q29, q30, [x1]
100040c60: 910020e7    	add	x7, x7, #8
100040c64: f10060ff    	cmp	x7, #24
100040c68: 54ffd003    	b.lo	0x100040668 <_mech_compact_borrowed_f64_packet_v1+0x2e8>
100040c6c: d1000442    	sub	x2, x2, #1
100040c70: 910582d6    	add	x22, x22, #352
100040c74: 91060063    	add	x3, x3, #384
100040c78: 910602b5    	add	x21, x21, #384
100040c7c: b5ffc102    	cbnz	x2, 0x10004049c <_mech_compact_borrowed_f64_packet_v1+0x11c>
100040c80: aa1903e2    	mov	x2, x25
100040c84: f9000040    	str	x0, [x2]
100040c88: d2803000    	mov	x0, #384
100040c8c: f9000440    	str	x0, [x2, #8]
100040c90: f9000840    	str	x0, [x2, #16]
100040c94: d2800200    	mov	x0, #16
100040c98: f9000c40    	str	x0, [x2, #24]
100040c9c: d2800300    	mov	x0, #24
100040ca0: f9001040    	str	x0, [x2, #32]
100040ca4: aa0803e1    	mov	x1, x8
100040ca8: f9001441    	str	x1, [x2, #40]
100040cac: d2800001    	mov	x1, #0
100040cb0: aa0103e0    	mov	x0, x1
100040cb4: 910043ff    	add	sp, sp, #16
100040cb8: 6cc127e8    	ldp	d8, d9, [sp], #16
100040cbc: 6cc12fea    	ldp	d10, d11, [sp], #16
100040cc0: 6cc137ec    	ldp	d12, d13, [sp], #16
100040cc4: 6cc13fee    	ldp	d14, d15, [sp], #16
100040cc8: a8c153f3    	ldp	x19, x20, [sp], #16
100040ccc: a8c15bf5    	ldp	x21, x22, [sp], #16
100040cd0: a8c163f7    	ldp	x23, x24, [sp], #16
100040cd4: a8c16bf9    	ldp	x25, x26, [sp], #16
100040cd8: f84107fb    	ldr	x27, [sp], #16
100040cdc: a8c17bfd    	ldp	x29, x30, [sp], #16
100040ce0: d65f0fff    	retab
100040ce4: 97ffefc7    	bl	0x10003cc00 <_mech_compact_generic_borrowed_product>
100040ce8: 910043ff    	add	sp, sp, #16
100040cec: 6cc127e8    	ldp	d8, d9, [sp], #16
100040cf0: 6cc12fea    	ldp	d10, d11, [sp], #16
100040cf4: 6cc137ec    	ldp	d12, d13, [sp], #16
100040cf8: 6cc13fee    	ldp	d14, d15, [sp], #16
100040cfc: a8c153f3    	ldp	x19, x20, [sp], #16
100040d00: a8c15bf5    	ldp	x21, x22, [sp], #16
100040d04: a8c163f7    	ldp	x23, x24, [sp], #16
100040d08: a8c16bf9    	ldp	x25, x26, [sp], #16
100040d0c: f84107fb    	ldr	x27, [sp], #16
100040d10: a8c17bfd    	ldp	x29, x30, [sp], #16
100040d14: d65f0fff    	retab
100040d18: aa1a03e0    	mov	x0, x26
100040d1c: aa1b03e1    	mov	x1, x27
100040d20: aa1903e2    	mov	x2, x25
100040d24: 17fffff0    	b	0x100040ce4 <_mech_compact_borrowed_f64_packet_v1+0x964>
100040d28: aa1903e2    	mov	x2, x25
100040d2c: aa1a03e0    	mov	x0, x26
100040d30: aa1b03e1    	mov	x1, x27
100040d34: 17ffffec    	b	0x100040ce4 <_mech_compact_borrowed_f64_packet_v1+0x964>
		...
100040d40: 00000010    	udf	#16
100040d44: 00000000    	udf	#0
100040d48: 00000016    	udf	#22
100040d4c: 00000000    	udf	#0
100040d50: 00000016    	udf	#22
100040d54: 00000000    	udf	#0
100040d58: 00000012    	udf	#18
100040d5c: 00000000    	udf	#0
100040d60: 00000012    	udf	#18
100040d64: 00000000    	udf	#0
100040d68: 00000018    	udf	#24
100040d6c: 00000000    	udf	#0
100040d70: 00000010    	udf	#16
100040d74: 00000000    	udf	#0
100040d78: 00000018    	udf	#24
100040d7c: 00000000    	udf	#0
