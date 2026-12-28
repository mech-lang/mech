
/private/tmp/mech-polybench-adjacent-row-terms/all-entry/2mm/original/worker:	file format mach-o arm64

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
100040640: f940042f    	ldr	x15, [x1, #8]
100040644: 3cc18030    	ldur	q16, [x1, #24]
100040648: f9401833    	ldr	x19, [x1, #48]
10004064c: f9401c20    	ldr	x0, [x1, #56]
100040650: 3cc48031    	ldur	q17, [x1, #72]
100040654: f9403034    	ldr	x20, [x1, #96]
100040658: f9403422    	ldr	x2, [x1, #104]
10004065c: 3cc78032    	ldur	q18, [x1, #120]
100040660: f9404835    	ldr	x21, [x1, #144]
100040664: f9404c23    	ldr	x3, [x1, #152]
100040668: 3cca8033    	ldur	q19, [x1, #168]
10004066c: f9406038    	ldr	x24, [x1, #192]
100040670: f9406437    	ldr	x23, [x1, #200]
100040674: aa0103fb    	mov	x27, x1
100040678: 9c003754    	ldr	q20, 0x100040d60 <_mech_compact_borrowed_f64_packet_v1+0x760>
10004067c: 6e341e10    	eor.16b	v16, v16, v20
100040680: 9c003794    	ldr	q20, 0x100040d70 <_mech_compact_borrowed_f64_packet_v1+0x770>
100040684: 6e341e31    	eor.16b	v17, v17, v20
100040688: 4eb11e10    	orr.16b	v16, v16, v17
10004068c: 9c0037b1    	ldr	q17, 0x100040d80 <_mech_compact_borrowed_f64_packet_v1+0x780>
100040690: 6e311e51    	eor.16b	v17, v18, v17
100040694: 4eb11e10    	orr.16b	v16, v16, v17
100040698: 9c0037d1    	ldr	q17, 0x100040d90 <_mech_compact_borrowed_f64_packet_v1+0x790>
10004069c: 6e311e71    	eor.16b	v17, v19, v17
1000406a0: 4eb11e10    	orr.16b	v16, v16, v17
1000406a4: d2802c01    	mov	x1, #352
1000406a8: ca0101ef    	eor	x15, x15, x1
1000406ac: d2803181    	mov	x1, #396
1000406b0: ca010000    	eor	x0, x0, x1
1000406b4: aa0001ef    	orr	x15, x15, x0
1000406b8: d2803600    	mov	x0, #432
1000406bc: ca000040    	eor	x0, x2, x0
1000406c0: aa0001ef    	orr	x15, x15, x0
1000406c4: d2790460    	eor	x0, x3, #0x180
1000406c8: aa0001ef    	orr	x15, x15, x0
1000406cc: 4e080df1    	dup.2d	v17, x15
1000406d0: 4eb11e10    	orr.16b	v16, v16, v17
1000406d4: 6eb0a610    	umaxp.4s	v16, v16, v16
1000406d8: 4e083e00    	mov.d	x0, v16[0]
1000406dc: b50033a0    	cbnz	x0, 0x100040d50 <_mech_compact_borrowed_f64_packet_v1+0x750>
1000406e0: d2803001    	mov	x1, #384
1000406e4: b0fffe22    	adrp	x2, 0x100005000 <_mech_compact_generic_borrowed_product+0x3778>
1000406e8: 9116f042    	add	x2, x2, #1468
1000406ec: aa1a03e0    	mov	x0, x26
1000406f0: d63f0040    	blr	x2
1000406f4: b4003260    	cbz	x0, 0x100040d40 <_mech_compact_borrowed_f64_packet_v1+0x740>
1000406f8: d2800102    	mov	x2, #8
1000406fc: 4f00e411    	movi.16b	v17, #0
100040700: 9e670312    	fmov	d18, x24
100040704: 4e080652    	dup.2d	v18, v18[0]
100040708: 910003e3    	mov	x3, sp
10004070c: 9e6702f3    	fmov	d19, x23
100040710: 4e080673    	dup.2d	v19, v19[0]
100040714: aa0003e4    	mov	x4, x0
100040718: d2800165    	mov	x5, #11
10004071c: aa1303e6    	mov	x6, x19
100040720: aa1603e7    	mov	x7, x22
100040724: 4eb11e20    	mov.16b	v0, v17
100040728: 4eb11e23    	mov.16b	v3, v17
10004072c: 4eb11e24    	mov.16b	v4, v17
100040730: 4eb11e25    	mov.16b	v5, v17
100040734: 4eb11e26    	mov.16b	v6, v17
100040738: 4eb11e27    	mov.16b	v7, v17
10004073c: 4eb11e30    	mov.16b	v16, v17
100040740: 4eb11e35    	mov.16b	v21, v17
100040744: 4eb11e36    	mov.16b	v22, v17
100040748: 4eb11e37    	mov.16b	v23, v17
10004074c: 4eb11e38    	mov.16b	v24, v17
100040750: 4eb11e39    	mov.16b	v25, v17
100040754: 4eb11e3a    	mov.16b	v26, v17
100040758: 4eb11e3b    	mov.16b	v27, v17
10004075c: 4eb11e3c    	mov.16b	v28, v17
100040760: 4eb11e3d    	mov.16b	v29, v17
100040764: 4eb11e3e    	mov.16b	v30, v17
100040768: 4eb11e3f    	mov.16b	v31, v17
10004076c: 3dc000f4    	ldr	q20, [x7]
100040770: 3dc02ce1    	ldr	q1, [x7, #176]
100040774: 4ec11a88    	uzp1.2d	v8, v20, v1
100040778: 4ec15a94    	uzp2.2d	v20, v20, v1
10004077c: ad4024c2    	ldp	q2, q9, [x6]
100040780: 4fc29101    	fmul.2d	v1, v8, v2[0]
100040784: 4e61d461    	fadd.2d	v1, v3, v1
100040788: 4fc29902    	fmul.2d	v2, v8, v2[1]
10004078c: 4e62d482    	fadd.2d	v2, v4, v2
100040790: 4fc99103    	fmul.2d	v3, v8, v9[0]
100040794: 4e63d4a5    	fadd.2d	v5, v5, v3
100040798: 4fc99903    	fmul.2d	v3, v8, v9[1]
10004079c: 4e63d4c6    	fadd.2d	v6, v6, v3
1000407a0: ad410cc4    	ldp	q4, q3, [x6, #32]
1000407a4: 4fc49109    	fmul.2d	v9, v8, v4[0]
1000407a8: 4e69d4e7    	fadd.2d	v7, v7, v9
1000407ac: 4fc49904    	fmul.2d	v4, v8, v4[1]
1000407b0: 4e64d400    	fadd.2d	v0, v0, v4
1000407b4: 4fc39104    	fmul.2d	v4, v8, v3[0]
1000407b8: 4e64d7ff    	fadd.2d	v31, v31, v4
1000407bc: 4fc39903    	fmul.2d	v3, v8, v3[1]
1000407c0: 4e63d7de    	fadd.2d	v30, v30, v3
1000407c4: ad420cc4    	ldp	q4, q3, [x6, #64]
1000407c8: 4fc49109    	fmul.2d	v9, v8, v4[0]
1000407cc: 4e69d7bd    	fadd.2d	v29, v29, v9
1000407d0: 4fc49904    	fmul.2d	v4, v8, v4[1]
1000407d4: 4e64d79c    	fadd.2d	v28, v28, v4
1000407d8: 4fc39104    	fmul.2d	v4, v8, v3[0]
1000407dc: 4e64d77b    	fadd.2d	v27, v27, v4
1000407e0: 4fc39903    	fmul.2d	v3, v8, v3[1]
1000407e4: 4e63d75a    	fadd.2d	v26, v26, v3
1000407e8: ad430cc4    	ldp	q4, q3, [x6, #96]
1000407ec: 4fc4910f    	fmul.2d	v15, v8, v4[0]
1000407f0: 4e6fd739    	fadd.2d	v25, v25, v15
1000407f4: 4fc49904    	fmul.2d	v4, v8, v4[1]
1000407f8: 4e64d610    	fadd.2d	v16, v16, v4
1000407fc: 4fc39104    	fmul.2d	v4, v8, v3[0]
100040800: 4e64d718    	fadd.2d	v24, v24, v4
100040804: 4fc39903    	fmul.2d	v3, v8, v3[1]
100040808: 4e63d6f7    	fadd.2d	v23, v23, v3
10004080c: 3dc020c3    	ldr	q3, [x6, #128]
100040810: 4fc39104    	fmul.2d	v4, v8, v3[0]
100040814: 4e64d6d6    	fadd.2d	v22, v22, v4
100040818: 4fc39903    	fmul.2d	v3, v8, v3[1]
10004081c: 4e63d6b5    	fadd.2d	v21, v21, v3
100040820: 910240cf    	add	x15, x6, #144
100040824: ad403de4    	ldp	q4, q15, [x15]
100040828: 4fc49283    	fmul.2d	v3, v20, v4[0]
10004082c: 4e63d423    	fadd.2d	v3, v1, v3
100040830: 4fc49a81    	fmul.2d	v1, v20, v4[1]
100040834: 4e61d444    	fadd.2d	v4, v2, v1
100040838: 4fcf9281    	fmul.2d	v1, v20, v15[0]
10004083c: 4e61d4a5    	fadd.2d	v5, v5, v1
100040840: 4fcf9a81    	fmul.2d	v1, v20, v15[1]
100040844: 4e61d4c6    	fadd.2d	v6, v6, v1
100040848: ad4105e2    	ldp	q2, q1, [x15, #32]
10004084c: 4fc2928d    	fmul.2d	v13, v20, v2[0]
100040850: 4e6dd4e7    	fadd.2d	v7, v7, v13
100040854: 4fc29a82    	fmul.2d	v2, v20, v2[1]
100040858: 4e62d400    	fadd.2d	v0, v0, v2
10004085c: 4fc19282    	fmul.2d	v2, v20, v1[0]
100040860: 4e62d7ff    	fadd.2d	v31, v31, v2
100040864: 4fc19a81    	fmul.2d	v1, v20, v1[1]
100040868: 4e61d7de    	fadd.2d	v30, v30, v1
10004086c: ad4205e2    	ldp	q2, q1, [x15, #64]
100040870: 4fc2928c    	fmul.2d	v12, v20, v2[0]
100040874: 4e6cd7bd    	fadd.2d	v29, v29, v12
100040878: 4fc29a82    	fmul.2d	v2, v20, v2[1]
10004087c: 4e62d79c    	fadd.2d	v28, v28, v2
100040880: 4fc19282    	fmul.2d	v2, v20, v1[0]
100040884: 4e62d77b    	fadd.2d	v27, v27, v2
100040888: 4fc19a81    	fmul.2d	v1, v20, v1[1]
10004088c: 4e61d75a    	fadd.2d	v26, v26, v1
100040890: ad4305e2    	ldp	q2, q1, [x15, #96]
100040894: 4fc2928b    	fmul.2d	v11, v20, v2[0]
100040898: 4e6bd739    	fadd.2d	v25, v25, v11
10004089c: 4fc29a82    	fmul.2d	v2, v20, v2[1]
1000408a0: 4e62d610    	fadd.2d	v16, v16, v2
1000408a4: 4fc19282    	fmul.2d	v2, v20, v1[0]
1000408a8: 4e62d718    	fadd.2d	v24, v24, v2
1000408ac: 4fc19a81    	fmul.2d	v1, v20, v1[1]
1000408b0: 4e61d6f7    	fadd.2d	v23, v23, v1
1000408b4: 3dc044c1    	ldr	q1, [x6, #272]
1000408b8: 4fc19282    	fmul.2d	v2, v20, v1[0]
1000408bc: 4e62d6d6    	fadd.2d	v22, v22, v2
1000408c0: 4fc19a94    	fmul.2d	v20, v20, v1[1]
1000408c4: 4e74d6b5    	fadd.2d	v21, v21, v20
1000408c8: d10004a5    	sub	x5, x5, #1
1000408cc: 910040e7    	add	x7, x7, #16
1000408d0: 910480c6    	add	x6, x6, #288
1000408d4: b5fff4c5    	cbnz	x5, 0x10004076c <_mech_compact_borrowed_f64_packet_v1+0x16c>
1000408d8: 6e63de54    	fmul.2d	v20, v18, v3
1000408dc: 6e64de41    	fmul.2d	v1, v18, v4
1000408e0: ad000474    	stp	q20, q1, [x3]
1000408e4: 6e65de54    	fmul.2d	v20, v18, v5
1000408e8: 6e66de41    	fmul.2d	v1, v18, v6
1000408ec: ad010474    	stp	q20, q1, [x3, #32]
1000408f0: 6e67de54    	fmul.2d	v20, v18, v7
1000408f4: 6e60de40    	fmul.2d	v0, v18, v0
1000408f8: ad020074    	stp	q20, q0, [x3, #64]
1000408fc: 6e7fde54    	fmul.2d	v20, v18, v31
100040900: 6e7ede5e    	fmul.2d	v30, v18, v30
100040904: ad037874    	stp	q20, q30, [x3, #96]
100040908: 6e7dde54    	fmul.2d	v20, v18, v29
10004090c: 6e7cde5c    	fmul.2d	v28, v18, v28
100040910: ad047074    	stp	q20, q28, [x3, #128]
100040914: 6e7bde54    	fmul.2d	v20, v18, v27
100040918: 6e7ade5a    	fmul.2d	v26, v18, v26
10004091c: ad056874    	stp	q20, q26, [x3, #160]
100040920: 6e79de54    	fmul.2d	v20, v18, v25
100040924: 6e70de59    	fmul.2d	v25, v18, v16
100040928: ad066474    	stp	q20, q25, [x3, #192]
10004092c: 6e78de54    	fmul.2d	v20, v18, v24
100040930: 6e77de57    	fmul.2d	v23, v18, v23
100040934: ad075c74    	stp	q20, q23, [x3, #224]
100040938: 6e76de56    	fmul.2d	v22, v18, v22
10004093c: 6e75de55    	fmul.2d	v21, v18, v21
100040940: ad085476    	stp	q22, q21, [x3, #256]
100040944: 3cc003e0    	ldur	q0, [sp]
100040948: ad405e96    	ldp	q22, q23, [x20]
10004094c: 4fd69018    	fmul.2d	v24, v0, v22[0]
100040950: 4e78d63f    	fadd.2d	v31, v17, v24
100040954: 4fd69816    	fmul.2d	v22, v0, v22[1]
100040958: 4e76d629    	fadd.2d	v9, v17, v22
10004095c: 4fd79016    	fmul.2d	v22, v0, v23[0]
100040960: 4e76d628    	fadd.2d	v8, v17, v22
100040964: 4fd79816    	fmul.2d	v22, v0, v23[1]
100040968: 4e76d62a    	fadd.2d	v10, v17, v22
10004096c: ad415a95    	ldp	q21, q22, [x20, #32]
100040970: 4fd59017    	fmul.2d	v23, v0, v21[0]
100040974: 4e77d639    	fadd.2d	v25, v17, v23
100040978: 4fd59815    	fmul.2d	v21, v0, v21[1]
10004097c: 4e75d63c    	fadd.2d	v28, v17, v21
100040980: 4fd69015    	fmul.2d	v21, v0, v22[0]
100040984: 4e75d63b    	fadd.2d	v27, v17, v21
100040988: 4fd69815    	fmul.2d	v21, v0, v22[1]
10004098c: 4e75d63e    	fadd.2d	v30, v17, v21
100040990: ad425694    	ldp	q20, q21, [x20, #64]
100040994: 4fd49016    	fmul.2d	v22, v0, v20[0]
100040998: 4e76d624    	fadd.2d	v4, v17, v22
10004099c: 4fd49814    	fmul.2d	v20, v0, v20[1]
1000409a0: 4e74d627    	fadd.2d	v7, v17, v20
1000409a4: 4fd59014    	fmul.2d	v20, v0, v21[0]
1000409a8: 4e74d625    	fadd.2d	v5, v17, v20
1000409ac: 4fd59814    	fmul.2d	v20, v0, v21[1]
1000409b0: 4e74d638    	fadd.2d	v24, v17, v20
1000409b4: ad435295    	ldp	q21, q20, [x20, #96]
1000409b8: 4fd59016    	fmul.2d	v22, v0, v21[0]
1000409bc: 4e76d621    	fadd.2d	v1, v17, v22
1000409c0: 4fd59815    	fmul.2d	v21, v0, v21[1]
1000409c4: 4e75d622    	fadd.2d	v2, v17, v21
1000409c8: 4fd49015    	fmul.2d	v21, v0, v20[0]
1000409cc: 4e75d623    	fadd.2d	v3, v17, v21
1000409d0: 4fd49814    	fmul.2d	v20, v0, v20[1]
1000409d4: 4e74d626    	fadd.2d	v6, v17, v20
1000409d8: ad445a94    	ldp	q20, q22, [x20, #128]
1000409dc: 4fd49015    	fmul.2d	v21, v0, v20[0]
1000409e0: 4e75d630    	fadd.2d	v16, v17, v21
1000409e4: 4fd49814    	fmul.2d	v20, v0, v20[1]
1000409e8: 4e74d635    	fadd.2d	v21, v17, v20
1000409ec: 4fd69014    	fmul.2d	v20, v0, v22[0]
1000409f0: 4e74d634    	fadd.2d	v20, v17, v20
1000409f4: 4fd69816    	fmul.2d	v22, v0, v22[1]
1000409f8: 4e76d636    	fadd.2d	v22, v17, v22
1000409fc: ad452e9a    	ldp	q26, q11, [x20, #160]
100040a00: 4fda9017    	fmul.2d	v23, v0, v26[0]
100040a04: 4e77d637    	fadd.2d	v23, v17, v23
100040a08: 4fda981a    	fmul.2d	v26, v0, v26[1]
100040a0c: 4e7ad63a    	fadd.2d	v26, v17, v26
100040a10: 4fcb901d    	fmul.2d	v29, v0, v11[0]
100040a14: 4e7dd63d    	fadd.2d	v29, v17, v29
100040a18: 4fcb9800    	fmul.2d	v0, v0, v11[1]
100040a1c: 4e60d620    	fadd.2d	v0, v17, v0
100040a20: 91004067    	add	x7, x3, #16
100040a24: 91030289    	add	x9, x20, #192
100040a28: d280022b    	mov	x11, #17
100040a2c: 3dc000eb    	ldr	q11, [x7]
100040a30: ad40312d    	ldp	q13, q12, [x9]
100040a34: 4fcd916e    	fmul.2d	v14, v11, v13[0]
100040a38: 4e6ed7ff    	fadd.2d	v31, v31, v14
100040a3c: 4fcd996d    	fmul.2d	v13, v11, v13[1]
100040a40: 4e6dd529    	fadd.2d	v9, v9, v13
100040a44: 4fcc916d    	fmul.2d	v13, v11, v12[0]
100040a48: 4e6dd508    	fadd.2d	v8, v8, v13
100040a4c: 4fcc996c    	fmul.2d	v12, v11, v12[1]
100040a50: 4e6cd54a    	fadd.2d	v10, v10, v12
100040a54: ad41312d    	ldp	q13, q12, [x9, #32]
100040a58: 4fcd916e    	fmul.2d	v14, v11, v13[0]
100040a5c: 4e6ed739    	fadd.2d	v25, v25, v14
100040a60: 4fcd996d    	fmul.2d	v13, v11, v13[1]
100040a64: 4e6dd79c    	fadd.2d	v28, v28, v13
100040a68: 4fcc916d    	fmul.2d	v13, v11, v12[0]
100040a6c: 4e6dd77b    	fadd.2d	v27, v27, v13
100040a70: 4fcc996c    	fmul.2d	v12, v11, v12[1]
100040a74: 4e6cd7de    	fadd.2d	v30, v30, v12
100040a78: ad42312f    	ldp	q15, q12, [x9, #64]
100040a7c: 4fcf916d    	fmul.2d	v13, v11, v15[0]
100040a80: 4e6dd484    	fadd.2d	v4, v4, v13
100040a84: 4fcf996f    	fmul.2d	v15, v11, v15[1]
100040a88: 4e6fd4e7    	fadd.2d	v7, v7, v15
100040a8c: 4fcc916f    	fmul.2d	v15, v11, v12[0]
100040a90: 4e6fd4a5    	fadd.2d	v5, v5, v15
100040a94: 4fcc996f    	fmul.2d	v15, v11, v12[1]
100040a98: 4e6fd718    	fadd.2d	v24, v24, v15
100040a9c: ad433d2e    	ldp	q14, q15, [x9, #96]
100040aa0: 4fce916c    	fmul.2d	v12, v11, v14[0]
100040aa4: 4e6cd421    	fadd.2d	v1, v1, v12
100040aa8: 4fce996e    	fmul.2d	v14, v11, v14[1]
100040aac: 4e6ed442    	fadd.2d	v2, v2, v14
100040ab0: 4fcf916e    	fmul.2d	v14, v11, v15[0]
100040ab4: 4e6ed463    	fadd.2d	v3, v3, v14
100040ab8: 4fcf996e    	fmul.2d	v14, v11, v15[1]
100040abc: 4e6ed4c6    	fadd.2d	v6, v6, v14
100040ac0: ad44392d    	ldp	q13, q14, [x9, #128]
100040ac4: 4fcd916f    	fmul.2d	v15, v11, v13[0]
100040ac8: 4e6fd610    	fadd.2d	v16, v16, v15
100040acc: 4fcd996d    	fmul.2d	v13, v11, v13[1]
100040ad0: 4e6dd6b5    	fadd.2d	v21, v21, v13
100040ad4: 4fce916d    	fmul.2d	v13, v11, v14[0]
100040ad8: 4e6dd694    	fadd.2d	v20, v20, v13
100040adc: 4fce996d    	fmul.2d	v13, v11, v14[1]
100040ae0: 4e6dd6d6    	fadd.2d	v22, v22, v13
100040ae4: ad45352c    	ldp	q12, q13, [x9, #160]
100040ae8: 4fcc916e    	fmul.2d	v14, v11, v12[0]
100040aec: 4e6ed6f7    	fadd.2d	v23, v23, v14
100040af0: 4fcc996c    	fmul.2d	v12, v11, v12[1]
100040af4: 4e6cd75a    	fadd.2d	v26, v26, v12
100040af8: 4fcd916c    	fmul.2d	v12, v11, v13[0]
100040afc: 4e6cd7bd    	fadd.2d	v29, v29, v12
100040b00: 4fcd996c    	fmul.2d	v12, v11, v13[1]
100040b04: 4e6cd400    	fadd.2d	v0, v0, v12
100040b08: d100056b    	sub	x11, x11, #1
100040b0c: 910040e7    	add	x7, x7, #16
100040b10: 91030129    	add	x9, x9, #192
100040b14: b5fff8cb    	cbnz	x11, 0x100040a2c <_mech_compact_borrowed_f64_packet_v1+0x42c>
100040b18: ad403aad    	ldp	q13, q14, [x21]
100040b1c: 4ec91bef    	uzp1.2d	v15, v31, v9
100040b20: 6e6dde6d    	fmul.2d	v13, v19, v13
100040b24: 4e6dd5ed    	fadd.2d	v13, v15, v13
100040b28: 4eca190f    	uzp1.2d	v15, v8, v10
100040b2c: 6e6ede6e    	fmul.2d	v14, v19, v14
100040b30: 4e6ed5ee    	fadd.2d	v14, v15, v14
100040b34: ad00388d    	stp	q13, q14, [x4]
100040b38: ad463aad    	ldp	q13, q14, [x21, #192]
100040b3c: 4ec95bff    	uzp2.2d	v31, v31, v9
100040b40: 6e6dde6d    	fmul.2d	v13, v19, v13
100040b44: 4e6dd7ff    	fadd.2d	v31, v31, v13
100040b48: 4eca590d    	uzp2.2d	v13, v8, v10
100040b4c: 6e6ede6e    	fmul.2d	v14, v19, v14
100040b50: 4e6ed5ad    	fadd.2d	v13, v13, v14
100040b54: ad06349f    	stp	q31, q13, [x4, #192]
100040b58: ad417ead    	ldp	q13, q31, [x21, #32]
100040b5c: 4edc1b2e    	uzp1.2d	v14, v25, v28
100040b60: 6e6dde6d    	fmul.2d	v13, v19, v13
100040b64: 4e6dd5cd    	fadd.2d	v13, v14, v13
100040b68: 4ede1b6e    	uzp1.2d	v14, v27, v30
100040b6c: 6e7fde7f    	fmul.2d	v31, v19, v31
100040b70: 4e7fd5df    	fadd.2d	v31, v14, v31
100040b74: ad017c8d    	stp	q13, q31, [x4, #32]
100040b78: ad477ead    	ldp	q13, q31, [x21, #224]
100040b7c: 4edc5b39    	uzp2.2d	v25, v25, v28
100040b80: 6e6dde7c    	fmul.2d	v28, v19, v13
100040b84: 4e7cd739    	fadd.2d	v25, v25, v28
100040b88: 4ede5b7b    	uzp2.2d	v27, v27, v30
100040b8c: 6e7fde7c    	fmul.2d	v28, v19, v31
100040b90: 4e7cd77b    	fadd.2d	v27, v27, v28
100040b94: ad076c99    	stp	q25, q27, [x4, #224]
100040b98: ad4266bb    	ldp	q27, q25, [x21, #64]
100040b9c: 4ec7189c    	uzp1.2d	v28, v4, v7
100040ba0: 6e7bde7b    	fmul.2d	v27, v19, v27
100040ba4: 4e7bd79b    	fadd.2d	v27, v28, v27
100040ba8: 4ed818bc    	uzp1.2d	v28, v5, v24
100040bac: 6e79de79    	fmul.2d	v25, v19, v25
100040bb0: 4e79d799    	fadd.2d	v25, v28, v25
100040bb4: ad02649b    	stp	q27, q25, [x4, #64]
100040bb8: ad4866bb    	ldp	q27, q25, [x21, #256]
100040bbc: 4ec7589c    	uzp2.2d	v28, v4, v7
100040bc0: 6e7bde7b    	fmul.2d	v27, v19, v27
100040bc4: 4e7bd79b    	fadd.2d	v27, v28, v27
100040bc8: 4ed858b8    	uzp2.2d	v24, v5, v24
100040bcc: 6e79de79    	fmul.2d	v25, v19, v25
100040bd0: 4e79d718    	fadd.2d	v24, v24, v25
100040bd4: ad08609b    	stp	q27, q24, [x4, #256]
100040bd8: ad4362b9    	ldp	q25, q24, [x21, #96]
100040bdc: 4ec2183b    	uzp1.2d	v27, v1, v2
100040be0: 6e79de79    	fmul.2d	v25, v19, v25
100040be4: 4e79d779    	fadd.2d	v25, v27, v25
100040be8: 4ec6187b    	uzp1.2d	v27, v3, v6
100040bec: 6e78de78    	fmul.2d	v24, v19, v24
100040bf0: 4e78d778    	fadd.2d	v24, v27, v24
100040bf4: ad036099    	stp	q25, q24, [x4, #96]
100040bf8: ad4962b9    	ldp	q25, q24, [x21, #288]
100040bfc: 4ec2583b    	uzp2.2d	v27, v1, v2
100040c00: 6e79de79    	fmul.2d	v25, v19, v25
100040c04: 4e79d779    	fadd.2d	v25, v27, v25
100040c08: 4ec6587b    	uzp2.2d	v27, v3, v6
100040c0c: 6e78de78    	fmul.2d	v24, v19, v24
100040c10: 4e78d778    	fadd.2d	v24, v27, v24
100040c14: ad096099    	stp	q25, q24, [x4, #288]
100040c18: ad4462b9    	ldp	q25, q24, [x21, #128]
100040c1c: 4ed51a1b    	uzp1.2d	v27, v16, v21
100040c20: 6e79de79    	fmul.2d	v25, v19, v25
100040c24: 4e79d779    	fadd.2d	v25, v27, v25
100040c28: 4ed61a9b    	uzp1.2d	v27, v20, v22
100040c2c: 6e78de78    	fmul.2d	v24, v19, v24
100040c30: 4e78d778    	fadd.2d	v24, v27, v24
100040c34: ad046099    	stp	q25, q24, [x4, #128]
100040c38: ad4a62b9    	ldp	q25, q24, [x21, #320]
100040c3c: 4ed55a10    	uzp2.2d	v16, v16, v21
100040c40: 6e79de75    	fmul.2d	v21, v19, v25
100040c44: 4e75d610    	fadd.2d	v16, v16, v21
100040c48: 4ed65a94    	uzp2.2d	v20, v20, v22
100040c4c: 6e78de75    	fmul.2d	v21, v19, v24
100040c50: 4e75d694    	fadd.2d	v20, v20, v21
100040c54: ad0a5090    	stp	q16, q20, [x4, #320]
100040c58: ad4542b4    	ldp	q20, q16, [x21, #160]
100040c5c: 4eda1af5    	uzp1.2d	v21, v23, v26
100040c60: 6e74de74    	fmul.2d	v20, v19, v20
100040c64: 4e74d6b4    	fadd.2d	v20, v21, v20
100040c68: 4ec01bb5    	uzp1.2d	v21, v29, v0
100040c6c: 6e70de70    	fmul.2d	v16, v19, v16
100040c70: 4e70d6b0    	fadd.2d	v16, v21, v16
100040c74: ad054094    	stp	q20, q16, [x4, #160]
100040c78: ad4b42b4    	ldp	q20, q16, [x21, #352]
100040c7c: 4eda5af5    	uzp2.2d	v21, v23, v26
100040c80: 6e74de74    	fmul.2d	v20, v19, v20
100040c84: 4e74d6b4    	fadd.2d	v20, v21, v20
100040c88: 4ec05bb5    	uzp2.2d	v21, v29, v0
100040c8c: 6e70de70    	fmul.2d	v16, v19, v16
100040c90: 4e70d6b0    	fadd.2d	v16, v21, v16
100040c94: ad0b4094    	stp	q20, q16, [x4, #352]
100040c98: d1000442    	sub	x2, x2, #1
100040c9c: 910582d6    	add	x22, x22, #352
100040ca0: 91060084    	add	x4, x4, #384
100040ca4: 910602b5    	add	x21, x21, #384
100040ca8: b5ffd382    	cbnz	x2, 0x100040718 <_mech_compact_borrowed_f64_packet_v1+0x118>
100040cac: aa1903e2    	mov	x2, x25
100040cb0: f9000040    	str	x0, [x2]
100040cb4: d2803000    	mov	x0, #384
100040cb8: f9000440    	str	x0, [x2, #8]
100040cbc: f9000840    	str	x0, [x2, #16]
100040cc0: d2800200    	mov	x0, #16
100040cc4: f9000c40    	str	x0, [x2, #24]
100040cc8: d2800300    	mov	x0, #24
100040ccc: f9001040    	str	x0, [x2, #32]
100040cd0: f9001441    	str	x1, [x2, #40]
100040cd4: d2800001    	mov	x1, #0
100040cd8: aa0103e0    	mov	x0, x1
100040cdc: 910483ff    	add	sp, sp, #288
100040ce0: 6cc127e8    	ldp	d8, d9, [sp], #16
100040ce4: 6cc12fea    	ldp	d10, d11, [sp], #16
100040ce8: 6cc137ec    	ldp	d12, d13, [sp], #16
100040cec: 6cc13fee    	ldp	d14, d15, [sp], #16
100040cf0: a8c153f3    	ldp	x19, x20, [sp], #16
100040cf4: a8c15bf5    	ldp	x21, x22, [sp], #16
100040cf8: a8c163f7    	ldp	x23, x24, [sp], #16
100040cfc: a8c16bf9    	ldp	x25, x26, [sp], #16
100040d00: f84107fb    	ldr	x27, [sp], #16
100040d04: a8c17bfd    	ldp	x29, x30, [sp], #16
100040d08: d65f0fff    	retab
100040d0c: 97fff05d    	bl	0x10003ce80 <_mech_compact_generic_borrowed_product>
100040d10: 910483ff    	add	sp, sp, #288
100040d14: 6cc127e8    	ldp	d8, d9, [sp], #16
100040d18: 6cc12fea    	ldp	d10, d11, [sp], #16
100040d1c: 6cc137ec    	ldp	d12, d13, [sp], #16
100040d20: 6cc13fee    	ldp	d14, d15, [sp], #16
100040d24: a8c153f3    	ldp	x19, x20, [sp], #16
100040d28: a8c15bf5    	ldp	x21, x22, [sp], #16
100040d2c: a8c163f7    	ldp	x23, x24, [sp], #16
100040d30: a8c16bf9    	ldp	x25, x26, [sp], #16
100040d34: f84107fb    	ldr	x27, [sp], #16
100040d38: a8c17bfd    	ldp	x29, x30, [sp], #16
100040d3c: d65f0fff    	retab
100040d40: aa1a03e0    	mov	x0, x26
100040d44: aa1b03e1    	mov	x1, x27
100040d48: aa1903e2    	mov	x2, x25
100040d4c: 17fffff0    	b	0x100040d0c <_mech_compact_borrowed_f64_packet_v1+0x70c>
100040d50: aa1903e2    	mov	x2, x25
100040d54: aa1a03e0    	mov	x0, x26
100040d58: aa1b03e1    	mov	x1, x27
100040d5c: 17ffffec    	b	0x100040d0c <_mech_compact_borrowed_f64_packet_v1+0x70c>
100040d60: 00000010    	udf	#16
100040d64: 00000000    	udf	#0
100040d68: 00000016    	udf	#22
100040d6c: 00000000    	udf	#0
100040d70: 00000016    	udf	#22
100040d74: 00000000    	udf	#0
100040d78: 00000012    	udf	#18
100040d7c: 00000000    	udf	#0
100040d80: 00000012    	udf	#18
100040d84: 00000000    	udf	#0
100040d88: 00000018    	udf	#24
100040d8c: 00000000    	udf	#0
100040d90: 00000010    	udf	#16
100040d94: 00000000    	udf	#0
100040d98: 00000018    	udf	#24
100040d9c: 00000000    	udf	#0
