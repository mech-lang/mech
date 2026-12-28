
/private/tmp/mech-polybench-packed-consumer/all-entry/2mm/original/worker:	file format mach-o arm64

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
100040678: 9c0038d5    	ldr	q21, 0x100040d90 <_mech_compact_borrowed_f64_packet_v1+0x790>
10004067c: 6e351e31    	eor.16b	v17, v17, v21
100040680: 9c003915    	ldr	q21, 0x100040da0 <_mech_compact_borrowed_f64_packet_v1+0x7a0>
100040684: 6e351e52    	eor.16b	v18, v18, v21
100040688: 4eb21e31    	orr.16b	v17, v17, v18
10004068c: 9c003932    	ldr	q18, 0x100040db0 <_mech_compact_borrowed_f64_packet_v1+0x7b0>
100040690: 6e321e72    	eor.16b	v18, v19, v18
100040694: 4eb21e31    	orr.16b	v17, v17, v18
100040698: 9c003952    	ldr	q18, 0x100040dc0 <_mech_compact_borrowed_f64_packet_v1+0x7c0>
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
1000406dc: b50034c0    	cbnz	x0, 0x100040d74 <_mech_compact_borrowed_f64_packet_v1+0x774>
1000406e0: d2803001    	mov	x1, #384
1000406e4: b0fffe22    	adrp	x2, 0x100005000 <_mech_compact_generic_borrowed_product+0x3778>
1000406e8: 9116f042    	add	x2, x2, #1468
1000406ec: aa1a03e0    	mov	x0, x26
1000406f0: d63f0040    	blr	x2
1000406f4: aa0103e8    	mov	x8, x1
1000406f8: b4003360    	cbz	x0, 0x100040d64 <_mech_compact_borrowed_f64_packet_v1+0x764>
1000406fc: d2800102    	mov	x2, #8
100040700: 4f00e413    	movi.16b	v19, #0
100040704: 9e670314    	fmov	d20, x24
100040708: 4e080694    	dup.2d	v20, v20[0]
10004070c: 910003e3    	mov	x3, sp
100040710: 9e6702f5    	fmov	d21, x23
100040714: 4e0806b5    	dup.2d	v21, v21[0]
100040718: aa0003e4    	mov	x4, x0
10004071c: fd4002db    	ldr	d27, [x22]
100040720: 9102c2c1    	add	x1, x22, #176
100040724: 4d40843b    	ld1.d	{ v27 }[1], [x1]
100040728: ad405a77    	ldp	q23, q22, [x19]
10004072c: 4fd79378    	fmul.2d	v24, v27, v23[0]
100040730: 4e78d666    	fadd.2d	v6, v19, v24
100040734: 4fd79b77    	fmul.2d	v23, v27, v23[1]
100040738: 4e77d671    	fadd.2d	v17, v19, v23
10004073c: 4fd69377    	fmul.2d	v23, v27, v22[0]
100040740: 4e77d670    	fadd.2d	v16, v19, v23
100040744: 4fd69b76    	fmul.2d	v22, v27, v22[1]
100040748: 4e76d672    	fadd.2d	v18, v19, v22
10004074c: ad416277    	ldp	q23, q24, [x19, #32]
100040750: 4fd79376    	fmul.2d	v22, v27, v23[0]
100040754: 4e76d676    	fadd.2d	v22, v19, v22
100040758: 4fd79b77    	fmul.2d	v23, v27, v23[1]
10004075c: 4e77d677    	fadd.2d	v23, v19, v23
100040760: 4fd89379    	fmul.2d	v25, v27, v24[0]
100040764: 4e79d679    	fadd.2d	v25, v19, v25
100040768: 4fd89b78    	fmul.2d	v24, v27, v24[1]
10004076c: 4e78d67c    	fadd.2d	v28, v19, v24
100040770: ad42627a    	ldp	q26, q24, [x19, #64]
100040774: 4fda937d    	fmul.2d	v29, v27, v26[0]
100040778: 4e7dd660    	fadd.2d	v0, v19, v29
10004077c: 4fda9b7a    	fmul.2d	v26, v27, v26[1]
100040780: 4e7ad662    	fadd.2d	v2, v19, v26
100040784: 4fd8937a    	fmul.2d	v26, v27, v24[0]
100040788: 4e7ad661    	fadd.2d	v1, v19, v26
10004078c: 4fd89b78    	fmul.2d	v24, v27, v24[1]
100040790: 4e78d663    	fadd.2d	v3, v19, v24
100040794: ad43627a    	ldp	q26, q24, [x19, #96]
100040798: 4fda937d    	fmul.2d	v29, v27, v26[0]
10004079c: 4e7dd664    	fadd.2d	v4, v19, v29
1000407a0: 4fda9b7a    	fmul.2d	v26, v27, v26[1]
1000407a4: 4e7ad667    	fadd.2d	v7, v19, v26
1000407a8: 4fd8937a    	fmul.2d	v26, v27, v24[0]
1000407ac: 4e7ad665    	fadd.2d	v5, v19, v26
1000407b0: 4fd89b78    	fmul.2d	v24, v27, v24[1]
1000407b4: 4e78d678    	fadd.2d	v24, v19, v24
1000407b8: 3dc0227d    	ldr	q29, [x19, #128]
1000407bc: 4fdd937a    	fmul.2d	v26, v27, v29[0]
1000407c0: 4e7ad67a    	fadd.2d	v26, v19, v26
1000407c4: 4fdd9b7b    	fmul.2d	v27, v27, v29[1]
1000407c8: 4e7bd67b    	fadd.2d	v27, v19, v27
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
10004080c: 4fdf93af    	fmul.2d	v15, v29, v31[0]
100040810: 4e6fd6d6    	fadd.2d	v22, v22, v15
100040814: 4fdf9bbf    	fmul.2d	v31, v29, v31[1]
100040818: 4e7fd6f7    	fadd.2d	v23, v23, v31
10004081c: 4fde93bf    	fmul.2d	v31, v29, v30[0]
100040820: 4e7fd739    	fadd.2d	v25, v25, v31
100040824: 4fde9bbe    	fmul.2d	v30, v29, v30[1]
100040828: 4e7ed79c    	fadd.2d	v28, v28, v30
10004082c: ad4278df    	ldp	q31, q30, [x6, #64]
100040830: 4fdf93ae    	fmul.2d	v14, v29, v31[0]
100040834: 4e6ed400    	fadd.2d	v0, v0, v14
100040838: 4fdf9bbf    	fmul.2d	v31, v29, v31[1]
10004083c: 4e7fd442    	fadd.2d	v2, v2, v31
100040840: 4fde93bf    	fmul.2d	v31, v29, v30[0]
100040844: 4e7fd421    	fadd.2d	v1, v1, v31
100040848: 4fde9bbe    	fmul.2d	v30, v29, v30[1]
10004084c: 4e7ed463    	fadd.2d	v3, v3, v30
100040850: ad4378df    	ldp	q31, q30, [x6, #96]
100040854: 4fdf93ad    	fmul.2d	v13, v29, v31[0]
100040858: 4e6dd484    	fadd.2d	v4, v4, v13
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
100040898: 6e66de9d    	fmul.2d	v29, v20, v6
10004089c: 6e71de91    	fmul.2d	v17, v20, v17
1000408a0: ad00447d    	stp	q29, q17, [x3]
1000408a4: 6e70de90    	fmul.2d	v16, v20, v16
1000408a8: 6e72de91    	fmul.2d	v17, v20, v18
1000408ac: ad014470    	stp	q16, q17, [x3, #32]
1000408b0: 6e76de91    	fmul.2d	v17, v20, v22
1000408b4: 6e77de92    	fmul.2d	v18, v20, v23
1000408b8: ad024871    	stp	q17, q18, [x3, #64]
1000408bc: 6e79de92    	fmul.2d	v18, v20, v25
1000408c0: 6e7cde96    	fmul.2d	v22, v20, v28
1000408c4: ad035872    	stp	q18, q22, [x3, #96]
1000408c8: 6e60de96    	fmul.2d	v22, v20, v0
1000408cc: 6e62de97    	fmul.2d	v23, v20, v2
1000408d0: ad045c76    	stp	q22, q23, [x3, #128]
1000408d4: 6e61de96    	fmul.2d	v22, v20, v1
1000408d8: 6e63de97    	fmul.2d	v23, v20, v3
1000408dc: ad055c76    	stp	q22, q23, [x3, #160]
1000408e0: 6e64de96    	fmul.2d	v22, v20, v4
1000408e4: 6e67de97    	fmul.2d	v23, v20, v7
1000408e8: ad065c76    	stp	q22, q23, [x3, #192]
1000408ec: 6e65de96    	fmul.2d	v22, v20, v5
1000408f0: 6e78de97    	fmul.2d	v23, v20, v24
1000408f4: ad075c76    	stp	q22, q23, [x3, #224]
1000408f8: 6e7ade97    	fmul.2d	v23, v20, v26
1000408fc: 6e7bde98    	fmul.2d	v24, v20, v27
100040900: ad086077    	stp	q23, q24, [x3, #256]
100040904: d2800125    	mov	x5, #9
100040908: aa1403e6    	mov	x6, x20
10004090c: aa0303e7    	mov	x7, x3
100040910: 4eb31e60    	mov.16b	v0, v19
100040914: 4eb31e61    	mov.16b	v1, v19
100040918: 4eb31e62    	mov.16b	v2, v19
10004091c: 4eb31e63    	mov.16b	v3, v19
100040920: 4eb31e64    	mov.16b	v4, v19
100040924: 4eb31e65    	mov.16b	v5, v19
100040928: 4eb31e66    	mov.16b	v6, v19
10004092c: 4eb31e67    	mov.16b	v7, v19
100040930: 4eb31e68    	mov.16b	v8, v19
100040934: 4eb31e69    	mov.16b	v9, v19
100040938: 4eb31e6a    	mov.16b	v10, v19
10004093c: 4eb31e6b    	mov.16b	v11, v19
100040940: 4eb31e70    	mov.16b	v16, v19
100040944: 4eb31e71    	mov.16b	v17, v19
100040948: 4eb31e72    	mov.16b	v18, v19
10004094c: 4eb31e76    	mov.16b	v22, v19
100040950: 4eb31e77    	mov.16b	v23, v19
100040954: 4eb31e78    	mov.16b	v24, v19
100040958: 4eb31e79    	mov.16b	v25, v19
10004095c: 4eb31e7b    	mov.16b	v27, v19
100040960: 4eb31e7c    	mov.16b	v28, v19
100040964: 4eb31e7d    	mov.16b	v29, v19
100040968: 4eb31e7e    	mov.16b	v30, v19
10004096c: 4eb31e7f    	mov.16b	v31, v19
100040970: ad4068ec    	ldp	q12, q26, [x7]
100040974: ad4034ce    	ldp	q14, q13, [x6]
100040978: 4fce918f    	fmul.2d	v15, v12, v14[0]
10004097c: 4e6fd56b    	fadd.2d	v11, v11, v15
100040980: 4fce998e    	fmul.2d	v14, v12, v14[1]
100040984: 4e6ed54a    	fadd.2d	v10, v10, v14
100040988: 4fcd918e    	fmul.2d	v14, v12, v13[0]
10004098c: 4e6ed529    	fadd.2d	v9, v9, v14
100040990: 4fcd998d    	fmul.2d	v13, v12, v13[1]
100040994: 4e6dd508    	fadd.2d	v8, v8, v13
100040998: ad4134ce    	ldp	q14, q13, [x6, #32]
10004099c: 4fce918f    	fmul.2d	v15, v12, v14[0]
1000409a0: 4e6fd77b    	fadd.2d	v27, v27, v15
1000409a4: 4fce998e    	fmul.2d	v14, v12, v14[1]
1000409a8: 4e6ed79c    	fadd.2d	v28, v28, v14
1000409ac: 4fcd918e    	fmul.2d	v14, v12, v13[0]
1000409b0: 4e6ed7bd    	fadd.2d	v29, v29, v14
1000409b4: 4fcd998d    	fmul.2d	v13, v12, v13[1]
1000409b8: 4e6dd7de    	fadd.2d	v30, v30, v13
1000409bc: ad4234ce    	ldp	q14, q13, [x6, #64]
1000409c0: 4fce918f    	fmul.2d	v15, v12, v14[0]
1000409c4: 4e6fd7ff    	fadd.2d	v31, v31, v15
1000409c8: 4fce998e    	fmul.2d	v14, v12, v14[1]
1000409cc: 4e6ed739    	fadd.2d	v25, v25, v14
1000409d0: 4fcd918e    	fmul.2d	v14, v12, v13[0]
1000409d4: 4e6ed718    	fadd.2d	v24, v24, v14
1000409d8: 4fcd998d    	fmul.2d	v13, v12, v13[1]
1000409dc: 4e6dd6f7    	fadd.2d	v23, v23, v13
1000409e0: ad4334ce    	ldp	q14, q13, [x6, #96]
1000409e4: 4fce918f    	fmul.2d	v15, v12, v14[0]
1000409e8: 4e6fd6d6    	fadd.2d	v22, v22, v15
1000409ec: 4fce998e    	fmul.2d	v14, v12, v14[1]
1000409f0: 4e6ed652    	fadd.2d	v18, v18, v14
1000409f4: 4fcd918e    	fmul.2d	v14, v12, v13[0]
1000409f8: 4e6ed631    	fadd.2d	v17, v17, v14
1000409fc: 4fcd998d    	fmul.2d	v13, v12, v13[1]
100040a00: 4e6dd610    	fadd.2d	v16, v16, v13
100040a04: ad4434ce    	ldp	q14, q13, [x6, #128]
100040a08: 4fce918f    	fmul.2d	v15, v12, v14[0]
100040a0c: 4e6fd4e7    	fadd.2d	v7, v7, v15
100040a10: 4fce998e    	fmul.2d	v14, v12, v14[1]
100040a14: 4e6ed4c6    	fadd.2d	v6, v6, v14
100040a18: 4fcd918e    	fmul.2d	v14, v12, v13[0]
100040a1c: 4e6ed4a5    	fadd.2d	v5, v5, v14
100040a20: 4fcd998d    	fmul.2d	v13, v12, v13[1]
100040a24: 4e6dd484    	fadd.2d	v4, v4, v13
100040a28: ad4534ce    	ldp	q14, q13, [x6, #160]
100040a2c: 4fce918f    	fmul.2d	v15, v12, v14[0]
100040a30: 4e6fd463    	fadd.2d	v3, v3, v15
100040a34: 4fce998e    	fmul.2d	v14, v12, v14[1]
100040a38: 4e6ed442    	fadd.2d	v2, v2, v14
100040a3c: 4fcd918e    	fmul.2d	v14, v12, v13[0]
100040a40: 4e6ed421    	fadd.2d	v1, v1, v14
100040a44: 4fcd998c    	fmul.2d	v12, v12, v13[1]
100040a48: 4e6cd400    	fadd.2d	v0, v0, v12
100040a4c: 910300c1    	add	x1, x6, #192
100040a50: ad40302d    	ldp	q13, q12, [x1]
100040a54: 4fcd934e    	fmul.2d	v14, v26, v13[0]
100040a58: 4e6ed56b    	fadd.2d	v11, v11, v14
100040a5c: 4fcd9b4d    	fmul.2d	v13, v26, v13[1]
100040a60: 4e6dd54a    	fadd.2d	v10, v10, v13
100040a64: 4fcc934d    	fmul.2d	v13, v26, v12[0]
100040a68: 4e6dd529    	fadd.2d	v9, v9, v13
100040a6c: 4fcc9b4c    	fmul.2d	v12, v26, v12[1]
100040a70: 4e6cd508    	fadd.2d	v8, v8, v12
100040a74: ad41302d    	ldp	q13, q12, [x1, #32]
100040a78: 4fcd934e    	fmul.2d	v14, v26, v13[0]
100040a7c: 4e6ed77b    	fadd.2d	v27, v27, v14
100040a80: 4fcd9b4d    	fmul.2d	v13, v26, v13[1]
100040a84: 4e6dd79c    	fadd.2d	v28, v28, v13
100040a88: 4fcc934d    	fmul.2d	v13, v26, v12[0]
100040a8c: 4e6dd7bd    	fadd.2d	v29, v29, v13
100040a90: 4fcc9b4c    	fmul.2d	v12, v26, v12[1]
100040a94: 4e6cd7de    	fadd.2d	v30, v30, v12
100040a98: ad42302d    	ldp	q13, q12, [x1, #64]
100040a9c: 4fcd934e    	fmul.2d	v14, v26, v13[0]
100040aa0: 4e6ed7ff    	fadd.2d	v31, v31, v14
100040aa4: 4fcd9b4d    	fmul.2d	v13, v26, v13[1]
100040aa8: 4e6dd739    	fadd.2d	v25, v25, v13
100040aac: 4fcc934d    	fmul.2d	v13, v26, v12[0]
100040ab0: 4e6dd718    	fadd.2d	v24, v24, v13
100040ab4: 4fcc9b4c    	fmul.2d	v12, v26, v12[1]
100040ab8: 4e6cd6f7    	fadd.2d	v23, v23, v12
100040abc: ad43302f    	ldp	q15, q12, [x1, #96]
100040ac0: 4fcf934d    	fmul.2d	v13, v26, v15[0]
100040ac4: 4e6dd6d6    	fadd.2d	v22, v22, v13
100040ac8: 4fcf9b4f    	fmul.2d	v15, v26, v15[1]
100040acc: 4e6fd652    	fadd.2d	v18, v18, v15
100040ad0: 4fcc934f    	fmul.2d	v15, v26, v12[0]
100040ad4: 4e6fd631    	fadd.2d	v17, v17, v15
100040ad8: 4fcc9b4f    	fmul.2d	v15, v26, v12[1]
100040adc: 4e6fd610    	fadd.2d	v16, v16, v15
100040ae0: ad443c2e    	ldp	q14, q15, [x1, #128]
100040ae4: 4fce934c    	fmul.2d	v12, v26, v14[0]
100040ae8: 4e6cd4e7    	fadd.2d	v7, v7, v12
100040aec: 4fce9b4e    	fmul.2d	v14, v26, v14[1]
100040af0: 4e6ed4c6    	fadd.2d	v6, v6, v14
100040af4: 4fcf934e    	fmul.2d	v14, v26, v15[0]
100040af8: 4e6ed4a5    	fadd.2d	v5, v5, v14
100040afc: 4fcf9b4e    	fmul.2d	v14, v26, v15[1]
100040b00: 4e6ed484    	fadd.2d	v4, v4, v14
100040b04: ad45382d    	ldp	q13, q14, [x1, #160]
100040b08: 4fcd934f    	fmul.2d	v15, v26, v13[0]
100040b0c: 4e6fd463    	fadd.2d	v3, v3, v15
100040b10: 4fcd9b4d    	fmul.2d	v13, v26, v13[1]
100040b14: 4e6dd442    	fadd.2d	v2, v2, v13
100040b18: 4fce934d    	fmul.2d	v13, v26, v14[0]
100040b1c: 4e6dd421    	fadd.2d	v1, v1, v13
100040b20: 4fce9b5a    	fmul.2d	v26, v26, v14[1]
100040b24: 4e7ad400    	fadd.2d	v0, v0, v26
100040b28: d10004a5    	sub	x5, x5, #1
100040b2c: 910080e7    	add	x7, x7, #32
100040b30: 910600c6    	add	x6, x6, #384
100040b34: b5fff1e5    	cbnz	x5, 0x100040970 <_mech_compact_borrowed_f64_packet_v1+0x370>
100040b38: ad406aae    	ldp	q14, q26, [x21]
100040b3c: 4eca196f    	uzp1.2d	v15, v11, v10
100040b40: 6e6edeae    	fmul.2d	v14, v21, v14
100040b44: 4e6ed5ee    	fadd.2d	v14, v15, v14
100040b48: 4ec8192f    	uzp1.2d	v15, v9, v8
100040b4c: 6e7adeba    	fmul.2d	v26, v21, v26
100040b50: 4e7ad5fa    	fadd.2d	v26, v15, v26
100040b54: ad00688e    	stp	q14, q26, [x4]
100040b58: ad466aae    	ldp	q14, q26, [x21, #192]
100040b5c: 4eca596f    	uzp2.2d	v15, v11, v10
100040b60: 6e6edeae    	fmul.2d	v14, v21, v14
100040b64: 4e6ed5ee    	fadd.2d	v14, v15, v14
100040b68: 4ec8592f    	uzp2.2d	v15, v9, v8
100040b6c: 6e7adeba    	fmul.2d	v26, v21, v26
100040b70: 4e7ad5fa    	fadd.2d	v26, v15, v26
100040b74: ad06688e    	stp	q14, q26, [x4, #192]
100040b78: ad416aae    	ldp	q14, q26, [x21, #32]
100040b7c: 4edc1b6f    	uzp1.2d	v15, v27, v28
100040b80: 6e6edeae    	fmul.2d	v14, v21, v14
100040b84: 4e6ed5ee    	fadd.2d	v14, v15, v14
100040b88: 4ede1baf    	uzp1.2d	v15, v29, v30
100040b8c: 6e7adeba    	fmul.2d	v26, v21, v26
100040b90: 4e7ad5fa    	fadd.2d	v26, v15, v26
100040b94: ad01688e    	stp	q14, q26, [x4, #32]
100040b98: ad476aae    	ldp	q14, q26, [x21, #224]
100040b9c: 4edc5b7b    	uzp2.2d	v27, v27, v28
100040ba0: 6e6edebc    	fmul.2d	v28, v21, v14
100040ba4: 4e7cd77b    	fadd.2d	v27, v27, v28
100040ba8: 4ede5bbc    	uzp2.2d	v28, v29, v30
100040bac: 6e7adeba    	fmul.2d	v26, v21, v26
100040bb0: 4e7ad79a    	fadd.2d	v26, v28, v26
100040bb4: ad07689b    	stp	q27, q26, [x4, #224]
100040bb8: ad426abb    	ldp	q27, q26, [x21, #64]
100040bbc: 4ed91bfc    	uzp1.2d	v28, v31, v25
100040bc0: 6e7bdebb    	fmul.2d	v27, v21, v27
100040bc4: 4e7bd79b    	fadd.2d	v27, v28, v27
100040bc8: 4ed71b1c    	uzp1.2d	v28, v24, v23
100040bcc: 6e7adeba    	fmul.2d	v26, v21, v26
100040bd0: 4e7ad79a    	fadd.2d	v26, v28, v26
100040bd4: ad02689b    	stp	q27, q26, [x4, #64]
100040bd8: ad486abb    	ldp	q27, q26, [x21, #256]
100040bdc: 4ed95bf9    	uzp2.2d	v25, v31, v25
100040be0: 6e7bdebb    	fmul.2d	v27, v21, v27
100040be4: 4e7bd739    	fadd.2d	v25, v25, v27
100040be8: 4ed75b17    	uzp2.2d	v23, v24, v23
100040bec: 6e7adeb8    	fmul.2d	v24, v21, v26
100040bf0: 4e78d6f7    	fadd.2d	v23, v23, v24
100040bf4: ad085c99    	stp	q25, q23, [x4, #256]
100040bf8: ad435eb8    	ldp	q24, q23, [x21, #96]
100040bfc: 4ed21ad9    	uzp1.2d	v25, v22, v18
100040c00: 6e78deb8    	fmul.2d	v24, v21, v24
100040c04: 4e78d738    	fadd.2d	v24, v25, v24
100040c08: 4ed01a39    	uzp1.2d	v25, v17, v16
100040c0c: 6e77deb7    	fmul.2d	v23, v21, v23
100040c10: 4e77d737    	fadd.2d	v23, v25, v23
100040c14: ad035c98    	stp	q24, q23, [x4, #96]
100040c18: ad495eb8    	ldp	q24, q23, [x21, #288]
100040c1c: 4ed25ad2    	uzp2.2d	v18, v22, v18
100040c20: 6e78deb6    	fmul.2d	v22, v21, v24
100040c24: 4e76d652    	fadd.2d	v18, v18, v22
100040c28: 4ed05a30    	uzp2.2d	v16, v17, v16
100040c2c: 6e77deb1    	fmul.2d	v17, v21, v23
100040c30: 4e71d610    	fadd.2d	v16, v16, v17
100040c34: ad094092    	stp	q18, q16, [x4, #288]
100040c38: ad4442b1    	ldp	q17, q16, [x21, #128]
100040c3c: 4ec618f2    	uzp1.2d	v18, v7, v6
100040c40: 6e71deb1    	fmul.2d	v17, v21, v17
100040c44: 4e71d651    	fadd.2d	v17, v18, v17
100040c48: 4ec418b2    	uzp1.2d	v18, v5, v4
100040c4c: 6e70deb0    	fmul.2d	v16, v21, v16
100040c50: 4e70d650    	fadd.2d	v16, v18, v16
100040c54: ad044091    	stp	q17, q16, [x4, #128]
100040c58: ad4a42b1    	ldp	q17, q16, [x21, #320]
100040c5c: 4ec658f2    	uzp2.2d	v18, v7, v6
100040c60: 6e71deb1    	fmul.2d	v17, v21, v17
100040c64: 4e71d651    	fadd.2d	v17, v18, v17
100040c68: 4ec458b2    	uzp2.2d	v18, v5, v4
100040c6c: 6e70deb0    	fmul.2d	v16, v21, v16
100040c70: 4e70d650    	fadd.2d	v16, v18, v16
100040c74: ad0a4091    	stp	q17, q16, [x4, #320]
100040c78: ad4542b1    	ldp	q17, q16, [x21, #160]
100040c7c: 4ec21872    	uzp1.2d	v18, v3, v2
100040c80: 6e71deb1    	fmul.2d	v17, v21, v17
100040c84: 4e71d651    	fadd.2d	v17, v18, v17
100040c88: 4ec01832    	uzp1.2d	v18, v1, v0
100040c8c: 6e70deb0    	fmul.2d	v16, v21, v16
100040c90: 4e70d650    	fadd.2d	v16, v18, v16
100040c94: ad054091    	stp	q17, q16, [x4, #160]
100040c98: ad4b42b1    	ldp	q17, q16, [x21, #352]
100040c9c: 4ec25872    	uzp2.2d	v18, v3, v2
100040ca0: 6e71deb1    	fmul.2d	v17, v21, v17
100040ca4: 4e71d651    	fadd.2d	v17, v18, v17
100040ca8: 4ec05832    	uzp2.2d	v18, v1, v0
100040cac: 6e70deb0    	fmul.2d	v16, v21, v16
100040cb0: 4e70d650    	fadd.2d	v16, v18, v16
100040cb4: ad0b4091    	stp	q17, q16, [x4, #352]
100040cb8: d1000442    	sub	x2, x2, #1
100040cbc: 910582d6    	add	x22, x22, #352
100040cc0: 91060084    	add	x4, x4, #384
100040cc4: 910602b5    	add	x21, x21, #384
100040cc8: b5ffd2a2    	cbnz	x2, 0x10004071c <_mech_compact_borrowed_f64_packet_v1+0x11c>
100040ccc: aa1903e2    	mov	x2, x25
100040cd0: f9000040    	str	x0, [x2]
100040cd4: d2803000    	mov	x0, #384
100040cd8: f9000440    	str	x0, [x2, #8]
100040cdc: f9000840    	str	x0, [x2, #16]
100040ce0: d2800200    	mov	x0, #16
100040ce4: f9000c40    	str	x0, [x2, #24]
100040ce8: d2800300    	mov	x0, #24
100040cec: f9001040    	str	x0, [x2, #32]
100040cf0: aa0803e1    	mov	x1, x8
100040cf4: f9001441    	str	x1, [x2, #40]
100040cf8: d2800001    	mov	x1, #0
100040cfc: aa0103e0    	mov	x0, x1
100040d00: 910483ff    	add	sp, sp, #288
100040d04: 6cc127e8    	ldp	d8, d9, [sp], #16
100040d08: 6cc12fea    	ldp	d10, d11, [sp], #16
100040d0c: 6cc137ec    	ldp	d12, d13, [sp], #16
100040d10: 6cc13fee    	ldp	d14, d15, [sp], #16
100040d14: a8c153f3    	ldp	x19, x20, [sp], #16
100040d18: a8c15bf5    	ldp	x21, x22, [sp], #16
100040d1c: a8c163f7    	ldp	x23, x24, [sp], #16
100040d20: a8c16bf9    	ldp	x25, x26, [sp], #16
100040d24: f84107fb    	ldr	x27, [sp], #16
100040d28: a8c17bfd    	ldp	x29, x30, [sp], #16
100040d2c: d65f0fff    	retab
100040d30: 97fff054    	bl	0x10003ce80 <_mech_compact_generic_borrowed_product>
100040d34: 910483ff    	add	sp, sp, #288
100040d38: 6cc127e8    	ldp	d8, d9, [sp], #16
100040d3c: 6cc12fea    	ldp	d10, d11, [sp], #16
100040d40: 6cc137ec    	ldp	d12, d13, [sp], #16
100040d44: 6cc13fee    	ldp	d14, d15, [sp], #16
100040d48: a8c153f3    	ldp	x19, x20, [sp], #16
100040d4c: a8c15bf5    	ldp	x21, x22, [sp], #16
100040d50: a8c163f7    	ldp	x23, x24, [sp], #16
100040d54: a8c16bf9    	ldp	x25, x26, [sp], #16
100040d58: f84107fb    	ldr	x27, [sp], #16
100040d5c: a8c17bfd    	ldp	x29, x30, [sp], #16
100040d60: d65f0fff    	retab
100040d64: aa1a03e0    	mov	x0, x26
100040d68: aa1b03e1    	mov	x1, x27
100040d6c: aa1903e2    	mov	x2, x25
100040d70: 17fffff0    	b	0x100040d30 <_mech_compact_borrowed_f64_packet_v1+0x730>
100040d74: aa1903e2    	mov	x2, x25
100040d78: aa1a03e0    	mov	x0, x26
100040d7c: aa1b03e1    	mov	x1, x27
100040d80: 17ffffec    	b	0x100040d30 <_mech_compact_borrowed_f64_packet_v1+0x730>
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
