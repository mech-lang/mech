
/private/tmp/mech-polybench-inlined-placement/all-entry/jacobi-1d/original/worker:	file format mach-o arm64

Disassembly of section __TEXT,__text:

000000010003c200 <_mech_compact_closed_v2>:
10003c200: d503237f    	pacibsp
10003c204: a9bf7bfd    	stp	x29, x30, [sp, #-16]!
10003c208: 910003fd    	mov	x29, sp
10003c20c: f81f0ff9    	str	x25, [sp, #-16]!
10003c210: a9bf63f7    	stp	x23, x24, [sp, #-16]!
10003c214: a9bf5bf5    	stp	x21, x22, [sp, #-16]!
10003c218: a9bf53f3    	stp	x19, x20, [sp, #-16]!
10003c21c: d10383ff    	sub	sp, sp, #224
10003c220: aa0203f7    	mov	x23, x2
10003c224: aa0103f8    	mov	x24, x1
10003c228: aa0003f9    	mov	x25, x0
10003c22c: f9401420    	ldr	x0, [x1, #40]
10003c230: f9402c21    	ldr	x1, [x1, #88]
10003c234: aa010000    	orr	x0, x0, x1
10003c238: f100001f    	cmp	x0, #0
10003c23c: 54002841    	b.ne	0x10003c744 <_mech_compact_closed_v2+0x544>
10003c240: aa1803e1    	mov	x1, x24
10003c244: f9403035    	ldr	x21, [x1, #96]
10003c248: f9400034    	ldr	x20, [x1]
10003c24c: f9400426    	ldr	x6, [x1, #8]
10003c250: f9400822    	ldr	x2, [x1, #16]
10003c254: f9400c28    	ldr	x8, [x1, #24]
10003c258: f9401027    	ldr	x7, [x1, #32]
10003c25c: f9401836    	ldr	x22, [x1, #48]
10003c260: f9401c23    	ldr	x3, [x1, #56]
10003c264: f9402020    	ldr	x0, [x1, #64]
10003c268: f9402425    	ldr	x5, [x1, #72]
10003c26c: f9402824    	ldr	x4, [x1, #80]
10003c270: f9403433    	ldr	x19, [x1, #104]
10003c274: d28003c9    	mov	x9, #30
10003c278: d27f0cc1    	eor	x1, x6, #0x1e
10003c27c: d27f0d06    	eor	x6, x8, #0x1e
10003c280: aa060021    	orr	x1, x1, x6
10003c284: d24000e6    	eor	x6, x7, #0x1
10003c288: aa060027    	orr	x7, x1, x6
10003c28c: d1000686    	sub	x6, x20, #1
10003c290: 92801e28    	mov	x8, #-242
10003c294: f10000ff    	cmp	x7, #0
10003c298: fa490040    	ccmp	x2, x9, #0, eq
10003c29c: fa4820c2    	ccmp	x6, x8, #2, hs
10003c2a0: 54002588    	b.hi	0x10003c750 <_mech_compact_closed_v2+0x550>
10003c2a4: d28003c6    	mov	x6, #30
10003c2a8: d27f0c63    	eor	x3, x3, #0x1e
10003c2ac: d27f0ca5    	eor	x5, x5, #0x1e
10003c2b0: aa050063    	orr	x3, x3, x5
10003c2b4: d2400084    	eor	x4, x4, #0x1
10003c2b8: aa040064    	orr	x4, x3, x4
10003c2bc: d10006c3    	sub	x3, x22, #1
10003c2c0: 92801e25    	mov	x5, #-242
10003c2c4: f100009f    	cmp	x4, #0
10003c2c8: fa460000    	ccmp	x0, x6, #0, eq
10003c2cc: fa452062    	ccmp	x3, x5, #2, hs
10003c2d0: 54002488    	b.hi	0x10003c760 <_mech_compact_closed_v2+0x560>
10003c2d4: d28003c1    	mov	x1, #30
10003c2d8: d2800823    	mov	x3, #65
10003c2dc: d0fffe28    	adrp	x8, 0x100002000 <_mech_compact_shadow_replay+0x1474>
10003c2e0: 91296108    	add	x8, x8, #2648
10003c2e4: aa1903e0    	mov	x0, x25
10003c2e8: aa1803e2    	mov	x2, x24
10003c2ec: d63f0100    	blr	x8
10003c2f0: aa0103e3    	mov	x3, x1
10003c2f4: b40023e0    	cbz	x0, 0x10003c770 <_mech_compact_closed_v2+0x570>
10003c2f8: d2800009    	mov	x9, #0
10003c2fc: f9000029    	str	x9, [x1]
10003c300: f1007abf    	cmp	x21, #30
10003c304: 540023e1    	b.ne	0x10003c780 <_mech_compact_closed_v2+0x580>
10003c308: fd400290    	ldr	d16, [x20]
10003c30c: fd407680    	ldr	d0, [x20, #232]
10003c310: fd4002d1    	ldr	d17, [x22]
10003c314: fd4076d8    	ldr	d24, [x22, #232]
10003c318: 3cc08297    	ldur	q23, [x20, #8]
10003c31c: 3cc18296    	ldur	q22, [x20, #24]
10003c320: 3cc28295    	ldur	q21, [x20, #40]
10003c324: 3cc38294    	ldur	q20, [x20, #56]
10003c328: 3cc48292    	ldur	q18, [x20, #72]
10003c32c: 3cc58293    	ldur	q19, [x20, #88]
10003c330: 3cc6829d    	ldur	q29, [x20, #104]
10003c334: 3cc7829f    	ldur	q31, [x20, #120]
10003c338: 3cc8829e    	ldur	q30, [x20, #136]
10003c33c: 3cc9829c    	ldur	q28, [x20, #152]
10003c340: 3cca829b    	ldur	q27, [x20, #168]
10003c344: 3ccb829a    	ldur	q26, [x20, #184]
10003c348: 3ccc8299    	ldur	q25, [x20, #200]
10003c34c: 3ccd8281    	ldur	q1, [x20, #216]
10003c350: 4f00e404    	movi.16b	v4, #0
10003c354: 92f0000d    	mov	x13, #9223372036854775807
10003c358: 4e080da2    	dup.2d	v2, x13
10003c35c: 4e221ee5    	and.16b	v5, v23, v2
10003c360: d2ebfe0d    	mov	x13, #6913025428013711360
10003c364: 4e080da3    	dup.2d	v3, x13
10003c368: 6ee334a5    	cmhi.2d	v5, v5, v3
10003c36c: 4ea51c84    	orr.16b	v4, v4, v5
10003c370: 4e221ec5    	and.16b	v5, v22, v2
10003c374: 6ee334a5    	cmhi.2d	v5, v5, v3
10003c378: 4ea51c84    	orr.16b	v4, v4, v5
10003c37c: 4e221ea5    	and.16b	v5, v21, v2
10003c380: 6ee334a5    	cmhi.2d	v5, v5, v3
10003c384: 4ea51c84    	orr.16b	v4, v4, v5
10003c388: 4e221e85    	and.16b	v5, v20, v2
10003c38c: 6ee334a5    	cmhi.2d	v5, v5, v3
10003c390: 4ea51c84    	orr.16b	v4, v4, v5
10003c394: 4e221e45    	and.16b	v5, v18, v2
10003c398: 6ee334a5    	cmhi.2d	v5, v5, v3
10003c39c: 4ea51c84    	orr.16b	v4, v4, v5
10003c3a0: 4e221e65    	and.16b	v5, v19, v2
10003c3a4: 6ee334a5    	cmhi.2d	v5, v5, v3
10003c3a8: 4ea51c84    	orr.16b	v4, v4, v5
10003c3ac: 4e221fa5    	and.16b	v5, v29, v2
10003c3b0: 6ee334a5    	cmhi.2d	v5, v5, v3
10003c3b4: 4ea51c84    	orr.16b	v4, v4, v5
10003c3b8: 4e221fe5    	and.16b	v5, v31, v2
10003c3bc: 6ee334a5    	cmhi.2d	v5, v5, v3
10003c3c0: 4ea51c84    	orr.16b	v4, v4, v5
10003c3c4: 4e221fc5    	and.16b	v5, v30, v2
10003c3c8: 6ee334a5    	cmhi.2d	v5, v5, v3
10003c3cc: 4ea51c84    	orr.16b	v4, v4, v5
10003c3d0: 4e221f85    	and.16b	v5, v28, v2
10003c3d4: 6ee334a5    	cmhi.2d	v5, v5, v3
10003c3d8: 4ea51c84    	orr.16b	v4, v4, v5
10003c3dc: 4e221f65    	and.16b	v5, v27, v2
10003c3e0: 6ee334a5    	cmhi.2d	v5, v5, v3
10003c3e4: 4ea51c84    	orr.16b	v4, v4, v5
10003c3e8: 4e221f45    	and.16b	v5, v26, v2
10003c3ec: 6ee334a5    	cmhi.2d	v5, v5, v3
10003c3f0: 4ea51c84    	orr.16b	v4, v4, v5
10003c3f4: 4e221f25    	and.16b	v5, v25, v2
10003c3f8: 6ee334a5    	cmhi.2d	v5, v5, v3
10003c3fc: 4ea51c84    	orr.16b	v4, v4, v5
10003c400: 4e221c25    	and.16b	v5, v1, v2
10003c404: 6ee334a5    	cmhi.2d	v5, v5, v3
10003c408: 4ea51c84    	orr.16b	v4, v4, v5
10003c40c: 1e604210    	fmov	d16, d16
10003c410: 6e180410    	mov.d	v16[1], v0[0]
10003c414: 4e221e00    	and.16b	v0, v16, v2
10003c418: 6ee33400    	cmhi.2d	v0, v0, v3
10003c41c: 4ea01c80    	orr.16b	v0, v4, v0
10003c420: 1e604231    	fmov	d17, d17
10003c424: 6e180711    	mov.d	v17[1], v24[0]
10003c428: 4e221e38    	and.16b	v24, v17, v2
10003c42c: 6ee33718    	cmhi.2d	v24, v24, v3
10003c430: 4eb81c18    	orr.16b	v24, v0, v24
10003c434: 6eb8a718    	umaxp.4s	v24, v24, v24
10003c438: 4e083f0e    	mov.d	x14, v24[0]
10003c43c: f10001df    	cmp	x14, #0
10003c440: 9a9f07e1    	cset	x1, ne
10003c444: 53001c2f    	uxtb	w15, w1
10003c448: 710001ff    	cmp	w15, #0
10003c44c: 540019a1    	b.ne	0x10003c780 <_mech_compact_closed_v2+0x580>
10003c450: d29497c1    	mov	x1, #42174
10003c454: f2ab4621    	movk	x1, #23089, lsl #16
10003c458: f2caa8e1    	movk	x1, #21831, lsl #32
10003c45c: f2e7faa1    	movk	x1, #16341, lsl #48
10003c460: 4e080c38    	dup.2d	v24, x1
10003c464: 3c8d03f8    	stur	q24, [sp, #208]
10003c468: 4edf1ae3    	uzp1.2d	v3, v23, v31
10003c46c: 4ec15ba0    	uzp2.2d	v0, v29, v1
10003c470: 4edf5af7    	uzp2.2d	v23, v23, v31
10003c474: 4ec11ba1    	uzp1.2d	v1, v29, v1
10003c478: 4ede1ac2    	uzp1.2d	v2, v22, v30
10003c47c: 4ede5ac6    	uzp2.2d	v6, v22, v30
10003c480: 4edc1aa4    	uzp1.2d	v4, v21, v28
10003c484: 4edc5ab6    	uzp2.2d	v22, v21, v28
10003c488: 4edb1a85    	uzp1.2d	v5, v20, v27
10003c48c: 4edb5a87    	uzp2.2d	v7, v20, v27
10003c490: 4eda1a54    	uzp1.2d	v20, v18, v26
10003c494: 4eda5a55    	uzp2.2d	v21, v18, v26
10003c498: 4ed91a72    	uzp1.2d	v18, v19, v25
10003c49c: 4ed95a73    	uzp2.2d	v19, v19, v25
10003c4a0: f100027f    	cmp	x19, #0
10003c4a4: 540004a1    	b.ne	0x10003c538 <_mech_compact_closed_v2+0x338>
10003c4a8: 4ed71870    	uzp1.2d	v16, v3, v23
10003c4ac: 3c808010    	stur	q16, [x0, #8]
10003c4b0: 4ec61850    	uzp1.2d	v16, v2, v6
10003c4b4: 3c818010    	stur	q16, [x0, #24]
10003c4b8: 4ed61890    	uzp1.2d	v16, v4, v22
10003c4bc: 3c828010    	stur	q16, [x0, #40]
10003c4c0: 4ec718b0    	uzp1.2d	v16, v5, v7
10003c4c4: 3c838010    	stur	q16, [x0, #56]
10003c4c8: 4ed51a90    	uzp1.2d	v16, v20, v21
10003c4cc: 3c848010    	stur	q16, [x0, #72]
10003c4d0: 4ed31a50    	uzp1.2d	v16, v18, v19
10003c4d4: 3c858010    	stur	q16, [x0, #88]
10003c4d8: 4ec01830    	uzp1.2d	v16, v1, v0
10003c4dc: 3c868010    	stur	q16, [x0, #104]
10003c4e0: 4ed75863    	uzp2.2d	v3, v3, v23
10003c4e4: 3c878003    	stur	q3, [x0, #120]
10003c4e8: 4ec65842    	uzp2.2d	v2, v2, v6
10003c4ec: 3c888002    	stur	q2, [x0, #136]
10003c4f0: 4ed65882    	uzp2.2d	v2, v4, v22
10003c4f4: 3c898002    	stur	q2, [x0, #152]
10003c4f8: 4ec758a2    	uzp2.2d	v2, v5, v7
10003c4fc: 3c8a8002    	stur	q2, [x0, #168]
10003c500: 4ed55a82    	uzp2.2d	v2, v20, v21
10003c504: 3c8b8002    	stur	q2, [x0, #184]
10003c508: 4ed35a42    	uzp2.2d	v2, v18, v19
10003c50c: 3c8c8002    	stur	q2, [x0, #200]
10003c510: 4ec05820    	uzp2.2d	v0, v1, v0
10003c514: 3c8d8000    	stur	q0, [x0, #216]
10003c518: f9400281    	ldr	x1, [x20]
10003c51c: f9000001    	str	x1, [x0]
10003c520: f9407681    	ldr	x1, [x20, #232]
10003c524: f9007401    	str	x1, [x0, #232]
10003c528: 52926081    	mov	w1, #37636
10003c52c: 72a00021    	movk	w1, #1, lsl #16
10003c530: d2800de2    	mov	x2, #111
10003c534: 1400005c    	b	0x10003c6a4 <_mech_compact_closed_v2+0x4a4>
10003c538: 4ec01a19    	uzp1.2d	v25, v16, v0
10003c53c: 4e63d73a    	fadd.2d	v26, v25, v3
10003c540: 4e60d439    	fadd.2d	v25, v1, v0
10003c544: 4e77d75a    	fadd.2d	v26, v26, v23
10003c548: 4ed0587b    	uzp2.2d	v27, v3, v16
10003c54c: 4e7bd73b    	fadd.2d	v27, v25, v27
10003c550: 6e7adf19    	fmul.2d	v25, v24, v26
10003c554: 6e7bdf1a    	fmul.2d	v26, v24, v27
10003c558: 4e77d463    	fadd.2d	v3, v3, v23
10003c55c: 4e62d6f7    	fadd.2d	v23, v23, v2
10003c560: 4e66d45b    	fadd.2d	v27, v2, v6
10003c564: 4e64d4dc    	fadd.2d	v28, v6, v4
10003c568: 4e62d462    	fadd.2d	v2, v3, v2
10003c56c: 4e66d6e3    	fadd.2d	v3, v23, v6
10003c570: 4e64d766    	fadd.2d	v6, v27, v4
10003c574: 4e76d797    	fadd.2d	v23, v28, v22
10003c578: 6e62df02    	fmul.2d	v2, v24, v2
10003c57c: 6e63df03    	fmul.2d	v3, v24, v3
10003c580: 6e66df1b    	fmul.2d	v27, v24, v6
10003c584: 6e77df1c    	fmul.2d	v28, v24, v23
10003c588: 4eda1a26    	uzp1.2d	v6, v17, v26
10003c58c: 4e79d4c6    	fadd.2d	v6, v6, v25
10003c590: 4e62d737    	fadd.2d	v23, v25, v2
10003c594: 4e63d45d    	fadd.2d	v29, v2, v3
10003c598: 4e7bd47e    	fadd.2d	v30, v3, v27
10003c59c: 4e62d4c2    	fadd.2d	v2, v6, v2
10003c5a0: 4e63d6e6    	fadd.2d	v6, v23, v3
10003c5a4: 4e7bd7bd    	fadd.2d	v29, v29, v27
10003c5a8: 4e7cd7de    	fadd.2d	v30, v30, v28
10003c5ac: 6e62df03    	fmul.2d	v3, v24, v2
10003c5b0: 6e66df17    	fmul.2d	v23, v24, v6
10003c5b4: 6e7ddf02    	fmul.2d	v2, v24, v29
10003c5b8: 6e7edf06    	fmul.2d	v6, v24, v30
10003c5bc: 4e76d484    	fadd.2d	v4, v4, v22
10003c5c0: 4e65d6d6    	fadd.2d	v22, v22, v5
10003c5c4: 4e67d4bd    	fadd.2d	v29, v5, v7
10003c5c8: 4e74d4fe    	fadd.2d	v30, v7, v20
10003c5cc: 4e65d484    	fadd.2d	v4, v4, v5
10003c5d0: 4e67d6c5    	fadd.2d	v5, v22, v7
10003c5d4: 4e74d7a7    	fadd.2d	v7, v29, v20
10003c5d8: 4e75d7d6    	fadd.2d	v22, v30, v21
10003c5dc: 6e64df04    	fmul.2d	v4, v24, v4
10003c5e0: 6e65df05    	fmul.2d	v5, v24, v5
10003c5e4: 6e67df1d    	fmul.2d	v29, v24, v7
10003c5e8: 6e76df1e    	fmul.2d	v30, v24, v22
10003c5ec: 4e7cd767    	fadd.2d	v7, v27, v28
10003c5f0: 4e64d796    	fadd.2d	v22, v28, v4
10003c5f4: 4e65d49b    	fadd.2d	v27, v4, v5
10003c5f8: 4e7dd4bc    	fadd.2d	v28, v5, v29
10003c5fc: 4e64d4e4    	fadd.2d	v4, v7, v4
10003c600: 4e65d6c5    	fadd.2d	v5, v22, v5
10003c604: 4e7dd767    	fadd.2d	v7, v27, v29
10003c608: 4e7ed79b    	fadd.2d	v27, v28, v30
10003c60c: 6e64df04    	fmul.2d	v4, v24, v4
10003c610: 6e65df16    	fmul.2d	v22, v24, v5
10003c614: 6e67df05    	fmul.2d	v5, v24, v7
10003c618: 6e7bdf07    	fmul.2d	v7, v24, v27
10003c61c: 4e75d694    	fadd.2d	v20, v20, v21
10003c620: 4e72d6b5    	fadd.2d	v21, v21, v18
10003c624: 4e73d65b    	fadd.2d	v27, v18, v19
10003c628: 4e61d67c    	fadd.2d	v28, v19, v1
10003c62c: 4e72d692    	fadd.2d	v18, v20, v18
10003c630: 4e73d6b3    	fadd.2d	v19, v21, v19
10003c634: 4e61d761    	fadd.2d	v1, v27, v1
10003c638: 4e60d794    	fadd.2d	v20, v28, v0
10003c63c: 6e72df12    	fmul.2d	v18, v24, v18
10003c640: 6e73df13    	fmul.2d	v19, v24, v19
10003c644: 6e61df01    	fmul.2d	v1, v24, v1
10003c648: 6e74df1b    	fmul.2d	v27, v24, v20
10003c64c: 4e7ed7b4    	fadd.2d	v20, v29, v30
10003c650: 4e72d7d5    	fadd.2d	v21, v30, v18
10003c654: 4e73d65c    	fadd.2d	v28, v18, v19
10003c658: 4e61d67d    	fadd.2d	v29, v19, v1
10003c65c: 4e72d692    	fadd.2d	v18, v20, v18
10003c660: 4e73d6b3    	fadd.2d	v19, v21, v19
10003c664: 4e61d79c    	fadd.2d	v28, v28, v1
10003c668: 4e7bd7bd    	fadd.2d	v29, v29, v27
10003c66c: 6e72df14    	fmul.2d	v20, v24, v18
10003c670: 6e73df15    	fmul.2d	v21, v24, v19
10003c674: 6e7cdf12    	fmul.2d	v18, v24, v28
10003c678: 6e7ddf13    	fmul.2d	v19, v24, v29
10003c67c: 4e7bd43c    	fadd.2d	v28, v1, v27
10003c680: 4e7ad761    	fadd.2d	v1, v27, v26
10003c684: 4e7ad79a    	fadd.2d	v26, v28, v26
10003c688: 4ed15b39    	uzp2.2d	v25, v25, v17
10003c68c: 4e79d439    	fadd.2d	v25, v1, v25
10003c690: 6e7adf01    	fmul.2d	v1, v24, v26
10003c694: 6e79df00    	fmul.2d	v0, v24, v25
10003c698: f100027f    	cmp	x19, #0
10003c69c: 540004c1    	b.ne	0x10003c734 <_mech_compact_closed_v2+0x534>
10003c6a0: 1400003d    	b	0x10003c794 <_mech_compact_closed_v2+0x594>
10003c6a4: d2800de8    	mov	x8, #111
10003c6a8: 52926089    	mov	w9, #37636
10003c6ac: 72a00029    	movk	w9, #1, lsl #16
10003c6b0: eb09003f    	cmp	x1, x9
10003c6b4: fa480040    	ccmp	x2, x8, #0, eq
10003c6b8: 54000160    	b.eq	0x10003c6e4 <_mech_compact_closed_v2+0x4e4>
10003c6bc: 1400003b    	b	0x10003c7a8 <_mech_compact_closed_v2+0x5a8>
10003c6c0: d0fffe2d    	adrp	x13, 0x100002000 <_mech_compact_closed_v2+0x3d8>
10003c6c4: 911ce1ad    	add	x13, x13, #1848
10003c6c8: aa1903e0    	mov	x0, x25
10003c6cc: d63f01a0    	blr	x13
10003c6d0: b5000840    	cbnz	x0, 0x10003c7d8 <_mech_compact_closed_v2+0x5d8>
10003c6d4: aa1903e0    	mov	x0, x25
10003c6d8: aa1803e1    	mov	x1, x24
10003c6dc: aa1703e2    	mov	x2, x23
10003c6e0: 14000035    	b	0x10003c7b4 <_mech_compact_closed_v2+0x5b4>
10003c6e4: aa0303e1    	mov	x1, x3
10003c6e8: aa1703e2    	mov	x2, x23
10003c6ec: d2800023    	mov	x3, #1
10003c6f0: f9000023    	str	x3, [x1]
10003c6f4: f9000040    	str	x0, [x2]
10003c6f8: d28003c0    	mov	x0, #30
10003c6fc: f9000440    	str	x0, [x2, #8]
10003c700: f9000840    	str	x0, [x2, #16]
10003c704: f9000c40    	str	x0, [x2, #24]
10003c708: f9001043    	str	x3, [x2, #32]
10003c70c: f9001441    	str	x1, [x2, #40]
10003c710: d2800001    	mov	x1, #0
10003c714: aa0103e0    	mov	x0, x1
10003c718: 910383ff    	add	sp, sp, #224
10003c71c: a8c153f3    	ldp	x19, x20, [sp], #16
10003c720: a8c15bf5    	ldp	x21, x22, [sp], #16
10003c724: a8c163f7    	ldp	x23, x24, [sp], #16
10003c728: f84107f9    	ldr	x25, [sp], #16
10003c72c: a8c17bfd    	ldp	x29, x30, [sp], #16
10003c730: d65f0fff    	retab
10003c734: aa0303e1    	mov	x1, x3
10003c738: aa1703e2    	mov	x2, x23
10003c73c: d1000673    	sub	x19, x19, #1
10003c740: 17ffff58    	b	0x10003c4a0 <_mech_compact_closed_v2+0x2a0>
10003c744: aa1903e0    	mov	x0, x25
10003c748: aa1803e1    	mov	x1, x24
10003c74c: 1400001a    	b	0x10003c7b4 <_mech_compact_closed_v2+0x5b4>
10003c750: aa1903e0    	mov	x0, x25
10003c754: aa1803e1    	mov	x1, x24
10003c758: aa1703e2    	mov	x2, x23
10003c75c: 14000016    	b	0x10003c7b4 <_mech_compact_closed_v2+0x5b4>
10003c760: aa1903e0    	mov	x0, x25
10003c764: aa1803e1    	mov	x1, x24
10003c768: aa1703e2    	mov	x2, x23
10003c76c: 14000012    	b	0x10003c7b4 <_mech_compact_closed_v2+0x5b4>
10003c770: aa1903e0    	mov	x0, x25
10003c774: aa1803e1    	mov	x1, x24
10003c778: aa1703e2    	mov	x2, x23
10003c77c: 1400000e    	b	0x10003c7b4 <_mech_compact_closed_v2+0x5b4>
10003c780: d28000a1    	mov	x1, #5
10003c784: f80603e1    	stur	x1, [sp, #96]
10003c788: 52926061    	mov	w1, #37635
10003c78c: 72a00021    	movk	w1, #1, lsl #16
10003c790: 14000004    	b	0x10003c7a0 <_mech_compact_closed_v2+0x5a0>
10003c794: d2800ca4    	mov	x4, #101
10003c798: f80603e4    	stur	x4, [sp, #96]
10003c79c: d2800021    	mov	x1, #1
10003c7a0: f84603e2    	ldur	x2, [sp, #96]
10003c7a4: 17ffffc0    	b	0x10003c6a4 <_mech_compact_closed_v2+0x4a4>
10003c7a8: aa0303e1    	mov	x1, x3
10003c7ac: b5fff8a1    	cbnz	x1, 0x10003c6c0 <_mech_compact_closed_v2+0x4c0>
10003c7b0: 17ffffc9    	b	0x10003c6d4 <_mech_compact_closed_v2+0x4d4>
10003c7b4: aa1903e0    	mov	x0, x25
10003c7b8: 97fff972    	bl	0x10003ad80 <_mech_compact_shadow_replay>
10003c7bc: 910383ff    	add	sp, sp, #224
10003c7c0: a8c153f3    	ldp	x19, x20, [sp], #16
10003c7c4: a8c15bf5    	ldp	x21, x22, [sp], #16
10003c7c8: a8c163f7    	ldp	x23, x24, [sp], #16
10003c7cc: f84107f9    	ldr	x25, [sp], #16
10003c7d0: a8c17bfd    	ldp	x29, x30, [sp], #16
10003c7d4: d65f0fff    	retab
10003c7d8: d28000a1    	mov	x1, #5
10003c7dc: 910383ff    	add	sp, sp, #224
10003c7e0: a8c153f3    	ldp	x19, x20, [sp], #16
10003c7e4: a8c15bf5    	ldp	x21, x22, [sp], #16
10003c7e8: a8c163f7    	ldp	x23, x24, [sp], #16
10003c7ec: f84107f9    	ldr	x25, [sp], #16
10003c7f0: a8c17bfd    	ldp	x29, x30, [sp], #16
10003c7f4: d65f0fff    	retab
		...
