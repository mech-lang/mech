
/private/tmp/mech-polybench-unrolled-consumer-tiles/all-entry/2mm/original/worker:	file format mach-o arm64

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
1000403a0: 6dbf33eb    	stp	d11, d12, [sp, #-16]!
1000403a4: 6dbf2be9    	stp	d9, d10, [sp, #-16]!
1000403a8: d10483ff    	sub	sp, sp, #288
1000403ac: aa0203f9    	mov	x25, x2
1000403b0: aa0003fa    	mov	x26, x0
1000403b4: f9400036    	ldr	x22, [x1]
1000403b8: f940042d    	ldr	x13, [x1, #8]
1000403bc: 3cc18030    	ldur	q16, [x1, #24]
1000403c0: f9401833    	ldr	x19, [x1, #48]
1000403c4: f9401c2e    	ldr	x14, [x1, #56]
1000403c8: 3cc48031    	ldur	q17, [x1, #72]
1000403cc: f9403034    	ldr	x20, [x1, #96]
1000403d0: f940342f    	ldr	x15, [x1, #104]
1000403d4: 3cc78032    	ldur	q18, [x1, #120]
1000403d8: f9404835    	ldr	x21, [x1, #144]
1000403dc: f9404c20    	ldr	x0, [x1, #152]
1000403e0: 3cca8033    	ldur	q19, [x1, #168]
1000403e4: f9406038    	ldr	x24, [x1, #192]
1000403e8: f9406437    	ldr	x23, [x1, #200]
1000403ec: aa0103fb    	mov	x27, x1
1000403f0: 9c004d14    	ldr	q20, 0x100040d90 <_mech_compact_borrowed_f64_packet_v1+0xa10>
1000403f4: 6e341e10    	eor.16b	v16, v16, v20
1000403f8: 9c004d54    	ldr	q20, 0x100040da0 <_mech_compact_borrowed_f64_packet_v1+0xa20>
1000403fc: 6e341e31    	eor.16b	v17, v17, v20
100040400: 4eb11e10    	orr.16b	v16, v16, v17
100040404: 9c004d71    	ldr	q17, 0x100040db0 <_mech_compact_borrowed_f64_packet_v1+0xa30>
100040408: 6e311e51    	eor.16b	v17, v18, v17
10004040c: 4eb11e10    	orr.16b	v16, v16, v17
100040410: 9c004d91    	ldr	q17, 0x100040dc0 <_mech_compact_borrowed_f64_packet_v1+0xa40>
100040414: 6e311e71    	eor.16b	v17, v19, v17
100040418: 4eb11e10    	orr.16b	v16, v16, v17
10004041c: d2802c01    	mov	x1, #352
100040420: ca0101ad    	eor	x13, x13, x1
100040424: d2803181    	mov	x1, #396
100040428: ca0101ce    	eor	x14, x14, x1
10004042c: aa0e01ad    	orr	x13, x13, x14
100040430: d280360e    	mov	x14, #432
100040434: ca0e01ee    	eor	x14, x15, x14
100040438: aa0e01ad    	orr	x13, x13, x14
10004043c: d279040e    	eor	x14, x0, #0x180
100040440: aa0e01ad    	orr	x13, x13, x14
100040444: 4e080db1    	dup.2d	v17, x13
100040448: 4eb11e10    	orr.16b	v16, v16, v17
10004044c: 6eb0a610    	umaxp.4s	v16, v16, v16
100040450: 4e083e0e    	mov.d	x14, v16[0]
100040454: b500492e    	cbnz	x14, 0x100040d78 <_mech_compact_borrowed_f64_packet_v1+0x9f8>
100040458: d2803001    	mov	x1, #384
10004045c: b0fffe2e    	adrp	x14, 0x100005000 <_mech_compact_generic_borrowed_product+0x3770>
100040460: 910cf1ce    	add	x14, x14, #828
100040464: aa1a03e0    	mov	x0, x26
100040468: d63f01c0    	blr	x14
10004046c: aa0103e7    	mov	x7, x1
100040470: b40047c0    	cbz	x0, 0x100040d68 <_mech_compact_borrowed_f64_packet_v1+0x9e8>
100040474: d2800102    	mov	x2, #8
100040478: 4f00e410    	movi.16b	v16, #0
10004047c: 9e670311    	fmov	d17, x24
100040480: 4e080631    	dup.2d	v17, v17[0]
100040484: 910003ef    	mov	x15, sp
100040488: 9e6702f2    	fmov	d18, x23
10004048c: 4e080652    	dup.2d	v18, v18[0]
100040490: aa0003e3    	mov	x3, x0
100040494: fd4002db    	ldr	d27, [x22]
100040498: 9102c2c1    	add	x1, x22, #176
10004049c: 4d40843b    	ld1.d	{ v27 }[1], [x1]
1000404a0: ad405673    	ldp	q19, q21, [x19]
1000404a4: 4fd39374    	fmul.2d	v20, v27, v19[0]
1000404a8: 4e74d606    	fadd.2d	v6, v16, v20
1000404ac: 4fd39b73    	fmul.2d	v19, v27, v19[1]
1000404b0: 4e73d614    	fadd.2d	v20, v16, v19
1000404b4: 4fd59373    	fmul.2d	v19, v27, v21[0]
1000404b8: 4e73d613    	fadd.2d	v19, v16, v19
1000404bc: 4fd59b75    	fmul.2d	v21, v27, v21[1]
1000404c0: 4e75d615    	fadd.2d	v21, v16, v21
1000404c4: ad416277    	ldp	q23, q24, [x19, #32]
1000404c8: 4fd79376    	fmul.2d	v22, v27, v23[0]
1000404cc: 4e76d616    	fadd.2d	v22, v16, v22
1000404d0: 4fd79b77    	fmul.2d	v23, v27, v23[1]
1000404d4: 4e77d617    	fadd.2d	v23, v16, v23
1000404d8: 4fd89379    	fmul.2d	v25, v27, v24[0]
1000404dc: 4e79d619    	fadd.2d	v25, v16, v25
1000404e0: 4fd89b78    	fmul.2d	v24, v27, v24[1]
1000404e4: 4e78d61c    	fadd.2d	v28, v16, v24
1000404e8: ad42627a    	ldp	q26, q24, [x19, #64]
1000404ec: 4fda937d    	fmul.2d	v29, v27, v26[0]
1000404f0: 4e7dd600    	fadd.2d	v0, v16, v29
1000404f4: 4fda9b7a    	fmul.2d	v26, v27, v26[1]
1000404f8: 4e7ad602    	fadd.2d	v2, v16, v26
1000404fc: 4fd8937a    	fmul.2d	v26, v27, v24[0]
100040500: 4e7ad601    	fadd.2d	v1, v16, v26
100040504: 4fd89b78    	fmul.2d	v24, v27, v24[1]
100040508: 4e78d603    	fadd.2d	v3, v16, v24
10004050c: ad43627a    	ldp	q26, q24, [x19, #96]
100040510: 4fda937d    	fmul.2d	v29, v27, v26[0]
100040514: 4e7dd604    	fadd.2d	v4, v16, v29
100040518: 4fda9b7a    	fmul.2d	v26, v27, v26[1]
10004051c: 4e7ad607    	fadd.2d	v7, v16, v26
100040520: 4fd8937a    	fmul.2d	v26, v27, v24[0]
100040524: 4e7ad605    	fadd.2d	v5, v16, v26
100040528: 4fd89b78    	fmul.2d	v24, v27, v24[1]
10004052c: 4e78d618    	fadd.2d	v24, v16, v24
100040530: 3dc0227d    	ldr	q29, [x19, #128]
100040534: 4fdd937a    	fmul.2d	v26, v27, v29[0]
100040538: 4e7ad61a    	fadd.2d	v26, v16, v26
10004053c: 4fdd9b7b    	fmul.2d	v27, v27, v29[1]
100040540: 4e7bd61b    	fadd.2d	v27, v16, v27
100040544: 910022c4    	add	x4, x22, #8
100040548: 91024265    	add	x5, x19, #144
10004054c: d28002a6    	mov	x6, #21
100040550: fd40009d    	ldr	d29, [x4]
100040554: 9102c08d    	add	x13, x4, #176
100040558: 4d4085bd    	ld1.d	{ v29 }[1], [x13]
10004055c: ad4078bf    	ldp	q31, q30, [x5]
100040560: 4fdf93ac    	fmul.2d	v12, v29, v31[0]
100040564: 4e6cd4c6    	fadd.2d	v6, v6, v12
100040568: 4fdf9bbf    	fmul.2d	v31, v29, v31[1]
10004056c: 4e7fd694    	fadd.2d	v20, v20, v31
100040570: 4fde93bf    	fmul.2d	v31, v29, v30[0]
100040574: 4e7fd673    	fadd.2d	v19, v19, v31
100040578: 4fde9bbe    	fmul.2d	v30, v29, v30[1]
10004057c: 4e7ed6b5    	fadd.2d	v21, v21, v30
100040580: ad4178bf    	ldp	q31, q30, [x5, #32]
100040584: 4fdf93ab    	fmul.2d	v11, v29, v31[0]
100040588: 4e6bd6d6    	fadd.2d	v22, v22, v11
10004058c: 4fdf9bbf    	fmul.2d	v31, v29, v31[1]
100040590: 4e7fd6f7    	fadd.2d	v23, v23, v31
100040594: 4fde93bf    	fmul.2d	v31, v29, v30[0]
100040598: 4e7fd739    	fadd.2d	v25, v25, v31
10004059c: 4fde9bbe    	fmul.2d	v30, v29, v30[1]
1000405a0: 4e7ed79c    	fadd.2d	v28, v28, v30
1000405a4: ad4278bf    	ldp	q31, q30, [x5, #64]
1000405a8: 4fdf93aa    	fmul.2d	v10, v29, v31[0]
1000405ac: 4e6ad400    	fadd.2d	v0, v0, v10
1000405b0: 4fdf9bbf    	fmul.2d	v31, v29, v31[1]
1000405b4: 4e7fd442    	fadd.2d	v2, v2, v31
1000405b8: 4fde93bf    	fmul.2d	v31, v29, v30[0]
1000405bc: 4e7fd421    	fadd.2d	v1, v1, v31
1000405c0: 4fde9bbe    	fmul.2d	v30, v29, v30[1]
1000405c4: 4e7ed463    	fadd.2d	v3, v3, v30
1000405c8: ad4378bf    	ldp	q31, q30, [x5, #96]
1000405cc: 4fdf93a9    	fmul.2d	v9, v29, v31[0]
1000405d0: 4e69d484    	fadd.2d	v4, v4, v9
1000405d4: 4fdf9bbf    	fmul.2d	v31, v29, v31[1]
1000405d8: 4e7fd4e7    	fadd.2d	v7, v7, v31
1000405dc: 4fde93bf    	fmul.2d	v31, v29, v30[0]
1000405e0: 4e7fd4a5    	fadd.2d	v5, v5, v31
1000405e4: 4fde9bbe    	fmul.2d	v30, v29, v30[1]
1000405e8: 4e7ed718    	fadd.2d	v24, v24, v30
1000405ec: 3dc020be    	ldr	q30, [x5, #128]
1000405f0: 4fde93bf    	fmul.2d	v31, v29, v30[0]
1000405f4: 4e7fd75a    	fadd.2d	v26, v26, v31
1000405f8: 4fde9bbd    	fmul.2d	v29, v29, v30[1]
1000405fc: 4e7dd77b    	fadd.2d	v27, v27, v29
100040600: d10004c6    	sub	x6, x6, #1
100040604: 91002084    	add	x4, x4, #8
100040608: 910240a5    	add	x5, x5, #144
10004060c: b5fffa26    	cbnz	x6, 0x100040550 <_mech_compact_borrowed_f64_packet_v1+0x1d0>
100040610: 6e66de3d    	fmul.2d	v29, v17, v6
100040614: 6e74de34    	fmul.2d	v20, v17, v20
100040618: ad0051fd    	stp	q29, q20, [x15]
10004061c: 6e73de33    	fmul.2d	v19, v17, v19
100040620: 6e75de34    	fmul.2d	v20, v17, v21
100040624: ad0151f3    	stp	q19, q20, [x15, #32]
100040628: 6e76de33    	fmul.2d	v19, v17, v22
10004062c: 6e77de34    	fmul.2d	v20, v17, v23
100040630: ad0251f3    	stp	q19, q20, [x15, #64]
100040634: 6e79de33    	fmul.2d	v19, v17, v25
100040638: 6e7cde34    	fmul.2d	v20, v17, v28
10004063c: ad0351f3    	stp	q19, q20, [x15, #96]
100040640: 6e60de33    	fmul.2d	v19, v17, v0
100040644: 6e62de34    	fmul.2d	v20, v17, v2
100040648: ad0451f3    	stp	q19, q20, [x15, #128]
10004064c: 6e61de33    	fmul.2d	v19, v17, v1
100040650: 6e63de34    	fmul.2d	v20, v17, v3
100040654: ad0551f3    	stp	q19, q20, [x15, #160]
100040658: 6e64de33    	fmul.2d	v19, v17, v4
10004065c: 6e67de34    	fmul.2d	v20, v17, v7
100040660: ad0651f3    	stp	q19, q20, [x15, #192]
100040664: 6e65de33    	fmul.2d	v19, v17, v5
100040668: 6e78de34    	fmul.2d	v20, v17, v24
10004066c: ad0751f3    	stp	q19, q20, [x15, #224]
100040670: 6e7ade33    	fmul.2d	v19, v17, v26
100040674: 6e7bde34    	fmul.2d	v20, v17, v27
100040678: ad0851f3    	stp	q19, q20, [x15, #256]
10004067c: d2800004    	mov	x4, #0
100040680: 3cc003f6    	ldur	q22, [sp]
100040684: d37df085    	lsl	x5, x4, #3
100040688: 8b040e86    	add	x6, x20, x4, lsl #3
10004068c: ad4064d7    	ldp	q23, q25, [x6]
100040690: 4fd792d5    	fmul.2d	v21, v22, v23[0]
100040694: 4e75d615    	fadd.2d	v21, v16, v21
100040698: 4fd79ad7    	fmul.2d	v23, v22, v23[1]
10004069c: 4e77d617    	fadd.2d	v23, v16, v23
1000406a0: 4fd992d8    	fmul.2d	v24, v22, v25[0]
1000406a4: 4e78d618    	fadd.2d	v24, v16, v24
1000406a8: 4fd99ad9    	fmul.2d	v25, v22, v25[1]
1000406ac: 4e79d619    	fadd.2d	v25, v16, v25
1000406b0: ad4170da    	ldp	q26, q28, [x6, #32]
1000406b4: 4fda92d4    	fmul.2d	v20, v22, v26[0]
1000406b8: 4e74d614    	fadd.2d	v20, v16, v20
1000406bc: 4fda9ada    	fmul.2d	v26, v22, v26[1]
1000406c0: 4e7ad61a    	fadd.2d	v26, v16, v26
1000406c4: 4fdc92db    	fmul.2d	v27, v22, v28[0]
1000406c8: 4e7bd61b    	fadd.2d	v27, v16, v27
1000406cc: 4fdc9ad6    	fmul.2d	v22, v22, v28[1]
1000406d0: 4e76d616    	fadd.2d	v22, v16, v22
1000406d4: 3cc103fc    	ldur	q28, [sp, #16]
1000406d8: ad4674de    	ldp	q30, q29, [x6, #192]
1000406dc: 4fde9393    	fmul.2d	v19, v28, v30[0]
1000406e0: 4e73d6b3    	fadd.2d	v19, v21, v19
1000406e4: 4fde9b95    	fmul.2d	v21, v28, v30[1]
1000406e8: 4e75d6f5    	fadd.2d	v21, v23, v21
1000406ec: 4fdd9397    	fmul.2d	v23, v28, v29[0]
1000406f0: 4e77d717    	fadd.2d	v23, v24, v23
1000406f4: 4fdd9b98    	fmul.2d	v24, v28, v29[1]
1000406f8: 4e78d738    	fadd.2d	v24, v25, v24
1000406fc: ad4774d9    	ldp	q25, q29, [x6, #224]
100040700: 4fd9939e    	fmul.2d	v30, v28, v25[0]
100040704: 4e7ed694    	fadd.2d	v20, v20, v30
100040708: 4fd99b99    	fmul.2d	v25, v28, v25[1]
10004070c: 4e79d759    	fadd.2d	v25, v26, v25
100040710: 4fdd939a    	fmul.2d	v26, v28, v29[0]
100040714: 4e7ad77a    	fadd.2d	v26, v27, v26
100040718: 4fdd9b9b    	fmul.2d	v27, v28, v29[1]
10004071c: 4e7bd6d6    	fadd.2d	v22, v22, v27
100040720: 3cc203fb    	ldur	q27, [sp, #32]
100040724: ad4c70dd    	ldp	q29, q28, [x6, #384]
100040728: 4fdd937e    	fmul.2d	v30, v27, v29[0]
10004072c: 4e7ed673    	fadd.2d	v19, v19, v30
100040730: 4fdd9b7d    	fmul.2d	v29, v27, v29[1]
100040734: 4e7dd6b5    	fadd.2d	v21, v21, v29
100040738: 4fdc937d    	fmul.2d	v29, v27, v28[0]
10004073c: 4e7dd6f7    	fadd.2d	v23, v23, v29
100040740: 4fdc9b7c    	fmul.2d	v28, v27, v28[1]
100040744: 4e7cd718    	fadd.2d	v24, v24, v28
100040748: ad4d70dd    	ldp	q29, q28, [x6, #416]
10004074c: 4fdd937e    	fmul.2d	v30, v27, v29[0]
100040750: 4e7ed694    	fadd.2d	v20, v20, v30
100040754: 4fdd9b7d    	fmul.2d	v29, v27, v29[1]
100040758: 4e7dd739    	fadd.2d	v25, v25, v29
10004075c: 4fdc937d    	fmul.2d	v29, v27, v28[0]
100040760: 4e7dd75a    	fadd.2d	v26, v26, v29
100040764: 4fdc9b7b    	fmul.2d	v27, v27, v28[1]
100040768: 4e7bd6d6    	fadd.2d	v22, v22, v27
10004076c: 3cc303fb    	ldur	q27, [sp, #48]
100040770: ad5270dd    	ldp	q29, q28, [x6, #576]
100040774: 4fdd937e    	fmul.2d	v30, v27, v29[0]
100040778: 4e7ed673    	fadd.2d	v19, v19, v30
10004077c: 4fdd9b7d    	fmul.2d	v29, v27, v29[1]
100040780: 4e7dd6b5    	fadd.2d	v21, v21, v29
100040784: 4fdc937d    	fmul.2d	v29, v27, v28[0]
100040788: 4e7dd6f7    	fadd.2d	v23, v23, v29
10004078c: 4fdc9b7c    	fmul.2d	v28, v27, v28[1]
100040790: 4e7cd718    	fadd.2d	v24, v24, v28
100040794: ad5370dd    	ldp	q29, q28, [x6, #608]
100040798: 4fdd937e    	fmul.2d	v30, v27, v29[0]
10004079c: 4e7ed694    	fadd.2d	v20, v20, v30
1000407a0: 4fdd9b7d    	fmul.2d	v29, v27, v29[1]
1000407a4: 4e7dd739    	fadd.2d	v25, v25, v29
1000407a8: 4fdc937d    	fmul.2d	v29, v27, v28[0]
1000407ac: 4e7dd75a    	fadd.2d	v26, v26, v29
1000407b0: 4fdc9b7b    	fmul.2d	v27, v27, v28[1]
1000407b4: 4e7bd6d6    	fadd.2d	v22, v22, v27
1000407b8: 3cc403fc    	ldur	q28, [sp, #64]
1000407bc: ad586cdd    	ldp	q29, q27, [x6, #768]
1000407c0: 4fdd939e    	fmul.2d	v30, v28, v29[0]
1000407c4: 4e7ed673    	fadd.2d	v19, v19, v30
1000407c8: 4fdd9b9d    	fmul.2d	v29, v28, v29[1]
1000407cc: 4e7dd6b5    	fadd.2d	v21, v21, v29
1000407d0: 4fdb939d    	fmul.2d	v29, v28, v27[0]
1000407d4: 4e7dd6f7    	fadd.2d	v23, v23, v29
1000407d8: 4fdb9b9b    	fmul.2d	v27, v28, v27[1]
1000407dc: 4e7bd718    	fadd.2d	v24, v24, v27
1000407e0: ad5974de    	ldp	q30, q29, [x6, #800]
1000407e4: 4fde939b    	fmul.2d	v27, v28, v30[0]
1000407e8: 4e7bd69b    	fadd.2d	v27, v20, v27
1000407ec: 4fde9b94    	fmul.2d	v20, v28, v30[1]
1000407f0: 4e74d739    	fadd.2d	v25, v25, v20
1000407f4: 4fdd9394    	fmul.2d	v20, v28, v29[0]
1000407f8: 4e74d75a    	fadd.2d	v26, v26, v20
1000407fc: 4fdd9b94    	fmul.2d	v20, v28, v29[1]
100040800: 4e74d6dc    	fadd.2d	v28, v22, v20
100040804: 3cc503fd    	ldur	q29, [sp, #80]
100040808: ad5e58d4    	ldp	q20, q22, [x6, #960]
10004080c: 4fd493be    	fmul.2d	v30, v29, v20[0]
100040810: 4e7ed673    	fadd.2d	v19, v19, v30
100040814: 4fd49bb4    	fmul.2d	v20, v29, v20[1]
100040818: 4e74d6b4    	fadd.2d	v20, v21, v20
10004081c: 4fd693b5    	fmul.2d	v21, v29, v22[0]
100040820: 4e75d6f5    	fadd.2d	v21, v23, v21
100040824: 4fd69bb6    	fmul.2d	v22, v29, v22[1]
100040828: 4e76d716    	fadd.2d	v22, v24, v22
10004082c: ad5f78d8    	ldp	q24, q30, [x6, #992]
100040830: 4fd893b7    	fmul.2d	v23, v29, v24[0]
100040834: 4e77d777    	fadd.2d	v23, v27, v23
100040838: 4fd89bb8    	fmul.2d	v24, v29, v24[1]
10004083c: 4e78d738    	fadd.2d	v24, v25, v24
100040840: 4fde93b9    	fmul.2d	v25, v29, v30[0]
100040844: 4e79d759    	fadd.2d	v25, v26, v25
100040848: 4fde9bba    	fmul.2d	v26, v29, v30[1]
10004084c: 4e7ad79a    	fadd.2d	v26, v28, v26
100040850: 3cc603fb    	ldur	q27, [sp, #96]
100040854: 911200ca    	add	x10, x6, #1152
100040858: ad40715d    	ldp	q29, q28, [x10]
10004085c: 4fdd937e    	fmul.2d	v30, v27, v29[0]
100040860: 4e7ed673    	fadd.2d	v19, v19, v30
100040864: 4fdd9b7d    	fmul.2d	v29, v27, v29[1]
100040868: 4e7dd694    	fadd.2d	v20, v20, v29
10004086c: 4fdc937d    	fmul.2d	v29, v27, v28[0]
100040870: 4e7dd6b5    	fadd.2d	v21, v21, v29
100040874: 4fdc9b7c    	fmul.2d	v28, v27, v28[1]
100040878: 4e7cd6d6    	fadd.2d	v22, v22, v28
10004087c: ad41715d    	ldp	q29, q28, [x10, #32]
100040880: 4fdd937e    	fmul.2d	v30, v27, v29[0]
100040884: 4e7ed6f7    	fadd.2d	v23, v23, v30
100040888: 4fdd9b7d    	fmul.2d	v29, v27, v29[1]
10004088c: 4e7dd718    	fadd.2d	v24, v24, v29
100040890: 4fdc937d    	fmul.2d	v29, v27, v28[0]
100040894: 4e7dd739    	fadd.2d	v25, v25, v29
100040898: 4fdc9b7b    	fmul.2d	v27, v27, v28[1]
10004089c: 4e7bd75a    	fadd.2d	v26, v26, v27
1000408a0: 3cc703fb    	ldur	q27, [sp, #112]
1000408a4: ad46715d    	ldp	q29, q28, [x10, #192]
1000408a8: 4fdd9367    	fmul.2d	v7, v27, v29[0]
1000408ac: 4e67d667    	fadd.2d	v7, v19, v7
1000408b0: 4fdd9b73    	fmul.2d	v19, v27, v29[1]
1000408b4: 4e73d693    	fadd.2d	v19, v20, v19
1000408b8: 4fdc9374    	fmul.2d	v20, v27, v28[0]
1000408bc: 4e74d6b4    	fadd.2d	v20, v21, v20
1000408c0: 4fdc9b75    	fmul.2d	v21, v27, v28[1]
1000408c4: 4e75d6d5    	fadd.2d	v21, v22, v21
1000408c8: ad477156    	ldp	q22, q28, [x10, #224]
1000408cc: 4fd69366    	fmul.2d	v6, v27, v22[0]
1000408d0: 4e66d6e6    	fadd.2d	v6, v23, v6
1000408d4: 4fd69b76    	fmul.2d	v22, v27, v22[1]
1000408d8: 4e76d716    	fadd.2d	v22, v24, v22
1000408dc: 4fdc9377    	fmul.2d	v23, v27, v28[0]
1000408e0: 4e77d737    	fadd.2d	v23, v25, v23
1000408e4: 4fdc9b78    	fmul.2d	v24, v27, v28[1]
1000408e8: 4e78d758    	fadd.2d	v24, v26, v24
1000408ec: 3cc803f9    	ldur	q25, [sp, #128]
1000408f0: ad4c695b    	ldp	q27, q26, [x10, #384]
1000408f4: 4fdb9325    	fmul.2d	v5, v25, v27[0]
1000408f8: 4e65d4e5    	fadd.2d	v5, v7, v5
1000408fc: 4fdb9b27    	fmul.2d	v7, v25, v27[1]
100040900: 4e67d667    	fadd.2d	v7, v19, v7
100040904: 4fda9333    	fmul.2d	v19, v25, v26[0]
100040908: 4e73d693    	fadd.2d	v19, v20, v19
10004090c: 4fda9b34    	fmul.2d	v20, v25, v26[1]
100040910: 4e74d6b4    	fadd.2d	v20, v21, v20
100040914: ad4d6955    	ldp	q21, q26, [x10, #416]
100040918: 4fd59324    	fmul.2d	v4, v25, v21[0]
10004091c: 4e64d4c4    	fadd.2d	v4, v6, v4
100040920: 4fd59b26    	fmul.2d	v6, v25, v21[1]
100040924: 4e66d6c6    	fadd.2d	v6, v22, v6
100040928: 4fda9335    	fmul.2d	v21, v25, v26[0]
10004092c: 4e75d6f5    	fadd.2d	v21, v23, v21
100040930: 4fda9b36    	fmul.2d	v22, v25, v26[1]
100040934: 4e76d716    	fadd.2d	v22, v24, v22
100040938: 3cc903f7    	ldur	q23, [sp, #144]
10004093c: ad526159    	ldp	q25, q24, [x10, #576]
100040940: 4fd992e3    	fmul.2d	v3, v23, v25[0]
100040944: 4e63d4a3    	fadd.2d	v3, v5, v3
100040948: 4fd99ae5    	fmul.2d	v5, v23, v25[1]
10004094c: 4e65d4e5    	fadd.2d	v5, v7, v5
100040950: 4fd892e7    	fmul.2d	v7, v23, v24[0]
100040954: 4e67d667    	fadd.2d	v7, v19, v7
100040958: 4fd89af3    	fmul.2d	v19, v23, v24[1]
10004095c: 4e73d693    	fadd.2d	v19, v20, v19
100040960: ad535158    	ldp	q24, q20, [x10, #608]
100040964: 4fd892e2    	fmul.2d	v2, v23, v24[0]
100040968: 4e62d482    	fadd.2d	v2, v4, v2
10004096c: 4fd89ae4    	fmul.2d	v4, v23, v24[1]
100040970: 4e64d4c4    	fadd.2d	v4, v6, v4
100040974: 4fd492e6    	fmul.2d	v6, v23, v20[0]
100040978: 4e66d6a6    	fadd.2d	v6, v21, v6
10004097c: 4fd49af4    	fmul.2d	v20, v23, v20[1]
100040980: 4e74d6d4    	fadd.2d	v20, v22, v20
100040984: 3cca03f6    	ldur	q22, [sp, #160]
100040988: ad585557    	ldp	q23, q21, [x10, #768]
10004098c: 4fd792c1    	fmul.2d	v1, v22, v23[0]
100040990: 4e61d461    	fadd.2d	v1, v3, v1
100040994: 4fd79ac3    	fmul.2d	v3, v22, v23[1]
100040998: 4e63d4a3    	fadd.2d	v3, v5, v3
10004099c: 4fd592c5    	fmul.2d	v5, v22, v21[0]
1000409a0: 4e65d4e5    	fadd.2d	v5, v7, v5
1000409a4: 4fd59ac7    	fmul.2d	v7, v22, v21[1]
1000409a8: 4e67d667    	fadd.2d	v7, v19, v7
1000409ac: ad595d40    	ldp	q0, q23, [x10, #800]
1000409b0: 4fc092d3    	fmul.2d	v19, v22, v0[0]
1000409b4: 4e73d453    	fadd.2d	v19, v2, v19
1000409b8: 4fc09ac0    	fmul.2d	v0, v22, v0[1]
1000409bc: 4e60d495    	fadd.2d	v21, v4, v0
1000409c0: 4fd792c0    	fmul.2d	v0, v22, v23[0]
1000409c4: 4e60d4c6    	fadd.2d	v6, v6, v0
1000409c8: 4fd79ac0    	fmul.2d	v0, v22, v23[1]
1000409cc: 4e60d694    	fadd.2d	v20, v20, v0
1000409d0: 3ccb03f6    	ldur	q22, [sp, #176]
1000409d4: ad5e1142    	ldp	q2, q4, [x10, #960]
1000409d8: 4fc292c0    	fmul.2d	v0, v22, v2[0]
1000409dc: 4e60d420    	fadd.2d	v0, v1, v0
1000409e0: 4fc29ac1    	fmul.2d	v1, v22, v2[1]
1000409e4: 4e61d461    	fadd.2d	v1, v3, v1
1000409e8: 4fc492c2    	fmul.2d	v2, v22, v4[0]
1000409ec: 4e62d4a2    	fadd.2d	v2, v5, v2
1000409f0: 4fc49ac3    	fmul.2d	v3, v22, v4[1]
1000409f4: 4e63d4e3    	fadd.2d	v3, v7, v3
1000409f8: ad5f1d45    	ldp	q5, q7, [x10, #992]
1000409fc: 4fc592c4    	fmul.2d	v4, v22, v5[0]
100040a00: 4e64d664    	fadd.2d	v4, v19, v4
100040a04: 4fc59ac5    	fmul.2d	v5, v22, v5[1]
100040a08: 4e65d6a5    	fadd.2d	v5, v21, v5
100040a0c: 4fc792d3    	fmul.2d	v19, v22, v7[0]
100040a10: 4e73d4c6    	fadd.2d	v6, v6, v19
100040a14: 4fc79ac7    	fmul.2d	v7, v22, v7[1]
100040a18: 4e67d687    	fadd.2d	v7, v20, v7
100040a1c: 3ccc03f3    	ldur	q19, [sp, #192]
100040a20: 912400c6    	add	x6, x6, #2304
100040a24: ad4050d5    	ldp	q21, q20, [x6]
100040a28: 4fd59276    	fmul.2d	v22, v19, v21[0]
100040a2c: 4e76d400    	fadd.2d	v0, v0, v22
100040a30: 4fd59a75    	fmul.2d	v21, v19, v21[1]
100040a34: 4e75d421    	fadd.2d	v1, v1, v21
100040a38: 4fd49275    	fmul.2d	v21, v19, v20[0]
100040a3c: 4e75d442    	fadd.2d	v2, v2, v21
100040a40: 4fd49a74    	fmul.2d	v20, v19, v20[1]
100040a44: 4e74d463    	fadd.2d	v3, v3, v20
100040a48: ad4150d5    	ldp	q21, q20, [x6, #32]
100040a4c: 4fd59276    	fmul.2d	v22, v19, v21[0]
100040a50: 4e76d484    	fadd.2d	v4, v4, v22
100040a54: 4fd59a75    	fmul.2d	v21, v19, v21[1]
100040a58: 4e75d4a5    	fadd.2d	v5, v5, v21
100040a5c: 4fd49275    	fmul.2d	v21, v19, v20[0]
100040a60: 4e75d4c6    	fadd.2d	v6, v6, v21
100040a64: 4fd49a73    	fmul.2d	v19, v19, v20[1]
100040a68: 4e73d4e7    	fadd.2d	v7, v7, v19
100040a6c: 3ccd03f3    	ldur	q19, [sp, #208]
100040a70: ad4650d5    	ldp	q21, q20, [x6, #192]
100040a74: 4fd59276    	fmul.2d	v22, v19, v21[0]
100040a78: 4e76d400    	fadd.2d	v0, v0, v22
100040a7c: 4fd59a75    	fmul.2d	v21, v19, v21[1]
100040a80: 4e75d421    	fadd.2d	v1, v1, v21
100040a84: 4fd49275    	fmul.2d	v21, v19, v20[0]
100040a88: 4e75d442    	fadd.2d	v2, v2, v21
100040a8c: 4fd49a74    	fmul.2d	v20, v19, v20[1]
100040a90: 4e74d463    	fadd.2d	v3, v3, v20
100040a94: ad4750d5    	ldp	q21, q20, [x6, #224]
100040a98: 4fd59276    	fmul.2d	v22, v19, v21[0]
100040a9c: 4e76d484    	fadd.2d	v4, v4, v22
100040aa0: 4fd59a75    	fmul.2d	v21, v19, v21[1]
100040aa4: 4e75d4a5    	fadd.2d	v5, v5, v21
100040aa8: 4fd49275    	fmul.2d	v21, v19, v20[0]
100040aac: 4e75d4c6    	fadd.2d	v6, v6, v21
100040ab0: 4fd49a73    	fmul.2d	v19, v19, v20[1]
100040ab4: 4e73d4e7    	fadd.2d	v7, v7, v19
100040ab8: 3cce03f3    	ldur	q19, [sp, #224]
100040abc: ad4c50d5    	ldp	q21, q20, [x6, #384]
100040ac0: 4fd59276    	fmul.2d	v22, v19, v21[0]
100040ac4: 4e76d400    	fadd.2d	v0, v0, v22
100040ac8: 4fd59a75    	fmul.2d	v21, v19, v21[1]
100040acc: 4e75d421    	fadd.2d	v1, v1, v21
100040ad0: 4fd49275    	fmul.2d	v21, v19, v20[0]
100040ad4: 4e75d442    	fadd.2d	v2, v2, v21
100040ad8: 4fd49a74    	fmul.2d	v20, v19, v20[1]
100040adc: 4e74d463    	fadd.2d	v3, v3, v20
100040ae0: ad4d50d5    	ldp	q21, q20, [x6, #416]
100040ae4: 4fd59276    	fmul.2d	v22, v19, v21[0]
100040ae8: 4e76d484    	fadd.2d	v4, v4, v22
100040aec: 4fd59a75    	fmul.2d	v21, v19, v21[1]
100040af0: 4e75d4a5    	fadd.2d	v5, v5, v21
100040af4: 4fd49275    	fmul.2d	v21, v19, v20[0]
100040af8: 4e75d4c6    	fadd.2d	v6, v6, v21
100040afc: 4fd49a73    	fmul.2d	v19, v19, v20[1]
100040b00: 4e73d4e7    	fadd.2d	v7, v7, v19
100040b04: 3ccf03f3    	ldur	q19, [sp, #240]
100040b08: ad5250d5    	ldp	q21, q20, [x6, #576]
100040b0c: 4fd59276    	fmul.2d	v22, v19, v21[0]
100040b10: 4e76d400    	fadd.2d	v0, v0, v22
100040b14: 4fd59a75    	fmul.2d	v21, v19, v21[1]
100040b18: 4e75d421    	fadd.2d	v1, v1, v21
100040b1c: 4fd49275    	fmul.2d	v21, v19, v20[0]
100040b20: 4e75d442    	fadd.2d	v2, v2, v21
100040b24: 4fd49a74    	fmul.2d	v20, v19, v20[1]
100040b28: 4e74d463    	fadd.2d	v3, v3, v20
100040b2c: ad5350d5    	ldp	q21, q20, [x6, #608]
100040b30: 4fd59276    	fmul.2d	v22, v19, v21[0]
100040b34: 4e76d484    	fadd.2d	v4, v4, v22
100040b38: 4fd59a75    	fmul.2d	v21, v19, v21[1]
100040b3c: 4e75d4a5    	fadd.2d	v5, v5, v21
100040b40: 4fd49275    	fmul.2d	v21, v19, v20[0]
100040b44: 4e75d4c6    	fadd.2d	v6, v6, v21
100040b48: 4fd49a73    	fmul.2d	v19, v19, v20[1]
100040b4c: 4e73d4e7    	fadd.2d	v7, v7, v19
100040b50: 3dc043f6    	ldr	q22, [sp, #256]
100040b54: ad584cd4    	ldp	q20, q19, [x6, #768]
100040b58: 4fd492d5    	fmul.2d	v21, v22, v20[0]
100040b5c: 4e75d400    	fadd.2d	v0, v0, v21
100040b60: 4fd49ad4    	fmul.2d	v20, v22, v20[1]
100040b64: 4e74d421    	fadd.2d	v1, v1, v20
100040b68: 4fd392d4    	fmul.2d	v20, v22, v19[0]
100040b6c: 4e74d442    	fadd.2d	v2, v2, v20
100040b70: 4fd39ad3    	fmul.2d	v19, v22, v19[1]
100040b74: 4e73d463    	fadd.2d	v3, v3, v19
100040b78: ad595cd4    	ldp	q20, q23, [x6, #800]
100040b7c: 4fd492d3    	fmul.2d	v19, v22, v20[0]
100040b80: 4e73d493    	fadd.2d	v19, v4, v19
100040b84: 4fd49ac4    	fmul.2d	v4, v22, v20[1]
100040b88: 4e64d4b4    	fadd.2d	v20, v5, v4
100040b8c: 4fd792c4    	fmul.2d	v4, v22, v23[0]
100040b90: 4e64d4d5    	fadd.2d	v21, v6, v4
100040b94: 4fd79ac4    	fmul.2d	v4, v22, v23[1]
100040b98: 4e64d4f6    	fadd.2d	v22, v7, v4
100040b9c: 3dc047f7    	ldr	q23, [sp, #272]
100040ba0: ad5e1cc5    	ldp	q5, q7, [x6, #960]
100040ba4: 4fc592e4    	fmul.2d	v4, v23, v5[0]
100040ba8: 4e64d404    	fadd.2d	v4, v0, v4
100040bac: 4fc59ae0    	fmul.2d	v0, v23, v5[1]
100040bb0: 4e60d426    	fadd.2d	v6, v1, v0
100040bb4: 4fc792e0    	fmul.2d	v0, v23, v7[0]
100040bb8: 4e60d445    	fadd.2d	v5, v2, v0
100040bbc: 4fc79ae0    	fmul.2d	v0, v23, v7[1]
100040bc0: 4e60d467    	fadd.2d	v7, v3, v0
100040bc4: ad5f0cc1    	ldp	q1, q3, [x6, #992]
100040bc8: 4fc192e0    	fmul.2d	v0, v23, v1[0]
100040bcc: 4e60d660    	fadd.2d	v0, v19, v0
100040bd0: 4fc19ae1    	fmul.2d	v1, v23, v1[1]
100040bd4: 4e61d682    	fadd.2d	v2, v20, v1
100040bd8: 4fc392e1    	fmul.2d	v1, v23, v3[0]
100040bdc: 4e61d6a1    	fadd.2d	v1, v21, v1
100040be0: 4fc39ae3    	fmul.2d	v3, v23, v3[1]
100040be4: 4e63d6c3    	fadd.2d	v3, v22, v3
100040be8: 3ce56ab3    	ldr	q19, [x21, x5]
100040bec: 91000881    	add	x1, x4, #2
100040bf0: d37df021    	lsl	x1, x1, #3
100040bf4: 3ce16ab4    	ldr	q20, [x21, x1]
100040bf8: 4ec61895    	uzp1.2d	v21, v4, v6
100040bfc: 6e73de53    	fmul.2d	v19, v18, v19
100040c00: 4e73d6b3    	fadd.2d	v19, v21, v19
100040c04: 4ec718b5    	uzp1.2d	v21, v5, v7
100040c08: 6e74de54    	fmul.2d	v20, v18, v20
100040c0c: 4e74d6b4    	fadd.2d	v20, v21, v20
100040c10: 8b040c61    	add	x1, x3, x4, lsl #3
100040c14: ad005033    	stp	q19, q20, [x1]
100040c18: 91006081    	add	x1, x4, #24
100040c1c: d37df025    	lsl	x5, x1, #3
100040c20: 3ce56ab3    	ldr	q19, [x21, x5]
100040c24: 91006885    	add	x5, x4, #26
100040c28: d37df0a5    	lsl	x5, x5, #3
100040c2c: 3ce56ab4    	ldr	q20, [x21, x5]
100040c30: 4ec65884    	uzp2.2d	v4, v4, v6
100040c34: 6e73de46    	fmul.2d	v6, v18, v19
100040c38: 4e66d484    	fadd.2d	v4, v4, v6
100040c3c: 4ec758a5    	uzp2.2d	v5, v5, v7
100040c40: 6e74de46    	fmul.2d	v6, v18, v20
100040c44: 4e66d4a5    	fadd.2d	v5, v5, v6
100040c48: 8b010c61    	add	x1, x3, x1, lsl #3
100040c4c: ad001424    	stp	q4, q5, [x1]
100040c50: 91001081    	add	x1, x4, #4
100040c54: d37df025    	lsl	x5, x1, #3
100040c58: 3ce56aa4    	ldr	q4, [x21, x5]
100040c5c: 91001885    	add	x5, x4, #6
100040c60: d37df0a5    	lsl	x5, x5, #3
100040c64: 3ce56aa5    	ldr	q5, [x21, x5]
100040c68: 4ec21806    	uzp1.2d	v6, v0, v2
100040c6c: 6e64de44    	fmul.2d	v4, v18, v4
100040c70: 4e64d4c4    	fadd.2d	v4, v6, v4
100040c74: 4ec31826    	uzp1.2d	v6, v1, v3
100040c78: 6e65de45    	fmul.2d	v5, v18, v5
100040c7c: 4e65d4c5    	fadd.2d	v5, v6, v5
100040c80: 8b010c61    	add	x1, x3, x1, lsl #3
100040c84: ad001424    	stp	q4, q5, [x1]
100040c88: 91007081    	add	x1, x4, #28
100040c8c: d37df025    	lsl	x5, x1, #3
100040c90: 3ce56aa4    	ldr	q4, [x21, x5]
100040c94: 91007885    	add	x5, x4, #30
100040c98: d37df0a5    	lsl	x5, x5, #3
100040c9c: 3ce56aa5    	ldr	q5, [x21, x5]
100040ca0: 4ec25800    	uzp2.2d	v0, v0, v2
100040ca4: 6e64de42    	fmul.2d	v2, v18, v4
100040ca8: 4e62d400    	fadd.2d	v0, v0, v2
100040cac: 4ec35821    	uzp2.2d	v1, v1, v3
100040cb0: 6e65de42    	fmul.2d	v2, v18, v5
100040cb4: 4e62d421    	fadd.2d	v1, v1, v2
100040cb8: 8b010c61    	add	x1, x3, x1, lsl #3
100040cbc: ad000420    	stp	q0, q1, [x1]
100040cc0: 91002084    	add	x4, x4, #8
100040cc4: f100609f    	cmp	x4, #24
100040cc8: 54ffcdc3    	b.lo	0x100040680 <_mech_compact_borrowed_f64_packet_v1+0x300>
100040ccc: d1000442    	sub	x2, x2, #1
100040cd0: 910582d6    	add	x22, x22, #352
100040cd4: 91060063    	add	x3, x3, #384
100040cd8: 910602b5    	add	x21, x21, #384
100040cdc: b5ffbdc2    	cbnz	x2, 0x100040494 <_mech_compact_borrowed_f64_packet_v1+0x114>
100040ce0: aa1903e2    	mov	x2, x25
100040ce4: f9000040    	str	x0, [x2]
100040ce8: d2803000    	mov	x0, #384
100040cec: f9000440    	str	x0, [x2, #8]
100040cf0: f9000840    	str	x0, [x2, #16]
100040cf4: d2800200    	mov	x0, #16
100040cf8: f9000c40    	str	x0, [x2, #24]
100040cfc: d2800300    	mov	x0, #24
100040d00: f9001040    	str	x0, [x2, #32]
100040d04: aa0703e1    	mov	x1, x7
100040d08: f9001441    	str	x1, [x2, #40]
100040d0c: d2800001    	mov	x1, #0
100040d10: aa0103e0    	mov	x0, x1
100040d14: 910483ff    	add	sp, sp, #288
100040d18: 6cc12be9    	ldp	d9, d10, [sp], #16
100040d1c: 6cc133eb    	ldp	d11, d12, [sp], #16
100040d20: a8c153f3    	ldp	x19, x20, [sp], #16
100040d24: a8c15bf5    	ldp	x21, x22, [sp], #16
100040d28: a8c163f7    	ldp	x23, x24, [sp], #16
100040d2c: a8c16bf9    	ldp	x25, x26, [sp], #16
100040d30: f84107fb    	ldr	x27, [sp], #16
100040d34: a8c17bfd    	ldp	x29, x30, [sp], #16
100040d38: d65f0fff    	retab
100040d3c: 97ffefb1    	bl	0x10003cc00 <_mech_compact_generic_borrowed_product>
100040d40: 910483ff    	add	sp, sp, #288
100040d44: 6cc12be9    	ldp	d9, d10, [sp], #16
100040d48: 6cc133eb    	ldp	d11, d12, [sp], #16
100040d4c: a8c153f3    	ldp	x19, x20, [sp], #16
100040d50: a8c15bf5    	ldp	x21, x22, [sp], #16
100040d54: a8c163f7    	ldp	x23, x24, [sp], #16
100040d58: a8c16bf9    	ldp	x25, x26, [sp], #16
100040d5c: f84107fb    	ldr	x27, [sp], #16
100040d60: a8c17bfd    	ldp	x29, x30, [sp], #16
100040d64: d65f0fff    	retab
100040d68: aa1a03e0    	mov	x0, x26
100040d6c: aa1b03e1    	mov	x1, x27
100040d70: aa1903e2    	mov	x2, x25
100040d74: 17fffff2    	b	0x100040d3c <_mech_compact_borrowed_f64_packet_v1+0x9bc>
100040d78: aa1a03e0    	mov	x0, x26
100040d7c: aa1b03e1    	mov	x1, x27
100040d80: 17ffffef    	b	0x100040d3c <_mech_compact_borrowed_f64_packet_v1+0x9bc>
		...
100040d90: 00000010    	udf	#16
100040d94: 00000000    	udf	#0
100040d98: 00000016    	udf	#22
100040d9c: 00000000    	udf	#0
100040da0: 00000016    	udf	#22
100040da4: 00000000    	udf	#0
100040da8: 00000012    	udf	#18
100040dac: 00000000    	udf	#0
100040db0: 00000012    	udf	#18
100040db4: 00000000    	udf	#0
100040db8: 00000018    	udf	#24
100040dbc: 00000000    	udf	#0
100040dc0: 00000010    	udf	#16
100040dc4: 00000000    	udf	#0
100040dc8: 00000018    	udf	#24
100040dcc: 00000000    	udf	#0
