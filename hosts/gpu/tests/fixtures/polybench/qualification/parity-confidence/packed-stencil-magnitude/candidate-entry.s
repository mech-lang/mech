
/private/tmp/mech-polybench-packed-stencil-magnitude/all-entry/jacobi-1d/original/worker:	file format mach-o arm64

Disassembly of section __TEXT,__text:

000000010003c180 <_mech_compact_closed_v2>:
10003c180: d503237f    	pacibsp
10003c184: a9bf7bfd    	stp	x29, x30, [sp, #-16]!
10003c188: 910003fd    	mov	x29, sp
10003c18c: f81f0ffc    	str	x28, [sp, #-16]!
10003c190: a9bf6ff9    	stp	x25, x27, [sp, #-16]!
10003c194: a9bf5bf5    	stp	x21, x22, [sp, #-16]!
10003c198: a9bf53f3    	stp	x19, x20, [sp, #-16]!
10003c19c: d10383ff    	sub	sp, sp, #224
10003c1a0: aa0103f5    	mov	x21, x1
10003c1a4: aa0003f6    	mov	x22, x0
10003c1a8: aa0203f9    	mov	x25, x2
10003c1ac: f9401420    	ldr	x0, [x1, #40]
10003c1b0: f9402c21    	ldr	x1, [x1, #88]
10003c1b4: aa010000    	orr	x0, x0, x1
10003c1b8: f100001f    	cmp	x0, #0
10003c1bc: 54002c21    	b.ne	0x10003c740 <_mech_compact_closed_v2+0x5c0>
10003c1c0: aa1503e1    	mov	x1, x21
10003c1c4: f940303c    	ldr	x28, [x1, #96]
10003c1c8: f940003b    	ldr	x27, [x1]
10003c1cc: f9400426    	ldr	x6, [x1, #8]
10003c1d0: f9400822    	ldr	x2, [x1, #16]
10003c1d4: f9400c28    	ldr	x8, [x1, #24]
10003c1d8: f9401027    	ldr	x7, [x1, #32]
10003c1dc: f9401834    	ldr	x20, [x1, #48]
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
10003c20c: d1000766    	sub	x6, x27, #1
10003c210: 92801e28    	mov	x8, #-242
10003c214: f10000ff    	cmp	x7, #0
10003c218: fa490040    	ccmp	x2, x9, #0, eq
10003c21c: fa4820c2    	ccmp	x6, x8, #2, hs
10003c220: 54002968    	b.hi	0x10003c74c <_mech_compact_closed_v2+0x5cc>
10003c224: d28003c2    	mov	x2, #30
10003c228: d27f0c61    	eor	x1, x3, #0x1e
10003c22c: d27f0ca3    	eor	x3, x5, #0x1e
10003c230: aa030021    	orr	x1, x1, x3
10003c234: d2400083    	eor	x3, x4, #0x1
10003c238: aa030024    	orr	x4, x1, x3
10003c23c: d1000683    	sub	x3, x20, #1
10003c240: 92801e25    	mov	x5, #-242
10003c244: f100009f    	cmp	x4, #0
10003c248: fa420000    	ccmp	x0, x2, #0, eq
10003c24c: fa452062    	ccmp	x3, x5, #2, hs
10003c250: 54002868    	b.hi	0x10003c75c <_mech_compact_closed_v2+0x5dc>
10003c254: d28003c1    	mov	x1, #30
10003c258: d2800823    	mov	x3, #65
10003c25c: d0fffe24    	adrp	x4, 0x100002000 <_mech_compact_shadow_replay+0x1474>
10003c260: 91276084    	add	x4, x4, #2520
10003c264: aa1603e0    	mov	x0, x22
10003c268: aa1503e2    	mov	x2, x21
10003c26c: d63f0080    	blr	x4
10003c270: aa0103e5    	mov	x5, x1
10003c274: b40027c0    	cbz	x0, 0x10003c76c <_mech_compact_closed_v2+0x5ec>
10003c278: d2800002    	mov	x2, #0
10003c27c: f9000022    	str	x2, [x1]
10003c280: f1007b9f    	cmp	x28, #30
10003c284: 540027c1    	b.ne	0x10003c77c <_mech_compact_closed_v2+0x5fc>
10003c288: fd400360    	ldr	d0, [x27]
10003c28c: fd407761    	ldr	d1, [x27, #232]
10003c290: fd400296    	ldr	d22, [x20]
10003c294: fd407693    	ldr	d19, [x20, #232]
10003c298: 3cc08366    	ldur	q6, [x27, #8]
10003c29c: 3cc18364    	ldur	q4, [x27, #24]
10003c2a0: 3cc28363    	ldur	q3, [x27, #40]
10003c2a4: 3cc38362    	ldur	q2, [x27, #56]
10003c2a8: 3cc48365    	ldur	q5, [x27, #72]
10003c2ac: 3cc58371    	ldur	q17, [x27, #88]
10003c2b0: 3cc68370    	ldur	q16, [x27, #104]
10003c2b4: 3cc78379    	ldur	q25, [x27, #120]
10003c2b8: 3cc88377    	ldur	q23, [x27, #136]
10003c2bc: 3cc98367    	ldur	q7, [x27, #152]
10003c2c0: 3cca8375    	ldur	q21, [x27, #168]
10003c2c4: 3ccb8372    	ldur	q18, [x27, #184]
10003c2c8: 3ccc8374    	ldur	q20, [x27, #200]
10003c2cc: 3ccd837b    	ldur	q27, [x27, #216]
10003c2d0: 4e8458da    	uzp2.4s	v26, v6, v4
10003c2d4: 6f046418    	mvni.4s	v24, #128, lsl #24
10003c2d8: 4e381f5a    	and.16b	v26, v26, v24
10003c2dc: 4e82587c    	uzp2.4s	v28, v3, v2
10003c2e0: 4e381f9c    	and.16b	v28, v28, v24
10003c2e4: 6ebc675a    	umax.4s	v26, v26, v28
10003c2e8: 4e9158bc    	uzp2.4s	v28, v5, v17
10003c2ec: 4e381f9c    	and.16b	v28, v28, v24
10003c2f0: 6ebc675a    	umax.4s	v26, v26, v28
10003c2f4: 4e995a1c    	uzp2.4s	v28, v16, v25
10003c2f8: 4e381f9c    	and.16b	v28, v28, v24
10003c2fc: 6ebc675a    	umax.4s	v26, v26, v28
10003c300: 4e875afc    	uzp2.4s	v28, v23, v7
10003c304: 4e381f9c    	and.16b	v28, v28, v24
10003c308: 6ebc675a    	umax.4s	v26, v26, v28
10003c30c: 4e925abc    	uzp2.4s	v28, v21, v18
10003c310: 4e381f9c    	and.16b	v28, v28, v24
10003c314: 6ebc675a    	umax.4s	v26, v26, v28
10003c318: 4e9b5a9c    	uzp2.4s	v28, v20, v27
10003c31c: 4e381f9c    	and.16b	v28, v28, v24
10003c320: 6ebc675a    	umax.4s	v26, v26, v28
10003c324: 1e604000    	fmov	d0, d0
10003c328: 6e180420    	mov.d	v0[1], v1[0]
10003c32c: 1e6042c1    	fmov	d1, d22
10003c330: 6e180661    	mov.d	v1[1], v19[0]
10003c334: 4e815813    	uzp2.4s	v19, v0, v1
10003c338: 4e381e73    	and.16b	v19, v19, v24
10003c33c: 6eb36753    	umax.4s	v19, v26, v19
10003c340: d2abfe01    	mov	x1, #1609564160
10003c344: 4e040c36    	dup.4s	v22, w1
10003c348: 6eb63e73    	cmhs.4s	v19, v19, v22
10003c34c: 6eb3a673    	umaxp.4s	v19, v19, v19
10003c350: 4e083e61    	mov.d	x1, v19[0]
10003c354: b5000041    	cbnz	x1, 0x10003c35c <_mech_compact_closed_v2+0x1dc>
10003c358: 1400003d    	b	0x10003c44c <_mech_compact_closed_v2+0x2cc>
10003c35c: 4f00e418    	movi.16b	v24, #0
10003c360: 92f00001    	mov	x1, #9223372036854775807
10003c364: 4e080c33    	dup.2d	v19, x1
10003c368: 4e331cda    	and.16b	v26, v6, v19
10003c36c: d2ebfe01    	mov	x1, #6913025428013711360
10003c370: 4e080c36    	dup.2d	v22, x1
10003c374: 6ef6375a    	cmhi.2d	v26, v26, v22
10003c378: 4eba1f18    	orr.16b	v24, v24, v26
10003c37c: 4e331c9a    	and.16b	v26, v4, v19
10003c380: 6ef6375a    	cmhi.2d	v26, v26, v22
10003c384: 4eba1f18    	orr.16b	v24, v24, v26
10003c388: 4e331c7a    	and.16b	v26, v3, v19
10003c38c: 6ef6375a    	cmhi.2d	v26, v26, v22
10003c390: 4eba1f18    	orr.16b	v24, v24, v26
10003c394: 4e331c5a    	and.16b	v26, v2, v19
10003c398: 6ef6375a    	cmhi.2d	v26, v26, v22
10003c39c: 4eba1f18    	orr.16b	v24, v24, v26
10003c3a0: 4e331cba    	and.16b	v26, v5, v19
10003c3a4: 6ef6375a    	cmhi.2d	v26, v26, v22
10003c3a8: 4eba1f18    	orr.16b	v24, v24, v26
10003c3ac: 4e331e3a    	and.16b	v26, v17, v19
10003c3b0: 6ef6375a    	cmhi.2d	v26, v26, v22
10003c3b4: 4eba1f18    	orr.16b	v24, v24, v26
10003c3b8: 4e331e1a    	and.16b	v26, v16, v19
10003c3bc: 6ef6375a    	cmhi.2d	v26, v26, v22
10003c3c0: 4eba1f18    	orr.16b	v24, v24, v26
10003c3c4: 4e331f3a    	and.16b	v26, v25, v19
10003c3c8: 6ef6375a    	cmhi.2d	v26, v26, v22
10003c3cc: 4eba1f18    	orr.16b	v24, v24, v26
10003c3d0: 4e331efa    	and.16b	v26, v23, v19
10003c3d4: 6ef6375a    	cmhi.2d	v26, v26, v22
10003c3d8: 4eba1f18    	orr.16b	v24, v24, v26
10003c3dc: 4e331cfa    	and.16b	v26, v7, v19
10003c3e0: 6ef6375a    	cmhi.2d	v26, v26, v22
10003c3e4: 4eba1f18    	orr.16b	v24, v24, v26
10003c3e8: 4e331eba    	and.16b	v26, v21, v19
10003c3ec: 6ef6375a    	cmhi.2d	v26, v26, v22
10003c3f0: 4eba1f18    	orr.16b	v24, v24, v26
10003c3f4: 4e331e5a    	and.16b	v26, v18, v19
10003c3f8: 6ef6375a    	cmhi.2d	v26, v26, v22
10003c3fc: 4eba1f18    	orr.16b	v24, v24, v26
10003c400: 4e331e9a    	and.16b	v26, v20, v19
10003c404: 6ef6375a    	cmhi.2d	v26, v26, v22
10003c408: 4eba1f18    	orr.16b	v24, v24, v26
10003c40c: 4e331f7a    	and.16b	v26, v27, v19
10003c410: 6ef6375a    	cmhi.2d	v26, v26, v22
10003c414: 4eba1f18    	orr.16b	v24, v24, v26
10003c418: 4e331c1a    	and.16b	v26, v0, v19
10003c41c: 6ef6375a    	cmhi.2d	v26, v26, v22
10003c420: 4eba1f18    	orr.16b	v24, v24, v26
10003c424: 4e331c33    	and.16b	v19, v1, v19
10003c428: 6ef63673    	cmhi.2d	v19, v19, v22
10003c42c: 4eb31f13    	orr.16b	v19, v24, v19
10003c430: 6eb3a673    	umaxp.4s	v19, v19, v19
10003c434: 4e083e61    	mov.d	x1, v19[0]
10003c438: f100003f    	cmp	x1, #0
10003c43c: 9a9f07e1    	cset	x1, ne
10003c440: 53001c21    	uxtb	w1, w1
10003c444: 7100003f    	cmp	w1, #0
10003c448: 540019a1    	b.ne	0x10003c77c <_mech_compact_closed_v2+0x5fc>
10003c44c: d29497c1    	mov	x1, #42174
10003c450: f2ab4621    	movk	x1, #23089, lsl #16
10003c454: f2caa8e1    	movk	x1, #21831, lsl #32
10003c458: f2e7faa1    	movk	x1, #16341, lsl #48
10003c45c: 4e080c33    	dup.2d	v19, x1
10003c460: 3c8d03f3    	stur	q19, [sp, #208]
10003c464: 4ed918d6    	uzp1.2d	v22, v6, v25
10003c468: 4edb5a18    	uzp2.2d	v24, v16, v27
10003c46c: 4ed958da    	uzp2.2d	v26, v6, v25
10003c470: 4edb1a1c    	uzp1.2d	v28, v16, v27
10003c474: 4ed7189e    	uzp1.2d	v30, v4, v23
10003c478: 4ed75890    	uzp2.2d	v16, v4, v23
10003c47c: 4ec71864    	uzp1.2d	v4, v3, v7
10003c480: 4ec75867    	uzp2.2d	v7, v3, v7
10003c484: 4ed51843    	uzp1.2d	v3, v2, v21
10003c488: 4ed55846    	uzp2.2d	v6, v2, v21
10003c48c: 4ed218a2    	uzp1.2d	v2, v5, v18
10003c490: 4ed258a5    	uzp2.2d	v5, v5, v18
10003c494: 4ed41a32    	uzp1.2d	v18, v17, v20
10003c498: 4ed45a31    	uzp2.2d	v17, v17, v20
10003c49c: f100027f    	cmp	x19, #0
10003c4a0: 540004a1    	b.ne	0x10003c534 <_mech_compact_closed_v2+0x3b4>
10003c4a4: 4eda1ad3    	uzp1.2d	v19, v22, v26
10003c4a8: 3c808013    	stur	q19, [x0, #8]
10003c4ac: 4ed01bd3    	uzp1.2d	v19, v30, v16
10003c4b0: 3c818013    	stur	q19, [x0, #24]
10003c4b4: 4ec71893    	uzp1.2d	v19, v4, v7
10003c4b8: 3c828013    	stur	q19, [x0, #40]
10003c4bc: 4ec61873    	uzp1.2d	v19, v3, v6
10003c4c0: 3c838013    	stur	q19, [x0, #56]
10003c4c4: 4ec51853    	uzp1.2d	v19, v2, v5
10003c4c8: 3c848013    	stur	q19, [x0, #72]
10003c4cc: 4ed11a53    	uzp1.2d	v19, v18, v17
10003c4d0: 3c858013    	stur	q19, [x0, #88]
10003c4d4: 4ed81b93    	uzp1.2d	v19, v28, v24
10003c4d8: 3c868013    	stur	q19, [x0, #104]
10003c4dc: 4eda5ad3    	uzp2.2d	v19, v22, v26
10003c4e0: 3c878013    	stur	q19, [x0, #120]
10003c4e4: 4ed05bd3    	uzp2.2d	v19, v30, v16
10003c4e8: 3c888013    	stur	q19, [x0, #136]
10003c4ec: 4ec75894    	uzp2.2d	v20, v4, v7
10003c4f0: 3c898014    	stur	q20, [x0, #152]
10003c4f4: 4ec65875    	uzp2.2d	v21, v3, v6
10003c4f8: 3c8a8015    	stur	q21, [x0, #168]
10003c4fc: 4ec55856    	uzp2.2d	v22, v2, v5
10003c500: 3c8b8016    	stur	q22, [x0, #184]
10003c504: 4ed15a57    	uzp2.2d	v23, v18, v17
10003c508: 3c8c8017    	stur	q23, [x0, #200]
10003c50c: 4ed85b98    	uzp2.2d	v24, v28, v24
10003c510: 3c8d8018    	stur	q24, [x0, #216]
10003c514: f9400361    	ldr	x1, [x27]
10003c518: f9000001    	str	x1, [x0]
10003c51c: f9407761    	ldr	x1, [x27, #232]
10003c520: f9007401    	str	x1, [x0, #232]
10003c524: 52926081    	mov	w1, #37636
10003c528: 72a00021    	movk	w1, #1, lsl #16
10003c52c: d2800de2    	mov	x2, #111
10003c530: 14000004    	b	0x10003c540 <_mech_compact_closed_v2+0x3c0>
10003c534: f100027f    	cmp	x19, #0
10003c538: 540004e1    	b.ne	0x10003c5d4 <_mech_compact_closed_v2+0x454>
10003c53c: 14000095    	b	0x10003c790 <_mech_compact_closed_v2+0x610>
10003c540: d2800de3    	mov	x3, #111
10003c544: 52926084    	mov	w4, #37636
10003c548: 72a00024    	movk	w4, #1, lsl #16
10003c54c: eb04003f    	cmp	x1, x4
10003c550: fa430040    	ccmp	x2, x3, #0, eq
10003c554: 54000160    	b.eq	0x10003c580 <_mech_compact_closed_v2+0x400>
10003c558: 14000093    	b	0x10003c7a4 <_mech_compact_closed_v2+0x624>
10003c55c: d0fffe22    	adrp	x2, 0x100002000 <_mech_compact_closed_v2+0x2f4>
10003c560: 911ae042    	add	x2, x2, #1720
10003c564: aa1603e0    	mov	x0, x22
10003c568: d63f0040    	blr	x2
10003c56c: b5001340    	cbnz	x0, 0x10003c7d4 <_mech_compact_closed_v2+0x654>
10003c570: aa1603e0    	mov	x0, x22
10003c574: aa1503e1    	mov	x1, x21
10003c578: aa1903e2    	mov	x2, x25
10003c57c: 1400008d    	b	0x10003c7b0 <_mech_compact_closed_v2+0x630>
10003c580: aa1903e2    	mov	x2, x25
10003c584: d2800021    	mov	x1, #1
10003c588: aa0503ea    	mov	x10, x5
10003c58c: f9000141    	str	x1, [x10]
10003c590: f9000040    	str	x0, [x2]
10003c594: d28003c0    	mov	x0, #30
10003c598: f9000440    	str	x0, [x2, #8]
10003c59c: f9000840    	str	x0, [x2, #16]
10003c5a0: f9000c40    	str	x0, [x2, #24]
10003c5a4: f9001041    	str	x1, [x2, #32]
10003c5a8: aa0503e1    	mov	x1, x5
10003c5ac: f9001441    	str	x1, [x2, #40]
10003c5b0: d2800001    	mov	x1, #0
10003c5b4: aa0103e0    	mov	x0, x1
10003c5b8: 910383ff    	add	sp, sp, #224
10003c5bc: a8c153f3    	ldp	x19, x20, [sp], #16
10003c5c0: a8c15bf5    	ldp	x21, x22, [sp], #16
10003c5c4: a8c16ff9    	ldp	x25, x27, [sp], #16
10003c5c8: f84107fc    	ldr	x28, [sp], #16
10003c5cc: a8c17bfd    	ldp	x29, x30, [sp], #16
10003c5d0: d65f0fff    	retab
10003c5d4: aa1903e2    	mov	x2, x25
10003c5d8: d1000673    	sub	x19, x19, #1
10003c5dc: 4e78d794    	fadd.2d	v20, v28, v24
10003c5e0: 4ec05ad5    	uzp2.2d	v21, v22, v0
10003c5e4: 4e75d694    	fadd.2d	v20, v20, v21
10003c5e8: 6e74de77    	fmul.2d	v23, v19, v20
10003c5ec: 4ed71834    	uzp1.2d	v20, v1, v23
10003c5f0: 4ed81815    	uzp1.2d	v21, v0, v24
10003c5f4: 4e76d6b5    	fadd.2d	v21, v21, v22
10003c5f8: 4e7ad6b5    	fadd.2d	v21, v21, v26
10003c5fc: 6e75de75    	fmul.2d	v21, v19, v21
10003c600: 4e75d694    	fadd.2d	v20, v20, v21
10003c604: 4e7ad6d6    	fadd.2d	v22, v22, v26
10003c608: 4e7ed6d6    	fadd.2d	v22, v22, v30
10003c60c: 6e76de79    	fmul.2d	v25, v19, v22
10003c610: 4e79d694    	fadd.2d	v20, v20, v25
10003c614: 6e74de76    	fmul.2d	v22, v19, v20
10003c618: 4e7cd634    	fadd.2d	v20, v17, v28
10003c61c: 4e78d694    	fadd.2d	v20, v20, v24
10003c620: 6e74de74    	fmul.2d	v20, v19, v20
10003c624: 4e77d698    	fadd.2d	v24, v20, v23
10003c628: 4ec15abb    	uzp2.2d	v27, v21, v1
10003c62c: 4e7bd718    	fadd.2d	v24, v24, v27
10003c630: 6e78de78    	fmul.2d	v24, v19, v24
10003c634: 4e79d6b5    	fadd.2d	v21, v21, v25
10003c638: 4e7ed75a    	fadd.2d	v26, v26, v30
10003c63c: 4e70d75a    	fadd.2d	v26, v26, v16
10003c640: 6e7ade7b    	fmul.2d	v27, v19, v26
10003c644: 4e7bd6b5    	fadd.2d	v21, v21, v27
10003c648: 6e75de7a    	fmul.2d	v26, v19, v21
10003c64c: 4e71d655    	fadd.2d	v21, v18, v17
10003c650: 4e7cd6b5    	fadd.2d	v21, v21, v28
10003c654: 6e75de75    	fmul.2d	v21, v19, v21
10003c658: 4e74d6bc    	fadd.2d	v28, v21, v20
10003c65c: 4e77d797    	fadd.2d	v23, v28, v23
10003c660: 6e77de7c    	fmul.2d	v28, v19, v23
10003c664: 4e7bd739    	fadd.2d	v25, v25, v27
10003c668: 4e70d7d7    	fadd.2d	v23, v30, v16
10003c66c: 4e64d6f7    	fadd.2d	v23, v23, v4
10003c670: 6e77de77    	fmul.2d	v23, v19, v23
10003c674: 4e77d739    	fadd.2d	v25, v25, v23
10003c678: 6e79de7e    	fmul.2d	v30, v19, v25
10003c67c: 4e77d77b    	fadd.2d	v27, v27, v23
10003c680: 4e64d610    	fadd.2d	v16, v16, v4
10003c684: 4e67d610    	fadd.2d	v16, v16, v7
10003c688: 6e70de79    	fmul.2d	v25, v19, v16
10003c68c: 4e79d770    	fadd.2d	v16, v27, v25
10003c690: 6e70de70    	fmul.2d	v16, v19, v16
10003c694: 4e79d6fb    	fadd.2d	v27, v23, v25
10003c698: 4e67d484    	fadd.2d	v4, v4, v7
10003c69c: 4e63d484    	fadd.2d	v4, v4, v3
10003c6a0: 6e64de77    	fmul.2d	v23, v19, v4
10003c6a4: 4e77d764    	fadd.2d	v4, v27, v23
10003c6a8: 6e64de64    	fmul.2d	v4, v19, v4
10003c6ac: 4e77d73b    	fadd.2d	v27, v25, v23
10003c6b0: 4e63d4e7    	fadd.2d	v7, v7, v3
10003c6b4: 4e66d4e7    	fadd.2d	v7, v7, v6
10003c6b8: 6e67de79    	fmul.2d	v25, v19, v7
10003c6bc: 4e79d767    	fadd.2d	v7, v27, v25
10003c6c0: 6e67de67    	fmul.2d	v7, v19, v7
10003c6c4: 4e79d6fb    	fadd.2d	v27, v23, v25
10003c6c8: 4e66d463    	fadd.2d	v3, v3, v6
10003c6cc: 4e62d463    	fadd.2d	v3, v3, v2
10003c6d0: 6e63de77    	fmul.2d	v23, v19, v3
10003c6d4: 4e77d763    	fadd.2d	v3, v27, v23
10003c6d8: 6e63de63    	fmul.2d	v3, v19, v3
10003c6dc: 4e77d73b    	fadd.2d	v27, v25, v23
10003c6e0: 4e62d4c6    	fadd.2d	v6, v6, v2
10003c6e4: 4e65d4c6    	fadd.2d	v6, v6, v5
10003c6e8: 6e66de79    	fmul.2d	v25, v19, v6
10003c6ec: 4e79d766    	fadd.2d	v6, v27, v25
10003c6f0: 6e66de66    	fmul.2d	v6, v19, v6
10003c6f4: 4e79d6fb    	fadd.2d	v27, v23, v25
10003c6f8: 4e65d442    	fadd.2d	v2, v2, v5
10003c6fc: 4e72d442    	fadd.2d	v2, v2, v18
10003c700: 6e62de77    	fmul.2d	v23, v19, v2
10003c704: 4e77d762    	fadd.2d	v2, v27, v23
10003c708: 6e62de62    	fmul.2d	v2, v19, v2
10003c70c: 4e77d739    	fadd.2d	v25, v25, v23
10003c710: 4e72d4a5    	fadd.2d	v5, v5, v18
10003c714: 4e71d4a5    	fadd.2d	v5, v5, v17
10003c718: 6e65de71    	fmul.2d	v17, v19, v5
10003c71c: 4e71d725    	fadd.2d	v5, v25, v17
10003c720: 6e65de65    	fmul.2d	v5, v19, v5
10003c724: 4e71d6f2    	fadd.2d	v18, v23, v17
10003c728: 4e75d652    	fadd.2d	v18, v18, v21
10003c72c: 6e72de72    	fmul.2d	v18, v19, v18
10003c730: 4e75d631    	fadd.2d	v17, v17, v21
10003c734: 4e74d631    	fadd.2d	v17, v17, v20
10003c738: 6e71de71    	fmul.2d	v17, v19, v17
10003c73c: 17ffff58    	b	0x10003c49c <_mech_compact_closed_v2+0x31c>
10003c740: aa1603e0    	mov	x0, x22
10003c744: aa1503e1    	mov	x1, x21
10003c748: 1400001a    	b	0x10003c7b0 <_mech_compact_closed_v2+0x630>
10003c74c: aa1603e0    	mov	x0, x22
10003c750: aa1503e1    	mov	x1, x21
10003c754: aa1903e2    	mov	x2, x25
10003c758: 14000016    	b	0x10003c7b0 <_mech_compact_closed_v2+0x630>
10003c75c: aa1603e0    	mov	x0, x22
10003c760: aa1503e1    	mov	x1, x21
10003c764: aa1903e2    	mov	x2, x25
10003c768: 14000012    	b	0x10003c7b0 <_mech_compact_closed_v2+0x630>
10003c76c: aa1603e0    	mov	x0, x22
10003c770: aa1503e1    	mov	x1, x21
10003c774: aa1903e2    	mov	x2, x25
10003c778: 1400000e    	b	0x10003c7b0 <_mech_compact_closed_v2+0x630>
10003c77c: d28000a1    	mov	x1, #5
10003c780: f80603e1    	stur	x1, [sp, #96]
10003c784: 52926061    	mov	w1, #37635
10003c788: 72a00021    	movk	w1, #1, lsl #16
10003c78c: 14000004    	b	0x10003c79c <_mech_compact_closed_v2+0x61c>
10003c790: d2800ca1    	mov	x1, #101
10003c794: f80603e1    	stur	x1, [sp, #96]
10003c798: d2800021    	mov	x1, #1
10003c79c: f84603e2    	ldur	x2, [sp, #96]
10003c7a0: 17ffff68    	b	0x10003c540 <_mech_compact_closed_v2+0x3c0>
10003c7a4: aa0503e1    	mov	x1, x5
10003c7a8: b5ffeda1    	cbnz	x1, 0x10003c55c <_mech_compact_closed_v2+0x3dc>
10003c7ac: 17ffff71    	b	0x10003c570 <_mech_compact_closed_v2+0x3f0>
10003c7b0: aa1603e0    	mov	x0, x22
10003c7b4: 97fff953    	bl	0x10003ad00 <_mech_compact_shadow_replay>
10003c7b8: 910383ff    	add	sp, sp, #224
10003c7bc: a8c153f3    	ldp	x19, x20, [sp], #16
10003c7c0: a8c15bf5    	ldp	x21, x22, [sp], #16
10003c7c4: a8c16ff9    	ldp	x25, x27, [sp], #16
10003c7c8: f84107fc    	ldr	x28, [sp], #16
10003c7cc: a8c17bfd    	ldp	x29, x30, [sp], #16
10003c7d0: d65f0fff    	retab
10003c7d4: d28000a1    	mov	x1, #5
10003c7d8: 910383ff    	add	sp, sp, #224
10003c7dc: a8c153f3    	ldp	x19, x20, [sp], #16
10003c7e0: a8c15bf5    	ldp	x21, x22, [sp], #16
10003c7e4: a8c16ff9    	ldp	x25, x27, [sp], #16
10003c7e8: f84107fc    	ldr	x28, [sp], #16
10003c7ec: a8c17bfd    	ldp	x29, x30, [sp], #16
10003c7f0: d65f0fff    	retab
		...
