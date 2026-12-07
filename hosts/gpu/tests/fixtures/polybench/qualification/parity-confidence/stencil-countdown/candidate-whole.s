
/private/tmp/mech-polybench-stencil-countdown/all-arm/whole/arm/jacobi-1d/original/worker:	file format mach-o arm64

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
10003fd24: 54002bc1    	b.ne	0x10004029c <_mech_compact_f64_group_into_v1+0x59c>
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
10003fd84: 540028c8    	b.hi	0x10004029c <_mech_compact_f64_group_into_v1+0x59c>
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
10003fdb4: 54002748    	b.hi	0x10004029c <_mech_compact_f64_group_into_v1+0x59c>
10003fdb8: d2801e0a    	mov	x10, #240
10003fdbc: ab0a0029    	adds	x9, x1, x10
10003fdc0: 9a9f37ec    	cset	x12, hs
10003fdc4: d2800e0a    	mov	x10, #112
10003fdc8: ab0a000a    	adds	x10, x0, x10
10003fdcc: 9a9f37eb    	cset	x11, hs
10003fdd0: aa0f03e6    	mov	x6, x15
10003fdd4: f10078df    	cmp	x6, #30
10003fdd8: 9a9f17ed    	cset	x13, eq
10003fddc: f100003f    	cmp	x1, #0
10003fde0: 9a9f07ee    	cset	x14, ne
10003fde4: 0a0e01ad    	and	w13, w13, w14
10003fde8: 9240082e    	and	x14, x1, #0x7
10003fdec: f10001df    	cmp	x14, #0
10003fdf0: 9a9f17ee    	cset	x14, eq
10003fdf4: 0a0e01ad    	and	w13, w13, w14
10003fdf8: 53001d8c    	uxtb	w12, w12
10003fdfc: 7100019f    	cmp	w12, #0
10003fe00: 9a9f17ef    	cset	x15, eq
10003fe04: 0a0f01ae    	and	w14, w13, w15
10003fe08: 120001ce    	and	w14, w14, #0x1
10003fe0c: eb02013f    	cmp	x9, x2
10003fe10: 9a9f87ef    	cset	x15, ls
10003fe14: 9103c046    	add	x6, x2, #240
10003fe18: eb0100df    	cmp	x6, x1
10003fe1c: 9a9f87e6    	cset	x6, ls
10003fe20: 2a0601e6    	orr	w6, w15, w6
10003fe24: 0a0601c6    	and	w6, w14, w6
10003fe28: eb04013f    	cmp	x9, x4
10003fe2c: 9a9f87e7    	cset	x7, ls
10003fe30: 9103c088    	add	x8, x4, #240
10003fe34: eb01011f    	cmp	x8, x1
10003fe38: 9a9f87e8    	cset	x8, ls
10003fe3c: 2a0800e7    	orr	w7, w7, w8
10003fe40: 0a0700c6    	and	w6, w6, w7
10003fe44: 53001d67    	uxtb	w7, w11
10003fe48: 710000ff    	cmp	w7, #0
10003fe4c: 9a9f17e7    	cset	x7, eq
10003fe50: eb00013f    	cmp	x9, x0
10003fe54: 9a9f87e0    	cset	x0, ls
10003fe58: eb01015f    	cmp	x10, x1
10003fe5c: 9a9f87e8    	cset	x8, ls
10003fe60: 2a080000    	orr	w0, w0, w8
10003fe64: 0a0000e0    	and	w0, w7, w0
10003fe68: 0a0000c0    	and	w0, w6, w0
10003fe6c: 53001c00    	uxtb	w0, w0
10003fe70: b4002160    	cbz	x0, 0x10004029c <_mech_compact_f64_group_into_v1+0x59c>
10003fe74: f100787f    	cmp	x3, #30
10003fe78: 54002061    	b.ne	0x100040284 <_mech_compact_f64_group_into_v1+0x584>
10003fe7c: fd400047    	ldr	d7, [x2]
10003fe80: fd407445    	ldr	d5, [x2, #232]
10003fe84: fd400090    	ldr	d16, [x4]
10003fe88: fd407486    	ldr	d6, [x4, #232]
10003fe8c: 91002040    	add	x0, x2, #8
10003fe90: ad40001a    	ldp	q26, q0, [x0]
10003fe94: ad41741f    	ldp	q31, q29, [x0, #32]
10003fe98: ad42641b    	ldp	q27, q25, [x0, #64]
10003fe9c: ad43781c    	ldp	q28, q30, [x0, #96]
10003fea0: ad441001    	ldp	q1, q4, [x0, #128]
10003fea4: ad455c03    	ldp	q3, q23, [x0, #160]
10003fea8: ad460815    	ldp	q21, q2, [x0, #192]
10003feac: 4e805b54    	uzp2.4s	v20, v26, v0
10003feb0: 6f046416    	mvni.4s	v22, #128, lsl #24
10003feb4: 4e361e94    	and.16b	v20, v20, v22
10003feb8: 4e9d5bf8    	uzp2.4s	v24, v31, v29
10003febc: 4e361f18    	and.16b	v24, v24, v22
10003fec0: 6eb86694    	umax.4s	v20, v20, v24
10003fec4: 4e995b78    	uzp2.4s	v24, v27, v25
10003fec8: 4e361f18    	and.16b	v24, v24, v22
10003fecc: 6eb86694    	umax.4s	v20, v20, v24
10003fed0: 4e9e5b98    	uzp2.4s	v24, v28, v30
10003fed4: 4e361f18    	and.16b	v24, v24, v22
10003fed8: 6eb86694    	umax.4s	v20, v20, v24
10003fedc: 4e845838    	uzp2.4s	v24, v1, v4
10003fee0: 4e361f18    	and.16b	v24, v24, v22
10003fee4: 6eb86694    	umax.4s	v20, v20, v24
10003fee8: 4e975878    	uzp2.4s	v24, v3, v23
10003feec: 4e361f18    	and.16b	v24, v24, v22
10003fef0: 6eb86694    	umax.4s	v20, v20, v24
10003fef4: 4e825ab8    	uzp2.4s	v24, v21, v2
10003fef8: 4e361f18    	and.16b	v24, v24, v22
10003fefc: 6eb86698    	umax.4s	v24, v20, v24
10003ff00: 1e6040f3    	fmov	d19, d7
10003ff04: 6e1804b3    	mov.d	v19[1], v5[0]
10003ff08: 1e604214    	fmov	d20, d16
10003ff0c: 6e1804d4    	mov.d	v20[1], v6[0]
10003ff10: 4e945a65    	uzp2.4s	v5, v19, v20
10003ff14: 4e361cb6    	and.16b	v22, v5, v22
10003ff18: 6eb66716    	umax.4s	v22, v24, v22
10003ff1c: d2abfe00    	mov	x0, #1609564160
10003ff20: 4e040c18    	dup.4s	v24, w0
10003ff24: 6eb83ed6    	cmhs.4s	v22, v22, v24
10003ff28: 6eb6a6d6    	umaxp.4s	v22, v22, v22
10003ff2c: 4e083ec0    	mov.d	x0, v22[0]
10003ff30: b5000040    	cbnz	x0, 0x10003ff38 <_mech_compact_f64_group_into_v1+0x238>
10003ff34: 1400003d    	b	0x100040028 <_mech_compact_f64_group_into_v1+0x328>
10003ff38: 4f00e406    	movi.16b	v6, #0
10003ff3c: 92f00000    	mov	x0, #9223372036854775807
10003ff40: 4e080c18    	dup.2d	v24, x0
10003ff44: 4e381f47    	and.16b	v7, v26, v24
10003ff48: d2ebfe00    	mov	x0, #6913025428013711360
10003ff4c: 4e080c05    	dup.2d	v5, x0
10003ff50: 6ee534e7    	cmhi.2d	v7, v7, v5
10003ff54: 4ea71cc6    	orr.16b	v6, v6, v7
10003ff58: 4e381c07    	and.16b	v7, v0, v24
10003ff5c: 6ee534e7    	cmhi.2d	v7, v7, v5
10003ff60: 4ea71cc6    	orr.16b	v6, v6, v7
10003ff64: 4e381fe7    	and.16b	v7, v31, v24
10003ff68: 6ee534e7    	cmhi.2d	v7, v7, v5
10003ff6c: 4ea71cc6    	orr.16b	v6, v6, v7
10003ff70: 4e381fa7    	and.16b	v7, v29, v24
10003ff74: 6ee534e7    	cmhi.2d	v7, v7, v5
10003ff78: 4ea71cc6    	orr.16b	v6, v6, v7
10003ff7c: 4e381f67    	and.16b	v7, v27, v24
10003ff80: 6ee534e7    	cmhi.2d	v7, v7, v5
10003ff84: 4ea71cc6    	orr.16b	v6, v6, v7
10003ff88: 4e381f27    	and.16b	v7, v25, v24
10003ff8c: 6ee534e7    	cmhi.2d	v7, v7, v5
10003ff90: 4ea71cc6    	orr.16b	v6, v6, v7
10003ff94: 4e381f87    	and.16b	v7, v28, v24
10003ff98: 6ee534e7    	cmhi.2d	v7, v7, v5
10003ff9c: 4ea71cc6    	orr.16b	v6, v6, v7
10003ffa0: 4e381fc7    	and.16b	v7, v30, v24
10003ffa4: 6ee534e7    	cmhi.2d	v7, v7, v5
10003ffa8: 4ea71cc6    	orr.16b	v6, v6, v7
10003ffac: 4e381c27    	and.16b	v7, v1, v24
10003ffb0: 6ee534e7    	cmhi.2d	v7, v7, v5
10003ffb4: 4ea71cc6    	orr.16b	v6, v6, v7
10003ffb8: 4e381c87    	and.16b	v7, v4, v24
10003ffbc: 6ee534e7    	cmhi.2d	v7, v7, v5
10003ffc0: 4ea71cc6    	orr.16b	v6, v6, v7
10003ffc4: 4e381c67    	and.16b	v7, v3, v24
10003ffc8: 6ee534e7    	cmhi.2d	v7, v7, v5
10003ffcc: 4ea71cc6    	orr.16b	v6, v6, v7
10003ffd0: 4e381ee7    	and.16b	v7, v23, v24
10003ffd4: 6ee534e7    	cmhi.2d	v7, v7, v5
10003ffd8: 4ea71cc6    	orr.16b	v6, v6, v7
10003ffdc: 4e381ea7    	and.16b	v7, v21, v24
10003ffe0: 6ee534e7    	cmhi.2d	v7, v7, v5
10003ffe4: 4ea71cc6    	orr.16b	v6, v6, v7
10003ffe8: 4e381c47    	and.16b	v7, v2, v24
10003ffec: 6ee534e7    	cmhi.2d	v7, v7, v5
10003fff0: 4ea71cc6    	orr.16b	v6, v6, v7
10003fff4: 4e381e67    	and.16b	v7, v19, v24
10003fff8: 6ee534e7    	cmhi.2d	v7, v7, v5
10003fffc: 4ea71cc6    	orr.16b	v6, v6, v7
100040000: 4e381e98    	and.16b	v24, v20, v24
100040004: 6ee53718    	cmhi.2d	v24, v24, v5
100040008: 4eb81cd8    	orr.16b	v24, v6, v24
10004000c: 6eb8a716    	umaxp.4s	v22, v24, v24
100040010: 4e083ec0    	mov.d	x0, v22[0]
100040014: f100001f    	cmp	x0, #0
100040018: 9a9f07e0    	cset	x0, ne
10004001c: 53001c00    	uxtb	w0, w0
100040020: 7100001f    	cmp	w0, #0
100040024: 54001301    	b.ne	0x100040284 <_mech_compact_f64_group_into_v1+0x584>
100040028: d29497c0    	mov	x0, #42174
10004002c: f2ab4620    	movk	x0, #23089, lsl #16
100040030: f2caa8e0    	movk	x0, #21831, lsl #32
100040034: f2e7faa0    	movk	x0, #16341, lsl #48
100040038: 4e080c10    	dup.2d	v16, x0
10004003c: 3c8d03f0    	stur	q16, [sp, #208]
100040040: 4ede1b56    	uzp1.2d	v22, v26, v30
100040044: 4ec25b98    	uzp2.2d	v24, v28, v2
100040048: 4ede5b5a    	uzp2.2d	v26, v26, v30
10004004c: 4ec21b9c    	uzp1.2d	v28, v28, v2
100040050: 4ec1181e    	uzp1.2d	v30, v0, v1
100040054: 4ec15802    	uzp2.2d	v2, v0, v1
100040058: 4ec41be1    	uzp1.2d	v1, v31, v4
10004005c: 4ec45be5    	uzp2.2d	v5, v31, v4
100040060: 4ec31ba0    	uzp1.2d	v0, v29, v3
100040064: 4ec35ba4    	uzp2.2d	v4, v29, v3
100040068: 4ed71b63    	uzp1.2d	v3, v27, v23
10004006c: 4ed75b66    	uzp2.2d	v6, v27, v23
100040070: 4ed51b27    	uzp1.2d	v7, v25, v21
100040074: 4ed55b31    	uzp2.2d	v17, v25, v21
100040078: b4000b65    	cbz	x5, 0x1000401e4 <_mech_compact_f64_group_into_v1+0x4e4>
10004007c: d10004a5    	sub	x5, x5, #1
100040080: 4e78d792    	fadd.2d	v18, v28, v24
100040084: 4ed35ad5    	uzp2.2d	v21, v22, v19
100040088: 4e75d652    	fadd.2d	v18, v18, v21
10004008c: 6e72de17    	fmul.2d	v23, v16, v18
100040090: 4ed71a92    	uzp1.2d	v18, v20, v23
100040094: 4ed81a75    	uzp1.2d	v21, v19, v24
100040098: 4e76d6b5    	fadd.2d	v21, v21, v22
10004009c: 4e7ad6b5    	fadd.2d	v21, v21, v26
1000400a0: 6e75de15    	fmul.2d	v21, v16, v21
1000400a4: 4e75d652    	fadd.2d	v18, v18, v21
1000400a8: 4e7ad6d6    	fadd.2d	v22, v22, v26
1000400ac: 4e7ed6d6    	fadd.2d	v22, v22, v30
1000400b0: 6e76de19    	fmul.2d	v25, v16, v22
1000400b4: 4e79d652    	fadd.2d	v18, v18, v25
1000400b8: 6e72de16    	fmul.2d	v22, v16, v18
1000400bc: 4e7cd632    	fadd.2d	v18, v17, v28
1000400c0: 4e78d652    	fadd.2d	v18, v18, v24
1000400c4: 6e72de12    	fmul.2d	v18, v16, v18
1000400c8: 4e77d658    	fadd.2d	v24, v18, v23
1000400cc: 4ed45abb    	uzp2.2d	v27, v21, v20
1000400d0: 4e7bd718    	fadd.2d	v24, v24, v27
1000400d4: 6e78de18    	fmul.2d	v24, v16, v24
1000400d8: 4e79d6b5    	fadd.2d	v21, v21, v25
1000400dc: 4e7ed75a    	fadd.2d	v26, v26, v30
1000400e0: 4e62d75a    	fadd.2d	v26, v26, v2
1000400e4: 6e7ade1b    	fmul.2d	v27, v16, v26
1000400e8: 4e7bd6b5    	fadd.2d	v21, v21, v27
1000400ec: 6e75de1a    	fmul.2d	v26, v16, v21
1000400f0: 4e71d4f5    	fadd.2d	v21, v7, v17
1000400f4: 4e7cd6b5    	fadd.2d	v21, v21, v28
1000400f8: 6e75de15    	fmul.2d	v21, v16, v21
1000400fc: 4e72d6bc    	fadd.2d	v28, v21, v18
100040100: 4e77d797    	fadd.2d	v23, v28, v23
100040104: 6e77de1c    	fmul.2d	v28, v16, v23
100040108: 4e7bd739    	fadd.2d	v25, v25, v27
10004010c: 4e62d7d7    	fadd.2d	v23, v30, v2
100040110: 4e61d6f7    	fadd.2d	v23, v23, v1
100040114: 6e77de17    	fmul.2d	v23, v16, v23
100040118: 4e77d739    	fadd.2d	v25, v25, v23
10004011c: 6e79de1e    	fmul.2d	v30, v16, v25
100040120: 4e77d77b    	fadd.2d	v27, v27, v23
100040124: 4e61d442    	fadd.2d	v2, v2, v1
100040128: 4e65d442    	fadd.2d	v2, v2, v5
10004012c: 6e62de19    	fmul.2d	v25, v16, v2
100040130: 4e79d762    	fadd.2d	v2, v27, v25
100040134: 6e62de02    	fmul.2d	v2, v16, v2
100040138: 4e79d6fb    	fadd.2d	v27, v23, v25
10004013c: 4e65d421    	fadd.2d	v1, v1, v5
100040140: 4e60d421    	fadd.2d	v1, v1, v0
100040144: 6e61de17    	fmul.2d	v23, v16, v1
100040148: 4e77d761    	fadd.2d	v1, v27, v23
10004014c: 6e61de01    	fmul.2d	v1, v16, v1
100040150: 4e77d73b    	fadd.2d	v27, v25, v23
100040154: 4e60d4a5    	fadd.2d	v5, v5, v0
100040158: 4e64d4a5    	fadd.2d	v5, v5, v4
10004015c: 6e65de19    	fmul.2d	v25, v16, v5
100040160: 4e79d765    	fadd.2d	v5, v27, v25
100040164: 6e65de05    	fmul.2d	v5, v16, v5
100040168: 4e79d6fb    	fadd.2d	v27, v23, v25
10004016c: 4e64d400    	fadd.2d	v0, v0, v4
100040170: 4e63d400    	fadd.2d	v0, v0, v3
100040174: 6e60de17    	fmul.2d	v23, v16, v0
100040178: 4e77d760    	fadd.2d	v0, v27, v23
10004017c: 6e60de00    	fmul.2d	v0, v16, v0
100040180: 4e77d73b    	fadd.2d	v27, v25, v23
100040184: 4e63d484    	fadd.2d	v4, v4, v3
100040188: 4e66d484    	fadd.2d	v4, v4, v6
10004018c: 6e64de19    	fmul.2d	v25, v16, v4
100040190: 4e79d764    	fadd.2d	v4, v27, v25
100040194: 6e64de04    	fmul.2d	v4, v16, v4
100040198: 4e79d6fb    	fadd.2d	v27, v23, v25
10004019c: 4e66d463    	fadd.2d	v3, v3, v6
1000401a0: 4e67d463    	fadd.2d	v3, v3, v7
1000401a4: 6e63de17    	fmul.2d	v23, v16, v3
1000401a8: 4e77d763    	fadd.2d	v3, v27, v23
1000401ac: 6e63de03    	fmul.2d	v3, v16, v3
1000401b0: 4e77d739    	fadd.2d	v25, v25, v23
1000401b4: 4e67d4c6    	fadd.2d	v6, v6, v7
1000401b8: 4e71d4c6    	fadd.2d	v6, v6, v17
1000401bc: 6e66de11    	fmul.2d	v17, v16, v6
1000401c0: 4e71d726    	fadd.2d	v6, v25, v17
1000401c4: 6e66de06    	fmul.2d	v6, v16, v6
1000401c8: 4e71d6e7    	fadd.2d	v7, v23, v17
1000401cc: 4e75d4e7    	fadd.2d	v7, v7, v21
1000401d0: 6e67de07    	fmul.2d	v7, v16, v7
1000401d4: 4e75d631    	fadd.2d	v17, v17, v21
1000401d8: 4e72d631    	fadd.2d	v17, v17, v18
1000401dc: 6e71de11    	fmul.2d	v17, v16, v17
1000401e0: b5fff4e5    	cbnz	x5, 0x10004007c <_mech_compact_f64_group_into_v1+0x37c>
1000401e4: 4eda1ad0    	uzp1.2d	v16, v22, v26
1000401e8: 4ec21bd2    	uzp1.2d	v18, v30, v2
1000401ec: 91002024    	add	x4, x1, #8
1000401f0: ad004890    	stp	q16, q18, [x4]
1000401f4: 4ec51830    	uzp1.2d	v16, v1, v5
1000401f8: 4ec41812    	uzp1.2d	v18, v0, v4
1000401fc: ad014890    	stp	q16, q18, [x4, #32]
100040200: 4ec61870    	uzp1.2d	v16, v3, v6
100040204: 4ed118f2    	uzp1.2d	v18, v7, v17
100040208: ad024890    	stp	q16, q18, [x4, #64]
10004020c: 4ed81b90    	uzp1.2d	v16, v28, v24
100040210: 4eda5ad2    	uzp2.2d	v18, v22, v26
100040214: ad034890    	stp	q16, q18, [x4, #96]
100040218: 4ec25bd0    	uzp2.2d	v16, v30, v2
10004021c: 4ec55832    	uzp2.2d	v18, v1, v5
100040220: ad044890    	stp	q16, q18, [x4, #128]
100040224: 4ec45810    	uzp2.2d	v16, v0, v4
100040228: 4ec65872    	uzp2.2d	v18, v3, v6
10004022c: ad054890    	stp	q16, q18, [x4, #160]
100040230: 4ed158f0    	uzp2.2d	v16, v7, v17
100040234: 4ed85b91    	uzp2.2d	v17, v28, v24
100040238: ad064490    	stp	q16, q17, [x4, #192]
10004023c: fd000033    	str	d19, [x1]
100040240: 5e180670    	mov	d16, v19[1]
100040244: fd007430    	str	d16, [x1, #232]
100040248: 52926080    	mov	w0, #37636
10004024c: 72a00020    	movk	w0, #1, lsl #16
100040250: d2800de1    	mov	x1, #111
100040254: d2800def    	mov	x15, #111
100040258: 52926082    	mov	w2, #37636
10004025c: 72a00022    	movk	w2, #1, lsl #16
100040260: eb02001f    	cmp	x0, x2
100040264: fa4f0020    	ccmp	x1, x15, #0, eq
100040268: 540001a1    	b.ne	0x10004029c <_mech_compact_f64_group_into_v1+0x59c>
10004026c: d2800001    	mov	x1, #0
100040270: aa0103e0    	mov	x0, x1
100040274: 910383ff    	add	sp, sp, #224
100040278: a8c17bfd    	ldp	x29, x30, [sp], #16
10004027c: d65f0fff    	retab
100040280: 14000007    	b	0x10004029c <_mech_compact_f64_group_into_v1+0x59c>
100040284: d28000a0    	mov	x0, #5
100040288: f80603e0    	stur	x0, [sp, #96]
10004028c: 52926060    	mov	w0, #37635
100040290: 72a00020    	movk	w0, #1, lsl #16
100040294: d28000a1    	mov	x1, #5
100040298: 17ffffef    	b	0x100040254 <_mech_compact_f64_group_into_v1+0x554>
10004029c: 52928060    	mov	w0, #37891
1000402a0: 72a00020    	movk	w0, #1, lsl #16
1000402a4: d2800001    	mov	x1, #0
1000402a8: 910383ff    	add	sp, sp, #224
1000402ac: a8c17bfd    	ldp	x29, x30, [sp], #16
1000402b0: d65f0fff    	retab
