
/private/tmp/mech-polybench-stencil-fixed-spans/all-entry/jacobi-1d/original/worker:	file format mach-o arm64

Disassembly of section __TEXT,__text:

000000010003c180 <_mech_compact_closed_v2>:
10003c180: d503237f    	pacibsp
10003c184: a9bf7bfd    	stp	x29, x30, [sp, #-16]!
10003c188: 910003fd    	mov	x29, sp
10003c18c: f81f0ff9    	str	x25, [sp, #-16]!
10003c190: a9bf63f7    	stp	x23, x24, [sp, #-16]!
10003c194: a9bf5bf5    	stp	x21, x22, [sp, #-16]!
10003c198: a9bf53f3    	stp	x19, x20, [sp, #-16]!
10003c19c: d10383ff    	sub	sp, sp, #224
10003c1a0: aa0203f7    	mov	x23, x2
10003c1a4: aa0103f8    	mov	x24, x1
10003c1a8: aa0003f9    	mov	x25, x0
10003c1ac: f9401420    	ldr	x0, [x1, #40]
10003c1b0: f9402c21    	ldr	x1, [x1, #88]
10003c1b4: aa010000    	orr	x0, x0, x1
10003c1b8: f100001f    	cmp	x0, #0
10003c1bc: 54002961    	b.ne	0x10003c6e8 <_mech_compact_closed_v2+0x568>
10003c1c0: aa1803e1    	mov	x1, x24
10003c1c4: f9403035    	ldr	x21, [x1, #96]
10003c1c8: f9400034    	ldr	x20, [x1]
10003c1cc: f9400426    	ldr	x6, [x1, #8]
10003c1d0: f9400822    	ldr	x2, [x1, #16]
10003c1d4: f9400c28    	ldr	x8, [x1, #24]
10003c1d8: f9401027    	ldr	x7, [x1, #32]
10003c1dc: f9401836    	ldr	x22, [x1, #48]
10003c1e0: f9401c23    	ldr	x3, [x1, #56]
10003c1e4: f9402020    	ldr	x0, [x1, #64]
10003c1e8: f9402425    	ldr	x5, [x1, #72]
10003c1ec: f9402824    	ldr	x4, [x1, #80]
10003c1f0: f9403433    	ldr	x19, [x1, #104]
10003c1f4: d28003c9    	mov	x9, #30
10003c1f8: d27f0cc1    	eor	x1, x6, #0x1e
10003c1fc: d27f0d06    	eor	x6, x8, #0x1e
10003c200: aa060021    	orr	x1, x1, x6
10003c204: d24000e6    	eor	x6, x7, #0x1
10003c208: aa060027    	orr	x7, x1, x6
10003c20c: d1000686    	sub	x6, x20, #1
10003c210: 92801e28    	mov	x8, #-242
10003c214: f10000ff    	cmp	x7, #0
10003c218: fa490040    	ccmp	x2, x9, #0, eq
10003c21c: fa4820c2    	ccmp	x6, x8, #2, hs
10003c220: 540026a8    	b.hi	0x10003c6f4 <_mech_compact_closed_v2+0x574>
10003c224: d28003c2    	mov	x2, #30
10003c228: d27f0c61    	eor	x1, x3, #0x1e
10003c22c: d27f0ca3    	eor	x3, x5, #0x1e
10003c230: aa030021    	orr	x1, x1, x3
10003c234: d2400083    	eor	x3, x4, #0x1
10003c238: aa030024    	orr	x4, x1, x3
10003c23c: d10006c3    	sub	x3, x22, #1
10003c240: 92801e25    	mov	x5, #-242
10003c244: f100009f    	cmp	x4, #0
10003c248: fa420000    	ccmp	x0, x2, #0, eq
10003c24c: fa452062    	ccmp	x3, x5, #2, hs
10003c250: 540025a8    	b.hi	0x10003c704 <_mech_compact_closed_v2+0x584>
10003c254: d28003c1    	mov	x1, #30
10003c258: d2800823    	mov	x3, #65
10003c25c: d0fffe24    	adrp	x4, 0x100002000 <_mech_compact_shadow_replay+0x1474>
10003c260: 91276084    	add	x4, x4, #2520
10003c264: aa1903e0    	mov	x0, x25
10003c268: aa1803e2    	mov	x2, x24
10003c26c: d63f0080    	blr	x4
10003c270: b4002520    	cbz	x0, 0x10003c714 <_mech_compact_closed_v2+0x594>
10003c274: d2800002    	mov	x2, #0
10003c278: f9000022    	str	x2, [x1]
10003c27c: f1007abf    	cmp	x21, #30
10003c280: 54002521    	b.ne	0x10003c724 <_mech_compact_closed_v2+0x5a4>
10003c284: fd400280    	ldr	d0, [x20]
10003c288: fd407681    	ldr	d1, [x20, #232]
10003c28c: fd4002c4    	ldr	d4, [x22]
10003c290: fd4076c2    	ldr	d2, [x22, #232]
10003c294: 91002282    	add	x2, x20, #8
10003c298: ad404043    	ldp	q3, q16, [x2]
10003c29c: ad414847    	ldp	q7, q18, [x2, #32]
10003c2a0: ad425c55    	ldp	q21, q23, [x2, #64]
10003c2a4: ad431845    	ldp	q5, q6, [x2, #96]
10003c2a8: ad445051    	ldp	q17, q20, [x2, #128]
10003c2ac: ad455853    	ldp	q19, q22, [x2, #160]
10003c2b0: ad466859    	ldp	q25, q26, [x2, #192]
10003c2b4: 4e90587b    	uzp2.4s	v27, v3, v16
10003c2b8: 6f046418    	mvni.4s	v24, #128, lsl #24
10003c2bc: 4e381f7b    	and.16b	v27, v27, v24
10003c2c0: 4e9258fc    	uzp2.4s	v28, v7, v18
10003c2c4: 4e381f9c    	and.16b	v28, v28, v24
10003c2c8: 6ebc677b    	umax.4s	v27, v27, v28
10003c2cc: 4e975abc    	uzp2.4s	v28, v21, v23
10003c2d0: 4e381f9c    	and.16b	v28, v28, v24
10003c2d4: 6ebc677b    	umax.4s	v27, v27, v28
10003c2d8: 4e8658bc    	uzp2.4s	v28, v5, v6
10003c2dc: 4e381f9c    	and.16b	v28, v28, v24
10003c2e0: 6ebc677b    	umax.4s	v27, v27, v28
10003c2e4: 4e945a3c    	uzp2.4s	v28, v17, v20
10003c2e8: 4e381f9c    	and.16b	v28, v28, v24
10003c2ec: 6ebc677b    	umax.4s	v27, v27, v28
10003c2f0: 4e965a7c    	uzp2.4s	v28, v19, v22
10003c2f4: 4e381f9c    	and.16b	v28, v28, v24
10003c2f8: 6ebc677b    	umax.4s	v27, v27, v28
10003c2fc: 4e9a5b3c    	uzp2.4s	v28, v25, v26
10003c300: 4e381f9c    	and.16b	v28, v28, v24
10003c304: 6ebc677b    	umax.4s	v27, v27, v28
10003c308: 1e604000    	fmov	d0, d0
10003c30c: 6e180420    	mov.d	v0[1], v1[0]
10003c310: 1e604081    	fmov	d1, d4
10003c314: 6e180441    	mov.d	v1[1], v2[0]
10003c318: 4e815802    	uzp2.4s	v2, v0, v1
10003c31c: 4e381c42    	and.16b	v2, v2, v24
10003c320: 6ea26762    	umax.4s	v2, v27, v2
10003c324: d2abfe02    	mov	x2, #1609564160
10003c328: 4e040c44    	dup.4s	v4, w2
10003c32c: 6ea43c42    	cmhs.4s	v2, v2, v4
10003c330: 6ea2a442    	umaxp.4s	v2, v2, v2
10003c334: 4e083c42    	mov.d	x2, v2[0]
10003c338: b5000042    	cbnz	x2, 0x10003c340 <_mech_compact_closed_v2+0x1c0>
10003c33c: 1400003d    	b	0x10003c430 <_mech_compact_closed_v2+0x2b0>
10003c340: 4f00e418    	movi.16b	v24, #0
10003c344: 92f00002    	mov	x2, #9223372036854775807
10003c348: 4e080c42    	dup.2d	v2, x2
10003c34c: 4e221c7b    	and.16b	v27, v3, v2
10003c350: d2ebfe02    	mov	x2, #6913025428013711360
10003c354: 4e080c44    	dup.2d	v4, x2
10003c358: 6ee4377b    	cmhi.2d	v27, v27, v4
10003c35c: 4ebb1f18    	orr.16b	v24, v24, v27
10003c360: 4e221e1b    	and.16b	v27, v16, v2
10003c364: 6ee4377b    	cmhi.2d	v27, v27, v4
10003c368: 4ebb1f18    	orr.16b	v24, v24, v27
10003c36c: 4e221cfb    	and.16b	v27, v7, v2
10003c370: 6ee4377b    	cmhi.2d	v27, v27, v4
10003c374: 4ebb1f18    	orr.16b	v24, v24, v27
10003c378: 4e221e5b    	and.16b	v27, v18, v2
10003c37c: 6ee4377b    	cmhi.2d	v27, v27, v4
10003c380: 4ebb1f18    	orr.16b	v24, v24, v27
10003c384: 4e221ebb    	and.16b	v27, v21, v2
10003c388: 6ee4377b    	cmhi.2d	v27, v27, v4
10003c38c: 4ebb1f18    	orr.16b	v24, v24, v27
10003c390: 4e221efb    	and.16b	v27, v23, v2
10003c394: 6ee4377b    	cmhi.2d	v27, v27, v4
10003c398: 4ebb1f18    	orr.16b	v24, v24, v27
10003c39c: 4e221cbb    	and.16b	v27, v5, v2
10003c3a0: 6ee4377b    	cmhi.2d	v27, v27, v4
10003c3a4: 4ebb1f18    	orr.16b	v24, v24, v27
10003c3a8: 4e221cdb    	and.16b	v27, v6, v2
10003c3ac: 6ee4377b    	cmhi.2d	v27, v27, v4
10003c3b0: 4ebb1f18    	orr.16b	v24, v24, v27
10003c3b4: 4e221e3b    	and.16b	v27, v17, v2
10003c3b8: 6ee4377b    	cmhi.2d	v27, v27, v4
10003c3bc: 4ebb1f18    	orr.16b	v24, v24, v27
10003c3c0: 4e221e9b    	and.16b	v27, v20, v2
10003c3c4: 6ee4377b    	cmhi.2d	v27, v27, v4
10003c3c8: 4ebb1f18    	orr.16b	v24, v24, v27
10003c3cc: 4e221e7b    	and.16b	v27, v19, v2
10003c3d0: 6ee4377b    	cmhi.2d	v27, v27, v4
10003c3d4: 4ebb1f18    	orr.16b	v24, v24, v27
10003c3d8: 4e221edb    	and.16b	v27, v22, v2
10003c3dc: 6ee4377b    	cmhi.2d	v27, v27, v4
10003c3e0: 4ebb1f18    	orr.16b	v24, v24, v27
10003c3e4: 4e221f3b    	and.16b	v27, v25, v2
10003c3e8: 6ee4377b    	cmhi.2d	v27, v27, v4
10003c3ec: 4ebb1f18    	orr.16b	v24, v24, v27
10003c3f0: 4e221f5b    	and.16b	v27, v26, v2
10003c3f4: 6ee4377b    	cmhi.2d	v27, v27, v4
10003c3f8: 4ebb1f18    	orr.16b	v24, v24, v27
10003c3fc: 4e221c1b    	and.16b	v27, v0, v2
10003c400: 6ee4377b    	cmhi.2d	v27, v27, v4
10003c404: 4ebb1f18    	orr.16b	v24, v24, v27
10003c408: 4e221c22    	and.16b	v2, v1, v2
10003c40c: 6ee43442    	cmhi.2d	v2, v2, v4
10003c410: 4ea21f02    	orr.16b	v2, v24, v2
10003c414: 6ea2a442    	umaxp.4s	v2, v2, v2
10003c418: 4e083c42    	mov.d	x2, v2[0]
10003c41c: f100005f    	cmp	x2, #0
10003c420: 9a9f07e2    	cset	x2, ne
10003c424: 53001c42    	uxtb	w2, w2
10003c428: 7100005f    	cmp	w2, #0
10003c42c: 540017c1    	b.ne	0x10003c724 <_mech_compact_closed_v2+0x5a4>
10003c430: d29497c2    	mov	x2, #42174
10003c434: f2ab4622    	movk	x2, #23089, lsl #16
10003c438: f2caa8e2    	movk	x2, #21831, lsl #32
10003c43c: f2e7faa2    	movk	x2, #16341, lsl #48
10003c440: 4e080c58    	dup.2d	v24, x2
10003c444: 3c8d03f8    	stur	q24, [sp, #208]
10003c448: 4ec61864    	uzp1.2d	v4, v3, v6
10003c44c: 4eda58a2    	uzp2.2d	v2, v5, v26
10003c450: 4ec65866    	uzp2.2d	v6, v3, v6
10003c454: 4eda18a3    	uzp1.2d	v3, v5, v26
10003c458: 4ed11a05    	uzp1.2d	v5, v16, v17
10003c45c: 4ed15a11    	uzp2.2d	v17, v16, v17
10003c460: 4ed418f0    	uzp1.2d	v16, v7, v20
10003c464: 4ed458f4    	uzp2.2d	v20, v7, v20
10003c468: 4ed31a47    	uzp1.2d	v7, v18, v19
10003c46c: 4ed35a53    	uzp2.2d	v19, v18, v19
10003c470: 4ed61ab2    	uzp1.2d	v18, v21, v22
10003c474: 4ed65ab5    	uzp2.2d	v21, v21, v22
10003c478: 4ed91af6    	uzp1.2d	v22, v23, v25
10003c47c: 4ed95af7    	uzp2.2d	v23, v23, v25
10003c480: b4000b73    	cbz	x19, 0x10003c5ec <_mech_compact_closed_v2+0x46c>
10003c484: d1000673    	sub	x19, x19, #1
10003c488: 4e62d479    	fadd.2d	v25, v3, v2
10003c48c: 4ec0589a    	uzp2.2d	v26, v4, v0
10003c490: 4e7ad739    	fadd.2d	v25, v25, v26
10003c494: 6e79df1b    	fmul.2d	v27, v24, v25
10003c498: 4edb1839    	uzp1.2d	v25, v1, v27
10003c49c: 4ec2181a    	uzp1.2d	v26, v0, v2
10003c4a0: 4e64d75a    	fadd.2d	v26, v26, v4
10003c4a4: 4e66d75a    	fadd.2d	v26, v26, v6
10003c4a8: 6e7adf1a    	fmul.2d	v26, v24, v26
10003c4ac: 4e7ad739    	fadd.2d	v25, v25, v26
10003c4b0: 4e66d49c    	fadd.2d	v28, v4, v6
10003c4b4: 4e65d79c    	fadd.2d	v28, v28, v5
10003c4b8: 6e7cdf1c    	fmul.2d	v28, v24, v28
10003c4bc: 4e7cd739    	fadd.2d	v25, v25, v28
10003c4c0: 6e79df04    	fmul.2d	v4, v24, v25
10003c4c4: 4e63d6f9    	fadd.2d	v25, v23, v3
10003c4c8: 4e62d739    	fadd.2d	v25, v25, v2
10003c4cc: 6e79df19    	fmul.2d	v25, v24, v25
10003c4d0: 4e7bd73d    	fadd.2d	v29, v25, v27
10003c4d4: 4ec15b5e    	uzp2.2d	v30, v26, v1
10003c4d8: 4e7ed7bd    	fadd.2d	v29, v29, v30
10003c4dc: 6e7ddf02    	fmul.2d	v2, v24, v29
10003c4e0: 4e7cd75a    	fadd.2d	v26, v26, v28
10003c4e4: 4e65d4dd    	fadd.2d	v29, v6, v5
10003c4e8: 4e71d7bd    	fadd.2d	v29, v29, v17
10003c4ec: 6e7ddf1d    	fmul.2d	v29, v24, v29
10003c4f0: 4e7dd75a    	fadd.2d	v26, v26, v29
10003c4f4: 6e7adf06    	fmul.2d	v6, v24, v26
10003c4f8: 4e77d6da    	fadd.2d	v26, v22, v23
10003c4fc: 4e63d75a    	fadd.2d	v26, v26, v3
10003c500: 6e7adf1a    	fmul.2d	v26, v24, v26
10003c504: 4e79d75e    	fadd.2d	v30, v26, v25
10003c508: 4e7bd7db    	fadd.2d	v27, v30, v27
10003c50c: 6e7bdf03    	fmul.2d	v3, v24, v27
10003c510: 4e7dd79c    	fadd.2d	v28, v28, v29
10003c514: 4e71d4bb    	fadd.2d	v27, v5, v17
10003c518: 4e70d77b    	fadd.2d	v27, v27, v16
10003c51c: 6e7bdf1b    	fmul.2d	v27, v24, v27
10003c520: 4e7bd79c    	fadd.2d	v28, v28, v27
10003c524: 6e7cdf05    	fmul.2d	v5, v24, v28
10003c528: 4e7bd7bd    	fadd.2d	v29, v29, v27
10003c52c: 4e70d63c    	fadd.2d	v28, v17, v16
10003c530: 4e74d79c    	fadd.2d	v28, v28, v20
10003c534: 6e7cdf1c    	fmul.2d	v28, v24, v28
10003c538: 4e7cd7bd    	fadd.2d	v29, v29, v28
10003c53c: 6e7ddf11    	fmul.2d	v17, v24, v29
10003c540: 4e7cd77d    	fadd.2d	v29, v27, v28
10003c544: 4e74d61b    	fadd.2d	v27, v16, v20
10003c548: 4e67d77b    	fadd.2d	v27, v27, v7
10003c54c: 6e7bdf1b    	fmul.2d	v27, v24, v27
10003c550: 4e7bd7bd    	fadd.2d	v29, v29, v27
10003c554: 6e7ddf10    	fmul.2d	v16, v24, v29
10003c558: 4e7bd79d    	fadd.2d	v29, v28, v27
10003c55c: 4e67d694    	fadd.2d	v20, v20, v7
10003c560: 4e73d694    	fadd.2d	v20, v20, v19
10003c564: 6e74df1c    	fmul.2d	v28, v24, v20
10003c568: 4e7cd7b4    	fadd.2d	v20, v29, v28
10003c56c: 6e74df14    	fmul.2d	v20, v24, v20
10003c570: 4e7cd77d    	fadd.2d	v29, v27, v28
10003c574: 4e73d4fb    	fadd.2d	v27, v7, v19
10003c578: 4e72d77b    	fadd.2d	v27, v27, v18
10003c57c: 6e7bdf1b    	fmul.2d	v27, v24, v27
10003c580: 4e7bd7bd    	fadd.2d	v29, v29, v27
10003c584: 6e7ddf07    	fmul.2d	v7, v24, v29
10003c588: 4e7bd79d    	fadd.2d	v29, v28, v27
10003c58c: 4e72d67c    	fadd.2d	v28, v19, v18
10003c590: 4e75d79c    	fadd.2d	v28, v28, v21
10003c594: 6e7cdf1c    	fmul.2d	v28, v24, v28
10003c598: 4e7cd7bd    	fadd.2d	v29, v29, v28
10003c59c: 6e7ddf13    	fmul.2d	v19, v24, v29
10003c5a0: 4e7cd77d    	fadd.2d	v29, v27, v28
10003c5a4: 4e75d65b    	fadd.2d	v27, v18, v21
10003c5a8: 4e76d77b    	fadd.2d	v27, v27, v22
10003c5ac: 6e7bdf1b    	fmul.2d	v27, v24, v27
10003c5b0: 4e7bd7bd    	fadd.2d	v29, v29, v27
10003c5b4: 6e7ddf12    	fmul.2d	v18, v24, v29
10003c5b8: 4e7bd79c    	fadd.2d	v28, v28, v27
10003c5bc: 4e76d6b5    	fadd.2d	v21, v21, v22
10003c5c0: 4e77d6b5    	fadd.2d	v21, v21, v23
10003c5c4: 6e75df17    	fmul.2d	v23, v24, v21
10003c5c8: 4e77d795    	fadd.2d	v21, v28, v23
10003c5cc: 6e75df15    	fmul.2d	v21, v24, v21
10003c5d0: 4e77d776    	fadd.2d	v22, v27, v23
10003c5d4: 4e7ad6d6    	fadd.2d	v22, v22, v26
10003c5d8: 6e76df16    	fmul.2d	v22, v24, v22
10003c5dc: 4e7ad6f7    	fadd.2d	v23, v23, v26
10003c5e0: 4e79d6f7    	fadd.2d	v23, v23, v25
10003c5e4: 6e77df17    	fmul.2d	v23, v24, v23
10003c5e8: b5fff4f3    	cbnz	x19, 0x10003c484 <_mech_compact_closed_v2+0x304>
10003c5ec: 4ec61881    	uzp1.2d	v1, v4, v6
10003c5f0: 4ed118b8    	uzp1.2d	v24, v5, v17
10003c5f4: 91002002    	add	x2, x0, #8
10003c5f8: ad006041    	stp	q1, q24, [x2]
10003c5fc: 4ed41a01    	uzp1.2d	v1, v16, v20
10003c600: 4ed318f8    	uzp1.2d	v24, v7, v19
10003c604: ad016041    	stp	q1, q24, [x2, #32]
10003c608: 4ed51a41    	uzp1.2d	v1, v18, v21
10003c60c: 4ed71ad8    	uzp1.2d	v24, v22, v23
10003c610: ad026041    	stp	q1, q24, [x2, #64]
10003c614: 4ec21861    	uzp1.2d	v1, v3, v2
10003c618: 4ec65884    	uzp2.2d	v4, v4, v6
10003c61c: ad031041    	stp	q1, q4, [x2, #96]
10003c620: 4ed158a1    	uzp2.2d	v1, v5, v17
10003c624: 4ed45a04    	uzp2.2d	v4, v16, v20
10003c628: ad041041    	stp	q1, q4, [x2, #128]
10003c62c: 4ed358e1    	uzp2.2d	v1, v7, v19
10003c630: 4ed55a44    	uzp2.2d	v4, v18, v21
10003c634: ad051041    	stp	q1, q4, [x2, #160]
10003c638: 4ed75ac1    	uzp2.2d	v1, v22, v23
10003c63c: 4ec25862    	uzp2.2d	v2, v3, v2
10003c640: ad060841    	stp	q1, q2, [x2, #192]
10003c644: fd000000    	str	d0, [x0]
10003c648: 5e180400    	mov	d0, v0[1]
10003c64c: fd007400    	str	d0, [x0, #232]
10003c650: 52926082    	mov	w2, #37636
10003c654: 72a00022    	movk	w2, #1, lsl #16
10003c658: d2800de3    	mov	x3, #111
10003c65c: d2800de4    	mov	x4, #111
10003c660: 52926085    	mov	w5, #37636
10003c664: 72a00025    	movk	w5, #1, lsl #16
10003c668: eb05005f    	cmp	x2, x5
10003c66c: fa440060    	ccmp	x3, x4, #0, eq
10003c670: 54000160    	b.eq	0x10003c69c <_mech_compact_closed_v2+0x51c>
10003c674: 14000032    	b	0x10003c73c <_mech_compact_closed_v2+0x5bc>
10003c678: d0fffe22    	adrp	x2, 0x100002000 <_mech_compact_closed_v2+0x410>
10003c67c: 911ae042    	add	x2, x2, #1720
10003c680: aa1903e0    	mov	x0, x25
10003c684: d63f0040    	blr	x2
10003c688: b50006e0    	cbnz	x0, 0x10003c764 <_mech_compact_closed_v2+0x5e4>
10003c68c: aa1903e0    	mov	x0, x25
10003c690: aa1803e1    	mov	x1, x24
10003c694: aa1703e2    	mov	x2, x23
10003c698: 1400002b    	b	0x10003c744 <_mech_compact_closed_v2+0x5c4>
10003c69c: aa1703e2    	mov	x2, x23
10003c6a0: d2800023    	mov	x3, #1
10003c6a4: f9000023    	str	x3, [x1]
10003c6a8: f9000040    	str	x0, [x2]
10003c6ac: d28003c0    	mov	x0, #30
10003c6b0: f9000440    	str	x0, [x2, #8]
10003c6b4: f9000840    	str	x0, [x2, #16]
10003c6b8: f9000c40    	str	x0, [x2, #24]
10003c6bc: f9001043    	str	x3, [x2, #32]
10003c6c0: f9001441    	str	x1, [x2, #40]
10003c6c4: d2800001    	mov	x1, #0
10003c6c8: aa0103e0    	mov	x0, x1
10003c6cc: 910383ff    	add	sp, sp, #224
10003c6d0: a8c153f3    	ldp	x19, x20, [sp], #16
10003c6d4: a8c15bf5    	ldp	x21, x22, [sp], #16
10003c6d8: a8c163f7    	ldp	x23, x24, [sp], #16
10003c6dc: f84107f9    	ldr	x25, [sp], #16
10003c6e0: a8c17bfd    	ldp	x29, x30, [sp], #16
10003c6e4: d65f0fff    	retab
10003c6e8: aa1903e0    	mov	x0, x25
10003c6ec: aa1803e1    	mov	x1, x24
10003c6f0: 14000015    	b	0x10003c744 <_mech_compact_closed_v2+0x5c4>
10003c6f4: aa1903e0    	mov	x0, x25
10003c6f8: aa1803e1    	mov	x1, x24
10003c6fc: aa1703e2    	mov	x2, x23
10003c700: 14000011    	b	0x10003c744 <_mech_compact_closed_v2+0x5c4>
10003c704: aa1903e0    	mov	x0, x25
10003c708: aa1803e1    	mov	x1, x24
10003c70c: aa1703e2    	mov	x2, x23
10003c710: 1400000d    	b	0x10003c744 <_mech_compact_closed_v2+0x5c4>
10003c714: aa1903e0    	mov	x0, x25
10003c718: aa1803e1    	mov	x1, x24
10003c71c: aa1703e2    	mov	x2, x23
10003c720: 14000009    	b	0x10003c744 <_mech_compact_closed_v2+0x5c4>
10003c724: d28000a2    	mov	x2, #5
10003c728: f80603e2    	stur	x2, [sp, #96]
10003c72c: 52926062    	mov	w2, #37635
10003c730: 72a00022    	movk	w2, #1, lsl #16
10003c734: d28000a3    	mov	x3, #5
10003c738: 17ffffc9    	b	0x10003c65c <_mech_compact_closed_v2+0x4dc>
10003c73c: b5fff9e1    	cbnz	x1, 0x10003c678 <_mech_compact_closed_v2+0x4f8>
10003c740: 17ffffd3    	b	0x10003c68c <_mech_compact_closed_v2+0x50c>
10003c744: 97fff96f    	bl	0x10003ad00 <_mech_compact_shadow_replay>
10003c748: 910383ff    	add	sp, sp, #224
10003c74c: a8c153f3    	ldp	x19, x20, [sp], #16
10003c750: a8c15bf5    	ldp	x21, x22, [sp], #16
10003c754: a8c163f7    	ldp	x23, x24, [sp], #16
10003c758: f84107f9    	ldr	x25, [sp], #16
10003c75c: a8c17bfd    	ldp	x29, x30, [sp], #16
10003c760: d65f0fff    	retab
10003c764: d28000a1    	mov	x1, #5
10003c768: 910383ff    	add	sp, sp, #224
10003c76c: a8c153f3    	ldp	x19, x20, [sp], #16
10003c770: a8c15bf5    	ldp	x21, x22, [sp], #16
10003c774: a8c163f7    	ldp	x23, x24, [sp], #16
10003c778: f84107f9    	ldr	x25, [sp], #16
10003c77c: a8c17bfd    	ldp	x29, x30, [sp], #16
10003c780: d65f0fff    	retab
		...
