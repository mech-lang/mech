
/private/tmp/mech-polybench-fused-stencil-seed-io/all-arm/whole/arm/jacobi-1d/original/worker:	file format mach-o arm64

Disassembly of section __TEXT,__text:

000000010003fd00 <_mech_compact_f64_group_into_v1>:
10003fd00: d503237f    	pacibsp
10003fd04: a9bf7bfd    	stp	x29, x30, [sp, #-16]!
10003fd08: 910003fd    	mov	x29, sp
10003fd0c: d10383ff    	sub	sp, sp, #224
10003fd10: aa0203ef    	mov	x15, x2
10003fd14: f9401402    	ldr	x2, [x0, #40]
10003fd18: f9402c03    	ldr	x3, [x0, #88]
10003fd1c: aa030042    	orr	x2, x2, x3
10003fd20: f100005f    	cmp	x2, #0
10003fd24: 54002cc1    	b.ne	0x1000402bc <_mech_compact_f64_group_into_v1+0x5bc>
10003fd28: f9403003    	ldr	x3, [x0, #96]
10003fd2c: f9400002    	ldr	x2, [x0]
10003fd30: f940040b    	ldr	x11, [x0, #8]
10003fd34: f9400807    	ldr	x7, [x0, #16]
10003fd38: f9400c0d    	ldr	x13, [x0, #24]
10003fd3c: f940100c    	ldr	x12, [x0, #32]
10003fd40: f9401804    	ldr	x4, [x0, #48]
10003fd44: f9401c08    	ldr	x8, [x0, #56]
10003fd48: f9402006    	ldr	x6, [x0, #64]
10003fd4c: f940240a    	ldr	x10, [x0, #72]
10003fd50: f9402809    	ldr	x9, [x0, #80]
10003fd54: f9403405    	ldr	x5, [x0, #104]
10003fd58: d28003ce    	mov	x14, #30
10003fd5c: d27f0d6b    	eor	x11, x11, #0x1e
10003fd60: d27f0dad    	eor	x13, x13, #0x1e
10003fd64: aa0d016b    	orr	x11, x11, x13
10003fd68: d240018c    	eor	x12, x12, #0x1
10003fd6c: aa0c016c    	orr	x12, x11, x12
10003fd70: d100044b    	sub	x11, x2, #1
10003fd74: 92801e2d    	mov	x13, #-242
10003fd78: f100019f    	cmp	x12, #0
10003fd7c: fa4e00e0    	ccmp	x7, x14, #0, eq
10003fd80: fa4d2162    	ccmp	x11, x13, #2, hs
10003fd84: 540029c8    	b.hi	0x1000402bc <_mech_compact_f64_group_into_v1+0x5bc>
10003fd88: d28003c7    	mov	x7, #30
10003fd8c: d27f0d08    	eor	x8, x8, #0x1e
10003fd90: d27f0d4a    	eor	x10, x10, #0x1e
10003fd94: aa0a0108    	orr	x8, x8, x10
10003fd98: d2400129    	eor	x9, x9, #0x1
10003fd9c: aa090109    	orr	x9, x8, x9
10003fda0: d1000488    	sub	x8, x4, #1
10003fda4: 92801e2a    	mov	x10, #-242
10003fda8: f100013f    	cmp	x9, #0
10003fdac: fa4700c0    	ccmp	x6, x7, #0, eq
10003fdb0: fa4a2102    	ccmp	x8, x10, #2, hs
10003fdb4: 54002848    	b.hi	0x1000402bc <_mech_compact_f64_group_into_v1+0x5bc>
10003fdb8: d2801e06    	mov	x6, #240
10003fdbc: ab060026    	adds	x6, x1, x6
10003fdc0: 9a9f37e9    	cset	x9, hs
10003fdc4: d2800e07    	mov	x7, #112
10003fdc8: ab070007    	adds	x7, x0, x7
10003fdcc: 9a9f37e8    	cset	x8, hs
10003fdd0: aa0f03ea    	mov	x10, x15
10003fdd4: f100795f    	cmp	x10, #30
10003fdd8: 9a9f17ea    	cset	x10, eq
10003fddc: f100003f    	cmp	x1, #0
10003fde0: 9a9f07eb    	cset	x11, ne
10003fde4: 0a0b014a    	and	w10, w10, w11
10003fde8: 9240082b    	and	x11, x1, #0x7
10003fdec: f100017f    	cmp	x11, #0
10003fdf0: 9a9f17eb    	cset	x11, eq
10003fdf4: 0a0b014a    	and	w10, w10, w11
10003fdf8: 53001d29    	uxtb	w9, w9
10003fdfc: 7100013f    	cmp	w9, #0
10003fe00: 9a9f17e9    	cset	x9, eq
10003fe04: 0a090149    	and	w9, w10, w9
10003fe08: 12000129    	and	w9, w9, #0x1
10003fe0c: eb0200df    	cmp	x6, x2
10003fe10: 9a9f87ea    	cset	x10, ls
10003fe14: 9103c04b    	add	x11, x2, #240
10003fe18: eb01017f    	cmp	x11, x1
10003fe1c: 9a9f87eb    	cset	x11, ls
10003fe20: 2a0b014a    	orr	w10, w10, w11
10003fe24: 0a0a0129    	and	w9, w9, w10
10003fe28: eb0400df    	cmp	x6, x4
10003fe2c: 9a9f87ea    	cset	x10, ls
10003fe30: 9103c08b    	add	x11, x4, #240
10003fe34: eb01017f    	cmp	x11, x1
10003fe38: 9a9f87eb    	cset	x11, ls
10003fe3c: 2a0b014a    	orr	w10, w10, w11
10003fe40: 0a0a0129    	and	w9, w9, w10
10003fe44: 53001d08    	uxtb	w8, w8
10003fe48: 7100011f    	cmp	w8, #0
10003fe4c: 9a9f17ea    	cset	x10, eq
10003fe50: eb0000df    	cmp	x6, x0
10003fe54: 9a9f87eb    	cset	x11, ls
10003fe58: eb0100ff    	cmp	x7, x1
10003fe5c: 9a9f87ec    	cset	x12, ls
10003fe60: 2a0c016b    	orr	w11, w11, w12
10003fe64: 0a0b014a    	and	w10, w10, w11
10003fe68: 0a0a012a    	and	w10, w9, w10
10003fe6c: 53001d4a    	uxtb	w10, w10
10003fe70: b400226a    	cbz	x10, 0x1000402bc <_mech_compact_f64_group_into_v1+0x5bc>
10003fe74: f100787f    	cmp	x3, #30
10003fe78: 540020e1    	b.ne	0x100040294 <_mech_compact_f64_group_into_v1+0x594>
10003fe7c: fd400050    	ldr	d16, [x2]
10003fe80: fd407451    	ldr	d17, [x2, #232]
10003fe84: fd400080    	ldr	d0, [x4]
10003fe88: fd407497    	ldr	d23, [x4, #232]
10003fe8c: 91002040    	add	x0, x2, #8
10003fe90: ad40501c    	ldp	q28, q20, [x0]
10003fe94: ad414c12    	ldp	q18, q19, [x0, #32]
10003fe98: ad425815    	ldp	q21, q22, [x0, #64]
10003fe9c: ad437c1e    	ldp	q30, q31, [x0, #96]
10003fea0: ad446c1d    	ldp	q29, q27, [x0, #128]
10003fea4: ad45601a    	ldp	q26, q24, [x0, #160]
10003fea8: ad460419    	ldp	q25, q1, [x0, #192]
10003feac: 4e945b83    	uzp2.4s	v3, v28, v20
10003feb0: 6f046402    	mvni.4s	v2, #128, lsl #24
10003feb4: 4e221c63    	and.16b	v3, v3, v2
10003feb8: 4e935a44    	uzp2.4s	v4, v18, v19
10003febc: 4e221c84    	and.16b	v4, v4, v2
10003fec0: 6ea46463    	umax.4s	v3, v3, v4
10003fec4: 4e965aa4    	uzp2.4s	v4, v21, v22
10003fec8: 4e221c84    	and.16b	v4, v4, v2
10003fecc: 6ea46463    	umax.4s	v3, v3, v4
10003fed0: 4e9f5bc4    	uzp2.4s	v4, v30, v31
10003fed4: 4e221c84    	and.16b	v4, v4, v2
10003fed8: 6ea46463    	umax.4s	v3, v3, v4
10003fedc: 4e9b5ba4    	uzp2.4s	v4, v29, v27
10003fee0: 4e221c84    	and.16b	v4, v4, v2
10003fee4: 6ea46463    	umax.4s	v3, v3, v4
10003fee8: 4e985b44    	uzp2.4s	v4, v26, v24
10003feec: 4e221c84    	and.16b	v4, v4, v2
10003fef0: 6ea46463    	umax.4s	v3, v3, v4
10003fef4: 4e815b24    	uzp2.4s	v4, v25, v1
10003fef8: 4e221c84    	and.16b	v4, v4, v2
10003fefc: 6ea46463    	umax.4s	v3, v3, v4
10003ff00: 1e604210    	fmov	d16, d16
10003ff04: 6e180630    	mov.d	v16[1], v17[0]
10003ff08: 1e604011    	fmov	d17, d0
10003ff0c: 6e1806f1    	mov.d	v17[1], v23[0]
10003ff10: 4e915a17    	uzp2.4s	v23, v16, v17
10003ff14: 4e221ef7    	and.16b	v23, v23, v2
10003ff18: 6eb76477    	umax.4s	v23, v3, v23
10003ff1c: d2abfe08    	mov	x8, #1609564160
10003ff20: 4e040d00    	dup.4s	v0, w8
10003ff24: 6ea03ef7    	cmhs.4s	v23, v23, v0
10003ff28: 6eb7a6f7    	umaxp.4s	v23, v23, v23
10003ff2c: 4e083eea    	mov.d	x10, v23[0]
10003ff30: b500004a    	cbnz	x10, 0x10003ff38 <_mech_compact_f64_group_into_v1+0x238>
10003ff34: 1400003d    	b	0x100040028 <_mech_compact_f64_group_into_v1+0x328>
10003ff38: 4f00e402    	movi.16b	v2, #0
10003ff3c: 92f0000b    	mov	x11, #9223372036854775807
10003ff40: 4e080d77    	dup.2d	v23, x11
10003ff44: 4e371f83    	and.16b	v3, v28, v23
10003ff48: d2ebfe0b    	mov	x11, #6913025428013711360
10003ff4c: 4e080d60    	dup.2d	v0, x11
10003ff50: 6ee03463    	cmhi.2d	v3, v3, v0
10003ff54: 4ea31c42    	orr.16b	v2, v2, v3
10003ff58: 4e371e83    	and.16b	v3, v20, v23
10003ff5c: 6ee03463    	cmhi.2d	v3, v3, v0
10003ff60: 4ea31c42    	orr.16b	v2, v2, v3
10003ff64: 4e371e43    	and.16b	v3, v18, v23
10003ff68: 6ee03463    	cmhi.2d	v3, v3, v0
10003ff6c: 4ea31c42    	orr.16b	v2, v2, v3
10003ff70: 4e371e63    	and.16b	v3, v19, v23
10003ff74: 6ee03463    	cmhi.2d	v3, v3, v0
10003ff78: 4ea31c42    	orr.16b	v2, v2, v3
10003ff7c: 4e371ea3    	and.16b	v3, v21, v23
10003ff80: 6ee03463    	cmhi.2d	v3, v3, v0
10003ff84: 4ea31c42    	orr.16b	v2, v2, v3
10003ff88: 4e371ec3    	and.16b	v3, v22, v23
10003ff8c: 6ee03463    	cmhi.2d	v3, v3, v0
10003ff90: 4ea31c42    	orr.16b	v2, v2, v3
10003ff94: 4e371fc3    	and.16b	v3, v30, v23
10003ff98: 6ee03463    	cmhi.2d	v3, v3, v0
10003ff9c: 4ea31c42    	orr.16b	v2, v2, v3
10003ffa0: 4e371fe3    	and.16b	v3, v31, v23
10003ffa4: 6ee03463    	cmhi.2d	v3, v3, v0
10003ffa8: 4ea31c42    	orr.16b	v2, v2, v3
10003ffac: 4e371fa3    	and.16b	v3, v29, v23
10003ffb0: 6ee03463    	cmhi.2d	v3, v3, v0
10003ffb4: 4ea31c42    	orr.16b	v2, v2, v3
10003ffb8: 4e371f63    	and.16b	v3, v27, v23
10003ffbc: 6ee03463    	cmhi.2d	v3, v3, v0
10003ffc0: 4ea31c42    	orr.16b	v2, v2, v3
10003ffc4: 4e371f43    	and.16b	v3, v26, v23
10003ffc8: 6ee03463    	cmhi.2d	v3, v3, v0
10003ffcc: 4ea31c42    	orr.16b	v2, v2, v3
10003ffd0: 4e371f03    	and.16b	v3, v24, v23
10003ffd4: 6ee03463    	cmhi.2d	v3, v3, v0
10003ffd8: 4ea31c42    	orr.16b	v2, v2, v3
10003ffdc: 4e371f23    	and.16b	v3, v25, v23
10003ffe0: 6ee03463    	cmhi.2d	v3, v3, v0
10003ffe4: 4ea31c42    	orr.16b	v2, v2, v3
10003ffe8: 4e371c23    	and.16b	v3, v1, v23
10003ffec: 6ee03463    	cmhi.2d	v3, v3, v0
10003fff0: 4ea31c42    	orr.16b	v2, v2, v3
10003fff4: 4e371e03    	and.16b	v3, v16, v23
10003fff8: 6ee03463    	cmhi.2d	v3, v3, v0
10003fffc: 4ea31c42    	orr.16b	v2, v2, v3
100040000: 4e371e37    	and.16b	v23, v17, v23
100040004: 6ee036f7    	cmhi.2d	v23, v23, v0
100040008: 4eb71c57    	orr.16b	v23, v2, v23
10004000c: 6eb7a6f7    	umaxp.4s	v23, v23, v23
100040010: 4e083eec    	mov.d	x12, v23[0]
100040014: f100019f    	cmp	x12, #0
100040018: 9a9f07ef    	cset	x15, ne
10004001c: 53001ded    	uxtb	w13, w15
100040020: 710001bf    	cmp	w13, #0
100040024: 54001381    	b.ne	0x100040294 <_mech_compact_f64_group_into_v1+0x594>
100040028: d29497c0    	mov	x0, #42174
10004002c: f2ab4620    	movk	x0, #23089, lsl #16
100040030: f2caa8e0    	movk	x0, #21831, lsl #32
100040034: f2e7faa0    	movk	x0, #16341, lsl #48
100040038: 4e080c17    	dup.2d	v23, x0
10004003c: 3c8d03f7    	stur	q23, [sp, #208]
100040040: 4edf1b82    	uzp1.2d	v2, v28, v31
100040044: 4ec15bc0    	uzp2.2d	v0, v30, v1
100040048: 4edf5b84    	uzp2.2d	v4, v28, v31
10004004c: 4ec11bc1    	uzp1.2d	v1, v30, v1
100040050: 4edd1a83    	uzp1.2d	v3, v20, v29
100040054: 4edd5a86    	uzp2.2d	v6, v20, v29
100040058: 4edb1a45    	uzp1.2d	v5, v18, v27
10004005c: 4edb5a47    	uzp2.2d	v7, v18, v27
100040060: 4eda1a72    	uzp1.2d	v18, v19, v26
100040064: 4eda5a74    	uzp2.2d	v20, v19, v26
100040068: 4ed81ab3    	uzp1.2d	v19, v21, v24
10004006c: 4ed85ab5    	uzp2.2d	v21, v21, v24
100040070: 4ed91ad8    	uzp1.2d	v24, v22, v25
100040074: 4ed95ad6    	uzp2.2d	v22, v22, v25
100040078: f10000bf    	cmp	x5, #0
10004007c: 540003c1    	b.ne	0x1000400f4 <_mech_compact_f64_group_into_v1+0x3f4>
100040080: 4ec41851    	uzp1.2d	v17, v2, v4
100040084: 4ec61877    	uzp1.2d	v23, v3, v6
100040088: 91002020    	add	x0, x1, #8
10004008c: ad005c11    	stp	q17, q23, [x0]
100040090: 4ec718b1    	uzp1.2d	v17, v5, v7
100040094: 4ed41a57    	uzp1.2d	v23, v18, v20
100040098: ad015c11    	stp	q17, q23, [x0, #32]
10004009c: 4ed51a71    	uzp1.2d	v17, v19, v21
1000400a0: 4ed61b17    	uzp1.2d	v23, v24, v22
1000400a4: ad025c11    	stp	q17, q23, [x0, #64]
1000400a8: 4ec01831    	uzp1.2d	v17, v1, v0
1000400ac: 4ec45842    	uzp2.2d	v2, v2, v4
1000400b0: ad030811    	stp	q17, q2, [x0, #96]
1000400b4: 4ec65862    	uzp2.2d	v2, v3, v6
1000400b8: 4ec758a3    	uzp2.2d	v3, v5, v7
1000400bc: ad040c02    	stp	q2, q3, [x0, #128]
1000400c0: 4ed45a42    	uzp2.2d	v2, v18, v20
1000400c4: 4ed55a63    	uzp2.2d	v3, v19, v21
1000400c8: ad050c02    	stp	q2, q3, [x0, #160]
1000400cc: 4ed65b02    	uzp2.2d	v2, v24, v22
1000400d0: 4ec05820    	uzp2.2d	v0, v1, v0
1000400d4: ad060002    	stp	q2, q0, [x0, #192]
1000400d8: fd000030    	str	d16, [x1]
1000400dc: 5e180600    	mov	d0, v16[1]
1000400e0: fd007420    	str	d0, [x1, #232]
1000400e4: 52926084    	mov	w4, #37636
1000400e8: 72a00024    	movk	w4, #1, lsl #16
1000400ec: d2800ded    	mov	x13, #111
1000400f0: 14000004    	b	0x100040100 <_mech_compact_f64_group_into_v1+0x400>
1000400f4: f10000bf    	cmp	x5, #0
1000400f8: 540001a1    	b.ne	0x10004012c <_mech_compact_f64_group_into_v1+0x42c>
1000400fc: 1400006b    	b	0x1000402a8 <_mech_compact_f64_group_into_v1+0x5a8>
100040100: d2800de0    	mov	x0, #111
100040104: 52926081    	mov	w1, #37636
100040108: 72a00021    	movk	w1, #1, lsl #16
10004010c: eb01009f    	cmp	x4, x1
100040110: fa4001a0    	ccmp	x13, x0, #0, eq
100040114: 54000d41    	b.ne	0x1000402bc <_mech_compact_f64_group_into_v1+0x5bc>
100040118: d2800001    	mov	x1, #0
10004011c: aa0103e0    	mov	x0, x1
100040120: 910383ff    	add	sp, sp, #224
100040124: a8c17bfd    	ldp	x29, x30, [sp], #16
100040128: d65f0fff    	retab
10004012c: d10004a5    	sub	x5, x5, #1
100040130: 4e60d439    	fadd.2d	v25, v1, v0
100040134: 4ed0585a    	uzp2.2d	v26, v2, v16
100040138: 4e7ad739    	fadd.2d	v25, v25, v26
10004013c: 6e79defb    	fmul.2d	v27, v23, v25
100040140: 4edb1a39    	uzp1.2d	v25, v17, v27
100040144: 4ec01a1a    	uzp1.2d	v26, v16, v0
100040148: 4e62d75a    	fadd.2d	v26, v26, v2
10004014c: 4e64d75a    	fadd.2d	v26, v26, v4
100040150: 6e7adefa    	fmul.2d	v26, v23, v26
100040154: 4e7ad739    	fadd.2d	v25, v25, v26
100040158: 4e64d45c    	fadd.2d	v28, v2, v4
10004015c: 4e63d79c    	fadd.2d	v28, v28, v3
100040160: 6e7cdefc    	fmul.2d	v28, v23, v28
100040164: 4e7cd739    	fadd.2d	v25, v25, v28
100040168: 6e79dee2    	fmul.2d	v2, v23, v25
10004016c: 4e61d6d9    	fadd.2d	v25, v22, v1
100040170: 4e60d739    	fadd.2d	v25, v25, v0
100040174: 6e79def9    	fmul.2d	v25, v23, v25
100040178: 4e7bd73d    	fadd.2d	v29, v25, v27
10004017c: 4ed15b5e    	uzp2.2d	v30, v26, v17
100040180: 4e7ed7bd    	fadd.2d	v29, v29, v30
100040184: 6e7ddee0    	fmul.2d	v0, v23, v29
100040188: 4e7cd75a    	fadd.2d	v26, v26, v28
10004018c: 4e63d49d    	fadd.2d	v29, v4, v3
100040190: 4e66d7bd    	fadd.2d	v29, v29, v6
100040194: 6e7ddefd    	fmul.2d	v29, v23, v29
100040198: 4e7dd75a    	fadd.2d	v26, v26, v29
10004019c: 6e7adee4    	fmul.2d	v4, v23, v26
1000401a0: 4e76d71a    	fadd.2d	v26, v24, v22
1000401a4: 4e61d75a    	fadd.2d	v26, v26, v1
1000401a8: 6e7adefa    	fmul.2d	v26, v23, v26
1000401ac: 4e79d75e    	fadd.2d	v30, v26, v25
1000401b0: 4e7bd7db    	fadd.2d	v27, v30, v27
1000401b4: 6e7bdee1    	fmul.2d	v1, v23, v27
1000401b8: 4e7dd79c    	fadd.2d	v28, v28, v29
1000401bc: 4e66d47b    	fadd.2d	v27, v3, v6
1000401c0: 4e65d77b    	fadd.2d	v27, v27, v5
1000401c4: 6e7bdefb    	fmul.2d	v27, v23, v27
1000401c8: 4e7bd79c    	fadd.2d	v28, v28, v27
1000401cc: 6e7cdee3    	fmul.2d	v3, v23, v28
1000401d0: 4e7bd7bd    	fadd.2d	v29, v29, v27
1000401d4: 4e65d4dc    	fadd.2d	v28, v6, v5
1000401d8: 4e67d79c    	fadd.2d	v28, v28, v7
1000401dc: 6e7cdefc    	fmul.2d	v28, v23, v28
1000401e0: 4e7cd7bd    	fadd.2d	v29, v29, v28
1000401e4: 6e7ddee6    	fmul.2d	v6, v23, v29
1000401e8: 4e7cd77d    	fadd.2d	v29, v27, v28
1000401ec: 4e67d4bb    	fadd.2d	v27, v5, v7
1000401f0: 4e72d77b    	fadd.2d	v27, v27, v18
1000401f4: 6e7bdefb    	fmul.2d	v27, v23, v27
1000401f8: 4e7bd7bd    	fadd.2d	v29, v29, v27
1000401fc: 6e7ddee5    	fmul.2d	v5, v23, v29
100040200: 4e7bd79d    	fadd.2d	v29, v28, v27
100040204: 4e72d4fc    	fadd.2d	v28, v7, v18
100040208: 4e74d79c    	fadd.2d	v28, v28, v20
10004020c: 6e7cdefc    	fmul.2d	v28, v23, v28
100040210: 4e7cd7bd    	fadd.2d	v29, v29, v28
100040214: 6e7ddee7    	fmul.2d	v7, v23, v29
100040218: 4e7cd77d    	fadd.2d	v29, v27, v28
10004021c: 4e74d652    	fadd.2d	v18, v18, v20
100040220: 4e73d652    	fadd.2d	v18, v18, v19
100040224: 6e72defb    	fmul.2d	v27, v23, v18
100040228: 4e7bd7b2    	fadd.2d	v18, v29, v27
10004022c: 6e72def2    	fmul.2d	v18, v23, v18
100040230: 4e7bd79d    	fadd.2d	v29, v28, v27
100040234: 4e73d694    	fadd.2d	v20, v20, v19
100040238: 4e75d694    	fadd.2d	v20, v20, v21
10004023c: 6e74defc    	fmul.2d	v28, v23, v20
100040240: 4e7cd7b4    	fadd.2d	v20, v29, v28
100040244: 6e74def4    	fmul.2d	v20, v23, v20
100040248: 4e7cd77d    	fadd.2d	v29, v27, v28
10004024c: 4e75d673    	fadd.2d	v19, v19, v21
100040250: 4e78d673    	fadd.2d	v19, v19, v24
100040254: 6e73defb    	fmul.2d	v27, v23, v19
100040258: 4e7bd7b3    	fadd.2d	v19, v29, v27
10004025c: 6e73def3    	fmul.2d	v19, v23, v19
100040260: 4e7bd79c    	fadd.2d	v28, v28, v27
100040264: 4e78d6b5    	fadd.2d	v21, v21, v24
100040268: 4e76d6b5    	fadd.2d	v21, v21, v22
10004026c: 6e75def6    	fmul.2d	v22, v23, v21
100040270: 4e76d795    	fadd.2d	v21, v28, v22
100040274: 6e75def5    	fmul.2d	v21, v23, v21
100040278: 4e76d778    	fadd.2d	v24, v27, v22
10004027c: 4e7ad718    	fadd.2d	v24, v24, v26
100040280: 6e78def8    	fmul.2d	v24, v23, v24
100040284: 4e7ad6d6    	fadd.2d	v22, v22, v26
100040288: 4e79d6d6    	fadd.2d	v22, v22, v25
10004028c: 6e76def6    	fmul.2d	v22, v23, v22
100040290: 17ffff7a    	b	0x100040078 <_mech_compact_f64_group_into_v1+0x378>
100040294: d28000a0    	mov	x0, #5
100040298: f80603e0    	stur	x0, [sp, #96]
10004029c: 52926064    	mov	w4, #37635
1000402a0: 72a00024    	movk	w4, #1, lsl #16
1000402a4: 14000004    	b	0x1000402b4 <_mech_compact_f64_group_into_v1+0x5b4>
1000402a8: d2800ca0    	mov	x0, #101
1000402ac: f80603e0    	stur	x0, [sp, #96]
1000402b0: d2800024    	mov	x4, #1
1000402b4: f84603ed    	ldur	x13, [sp, #96]
1000402b8: 17ffff92    	b	0x100040100 <_mech_compact_f64_group_into_v1+0x400>
1000402bc: 52928060    	mov	w0, #37891
1000402c0: 72a00020    	movk	w0, #1, lsl #16
1000402c4: d2800001    	mov	x1, #0
1000402c8: 910383ff    	add	sp, sp, #224
1000402cc: a8c17bfd    	ldp	x29, x30, [sp], #16
1000402d0: d65f0fff    	retab
