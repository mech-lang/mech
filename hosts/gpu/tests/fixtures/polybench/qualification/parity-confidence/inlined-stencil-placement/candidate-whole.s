
/private/tmp/mech-polybench-inlined-placement/all-arm/whole/arm/jacobi-1d/original/worker:	file format mach-o arm64

Disassembly of section __TEXT,__text:

000000010003fd00 <_mech_compact_f64_group_into_v1>:
10003fd00: d503237f    	pacibsp
10003fd04: a9bf7bfd    	stp	x29, x30, [sp, #-16]!
10003fd08: 910003fd    	mov	x29, sp
10003fd0c: d10383ff    	sub	sp, sp, #224
10003fd10: f9401403    	ldr	x3, [x0, #40]
10003fd14: f9402c04    	ldr	x4, [x0, #88]
10003fd18: aa040063    	orr	x3, x3, x4
10003fd1c: f100007f    	cmp	x3, #0
10003fd20: 54002a61    	b.ne	0x10004026c <_mech_compact_f64_group_into_v1+0x56c>
10003fd24: f9403003    	ldr	x3, [x0, #96]
10003fd28: f9400005    	ldr	x5, [x0]
10003fd2c: f940040c    	ldr	x12, [x0, #8]
10003fd30: f9400808    	ldr	x8, [x0, #16]
10003fd34: f9400c0e    	ldr	x14, [x0, #24]
10003fd38: f940100d    	ldr	x13, [x0, #32]
10003fd3c: f9401804    	ldr	x4, [x0, #48]
10003fd40: f9401c09    	ldr	x9, [x0, #56]
10003fd44: f9402007    	ldr	x7, [x0, #64]
10003fd48: f940240b    	ldr	x11, [x0, #72]
10003fd4c: f940280a    	ldr	x10, [x0, #80]
10003fd50: f9403406    	ldr	x6, [x0, #104]
10003fd54: d28003cf    	mov	x15, #30
10003fd58: d27f0d8c    	eor	x12, x12, #0x1e
10003fd5c: d27f0dce    	eor	x14, x14, #0x1e
10003fd60: aa0e018c    	orr	x12, x12, x14
10003fd64: d24001ad    	eor	x13, x13, #0x1
10003fd68: aa0d018d    	orr	x13, x12, x13
10003fd6c: d10004ac    	sub	x12, x5, #1
10003fd70: 92801e2e    	mov	x14, #-242
10003fd74: f10001bf    	cmp	x13, #0
10003fd78: fa4f0100    	ccmp	x8, x15, #0, eq
10003fd7c: fa4e2182    	ccmp	x12, x14, #2, hs
10003fd80: 54002768    	b.hi	0x10004026c <_mech_compact_f64_group_into_v1+0x56c>
10003fd84: d28003c8    	mov	x8, #30
10003fd88: d27f0d29    	eor	x9, x9, #0x1e
10003fd8c: d27f0d6b    	eor	x11, x11, #0x1e
10003fd90: aa0b0129    	orr	x9, x9, x11
10003fd94: d240014a    	eor	x10, x10, #0x1
10003fd98: aa0a012a    	orr	x10, x9, x10
10003fd9c: d1000489    	sub	x9, x4, #1
10003fda0: 92801e2b    	mov	x11, #-242
10003fda4: f100015f    	cmp	x10, #0
10003fda8: fa4800e0    	ccmp	x7, x8, #0, eq
10003fdac: fa4b2122    	ccmp	x9, x11, #2, hs
10003fdb0: 540025e8    	b.hi	0x10004026c <_mech_compact_f64_group_into_v1+0x56c>
10003fdb4: d2801e07    	mov	x7, #240
10003fdb8: ab070027    	adds	x7, x1, x7
10003fdbc: 9a9f37ea    	cset	x10, hs
10003fdc0: d2800e08    	mov	x8, #112
10003fdc4: ab080008    	adds	x8, x0, x8
10003fdc8: 9a9f37e9    	cset	x9, hs
10003fdcc: f100785f    	cmp	x2, #30
10003fdd0: 9a9f17e2    	cset	x2, eq
10003fdd4: f100003f    	cmp	x1, #0
10003fdd8: 9a9f07eb    	cset	x11, ne
10003fddc: 0a0b0042    	and	w2, w2, w11
10003fde0: 9240082b    	and	x11, x1, #0x7
10003fde4: f100017f    	cmp	x11, #0
10003fde8: 9a9f17eb    	cset	x11, eq
10003fdec: 0a0b0042    	and	w2, w2, w11
10003fdf0: 53001d4a    	uxtb	w10, w10
10003fdf4: 7100015f    	cmp	w10, #0
10003fdf8: 9a9f17ea    	cset	x10, eq
10003fdfc: 0a0a0042    	and	w2, w2, w10
10003fe00: 12000042    	and	w2, w2, #0x1
10003fe04: eb0500ff    	cmp	x7, x5
10003fe08: 9a9f87ea    	cset	x10, ls
10003fe0c: 9103c0ab    	add	x11, x5, #240
10003fe10: eb01017f    	cmp	x11, x1
10003fe14: 9a9f87eb    	cset	x11, ls
10003fe18: 2a0b014a    	orr	w10, w10, w11
10003fe1c: 0a0a0042    	and	w2, w2, w10
10003fe20: eb0400ff    	cmp	x7, x4
10003fe24: 9a9f87ea    	cset	x10, ls
10003fe28: 9103c08b    	add	x11, x4, #240
10003fe2c: eb01017f    	cmp	x11, x1
10003fe30: 9a9f87eb    	cset	x11, ls
10003fe34: 2a0b014a    	orr	w10, w10, w11
10003fe38: 0a0a0042    	and	w2, w2, w10
10003fe3c: 53001d29    	uxtb	w9, w9
10003fe40: 7100013f    	cmp	w9, #0
10003fe44: 9a9f17e9    	cset	x9, eq
10003fe48: eb0000ff    	cmp	x7, x0
10003fe4c: 9a9f87e0    	cset	x0, ls
10003fe50: eb01011f    	cmp	x8, x1
10003fe54: 9a9f87e7    	cset	x7, ls
10003fe58: 2a070000    	orr	w0, w0, w7
10003fe5c: 0a000120    	and	w0, w9, w0
10003fe60: 0a000040    	and	w0, w2, w0
10003fe64: 53001c00    	uxtb	w0, w0
10003fe68: b4002020    	cbz	x0, 0x10004026c <_mech_compact_f64_group_into_v1+0x56c>
10003fe6c: f100787f    	cmp	x3, #30
10003fe70: 54001ea1    	b.ne	0x100040244 <_mech_compact_f64_group_into_v1+0x544>
10003fe74: fd4000a0    	ldr	d0, [x5]
10003fe78: fd4074b6    	ldr	d22, [x5, #232]
10003fe7c: fd400081    	ldr	d1, [x4]
10003fe80: fd407482    	ldr	d2, [x4, #232]
10003fe84: 3cc080a3    	ldur	q3, [x5, #8]
10003fe88: 3cc180b1    	ldur	q17, [x5, #24]
10003fe8c: 3cc280a5    	ldur	q5, [x5, #40]
10003fe90: 3cc380a7    	ldur	q7, [x5, #56]
10003fe94: 3cc480a4    	ldur	q4, [x5, #72]
10003fe98: 3cc580a6    	ldur	q6, [x5, #88]
10003fe9c: 3cc680b0    	ldur	q16, [x5, #104]
10003fea0: 3cc780b3    	ldur	q19, [x5, #120]
10003fea4: 3cc880b2    	ldur	q18, [x5, #136]
10003fea8: 3cc980b5    	ldur	q21, [x5, #152]
10003feac: 3cca80b8    	ldur	q24, [x5, #168]
10003feb0: 3ccb80b4    	ldur	q20, [x5, #184]
10003feb4: 3ccc80b7    	ldur	q23, [x5, #200]
10003feb8: 3ccd80b9    	ldur	q25, [x5, #216]
10003febc: 4f00e41c    	movi.16b	v28, #0
10003fec0: 92f00000    	mov	x0, #9223372036854775807
10003fec4: 4e080c1a    	dup.2d	v26, x0
10003fec8: 4e3a1c7d    	and.16b	v29, v3, v26
10003fecc: d2ebfe00    	mov	x0, #6913025428013711360
10003fed0: 4e080c1b    	dup.2d	v27, x0
10003fed4: 6efb37bd    	cmhi.2d	v29, v29, v27
10003fed8: 4ebd1f9c    	orr.16b	v28, v28, v29
10003fedc: 4e3a1e3d    	and.16b	v29, v17, v26
10003fee0: 6efb37bd    	cmhi.2d	v29, v29, v27
10003fee4: 4ebd1f9c    	orr.16b	v28, v28, v29
10003fee8: 4e3a1cbd    	and.16b	v29, v5, v26
10003feec: 6efb37bd    	cmhi.2d	v29, v29, v27
10003fef0: 4ebd1f9c    	orr.16b	v28, v28, v29
10003fef4: 4e3a1cfd    	and.16b	v29, v7, v26
10003fef8: 6efb37bd    	cmhi.2d	v29, v29, v27
10003fefc: 4ebd1f9c    	orr.16b	v28, v28, v29
10003ff00: 4e3a1c9d    	and.16b	v29, v4, v26
10003ff04: 6efb37bd    	cmhi.2d	v29, v29, v27
10003ff08: 4ebd1f9c    	orr.16b	v28, v28, v29
10003ff0c: 4e3a1cdd    	and.16b	v29, v6, v26
10003ff10: 6efb37bd    	cmhi.2d	v29, v29, v27
10003ff14: 4ebd1f9c    	orr.16b	v28, v28, v29
10003ff18: 4e3a1e1d    	and.16b	v29, v16, v26
10003ff1c: 6efb37bd    	cmhi.2d	v29, v29, v27
10003ff20: 4ebd1f9c    	orr.16b	v28, v28, v29
10003ff24: 4e3a1e7d    	and.16b	v29, v19, v26
10003ff28: 6efb37bd    	cmhi.2d	v29, v29, v27
10003ff2c: 4ebd1f9c    	orr.16b	v28, v28, v29
10003ff30: 4e3a1e5d    	and.16b	v29, v18, v26
10003ff34: 6efb37bd    	cmhi.2d	v29, v29, v27
10003ff38: 4ebd1f9c    	orr.16b	v28, v28, v29
10003ff3c: 4e3a1ebd    	and.16b	v29, v21, v26
10003ff40: 6efb37bd    	cmhi.2d	v29, v29, v27
10003ff44: 4ebd1f9c    	orr.16b	v28, v28, v29
10003ff48: 4e3a1f1d    	and.16b	v29, v24, v26
10003ff4c: 6efb37bd    	cmhi.2d	v29, v29, v27
10003ff50: 4ebd1f9c    	orr.16b	v28, v28, v29
10003ff54: 4e3a1e9d    	and.16b	v29, v20, v26
10003ff58: 6efb37bd    	cmhi.2d	v29, v29, v27
10003ff5c: 4ebd1f9c    	orr.16b	v28, v28, v29
10003ff60: 4e3a1efd    	and.16b	v29, v23, v26
10003ff64: 6efb37bd    	cmhi.2d	v29, v29, v27
10003ff68: 4ebd1f9c    	orr.16b	v28, v28, v29
10003ff6c: 4e3a1f3d    	and.16b	v29, v25, v26
10003ff70: 6efb37bd    	cmhi.2d	v29, v29, v27
10003ff74: 4ebd1f9c    	orr.16b	v28, v28, v29
10003ff78: 1e604000    	fmov	d0, d0
10003ff7c: 6e1806c0    	mov.d	v0[1], v22[0]
10003ff80: 4e3a1c16    	and.16b	v22, v0, v26
10003ff84: 6efb36d6    	cmhi.2d	v22, v22, v27
10003ff88: 4eb61f96    	orr.16b	v22, v28, v22
10003ff8c: 1e604021    	fmov	d1, d1
10003ff90: 6e180441    	mov.d	v1[1], v2[0]
10003ff94: 4e3a1c22    	and.16b	v2, v1, v26
10003ff98: 6efb3442    	cmhi.2d	v2, v2, v27
10003ff9c: 4ea21ec2    	orr.16b	v2, v22, v2
10003ffa0: 6ea2a442    	umaxp.4s	v2, v2, v2
10003ffa4: 4e083c40    	mov.d	x0, v2[0]
10003ffa8: f100001f    	cmp	x0, #0
10003ffac: 9a9f07e0    	cset	x0, ne
10003ffb0: 53001c00    	uxtb	w0, w0
10003ffb4: 7100001f    	cmp	w0, #0
10003ffb8: 54001461    	b.ne	0x100040244 <_mech_compact_f64_group_into_v1+0x544>
10003ffbc: d29497c0    	mov	x0, #42174
10003ffc0: f2ab4620    	movk	x0, #23089, lsl #16
10003ffc4: f2caa8e0    	movk	x0, #21831, lsl #32
10003ffc8: f2e7faa0    	movk	x0, #16341, lsl #48
10003ffcc: 4e080c02    	dup.2d	v2, x0
10003ffd0: 3c8d03e2    	stur	q2, [sp, #208]
10003ffd4: 4ed3187c    	uzp1.2d	v28, v3, v19
10003ffd8: 4ed95a1e    	uzp2.2d	v30, v16, v25
10003ffdc: 4ed35876    	uzp2.2d	v22, v3, v19
10003ffe0: 4ed91a03    	uzp1.2d	v3, v16, v25
10003ffe4: 4ed21a30    	uzp1.2d	v16, v17, v18
10003ffe8: 4ed25a33    	uzp2.2d	v19, v17, v18
10003ffec: 4ed518b2    	uzp1.2d	v18, v5, v21
10003fff0: 4ed558b5    	uzp2.2d	v21, v5, v21
10003fff4: 4ed818e5    	uzp1.2d	v5, v7, v24
10003fff8: 4ed858e7    	uzp2.2d	v7, v7, v24
10003fffc: 4ed41891    	uzp1.2d	v17, v4, v20
100040000: 4ed45894    	uzp2.2d	v20, v4, v20
100040004: 4ed718c4    	uzp1.2d	v4, v6, v23
100040008: 4ed758c6    	uzp2.2d	v6, v6, v23
10004000c: f10000df    	cmp	x6, #0
100040010: 540004a1    	b.ne	0x1000400a4 <_mech_compact_f64_group_into_v1+0x3a4>
100040014: 4ed61b97    	uzp1.2d	v23, v28, v22
100040018: 3c808037    	stur	q23, [x1, #8]
10004001c: 4ed31a17    	uzp1.2d	v23, v16, v19
100040020: 3c818037    	stur	q23, [x1, #24]
100040024: 4ed51a57    	uzp1.2d	v23, v18, v21
100040028: 3c828037    	stur	q23, [x1, #40]
10004002c: 4ec718b7    	uzp1.2d	v23, v5, v7
100040030: 3c838037    	stur	q23, [x1, #56]
100040034: 4ed41a37    	uzp1.2d	v23, v17, v20
100040038: 3c848037    	stur	q23, [x1, #72]
10004003c: 4ec61897    	uzp1.2d	v23, v4, v6
100040040: 3c858037    	stur	q23, [x1, #88]
100040044: 4ede1877    	uzp1.2d	v23, v3, v30
100040048: 3c868037    	stur	q23, [x1, #104]
10004004c: 4ed65b96    	uzp2.2d	v22, v28, v22
100040050: 3c878036    	stur	q22, [x1, #120]
100040054: 4ed35a16    	uzp2.2d	v22, v16, v19
100040058: 3c888036    	stur	q22, [x1, #136]
10004005c: 4ed55a56    	uzp2.2d	v22, v18, v21
100040060: 3c898036    	stur	q22, [x1, #152]
100040064: 4ec758b7    	uzp2.2d	v23, v5, v7
100040068: 3c8a8037    	stur	q23, [x1, #168]
10004006c: 4ed45a38    	uzp2.2d	v24, v17, v20
100040070: 3c8b8038    	stur	q24, [x1, #184]
100040074: 4ec65899    	uzp2.2d	v25, v4, v6
100040078: 3c8c8039    	stur	q25, [x1, #200]
10004007c: 4ede587a    	uzp2.2d	v26, v3, v30
100040080: 3c8d803a    	stur	q26, [x1, #216]
100040084: f94000a0    	ldr	x0, [x5]
100040088: f9000020    	str	x0, [x1]
10004008c: f94074a0    	ldr	x0, [x5, #232]
100040090: f9007420    	str	x0, [x1, #232]
100040094: 52926080    	mov	w0, #37636
100040098: 72a00020    	movk	w0, #1, lsl #16
10004009c: d2800de1    	mov	x1, #111
1000400a0: 1400005c    	b	0x100040210 <_mech_compact_f64_group_into_v1+0x510>
1000400a4: 4ede1817    	uzp1.2d	v23, v0, v30
1000400a8: 4e7cd6f8    	fadd.2d	v24, v23, v28
1000400ac: 4e7ed477    	fadd.2d	v23, v3, v30
1000400b0: 4e76d718    	fadd.2d	v24, v24, v22
1000400b4: 4ec05b99    	uzp2.2d	v25, v28, v0
1000400b8: 4e79d6f9    	fadd.2d	v25, v23, v25
1000400bc: 6e78dc57    	fmul.2d	v23, v2, v24
1000400c0: 6e79dc58    	fmul.2d	v24, v2, v25
1000400c4: 4e76d799    	fadd.2d	v25, v28, v22
1000400c8: 4e70d6d6    	fadd.2d	v22, v22, v16
1000400cc: 4e73d61a    	fadd.2d	v26, v16, v19
1000400d0: 4e72d67b    	fadd.2d	v27, v19, v18
1000400d4: 4e70d730    	fadd.2d	v16, v25, v16
1000400d8: 4e73d6d3    	fadd.2d	v19, v22, v19
1000400dc: 4e72d756    	fadd.2d	v22, v26, v18
1000400e0: 4e75d77a    	fadd.2d	v26, v27, v21
1000400e4: 6e70dc50    	fmul.2d	v16, v2, v16
1000400e8: 6e73dc53    	fmul.2d	v19, v2, v19
1000400ec: 6e76dc59    	fmul.2d	v25, v2, v22
1000400f0: 6e7adc5a    	fmul.2d	v26, v2, v26
1000400f4: 4ed81836    	uzp1.2d	v22, v1, v24
1000400f8: 4e77d6d6    	fadd.2d	v22, v22, v23
1000400fc: 4e70d6fb    	fadd.2d	v27, v23, v16
100040100: 4e73d61c    	fadd.2d	v28, v16, v19
100040104: 4e79d67d    	fadd.2d	v29, v19, v25
100040108: 4e70d6d0    	fadd.2d	v16, v22, v16
10004010c: 4e73d773    	fadd.2d	v19, v27, v19
100040110: 4e79d79b    	fadd.2d	v27, v28, v25
100040114: 4e7ad7bd    	fadd.2d	v29, v29, v26
100040118: 6e70dc5c    	fmul.2d	v28, v2, v16
10004011c: 6e73dc56    	fmul.2d	v22, v2, v19
100040120: 6e7bdc50    	fmul.2d	v16, v2, v27
100040124: 6e7ddc53    	fmul.2d	v19, v2, v29
100040128: 4e75d652    	fadd.2d	v18, v18, v21
10004012c: 4e65d6b5    	fadd.2d	v21, v21, v5
100040130: 4e67d4bb    	fadd.2d	v27, v5, v7
100040134: 4e71d4fd    	fadd.2d	v29, v7, v17
100040138: 4e65d645    	fadd.2d	v5, v18, v5
10004013c: 4e67d6a7    	fadd.2d	v7, v21, v7
100040140: 4e71d772    	fadd.2d	v18, v27, v17
100040144: 4e74d7b5    	fadd.2d	v21, v29, v20
100040148: 6e65dc45    	fmul.2d	v5, v2, v5
10004014c: 6e67dc47    	fmul.2d	v7, v2, v7
100040150: 6e72dc5b    	fmul.2d	v27, v2, v18
100040154: 6e75dc5d    	fmul.2d	v29, v2, v21
100040158: 4e7ad732    	fadd.2d	v18, v25, v26
10004015c: 4e65d755    	fadd.2d	v21, v26, v5
100040160: 4e67d4b9    	fadd.2d	v25, v5, v7
100040164: 4e7bd4fa    	fadd.2d	v26, v7, v27
100040168: 4e65d645    	fadd.2d	v5, v18, v5
10004016c: 4e67d6a7    	fadd.2d	v7, v21, v7
100040170: 4e7bd739    	fadd.2d	v25, v25, v27
100040174: 4e7dd75a    	fadd.2d	v26, v26, v29
100040178: 6e65dc52    	fmul.2d	v18, v2, v5
10004017c: 6e67dc55    	fmul.2d	v21, v2, v7
100040180: 6e79dc45    	fmul.2d	v5, v2, v25
100040184: 6e7adc47    	fmul.2d	v7, v2, v26
100040188: 4e74d631    	fadd.2d	v17, v17, v20
10004018c: 4e64d694    	fadd.2d	v20, v20, v4
100040190: 4e66d499    	fadd.2d	v25, v4, v6
100040194: 4e63d4da    	fadd.2d	v26, v6, v3
100040198: 4e64d624    	fadd.2d	v4, v17, v4
10004019c: 4e66d686    	fadd.2d	v6, v20, v6
1000401a0: 4e63d723    	fadd.2d	v3, v25, v3
1000401a4: 4e7ed751    	fadd.2d	v17, v26, v30
1000401a8: 6e64dc44    	fmul.2d	v4, v2, v4
1000401ac: 6e66dc46    	fmul.2d	v6, v2, v6
1000401b0: 6e63dc43    	fmul.2d	v3, v2, v3
1000401b4: 6e71dc59    	fmul.2d	v25, v2, v17
1000401b8: 4e7dd771    	fadd.2d	v17, v27, v29
1000401bc: 4e64d7b4    	fadd.2d	v20, v29, v4
1000401c0: 4e66d49a    	fadd.2d	v26, v4, v6
1000401c4: 4e63d4db    	fadd.2d	v27, v6, v3
1000401c8: 4e64d624    	fadd.2d	v4, v17, v4
1000401cc: 4e66d686    	fadd.2d	v6, v20, v6
1000401d0: 4e63d75a    	fadd.2d	v26, v26, v3
1000401d4: 4e79d77b    	fadd.2d	v27, v27, v25
1000401d8: 6e64dc51    	fmul.2d	v17, v2, v4
1000401dc: 6e66dc54    	fmul.2d	v20, v2, v6
1000401e0: 6e7adc44    	fmul.2d	v4, v2, v26
1000401e4: 6e7bdc46    	fmul.2d	v6, v2, v27
1000401e8: 4e79d47a    	fadd.2d	v26, v3, v25
1000401ec: 4e78d723    	fadd.2d	v3, v25, v24
1000401f0: 4e78d758    	fadd.2d	v24, v26, v24
1000401f4: 4ec15af7    	uzp2.2d	v23, v23, v1
1000401f8: 4e77d477    	fadd.2d	v23, v3, v23
1000401fc: 6e78dc43    	fmul.2d	v3, v2, v24
100040200: 6e77dc5e    	fmul.2d	v30, v2, v23
100040204: f10000df    	cmp	x6, #0
100040208: 540001a1    	b.ne	0x10004023c <_mech_compact_f64_group_into_v1+0x53c>
10004020c: 14000013    	b	0x100040258 <_mech_compact_f64_group_into_v1+0x558>
100040210: d2800de2    	mov	x2, #111
100040214: 52926083    	mov	w3, #37636
100040218: 72a00023    	movk	w3, #1, lsl #16
10004021c: eb03001f    	cmp	x0, x3
100040220: fa420020    	ccmp	x1, x2, #0, eq
100040224: 54000241    	b.ne	0x10004026c <_mech_compact_f64_group_into_v1+0x56c>
100040228: d2800001    	mov	x1, #0
10004022c: aa0103e0    	mov	x0, x1
100040230: 910383ff    	add	sp, sp, #224
100040234: a8c17bfd    	ldp	x29, x30, [sp], #16
100040238: d65f0fff    	retab
10004023c: d10004c6    	sub	x6, x6, #1
100040240: 17ffff73    	b	0x10004000c <_mech_compact_f64_group_into_v1+0x30c>
100040244: d28000a0    	mov	x0, #5
100040248: f80603e0    	stur	x0, [sp, #96]
10004024c: 52926060    	mov	w0, #37635
100040250: 72a00020    	movk	w0, #1, lsl #16
100040254: 14000004    	b	0x100040264 <_mech_compact_f64_group_into_v1+0x564>
100040258: d2800ca0    	mov	x0, #101
10004025c: f80603e0    	stur	x0, [sp, #96]
100040260: d2800020    	mov	x0, #1
100040264: f84603e1    	ldur	x1, [sp, #96]
100040268: 17ffffea    	b	0x100040210 <_mech_compact_f64_group_into_v1+0x510>
10004026c: 52928060    	mov	w0, #37891
100040270: 72a00020    	movk	w0, #1, lsl #16
100040274: d2800001    	mov	x1, #0
100040278: 910383ff    	add	sp, sp, #224
10004027c: a8c17bfd    	ldp	x29, x30, [sp], #16
100040280: d65f0fff    	retab
