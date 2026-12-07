
/private/tmp/mech-polybench-shared-consumer-bands/all-entry/2mm/original/worker:	file format mach-o arm64

Disassembly of section __TEXT,__text:

000000010003fb80 <_mech_compact_borrowed_f64_packet_v1>:
10003fb80: d503237f    	pacibsp
10003fb84: a9bf7bfd    	stp	x29, x30, [sp, #-16]!
10003fb88: 910003fd    	mov	x29, sp
10003fb8c: f81f0ffb    	str	x27, [sp, #-16]!
10003fb90: a9bf6bf9    	stp	x25, x26, [sp, #-16]!
10003fb94: a9bf63f7    	stp	x23, x24, [sp, #-16]!
10003fb98: a9bf5bf5    	stp	x21, x22, [sp, #-16]!
10003fb9c: a9bf53f3    	stp	x19, x20, [sp, #-16]!
10003fba0: fc1f0fee    	str	d14, [sp, #-16]!
10003fba4: 6dbf37ec    	stp	d12, d13, [sp, #-16]!
10003fba8: 6dbf2fea    	stp	d10, d11, [sp, #-16]!
10003fbac: 6dbf27e8    	stp	d8, d9, [sp, #-16]!
10003fbb0: d10903ff    	sub	sp, sp, #576
10003fbb4: aa0203f9    	mov	x25, x2
10003fbb8: aa0003fa    	mov	x26, x0
10003fbbc: f9400036    	ldr	x22, [x1]
10003fbc0: f940042a    	ldr	x10, [x1, #8]
10003fbc4: 3cc18030    	ldur	q16, [x1, #24]
10003fbc8: f9401833    	ldr	x19, [x1, #48]
10003fbcc: f9401c2b    	ldr	x11, [x1, #56]
10003fbd0: 3cc48031    	ldur	q17, [x1, #72]
10003fbd4: f9403034    	ldr	x20, [x1, #96]
10003fbd8: f940342c    	ldr	x12, [x1, #104]
10003fbdc: 3cc78032    	ldur	q18, [x1, #120]
10003fbe0: f9404835    	ldr	x21, [x1, #144]
10003fbe4: f9404c2d    	ldr	x13, [x1, #152]
10003fbe8: 3cca8033    	ldur	q19, [x1, #168]
10003fbec: f9406038    	ldr	x24, [x1, #192]
10003fbf0: f9406437    	ldr	x23, [x1, #200]
10003fbf4: aa0103fb    	mov	x27, x1
10003fbf8: 9c0089d4    	ldr	q20, 0x100040d30 <_mech_compact_borrowed_f64_packet_v1+0x11b0>
10003fbfc: 6e341e10    	eor.16b	v16, v16, v20
10003fc00: 9c008a14    	ldr	q20, 0x100040d40 <_mech_compact_borrowed_f64_packet_v1+0x11c0>
10003fc04: 6e341e31    	eor.16b	v17, v17, v20
10003fc08: 4eb11e10    	orr.16b	v16, v16, v17
10003fc0c: 9c008a31    	ldr	q17, 0x100040d50 <_mech_compact_borrowed_f64_packet_v1+0x11d0>
10003fc10: 6e311e51    	eor.16b	v17, v18, v17
10003fc14: 4eb11e10    	orr.16b	v16, v16, v17
10003fc18: 9c008a51    	ldr	q17, 0x100040d60 <_mech_compact_borrowed_f64_packet_v1+0x11e0>
10003fc1c: 6e311e71    	eor.16b	v17, v19, v17
10003fc20: 4eb11e10    	orr.16b	v16, v16, v17
10003fc24: d2802c0e    	mov	x14, #352
10003fc28: ca0e014a    	eor	x10, x10, x14
10003fc2c: d280318e    	mov	x14, #396
10003fc30: ca0e016b    	eor	x11, x11, x14
10003fc34: aa0b014a    	orr	x10, x10, x11
10003fc38: d280360b    	mov	x11, #432
10003fc3c: ca0b018b    	eor	x11, x12, x11
10003fc40: aa0b014a    	orr	x10, x10, x11
10003fc44: d27905ab    	eor	x11, x13, #0x180
10003fc48: aa0b014a    	orr	x10, x10, x11
10003fc4c: 4e080d51    	dup.2d	v17, x10
10003fc50: 4eb11e10    	orr.16b	v16, v16, v17
10003fc54: 6eb0a610    	umaxp.4s	v16, v16, v16
10003fc58: 4e083e0b    	mov.d	x11, v16[0]
10003fc5c: b500842b    	cbnz	x11, 0x100040ce0 <_mech_compact_borrowed_f64_packet_v1+0x1160>
10003fc60: d2803001    	mov	x1, #384
10003fc64: b0fffe2b    	adrp	x11, 0x100004000 <_mech_compact_generic_borrowed_product+0x3778>
10003fc68: 912cf16b    	add	x11, x11, #2876
10003fc6c: d63f0160    	blr	x11
10003fc70: aa0103ee    	mov	x14, x1
10003fc74: b4008500    	cbz	x0, 0x100040d14 <_mech_compact_borrowed_f64_packet_v1+0x1194>
10003fc78: d2800082    	mov	x2, #4
10003fc7c: 4f00e410    	movi.16b	v16, #0
10003fc80: 9e670311    	fmov	d17, x24
10003fc84: 4e080631    	dup.2d	v17, v17[0]
10003fc88: 910003ec    	mov	x12, sp
10003fc8c: 9e6702f2    	fmov	d18, x23
10003fc90: 4e080652    	dup.2d	v18, v18[0]
10003fc94: aa0003e3    	mov	x3, x0
10003fc98: fd4002db    	ldr	d27, [x22]
10003fc9c: 9102c2cd    	add	x13, x22, #176
10003fca0: 4d4085bb    	ld1.d	{ v27 }[1], [x13]
10003fca4: ad405673    	ldp	q19, q21, [x19]
10003fca8: 4fd39374    	fmul.2d	v20, v27, v19[0]
10003fcac: 4e74d606    	fadd.2d	v6, v16, v20
10003fcb0: 4fd39b73    	fmul.2d	v19, v27, v19[1]
10003fcb4: 4e73d614    	fadd.2d	v20, v16, v19
10003fcb8: 4fd59373    	fmul.2d	v19, v27, v21[0]
10003fcbc: 4e73d613    	fadd.2d	v19, v16, v19
10003fcc0: 4fd59b75    	fmul.2d	v21, v27, v21[1]
10003fcc4: 4e75d615    	fadd.2d	v21, v16, v21
10003fcc8: ad416277    	ldp	q23, q24, [x19, #32]
10003fccc: 4fd79376    	fmul.2d	v22, v27, v23[0]
10003fcd0: 4e76d616    	fadd.2d	v22, v16, v22
10003fcd4: 4fd79b77    	fmul.2d	v23, v27, v23[1]
10003fcd8: 4e77d617    	fadd.2d	v23, v16, v23
10003fcdc: 4fd89379    	fmul.2d	v25, v27, v24[0]
10003fce0: 4e79d619    	fadd.2d	v25, v16, v25
10003fce4: 4fd89b78    	fmul.2d	v24, v27, v24[1]
10003fce8: 4e78d61c    	fadd.2d	v28, v16, v24
10003fcec: ad42627a    	ldp	q26, q24, [x19, #64]
10003fcf0: 4fda937d    	fmul.2d	v29, v27, v26[0]
10003fcf4: 4e7dd600    	fadd.2d	v0, v16, v29
10003fcf8: 4fda9b7a    	fmul.2d	v26, v27, v26[1]
10003fcfc: 4e7ad602    	fadd.2d	v2, v16, v26
10003fd00: 4fd8937a    	fmul.2d	v26, v27, v24[0]
10003fd04: 4e7ad601    	fadd.2d	v1, v16, v26
10003fd08: 4fd89b78    	fmul.2d	v24, v27, v24[1]
10003fd0c: 4e78d603    	fadd.2d	v3, v16, v24
10003fd10: ad43627a    	ldp	q26, q24, [x19, #96]
10003fd14: 4fda937d    	fmul.2d	v29, v27, v26[0]
10003fd18: 4e7dd604    	fadd.2d	v4, v16, v29
10003fd1c: 4fda9b7a    	fmul.2d	v26, v27, v26[1]
10003fd20: 4e7ad607    	fadd.2d	v7, v16, v26
10003fd24: 4fd8937a    	fmul.2d	v26, v27, v24[0]
10003fd28: 4e7ad605    	fadd.2d	v5, v16, v26
10003fd2c: 4fd89b78    	fmul.2d	v24, v27, v24[1]
10003fd30: 4e78d618    	fadd.2d	v24, v16, v24
10003fd34: 3dc0227d    	ldr	q29, [x19, #128]
10003fd38: 4fdd937a    	fmul.2d	v26, v27, v29[0]
10003fd3c: 4e7ad61a    	fadd.2d	v26, v16, v26
10003fd40: 4fdd9b7b    	fmul.2d	v27, v27, v29[1]
10003fd44: 4e7bd61b    	fadd.2d	v27, v16, v27
10003fd48: 910022c4    	add	x4, x22, #8
10003fd4c: 91024265    	add	x5, x19, #144
10003fd50: d28002a6    	mov	x6, #21
10003fd54: fd40009d    	ldr	d29, [x4]
10003fd58: 9102c08a    	add	x10, x4, #176
10003fd5c: 4d40855d    	ld1.d	{ v29 }[1], [x10]
10003fd60: ad4078bf    	ldp	q31, q30, [x5]
10003fd64: 4fdf93a9    	fmul.2d	v9, v29, v31[0]
10003fd68: 4e69d4c6    	fadd.2d	v6, v6, v9
10003fd6c: 4fdf9bbf    	fmul.2d	v31, v29, v31[1]
10003fd70: 4e7fd694    	fadd.2d	v20, v20, v31
10003fd74: 4fde93bf    	fmul.2d	v31, v29, v30[0]
10003fd78: 4e7fd673    	fadd.2d	v19, v19, v31
10003fd7c: 4fde9bbe    	fmul.2d	v30, v29, v30[1]
10003fd80: 4e7ed6b5    	fadd.2d	v21, v21, v30
10003fd84: ad4178bf    	ldp	q31, q30, [x5, #32]
10003fd88: 4fdf93a8    	fmul.2d	v8, v29, v31[0]
10003fd8c: 4e68d6d6    	fadd.2d	v22, v22, v8
10003fd90: 4fdf9bbf    	fmul.2d	v31, v29, v31[1]
10003fd94: 4e7fd6f7    	fadd.2d	v23, v23, v31
10003fd98: 4fde93bf    	fmul.2d	v31, v29, v30[0]
10003fd9c: 4e7fd739    	fadd.2d	v25, v25, v31
10003fda0: 4fde9bbe    	fmul.2d	v30, v29, v30[1]
10003fda4: 4e7ed79c    	fadd.2d	v28, v28, v30
10003fda8: ad4278bf    	ldp	q31, q30, [x5, #64]
10003fdac: 4fdf93a8    	fmul.2d	v8, v29, v31[0]
10003fdb0: 4e68d400    	fadd.2d	v0, v0, v8
10003fdb4: 4fdf9bbf    	fmul.2d	v31, v29, v31[1]
10003fdb8: 4e7fd442    	fadd.2d	v2, v2, v31
10003fdbc: 4fde93bf    	fmul.2d	v31, v29, v30[0]
10003fdc0: 4e7fd421    	fadd.2d	v1, v1, v31
10003fdc4: 4fde9bbe    	fmul.2d	v30, v29, v30[1]
10003fdc8: 4e7ed463    	fadd.2d	v3, v3, v30
10003fdcc: ad4378bf    	ldp	q31, q30, [x5, #96]
10003fdd0: 4fdf93a8    	fmul.2d	v8, v29, v31[0]
10003fdd4: 4e68d484    	fadd.2d	v4, v4, v8
10003fdd8: 4fdf9bbf    	fmul.2d	v31, v29, v31[1]
10003fddc: 4e7fd4e7    	fadd.2d	v7, v7, v31
10003fde0: 4fde93bf    	fmul.2d	v31, v29, v30[0]
10003fde4: 4e7fd4a5    	fadd.2d	v5, v5, v31
10003fde8: 4fde9bbe    	fmul.2d	v30, v29, v30[1]
10003fdec: 4e7ed718    	fadd.2d	v24, v24, v30
10003fdf0: 3dc020be    	ldr	q30, [x5, #128]
10003fdf4: 4fde93bf    	fmul.2d	v31, v29, v30[0]
10003fdf8: 4e7fd75a    	fadd.2d	v26, v26, v31
10003fdfc: 4fde9bbd    	fmul.2d	v29, v29, v30[1]
10003fe00: 4e7dd77b    	fadd.2d	v27, v27, v29
10003fe04: d10004c6    	sub	x6, x6, #1
10003fe08: 91002084    	add	x4, x4, #8
10003fe0c: 910240a5    	add	x5, x5, #144
10003fe10: b5fffa26    	cbnz	x6, 0x10003fd54 <_mech_compact_borrowed_f64_packet_v1+0x1d4>
10003fe14: 6e66de3d    	fmul.2d	v29, v17, v6
10003fe18: 6e74de34    	fmul.2d	v20, v17, v20
10003fe1c: ad00519d    	stp	q29, q20, [x12]
10003fe20: 6e73de33    	fmul.2d	v19, v17, v19
10003fe24: 6e75de34    	fmul.2d	v20, v17, v21
10003fe28: ad015193    	stp	q19, q20, [x12, #32]
10003fe2c: 6e76de33    	fmul.2d	v19, v17, v22
10003fe30: 6e77de34    	fmul.2d	v20, v17, v23
10003fe34: ad025193    	stp	q19, q20, [x12, #64]
10003fe38: 6e79de33    	fmul.2d	v19, v17, v25
10003fe3c: 6e7cde34    	fmul.2d	v20, v17, v28
10003fe40: ad035193    	stp	q19, q20, [x12, #96]
10003fe44: 6e60de33    	fmul.2d	v19, v17, v0
10003fe48: 6e62de34    	fmul.2d	v20, v17, v2
10003fe4c: ad045193    	stp	q19, q20, [x12, #128]
10003fe50: 6e61de33    	fmul.2d	v19, v17, v1
10003fe54: 6e63de34    	fmul.2d	v20, v17, v3
10003fe58: ad055193    	stp	q19, q20, [x12, #160]
10003fe5c: 6e64de33    	fmul.2d	v19, v17, v4
10003fe60: 6e67de34    	fmul.2d	v20, v17, v7
10003fe64: ad065193    	stp	q19, q20, [x12, #192]
10003fe68: 6e65de33    	fmul.2d	v19, v17, v5
10003fe6c: 6e78de34    	fmul.2d	v20, v17, v24
10003fe70: ad075193    	stp	q19, q20, [x12, #224]
10003fe74: 6e7ade33    	fmul.2d	v19, v17, v26
10003fe78: 6e7bde34    	fmul.2d	v20, v17, v27
10003fe7c: ad085193    	stp	q19, q20, [x12, #256]
10003fe80: 910582c1    	add	x1, x22, #352
10003fe84: fd40b2da    	ldr	d26, [x22, #352]
10003fe88: 9102c021    	add	x1, x1, #176
10003fe8c: 4d40843a    	ld1.d	{ v26 }[1], [x1]
10003fe90: ad404e74    	ldp	q20, q19, [x19]
10003fe94: 4fd49355    	fmul.2d	v21, v26, v20[0]
10003fe98: 4e75d61b    	fadd.2d	v27, v16, v21
10003fe9c: 4fd49b54    	fmul.2d	v20, v26, v20[1]
10003fea0: 4e74d61e    	fadd.2d	v30, v16, v20
10003fea4: 4fd39354    	fmul.2d	v20, v26, v19[0]
10003fea8: 4e74d600    	fadd.2d	v0, v16, v20
10003feac: 4fd39b53    	fmul.2d	v19, v26, v19[1]
10003feb0: 4e73d601    	fadd.2d	v1, v16, v19
10003feb4: ad414e74    	ldp	q20, q19, [x19, #32]
10003feb8: 4fd49355    	fmul.2d	v21, v26, v20[0]
10003febc: 4e75d602    	fadd.2d	v2, v16, v21
10003fec0: 4fd49b54    	fmul.2d	v20, v26, v20[1]
10003fec4: 4e74d604    	fadd.2d	v4, v16, v20
10003fec8: 4fd39354    	fmul.2d	v20, v26, v19[0]
10003fecc: 4e74d603    	fadd.2d	v3, v16, v20
10003fed0: 4fd39b53    	fmul.2d	v19, v26, v19[1]
10003fed4: 4e73d605    	fadd.2d	v5, v16, v19
10003fed8: ad425273    	ldp	q19, q20, [x19, #64]
10003fedc: 4fd39355    	fmul.2d	v21, v26, v19[0]
10003fee0: 4e75d606    	fadd.2d	v6, v16, v21
10003fee4: 4fd39b53    	fmul.2d	v19, v26, v19[1]
10003fee8: 4e73d613    	fadd.2d	v19, v16, v19
10003feec: 4fd49355    	fmul.2d	v21, v26, v20[0]
10003fef0: 4e75d607    	fadd.2d	v7, v16, v21
10003fef4: 4fd49b54    	fmul.2d	v20, v26, v20[1]
10003fef8: 4e74d614    	fadd.2d	v20, v16, v20
10003fefc: ad436276    	ldp	q22, q24, [x19, #96]
10003ff00: 4fd69355    	fmul.2d	v21, v26, v22[0]
10003ff04: 4e75d615    	fadd.2d	v21, v16, v21
10003ff08: 4fd69b56    	fmul.2d	v22, v26, v22[1]
10003ff0c: 4e76d617    	fadd.2d	v23, v16, v22
10003ff10: 4fd89356    	fmul.2d	v22, v26, v24[0]
10003ff14: 4e76d616    	fadd.2d	v22, v16, v22
10003ff18: 4fd89b58    	fmul.2d	v24, v26, v24[1]
10003ff1c: 4e78d618    	fadd.2d	v24, v16, v24
10003ff20: 3dc0227c    	ldr	q28, [x19, #128]
10003ff24: 4fdc9359    	fmul.2d	v25, v26, v28[0]
10003ff28: 4e79d619    	fadd.2d	v25, v16, v25
10003ff2c: 4fdc9b5a    	fmul.2d	v26, v26, v28[1]
10003ff30: 4e7ad61a    	fadd.2d	v26, v16, v26
10003ff34: 9105a2c4    	add	x4, x22, #360
10003ff38: 91024265    	add	x5, x19, #144
10003ff3c: d28002a6    	mov	x6, #21
10003ff40: fd40009c    	ldr	d28, [x4]
10003ff44: 9102c08f    	add	x15, x4, #176
10003ff48: 4d4085fc    	ld1.d	{ v28 }[1], [x15]
10003ff4c: ad4074bf    	ldp	q31, q29, [x5]
10003ff50: 4fdf938e    	fmul.2d	v14, v28, v31[0]
10003ff54: 4e6ed77b    	fadd.2d	v27, v27, v14
10003ff58: 4fdf9b9f    	fmul.2d	v31, v28, v31[1]
10003ff5c: 4e7fd7de    	fadd.2d	v30, v30, v31
10003ff60: 4fdd939f    	fmul.2d	v31, v28, v29[0]
10003ff64: 4e7fd400    	fadd.2d	v0, v0, v31
10003ff68: 4fdd9b9d    	fmul.2d	v29, v28, v29[1]
10003ff6c: 4e7dd421    	fadd.2d	v1, v1, v29
10003ff70: ad4174bf    	ldp	q31, q29, [x5, #32]
10003ff74: 4fdf938d    	fmul.2d	v13, v28, v31[0]
10003ff78: 4e6dd442    	fadd.2d	v2, v2, v13
10003ff7c: 4fdf9b9f    	fmul.2d	v31, v28, v31[1]
10003ff80: 4e7fd484    	fadd.2d	v4, v4, v31
10003ff84: 4fdd939f    	fmul.2d	v31, v28, v29[0]
10003ff88: 4e7fd463    	fadd.2d	v3, v3, v31
10003ff8c: 4fdd9b9d    	fmul.2d	v29, v28, v29[1]
10003ff90: 4e7dd4a5    	fadd.2d	v5, v5, v29
10003ff94: ad4274bf    	ldp	q31, q29, [x5, #64]
10003ff98: 4fdf938c    	fmul.2d	v12, v28, v31[0]
10003ff9c: 4e6cd4c6    	fadd.2d	v6, v6, v12
10003ffa0: 4fdf9b9f    	fmul.2d	v31, v28, v31[1]
10003ffa4: 4e7fd673    	fadd.2d	v19, v19, v31
10003ffa8: 4fdd939f    	fmul.2d	v31, v28, v29[0]
10003ffac: 4e7fd4e7    	fadd.2d	v7, v7, v31
10003ffb0: 4fdd9b9d    	fmul.2d	v29, v28, v29[1]
10003ffb4: 4e7dd694    	fadd.2d	v20, v20, v29
10003ffb8: ad4374bf    	ldp	q31, q29, [x5, #96]
10003ffbc: 4fdf938b    	fmul.2d	v11, v28, v31[0]
10003ffc0: 4e6bd6b5    	fadd.2d	v21, v21, v11
10003ffc4: 4fdf9b9f    	fmul.2d	v31, v28, v31[1]
10003ffc8: 4e7fd6f7    	fadd.2d	v23, v23, v31
10003ffcc: 4fdd939f    	fmul.2d	v31, v28, v29[0]
10003ffd0: 4e7fd6d6    	fadd.2d	v22, v22, v31
10003ffd4: 4fdd9b9d    	fmul.2d	v29, v28, v29[1]
10003ffd8: 4e7dd718    	fadd.2d	v24, v24, v29
10003ffdc: 3dc020bd    	ldr	q29, [x5, #128]
10003ffe0: 4fdd939f    	fmul.2d	v31, v28, v29[0]
10003ffe4: 4e7fd739    	fadd.2d	v25, v25, v31
10003ffe8: 4fdd9b9c    	fmul.2d	v28, v28, v29[1]
10003ffec: 4e7cd75a    	fadd.2d	v26, v26, v28
10003fff0: d10004c6    	sub	x6, x6, #1
10003fff4: 91002084    	add	x4, x4, #8
10003fff8: 910240a5    	add	x5, x5, #144
10003fffc: b5fffa26    	cbnz	x6, 0x10003ff40 <_mech_compact_borrowed_f64_packet_v1+0x3c0>
100040000: 6e7bde3b    	fmul.2d	v27, v17, v27
100040004: 6e7ede3c    	fmul.2d	v28, v17, v30
100040008: 9104818d    	add	x13, x12, #288
10004000c: ad0071bb    	stp	q27, q28, [x13]
100040010: 6e60de3b    	fmul.2d	v27, v17, v0
100040014: 6e61de3c    	fmul.2d	v28, v17, v1
100040018: ad0171bb    	stp	q27, q28, [x13, #32]
10004001c: 6e62de3b    	fmul.2d	v27, v17, v2
100040020: 6e64de3c    	fmul.2d	v28, v17, v4
100040024: ad0271bb    	stp	q27, q28, [x13, #64]
100040028: 6e63de3b    	fmul.2d	v27, v17, v3
10004002c: 6e65de3c    	fmul.2d	v28, v17, v5
100040030: ad0371bb    	stp	q27, q28, [x13, #96]
100040034: 6e66de3b    	fmul.2d	v27, v17, v6
100040038: 6e73de33    	fmul.2d	v19, v17, v19
10004003c: ad044dbb    	stp	q27, q19, [x13, #128]
100040040: 6e67de33    	fmul.2d	v19, v17, v7
100040044: 6e74de34    	fmul.2d	v20, v17, v20
100040048: ad0551b3    	stp	q19, q20, [x13, #160]
10004004c: 6e75de33    	fmul.2d	v19, v17, v21
100040050: 6e77de34    	fmul.2d	v20, v17, v23
100040054: ad0651b3    	stp	q19, q20, [x13, #192]
100040058: 6e76de34    	fmul.2d	v20, v17, v22
10004005c: 6e78de35    	fmul.2d	v21, v17, v24
100040060: ad0755b4    	stp	q20, q21, [x13, #224]
100040064: 6e79de35    	fmul.2d	v21, v17, v25
100040068: 6e7ade36    	fmul.2d	v22, v17, v26
10004006c: ad0859b5    	stp	q21, q22, [x13, #256]
100040070: d2800004    	mov	x4, #0
100040074: 3cc003e4    	ldur	q4, [sp]
100040078: 3dc04be5    	ldr	q5, [sp, #288]
10004007c: d37df085    	lsl	x5, x4, #3
100040080: 8b040e86    	add	x6, x20, x4, lsl #3
100040084: ad4078da    	ldp	q26, q30, [x6]
100040088: 4fda9097    	fmul.2d	v23, v4, v26[0]
10004008c: 4e77d617    	fadd.2d	v23, v16, v23
100040090: 4fda90b8    	fmul.2d	v24, v5, v26[0]
100040094: 4e78d618    	fadd.2d	v24, v16, v24
100040098: 4fda9899    	fmul.2d	v25, v4, v26[1]
10004009c: 4e79d619    	fadd.2d	v25, v16, v25
1000400a0: 4fda98ba    	fmul.2d	v26, v5, v26[1]
1000400a4: 4e7ad61a    	fadd.2d	v26, v16, v26
1000400a8: 4fde909b    	fmul.2d	v27, v4, v30[0]
1000400ac: 4e7bd61b    	fadd.2d	v27, v16, v27
1000400b0: 4fde90bc    	fmul.2d	v28, v5, v30[0]
1000400b4: 4e7cd61c    	fadd.2d	v28, v16, v28
1000400b8: 4fde989d    	fmul.2d	v29, v4, v30[1]
1000400bc: 4e7dd61d    	fadd.2d	v29, v16, v29
1000400c0: 4fde98be    	fmul.2d	v30, v5, v30[1]
1000400c4: 4e7ed61e    	fadd.2d	v30, v16, v30
1000400c8: ad4118c1    	ldp	q1, q6, [x6, #32]
1000400cc: 4fc19096    	fmul.2d	v22, v4, v1[0]
1000400d0: 4e76d616    	fadd.2d	v22, v16, v22
1000400d4: 4fc190bf    	fmul.2d	v31, v5, v1[0]
1000400d8: 4e7fd61f    	fadd.2d	v31, v16, v31
1000400dc: 4fc19880    	fmul.2d	v0, v4, v1[1]
1000400e0: 4e60d600    	fadd.2d	v0, v16, v0
1000400e4: 4fc198a1    	fmul.2d	v1, v5, v1[1]
1000400e8: 4e61d601    	fadd.2d	v1, v16, v1
1000400ec: 4fc69082    	fmul.2d	v2, v4, v6[0]
1000400f0: 4e62d602    	fadd.2d	v2, v16, v2
1000400f4: 4fc690a3    	fmul.2d	v3, v5, v6[0]
1000400f8: 4e63d603    	fadd.2d	v3, v16, v3
1000400fc: 4fc69884    	fmul.2d	v4, v4, v6[1]
100040100: 4e64d604    	fadd.2d	v4, v16, v4
100040104: 4fc698a5    	fmul.2d	v5, v5, v6[1]
100040108: 4e65d605    	fadd.2d	v5, v16, v5
10004010c: 3cc103e7    	ldur	q7, [sp, #16]
100040110: 3dc04fe6    	ldr	q6, [sp, #304]
100040114: ad464cd4    	ldp	q20, q19, [x6, #192]
100040118: 4fd490f5    	fmul.2d	v21, v7, v20[0]
10004011c: 4e75d6f5    	fadd.2d	v21, v23, v21
100040120: 4fd490d7    	fmul.2d	v23, v6, v20[0]
100040124: 4e77d717    	fadd.2d	v23, v24, v23
100040128: 4fd498f8    	fmul.2d	v24, v7, v20[1]
10004012c: 4e78d738    	fadd.2d	v24, v25, v24
100040130: 4fd498d9    	fmul.2d	v25, v6, v20[1]
100040134: 4e79d759    	fadd.2d	v25, v26, v25
100040138: 4fd390fa    	fmul.2d	v26, v7, v19[0]
10004013c: 4e7ad77a    	fadd.2d	v26, v27, v26
100040140: 4fd390db    	fmul.2d	v27, v6, v19[0]
100040144: 4e7bd79b    	fadd.2d	v27, v28, v27
100040148: 4fd398fc    	fmul.2d	v28, v7, v19[1]
10004014c: 4e7cd7bc    	fadd.2d	v28, v29, v28
100040150: 4fd398dd    	fmul.2d	v29, v6, v19[1]
100040154: 4e7dd7dd    	fadd.2d	v29, v30, v29
100040158: ad474cc8    	ldp	q8, q19, [x6, #224]
10004015c: 4fc890f4    	fmul.2d	v20, v7, v8[0]
100040160: 4e74d6d4    	fadd.2d	v20, v22, v20
100040164: 4fc890d6    	fmul.2d	v22, v6, v8[0]
100040168: 4e76d7f6    	fadd.2d	v22, v31, v22
10004016c: 4fc898fe    	fmul.2d	v30, v7, v8[1]
100040170: 4e7ed41e    	fadd.2d	v30, v0, v30
100040174: 4fc898df    	fmul.2d	v31, v6, v8[1]
100040178: 4e7fd43f    	fadd.2d	v31, v1, v31
10004017c: 4fd390e0    	fmul.2d	v0, v7, v19[0]
100040180: 4e60d440    	fadd.2d	v0, v2, v0
100040184: 4fd390c1    	fmul.2d	v1, v6, v19[0]
100040188: 4e61d461    	fadd.2d	v1, v3, v1
10004018c: 4fd398e2    	fmul.2d	v2, v7, v19[1]
100040190: 4e62d482    	fadd.2d	v2, v4, v2
100040194: 4fd398c3    	fmul.2d	v3, v6, v19[1]
100040198: 4e63d4a3    	fadd.2d	v3, v5, v3
10004019c: 3cc203e5    	ldur	q5, [sp, #32]
1000401a0: 3dc053e4    	ldr	q4, [sp, #320]
1000401a4: ad4c18c7    	ldp	q7, q6, [x6, #384]
1000401a8: 4fc790b3    	fmul.2d	v19, v5, v7[0]
1000401ac: 4e73d6b3    	fadd.2d	v19, v21, v19
1000401b0: 4fc79095    	fmul.2d	v21, v4, v7[0]
1000401b4: 4e75d6f5    	fadd.2d	v21, v23, v21
1000401b8: 4fc798b7    	fmul.2d	v23, v5, v7[1]
1000401bc: 4e77d717    	fadd.2d	v23, v24, v23
1000401c0: 4fc79898    	fmul.2d	v24, v4, v7[1]
1000401c4: 4e78d738    	fadd.2d	v24, v25, v24
1000401c8: 4fc690b9    	fmul.2d	v25, v5, v6[0]
1000401cc: 4e79d759    	fadd.2d	v25, v26, v25
1000401d0: 4fc6909a    	fmul.2d	v26, v4, v6[0]
1000401d4: 4e7ad77a    	fadd.2d	v26, v27, v26
1000401d8: 4fc698bb    	fmul.2d	v27, v5, v6[1]
1000401dc: 4e7bd79b    	fadd.2d	v27, v28, v27
1000401e0: 4fc6989c    	fmul.2d	v28, v4, v6[1]
1000401e4: 4e7cd7bc    	fadd.2d	v28, v29, v28
1000401e8: ad4d18c7    	ldp	q7, q6, [x6, #416]
1000401ec: 4fc790bd    	fmul.2d	v29, v5, v7[0]
1000401f0: 4e7dd694    	fadd.2d	v20, v20, v29
1000401f4: 4fc7909d    	fmul.2d	v29, v4, v7[0]
1000401f8: 4e7dd6d6    	fadd.2d	v22, v22, v29
1000401fc: 4fc798bd    	fmul.2d	v29, v5, v7[1]
100040200: 4e7dd7dd    	fadd.2d	v29, v30, v29
100040204: 4fc7989e    	fmul.2d	v30, v4, v7[1]
100040208: 4e7ed7fe    	fadd.2d	v30, v31, v30
10004020c: 4fc690bf    	fmul.2d	v31, v5, v6[0]
100040210: 4e7fd41f    	fadd.2d	v31, v0, v31
100040214: 4fc69080    	fmul.2d	v0, v4, v6[0]
100040218: 4e60d420    	fadd.2d	v0, v1, v0
10004021c: 4fc698a1    	fmul.2d	v1, v5, v6[1]
100040220: 4e61d441    	fadd.2d	v1, v2, v1
100040224: 4fc69882    	fmul.2d	v2, v4, v6[1]
100040228: 4e62d462    	fadd.2d	v2, v3, v2
10004022c: 3cc303e4    	ldur	q4, [sp, #48]
100040230: 3dc057e3    	ldr	q3, [sp, #336]
100040234: ad5214c6    	ldp	q6, q5, [x6, #576]
100040238: 4fc69087    	fmul.2d	v7, v4, v6[0]
10004023c: 4e67d673    	fadd.2d	v19, v19, v7
100040240: 4fc69067    	fmul.2d	v7, v3, v6[0]
100040244: 4e67d6b5    	fadd.2d	v21, v21, v7
100040248: 4fc69887    	fmul.2d	v7, v4, v6[1]
10004024c: 4e67d6f7    	fadd.2d	v23, v23, v7
100040250: 4fc69866    	fmul.2d	v6, v3, v6[1]
100040254: 4e66d718    	fadd.2d	v24, v24, v6
100040258: 4fc59086    	fmul.2d	v6, v4, v5[0]
10004025c: 4e66d739    	fadd.2d	v25, v25, v6
100040260: 4fc59066    	fmul.2d	v6, v3, v5[0]
100040264: 4e66d75a    	fadd.2d	v26, v26, v6
100040268: 4fc59886    	fmul.2d	v6, v4, v5[1]
10004026c: 4e66d77b    	fadd.2d	v27, v27, v6
100040270: 4fc59865    	fmul.2d	v5, v3, v5[1]
100040274: 4e65d79c    	fadd.2d	v28, v28, v5
100040278: ad5314c6    	ldp	q6, q5, [x6, #608]
10004027c: 4fc69087    	fmul.2d	v7, v4, v6[0]
100040280: 4e67d694    	fadd.2d	v20, v20, v7
100040284: 4fc69067    	fmul.2d	v7, v3, v6[0]
100040288: 4e67d6d6    	fadd.2d	v22, v22, v7
10004028c: 4fc69887    	fmul.2d	v7, v4, v6[1]
100040290: 4e67d7bd    	fadd.2d	v29, v29, v7
100040294: 4fc69866    	fmul.2d	v6, v3, v6[1]
100040298: 4e66d7de    	fadd.2d	v30, v30, v6
10004029c: 4fc59086    	fmul.2d	v6, v4, v5[0]
1000402a0: 4e66d7ff    	fadd.2d	v31, v31, v6
1000402a4: 4fc59066    	fmul.2d	v6, v3, v5[0]
1000402a8: 4e66d400    	fadd.2d	v0, v0, v6
1000402ac: 4fc59884    	fmul.2d	v4, v4, v5[1]
1000402b0: 4e64d421    	fadd.2d	v1, v1, v4
1000402b4: 4fc59863    	fmul.2d	v3, v3, v5[1]
1000402b8: 4e63d442    	fadd.2d	v2, v2, v3
1000402bc: 3cc403e6    	ldur	q6, [sp, #64]
1000402c0: 3dc05be5    	ldr	q5, [sp, #352]
1000402c4: ad580cc4    	ldp	q4, q3, [x6, #768]
1000402c8: 4fc490c7    	fmul.2d	v7, v6, v4[0]
1000402cc: 4e67d673    	fadd.2d	v19, v19, v7
1000402d0: 4fc490a7    	fmul.2d	v7, v5, v4[0]
1000402d4: 4e67d6b5    	fadd.2d	v21, v21, v7
1000402d8: 4fc498c7    	fmul.2d	v7, v6, v4[1]
1000402dc: 4e67d6f7    	fadd.2d	v23, v23, v7
1000402e0: 4fc498a4    	fmul.2d	v4, v5, v4[1]
1000402e4: 4e64d718    	fadd.2d	v24, v24, v4
1000402e8: 4fc390c4    	fmul.2d	v4, v6, v3[0]
1000402ec: 4e64d739    	fadd.2d	v25, v25, v4
1000402f0: 4fc390a4    	fmul.2d	v4, v5, v3[0]
1000402f4: 4e64d75a    	fadd.2d	v26, v26, v4
1000402f8: 4fc398c4    	fmul.2d	v4, v6, v3[1]
1000402fc: 4e64d77b    	fadd.2d	v27, v27, v4
100040300: 4fc398a3    	fmul.2d	v3, v5, v3[1]
100040304: 4e63d79c    	fadd.2d	v28, v28, v3
100040308: ad591cce    	ldp	q14, q7, [x6, #800]
10004030c: 4fce90c3    	fmul.2d	v3, v6, v14[0]
100040310: 4e63d683    	fadd.2d	v3, v20, v3
100040314: 4fce90b4    	fmul.2d	v20, v5, v14[0]
100040318: 4e74d6c4    	fadd.2d	v4, v22, v20
10004031c: 4fce98d4    	fmul.2d	v20, v6, v14[1]
100040320: 4e74d7bd    	fadd.2d	v29, v29, v20
100040324: 4fce98b4    	fmul.2d	v20, v5, v14[1]
100040328: 4e74d7de    	fadd.2d	v30, v30, v20
10004032c: 4fc790d4    	fmul.2d	v20, v6, v7[0]
100040330: 4e74d7ff    	fadd.2d	v31, v31, v20
100040334: 4fc790b4    	fmul.2d	v20, v5, v7[0]
100040338: 4e74d400    	fadd.2d	v0, v0, v20
10004033c: 4fc798d4    	fmul.2d	v20, v6, v7[1]
100040340: 4e74d421    	fadd.2d	v1, v1, v20
100040344: 4fc798b4    	fmul.2d	v20, v5, v7[1]
100040348: 4e74d442    	fadd.2d	v2, v2, v20
10004034c: 3cc503e6    	ldur	q6, [sp, #80]
100040350: 3dc05fe5    	ldr	q5, [sp, #368]
100040354: ad5e1cd6    	ldp	q22, q7, [x6, #960]
100040358: 4fd690d4    	fmul.2d	v20, v6, v22[0]
10004035c: 4e74d673    	fadd.2d	v19, v19, v20
100040360: 4fd690b4    	fmul.2d	v20, v5, v22[0]
100040364: 4e74d6b4    	fadd.2d	v20, v21, v20
100040368: 4fd698d5    	fmul.2d	v21, v6, v22[1]
10004036c: 4e75d6f5    	fadd.2d	v21, v23, v21
100040370: 4fd698b6    	fmul.2d	v22, v5, v22[1]
100040374: 4e76d716    	fadd.2d	v22, v24, v22
100040378: 4fc790d7    	fmul.2d	v23, v6, v7[0]
10004037c: 4e77d737    	fadd.2d	v23, v25, v23
100040380: 4fc790b8    	fmul.2d	v24, v5, v7[0]
100040384: 4e78d758    	fadd.2d	v24, v26, v24
100040388: 4fc798d9    	fmul.2d	v25, v6, v7[1]
10004038c: 4e79d779    	fadd.2d	v25, v27, v25
100040390: 4fc798ba    	fmul.2d	v26, v5, v7[1]
100040394: 4e7ad79a    	fadd.2d	v26, v28, v26
100040398: ad5f1ccc    	ldp	q12, q7, [x6, #992]
10004039c: 4fcc90db    	fmul.2d	v27, v6, v12[0]
1000403a0: 4e7bd47b    	fadd.2d	v27, v3, v27
1000403a4: 4fcc90bc    	fmul.2d	v28, v5, v12[0]
1000403a8: 4e7cd49c    	fadd.2d	v28, v4, v28
1000403ac: 4fcc98c3    	fmul.2d	v3, v6, v12[1]
1000403b0: 4e63d7bd    	fadd.2d	v29, v29, v3
1000403b4: 4fcc98a3    	fmul.2d	v3, v5, v12[1]
1000403b8: 4e63d7de    	fadd.2d	v30, v30, v3
1000403bc: 4fc790c3    	fmul.2d	v3, v6, v7[0]
1000403c0: 4e63d7ff    	fadd.2d	v31, v31, v3
1000403c4: 4fc790a3    	fmul.2d	v3, v5, v7[0]
1000403c8: 4e63d400    	fadd.2d	v0, v0, v3
1000403cc: 4fc798c3    	fmul.2d	v3, v6, v7[1]
1000403d0: 4e63d421    	fadd.2d	v1, v1, v3
1000403d4: 4fc798a3    	fmul.2d	v3, v5, v7[1]
1000403d8: 4e63d442    	fadd.2d	v2, v2, v3
1000403dc: 3cc603e4    	ldur	q4, [sp, #96]
1000403e0: 3dc063e3    	ldr	q3, [sp, #384]
1000403e4: 911200cd    	add	x13, x6, #1152
1000403e8: ad4015a6    	ldp	q6, q5, [x13]
1000403ec: 4fc69087    	fmul.2d	v7, v4, v6[0]
1000403f0: 4e67d673    	fadd.2d	v19, v19, v7
1000403f4: 4fc69067    	fmul.2d	v7, v3, v6[0]
1000403f8: 4e67d694    	fadd.2d	v20, v20, v7
1000403fc: 4fc69887    	fmul.2d	v7, v4, v6[1]
100040400: 4e67d6b5    	fadd.2d	v21, v21, v7
100040404: 4fc69866    	fmul.2d	v6, v3, v6[1]
100040408: 4e66d6d6    	fadd.2d	v22, v22, v6
10004040c: 4fc59086    	fmul.2d	v6, v4, v5[0]
100040410: 4e66d6f7    	fadd.2d	v23, v23, v6
100040414: 4fc59066    	fmul.2d	v6, v3, v5[0]
100040418: 4e66d718    	fadd.2d	v24, v24, v6
10004041c: 4fc59886    	fmul.2d	v6, v4, v5[1]
100040420: 4e66d739    	fadd.2d	v25, v25, v6
100040424: 4fc59865    	fmul.2d	v5, v3, v5[1]
100040428: 4e65d75a    	fadd.2d	v26, v26, v5
10004042c: ad4115a6    	ldp	q6, q5, [x13, #32]
100040430: 4fc69087    	fmul.2d	v7, v4, v6[0]
100040434: 4e67d77b    	fadd.2d	v27, v27, v7
100040438: 4fc69067    	fmul.2d	v7, v3, v6[0]
10004043c: 4e67d79c    	fadd.2d	v28, v28, v7
100040440: 4fc69887    	fmul.2d	v7, v4, v6[1]
100040444: 4e67d7bd    	fadd.2d	v29, v29, v7
100040448: 4fc69866    	fmul.2d	v6, v3, v6[1]
10004044c: 4e66d7de    	fadd.2d	v30, v30, v6
100040450: 4fc59086    	fmul.2d	v6, v4, v5[0]
100040454: 4e66d7ff    	fadd.2d	v31, v31, v6
100040458: 4fc59066    	fmul.2d	v6, v3, v5[0]
10004045c: 4e66d400    	fadd.2d	v0, v0, v6
100040460: 4fc59884    	fmul.2d	v4, v4, v5[1]
100040464: 4e64d421    	fadd.2d	v1, v1, v4
100040468: 4fc59863    	fmul.2d	v3, v3, v5[1]
10004046c: 4e63d442    	fadd.2d	v2, v2, v3
100040470: 3cc703e4    	ldur	q4, [sp, #112]
100040474: 3dc067e3    	ldr	q3, [sp, #400]
100040478: ad4615a6    	ldp	q6, q5, [x13, #192]
10004047c: 4fc69087    	fmul.2d	v7, v4, v6[0]
100040480: 4e67d673    	fadd.2d	v19, v19, v7
100040484: 4fc69067    	fmul.2d	v7, v3, v6[0]
100040488: 4e67d694    	fadd.2d	v20, v20, v7
10004048c: 4fc69887    	fmul.2d	v7, v4, v6[1]
100040490: 4e67d6b5    	fadd.2d	v21, v21, v7
100040494: 4fc69866    	fmul.2d	v6, v3, v6[1]
100040498: 4e66d6d6    	fadd.2d	v22, v22, v6
10004049c: 4fc59086    	fmul.2d	v6, v4, v5[0]
1000404a0: 4e66d6f7    	fadd.2d	v23, v23, v6
1000404a4: 4fc59066    	fmul.2d	v6, v3, v5[0]
1000404a8: 4e66d718    	fadd.2d	v24, v24, v6
1000404ac: 4fc59886    	fmul.2d	v6, v4, v5[1]
1000404b0: 4e66d739    	fadd.2d	v25, v25, v6
1000404b4: 4fc59865    	fmul.2d	v5, v3, v5[1]
1000404b8: 4e65d75a    	fadd.2d	v26, v26, v5
1000404bc: ad4715a6    	ldp	q6, q5, [x13, #224]
1000404c0: 4fc69087    	fmul.2d	v7, v4, v6[0]
1000404c4: 4e67d77b    	fadd.2d	v27, v27, v7
1000404c8: 4fc69067    	fmul.2d	v7, v3, v6[0]
1000404cc: 4e67d79c    	fadd.2d	v28, v28, v7
1000404d0: 4fc69887    	fmul.2d	v7, v4, v6[1]
1000404d4: 4e67d7bd    	fadd.2d	v29, v29, v7
1000404d8: 4fc69866    	fmul.2d	v6, v3, v6[1]
1000404dc: 4e66d7de    	fadd.2d	v30, v30, v6
1000404e0: 4fc59086    	fmul.2d	v6, v4, v5[0]
1000404e4: 4e66d7ff    	fadd.2d	v31, v31, v6
1000404e8: 4fc59066    	fmul.2d	v6, v3, v5[0]
1000404ec: 4e66d400    	fadd.2d	v0, v0, v6
1000404f0: 4fc59884    	fmul.2d	v4, v4, v5[1]
1000404f4: 4e64d421    	fadd.2d	v1, v1, v4
1000404f8: 4fc59863    	fmul.2d	v3, v3, v5[1]
1000404fc: 4e63d442    	fadd.2d	v2, v2, v3
100040500: 3cc803e4    	ldur	q4, [sp, #128]
100040504: 3dc06be3    	ldr	q3, [sp, #416]
100040508: ad4c15a6    	ldp	q6, q5, [x13, #384]
10004050c: 4fc69087    	fmul.2d	v7, v4, v6[0]
100040510: 4e67d667    	fadd.2d	v7, v19, v7
100040514: 4fc69073    	fmul.2d	v19, v3, v6[0]
100040518: 4e73d693    	fadd.2d	v19, v20, v19
10004051c: 4fc69894    	fmul.2d	v20, v4, v6[1]
100040520: 4e74d6b4    	fadd.2d	v20, v21, v20
100040524: 4fc69875    	fmul.2d	v21, v3, v6[1]
100040528: 4e75d6d5    	fadd.2d	v21, v22, v21
10004052c: 4fc59096    	fmul.2d	v22, v4, v5[0]
100040530: 4e76d6f6    	fadd.2d	v22, v23, v22
100040534: 4fc59077    	fmul.2d	v23, v3, v5[0]
100040538: 4e77d717    	fadd.2d	v23, v24, v23
10004053c: 4fc59898    	fmul.2d	v24, v4, v5[1]
100040540: 4e78d738    	fadd.2d	v24, v25, v24
100040544: 4fc59879    	fmul.2d	v25, v3, v5[1]
100040548: 4e79d759    	fadd.2d	v25, v26, v25
10004054c: ad4d15a8    	ldp	q8, q5, [x13, #416]
100040550: 4fc89086    	fmul.2d	v6, v4, v8[0]
100040554: 4e66d766    	fadd.2d	v6, v27, v6
100040558: 4fc8907a    	fmul.2d	v26, v3, v8[0]
10004055c: 4e7ad79a    	fadd.2d	v26, v28, v26
100040560: 4fc8989b    	fmul.2d	v27, v4, v8[1]
100040564: 4e7bd7bb    	fadd.2d	v27, v29, v27
100040568: 4fc8987c    	fmul.2d	v28, v3, v8[1]
10004056c: 4e7cd7dc    	fadd.2d	v28, v30, v28
100040570: 4fc5909d    	fmul.2d	v29, v4, v5[0]
100040574: 4e7dd7fd    	fadd.2d	v29, v31, v29
100040578: 4fc5907e    	fmul.2d	v30, v3, v5[0]
10004057c: 4e7ed41e    	fadd.2d	v30, v0, v30
100040580: 4fc5989f    	fmul.2d	v31, v4, v5[1]
100040584: 4e7fd43f    	fadd.2d	v31, v1, v31
100040588: 4fc59860    	fmul.2d	v0, v3, v5[1]
10004058c: 4e60d440    	fadd.2d	v0, v2, v0
100040590: 3cc903e2    	ldur	q2, [sp, #144]
100040594: 3dc06fe1    	ldr	q1, [sp, #432]
100040598: ad520da4    	ldp	q4, q3, [x13, #576]
10004059c: 4fc49045    	fmul.2d	v5, v2, v4[0]
1000405a0: 4e65d4e5    	fadd.2d	v5, v7, v5
1000405a4: 4fc49027    	fmul.2d	v7, v1, v4[0]
1000405a8: 4e67d667    	fadd.2d	v7, v19, v7
1000405ac: 4fc49853    	fmul.2d	v19, v2, v4[1]
1000405b0: 4e73d693    	fadd.2d	v19, v20, v19
1000405b4: 4fc49834    	fmul.2d	v20, v1, v4[1]
1000405b8: 4e74d6b4    	fadd.2d	v20, v21, v20
1000405bc: 4fc39055    	fmul.2d	v21, v2, v3[0]
1000405c0: 4e75d6d5    	fadd.2d	v21, v22, v21
1000405c4: 4fc39036    	fmul.2d	v22, v1, v3[0]
1000405c8: 4e76d6f6    	fadd.2d	v22, v23, v22
1000405cc: 4fc39857    	fmul.2d	v23, v2, v3[1]
1000405d0: 4e77d717    	fadd.2d	v23, v24, v23
1000405d4: 4fc39838    	fmul.2d	v24, v1, v3[1]
1000405d8: 4e78d738    	fadd.2d	v24, v25, v24
1000405dc: ad530da8    	ldp	q8, q3, [x13, #608]
1000405e0: 4fc89044    	fmul.2d	v4, v2, v8[0]
1000405e4: 4e64d4c4    	fadd.2d	v4, v6, v4
1000405e8: 4fc89026    	fmul.2d	v6, v1, v8[0]
1000405ec: 4e66d746    	fadd.2d	v6, v26, v6
1000405f0: 4fc89859    	fmul.2d	v25, v2, v8[1]
1000405f4: 4e79d779    	fadd.2d	v25, v27, v25
1000405f8: 4fc8983a    	fmul.2d	v26, v1, v8[1]
1000405fc: 4e7ad79a    	fadd.2d	v26, v28, v26
100040600: 4fc3905b    	fmul.2d	v27, v2, v3[0]
100040604: 4e7bd7bb    	fadd.2d	v27, v29, v27
100040608: 4fc3903c    	fmul.2d	v28, v1, v3[0]
10004060c: 4e7cd7dc    	fadd.2d	v28, v30, v28
100040610: 4fc3985d    	fmul.2d	v29, v2, v3[1]
100040614: 4e7dd7fd    	fadd.2d	v29, v31, v29
100040618: 4fc3983e    	fmul.2d	v30, v1, v3[1]
10004061c: 4e7ed41e    	fadd.2d	v30, v0, v30
100040620: 3cca03e1    	ldur	q1, [sp, #160]
100040624: 3dc073e0    	ldr	q0, [sp, #448]
100040628: ad587da2    	ldp	q2, q31, [x13, #768]
10004062c: 4fc29023    	fmul.2d	v3, v1, v2[0]
100040630: 4e63d4a3    	fadd.2d	v3, v5, v3
100040634: 4fc29005    	fmul.2d	v5, v0, v2[0]
100040638: 4e65d4e5    	fadd.2d	v5, v7, v5
10004063c: 4fc29827    	fmul.2d	v7, v1, v2[1]
100040640: 4e67d667    	fadd.2d	v7, v19, v7
100040644: 4fc29813    	fmul.2d	v19, v0, v2[1]
100040648: 4e73d693    	fadd.2d	v19, v20, v19
10004064c: 4fdf9034    	fmul.2d	v20, v1, v31[0]
100040650: 4e74d6b4    	fadd.2d	v20, v21, v20
100040654: 4fdf9015    	fmul.2d	v21, v0, v31[0]
100040658: 4e75d6d5    	fadd.2d	v21, v22, v21
10004065c: 4fdf9836    	fmul.2d	v22, v1, v31[1]
100040660: 4e76d6f6    	fadd.2d	v22, v23, v22
100040664: 4fdf9817    	fmul.2d	v23, v0, v31[1]
100040668: 4e77d717    	fadd.2d	v23, v24, v23
10004066c: ad5909a8    	ldp	q8, q2, [x13, #800]
100040670: 4fc89038    	fmul.2d	v24, v1, v8[0]
100040674: 4e78d498    	fadd.2d	v24, v4, v24
100040678: 4fc89004    	fmul.2d	v4, v0, v8[0]
10004067c: 4e64d4df    	fadd.2d	v31, v6, v4
100040680: 4fc89824    	fmul.2d	v4, v1, v8[1]
100040684: 4e64d739    	fadd.2d	v25, v25, v4
100040688: 4fc89804    	fmul.2d	v4, v0, v8[1]
10004068c: 4e64d75a    	fadd.2d	v26, v26, v4
100040690: 4fc29024    	fmul.2d	v4, v1, v2[0]
100040694: 4e64d77b    	fadd.2d	v27, v27, v4
100040698: 4fc29004    	fmul.2d	v4, v0, v2[0]
10004069c: 4e64d79c    	fadd.2d	v28, v28, v4
1000406a0: 4fc29824    	fmul.2d	v4, v1, v2[1]
1000406a4: 4e64d7bd    	fadd.2d	v29, v29, v4
1000406a8: 4fc29802    	fmul.2d	v2, v0, v2[1]
1000406ac: 4e62d7de    	fadd.2d	v30, v30, v2
1000406b0: 3ccb03e9    	ldur	q9, [sp, #176]
1000406b4: 3dc077e8    	ldr	q8, [sp, #464]
1000406b8: ad5e01a4    	ldp	q4, q0, [x13, #960]
1000406bc: 4fc49121    	fmul.2d	v1, v9, v4[0]
1000406c0: 4e61d461    	fadd.2d	v1, v3, v1
1000406c4: 4fc49102    	fmul.2d	v2, v8, v4[0]
1000406c8: 4e62d4a2    	fadd.2d	v2, v5, v2
1000406cc: 4fc49923    	fmul.2d	v3, v9, v4[1]
1000406d0: 4e63d4e3    	fadd.2d	v3, v7, v3
1000406d4: 4fc49904    	fmul.2d	v4, v8, v4[1]
1000406d8: 4e64d664    	fadd.2d	v4, v19, v4
1000406dc: 4fc09125    	fmul.2d	v5, v9, v0[0]
1000406e0: 4e65d685    	fadd.2d	v5, v20, v5
1000406e4: 4fc09106    	fmul.2d	v6, v8, v0[0]
1000406e8: 4e66d6a6    	fadd.2d	v6, v21, v6
1000406ec: 4fc09927    	fmul.2d	v7, v9, v0[1]
1000406f0: 4e67d6c7    	fadd.2d	v7, v22, v7
1000406f4: 4fc09913    	fmul.2d	v19, v8, v0[1]
1000406f8: 4e73d6f3    	fadd.2d	v19, v23, v19
1000406fc: ad5f29b6    	ldp	q22, q10, [x13, #992]
100040700: 4fd69120    	fmul.2d	v0, v9, v22[0]
100040704: 4e60d700    	fadd.2d	v0, v24, v0
100040708: 4fd69114    	fmul.2d	v20, v8, v22[0]
10004070c: 4e74d7f4    	fadd.2d	v20, v31, v20
100040710: 4fd69935    	fmul.2d	v21, v9, v22[1]
100040714: 4e75d735    	fadd.2d	v21, v25, v21
100040718: 4fd69916    	fmul.2d	v22, v8, v22[1]
10004071c: 4e76d756    	fadd.2d	v22, v26, v22
100040720: 4fca9137    	fmul.2d	v23, v9, v10[0]
100040724: 4e77d777    	fadd.2d	v23, v27, v23
100040728: 4fca9118    	fmul.2d	v24, v8, v10[0]
10004072c: 4e78d798    	fadd.2d	v24, v28, v24
100040730: 4fca9939    	fmul.2d	v25, v9, v10[1]
100040734: 4e79d7b9    	fadd.2d	v25, v29, v25
100040738: 4fca991a    	fmul.2d	v26, v8, v10[1]
10004073c: 4e7ad7da    	fadd.2d	v26, v30, v26
100040740: 3ccc03fc    	ldur	q28, [sp, #192]
100040744: 3dc07bfb    	ldr	q27, [sp, #480]
100040748: 912400c6    	add	x6, x6, #2304
10004074c: ad4074de    	ldp	q30, q29, [x6]
100040750: 4fde939f    	fmul.2d	v31, v28, v30[0]
100040754: 4e7fd421    	fadd.2d	v1, v1, v31
100040758: 4fde937f    	fmul.2d	v31, v27, v30[0]
10004075c: 4e7fd442    	fadd.2d	v2, v2, v31
100040760: 4fde9b9f    	fmul.2d	v31, v28, v30[1]
100040764: 4e7fd463    	fadd.2d	v3, v3, v31
100040768: 4fde9b7e    	fmul.2d	v30, v27, v30[1]
10004076c: 4e7ed484    	fadd.2d	v4, v4, v30
100040770: 4fdd939e    	fmul.2d	v30, v28, v29[0]
100040774: 4e7ed4a5    	fadd.2d	v5, v5, v30
100040778: 4fdd937e    	fmul.2d	v30, v27, v29[0]
10004077c: 4e7ed4c6    	fadd.2d	v6, v6, v30
100040780: 4fdd9b9e    	fmul.2d	v30, v28, v29[1]
100040784: 4e7ed4e7    	fadd.2d	v7, v7, v30
100040788: 4fdd9b7d    	fmul.2d	v29, v27, v29[1]
10004078c: 4e7dd673    	fadd.2d	v19, v19, v29
100040790: ad4174de    	ldp	q30, q29, [x6, #32]
100040794: 4fde939f    	fmul.2d	v31, v28, v30[0]
100040798: 4e7fd400    	fadd.2d	v0, v0, v31
10004079c: 4fde937f    	fmul.2d	v31, v27, v30[0]
1000407a0: 4e7fd694    	fadd.2d	v20, v20, v31
1000407a4: 4fde9b9f    	fmul.2d	v31, v28, v30[1]
1000407a8: 4e7fd6b5    	fadd.2d	v21, v21, v31
1000407ac: 4fde9b7e    	fmul.2d	v30, v27, v30[1]
1000407b0: 4e7ed6d6    	fadd.2d	v22, v22, v30
1000407b4: 4fdd939e    	fmul.2d	v30, v28, v29[0]
1000407b8: 4e7ed6f7    	fadd.2d	v23, v23, v30
1000407bc: 4fdd937e    	fmul.2d	v30, v27, v29[0]
1000407c0: 4e7ed718    	fadd.2d	v24, v24, v30
1000407c4: 4fdd9b9c    	fmul.2d	v28, v28, v29[1]
1000407c8: 4e7cd739    	fadd.2d	v25, v25, v28
1000407cc: 4fdd9b7b    	fmul.2d	v27, v27, v29[1]
1000407d0: 4e7bd75a    	fadd.2d	v26, v26, v27
1000407d4: 3ccd03fc    	ldur	q28, [sp, #208]
1000407d8: 3dc07ffb    	ldr	q27, [sp, #496]
1000407dc: ad4674de    	ldp	q30, q29, [x6, #192]
1000407e0: 4fde939f    	fmul.2d	v31, v28, v30[0]
1000407e4: 4e7fd421    	fadd.2d	v1, v1, v31
1000407e8: 4fde937f    	fmul.2d	v31, v27, v30[0]
1000407ec: 4e7fd442    	fadd.2d	v2, v2, v31
1000407f0: 4fde9b9f    	fmul.2d	v31, v28, v30[1]
1000407f4: 4e7fd463    	fadd.2d	v3, v3, v31
1000407f8: 4fde9b7e    	fmul.2d	v30, v27, v30[1]
1000407fc: 4e7ed484    	fadd.2d	v4, v4, v30
100040800: 4fdd939e    	fmul.2d	v30, v28, v29[0]
100040804: 4e7ed4a5    	fadd.2d	v5, v5, v30
100040808: 4fdd937e    	fmul.2d	v30, v27, v29[0]
10004080c: 4e7ed4c6    	fadd.2d	v6, v6, v30
100040810: 4fdd9b9e    	fmul.2d	v30, v28, v29[1]
100040814: 4e7ed4e7    	fadd.2d	v7, v7, v30
100040818: 4fdd9b7d    	fmul.2d	v29, v27, v29[1]
10004081c: 4e7dd673    	fadd.2d	v19, v19, v29
100040820: ad4774de    	ldp	q30, q29, [x6, #224]
100040824: 4fde939f    	fmul.2d	v31, v28, v30[0]
100040828: 4e7fd400    	fadd.2d	v0, v0, v31
10004082c: 4fde937f    	fmul.2d	v31, v27, v30[0]
100040830: 4e7fd694    	fadd.2d	v20, v20, v31
100040834: 4fde9b9f    	fmul.2d	v31, v28, v30[1]
100040838: 4e7fd6b5    	fadd.2d	v21, v21, v31
10004083c: 4fde9b7e    	fmul.2d	v30, v27, v30[1]
100040840: 4e7ed6d6    	fadd.2d	v22, v22, v30
100040844: 4fdd939e    	fmul.2d	v30, v28, v29[0]
100040848: 4e7ed6f7    	fadd.2d	v23, v23, v30
10004084c: 4fdd937e    	fmul.2d	v30, v27, v29[0]
100040850: 4e7ed718    	fadd.2d	v24, v24, v30
100040854: 4fdd9b9c    	fmul.2d	v28, v28, v29[1]
100040858: 4e7cd739    	fadd.2d	v25, v25, v28
10004085c: 4fdd9b7b    	fmul.2d	v27, v27, v29[1]
100040860: 4e7bd75a    	fadd.2d	v26, v26, v27
100040864: 3cce03fc    	ldur	q28, [sp, #224]
100040868: 3dc083fb    	ldr	q27, [sp, #512]
10004086c: ad4c74de    	ldp	q30, q29, [x6, #384]
100040870: 4fde939f    	fmul.2d	v31, v28, v30[0]
100040874: 4e7fd421    	fadd.2d	v1, v1, v31
100040878: 4fde937f    	fmul.2d	v31, v27, v30[0]
10004087c: 4e7fd442    	fadd.2d	v2, v2, v31
100040880: 4fde9b9f    	fmul.2d	v31, v28, v30[1]
100040884: 4e7fd463    	fadd.2d	v3, v3, v31
100040888: 4fde9b7e    	fmul.2d	v30, v27, v30[1]
10004088c: 4e7ed484    	fadd.2d	v4, v4, v30
100040890: 4fdd939e    	fmul.2d	v30, v28, v29[0]
100040894: 4e7ed4a5    	fadd.2d	v5, v5, v30
100040898: 4fdd937e    	fmul.2d	v30, v27, v29[0]
10004089c: 4e7ed4c6    	fadd.2d	v6, v6, v30
1000408a0: 4fdd9b9e    	fmul.2d	v30, v28, v29[1]
1000408a4: 4e7ed4e7    	fadd.2d	v7, v7, v30
1000408a8: 4fdd9b7d    	fmul.2d	v29, v27, v29[1]
1000408ac: 4e7dd673    	fadd.2d	v19, v19, v29
1000408b0: ad4d74de    	ldp	q30, q29, [x6, #416]
1000408b4: 4fde939f    	fmul.2d	v31, v28, v30[0]
1000408b8: 4e7fd400    	fadd.2d	v0, v0, v31
1000408bc: 4fde937f    	fmul.2d	v31, v27, v30[0]
1000408c0: 4e7fd694    	fadd.2d	v20, v20, v31
1000408c4: 4fde9b9f    	fmul.2d	v31, v28, v30[1]
1000408c8: 4e7fd6b5    	fadd.2d	v21, v21, v31
1000408cc: 4fde9b7e    	fmul.2d	v30, v27, v30[1]
1000408d0: 4e7ed6d6    	fadd.2d	v22, v22, v30
1000408d4: 4fdd939e    	fmul.2d	v30, v28, v29[0]
1000408d8: 4e7ed6f7    	fadd.2d	v23, v23, v30
1000408dc: 4fdd937e    	fmul.2d	v30, v27, v29[0]
1000408e0: 4e7ed718    	fadd.2d	v24, v24, v30
1000408e4: 4fdd9b9c    	fmul.2d	v28, v28, v29[1]
1000408e8: 4e7cd739    	fadd.2d	v25, v25, v28
1000408ec: 4fdd9b7b    	fmul.2d	v27, v27, v29[1]
1000408f0: 4e7bd75a    	fadd.2d	v26, v26, v27
1000408f4: 3ccf03fc    	ldur	q28, [sp, #240]
1000408f8: 3dc087fb    	ldr	q27, [sp, #528]
1000408fc: ad5274de    	ldp	q30, q29, [x6, #576]
100040900: 4fde939f    	fmul.2d	v31, v28, v30[0]
100040904: 4e7fd421    	fadd.2d	v1, v1, v31
100040908: 4fde937f    	fmul.2d	v31, v27, v30[0]
10004090c: 4e7fd442    	fadd.2d	v2, v2, v31
100040910: 4fde9b9f    	fmul.2d	v31, v28, v30[1]
100040914: 4e7fd463    	fadd.2d	v3, v3, v31
100040918: 4fde9b7e    	fmul.2d	v30, v27, v30[1]
10004091c: 4e7ed484    	fadd.2d	v4, v4, v30
100040920: 4fdd939e    	fmul.2d	v30, v28, v29[0]
100040924: 4e7ed4a5    	fadd.2d	v5, v5, v30
100040928: 4fdd937e    	fmul.2d	v30, v27, v29[0]
10004092c: 4e7ed4c6    	fadd.2d	v6, v6, v30
100040930: 4fdd9b9e    	fmul.2d	v30, v28, v29[1]
100040934: 4e7ed4e7    	fadd.2d	v7, v7, v30
100040938: 4fdd9b7d    	fmul.2d	v29, v27, v29[1]
10004093c: 4e7dd673    	fadd.2d	v19, v19, v29
100040940: ad5374de    	ldp	q30, q29, [x6, #608]
100040944: 4fde939f    	fmul.2d	v31, v28, v30[0]
100040948: 4e7fd400    	fadd.2d	v0, v0, v31
10004094c: 4fde937f    	fmul.2d	v31, v27, v30[0]
100040950: 4e7fd694    	fadd.2d	v20, v20, v31
100040954: 4fde9b9f    	fmul.2d	v31, v28, v30[1]
100040958: 4e7fd6b5    	fadd.2d	v21, v21, v31
10004095c: 4fde9b7e    	fmul.2d	v30, v27, v30[1]
100040960: 4e7ed6d6    	fadd.2d	v22, v22, v30
100040964: 4fdd939e    	fmul.2d	v30, v28, v29[0]
100040968: 4e7ed6f7    	fadd.2d	v23, v23, v30
10004096c: 4fdd937e    	fmul.2d	v30, v27, v29[0]
100040970: 4e7ed718    	fadd.2d	v24, v24, v30
100040974: 4fdd9b9c    	fmul.2d	v28, v28, v29[1]
100040978: 4e7cd739    	fadd.2d	v25, v25, v28
10004097c: 4fdd9b7b    	fmul.2d	v27, v27, v29[1]
100040980: 4e7bd75a    	fadd.2d	v26, v26, v27
100040984: 3dc043ff    	ldr	q31, [sp, #256]
100040988: 3dc08be8    	ldr	q8, [sp, #544]
10004098c: ad5874db    	ldp	q27, q29, [x6, #768]
100040990: 4fdb93fc    	fmul.2d	v28, v31, v27[0]
100040994: 4e7cd421    	fadd.2d	v1, v1, v28
100040998: 4fdb911c    	fmul.2d	v28, v8, v27[0]
10004099c: 4e7cd442    	fadd.2d	v2, v2, v28
1000409a0: 4fdb9bfc    	fmul.2d	v28, v31, v27[1]
1000409a4: 4e7cd463    	fadd.2d	v3, v3, v28
1000409a8: 4fdb991b    	fmul.2d	v27, v8, v27[1]
1000409ac: 4e7bd49b    	fadd.2d	v27, v4, v27
1000409b0: 4fdd93e4    	fmul.2d	v4, v31, v29[0]
1000409b4: 4e64d4bc    	fadd.2d	v28, v5, v4
1000409b8: 4fdd9104    	fmul.2d	v4, v8, v29[0]
1000409bc: 4e64d4c6    	fadd.2d	v6, v6, v4
1000409c0: 4fdd9be4    	fmul.2d	v4, v31, v29[1]
1000409c4: 4e64d4e7    	fadd.2d	v7, v7, v4
1000409c8: 4fdd9904    	fmul.2d	v4, v8, v29[1]
1000409cc: 4e64d673    	fadd.2d	v19, v19, v4
1000409d0: ad5910c5    	ldp	q5, q4, [x6, #800]
1000409d4: 4fc593fd    	fmul.2d	v29, v31, v5[0]
1000409d8: 4e7dd400    	fadd.2d	v0, v0, v29
1000409dc: 4fc5911d    	fmul.2d	v29, v8, v5[0]
1000409e0: 4e7dd694    	fadd.2d	v20, v20, v29
1000409e4: 4fc59bfd    	fmul.2d	v29, v31, v5[1]
1000409e8: 4e7dd6b5    	fadd.2d	v21, v21, v29
1000409ec: 4fc59905    	fmul.2d	v5, v8, v5[1]
1000409f0: 4e65d6d6    	fadd.2d	v22, v22, v5
1000409f4: 4fc493e5    	fmul.2d	v5, v31, v4[0]
1000409f8: 4e65d6fd    	fadd.2d	v29, v23, v5
1000409fc: 4fc49105    	fmul.2d	v5, v8, v4[0]
100040a00: 4e65d71e    	fadd.2d	v30, v24, v5
100040a04: 4fc49be5    	fmul.2d	v5, v31, v4[1]
100040a08: 4e65d73f    	fadd.2d	v31, v25, v5
100040a0c: 4fc49904    	fmul.2d	v4, v8, v4[1]
100040a10: 4e64d748    	fadd.2d	v8, v26, v4
100040a14: 3dc047ea    	ldr	q10, [sp, #272]
100040a18: 3dc08fe9    	ldr	q9, [sp, #560]
100040a1c: ad5e2cc5    	ldp	q5, q11, [x6, #960]
100040a20: 4fc59144    	fmul.2d	v4, v10, v5[0]
100040a24: 4e64d437    	fadd.2d	v23, v1, v4
100040a28: 4fc59121    	fmul.2d	v1, v9, v5[0]
100040a2c: 4e61d444    	fadd.2d	v4, v2, v1
100040a30: 4fc59941    	fmul.2d	v1, v10, v5[1]
100040a34: 4e61d478    	fadd.2d	v24, v3, v1
100040a38: 4fc59921    	fmul.2d	v1, v9, v5[1]
100040a3c: 4e61d765    	fadd.2d	v5, v27, v1
100040a40: 4fcb9141    	fmul.2d	v1, v10, v11[0]
100040a44: 4e61d799    	fadd.2d	v25, v28, v1
100040a48: 4fcb9121    	fmul.2d	v1, v9, v11[0]
100040a4c: 4e61d4c6    	fadd.2d	v6, v6, v1
100040a50: 4fcb9941    	fmul.2d	v1, v10, v11[1]
100040a54: 4e61d4fa    	fadd.2d	v26, v7, v1
100040a58: 4fcb9921    	fmul.2d	v1, v9, v11[1]
100040a5c: 4e61d667    	fadd.2d	v7, v19, v1
100040a60: ad5f0cc1    	ldp	q1, q3, [x6, #992]
100040a64: 4fc19142    	fmul.2d	v2, v10, v1[0]
100040a68: 4e62d413    	fadd.2d	v19, v0, v2
100040a6c: 4fc19120    	fmul.2d	v0, v9, v1[0]
100040a70: 4e60d680    	fadd.2d	v0, v20, v0
100040a74: 4fc19942    	fmul.2d	v2, v10, v1[1]
100040a78: 4e62d6b4    	fadd.2d	v20, v21, v2
100040a7c: 4fc19921    	fmul.2d	v1, v9, v1[1]
100040a80: 4e61d6c1    	fadd.2d	v1, v22, v1
100040a84: 4fc39142    	fmul.2d	v2, v10, v3[0]
100040a88: 4e62d7b5    	fadd.2d	v21, v29, v2
100040a8c: 4fc39122    	fmul.2d	v2, v9, v3[0]
100040a90: 4e62d7c2    	fadd.2d	v2, v30, v2
100040a94: 4fc39956    	fmul.2d	v22, v10, v3[1]
100040a98: 4e76d7f6    	fadd.2d	v22, v31, v22
100040a9c: 4fc39923    	fmul.2d	v3, v9, v3[1]
100040aa0: 4e63d503    	fadd.2d	v3, v8, v3
100040aa4: 3ce56abb    	ldr	q27, [x21, x5]
100040aa8: 91000881    	add	x1, x4, #2
100040aac: d37df021    	lsl	x1, x1, #3
100040ab0: 3ce16abc    	ldr	q28, [x21, x1]
100040ab4: 4ed81afd    	uzp1.2d	v29, v23, v24
100040ab8: 6e7bde5b    	fmul.2d	v27, v18, v27
100040abc: 4e7bd7bb    	fadd.2d	v27, v29, v27
100040ac0: 4eda1b3d    	uzp1.2d	v29, v25, v26
100040ac4: 6e7cde5c    	fmul.2d	v28, v18, v28
100040ac8: 4e7cd7bc    	fadd.2d	v28, v29, v28
100040acc: 8b040c61    	add	x1, x3, x4, lsl #3
100040ad0: ad00703b    	stp	q27, q28, [x1]
100040ad4: 91006081    	add	x1, x4, #24
100040ad8: d37df025    	lsl	x5, x1, #3
100040adc: 3ce56abb    	ldr	q27, [x21, x5]
100040ae0: 91006885    	add	x5, x4, #26
100040ae4: d37df0a5    	lsl	x5, x5, #3
100040ae8: 3ce56abc    	ldr	q28, [x21, x5]
100040aec: 4ed85af7    	uzp2.2d	v23, v23, v24
100040af0: 6e7bde58    	fmul.2d	v24, v18, v27
100040af4: 4e78d6f7    	fadd.2d	v23, v23, v24
100040af8: 4eda5b38    	uzp2.2d	v24, v25, v26
100040afc: 6e7cde59    	fmul.2d	v25, v18, v28
100040b00: 4e79d718    	fadd.2d	v24, v24, v25
100040b04: 8b010c61    	add	x1, x3, x1, lsl #3
100040b08: ad006037    	stp	q23, q24, [x1]
100040b0c: 91001081    	add	x1, x4, #4
100040b10: d37df025    	lsl	x5, x1, #3
100040b14: 3ce56ab7    	ldr	q23, [x21, x5]
100040b18: 91001885    	add	x5, x4, #6
100040b1c: d37df0a5    	lsl	x5, x5, #3
100040b20: 3ce56ab8    	ldr	q24, [x21, x5]
100040b24: 4ed41a79    	uzp1.2d	v25, v19, v20
100040b28: 6e77de57    	fmul.2d	v23, v18, v23
100040b2c: 4e77d737    	fadd.2d	v23, v25, v23
100040b30: 4ed61ab9    	uzp1.2d	v25, v21, v22
100040b34: 6e78de58    	fmul.2d	v24, v18, v24
100040b38: 4e78d738    	fadd.2d	v24, v25, v24
100040b3c: 8b010c61    	add	x1, x3, x1, lsl #3
100040b40: ad006037    	stp	q23, q24, [x1]
100040b44: 91007081    	add	x1, x4, #28
100040b48: d37df025    	lsl	x5, x1, #3
100040b4c: 3ce56ab7    	ldr	q23, [x21, x5]
100040b50: 91007885    	add	x5, x4, #30
100040b54: d37df0a5    	lsl	x5, x5, #3
100040b58: 3ce56ab8    	ldr	q24, [x21, x5]
100040b5c: 4ed45a73    	uzp2.2d	v19, v19, v20
100040b60: 6e77de54    	fmul.2d	v20, v18, v23
100040b64: 4e74d673    	fadd.2d	v19, v19, v20
100040b68: 4ed65ab4    	uzp2.2d	v20, v21, v22
100040b6c: 6e78de55    	fmul.2d	v21, v18, v24
100040b70: 4e75d694    	fadd.2d	v20, v20, v21
100040b74: 8b010c61    	add	x1, x3, x1, lsl #3
100040b78: ad005033    	stp	q19, q20, [x1]
100040b7c: 9100c081    	add	x1, x4, #48
100040b80: d37df025    	lsl	x5, x1, #3
100040b84: 3ce56ab3    	ldr	q19, [x21, x5]
100040b88: 9100c885    	add	x5, x4, #50
100040b8c: d37df0a5    	lsl	x5, x5, #3
100040b90: 3ce56ab4    	ldr	q20, [x21, x5]
100040b94: 4ec51895    	uzp1.2d	v21, v4, v5
100040b98: 6e73de53    	fmul.2d	v19, v18, v19
100040b9c: 4e73d6b3    	fadd.2d	v19, v21, v19
100040ba0: 4ec718d5    	uzp1.2d	v21, v6, v7
100040ba4: 6e74de54    	fmul.2d	v20, v18, v20
100040ba8: 4e74d6b4    	fadd.2d	v20, v21, v20
100040bac: 8b010c61    	add	x1, x3, x1, lsl #3
100040bb0: ad005033    	stp	q19, q20, [x1]
100040bb4: 91012081    	add	x1, x4, #72
100040bb8: d37df025    	lsl	x5, x1, #3
100040bbc: 3ce56ab3    	ldr	q19, [x21, x5]
100040bc0: 91012885    	add	x5, x4, #74
100040bc4: d37df0a5    	lsl	x5, x5, #3
100040bc8: 3ce56ab4    	ldr	q20, [x21, x5]
100040bcc: 4ec55884    	uzp2.2d	v4, v4, v5
100040bd0: 6e73de45    	fmul.2d	v5, v18, v19
100040bd4: 4e65d484    	fadd.2d	v4, v4, v5
100040bd8: 4ec758c5    	uzp2.2d	v5, v6, v7
100040bdc: 6e74de46    	fmul.2d	v6, v18, v20
100040be0: 4e66d4a5    	fadd.2d	v5, v5, v6
100040be4: 8b010c61    	add	x1, x3, x1, lsl #3
100040be8: ad001424    	stp	q4, q5, [x1]
100040bec: 9100d081    	add	x1, x4, #52
100040bf0: d37df025    	lsl	x5, x1, #3
100040bf4: 3ce56aa4    	ldr	q4, [x21, x5]
100040bf8: 9100d885    	add	x5, x4, #54
100040bfc: d37df0a5    	lsl	x5, x5, #3
100040c00: 3ce56aa5    	ldr	q5, [x21, x5]
100040c04: 4ec11806    	uzp1.2d	v6, v0, v1
100040c08: 6e64de44    	fmul.2d	v4, v18, v4
100040c0c: 4e64d4c4    	fadd.2d	v4, v6, v4
100040c10: 4ec31846    	uzp1.2d	v6, v2, v3
100040c14: 6e65de45    	fmul.2d	v5, v18, v5
100040c18: 4e65d4c5    	fadd.2d	v5, v6, v5
100040c1c: 8b010c61    	add	x1, x3, x1, lsl #3
100040c20: ad001424    	stp	q4, q5, [x1]
100040c24: 91013081    	add	x1, x4, #76
100040c28: d37df025    	lsl	x5, x1, #3
100040c2c: 3ce56aa4    	ldr	q4, [x21, x5]
100040c30: 91013885    	add	x5, x4, #78
100040c34: d37df0a5    	lsl	x5, x5, #3
100040c38: 3ce56aa5    	ldr	q5, [x21, x5]
100040c3c: 4ec15800    	uzp2.2d	v0, v0, v1
100040c40: 6e64de41    	fmul.2d	v1, v18, v4
100040c44: 4e61d400    	fadd.2d	v0, v0, v1
100040c48: 4ec35841    	uzp2.2d	v1, v2, v3
100040c4c: 6e65de42    	fmul.2d	v2, v18, v5
100040c50: 4e62d421    	fadd.2d	v1, v1, v2
100040c54: 8b010c61    	add	x1, x3, x1, lsl #3
100040c58: ad000420    	stp	q0, q1, [x1]
100040c5c: 91002084    	add	x4, x4, #8
100040c60: f100609f    	cmp	x4, #24
100040c64: 54ffa083    	b.lo	0x100040074 <_mech_compact_borrowed_f64_packet_v1+0x4f4>
100040c68: d1000442    	sub	x2, x2, #1
100040c6c: 910b02d6    	add	x22, x22, #704
100040c70: 910c0063    	add	x3, x3, #768
100040c74: 910c02b5    	add	x21, x21, #768
100040c78: b5ff8102    	cbnz	x2, 0x10003fc98 <_mech_compact_borrowed_f64_packet_v1+0x118>
100040c7c: aa1903e2    	mov	x2, x25
100040c80: f9000040    	str	x0, [x2]
100040c84: d2803003    	mov	x3, #384
100040c88: f9000443    	str	x3, [x2, #8]
100040c8c: f9000843    	str	x3, [x2, #16]
100040c90: d2800204    	mov	x4, #16
100040c94: f9000c44    	str	x4, [x2, #24]
100040c98: d2800305    	mov	x5, #24
100040c9c: f9001045    	str	x5, [x2, #32]
100040ca0: aa0e03e1    	mov	x1, x14
100040ca4: f9001441    	str	x1, [x2, #40]
100040ca8: d2800001    	mov	x1, #0
100040cac: aa0103e0    	mov	x0, x1
100040cb0: 910903ff    	add	sp, sp, #576
100040cb4: 6cc127e8    	ldp	d8, d9, [sp], #16
100040cb8: 6cc12fea    	ldp	d10, d11, [sp], #16
100040cbc: 6cc137ec    	ldp	d12, d13, [sp], #16
100040cc0: fc4107ee    	ldr	d14, [sp], #16
100040cc4: a8c153f3    	ldp	x19, x20, [sp], #16
100040cc8: a8c15bf5    	ldp	x21, x22, [sp], #16
100040ccc: a8c163f7    	ldp	x23, x24, [sp], #16
100040cd0: a8c16bf9    	ldp	x25, x26, [sp], #16
100040cd4: f84107fb    	ldr	x27, [sp], #16
100040cd8: a8c17bfd    	ldp	x29, x30, [sp], #16
100040cdc: d65f0fff    	retab
100040ce0: 97ffedc8    	bl	0x10003c400 <_mech_compact_generic_borrowed_product>
100040ce4: 910903ff    	add	sp, sp, #576
100040ce8: 6cc127e8    	ldp	d8, d9, [sp], #16
100040cec: 6cc12fea    	ldp	d10, d11, [sp], #16
100040cf0: 6cc137ec    	ldp	d12, d13, [sp], #16
100040cf4: fc4107ee    	ldr	d14, [sp], #16
100040cf8: a8c153f3    	ldp	x19, x20, [sp], #16
100040cfc: a8c15bf5    	ldp	x21, x22, [sp], #16
100040d00: a8c163f7    	ldp	x23, x24, [sp], #16
100040d04: a8c16bf9    	ldp	x25, x26, [sp], #16
100040d08: f84107fb    	ldr	x27, [sp], #16
100040d0c: a8c17bfd    	ldp	x29, x30, [sp], #16
100040d10: d65f0fff    	retab
100040d14: aa1a03e0    	mov	x0, x26
100040d18: aa1b03e1    	mov	x1, x27
100040d1c: aa1903e2    	mov	x2, x25
100040d20: 17fffff0    	b	0x100040ce0 <_mech_compact_borrowed_f64_packet_v1+0x1160>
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
