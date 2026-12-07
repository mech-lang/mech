
/private/tmp/mech-polybench-goal/signed-row-addresses/all-entry/2mm/original/worker:	file format mach-o arm64

Disassembly of section __TEXT,__text:

0000000100040600 <_mech_compact_borrowed_f64_packet_v1>:
100040600: d503237f    	pacibsp
100040604: a9bf7bfd    	stp	x29, x30, [sp, #-16]!
100040608: 910003fd    	mov	x29, sp
10004060c: f81f0ffb    	str	x27, [sp, #-16]!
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
100040644: 3cc18032    	ldur	q18, [x1, #24]
100040648: f9401833    	ldr	x19, [x1, #48]
10004064c: f9401c22    	ldr	x2, [x1, #56]
100040650: 3cc48033    	ldur	q19, [x1, #72]
100040654: f9403034    	ldr	x20, [x1, #96]
100040658: f9403423    	ldr	x3, [x1, #104]
10004065c: 3cc78034    	ldur	q20, [x1, #120]
100040660: f9404835    	ldr	x21, [x1, #144]
100040664: f9404c24    	ldr	x4, [x1, #152]
100040668: 3cca8035    	ldur	q21, [x1, #168]
10004066c: f9406038    	ldr	x24, [x1, #192]
100040670: f9406437    	ldr	x23, [x1, #200]
100040674: aa0103fb    	mov	x27, x1
100040678: 9c0035d6    	ldr	q22, 0x100040d30 <_mech_compact_borrowed_f64_packet_v1+0x730>
10004067c: 6e361e52    	eor.16b	v18, v18, v22
100040680: 9c003616    	ldr	q22, 0x100040d40 <_mech_compact_borrowed_f64_packet_v1+0x740>
100040684: 6e361e73    	eor.16b	v19, v19, v22
100040688: 4eb31e52    	orr.16b	v18, v18, v19
10004068c: 9c003633    	ldr	q19, 0x100040d50 <_mech_compact_borrowed_f64_packet_v1+0x750>
100040690: 6e331e93    	eor.16b	v19, v20, v19
100040694: 4eb31e52    	orr.16b	v18, v18, v19
100040698: 9c003653    	ldr	q19, 0x100040d60 <_mech_compact_borrowed_f64_packet_v1+0x760>
10004069c: 6e331eb3    	eor.16b	v19, v21, v19
1000406a0: 4eb31e52    	orr.16b	v18, v18, v19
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
1000406cc: 4e080c13    	dup.2d	v19, x0
1000406d0: 4eb31e52    	orr.16b	v18, v18, v19
1000406d4: 6eb2a651    	umaxp.4s	v17, v18, v18
1000406d8: 4e083e20    	mov.d	x0, v17[0]
1000406dc: b50031c0    	cbnz	x0, 0x100040d14 <_mech_compact_borrowed_f64_packet_v1+0x714>
1000406e0: d2803001    	mov	x1, #384
1000406e4: b0fffe22    	adrp	x2, 0x100005000 <_mech_compact_generic_borrowed_product+0x3778>
1000406e8: 9116f042    	add	x2, x2, #1468
1000406ec: aa1a03e0    	mov	x0, x26
1000406f0: d63f0040    	blr	x2
1000406f4: aa0103e8    	mov	x8, x1
1000406f8: b4003060    	cbz	x0, 0x100040d04 <_mech_compact_borrowed_f64_packet_v1+0x704>
1000406fc: d2800102    	mov	x2, #8
100040700: 4f00e414    	movi.16b	v20, #0
100040704: 9e670315    	fmov	d21, x24
100040708: 4e0806b5    	dup.2d	v21, v21[0]
10004070c: 910003e3    	mov	x3, sp
100040710: 9e6702f6    	fmov	d22, x23
100040714: 4e0806d6    	dup.2d	v22, v22[0]
100040718: aa0003e4    	mov	x4, x0
10004071c: fd4002db    	ldr	d27, [x22]
100040720: 9102c2c1    	add	x1, x22, #176
100040724: 4d40843b    	ld1.d	{ v27 }[1], [x1]
100040728: ad405e78    	ldp	q24, q23, [x19]
10004072c: 4fd89379    	fmul.2d	v25, v27, v24[0]
100040730: 4e79d686    	fadd.2d	v6, v20, v25
100040734: 4fd89b78    	fmul.2d	v24, v27, v24[1]
100040738: 4e78d691    	fadd.2d	v17, v20, v24
10004073c: 4fd79378    	fmul.2d	v24, v27, v23[0]
100040740: 4e78d690    	fadd.2d	v16, v20, v24
100040744: 4fd79b77    	fmul.2d	v23, v27, v23[1]
100040748: 4e77d692    	fadd.2d	v18, v20, v23
10004074c: ad416277    	ldp	q23, q24, [x19, #32]
100040750: 4fd79373    	fmul.2d	v19, v27, v23[0]
100040754: 4e73d693    	fadd.2d	v19, v20, v19
100040758: 4fd79b77    	fmul.2d	v23, v27, v23[1]
10004075c: 4e77d697    	fadd.2d	v23, v20, v23
100040760: 4fd89379    	fmul.2d	v25, v27, v24[0]
100040764: 4e79d699    	fadd.2d	v25, v20, v25
100040768: 4fd89b78    	fmul.2d	v24, v27, v24[1]
10004076c: 4e78d69c    	fadd.2d	v28, v20, v24
100040770: ad42627a    	ldp	q26, q24, [x19, #64]
100040774: 4fda937d    	fmul.2d	v29, v27, v26[0]
100040778: 4e7dd680    	fadd.2d	v0, v20, v29
10004077c: 4fda9b7a    	fmul.2d	v26, v27, v26[1]
100040780: 4e7ad682    	fadd.2d	v2, v20, v26
100040784: 4fd8937a    	fmul.2d	v26, v27, v24[0]
100040788: 4e7ad681    	fadd.2d	v1, v20, v26
10004078c: 4fd89b78    	fmul.2d	v24, v27, v24[1]
100040790: 4e78d683    	fadd.2d	v3, v20, v24
100040794: ad43627a    	ldp	q26, q24, [x19, #96]
100040798: 4fda937d    	fmul.2d	v29, v27, v26[0]
10004079c: 4e7dd684    	fadd.2d	v4, v20, v29
1000407a0: 4fda9b7a    	fmul.2d	v26, v27, v26[1]
1000407a4: 4e7ad687    	fadd.2d	v7, v20, v26
1000407a8: 4fd8937a    	fmul.2d	v26, v27, v24[0]
1000407ac: 4e7ad685    	fadd.2d	v5, v20, v26
1000407b0: 4fd89b78    	fmul.2d	v24, v27, v24[1]
1000407b4: 4e78d698    	fadd.2d	v24, v20, v24
1000407b8: 3dc0227d    	ldr	q29, [x19, #128]
1000407bc: 4fdd937a    	fmul.2d	v26, v27, v29[0]
1000407c0: 4e7ad69a    	fadd.2d	v26, v20, v26
1000407c4: 4fdd9b7b    	fmul.2d	v27, v27, v29[1]
1000407c8: 4e7bd69b    	fadd.2d	v27, v20, v27
1000407cc: 910022c5    	add	x5, x22, #8
1000407d0: 91024266    	add	x6, x19, #144
1000407d4: d28002a7    	mov	x7, #21
1000407d8: fd4000bd    	ldr	d29, [x5]
1000407dc: 9102c0a1    	add	x1, x5, #176
1000407e0: 4d40843d    	ld1.d	{ v29 }[1], [x1]
1000407e4: ad4078df    	ldp	q31, q30, [x6]
1000407e8: 4fdf93a8    	fmul.2d	v8, v29, v31[0]
1000407ec: 4e68d4c6    	fadd.2d	v6, v6, v8
1000407f0: 4fdf9bbf    	fmul.2d	v31, v29, v31[1]
1000407f4: 4e7fd631    	fadd.2d	v17, v17, v31
1000407f8: 4fde93bf    	fmul.2d	v31, v29, v30[0]
1000407fc: 4e7fd610    	fadd.2d	v16, v16, v31
100040800: 4fde9bbe    	fmul.2d	v30, v29, v30[1]
100040804: 4e7ed652    	fadd.2d	v18, v18, v30
100040808: ad4178df    	ldp	q31, q30, [x6, #32]
10004080c: 4fdf93a8    	fmul.2d	v8, v29, v31[0]
100040810: 4e68d673    	fadd.2d	v19, v19, v8
100040814: 4fdf9bbf    	fmul.2d	v31, v29, v31[1]
100040818: 4e7fd6f7    	fadd.2d	v23, v23, v31
10004081c: 4fde93bf    	fmul.2d	v31, v29, v30[0]
100040820: 4e7fd739    	fadd.2d	v25, v25, v31
100040824: 4fde9bbe    	fmul.2d	v30, v29, v30[1]
100040828: 4e7ed79c    	fadd.2d	v28, v28, v30
10004082c: ad4278df    	ldp	q31, q30, [x6, #64]
100040830: 4fdf93af    	fmul.2d	v15, v29, v31[0]
100040834: 4e6fd400    	fadd.2d	v0, v0, v15
100040838: 4fdf9bbf    	fmul.2d	v31, v29, v31[1]
10004083c: 4e7fd442    	fadd.2d	v2, v2, v31
100040840: 4fde93bf    	fmul.2d	v31, v29, v30[0]
100040844: 4e7fd421    	fadd.2d	v1, v1, v31
100040848: 4fde9bbe    	fmul.2d	v30, v29, v30[1]
10004084c: 4e7ed463    	fadd.2d	v3, v3, v30
100040850: ad4378df    	ldp	q31, q30, [x6, #96]
100040854: 4fdf93ae    	fmul.2d	v14, v29, v31[0]
100040858: 4e6ed484    	fadd.2d	v4, v4, v14
10004085c: 4fdf9bbf    	fmul.2d	v31, v29, v31[1]
100040860: 4e7fd4e7    	fadd.2d	v7, v7, v31
100040864: 4fde93bf    	fmul.2d	v31, v29, v30[0]
100040868: 4e7fd4a5    	fadd.2d	v5, v5, v31
10004086c: 4fde9bbe    	fmul.2d	v30, v29, v30[1]
100040870: 4e7ed718    	fadd.2d	v24, v24, v30
100040874: 3dc020de    	ldr	q30, [x6, #128]
100040878: 4fde93bf    	fmul.2d	v31, v29, v30[0]
10004087c: 4e7fd75a    	fadd.2d	v26, v26, v31
100040880: 4fde9bbd    	fmul.2d	v29, v29, v30[1]
100040884: 4e7dd77b    	fadd.2d	v27, v27, v29
100040888: d10004e7    	sub	x7, x7, #1
10004088c: 910020a5    	add	x5, x5, #8
100040890: 910240c6    	add	x6, x6, #144
100040894: b5fffa27    	cbnz	x7, 0x1000407d8 <_mech_compact_borrowed_f64_packet_v1+0x1d8>
100040898: 6e66debd    	fmul.2d	v29, v21, v6
10004089c: 6e71deb1    	fmul.2d	v17, v21, v17
1000408a0: ad00447d    	stp	q29, q17, [x3]
1000408a4: 6e70deb1    	fmul.2d	v17, v21, v16
1000408a8: 6e72deb2    	fmul.2d	v18, v21, v18
1000408ac: ad014871    	stp	q17, q18, [x3, #32]
1000408b0: 6e73deb2    	fmul.2d	v18, v21, v19
1000408b4: 6e77deb3    	fmul.2d	v19, v21, v23
1000408b8: ad024c72    	stp	q18, q19, [x3, #64]
1000408bc: 6e79deb3    	fmul.2d	v19, v21, v25
1000408c0: 6e7cdeb7    	fmul.2d	v23, v21, v28
1000408c4: ad035c73    	stp	q19, q23, [x3, #96]
1000408c8: 6e60deb7    	fmul.2d	v23, v21, v0
1000408cc: 6e62deb9    	fmul.2d	v25, v21, v2
1000408d0: ad046477    	stp	q23, q25, [x3, #128]
1000408d4: 6e61deb7    	fmul.2d	v23, v21, v1
1000408d8: 6e63deb9    	fmul.2d	v25, v21, v3
1000408dc: ad056477    	stp	q23, q25, [x3, #160]
1000408e0: 6e64deb7    	fmul.2d	v23, v21, v4
1000408e4: 6e67deb9    	fmul.2d	v25, v21, v7
1000408e8: ad066477    	stp	q23, q25, [x3, #192]
1000408ec: 6e65deb7    	fmul.2d	v23, v21, v5
1000408f0: 6e78deb8    	fmul.2d	v24, v21, v24
1000408f4: ad076077    	stp	q23, q24, [x3, #224]
1000408f8: 6e7adeb8    	fmul.2d	v24, v21, v26
1000408fc: 6e7bdeb9    	fmul.2d	v25, v21, v27
100040900: ad086478    	stp	q24, q25, [x3, #256]
100040904: 3cc003e1    	ldur	q1, [sp]
100040908: ad406a99    	ldp	q25, q26, [x20]
10004090c: 4fd9903b    	fmul.2d	v27, v1, v25[0]
100040910: 4e7bd69f    	fadd.2d	v31, v20, v27
100040914: 4fd99839    	fmul.2d	v25, v1, v25[1]
100040918: 4e79d689    	fadd.2d	v9, v20, v25
10004091c: 4fda9039    	fmul.2d	v25, v1, v26[0]
100040920: 4e79d688    	fadd.2d	v8, v20, v25
100040924: 4fda9839    	fmul.2d	v25, v1, v26[1]
100040928: 4e79d68a    	fadd.2d	v10, v20, v25
10004092c: ad416a98    	ldp	q24, q26, [x20, #32]
100040930: 4fd89039    	fmul.2d	v25, v1, v24[0]
100040934: 4e79d699    	fadd.2d	v25, v20, v25
100040938: 4fd89838    	fmul.2d	v24, v1, v24[1]
10004093c: 4e78d69c    	fadd.2d	v28, v20, v24
100040940: 4fda9038    	fmul.2d	v24, v1, v26[0]
100040944: 4e78d69b    	fadd.2d	v27, v20, v24
100040948: 4fda9838    	fmul.2d	v24, v1, v26[1]
10004094c: 4e78d69e    	fadd.2d	v30, v20, v24
100040950: ad426297    	ldp	q23, q24, [x20, #64]
100040954: 4fd7903a    	fmul.2d	v26, v1, v23[0]
100040958: 4e7ad684    	fadd.2d	v4, v20, v26
10004095c: 4fd79837    	fmul.2d	v23, v1, v23[1]
100040960: 4e77d687    	fadd.2d	v7, v20, v23
100040964: 4fd89037    	fmul.2d	v23, v1, v24[0]
100040968: 4e77d685    	fadd.2d	v5, v20, v23
10004096c: 4fd89837    	fmul.2d	v23, v1, v24[1]
100040970: 4e77d698    	fadd.2d	v24, v20, v23
100040974: ad435e9a    	ldp	q26, q23, [x20, #96]
100040978: 4fda903d    	fmul.2d	v29, v1, v26[0]
10004097c: 4e7dd682    	fadd.2d	v2, v20, v29
100040980: 4fda983a    	fmul.2d	v26, v1, v26[1]
100040984: 4e7ad683    	fadd.2d	v3, v20, v26
100040988: 4fd7903a    	fmul.2d	v26, v1, v23[0]
10004098c: 4e7ad686    	fadd.2d	v6, v20, v26
100040990: 4fd79837    	fmul.2d	v23, v1, v23[1]
100040994: 4e77d692    	fadd.2d	v18, v20, v23
100040998: ad445e9a    	ldp	q26, q23, [x20, #128]
10004099c: 4fda903d    	fmul.2d	v29, v1, v26[0]
1000409a0: 4e7dd690    	fadd.2d	v16, v20, v29
1000409a4: 4fda983a    	fmul.2d	v26, v1, v26[1]
1000409a8: 4e7ad691    	fadd.2d	v17, v20, v26
1000409ac: 4fd7903a    	fmul.2d	v26, v1, v23[0]
1000409b0: 4e7ad693    	fadd.2d	v19, v20, v26
1000409b4: 4fd79837    	fmul.2d	v23, v1, v23[1]
1000409b8: 4e77d697    	fadd.2d	v23, v20, v23
1000409bc: ad452e9d    	ldp	q29, q11, [x20, #160]
1000409c0: 4fdd903a    	fmul.2d	v26, v1, v29[0]
1000409c4: 4e7ad69a    	fadd.2d	v26, v20, v26
1000409c8: 4fdd983d    	fmul.2d	v29, v1, v29[1]
1000409cc: 4e7dd69d    	fadd.2d	v29, v20, v29
1000409d0: 4fcb9020    	fmul.2d	v0, v1, v11[0]
1000409d4: 4e60d680    	fadd.2d	v0, v20, v0
1000409d8: 4fcb9821    	fmul.2d	v1, v1, v11[1]
1000409dc: 4e61d681    	fadd.2d	v1, v20, v1
1000409e0: 9100406a    	add	x10, x3, #16
1000409e4: 9103028c    	add	x12, x20, #192
1000409e8: d280022e    	mov	x14, #17
1000409ec: 3dc0014b    	ldr	q11, [x10]
1000409f0: ad40318d    	ldp	q13, q12, [x12]
1000409f4: 4fcd916e    	fmul.2d	v14, v11, v13[0]
1000409f8: 4e6ed7ff    	fadd.2d	v31, v31, v14
1000409fc: 4fcd996d    	fmul.2d	v13, v11, v13[1]
100040a00: 4e6dd529    	fadd.2d	v9, v9, v13
100040a04: 4fcc916d    	fmul.2d	v13, v11, v12[0]
100040a08: 4e6dd508    	fadd.2d	v8, v8, v13
100040a0c: 4fcc996c    	fmul.2d	v12, v11, v12[1]
100040a10: 4e6cd54a    	fadd.2d	v10, v10, v12
100040a14: ad41318d    	ldp	q13, q12, [x12, #32]
100040a18: 4fcd916e    	fmul.2d	v14, v11, v13[0]
100040a1c: 4e6ed739    	fadd.2d	v25, v25, v14
100040a20: 4fcd996d    	fmul.2d	v13, v11, v13[1]
100040a24: 4e6dd79c    	fadd.2d	v28, v28, v13
100040a28: 4fcc916d    	fmul.2d	v13, v11, v12[0]
100040a2c: 4e6dd77b    	fadd.2d	v27, v27, v13
100040a30: 4fcc996c    	fmul.2d	v12, v11, v12[1]
100040a34: 4e6cd7de    	fadd.2d	v30, v30, v12
100040a38: ad42318d    	ldp	q13, q12, [x12, #64]
100040a3c: 4fcd916e    	fmul.2d	v14, v11, v13[0]
100040a40: 4e6ed484    	fadd.2d	v4, v4, v14
100040a44: 4fcd996d    	fmul.2d	v13, v11, v13[1]
100040a48: 4e6dd4e7    	fadd.2d	v7, v7, v13
100040a4c: 4fcc916d    	fmul.2d	v13, v11, v12[0]
100040a50: 4e6dd4a5    	fadd.2d	v5, v5, v13
100040a54: 4fcc996c    	fmul.2d	v12, v11, v12[1]
100040a58: 4e6cd718    	fadd.2d	v24, v24, v12
100040a5c: ad43318d    	ldp	q13, q12, [x12, #96]
100040a60: 4fcd916e    	fmul.2d	v14, v11, v13[0]
100040a64: 4e6ed442    	fadd.2d	v2, v2, v14
100040a68: 4fcd996d    	fmul.2d	v13, v11, v13[1]
100040a6c: 4e6dd463    	fadd.2d	v3, v3, v13
100040a70: 4fcc916d    	fmul.2d	v13, v11, v12[0]
100040a74: 4e6dd4c6    	fadd.2d	v6, v6, v13
100040a78: 4fcc996c    	fmul.2d	v12, v11, v12[1]
100040a7c: 4e6cd652    	fadd.2d	v18, v18, v12
100040a80: ad44318d    	ldp	q13, q12, [x12, #128]
100040a84: 4fcd916e    	fmul.2d	v14, v11, v13[0]
100040a88: 4e6ed610    	fadd.2d	v16, v16, v14
100040a8c: 4fcd996d    	fmul.2d	v13, v11, v13[1]
100040a90: 4e6dd631    	fadd.2d	v17, v17, v13
100040a94: 4fcc916d    	fmul.2d	v13, v11, v12[0]
100040a98: 4e6dd673    	fadd.2d	v19, v19, v13
100040a9c: 4fcc996c    	fmul.2d	v12, v11, v12[1]
100040aa0: 4e6cd6f7    	fadd.2d	v23, v23, v12
100040aa4: ad45318f    	ldp	q15, q12, [x12, #160]
100040aa8: 4fcf916d    	fmul.2d	v13, v11, v15[0]
100040aac: 4e6dd75a    	fadd.2d	v26, v26, v13
100040ab0: 4fcf996f    	fmul.2d	v15, v11, v15[1]
100040ab4: 4e6fd7bd    	fadd.2d	v29, v29, v15
100040ab8: 4fcc916f    	fmul.2d	v15, v11, v12[0]
100040abc: 4e6fd400    	fadd.2d	v0, v0, v15
100040ac0: 4fcc996f    	fmul.2d	v15, v11, v12[1]
100040ac4: 4e6fd421    	fadd.2d	v1, v1, v15
100040ac8: d10005ce    	sub	x14, x14, #1
100040acc: 9100414a    	add	x10, x10, #16
100040ad0: 9103018c    	add	x12, x12, #192
100040ad4: b5fff8ce    	cbnz	x14, 0x1000409ec <_mech_compact_borrowed_f64_packet_v1+0x3ec>
100040ad8: ad402eac    	ldp	q12, q11, [x21]
100040adc: 4ec91bed    	uzp1.2d	v13, v31, v9
100040ae0: 6e6cdecc    	fmul.2d	v12, v22, v12
100040ae4: 4e6cd5ac    	fadd.2d	v12, v13, v12
100040ae8: 4eca190d    	uzp1.2d	v13, v8, v10
100040aec: 6e6bdecb    	fmul.2d	v11, v22, v11
100040af0: 4e6bd5ab    	fadd.2d	v11, v13, v11
100040af4: ad002c8c    	stp	q12, q11, [x4]
100040af8: ad462eac    	ldp	q12, q11, [x21, #192]
100040afc: 4ec95bff    	uzp2.2d	v31, v31, v9
100040b00: 6e6cdec9    	fmul.2d	v9, v22, v12
100040b04: 4e69d7ff    	fadd.2d	v31, v31, v9
100040b08: 4eca5908    	uzp2.2d	v8, v8, v10
100040b0c: 6e6bdec9    	fmul.2d	v9, v22, v11
100040b10: 4e69d508    	fadd.2d	v8, v8, v9
100040b14: ad06209f    	stp	q31, q8, [x4, #192]
100040b18: ad417ea8    	ldp	q8, q31, [x21, #32]
100040b1c: 4edc1b29    	uzp1.2d	v9, v25, v28
100040b20: 6e68dec8    	fmul.2d	v8, v22, v8
100040b24: 4e68d528    	fadd.2d	v8, v9, v8
100040b28: 4ede1b69    	uzp1.2d	v9, v27, v30
100040b2c: 6e7fdedf    	fmul.2d	v31, v22, v31
100040b30: 4e7fd53f    	fadd.2d	v31, v9, v31
100040b34: ad017c88    	stp	q8, q31, [x4, #32]
100040b38: ad477ea8    	ldp	q8, q31, [x21, #224]
100040b3c: 4edc5b39    	uzp2.2d	v25, v25, v28
100040b40: 6e68dedc    	fmul.2d	v28, v22, v8
100040b44: 4e7cd739    	fadd.2d	v25, v25, v28
100040b48: 4ede5b7b    	uzp2.2d	v27, v27, v30
100040b4c: 6e7fdedc    	fmul.2d	v28, v22, v31
100040b50: 4e7cd77b    	fadd.2d	v27, v27, v28
100040b54: ad076c99    	stp	q25, q27, [x4, #224]
100040b58: ad4266bb    	ldp	q27, q25, [x21, #64]
100040b5c: 4ec7189c    	uzp1.2d	v28, v4, v7
100040b60: 6e7bdedb    	fmul.2d	v27, v22, v27
100040b64: 4e7bd79b    	fadd.2d	v27, v28, v27
100040b68: 4ed818bc    	uzp1.2d	v28, v5, v24
100040b6c: 6e79ded9    	fmul.2d	v25, v22, v25
100040b70: 4e79d799    	fadd.2d	v25, v28, v25
100040b74: ad02649b    	stp	q27, q25, [x4, #64]
100040b78: ad4866bb    	ldp	q27, q25, [x21, #256]
100040b7c: 4ec7589c    	uzp2.2d	v28, v4, v7
100040b80: 6e7bdedb    	fmul.2d	v27, v22, v27
100040b84: 4e7bd79b    	fadd.2d	v27, v28, v27
100040b88: 4ed858b8    	uzp2.2d	v24, v5, v24
100040b8c: 6e79ded9    	fmul.2d	v25, v22, v25
100040b90: 4e79d718    	fadd.2d	v24, v24, v25
100040b94: ad08609b    	stp	q27, q24, [x4, #256]
100040b98: ad4362b9    	ldp	q25, q24, [x21, #96]
100040b9c: 4ec3185b    	uzp1.2d	v27, v2, v3
100040ba0: 6e79ded9    	fmul.2d	v25, v22, v25
100040ba4: 4e79d779    	fadd.2d	v25, v27, v25
100040ba8: 4ed218db    	uzp1.2d	v27, v6, v18
100040bac: 6e78ded8    	fmul.2d	v24, v22, v24
100040bb0: 4e78d778    	fadd.2d	v24, v27, v24
100040bb4: ad036099    	stp	q25, q24, [x4, #96]
100040bb8: ad4962b9    	ldp	q25, q24, [x21, #288]
100040bbc: 4ec3585b    	uzp2.2d	v27, v2, v3
100040bc0: 6e79ded9    	fmul.2d	v25, v22, v25
100040bc4: 4e79d779    	fadd.2d	v25, v27, v25
100040bc8: 4ed258d2    	uzp2.2d	v18, v6, v18
100040bcc: 6e78ded8    	fmul.2d	v24, v22, v24
100040bd0: 4e78d652    	fadd.2d	v18, v18, v24
100040bd4: ad094899    	stp	q25, q18, [x4, #288]
100040bd8: ad444ab8    	ldp	q24, q18, [x21, #128]
100040bdc: 4ed11a19    	uzp1.2d	v25, v16, v17
100040be0: 6e78ded8    	fmul.2d	v24, v22, v24
100040be4: 4e78d738    	fadd.2d	v24, v25, v24
100040be8: 4ed71a79    	uzp1.2d	v25, v19, v23
100040bec: 6e72ded2    	fmul.2d	v18, v22, v18
100040bf0: 4e72d732    	fadd.2d	v18, v25, v18
100040bf4: ad044898    	stp	q24, q18, [x4, #128]
100040bf8: ad4a4ab8    	ldp	q24, q18, [x21, #320]
100040bfc: 4ed15a10    	uzp2.2d	v16, v16, v17
100040c00: 6e78ded1    	fmul.2d	v17, v22, v24
100040c04: 4e71d610    	fadd.2d	v16, v16, v17
100040c08: 4ed75a71    	uzp2.2d	v17, v19, v23
100040c0c: 6e72ded2    	fmul.2d	v18, v22, v18
100040c10: 4e72d631    	fadd.2d	v17, v17, v18
100040c14: ad0a4490    	stp	q16, q17, [x4, #320]
100040c18: ad4546b0    	ldp	q16, q17, [x21, #160]
100040c1c: 4edd1b52    	uzp1.2d	v18, v26, v29
100040c20: 6e70ded0    	fmul.2d	v16, v22, v16
100040c24: 4e70d650    	fadd.2d	v16, v18, v16
100040c28: 4ec11812    	uzp1.2d	v18, v0, v1
100040c2c: 6e71ded1    	fmul.2d	v17, v22, v17
100040c30: 4e71d651    	fadd.2d	v17, v18, v17
100040c34: ad054490    	stp	q16, q17, [x4, #160]
100040c38: ad4b46b0    	ldp	q16, q17, [x21, #352]
100040c3c: 4edd5b52    	uzp2.2d	v18, v26, v29
100040c40: 6e70ded0    	fmul.2d	v16, v22, v16
100040c44: 4e70d650    	fadd.2d	v16, v18, v16
100040c48: 4ec15812    	uzp2.2d	v18, v0, v1
100040c4c: 6e71ded1    	fmul.2d	v17, v22, v17
100040c50: 4e71d651    	fadd.2d	v17, v18, v17
100040c54: ad0b4490    	stp	q16, q17, [x4, #352]
100040c58: d1000442    	sub	x2, x2, #1
100040c5c: 910582d6    	add	x22, x22, #352
100040c60: 91060084    	add	x4, x4, #384
100040c64: 910602b5    	add	x21, x21, #384
100040c68: b5ffd5a2    	cbnz	x2, 0x10004071c <_mech_compact_borrowed_f64_packet_v1+0x11c>
100040c6c: aa1903e2    	mov	x2, x25
100040c70: f9000040    	str	x0, [x2]
100040c74: d2803000    	mov	x0, #384
100040c78: f9000440    	str	x0, [x2, #8]
100040c7c: f9000840    	str	x0, [x2, #16]
100040c80: d2800200    	mov	x0, #16
100040c84: f9000c40    	str	x0, [x2, #24]
100040c88: d2800300    	mov	x0, #24
100040c8c: f9001040    	str	x0, [x2, #32]
100040c90: aa0803e1    	mov	x1, x8
100040c94: f9001441    	str	x1, [x2, #40]
100040c98: d2800001    	mov	x1, #0
100040c9c: aa0103e0    	mov	x0, x1
100040ca0: 910483ff    	add	sp, sp, #288
100040ca4: 6cc127e8    	ldp	d8, d9, [sp], #16
100040ca8: 6cc12fea    	ldp	d10, d11, [sp], #16
100040cac: 6cc137ec    	ldp	d12, d13, [sp], #16
100040cb0: 6cc13fee    	ldp	d14, d15, [sp], #16
100040cb4: a8c153f3    	ldp	x19, x20, [sp], #16
100040cb8: a8c15bf5    	ldp	x21, x22, [sp], #16
100040cbc: a8c163f7    	ldp	x23, x24, [sp], #16
100040cc0: a8c16bf9    	ldp	x25, x26, [sp], #16
100040cc4: f84107fb    	ldr	x27, [sp], #16
100040cc8: a8c17bfd    	ldp	x29, x30, [sp], #16
100040ccc: d65f0fff    	retab
100040cd0: 97fff06c    	bl	0x10003ce80 <_mech_compact_generic_borrowed_product>
100040cd4: 910483ff    	add	sp, sp, #288
100040cd8: 6cc127e8    	ldp	d8, d9, [sp], #16
100040cdc: 6cc12fea    	ldp	d10, d11, [sp], #16
100040ce0: 6cc137ec    	ldp	d12, d13, [sp], #16
100040ce4: 6cc13fee    	ldp	d14, d15, [sp], #16
100040ce8: a8c153f3    	ldp	x19, x20, [sp], #16
100040cec: a8c15bf5    	ldp	x21, x22, [sp], #16
100040cf0: a8c163f7    	ldp	x23, x24, [sp], #16
100040cf4: a8c16bf9    	ldp	x25, x26, [sp], #16
100040cf8: f84107fb    	ldr	x27, [sp], #16
100040cfc: a8c17bfd    	ldp	x29, x30, [sp], #16
100040d00: d65f0fff    	retab
100040d04: aa1a03e0    	mov	x0, x26
100040d08: aa1b03e1    	mov	x1, x27
100040d0c: aa1903e2    	mov	x2, x25
100040d10: 17fffff0    	b	0x100040cd0 <_mech_compact_borrowed_f64_packet_v1+0x6d0>
100040d14: aa1903e2    	mov	x2, x25
100040d18: aa1a03e0    	mov	x0, x26
100040d1c: aa1b03e1    	mov	x1, x27
100040d20: 17ffffec    	b	0x100040cd0 <_mech_compact_borrowed_f64_packet_v1+0x6d0>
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
