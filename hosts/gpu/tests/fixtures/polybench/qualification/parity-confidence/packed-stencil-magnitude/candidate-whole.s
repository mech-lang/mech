
/private/tmp/mech-polybench-packed-stencil-magnitude/all-arm/whole/arm/jacobi-1d/original/worker:	file format mach-o arm64

Disassembly of section __TEXT,__text:

000000010003fc80 <_mech_compact_f64_group_into_v1>:
10003fc80: d503237f    	pacibsp
10003fc84: a9bf7bfd    	stp	x29, x30, [sp, #-16]!
10003fc88: 910003fd    	mov	x29, sp
10003fc8c: d10383ff    	sub	sp, sp, #224
10003fc90: f9401403    	ldr	x3, [x0, #40]
10003fc94: f9402c04    	ldr	x4, [x0, #88]
10003fc98: aa040063    	orr	x3, x3, x4
10003fc9c: f100007f    	cmp	x3, #0
10003fca0: 54002e41    	b.ne	0x100040268 <_mech_compact_f64_group_into_v1+0x5e8>
10003fca4: f9403003    	ldr	x3, [x0, #96]
10003fca8: f9400005    	ldr	x5, [x0]
10003fcac: f940040c    	ldr	x12, [x0, #8]
10003fcb0: f9400808    	ldr	x8, [x0, #16]
10003fcb4: f9400c0e    	ldr	x14, [x0, #24]
10003fcb8: f940100d    	ldr	x13, [x0, #32]
10003fcbc: f9401804    	ldr	x4, [x0, #48]
10003fcc0: f9401c09    	ldr	x9, [x0, #56]
10003fcc4: f9402007    	ldr	x7, [x0, #64]
10003fcc8: f940240b    	ldr	x11, [x0, #72]
10003fccc: f940280a    	ldr	x10, [x0, #80]
10003fcd0: f9403406    	ldr	x6, [x0, #104]
10003fcd4: d28003cf    	mov	x15, #30
10003fcd8: d27f0d8c    	eor	x12, x12, #0x1e
10003fcdc: d27f0dce    	eor	x14, x14, #0x1e
10003fce0: aa0e018c    	orr	x12, x12, x14
10003fce4: d24001ad    	eor	x13, x13, #0x1
10003fce8: aa0d018d    	orr	x13, x12, x13
10003fcec: d10004ac    	sub	x12, x5, #1
10003fcf0: 92801e2e    	mov	x14, #-242
10003fcf4: f10001bf    	cmp	x13, #0
10003fcf8: fa4f0100    	ccmp	x8, x15, #0, eq
10003fcfc: fa4e2182    	ccmp	x12, x14, #2, hs
10003fd00: 54002b48    	b.hi	0x100040268 <_mech_compact_f64_group_into_v1+0x5e8>
10003fd04: d28003c8    	mov	x8, #30
10003fd08: d27f0d29    	eor	x9, x9, #0x1e
10003fd0c: d27f0d6b    	eor	x11, x11, #0x1e
10003fd10: aa0b0129    	orr	x9, x9, x11
10003fd14: d240014a    	eor	x10, x10, #0x1
10003fd18: aa0a012a    	orr	x10, x9, x10
10003fd1c: d1000489    	sub	x9, x4, #1
10003fd20: 92801e2b    	mov	x11, #-242
10003fd24: f100015f    	cmp	x10, #0
10003fd28: fa4800e0    	ccmp	x7, x8, #0, eq
10003fd2c: fa4b2122    	ccmp	x9, x11, #2, hs
10003fd30: 540029c8    	b.hi	0x100040268 <_mech_compact_f64_group_into_v1+0x5e8>
10003fd34: d2801e07    	mov	x7, #240
10003fd38: ab070027    	adds	x7, x1, x7
10003fd3c: 9a9f37ea    	cset	x10, hs
10003fd40: d2800e08    	mov	x8, #112
10003fd44: ab080008    	adds	x8, x0, x8
10003fd48: 9a9f37e9    	cset	x9, hs
10003fd4c: f100785f    	cmp	x2, #30
10003fd50: 9a9f17e2    	cset	x2, eq
10003fd54: f100003f    	cmp	x1, #0
10003fd58: 9a9f07eb    	cset	x11, ne
10003fd5c: 0a0b0042    	and	w2, w2, w11
10003fd60: 9240082b    	and	x11, x1, #0x7
10003fd64: f100017f    	cmp	x11, #0
10003fd68: 9a9f17eb    	cset	x11, eq
10003fd6c: 0a0b0042    	and	w2, w2, w11
10003fd70: 53001d4a    	uxtb	w10, w10
10003fd74: 7100015f    	cmp	w10, #0
10003fd78: 9a9f17ea    	cset	x10, eq
10003fd7c: 0a0a0042    	and	w2, w2, w10
10003fd80: 12000042    	and	w2, w2, #0x1
10003fd84: eb0500ff    	cmp	x7, x5
10003fd88: 9a9f87ea    	cset	x10, ls
10003fd8c: 9103c0ab    	add	x11, x5, #240
10003fd90: eb01017f    	cmp	x11, x1
10003fd94: 9a9f87eb    	cset	x11, ls
10003fd98: 2a0b014a    	orr	w10, w10, w11
10003fd9c: 0a0a004a    	and	w10, w2, w10
10003fda0: eb0400ff    	cmp	x7, x4
10003fda4: 9a9f87eb    	cset	x11, ls
10003fda8: 9103c08c    	add	x12, x4, #240
10003fdac: eb01019f    	cmp	x12, x1
10003fdb0: 9a9f87ec    	cset	x12, ls
10003fdb4: 2a0c016b    	orr	w11, w11, w12
10003fdb8: 0a0b014a    	and	w10, w10, w11
10003fdbc: 53001d29    	uxtb	w9, w9
10003fdc0: 7100013f    	cmp	w9, #0
10003fdc4: 9a9f17e9    	cset	x9, eq
10003fdc8: eb0000ff    	cmp	x7, x0
10003fdcc: 9a9f87eb    	cset	x11, ls
10003fdd0: eb01011f    	cmp	x8, x1
10003fdd4: 9a9f87ec    	cset	x12, ls
10003fdd8: 2a0c016b    	orr	w11, w11, w12
10003fddc: 0a0b0129    	and	w9, w9, w11
10003fde0: 0a090149    	and	w9, w10, w9
10003fde4: 53001d29    	uxtb	w9, w9
10003fde8: b4002409    	cbz	x9, 0x100040268 <_mech_compact_f64_group_into_v1+0x5e8>
10003fdec: f100787f    	cmp	x3, #30
10003fdf0: 54002281    	b.ne	0x100040240 <_mech_compact_f64_group_into_v1+0x5c0>
10003fdf4: fd4000b0    	ldr	d16, [x5]
10003fdf8: fd4074b1    	ldr	d17, [x5, #232]
10003fdfc: fd400080    	ldr	d0, [x4]
10003fe00: fd40749d    	ldr	d29, [x4, #232]
10003fe04: 3cc080b6    	ldur	q22, [x5, #8]
10003fe08: 3cc180b4    	ldur	q20, [x5, #24]
10003fe0c: 3cc280b3    	ldur	q19, [x5, #40]
10003fe10: 3cc380b2    	ldur	q18, [x5, #56]
10003fe14: 3cc480b5    	ldur	q21, [x5, #72]
10003fe18: 3cc580b9    	ldur	q25, [x5, #88]
10003fe1c: 3cc680b8    	ldur	q24, [x5, #104]
10003fe20: 3cc780bf    	ldur	q31, [x5, #120]
10003fe24: 3cc880be    	ldur	q30, [x5, #136]
10003fe28: 3cc980b7    	ldur	q23, [x5, #152]
10003fe2c: 3cca80bc    	ldur	q28, [x5, #168]
10003fe30: 3ccb80ba    	ldur	q26, [x5, #184]
10003fe34: 3ccc80bb    	ldur	q27, [x5, #200]
10003fe38: 3ccd80a3    	ldur	q3, [x5, #216]
10003fe3c: 4e945ac2    	uzp2.4s	v2, v22, v20
10003fe40: 6f046401    	mvni.4s	v1, #128, lsl #24
10003fe44: 4e211c42    	and.16b	v2, v2, v1
10003fe48: 4e925a64    	uzp2.4s	v4, v19, v18
10003fe4c: 4e211c84    	and.16b	v4, v4, v1
10003fe50: 6ea46442    	umax.4s	v2, v2, v4
10003fe54: 4e995aa4    	uzp2.4s	v4, v21, v25
10003fe58: 4e211c84    	and.16b	v4, v4, v1
10003fe5c: 6ea46442    	umax.4s	v2, v2, v4
10003fe60: 4e9f5b04    	uzp2.4s	v4, v24, v31
10003fe64: 4e211c84    	and.16b	v4, v4, v1
10003fe68: 6ea46442    	umax.4s	v2, v2, v4
10003fe6c: 4e975bc4    	uzp2.4s	v4, v30, v23
10003fe70: 4e211c84    	and.16b	v4, v4, v1
10003fe74: 6ea46442    	umax.4s	v2, v2, v4
10003fe78: 4e9a5b84    	uzp2.4s	v4, v28, v26
10003fe7c: 4e211c84    	and.16b	v4, v4, v1
10003fe80: 6ea46442    	umax.4s	v2, v2, v4
10003fe84: 4e835b64    	uzp2.4s	v4, v27, v3
10003fe88: 4e211c84    	and.16b	v4, v4, v1
10003fe8c: 6ea46442    	umax.4s	v2, v2, v4
10003fe90: 1e604210    	fmov	d16, d16
10003fe94: 6e180630    	mov.d	v16[1], v17[0]
10003fe98: 1e604011    	fmov	d17, d0
10003fe9c: 6e1807b1    	mov.d	v17[1], v29[0]
10003fea0: 4e915a1d    	uzp2.4s	v29, v16, v17
10003fea4: 4e211fbd    	and.16b	v29, v29, v1
10003fea8: 6ebd645d    	umax.4s	v29, v2, v29
10003feac: d2abfe0e    	mov	x14, #1609564160
10003feb0: 4e040dc0    	dup.4s	v0, w14
10003feb4: 6ea03fbd    	cmhs.4s	v29, v29, v0
10003feb8: 6ebda7bd    	umaxp.4s	v29, v29, v29
10003febc: 4e083fa0    	mov.d	x0, v29[0]
10003fec0: b5000040    	cbnz	x0, 0x10003fec8 <_mech_compact_f64_group_into_v1+0x248>
10003fec4: 1400003d    	b	0x10003ffb8 <_mech_compact_f64_group_into_v1+0x338>
10003fec8: 4f00e401    	movi.16b	v1, #0
10003fecc: 92f00000    	mov	x0, #9223372036854775807
10003fed0: 4e080c1d    	dup.2d	v29, x0
10003fed4: 4e3d1ec2    	and.16b	v2, v22, v29
10003fed8: d2ebfe00    	mov	x0, #6913025428013711360
10003fedc: 4e080c00    	dup.2d	v0, x0
10003fee0: 6ee03442    	cmhi.2d	v2, v2, v0
10003fee4: 4ea21c21    	orr.16b	v1, v1, v2
10003fee8: 4e3d1e82    	and.16b	v2, v20, v29
10003feec: 6ee03442    	cmhi.2d	v2, v2, v0
10003fef0: 4ea21c21    	orr.16b	v1, v1, v2
10003fef4: 4e3d1e62    	and.16b	v2, v19, v29
10003fef8: 6ee03442    	cmhi.2d	v2, v2, v0
10003fefc: 4ea21c21    	orr.16b	v1, v1, v2
10003ff00: 4e3d1e42    	and.16b	v2, v18, v29
10003ff04: 6ee03442    	cmhi.2d	v2, v2, v0
10003ff08: 4ea21c21    	orr.16b	v1, v1, v2
10003ff0c: 4e3d1ea2    	and.16b	v2, v21, v29
10003ff10: 6ee03442    	cmhi.2d	v2, v2, v0
10003ff14: 4ea21c21    	orr.16b	v1, v1, v2
10003ff18: 4e3d1f22    	and.16b	v2, v25, v29
10003ff1c: 6ee03442    	cmhi.2d	v2, v2, v0
10003ff20: 4ea21c21    	orr.16b	v1, v1, v2
10003ff24: 4e3d1f02    	and.16b	v2, v24, v29
10003ff28: 6ee03442    	cmhi.2d	v2, v2, v0
10003ff2c: 4ea21c21    	orr.16b	v1, v1, v2
10003ff30: 4e3d1fe2    	and.16b	v2, v31, v29
10003ff34: 6ee03442    	cmhi.2d	v2, v2, v0
10003ff38: 4ea21c21    	orr.16b	v1, v1, v2
10003ff3c: 4e3d1fc2    	and.16b	v2, v30, v29
10003ff40: 6ee03442    	cmhi.2d	v2, v2, v0
10003ff44: 4ea21c21    	orr.16b	v1, v1, v2
10003ff48: 4e3d1ee2    	and.16b	v2, v23, v29
10003ff4c: 6ee03442    	cmhi.2d	v2, v2, v0
10003ff50: 4ea21c21    	orr.16b	v1, v1, v2
10003ff54: 4e3d1f82    	and.16b	v2, v28, v29
10003ff58: 6ee03442    	cmhi.2d	v2, v2, v0
10003ff5c: 4ea21c21    	orr.16b	v1, v1, v2
10003ff60: 4e3d1f42    	and.16b	v2, v26, v29
10003ff64: 6ee03442    	cmhi.2d	v2, v2, v0
10003ff68: 4ea21c21    	orr.16b	v1, v1, v2
10003ff6c: 4e3d1f62    	and.16b	v2, v27, v29
10003ff70: 6ee03442    	cmhi.2d	v2, v2, v0
10003ff74: 4ea21c21    	orr.16b	v1, v1, v2
10003ff78: 4e3d1c62    	and.16b	v2, v3, v29
10003ff7c: 6ee03442    	cmhi.2d	v2, v2, v0
10003ff80: 4ea21c21    	orr.16b	v1, v1, v2
10003ff84: 4e3d1e02    	and.16b	v2, v16, v29
10003ff88: 6ee03442    	cmhi.2d	v2, v2, v0
10003ff8c: 4ea21c21    	orr.16b	v1, v1, v2
10003ff90: 4e3d1e3d    	and.16b	v29, v17, v29
10003ff94: 6ee037bd    	cmhi.2d	v29, v29, v0
10003ff98: 4ebd1c3d    	orr.16b	v29, v1, v29
10003ff9c: 6ebda7bd    	umaxp.4s	v29, v29, v29
10003ffa0: 4e083fa0    	mov.d	x0, v29[0]
10003ffa4: f100001f    	cmp	x0, #0
10003ffa8: 9a9f07e0    	cset	x0, ne
10003ffac: 53001c00    	uxtb	w0, w0
10003ffb0: 7100001f    	cmp	w0, #0
10003ffb4: 54001461    	b.ne	0x100040240 <_mech_compact_f64_group_into_v1+0x5c0>
10003ffb8: d29497c0    	mov	x0, #42174
10003ffbc: f2ab4620    	movk	x0, #23089, lsl #16
10003ffc0: f2caa8e0    	movk	x0, #21831, lsl #32
10003ffc4: f2e7faa0    	movk	x0, #16341, lsl #48
10003ffc8: 4e080c1d    	dup.2d	v29, x0
10003ffcc: 3c8d03fd    	stur	q29, [sp, #208]
10003ffd0: 4edf1ac1    	uzp1.2d	v1, v22, v31
10003ffd4: 4ec35b00    	uzp2.2d	v0, v24, v3
10003ffd8: 4edf5ac2    	uzp2.2d	v2, v22, v31
10003ffdc: 4ec31b04    	uzp1.2d	v4, v24, v3
10003ffe0: 4ede1a86    	uzp1.2d	v6, v20, v30
10003ffe4: 4ede5a98    	uzp2.2d	v24, v20, v30
10003ffe8: 4ed71a74    	uzp1.2d	v20, v19, v23
10003ffec: 4ed75a77    	uzp2.2d	v23, v19, v23
10003fff0: 4edc1a53    	uzp1.2d	v19, v18, v28
10003fff4: 4edc5a56    	uzp2.2d	v22, v18, v28
10003fff8: 4eda1ab2    	uzp1.2d	v18, v21, v26
10003fffc: 4eda5ab5    	uzp2.2d	v21, v21, v26
100040000: 4edb1b3a    	uzp1.2d	v26, v25, v27
100040004: 4edb5b39    	uzp2.2d	v25, v25, v27
100040008: f10000df    	cmp	x6, #0
10004000c: 540004a1    	b.ne	0x1000400a0 <_mech_compact_f64_group_into_v1+0x420>
100040010: 4ec21823    	uzp1.2d	v3, v1, v2
100040014: 3c808023    	stur	q3, [x1, #8]
100040018: 4ed818c3    	uzp1.2d	v3, v6, v24
10004001c: 3c818023    	stur	q3, [x1, #24]
100040020: 4ed71a83    	uzp1.2d	v3, v20, v23
100040024: 3c828023    	stur	q3, [x1, #40]
100040028: 4ed61a63    	uzp1.2d	v3, v19, v22
10004002c: 3c838023    	stur	q3, [x1, #56]
100040030: 4ed51a43    	uzp1.2d	v3, v18, v21
100040034: 3c848023    	stur	q3, [x1, #72]
100040038: 4ed91b43    	uzp1.2d	v3, v26, v25
10004003c: 3c858023    	stur	q3, [x1, #88]
100040040: 4ec01883    	uzp1.2d	v3, v4, v0
100040044: 3c868023    	stur	q3, [x1, #104]
100040048: 4ec25821    	uzp2.2d	v1, v1, v2
10004004c: 3c878021    	stur	q1, [x1, #120]
100040050: 4ed858c1    	uzp2.2d	v1, v6, v24
100040054: 3c888021    	stur	q1, [x1, #136]
100040058: 4ed75a81    	uzp2.2d	v1, v20, v23
10004005c: 3c898021    	stur	q1, [x1, #152]
100040060: 4ed65a61    	uzp2.2d	v1, v19, v22
100040064: 3c8a8021    	stur	q1, [x1, #168]
100040068: 4ed55a41    	uzp2.2d	v1, v18, v21
10004006c: 3c8b8021    	stur	q1, [x1, #184]
100040070: 4ed95b41    	uzp2.2d	v1, v26, v25
100040074: 3c8c8021    	stur	q1, [x1, #200]
100040078: 4ec05880    	uzp2.2d	v0, v4, v0
10004007c: 3c8d8020    	stur	q0, [x1, #216]
100040080: f94000a0    	ldr	x0, [x5]
100040084: f9000020    	str	x0, [x1]
100040088: f94074a0    	ldr	x0, [x5, #232]
10004008c: f9007420    	str	x0, [x1, #232]
100040090: 5292608a    	mov	w10, #37636
100040094: 72a0002a    	movk	w10, #1, lsl #16
100040098: d2800de0    	mov	x0, #111
10004009c: 14000004    	b	0x1000400ac <_mech_compact_f64_group_into_v1+0x42c>
1000400a0: f10000df    	cmp	x6, #0
1000400a4: 540001a1    	b.ne	0x1000400d8 <_mech_compact_f64_group_into_v1+0x458>
1000400a8: 1400006b    	b	0x100040254 <_mech_compact_f64_group_into_v1+0x5d4>
1000400ac: d2800ded    	mov	x13, #111
1000400b0: 5292608e    	mov	w14, #37636
1000400b4: 72a0002e    	movk	w14, #1, lsl #16
1000400b8: eb0e015f    	cmp	x10, x14
1000400bc: fa4d0000    	ccmp	x0, x13, #0, eq
1000400c0: 54000d41    	b.ne	0x100040268 <_mech_compact_f64_group_into_v1+0x5e8>
1000400c4: d2800001    	mov	x1, #0
1000400c8: aa0103e0    	mov	x0, x1
1000400cc: 910383ff    	add	sp, sp, #224
1000400d0: a8c17bfd    	ldp	x29, x30, [sp], #16
1000400d4: d65f0fff    	retab
1000400d8: d10004c6    	sub	x6, x6, #1
1000400dc: 4e60d49b    	fadd.2d	v27, v4, v0
1000400e0: 4ed0583c    	uzp2.2d	v28, v1, v16
1000400e4: 4e7cd77b    	fadd.2d	v27, v27, v28
1000400e8: 6e7bdfbe    	fmul.2d	v30, v29, v27
1000400ec: 4ede1a3b    	uzp1.2d	v27, v17, v30
1000400f0: 4ec01a1c    	uzp1.2d	v28, v16, v0
1000400f4: 4e61d79c    	fadd.2d	v28, v28, v1
1000400f8: 4e62d79c    	fadd.2d	v28, v28, v2
1000400fc: 6e7cdfbc    	fmul.2d	v28, v29, v28
100040100: 4e7cd77b    	fadd.2d	v27, v27, v28
100040104: 4e62d43f    	fadd.2d	v31, v1, v2
100040108: 4e66d7ff    	fadd.2d	v31, v31, v6
10004010c: 6e7fdfbf    	fmul.2d	v31, v29, v31
100040110: 4e7fd77b    	fadd.2d	v27, v27, v31
100040114: 6e7bdfa1    	fmul.2d	v1, v29, v27
100040118: 4e64d73b    	fadd.2d	v27, v25, v4
10004011c: 4e60d77b    	fadd.2d	v27, v27, v0
100040120: 6e7bdfbb    	fmul.2d	v27, v29, v27
100040124: 4e7ed760    	fadd.2d	v0, v27, v30
100040128: 4ed15b83    	uzp2.2d	v3, v28, v17
10004012c: 4e63d400    	fadd.2d	v0, v0, v3
100040130: 6e60dfa0    	fmul.2d	v0, v29, v0
100040134: 4e7fd79c    	fadd.2d	v28, v28, v31
100040138: 4e66d442    	fadd.2d	v2, v2, v6
10004013c: 4e78d442    	fadd.2d	v2, v2, v24
100040140: 6e62dfa3    	fmul.2d	v3, v29, v2
100040144: 4e63d79c    	fadd.2d	v28, v28, v3
100040148: 6e7cdfa2    	fmul.2d	v2, v29, v28
10004014c: 4e79d75c    	fadd.2d	v28, v26, v25
100040150: 4e64d79c    	fadd.2d	v28, v28, v4
100040154: 6e7cdfbc    	fmul.2d	v28, v29, v28
100040158: 4e7bd784    	fadd.2d	v4, v28, v27
10004015c: 4e7ed49e    	fadd.2d	v30, v4, v30
100040160: 6e7edfa4    	fmul.2d	v4, v29, v30
100040164: 4e63d7ff    	fadd.2d	v31, v31, v3
100040168: 4e78d4de    	fadd.2d	v30, v6, v24
10004016c: 4e74d7de    	fadd.2d	v30, v30, v20
100040170: 6e7edfbe    	fmul.2d	v30, v29, v30
100040174: 4e7ed7ff    	fadd.2d	v31, v31, v30
100040178: 6e7fdfa6    	fmul.2d	v6, v29, v31
10004017c: 4e7ed463    	fadd.2d	v3, v3, v30
100040180: 4e74d718    	fadd.2d	v24, v24, v20
100040184: 4e77d718    	fadd.2d	v24, v24, v23
100040188: 6e78dfbf    	fmul.2d	v31, v29, v24
10004018c: 4e7fd478    	fadd.2d	v24, v3, v31
100040190: 6e78dfb8    	fmul.2d	v24, v29, v24
100040194: 4e7fd7c3    	fadd.2d	v3, v30, v31
100040198: 4e77d69e    	fadd.2d	v30, v20, v23
10004019c: 4e73d7de    	fadd.2d	v30, v30, v19
1000401a0: 6e7edfbe    	fmul.2d	v30, v29, v30
1000401a4: 4e7ed463    	fadd.2d	v3, v3, v30
1000401a8: 6e63dfb4    	fmul.2d	v20, v29, v3
1000401ac: 4e7ed7e3    	fadd.2d	v3, v31, v30
1000401b0: 4e73d6f7    	fadd.2d	v23, v23, v19
1000401b4: 4e76d6f7    	fadd.2d	v23, v23, v22
1000401b8: 6e77dfbf    	fmul.2d	v31, v29, v23
1000401bc: 4e7fd477    	fadd.2d	v23, v3, v31
1000401c0: 6e77dfb7    	fmul.2d	v23, v29, v23
1000401c4: 4e7fd7c3    	fadd.2d	v3, v30, v31
1000401c8: 4e76d67e    	fadd.2d	v30, v19, v22
1000401cc: 4e72d7de    	fadd.2d	v30, v30, v18
1000401d0: 6e7edfbe    	fmul.2d	v30, v29, v30
1000401d4: 4e7ed463    	fadd.2d	v3, v3, v30
1000401d8: 6e63dfb3    	fmul.2d	v19, v29, v3
1000401dc: 4e7ed7e3    	fadd.2d	v3, v31, v30
1000401e0: 4e72d6df    	fadd.2d	v31, v22, v18
1000401e4: 4e75d7ff    	fadd.2d	v31, v31, v21
1000401e8: 6e7fdfbf    	fmul.2d	v31, v29, v31
1000401ec: 4e7fd463    	fadd.2d	v3, v3, v31
1000401f0: 6e63dfb6    	fmul.2d	v22, v29, v3
1000401f4: 4e7fd7c3    	fadd.2d	v3, v30, v31
1000401f8: 4e75d65e    	fadd.2d	v30, v18, v21
1000401fc: 4e7ad7de    	fadd.2d	v30, v30, v26
100040200: 6e7edfbe    	fmul.2d	v30, v29, v30
100040204: 4e7ed463    	fadd.2d	v3, v3, v30
100040208: 6e63dfb2    	fmul.2d	v18, v29, v3
10004020c: 4e7ed7ff    	fadd.2d	v31, v31, v30
100040210: 4e7ad6ba    	fadd.2d	v26, v21, v26
100040214: 4e79d759    	fadd.2d	v25, v26, v25
100040218: 6e79dfb9    	fmul.2d	v25, v29, v25
10004021c: 4e79d7fa    	fadd.2d	v26, v31, v25
100040220: 6e7adfb5    	fmul.2d	v21, v29, v26
100040224: 4e79d7da    	fadd.2d	v26, v30, v25
100040228: 4e7cd75a    	fadd.2d	v26, v26, v28
10004022c: 6e7adfba    	fmul.2d	v26, v29, v26
100040230: 4e7cd739    	fadd.2d	v25, v25, v28
100040234: 4e7bd739    	fadd.2d	v25, v25, v27
100040238: 6e79dfb9    	fmul.2d	v25, v29, v25
10004023c: 17ffff73    	b	0x100040008 <_mech_compact_f64_group_into_v1+0x388>
100040240: d28000a0    	mov	x0, #5
100040244: f80603e0    	stur	x0, [sp, #96]
100040248: 5292606a    	mov	w10, #37635
10004024c: 72a0002a    	movk	w10, #1, lsl #16
100040250: 14000004    	b	0x100040260 <_mech_compact_f64_group_into_v1+0x5e0>
100040254: d2800ca9    	mov	x9, #101
100040258: f80603e9    	stur	x9, [sp, #96]
10004025c: d280002a    	mov	x10, #1
100040260: f84603e0    	ldur	x0, [sp, #96]
100040264: 17ffff92    	b	0x1000400ac <_mech_compact_f64_group_into_v1+0x42c>
100040268: 52928060    	mov	w0, #37891
10004026c: 72a00020    	movk	w0, #1, lsl #16
100040270: d2800001    	mov	x1, #0
100040274: 910383ff    	add	sp, sp, #224
100040278: a8c17bfd    	ldp	x29, x30, [sp], #16
10004027c: d65f0fff    	retab
