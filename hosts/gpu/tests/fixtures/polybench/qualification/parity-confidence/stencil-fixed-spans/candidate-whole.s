
/private/tmp/mech-polybench-stencil-fixed-spans/all-arm/whole/arm/jacobi-1d/original/worker:	file format mach-o arm64

Disassembly of section __TEXT,__text:

000000010003fd80 <_mech_compact_f64_group_into_v1>:
10003fd80: d503237f    	pacibsp
10003fd84: a9bf7bfd    	stp	x29, x30, [sp, #-16]!
10003fd88: 910003fd    	mov	x29, sp
10003fd8c: f81f0ff3    	str	x19, [sp, #-16]!
10003fd90: d10383ff    	sub	sp, sp, #224
10003fd94: f9401406    	ldr	x6, [x0, #40]
10003fd98: f9402c13    	ldr	x19, [x0, #88]
10003fd9c: f9403003    	ldr	x3, [x0, #96]
10003fda0: f940000b    	ldr	x11, [x0]
10003fda4: f940040c    	ldr	x12, [x0, #8]
10003fda8: f9400807    	ldr	x7, [x0, #16]
10003fdac: f9400c0f    	ldr	x15, [x0, #24]
10003fdb0: f940100d    	ldr	x13, [x0, #32]
10003fdb4: f9401804    	ldr	x4, [x0, #48]
10003fdb8: f9401c09    	ldr	x9, [x0, #56]
10003fdbc: f9402008    	ldr	x8, [x0, #64]
10003fdc0: f940240e    	ldr	x14, [x0, #72]
10003fdc4: f940280a    	ldr	x10, [x0, #80]
10003fdc8: f9403405    	ldr	x5, [x0, #104]
10003fdcc: aa1300d3    	orr	x19, x6, x19
10003fdd0: d28003c6    	mov	x6, #30
10003fdd4: d27f0c42    	eor	x2, x2, #0x1e
10003fdd8: aa020262    	orr	x2, x19, x2
10003fddc: 92400833    	and	x19, x1, #0x7
10003fde0: aa130042    	orr	x2, x2, x19
10003fde4: d27f0d8c    	eor	x12, x12, #0x1e
10003fde8: d27f0def    	eor	x15, x15, #0x1e
10003fdec: aa0f018c    	orr	x12, x12, x15
10003fdf0: d24001ad    	eor	x13, x13, #0x1
10003fdf4: aa0d018c    	orr	x12, x12, x13
10003fdf8: aa0c0042    	orr	x2, x2, x12
10003fdfc: d27f0d29    	eor	x9, x9, #0x1e
10003fe00: d27f0dcc    	eor	x12, x14, #0x1e
10003fe04: aa0c0129    	orr	x9, x9, x12
10003fe08: d240014a    	eor	x10, x10, #0x1
10003fe0c: aa0a0129    	orr	x9, x9, x10
10003fe10: aa090042    	orr	x2, x2, x9
10003fe14: 92800009    	mov	x9, #-1
10003fe18: eb07013f    	cmp	x9, x7
10003fe1c: 9a873127    	csel	x7, x9, x7, lo
10003fe20: eb0800ff    	cmp	x7, x8
10003fe24: 9a8830e7    	csel	x7, x7, x8, lo
10003fe28: d1000428    	sub	x8, x1, #1
10003fe2c: d1000569    	sub	x9, x11, #1
10003fe30: eb09011f    	cmp	x8, x9
10003fe34: 9a898108    	csel	x8, x8, x9, hi
10003fe38: d1000489    	sub	x9, x4, #1
10003fe3c: eb09011f    	cmp	x8, x9
10003fe40: 9a898108    	csel	x8, x8, x9, hi
10003fe44: 92801e29    	mov	x9, #-242
10003fe48: f100005f    	cmp	x2, #0
10003fe4c: fa4600e0    	ccmp	x7, x6, #0, eq
10003fe50: fa492102    	ccmp	x8, x9, #2, hs
10003fe54: 54002368    	b.hi	0x1000402c0 <_mech_compact_f64_group_into_v1+0x540>
10003fe58: d1000402    	sub	x2, x0, #1
10003fe5c: 9103c166    	add	x6, x11, #240
10003fe60: cb060026    	sub	x6, x1, x6
10003fe64: 92803be7    	mov	x7, #-480
10003fe68: 9103c088    	add	x8, x4, #240
10003fe6c: cb080028    	sub	x8, x1, x8
10003fe70: 9101c000    	add	x0, x0, #112
10003fe74: cb000020    	sub	x0, x1, x0
10003fe78: 92802be9    	mov	x9, #-352
10003fe7c: 92800e2a    	mov	x10, #-114
10003fe80: eb0a005f    	cmp	x2, x10
10003fe84: fa4790c2    	ccmp	x6, x7, #2, ls
10003fe88: fa479102    	ccmp	x8, x7, #2, ls
10003fe8c: fa499002    	ccmp	x0, x9, #2, ls
10003fe90: 54002188    	b.hi	0x1000402c0 <_mech_compact_f64_group_into_v1+0x540>
10003fe94: f100787f    	cmp	x3, #30
10003fe98: 54002081    	b.ne	0x1000402a8 <_mech_compact_f64_group_into_v1+0x528>
10003fe9c: fd400178    	ldr	d24, [x11]
10003fea0: fd407562    	ldr	d2, [x11, #232]
10003fea4: fd40009b    	ldr	d27, [x4]
10003fea8: fd407484    	ldr	d4, [x4, #232]
10003feac: 91002162    	add	x2, x11, #8
10003feb0: ad401c43    	ldp	q3, q7, [x2]
10003feb4: ad414850    	ldp	q16, q18, [x2, #32]
10003feb8: ad425c55    	ldp	q21, q23, [x2, #64]
10003febc: ad431845    	ldp	q5, q6, [x2, #96]
10003fec0: ad445051    	ldp	q17, q20, [x2, #128]
10003fec4: ad455853    	ldp	q19, q22, [x2, #160]
10003fec8: ad466859    	ldp	q25, q26, [x2, #192]
10003fecc: 4e875860    	uzp2.4s	v0, v3, v7
10003fed0: 6f04641c    	mvni.4s	v28, #128, lsl #24
10003fed4: 4e3c1c00    	and.16b	v0, v0, v28
10003fed8: 4e925a01    	uzp2.4s	v1, v16, v18
10003fedc: 4e3c1c21    	and.16b	v1, v1, v28
10003fee0: 6ea16400    	umax.4s	v0, v0, v1
10003fee4: 4e975aa1    	uzp2.4s	v1, v21, v23
10003fee8: 4e3c1c21    	and.16b	v1, v1, v28
10003feec: 6ea16400    	umax.4s	v0, v0, v1
10003fef0: 4e8658a1    	uzp2.4s	v1, v5, v6
10003fef4: 4e3c1c21    	and.16b	v1, v1, v28
10003fef8: 6ea16400    	umax.4s	v0, v0, v1
10003fefc: 4e945a21    	uzp2.4s	v1, v17, v20
10003ff00: 4e3c1c21    	and.16b	v1, v1, v28
10003ff04: 6ea16400    	umax.4s	v0, v0, v1
10003ff08: 4e965a61    	uzp2.4s	v1, v19, v22
10003ff0c: 4e3c1c21    	and.16b	v1, v1, v28
10003ff10: 6ea16400    	umax.4s	v0, v0, v1
10003ff14: 4e9a5b21    	uzp2.4s	v1, v25, v26
10003ff18: 4e3c1c21    	and.16b	v1, v1, v28
10003ff1c: 6ea1641d    	umax.4s	v29, v0, v1
10003ff20: 1e604300    	fmov	d0, d24
10003ff24: 6e180440    	mov.d	v0[1], v2[0]
10003ff28: 1e604361    	fmov	d1, d27
10003ff2c: 6e180481    	mov.d	v1[1], v4[0]
10003ff30: 4e815802    	uzp2.4s	v2, v0, v1
10003ff34: 4e3c1c42    	and.16b	v2, v2, v28
10003ff38: 6ea267a2    	umax.4s	v2, v29, v2
10003ff3c: d2abfe00    	mov	x0, #1609564160
10003ff40: 4e040c04    	dup.4s	v4, w0
10003ff44: 6ea43c42    	cmhs.4s	v2, v2, v4
10003ff48: 6ea2a442    	umaxp.4s	v2, v2, v2
10003ff4c: 4e083c40    	mov.d	x0, v2[0]
10003ff50: b5000040    	cbnz	x0, 0x10003ff58 <_mech_compact_f64_group_into_v1+0x1d8>
10003ff54: 1400003d    	b	0x100040048 <_mech_compact_f64_group_into_v1+0x2c8>
10003ff58: 4f00e418    	movi.16b	v24, #0
10003ff5c: 92f00000    	mov	x0, #9223372036854775807
10003ff60: 4e080c02    	dup.2d	v2, x0
10003ff64: 4e221c7b    	and.16b	v27, v3, v2
10003ff68: d2ebfe00    	mov	x0, #6913025428013711360
10003ff6c: 4e080c04    	dup.2d	v4, x0
10003ff70: 6ee4377b    	cmhi.2d	v27, v27, v4
10003ff74: 4ebb1f18    	orr.16b	v24, v24, v27
10003ff78: 4e221cfb    	and.16b	v27, v7, v2
10003ff7c: 6ee4377b    	cmhi.2d	v27, v27, v4
10003ff80: 4ebb1f18    	orr.16b	v24, v24, v27
10003ff84: 4e221e1b    	and.16b	v27, v16, v2
10003ff88: 6ee4377b    	cmhi.2d	v27, v27, v4
10003ff8c: 4ebb1f18    	orr.16b	v24, v24, v27
10003ff90: 4e221e5b    	and.16b	v27, v18, v2
10003ff94: 6ee4377b    	cmhi.2d	v27, v27, v4
10003ff98: 4ebb1f18    	orr.16b	v24, v24, v27
10003ff9c: 4e221ebb    	and.16b	v27, v21, v2
10003ffa0: 6ee4377b    	cmhi.2d	v27, v27, v4
10003ffa4: 4ebb1f18    	orr.16b	v24, v24, v27
10003ffa8: 4e221efb    	and.16b	v27, v23, v2
10003ffac: 6ee4377b    	cmhi.2d	v27, v27, v4
10003ffb0: 4ebb1f18    	orr.16b	v24, v24, v27
10003ffb4: 4e221cbb    	and.16b	v27, v5, v2
10003ffb8: 6ee4377b    	cmhi.2d	v27, v27, v4
10003ffbc: 4ebb1f18    	orr.16b	v24, v24, v27
10003ffc0: 4e221cdb    	and.16b	v27, v6, v2
10003ffc4: 6ee4377b    	cmhi.2d	v27, v27, v4
10003ffc8: 4ebb1f18    	orr.16b	v24, v24, v27
10003ffcc: 4e221e3b    	and.16b	v27, v17, v2
10003ffd0: 6ee4377b    	cmhi.2d	v27, v27, v4
10003ffd4: 4ebb1f18    	orr.16b	v24, v24, v27
10003ffd8: 4e221e9b    	and.16b	v27, v20, v2
10003ffdc: 6ee4377b    	cmhi.2d	v27, v27, v4
10003ffe0: 4ebb1f18    	orr.16b	v24, v24, v27
10003ffe4: 4e221e7b    	and.16b	v27, v19, v2
10003ffe8: 6ee4377b    	cmhi.2d	v27, v27, v4
10003ffec: 4ebb1f18    	orr.16b	v24, v24, v27
10003fff0: 4e221edb    	and.16b	v27, v22, v2
10003fff4: 6ee4377b    	cmhi.2d	v27, v27, v4
10003fff8: 4ebb1f18    	orr.16b	v24, v24, v27
10003fffc: 4e221f3b    	and.16b	v27, v25, v2
100040000: 6ee4377b    	cmhi.2d	v27, v27, v4
100040004: 4ebb1f18    	orr.16b	v24, v24, v27
100040008: 4e221f5b    	and.16b	v27, v26, v2
10004000c: 6ee4377b    	cmhi.2d	v27, v27, v4
100040010: 4ebb1f18    	orr.16b	v24, v24, v27
100040014: 4e221c1b    	and.16b	v27, v0, v2
100040018: 6ee4377b    	cmhi.2d	v27, v27, v4
10004001c: 4ebb1f18    	orr.16b	v24, v24, v27
100040020: 4e221c22    	and.16b	v2, v1, v2
100040024: 6ee43442    	cmhi.2d	v2, v2, v4
100040028: 4ea21f02    	orr.16b	v2, v24, v2
10004002c: 6ea2a442    	umaxp.4s	v2, v2, v2
100040030: 4e083c40    	mov.d	x0, v2[0]
100040034: f100001f    	cmp	x0, #0
100040038: 9a9f07e2    	cset	x2, ne
10004003c: 53001c40    	uxtb	w0, w2
100040040: 7100001f    	cmp	w0, #0
100040044: 54001321    	b.ne	0x1000402a8 <_mech_compact_f64_group_into_v1+0x528>
100040048: d29497c6    	mov	x6, #42174
10004004c: f2ab4626    	movk	x6, #23089, lsl #16
100040050: f2caa8e6    	movk	x6, #21831, lsl #32
100040054: f2e7faa6    	movk	x6, #16341, lsl #48
100040058: 4e080cd8    	dup.2d	v24, x6
10004005c: 3c8d03f8    	stur	q24, [sp, #208]
100040060: 4ec61864    	uzp1.2d	v4, v3, v6
100040064: 4eda58a2    	uzp2.2d	v2, v5, v26
100040068: 4ec65866    	uzp2.2d	v6, v3, v6
10004006c: 4eda18a3    	uzp1.2d	v3, v5, v26
100040070: 4ed118e5    	uzp1.2d	v5, v7, v17
100040074: 4ed158e7    	uzp2.2d	v7, v7, v17
100040078: 4ed41a11    	uzp1.2d	v17, v16, v20
10004007c: 4ed45a14    	uzp2.2d	v20, v16, v20
100040080: 4ed31a50    	uzp1.2d	v16, v18, v19
100040084: 4ed35a53    	uzp2.2d	v19, v18, v19
100040088: 4ed61ab2    	uzp1.2d	v18, v21, v22
10004008c: 4ed65ab5    	uzp2.2d	v21, v21, v22
100040090: 4ed91af6    	uzp1.2d	v22, v23, v25
100040094: 4ed95af7    	uzp2.2d	v23, v23, v25
100040098: b4000b65    	cbz	x5, 0x100040204 <_mech_compact_f64_group_into_v1+0x484>
10004009c: d10004a5    	sub	x5, x5, #1
1000400a0: 4e62d47e    	fadd.2d	v30, v3, v2
1000400a4: 4ec0589f    	uzp2.2d	v31, v4, v0
1000400a8: 4e7fd7de    	fadd.2d	v30, v30, v31
1000400ac: 6e7edf19    	fmul.2d	v25, v24, v30
1000400b0: 4ed9183e    	uzp1.2d	v30, v1, v25
1000400b4: 4ec2181f    	uzp1.2d	v31, v0, v2
1000400b8: 4e64d7ff    	fadd.2d	v31, v31, v4
1000400bc: 4e66d7ff    	fadd.2d	v31, v31, v6
1000400c0: 6e7fdf1f    	fmul.2d	v31, v24, v31
1000400c4: 4e7fd7de    	fadd.2d	v30, v30, v31
1000400c8: 4e66d484    	fadd.2d	v4, v4, v6
1000400cc: 4e65d484    	fadd.2d	v4, v4, v5
1000400d0: 6e64df1a    	fmul.2d	v26, v24, v4
1000400d4: 4e7ad7de    	fadd.2d	v30, v30, v26
1000400d8: 6e7edf04    	fmul.2d	v4, v24, v30
1000400dc: 4e63d6fe    	fadd.2d	v30, v23, v3
1000400e0: 4e62d7de    	fadd.2d	v30, v30, v2
1000400e4: 6e7edf1e    	fmul.2d	v30, v24, v30
1000400e8: 4e79d7c2    	fadd.2d	v2, v30, v25
1000400ec: 4ec15bfb    	uzp2.2d	v27, v31, v1
1000400f0: 4e7bd442    	fadd.2d	v2, v2, v27
1000400f4: 6e62df02    	fmul.2d	v2, v24, v2
1000400f8: 4e7ad7ff    	fadd.2d	v31, v31, v26
1000400fc: 4e65d4c6    	fadd.2d	v6, v6, v5
100040100: 4e67d4c6    	fadd.2d	v6, v6, v7
100040104: 6e66df1b    	fmul.2d	v27, v24, v6
100040108: 4e7bd7ff    	fadd.2d	v31, v31, v27
10004010c: 6e7fdf06    	fmul.2d	v6, v24, v31
100040110: 4e77d6df    	fadd.2d	v31, v22, v23
100040114: 4e63d7ff    	fadd.2d	v31, v31, v3
100040118: 6e7fdf1f    	fmul.2d	v31, v24, v31
10004011c: 4e7ed7e3    	fadd.2d	v3, v31, v30
100040120: 4e79d463    	fadd.2d	v3, v3, v25
100040124: 6e63df03    	fmul.2d	v3, v24, v3
100040128: 4e7bd75a    	fadd.2d	v26, v26, v27
10004012c: 4e67d4a5    	fadd.2d	v5, v5, v7
100040130: 4e71d4a5    	fadd.2d	v5, v5, v17
100040134: 6e65df19    	fmul.2d	v25, v24, v5
100040138: 4e79d745    	fadd.2d	v5, v26, v25
10004013c: 6e65df05    	fmul.2d	v5, v24, v5
100040140: 4e79d77b    	fadd.2d	v27, v27, v25
100040144: 4e71d4e7    	fadd.2d	v7, v7, v17
100040148: 4e74d4e7    	fadd.2d	v7, v7, v20
10004014c: 6e67df1a    	fmul.2d	v26, v24, v7
100040150: 4e7ad767    	fadd.2d	v7, v27, v26
100040154: 6e67df07    	fmul.2d	v7, v24, v7
100040158: 4e7ad73b    	fadd.2d	v27, v25, v26
10004015c: 4e74d631    	fadd.2d	v17, v17, v20
100040160: 4e70d631    	fadd.2d	v17, v17, v16
100040164: 6e71df19    	fmul.2d	v25, v24, v17
100040168: 4e79d771    	fadd.2d	v17, v27, v25
10004016c: 6e71df11    	fmul.2d	v17, v24, v17
100040170: 4e79d75b    	fadd.2d	v27, v26, v25
100040174: 4e70d694    	fadd.2d	v20, v20, v16
100040178: 4e73d694    	fadd.2d	v20, v20, v19
10004017c: 6e74df1a    	fmul.2d	v26, v24, v20
100040180: 4e7ad774    	fadd.2d	v20, v27, v26
100040184: 6e74df14    	fmul.2d	v20, v24, v20
100040188: 4e7ad73b    	fadd.2d	v27, v25, v26
10004018c: 4e73d610    	fadd.2d	v16, v16, v19
100040190: 4e72d610    	fadd.2d	v16, v16, v18
100040194: 6e70df19    	fmul.2d	v25, v24, v16
100040198: 4e79d770    	fadd.2d	v16, v27, v25
10004019c: 6e70df10    	fmul.2d	v16, v24, v16
1000401a0: 4e79d75b    	fadd.2d	v27, v26, v25
1000401a4: 4e72d673    	fadd.2d	v19, v19, v18
1000401a8: 4e75d673    	fadd.2d	v19, v19, v21
1000401ac: 6e73df1a    	fmul.2d	v26, v24, v19
1000401b0: 4e7ad773    	fadd.2d	v19, v27, v26
1000401b4: 6e73df13    	fmul.2d	v19, v24, v19
1000401b8: 4e7ad73b    	fadd.2d	v27, v25, v26
1000401bc: 4e75d652    	fadd.2d	v18, v18, v21
1000401c0: 4e76d652    	fadd.2d	v18, v18, v22
1000401c4: 6e72df19    	fmul.2d	v25, v24, v18
1000401c8: 4e79d772    	fadd.2d	v18, v27, v25
1000401cc: 6e72df12    	fmul.2d	v18, v24, v18
1000401d0: 4e79d75a    	fadd.2d	v26, v26, v25
1000401d4: 4e76d6b5    	fadd.2d	v21, v21, v22
1000401d8: 4e77d6b5    	fadd.2d	v21, v21, v23
1000401dc: 6e75df17    	fmul.2d	v23, v24, v21
1000401e0: 4e77d755    	fadd.2d	v21, v26, v23
1000401e4: 6e75df15    	fmul.2d	v21, v24, v21
1000401e8: 4e77d736    	fadd.2d	v22, v25, v23
1000401ec: 4e7fd6d6    	fadd.2d	v22, v22, v31
1000401f0: 6e76df16    	fmul.2d	v22, v24, v22
1000401f4: 4e7fd6ff    	fadd.2d	v31, v23, v31
1000401f8: 4e7ed7fe    	fadd.2d	v30, v31, v30
1000401fc: 6e7edf17    	fmul.2d	v23, v24, v30
100040200: b5fff4e5    	cbnz	x5, 0x10004009c <_mech_compact_f64_group_into_v1+0x31c>
100040204: 4ec61881    	uzp1.2d	v1, v4, v6
100040208: 4ec718b8    	uzp1.2d	v24, v5, v7
10004020c: 91002020    	add	x0, x1, #8
100040210: ad006001    	stp	q1, q24, [x0]
100040214: 4ed41a21    	uzp1.2d	v1, v17, v20
100040218: 4ed31a18    	uzp1.2d	v24, v16, v19
10004021c: ad016001    	stp	q1, q24, [x0, #32]
100040220: 4ed51a41    	uzp1.2d	v1, v18, v21
100040224: 4ed71ad8    	uzp1.2d	v24, v22, v23
100040228: ad026001    	stp	q1, q24, [x0, #64]
10004022c: 4ec21861    	uzp1.2d	v1, v3, v2
100040230: 4ec65884    	uzp2.2d	v4, v4, v6
100040234: ad031001    	stp	q1, q4, [x0, #96]
100040238: 4ec758a1    	uzp2.2d	v1, v5, v7
10004023c: 4ed45a24    	uzp2.2d	v4, v17, v20
100040240: ad041001    	stp	q1, q4, [x0, #128]
100040244: 4ed35a01    	uzp2.2d	v1, v16, v19
100040248: 4ed55a44    	uzp2.2d	v4, v18, v21
10004024c: ad051001    	stp	q1, q4, [x0, #160]
100040250: 4ed75ac1    	uzp2.2d	v1, v22, v23
100040254: 4ec25862    	uzp2.2d	v2, v3, v2
100040258: ad060801    	stp	q1, q2, [x0, #192]
10004025c: fd000020    	str	d0, [x1]
100040260: 5e180400    	mov	d0, v0[1]
100040264: fd007420    	str	d0, [x1, #232]
100040268: 52926080    	mov	w0, #37636
10004026c: 72a00020    	movk	w0, #1, lsl #16
100040270: d2800de1    	mov	x1, #111
100040274: d2800de2    	mov	x2, #111
100040278: 52926083    	mov	w3, #37636
10004027c: 72a00023    	movk	w3, #1, lsl #16
100040280: eb03001f    	cmp	x0, x3
100040284: fa420020    	ccmp	x1, x2, #0, eq
100040288: 540001c1    	b.ne	0x1000402c0 <_mech_compact_f64_group_into_v1+0x540>
10004028c: d2800001    	mov	x1, #0
100040290: aa0103e0    	mov	x0, x1
100040294: 910383ff    	add	sp, sp, #224
100040298: f84107f3    	ldr	x19, [sp], #16
10004029c: a8c17bfd    	ldp	x29, x30, [sp], #16
1000402a0: d65f0fff    	retab
1000402a4: 14000007    	b	0x1000402c0 <_mech_compact_f64_group_into_v1+0x540>
1000402a8: d28000a3    	mov	x3, #5
1000402ac: f80603e3    	stur	x3, [sp, #96]
1000402b0: 52926060    	mov	w0, #37635
1000402b4: 72a00020    	movk	w0, #1, lsl #16
1000402b8: d28000a1    	mov	x1, #5
1000402bc: 17ffffee    	b	0x100040274 <_mech_compact_f64_group_into_v1+0x4f4>
1000402c0: 52928060    	mov	w0, #37891
1000402c4: 72a00020    	movk	w0, #1, lsl #16
1000402c8: d2800001    	mov	x1, #0
1000402cc: 910383ff    	add	sp, sp, #224
1000402d0: f84107f3    	ldr	x19, [sp], #16
1000402d4: a8c17bfd    	ldp	x29, x30, [sp], #16
1000402d8: d65f0fff    	retab
