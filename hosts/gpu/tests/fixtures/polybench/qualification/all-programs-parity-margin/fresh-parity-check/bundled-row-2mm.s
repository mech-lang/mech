
/private/tmp/mech-polybench-goal/bundled-row-loads/entry/2mm/original/worker:	file format mach-o arm64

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
100040620: 6dbf3fee    	stp	d14, d15, [sp, #-16]!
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
100040678: 9c0035d8    	ldr	q24, 0x100040d30 <_mech_compact_borrowed_f64_packet_v1+0x730>
10004067c: 6e381e94    	eor.16b	v20, v20, v24
100040680: 9c003618    	ldr	q24, 0x100040d40 <_mech_compact_borrowed_f64_packet_v1+0x740>
100040684: 6e381eb5    	eor.16b	v21, v21, v24
100040688: 4eb51e94    	orr.16b	v20, v20, v21
10004068c: 9c003635    	ldr	q21, 0x100040d50 <_mech_compact_borrowed_f64_packet_v1+0x750>
100040690: 6e351ed5    	eor.16b	v21, v22, v21
100040694: 4eb51e94    	orr.16b	v20, v20, v21
100040698: 9c003655    	ldr	q21, 0x100040d60 <_mech_compact_borrowed_f64_packet_v1+0x760>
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
1000406dc: b50031e0    	cbnz	x0, 0x100040d18 <_mech_compact_borrowed_f64_packet_v1+0x718>
1000406e0: d2803001    	mov	x1, #384
1000406e4: b0fffe22    	adrp	x2, 0x100005000 <_mech_compact_generic_borrowed_product+0x3778>
1000406e8: 9116f042    	add	x2, x2, #1468
1000406ec: aa1a03e0    	mov	x0, x26
1000406f0: d63f0040    	blr	x2
1000406f4: aa0103e9    	mov	x9, x1
1000406f8: b4003080    	cbz	x0, 0x100040d08 <_mech_compact_borrowed_f64_packet_v1+0x708>
1000406fc: d2800102    	mov	x2, #8
100040700: 4f00e416    	movi.16b	v22, #0
100040704: 9e670317    	fmov	d23, x24
100040708: 4e0806f7    	dup.2d	v23, v23[0]
10004070c: 910003e3    	mov	x3, sp
100040710: 9e6702f8    	fmov	d24, x23
100040714: 4e080718    	dup.2d	v24, v24[0]
100040718: aa0003e4    	mov	x4, x0
10004071c: 9102c2c1    	add	x1, x22, #176
100040720: aa1603e5    	mov	x5, x22
100040724: aa0103e7    	mov	x7, x1
100040728: fc4084bb    	ldr	d27, [x5], #8
10004072c: 4ddf84fb    	ld1.d	{ v27 }[1], [x7], #8
100040730: 91020281    	add	x1, x20, #128
100040734: ad7c5434    	ldp	q20, q21, [x1, #-128]
100040738: 4fd49379    	fmul.2d	v25, v27, v20[0]
10004073c: 4e79d6c7    	fadd.2d	v7, v22, v25
100040740: 4fd49b74    	fmul.2d	v20, v27, v20[1]
100040744: 4e74d6d1    	fadd.2d	v17, v22, v20
100040748: 4fd59374    	fmul.2d	v20, v27, v21[0]
10004074c: 4e74d6d0    	fadd.2d	v16, v22, v20
100040750: 4fd59b74    	fmul.2d	v20, v27, v21[1]
100040754: 4e74d6d2    	fadd.2d	v18, v22, v20
100040758: ad7d5433    	ldp	q19, q21, [x1, #-96]
10004075c: 4fd39374    	fmul.2d	v20, v27, v19[0]
100040760: 4e74d6d4    	fadd.2d	v20, v22, v20
100040764: 4fd39b73    	fmul.2d	v19, v27, v19[1]
100040768: 4e73d6d9    	fadd.2d	v25, v22, v19
10004076c: 4fd59373    	fmul.2d	v19, v27, v21[0]
100040770: 4e73d6da    	fadd.2d	v26, v22, v19
100040774: 4fd59b73    	fmul.2d	v19, v27, v21[1]
100040778: 4e73d6dd    	fadd.2d	v29, v22, v19
10004077c: ad7e4c35    	ldp	q21, q19, [x1, #-64]
100040780: 4fd5937c    	fmul.2d	v28, v27, v21[0]
100040784: 4e7cd6c0    	fadd.2d	v0, v22, v28
100040788: 4fd59b75    	fmul.2d	v21, v27, v21[1]
10004078c: 4e75d6c2    	fadd.2d	v2, v22, v21
100040790: 4fd39375    	fmul.2d	v21, v27, v19[0]
100040794: 4e75d6c1    	fadd.2d	v1, v22, v21
100040798: 4fd39b73    	fmul.2d	v19, v27, v19[1]
10004079c: 4e73d6c3    	fadd.2d	v3, v22, v19
1000407a0: ad7f4c35    	ldp	q21, q19, [x1, #-32]
1000407a4: 4fd5937c    	fmul.2d	v28, v27, v21[0]
1000407a8: 4e7cd6c4    	fadd.2d	v4, v22, v28
1000407ac: 4fd59b75    	fmul.2d	v21, v27, v21[1]
1000407b0: 4e75d6c6    	fadd.2d	v6, v22, v21
1000407b4: 4fd39375    	fmul.2d	v21, v27, v19[0]
1000407b8: 4e75d6c5    	fadd.2d	v5, v22, v21
1000407bc: 4fd39b73    	fmul.2d	v19, v27, v19[1]
1000407c0: 4e73d6d3    	fadd.2d	v19, v22, v19
1000407c4: 91024026    	add	x6, x1, #144
1000407c8: 3dc0229c    	ldr	q28, [x20, #128]
1000407cc: 4fdc9375    	fmul.2d	v21, v27, v28[0]
1000407d0: 4e75d6d5    	fadd.2d	v21, v22, v21
1000407d4: 4fdc9b7b    	fmul.2d	v27, v27, v28[1]
1000407d8: 4e7bd6db    	fadd.2d	v27, v22, v27
1000407dc: d28002a8    	mov	x8, #21
1000407e0: aa0703e1    	mov	x1, x7
1000407e4: fc4084bc    	ldr	d28, [x5], #8
1000407e8: 4ddf843c    	ld1.d	{ v28 }[1], [x1], #8
1000407ec: ad7c78df    	ldp	q31, q30, [x6, #-128]
1000407f0: 4fdf938f    	fmul.2d	v15, v28, v31[0]
1000407f4: 4e6fd4e7    	fadd.2d	v7, v7, v15
1000407f8: 4fdf9b9f    	fmul.2d	v31, v28, v31[1]
1000407fc: 4e7fd631    	fadd.2d	v17, v17, v31
100040800: 4fde939f    	fmul.2d	v31, v28, v30[0]
100040804: 4e7fd610    	fadd.2d	v16, v16, v31
100040808: 4fde9b9e    	fmul.2d	v30, v28, v30[1]
10004080c: 4e7ed652    	fadd.2d	v18, v18, v30
100040810: ad7d78df    	ldp	q31, q30, [x6, #-96]
100040814: 4fdf938e    	fmul.2d	v14, v28, v31[0]
100040818: 4e6ed694    	fadd.2d	v20, v20, v14
10004081c: 4fdf9b9f    	fmul.2d	v31, v28, v31[1]
100040820: 4e7fd739    	fadd.2d	v25, v25, v31
100040824: 4fde939f    	fmul.2d	v31, v28, v30[0]
100040828: 4e7fd75a    	fadd.2d	v26, v26, v31
10004082c: 4fde9b9e    	fmul.2d	v30, v28, v30[1]
100040830: 4e7ed7bd    	fadd.2d	v29, v29, v30
100040834: ad7e78df    	ldp	q31, q30, [x6, #-64]
100040838: 4fdf938d    	fmul.2d	v13, v28, v31[0]
10004083c: 4e6dd400    	fadd.2d	v0, v0, v13
100040840: 4fdf9b9f    	fmul.2d	v31, v28, v31[1]
100040844: 4e7fd442    	fadd.2d	v2, v2, v31
100040848: 4fde939f    	fmul.2d	v31, v28, v30[0]
10004084c: 4e7fd421    	fadd.2d	v1, v1, v31
100040850: 4fde9b9e    	fmul.2d	v30, v28, v30[1]
100040854: 4e7ed463    	fadd.2d	v3, v3, v30
100040858: ad7f78df    	ldp	q31, q30, [x6, #-32]
10004085c: 4fdf938c    	fmul.2d	v12, v28, v31[0]
100040860: 4e6cd484    	fadd.2d	v4, v4, v12
100040864: 4fdf9b9f    	fmul.2d	v31, v28, v31[1]
100040868: 4e7fd4c6    	fadd.2d	v6, v6, v31
10004086c: 4fde939f    	fmul.2d	v31, v28, v30[0]
100040870: 4e7fd4a5    	fadd.2d	v5, v5, v31
100040874: 4fde9b9e    	fmul.2d	v30, v28, v30[1]
100040878: 4e7ed673    	fadd.2d	v19, v19, v30
10004087c: 3cc904de    	ldr	q30, [x6], #144
100040880: 4fde939f    	fmul.2d	v31, v28, v30[0]
100040884: 4e7fd6b5    	fadd.2d	v21, v21, v31
100040888: 4fde9b9c    	fmul.2d	v28, v28, v30[1]
10004088c: 4e7cd77b    	fadd.2d	v27, v27, v28
100040890: d1000508    	sub	x8, x8, #1
100040894: b4000068    	cbz	x8, 0x1000408a0 <_mech_compact_borrowed_f64_packet_v1+0x2a0>
100040898: aa0103e7    	mov	x7, x1
10004089c: 17ffffd1    	b	0x1000407e0 <_mech_compact_borrowed_f64_packet_v1+0x1e0>
1000408a0: 6e67defc    	fmul.2d	v28, v23, v7
1000408a4: 6e71def1    	fmul.2d	v17, v23, v17
1000408a8: ad00447c    	stp	q28, q17, [x3]
1000408ac: 6e70def0    	fmul.2d	v16, v23, v16
1000408b0: 6e72def1    	fmul.2d	v17, v23, v18
1000408b4: ad014470    	stp	q16, q17, [x3, #32]
1000408b8: 6e74def0    	fmul.2d	v16, v23, v20
1000408bc: 6e79def1    	fmul.2d	v17, v23, v25
1000408c0: ad024470    	stp	q16, q17, [x3, #64]
1000408c4: 6e7adef1    	fmul.2d	v17, v23, v26
1000408c8: 6e7ddef2    	fmul.2d	v18, v23, v29
1000408cc: ad034871    	stp	q17, q18, [x3, #96]
1000408d0: 6e60def2    	fmul.2d	v18, v23, v0
1000408d4: 6e62def4    	fmul.2d	v20, v23, v2
1000408d8: ad045072    	stp	q18, q20, [x3, #128]
1000408dc: 6e61def4    	fmul.2d	v20, v23, v1
1000408e0: 6e63def9    	fmul.2d	v25, v23, v3
1000408e4: ad056474    	stp	q20, q25, [x3, #160]
1000408e8: 6e64def4    	fmul.2d	v20, v23, v4
1000408ec: 6e66def9    	fmul.2d	v25, v23, v6
1000408f0: ad066474    	stp	q20, q25, [x3, #192]
1000408f4: 6e65def9    	fmul.2d	v25, v23, v5
1000408f8: 6e73defa    	fmul.2d	v26, v23, v19
1000408fc: ad076879    	stp	q25, q26, [x3, #224]
100040900: 6e75def9    	fmul.2d	v25, v23, v21
100040904: 6e7bdefa    	fmul.2d	v26, v23, v27
100040908: ad086879    	stp	q25, q26, [x3, #256]
10004090c: 91004065    	add	x5, x3, #16
100040910: 3cc003e1    	ldur	q1, [sp]
100040914: 910282a7    	add	x7, x21, #160
100040918: ad7b64fa    	ldp	q26, q25, [x7, #-160]
10004091c: 4fda903b    	fmul.2d	v27, v1, v26[0]
100040920: 4e7bd6df    	fadd.2d	v31, v22, v27
100040924: 4fda983a    	fmul.2d	v26, v1, v26[1]
100040928: 4e7ad6c9    	fadd.2d	v9, v22, v26
10004092c: 4fd9903a    	fmul.2d	v26, v1, v25[0]
100040930: 4e7ad6c8    	fadd.2d	v8, v22, v26
100040934: 4fd99839    	fmul.2d	v25, v1, v25[1]
100040938: 4e79d6ca    	fadd.2d	v10, v22, v25
10004093c: ad7c68fb    	ldp	q27, q26, [x7, #-128]
100040940: 4fdb9039    	fmul.2d	v25, v1, v27[0]
100040944: 4e79d6d9    	fadd.2d	v25, v22, v25
100040948: 4fdb983b    	fmul.2d	v27, v1, v27[1]
10004094c: 4e7bd6dc    	fadd.2d	v28, v22, v27
100040950: 4fda903b    	fmul.2d	v27, v1, v26[0]
100040954: 4e7bd6db    	fadd.2d	v27, v22, v27
100040958: 4fda983a    	fmul.2d	v26, v1, v26[1]
10004095c: 4e7ad6de    	fadd.2d	v30, v22, v26
100040960: ad7d68f5    	ldp	q21, q26, [x7, #-96]
100040964: 4fd5903d    	fmul.2d	v29, v1, v21[0]
100040968: 4e7dd6c4    	fadd.2d	v4, v22, v29
10004096c: 4fd59835    	fmul.2d	v21, v1, v21[1]
100040970: 4e75d6c7    	fadd.2d	v7, v22, v21
100040974: 4fda9035    	fmul.2d	v21, v1, v26[0]
100040978: 4e75d6c6    	fadd.2d	v6, v22, v21
10004097c: 4fda9835    	fmul.2d	v21, v1, v26[1]
100040980: 4e75d6d4    	fadd.2d	v20, v22, v21
100040984: ad7e54fa    	ldp	q26, q21, [x7, #-64]
100040988: 4fda903d    	fmul.2d	v29, v1, v26[0]
10004098c: 4e7dd6c2    	fadd.2d	v2, v22, v29
100040990: 4fda983a    	fmul.2d	v26, v1, v26[1]
100040994: 4e7ad6c3    	fadd.2d	v3, v22, v26
100040998: 4fd5903a    	fmul.2d	v26, v1, v21[0]
10004099c: 4e7ad6c5    	fadd.2d	v5, v22, v26
1000409a0: 4fd59835    	fmul.2d	v21, v1, v21[1]
1000409a4: 4e75d6d3    	fadd.2d	v19, v22, v21
1000409a8: ad7f54fa    	ldp	q26, q21, [x7, #-32]
1000409ac: 4fda903d    	fmul.2d	v29, v1, v26[0]
1000409b0: 4e7dd6d0    	fadd.2d	v16, v22, v29
1000409b4: 4fda983a    	fmul.2d	v26, v1, v26[1]
1000409b8: 4e7ad6d1    	fadd.2d	v17, v22, v26
1000409bc: 4fd5903a    	fmul.2d	v26, v1, v21[0]
1000409c0: 4e7ad6d2    	fadd.2d	v18, v22, v26
1000409c4: 4fd59835    	fmul.2d	v21, v1, v21[1]
1000409c8: 4e75d6d5    	fadd.2d	v21, v22, v21
1000409cc: 910300e6    	add	x6, x7, #192
1000409d0: ad402cfd    	ldp	q29, q11, [x7]
1000409d4: 4fdd903a    	fmul.2d	v26, v1, v29[0]
1000409d8: 4e7ad6da    	fadd.2d	v26, v22, v26
1000409dc: 4fdd983d    	fmul.2d	v29, v1, v29[1]
1000409e0: 4e7dd6dd    	fadd.2d	v29, v22, v29
1000409e4: 4fcb9020    	fmul.2d	v0, v1, v11[0]
1000409e8: 4e60d6c0    	fadd.2d	v0, v22, v0
1000409ec: 4fcb9821    	fmul.2d	v1, v1, v11[1]
1000409f0: 4e61d6c1    	fadd.2d	v1, v22, v1
1000409f4: d280022c    	mov	x12, #17
1000409f8: 3cc104ab    	ldr	q11, [x5], #16
1000409fc: ad7b30cd    	ldp	q13, q12, [x6, #-160]
100040a00: 4fcd916e    	fmul.2d	v14, v11, v13[0]
100040a04: 4e6ed7ff    	fadd.2d	v31, v31, v14
100040a08: 4fcd996d    	fmul.2d	v13, v11, v13[1]
100040a0c: 4e6dd529    	fadd.2d	v9, v9, v13
100040a10: 4fcc916d    	fmul.2d	v13, v11, v12[0]
100040a14: 4e6dd508    	fadd.2d	v8, v8, v13
100040a18: 4fcc996c    	fmul.2d	v12, v11, v12[1]
100040a1c: 4e6cd54a    	fadd.2d	v10, v10, v12
100040a20: ad7c30cd    	ldp	q13, q12, [x6, #-128]
100040a24: 4fcd916e    	fmul.2d	v14, v11, v13[0]
100040a28: 4e6ed739    	fadd.2d	v25, v25, v14
100040a2c: 4fcd996d    	fmul.2d	v13, v11, v13[1]
100040a30: 4e6dd79c    	fadd.2d	v28, v28, v13
100040a34: 4fcc916d    	fmul.2d	v13, v11, v12[0]
100040a38: 4e6dd77b    	fadd.2d	v27, v27, v13
100040a3c: 4fcc996c    	fmul.2d	v12, v11, v12[1]
100040a40: 4e6cd7de    	fadd.2d	v30, v30, v12
100040a44: ad7d30cd    	ldp	q13, q12, [x6, #-96]
100040a48: 4fcd916e    	fmul.2d	v14, v11, v13[0]
100040a4c: 4e6ed484    	fadd.2d	v4, v4, v14
100040a50: 4fcd996d    	fmul.2d	v13, v11, v13[1]
100040a54: 4e6dd4e7    	fadd.2d	v7, v7, v13
100040a58: 4fcc916d    	fmul.2d	v13, v11, v12[0]
100040a5c: 4e6dd4c6    	fadd.2d	v6, v6, v13
100040a60: 4fcc996c    	fmul.2d	v12, v11, v12[1]
100040a64: 4e6cd694    	fadd.2d	v20, v20, v12
100040a68: ad7e30cf    	ldp	q15, q12, [x6, #-64]
100040a6c: 4fcf916d    	fmul.2d	v13, v11, v15[0]
100040a70: 4e6dd442    	fadd.2d	v2, v2, v13
100040a74: 4fcf996f    	fmul.2d	v15, v11, v15[1]
100040a78: 4e6fd463    	fadd.2d	v3, v3, v15
100040a7c: 4fcc916f    	fmul.2d	v15, v11, v12[0]
100040a80: 4e6fd4a5    	fadd.2d	v5, v5, v15
100040a84: 4fcc996f    	fmul.2d	v15, v11, v12[1]
100040a88: 4e6fd673    	fadd.2d	v19, v19, v15
100040a8c: ad7f3cce    	ldp	q14, q15, [x6, #-32]
100040a90: 4fce916c    	fmul.2d	v12, v11, v14[0]
100040a94: 4e6cd610    	fadd.2d	v16, v16, v12
100040a98: 4fce996e    	fmul.2d	v14, v11, v14[1]
100040a9c: 4e6ed631    	fadd.2d	v17, v17, v14
100040aa0: 4fcf916e    	fmul.2d	v14, v11, v15[0]
100040aa4: 4e6ed652    	fadd.2d	v18, v18, v14
100040aa8: 4fcf996e    	fmul.2d	v14, v11, v15[1]
100040aac: 4e6ed6b5    	fadd.2d	v21, v21, v14
100040ab0: acc638cd    	ldp	q13, q14, [x6], #192
100040ab4: 4fcd916f    	fmul.2d	v15, v11, v13[0]
100040ab8: 4e6fd75a    	fadd.2d	v26, v26, v15
100040abc: 4fcd996d    	fmul.2d	v13, v11, v13[1]
100040ac0: 4e6dd7bd    	fadd.2d	v29, v29, v13
100040ac4: 4fce916d    	fmul.2d	v13, v11, v14[0]
100040ac8: 4e6dd400    	fadd.2d	v0, v0, v13
100040acc: 4fce996d    	fmul.2d	v13, v11, v14[1]
100040ad0: 4e6dd421    	fadd.2d	v1, v1, v13
100040ad4: d100058c    	sub	x12, x12, #1
100040ad8: b5fff90c    	cbnz	x12, 0x1000409f8 <_mech_compact_borrowed_f64_packet_v1+0x3f8>
100040adc: ad403e6e    	ldp	q14, q15, [x19]
100040ae0: 4ec91beb    	uzp1.2d	v11, v31, v9
100040ae4: 6e6edf0e    	fmul.2d	v14, v24, v14
100040ae8: 4e6ed56e    	fadd.2d	v14, v11, v14
100040aec: 4eca190b    	uzp1.2d	v11, v8, v10
100040af0: 6e6fdf0f    	fmul.2d	v15, v24, v15
100040af4: 4e6fd56f    	fadd.2d	v15, v11, v15
100040af8: ad003c8e    	stp	q14, q15, [x4]
100040afc: ad463e6e    	ldp	q14, q15, [x19, #192]
100040b00: 4ec95bff    	uzp2.2d	v31, v31, v9
100040b04: 6e6edf0e    	fmul.2d	v14, v24, v14
100040b08: 4e6ed7ff    	fadd.2d	v31, v31, v14
100040b0c: 4eca590e    	uzp2.2d	v14, v8, v10
100040b10: 6e6fdf0f    	fmul.2d	v15, v24, v15
100040b14: 4e6fd5ce    	fadd.2d	v14, v14, v15
100040b18: ad06389f    	stp	q31, q14, [x4, #192]
100040b1c: ad417e6e    	ldp	q14, q31, [x19, #32]
100040b20: 4edc1b2f    	uzp1.2d	v15, v25, v28
100040b24: 6e6edf0e    	fmul.2d	v14, v24, v14
100040b28: 4e6ed5ee    	fadd.2d	v14, v15, v14
100040b2c: 4ede1b6f    	uzp1.2d	v15, v27, v30
100040b30: 6e7fdf1f    	fmul.2d	v31, v24, v31
100040b34: 4e7fd5ff    	fadd.2d	v31, v15, v31
100040b38: ad017c8e    	stp	q14, q31, [x4, #32]
100040b3c: ad477e6e    	ldp	q14, q31, [x19, #224]
100040b40: 4edc5b39    	uzp2.2d	v25, v25, v28
100040b44: 6e6edf1c    	fmul.2d	v28, v24, v14
100040b48: 4e7cd739    	fadd.2d	v25, v25, v28
100040b4c: 4ede5b7b    	uzp2.2d	v27, v27, v30
100040b50: 6e7fdf1c    	fmul.2d	v28, v24, v31
100040b54: 4e7cd77b    	fadd.2d	v27, v27, v28
100040b58: ad076c99    	stp	q25, q27, [x4, #224]
100040b5c: ad42667b    	ldp	q27, q25, [x19, #64]
100040b60: 4ec7189c    	uzp1.2d	v28, v4, v7
100040b64: 6e7bdf1b    	fmul.2d	v27, v24, v27
100040b68: 4e7bd79b    	fadd.2d	v27, v28, v27
100040b6c: 4ed418dc    	uzp1.2d	v28, v6, v20
100040b70: 6e79df19    	fmul.2d	v25, v24, v25
100040b74: 4e79d799    	fadd.2d	v25, v28, v25
100040b78: ad02649b    	stp	q27, q25, [x4, #64]
100040b7c: ad48667b    	ldp	q27, q25, [x19, #256]
100040b80: 4ec7589c    	uzp2.2d	v28, v4, v7
100040b84: 6e7bdf1b    	fmul.2d	v27, v24, v27
100040b88: 4e7bd79b    	fadd.2d	v27, v28, v27
100040b8c: 4ed458d4    	uzp2.2d	v20, v6, v20
100040b90: 6e79df19    	fmul.2d	v25, v24, v25
100040b94: 4e79d694    	fadd.2d	v20, v20, v25
100040b98: ad08509b    	stp	q27, q20, [x4, #256]
100040b9c: ad435279    	ldp	q25, q20, [x19, #96]
100040ba0: 4ec3185b    	uzp1.2d	v27, v2, v3
100040ba4: 6e79df19    	fmul.2d	v25, v24, v25
100040ba8: 4e79d779    	fadd.2d	v25, v27, v25
100040bac: 4ed318bb    	uzp1.2d	v27, v5, v19
100040bb0: 6e74df14    	fmul.2d	v20, v24, v20
100040bb4: 4e74d774    	fadd.2d	v20, v27, v20
100040bb8: ad035099    	stp	q25, q20, [x4, #96]
100040bbc: ad495279    	ldp	q25, q20, [x19, #288]
100040bc0: 4ec3585b    	uzp2.2d	v27, v2, v3
100040bc4: 6e79df19    	fmul.2d	v25, v24, v25
100040bc8: 4e79d779    	fadd.2d	v25, v27, v25
100040bcc: 4ed358b3    	uzp2.2d	v19, v5, v19
100040bd0: 6e74df14    	fmul.2d	v20, v24, v20
100040bd4: 4e74d673    	fadd.2d	v19, v19, v20
100040bd8: ad094c99    	stp	q25, q19, [x4, #288]
100040bdc: ad444e74    	ldp	q20, q19, [x19, #128]
100040be0: 4ed11a19    	uzp1.2d	v25, v16, v17
100040be4: 6e74df14    	fmul.2d	v20, v24, v20
100040be8: 4e74d734    	fadd.2d	v20, v25, v20
100040bec: 4ed51a59    	uzp1.2d	v25, v18, v21
100040bf0: 6e73df13    	fmul.2d	v19, v24, v19
100040bf4: 4e73d733    	fadd.2d	v19, v25, v19
100040bf8: ad044c94    	stp	q20, q19, [x4, #128]
100040bfc: ad4a4e74    	ldp	q20, q19, [x19, #320]
100040c00: 4ed15a10    	uzp2.2d	v16, v16, v17
100040c04: 6e74df11    	fmul.2d	v17, v24, v20
100040c08: 4e71d610    	fadd.2d	v16, v16, v17
100040c0c: 4ed55a51    	uzp2.2d	v17, v18, v21
100040c10: 6e73df12    	fmul.2d	v18, v24, v19
100040c14: 4e72d631    	fadd.2d	v17, v17, v18
100040c18: ad0a4490    	stp	q16, q17, [x4, #320]
100040c1c: ad454271    	ldp	q17, q16, [x19, #160]
100040c20: 4edd1b52    	uzp1.2d	v18, v26, v29
100040c24: 6e71df11    	fmul.2d	v17, v24, v17
100040c28: 4e71d651    	fadd.2d	v17, v18, v17
100040c2c: 4ec11812    	uzp1.2d	v18, v0, v1
100040c30: 6e70df10    	fmul.2d	v16, v24, v16
100040c34: 4e70d650    	fadd.2d	v16, v18, v16
100040c38: ad054091    	stp	q17, q16, [x4, #160]
100040c3c: ad4b4271    	ldp	q17, q16, [x19, #352]
100040c40: 4edd5b52    	uzp2.2d	v18, v26, v29
100040c44: 6e71df11    	fmul.2d	v17, v24, v17
100040c48: 4e71d651    	fadd.2d	v17, v18, v17
100040c4c: 4ec15812    	uzp2.2d	v18, v0, v1
100040c50: 6e70df10    	fmul.2d	v16, v24, v16
100040c54: 4e70d650    	fadd.2d	v16, v18, v16
100040c58: ad0b4091    	stp	q17, q16, [x4, #352]
100040c5c: d1000442    	sub	x2, x2, #1
100040c60: 910582d6    	add	x22, x22, #352
100040c64: 91060084    	add	x4, x4, #384
100040c68: 91060273    	add	x19, x19, #384
100040c6c: b5ffd582    	cbnz	x2, 0x10004071c <_mech_compact_borrowed_f64_packet_v1+0x11c>
100040c70: aa1903e2    	mov	x2, x25
100040c74: f9000040    	str	x0, [x2]
100040c78: d2803000    	mov	x0, #384
100040c7c: f9000440    	str	x0, [x2, #8]
100040c80: f9000840    	str	x0, [x2, #16]
100040c84: d2800200    	mov	x0, #16
100040c88: f9000c40    	str	x0, [x2, #24]
100040c8c: d2800300    	mov	x0, #24
100040c90: f9001040    	str	x0, [x2, #32]
100040c94: aa0903e1    	mov	x1, x9
100040c98: f9001441    	str	x1, [x2, #40]
100040c9c: d2800001    	mov	x1, #0
100040ca0: aa0103e0    	mov	x0, x1
100040ca4: 910483ff    	add	sp, sp, #288
100040ca8: 6cc127e8    	ldp	d8, d9, [sp], #16
100040cac: 6cc12fea    	ldp	d10, d11, [sp], #16
100040cb0: 6cc137ec    	ldp	d12, d13, [sp], #16
100040cb4: 6cc13fee    	ldp	d14, d15, [sp], #16
100040cb8: a8c153f3    	ldp	x19, x20, [sp], #16
100040cbc: a8c15bf5    	ldp	x21, x22, [sp], #16
100040cc0: a8c163f7    	ldp	x23, x24, [sp], #16
100040cc4: a8c16bf9    	ldp	x25, x26, [sp], #16
100040cc8: f84107fc    	ldr	x28, [sp], #16
100040ccc: a8c17bfd    	ldp	x29, x30, [sp], #16
100040cd0: d65f0fff    	retab
100040cd4: 97fff06b    	bl	0x10003ce80 <_mech_compact_generic_borrowed_product>
100040cd8: 910483ff    	add	sp, sp, #288
100040cdc: 6cc127e8    	ldp	d8, d9, [sp], #16
100040ce0: 6cc12fea    	ldp	d10, d11, [sp], #16
100040ce4: 6cc137ec    	ldp	d12, d13, [sp], #16
100040ce8: 6cc13fee    	ldp	d14, d15, [sp], #16
100040cec: a8c153f3    	ldp	x19, x20, [sp], #16
100040cf0: a8c15bf5    	ldp	x21, x22, [sp], #16
100040cf4: a8c163f7    	ldp	x23, x24, [sp], #16
100040cf8: a8c16bf9    	ldp	x25, x26, [sp], #16
100040cfc: f84107fc    	ldr	x28, [sp], #16
100040d00: a8c17bfd    	ldp	x29, x30, [sp], #16
100040d04: d65f0fff    	retab
100040d08: aa1a03e0    	mov	x0, x26
100040d0c: aa1c03e1    	mov	x1, x28
100040d10: aa1903e2    	mov	x2, x25
100040d14: 17fffff0    	b	0x100040cd4 <_mech_compact_borrowed_f64_packet_v1+0x6d4>
100040d18: aa1903e2    	mov	x2, x25
100040d1c: aa1a03e0    	mov	x0, x26
100040d20: aa1c03e1    	mov	x1, x28
100040d24: 17ffffec    	b	0x100040cd4 <_mech_compact_borrowed_f64_packet_v1+0x6d4>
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
