
/private/tmp/mech-polybench-goal/signed-row-addresses/all-entry/mvt/original/worker:	file format mach-o arm64

Disassembly of section __TEXT,__text:

000000010003c180 <_mech_compact_borrowed_f64_inputs_v1>:
10003c180: d503237f    	pacibsp
10003c184: a9bf7bfd    	stp	x29, x30, [sp, #-16]!
10003c188: 910003fd    	mov	x29, sp
10003c18c: a9bf6bf9    	stp	x25, x26, [sp, #-16]!
10003c190: a9bf63f7    	stp	x23, x24, [sp, #-16]!
10003c194: a9bf5bf5    	stp	x21, x22, [sp, #-16]!
10003c198: a9bf53f3    	stp	x19, x20, [sp, #-16]!
10003c19c: 6dbf27e8    	stp	d8, d9, [sp, #-16]!
10003c1a0: d103c3ff    	sub	sp, sp, #240
10003c1a4: f9400035    	ldr	x21, [x1]
10003c1a8: f9400425    	ldr	x5, [x1, #8]
10003c1ac: f9400823    	ldr	x3, [x1, #16]
10003c1b0: f9400c24    	ldr	x4, [x1, #24]
10003c1b4: d280c806    	mov	x6, #1600
10003c1b8: ca0600a5    	eor	x5, x5, x6
10003c1bc: d2800506    	mov	x6, #40
10003c1c0: ca060063    	eor	x3, x3, x6
10003c1c4: ca060084    	eor	x4, x4, x6
10003c1c8: aa040063    	orr	x3, x3, x4
10003c1cc: aa0300a3    	orr	x3, x5, x3
10003c1d0: f100007f    	cmp	x3, #0
10003c1d4: 54006501    	b.ne	0x10003ce74 <_mech_compact_borrowed_f64_inputs_v1+0xcf4>
10003c1d8: aa0203f8    	mov	x24, x2
10003c1dc: aa0003f9    	mov	x25, x0
10003c1e0: 52800020    	mov	w0, #1
10003c1e4: 52928062    	mov	w2, #37891
10003c1e8: 72a00022    	movk	w2, #1, lsl #16
10003c1ec: 53001c00    	uxtb	w0, w0
10003c1f0: b4006540    	cbz	x0, 0x10003ce98 <_mech_compact_borrowed_f64_inputs_v1+0xd18>
10003c1f4: 52800020    	mov	w0, #1
10003c1f8: 52928062    	mov	w2, #37891
10003c1fc: 72a00022    	movk	w2, #1, lsl #16
10003c200: 53001c00    	uxtb	w0, w0
10003c204: b40064e0    	cbz	x0, 0x10003cea0 <_mech_compact_borrowed_f64_inputs_v1+0xd20>
10003c208: f9402037    	ldr	x23, [x1, #64]
10003c20c: f940242b    	ldr	x11, [x1, #72]
10003c210: f940282c    	ldr	x12, [x1, #80]
10003c214: f9402c2d    	ldr	x13, [x1, #88]
10003c218: f9401034    	ldr	x20, [x1, #32]
10003c21c: f9401428    	ldr	x8, [x1, #40]
10003c220: f9401829    	ldr	x9, [x1, #48]
10003c224: f9401c2a    	ldr	x10, [x1, #56]
10003c228: f9404036    	ldr	x22, [x1, #128]
10003c22c: f9404425    	ldr	x5, [x1, #136]
10003c230: f9404826    	ldr	x6, [x1, #144]
10003c234: f9404c27    	ldr	x7, [x1, #152]
10003c238: f9403033    	ldr	x19, [x1, #96]
10003c23c: f9403422    	ldr	x2, [x1, #104]
10003c240: f9403823    	ldr	x3, [x1, #112]
10003c244: f9403c24    	ldr	x4, [x1, #120]
10003c248: aa0103fa    	mov	x26, x1
10003c24c: d2800501    	mov	x1, #40
10003c250: ca01016b    	eor	x11, x11, x1
10003c254: ca01018c    	eor	x12, x12, x1
10003c258: d24001ad    	eor	x13, x13, #0x1
10003c25c: aa0d018c    	orr	x12, x12, x13
10003c260: aa0c016b    	orr	x11, x11, x12
10003c264: ca010108    	eor	x8, x8, x1
10003c268: ca010129    	eor	x9, x9, x1
10003c26c: d240014a    	eor	x10, x10, #0x1
10003c270: aa0a0129    	orr	x9, x9, x10
10003c274: aa090108    	orr	x8, x8, x9
10003c278: aa080168    	orr	x8, x11, x8
10003c27c: ca0100a5    	eor	x5, x5, x1
10003c280: ca0100c6    	eor	x6, x6, x1
10003c284: d24000e7    	eor	x7, x7, #0x1
10003c288: aa0700c6    	orr	x6, x6, x7
10003c28c: aa0600a5    	orr	x5, x5, x6
10003c290: aa050105    	orr	x5, x8, x5
10003c294: ca010042    	eor	x2, x2, x1
10003c298: ca010061    	eor	x1, x3, x1
10003c29c: d2400083    	eor	x3, x4, #0x1
10003c2a0: aa030021    	orr	x1, x1, x3
10003c2a4: aa010041    	orr	x1, x2, x1
10003c2a8: aa0100a1    	orr	x1, x5, x1
10003c2ac: 52928062    	mov	w2, #37891
10003c2b0: 72a00022    	movk	w2, #1, lsl #16
10003c2b4: f100003f    	cmp	x1, #0
10003c2b8: 54005f81    	b.ne	0x10003cea8 <_mech_compact_borrowed_f64_inputs_v1+0xd28>
10003c2bc: f98002a0    	prfm	pldl1keep, [x21]
10003c2c0: f98002e0    	prfm	pldl1keep, [x23]
10003c2c4: f98002c0    	prfm	pldl1keep, [x22]
10003c2c8: d2800502    	mov	x2, #40
10003c2cc: f0fffe27    	adrp	x7, 0x100003000 <_mech_compact_borrowed_f64_inputs_v1+0x68>
10003c2d0: 912f30e7    	add	x7, x7, #3020
10003c2d4: aa1903e0    	mov	x0, x25
10003c2d8: aa0203e1    	mov	x1, x2
10003c2dc: d63f00e0    	blr	x7
10003c2e0: 52928062    	mov	w2, #37891
10003c2e4: 72a00022    	movk	w2, #1, lsl #16
10003c2e8: f100001f    	cmp	x0, #0
10003c2ec: 54005e20    	b.eq	0x10003ceb0 <_mech_compact_borrowed_f64_inputs_v1+0xd30>
10003c2f0: aa1803e2    	mov	x2, x24
10003c2f4: f9400803    	ldr	x3, [x0, #16]
10003c2f8: f9402001    	ldr	x1, [x0, #64]
10003c2fc: 52800024    	mov	w4, #1
10003c300: 53001c84    	uxtb	w4, w4
10003c304: b5003c24    	cbnz	x4, 0x10003ca88 <_mech_compact_borrowed_f64_inputs_v1+0x908>
10003c308: 52800004    	mov	w4, #0
10003c30c: 53001c84    	uxtb	w4, w4
10003c310: b5002be4    	cbnz	x4, 0x10003c88c <_mech_compact_borrowed_f64_inputs_v1+0x70c>
10003c314: d28000a4    	mov	x4, #5
10003c318: b5000664    	cbnz	x4, 0x10003c3e4 <_mech_compact_borrowed_f64_inputs_v1+0x264>
10003c31c: 52800024    	mov	w4, #1
10003c320: 53001c84    	uxtb	w4, w4
10003c324: b50002e4    	cbnz	x4, 0x10003c380 <_mech_compact_borrowed_f64_inputs_v1+0x200>
10003c328: fd4002e0    	ldr	d0, [x23]
10003c32c: d2800504    	mov	x4, #40
10003c330: 0f000401    	movi.2s	v1, #0
10003c334: aa1603e5    	mov	x5, x22
10003c338: aa0303e6    	mov	x6, x3
10003c33c: aa1503e7    	mov	x7, x21
10003c340: fd4000a2    	ldr	d2, [x5]
10003c344: fd4000e3    	ldr	d3, [x7]
10003c348: 1e600864    	fmul	d4, d3, d0
10003c34c: 0f000405    	movi.2s	v5, #0
10003c350: 1e6428a4    	fadd	d4, d5, d4
10003c354: fd0000c4    	str	d4, [x6]
10003c358: d1000484    	sub	x4, x4, #1
10003c35c: 910500e7    	add	x7, x7, #320
10003c360: 910020c6    	add	x6, x6, #8
10003c364: 910020a5    	add	x5, x5, #8
10003c368: 1e620862    	fmul	d2, d3, d2
10003c36c: 1e622821    	fadd	d1, d1, d2
10003c370: b5fffe84    	cbnz	x4, 0x10003c340 <_mech_compact_borrowed_f64_inputs_v1+0x1c0>
10003c374: fd000021    	str	d1, [x1]
10003c378: d2800024    	mov	x4, #1
10003c37c: 14000092    	b	0x10003c5c4 <_mech_compact_borrowed_f64_inputs_v1+0x444>
10003c380: 3dc002e0    	ldr	q0, [x23]
10003c384: d2800504    	mov	x4, #40
10003c388: 4f00e402    	movi.16b	v2, #0
10003c38c: 0f000401    	movi.2s	v1, #0
10003c390: aa1603e5    	mov	x5, x22
10003c394: aa0303e6    	mov	x6, x3
10003c398: aa1503e7    	mov	x7, x21
10003c39c: fd4000a3    	ldr	d3, [x5]
10003c3a0: 3dc000e4    	ldr	q4, [x7]
10003c3a4: 6e60dc85    	fmul.2d	v5, v4, v0
10003c3a8: 1e652826    	fadd	d6, d1, d5
10003c3ac: 5e1804a5    	mov	d5, v5[1]
10003c3b0: 1e6528c5    	fadd	d5, d6, d5
10003c3b4: fd0000c5    	str	d5, [x6]
10003c3b8: d1000484    	sub	x4, x4, #1
10003c3bc: 910500e7    	add	x7, x7, #320
10003c3c0: 910020c6    	add	x6, x6, #8
10003c3c4: 910020a5    	add	x5, x5, #8
10003c3c8: 4e080463    	dup.2d	v3, v3[0]
10003c3cc: 6e63dc83    	fmul.2d	v3, v4, v3
10003c3d0: 4e63d442    	fadd.2d	v2, v2, v3
10003c3d4: b5fffe44    	cbnz	x4, 0x10003c39c <_mech_compact_borrowed_f64_inputs_v1+0x21c>
10003c3d8: 3d800022    	str	q2, [x1]
10003c3dc: d2800044    	mov	x4, #2
10003c3e0: 14000079    	b	0x10003c5c4 <_mech_compact_borrowed_f64_inputs_v1+0x444>
10003c3e4: 3dc002e4    	ldr	q4, [x23]
10003c3e8: 3dc006e3    	ldr	q3, [x23, #16]
10003c3ec: 3dc00ae2    	ldr	q2, [x23, #32]
10003c3f0: 3dc00ee1    	ldr	q1, [x23, #48]
10003c3f4: d2800286    	mov	x6, #20
10003c3f8: 4f00e400    	movi.16b	v0, #0
10003c3fc: b4000126    	cbz	x6, 0x10003c420 <_mech_compact_borrowed_f64_inputs_v1+0x2a0>
10003c400: aa0303e4    	mov	x4, x3
10003c404: aa1503e5    	mov	x5, x21
10003c408: aa1603e7    	mov	x7, x22
10003c40c: 4ea01c05    	mov.16b	v5, v0
10003c410: 4ea01c06    	mov.16b	v6, v0
10003c414: 4ea01c07    	mov.16b	v7, v0
10003c418: 4ea01c10    	mov.16b	v16, v0
10003c41c: 14000009    	b	0x10003c440 <_mech_compact_borrowed_f64_inputs_v1+0x2c0>
10003c420: aa0303e4    	mov	x4, x3
10003c424: aa1503e5    	mov	x5, x21
10003c428: aa1603e7    	mov	x7, x22
10003c42c: 4ea01c05    	mov.16b	v5, v0
10003c430: 4ea01c06    	mov.16b	v6, v0
10003c434: 4ea01c07    	mov.16b	v7, v0
10003c438: 4ea01c10    	mov.16b	v16, v0
10003c43c: 14000038    	b	0x10003c51c <_mech_compact_borrowed_f64_inputs_v1+0x39c>
10003c440: 3dc000f1    	ldr	q17, [x7]
10003c444: 3dc000b9    	ldr	q25, [x5]
10003c448: 3dc050b8    	ldr	q24, [x5, #320]
10003c44c: 3dc004b7    	ldr	q23, [x5, #16]
10003c450: 3dc054b6    	ldr	q22, [x5, #336]
10003c454: 3dc008b5    	ldr	q21, [x5, #32]
10003c458: 3dc058b4    	ldr	q20, [x5, #352]
10003c45c: 3dc00cb3    	ldr	q19, [x5, #48]
10003c460: 3dc05cb2    	ldr	q18, [x5, #368]
10003c464: 6e64df3a    	fmul.2d	v26, v25, v4
10003c468: 6e64df1b    	fmul.2d	v27, v24, v4
10003c46c: 4edb1b5c    	uzp1.2d	v28, v26, v27
10003c470: 4e7cd41c    	fadd.2d	v28, v0, v28
10003c474: 4edb5b5a    	uzp2.2d	v26, v26, v27
10003c478: 4e7ad79a    	fadd.2d	v26, v28, v26
10003c47c: 6e63defb    	fmul.2d	v27, v23, v3
10003c480: 6e63dedc    	fmul.2d	v28, v22, v3
10003c484: 4edc1b7d    	uzp1.2d	v29, v27, v28
10003c488: 4e7dd75a    	fadd.2d	v26, v26, v29
10003c48c: 4edc5b7b    	uzp2.2d	v27, v27, v28
10003c490: 4e7bd75a    	fadd.2d	v26, v26, v27
10003c494: 6e62debb    	fmul.2d	v27, v21, v2
10003c498: 6e62de9c    	fmul.2d	v28, v20, v2
10003c49c: 4edc1b7d    	uzp1.2d	v29, v27, v28
10003c4a0: 4e7dd75a    	fadd.2d	v26, v26, v29
10003c4a4: 4edc5b7b    	uzp2.2d	v27, v27, v28
10003c4a8: 4e7bd75a    	fadd.2d	v26, v26, v27
10003c4ac: 6e61de7b    	fmul.2d	v27, v19, v1
10003c4b0: 6e61de5c    	fmul.2d	v28, v18, v1
10003c4b4: 4edc1b7d    	uzp1.2d	v29, v27, v28
10003c4b8: 4e7dd75a    	fadd.2d	v26, v26, v29
10003c4bc: 4edc5b7b    	uzp2.2d	v27, v27, v28
10003c4c0: 4e7bd75a    	fadd.2d	v26, v26, v27
10003c4c4: 3d80009a    	str	q26, [x4]
10003c4c8: d10004c6    	sub	x6, x6, #1
10003c4cc: 910a00a5    	add	x5, x5, #640
10003c4d0: 91004084    	add	x4, x4, #16
10003c4d4: 910040e7    	add	x7, x7, #16
10003c4d8: 4fd19339    	fmul.2d	v25, v25, v17[0]
10003c4dc: 4e79d4a5    	fadd.2d	v5, v5, v25
10003c4e0: 4fd19b18    	fmul.2d	v24, v24, v17[1]
10003c4e4: 4e78d4a5    	fadd.2d	v5, v5, v24
10003c4e8: 4fd192f7    	fmul.2d	v23, v23, v17[0]
10003c4ec: 4e77d4c6    	fadd.2d	v6, v6, v23
10003c4f0: 4fd19ad6    	fmul.2d	v22, v22, v17[1]
10003c4f4: 4e76d4c6    	fadd.2d	v6, v6, v22
10003c4f8: 4fd192b5    	fmul.2d	v21, v21, v17[0]
10003c4fc: 4e75d4e7    	fadd.2d	v7, v7, v21
10003c500: 4fd19a94    	fmul.2d	v20, v20, v17[1]
10003c504: 4e74d4e7    	fadd.2d	v7, v7, v20
10003c508: 4fd19273    	fmul.2d	v19, v19, v17[0]
10003c50c: 4e73d610    	fadd.2d	v16, v16, v19
10003c510: 4fd19a51    	fmul.2d	v17, v18, v17[1]
10003c514: 4e71d610    	fadd.2d	v16, v16, v17
10003c518: b5fff946    	cbnz	x6, 0x10003c440 <_mech_compact_borrowed_f64_inputs_v1+0x2c0>
10003c51c: d2800006    	mov	x6, #0
10003c520: b4000426    	cbz	x6, 0x10003c5a4 <_mech_compact_borrowed_f64_inputs_v1+0x424>
10003c524: fd4000f4    	ldr	d20, [x7]
10003c528: 3dc000b5    	ldr	q21, [x5]
10003c52c: 3dc004b3    	ldr	q19, [x5, #16]
10003c530: 3dc008b2    	ldr	q18, [x5, #32]
10003c534: 3dc00cb1    	ldr	q17, [x5, #48]
10003c538: 0f000416    	movi.2s	v22, #0
10003c53c: 6e64dea4    	fmul.2d	v4, v21, v4
10003c540: 1e642ad6    	fadd	d22, d22, d4
10003c544: 5e180484    	mov	d4, v4[1]
10003c548: 1e642ac4    	fadd	d4, d22, d4
10003c54c: 6e63de63    	fmul.2d	v3, v19, v3
10003c550: 1e632884    	fadd	d4, d4, d3
10003c554: 5e180463    	mov	d3, v3[1]
10003c558: 1e632883    	fadd	d3, d4, d3
10003c55c: 6e62de42    	fmul.2d	v2, v18, v2
10003c560: 1e622863    	fadd	d3, d3, d2
10003c564: 5e180442    	mov	d2, v2[1]
10003c568: 1e622862    	fadd	d2, d3, d2
10003c56c: 6e61de23    	fmul.2d	v3, v17, v1
10003c570: 1e632842    	fadd	d2, d2, d3
10003c574: 5e180463    	mov	d3, v3[1]
10003c578: 1e632842    	fadd	d2, d2, d3
10003c57c: fd000082    	str	d2, [x4]
10003c580: 4e080683    	dup.2d	v3, v20[0]
10003c584: 6e63dea4    	fmul.2d	v4, v21, v3
10003c588: 4e64d4a5    	fadd.2d	v5, v5, v4
10003c58c: 6e63de64    	fmul.2d	v4, v19, v3
10003c590: 4e64d4c6    	fadd.2d	v6, v6, v4
10003c594: 6e63de44    	fmul.2d	v4, v18, v3
10003c598: 4e64d4e7    	fadd.2d	v7, v7, v4
10003c59c: 6e63de23    	fmul.2d	v3, v17, v3
10003c5a0: 4e63d610    	fadd.2d	v16, v16, v3
10003c5a4: 3d800025    	str	q5, [x1]
10003c5a8: 3d800426    	str	q6, [x1, #16]
10003c5ac: 3d800827    	str	q7, [x1, #32]
10003c5b0: 3d800c30    	str	q16, [x1, #48]
10003c5b4: d2800004    	mov	x4, #0
10003c5b8: f100109f    	cmp	x4, #4
10003c5bc: 54000703    	b.lo	0x10003c69c <_mech_compact_borrowed_f64_inputs_v1+0x51c>
10003c5c0: d2800504    	mov	x4, #40
10003c5c4: d2800005    	mov	x5, #0
10003c5c8: d280050c    	mov	x12, #40
10003c5cc: cb04018c    	sub	x12, x12, x4
10003c5d0: d341fd8d    	lsr	x13, x12, #1
10003c5d4: eb0d00bf    	cmp	x5, x13
10003c5d8: 540002c3    	b.lo	0x10003c630 <_mech_compact_borrowed_f64_inputs_v1+0x4b0>
10003c5dc: 360030cc    	tbz	w12, #0, 0x10003cbf4 <_mech_compact_borrowed_f64_inputs_v1+0xa74>
10003c5e0: fd409ef1    	ldr	d17, [x23, #312]
10003c5e4: 9104e2a4    	add	x4, x21, #312
10003c5e8: d2800505    	mov	x5, #40
10003c5ec: 0f000400    	movi.2s	v0, #0
10003c5f0: aa0303e6    	mov	x6, x3
10003c5f4: fd4002d2    	ldr	d18, [x22]
10003c5f8: fd4000d4    	ldr	d20, [x6]
10003c5fc: fd400093    	ldr	d19, [x4]
10003c600: 1e710a75    	fmul	d21, d19, d17
10003c604: 1e752a94    	fadd	d20, d20, d21
10003c608: fd0000d4    	str	d20, [x6]
10003c60c: d10004a5    	sub	x5, x5, #1
10003c610: 91050084    	add	x4, x4, #320
10003c614: 910020c6    	add	x6, x6, #8
10003c618: 910022d6    	add	x22, x22, #8
10003c61c: 1e720a73    	fmul	d19, d19, d18
10003c620: 1e732800    	fadd	d0, d0, d19
10003c624: b5fffe85    	cbnz	x5, 0x10003c5f4 <_mech_compact_borrowed_f64_inputs_v1+0x474>
10003c628: fd009c20    	str	d0, [x1, #312]
10003c62c: 14000172    	b	0x10003cbf4 <_mech_compact_borrowed_f64_inputs_v1+0xa74>
10003c630: 8b050487    	add	x7, x4, x5, lsl #1
10003c634: d37df0e6    	lsl	x6, x7, #3
10003c638: 3ce66af8    	ldr	q24, [x23, x6]
10003c63c: 8b070ea7    	add	x7, x21, x7, lsl #3
10003c640: d2800508    	mov	x8, #40
10003c644: 4f00e400    	movi.16b	v0, #0
10003c648: aa1603e9    	mov	x9, x22
10003c64c: aa0303ea    	mov	x10, x3
10003c650: fd400139    	ldr	d25, [x9]
10003c654: fd40015b    	ldr	d27, [x10]
10003c658: 3dc000fa    	ldr	q26, [x7]
10003c65c: 6e78df5c    	fmul.2d	v28, v26, v24
10003c660: 1e7c2b7b    	fadd	d27, d27, d28
10003c664: 5e18079c    	mov	d28, v28[1]
10003c668: 1e7c2b7b    	fadd	d27, d27, d28
10003c66c: fd00015b    	str	d27, [x10]
10003c670: d1000508    	sub	x8, x8, #1
10003c674: 910500e7    	add	x7, x7, #320
10003c678: 9100214a    	add	x10, x10, #8
10003c67c: 91002129    	add	x9, x9, #8
10003c680: 4e08073b    	dup.2d	v27, v25[0]
10003c684: 6e7bdf5a    	fmul.2d	v26, v26, v27
10003c688: 4e7ad400    	fadd.2d	v0, v0, v26
10003c68c: b5fffe28    	cbnz	x8, 0x10003c650 <_mech_compact_borrowed_f64_inputs_v1+0x4d0>
10003c690: 3ca66820    	str	q0, [x1, x6]
10003c694: 910004a5    	add	x5, x5, #1
10003c698: 17ffffcf    	b	0x10003c5d4 <_mech_compact_borrowed_f64_inputs_v1+0x454>
10003c69c: 91000484    	add	x4, x4, #1
10003c6a0: d37ae485    	lsl	x5, x4, #6
10003c6a4: 3ce56afe    	ldr	q30, [x23, x5]
10003c6a8: 910042e6    	add	x6, x23, #16
10003c6ac: 3ce568c2    	ldr	q2, [x6, x5]
10003c6b0: 910082e6    	add	x6, x23, #32
10003c6b4: 3ce568c1    	ldr	q1, [x6, x5]
10003c6b8: 9100c2e6    	add	x6, x23, #48
10003c6bc: 3ce568df    	ldr	q31, [x6, x5]
10003c6c0: d2800288    	mov	x8, #20
10003c6c4: 8b041aa7    	add	x7, x21, x4, lsl #6
10003c6c8: b4000108    	cbz	x8, 0x10003c6e8 <_mech_compact_borrowed_f64_inputs_v1+0x568>
10003c6cc: aa0303e6    	mov	x6, x3
10003c6d0: aa1603e9    	mov	x9, x22
10003c6d4: 4ea01c10    	mov.16b	v16, v0
10003c6d8: 4ea01c11    	mov.16b	v17, v0
10003c6dc: 4ea01c12    	mov.16b	v18, v0
10003c6e0: 4ea01c13    	mov.16b	v19, v0
10003c6e4: 14000008    	b	0x10003c704 <_mech_compact_borrowed_f64_inputs_v1+0x584>
10003c6e8: aa0303e6    	mov	x6, x3
10003c6ec: aa1603e9    	mov	x9, x22
10003c6f0: 4ea01c10    	mov.16b	v16, v0
10003c6f4: 4ea01c11    	mov.16b	v17, v0
10003c6f8: 4ea01c12    	mov.16b	v18, v0
10003c6fc: 4ea01c13    	mov.16b	v19, v0
10003c700: 14000039    	b	0x10003c7e4 <_mech_compact_borrowed_f64_inputs_v1+0x664>
10003c704: 3dc00123    	ldr	q3, [x9]
10003c708: 3dc000d8    	ldr	q24, [x6]
10003c70c: 3dc000f7    	ldr	q23, [x7]
10003c710: 3dc050f6    	ldr	q22, [x7, #320]
10003c714: 3dc004f5    	ldr	q21, [x7, #16]
10003c718: 3dc054f4    	ldr	q20, [x7, #336]
10003c71c: 3dc008e7    	ldr	q7, [x7, #32]
10003c720: 3dc058e6    	ldr	q6, [x7, #352]
10003c724: 3dc00ce5    	ldr	q5, [x7, #48]
10003c728: 3dc05ce4    	ldr	q4, [x7, #368]
10003c72c: 6e7edef9    	fmul.2d	v25, v23, v30
10003c730: 6e7ededa    	fmul.2d	v26, v22, v30
10003c734: 4eda1b3b    	uzp1.2d	v27, v25, v26
10003c738: 4e7bd718    	fadd.2d	v24, v24, v27
10003c73c: 4eda5b39    	uzp2.2d	v25, v25, v26
10003c740: 4e79d718    	fadd.2d	v24, v24, v25
10003c744: 6e62deb9    	fmul.2d	v25, v21, v2
10003c748: 6e62de9a    	fmul.2d	v26, v20, v2
10003c74c: 4eda1b3b    	uzp1.2d	v27, v25, v26
10003c750: 4e7bd718    	fadd.2d	v24, v24, v27
10003c754: 4eda5b39    	uzp2.2d	v25, v25, v26
10003c758: 4e79d718    	fadd.2d	v24, v24, v25
10003c75c: 6e61dcf9    	fmul.2d	v25, v7, v1
10003c760: 6e61dcda    	fmul.2d	v26, v6, v1
10003c764: 4eda1b3b    	uzp1.2d	v27, v25, v26
10003c768: 4e7bd718    	fadd.2d	v24, v24, v27
10003c76c: 4eda5b39    	uzp2.2d	v25, v25, v26
10003c770: 4e79d718    	fadd.2d	v24, v24, v25
10003c774: 6e7fdcb9    	fmul.2d	v25, v5, v31
10003c778: 6e7fdc9a    	fmul.2d	v26, v4, v31
10003c77c: 4eda1b3b    	uzp1.2d	v27, v25, v26
10003c780: 4e7bd718    	fadd.2d	v24, v24, v27
10003c784: 4eda5b39    	uzp2.2d	v25, v25, v26
10003c788: 4e79d718    	fadd.2d	v24, v24, v25
10003c78c: 3d8000d8    	str	q24, [x6]
10003c790: d1000508    	sub	x8, x8, #1
10003c794: 910a00e7    	add	x7, x7, #640
10003c798: 910040c6    	add	x6, x6, #16
10003c79c: 91004129    	add	x9, x9, #16
10003c7a0: 4fc392f7    	fmul.2d	v23, v23, v3[0]
10003c7a4: 4e77d673    	fadd.2d	v19, v19, v23
10003c7a8: 4fc39ad6    	fmul.2d	v22, v22, v3[1]
10003c7ac: 4e76d673    	fadd.2d	v19, v19, v22
10003c7b0: 4fc392b5    	fmul.2d	v21, v21, v3[0]
10003c7b4: 4e75d652    	fadd.2d	v18, v18, v21
10003c7b8: 4fc39a94    	fmul.2d	v20, v20, v3[1]
10003c7bc: 4e74d652    	fadd.2d	v18, v18, v20
10003c7c0: 4fc390e7    	fmul.2d	v7, v7, v3[0]
10003c7c4: 4e67d627    	fadd.2d	v7, v17, v7
10003c7c8: 4fc398c6    	fmul.2d	v6, v6, v3[1]
10003c7cc: 4e66d4f1    	fadd.2d	v17, v7, v6
10003c7d0: 4fc390a5    	fmul.2d	v5, v5, v3[0]
10003c7d4: 4e65d605    	fadd.2d	v5, v16, v5
10003c7d8: 4fc39883    	fmul.2d	v3, v4, v3[1]
10003c7dc: 4e63d4b0    	fadd.2d	v16, v5, v3
10003c7e0: b5fff928    	cbnz	x8, 0x10003c704 <_mech_compact_borrowed_f64_inputs_v1+0x584>
10003c7e4: d2800008    	mov	x8, #0
10003c7e8: b4000428    	cbz	x8, 0x10003c86c <_mech_compact_borrowed_f64_inputs_v1+0x6ec>
10003c7ec: fd400125    	ldr	d5, [x9]
10003c7f0: fd4000d4    	ldr	d20, [x6]
10003c7f4: 3dc000e7    	ldr	q7, [x7]
10003c7f8: 3dc004e6    	ldr	q6, [x7, #16]
10003c7fc: 3dc008e4    	ldr	q4, [x7, #32]
10003c800: 3dc00ce3    	ldr	q3, [x7, #48]
10003c804: 6e7edcf5    	fmul.2d	v21, v7, v30
10003c808: 1e752a94    	fadd	d20, d20, d21
10003c80c: 5e1806b5    	mov	d21, v21[1]
10003c810: 1e752a94    	fadd	d20, d20, d21
10003c814: 6e62dcc2    	fmul.2d	v2, v6, v2
10003c818: 1e622a94    	fadd	d20, d20, d2
10003c81c: 5e180442    	mov	d2, v2[1]
10003c820: 1e622a82    	fadd	d2, d20, d2
10003c824: 6e61dc81    	fmul.2d	v1, v4, v1
10003c828: 1e612842    	fadd	d2, d2, d1
10003c82c: 5e180421    	mov	d1, v1[1]
10003c830: 1e612841    	fadd	d1, d2, d1
10003c834: 6e7fdc62    	fmul.2d	v2, v3, v31
10003c838: 1e622821    	fadd	d1, d1, d2
10003c83c: 5e180442    	mov	d2, v2[1]
10003c840: 1e622821    	fadd	d1, d1, d2
10003c844: fd0000c1    	str	d1, [x6]
10003c848: 4e0804a1    	dup.2d	v1, v5[0]
10003c84c: 6e61dce2    	fmul.2d	v2, v7, v1
10003c850: 4e62d673    	fadd.2d	v19, v19, v2
10003c854: 6e61dcc2    	fmul.2d	v2, v6, v1
10003c858: 4e62d652    	fadd.2d	v18, v18, v2
10003c85c: 6e61dc82    	fmul.2d	v2, v4, v1
10003c860: 4e62d631    	fadd.2d	v17, v17, v2
10003c864: 6e61dc61    	fmul.2d	v1, v3, v1
10003c868: 4e61d610    	fadd.2d	v16, v16, v1
10003c86c: 3ca56833    	str	q19, [x1, x5]
10003c870: 91004026    	add	x6, x1, #16
10003c874: 3ca568d2    	str	q18, [x6, x5]
10003c878: 91008026    	add	x6, x1, #32
10003c87c: 3ca568d1    	str	q17, [x6, x5]
10003c880: 9100c026    	add	x6, x1, #48
10003c884: 3ca568d0    	str	q16, [x6, x5]
10003c888: 17ffff4c    	b	0x10003c5b8 <_mech_compact_borrowed_f64_inputs_v1+0x438>
10003c88c: 3dc002c1    	ldr	q1, [x22]
10003c890: 3dc006c2    	ldr	q2, [x22, #16]
10003c894: 3dc00ac3    	ldr	q3, [x22, #32]
10003c898: d2800284    	mov	x4, #20
10003c89c: 4f00e400    	movi.16b	v0, #0
10003c8a0: aa1503e6    	mov	x6, x21
10003c8a4: aa1703e7    	mov	x7, x23
10003c8a8: aa0103e8    	mov	x8, x1
10003c8ac: aa0403e9    	mov	x9, x4
10003c8b0: 4ea01c10    	mov.16b	v16, v0
10003c8b4: 4ea01c11    	mov.16b	v17, v0
10003c8b8: 4ea01c12    	mov.16b	v18, v0
10003c8bc: 3dc000e4    	ldr	q4, [x7]
10003c8c0: 3dc000d4    	ldr	q20, [x6]
10003c8c4: 3dc050d5    	ldr	q21, [x6, #320]
10003c8c8: 3dc0a0c7    	ldr	q7, [x6, #640]
10003c8cc: 3dc0f0d3    	ldr	q19, [x6, #960]
10003c8d0: 3dc140c5    	ldr	q5, [x6, #1280]
10003c8d4: 3dc190c6    	ldr	q6, [x6, #1600]
10003c8d8: 4fc19296    	fmul.2d	v22, v20, v1[0]
10003c8dc: 4e76d416    	fadd.2d	v22, v0, v22
10003c8e0: 4fc19ab7    	fmul.2d	v23, v21, v1[1]
10003c8e4: 4e77d6d6    	fadd.2d	v22, v22, v23
10003c8e8: 4fc290f7    	fmul.2d	v23, v7, v2[0]
10003c8ec: 4e77d6d6    	fadd.2d	v22, v22, v23
10003c8f0: 4fc29a77    	fmul.2d	v23, v19, v2[1]
10003c8f4: 4e77d6d6    	fadd.2d	v22, v22, v23
10003c8f8: 4fc390b7    	fmul.2d	v23, v5, v3[0]
10003c8fc: 4e77d6d6    	fadd.2d	v22, v22, v23
10003c900: 4fc398d7    	fmul.2d	v23, v6, v3[1]
10003c904: 4e77d6d6    	fadd.2d	v22, v22, v23
10003c908: 3d800116    	str	q22, [x8]
10003c90c: d1000529    	sub	x9, x9, #1
10003c910: 910040c6    	add	x6, x6, #16
10003c914: 910040e7    	add	x7, x7, #16
10003c918: 91004108    	add	x8, x8, #16
10003c91c: 6e64de94    	fmul.2d	v20, v20, v4
10003c920: 6e64deb5    	fmul.2d	v21, v21, v4
10003c924: 4ed51a96    	uzp1.2d	v22, v20, v21
10003c928: 4e76d652    	fadd.2d	v18, v18, v22
10003c92c: 4ed55a94    	uzp2.2d	v20, v20, v21
10003c930: 4e74d652    	fadd.2d	v18, v18, v20
10003c934: 6e64dce7    	fmul.2d	v7, v7, v4
10003c938: 6e64de73    	fmul.2d	v19, v19, v4
10003c93c: 4ed318f4    	uzp1.2d	v20, v7, v19
10003c940: 4e74d631    	fadd.2d	v17, v17, v20
10003c944: 4ed358e7    	uzp2.2d	v7, v7, v19
10003c948: 4e67d631    	fadd.2d	v17, v17, v7
10003c94c: 6e64dca5    	fmul.2d	v5, v5, v4
10003c950: 6e64dcc4    	fmul.2d	v4, v6, v4
10003c954: 4ec418a6    	uzp1.2d	v6, v5, v4
10003c958: 4e66d606    	fadd.2d	v6, v16, v6
10003c95c: 4ec458a4    	uzp2.2d	v4, v5, v4
10003c960: 4e64d4d0    	fadd.2d	v16, v6, v4
10003c964: b5fffac9    	cbnz	x9, 0x10003c8bc <_mech_compact_borrowed_f64_inputs_v1+0x73c>
10003c968: 3d800072    	str	q18, [x3]
10003c96c: 3d800471    	str	q17, [x3, #16]
10003c970: 3d800870    	str	q16, [x3, #32]
10003c974: d2800005    	mov	x5, #0
10003c978: f10014bf    	cmp	x5, #5
10003c97c: 540013c2    	b.hs	0x10003cbf4 <_mech_compact_borrowed_f64_inputs_v1+0xa74>
10003c980: 910004a5    	add	x5, x5, #1
10003c984: d2800606    	mov	x6, #48
10003c988: 9b067ca6    	mul	x6, x5, x6
10003c98c: 3ce66ac1    	ldr	q1, [x22, x6]
10003c990: 910042c7    	add	x7, x22, #16
10003c994: 3ce668e2    	ldr	q2, [x7, x6]
10003c998: 910082c7    	add	x7, x22, #32
10003c99c: 3ce668e3    	ldr	q3, [x7, x6]
10003c9a0: d280f007    	mov	x7, #1920
10003c9a4: 9b0754ac    	madd	x12, x5, x7, x21
10003c9a8: aa0403e7    	mov	x7, x4
10003c9ac: aa0103e8    	mov	x8, x1
10003c9b0: aa1703ef    	mov	x15, x23
10003c9b4: 4ea01c12    	mov.16b	v18, v0
10003c9b8: 4ea01c13    	mov.16b	v19, v0
10003c9bc: 4ea01c14    	mov.16b	v20, v0
10003c9c0: 3dc001e4    	ldr	q4, [x15]
10003c9c4: 3dc00116    	ldr	q22, [x8]
10003c9c8: 3dc00191    	ldr	q17, [x12]
10003c9cc: 3dc05195    	ldr	q21, [x12, #320]
10003c9d0: 3dc0a187    	ldr	q7, [x12, #640]
10003c9d4: 3dc0f190    	ldr	q16, [x12, #960]
10003c9d8: 3dc14185    	ldr	q5, [x12, #1280]
10003c9dc: 3dc19186    	ldr	q6, [x12, #1600]
10003c9e0: 4fc19237    	fmul.2d	v23, v17, v1[0]
10003c9e4: 4e77d6d6    	fadd.2d	v22, v22, v23
10003c9e8: 4fc19ab7    	fmul.2d	v23, v21, v1[1]
10003c9ec: 4e77d6d6    	fadd.2d	v22, v22, v23
10003c9f0: 4fc290f7    	fmul.2d	v23, v7, v2[0]
10003c9f4: 4e77d6d6    	fadd.2d	v22, v22, v23
10003c9f8: 4fc29a17    	fmul.2d	v23, v16, v2[1]
10003c9fc: 4e77d6d6    	fadd.2d	v22, v22, v23
10003ca00: 4fc390b7    	fmul.2d	v23, v5, v3[0]
10003ca04: 4e77d6d6    	fadd.2d	v22, v22, v23
10003ca08: 4fc398d7    	fmul.2d	v23, v6, v3[1]
10003ca0c: 4e77d6d6    	fadd.2d	v22, v22, v23
10003ca10: 3d800116    	str	q22, [x8]
10003ca14: d10004e7    	sub	x7, x7, #1
10003ca18: 9100418c    	add	x12, x12, #16
10003ca1c: 910041ef    	add	x15, x15, #16
10003ca20: 91004108    	add	x8, x8, #16
10003ca24: 6e64de31    	fmul.2d	v17, v17, v4
10003ca28: 6e64deb5    	fmul.2d	v21, v21, v4
10003ca2c: 4ed51a36    	uzp1.2d	v22, v17, v21
10003ca30: 4e76d652    	fadd.2d	v18, v18, v22
10003ca34: 4ed55a31    	uzp2.2d	v17, v17, v21
10003ca38: 4e71d652    	fadd.2d	v18, v18, v17
10003ca3c: 6e64dce7    	fmul.2d	v7, v7, v4
10003ca40: 6e64de10    	fmul.2d	v16, v16, v4
10003ca44: 4ed018f1    	uzp1.2d	v17, v7, v16
10003ca48: 4e71d671    	fadd.2d	v17, v19, v17
10003ca4c: 4ed058e7    	uzp2.2d	v7, v7, v16
10003ca50: 4e67d633    	fadd.2d	v19, v17, v7
10003ca54: 6e64dca5    	fmul.2d	v5, v5, v4
10003ca58: 6e64dcc4    	fmul.2d	v4, v6, v4
10003ca5c: 4ec418a6    	uzp1.2d	v6, v5, v4
10003ca60: 4e66d686    	fadd.2d	v6, v20, v6
10003ca64: 4ec458a4    	uzp2.2d	v4, v5, v4
10003ca68: 4e64d4d4    	fadd.2d	v20, v6, v4
10003ca6c: b5fffaa7    	cbnz	x7, 0x10003c9c0 <_mech_compact_borrowed_f64_inputs_v1+0x840>
10003ca70: 3ca66872    	str	q18, [x3, x6]
10003ca74: 91004067    	add	x7, x3, #16
10003ca78: 3ca668f3    	str	q19, [x7, x6]
10003ca7c: 91008067    	add	x7, x3, #32
10003ca80: 3ca668f4    	str	q20, [x7, x6]
10003ca84: 17ffffbd    	b	0x10003c978 <_mech_compact_borrowed_f64_inputs_v1+0x7f8>
10003ca88: 3dc002e3    	ldr	q3, [x23]
10003ca8c: 3dc006e4    	ldr	q4, [x23, #16]
10003ca90: 3dc00ae5    	ldr	q5, [x23, #32]
10003ca94: 3dc00ee6    	ldr	q6, [x23, #48]
10003ca98: 3dc012e7    	ldr	q7, [x23, #64]
10003ca9c: d2800284    	mov	x4, #20
10003caa0: 4f00e402    	movi.16b	v2, #0
10003caa4: aa0403e5    	mov	x5, x4
10003caa8: aa1603e6    	mov	x6, x22
10003caac: aa0303e7    	mov	x7, x3
10003cab0: aa1503e8    	mov	x8, x21
10003cab4: 4ea21c40    	mov.16b	v0, v2
10003cab8: 4ea21c41    	mov.16b	v1, v2
10003cabc: 4ea21c50    	mov.16b	v16, v2
10003cac0: 4ea21c51    	mov.16b	v17, v2
10003cac4: 4ea21c52    	mov.16b	v18, v2
10003cac8: 3dc000d3    	ldr	q19, [x6]
10003cacc: 3dc0011d    	ldr	q29, [x8]
10003cad0: 3dc0511c    	ldr	q28, [x8, #320]
10003cad4: 3dc0051b    	ldr	q27, [x8, #16]
10003cad8: 3dc0551a    	ldr	q26, [x8, #336]
10003cadc: 3dc00919    	ldr	q25, [x8, #32]
10003cae0: 3dc05918    	ldr	q24, [x8, #352]
10003cae4: 3dc00d17    	ldr	q23, [x8, #48]
10003cae8: 3dc05d16    	ldr	q22, [x8, #368]
10003caec: 3dc01115    	ldr	q21, [x8, #64]
10003caf0: 3dc06114    	ldr	q20, [x8, #384]
10003caf4: 6e63dfbe    	fmul.2d	v30, v29, v3
10003caf8: 6e63df9f    	fmul.2d	v31, v28, v3
10003cafc: 4edf1bc8    	uzp1.2d	v8, v30, v31
10003cb00: 4e68d448    	fadd.2d	v8, v2, v8
10003cb04: 4edf5bde    	uzp2.2d	v30, v30, v31
10003cb08: 4e7ed51e    	fadd.2d	v30, v8, v30
10003cb0c: 6e64df7f    	fmul.2d	v31, v27, v4
10003cb10: 6e64df48    	fmul.2d	v8, v26, v4
10003cb14: 4ec81be9    	uzp1.2d	v9, v31, v8
10003cb18: 4e69d7de    	fadd.2d	v30, v30, v9
10003cb1c: 4ec85bff    	uzp2.2d	v31, v31, v8
10003cb20: 4e7fd7de    	fadd.2d	v30, v30, v31
10003cb24: 6e65df3f    	fmul.2d	v31, v25, v5
10003cb28: 6e65df08    	fmul.2d	v8, v24, v5
10003cb2c: 4ec81be9    	uzp1.2d	v9, v31, v8
10003cb30: 4e69d7de    	fadd.2d	v30, v30, v9
10003cb34: 4ec85bff    	uzp2.2d	v31, v31, v8
10003cb38: 4e7fd7de    	fadd.2d	v30, v30, v31
10003cb3c: 6e66deff    	fmul.2d	v31, v23, v6
10003cb40: 6e66dec8    	fmul.2d	v8, v22, v6
10003cb44: 4ec81be9    	uzp1.2d	v9, v31, v8
10003cb48: 4e69d7de    	fadd.2d	v30, v30, v9
10003cb4c: 4ec85bff    	uzp2.2d	v31, v31, v8
10003cb50: 4e7fd7de    	fadd.2d	v30, v30, v31
10003cb54: 6e67debf    	fmul.2d	v31, v21, v7
10003cb58: 6e67de88    	fmul.2d	v8, v20, v7
10003cb5c: 4ec81be9    	uzp1.2d	v9, v31, v8
10003cb60: 4e69d7de    	fadd.2d	v30, v30, v9
10003cb64: 4ec85bff    	uzp2.2d	v31, v31, v8
10003cb68: 4e7fd7de    	fadd.2d	v30, v30, v31
10003cb6c: 3d8000fe    	str	q30, [x7]
10003cb70: d10004a5    	sub	x5, x5, #1
10003cb74: 910a0108    	add	x8, x8, #640
10003cb78: 910040e7    	add	x7, x7, #16
10003cb7c: 910040c6    	add	x6, x6, #16
10003cb80: 4fd393bd    	fmul.2d	v29, v29, v19[0]
10003cb84: 4e7dd652    	fadd.2d	v18, v18, v29
10003cb88: 4fd39b9c    	fmul.2d	v28, v28, v19[1]
10003cb8c: 4e7cd652    	fadd.2d	v18, v18, v28
10003cb90: 4fd3937b    	fmul.2d	v27, v27, v19[0]
10003cb94: 4e7bd631    	fadd.2d	v17, v17, v27
10003cb98: 4fd39b5a    	fmul.2d	v26, v26, v19[1]
10003cb9c: 4e7ad631    	fadd.2d	v17, v17, v26
10003cba0: 4fd39339    	fmul.2d	v25, v25, v19[0]
10003cba4: 4e79d610    	fadd.2d	v16, v16, v25
10003cba8: 4fd39b18    	fmul.2d	v24, v24, v19[1]
10003cbac: 4e78d610    	fadd.2d	v16, v16, v24
10003cbb0: 4fd392f7    	fmul.2d	v23, v23, v19[0]
10003cbb4: 4e77d437    	fadd.2d	v23, v1, v23
10003cbb8: 4fd39ad6    	fmul.2d	v22, v22, v19[1]
10003cbbc: 4e76d6e1    	fadd.2d	v1, v23, v22
10003cbc0: 4fd392b5    	fmul.2d	v21, v21, v19[0]
10003cbc4: 4e75d415    	fadd.2d	v21, v0, v21
10003cbc8: 4fd39a93    	fmul.2d	v19, v20, v19[1]
10003cbcc: 4e73d6a0    	fadd.2d	v0, v21, v19
10003cbd0: b5fff7c5    	cbnz	x5, 0x10003cac8 <_mech_compact_borrowed_f64_inputs_v1+0x948>
10003cbd4: 3d800032    	str	q18, [x1]
10003cbd8: 3d800431    	str	q17, [x1, #16]
10003cbdc: 3d800830    	str	q16, [x1, #32]
10003cbe0: 3d800c21    	str	q1, [x1, #48]
10003cbe4: 3d801020    	str	q0, [x1, #64]
10003cbe8: d2800005    	mov	x5, #0
10003cbec: f1000cbf    	cmp	x5, #3
10003cbf0: 540007c3    	b.lo	0x10003cce8 <_mech_compact_borrowed_f64_inputs_v1+0xb68>
10003cbf4: d2800004    	mov	x4, #0
10003cbf8: d2800505    	mov	x5, #40
10003cbfc: cb0400a5    	sub	x5, x5, x4
10003cc00: f10008bf    	cmp	x5, #2
10003cc04: 54000642    	b.hs	0x10003cccc <_mech_compact_borrowed_f64_inputs_v1+0xb4c>
10003cc08: f100a09f    	cmp	x4, #40
10003cc0c: 540000a2    	b.hs	0x10003cc20 <_mech_compact_borrowed_f64_inputs_v1+0xaa0>
10003cc10: fc647a95    	ldr	d21, [x20, x4, lsl #3]
10003cc14: fc647876    	ldr	d22, [x3, x4, lsl #3]
10003cc18: 1e762ab5    	fadd	d21, d21, d22
10003cc1c: fc247875    	str	d21, [x3, x4, lsl #3]
10003cc20: d2800004    	mov	x4, #0
10003cc24: d2800505    	mov	x5, #40
10003cc28: cb0400a5    	sub	x5, x5, x4
10003cc2c: f10008bf    	cmp	x5, #2
10003cc30: 54000402    	b.hs	0x10003ccb0 <_mech_compact_borrowed_f64_inputs_v1+0xb30>
10003cc34: f100a09f    	cmp	x4, #40
10003cc38: 540000a2    	b.hs	0x10003cc4c <_mech_compact_borrowed_f64_inputs_v1+0xacc>
10003cc3c: fc647a7d    	ldr	d29, [x19, x4, lsl #3]
10003cc40: fc64783e    	ldr	d30, [x1, x4, lsl #3]
10003cc44: 1e7e2bbd    	fadd	d29, d29, d30
10003cc48: fc24783d    	str	d29, [x1, x4, lsl #3]
10003cc4c: f9000043    	str	x3, [x2]
10003cc50: d2800503    	mov	x3, #40
10003cc54: f9000443    	str	x3, [x2, #8]
10003cc58: f9000843    	str	x3, [x2, #16]
10003cc5c: f9000c43    	str	x3, [x2, #24]
10003cc60: d2800024    	mov	x4, #1
10003cc64: f9001044    	str	x4, [x2, #32]
10003cc68: f9001440    	str	x0, [x2, #40]
10003cc6c: f9001841    	str	x1, [x2, #48]
10003cc70: f9001c43    	str	x3, [x2, #56]
10003cc74: f9002043    	str	x3, [x2, #64]
10003cc78: f9002443    	str	x3, [x2, #72]
10003cc7c: f9002844    	str	x4, [x2, #80]
10003cc80: 9100c000    	add	x0, x0, #48
10003cc84: f9002c40    	str	x0, [x2, #88]
10003cc88: d2800001    	mov	x1, #0
10003cc8c: aa0103e0    	mov	x0, x1
10003cc90: 9103c3ff    	add	sp, sp, #240
10003cc94: 6cc127e8    	ldp	d8, d9, [sp], #16
10003cc98: a8c153f3    	ldp	x19, x20, [sp], #16
10003cc9c: a8c15bf5    	ldp	x21, x22, [sp], #16
10003cca0: a8c163f7    	ldp	x23, x24, [sp], #16
10003cca4: a8c16bf9    	ldp	x25, x26, [sp], #16
10003cca8: a8c17bfd    	ldp	x29, x30, [sp], #16
10003ccac: d65f0fff    	retab
10003ccb0: d37df085    	lsl	x5, x4, #3
10003ccb4: 3ce56a60    	ldr	q0, [x19, x5]
10003ccb8: 3ce56821    	ldr	q1, [x1, x5]
10003ccbc: 4e61d400    	fadd.2d	v0, v0, v1
10003ccc0: 3ca56820    	str	q0, [x1, x5]
10003ccc4: 91000884    	add	x4, x4, #2
10003ccc8: 17ffffd7    	b	0x10003cc24 <_mech_compact_borrowed_f64_inputs_v1+0xaa4>
10003cccc: d37df085    	lsl	x5, x4, #3
10003ccd0: 3ce56a80    	ldr	q0, [x20, x5]
10003ccd4: 3ce56861    	ldr	q1, [x3, x5]
10003ccd8: 4e61d400    	fadd.2d	v0, v0, v1
10003ccdc: 3ca56860    	str	q0, [x3, x5]
10003cce0: 91000884    	add	x4, x4, #2
10003cce4: 17ffffc5    	b	0x10003cbf8 <_mech_compact_borrowed_f64_inputs_v1+0xa78>
10003cce8: 910004a5    	add	x5, x5, #1
10003ccec: d2800a07    	mov	x7, #80
10003ccf0: 9b077ca6    	mul	x6, x5, x7
10003ccf4: 3ce66ae0    	ldr	q0, [x23, x6]
10003ccf8: 910042e8    	add	x8, x23, #16
10003ccfc: 3ce66901    	ldr	q1, [x8, x6]
10003cd00: 910082e8    	add	x8, x23, #32
10003cd04: 3ce66903    	ldr	q3, [x8, x6]
10003cd08: 9100c2e8    	add	x8, x23, #48
10003cd0c: 3ce66904    	ldr	q4, [x8, x6]
10003cd10: 910102e8    	add	x8, x23, #64
10003cd14: 3ce66905    	ldr	q5, [x8, x6]
10003cd18: 9b0754a7    	madd	x7, x5, x7, x21
10003cd1c: aa0403e8    	mov	x8, x4
10003cd20: aa1603e9    	mov	x9, x22
10003cd24: aa0303ea    	mov	x10, x3
10003cd28: 4ea21c56    	mov.16b	v22, v2
10003cd2c: 4ea21c57    	mov.16b	v23, v2
10003cd30: 4ea21c58    	mov.16b	v24, v2
10003cd34: 4ea21c59    	mov.16b	v25, v2
10003cd38: 4ea21c5a    	mov.16b	v26, v2
10003cd3c: 3dc00126    	ldr	q6, [x9]
10003cd40: 3dc0015e    	ldr	q30, [x10]
10003cd44: 3dc000fd    	ldr	q29, [x7]
10003cd48: 3dc050fc    	ldr	q28, [x7, #320]
10003cd4c: 3dc004fb    	ldr	q27, [x7, #16]
10003cd50: 3dc054f5    	ldr	q21, [x7, #336]
10003cd54: 3dc008f4    	ldr	q20, [x7, #32]
10003cd58: 3dc058f3    	ldr	q19, [x7, #352]
10003cd5c: 3dc00cf2    	ldr	q18, [x7, #48]
10003cd60: 3dc05cf1    	ldr	q17, [x7, #368]
10003cd64: 3dc010f0    	ldr	q16, [x7, #64]
10003cd68: 3dc060e7    	ldr	q7, [x7, #384]
10003cd6c: 6e60dfbf    	fmul.2d	v31, v29, v0
10003cd70: 6e60df88    	fmul.2d	v8, v28, v0
10003cd74: 4ec81be9    	uzp1.2d	v9, v31, v8
10003cd78: 4e69d7de    	fadd.2d	v30, v30, v9
10003cd7c: 4ec85bff    	uzp2.2d	v31, v31, v8
10003cd80: 4e7fd7de    	fadd.2d	v30, v30, v31
10003cd84: 6e61df7f    	fmul.2d	v31, v27, v1
10003cd88: 6e61dea8    	fmul.2d	v8, v21, v1
10003cd8c: 4ec81be9    	uzp1.2d	v9, v31, v8
10003cd90: 4e69d7de    	fadd.2d	v30, v30, v9
10003cd94: 4ec85bff    	uzp2.2d	v31, v31, v8
10003cd98: 4e7fd7de    	fadd.2d	v30, v30, v31
10003cd9c: 6e63de9f    	fmul.2d	v31, v20, v3
10003cda0: 6e63de68    	fmul.2d	v8, v19, v3
10003cda4: 4ec81be9    	uzp1.2d	v9, v31, v8
10003cda8: 4e69d7de    	fadd.2d	v30, v30, v9
10003cdac: 4ec85bff    	uzp2.2d	v31, v31, v8
10003cdb0: 4e7fd7de    	fadd.2d	v30, v30, v31
10003cdb4: 6e64de5f    	fmul.2d	v31, v18, v4
10003cdb8: 6e64de28    	fmul.2d	v8, v17, v4
10003cdbc: 4ec81be9    	uzp1.2d	v9, v31, v8
10003cdc0: 4e69d7de    	fadd.2d	v30, v30, v9
10003cdc4: 4ec85bff    	uzp2.2d	v31, v31, v8
10003cdc8: 4e7fd7de    	fadd.2d	v30, v30, v31
10003cdcc: 6e65de1f    	fmul.2d	v31, v16, v5
10003cdd0: 6e65dce8    	fmul.2d	v8, v7, v5
10003cdd4: 4ec81be9    	uzp1.2d	v9, v31, v8
10003cdd8: 4e69d7de    	fadd.2d	v30, v30, v9
10003cddc: 4ec85bff    	uzp2.2d	v31, v31, v8
10003cde0: 4e7fd7de    	fadd.2d	v30, v30, v31
10003cde4: 3d80015e    	str	q30, [x10]
10003cde8: d1000508    	sub	x8, x8, #1
10003cdec: 910a00e7    	add	x7, x7, #640
10003cdf0: 9100414a    	add	x10, x10, #16
10003cdf4: 91004129    	add	x9, x9, #16
10003cdf8: 4fc693bd    	fmul.2d	v29, v29, v6[0]
10003cdfc: 4e7dd6d6    	fadd.2d	v22, v22, v29
10003ce00: 4fc69b9c    	fmul.2d	v28, v28, v6[1]
10003ce04: 4e7cd6d6    	fadd.2d	v22, v22, v28
10003ce08: 4fc6937b    	fmul.2d	v27, v27, v6[0]
10003ce0c: 4e7bd6f7    	fadd.2d	v23, v23, v27
10003ce10: 4fc69ab5    	fmul.2d	v21, v21, v6[1]
10003ce14: 4e75d6f7    	fadd.2d	v23, v23, v21
10003ce18: 4fc69294    	fmul.2d	v20, v20, v6[0]
10003ce1c: 4e74d714    	fadd.2d	v20, v24, v20
10003ce20: 4fc69a73    	fmul.2d	v19, v19, v6[1]
10003ce24: 4e73d698    	fadd.2d	v24, v20, v19
10003ce28: 4fc69252    	fmul.2d	v18, v18, v6[0]
10003ce2c: 4e72d732    	fadd.2d	v18, v25, v18
10003ce30: 4fc69a31    	fmul.2d	v17, v17, v6[1]
10003ce34: 4e71d659    	fadd.2d	v25, v18, v17
10003ce38: 4fc69210    	fmul.2d	v16, v16, v6[0]
10003ce3c: 4e70d750    	fadd.2d	v16, v26, v16
10003ce40: 4fc698e6    	fmul.2d	v6, v7, v6[1]
10003ce44: 4e66d61a    	fadd.2d	v26, v16, v6
10003ce48: b5fff7a8    	cbnz	x8, 0x10003cd3c <_mech_compact_borrowed_f64_inputs_v1+0xbbc>
10003ce4c: 3ca66836    	str	q22, [x1, x6]
10003ce50: 91004027    	add	x7, x1, #16
10003ce54: 3ca668f7    	str	q23, [x7, x6]
10003ce58: 91008027    	add	x7, x1, #32
10003ce5c: 3ca668f8    	str	q24, [x7, x6]
10003ce60: 9100c027    	add	x7, x1, #48
10003ce64: 3ca668f9    	str	q25, [x7, x6]
10003ce68: 91010027    	add	x7, x1, #64
10003ce6c: 3ca668fa    	str	q26, [x7, x6]
10003ce70: 17ffff5f    	b	0x10003cbec <_mech_compact_borrowed_f64_inputs_v1+0xa6c>
10003ce74: 97fff8e3    	bl	0x10003b200 <_mech_compact_borrowed_f64_inputs_dynamic>
10003ce78: 9103c3ff    	add	sp, sp, #240
10003ce7c: 6cc127e8    	ldp	d8, d9, [sp], #16
10003ce80: a8c153f3    	ldp	x19, x20, [sp], #16
10003ce84: a8c15bf5    	ldp	x21, x22, [sp], #16
10003ce88: a8c163f7    	ldp	x23, x24, [sp], #16
10003ce8c: a8c16bf9    	ldp	x25, x26, [sp], #16
10003ce90: a8c17bfd    	ldp	x29, x30, [sp], #16
10003ce94: d65f0fff    	retab
10003ce98: aa0103e0    	mov	x0, x1
10003ce9c: 14000006    	b	0x10003ceb4 <_mech_compact_borrowed_f64_inputs_v1+0xd34>
10003cea0: aa0103e0    	mov	x0, x1
10003cea4: 14000004    	b	0x10003ceb4 <_mech_compact_borrowed_f64_inputs_v1+0xd34>
10003cea8: aa1a03e0    	mov	x0, x26
10003ceac: 14000002    	b	0x10003ceb4 <_mech_compact_borrowed_f64_inputs_v1+0xd34>
10003ceb0: aa1a03e0    	mov	x0, x26
10003ceb4: f940000d    	ldr	x13, [x0]
10003ceb8: f940040a    	ldr	x10, [x0, #8]
10003cebc: f940080b    	ldr	x11, [x0, #16]
10003cec0: f9400c0c    	ldr	x12, [x0, #24]
10003cec4: 910003e1    	mov	x1, sp
10003cec8: f80003ed    	stur	x13, [sp]
10003cecc: f80083ea    	stur	x10, [sp, #8]
10003ced0: f80103ea    	stur	x10, [sp, #16]
10003ced4: f80183eb    	stur	x11, [sp, #24]
10003ced8: f80203ec    	stur	x12, [sp, #32]
10003cedc: d280000f    	mov	x15, #0
10003cee0: f80283ef    	stur	x15, [sp, #40]
10003cee4: f9401005    	ldr	x5, [x0, #32]
10003cee8: f9401402    	ldr	x2, [x0, #40]
10003ceec: f9401803    	ldr	x3, [x0, #48]
10003cef0: f9401c04    	ldr	x4, [x0, #56]
10003cef4: f80303e5    	stur	x5, [sp, #48]
10003cef8: f80383e2    	stur	x2, [sp, #56]
10003cefc: f80403e2    	stur	x2, [sp, #64]
10003cf00: f80483e3    	stur	x3, [sp, #72]
10003cf04: f80503e4    	stur	x4, [sp, #80]
10003cf08: f80583ef    	stur	x15, [sp, #88]
10003cf0c: f9402005    	ldr	x5, [x0, #64]
10003cf10: f9402402    	ldr	x2, [x0, #72]
10003cf14: f9402803    	ldr	x3, [x0, #80]
10003cf18: f9402c04    	ldr	x4, [x0, #88]
10003cf1c: f80603e5    	stur	x5, [sp, #96]
10003cf20: f80683e2    	stur	x2, [sp, #104]
10003cf24: f80703e2    	stur	x2, [sp, #112]
10003cf28: f80783e3    	stur	x3, [sp, #120]
10003cf2c: f80803e4    	stur	x4, [sp, #128]
10003cf30: f80883ef    	stur	x15, [sp, #136]
10003cf34: f9403005    	ldr	x5, [x0, #96]
10003cf38: f9403402    	ldr	x2, [x0, #104]
10003cf3c: f9403803    	ldr	x3, [x0, #112]
10003cf40: f9403c04    	ldr	x4, [x0, #120]
10003cf44: f80903e5    	stur	x5, [sp, #144]
10003cf48: f80983e2    	stur	x2, [sp, #152]
10003cf4c: f80a03e2    	stur	x2, [sp, #160]
10003cf50: f80a83e3    	stur	x3, [sp, #168]
10003cf54: f80b03e4    	stur	x4, [sp, #176]
10003cf58: f80b83ef    	stur	x15, [sp, #184]
10003cf5c: f9404004    	ldr	x4, [x0, #128]
10003cf60: f9404402    	ldr	x2, [x0, #136]
10003cf64: f9404803    	ldr	x3, [x0, #144]
10003cf68: f9404c00    	ldr	x0, [x0, #152]
10003cf6c: f80c03e4    	stur	x4, [sp, #192]
10003cf70: f80c83e2    	stur	x2, [sp, #200]
10003cf74: f80d03e2    	stur	x2, [sp, #208]
10003cf78: f80d83e3    	stur	x3, [sp, #216]
10003cf7c: f80e03e0    	stur	x0, [sp, #224]
10003cf80: f80e83ef    	stur	x15, [sp, #232]
10003cf84: aa1903e0    	mov	x0, x25
10003cf88: aa1803e2    	mov	x2, x24
10003cf8c: 97fff09d    	bl	0x100039200 <_mech_compact_shared_product_replay>
10003cf90: 9103c3ff    	add	sp, sp, #240
10003cf94: 6cc127e8    	ldp	d8, d9, [sp], #16
10003cf98: a8c153f3    	ldp	x19, x20, [sp], #16
10003cf9c: a8c15bf5    	ldp	x21, x22, [sp], #16
10003cfa0: a8c163f7    	ldp	x23, x24, [sp], #16
10003cfa4: a8c16bf9    	ldp	x25, x26, [sp], #16
10003cfa8: a8c17bfd    	ldp	x29, x30, [sp], #16
10003cfac: d65f0fff    	retab
