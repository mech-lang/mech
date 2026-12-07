
/private/tmp/mech-polybench-goal/dual-vector-cursors/entry/2mm/original/worker:	file format mach-o arm64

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
100040634: aa0203fa    	mov	x26, x2
100040638: aa0003fb    	mov	x27, x0
10004063c: f9400034    	ldr	x20, [x1]
100040640: f9400420    	ldr	x0, [x1, #8]
100040644: 3cc18036    	ldur	q22, [x1, #24]
100040648: f9401836    	ldr	x22, [x1, #48]
10004064c: f9401c22    	ldr	x2, [x1, #56]
100040650: 3cc48037    	ldur	q23, [x1, #72]
100040654: f9403037    	ldr	x23, [x1, #96]
100040658: f9403423    	ldr	x3, [x1, #104]
10004065c: 3cc78038    	ldur	q24, [x1, #120]
100040660: f9404833    	ldr	x19, [x1, #144]
100040664: f9404c24    	ldr	x4, [x1, #152]
100040668: 3cca8039    	ldur	q25, [x1, #168]
10004066c: f9406039    	ldr	x25, [x1, #192]
100040670: f9406438    	ldr	x24, [x1, #200]
100040674: aa0103f5    	mov	x21, x1
100040678: 9c00355a    	ldr	q26, 0x100040d20 <_mech_compact_borrowed_f64_packet_v1+0x720>
10004067c: 6e3a1ed6    	eor.16b	v22, v22, v26
100040680: 9c00359a    	ldr	q26, 0x100040d30 <_mech_compact_borrowed_f64_packet_v1+0x730>
100040684: 6e3a1ef7    	eor.16b	v23, v23, v26
100040688: 4eb71ed6    	orr.16b	v22, v22, v23
10004068c: 9c0035b7    	ldr	q23, 0x100040d40 <_mech_compact_borrowed_f64_packet_v1+0x740>
100040690: 6e371f17    	eor.16b	v23, v24, v23
100040694: 4eb71ed6    	orr.16b	v22, v22, v23
100040698: 9c0035d7    	ldr	q23, 0x100040d50 <_mech_compact_borrowed_f64_packet_v1+0x750>
10004069c: 6e371f37    	eor.16b	v23, v25, v23
1000406a0: 4eb71ed6    	orr.16b	v22, v22, v23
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
1000406cc: 4e080c17    	dup.2d	v23, x0
1000406d0: 4eb71ed6    	orr.16b	v22, v22, v23
1000406d4: 6eb6a6d5    	umaxp.4s	v21, v22, v22
1000406d8: 4e083ea0    	mov.d	x0, v21[0]
1000406dc: b50031a0    	cbnz	x0, 0x100040d10 <_mech_compact_borrowed_f64_packet_v1+0x710>
1000406e0: d2803001    	mov	x1, #384
1000406e4: b0fffe22    	adrp	x2, 0x100005000 <_mech_compact_generic_borrowed_product+0x3778>
1000406e8: 9116f042    	add	x2, x2, #1468
1000406ec: aa1b03e0    	mov	x0, x27
1000406f0: d63f0040    	blr	x2
1000406f4: aa0103e9    	mov	x9, x1
1000406f8: b4003040    	cbz	x0, 0x100040d00 <_mech_compact_borrowed_f64_packet_v1+0x700>
1000406fc: d2800102    	mov	x2, #8
100040700: 4f00e418    	movi.16b	v24, #0
100040704: 9e670339    	fmov	d25, x25
100040708: 4e080739    	dup.2d	v25, v25[0]
10004070c: 910003e3    	mov	x3, sp
100040710: 9e67031a    	fmov	d26, x24
100040714: 4e08075a    	dup.2d	v26, v26[0]
100040718: aa0003e4    	mov	x4, x0
10004071c: 9102c285    	add	x5, x20, #176
100040720: aa1403e6    	mov	x6, x20
100040724: fc4084d6    	ldr	d22, [x6], #8
100040728: 4eb61edd    	mov.16b	v29, v22
10004072c: 4ddf84bd    	ld1.d	{ v29 }[1], [x5], #8
100040730: 910202c1    	add	x1, x22, #128
100040734: ad7c5c36    	ldp	q22, q23, [x1, #-128]
100040738: 4fd693bb    	fmul.2d	v27, v29, v22[0]
10004073c: 4e7bd710    	fadd.2d	v16, v24, v27
100040740: 4fd69bb6    	fmul.2d	v22, v29, v22[1]
100040744: 4e76d712    	fadd.2d	v18, v24, v22
100040748: 4fd793b6    	fmul.2d	v22, v29, v23[0]
10004074c: 4e76d711    	fadd.2d	v17, v24, v22
100040750: 4fd79bb6    	fmul.2d	v22, v29, v23[1]
100040754: 4e76d713    	fadd.2d	v19, v24, v22
100040758: ad7d5837    	ldp	q23, q22, [x1, #-96]
10004075c: 4fd793b5    	fmul.2d	v21, v29, v23[0]
100040760: 4e75d715    	fadd.2d	v21, v24, v21
100040764: 4fd79bb7    	fmul.2d	v23, v29, v23[1]
100040768: 4e77d71c    	fadd.2d	v28, v24, v23
10004076c: 4fd693b7    	fmul.2d	v23, v29, v22[0]
100040770: 4e77d71b    	fadd.2d	v27, v24, v23
100040774: 4fd69bb6    	fmul.2d	v22, v29, v22[1]
100040778: 4e76d71e    	fadd.2d	v30, v24, v22
10004077c: ad7e5834    	ldp	q20, q22, [x1, #-64]
100040780: 4fd493b7    	fmul.2d	v23, v29, v20[0]
100040784: 4e77d700    	fadd.2d	v0, v24, v23
100040788: 4fd49bb4    	fmul.2d	v20, v29, v20[1]
10004078c: 4e74d702    	fadd.2d	v2, v24, v20
100040790: 4fd693b4    	fmul.2d	v20, v29, v22[0]
100040794: 4e74d701    	fadd.2d	v1, v24, v20
100040798: 4fd69bb4    	fmul.2d	v20, v29, v22[1]
10004079c: 4e74d703    	fadd.2d	v3, v24, v20
1000407a0: ad7f5036    	ldp	q22, q20, [x1, #-32]
1000407a4: 4fd693b7    	fmul.2d	v23, v29, v22[0]
1000407a8: 4e77d704    	fadd.2d	v4, v24, v23
1000407ac: 4fd69bb6    	fmul.2d	v22, v29, v22[1]
1000407b0: 4e76d706    	fadd.2d	v6, v24, v22
1000407b4: 4fd493b6    	fmul.2d	v22, v29, v20[0]
1000407b8: 4e76d705    	fadd.2d	v5, v24, v22
1000407bc: 4fd49bb4    	fmul.2d	v20, v29, v20[1]
1000407c0: 4e74d707    	fadd.2d	v7, v24, v20
1000407c4: 91024027    	add	x7, x1, #144
1000407c8: 3dc022d6    	ldr	q22, [x22, #128]
1000407cc: 4fd693b4    	fmul.2d	v20, v29, v22[0]
1000407d0: 4e74d714    	fadd.2d	v20, v24, v20
1000407d4: 4fd69bb6    	fmul.2d	v22, v29, v22[1]
1000407d8: 4e76d716    	fadd.2d	v22, v24, v22
1000407dc: d28002a8    	mov	x8, #21
1000407e0: fc4084dd    	ldr	d29, [x6], #8
1000407e4: 4ebd1fb7    	mov.16b	v23, v29
1000407e8: 4ddf84b7    	ld1.d	{ v23 }[1], [x5], #8
1000407ec: ad7c74ff    	ldp	q31, q29, [x7, #-128]
1000407f0: 4fdf92e8    	fmul.2d	v8, v23, v31[0]
1000407f4: 4e68d610    	fadd.2d	v16, v16, v8
1000407f8: 4fdf9aff    	fmul.2d	v31, v23, v31[1]
1000407fc: 4e7fd652    	fadd.2d	v18, v18, v31
100040800: 4fdd92ff    	fmul.2d	v31, v23, v29[0]
100040804: 4e7fd631    	fadd.2d	v17, v17, v31
100040808: 4fdd9afd    	fmul.2d	v29, v23, v29[1]
10004080c: 4e7dd673    	fadd.2d	v19, v19, v29
100040810: ad7d74ff    	ldp	q31, q29, [x7, #-96]
100040814: 4fdf92e8    	fmul.2d	v8, v23, v31[0]
100040818: 4e68d6b5    	fadd.2d	v21, v21, v8
10004081c: 4fdf9aff    	fmul.2d	v31, v23, v31[1]
100040820: 4e7fd79c    	fadd.2d	v28, v28, v31
100040824: 4fdd92ff    	fmul.2d	v31, v23, v29[0]
100040828: 4e7fd77b    	fadd.2d	v27, v27, v31
10004082c: 4fdd9afd    	fmul.2d	v29, v23, v29[1]
100040830: 4e7dd7de    	fadd.2d	v30, v30, v29
100040834: ad7e74ff    	ldp	q31, q29, [x7, #-64]
100040838: 4fdf92ef    	fmul.2d	v15, v23, v31[0]
10004083c: 4e6fd400    	fadd.2d	v0, v0, v15
100040840: 4fdf9aff    	fmul.2d	v31, v23, v31[1]
100040844: 4e7fd442    	fadd.2d	v2, v2, v31
100040848: 4fdd92ff    	fmul.2d	v31, v23, v29[0]
10004084c: 4e7fd421    	fadd.2d	v1, v1, v31
100040850: 4fdd9afd    	fmul.2d	v29, v23, v29[1]
100040854: 4e7dd463    	fadd.2d	v3, v3, v29
100040858: ad7f74ff    	ldp	q31, q29, [x7, #-32]
10004085c: 4fdf92ee    	fmul.2d	v14, v23, v31[0]
100040860: 4e6ed484    	fadd.2d	v4, v4, v14
100040864: 4fdf9aff    	fmul.2d	v31, v23, v31[1]
100040868: 4e7fd4c6    	fadd.2d	v6, v6, v31
10004086c: 4fdd92ff    	fmul.2d	v31, v23, v29[0]
100040870: 4e7fd4a5    	fadd.2d	v5, v5, v31
100040874: 4fdd9afd    	fmul.2d	v29, v23, v29[1]
100040878: 4e7dd4e7    	fadd.2d	v7, v7, v29
10004087c: 3cc904fd    	ldr	q29, [x7], #144
100040880: 4fdd92ff    	fmul.2d	v31, v23, v29[0]
100040884: 4e7fd694    	fadd.2d	v20, v20, v31
100040888: 4fdd9af7    	fmul.2d	v23, v23, v29[1]
10004088c: 4e77d6d6    	fadd.2d	v22, v22, v23
100040890: d1000508    	sub	x8, x8, #1
100040894: b5fffa68    	cbnz	x8, 0x1000407e0 <_mech_compact_borrowed_f64_packet_v1+0x1e0>
100040898: 6e70df30    	fmul.2d	v16, v25, v16
10004089c: 6e72df32    	fmul.2d	v18, v25, v18
1000408a0: ad004870    	stp	q16, q18, [x3]
1000408a4: 6e71df31    	fmul.2d	v17, v25, v17
1000408a8: 6e73df32    	fmul.2d	v18, v25, v19
1000408ac: ad014871    	stp	q17, q18, [x3, #32]
1000408b0: 6e75df32    	fmul.2d	v18, v25, v21
1000408b4: 6e7cdf33    	fmul.2d	v19, v25, v28
1000408b8: ad024c72    	stp	q18, q19, [x3, #64]
1000408bc: 6e7bdf33    	fmul.2d	v19, v25, v27
1000408c0: 6e7edf35    	fmul.2d	v21, v25, v30
1000408c4: ad035473    	stp	q19, q21, [x3, #96]
1000408c8: 6e60df35    	fmul.2d	v21, v25, v0
1000408cc: 6e62df37    	fmul.2d	v23, v25, v2
1000408d0: ad045c75    	stp	q21, q23, [x3, #128]
1000408d4: 6e61df35    	fmul.2d	v21, v25, v1
1000408d8: 6e63df37    	fmul.2d	v23, v25, v3
1000408dc: ad055c75    	stp	q21, q23, [x3, #160]
1000408e0: 6e64df37    	fmul.2d	v23, v25, v4
1000408e4: 6e66df3b    	fmul.2d	v27, v25, v6
1000408e8: ad066c77    	stp	q23, q27, [x3, #192]
1000408ec: 6e65df37    	fmul.2d	v23, v25, v5
1000408f0: 6e67df3b    	fmul.2d	v27, v25, v7
1000408f4: ad076c77    	stp	q23, q27, [x3, #224]
1000408f8: 6e74df3b    	fmul.2d	v27, v25, v20
1000408fc: 6e76df3c    	fmul.2d	v28, v25, v22
100040900: ad08707b    	stp	q27, q28, [x3, #256]
100040904: 91004065    	add	x5, x3, #16
100040908: 3cc003e1    	ldur	q1, [sp]
10004090c: 910282e7    	add	x7, x23, #160
100040910: ad7b6cfc    	ldp	q28, q27, [x7, #-160]
100040914: 4fdc903d    	fmul.2d	v29, v1, v28[0]
100040918: 4e7dd71e    	fadd.2d	v30, v24, v29
10004091c: 4fdc983c    	fmul.2d	v28, v1, v28[1]
100040920: 4e7cd709    	fadd.2d	v9, v24, v28
100040924: 4fdb903c    	fmul.2d	v28, v1, v27[0]
100040928: 4e7cd708    	fadd.2d	v8, v24, v28
10004092c: 4fdb983b    	fmul.2d	v27, v1, v27[1]
100040930: 4e7bd70a    	fadd.2d	v10, v24, v27
100040934: ad7c70fb    	ldp	q27, q28, [x7, #-128]
100040938: 4fdb903d    	fmul.2d	v29, v1, v27[0]
10004093c: 4e7dd715    	fadd.2d	v21, v24, v29
100040940: 4fdb983b    	fmul.2d	v27, v1, v27[1]
100040944: 4e7bd71b    	fadd.2d	v27, v24, v27
100040948: 4fdc903d    	fmul.2d	v29, v1, v28[0]
10004094c: 4e7dd716    	fadd.2d	v22, v24, v29
100040950: 4fdc983c    	fmul.2d	v28, v1, v28[1]
100040954: 4e7cd71d    	fadd.2d	v29, v24, v28
100040958: ad7d70f7    	ldp	q23, q28, [x7, #-96]
10004095c: 4fd7903f    	fmul.2d	v31, v1, v23[0]
100040960: 4e7fd703    	fadd.2d	v3, v24, v31
100040964: 4fd79837    	fmul.2d	v23, v1, v23[1]
100040968: 4e77d706    	fadd.2d	v6, v24, v23
10004096c: 4fdc9037    	fmul.2d	v23, v1, v28[0]
100040970: 4e77d705    	fadd.2d	v5, v24, v23
100040974: 4fdc9837    	fmul.2d	v23, v1, v28[1]
100040978: 4e77d713    	fadd.2d	v19, v24, v23
10004097c: ad7e5cfc    	ldp	q28, q23, [x7, #-64]
100040980: 4fdc903f    	fmul.2d	v31, v1, v28[0]
100040984: 4e7fd702    	fadd.2d	v2, v24, v31
100040988: 4fdc983c    	fmul.2d	v28, v1, v28[1]
10004098c: 4e7cd704    	fadd.2d	v4, v24, v28
100040990: 4fd7903c    	fmul.2d	v28, v1, v23[0]
100040994: 4e7cd707    	fadd.2d	v7, v24, v28
100040998: 4fd79837    	fmul.2d	v23, v1, v23[1]
10004099c: 4e77d712    	fadd.2d	v18, v24, v23
1000409a0: ad7f5cfc    	ldp	q28, q23, [x7, #-32]
1000409a4: 4fdc903f    	fmul.2d	v31, v1, v28[0]
1000409a8: 4e7fd710    	fadd.2d	v16, v24, v31
1000409ac: 4fdc983c    	fmul.2d	v28, v1, v28[1]
1000409b0: 4e7cd711    	fadd.2d	v17, v24, v28
1000409b4: 4fd7903c    	fmul.2d	v28, v1, v23[0]
1000409b8: 4e7cd714    	fadd.2d	v20, v24, v28
1000409bc: 4fd79837    	fmul.2d	v23, v1, v23[1]
1000409c0: 4e77d717    	fadd.2d	v23, v24, v23
1000409c4: 910300e6    	add	x6, x7, #192
1000409c8: ad402cff    	ldp	q31, q11, [x7]
1000409cc: 4fdf903c    	fmul.2d	v28, v1, v31[0]
1000409d0: 4e7cd71c    	fadd.2d	v28, v24, v28
1000409d4: 4fdf983f    	fmul.2d	v31, v1, v31[1]
1000409d8: 4e7fd71f    	fadd.2d	v31, v24, v31
1000409dc: 4fcb9020    	fmul.2d	v0, v1, v11[0]
1000409e0: 4e60d700    	fadd.2d	v0, v24, v0
1000409e4: 4fcb9821    	fmul.2d	v1, v1, v11[1]
1000409e8: 4e61d701    	fadd.2d	v1, v24, v1
1000409ec: d280022e    	mov	x14, #17
1000409f0: 3cc104ab    	ldr	q11, [x5], #16
1000409f4: ad7b30cd    	ldp	q13, q12, [x6, #-160]
1000409f8: 4fcd916e    	fmul.2d	v14, v11, v13[0]
1000409fc: 4e6ed7de    	fadd.2d	v30, v30, v14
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
100040a28: 4e6dd77b    	fadd.2d	v27, v27, v13
100040a2c: 4fcc916d    	fmul.2d	v13, v11, v12[0]
100040a30: 4e6dd6d6    	fadd.2d	v22, v22, v13
100040a34: 4fcc996c    	fmul.2d	v12, v11, v12[1]
100040a38: 4e6cd7bd    	fadd.2d	v29, v29, v12
100040a3c: ad7d30cd    	ldp	q13, q12, [x6, #-96]
100040a40: 4fcd916e    	fmul.2d	v14, v11, v13[0]
100040a44: 4e6ed463    	fadd.2d	v3, v3, v14
100040a48: 4fcd996d    	fmul.2d	v13, v11, v13[1]
100040a4c: 4e6dd4c6    	fadd.2d	v6, v6, v13
100040a50: 4fcc916d    	fmul.2d	v13, v11, v12[0]
100040a54: 4e6dd4a5    	fadd.2d	v5, v5, v13
100040a58: 4fcc996c    	fmul.2d	v12, v11, v12[1]
100040a5c: 4e6cd673    	fadd.2d	v19, v19, v12
100040a60: ad7e30cd    	ldp	q13, q12, [x6, #-64]
100040a64: 4fcd916e    	fmul.2d	v14, v11, v13[0]
100040a68: 4e6ed442    	fadd.2d	v2, v2, v14
100040a6c: 4fcd996d    	fmul.2d	v13, v11, v13[1]
100040a70: 4e6dd484    	fadd.2d	v4, v4, v13
100040a74: 4fcc916d    	fmul.2d	v13, v11, v12[0]
100040a78: 4e6dd4e7    	fadd.2d	v7, v7, v13
100040a7c: 4fcc996c    	fmul.2d	v12, v11, v12[1]
100040a80: 4e6cd652    	fadd.2d	v18, v18, v12
100040a84: ad7f30cd    	ldp	q13, q12, [x6, #-32]
100040a88: 4fcd916e    	fmul.2d	v14, v11, v13[0]
100040a8c: 4e6ed610    	fadd.2d	v16, v16, v14
100040a90: 4fcd996d    	fmul.2d	v13, v11, v13[1]
100040a94: 4e6dd631    	fadd.2d	v17, v17, v13
100040a98: 4fcc916d    	fmul.2d	v13, v11, v12[0]
100040a9c: 4e6dd694    	fadd.2d	v20, v20, v13
100040aa0: 4fcc996c    	fmul.2d	v12, v11, v12[1]
100040aa4: 4e6cd6f7    	fadd.2d	v23, v23, v12
100040aa8: acc630cf    	ldp	q15, q12, [x6], #192
100040aac: 4fcf916d    	fmul.2d	v13, v11, v15[0]
100040ab0: 4e6dd79c    	fadd.2d	v28, v28, v13
100040ab4: 4fcf996f    	fmul.2d	v15, v11, v15[1]
100040ab8: 4e6fd7ff    	fadd.2d	v31, v31, v15
100040abc: 4fcc916f    	fmul.2d	v15, v11, v12[0]
100040ac0: 4e6fd400    	fadd.2d	v0, v0, v15
100040ac4: 4fcc996f    	fmul.2d	v15, v11, v12[1]
100040ac8: 4e6fd421    	fadd.2d	v1, v1, v15
100040acc: d10005ce    	sub	x14, x14, #1
100040ad0: b5fff90e    	cbnz	x14, 0x1000409f0 <_mech_compact_borrowed_f64_packet_v1+0x3f0>
100040ad4: ad402e6c    	ldp	q12, q11, [x19]
100040ad8: 4ec91bcd    	uzp1.2d	v13, v30, v9
100040adc: 6e6cdf4c    	fmul.2d	v12, v26, v12
100040ae0: 4e6cd5ac    	fadd.2d	v12, v13, v12
100040ae4: 4eca190d    	uzp1.2d	v13, v8, v10
100040ae8: 6e6bdf4b    	fmul.2d	v11, v26, v11
100040aec: 4e6bd5ab    	fadd.2d	v11, v13, v11
100040af0: ad002c8c    	stp	q12, q11, [x4]
100040af4: ad462e6c    	ldp	q12, q11, [x19, #192]
100040af8: 4ec95bde    	uzp2.2d	v30, v30, v9
100040afc: 6e6cdf49    	fmul.2d	v9, v26, v12
100040b00: 4e69d7de    	fadd.2d	v30, v30, v9
100040b04: 4eca5908    	uzp2.2d	v8, v8, v10
100040b08: 6e6bdf49    	fmul.2d	v9, v26, v11
100040b0c: 4e69d508    	fadd.2d	v8, v8, v9
100040b10: ad06209e    	stp	q30, q8, [x4, #192]
100040b14: ad417a68    	ldp	q8, q30, [x19, #32]
100040b18: 4edb1aa9    	uzp1.2d	v9, v21, v27
100040b1c: 6e68df48    	fmul.2d	v8, v26, v8
100040b20: 4e68d528    	fadd.2d	v8, v9, v8
100040b24: 4edd1ac9    	uzp1.2d	v9, v22, v29
100040b28: 6e7edf5e    	fmul.2d	v30, v26, v30
100040b2c: 4e7ed53e    	fadd.2d	v30, v9, v30
100040b30: ad017888    	stp	q8, q30, [x4, #32]
100040b34: ad477a68    	ldp	q8, q30, [x19, #224]
100040b38: 4edb5ab5    	uzp2.2d	v21, v21, v27
100040b3c: 6e68df5b    	fmul.2d	v27, v26, v8
100040b40: 4e7bd6b5    	fadd.2d	v21, v21, v27
100040b44: 4edd5ad6    	uzp2.2d	v22, v22, v29
100040b48: 6e7edf5b    	fmul.2d	v27, v26, v30
100040b4c: 4e7bd6d6    	fadd.2d	v22, v22, v27
100040b50: ad075895    	stp	q21, q22, [x4, #224]
100040b54: ad425676    	ldp	q22, q21, [x19, #64]
100040b58: 4ec6187b    	uzp1.2d	v27, v3, v6
100040b5c: 6e76df56    	fmul.2d	v22, v26, v22
100040b60: 4e76d776    	fadd.2d	v22, v27, v22
100040b64: 4ed318bb    	uzp1.2d	v27, v5, v19
100040b68: 6e75df55    	fmul.2d	v21, v26, v21
100040b6c: 4e75d775    	fadd.2d	v21, v27, v21
100040b70: ad025496    	stp	q22, q21, [x4, #64]
100040b74: ad485676    	ldp	q22, q21, [x19, #256]
100040b78: 4ec6587b    	uzp2.2d	v27, v3, v6
100040b7c: 6e76df56    	fmul.2d	v22, v26, v22
100040b80: 4e76d776    	fadd.2d	v22, v27, v22
100040b84: 4ed358b3    	uzp2.2d	v19, v5, v19
100040b88: 6e75df55    	fmul.2d	v21, v26, v21
100040b8c: 4e75d673    	fadd.2d	v19, v19, v21
100040b90: ad084c96    	stp	q22, q19, [x4, #256]
100040b94: ad434e75    	ldp	q21, q19, [x19, #96]
100040b98: 4ec41856    	uzp1.2d	v22, v2, v4
100040b9c: 6e75df55    	fmul.2d	v21, v26, v21
100040ba0: 4e75d6d5    	fadd.2d	v21, v22, v21
100040ba4: 4ed218f6    	uzp1.2d	v22, v7, v18
100040ba8: 6e73df53    	fmul.2d	v19, v26, v19
100040bac: 4e73d6d3    	fadd.2d	v19, v22, v19
100040bb0: ad034c95    	stp	q21, q19, [x4, #96]
100040bb4: ad494e75    	ldp	q21, q19, [x19, #288]
100040bb8: 4ec45856    	uzp2.2d	v22, v2, v4
100040bbc: 6e75df55    	fmul.2d	v21, v26, v21
100040bc0: 4e75d6d5    	fadd.2d	v21, v22, v21
100040bc4: 4ed258f2    	uzp2.2d	v18, v7, v18
100040bc8: 6e73df53    	fmul.2d	v19, v26, v19
100040bcc: 4e73d652    	fadd.2d	v18, v18, v19
100040bd0: ad094895    	stp	q21, q18, [x4, #288]
100040bd4: ad444a73    	ldp	q19, q18, [x19, #128]
100040bd8: 4ed11a15    	uzp1.2d	v21, v16, v17
100040bdc: 6e73df53    	fmul.2d	v19, v26, v19
100040be0: 4e73d6b3    	fadd.2d	v19, v21, v19
100040be4: 4ed71a95    	uzp1.2d	v21, v20, v23
100040be8: 6e72df52    	fmul.2d	v18, v26, v18
100040bec: 4e72d6b2    	fadd.2d	v18, v21, v18
100040bf0: ad044893    	stp	q19, q18, [x4, #128]
100040bf4: ad4a4a73    	ldp	q19, q18, [x19, #320]
100040bf8: 4ed15a10    	uzp2.2d	v16, v16, v17
100040bfc: 6e73df51    	fmul.2d	v17, v26, v19
100040c00: 4e71d610    	fadd.2d	v16, v16, v17
100040c04: 4ed75a91    	uzp2.2d	v17, v20, v23
100040c08: 6e72df52    	fmul.2d	v18, v26, v18
100040c0c: 4e72d631    	fadd.2d	v17, v17, v18
100040c10: ad0a4490    	stp	q16, q17, [x4, #320]
100040c14: ad454670    	ldp	q16, q17, [x19, #160]
100040c18: 4edf1b92    	uzp1.2d	v18, v28, v31
100040c1c: 6e70df50    	fmul.2d	v16, v26, v16
100040c20: 4e70d650    	fadd.2d	v16, v18, v16
100040c24: 4ec11812    	uzp1.2d	v18, v0, v1
100040c28: 6e71df51    	fmul.2d	v17, v26, v17
100040c2c: 4e71d651    	fadd.2d	v17, v18, v17
100040c30: ad054490    	stp	q16, q17, [x4, #160]
100040c34: ad4b4670    	ldp	q16, q17, [x19, #352]
100040c38: 4edf5b92    	uzp2.2d	v18, v28, v31
100040c3c: 6e70df50    	fmul.2d	v16, v26, v16
100040c40: 4e70d650    	fadd.2d	v16, v18, v16
100040c44: 4ec15812    	uzp2.2d	v18, v0, v1
100040c48: 6e71df51    	fmul.2d	v17, v26, v17
100040c4c: 4e71d651    	fadd.2d	v17, v18, v17
100040c50: ad0b4490    	stp	q16, q17, [x4, #352]
100040c54: d1000442    	sub	x2, x2, #1
100040c58: 91058294    	add	x20, x20, #352
100040c5c: 91060084    	add	x4, x4, #384
100040c60: 91060273    	add	x19, x19, #384
100040c64: b5ffd5c2    	cbnz	x2, 0x10004071c <_mech_compact_borrowed_f64_packet_v1+0x11c>
100040c68: aa1a03e2    	mov	x2, x26
100040c6c: f9000040    	str	x0, [x2]
100040c70: d2803000    	mov	x0, #384
100040c74: f9000440    	str	x0, [x2, #8]
100040c78: f9000840    	str	x0, [x2, #16]
100040c7c: d2800200    	mov	x0, #16
100040c80: f9000c40    	str	x0, [x2, #24]
100040c84: d2800300    	mov	x0, #24
100040c88: f9001040    	str	x0, [x2, #32]
100040c8c: aa0903e1    	mov	x1, x9
100040c90: f9001441    	str	x1, [x2, #40]
100040c94: d2800001    	mov	x1, #0
100040c98: aa0103e0    	mov	x0, x1
100040c9c: 910483ff    	add	sp, sp, #288
100040ca0: 6cc127e8    	ldp	d8, d9, [sp], #16
100040ca4: 6cc12fea    	ldp	d10, d11, [sp], #16
100040ca8: 6cc137ec    	ldp	d12, d13, [sp], #16
100040cac: 6cc13fee    	ldp	d14, d15, [sp], #16
100040cb0: a8c153f3    	ldp	x19, x20, [sp], #16
100040cb4: a8c15bf5    	ldp	x21, x22, [sp], #16
100040cb8: a8c163f7    	ldp	x23, x24, [sp], #16
100040cbc: a8c16bf9    	ldp	x25, x26, [sp], #16
100040cc0: f84107fb    	ldr	x27, [sp], #16
100040cc4: a8c17bfd    	ldp	x29, x30, [sp], #16
100040cc8: d65f0fff    	retab
100040ccc: 97fff06d    	bl	0x10003ce80 <_mech_compact_generic_borrowed_product>
100040cd0: 910483ff    	add	sp, sp, #288
100040cd4: 6cc127e8    	ldp	d8, d9, [sp], #16
100040cd8: 6cc12fea    	ldp	d10, d11, [sp], #16
100040cdc: 6cc137ec    	ldp	d12, d13, [sp], #16
100040ce0: 6cc13fee    	ldp	d14, d15, [sp], #16
100040ce4: a8c153f3    	ldp	x19, x20, [sp], #16
100040ce8: a8c15bf5    	ldp	x21, x22, [sp], #16
100040cec: a8c163f7    	ldp	x23, x24, [sp], #16
100040cf0: a8c16bf9    	ldp	x25, x26, [sp], #16
100040cf4: f84107fb    	ldr	x27, [sp], #16
100040cf8: a8c17bfd    	ldp	x29, x30, [sp], #16
100040cfc: d65f0fff    	retab
100040d00: aa1b03e0    	mov	x0, x27
100040d04: aa1503e1    	mov	x1, x21
100040d08: aa1a03e2    	mov	x2, x26
100040d0c: 17fffff0    	b	0x100040ccc <_mech_compact_borrowed_f64_packet_v1+0x6cc>
100040d10: aa1a03e2    	mov	x2, x26
100040d14: aa1b03e0    	mov	x0, x27
100040d18: aa1503e1    	mov	x1, x21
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
