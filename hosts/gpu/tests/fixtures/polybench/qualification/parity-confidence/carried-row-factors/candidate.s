
/private/tmp/mech-polybench-carried-factors/all-entry/2mm/original/worker:	file format mach-o arm64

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
100040644: 3cc18031    	ldur	q17, [x1, #24]
100040648: f9401833    	ldr	x19, [x1, #48]
10004064c: f9401c22    	ldr	x2, [x1, #56]
100040650: 3cc48032    	ldur	q18, [x1, #72]
100040654: f9403034    	ldr	x20, [x1, #96]
100040658: f9403423    	ldr	x3, [x1, #104]
10004065c: 3cc78033    	ldur	q19, [x1, #120]
100040660: f9404835    	ldr	x21, [x1, #144]
100040664: f9404c24    	ldr	x4, [x1, #152]
100040668: 3cca8034    	ldur	q20, [x1, #168]
10004066c: f9406038    	ldr	x24, [x1, #192]
100040670: f9406437    	ldr	x23, [x1, #200]
100040674: aa0103fb    	mov	x27, x1
100040678: 9c003855    	ldr	q21, 0x100040d80 <_mech_compact_borrowed_f64_packet_v1+0x780>
10004067c: 6e351e31    	eor.16b	v17, v17, v21
100040680: 9c003895    	ldr	q21, 0x100040d90 <_mech_compact_borrowed_f64_packet_v1+0x790>
100040684: 6e351e52    	eor.16b	v18, v18, v21
100040688: 4eb21e31    	orr.16b	v17, v17, v18
10004068c: 9c0038b2    	ldr	q18, 0x100040da0 <_mech_compact_borrowed_f64_packet_v1+0x7a0>
100040690: 6e321e72    	eor.16b	v18, v19, v18
100040694: 4eb21e31    	orr.16b	v17, v17, v18
100040698: 9c0038d2    	ldr	q18, 0x100040db0 <_mech_compact_borrowed_f64_packet_v1+0x7b0>
10004069c: 6e321e92    	eor.16b	v18, v20, v18
1000406a0: 4eb21e31    	orr.16b	v17, v17, v18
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
1000406cc: 4e080c12    	dup.2d	v18, x0
1000406d0: 4eb21e31    	orr.16b	v17, v17, v18
1000406d4: 6eb1a630    	umaxp.4s	v16, v17, v17
1000406d8: 4e083e00    	mov.d	x0, v16[0]
1000406dc: b5003480    	cbnz	x0, 0x100040d6c <_mech_compact_borrowed_f64_packet_v1+0x76c>
1000406e0: d2803001    	mov	x1, #384
1000406e4: b0fffe22    	adrp	x2, 0x100005000 <_mech_compact_generic_borrowed_product+0x3778>
1000406e8: 9116f042    	add	x2, x2, #1468
1000406ec: aa1a03e0    	mov	x0, x26
1000406f0: d63f0040    	blr	x2
1000406f4: aa0103ea    	mov	x10, x1
1000406f8: b4003320    	cbz	x0, 0x100040d5c <_mech_compact_borrowed_f64_packet_v1+0x75c>
1000406fc: d2800102    	mov	x2, #8
100040700: 4f00e413    	movi.16b	v19, #0
100040704: 9e670314    	fmov	d20, x24
100040708: 4e080694    	dup.2d	v20, v20[0]
10004070c: 910003e3    	mov	x3, sp
100040710: 9e6702f5    	fmov	d21, x23
100040714: 4e0806b5    	dup.2d	v21, v21[0]
100040718: aa0003e4    	mov	x4, x0
10004071c: fd4002c5    	ldr	d5, [x22]
100040720: 9102c2c1    	add	x1, x22, #176
100040724: 4d408425    	ld1.d	{ v5 }[1], [x1]
100040728: d28002a6    	mov	x6, #21
10004072c: aa1303e5    	mov	x5, x19
100040730: aa1603e8    	mov	x8, x22
100040734: 4eb31e60    	mov.16b	v0, v19
100040738: 4eb31e61    	mov.16b	v1, v19
10004073c: 4eb31e62    	mov.16b	v2, v19
100040740: 4eb31e63    	mov.16b	v3, v19
100040744: 4eb31e64    	mov.16b	v4, v19
100040748: 4eb31e67    	mov.16b	v7, v19
10004074c: 4eb31e70    	mov.16b	v16, v19
100040750: 4eb31e71    	mov.16b	v17, v19
100040754: 4eb31e72    	mov.16b	v18, v19
100040758: 4eb31e77    	mov.16b	v23, v19
10004075c: 4eb31e78    	mov.16b	v24, v19
100040760: 4eb31e79    	mov.16b	v25, v19
100040764: 4eb31e7a    	mov.16b	v26, v19
100040768: 4eb31e7b    	mov.16b	v27, v19
10004076c: 4eb31e7c    	mov.16b	v28, v19
100040770: 4eb31e7d    	mov.16b	v29, v19
100040774: 4eb31e7e    	mov.16b	v30, v19
100040778: 4eb31e7f    	mov.16b	v31, v19
10004077c: 91002107    	add	x7, x8, #8
100040780: fd400516    	ldr	d22, [x8, #8]
100040784: 9102c0e1    	add	x1, x7, #176
100040788: 4d408436    	ld1.d	{ v22 }[1], [x1]
10004078c: ad4018a8    	ldp	q8, q6, [x5]
100040790: 4fc890a9    	fmul.2d	v9, v5, v8[0]
100040794: 4e69d4e7    	fadd.2d	v7, v7, v9
100040798: 4fc898a8    	fmul.2d	v8, v5, v8[1]
10004079c: 4e68d484    	fadd.2d	v4, v4, v8
1000407a0: 4fc690a8    	fmul.2d	v8, v5, v6[0]
1000407a4: 4e68d463    	fadd.2d	v3, v3, v8
1000407a8: 4fc698a6    	fmul.2d	v6, v5, v6[1]
1000407ac: 4e66d442    	fadd.2d	v2, v2, v6
1000407b0: ad4118a8    	ldp	q8, q6, [x5, #32]
1000407b4: 4fc890a9    	fmul.2d	v9, v5, v8[0]
1000407b8: 4e69d421    	fadd.2d	v1, v1, v9
1000407bc: 4fc898a8    	fmul.2d	v8, v5, v8[1]
1000407c0: 4e68d400    	fadd.2d	v0, v0, v8
1000407c4: 4fc690a8    	fmul.2d	v8, v5, v6[0]
1000407c8: 4e68d7ff    	fadd.2d	v31, v31, v8
1000407cc: 4fc698a6    	fmul.2d	v6, v5, v6[1]
1000407d0: 4e66d7de    	fadd.2d	v30, v30, v6
1000407d4: ad4218a8    	ldp	q8, q6, [x5, #64]
1000407d8: 4fc890a9    	fmul.2d	v9, v5, v8[0]
1000407dc: 4e69d7bd    	fadd.2d	v29, v29, v9
1000407e0: 4fc898a8    	fmul.2d	v8, v5, v8[1]
1000407e4: 4e68d610    	fadd.2d	v16, v16, v8
1000407e8: 4fc690a8    	fmul.2d	v8, v5, v6[0]
1000407ec: 4e68d631    	fadd.2d	v17, v17, v8
1000407f0: 4fc698a6    	fmul.2d	v6, v5, v6[1]
1000407f4: 4e66d652    	fadd.2d	v18, v18, v6
1000407f8: ad4318a8    	ldp	q8, q6, [x5, #96]
1000407fc: 4fc890a9    	fmul.2d	v9, v5, v8[0]
100040800: 4e69d79c    	fadd.2d	v28, v28, v9
100040804: 4fc898a8    	fmul.2d	v8, v5, v8[1]
100040808: 4e68d77b    	fadd.2d	v27, v27, v8
10004080c: 4fc690a8    	fmul.2d	v8, v5, v6[0]
100040810: 4e68d75a    	fadd.2d	v26, v26, v8
100040814: 4fc698a6    	fmul.2d	v6, v5, v6[1]
100040818: 4e66d739    	fadd.2d	v25, v25, v6
10004081c: 3dc020a6    	ldr	q6, [x5, #128]
100040820: 4fc690a8    	fmul.2d	v8, v5, v6[0]
100040824: 4e68d6f7    	fadd.2d	v23, v23, v8
100040828: 4fc698a5    	fmul.2d	v5, v5, v6[1]
10004082c: 4e65d718    	fadd.2d	v24, v24, v5
100040830: d10004c6    	sub	x6, x6, #1
100040834: 910240a1    	add	x1, x5, #144
100040838: b40000a6    	cbz	x6, 0x10004084c <_mech_compact_borrowed_f64_packet_v1+0x24c>
10004083c: aa0103e5    	mov	x5, x1
100040840: aa0703e8    	mov	x8, x7
100040844: 4eb61ec5    	mov.16b	v5, v22
100040848: 17ffffcd    	b	0x10004077c <_mech_compact_borrowed_f64_packet_v1+0x17c>
10004084c: ad401828    	ldp	q8, q6, [x1]
100040850: 4fc892c5    	fmul.2d	v5, v22, v8[0]
100040854: 4e65d4e5    	fadd.2d	v5, v7, v5
100040858: 4fc89ac7    	fmul.2d	v7, v22, v8[1]
10004085c: 4e67d484    	fadd.2d	v4, v4, v7
100040860: 4fc692c7    	fmul.2d	v7, v22, v6[0]
100040864: 4e67d463    	fadd.2d	v3, v3, v7
100040868: 4fc69ac6    	fmul.2d	v6, v22, v6[1]
10004086c: 4e66d442    	fadd.2d	v2, v2, v6
100040870: ad411827    	ldp	q7, q6, [x1, #32]
100040874: 4fc792c8    	fmul.2d	v8, v22, v7[0]
100040878: 4e68d421    	fadd.2d	v1, v1, v8
10004087c: 4fc79ac7    	fmul.2d	v7, v22, v7[1]
100040880: 4e67d400    	fadd.2d	v0, v0, v7
100040884: 4fc692c7    	fmul.2d	v7, v22, v6[0]
100040888: 4e67d7ff    	fadd.2d	v31, v31, v7
10004088c: 4fc69ac6    	fmul.2d	v6, v22, v6[1]
100040890: 4e66d7de    	fadd.2d	v30, v30, v6
100040894: ad421827    	ldp	q7, q6, [x1, #64]
100040898: 4fc792c8    	fmul.2d	v8, v22, v7[0]
10004089c: 4e68d7bd    	fadd.2d	v29, v29, v8
1000408a0: 4fc79ac7    	fmul.2d	v7, v22, v7[1]
1000408a4: 4e67d610    	fadd.2d	v16, v16, v7
1000408a8: 4fc692c7    	fmul.2d	v7, v22, v6[0]
1000408ac: 4e67d631    	fadd.2d	v17, v17, v7
1000408b0: 4fc69ac6    	fmul.2d	v6, v22, v6[1]
1000408b4: 4e66d652    	fadd.2d	v18, v18, v6
1000408b8: ad431827    	ldp	q7, q6, [x1, #96]
1000408bc: 4fc792cf    	fmul.2d	v15, v22, v7[0]
1000408c0: 4e6fd79c    	fadd.2d	v28, v28, v15
1000408c4: 4fc79ac7    	fmul.2d	v7, v22, v7[1]
1000408c8: 4e67d77b    	fadd.2d	v27, v27, v7
1000408cc: 4fc692c7    	fmul.2d	v7, v22, v6[0]
1000408d0: 4e67d75a    	fadd.2d	v26, v26, v7
1000408d4: 4fc69ac6    	fmul.2d	v6, v22, v6[1]
1000408d8: 4e66d739    	fadd.2d	v25, v25, v6
1000408dc: 3dc044a6    	ldr	q6, [x5, #272]
1000408e0: 4fc692c7    	fmul.2d	v7, v22, v6[0]
1000408e4: 4e67d6f7    	fadd.2d	v23, v23, v7
1000408e8: 4fc69ad6    	fmul.2d	v22, v22, v6[1]
1000408ec: 4e76d716    	fadd.2d	v22, v24, v22
1000408f0: 6e65de98    	fmul.2d	v24, v20, v5
1000408f4: 6e64de84    	fmul.2d	v4, v20, v4
1000408f8: ad001078    	stp	q24, q4, [x3]
1000408fc: 6e63de98    	fmul.2d	v24, v20, v3
100040900: 6e62de82    	fmul.2d	v2, v20, v2
100040904: ad010878    	stp	q24, q2, [x3, #32]
100040908: 6e61de98    	fmul.2d	v24, v20, v1
10004090c: 6e60de80    	fmul.2d	v0, v20, v0
100040910: ad020078    	stp	q24, q0, [x3, #64]
100040914: 6e7fde98    	fmul.2d	v24, v20, v31
100040918: 6e7ede9e    	fmul.2d	v30, v20, v30
10004091c: ad037878    	stp	q24, q30, [x3, #96]
100040920: 6e7dde98    	fmul.2d	v24, v20, v29
100040924: 6e70de9d    	fmul.2d	v29, v20, v16
100040928: ad047478    	stp	q24, q29, [x3, #128]
10004092c: 6e71de98    	fmul.2d	v24, v20, v17
100040930: 6e72de9d    	fmul.2d	v29, v20, v18
100040934: ad057478    	stp	q24, q29, [x3, #160]
100040938: 6e7cde98    	fmul.2d	v24, v20, v28
10004093c: 6e7bde9b    	fmul.2d	v27, v20, v27
100040940: ad066c78    	stp	q24, q27, [x3, #192]
100040944: 6e7ade98    	fmul.2d	v24, v20, v26
100040948: 6e79de99    	fmul.2d	v25, v20, v25
10004094c: ad076478    	stp	q24, q25, [x3, #224]
100040950: 6e77de97    	fmul.2d	v23, v20, v23
100040954: 6e76de98    	fmul.2d	v24, v20, v22
100040958: ad086077    	stp	q23, q24, [x3, #256]
10004095c: 3cc003e0    	ldur	q0, [sp]
100040960: ad406698    	ldp	q24, q25, [x20]
100040964: 4fd8901a    	fmul.2d	v26, v0, v24[0]
100040968: 4e7ad67e    	fadd.2d	v30, v19, v26
10004096c: 4fd89818    	fmul.2d	v24, v0, v24[1]
100040970: 4e78d669    	fadd.2d	v9, v19, v24
100040974: 4fd99018    	fmul.2d	v24, v0, v25[0]
100040978: 4e78d668    	fadd.2d	v8, v19, v24
10004097c: 4fd99818    	fmul.2d	v24, v0, v25[1]
100040980: 4e78d66a    	fadd.2d	v10, v19, v24
100040984: ad416697    	ldp	q23, q25, [x20, #32]
100040988: 4fd79018    	fmul.2d	v24, v0, v23[0]
10004098c: 4e78d678    	fadd.2d	v24, v19, v24
100040990: 4fd79817    	fmul.2d	v23, v0, v23[1]
100040994: 4e77d67b    	fadd.2d	v27, v19, v23
100040998: 4fd99017    	fmul.2d	v23, v0, v25[0]
10004099c: 4e77d67a    	fadd.2d	v26, v19, v23
1000409a0: 4fd99817    	fmul.2d	v23, v0, v25[1]
1000409a4: 4e77d67d    	fadd.2d	v29, v19, v23
1000409a8: ad425e96    	ldp	q22, q23, [x20, #64]
1000409ac: 4fd69019    	fmul.2d	v25, v0, v22[0]
1000409b0: 4e79d663    	fadd.2d	v3, v19, v25
1000409b4: 4fd69816    	fmul.2d	v22, v0, v22[1]
1000409b8: 4e76d666    	fadd.2d	v6, v19, v22
1000409bc: 4fd79016    	fmul.2d	v22, v0, v23[0]
1000409c0: 4e76d664    	fadd.2d	v4, v19, v22
1000409c4: 4fd79816    	fmul.2d	v22, v0, v23[1]
1000409c8: 4e76d667    	fadd.2d	v7, v19, v22
1000409cc: ad435a97    	ldp	q23, q22, [x20, #96]
1000409d0: 4fd79019    	fmul.2d	v25, v0, v23[0]
1000409d4: 4e79d661    	fadd.2d	v1, v19, v25
1000409d8: 4fd79817    	fmul.2d	v23, v0, v23[1]
1000409dc: 4e77d662    	fadd.2d	v2, v19, v23
1000409e0: 4fd69017    	fmul.2d	v23, v0, v22[0]
1000409e4: 4e77d665    	fadd.2d	v5, v19, v23
1000409e8: 4fd69816    	fmul.2d	v22, v0, v22[1]
1000409ec: 4e76d677    	fadd.2d	v23, v19, v22
1000409f0: ad445a99    	ldp	q25, q22, [x20, #128]
1000409f4: 4fd9901c    	fmul.2d	v28, v0, v25[0]
1000409f8: 4e7cd670    	fadd.2d	v16, v19, v28
1000409fc: 4fd99819    	fmul.2d	v25, v0, v25[1]
100040a00: 4e79d671    	fadd.2d	v17, v19, v25
100040a04: 4fd69019    	fmul.2d	v25, v0, v22[0]
100040a08: 4e79d672    	fadd.2d	v18, v19, v25
100040a0c: 4fd69816    	fmul.2d	v22, v0, v22[1]
100040a10: 4e76d676    	fadd.2d	v22, v19, v22
100040a14: ad452e9c    	ldp	q28, q11, [x20, #160]
100040a18: 4fdc9019    	fmul.2d	v25, v0, v28[0]
100040a1c: 4e79d679    	fadd.2d	v25, v19, v25
100040a20: 4fdc981c    	fmul.2d	v28, v0, v28[1]
100040a24: 4e7cd67c    	fadd.2d	v28, v19, v28
100040a28: 4fcb901f    	fmul.2d	v31, v0, v11[0]
100040a2c: 4e7fd67f    	fadd.2d	v31, v19, v31
100040a30: 4fcb9800    	fmul.2d	v0, v0, v11[1]
100040a34: 4e60d660    	fadd.2d	v0, v19, v0
100040a38: 91004069    	add	x9, x3, #16
100040a3c: 9103028b    	add	x11, x20, #192
100040a40: d280022d    	mov	x13, #17
100040a44: 3dc0012b    	ldr	q11, [x9]
100040a48: ad40316d    	ldp	q13, q12, [x11]
100040a4c: 4fcd916e    	fmul.2d	v14, v11, v13[0]
100040a50: 4e6ed7de    	fadd.2d	v30, v30, v14
100040a54: 4fcd996d    	fmul.2d	v13, v11, v13[1]
100040a58: 4e6dd529    	fadd.2d	v9, v9, v13
100040a5c: 4fcc916d    	fmul.2d	v13, v11, v12[0]
100040a60: 4e6dd508    	fadd.2d	v8, v8, v13
100040a64: 4fcc996c    	fmul.2d	v12, v11, v12[1]
100040a68: 4e6cd54a    	fadd.2d	v10, v10, v12
100040a6c: ad41316d    	ldp	q13, q12, [x11, #32]
100040a70: 4fcd916e    	fmul.2d	v14, v11, v13[0]
100040a74: 4e6ed718    	fadd.2d	v24, v24, v14
100040a78: 4fcd996d    	fmul.2d	v13, v11, v13[1]
100040a7c: 4e6dd77b    	fadd.2d	v27, v27, v13
100040a80: 4fcc916d    	fmul.2d	v13, v11, v12[0]
100040a84: 4e6dd75a    	fadd.2d	v26, v26, v13
100040a88: 4fcc996c    	fmul.2d	v12, v11, v12[1]
100040a8c: 4e6cd7bd    	fadd.2d	v29, v29, v12
100040a90: ad42316d    	ldp	q13, q12, [x11, #64]
100040a94: 4fcd916e    	fmul.2d	v14, v11, v13[0]
100040a98: 4e6ed463    	fadd.2d	v3, v3, v14
100040a9c: 4fcd996d    	fmul.2d	v13, v11, v13[1]
100040aa0: 4e6dd4c6    	fadd.2d	v6, v6, v13
100040aa4: 4fcc916d    	fmul.2d	v13, v11, v12[0]
100040aa8: 4e6dd484    	fadd.2d	v4, v4, v13
100040aac: 4fcc996c    	fmul.2d	v12, v11, v12[1]
100040ab0: 4e6cd4e7    	fadd.2d	v7, v7, v12
100040ab4: ad43316d    	ldp	q13, q12, [x11, #96]
100040ab8: 4fcd916e    	fmul.2d	v14, v11, v13[0]
100040abc: 4e6ed421    	fadd.2d	v1, v1, v14
100040ac0: 4fcd996d    	fmul.2d	v13, v11, v13[1]
100040ac4: 4e6dd442    	fadd.2d	v2, v2, v13
100040ac8: 4fcc916d    	fmul.2d	v13, v11, v12[0]
100040acc: 4e6dd4a5    	fadd.2d	v5, v5, v13
100040ad0: 4fcc996c    	fmul.2d	v12, v11, v12[1]
100040ad4: 4e6cd6f7    	fadd.2d	v23, v23, v12
100040ad8: ad44316f    	ldp	q15, q12, [x11, #128]
100040adc: 4fcf916d    	fmul.2d	v13, v11, v15[0]
100040ae0: 4e6dd610    	fadd.2d	v16, v16, v13
100040ae4: 4fcf996f    	fmul.2d	v15, v11, v15[1]
100040ae8: 4e6fd631    	fadd.2d	v17, v17, v15
100040aec: 4fcc916f    	fmul.2d	v15, v11, v12[0]
100040af0: 4e6fd652    	fadd.2d	v18, v18, v15
100040af4: 4fcc996f    	fmul.2d	v15, v11, v12[1]
100040af8: 4e6fd6d6    	fadd.2d	v22, v22, v15
100040afc: ad453d6e    	ldp	q14, q15, [x11, #160]
100040b00: 4fce916c    	fmul.2d	v12, v11, v14[0]
100040b04: 4e6cd739    	fadd.2d	v25, v25, v12
100040b08: 4fce996e    	fmul.2d	v14, v11, v14[1]
100040b0c: 4e6ed79c    	fadd.2d	v28, v28, v14
100040b10: 4fcf916e    	fmul.2d	v14, v11, v15[0]
100040b14: 4e6ed7ff    	fadd.2d	v31, v31, v14
100040b18: 4fcf996e    	fmul.2d	v14, v11, v15[1]
100040b1c: 4e6ed400    	fadd.2d	v0, v0, v14
100040b20: d10005ad    	sub	x13, x13, #1
100040b24: 91004129    	add	x9, x9, #16
100040b28: 9103016b    	add	x11, x11, #192
100040b2c: b5fff8cd    	cbnz	x13, 0x100040a44 <_mech_compact_borrowed_f64_packet_v1+0x444>
100040b30: ad402eaf    	ldp	q15, q11, [x21]
100040b34: 4ec91bcc    	uzp1.2d	v12, v30, v9
100040b38: 6e6fdeaf    	fmul.2d	v15, v21, v15
100040b3c: 4e6fd58f    	fadd.2d	v15, v12, v15
100040b40: 4eca190c    	uzp1.2d	v12, v8, v10
100040b44: 6e6bdeab    	fmul.2d	v11, v21, v11
100040b48: 4e6bd58b    	fadd.2d	v11, v12, v11
100040b4c: ad002c8f    	stp	q15, q11, [x4]
100040b50: ad462eaf    	ldp	q15, q11, [x21, #192]
100040b54: 4ec95bde    	uzp2.2d	v30, v30, v9
100040b58: 6e6fdeaf    	fmul.2d	v15, v21, v15
100040b5c: 4e6fd7de    	fadd.2d	v30, v30, v15
100040b60: 4eca590f    	uzp2.2d	v15, v8, v10
100040b64: 6e6bdea8    	fmul.2d	v8, v21, v11
100040b68: 4e68d5ef    	fadd.2d	v15, v15, v8
100040b6c: ad063c9e    	stp	q30, q15, [x4, #192]
100040b70: ad417aaf    	ldp	q15, q30, [x21, #32]
100040b74: 4edb1b08    	uzp1.2d	v8, v24, v27
100040b78: 6e6fdeaf    	fmul.2d	v15, v21, v15
100040b7c: 4e6fd50f    	fadd.2d	v15, v8, v15
100040b80: 4edd1b48    	uzp1.2d	v8, v26, v29
100040b84: 6e7edebe    	fmul.2d	v30, v21, v30
100040b88: 4e7ed51e    	fadd.2d	v30, v8, v30
100040b8c: ad01788f    	stp	q15, q30, [x4, #32]
100040b90: ad477aaf    	ldp	q15, q30, [x21, #224]
100040b94: 4edb5b18    	uzp2.2d	v24, v24, v27
100040b98: 6e6fdebb    	fmul.2d	v27, v21, v15
100040b9c: 4e7bd718    	fadd.2d	v24, v24, v27
100040ba0: 4edd5b5a    	uzp2.2d	v26, v26, v29
100040ba4: 6e7edebb    	fmul.2d	v27, v21, v30
100040ba8: 4e7bd75a    	fadd.2d	v26, v26, v27
100040bac: ad076898    	stp	q24, q26, [x4, #224]
100040bb0: ad4262ba    	ldp	q26, q24, [x21, #64]
100040bb4: 4ec6187b    	uzp1.2d	v27, v3, v6
100040bb8: 6e7adeba    	fmul.2d	v26, v21, v26
100040bbc: 4e7ad77a    	fadd.2d	v26, v27, v26
100040bc0: 4ec7189b    	uzp1.2d	v27, v4, v7
100040bc4: 6e78deb8    	fmul.2d	v24, v21, v24
100040bc8: 4e78d778    	fadd.2d	v24, v27, v24
100040bcc: ad02609a    	stp	q26, q24, [x4, #64]
100040bd0: ad4862ba    	ldp	q26, q24, [x21, #256]
100040bd4: 4ec6587b    	uzp2.2d	v27, v3, v6
100040bd8: 6e7adeba    	fmul.2d	v26, v21, v26
100040bdc: 4e7ad77a    	fadd.2d	v26, v27, v26
100040be0: 4ec7589b    	uzp2.2d	v27, v4, v7
100040be4: 6e78deb8    	fmul.2d	v24, v21, v24
100040be8: 4e78d778    	fadd.2d	v24, v27, v24
100040bec: ad08609a    	stp	q26, q24, [x4, #256]
100040bf0: ad4362ba    	ldp	q26, q24, [x21, #96]
100040bf4: 4ec2183b    	uzp1.2d	v27, v1, v2
100040bf8: 6e7adeba    	fmul.2d	v26, v21, v26
100040bfc: 4e7ad77a    	fadd.2d	v26, v27, v26
100040c00: 4ed718bb    	uzp1.2d	v27, v5, v23
100040c04: 6e78deb8    	fmul.2d	v24, v21, v24
100040c08: 4e78d778    	fadd.2d	v24, v27, v24
100040c0c: ad03609a    	stp	q26, q24, [x4, #96]
100040c10: ad4962ba    	ldp	q26, q24, [x21, #288]
100040c14: 4ec2583b    	uzp2.2d	v27, v1, v2
100040c18: 6e7adeba    	fmul.2d	v26, v21, v26
100040c1c: 4e7ad77a    	fadd.2d	v26, v27, v26
100040c20: 4ed758b7    	uzp2.2d	v23, v5, v23
100040c24: 6e78deb8    	fmul.2d	v24, v21, v24
100040c28: 4e78d6f7    	fadd.2d	v23, v23, v24
100040c2c: ad095c9a    	stp	q26, q23, [x4, #288]
100040c30: ad445eb8    	ldp	q24, q23, [x21, #128]
100040c34: 4ed11a1a    	uzp1.2d	v26, v16, v17
100040c38: 6e78deb8    	fmul.2d	v24, v21, v24
100040c3c: 4e78d758    	fadd.2d	v24, v26, v24
100040c40: 4ed61a5a    	uzp1.2d	v26, v18, v22
100040c44: 6e77deb7    	fmul.2d	v23, v21, v23
100040c48: 4e77d757    	fadd.2d	v23, v26, v23
100040c4c: ad045c98    	stp	q24, q23, [x4, #128]
100040c50: ad4a5eb8    	ldp	q24, q23, [x21, #320]
100040c54: 4ed15a10    	uzp2.2d	v16, v16, v17
100040c58: 6e78deb1    	fmul.2d	v17, v21, v24
100040c5c: 4e71d610    	fadd.2d	v16, v16, v17
100040c60: 4ed65a51    	uzp2.2d	v17, v18, v22
100040c64: 6e77deb2    	fmul.2d	v18, v21, v23
100040c68: 4e72d631    	fadd.2d	v17, v17, v18
100040c6c: ad0a4490    	stp	q16, q17, [x4, #320]
100040c70: ad4542b1    	ldp	q17, q16, [x21, #160]
100040c74: 4edc1b32    	uzp1.2d	v18, v25, v28
100040c78: 6e71deb1    	fmul.2d	v17, v21, v17
100040c7c: 4e71d651    	fadd.2d	v17, v18, v17
100040c80: 4ec01bf2    	uzp1.2d	v18, v31, v0
100040c84: 6e70deb0    	fmul.2d	v16, v21, v16
100040c88: 4e70d650    	fadd.2d	v16, v18, v16
100040c8c: ad054091    	stp	q17, q16, [x4, #160]
100040c90: ad4b42b1    	ldp	q17, q16, [x21, #352]
100040c94: 4edc5b32    	uzp2.2d	v18, v25, v28
100040c98: 6e71deb1    	fmul.2d	v17, v21, v17
100040c9c: 4e71d651    	fadd.2d	v17, v18, v17
100040ca0: 4ec05bf2    	uzp2.2d	v18, v31, v0
100040ca4: 6e70deb0    	fmul.2d	v16, v21, v16
100040ca8: 4e70d650    	fadd.2d	v16, v18, v16
100040cac: ad0b4091    	stp	q17, q16, [x4, #352]
100040cb0: d1000442    	sub	x2, x2, #1
100040cb4: 910582d6    	add	x22, x22, #352
100040cb8: 91060084    	add	x4, x4, #384
100040cbc: 910602b5    	add	x21, x21, #384
100040cc0: b5ffd2e2    	cbnz	x2, 0x10004071c <_mech_compact_borrowed_f64_packet_v1+0x11c>
100040cc4: aa1903e2    	mov	x2, x25
100040cc8: f9000040    	str	x0, [x2]
100040ccc: d2803000    	mov	x0, #384
100040cd0: f9000440    	str	x0, [x2, #8]
100040cd4: f9000840    	str	x0, [x2, #16]
100040cd8: d2800200    	mov	x0, #16
100040cdc: f9000c40    	str	x0, [x2, #24]
100040ce0: d2800300    	mov	x0, #24
100040ce4: f9001040    	str	x0, [x2, #32]
100040ce8: aa0a03e1    	mov	x1, x10
100040cec: f9001441    	str	x1, [x2, #40]
100040cf0: d2800001    	mov	x1, #0
100040cf4: aa0103e0    	mov	x0, x1
100040cf8: 910483ff    	add	sp, sp, #288
100040cfc: 6cc127e8    	ldp	d8, d9, [sp], #16
100040d00: 6cc12fea    	ldp	d10, d11, [sp], #16
100040d04: 6cc137ec    	ldp	d12, d13, [sp], #16
100040d08: 6cc13fee    	ldp	d14, d15, [sp], #16
100040d0c: a8c153f3    	ldp	x19, x20, [sp], #16
100040d10: a8c15bf5    	ldp	x21, x22, [sp], #16
100040d14: a8c163f7    	ldp	x23, x24, [sp], #16
100040d18: a8c16bf9    	ldp	x25, x26, [sp], #16
100040d1c: f84107fb    	ldr	x27, [sp], #16
100040d20: a8c17bfd    	ldp	x29, x30, [sp], #16
100040d24: d65f0fff    	retab
100040d28: 97fff056    	bl	0x10003ce80 <_mech_compact_generic_borrowed_product>
100040d2c: 910483ff    	add	sp, sp, #288
100040d30: 6cc127e8    	ldp	d8, d9, [sp], #16
100040d34: 6cc12fea    	ldp	d10, d11, [sp], #16
100040d38: 6cc137ec    	ldp	d12, d13, [sp], #16
100040d3c: 6cc13fee    	ldp	d14, d15, [sp], #16
100040d40: a8c153f3    	ldp	x19, x20, [sp], #16
100040d44: a8c15bf5    	ldp	x21, x22, [sp], #16
100040d48: a8c163f7    	ldp	x23, x24, [sp], #16
100040d4c: a8c16bf9    	ldp	x25, x26, [sp], #16
100040d50: f84107fb    	ldr	x27, [sp], #16
100040d54: a8c17bfd    	ldp	x29, x30, [sp], #16
100040d58: d65f0fff    	retab
100040d5c: aa1a03e0    	mov	x0, x26
100040d60: aa1b03e1    	mov	x1, x27
100040d64: aa1903e2    	mov	x2, x25
100040d68: 17fffff0    	b	0x100040d28 <_mech_compact_borrowed_f64_packet_v1+0x728>
100040d6c: aa1903e2    	mov	x2, x25
100040d70: aa1a03e0    	mov	x0, x26
100040d74: aa1b03e1    	mov	x1, x27
100040d78: 17ffffec    	b	0x100040d28 <_mech_compact_borrowed_f64_packet_v1+0x728>
100040d7c: 00000000    	udf	#0
100040d80: 00000010    	udf	#16
100040d84: 00000000    	udf	#0
100040d88: 00000016    	udf	#22
100040d8c: 00000000    	udf	#0
100040d90: 00000016    	udf	#22
100040d94: 00000000    	udf	#0
100040d98: 00000012    	udf	#18
100040d9c: 00000000    	udf	#0
100040da0: 00000012    	udf	#18
100040da4: 00000000    	udf	#0
100040da8: 00000018    	udf	#24
100040dac: 00000000    	udf	#0
100040db0: 00000010    	udf	#16
100040db4: 00000000    	udf	#0
100040db8: 00000018    	udf	#24
100040dbc: 00000000    	udf	#0
