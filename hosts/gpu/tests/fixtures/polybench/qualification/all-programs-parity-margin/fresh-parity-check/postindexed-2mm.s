
/private/tmp/mech-polybench-goal/indexed-vector-loads/entry/2mm/original/worker:	file format mach-o arm64

Disassembly of section __TEXT,__text:

0000000100040600 <_mech_compact_borrowed_f64_packet_v1>:
100040600: d503237f    	pacibsp
100040604: a9bf7bfd    	stp	x29, x30, [sp, #-16]!
100040608: 910003fd    	mov	x29, sp
10004060c: f81f0ffc    	str	x28, [sp, #-16]!
100040610: a9bf6bf9    	stp	x25, x26, [sp, #-16]!
100040614: a9bf63f7    	stp	x23, x24, [sp, #-16]!
100040618: a9bf5bf5    	stp	x21, x22, [sp, #-16]!
10004061c: a9bf53f3    	stp	x19, x20, [sp, #-16]!
100040620: fc1f0fee    	str	d14, [sp, #-16]!
100040624: 6dbf37ec    	stp	d12, d13, [sp, #-16]!
100040628: 6dbf2fea    	stp	d10, d11, [sp, #-16]!
10004062c: 6dbf27e8    	stp	d8, d9, [sp, #-16]!
100040630: d10483ff    	sub	sp, sp, #288
100040634: aa0203f9    	mov	x25, x2
100040638: aa0003fa    	mov	x26, x0
10004063c: f9400036    	ldr	x22, [x1]
100040640: f9400420    	ldr	x0, [x1, #8]
100040644: 3cc18034    	ldur	q20, [x1, #24]
100040648: f9401834    	ldr	x20, [x1, #48]
10004064c: f9401c22    	ldr	x2, [x1, #56]
100040650: 3cc48035    	ldur	q21, [x1, #72]
100040654: f9403035    	ldr	x21, [x1, #96]
100040658: f9403423    	ldr	x3, [x1, #104]
10004065c: 3cc78036    	ldur	q22, [x1, #120]
100040660: f9404833    	ldr	x19, [x1, #144]
100040664: f9404c24    	ldr	x4, [x1, #152]
100040668: 3cca8037    	ldur	q23, [x1, #168]
10004066c: f9406038    	ldr	x24, [x1, #192]
100040670: f9406437    	ldr	x23, [x1, #200]
100040674: aa0103fc    	mov	x28, x1
100040678: 9c003558    	ldr	q24, 0x100040d20 <_mech_compact_borrowed_f64_packet_v1+0x720>
10004067c: 6e381e94    	eor.16b	v20, v20, v24
100040680: 9c003598    	ldr	q24, 0x100040d30 <_mech_compact_borrowed_f64_packet_v1+0x730>
100040684: 6e381eb5    	eor.16b	v21, v21, v24
100040688: 4eb51e94    	orr.16b	v20, v20, v21
10004068c: 9c0035b5    	ldr	q21, 0x100040d40 <_mech_compact_borrowed_f64_packet_v1+0x740>
100040690: 6e351ed5    	eor.16b	v21, v22, v21
100040694: 4eb51e94    	orr.16b	v20, v20, v21
100040698: 9c0035d5    	ldr	q21, 0x100040d50 <_mech_compact_borrowed_f64_packet_v1+0x750>
10004069c: 6e351ef5    	eor.16b	v21, v23, v21
1000406a0: 4eb51e94    	orr.16b	v20, v20, v21
1000406a4: d2802c01    	mov	x1, #352
1000406a8: ca010000    	eor	x0, x0, x1
1000406ac: d2803181    	mov	x1, #396
1000406b0: ca010041    	eor	x1, x2, x1
1000406b4: aa010000    	orr	x0, x0, x1
1000406b8: d2803601    	mov	x1, #432
1000406bc: ca010061    	eor	x1, x3, x1
1000406c0: aa010000    	orr	x0, x0, x1
1000406c4: d2790481    	eor	x1, x4, #0x180
1000406c8: aa010000    	orr	x0, x0, x1
1000406cc: 4e080c15    	dup.2d	v21, x0
1000406d0: 4eb51e94    	orr.16b	v20, v20, v21
1000406d4: 6eb4a693    	umaxp.4s	v19, v20, v20
1000406d8: 4e083e60    	mov.d	x0, v19[0]
1000406dc: b50031a0    	cbnz	x0, 0x100040d10 <_mech_compact_borrowed_f64_packet_v1+0x710>
1000406e0: d2803001    	mov	x1, #384
1000406e4: b0fffe22    	adrp	x2, 0x100005000 <_mech_compact_generic_borrowed_product+0x3778>
1000406e8: 9116f042    	add	x2, x2, #1468
1000406ec: aa1a03e0    	mov	x0, x26
1000406f0: d63f0040    	blr	x2
1000406f4: aa0103e8    	mov	x8, x1
1000406f8: b4003040    	cbz	x0, 0x100040d00 <_mech_compact_borrowed_f64_packet_v1+0x700>
1000406fc: d2800102    	mov	x2, #8
100040700: 4f00e416    	movi.16b	v22, #0
100040704: 9e670317    	fmov	d23, x24
100040708: 4e0806f7    	dup.2d	v23, v23[0]
10004070c: 910003e3    	mov	x3, sp
100040710: 9e6702f8    	fmov	d24, x23
100040714: 4e080718    	dup.2d	v24, v24[0]
100040718: aa0003e4    	mov	x4, x0
10004071c: fd4002db    	ldr	d27, [x22]
100040720: 9102c2c1    	add	x1, x22, #176
100040724: 4d40843b    	ld1.d	{ v27 }[1], [x1]
100040728: 91020281    	add	x1, x20, #128
10004072c: ad7c643a    	ldp	q26, q25, [x1, #-128]
100040730: 4fda937c    	fmul.2d	v28, v27, v26[0]
100040734: 4e7cd6c7    	fadd.2d	v7, v22, v28
100040738: 4fda9b7a    	fmul.2d	v26, v27, v26[1]
10004073c: 4e7ad6d1    	fadd.2d	v17, v22, v26
100040740: 4fd9937a    	fmul.2d	v26, v27, v25[0]
100040744: 4e7ad6d0    	fadd.2d	v16, v22, v26
100040748: 4fd99b79    	fmul.2d	v25, v27, v25[1]
10004074c: 4e79d6d2    	fadd.2d	v18, v22, v25
100040750: ad7d7035    	ldp	q21, q28, [x1, #-96]
100040754: 4fd59379    	fmul.2d	v25, v27, v21[0]
100040758: 4e79d6d4    	fadd.2d	v20, v22, v25
10004075c: 4fd59b75    	fmul.2d	v21, v27, v21[1]
100040760: 4e75d6d9    	fadd.2d	v25, v22, v21
100040764: 4fdc9375    	fmul.2d	v21, v27, v28[0]
100040768: 4e75d6da    	fadd.2d	v26, v22, v21
10004076c: 4fdc9b75    	fmul.2d	v21, v27, v28[1]
100040770: 4e75d6dd    	fadd.2d	v29, v22, v21
100040774: ad7e543c    	ldp	q28, q21, [x1, #-64]
100040778: 4fdc937e    	fmul.2d	v30, v27, v28[0]
10004077c: 4e7ed6c0    	fadd.2d	v0, v22, v30
100040780: 4fdc9b7c    	fmul.2d	v28, v27, v28[1]
100040784: 4e7cd6c2    	fadd.2d	v2, v22, v28
100040788: 4fd5937c    	fmul.2d	v28, v27, v21[0]
10004078c: 4e7cd6c1    	fadd.2d	v1, v22, v28
100040790: 4fd59b75    	fmul.2d	v21, v27, v21[1]
100040794: 4e75d6c3    	fadd.2d	v3, v22, v21
100040798: ad7f5433    	ldp	q19, q21, [x1, #-32]
10004079c: 4fd3937c    	fmul.2d	v28, v27, v19[0]
1000407a0: 4e7cd6c4    	fadd.2d	v4, v22, v28
1000407a4: 4fd39b73    	fmul.2d	v19, v27, v19[1]
1000407a8: 4e73d6c6    	fadd.2d	v6, v22, v19
1000407ac: 4fd59373    	fmul.2d	v19, v27, v21[0]
1000407b0: 4e73d6c5    	fadd.2d	v5, v22, v19
1000407b4: 4fd59b73    	fmul.2d	v19, v27, v21[1]
1000407b8: 4e73d6d3    	fadd.2d	v19, v22, v19
1000407bc: 91024025    	add	x5, x1, #144
1000407c0: 3dc0229c    	ldr	q28, [x20, #128]
1000407c4: 4fdc9375    	fmul.2d	v21, v27, v28[0]
1000407c8: 4e75d6d5    	fadd.2d	v21, v22, v21
1000407cc: 4fdc9b7b    	fmul.2d	v27, v27, v28[1]
1000407d0: 4e7bd6db    	fadd.2d	v27, v22, v27
1000407d4: 910022c6    	add	x6, x22, #8
1000407d8: d28002a7    	mov	x7, #21
1000407dc: fd4000dc    	ldr	d28, [x6]
1000407e0: 9102c0c1    	add	x1, x6, #176
1000407e4: 4d40843c    	ld1.d	{ v28 }[1], [x1]
1000407e8: ad7c78bf    	ldp	q31, q30, [x5, #-128]
1000407ec: 4fdf9388    	fmul.2d	v8, v28, v31[0]
1000407f0: 4e68d4e7    	fadd.2d	v7, v7, v8
1000407f4: 4fdf9b9f    	fmul.2d	v31, v28, v31[1]
1000407f8: 4e7fd631    	fadd.2d	v17, v17, v31
1000407fc: 4fde939f    	fmul.2d	v31, v28, v30[0]
100040800: 4e7fd610    	fadd.2d	v16, v16, v31
100040804: 4fde9b9e    	fmul.2d	v30, v28, v30[1]
100040808: 4e7ed652    	fadd.2d	v18, v18, v30
10004080c: ad7d78bf    	ldp	q31, q30, [x5, #-96]
100040810: 4fdf9388    	fmul.2d	v8, v28, v31[0]
100040814: 4e68d694    	fadd.2d	v20, v20, v8
100040818: 4fdf9b9f    	fmul.2d	v31, v28, v31[1]
10004081c: 4e7fd739    	fadd.2d	v25, v25, v31
100040820: 4fde939f    	fmul.2d	v31, v28, v30[0]
100040824: 4e7fd75a    	fadd.2d	v26, v26, v31
100040828: 4fde9b9e    	fmul.2d	v30, v28, v30[1]
10004082c: 4e7ed7bd    	fadd.2d	v29, v29, v30
100040830: ad7e78bf    	ldp	q31, q30, [x5, #-64]
100040834: 4fdf9388    	fmul.2d	v8, v28, v31[0]
100040838: 4e68d400    	fadd.2d	v0, v0, v8
10004083c: 4fdf9b9f    	fmul.2d	v31, v28, v31[1]
100040840: 4e7fd442    	fadd.2d	v2, v2, v31
100040844: 4fde939f    	fmul.2d	v31, v28, v30[0]
100040848: 4e7fd421    	fadd.2d	v1, v1, v31
10004084c: 4fde9b9e    	fmul.2d	v30, v28, v30[1]
100040850: 4e7ed463    	fadd.2d	v3, v3, v30
100040854: ad7f78bf    	ldp	q31, q30, [x5, #-32]
100040858: 4fdf9388    	fmul.2d	v8, v28, v31[0]
10004085c: 4e68d484    	fadd.2d	v4, v4, v8
100040860: 4fdf9b9f    	fmul.2d	v31, v28, v31[1]
100040864: 4e7fd4c6    	fadd.2d	v6, v6, v31
100040868: 4fde939f    	fmul.2d	v31, v28, v30[0]
10004086c: 4e7fd4a5    	fadd.2d	v5, v5, v31
100040870: 4fde9b9e    	fmul.2d	v30, v28, v30[1]
100040874: 4e7ed673    	fadd.2d	v19, v19, v30
100040878: 3cc904be    	ldr	q30, [x5], #144
10004087c: 4fde939f    	fmul.2d	v31, v28, v30[0]
100040880: 4e7fd6b5    	fadd.2d	v21, v21, v31
100040884: 4fde9b9c    	fmul.2d	v28, v28, v30[1]
100040888: 4e7cd77b    	fadd.2d	v27, v27, v28
10004088c: d10004e7    	sub	x7, x7, #1
100040890: 910020c6    	add	x6, x6, #8
100040894: b5fffa47    	cbnz	x7, 0x1000407dc <_mech_compact_borrowed_f64_packet_v1+0x1dc>
100040898: 6e67defc    	fmul.2d	v28, v23, v7
10004089c: 6e71defe    	fmul.2d	v30, v23, v17
1000408a0: ad00787c    	stp	q28, q30, [x3]
1000408a4: 6e70defc    	fmul.2d	v28, v23, v16
1000408a8: 6e72defe    	fmul.2d	v30, v23, v18
1000408ac: ad01787c    	stp	q28, q30, [x3, #32]
1000408b0: 6e74def4    	fmul.2d	v20, v23, v20
1000408b4: 6e79def9    	fmul.2d	v25, v23, v25
1000408b8: ad026474    	stp	q20, q25, [x3, #64]
1000408bc: 6e7adef9    	fmul.2d	v25, v23, v26
1000408c0: 6e7ddefa    	fmul.2d	v26, v23, v29
1000408c4: ad036879    	stp	q25, q26, [x3, #96]
1000408c8: 6e60def9    	fmul.2d	v25, v23, v0
1000408cc: 6e62defa    	fmul.2d	v26, v23, v2
1000408d0: ad046879    	stp	q25, q26, [x3, #128]
1000408d4: 6e61def9    	fmul.2d	v25, v23, v1
1000408d8: 6e63defa    	fmul.2d	v26, v23, v3
1000408dc: ad056879    	stp	q25, q26, [x3, #160]
1000408e0: 6e64def9    	fmul.2d	v25, v23, v4
1000408e4: 6e66defa    	fmul.2d	v26, v23, v6
1000408e8: ad066879    	stp	q25, q26, [x3, #192]
1000408ec: 6e65def9    	fmul.2d	v25, v23, v5
1000408f0: 6e73defa    	fmul.2d	v26, v23, v19
1000408f4: ad076879    	stp	q25, q26, [x3, #224]
1000408f8: 6e75defa    	fmul.2d	v26, v23, v21
1000408fc: 6e7bdefb    	fmul.2d	v27, v23, v27
100040900: ad086c7a    	stp	q26, q27, [x3, #256]
100040904: 91004065    	add	x5, x3, #16
100040908: 3cc003e2    	ldur	q2, [sp]
10004090c: 910282a7    	add	x7, x21, #160
100040910: ad7b70fb    	ldp	q27, q28, [x7, #-160]
100040914: 4fdb905d    	fmul.2d	v29, v2, v27[0]
100040918: 4e7dd6df    	fadd.2d	v31, v22, v29
10004091c: 4fdb985b    	fmul.2d	v27, v2, v27[1]
100040920: 4e7bd6c9    	fadd.2d	v9, v22, v27
100040924: 4fdc905b    	fmul.2d	v27, v2, v28[0]
100040928: 4e7bd6c8    	fadd.2d	v8, v22, v27
10004092c: 4fdc985b    	fmul.2d	v27, v2, v28[1]
100040930: 4e7bd6ca    	fadd.2d	v10, v22, v27
100040934: ad7c74fa    	ldp	q26, q29, [x7, #-128]
100040938: 4fda905b    	fmul.2d	v27, v2, v26[0]
10004093c: 4e7bd6d5    	fadd.2d	v21, v22, v27
100040940: 4fda985a    	fmul.2d	v26, v2, v26[1]
100040944: 4e7ad6dc    	fadd.2d	v28, v22, v26
100040948: 4fdd905a    	fmul.2d	v26, v2, v29[0]
10004094c: 4e7ad6db    	fadd.2d	v27, v22, v26
100040950: 4fdd985a    	fmul.2d	v26, v2, v29[1]
100040954: 4e7ad6dd    	fadd.2d	v29, v22, v26
100040958: ad7d68f9    	ldp	q25, q26, [x7, #-96]
10004095c: 4fd9905e    	fmul.2d	v30, v2, v25[0]
100040960: 4e7ed6c4    	fadd.2d	v4, v22, v30
100040964: 4fd99859    	fmul.2d	v25, v2, v25[1]
100040968: 4e79d6c7    	fadd.2d	v7, v22, v25
10004096c: 4fda9059    	fmul.2d	v25, v2, v26[0]
100040970: 4e79d6c5    	fadd.2d	v5, v22, v25
100040974: 4fda9859    	fmul.2d	v25, v2, v26[1]
100040978: 4e79d6d4    	fadd.2d	v20, v22, v25
10004097c: ad7e64fa    	ldp	q26, q25, [x7, #-64]
100040980: 4fda905e    	fmul.2d	v30, v2, v26[0]
100040984: 4e7ed6c3    	fadd.2d	v3, v22, v30
100040988: 4fda985a    	fmul.2d	v26, v2, v26[1]
10004098c: 4e7ad6c6    	fadd.2d	v6, v22, v26
100040990: 4fd9905a    	fmul.2d	v26, v2, v25[0]
100040994: 4e7ad6d1    	fadd.2d	v17, v22, v26
100040998: 4fd99859    	fmul.2d	v25, v2, v25[1]
10004099c: 4e79d6d2    	fadd.2d	v18, v22, v25
1000409a0: ad7f68f9    	ldp	q25, q26, [x7, #-32]
1000409a4: 4fd9905e    	fmul.2d	v30, v2, v25[0]
1000409a8: 4e7ed6d0    	fadd.2d	v16, v22, v30
1000409ac: 4fd99859    	fmul.2d	v25, v2, v25[1]
1000409b0: 4e79d6d3    	fadd.2d	v19, v22, v25
1000409b4: 4fda9059    	fmul.2d	v25, v2, v26[0]
1000409b8: 4e79d6d9    	fadd.2d	v25, v22, v25
1000409bc: 4fda985a    	fmul.2d	v26, v2, v26[1]
1000409c0: 4e7ad6da    	fadd.2d	v26, v22, v26
1000409c4: 910300e6    	add	x6, x7, #192
1000409c8: ad402ce0    	ldp	q0, q11, [x7]
1000409cc: 4fc0905e    	fmul.2d	v30, v2, v0[0]
1000409d0: 4e7ed6de    	fadd.2d	v30, v22, v30
1000409d4: 4fc09840    	fmul.2d	v0, v2, v0[1]
1000409d8: 4e60d6c1    	fadd.2d	v1, v22, v0
1000409dc: 4fcb9040    	fmul.2d	v0, v2, v11[0]
1000409e0: 4e60d6c0    	fadd.2d	v0, v22, v0
1000409e4: 4fcb9842    	fmul.2d	v2, v2, v11[1]
1000409e8: 4e62d6c2    	fadd.2d	v2, v22, v2
1000409ec: d2800227    	mov	x7, #17
1000409f0: 3cc104ab    	ldr	q11, [x5], #16
1000409f4: ad7b30cd    	ldp	q13, q12, [x6, #-160]
1000409f8: 4fcd916e    	fmul.2d	v14, v11, v13[0]
1000409fc: 4e6ed7ff    	fadd.2d	v31, v31, v14
100040a00: 4fcd996d    	fmul.2d	v13, v11, v13[1]
100040a04: 4e6dd529    	fadd.2d	v9, v9, v13
100040a08: 4fcc916d    	fmul.2d	v13, v11, v12[0]
100040a0c: 4e6dd508    	fadd.2d	v8, v8, v13
100040a10: 4fcc996c    	fmul.2d	v12, v11, v12[1]
100040a14: 4e6cd54a    	fadd.2d	v10, v10, v12
100040a18: ad7c30cd    	ldp	q13, q12, [x6, #-128]
100040a1c: 4fcd916e    	fmul.2d	v14, v11, v13[0]
100040a20: 4e6ed6b5    	fadd.2d	v21, v21, v14
100040a24: 4fcd996d    	fmul.2d	v13, v11, v13[1]
100040a28: 4e6dd79c    	fadd.2d	v28, v28, v13
100040a2c: 4fcc916d    	fmul.2d	v13, v11, v12[0]
100040a30: 4e6dd77b    	fadd.2d	v27, v27, v13
100040a34: 4fcc996c    	fmul.2d	v12, v11, v12[1]
100040a38: 4e6cd7bd    	fadd.2d	v29, v29, v12
100040a3c: ad7d30cd    	ldp	q13, q12, [x6, #-96]
100040a40: 4fcd916e    	fmul.2d	v14, v11, v13[0]
100040a44: 4e6ed484    	fadd.2d	v4, v4, v14
100040a48: 4fcd996d    	fmul.2d	v13, v11, v13[1]
100040a4c: 4e6dd4e7    	fadd.2d	v7, v7, v13
100040a50: 4fcc916d    	fmul.2d	v13, v11, v12[0]
100040a54: 4e6dd4a5    	fadd.2d	v5, v5, v13
100040a58: 4fcc996c    	fmul.2d	v12, v11, v12[1]
100040a5c: 4e6cd694    	fadd.2d	v20, v20, v12
100040a60: ad7e30cd    	ldp	q13, q12, [x6, #-64]
100040a64: 4fcd916e    	fmul.2d	v14, v11, v13[0]
100040a68: 4e6ed463    	fadd.2d	v3, v3, v14
100040a6c: 4fcd996d    	fmul.2d	v13, v11, v13[1]
100040a70: 4e6dd4c6    	fadd.2d	v6, v6, v13
100040a74: 4fcc916d    	fmul.2d	v13, v11, v12[0]
100040a78: 4e6dd631    	fadd.2d	v17, v17, v13
100040a7c: 4fcc996c    	fmul.2d	v12, v11, v12[1]
100040a80: 4e6cd652    	fadd.2d	v18, v18, v12
100040a84: ad7f30cd    	ldp	q13, q12, [x6, #-32]
100040a88: 4fcd916e    	fmul.2d	v14, v11, v13[0]
100040a8c: 4e6ed610    	fadd.2d	v16, v16, v14
100040a90: 4fcd996d    	fmul.2d	v13, v11, v13[1]
100040a94: 4e6dd673    	fadd.2d	v19, v19, v13
100040a98: 4fcc916d    	fmul.2d	v13, v11, v12[0]
100040a9c: 4e6dd739    	fadd.2d	v25, v25, v13
100040aa0: 4fcc996c    	fmul.2d	v12, v11, v12[1]
100040aa4: 4e6cd75a    	fadd.2d	v26, v26, v12
100040aa8: acc630cd    	ldp	q13, q12, [x6], #192
100040aac: 4fcd916e    	fmul.2d	v14, v11, v13[0]
100040ab0: 4e6ed7de    	fadd.2d	v30, v30, v14
100040ab4: 4fcd996d    	fmul.2d	v13, v11, v13[1]
100040ab8: 4e6dd421    	fadd.2d	v1, v1, v13
100040abc: 4fcc916d    	fmul.2d	v13, v11, v12[0]
100040ac0: 4e6dd400    	fadd.2d	v0, v0, v13
100040ac4: 4fcc996b    	fmul.2d	v11, v11, v12[1]
100040ac8: 4e6bd442    	fadd.2d	v2, v2, v11
100040acc: d10004e7    	sub	x7, x7, #1
100040ad0: b5fff907    	cbnz	x7, 0x1000409f0 <_mech_compact_borrowed_f64_packet_v1+0x3f0>
100040ad4: ad402e6c    	ldp	q12, q11, [x19]
100040ad8: 4ec91bed    	uzp1.2d	v13, v31, v9
100040adc: 6e6cdf0c    	fmul.2d	v12, v24, v12
100040ae0: 4e6cd5ac    	fadd.2d	v12, v13, v12
100040ae4: 4eca190d    	uzp1.2d	v13, v8, v10
100040ae8: 6e6bdf0b    	fmul.2d	v11, v24, v11
100040aec: 4e6bd5ab    	fadd.2d	v11, v13, v11
100040af0: ad002c8c    	stp	q12, q11, [x4]
100040af4: ad462e6c    	ldp	q12, q11, [x19, #192]
100040af8: 4ec95bff    	uzp2.2d	v31, v31, v9
100040afc: 6e6cdf09    	fmul.2d	v9, v24, v12
100040b00: 4e69d7ff    	fadd.2d	v31, v31, v9
100040b04: 4eca5908    	uzp2.2d	v8, v8, v10
100040b08: 6e6bdf09    	fmul.2d	v9, v24, v11
100040b0c: 4e69d508    	fadd.2d	v8, v8, v9
100040b10: ad06209f    	stp	q31, q8, [x4, #192]
100040b14: ad417e68    	ldp	q8, q31, [x19, #32]
100040b18: 4edc1aa9    	uzp1.2d	v9, v21, v28
100040b1c: 6e68df08    	fmul.2d	v8, v24, v8
100040b20: 4e68d528    	fadd.2d	v8, v9, v8
100040b24: 4edd1b69    	uzp1.2d	v9, v27, v29
100040b28: 6e7fdf1f    	fmul.2d	v31, v24, v31
100040b2c: 4e7fd53f    	fadd.2d	v31, v9, v31
100040b30: ad017c88    	stp	q8, q31, [x4, #32]
100040b34: ad477e68    	ldp	q8, q31, [x19, #224]
100040b38: 4edc5ab5    	uzp2.2d	v21, v21, v28
100040b3c: 6e68df1c    	fmul.2d	v28, v24, v8
100040b40: 4e7cd6b5    	fadd.2d	v21, v21, v28
100040b44: 4edd5b7b    	uzp2.2d	v27, v27, v29
100040b48: 6e7fdf1c    	fmul.2d	v28, v24, v31
100040b4c: 4e7cd77b    	fadd.2d	v27, v27, v28
100040b50: ad076c95    	stp	q21, q27, [x4, #224]
100040b54: ad42567b    	ldp	q27, q21, [x19, #64]
100040b58: 4ec7189c    	uzp1.2d	v28, v4, v7
100040b5c: 6e7bdf1b    	fmul.2d	v27, v24, v27
100040b60: 4e7bd79b    	fadd.2d	v27, v28, v27
100040b64: 4ed418bc    	uzp1.2d	v28, v5, v20
100040b68: 6e75df15    	fmul.2d	v21, v24, v21
100040b6c: 4e75d795    	fadd.2d	v21, v28, v21
100040b70: ad02549b    	stp	q27, q21, [x4, #64]
100040b74: ad48567b    	ldp	q27, q21, [x19, #256]
100040b78: 4ec7589c    	uzp2.2d	v28, v4, v7
100040b7c: 6e7bdf1b    	fmul.2d	v27, v24, v27
100040b80: 4e7bd79b    	fadd.2d	v27, v28, v27
100040b84: 4ed458b4    	uzp2.2d	v20, v5, v20
100040b88: 6e75df15    	fmul.2d	v21, v24, v21
100040b8c: 4e75d694    	fadd.2d	v20, v20, v21
100040b90: ad08509b    	stp	q27, q20, [x4, #256]
100040b94: ad435275    	ldp	q21, q20, [x19, #96]
100040b98: 4ec6187b    	uzp1.2d	v27, v3, v6
100040b9c: 6e75df15    	fmul.2d	v21, v24, v21
100040ba0: 4e75d775    	fadd.2d	v21, v27, v21
100040ba4: 4ed21a3b    	uzp1.2d	v27, v17, v18
100040ba8: 6e74df14    	fmul.2d	v20, v24, v20
100040bac: 4e74d774    	fadd.2d	v20, v27, v20
100040bb0: ad035095    	stp	q21, q20, [x4, #96]
100040bb4: ad495275    	ldp	q21, q20, [x19, #288]
100040bb8: 4ec6587b    	uzp2.2d	v27, v3, v6
100040bbc: 6e75df15    	fmul.2d	v21, v24, v21
100040bc0: 4e75d775    	fadd.2d	v21, v27, v21
100040bc4: 4ed25a32    	uzp2.2d	v18, v17, v18
100040bc8: 6e74df14    	fmul.2d	v20, v24, v20
100040bcc: 4e74d652    	fadd.2d	v18, v18, v20
100040bd0: ad094895    	stp	q21, q18, [x4, #288]
100040bd4: ad445272    	ldp	q18, q20, [x19, #128]
100040bd8: 4ed31a15    	uzp1.2d	v21, v16, v19
100040bdc: 6e72df12    	fmul.2d	v18, v24, v18
100040be0: 4e72d6b2    	fadd.2d	v18, v21, v18
100040be4: 4eda1b35    	uzp1.2d	v21, v25, v26
100040be8: 6e74df14    	fmul.2d	v20, v24, v20
100040bec: 4e74d6b4    	fadd.2d	v20, v21, v20
100040bf0: ad045092    	stp	q18, q20, [x4, #128]
100040bf4: ad4a5272    	ldp	q18, q20, [x19, #320]
100040bf8: 4ed35a13    	uzp2.2d	v19, v16, v19
100040bfc: 6e72df12    	fmul.2d	v18, v24, v18
100040c00: 4e72d672    	fadd.2d	v18, v19, v18
100040c04: 4eda5b33    	uzp2.2d	v19, v25, v26
100040c08: 6e74df14    	fmul.2d	v20, v24, v20
100040c0c: 4e74d673    	fadd.2d	v19, v19, v20
100040c10: ad0a4c92    	stp	q18, q19, [x4, #320]
100040c14: ad454e72    	ldp	q18, q19, [x19, #160]
100040c18: 4ec11bd4    	uzp1.2d	v20, v30, v1
100040c1c: 6e72df12    	fmul.2d	v18, v24, v18
100040c20: 4e72d692    	fadd.2d	v18, v20, v18
100040c24: 4ec21814    	uzp1.2d	v20, v0, v2
100040c28: 6e73df13    	fmul.2d	v19, v24, v19
100040c2c: 4e73d693    	fadd.2d	v19, v20, v19
100040c30: ad054c92    	stp	q18, q19, [x4, #160]
100040c34: ad4b4e72    	ldp	q18, q19, [x19, #352]
100040c38: 4ec15bd4    	uzp2.2d	v20, v30, v1
100040c3c: 6e72df12    	fmul.2d	v18, v24, v18
100040c40: 4e72d692    	fadd.2d	v18, v20, v18
100040c44: 4ec25814    	uzp2.2d	v20, v0, v2
100040c48: 6e73df13    	fmul.2d	v19, v24, v19
100040c4c: 4e73d693    	fadd.2d	v19, v20, v19
100040c50: ad0b4c92    	stp	q18, q19, [x4, #352]
100040c54: d1000442    	sub	x2, x2, #1
100040c58: 910582d6    	add	x22, x22, #352
100040c5c: 91060084    	add	x4, x4, #384
100040c60: 91060273    	add	x19, x19, #384
100040c64: b5ffd5c2    	cbnz	x2, 0x10004071c <_mech_compact_borrowed_f64_packet_v1+0x11c>
100040c68: aa1903e2    	mov	x2, x25
100040c6c: f9000040    	str	x0, [x2]
100040c70: d2803000    	mov	x0, #384
100040c74: f9000440    	str	x0, [x2, #8]
100040c78: f9000840    	str	x0, [x2, #16]
100040c7c: d2800200    	mov	x0, #16
100040c80: f9000c40    	str	x0, [x2, #24]
100040c84: d2800300    	mov	x0, #24
100040c88: f9001040    	str	x0, [x2, #32]
100040c8c: aa0803e1    	mov	x1, x8
100040c90: f9001441    	str	x1, [x2, #40]
100040c94: d2800001    	mov	x1, #0
100040c98: aa0103e0    	mov	x0, x1
100040c9c: 910483ff    	add	sp, sp, #288
100040ca0: 6cc127e8    	ldp	d8, d9, [sp], #16
100040ca4: 6cc12fea    	ldp	d10, d11, [sp], #16
100040ca8: 6cc137ec    	ldp	d12, d13, [sp], #16
100040cac: fc4107ee    	ldr	d14, [sp], #16
100040cb0: a8c153f3    	ldp	x19, x20, [sp], #16
100040cb4: a8c15bf5    	ldp	x21, x22, [sp], #16
100040cb8: a8c163f7    	ldp	x23, x24, [sp], #16
100040cbc: a8c16bf9    	ldp	x25, x26, [sp], #16
100040cc0: f84107fc    	ldr	x28, [sp], #16
100040cc4: a8c17bfd    	ldp	x29, x30, [sp], #16
100040cc8: d65f0fff    	retab
100040ccc: 97fff06d    	bl	0x10003ce80 <_mech_compact_generic_borrowed_product>
100040cd0: 910483ff    	add	sp, sp, #288
100040cd4: 6cc127e8    	ldp	d8, d9, [sp], #16
100040cd8: 6cc12fea    	ldp	d10, d11, [sp], #16
100040cdc: 6cc137ec    	ldp	d12, d13, [sp], #16
100040ce0: fc4107ee    	ldr	d14, [sp], #16
100040ce4: a8c153f3    	ldp	x19, x20, [sp], #16
100040ce8: a8c15bf5    	ldp	x21, x22, [sp], #16
100040cec: a8c163f7    	ldp	x23, x24, [sp], #16
100040cf0: a8c16bf9    	ldp	x25, x26, [sp], #16
100040cf4: f84107fc    	ldr	x28, [sp], #16
100040cf8: a8c17bfd    	ldp	x29, x30, [sp], #16
100040cfc: d65f0fff    	retab
100040d00: aa1a03e0    	mov	x0, x26
100040d04: aa1c03e1    	mov	x1, x28
100040d08: aa1903e2    	mov	x2, x25
100040d0c: 17fffff0    	b	0x100040ccc <_mech_compact_borrowed_f64_packet_v1+0x6cc>
100040d10: aa1903e2    	mov	x2, x25
100040d14: aa1a03e0    	mov	x0, x26
100040d18: aa1c03e1    	mov	x1, x28
100040d1c: 17ffffec    	b	0x100040ccc <_mech_compact_borrowed_f64_packet_v1+0x6cc>
100040d20: 00000010    	udf	#16
100040d24: 00000000    	udf	#0
100040d28: 00000016    	udf	#22
100040d2c: 00000000    	udf	#0
100040d30: 00000016    	udf	#22
100040d34: 00000000    	udf	#0
100040d38: 00000012    	udf	#18
100040d3c: 00000000    	udf	#0
100040d40: 00000012    	udf	#18
100040d44: 00000000    	udf	#0
100040d48: 00000018    	udf	#24
100040d4c: 00000000    	udf	#0
100040d50: 00000010    	udf	#16
100040d54: 00000000    	udf	#0
100040d58: 00000018    	udf	#24
100040d5c: 00000000    	udf	#0
