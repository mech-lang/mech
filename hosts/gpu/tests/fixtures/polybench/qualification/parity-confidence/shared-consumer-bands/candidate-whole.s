
/private/tmp/mech-polybench-shared-consumer-bands/all-arm/whole/arm/2mm/original/worker:	file format mach-o arm64

Disassembly of section __TEXT,__text:

0000000100040880 <_mech_compact_borrowed_f64_packet_v1>:
100040880: d503237f    	pacibsp
100040884: a9bf7bfd    	stp	x29, x30, [sp, #-16]!
100040888: 910003fd    	mov	x29, sp
10004088c: f81f0ffb    	str	x27, [sp, #-16]!
100040890: a9bf6bf9    	stp	x25, x26, [sp, #-16]!
100040894: a9bf63f7    	stp	x23, x24, [sp, #-16]!
100040898: a9bf5bf5    	stp	x21, x22, [sp, #-16]!
10004089c: a9bf53f3    	stp	x19, x20, [sp, #-16]!
1000408a0: fc1f0fee    	str	d14, [sp, #-16]!
1000408a4: 6dbf37ec    	stp	d12, d13, [sp, #-16]!
1000408a8: 6dbf2fea    	stp	d10, d11, [sp, #-16]!
1000408ac: 6dbf27e8    	stp	d8, d9, [sp, #-16]!
1000408b0: d10903ff    	sub	sp, sp, #576
1000408b4: aa0203f9    	mov	x25, x2
1000408b8: aa0003fa    	mov	x26, x0
1000408bc: f9400036    	ldr	x22, [x1]
1000408c0: f940042a    	ldr	x10, [x1, #8]
1000408c4: 3cc18030    	ldur	q16, [x1, #24]
1000408c8: f9401833    	ldr	x19, [x1, #48]
1000408cc: f9401c2b    	ldr	x11, [x1, #56]
1000408d0: 3cc48031    	ldur	q17, [x1, #72]
1000408d4: f9403034    	ldr	x20, [x1, #96]
1000408d8: f940342c    	ldr	x12, [x1, #104]
1000408dc: 3cc78032    	ldur	q18, [x1, #120]
1000408e0: f9404835    	ldr	x21, [x1, #144]
1000408e4: f9404c2d    	ldr	x13, [x1, #152]
1000408e8: 3cca8033    	ldur	q19, [x1, #168]
1000408ec: f9406038    	ldr	x24, [x1, #192]
1000408f0: f9406437    	ldr	x23, [x1, #200]
1000408f4: aa0103fb    	mov	x27, x1
1000408f8: 9c0089d4    	ldr	q20, 0x100041a30 <_mech_compact_borrowed_f64_packet_v1+0x11b0>
1000408fc: 6e341e10    	eor.16b	v16, v16, v20
100040900: 9c008a14    	ldr	q20, 0x100041a40 <_mech_compact_borrowed_f64_packet_v1+0x11c0>
100040904: 6e341e31    	eor.16b	v17, v17, v20
100040908: 4eb11e10    	orr.16b	v16, v16, v17
10004090c: 9c008a31    	ldr	q17, 0x100041a50 <_mech_compact_borrowed_f64_packet_v1+0x11d0>
100040910: 6e311e51    	eor.16b	v17, v18, v17
100040914: 4eb11e10    	orr.16b	v16, v16, v17
100040918: 9c008a51    	ldr	q17, 0x100041a60 <_mech_compact_borrowed_f64_packet_v1+0x11e0>
10004091c: 6e311e71    	eor.16b	v17, v19, v17
100040920: 4eb11e10    	orr.16b	v16, v16, v17
100040924: d2802c0e    	mov	x14, #352
100040928: ca0e014a    	eor	x10, x10, x14
10004092c: d280318e    	mov	x14, #396
100040930: ca0e016b    	eor	x11, x11, x14
100040934: aa0b014a    	orr	x10, x10, x11
100040938: d280360b    	mov	x11, #432
10004093c: ca0b018b    	eor	x11, x12, x11
100040940: aa0b014a    	orr	x10, x10, x11
100040944: d27905ab    	eor	x11, x13, #0x180
100040948: aa0b014a    	orr	x10, x10, x11
10004094c: 4e080d51    	dup.2d	v17, x10
100040950: 4eb11e10    	orr.16b	v16, v16, v17
100040954: 6eb0a610    	umaxp.4s	v16, v16, v16
100040958: 4e083e0b    	mov.d	x11, v16[0]
10004095c: b500842b    	cbnz	x11, 0x1000419e0 <_mech_compact_borrowed_f64_packet_v1+0x1160>
100040960: d2803001    	mov	x1, #384
100040964: 90fffe2b    	adrp	x11, 0x100004000 <_mech_compact_generic_borrowed_product+0x3774>
100040968: 9120f16b    	add	x11, x11, #2108
10004096c: d63f0160    	blr	x11
100040970: aa0103ee    	mov	x14, x1
100040974: b4008500    	cbz	x0, 0x100041a14 <_mech_compact_borrowed_f64_packet_v1+0x1194>
100040978: d2800082    	mov	x2, #4
10004097c: 4f00e410    	movi.16b	v16, #0
100040980: 9e670311    	fmov	d17, x24
100040984: 4e080631    	dup.2d	v17, v17[0]
100040988: 910003ec    	mov	x12, sp
10004098c: 9e6702f2    	fmov	d18, x23
100040990: 4e080652    	dup.2d	v18, v18[0]
100040994: aa0003e3    	mov	x3, x0
100040998: fd4002db    	ldr	d27, [x22]
10004099c: 9102c2cd    	add	x13, x22, #176
1000409a0: 4d4085bb    	ld1.d	{ v27 }[1], [x13]
1000409a4: ad405673    	ldp	q19, q21, [x19]
1000409a8: 4fd39374    	fmul.2d	v20, v27, v19[0]
1000409ac: 4e74d606    	fadd.2d	v6, v16, v20
1000409b0: 4fd39b73    	fmul.2d	v19, v27, v19[1]
1000409b4: 4e73d614    	fadd.2d	v20, v16, v19
1000409b8: 4fd59373    	fmul.2d	v19, v27, v21[0]
1000409bc: 4e73d613    	fadd.2d	v19, v16, v19
1000409c0: 4fd59b75    	fmul.2d	v21, v27, v21[1]
1000409c4: 4e75d615    	fadd.2d	v21, v16, v21
1000409c8: ad416277    	ldp	q23, q24, [x19, #32]
1000409cc: 4fd79376    	fmul.2d	v22, v27, v23[0]
1000409d0: 4e76d616    	fadd.2d	v22, v16, v22
1000409d4: 4fd79b77    	fmul.2d	v23, v27, v23[1]
1000409d8: 4e77d617    	fadd.2d	v23, v16, v23
1000409dc: 4fd89379    	fmul.2d	v25, v27, v24[0]
1000409e0: 4e79d619    	fadd.2d	v25, v16, v25
1000409e4: 4fd89b78    	fmul.2d	v24, v27, v24[1]
1000409e8: 4e78d61c    	fadd.2d	v28, v16, v24
1000409ec: ad42627a    	ldp	q26, q24, [x19, #64]
1000409f0: 4fda937d    	fmul.2d	v29, v27, v26[0]
1000409f4: 4e7dd600    	fadd.2d	v0, v16, v29
1000409f8: 4fda9b7a    	fmul.2d	v26, v27, v26[1]
1000409fc: 4e7ad602    	fadd.2d	v2, v16, v26
100040a00: 4fd8937a    	fmul.2d	v26, v27, v24[0]
100040a04: 4e7ad601    	fadd.2d	v1, v16, v26
100040a08: 4fd89b78    	fmul.2d	v24, v27, v24[1]
100040a0c: 4e78d603    	fadd.2d	v3, v16, v24
100040a10: ad43627a    	ldp	q26, q24, [x19, #96]
100040a14: 4fda937d    	fmul.2d	v29, v27, v26[0]
100040a18: 4e7dd604    	fadd.2d	v4, v16, v29
100040a1c: 4fda9b7a    	fmul.2d	v26, v27, v26[1]
100040a20: 4e7ad607    	fadd.2d	v7, v16, v26
100040a24: 4fd8937a    	fmul.2d	v26, v27, v24[0]
100040a28: 4e7ad605    	fadd.2d	v5, v16, v26
100040a2c: 4fd89b78    	fmul.2d	v24, v27, v24[1]
100040a30: 4e78d618    	fadd.2d	v24, v16, v24
100040a34: 3dc0227d    	ldr	q29, [x19, #128]
100040a38: 4fdd937a    	fmul.2d	v26, v27, v29[0]
100040a3c: 4e7ad61a    	fadd.2d	v26, v16, v26
100040a40: 4fdd9b7b    	fmul.2d	v27, v27, v29[1]
100040a44: 4e7bd61b    	fadd.2d	v27, v16, v27
100040a48: 910022c4    	add	x4, x22, #8
100040a4c: 91024265    	add	x5, x19, #144
100040a50: d28002a6    	mov	x6, #21
100040a54: fd40009d    	ldr	d29, [x4]
100040a58: 9102c08a    	add	x10, x4, #176
100040a5c: 4d40855d    	ld1.d	{ v29 }[1], [x10]
100040a60: ad4078bf    	ldp	q31, q30, [x5]
100040a64: 4fdf93a9    	fmul.2d	v9, v29, v31[0]
100040a68: 4e69d4c6    	fadd.2d	v6, v6, v9
100040a6c: 4fdf9bbf    	fmul.2d	v31, v29, v31[1]
100040a70: 4e7fd694    	fadd.2d	v20, v20, v31
100040a74: 4fde93bf    	fmul.2d	v31, v29, v30[0]
100040a78: 4e7fd673    	fadd.2d	v19, v19, v31
100040a7c: 4fde9bbe    	fmul.2d	v30, v29, v30[1]
100040a80: 4e7ed6b5    	fadd.2d	v21, v21, v30
100040a84: ad4178bf    	ldp	q31, q30, [x5, #32]
100040a88: 4fdf93a8    	fmul.2d	v8, v29, v31[0]
100040a8c: 4e68d6d6    	fadd.2d	v22, v22, v8
100040a90: 4fdf9bbf    	fmul.2d	v31, v29, v31[1]
100040a94: 4e7fd6f7    	fadd.2d	v23, v23, v31
100040a98: 4fde93bf    	fmul.2d	v31, v29, v30[0]
100040a9c: 4e7fd739    	fadd.2d	v25, v25, v31
100040aa0: 4fde9bbe    	fmul.2d	v30, v29, v30[1]
100040aa4: 4e7ed79c    	fadd.2d	v28, v28, v30
100040aa8: ad4278bf    	ldp	q31, q30, [x5, #64]
100040aac: 4fdf93a8    	fmul.2d	v8, v29, v31[0]
100040ab0: 4e68d400    	fadd.2d	v0, v0, v8
100040ab4: 4fdf9bbf    	fmul.2d	v31, v29, v31[1]
100040ab8: 4e7fd442    	fadd.2d	v2, v2, v31
100040abc: 4fde93bf    	fmul.2d	v31, v29, v30[0]
100040ac0: 4e7fd421    	fadd.2d	v1, v1, v31
100040ac4: 4fde9bbe    	fmul.2d	v30, v29, v30[1]
100040ac8: 4e7ed463    	fadd.2d	v3, v3, v30
100040acc: ad4378bf    	ldp	q31, q30, [x5, #96]
100040ad0: 4fdf93a8    	fmul.2d	v8, v29, v31[0]
100040ad4: 4e68d484    	fadd.2d	v4, v4, v8
100040ad8: 4fdf9bbf    	fmul.2d	v31, v29, v31[1]
100040adc: 4e7fd4e7    	fadd.2d	v7, v7, v31
100040ae0: 4fde93bf    	fmul.2d	v31, v29, v30[0]
100040ae4: 4e7fd4a5    	fadd.2d	v5, v5, v31
100040ae8: 4fde9bbe    	fmul.2d	v30, v29, v30[1]
100040aec: 4e7ed718    	fadd.2d	v24, v24, v30
100040af0: 3dc020be    	ldr	q30, [x5, #128]
100040af4: 4fde93bf    	fmul.2d	v31, v29, v30[0]
100040af8: 4e7fd75a    	fadd.2d	v26, v26, v31
100040afc: 4fde9bbd    	fmul.2d	v29, v29, v30[1]
100040b00: 4e7dd77b    	fadd.2d	v27, v27, v29
100040b04: d10004c6    	sub	x6, x6, #1
100040b08: 91002084    	add	x4, x4, #8
100040b0c: 910240a5    	add	x5, x5, #144
100040b10: b5fffa26    	cbnz	x6, 0x100040a54 <_mech_compact_borrowed_f64_packet_v1+0x1d4>
100040b14: 6e66de3d    	fmul.2d	v29, v17, v6
100040b18: 6e74de34    	fmul.2d	v20, v17, v20
100040b1c: ad00519d    	stp	q29, q20, [x12]
100040b20: 6e73de33    	fmul.2d	v19, v17, v19
100040b24: 6e75de34    	fmul.2d	v20, v17, v21
100040b28: ad015193    	stp	q19, q20, [x12, #32]
100040b2c: 6e76de33    	fmul.2d	v19, v17, v22
100040b30: 6e77de34    	fmul.2d	v20, v17, v23
100040b34: ad025193    	stp	q19, q20, [x12, #64]
100040b38: 6e79de33    	fmul.2d	v19, v17, v25
100040b3c: 6e7cde34    	fmul.2d	v20, v17, v28
100040b40: ad035193    	stp	q19, q20, [x12, #96]
100040b44: 6e60de33    	fmul.2d	v19, v17, v0
100040b48: 6e62de34    	fmul.2d	v20, v17, v2
100040b4c: ad045193    	stp	q19, q20, [x12, #128]
100040b50: 6e61de33    	fmul.2d	v19, v17, v1
100040b54: 6e63de34    	fmul.2d	v20, v17, v3
100040b58: ad055193    	stp	q19, q20, [x12, #160]
100040b5c: 6e64de33    	fmul.2d	v19, v17, v4
100040b60: 6e67de34    	fmul.2d	v20, v17, v7
100040b64: ad065193    	stp	q19, q20, [x12, #192]
100040b68: 6e65de33    	fmul.2d	v19, v17, v5
100040b6c: 6e78de34    	fmul.2d	v20, v17, v24
100040b70: ad075193    	stp	q19, q20, [x12, #224]
100040b74: 6e7ade33    	fmul.2d	v19, v17, v26
100040b78: 6e7bde34    	fmul.2d	v20, v17, v27
100040b7c: ad085193    	stp	q19, q20, [x12, #256]
100040b80: 910582c1    	add	x1, x22, #352
100040b84: fd40b2da    	ldr	d26, [x22, #352]
100040b88: 9102c021    	add	x1, x1, #176
100040b8c: 4d40843a    	ld1.d	{ v26 }[1], [x1]
100040b90: ad404e74    	ldp	q20, q19, [x19]
100040b94: 4fd49355    	fmul.2d	v21, v26, v20[0]
100040b98: 4e75d61b    	fadd.2d	v27, v16, v21
100040b9c: 4fd49b54    	fmul.2d	v20, v26, v20[1]
100040ba0: 4e74d61e    	fadd.2d	v30, v16, v20
100040ba4: 4fd39354    	fmul.2d	v20, v26, v19[0]
100040ba8: 4e74d600    	fadd.2d	v0, v16, v20
100040bac: 4fd39b53    	fmul.2d	v19, v26, v19[1]
100040bb0: 4e73d601    	fadd.2d	v1, v16, v19
100040bb4: ad414e74    	ldp	q20, q19, [x19, #32]
100040bb8: 4fd49355    	fmul.2d	v21, v26, v20[0]
100040bbc: 4e75d602    	fadd.2d	v2, v16, v21
100040bc0: 4fd49b54    	fmul.2d	v20, v26, v20[1]
100040bc4: 4e74d604    	fadd.2d	v4, v16, v20
100040bc8: 4fd39354    	fmul.2d	v20, v26, v19[0]
100040bcc: 4e74d603    	fadd.2d	v3, v16, v20
100040bd0: 4fd39b53    	fmul.2d	v19, v26, v19[1]
100040bd4: 4e73d605    	fadd.2d	v5, v16, v19
100040bd8: ad425273    	ldp	q19, q20, [x19, #64]
100040bdc: 4fd39355    	fmul.2d	v21, v26, v19[0]
100040be0: 4e75d606    	fadd.2d	v6, v16, v21
100040be4: 4fd39b53    	fmul.2d	v19, v26, v19[1]
100040be8: 4e73d613    	fadd.2d	v19, v16, v19
100040bec: 4fd49355    	fmul.2d	v21, v26, v20[0]
100040bf0: 4e75d607    	fadd.2d	v7, v16, v21
100040bf4: 4fd49b54    	fmul.2d	v20, v26, v20[1]
100040bf8: 4e74d614    	fadd.2d	v20, v16, v20
100040bfc: ad436276    	ldp	q22, q24, [x19, #96]
100040c00: 4fd69355    	fmul.2d	v21, v26, v22[0]
100040c04: 4e75d615    	fadd.2d	v21, v16, v21
100040c08: 4fd69b56    	fmul.2d	v22, v26, v22[1]
100040c0c: 4e76d617    	fadd.2d	v23, v16, v22
100040c10: 4fd89356    	fmul.2d	v22, v26, v24[0]
100040c14: 4e76d616    	fadd.2d	v22, v16, v22
100040c18: 4fd89b58    	fmul.2d	v24, v26, v24[1]
100040c1c: 4e78d618    	fadd.2d	v24, v16, v24
100040c20: 3dc0227c    	ldr	q28, [x19, #128]
100040c24: 4fdc9359    	fmul.2d	v25, v26, v28[0]
100040c28: 4e79d619    	fadd.2d	v25, v16, v25
100040c2c: 4fdc9b5a    	fmul.2d	v26, v26, v28[1]
100040c30: 4e7ad61a    	fadd.2d	v26, v16, v26
100040c34: 9105a2c4    	add	x4, x22, #360
100040c38: 91024265    	add	x5, x19, #144
100040c3c: d28002a6    	mov	x6, #21
100040c40: fd40009c    	ldr	d28, [x4]
100040c44: 9102c08f    	add	x15, x4, #176
100040c48: 4d4085fc    	ld1.d	{ v28 }[1], [x15]
100040c4c: ad4074bf    	ldp	q31, q29, [x5]
100040c50: 4fdf938e    	fmul.2d	v14, v28, v31[0]
100040c54: 4e6ed77b    	fadd.2d	v27, v27, v14
100040c58: 4fdf9b9f    	fmul.2d	v31, v28, v31[1]
100040c5c: 4e7fd7de    	fadd.2d	v30, v30, v31
100040c60: 4fdd939f    	fmul.2d	v31, v28, v29[0]
100040c64: 4e7fd400    	fadd.2d	v0, v0, v31
100040c68: 4fdd9b9d    	fmul.2d	v29, v28, v29[1]
100040c6c: 4e7dd421    	fadd.2d	v1, v1, v29
100040c70: ad4174bf    	ldp	q31, q29, [x5, #32]
100040c74: 4fdf938d    	fmul.2d	v13, v28, v31[0]
100040c78: 4e6dd442    	fadd.2d	v2, v2, v13
100040c7c: 4fdf9b9f    	fmul.2d	v31, v28, v31[1]
100040c80: 4e7fd484    	fadd.2d	v4, v4, v31
100040c84: 4fdd939f    	fmul.2d	v31, v28, v29[0]
100040c88: 4e7fd463    	fadd.2d	v3, v3, v31
100040c8c: 4fdd9b9d    	fmul.2d	v29, v28, v29[1]
100040c90: 4e7dd4a5    	fadd.2d	v5, v5, v29
100040c94: ad4274bf    	ldp	q31, q29, [x5, #64]
100040c98: 4fdf938c    	fmul.2d	v12, v28, v31[0]
100040c9c: 4e6cd4c6    	fadd.2d	v6, v6, v12
100040ca0: 4fdf9b9f    	fmul.2d	v31, v28, v31[1]
100040ca4: 4e7fd673    	fadd.2d	v19, v19, v31
100040ca8: 4fdd939f    	fmul.2d	v31, v28, v29[0]
100040cac: 4e7fd4e7    	fadd.2d	v7, v7, v31
100040cb0: 4fdd9b9d    	fmul.2d	v29, v28, v29[1]
100040cb4: 4e7dd694    	fadd.2d	v20, v20, v29
100040cb8: ad4374bf    	ldp	q31, q29, [x5, #96]
100040cbc: 4fdf938b    	fmul.2d	v11, v28, v31[0]
100040cc0: 4e6bd6b5    	fadd.2d	v21, v21, v11
100040cc4: 4fdf9b9f    	fmul.2d	v31, v28, v31[1]
100040cc8: 4e7fd6f7    	fadd.2d	v23, v23, v31
100040ccc: 4fdd939f    	fmul.2d	v31, v28, v29[0]
100040cd0: 4e7fd6d6    	fadd.2d	v22, v22, v31
100040cd4: 4fdd9b9d    	fmul.2d	v29, v28, v29[1]
100040cd8: 4e7dd718    	fadd.2d	v24, v24, v29
100040cdc: 3dc020bd    	ldr	q29, [x5, #128]
100040ce0: 4fdd939f    	fmul.2d	v31, v28, v29[0]
100040ce4: 4e7fd739    	fadd.2d	v25, v25, v31
100040ce8: 4fdd9b9c    	fmul.2d	v28, v28, v29[1]
100040cec: 4e7cd75a    	fadd.2d	v26, v26, v28
100040cf0: d10004c6    	sub	x6, x6, #1
100040cf4: 91002084    	add	x4, x4, #8
100040cf8: 910240a5    	add	x5, x5, #144
100040cfc: b5fffa26    	cbnz	x6, 0x100040c40 <_mech_compact_borrowed_f64_packet_v1+0x3c0>
100040d00: 6e7bde3b    	fmul.2d	v27, v17, v27
100040d04: 6e7ede3c    	fmul.2d	v28, v17, v30
100040d08: 9104818d    	add	x13, x12, #288
100040d0c: ad0071bb    	stp	q27, q28, [x13]
100040d10: 6e60de3b    	fmul.2d	v27, v17, v0
100040d14: 6e61de3c    	fmul.2d	v28, v17, v1
100040d18: ad0171bb    	stp	q27, q28, [x13, #32]
100040d1c: 6e62de3b    	fmul.2d	v27, v17, v2
100040d20: 6e64de3c    	fmul.2d	v28, v17, v4
100040d24: ad0271bb    	stp	q27, q28, [x13, #64]
100040d28: 6e63de3b    	fmul.2d	v27, v17, v3
100040d2c: 6e65de3c    	fmul.2d	v28, v17, v5
100040d30: ad0371bb    	stp	q27, q28, [x13, #96]
100040d34: 6e66de3b    	fmul.2d	v27, v17, v6
100040d38: 6e73de33    	fmul.2d	v19, v17, v19
100040d3c: ad044dbb    	stp	q27, q19, [x13, #128]
100040d40: 6e67de33    	fmul.2d	v19, v17, v7
100040d44: 6e74de34    	fmul.2d	v20, v17, v20
100040d48: ad0551b3    	stp	q19, q20, [x13, #160]
100040d4c: 6e75de33    	fmul.2d	v19, v17, v21
100040d50: 6e77de34    	fmul.2d	v20, v17, v23
100040d54: ad0651b3    	stp	q19, q20, [x13, #192]
100040d58: 6e76de34    	fmul.2d	v20, v17, v22
100040d5c: 6e78de35    	fmul.2d	v21, v17, v24
100040d60: ad0755b4    	stp	q20, q21, [x13, #224]
100040d64: 6e79de35    	fmul.2d	v21, v17, v25
100040d68: 6e7ade36    	fmul.2d	v22, v17, v26
100040d6c: ad0859b5    	stp	q21, q22, [x13, #256]
100040d70: d2800004    	mov	x4, #0
100040d74: 3cc003e4    	ldur	q4, [sp]
100040d78: 3dc04be5    	ldr	q5, [sp, #288]
100040d7c: d37df085    	lsl	x5, x4, #3
100040d80: 8b040e86    	add	x6, x20, x4, lsl #3
100040d84: ad4078da    	ldp	q26, q30, [x6]
100040d88: 4fda9097    	fmul.2d	v23, v4, v26[0]
100040d8c: 4e77d617    	fadd.2d	v23, v16, v23
100040d90: 4fda90b8    	fmul.2d	v24, v5, v26[0]
100040d94: 4e78d618    	fadd.2d	v24, v16, v24
100040d98: 4fda9899    	fmul.2d	v25, v4, v26[1]
100040d9c: 4e79d619    	fadd.2d	v25, v16, v25
100040da0: 4fda98ba    	fmul.2d	v26, v5, v26[1]
100040da4: 4e7ad61a    	fadd.2d	v26, v16, v26
100040da8: 4fde909b    	fmul.2d	v27, v4, v30[0]
100040dac: 4e7bd61b    	fadd.2d	v27, v16, v27
100040db0: 4fde90bc    	fmul.2d	v28, v5, v30[0]
100040db4: 4e7cd61c    	fadd.2d	v28, v16, v28
100040db8: 4fde989d    	fmul.2d	v29, v4, v30[1]
100040dbc: 4e7dd61d    	fadd.2d	v29, v16, v29
100040dc0: 4fde98be    	fmul.2d	v30, v5, v30[1]
100040dc4: 4e7ed61e    	fadd.2d	v30, v16, v30
100040dc8: ad4118c1    	ldp	q1, q6, [x6, #32]
100040dcc: 4fc19096    	fmul.2d	v22, v4, v1[0]
100040dd0: 4e76d616    	fadd.2d	v22, v16, v22
100040dd4: 4fc190bf    	fmul.2d	v31, v5, v1[0]
100040dd8: 4e7fd61f    	fadd.2d	v31, v16, v31
100040ddc: 4fc19880    	fmul.2d	v0, v4, v1[1]
100040de0: 4e60d600    	fadd.2d	v0, v16, v0
100040de4: 4fc198a1    	fmul.2d	v1, v5, v1[1]
100040de8: 4e61d601    	fadd.2d	v1, v16, v1
100040dec: 4fc69082    	fmul.2d	v2, v4, v6[0]
100040df0: 4e62d602    	fadd.2d	v2, v16, v2
100040df4: 4fc690a3    	fmul.2d	v3, v5, v6[0]
100040df8: 4e63d603    	fadd.2d	v3, v16, v3
100040dfc: 4fc69884    	fmul.2d	v4, v4, v6[1]
100040e00: 4e64d604    	fadd.2d	v4, v16, v4
100040e04: 4fc698a5    	fmul.2d	v5, v5, v6[1]
100040e08: 4e65d605    	fadd.2d	v5, v16, v5
100040e0c: 3cc103e7    	ldur	q7, [sp, #16]
100040e10: 3dc04fe6    	ldr	q6, [sp, #304]
100040e14: ad464cd4    	ldp	q20, q19, [x6, #192]
100040e18: 4fd490f5    	fmul.2d	v21, v7, v20[0]
100040e1c: 4e75d6f5    	fadd.2d	v21, v23, v21
100040e20: 4fd490d7    	fmul.2d	v23, v6, v20[0]
100040e24: 4e77d717    	fadd.2d	v23, v24, v23
100040e28: 4fd498f8    	fmul.2d	v24, v7, v20[1]
100040e2c: 4e78d738    	fadd.2d	v24, v25, v24
100040e30: 4fd498d9    	fmul.2d	v25, v6, v20[1]
100040e34: 4e79d759    	fadd.2d	v25, v26, v25
100040e38: 4fd390fa    	fmul.2d	v26, v7, v19[0]
100040e3c: 4e7ad77a    	fadd.2d	v26, v27, v26
100040e40: 4fd390db    	fmul.2d	v27, v6, v19[0]
100040e44: 4e7bd79b    	fadd.2d	v27, v28, v27
100040e48: 4fd398fc    	fmul.2d	v28, v7, v19[1]
100040e4c: 4e7cd7bc    	fadd.2d	v28, v29, v28
100040e50: 4fd398dd    	fmul.2d	v29, v6, v19[1]
100040e54: 4e7dd7dd    	fadd.2d	v29, v30, v29
100040e58: ad474cc8    	ldp	q8, q19, [x6, #224]
100040e5c: 4fc890f4    	fmul.2d	v20, v7, v8[0]
100040e60: 4e74d6d4    	fadd.2d	v20, v22, v20
100040e64: 4fc890d6    	fmul.2d	v22, v6, v8[0]
100040e68: 4e76d7f6    	fadd.2d	v22, v31, v22
100040e6c: 4fc898fe    	fmul.2d	v30, v7, v8[1]
100040e70: 4e7ed41e    	fadd.2d	v30, v0, v30
100040e74: 4fc898df    	fmul.2d	v31, v6, v8[1]
100040e78: 4e7fd43f    	fadd.2d	v31, v1, v31
100040e7c: 4fd390e0    	fmul.2d	v0, v7, v19[0]
100040e80: 4e60d440    	fadd.2d	v0, v2, v0
100040e84: 4fd390c1    	fmul.2d	v1, v6, v19[0]
100040e88: 4e61d461    	fadd.2d	v1, v3, v1
100040e8c: 4fd398e2    	fmul.2d	v2, v7, v19[1]
100040e90: 4e62d482    	fadd.2d	v2, v4, v2
100040e94: 4fd398c3    	fmul.2d	v3, v6, v19[1]
100040e98: 4e63d4a3    	fadd.2d	v3, v5, v3
100040e9c: 3cc203e5    	ldur	q5, [sp, #32]
100040ea0: 3dc053e4    	ldr	q4, [sp, #320]
100040ea4: ad4c18c7    	ldp	q7, q6, [x6, #384]
100040ea8: 4fc790b3    	fmul.2d	v19, v5, v7[0]
100040eac: 4e73d6b3    	fadd.2d	v19, v21, v19
100040eb0: 4fc79095    	fmul.2d	v21, v4, v7[0]
100040eb4: 4e75d6f5    	fadd.2d	v21, v23, v21
100040eb8: 4fc798b7    	fmul.2d	v23, v5, v7[1]
100040ebc: 4e77d717    	fadd.2d	v23, v24, v23
100040ec0: 4fc79898    	fmul.2d	v24, v4, v7[1]
100040ec4: 4e78d738    	fadd.2d	v24, v25, v24
100040ec8: 4fc690b9    	fmul.2d	v25, v5, v6[0]
100040ecc: 4e79d759    	fadd.2d	v25, v26, v25
100040ed0: 4fc6909a    	fmul.2d	v26, v4, v6[0]
100040ed4: 4e7ad77a    	fadd.2d	v26, v27, v26
100040ed8: 4fc698bb    	fmul.2d	v27, v5, v6[1]
100040edc: 4e7bd79b    	fadd.2d	v27, v28, v27
100040ee0: 4fc6989c    	fmul.2d	v28, v4, v6[1]
100040ee4: 4e7cd7bc    	fadd.2d	v28, v29, v28
100040ee8: ad4d18c7    	ldp	q7, q6, [x6, #416]
100040eec: 4fc790bd    	fmul.2d	v29, v5, v7[0]
100040ef0: 4e7dd694    	fadd.2d	v20, v20, v29
100040ef4: 4fc7909d    	fmul.2d	v29, v4, v7[0]
100040ef8: 4e7dd6d6    	fadd.2d	v22, v22, v29
100040efc: 4fc798bd    	fmul.2d	v29, v5, v7[1]
100040f00: 4e7dd7dd    	fadd.2d	v29, v30, v29
100040f04: 4fc7989e    	fmul.2d	v30, v4, v7[1]
100040f08: 4e7ed7fe    	fadd.2d	v30, v31, v30
100040f0c: 4fc690bf    	fmul.2d	v31, v5, v6[0]
100040f10: 4e7fd41f    	fadd.2d	v31, v0, v31
100040f14: 4fc69080    	fmul.2d	v0, v4, v6[0]
100040f18: 4e60d420    	fadd.2d	v0, v1, v0
100040f1c: 4fc698a1    	fmul.2d	v1, v5, v6[1]
100040f20: 4e61d441    	fadd.2d	v1, v2, v1
100040f24: 4fc69882    	fmul.2d	v2, v4, v6[1]
100040f28: 4e62d462    	fadd.2d	v2, v3, v2
100040f2c: 3cc303e4    	ldur	q4, [sp, #48]
100040f30: 3dc057e3    	ldr	q3, [sp, #336]
100040f34: ad5214c6    	ldp	q6, q5, [x6, #576]
100040f38: 4fc69087    	fmul.2d	v7, v4, v6[0]
100040f3c: 4e67d673    	fadd.2d	v19, v19, v7
100040f40: 4fc69067    	fmul.2d	v7, v3, v6[0]
100040f44: 4e67d6b5    	fadd.2d	v21, v21, v7
100040f48: 4fc69887    	fmul.2d	v7, v4, v6[1]
100040f4c: 4e67d6f7    	fadd.2d	v23, v23, v7
100040f50: 4fc69866    	fmul.2d	v6, v3, v6[1]
100040f54: 4e66d718    	fadd.2d	v24, v24, v6
100040f58: 4fc59086    	fmul.2d	v6, v4, v5[0]
100040f5c: 4e66d739    	fadd.2d	v25, v25, v6
100040f60: 4fc59066    	fmul.2d	v6, v3, v5[0]
100040f64: 4e66d75a    	fadd.2d	v26, v26, v6
100040f68: 4fc59886    	fmul.2d	v6, v4, v5[1]
100040f6c: 4e66d77b    	fadd.2d	v27, v27, v6
100040f70: 4fc59865    	fmul.2d	v5, v3, v5[1]
100040f74: 4e65d79c    	fadd.2d	v28, v28, v5
100040f78: ad5314c6    	ldp	q6, q5, [x6, #608]
100040f7c: 4fc69087    	fmul.2d	v7, v4, v6[0]
100040f80: 4e67d694    	fadd.2d	v20, v20, v7
100040f84: 4fc69067    	fmul.2d	v7, v3, v6[0]
100040f88: 4e67d6d6    	fadd.2d	v22, v22, v7
100040f8c: 4fc69887    	fmul.2d	v7, v4, v6[1]
100040f90: 4e67d7bd    	fadd.2d	v29, v29, v7
100040f94: 4fc69866    	fmul.2d	v6, v3, v6[1]
100040f98: 4e66d7de    	fadd.2d	v30, v30, v6
100040f9c: 4fc59086    	fmul.2d	v6, v4, v5[0]
100040fa0: 4e66d7ff    	fadd.2d	v31, v31, v6
100040fa4: 4fc59066    	fmul.2d	v6, v3, v5[0]
100040fa8: 4e66d400    	fadd.2d	v0, v0, v6
100040fac: 4fc59884    	fmul.2d	v4, v4, v5[1]
100040fb0: 4e64d421    	fadd.2d	v1, v1, v4
100040fb4: 4fc59863    	fmul.2d	v3, v3, v5[1]
100040fb8: 4e63d442    	fadd.2d	v2, v2, v3
100040fbc: 3cc403e6    	ldur	q6, [sp, #64]
100040fc0: 3dc05be5    	ldr	q5, [sp, #352]
100040fc4: ad580cc4    	ldp	q4, q3, [x6, #768]
100040fc8: 4fc490c7    	fmul.2d	v7, v6, v4[0]
100040fcc: 4e67d673    	fadd.2d	v19, v19, v7
100040fd0: 4fc490a7    	fmul.2d	v7, v5, v4[0]
100040fd4: 4e67d6b5    	fadd.2d	v21, v21, v7
100040fd8: 4fc498c7    	fmul.2d	v7, v6, v4[1]
100040fdc: 4e67d6f7    	fadd.2d	v23, v23, v7
100040fe0: 4fc498a4    	fmul.2d	v4, v5, v4[1]
100040fe4: 4e64d718    	fadd.2d	v24, v24, v4
100040fe8: 4fc390c4    	fmul.2d	v4, v6, v3[0]
100040fec: 4e64d739    	fadd.2d	v25, v25, v4
100040ff0: 4fc390a4    	fmul.2d	v4, v5, v3[0]
100040ff4: 4e64d75a    	fadd.2d	v26, v26, v4
100040ff8: 4fc398c4    	fmul.2d	v4, v6, v3[1]
100040ffc: 4e64d77b    	fadd.2d	v27, v27, v4
100041000: 4fc398a3    	fmul.2d	v3, v5, v3[1]
100041004: 4e63d79c    	fadd.2d	v28, v28, v3
100041008: ad591cce    	ldp	q14, q7, [x6, #800]
10004100c: 4fce90c3    	fmul.2d	v3, v6, v14[0]
100041010: 4e63d683    	fadd.2d	v3, v20, v3
100041014: 4fce90b4    	fmul.2d	v20, v5, v14[0]
100041018: 4e74d6c4    	fadd.2d	v4, v22, v20
10004101c: 4fce98d4    	fmul.2d	v20, v6, v14[1]
100041020: 4e74d7bd    	fadd.2d	v29, v29, v20
100041024: 4fce98b4    	fmul.2d	v20, v5, v14[1]
100041028: 4e74d7de    	fadd.2d	v30, v30, v20
10004102c: 4fc790d4    	fmul.2d	v20, v6, v7[0]
100041030: 4e74d7ff    	fadd.2d	v31, v31, v20
100041034: 4fc790b4    	fmul.2d	v20, v5, v7[0]
100041038: 4e74d400    	fadd.2d	v0, v0, v20
10004103c: 4fc798d4    	fmul.2d	v20, v6, v7[1]
100041040: 4e74d421    	fadd.2d	v1, v1, v20
100041044: 4fc798b4    	fmul.2d	v20, v5, v7[1]
100041048: 4e74d442    	fadd.2d	v2, v2, v20
10004104c: 3cc503e6    	ldur	q6, [sp, #80]
100041050: 3dc05fe5    	ldr	q5, [sp, #368]
100041054: ad5e1cd6    	ldp	q22, q7, [x6, #960]
100041058: 4fd690d4    	fmul.2d	v20, v6, v22[0]
10004105c: 4e74d673    	fadd.2d	v19, v19, v20
100041060: 4fd690b4    	fmul.2d	v20, v5, v22[0]
100041064: 4e74d6b4    	fadd.2d	v20, v21, v20
100041068: 4fd698d5    	fmul.2d	v21, v6, v22[1]
10004106c: 4e75d6f5    	fadd.2d	v21, v23, v21
100041070: 4fd698b6    	fmul.2d	v22, v5, v22[1]
100041074: 4e76d716    	fadd.2d	v22, v24, v22
100041078: 4fc790d7    	fmul.2d	v23, v6, v7[0]
10004107c: 4e77d737    	fadd.2d	v23, v25, v23
100041080: 4fc790b8    	fmul.2d	v24, v5, v7[0]
100041084: 4e78d758    	fadd.2d	v24, v26, v24
100041088: 4fc798d9    	fmul.2d	v25, v6, v7[1]
10004108c: 4e79d779    	fadd.2d	v25, v27, v25
100041090: 4fc798ba    	fmul.2d	v26, v5, v7[1]
100041094: 4e7ad79a    	fadd.2d	v26, v28, v26
100041098: ad5f1ccc    	ldp	q12, q7, [x6, #992]
10004109c: 4fcc90db    	fmul.2d	v27, v6, v12[0]
1000410a0: 4e7bd47b    	fadd.2d	v27, v3, v27
1000410a4: 4fcc90bc    	fmul.2d	v28, v5, v12[0]
1000410a8: 4e7cd49c    	fadd.2d	v28, v4, v28
1000410ac: 4fcc98c3    	fmul.2d	v3, v6, v12[1]
1000410b0: 4e63d7bd    	fadd.2d	v29, v29, v3
1000410b4: 4fcc98a3    	fmul.2d	v3, v5, v12[1]
1000410b8: 4e63d7de    	fadd.2d	v30, v30, v3
1000410bc: 4fc790c3    	fmul.2d	v3, v6, v7[0]
1000410c0: 4e63d7ff    	fadd.2d	v31, v31, v3
1000410c4: 4fc790a3    	fmul.2d	v3, v5, v7[0]
1000410c8: 4e63d400    	fadd.2d	v0, v0, v3
1000410cc: 4fc798c3    	fmul.2d	v3, v6, v7[1]
1000410d0: 4e63d421    	fadd.2d	v1, v1, v3
1000410d4: 4fc798a3    	fmul.2d	v3, v5, v7[1]
1000410d8: 4e63d442    	fadd.2d	v2, v2, v3
1000410dc: 3cc603e4    	ldur	q4, [sp, #96]
1000410e0: 3dc063e3    	ldr	q3, [sp, #384]
1000410e4: 911200cd    	add	x13, x6, #1152
1000410e8: ad4015a6    	ldp	q6, q5, [x13]
1000410ec: 4fc69087    	fmul.2d	v7, v4, v6[0]
1000410f0: 4e67d673    	fadd.2d	v19, v19, v7
1000410f4: 4fc69067    	fmul.2d	v7, v3, v6[0]
1000410f8: 4e67d694    	fadd.2d	v20, v20, v7
1000410fc: 4fc69887    	fmul.2d	v7, v4, v6[1]
100041100: 4e67d6b5    	fadd.2d	v21, v21, v7
100041104: 4fc69866    	fmul.2d	v6, v3, v6[1]
100041108: 4e66d6d6    	fadd.2d	v22, v22, v6
10004110c: 4fc59086    	fmul.2d	v6, v4, v5[0]
100041110: 4e66d6f7    	fadd.2d	v23, v23, v6
100041114: 4fc59066    	fmul.2d	v6, v3, v5[0]
100041118: 4e66d718    	fadd.2d	v24, v24, v6
10004111c: 4fc59886    	fmul.2d	v6, v4, v5[1]
100041120: 4e66d739    	fadd.2d	v25, v25, v6
100041124: 4fc59865    	fmul.2d	v5, v3, v5[1]
100041128: 4e65d75a    	fadd.2d	v26, v26, v5
10004112c: ad4115a6    	ldp	q6, q5, [x13, #32]
100041130: 4fc69087    	fmul.2d	v7, v4, v6[0]
100041134: 4e67d77b    	fadd.2d	v27, v27, v7
100041138: 4fc69067    	fmul.2d	v7, v3, v6[0]
10004113c: 4e67d79c    	fadd.2d	v28, v28, v7
100041140: 4fc69887    	fmul.2d	v7, v4, v6[1]
100041144: 4e67d7bd    	fadd.2d	v29, v29, v7
100041148: 4fc69866    	fmul.2d	v6, v3, v6[1]
10004114c: 4e66d7de    	fadd.2d	v30, v30, v6
100041150: 4fc59086    	fmul.2d	v6, v4, v5[0]
100041154: 4e66d7ff    	fadd.2d	v31, v31, v6
100041158: 4fc59066    	fmul.2d	v6, v3, v5[0]
10004115c: 4e66d400    	fadd.2d	v0, v0, v6
100041160: 4fc59884    	fmul.2d	v4, v4, v5[1]
100041164: 4e64d421    	fadd.2d	v1, v1, v4
100041168: 4fc59863    	fmul.2d	v3, v3, v5[1]
10004116c: 4e63d442    	fadd.2d	v2, v2, v3
100041170: 3cc703e4    	ldur	q4, [sp, #112]
100041174: 3dc067e3    	ldr	q3, [sp, #400]
100041178: ad4615a6    	ldp	q6, q5, [x13, #192]
10004117c: 4fc69087    	fmul.2d	v7, v4, v6[0]
100041180: 4e67d673    	fadd.2d	v19, v19, v7
100041184: 4fc69067    	fmul.2d	v7, v3, v6[0]
100041188: 4e67d694    	fadd.2d	v20, v20, v7
10004118c: 4fc69887    	fmul.2d	v7, v4, v6[1]
100041190: 4e67d6b5    	fadd.2d	v21, v21, v7
100041194: 4fc69866    	fmul.2d	v6, v3, v6[1]
100041198: 4e66d6d6    	fadd.2d	v22, v22, v6
10004119c: 4fc59086    	fmul.2d	v6, v4, v5[0]
1000411a0: 4e66d6f7    	fadd.2d	v23, v23, v6
1000411a4: 4fc59066    	fmul.2d	v6, v3, v5[0]
1000411a8: 4e66d718    	fadd.2d	v24, v24, v6
1000411ac: 4fc59886    	fmul.2d	v6, v4, v5[1]
1000411b0: 4e66d739    	fadd.2d	v25, v25, v6
1000411b4: 4fc59865    	fmul.2d	v5, v3, v5[1]
1000411b8: 4e65d75a    	fadd.2d	v26, v26, v5
1000411bc: ad4715a6    	ldp	q6, q5, [x13, #224]
1000411c0: 4fc69087    	fmul.2d	v7, v4, v6[0]
1000411c4: 4e67d77b    	fadd.2d	v27, v27, v7
1000411c8: 4fc69067    	fmul.2d	v7, v3, v6[0]
1000411cc: 4e67d79c    	fadd.2d	v28, v28, v7
1000411d0: 4fc69887    	fmul.2d	v7, v4, v6[1]
1000411d4: 4e67d7bd    	fadd.2d	v29, v29, v7
1000411d8: 4fc69866    	fmul.2d	v6, v3, v6[1]
1000411dc: 4e66d7de    	fadd.2d	v30, v30, v6
1000411e0: 4fc59086    	fmul.2d	v6, v4, v5[0]
1000411e4: 4e66d7ff    	fadd.2d	v31, v31, v6
1000411e8: 4fc59066    	fmul.2d	v6, v3, v5[0]
1000411ec: 4e66d400    	fadd.2d	v0, v0, v6
1000411f0: 4fc59884    	fmul.2d	v4, v4, v5[1]
1000411f4: 4e64d421    	fadd.2d	v1, v1, v4
1000411f8: 4fc59863    	fmul.2d	v3, v3, v5[1]
1000411fc: 4e63d442    	fadd.2d	v2, v2, v3
100041200: 3cc803e4    	ldur	q4, [sp, #128]
100041204: 3dc06be3    	ldr	q3, [sp, #416]
100041208: ad4c15a6    	ldp	q6, q5, [x13, #384]
10004120c: 4fc69087    	fmul.2d	v7, v4, v6[0]
100041210: 4e67d667    	fadd.2d	v7, v19, v7
100041214: 4fc69073    	fmul.2d	v19, v3, v6[0]
100041218: 4e73d693    	fadd.2d	v19, v20, v19
10004121c: 4fc69894    	fmul.2d	v20, v4, v6[1]
100041220: 4e74d6b4    	fadd.2d	v20, v21, v20
100041224: 4fc69875    	fmul.2d	v21, v3, v6[1]
100041228: 4e75d6d5    	fadd.2d	v21, v22, v21
10004122c: 4fc59096    	fmul.2d	v22, v4, v5[0]
100041230: 4e76d6f6    	fadd.2d	v22, v23, v22
100041234: 4fc59077    	fmul.2d	v23, v3, v5[0]
100041238: 4e77d717    	fadd.2d	v23, v24, v23
10004123c: 4fc59898    	fmul.2d	v24, v4, v5[1]
100041240: 4e78d738    	fadd.2d	v24, v25, v24
100041244: 4fc59879    	fmul.2d	v25, v3, v5[1]
100041248: 4e79d759    	fadd.2d	v25, v26, v25
10004124c: ad4d15a8    	ldp	q8, q5, [x13, #416]
100041250: 4fc89086    	fmul.2d	v6, v4, v8[0]
100041254: 4e66d766    	fadd.2d	v6, v27, v6
100041258: 4fc8907a    	fmul.2d	v26, v3, v8[0]
10004125c: 4e7ad79a    	fadd.2d	v26, v28, v26
100041260: 4fc8989b    	fmul.2d	v27, v4, v8[1]
100041264: 4e7bd7bb    	fadd.2d	v27, v29, v27
100041268: 4fc8987c    	fmul.2d	v28, v3, v8[1]
10004126c: 4e7cd7dc    	fadd.2d	v28, v30, v28
100041270: 4fc5909d    	fmul.2d	v29, v4, v5[0]
100041274: 4e7dd7fd    	fadd.2d	v29, v31, v29
100041278: 4fc5907e    	fmul.2d	v30, v3, v5[0]
10004127c: 4e7ed41e    	fadd.2d	v30, v0, v30
100041280: 4fc5989f    	fmul.2d	v31, v4, v5[1]
100041284: 4e7fd43f    	fadd.2d	v31, v1, v31
100041288: 4fc59860    	fmul.2d	v0, v3, v5[1]
10004128c: 4e60d440    	fadd.2d	v0, v2, v0
100041290: 3cc903e2    	ldur	q2, [sp, #144]
100041294: 3dc06fe1    	ldr	q1, [sp, #432]
100041298: ad520da4    	ldp	q4, q3, [x13, #576]
10004129c: 4fc49045    	fmul.2d	v5, v2, v4[0]
1000412a0: 4e65d4e5    	fadd.2d	v5, v7, v5
1000412a4: 4fc49027    	fmul.2d	v7, v1, v4[0]
1000412a8: 4e67d667    	fadd.2d	v7, v19, v7
1000412ac: 4fc49853    	fmul.2d	v19, v2, v4[1]
1000412b0: 4e73d693    	fadd.2d	v19, v20, v19
1000412b4: 4fc49834    	fmul.2d	v20, v1, v4[1]
1000412b8: 4e74d6b4    	fadd.2d	v20, v21, v20
1000412bc: 4fc39055    	fmul.2d	v21, v2, v3[0]
1000412c0: 4e75d6d5    	fadd.2d	v21, v22, v21
1000412c4: 4fc39036    	fmul.2d	v22, v1, v3[0]
1000412c8: 4e76d6f6    	fadd.2d	v22, v23, v22
1000412cc: 4fc39857    	fmul.2d	v23, v2, v3[1]
1000412d0: 4e77d717    	fadd.2d	v23, v24, v23
1000412d4: 4fc39838    	fmul.2d	v24, v1, v3[1]
1000412d8: 4e78d738    	fadd.2d	v24, v25, v24
1000412dc: ad530da8    	ldp	q8, q3, [x13, #608]
1000412e0: 4fc89044    	fmul.2d	v4, v2, v8[0]
1000412e4: 4e64d4c4    	fadd.2d	v4, v6, v4
1000412e8: 4fc89026    	fmul.2d	v6, v1, v8[0]
1000412ec: 4e66d746    	fadd.2d	v6, v26, v6
1000412f0: 4fc89859    	fmul.2d	v25, v2, v8[1]
1000412f4: 4e79d779    	fadd.2d	v25, v27, v25
1000412f8: 4fc8983a    	fmul.2d	v26, v1, v8[1]
1000412fc: 4e7ad79a    	fadd.2d	v26, v28, v26
100041300: 4fc3905b    	fmul.2d	v27, v2, v3[0]
100041304: 4e7bd7bb    	fadd.2d	v27, v29, v27
100041308: 4fc3903c    	fmul.2d	v28, v1, v3[0]
10004130c: 4e7cd7dc    	fadd.2d	v28, v30, v28
100041310: 4fc3985d    	fmul.2d	v29, v2, v3[1]
100041314: 4e7dd7fd    	fadd.2d	v29, v31, v29
100041318: 4fc3983e    	fmul.2d	v30, v1, v3[1]
10004131c: 4e7ed41e    	fadd.2d	v30, v0, v30
100041320: 3cca03e1    	ldur	q1, [sp, #160]
100041324: 3dc073e0    	ldr	q0, [sp, #448]
100041328: ad587da2    	ldp	q2, q31, [x13, #768]
10004132c: 4fc29023    	fmul.2d	v3, v1, v2[0]
100041330: 4e63d4a3    	fadd.2d	v3, v5, v3
100041334: 4fc29005    	fmul.2d	v5, v0, v2[0]
100041338: 4e65d4e5    	fadd.2d	v5, v7, v5
10004133c: 4fc29827    	fmul.2d	v7, v1, v2[1]
100041340: 4e67d667    	fadd.2d	v7, v19, v7
100041344: 4fc29813    	fmul.2d	v19, v0, v2[1]
100041348: 4e73d693    	fadd.2d	v19, v20, v19
10004134c: 4fdf9034    	fmul.2d	v20, v1, v31[0]
100041350: 4e74d6b4    	fadd.2d	v20, v21, v20
100041354: 4fdf9015    	fmul.2d	v21, v0, v31[0]
100041358: 4e75d6d5    	fadd.2d	v21, v22, v21
10004135c: 4fdf9836    	fmul.2d	v22, v1, v31[1]
100041360: 4e76d6f6    	fadd.2d	v22, v23, v22
100041364: 4fdf9817    	fmul.2d	v23, v0, v31[1]
100041368: 4e77d717    	fadd.2d	v23, v24, v23
10004136c: ad5909a8    	ldp	q8, q2, [x13, #800]
100041370: 4fc89038    	fmul.2d	v24, v1, v8[0]
100041374: 4e78d498    	fadd.2d	v24, v4, v24
100041378: 4fc89004    	fmul.2d	v4, v0, v8[0]
10004137c: 4e64d4df    	fadd.2d	v31, v6, v4
100041380: 4fc89824    	fmul.2d	v4, v1, v8[1]
100041384: 4e64d739    	fadd.2d	v25, v25, v4
100041388: 4fc89804    	fmul.2d	v4, v0, v8[1]
10004138c: 4e64d75a    	fadd.2d	v26, v26, v4
100041390: 4fc29024    	fmul.2d	v4, v1, v2[0]
100041394: 4e64d77b    	fadd.2d	v27, v27, v4
100041398: 4fc29004    	fmul.2d	v4, v0, v2[0]
10004139c: 4e64d79c    	fadd.2d	v28, v28, v4
1000413a0: 4fc29824    	fmul.2d	v4, v1, v2[1]
1000413a4: 4e64d7bd    	fadd.2d	v29, v29, v4
1000413a8: 4fc29802    	fmul.2d	v2, v0, v2[1]
1000413ac: 4e62d7de    	fadd.2d	v30, v30, v2
1000413b0: 3ccb03e9    	ldur	q9, [sp, #176]
1000413b4: 3dc077e8    	ldr	q8, [sp, #464]
1000413b8: ad5e01a4    	ldp	q4, q0, [x13, #960]
1000413bc: 4fc49121    	fmul.2d	v1, v9, v4[0]
1000413c0: 4e61d461    	fadd.2d	v1, v3, v1
1000413c4: 4fc49102    	fmul.2d	v2, v8, v4[0]
1000413c8: 4e62d4a2    	fadd.2d	v2, v5, v2
1000413cc: 4fc49923    	fmul.2d	v3, v9, v4[1]
1000413d0: 4e63d4e3    	fadd.2d	v3, v7, v3
1000413d4: 4fc49904    	fmul.2d	v4, v8, v4[1]
1000413d8: 4e64d664    	fadd.2d	v4, v19, v4
1000413dc: 4fc09125    	fmul.2d	v5, v9, v0[0]
1000413e0: 4e65d685    	fadd.2d	v5, v20, v5
1000413e4: 4fc09106    	fmul.2d	v6, v8, v0[0]
1000413e8: 4e66d6a6    	fadd.2d	v6, v21, v6
1000413ec: 4fc09927    	fmul.2d	v7, v9, v0[1]
1000413f0: 4e67d6c7    	fadd.2d	v7, v22, v7
1000413f4: 4fc09913    	fmul.2d	v19, v8, v0[1]
1000413f8: 4e73d6f3    	fadd.2d	v19, v23, v19
1000413fc: ad5f29b6    	ldp	q22, q10, [x13, #992]
100041400: 4fd69120    	fmul.2d	v0, v9, v22[0]
100041404: 4e60d700    	fadd.2d	v0, v24, v0
100041408: 4fd69114    	fmul.2d	v20, v8, v22[0]
10004140c: 4e74d7f4    	fadd.2d	v20, v31, v20
100041410: 4fd69935    	fmul.2d	v21, v9, v22[1]
100041414: 4e75d735    	fadd.2d	v21, v25, v21
100041418: 4fd69916    	fmul.2d	v22, v8, v22[1]
10004141c: 4e76d756    	fadd.2d	v22, v26, v22
100041420: 4fca9137    	fmul.2d	v23, v9, v10[0]
100041424: 4e77d777    	fadd.2d	v23, v27, v23
100041428: 4fca9118    	fmul.2d	v24, v8, v10[0]
10004142c: 4e78d798    	fadd.2d	v24, v28, v24
100041430: 4fca9939    	fmul.2d	v25, v9, v10[1]
100041434: 4e79d7b9    	fadd.2d	v25, v29, v25
100041438: 4fca991a    	fmul.2d	v26, v8, v10[1]
10004143c: 4e7ad7da    	fadd.2d	v26, v30, v26
100041440: 3ccc03fc    	ldur	q28, [sp, #192]
100041444: 3dc07bfb    	ldr	q27, [sp, #480]
100041448: 912400c6    	add	x6, x6, #2304
10004144c: ad4074de    	ldp	q30, q29, [x6]
100041450: 4fde939f    	fmul.2d	v31, v28, v30[0]
100041454: 4e7fd421    	fadd.2d	v1, v1, v31
100041458: 4fde937f    	fmul.2d	v31, v27, v30[0]
10004145c: 4e7fd442    	fadd.2d	v2, v2, v31
100041460: 4fde9b9f    	fmul.2d	v31, v28, v30[1]
100041464: 4e7fd463    	fadd.2d	v3, v3, v31
100041468: 4fde9b7e    	fmul.2d	v30, v27, v30[1]
10004146c: 4e7ed484    	fadd.2d	v4, v4, v30
100041470: 4fdd939e    	fmul.2d	v30, v28, v29[0]
100041474: 4e7ed4a5    	fadd.2d	v5, v5, v30
100041478: 4fdd937e    	fmul.2d	v30, v27, v29[0]
10004147c: 4e7ed4c6    	fadd.2d	v6, v6, v30
100041480: 4fdd9b9e    	fmul.2d	v30, v28, v29[1]
100041484: 4e7ed4e7    	fadd.2d	v7, v7, v30
100041488: 4fdd9b7d    	fmul.2d	v29, v27, v29[1]
10004148c: 4e7dd673    	fadd.2d	v19, v19, v29
100041490: ad4174de    	ldp	q30, q29, [x6, #32]
100041494: 4fde939f    	fmul.2d	v31, v28, v30[0]
100041498: 4e7fd400    	fadd.2d	v0, v0, v31
10004149c: 4fde937f    	fmul.2d	v31, v27, v30[0]
1000414a0: 4e7fd694    	fadd.2d	v20, v20, v31
1000414a4: 4fde9b9f    	fmul.2d	v31, v28, v30[1]
1000414a8: 4e7fd6b5    	fadd.2d	v21, v21, v31
1000414ac: 4fde9b7e    	fmul.2d	v30, v27, v30[1]
1000414b0: 4e7ed6d6    	fadd.2d	v22, v22, v30
1000414b4: 4fdd939e    	fmul.2d	v30, v28, v29[0]
1000414b8: 4e7ed6f7    	fadd.2d	v23, v23, v30
1000414bc: 4fdd937e    	fmul.2d	v30, v27, v29[0]
1000414c0: 4e7ed718    	fadd.2d	v24, v24, v30
1000414c4: 4fdd9b9c    	fmul.2d	v28, v28, v29[1]
1000414c8: 4e7cd739    	fadd.2d	v25, v25, v28
1000414cc: 4fdd9b7b    	fmul.2d	v27, v27, v29[1]
1000414d0: 4e7bd75a    	fadd.2d	v26, v26, v27
1000414d4: 3ccd03fc    	ldur	q28, [sp, #208]
1000414d8: 3dc07ffb    	ldr	q27, [sp, #496]
1000414dc: ad4674de    	ldp	q30, q29, [x6, #192]
1000414e0: 4fde939f    	fmul.2d	v31, v28, v30[0]
1000414e4: 4e7fd421    	fadd.2d	v1, v1, v31
1000414e8: 4fde937f    	fmul.2d	v31, v27, v30[0]
1000414ec: 4e7fd442    	fadd.2d	v2, v2, v31
1000414f0: 4fde9b9f    	fmul.2d	v31, v28, v30[1]
1000414f4: 4e7fd463    	fadd.2d	v3, v3, v31
1000414f8: 4fde9b7e    	fmul.2d	v30, v27, v30[1]
1000414fc: 4e7ed484    	fadd.2d	v4, v4, v30
100041500: 4fdd939e    	fmul.2d	v30, v28, v29[0]
100041504: 4e7ed4a5    	fadd.2d	v5, v5, v30
100041508: 4fdd937e    	fmul.2d	v30, v27, v29[0]
10004150c: 4e7ed4c6    	fadd.2d	v6, v6, v30
100041510: 4fdd9b9e    	fmul.2d	v30, v28, v29[1]
100041514: 4e7ed4e7    	fadd.2d	v7, v7, v30
100041518: 4fdd9b7d    	fmul.2d	v29, v27, v29[1]
10004151c: 4e7dd673    	fadd.2d	v19, v19, v29
100041520: ad4774de    	ldp	q30, q29, [x6, #224]
100041524: 4fde939f    	fmul.2d	v31, v28, v30[0]
100041528: 4e7fd400    	fadd.2d	v0, v0, v31
10004152c: 4fde937f    	fmul.2d	v31, v27, v30[0]
100041530: 4e7fd694    	fadd.2d	v20, v20, v31
100041534: 4fde9b9f    	fmul.2d	v31, v28, v30[1]
100041538: 4e7fd6b5    	fadd.2d	v21, v21, v31
10004153c: 4fde9b7e    	fmul.2d	v30, v27, v30[1]
100041540: 4e7ed6d6    	fadd.2d	v22, v22, v30
100041544: 4fdd939e    	fmul.2d	v30, v28, v29[0]
100041548: 4e7ed6f7    	fadd.2d	v23, v23, v30
10004154c: 4fdd937e    	fmul.2d	v30, v27, v29[0]
100041550: 4e7ed718    	fadd.2d	v24, v24, v30
100041554: 4fdd9b9c    	fmul.2d	v28, v28, v29[1]
100041558: 4e7cd739    	fadd.2d	v25, v25, v28
10004155c: 4fdd9b7b    	fmul.2d	v27, v27, v29[1]
100041560: 4e7bd75a    	fadd.2d	v26, v26, v27
100041564: 3cce03fc    	ldur	q28, [sp, #224]
100041568: 3dc083fb    	ldr	q27, [sp, #512]
10004156c: ad4c74de    	ldp	q30, q29, [x6, #384]
100041570: 4fde939f    	fmul.2d	v31, v28, v30[0]
100041574: 4e7fd421    	fadd.2d	v1, v1, v31
100041578: 4fde937f    	fmul.2d	v31, v27, v30[0]
10004157c: 4e7fd442    	fadd.2d	v2, v2, v31
100041580: 4fde9b9f    	fmul.2d	v31, v28, v30[1]
100041584: 4e7fd463    	fadd.2d	v3, v3, v31
100041588: 4fde9b7e    	fmul.2d	v30, v27, v30[1]
10004158c: 4e7ed484    	fadd.2d	v4, v4, v30
100041590: 4fdd939e    	fmul.2d	v30, v28, v29[0]
100041594: 4e7ed4a5    	fadd.2d	v5, v5, v30
100041598: 4fdd937e    	fmul.2d	v30, v27, v29[0]
10004159c: 4e7ed4c6    	fadd.2d	v6, v6, v30
1000415a0: 4fdd9b9e    	fmul.2d	v30, v28, v29[1]
1000415a4: 4e7ed4e7    	fadd.2d	v7, v7, v30
1000415a8: 4fdd9b7d    	fmul.2d	v29, v27, v29[1]
1000415ac: 4e7dd673    	fadd.2d	v19, v19, v29
1000415b0: ad4d74de    	ldp	q30, q29, [x6, #416]
1000415b4: 4fde939f    	fmul.2d	v31, v28, v30[0]
1000415b8: 4e7fd400    	fadd.2d	v0, v0, v31
1000415bc: 4fde937f    	fmul.2d	v31, v27, v30[0]
1000415c0: 4e7fd694    	fadd.2d	v20, v20, v31
1000415c4: 4fde9b9f    	fmul.2d	v31, v28, v30[1]
1000415c8: 4e7fd6b5    	fadd.2d	v21, v21, v31
1000415cc: 4fde9b7e    	fmul.2d	v30, v27, v30[1]
1000415d0: 4e7ed6d6    	fadd.2d	v22, v22, v30
1000415d4: 4fdd939e    	fmul.2d	v30, v28, v29[0]
1000415d8: 4e7ed6f7    	fadd.2d	v23, v23, v30
1000415dc: 4fdd937e    	fmul.2d	v30, v27, v29[0]
1000415e0: 4e7ed718    	fadd.2d	v24, v24, v30
1000415e4: 4fdd9b9c    	fmul.2d	v28, v28, v29[1]
1000415e8: 4e7cd739    	fadd.2d	v25, v25, v28
1000415ec: 4fdd9b7b    	fmul.2d	v27, v27, v29[1]
1000415f0: 4e7bd75a    	fadd.2d	v26, v26, v27
1000415f4: 3ccf03fc    	ldur	q28, [sp, #240]
1000415f8: 3dc087fb    	ldr	q27, [sp, #528]
1000415fc: ad5274de    	ldp	q30, q29, [x6, #576]
100041600: 4fde939f    	fmul.2d	v31, v28, v30[0]
100041604: 4e7fd421    	fadd.2d	v1, v1, v31
100041608: 4fde937f    	fmul.2d	v31, v27, v30[0]
10004160c: 4e7fd442    	fadd.2d	v2, v2, v31
100041610: 4fde9b9f    	fmul.2d	v31, v28, v30[1]
100041614: 4e7fd463    	fadd.2d	v3, v3, v31
100041618: 4fde9b7e    	fmul.2d	v30, v27, v30[1]
10004161c: 4e7ed484    	fadd.2d	v4, v4, v30
100041620: 4fdd939e    	fmul.2d	v30, v28, v29[0]
100041624: 4e7ed4a5    	fadd.2d	v5, v5, v30
100041628: 4fdd937e    	fmul.2d	v30, v27, v29[0]
10004162c: 4e7ed4c6    	fadd.2d	v6, v6, v30
100041630: 4fdd9b9e    	fmul.2d	v30, v28, v29[1]
100041634: 4e7ed4e7    	fadd.2d	v7, v7, v30
100041638: 4fdd9b7d    	fmul.2d	v29, v27, v29[1]
10004163c: 4e7dd673    	fadd.2d	v19, v19, v29
100041640: ad5374de    	ldp	q30, q29, [x6, #608]
100041644: 4fde939f    	fmul.2d	v31, v28, v30[0]
100041648: 4e7fd400    	fadd.2d	v0, v0, v31
10004164c: 4fde937f    	fmul.2d	v31, v27, v30[0]
100041650: 4e7fd694    	fadd.2d	v20, v20, v31
100041654: 4fde9b9f    	fmul.2d	v31, v28, v30[1]
100041658: 4e7fd6b5    	fadd.2d	v21, v21, v31
10004165c: 4fde9b7e    	fmul.2d	v30, v27, v30[1]
100041660: 4e7ed6d6    	fadd.2d	v22, v22, v30
100041664: 4fdd939e    	fmul.2d	v30, v28, v29[0]
100041668: 4e7ed6f7    	fadd.2d	v23, v23, v30
10004166c: 4fdd937e    	fmul.2d	v30, v27, v29[0]
100041670: 4e7ed718    	fadd.2d	v24, v24, v30
100041674: 4fdd9b9c    	fmul.2d	v28, v28, v29[1]
100041678: 4e7cd739    	fadd.2d	v25, v25, v28
10004167c: 4fdd9b7b    	fmul.2d	v27, v27, v29[1]
100041680: 4e7bd75a    	fadd.2d	v26, v26, v27
100041684: 3dc043ff    	ldr	q31, [sp, #256]
100041688: 3dc08be8    	ldr	q8, [sp, #544]
10004168c: ad5874db    	ldp	q27, q29, [x6, #768]
100041690: 4fdb93fc    	fmul.2d	v28, v31, v27[0]
100041694: 4e7cd421    	fadd.2d	v1, v1, v28
100041698: 4fdb911c    	fmul.2d	v28, v8, v27[0]
10004169c: 4e7cd442    	fadd.2d	v2, v2, v28
1000416a0: 4fdb9bfc    	fmul.2d	v28, v31, v27[1]
1000416a4: 4e7cd463    	fadd.2d	v3, v3, v28
1000416a8: 4fdb991b    	fmul.2d	v27, v8, v27[1]
1000416ac: 4e7bd49b    	fadd.2d	v27, v4, v27
1000416b0: 4fdd93e4    	fmul.2d	v4, v31, v29[0]
1000416b4: 4e64d4bc    	fadd.2d	v28, v5, v4
1000416b8: 4fdd9104    	fmul.2d	v4, v8, v29[0]
1000416bc: 4e64d4c6    	fadd.2d	v6, v6, v4
1000416c0: 4fdd9be4    	fmul.2d	v4, v31, v29[1]
1000416c4: 4e64d4e7    	fadd.2d	v7, v7, v4
1000416c8: 4fdd9904    	fmul.2d	v4, v8, v29[1]
1000416cc: 4e64d673    	fadd.2d	v19, v19, v4
1000416d0: ad5910c5    	ldp	q5, q4, [x6, #800]
1000416d4: 4fc593fd    	fmul.2d	v29, v31, v5[0]
1000416d8: 4e7dd400    	fadd.2d	v0, v0, v29
1000416dc: 4fc5911d    	fmul.2d	v29, v8, v5[0]
1000416e0: 4e7dd694    	fadd.2d	v20, v20, v29
1000416e4: 4fc59bfd    	fmul.2d	v29, v31, v5[1]
1000416e8: 4e7dd6b5    	fadd.2d	v21, v21, v29
1000416ec: 4fc59905    	fmul.2d	v5, v8, v5[1]
1000416f0: 4e65d6d6    	fadd.2d	v22, v22, v5
1000416f4: 4fc493e5    	fmul.2d	v5, v31, v4[0]
1000416f8: 4e65d6fd    	fadd.2d	v29, v23, v5
1000416fc: 4fc49105    	fmul.2d	v5, v8, v4[0]
100041700: 4e65d71e    	fadd.2d	v30, v24, v5
100041704: 4fc49be5    	fmul.2d	v5, v31, v4[1]
100041708: 4e65d73f    	fadd.2d	v31, v25, v5
10004170c: 4fc49904    	fmul.2d	v4, v8, v4[1]
100041710: 4e64d748    	fadd.2d	v8, v26, v4
100041714: 3dc047ea    	ldr	q10, [sp, #272]
100041718: 3dc08fe9    	ldr	q9, [sp, #560]
10004171c: ad5e2cc5    	ldp	q5, q11, [x6, #960]
100041720: 4fc59144    	fmul.2d	v4, v10, v5[0]
100041724: 4e64d437    	fadd.2d	v23, v1, v4
100041728: 4fc59121    	fmul.2d	v1, v9, v5[0]
10004172c: 4e61d444    	fadd.2d	v4, v2, v1
100041730: 4fc59941    	fmul.2d	v1, v10, v5[1]
100041734: 4e61d478    	fadd.2d	v24, v3, v1
100041738: 4fc59921    	fmul.2d	v1, v9, v5[1]
10004173c: 4e61d765    	fadd.2d	v5, v27, v1
100041740: 4fcb9141    	fmul.2d	v1, v10, v11[0]
100041744: 4e61d799    	fadd.2d	v25, v28, v1
100041748: 4fcb9121    	fmul.2d	v1, v9, v11[0]
10004174c: 4e61d4c6    	fadd.2d	v6, v6, v1
100041750: 4fcb9941    	fmul.2d	v1, v10, v11[1]
100041754: 4e61d4fa    	fadd.2d	v26, v7, v1
100041758: 4fcb9921    	fmul.2d	v1, v9, v11[1]
10004175c: 4e61d667    	fadd.2d	v7, v19, v1
100041760: ad5f0cc1    	ldp	q1, q3, [x6, #992]
100041764: 4fc19142    	fmul.2d	v2, v10, v1[0]
100041768: 4e62d413    	fadd.2d	v19, v0, v2
10004176c: 4fc19120    	fmul.2d	v0, v9, v1[0]
100041770: 4e60d680    	fadd.2d	v0, v20, v0
100041774: 4fc19942    	fmul.2d	v2, v10, v1[1]
100041778: 4e62d6b4    	fadd.2d	v20, v21, v2
10004177c: 4fc19921    	fmul.2d	v1, v9, v1[1]
100041780: 4e61d6c1    	fadd.2d	v1, v22, v1
100041784: 4fc39142    	fmul.2d	v2, v10, v3[0]
100041788: 4e62d7b5    	fadd.2d	v21, v29, v2
10004178c: 4fc39122    	fmul.2d	v2, v9, v3[0]
100041790: 4e62d7c2    	fadd.2d	v2, v30, v2
100041794: 4fc39956    	fmul.2d	v22, v10, v3[1]
100041798: 4e76d7f6    	fadd.2d	v22, v31, v22
10004179c: 4fc39923    	fmul.2d	v3, v9, v3[1]
1000417a0: 4e63d503    	fadd.2d	v3, v8, v3
1000417a4: 3ce56abb    	ldr	q27, [x21, x5]
1000417a8: 91000881    	add	x1, x4, #2
1000417ac: d37df021    	lsl	x1, x1, #3
1000417b0: 3ce16abc    	ldr	q28, [x21, x1]
1000417b4: 4ed81afd    	uzp1.2d	v29, v23, v24
1000417b8: 6e7bde5b    	fmul.2d	v27, v18, v27
1000417bc: 4e7bd7bb    	fadd.2d	v27, v29, v27
1000417c0: 4eda1b3d    	uzp1.2d	v29, v25, v26
1000417c4: 6e7cde5c    	fmul.2d	v28, v18, v28
1000417c8: 4e7cd7bc    	fadd.2d	v28, v29, v28
1000417cc: 8b040c61    	add	x1, x3, x4, lsl #3
1000417d0: ad00703b    	stp	q27, q28, [x1]
1000417d4: 91006081    	add	x1, x4, #24
1000417d8: d37df025    	lsl	x5, x1, #3
1000417dc: 3ce56abb    	ldr	q27, [x21, x5]
1000417e0: 91006885    	add	x5, x4, #26
1000417e4: d37df0a5    	lsl	x5, x5, #3
1000417e8: 3ce56abc    	ldr	q28, [x21, x5]
1000417ec: 4ed85af7    	uzp2.2d	v23, v23, v24
1000417f0: 6e7bde58    	fmul.2d	v24, v18, v27
1000417f4: 4e78d6f7    	fadd.2d	v23, v23, v24
1000417f8: 4eda5b38    	uzp2.2d	v24, v25, v26
1000417fc: 6e7cde59    	fmul.2d	v25, v18, v28
100041800: 4e79d718    	fadd.2d	v24, v24, v25
100041804: 8b010c61    	add	x1, x3, x1, lsl #3
100041808: ad006037    	stp	q23, q24, [x1]
10004180c: 91001081    	add	x1, x4, #4
100041810: d37df025    	lsl	x5, x1, #3
100041814: 3ce56ab7    	ldr	q23, [x21, x5]
100041818: 91001885    	add	x5, x4, #6
10004181c: d37df0a5    	lsl	x5, x5, #3
100041820: 3ce56ab8    	ldr	q24, [x21, x5]
100041824: 4ed41a79    	uzp1.2d	v25, v19, v20
100041828: 6e77de57    	fmul.2d	v23, v18, v23
10004182c: 4e77d737    	fadd.2d	v23, v25, v23
100041830: 4ed61ab9    	uzp1.2d	v25, v21, v22
100041834: 6e78de58    	fmul.2d	v24, v18, v24
100041838: 4e78d738    	fadd.2d	v24, v25, v24
10004183c: 8b010c61    	add	x1, x3, x1, lsl #3
100041840: ad006037    	stp	q23, q24, [x1]
100041844: 91007081    	add	x1, x4, #28
100041848: d37df025    	lsl	x5, x1, #3
10004184c: 3ce56ab7    	ldr	q23, [x21, x5]
100041850: 91007885    	add	x5, x4, #30
100041854: d37df0a5    	lsl	x5, x5, #3
100041858: 3ce56ab8    	ldr	q24, [x21, x5]
10004185c: 4ed45a73    	uzp2.2d	v19, v19, v20
100041860: 6e77de54    	fmul.2d	v20, v18, v23
100041864: 4e74d673    	fadd.2d	v19, v19, v20
100041868: 4ed65ab4    	uzp2.2d	v20, v21, v22
10004186c: 6e78de55    	fmul.2d	v21, v18, v24
100041870: 4e75d694    	fadd.2d	v20, v20, v21
100041874: 8b010c61    	add	x1, x3, x1, lsl #3
100041878: ad005033    	stp	q19, q20, [x1]
10004187c: 9100c081    	add	x1, x4, #48
100041880: d37df025    	lsl	x5, x1, #3
100041884: 3ce56ab3    	ldr	q19, [x21, x5]
100041888: 9100c885    	add	x5, x4, #50
10004188c: d37df0a5    	lsl	x5, x5, #3
100041890: 3ce56ab4    	ldr	q20, [x21, x5]
100041894: 4ec51895    	uzp1.2d	v21, v4, v5
100041898: 6e73de53    	fmul.2d	v19, v18, v19
10004189c: 4e73d6b3    	fadd.2d	v19, v21, v19
1000418a0: 4ec718d5    	uzp1.2d	v21, v6, v7
1000418a4: 6e74de54    	fmul.2d	v20, v18, v20
1000418a8: 4e74d6b4    	fadd.2d	v20, v21, v20
1000418ac: 8b010c61    	add	x1, x3, x1, lsl #3
1000418b0: ad005033    	stp	q19, q20, [x1]
1000418b4: 91012081    	add	x1, x4, #72
1000418b8: d37df025    	lsl	x5, x1, #3
1000418bc: 3ce56ab3    	ldr	q19, [x21, x5]
1000418c0: 91012885    	add	x5, x4, #74
1000418c4: d37df0a5    	lsl	x5, x5, #3
1000418c8: 3ce56ab4    	ldr	q20, [x21, x5]
1000418cc: 4ec55884    	uzp2.2d	v4, v4, v5
1000418d0: 6e73de45    	fmul.2d	v5, v18, v19
1000418d4: 4e65d484    	fadd.2d	v4, v4, v5
1000418d8: 4ec758c5    	uzp2.2d	v5, v6, v7
1000418dc: 6e74de46    	fmul.2d	v6, v18, v20
1000418e0: 4e66d4a5    	fadd.2d	v5, v5, v6
1000418e4: 8b010c61    	add	x1, x3, x1, lsl #3
1000418e8: ad001424    	stp	q4, q5, [x1]
1000418ec: 9100d081    	add	x1, x4, #52
1000418f0: d37df025    	lsl	x5, x1, #3
1000418f4: 3ce56aa4    	ldr	q4, [x21, x5]
1000418f8: 9100d885    	add	x5, x4, #54
1000418fc: d37df0a5    	lsl	x5, x5, #3
100041900: 3ce56aa5    	ldr	q5, [x21, x5]
100041904: 4ec11806    	uzp1.2d	v6, v0, v1
100041908: 6e64de44    	fmul.2d	v4, v18, v4
10004190c: 4e64d4c4    	fadd.2d	v4, v6, v4
100041910: 4ec31846    	uzp1.2d	v6, v2, v3
100041914: 6e65de45    	fmul.2d	v5, v18, v5
100041918: 4e65d4c5    	fadd.2d	v5, v6, v5
10004191c: 8b010c61    	add	x1, x3, x1, lsl #3
100041920: ad001424    	stp	q4, q5, [x1]
100041924: 91013081    	add	x1, x4, #76
100041928: d37df025    	lsl	x5, x1, #3
10004192c: 3ce56aa4    	ldr	q4, [x21, x5]
100041930: 91013885    	add	x5, x4, #78
100041934: d37df0a5    	lsl	x5, x5, #3
100041938: 3ce56aa5    	ldr	q5, [x21, x5]
10004193c: 4ec15800    	uzp2.2d	v0, v0, v1
100041940: 6e64de41    	fmul.2d	v1, v18, v4
100041944: 4e61d400    	fadd.2d	v0, v0, v1
100041948: 4ec35841    	uzp2.2d	v1, v2, v3
10004194c: 6e65de42    	fmul.2d	v2, v18, v5
100041950: 4e62d421    	fadd.2d	v1, v1, v2
100041954: 8b010c61    	add	x1, x3, x1, lsl #3
100041958: ad000420    	stp	q0, q1, [x1]
10004195c: 91002084    	add	x4, x4, #8
100041960: f100609f    	cmp	x4, #24
100041964: 54ffa083    	b.lo	0x100040d74 <_mech_compact_borrowed_f64_packet_v1+0x4f4>
100041968: d1000442    	sub	x2, x2, #1
10004196c: 910b02d6    	add	x22, x22, #704
100041970: 910c0063    	add	x3, x3, #768
100041974: 910c02b5    	add	x21, x21, #768
100041978: b5ff8102    	cbnz	x2, 0x100040998 <_mech_compact_borrowed_f64_packet_v1+0x118>
10004197c: aa1903e2    	mov	x2, x25
100041980: f9000040    	str	x0, [x2]
100041984: d2803003    	mov	x3, #384
100041988: f9000443    	str	x3, [x2, #8]
10004198c: f9000843    	str	x3, [x2, #16]
100041990: d2800204    	mov	x4, #16
100041994: f9000c44    	str	x4, [x2, #24]
100041998: d2800305    	mov	x5, #24
10004199c: f9001045    	str	x5, [x2, #32]
1000419a0: aa0e03e1    	mov	x1, x14
1000419a4: f9001441    	str	x1, [x2, #40]
1000419a8: d2800001    	mov	x1, #0
1000419ac: aa0103e0    	mov	x0, x1
1000419b0: 910903ff    	add	sp, sp, #576
1000419b4: 6cc127e8    	ldp	d8, d9, [sp], #16
1000419b8: 6cc12fea    	ldp	d10, d11, [sp], #16
1000419bc: 6cc137ec    	ldp	d12, d13, [sp], #16
1000419c0: fc4107ee    	ldr	d14, [sp], #16
1000419c4: a8c153f3    	ldp	x19, x20, [sp], #16
1000419c8: a8c15bf5    	ldp	x21, x22, [sp], #16
1000419cc: a8c163f7    	ldp	x23, x24, [sp], #16
1000419d0: a8c16bf9    	ldp	x25, x26, [sp], #16
1000419d4: f84107fb    	ldr	x27, [sp], #16
1000419d8: a8c17bfd    	ldp	x29, x30, [sp], #16
1000419dc: d65f0fff    	retab
1000419e0: 97ffedc8    	bl	0x10003d100 <_mech_compact_generic_borrowed_product>
1000419e4: 910903ff    	add	sp, sp, #576
1000419e8: 6cc127e8    	ldp	d8, d9, [sp], #16
1000419ec: 6cc12fea    	ldp	d10, d11, [sp], #16
1000419f0: 6cc137ec    	ldp	d12, d13, [sp], #16
1000419f4: fc4107ee    	ldr	d14, [sp], #16
1000419f8: a8c153f3    	ldp	x19, x20, [sp], #16
1000419fc: a8c15bf5    	ldp	x21, x22, [sp], #16
100041a00: a8c163f7    	ldp	x23, x24, [sp], #16
100041a04: a8c16bf9    	ldp	x25, x26, [sp], #16
100041a08: f84107fb    	ldr	x27, [sp], #16
100041a0c: a8c17bfd    	ldp	x29, x30, [sp], #16
100041a10: d65f0fff    	retab
100041a14: aa1a03e0    	mov	x0, x26
100041a18: aa1b03e1    	mov	x1, x27
100041a1c: aa1903e2    	mov	x2, x25
100041a20: 17fffff0    	b	0x1000419e0 <_mech_compact_borrowed_f64_packet_v1+0x1160>
		...
100041a30: 00000010    	udf	#16
100041a34: 00000000    	udf	#0
100041a38: 00000016    	udf	#22
100041a3c: 00000000    	udf	#0
100041a40: 00000016    	udf	#22
100041a44: 00000000    	udf	#0
100041a48: 00000012    	udf	#18
100041a4c: 00000000    	udf	#0
100041a50: 00000012    	udf	#18
100041a54: 00000000    	udf	#0
100041a58: 00000018    	udf	#24
100041a5c: 00000000    	udf	#0
100041a60: 00000010    	udf	#16
100041a64: 00000000    	udf	#0
100041a68: 00000018    	udf	#24
100041a6c: 00000000    	udf	#0
