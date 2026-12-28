
/private/tmp/mech-polybench-fused-stencil-seed-io/all-entry/jacobi-1d/original/worker:	file format mach-o arm64

Disassembly of section __TEXT,__text:

000000010003c180 <_mech_compact_closed_v2>:
10003c180: d503237f    	pacibsp
10003c184: a9bf7bfd    	stp	x29, x30, [sp, #-16]!
10003c188: 910003fd    	mov	x29, sp
10003c18c: f81f0ffc    	str	x28, [sp, #-16]!
10003c190: a9bf6bf7    	stp	x23, x26, [sp, #-16]!
10003c194: a9bf5bf5    	stp	x21, x22, [sp, #-16]!
10003c198: a9bf53f3    	stp	x19, x20, [sp, #-16]!
10003c19c: d10383ff    	sub	sp, sp, #224
10003c1a0: aa0103f6    	mov	x22, x1
10003c1a4: aa0003f7    	mov	x23, x0
10003c1a8: aa0203fa    	mov	x26, x2
10003c1ac: f9401420    	ldr	x0, [x1, #40]
10003c1b0: f9402c21    	ldr	x1, [x1, #88]
10003c1b4: aa010000    	orr	x0, x0, x1
10003c1b8: f100001f    	cmp	x0, #0
10003c1bc: 54002a21    	b.ne	0x10003c700 <_mech_compact_closed_v2+0x580>
10003c1c0: aa1603e1    	mov	x1, x22
10003c1c4: f9403034    	ldr	x20, [x1, #96]
10003c1c8: f940003c    	ldr	x28, [x1]
10003c1cc: f9400426    	ldr	x6, [x1, #8]
10003c1d0: f9400822    	ldr	x2, [x1, #16]
10003c1d4: f9400c28    	ldr	x8, [x1, #24]
10003c1d8: f9401027    	ldr	x7, [x1, #32]
10003c1dc: f9401835    	ldr	x21, [x1, #48]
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
10003c20c: d1000786    	sub	x6, x28, #1
10003c210: 92801e28    	mov	x8, #-242
10003c214: f10000ff    	cmp	x7, #0
10003c218: fa490040    	ccmp	x2, x9, #0, eq
10003c21c: fa4820c2    	ccmp	x6, x8, #2, hs
10003c220: 54002768    	b.hi	0x10003c70c <_mech_compact_closed_v2+0x58c>
10003c224: d28003c2    	mov	x2, #30
10003c228: d27f0c61    	eor	x1, x3, #0x1e
10003c22c: d27f0ca3    	eor	x3, x5, #0x1e
10003c230: aa030021    	orr	x1, x1, x3
10003c234: d2400083    	eor	x3, x4, #0x1
10003c238: aa030024    	orr	x4, x1, x3
10003c23c: d10006a3    	sub	x3, x21, #1
10003c240: 92801e25    	mov	x5, #-242
10003c244: f100009f    	cmp	x4, #0
10003c248: fa420000    	ccmp	x0, x2, #0, eq
10003c24c: fa452062    	ccmp	x3, x5, #2, hs
10003c250: 54002668    	b.hi	0x10003c71c <_mech_compact_closed_v2+0x59c>
10003c254: d28003c1    	mov	x1, #30
10003c258: d2800823    	mov	x3, #65
10003c25c: d0fffe24    	adrp	x4, 0x100002000 <_mech_compact_shadow_replay+0x1474>
10003c260: 91276084    	add	x4, x4, #2520
10003c264: aa1703e0    	mov	x0, x23
10003c268: aa1603e2    	mov	x2, x22
10003c26c: d63f0080    	blr	x4
10003c270: b40025e0    	cbz	x0, 0x10003c72c <_mech_compact_closed_v2+0x5ac>
10003c274: d2800002    	mov	x2, #0
10003c278: f9000022    	str	x2, [x1]
10003c27c: f1007a9f    	cmp	x20, #30
10003c280: 540025e1    	b.ne	0x10003c73c <_mech_compact_closed_v2+0x5bc>
10003c284: fd400380    	ldr	d0, [x28]
10003c288: fd407781    	ldr	d1, [x28, #232]
10003c28c: fd4002b0    	ldr	d16, [x21]
10003c290: fd4076a7    	ldr	d7, [x21, #232]
10003c294: 91002382    	add	x2, x28, #8
10003c298: ad401054    	ldp	q20, q4, [x2]
10003c29c: ad410c42    	ldp	q2, q3, [x2, #32]
10003c2a0: ad421845    	ldp	q5, q6, [x2, #64]
10003c2a4: ad436056    	ldp	q22, q24, [x2, #96]
10003c2a8: ad445c59    	ldp	q25, q23, [x2, #128]
10003c2ac: ad454455    	ldp	q21, q17, [x2, #160]
10003c2b0: ad466853    	ldp	q19, q26, [x2, #192]
10003c2b4: 4e845a9b    	uzp2.4s	v27, v20, v4
10003c2b8: 6f046412    	mvni.4s	v18, #128, lsl #24
10003c2bc: 4e321f7b    	and.16b	v27, v27, v18
10003c2c0: 4e83585c    	uzp2.4s	v28, v2, v3
10003c2c4: 4e321f9c    	and.16b	v28, v28, v18
10003c2c8: 6ebc677b    	umax.4s	v27, v27, v28
10003c2cc: 4e8658bc    	uzp2.4s	v28, v5, v6
10003c2d0: 4e321f9c    	and.16b	v28, v28, v18
10003c2d4: 6ebc677b    	umax.4s	v27, v27, v28
10003c2d8: 4e985adc    	uzp2.4s	v28, v22, v24
10003c2dc: 4e321f9c    	and.16b	v28, v28, v18
10003c2e0: 6ebc677b    	umax.4s	v27, v27, v28
10003c2e4: 4e975b3c    	uzp2.4s	v28, v25, v23
10003c2e8: 4e321f9c    	and.16b	v28, v28, v18
10003c2ec: 6ebc677b    	umax.4s	v27, v27, v28
10003c2f0: 4e915abc    	uzp2.4s	v28, v21, v17
10003c2f4: 4e321f9c    	and.16b	v28, v28, v18
10003c2f8: 6ebc677b    	umax.4s	v27, v27, v28
10003c2fc: 4e9a5a7c    	uzp2.4s	v28, v19, v26
10003c300: 4e321f9c    	and.16b	v28, v28, v18
10003c304: 6ebc677b    	umax.4s	v27, v27, v28
10003c308: 1e604000    	fmov	d0, d0
10003c30c: 6e180420    	mov.d	v0[1], v1[0]
10003c310: 1e604201    	fmov	d1, d16
10003c314: 6e1804e1    	mov.d	v1[1], v7[0]
10003c318: 4e815807    	uzp2.4s	v7, v0, v1
10003c31c: 4e321ce7    	and.16b	v7, v7, v18
10003c320: 6ea76767    	umax.4s	v7, v27, v7
10003c324: d2abfe02    	mov	x2, #1609564160
10003c328: 4e040c50    	dup.4s	v16, w2
10003c32c: 6eb03ce7    	cmhs.4s	v7, v7, v16
10003c330: 6ea7a4e7    	umaxp.4s	v7, v7, v7
10003c334: 4e083ce2    	mov.d	x2, v7[0]
10003c338: b5000042    	cbnz	x2, 0x10003c340 <_mech_compact_closed_v2+0x1c0>
10003c33c: 1400003d    	b	0x10003c430 <_mech_compact_closed_v2+0x2b0>
10003c340: 4f00e412    	movi.16b	v18, #0
10003c344: 92f00002    	mov	x2, #9223372036854775807
10003c348: 4e080c47    	dup.2d	v7, x2
10003c34c: 4e271e9b    	and.16b	v27, v20, v7
10003c350: d2ebfe02    	mov	x2, #6913025428013711360
10003c354: 4e080c50    	dup.2d	v16, x2
10003c358: 6ef0377b    	cmhi.2d	v27, v27, v16
10003c35c: 4ebb1e52    	orr.16b	v18, v18, v27
10003c360: 4e271c9b    	and.16b	v27, v4, v7
10003c364: 6ef0377b    	cmhi.2d	v27, v27, v16
10003c368: 4ebb1e52    	orr.16b	v18, v18, v27
10003c36c: 4e271c5b    	and.16b	v27, v2, v7
10003c370: 6ef0377b    	cmhi.2d	v27, v27, v16
10003c374: 4ebb1e52    	orr.16b	v18, v18, v27
10003c378: 4e271c7b    	and.16b	v27, v3, v7
10003c37c: 6ef0377b    	cmhi.2d	v27, v27, v16
10003c380: 4ebb1e52    	orr.16b	v18, v18, v27
10003c384: 4e271cbb    	and.16b	v27, v5, v7
10003c388: 6ef0377b    	cmhi.2d	v27, v27, v16
10003c38c: 4ebb1e52    	orr.16b	v18, v18, v27
10003c390: 4e271cdb    	and.16b	v27, v6, v7
10003c394: 6ef0377b    	cmhi.2d	v27, v27, v16
10003c398: 4ebb1e52    	orr.16b	v18, v18, v27
10003c39c: 4e271edb    	and.16b	v27, v22, v7
10003c3a0: 6ef0377b    	cmhi.2d	v27, v27, v16
10003c3a4: 4ebb1e52    	orr.16b	v18, v18, v27
10003c3a8: 4e271f1b    	and.16b	v27, v24, v7
10003c3ac: 6ef0377b    	cmhi.2d	v27, v27, v16
10003c3b0: 4ebb1e52    	orr.16b	v18, v18, v27
10003c3b4: 4e271f3b    	and.16b	v27, v25, v7
10003c3b8: 6ef0377b    	cmhi.2d	v27, v27, v16
10003c3bc: 4ebb1e52    	orr.16b	v18, v18, v27
10003c3c0: 4e271efb    	and.16b	v27, v23, v7
10003c3c4: 6ef0377b    	cmhi.2d	v27, v27, v16
10003c3c8: 4ebb1e52    	orr.16b	v18, v18, v27
10003c3cc: 4e271ebb    	and.16b	v27, v21, v7
10003c3d0: 6ef0377b    	cmhi.2d	v27, v27, v16
10003c3d4: 4ebb1e52    	orr.16b	v18, v18, v27
10003c3d8: 4e271e3b    	and.16b	v27, v17, v7
10003c3dc: 6ef0377b    	cmhi.2d	v27, v27, v16
10003c3e0: 4ebb1e52    	orr.16b	v18, v18, v27
10003c3e4: 4e271e7b    	and.16b	v27, v19, v7
10003c3e8: 6ef0377b    	cmhi.2d	v27, v27, v16
10003c3ec: 4ebb1e52    	orr.16b	v18, v18, v27
10003c3f0: 4e271f5b    	and.16b	v27, v26, v7
10003c3f4: 6ef0377b    	cmhi.2d	v27, v27, v16
10003c3f8: 4ebb1e52    	orr.16b	v18, v18, v27
10003c3fc: 4e271c1b    	and.16b	v27, v0, v7
10003c400: 6ef0377b    	cmhi.2d	v27, v27, v16
10003c404: 4ebb1e52    	orr.16b	v18, v18, v27
10003c408: 4e271c27    	and.16b	v7, v1, v7
10003c40c: 6ef034e7    	cmhi.2d	v7, v7, v16
10003c410: 4ea71e47    	orr.16b	v7, v18, v7
10003c414: 6ea7a4e7    	umaxp.4s	v7, v7, v7
10003c418: 4e083ce2    	mov.d	x2, v7[0]
10003c41c: f100005f    	cmp	x2, #0
10003c420: 9a9f07e2    	cset	x2, ne
10003c424: 53001c42    	uxtb	w2, w2
10003c428: 7100005f    	cmp	w2, #0
10003c42c: 54001881    	b.ne	0x10003c73c <_mech_compact_closed_v2+0x5bc>
10003c430: d29497c2    	mov	x2, #42174
10003c434: f2ab4622    	movk	x2, #23089, lsl #16
10003c438: f2caa8e2    	movk	x2, #21831, lsl #32
10003c43c: f2e7faa2    	movk	x2, #16341, lsl #48
10003c440: 4e080c47    	dup.2d	v7, x2
10003c444: 3c8d03e7    	stur	q7, [sp, #208]
10003c448: 4ed81a90    	uzp1.2d	v16, v20, v24
10003c44c: 4eda5ad2    	uzp2.2d	v18, v22, v26
10003c450: 4ed85a94    	uzp2.2d	v20, v20, v24
10003c454: 4eda1ad6    	uzp1.2d	v22, v22, v26
10003c458: 4ed91898    	uzp1.2d	v24, v4, v25
10003c45c: 4ed9589a    	uzp2.2d	v26, v4, v25
10003c460: 4ed7185c    	uzp1.2d	v28, v2, v23
10003c464: 4ed7585e    	uzp2.2d	v30, v2, v23
10003c468: 4ed51862    	uzp1.2d	v2, v3, v21
10003c46c: 4ed55864    	uzp2.2d	v4, v3, v21
10003c470: 4ed118a3    	uzp1.2d	v3, v5, v17
10003c474: 4ed158a5    	uzp2.2d	v5, v5, v17
10003c478: 4ed318d1    	uzp1.2d	v17, v6, v19
10003c47c: 4ed358c6    	uzp2.2d	v6, v6, v19
10003c480: f100027f    	cmp	x19, #0
10003c484: 540003c1    	b.ne	0x10003c4fc <_mech_compact_closed_v2+0x37c>
10003c488: 4ed41a07    	uzp1.2d	v7, v16, v20
10003c48c: 4eda1b13    	uzp1.2d	v19, v24, v26
10003c490: 91002005    	add	x5, x0, #8
10003c494: ad004ca7    	stp	q7, q19, [x5]
10003c498: 4ede1b87    	uzp1.2d	v7, v28, v30
10003c49c: 4ec41853    	uzp1.2d	v19, v2, v4
10003c4a0: ad014ca7    	stp	q7, q19, [x5, #32]
10003c4a4: 4ec51867    	uzp1.2d	v7, v3, v5
10003c4a8: 4ec61a33    	uzp1.2d	v19, v17, v6
10003c4ac: ad024ca7    	stp	q7, q19, [x5, #64]
10003c4b0: 4ed21ad3    	uzp1.2d	v19, v22, v18
10003c4b4: 4ed45a10    	uzp2.2d	v16, v16, v20
10003c4b8: ad0340b3    	stp	q19, q16, [x5, #96]
10003c4bc: 4eda5b10    	uzp2.2d	v16, v24, v26
10003c4c0: 4ede5b93    	uzp2.2d	v19, v28, v30
10003c4c4: ad044cb0    	stp	q16, q19, [x5, #128]
10003c4c8: 4ec45850    	uzp2.2d	v16, v2, v4
10003c4cc: 4ec55873    	uzp2.2d	v19, v3, v5
10003c4d0: ad054cb0    	stp	q16, q19, [x5, #160]
10003c4d4: 4ec65a30    	uzp2.2d	v16, v17, v6
10003c4d8: 4ed25ad1    	uzp2.2d	v17, v22, v18
10003c4dc: ad0644b0    	stp	q16, q17, [x5, #192]
10003c4e0: fd000000    	str	d0, [x0]
10003c4e4: 5e180410    	mov	d16, v0[1]
10003c4e8: fd007410    	str	d16, [x0, #232]
10003c4ec: 52926082    	mov	w2, #37636
10003c4f0: 72a00022    	movk	w2, #1, lsl #16
10003c4f4: d2800de3    	mov	x3, #111
10003c4f8: 14000004    	b	0x10003c508 <_mech_compact_closed_v2+0x388>
10003c4fc: f100027f    	cmp	x19, #0
10003c500: 540004a1    	b.ne	0x10003c594 <_mech_compact_closed_v2+0x414>
10003c504: 14000093    	b	0x10003c750 <_mech_compact_closed_v2+0x5d0>
10003c508: d2800de4    	mov	x4, #111
10003c50c: 52926085    	mov	w5, #37636
10003c510: 72a00025    	movk	w5, #1, lsl #16
10003c514: eb05005f    	cmp	x2, x5
10003c518: fa440060    	ccmp	x3, x4, #0, eq
10003c51c: 54000160    	b.eq	0x10003c548 <_mech_compact_closed_v2+0x3c8>
10003c520: 14000091    	b	0x10003c764 <_mech_compact_closed_v2+0x5e4>
10003c524: d0fffe22    	adrp	x2, 0x100002000 <_mech_compact_closed_v2+0x2bc>
10003c528: 911ae042    	add	x2, x2, #1720
10003c52c: aa1703e0    	mov	x0, x23
10003c530: d63f0040    	blr	x2
10003c534: b50012e0    	cbnz	x0, 0x10003c790 <_mech_compact_closed_v2+0x610>
10003c538: aa1703e0    	mov	x0, x23
10003c53c: aa1603e1    	mov	x1, x22
10003c540: aa1a03e2    	mov	x2, x26
10003c544: 1400008a    	b	0x10003c76c <_mech_compact_closed_v2+0x5ec>
10003c548: aa1a03e2    	mov	x2, x26
10003c54c: d2800023    	mov	x3, #1
10003c550: f9000023    	str	x3, [x1]
10003c554: f9000040    	str	x0, [x2]
10003c558: d28003c0    	mov	x0, #30
10003c55c: f9000440    	str	x0, [x2, #8]
10003c560: f9000840    	str	x0, [x2, #16]
10003c564: f9000c40    	str	x0, [x2, #24]
10003c568: f9001043    	str	x3, [x2, #32]
10003c56c: f9001441    	str	x1, [x2, #40]
10003c570: d2800001    	mov	x1, #0
10003c574: aa0103e0    	mov	x0, x1
10003c578: 910383ff    	add	sp, sp, #224
10003c57c: a8c153f3    	ldp	x19, x20, [sp], #16
10003c580: a8c15bf5    	ldp	x21, x22, [sp], #16
10003c584: a8c16bf7    	ldp	x23, x26, [sp], #16
10003c588: f84107fc    	ldr	x28, [sp], #16
10003c58c: a8c17bfd    	ldp	x29, x30, [sp], #16
10003c590: d65f0fff    	retab
10003c594: aa1a03e2    	mov	x2, x26
10003c598: d1000673    	sub	x19, x19, #1
10003c59c: 4e72d6d3    	fadd.2d	v19, v22, v18
10003c5a0: 4ec05a15    	uzp2.2d	v21, v16, v0
10003c5a4: 4e75d673    	fadd.2d	v19, v19, v21
10003c5a8: 6e73dcf7    	fmul.2d	v23, v7, v19
10003c5ac: 4ed71833    	uzp1.2d	v19, v1, v23
10003c5b0: 4ed21815    	uzp1.2d	v21, v0, v18
10003c5b4: 4e70d6b5    	fadd.2d	v21, v21, v16
10003c5b8: 4e74d6b5    	fadd.2d	v21, v21, v20
10003c5bc: 6e75dcf5    	fmul.2d	v21, v7, v21
10003c5c0: 4e75d673    	fadd.2d	v19, v19, v21
10003c5c4: 4e74d610    	fadd.2d	v16, v16, v20
10003c5c8: 4e78d610    	fadd.2d	v16, v16, v24
10003c5cc: 6e70dcf9    	fmul.2d	v25, v7, v16
10003c5d0: 4e79d670    	fadd.2d	v16, v19, v25
10003c5d4: 6e70dcf0    	fmul.2d	v16, v7, v16
10003c5d8: 4e76d4d3    	fadd.2d	v19, v6, v22
10003c5dc: 4e72d672    	fadd.2d	v18, v19, v18
10003c5e0: 6e72dcf3    	fmul.2d	v19, v7, v18
10003c5e4: 4e77d672    	fadd.2d	v18, v19, v23
10003c5e8: 4ec15abb    	uzp2.2d	v27, v21, v1
10003c5ec: 4e7bd652    	fadd.2d	v18, v18, v27
10003c5f0: 6e72dcf2    	fmul.2d	v18, v7, v18
10003c5f4: 4e79d6b5    	fadd.2d	v21, v21, v25
10003c5f8: 4e78d694    	fadd.2d	v20, v20, v24
10003c5fc: 4e7ad694    	fadd.2d	v20, v20, v26
10003c600: 6e74dcfb    	fmul.2d	v27, v7, v20
10003c604: 4e7bd6b4    	fadd.2d	v20, v21, v27
10003c608: 6e74dcf4    	fmul.2d	v20, v7, v20
10003c60c: 4e66d635    	fadd.2d	v21, v17, v6
10003c610: 4e76d6b5    	fadd.2d	v21, v21, v22
10003c614: 6e75dcf5    	fmul.2d	v21, v7, v21
10003c618: 4e73d6b6    	fadd.2d	v22, v21, v19
10003c61c: 4e77d6d6    	fadd.2d	v22, v22, v23
10003c620: 6e76dcf6    	fmul.2d	v22, v7, v22
10003c624: 4e7bd739    	fadd.2d	v25, v25, v27
10003c628: 4e7ad717    	fadd.2d	v23, v24, v26
10003c62c: 4e7cd6f7    	fadd.2d	v23, v23, v28
10003c630: 6e77dcf7    	fmul.2d	v23, v7, v23
10003c634: 4e77d738    	fadd.2d	v24, v25, v23
10003c638: 6e78dcf8    	fmul.2d	v24, v7, v24
10003c63c: 4e77d77b    	fadd.2d	v27, v27, v23
10003c640: 4e7cd759    	fadd.2d	v25, v26, v28
10003c644: 4e7ed739    	fadd.2d	v25, v25, v30
10003c648: 6e79dcf9    	fmul.2d	v25, v7, v25
10003c64c: 4e79d77a    	fadd.2d	v26, v27, v25
10003c650: 6e7adcfa    	fmul.2d	v26, v7, v26
10003c654: 4e79d6fb    	fadd.2d	v27, v23, v25
10003c658: 4e7ed797    	fadd.2d	v23, v28, v30
10003c65c: 4e62d6f7    	fadd.2d	v23, v23, v2
10003c660: 6e77dcf7    	fmul.2d	v23, v7, v23
10003c664: 4e77d77b    	fadd.2d	v27, v27, v23
10003c668: 6e7bdcfc    	fmul.2d	v28, v7, v27
10003c66c: 4e77d73b    	fadd.2d	v27, v25, v23
10003c670: 4e62d7d9    	fadd.2d	v25, v30, v2
10003c674: 4e64d739    	fadd.2d	v25, v25, v4
10003c678: 6e79dcf9    	fmul.2d	v25, v7, v25
10003c67c: 4e79d77b    	fadd.2d	v27, v27, v25
10003c680: 6e7bdcfe    	fmul.2d	v30, v7, v27
10003c684: 4e79d6fb    	fadd.2d	v27, v23, v25
10003c688: 4e64d442    	fadd.2d	v2, v2, v4
10003c68c: 4e63d442    	fadd.2d	v2, v2, v3
10003c690: 6e62dcf7    	fmul.2d	v23, v7, v2
10003c694: 4e77d762    	fadd.2d	v2, v27, v23
10003c698: 6e62dce2    	fmul.2d	v2, v7, v2
10003c69c: 4e77d73b    	fadd.2d	v27, v25, v23
10003c6a0: 4e63d484    	fadd.2d	v4, v4, v3
10003c6a4: 4e65d484    	fadd.2d	v4, v4, v5
10003c6a8: 6e64dcf9    	fmul.2d	v25, v7, v4
10003c6ac: 4e79d764    	fadd.2d	v4, v27, v25
10003c6b0: 6e64dce4    	fmul.2d	v4, v7, v4
10003c6b4: 4e79d6fb    	fadd.2d	v27, v23, v25
10003c6b8: 4e65d463    	fadd.2d	v3, v3, v5
10003c6bc: 4e71d463    	fadd.2d	v3, v3, v17
10003c6c0: 6e63dcf7    	fmul.2d	v23, v7, v3
10003c6c4: 4e77d763    	fadd.2d	v3, v27, v23
10003c6c8: 6e63dce3    	fmul.2d	v3, v7, v3
10003c6cc: 4e77d739    	fadd.2d	v25, v25, v23
10003c6d0: 4e71d4a5    	fadd.2d	v5, v5, v17
10003c6d4: 4e66d4a5    	fadd.2d	v5, v5, v6
10003c6d8: 6e65dce6    	fmul.2d	v6, v7, v5
10003c6dc: 4e66d725    	fadd.2d	v5, v25, v6
10003c6e0: 6e65dce5    	fmul.2d	v5, v7, v5
10003c6e4: 4e66d6f1    	fadd.2d	v17, v23, v6
10003c6e8: 4e75d631    	fadd.2d	v17, v17, v21
10003c6ec: 6e71dcf1    	fmul.2d	v17, v7, v17
10003c6f0: 4e75d4c6    	fadd.2d	v6, v6, v21
10003c6f4: 4e73d4c6    	fadd.2d	v6, v6, v19
10003c6f8: 6e66dce6    	fmul.2d	v6, v7, v6
10003c6fc: 17ffff61    	b	0x10003c480 <_mech_compact_closed_v2+0x300>
10003c700: aa1703e0    	mov	x0, x23
10003c704: aa1603e1    	mov	x1, x22
10003c708: 14000019    	b	0x10003c76c <_mech_compact_closed_v2+0x5ec>
10003c70c: aa1703e0    	mov	x0, x23
10003c710: aa1603e1    	mov	x1, x22
10003c714: aa1a03e2    	mov	x2, x26
10003c718: 14000015    	b	0x10003c76c <_mech_compact_closed_v2+0x5ec>
10003c71c: aa1703e0    	mov	x0, x23
10003c720: aa1603e1    	mov	x1, x22
10003c724: aa1a03e2    	mov	x2, x26
10003c728: 14000011    	b	0x10003c76c <_mech_compact_closed_v2+0x5ec>
10003c72c: aa1703e0    	mov	x0, x23
10003c730: aa1603e1    	mov	x1, x22
10003c734: aa1a03e2    	mov	x2, x26
10003c738: 1400000d    	b	0x10003c76c <_mech_compact_closed_v2+0x5ec>
10003c73c: d28000a2    	mov	x2, #5
10003c740: f80603e2    	stur	x2, [sp, #96]
10003c744: 52926062    	mov	w2, #37635
10003c748: 72a00022    	movk	w2, #1, lsl #16
10003c74c: 14000004    	b	0x10003c75c <_mech_compact_closed_v2+0x5dc>
10003c750: d2800ca2    	mov	x2, #101
10003c754: f80603e2    	stur	x2, [sp, #96]
10003c758: d2800022    	mov	x2, #1
10003c75c: f84603e3    	ldur	x3, [sp, #96]
10003c760: 17ffff6a    	b	0x10003c508 <_mech_compact_closed_v2+0x388>
10003c764: b5ffee01    	cbnz	x1, 0x10003c524 <_mech_compact_closed_v2+0x3a4>
10003c768: 17ffff74    	b	0x10003c538 <_mech_compact_closed_v2+0x3b8>
10003c76c: aa1703e0    	mov	x0, x23
10003c770: 97fff964    	bl	0x10003ad00 <_mech_compact_shadow_replay>
10003c774: 910383ff    	add	sp, sp, #224
10003c778: a8c153f3    	ldp	x19, x20, [sp], #16
10003c77c: a8c15bf5    	ldp	x21, x22, [sp], #16
10003c780: a8c16bf7    	ldp	x23, x26, [sp], #16
10003c784: f84107fc    	ldr	x28, [sp], #16
10003c788: a8c17bfd    	ldp	x29, x30, [sp], #16
10003c78c: d65f0fff    	retab
10003c790: d28000a1    	mov	x1, #5
10003c794: 910383ff    	add	sp, sp, #224
10003c798: a8c153f3    	ldp	x19, x20, [sp], #16
10003c79c: a8c15bf5    	ldp	x21, x22, [sp], #16
10003c7a0: a8c16bf7    	ldp	x23, x26, [sp], #16
10003c7a4: f84107fc    	ldr	x28, [sp], #16
10003c7a8: a8c17bfd    	ldp	x29, x30, [sp], #16
10003c7ac: d65f0fff    	retab
		...
