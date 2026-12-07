
/private/tmp/mech-polybench-prepacked-producer-tiles/all-entry/2mm/original/worker:	file format mach-o arm64

Disassembly of section __TEXT,__text:

000000010003f000 <_mech_compact_borrowed_f64_packet_v1>:
10003f000: d503237f    	pacibsp
10003f004: a9bf7bfd    	stp	x29, x30, [sp, #-16]!
10003f008: 910003fd    	mov	x29, sp
10003f00c: f81f0ffb    	str	x27, [sp, #-16]!
10003f010: a9bf6bf9    	stp	x25, x26, [sp, #-16]!
10003f014: a9bf63f7    	stp	x23, x24, [sp, #-16]!
10003f018: a9bf5bf5    	stp	x21, x22, [sp, #-16]!
10003f01c: a9bf53f3    	stp	x19, x20, [sp, #-16]!
10003f020: d10a03ff    	sub	sp, sp, #640
10003f024: aa0203f9    	mov	x25, x2
10003f028: aa0003fa    	mov	x26, x0
10003f02c: f9400036    	ldr	x22, [x1]
10003f030: f9400420    	ldr	x0, [x1, #8]
10003f034: 3cc18020    	ldur	q0, [x1, #24]
10003f038: f9401833    	ldr	x19, [x1, #48]
10003f03c: f9401c22    	ldr	x2, [x1, #56]
10003f040: 3cc48021    	ldur	q1, [x1, #72]
10003f044: f9403034    	ldr	x20, [x1, #96]
10003f048: f9403423    	ldr	x3, [x1, #104]
10003f04c: 3cc78022    	ldur	q2, [x1, #120]
10003f050: f9404835    	ldr	x21, [x1, #144]
10003f054: f9404c24    	ldr	x4, [x1, #152]
10003f058: 3cca8023    	ldur	q3, [x1, #168]
10003f05c: f9406038    	ldr	x24, [x1, #192]
10003f060: f9406437    	ldr	x23, [x1, #200]
10003f064: aa0103fb    	mov	x27, x1
10003f068: 9c0072c4    	ldr	q4, 0x10003fec0 <_mech_compact_borrowed_f64_packet_v1+0xec0>
10003f06c: 6e241c00    	eor.16b	v0, v0, v4
10003f070: 9c007304    	ldr	q4, 0x10003fed0 <_mech_compact_borrowed_f64_packet_v1+0xed0>
10003f074: 6e241c21    	eor.16b	v1, v1, v4
10003f078: 4ea11c00    	orr.16b	v0, v0, v1
10003f07c: 9c007321    	ldr	q1, 0x10003fee0 <_mech_compact_borrowed_f64_packet_v1+0xee0>
10003f080: 6e211c41    	eor.16b	v1, v2, v1
10003f084: 4ea11c00    	orr.16b	v0, v0, v1
10003f088: 9c007341    	ldr	q1, 0x10003fef0 <_mech_compact_borrowed_f64_packet_v1+0xef0>
10003f08c: 6e211c61    	eor.16b	v1, v3, v1
10003f090: 4ea11c00    	orr.16b	v0, v0, v1
10003f094: d2802c01    	mov	x1, #352
10003f098: ca010000    	eor	x0, x0, x1
10003f09c: d2803181    	mov	x1, #396
10003f0a0: ca010041    	eor	x1, x2, x1
10003f0a4: aa010000    	orr	x0, x0, x1
10003f0a8: d2803601    	mov	x1, #432
10003f0ac: ca010061    	eor	x1, x3, x1
10003f0b0: aa010000    	orr	x0, x0, x1
10003f0b4: d2790481    	eor	x1, x4, #0x180
10003f0b8: aa010000    	orr	x0, x0, x1
10003f0bc: 4e080c01    	dup.2d	v1, x0
10003f0c0: 4ea11c00    	orr.16b	v0, v0, v1
10003f0c4: 6ea0a400    	umaxp.4s	v0, v0, v0
10003f0c8: 4e083c00    	mov.d	x0, v0[0]
10003f0cc: b5006ec0    	cbnz	x0, 0x10003fea4 <_mech_compact_borrowed_f64_packet_v1+0xea4>
10003f0d0: d2803001    	mov	x1, #384
10003f0d4: f0fffe02    	adrp	x2, 0x100002000 <_mech_compact_generic_borrowed_product+0x3de0>
10003f0d8: 913af042    	add	x2, x2, #3772
10003f0dc: aa1a03e0    	mov	x0, x26
10003f0e0: d63f0040    	blr	x2
10003f0e4: aa0103ea    	mov	x10, x1
10003f0e8: b4006d60    	cbz	x0, 0x10003fe94 <_mech_compact_borrowed_f64_packet_v1+0xe94>
10003f0ec: d2800102    	mov	x2, #8
10003f0f0: 910483e3    	add	x3, sp, #288
10003f0f4: 9e670300    	fmov	d0, x24
10003f0f8: 4e080400    	dup.2d	v0, v0[0]
10003f0fc: 9e6702e1    	fmov	d1, x23
10003f100: 4e080421    	dup.2d	v1, v1[0]
10003f104: aa0003e4    	mov	x4, x0
10003f108: 3dc002c2    	ldr	q2, [x22]
10003f10c: 3dc02ec3    	ldr	q3, [x22, #176]
10003f110: 4ec31844    	uzp1.2d	v4, v2, v3
10003f114: 4ec35842    	uzp2.2d	v2, v2, v3
10003f118: ad000864    	stp	q4, q2, [x3]
10003f11c: 3dc006c2    	ldr	q2, [x22, #16]
10003f120: 3dc032c3    	ldr	q3, [x22, #192]
10003f124: 4ec31844    	uzp1.2d	v4, v2, v3
10003f128: 4ec35842    	uzp2.2d	v2, v2, v3
10003f12c: ad010864    	stp	q4, q2, [x3, #32]
10003f130: 3dc00ac2    	ldr	q2, [x22, #32]
10003f134: 3dc036c3    	ldr	q3, [x22, #208]
10003f138: 4ec31844    	uzp1.2d	v4, v2, v3
10003f13c: 4ec35842    	uzp2.2d	v2, v2, v3
10003f140: ad020864    	stp	q4, q2, [x3, #64]
10003f144: 3dc00ec2    	ldr	q2, [x22, #48]
10003f148: 3dc03ac3    	ldr	q3, [x22, #224]
10003f14c: 4ec31844    	uzp1.2d	v4, v2, v3
10003f150: 4ec35842    	uzp2.2d	v2, v2, v3
10003f154: ad030864    	stp	q4, q2, [x3, #96]
10003f158: 3dc012c2    	ldr	q2, [x22, #64]
10003f15c: 3dc03ec3    	ldr	q3, [x22, #240]
10003f160: 4ec31844    	uzp1.2d	v4, v2, v3
10003f164: 4ec35842    	uzp2.2d	v2, v2, v3
10003f168: ad040864    	stp	q4, q2, [x3, #128]
10003f16c: 3dc016c2    	ldr	q2, [x22, #80]
10003f170: 3dc042c3    	ldr	q3, [x22, #256]
10003f174: 4ec31844    	uzp1.2d	v4, v2, v3
10003f178: 4ec35842    	uzp2.2d	v2, v2, v3
10003f17c: ad050864    	stp	q4, q2, [x3, #160]
10003f180: 3dc01ac2    	ldr	q2, [x22, #96]
10003f184: 3dc046c3    	ldr	q3, [x22, #272]
10003f188: 4ec31844    	uzp1.2d	v4, v2, v3
10003f18c: 4ec35842    	uzp2.2d	v2, v2, v3
10003f190: ad060864    	stp	q4, q2, [x3, #192]
10003f194: 3dc01ec2    	ldr	q2, [x22, #112]
10003f198: 3dc04ac3    	ldr	q3, [x22, #288]
10003f19c: 4ec31844    	uzp1.2d	v4, v2, v3
10003f1a0: 4ec35842    	uzp2.2d	v2, v2, v3
10003f1a4: ad070864    	stp	q4, q2, [x3, #224]
10003f1a8: 3dc022c2    	ldr	q2, [x22, #128]
10003f1ac: 3dc04ec3    	ldr	q3, [x22, #304]
10003f1b0: 4ec31844    	uzp1.2d	v4, v2, v3
10003f1b4: 4ec35842    	uzp2.2d	v2, v2, v3
10003f1b8: ad080864    	stp	q4, q2, [x3, #256]
10003f1bc: 3dc026c3    	ldr	q3, [x22, #144]
10003f1c0: 3dc052c4    	ldr	q4, [x22, #320]
10003f1c4: 4ec41865    	uzp1.2d	v5, v3, v4
10003f1c8: 4ec45863    	uzp2.2d	v3, v3, v4
10003f1cc: ad090c65    	stp	q5, q3, [x3, #288]
10003f1d0: 3dc02ac4    	ldr	q4, [x22, #160]
10003f1d4: 3dc056c5    	ldr	q5, [x22, #336]
10003f1d8: 4ec51886    	uzp1.2d	v6, v4, v5
10003f1dc: 4ec55884    	uzp2.2d	v4, v4, v5
10003f1e0: ad0a1066    	stp	q6, q4, [x3, #320]
10003f1e4: d2800005    	mov	x5, #0
10003f1e8: 4f00e405    	movi.16b	v5, #0
10003f1ec: 910003e6    	mov	x6, sp
10003f1f0: 3dc04be6    	ldr	q6, [sp, #288]
10003f1f4: d37df0a7    	lsl	x7, x5, #3
10003f1f8: 8b050e68    	add	x8, x19, x5, lsl #3
10003f1fc: ad404910    	ldp	q16, q18, [x8]
10003f200: 4fd090c7    	fmul.2d	v7, v6, v16[0]
10003f204: 4e67d4a7    	fadd.2d	v7, v5, v7
10003f208: 4fd098d0    	fmul.2d	v16, v6, v16[1]
10003f20c: 4e70d4b0    	fadd.2d	v16, v5, v16
10003f210: 4fd290d1    	fmul.2d	v17, v6, v18[0]
10003f214: 4e71d4b1    	fadd.2d	v17, v5, v17
10003f218: 4fd298d2    	fmul.2d	v18, v6, v18[1]
10003f21c: 4e72d4b2    	fadd.2d	v18, v5, v18
10003f220: 91008269    	add	x9, x19, #32
10003f224: 3ce76934    	ldr	q20, [x9, x7]
10003f228: 4fd490d3    	fmul.2d	v19, v6, v20[0]
10003f22c: 4e73d4b3    	fadd.2d	v19, v5, v19
10003f230: 4fd498c6    	fmul.2d	v6, v6, v20[1]
10003f234: 4e66d4a6    	fadd.2d	v6, v5, v6
10003f238: 3dc04ff4    	ldr	q20, [sp, #304]
10003f23c: ad44d516    	ldp	q22, q21, [x8, #144]
10003f240: 4fd69284    	fmul.2d	v4, v20, v22[0]
10003f244: 4e64d4e4    	fadd.2d	v4, v7, v4
10003f248: 4fd69a87    	fmul.2d	v7, v20, v22[1]
10003f24c: 4e67d607    	fadd.2d	v7, v16, v7
10003f250: 4fd59290    	fmul.2d	v16, v20, v21[0]
10003f254: 4e70d630    	fadd.2d	v16, v17, v16
10003f258: 4fd59a91    	fmul.2d	v17, v20, v21[1]
10003f25c: 4e71d651    	fadd.2d	v17, v18, v17
10003f260: 9102c269    	add	x9, x19, #176
10003f264: 3ce76935    	ldr	q21, [x9, x7]
10003f268: 4fd59292    	fmul.2d	v18, v20, v21[0]
10003f26c: 4e72d672    	fadd.2d	v18, v19, v18
10003f270: 4fd59a93    	fmul.2d	v19, v20, v21[1]
10003f274: 4e73d4c6    	fadd.2d	v6, v6, v19
10003f278: 3dc053f3    	ldr	q19, [sp, #320]
10003f27c: ad495115    	ldp	q21, q20, [x8, #288]
10003f280: 4fd59263    	fmul.2d	v3, v19, v21[0]
10003f284: 4e63d483    	fadd.2d	v3, v4, v3
10003f288: 4fd59a64    	fmul.2d	v4, v19, v21[1]
10003f28c: 4e64d4e4    	fadd.2d	v4, v7, v4
10003f290: 4fd49267    	fmul.2d	v7, v19, v20[0]
10003f294: 4e67d607    	fadd.2d	v7, v16, v7
10003f298: 4fd49a70    	fmul.2d	v16, v19, v20[1]
10003f29c: 4e70d630    	fadd.2d	v16, v17, v16
10003f2a0: 91050269    	add	x9, x19, #320
10003f2a4: 3ce76934    	ldr	q20, [x9, x7]
10003f2a8: 4fd49271    	fmul.2d	v17, v19, v20[0]
10003f2ac: 4e71d651    	fadd.2d	v17, v18, v17
10003f2b0: 4fd49a72    	fmul.2d	v18, v19, v20[1]
10003f2b4: 4e72d4c6    	fadd.2d	v6, v6, v18
10003f2b8: 3dc057f2    	ldr	q18, [sp, #336]
10003f2bc: ad4dcd14    	ldp	q20, q19, [x8, #432]
10003f2c0: 4fd49242    	fmul.2d	v2, v18, v20[0]
10003f2c4: 4e62d462    	fadd.2d	v2, v3, v2
10003f2c8: 4fd49a43    	fmul.2d	v3, v18, v20[1]
10003f2cc: 4e63d483    	fadd.2d	v3, v4, v3
10003f2d0: 4fd39244    	fmul.2d	v4, v18, v19[0]
10003f2d4: 4e64d4e4    	fadd.2d	v4, v7, v4
10003f2d8: 4fd39a47    	fmul.2d	v7, v18, v19[1]
10003f2dc: 4e67d607    	fadd.2d	v7, v16, v7
10003f2e0: 91074261    	add	x1, x19, #464
10003f2e4: 3ce76833    	ldr	q19, [x1, x7]
10003f2e8: 4fd39250    	fmul.2d	v16, v18, v19[0]
10003f2ec: 4e70d630    	fadd.2d	v16, v17, v16
10003f2f0: 4fd39a51    	fmul.2d	v17, v18, v19[1]
10003f2f4: 4e71d4c6    	fadd.2d	v6, v6, v17
10003f2f8: 3dc05bf1    	ldr	q17, [sp, #352]
10003f2fc: ad524913    	ldp	q19, q18, [x8, #576]
10003f300: 4fd39234    	fmul.2d	v20, v17, v19[0]
10003f304: 4e74d442    	fadd.2d	v2, v2, v20
10003f308: 4fd39a33    	fmul.2d	v19, v17, v19[1]
10003f30c: 4e73d463    	fadd.2d	v3, v3, v19
10003f310: 4fd29233    	fmul.2d	v19, v17, v18[0]
10003f314: 4e73d484    	fadd.2d	v4, v4, v19
10003f318: 4fd29a32    	fmul.2d	v18, v17, v18[1]
10003f31c: 4e72d4e7    	fadd.2d	v7, v7, v18
10003f320: 91098261    	add	x1, x19, #608
10003f324: 3ce76832    	ldr	q18, [x1, x7]
10003f328: 4fd29233    	fmul.2d	v19, v17, v18[0]
10003f32c: 4e73d610    	fadd.2d	v16, v16, v19
10003f330: 4fd29a31    	fmul.2d	v17, v17, v18[1]
10003f334: 4e71d4c6    	fadd.2d	v6, v6, v17
10003f338: 3dc05ff1    	ldr	q17, [sp, #368]
10003f33c: ad56c913    	ldp	q19, q18, [x8, #720]
10003f340: 4fd39234    	fmul.2d	v20, v17, v19[0]
10003f344: 4e74d442    	fadd.2d	v2, v2, v20
10003f348: 4fd39a33    	fmul.2d	v19, v17, v19[1]
10003f34c: 4e73d463    	fadd.2d	v3, v3, v19
10003f350: 4fd29233    	fmul.2d	v19, v17, v18[0]
10003f354: 4e73d484    	fadd.2d	v4, v4, v19
10003f358: 4fd29a32    	fmul.2d	v18, v17, v18[1]
10003f35c: 4e72d4e7    	fadd.2d	v7, v7, v18
10003f360: 910bc261    	add	x1, x19, #752
10003f364: 3ce76832    	ldr	q18, [x1, x7]
10003f368: 4fd29233    	fmul.2d	v19, v17, v18[0]
10003f36c: 4e73d610    	fadd.2d	v16, v16, v19
10003f370: 4fd29a31    	fmul.2d	v17, v17, v18[1]
10003f374: 4e71d4d1    	fadd.2d	v17, v6, v17
10003f378: 3dc063f2    	ldr	q18, [sp, #384]
10003f37c: ad5b1913    	ldp	q19, q6, [x8, #864]
10003f380: 4fd39254    	fmul.2d	v20, v18, v19[0]
10003f384: 4e74d442    	fadd.2d	v2, v2, v20
10003f388: 4fd39a53    	fmul.2d	v19, v18, v19[1]
10003f38c: 4e73d463    	fadd.2d	v3, v3, v19
10003f390: 4fc69253    	fmul.2d	v19, v18, v6[0]
10003f394: 4e73d484    	fadd.2d	v4, v4, v19
10003f398: 4fc69a46    	fmul.2d	v6, v18, v6[1]
10003f39c: 4e66d4e6    	fadd.2d	v6, v7, v6
10003f3a0: 910e0261    	add	x1, x19, #896
10003f3a4: 3ce76833    	ldr	q19, [x1, x7]
10003f3a8: 4fd39247    	fmul.2d	v7, v18, v19[0]
10003f3ac: 4e67d607    	fadd.2d	v7, v16, v7
10003f3b0: 4fd39a50    	fmul.2d	v16, v18, v19[1]
10003f3b4: 4e70d630    	fadd.2d	v16, v17, v16
10003f3b8: 3dc067f1    	ldr	q17, [sp, #400]
10003f3bc: 910fc109    	add	x9, x8, #1008
10003f3c0: ad404933    	ldp	q19, q18, [x9]
10003f3c4: 4fd39234    	fmul.2d	v20, v17, v19[0]
10003f3c8: 4e74d442    	fadd.2d	v2, v2, v20
10003f3cc: 4fd39a33    	fmul.2d	v19, v17, v19[1]
10003f3d0: 4e73d463    	fadd.2d	v3, v3, v19
10003f3d4: 4fd29233    	fmul.2d	v19, v17, v18[0]
10003f3d8: 4e73d484    	fadd.2d	v4, v4, v19
10003f3dc: 4fd29a32    	fmul.2d	v18, v17, v18[1]
10003f3e0: 4e72d4c6    	fadd.2d	v6, v6, v18
10003f3e4: 91104261    	add	x1, x19, #1040
10003f3e8: 3ce76832    	ldr	q18, [x1, x7]
10003f3ec: 4fd29233    	fmul.2d	v19, v17, v18[0]
10003f3f0: 4e73d4e7    	fadd.2d	v7, v7, v19
10003f3f4: 4fd29a31    	fmul.2d	v17, v17, v18[1]
10003f3f8: 4e71d610    	fadd.2d	v16, v16, v17
10003f3fc: 3dc06bf1    	ldr	q17, [sp, #416]
10003f400: ad44c933    	ldp	q19, q18, [x9, #144]
10003f404: 4fd39234    	fmul.2d	v20, v17, v19[0]
10003f408: 4e74d442    	fadd.2d	v2, v2, v20
10003f40c: 4fd39a33    	fmul.2d	v19, v17, v19[1]
10003f410: 4e73d463    	fadd.2d	v3, v3, v19
10003f414: 4fd29233    	fmul.2d	v19, v17, v18[0]
10003f418: 4e73d484    	fadd.2d	v4, v4, v19
10003f41c: 4fd29a32    	fmul.2d	v18, v17, v18[1]
10003f420: 4e72d4c6    	fadd.2d	v6, v6, v18
10003f424: 91128261    	add	x1, x19, #1184
10003f428: 3ce76832    	ldr	q18, [x1, x7]
10003f42c: 4fd29233    	fmul.2d	v19, v17, v18[0]
10003f430: 4e73d4e7    	fadd.2d	v7, v7, v19
10003f434: 4fd29a31    	fmul.2d	v17, v17, v18[1]
10003f438: 4e71d610    	fadd.2d	v16, v16, v17
10003f43c: 3dc06ff1    	ldr	q17, [sp, #432]
10003f440: ad494933    	ldp	q19, q18, [x9, #288]
10003f444: 4fd39234    	fmul.2d	v20, v17, v19[0]
10003f448: 4e74d442    	fadd.2d	v2, v2, v20
10003f44c: 4fd39a33    	fmul.2d	v19, v17, v19[1]
10003f450: 4e73d463    	fadd.2d	v3, v3, v19
10003f454: 4fd29233    	fmul.2d	v19, v17, v18[0]
10003f458: 4e73d484    	fadd.2d	v4, v4, v19
10003f45c: 4fd29a32    	fmul.2d	v18, v17, v18[1]
10003f460: 4e72d4c6    	fadd.2d	v6, v6, v18
10003f464: 9114c261    	add	x1, x19, #1328
10003f468: 3ce76832    	ldr	q18, [x1, x7]
10003f46c: 4fd29233    	fmul.2d	v19, v17, v18[0]
10003f470: 4e73d4e7    	fadd.2d	v7, v7, v19
10003f474: 4fd29a31    	fmul.2d	v17, v17, v18[1]
10003f478: 4e71d610    	fadd.2d	v16, v16, v17
10003f47c: 3dc073f1    	ldr	q17, [sp, #448]
10003f480: ad4dc933    	ldp	q19, q18, [x9, #432]
10003f484: 4fd39234    	fmul.2d	v20, v17, v19[0]
10003f488: 4e74d442    	fadd.2d	v2, v2, v20
10003f48c: 4fd39a33    	fmul.2d	v19, v17, v19[1]
10003f490: 4e73d463    	fadd.2d	v3, v3, v19
10003f494: 4fd29233    	fmul.2d	v19, v17, v18[0]
10003f498: 4e73d484    	fadd.2d	v4, v4, v19
10003f49c: 4fd29a32    	fmul.2d	v18, v17, v18[1]
10003f4a0: 4e72d4c6    	fadd.2d	v6, v6, v18
10003f4a4: 91170261    	add	x1, x19, #1472
10003f4a8: 3ce76832    	ldr	q18, [x1, x7]
10003f4ac: 4fd29233    	fmul.2d	v19, v17, v18[0]
10003f4b0: 4e73d4e7    	fadd.2d	v7, v7, v19
10003f4b4: 4fd29a31    	fmul.2d	v17, v17, v18[1]
10003f4b8: 4e71d610    	fadd.2d	v16, v16, v17
10003f4bc: 3dc077f1    	ldr	q17, [sp, #464]
10003f4c0: ad524933    	ldp	q19, q18, [x9, #576]
10003f4c4: 4fd39234    	fmul.2d	v20, v17, v19[0]
10003f4c8: 4e74d442    	fadd.2d	v2, v2, v20
10003f4cc: 4fd39a33    	fmul.2d	v19, v17, v19[1]
10003f4d0: 4e73d463    	fadd.2d	v3, v3, v19
10003f4d4: 4fd29233    	fmul.2d	v19, v17, v18[0]
10003f4d8: 4e73d484    	fadd.2d	v4, v4, v19
10003f4dc: 4fd29a32    	fmul.2d	v18, v17, v18[1]
10003f4e0: 4e72d4c6    	fadd.2d	v6, v6, v18
10003f4e4: 91194261    	add	x1, x19, #1616
10003f4e8: 3ce76832    	ldr	q18, [x1, x7]
10003f4ec: 4fd29233    	fmul.2d	v19, v17, v18[0]
10003f4f0: 4e73d4e7    	fadd.2d	v7, v7, v19
10003f4f4: 4fd29a31    	fmul.2d	v17, v17, v18[1]
10003f4f8: 4e71d610    	fadd.2d	v16, v16, v17
10003f4fc: 3dc07bf1    	ldr	q17, [sp, #480]
10003f500: ad56c933    	ldp	q19, q18, [x9, #720]
10003f504: 4fd39234    	fmul.2d	v20, v17, v19[0]
10003f508: 4e74d442    	fadd.2d	v2, v2, v20
10003f50c: 4fd39a33    	fmul.2d	v19, v17, v19[1]
10003f510: 4e73d463    	fadd.2d	v3, v3, v19
10003f514: 4fd29233    	fmul.2d	v19, v17, v18[0]
10003f518: 4e73d484    	fadd.2d	v4, v4, v19
10003f51c: 4fd29a32    	fmul.2d	v18, v17, v18[1]
10003f520: 4e72d4c6    	fadd.2d	v6, v6, v18
10003f524: 911b8261    	add	x1, x19, #1760
10003f528: 3ce76832    	ldr	q18, [x1, x7]
10003f52c: 4fd29233    	fmul.2d	v19, v17, v18[0]
10003f530: 4e73d4e7    	fadd.2d	v7, v7, v19
10003f534: 4fd29a31    	fmul.2d	v17, v17, v18[1]
10003f538: 4e71d610    	fadd.2d	v16, v16, v17
10003f53c: 3dc07ff1    	ldr	q17, [sp, #496]
10003f540: ad5b4933    	ldp	q19, q18, [x9, #864]
10003f544: 4fd39234    	fmul.2d	v20, v17, v19[0]
10003f548: 4e74d442    	fadd.2d	v2, v2, v20
10003f54c: 4fd39a33    	fmul.2d	v19, v17, v19[1]
10003f550: 4e73d463    	fadd.2d	v3, v3, v19
10003f554: 4fd29233    	fmul.2d	v19, v17, v18[0]
10003f558: 4e73d484    	fadd.2d	v4, v4, v19
10003f55c: 4fd29a32    	fmul.2d	v18, v17, v18[1]
10003f560: 4e72d4c6    	fadd.2d	v6, v6, v18
10003f564: 911dc261    	add	x1, x19, #1904
10003f568: 3ce76832    	ldr	q18, [x1, x7]
10003f56c: 4fd29233    	fmul.2d	v19, v17, v18[0]
10003f570: 4e73d4e7    	fadd.2d	v7, v7, v19
10003f574: 4fd29a31    	fmul.2d	v17, v17, v18[1]
10003f578: 4e71d610    	fadd.2d	v16, v16, v17
10003f57c: 3dc083f1    	ldr	q17, [sp, #512]
10003f580: 911f8109    	add	x9, x8, #2016
10003f584: ad404933    	ldp	q19, q18, [x9]
10003f588: 4fd39234    	fmul.2d	v20, v17, v19[0]
10003f58c: 4e74d442    	fadd.2d	v2, v2, v20
10003f590: 4fd39a33    	fmul.2d	v19, v17, v19[1]
10003f594: 4e73d463    	fadd.2d	v3, v3, v19
10003f598: 4fd29233    	fmul.2d	v19, v17, v18[0]
10003f59c: 4e73d484    	fadd.2d	v4, v4, v19
10003f5a0: 4fd29a32    	fmul.2d	v18, v17, v18[1]
10003f5a4: 4e72d4c6    	fadd.2d	v6, v6, v18
10003f5a8: 91200261    	add	x1, x19, #2048
10003f5ac: 3ce76832    	ldr	q18, [x1, x7]
10003f5b0: 4fd29233    	fmul.2d	v19, v17, v18[0]
10003f5b4: 4e73d4e7    	fadd.2d	v7, v7, v19
10003f5b8: 4fd29a31    	fmul.2d	v17, v17, v18[1]
10003f5bc: 4e71d610    	fadd.2d	v16, v16, v17
10003f5c0: 3dc087f1    	ldr	q17, [sp, #528]
10003f5c4: ad44c933    	ldp	q19, q18, [x9, #144]
10003f5c8: 4fd39234    	fmul.2d	v20, v17, v19[0]
10003f5cc: 4e74d442    	fadd.2d	v2, v2, v20
10003f5d0: 4fd39a33    	fmul.2d	v19, v17, v19[1]
10003f5d4: 4e73d463    	fadd.2d	v3, v3, v19
10003f5d8: 4fd29233    	fmul.2d	v19, v17, v18[0]
10003f5dc: 4e73d484    	fadd.2d	v4, v4, v19
10003f5e0: 4fd29a32    	fmul.2d	v18, v17, v18[1]
10003f5e4: 4e72d4c6    	fadd.2d	v6, v6, v18
10003f5e8: 91224261    	add	x1, x19, #2192
10003f5ec: 3ce76832    	ldr	q18, [x1, x7]
10003f5f0: 4fd29233    	fmul.2d	v19, v17, v18[0]
10003f5f4: 4e73d4e7    	fadd.2d	v7, v7, v19
10003f5f8: 4fd29a31    	fmul.2d	v17, v17, v18[1]
10003f5fc: 4e71d610    	fadd.2d	v16, v16, v17
10003f600: 3dc08bf1    	ldr	q17, [sp, #544]
10003f604: ad494933    	ldp	q19, q18, [x9, #288]
10003f608: 4fd39234    	fmul.2d	v20, v17, v19[0]
10003f60c: 4e74d442    	fadd.2d	v2, v2, v20
10003f610: 4fd39a33    	fmul.2d	v19, v17, v19[1]
10003f614: 4e73d463    	fadd.2d	v3, v3, v19
10003f618: 4fd29233    	fmul.2d	v19, v17, v18[0]
10003f61c: 4e73d484    	fadd.2d	v4, v4, v19
10003f620: 4fd29a32    	fmul.2d	v18, v17, v18[1]
10003f624: 4e72d4c6    	fadd.2d	v6, v6, v18
10003f628: 91248261    	add	x1, x19, #2336
10003f62c: 3ce76832    	ldr	q18, [x1, x7]
10003f630: 4fd29233    	fmul.2d	v19, v17, v18[0]
10003f634: 4e73d4e7    	fadd.2d	v7, v7, v19
10003f638: 4fd29a31    	fmul.2d	v17, v17, v18[1]
10003f63c: 4e71d610    	fadd.2d	v16, v16, v17
10003f640: 3dc08ff1    	ldr	q17, [sp, #560]
10003f644: ad4dc933    	ldp	q19, q18, [x9, #432]
10003f648: 4fd39234    	fmul.2d	v20, v17, v19[0]
10003f64c: 4e74d442    	fadd.2d	v2, v2, v20
10003f650: 4fd39a33    	fmul.2d	v19, v17, v19[1]
10003f654: 4e73d463    	fadd.2d	v3, v3, v19
10003f658: 4fd29233    	fmul.2d	v19, v17, v18[0]
10003f65c: 4e73d484    	fadd.2d	v4, v4, v19
10003f660: 4fd29a32    	fmul.2d	v18, v17, v18[1]
10003f664: 4e72d4c6    	fadd.2d	v6, v6, v18
10003f668: 9126c261    	add	x1, x19, #2480
10003f66c: 3ce76832    	ldr	q18, [x1, x7]
10003f670: 4fd29233    	fmul.2d	v19, v17, v18[0]
10003f674: 4e73d4e7    	fadd.2d	v7, v7, v19
10003f678: 4fd29a31    	fmul.2d	v17, v17, v18[1]
10003f67c: 4e71d610    	fadd.2d	v16, v16, v17
10003f680: 3dc093f1    	ldr	q17, [sp, #576]
10003f684: ad524933    	ldp	q19, q18, [x9, #576]
10003f688: 4fd39234    	fmul.2d	v20, v17, v19[0]
10003f68c: 4e74d442    	fadd.2d	v2, v2, v20
10003f690: 4fd39a33    	fmul.2d	v19, v17, v19[1]
10003f694: 4e73d463    	fadd.2d	v3, v3, v19
10003f698: 4fd29233    	fmul.2d	v19, v17, v18[0]
10003f69c: 4e73d484    	fadd.2d	v4, v4, v19
10003f6a0: 4fd29a32    	fmul.2d	v18, v17, v18[1]
10003f6a4: 4e72d4c6    	fadd.2d	v6, v6, v18
10003f6a8: 91290261    	add	x1, x19, #2624
10003f6ac: 3ce76832    	ldr	q18, [x1, x7]
10003f6b0: 4fd29233    	fmul.2d	v19, v17, v18[0]
10003f6b4: 4e73d4e7    	fadd.2d	v7, v7, v19
10003f6b8: 4fd29a31    	fmul.2d	v17, v17, v18[1]
10003f6bc: 4e71d610    	fadd.2d	v16, v16, v17
10003f6c0: 3dc097f1    	ldr	q17, [sp, #592]
10003f6c4: ad56c933    	ldp	q19, q18, [x9, #720]
10003f6c8: 4fd39234    	fmul.2d	v20, v17, v19[0]
10003f6cc: 4e74d442    	fadd.2d	v2, v2, v20
10003f6d0: 4fd39a33    	fmul.2d	v19, v17, v19[1]
10003f6d4: 4e73d463    	fadd.2d	v3, v3, v19
10003f6d8: 4fd29233    	fmul.2d	v19, v17, v18[0]
10003f6dc: 4e73d484    	fadd.2d	v4, v4, v19
10003f6e0: 4fd29a32    	fmul.2d	v18, v17, v18[1]
10003f6e4: 4e72d4c6    	fadd.2d	v6, v6, v18
10003f6e8: 912b4261    	add	x1, x19, #2768
10003f6ec: 3ce76832    	ldr	q18, [x1, x7]
10003f6f0: 4fd29233    	fmul.2d	v19, v17, v18[0]
10003f6f4: 4e73d4e7    	fadd.2d	v7, v7, v19
10003f6f8: 4fd29a31    	fmul.2d	v17, v17, v18[1]
10003f6fc: 4e71d610    	fadd.2d	v16, v16, v17
10003f700: 3dc09bf1    	ldr	q17, [sp, #608]
10003f704: ad5b4933    	ldp	q19, q18, [x9, #864]
10003f708: 4fd39234    	fmul.2d	v20, v17, v19[0]
10003f70c: 4e74d442    	fadd.2d	v2, v2, v20
10003f710: 4fd39a33    	fmul.2d	v19, v17, v19[1]
10003f714: 4e73d463    	fadd.2d	v3, v3, v19
10003f718: 4fd29233    	fmul.2d	v19, v17, v18[0]
10003f71c: 4e73d484    	fadd.2d	v4, v4, v19
10003f720: 4fd29a32    	fmul.2d	v18, v17, v18[1]
10003f724: 4e72d4c6    	fadd.2d	v6, v6, v18
10003f728: 912d8261    	add	x1, x19, #2912
10003f72c: 3ce76832    	ldr	q18, [x1, x7]
10003f730: 4fd29233    	fmul.2d	v19, v17, v18[0]
10003f734: 4e73d4e7    	fadd.2d	v7, v7, v19
10003f738: 4fd29a31    	fmul.2d	v17, v17, v18[1]
10003f73c: 4e71d610    	fadd.2d	v16, v16, v17
10003f740: 3dc09ff1    	ldr	q17, [sp, #624]
10003f744: 912f4101    	add	x1, x8, #3024
10003f748: ad404c32    	ldp	q18, q19, [x1]
10003f74c: 4fd29234    	fmul.2d	v20, v17, v18[0]
10003f750: 4e74d442    	fadd.2d	v2, v2, v20
10003f754: 4fd29a32    	fmul.2d	v18, v17, v18[1]
10003f758: 4e72d472    	fadd.2d	v18, v3, v18
10003f75c: 4fd39223    	fmul.2d	v3, v17, v19[0]
10003f760: 4e63d483    	fadd.2d	v3, v4, v3
10003f764: 4fd39a24    	fmul.2d	v4, v17, v19[1]
10003f768: 4e64d4c4    	fadd.2d	v4, v6, v4
10003f76c: 912fc261    	add	x1, x19, #3056
10003f770: 3ce76833    	ldr	q19, [x1, x7]
10003f774: 4fd39226    	fmul.2d	v6, v17, v19[0]
10003f778: 4e66d4e6    	fadd.2d	v6, v7, v6
10003f77c: 4fd39a27    	fmul.2d	v7, v17, v19[1]
10003f780: 4e67d607    	fadd.2d	v7, v16, v7
10003f784: 6e62dc02    	fmul.2d	v2, v0, v2
10003f788: 6e72dc10    	fmul.2d	v16, v0, v18
10003f78c: 8b0510c1    	add	x1, x6, x5, lsl #4
10003f790: ad004022    	stp	q2, q16, [x1]
10003f794: 6e63dc02    	fmul.2d	v2, v0, v3
10003f798: 6e64dc03    	fmul.2d	v3, v0, v4
10003f79c: ad010c22    	stp	q2, q3, [x1, #32]
10003f7a0: 6e66dc02    	fmul.2d	v2, v0, v6
10003f7a4: 6e67dc03    	fmul.2d	v3, v0, v7
10003f7a8: ad020c22    	stp	q2, q3, [x1, #64]
10003f7ac: 910018a5    	add	x5, x5, #6
10003f7b0: f10048bf    	cmp	x5, #18
10003f7b4: 54ffd1e3    	b.lo	0x10003f1f0 <_mech_compact_borrowed_f64_packet_v1+0x1f0>
10003f7b8: d2800005    	mov	x5, #0
10003f7bc: 3cc003e2    	ldur	q2, [sp]
10003f7c0: d37df0a6    	lsl	x6, x5, #3
10003f7c4: 8b050e87    	add	x7, x20, x5, lsl #3
10003f7c8: ad401ce4    	ldp	q4, q7, [x7]
10003f7cc: 4fc49043    	fmul.2d	v3, v2, v4[0]
10003f7d0: 4e63d4a3    	fadd.2d	v3, v5, v3
10003f7d4: 4fc49844    	fmul.2d	v4, v2, v4[1]
10003f7d8: 4e64d4a4    	fadd.2d	v4, v5, v4
10003f7dc: 4fc79046    	fmul.2d	v6, v2, v7[0]
10003f7e0: 4e66d4a6    	fadd.2d	v6, v5, v6
10003f7e4: 4fc79847    	fmul.2d	v7, v2, v7[1]
10003f7e8: 4e67d4a7    	fadd.2d	v7, v5, v7
10003f7ec: ad414cf1    	ldp	q17, q19, [x7, #32]
10003f7f0: 4fd19050    	fmul.2d	v16, v2, v17[0]
10003f7f4: 4e70d4b0    	fadd.2d	v16, v5, v16
10003f7f8: 4fd19851    	fmul.2d	v17, v2, v17[1]
10003f7fc: 4e71d4b1    	fadd.2d	v17, v5, v17
10003f800: 4fd39052    	fmul.2d	v18, v2, v19[0]
10003f804: 4e72d4b2    	fadd.2d	v18, v5, v18
10003f808: 4fd39842    	fmul.2d	v2, v2, v19[1]
10003f80c: 4e62d4a2    	fadd.2d	v2, v5, v2
10003f810: 3cc103f3    	ldur	q19, [sp, #16]
10003f814: ad4650f5    	ldp	q21, q20, [x7, #192]
10003f818: 4fd59276    	fmul.2d	v22, v19, v21[0]
10003f81c: 4e76d463    	fadd.2d	v3, v3, v22
10003f820: 4fd59a75    	fmul.2d	v21, v19, v21[1]
10003f824: 4e75d484    	fadd.2d	v4, v4, v21
10003f828: 4fd49275    	fmul.2d	v21, v19, v20[0]
10003f82c: 4e75d4c6    	fadd.2d	v6, v6, v21
10003f830: 4fd49a74    	fmul.2d	v20, v19, v20[1]
10003f834: 4e74d4e7    	fadd.2d	v7, v7, v20
10003f838: ad4750f5    	ldp	q21, q20, [x7, #224]
10003f83c: 4fd59276    	fmul.2d	v22, v19, v21[0]
10003f840: 4e76d610    	fadd.2d	v16, v16, v22
10003f844: 4fd59a75    	fmul.2d	v21, v19, v21[1]
10003f848: 4e75d631    	fadd.2d	v17, v17, v21
10003f84c: 4fd49275    	fmul.2d	v21, v19, v20[0]
10003f850: 4e75d652    	fadd.2d	v18, v18, v21
10003f854: 4fd49a73    	fmul.2d	v19, v19, v20[1]
10003f858: 4e73d442    	fadd.2d	v2, v2, v19
10003f85c: 3cc203f3    	ldur	q19, [sp, #32]
10003f860: ad4c50f5    	ldp	q21, q20, [x7, #384]
10003f864: 4fd59276    	fmul.2d	v22, v19, v21[0]
10003f868: 4e76d463    	fadd.2d	v3, v3, v22
10003f86c: 4fd59a75    	fmul.2d	v21, v19, v21[1]
10003f870: 4e75d484    	fadd.2d	v4, v4, v21
10003f874: 4fd49275    	fmul.2d	v21, v19, v20[0]
10003f878: 4e75d4c6    	fadd.2d	v6, v6, v21
10003f87c: 4fd49a74    	fmul.2d	v20, v19, v20[1]
10003f880: 4e74d4e7    	fadd.2d	v7, v7, v20
10003f884: ad4d50f5    	ldp	q21, q20, [x7, #416]
10003f888: 4fd59276    	fmul.2d	v22, v19, v21[0]
10003f88c: 4e76d610    	fadd.2d	v16, v16, v22
10003f890: 4fd59a75    	fmul.2d	v21, v19, v21[1]
10003f894: 4e75d631    	fadd.2d	v17, v17, v21
10003f898: 4fd49275    	fmul.2d	v21, v19, v20[0]
10003f89c: 4e75d652    	fadd.2d	v18, v18, v21
10003f8a0: 4fd49a73    	fmul.2d	v19, v19, v20[1]
10003f8a4: 4e73d442    	fadd.2d	v2, v2, v19
10003f8a8: 3cc303f3    	ldur	q19, [sp, #48]
10003f8ac: ad5250f5    	ldp	q21, q20, [x7, #576]
10003f8b0: 4fd59276    	fmul.2d	v22, v19, v21[0]
10003f8b4: 4e76d463    	fadd.2d	v3, v3, v22
10003f8b8: 4fd59a75    	fmul.2d	v21, v19, v21[1]
10003f8bc: 4e75d484    	fadd.2d	v4, v4, v21
10003f8c0: 4fd49275    	fmul.2d	v21, v19, v20[0]
10003f8c4: 4e75d4c6    	fadd.2d	v6, v6, v21
10003f8c8: 4fd49a74    	fmul.2d	v20, v19, v20[1]
10003f8cc: 4e74d4e7    	fadd.2d	v7, v7, v20
10003f8d0: ad5350f5    	ldp	q21, q20, [x7, #608]
10003f8d4: 4fd59276    	fmul.2d	v22, v19, v21[0]
10003f8d8: 4e76d610    	fadd.2d	v16, v16, v22
10003f8dc: 4fd59a75    	fmul.2d	v21, v19, v21[1]
10003f8e0: 4e75d631    	fadd.2d	v17, v17, v21
10003f8e4: 4fd49275    	fmul.2d	v21, v19, v20[0]
10003f8e8: 4e75d652    	fadd.2d	v18, v18, v21
10003f8ec: 4fd49a73    	fmul.2d	v19, v19, v20[1]
10003f8f0: 4e73d442    	fadd.2d	v2, v2, v19
10003f8f4: 3cc403f3    	ldur	q19, [sp, #64]
10003f8f8: ad5850f5    	ldp	q21, q20, [x7, #768]
10003f8fc: 4fd59276    	fmul.2d	v22, v19, v21[0]
10003f900: 4e76d463    	fadd.2d	v3, v3, v22
10003f904: 4fd59a75    	fmul.2d	v21, v19, v21[1]
10003f908: 4e75d484    	fadd.2d	v4, v4, v21
10003f90c: 4fd49275    	fmul.2d	v21, v19, v20[0]
10003f910: 4e75d4c6    	fadd.2d	v6, v6, v21
10003f914: 4fd49a74    	fmul.2d	v20, v19, v20[1]
10003f918: 4e74d4e7    	fadd.2d	v7, v7, v20
10003f91c: ad5950f5    	ldp	q21, q20, [x7, #800]
10003f920: 4fd59276    	fmul.2d	v22, v19, v21[0]
10003f924: 4e76d610    	fadd.2d	v16, v16, v22
10003f928: 4fd59a75    	fmul.2d	v21, v19, v21[1]
10003f92c: 4e75d631    	fadd.2d	v17, v17, v21
10003f930: 4fd49275    	fmul.2d	v21, v19, v20[0]
10003f934: 4e75d652    	fadd.2d	v18, v18, v21
10003f938: 4fd49a73    	fmul.2d	v19, v19, v20[1]
10003f93c: 4e73d453    	fadd.2d	v19, v2, v19
10003f940: 3cc503f4    	ldur	q20, [sp, #80]
10003f944: ad5e54f6    	ldp	q22, q21, [x7, #960]
10003f948: 4fd69282    	fmul.2d	v2, v20, v22[0]
10003f94c: 4e62d462    	fadd.2d	v2, v3, v2
10003f950: 4fd69a83    	fmul.2d	v3, v20, v22[1]
10003f954: 4e63d483    	fadd.2d	v3, v4, v3
10003f958: 4fd59284    	fmul.2d	v4, v20, v21[0]
10003f95c: 4e64d4c4    	fadd.2d	v4, v6, v4
10003f960: 4fd59a86    	fmul.2d	v6, v20, v21[1]
10003f964: 4e66d4e6    	fadd.2d	v6, v7, v6
10003f968: ad5f54f6    	ldp	q22, q21, [x7, #992]
10003f96c: 4fd69287    	fmul.2d	v7, v20, v22[0]
10003f970: 4e67d607    	fadd.2d	v7, v16, v7
10003f974: 4fd69a90    	fmul.2d	v16, v20, v22[1]
10003f978: 4e70d630    	fadd.2d	v16, v17, v16
10003f97c: 4fd59291    	fmul.2d	v17, v20, v21[0]
10003f980: 4e71d651    	fadd.2d	v17, v18, v17
10003f984: 4fd59a92    	fmul.2d	v18, v20, v21[1]
10003f988: 4e72d672    	fadd.2d	v18, v19, v18
10003f98c: 3cc603f3    	ldur	q19, [sp, #96]
10003f990: 911200e8    	add	x8, x7, #1152
10003f994: ad405115    	ldp	q21, q20, [x8]
10003f998: 4fd59276    	fmul.2d	v22, v19, v21[0]
10003f99c: 4e76d442    	fadd.2d	v2, v2, v22
10003f9a0: 4fd59a75    	fmul.2d	v21, v19, v21[1]
10003f9a4: 4e75d463    	fadd.2d	v3, v3, v21
10003f9a8: 4fd49275    	fmul.2d	v21, v19, v20[0]
10003f9ac: 4e75d484    	fadd.2d	v4, v4, v21
10003f9b0: 4fd49a74    	fmul.2d	v20, v19, v20[1]
10003f9b4: 4e74d4c6    	fadd.2d	v6, v6, v20
10003f9b8: ad415115    	ldp	q21, q20, [x8, #32]
10003f9bc: 4fd59276    	fmul.2d	v22, v19, v21[0]
10003f9c0: 4e76d4e7    	fadd.2d	v7, v7, v22
10003f9c4: 4fd59a75    	fmul.2d	v21, v19, v21[1]
10003f9c8: 4e75d610    	fadd.2d	v16, v16, v21
10003f9cc: 4fd49275    	fmul.2d	v21, v19, v20[0]
10003f9d0: 4e75d631    	fadd.2d	v17, v17, v21
10003f9d4: 4fd49a73    	fmul.2d	v19, v19, v20[1]
10003f9d8: 4e73d652    	fadd.2d	v18, v18, v19
10003f9dc: 3cc703f3    	ldur	q19, [sp, #112]
10003f9e0: ad465115    	ldp	q21, q20, [x8, #192]
10003f9e4: 4fd59276    	fmul.2d	v22, v19, v21[0]
10003f9e8: 4e76d442    	fadd.2d	v2, v2, v22
10003f9ec: 4fd59a75    	fmul.2d	v21, v19, v21[1]
10003f9f0: 4e75d463    	fadd.2d	v3, v3, v21
10003f9f4: 4fd49275    	fmul.2d	v21, v19, v20[0]
10003f9f8: 4e75d484    	fadd.2d	v4, v4, v21
10003f9fc: 4fd49a74    	fmul.2d	v20, v19, v20[1]
10003fa00: 4e74d4c6    	fadd.2d	v6, v6, v20
10003fa04: ad475115    	ldp	q21, q20, [x8, #224]
10003fa08: 4fd59276    	fmul.2d	v22, v19, v21[0]
10003fa0c: 4e76d4e7    	fadd.2d	v7, v7, v22
10003fa10: 4fd59a75    	fmul.2d	v21, v19, v21[1]
10003fa14: 4e75d610    	fadd.2d	v16, v16, v21
10003fa18: 4fd49275    	fmul.2d	v21, v19, v20[0]
10003fa1c: 4e75d631    	fadd.2d	v17, v17, v21
10003fa20: 4fd49a73    	fmul.2d	v19, v19, v20[1]
10003fa24: 4e73d652    	fadd.2d	v18, v18, v19
10003fa28: 3cc803f3    	ldur	q19, [sp, #128]
10003fa2c: ad4c5115    	ldp	q21, q20, [x8, #384]
10003fa30: 4fd59276    	fmul.2d	v22, v19, v21[0]
10003fa34: 4e76d442    	fadd.2d	v2, v2, v22
10003fa38: 4fd59a75    	fmul.2d	v21, v19, v21[1]
10003fa3c: 4e75d463    	fadd.2d	v3, v3, v21
10003fa40: 4fd49275    	fmul.2d	v21, v19, v20[0]
10003fa44: 4e75d484    	fadd.2d	v4, v4, v21
10003fa48: 4fd49a74    	fmul.2d	v20, v19, v20[1]
10003fa4c: 4e74d4c6    	fadd.2d	v6, v6, v20
10003fa50: ad4d5115    	ldp	q21, q20, [x8, #416]
10003fa54: 4fd59276    	fmul.2d	v22, v19, v21[0]
10003fa58: 4e76d4e7    	fadd.2d	v7, v7, v22
10003fa5c: 4fd59a75    	fmul.2d	v21, v19, v21[1]
10003fa60: 4e75d610    	fadd.2d	v16, v16, v21
10003fa64: 4fd49275    	fmul.2d	v21, v19, v20[0]
10003fa68: 4e75d631    	fadd.2d	v17, v17, v21
10003fa6c: 4fd49a73    	fmul.2d	v19, v19, v20[1]
10003fa70: 4e73d652    	fadd.2d	v18, v18, v19
10003fa74: 3cc903f3    	ldur	q19, [sp, #144]
10003fa78: ad525115    	ldp	q21, q20, [x8, #576]
10003fa7c: 4fd59276    	fmul.2d	v22, v19, v21[0]
10003fa80: 4e76d442    	fadd.2d	v2, v2, v22
10003fa84: 4fd59a75    	fmul.2d	v21, v19, v21[1]
10003fa88: 4e75d463    	fadd.2d	v3, v3, v21
10003fa8c: 4fd49275    	fmul.2d	v21, v19, v20[0]
10003fa90: 4e75d484    	fadd.2d	v4, v4, v21
10003fa94: 4fd49a74    	fmul.2d	v20, v19, v20[1]
10003fa98: 4e74d4c6    	fadd.2d	v6, v6, v20
10003fa9c: ad535115    	ldp	q21, q20, [x8, #608]
10003faa0: 4fd59276    	fmul.2d	v22, v19, v21[0]
10003faa4: 4e76d4e7    	fadd.2d	v7, v7, v22
10003faa8: 4fd59a75    	fmul.2d	v21, v19, v21[1]
10003faac: 4e75d610    	fadd.2d	v16, v16, v21
10003fab0: 4fd49275    	fmul.2d	v21, v19, v20[0]
10003fab4: 4e75d631    	fadd.2d	v17, v17, v21
10003fab8: 4fd49a73    	fmul.2d	v19, v19, v20[1]
10003fabc: 4e73d652    	fadd.2d	v18, v18, v19
10003fac0: 3cca03f3    	ldur	q19, [sp, #160]
10003fac4: ad585115    	ldp	q21, q20, [x8, #768]
10003fac8: 4fd59276    	fmul.2d	v22, v19, v21[0]
10003facc: 4e76d442    	fadd.2d	v2, v2, v22
10003fad0: 4fd59a75    	fmul.2d	v21, v19, v21[1]
10003fad4: 4e75d463    	fadd.2d	v3, v3, v21
10003fad8: 4fd49275    	fmul.2d	v21, v19, v20[0]
10003fadc: 4e75d484    	fadd.2d	v4, v4, v21
10003fae0: 4fd49a74    	fmul.2d	v20, v19, v20[1]
10003fae4: 4e74d4c6    	fadd.2d	v6, v6, v20
10003fae8: ad595115    	ldp	q21, q20, [x8, #800]
10003faec: 4fd59276    	fmul.2d	v22, v19, v21[0]
10003faf0: 4e76d4e7    	fadd.2d	v7, v7, v22
10003faf4: 4fd59a75    	fmul.2d	v21, v19, v21[1]
10003faf8: 4e75d610    	fadd.2d	v16, v16, v21
10003fafc: 4fd49275    	fmul.2d	v21, v19, v20[0]
10003fb00: 4e75d631    	fadd.2d	v17, v17, v21
10003fb04: 4fd49a73    	fmul.2d	v19, v19, v20[1]
10003fb08: 4e73d652    	fadd.2d	v18, v18, v19
10003fb0c: 3ccb03f3    	ldur	q19, [sp, #176]
10003fb10: ad5e5115    	ldp	q21, q20, [x8, #960]
10003fb14: 4fd5927f    	fmul.2d	v31, v19, v21[0]
10003fb18: 4e7fd45f    	fadd.2d	v31, v2, v31
10003fb1c: 4fd59a62    	fmul.2d	v2, v19, v21[1]
10003fb20: 4e62d462    	fadd.2d	v2, v3, v2
10003fb24: 4fd49263    	fmul.2d	v3, v19, v20[0]
10003fb28: 4e63d483    	fadd.2d	v3, v4, v3
10003fb2c: 4fd49a64    	fmul.2d	v4, v19, v20[1]
10003fb30: 4e64d4c4    	fadd.2d	v4, v6, v4
10003fb34: ad5f5106    	ldp	q6, q20, [x8, #992]
10003fb38: 4fc6927e    	fmul.2d	v30, v19, v6[0]
10003fb3c: 4e7ed4fe    	fadd.2d	v30, v7, v30
10003fb40: 4fc69a66    	fmul.2d	v6, v19, v6[1]
10003fb44: 4e66d606    	fadd.2d	v6, v16, v6
10003fb48: 4fd49267    	fmul.2d	v7, v19, v20[0]
10003fb4c: 4e67d627    	fadd.2d	v7, v17, v7
10003fb50: 4fd49a70    	fmul.2d	v16, v19, v20[1]
10003fb54: 4e70d650    	fadd.2d	v16, v18, v16
10003fb58: 3ccc03f1    	ldur	q17, [sp, #192]
10003fb5c: 912400e7    	add	x7, x7, #2304
10003fb60: ad4048f3    	ldp	q19, q18, [x7]
10003fb64: 4fd3923d    	fmul.2d	v29, v17, v19[0]
10003fb68: 4e7dd7fd    	fadd.2d	v29, v31, v29
10003fb6c: 4fd39a3f    	fmul.2d	v31, v17, v19[1]
10003fb70: 4e7fd45f    	fadd.2d	v31, v2, v31
10003fb74: 4fd29222    	fmul.2d	v2, v17, v18[0]
10003fb78: 4e62d462    	fadd.2d	v2, v3, v2
10003fb7c: 4fd29a23    	fmul.2d	v3, v17, v18[1]
10003fb80: 4e63d483    	fadd.2d	v3, v4, v3
10003fb84: ad4148e4    	ldp	q4, q18, [x7, #32]
10003fb88: 4fc4923c    	fmul.2d	v28, v17, v4[0]
10003fb8c: 4e7cd7dc    	fadd.2d	v28, v30, v28
10003fb90: 4fc49a3e    	fmul.2d	v30, v17, v4[1]
10003fb94: 4e7ed4de    	fadd.2d	v30, v6, v30
10003fb98: 4fd29224    	fmul.2d	v4, v17, v18[0]
10003fb9c: 4e64d4e4    	fadd.2d	v4, v7, v4
10003fba0: 4fd29a26    	fmul.2d	v6, v17, v18[1]
10003fba4: 4e66d606    	fadd.2d	v6, v16, v6
10003fba8: 3ccd03e7    	ldur	q7, [sp, #208]
10003fbac: ad4640f1    	ldp	q17, q16, [x7, #192]
10003fbb0: 4fd190fb    	fmul.2d	v27, v7, v17[0]
10003fbb4: 4e7bd7bb    	fadd.2d	v27, v29, v27
10003fbb8: 4fd198fd    	fmul.2d	v29, v7, v17[1]
10003fbbc: 4e7dd7fd    	fadd.2d	v29, v31, v29
10003fbc0: 4fd090ff    	fmul.2d	v31, v7, v16[0]
10003fbc4: 4e7fd45f    	fadd.2d	v31, v2, v31
10003fbc8: 4fd098e2    	fmul.2d	v2, v7, v16[1]
10003fbcc: 4e62d462    	fadd.2d	v2, v3, v2
10003fbd0: ad470cf0    	ldp	q16, q3, [x7, #224]
10003fbd4: 4fd090fa    	fmul.2d	v26, v7, v16[0]
10003fbd8: 4e7ad79a    	fadd.2d	v26, v28, v26
10003fbdc: 4fd098fc    	fmul.2d	v28, v7, v16[1]
10003fbe0: 4e7cd7dc    	fadd.2d	v28, v30, v28
10003fbe4: 4fc390fe    	fmul.2d	v30, v7, v3[0]
10003fbe8: 4e7ed49e    	fadd.2d	v30, v4, v30
10003fbec: 4fc398e3    	fmul.2d	v3, v7, v3[1]
10003fbf0: 4e63d4c3    	fadd.2d	v3, v6, v3
10003fbf4: 3cce03e4    	ldur	q4, [sp, #224]
10003fbf8: ad4c18e7    	ldp	q7, q6, [x7, #384]
10003fbfc: 4fc79099    	fmul.2d	v25, v4, v7[0]
10003fc00: 4e79d779    	fadd.2d	v25, v27, v25
10003fc04: 4fc7989b    	fmul.2d	v27, v4, v7[1]
10003fc08: 4e7bd7bb    	fadd.2d	v27, v29, v27
10003fc0c: 4fc6909d    	fmul.2d	v29, v4, v6[0]
10003fc10: 4e7dd7fd    	fadd.2d	v29, v31, v29
10003fc14: 4fc6989f    	fmul.2d	v31, v4, v6[1]
10003fc18: 4e7fd45f    	fadd.2d	v31, v2, v31
10003fc1c: ad4d08e6    	ldp	q6, q2, [x7, #416]
10003fc20: 4fc69098    	fmul.2d	v24, v4, v6[0]
10003fc24: 4e78d758    	fadd.2d	v24, v26, v24
10003fc28: 4fc6989a    	fmul.2d	v26, v4, v6[1]
10003fc2c: 4e7ad79a    	fadd.2d	v26, v28, v26
10003fc30: 4fc2909c    	fmul.2d	v28, v4, v2[0]
10003fc34: 4e7cd7dc    	fadd.2d	v28, v30, v28
10003fc38: 4fc2989e    	fmul.2d	v30, v4, v2[1]
10003fc3c: 4e7ed47e    	fadd.2d	v30, v3, v30
10003fc40: 3ccf03e2    	ldur	q2, [sp, #240]
10003fc44: ad520ce4    	ldp	q4, q3, [x7, #576]
10003fc48: 4fc49057    	fmul.2d	v23, v2, v4[0]
10003fc4c: 4e77d737    	fadd.2d	v23, v25, v23
10003fc50: 4fc49859    	fmul.2d	v25, v2, v4[1]
10003fc54: 4e79d779    	fadd.2d	v25, v27, v25
10003fc58: 4fc3905b    	fmul.2d	v27, v2, v3[0]
10003fc5c: 4e7bd7bb    	fadd.2d	v27, v29, v27
10003fc60: 4fc3985d    	fmul.2d	v29, v2, v3[1]
10003fc64: 4e7dd7fd    	fadd.2d	v29, v31, v29
10003fc68: ad537ce3    	ldp	q3, q31, [x7, #608]
10003fc6c: 4fc39056    	fmul.2d	v22, v2, v3[0]
10003fc70: 4e76d716    	fadd.2d	v22, v24, v22
10003fc74: 4fc39858    	fmul.2d	v24, v2, v3[1]
10003fc78: 4e78d758    	fadd.2d	v24, v26, v24
10003fc7c: 4fdf905a    	fmul.2d	v26, v2, v31[0]
10003fc80: 4e7ad79a    	fadd.2d	v26, v28, v26
10003fc84: 4fdf985c    	fmul.2d	v28, v2, v31[1]
10003fc88: 4e7cd7dc    	fadd.2d	v28, v30, v28
10003fc8c: 3dc043fe    	ldr	q30, [sp, #256]
10003fc90: ad587ce2    	ldp	q2, q31, [x7, #768]
10003fc94: 4fc293d5    	fmul.2d	v21, v30, v2[0]
10003fc98: 4e75d6f5    	fadd.2d	v21, v23, v21
10003fc9c: 4fc29bd7    	fmul.2d	v23, v30, v2[1]
10003fca0: 4e77d737    	fadd.2d	v23, v25, v23
10003fca4: 4fdf93d9    	fmul.2d	v25, v30, v31[0]
10003fca8: 4e79d779    	fadd.2d	v25, v27, v25
10003fcac: 4fdf9bdb    	fmul.2d	v27, v30, v31[1]
10003fcb0: 4e7bd7bb    	fadd.2d	v27, v29, v27
10003fcb4: ad597cfd    	ldp	q29, q31, [x7, #800]
10003fcb8: 4fdd93d4    	fmul.2d	v20, v30, v29[0]
10003fcbc: 4e74d6d4    	fadd.2d	v20, v22, v20
10003fcc0: 4fdd9bd6    	fmul.2d	v22, v30, v29[1]
10003fcc4: 4e76d71d    	fadd.2d	v29, v24, v22
10003fcc8: 4fdf93d6    	fmul.2d	v22, v30, v31[0]
10003fccc: 4e76d75a    	fadd.2d	v26, v26, v22
10003fcd0: 4fdf9bd6    	fmul.2d	v22, v30, v31[1]
10003fcd4: 4e76d79c    	fadd.2d	v28, v28, v22
10003fcd8: 3dc047fe    	ldr	q30, [sp, #272]
10003fcdc: ad5e7cf3    	ldp	q19, q31, [x7, #960]
10003fce0: 4fd393d6    	fmul.2d	v22, v30, v19[0]
10003fce4: 4e76d6b6    	fadd.2d	v22, v21, v22
10003fce8: 4fd39bd3    	fmul.2d	v19, v30, v19[1]
10003fcec: 4e73d6f8    	fadd.2d	v24, v23, v19
10003fcf0: 4fdf93d3    	fmul.2d	v19, v30, v31[0]
10003fcf4: 4e73d737    	fadd.2d	v23, v25, v19
10003fcf8: 4fdf9bd3    	fmul.2d	v19, v30, v31[1]
10003fcfc: 4e73d779    	fadd.2d	v25, v27, v19
10003fd00: ad5f54f3    	ldp	q19, q21, [x7, #992]
10003fd04: 4fd393d2    	fmul.2d	v18, v30, v19[0]
10003fd08: 4e72d692    	fadd.2d	v18, v20, v18
10003fd0c: 4fd39bd3    	fmul.2d	v19, v30, v19[1]
10003fd10: 4e73d7b4    	fadd.2d	v20, v29, v19
10003fd14: 4fd593d3    	fmul.2d	v19, v30, v21[0]
10003fd18: 4e73d753    	fadd.2d	v19, v26, v19
10003fd1c: 4fd59bd5    	fmul.2d	v21, v30, v21[1]
10003fd20: 4e75d795    	fadd.2d	v21, v28, v21
10003fd24: 3ce66aba    	ldr	q26, [x21, x6]
10003fd28: 910008a1    	add	x1, x5, #2
10003fd2c: d37df021    	lsl	x1, x1, #3
10003fd30: 3ce16abb    	ldr	q27, [x21, x1]
10003fd34: 4ed81adc    	uzp1.2d	v28, v22, v24
10003fd38: 6e7adc3a    	fmul.2d	v26, v1, v26
10003fd3c: 4e7ad79a    	fadd.2d	v26, v28, v26
10003fd40: 4ed91afc    	uzp1.2d	v28, v23, v25
10003fd44: 6e7bdc3b    	fmul.2d	v27, v1, v27
10003fd48: 4e7bd79b    	fadd.2d	v27, v28, v27
10003fd4c: 8b050c81    	add	x1, x4, x5, lsl #3
10003fd50: ad006c3a    	stp	q26, q27, [x1]
10003fd54: 910060a1    	add	x1, x5, #24
10003fd58: d37df026    	lsl	x6, x1, #3
10003fd5c: 3ce66aba    	ldr	q26, [x21, x6]
10003fd60: 910068a6    	add	x6, x5, #26
10003fd64: d37df0c6    	lsl	x6, x6, #3
10003fd68: 3ce66abb    	ldr	q27, [x21, x6]
10003fd6c: 4ed85ad6    	uzp2.2d	v22, v22, v24
10003fd70: 6e7adc38    	fmul.2d	v24, v1, v26
10003fd74: 4e78d6d6    	fadd.2d	v22, v22, v24
10003fd78: 4ed95af7    	uzp2.2d	v23, v23, v25
10003fd7c: 6e7bdc38    	fmul.2d	v24, v1, v27
10003fd80: 4e78d6f7    	fadd.2d	v23, v23, v24
10003fd84: 8b010c81    	add	x1, x4, x1, lsl #3
10003fd88: ad005c36    	stp	q22, q23, [x1]
10003fd8c: 910010a1    	add	x1, x5, #4
10003fd90: d37df026    	lsl	x6, x1, #3
10003fd94: 3ce66ab6    	ldr	q22, [x21, x6]
10003fd98: 910018a6    	add	x6, x5, #6
10003fd9c: d37df0c6    	lsl	x6, x6, #3
10003fda0: 3ce66ab7    	ldr	q23, [x21, x6]
10003fda4: 4ed41a58    	uzp1.2d	v24, v18, v20
10003fda8: 6e76dc36    	fmul.2d	v22, v1, v22
10003fdac: 4e76d716    	fadd.2d	v22, v24, v22
10003fdb0: 4ed51a78    	uzp1.2d	v24, v19, v21
10003fdb4: 6e77dc37    	fmul.2d	v23, v1, v23
10003fdb8: 4e77d717    	fadd.2d	v23, v24, v23
10003fdbc: 8b010c81    	add	x1, x4, x1, lsl #3
10003fdc0: ad005c36    	stp	q22, q23, [x1]
10003fdc4: 910070a1    	add	x1, x5, #28
10003fdc8: d37df026    	lsl	x6, x1, #3
10003fdcc: 3ce66ab6    	ldr	q22, [x21, x6]
10003fdd0: 910078a6    	add	x6, x5, #30
10003fdd4: d37df0c6    	lsl	x6, x6, #3
10003fdd8: 3ce66ab7    	ldr	q23, [x21, x6]
10003fddc: 4ed45a58    	uzp2.2d	v24, v18, v20
10003fde0: 6e76dc36    	fmul.2d	v22, v1, v22
10003fde4: 4e76d716    	fadd.2d	v22, v24, v22
10003fde8: 4ed55a75    	uzp2.2d	v21, v19, v21
10003fdec: 6e77dc37    	fmul.2d	v23, v1, v23
10003fdf0: 4e77d6b5    	fadd.2d	v21, v21, v23
10003fdf4: 8b010c81    	add	x1, x4, x1, lsl #3
10003fdf8: ad005436    	stp	q22, q21, [x1]
10003fdfc: 910020a5    	add	x5, x5, #8
10003fe00: f10060bf    	cmp	x5, #24
10003fe04: 54ffcdc3    	b.lo	0x10003f7bc <_mech_compact_borrowed_f64_packet_v1+0x7bc>
10003fe08: d1000442    	sub	x2, x2, #1
10003fe0c: 910582d6    	add	x22, x22, #352
10003fe10: 91060084    	add	x4, x4, #384
10003fe14: 910602b5    	add	x21, x21, #384
10003fe18: b5ff9782    	cbnz	x2, 0x10003f108 <_mech_compact_borrowed_f64_packet_v1+0x108>
10003fe1c: aa1903e2    	mov	x2, x25
10003fe20: f9000040    	str	x0, [x2]
10003fe24: d2803000    	mov	x0, #384
10003fe28: f9000440    	str	x0, [x2, #8]
10003fe2c: f9000840    	str	x0, [x2, #16]
10003fe30: d2800200    	mov	x0, #16
10003fe34: f9000c40    	str	x0, [x2, #24]
10003fe38: d2800300    	mov	x0, #24
10003fe3c: f9001040    	str	x0, [x2, #32]
10003fe40: aa0a03e1    	mov	x1, x10
10003fe44: f9001441    	str	x1, [x2, #40]
10003fe48: d2800001    	mov	x1, #0
10003fe4c: aa0103e0    	mov	x0, x1
10003fe50: 910a03ff    	add	sp, sp, #640
10003fe54: a8c153f3    	ldp	x19, x20, [sp], #16
10003fe58: a8c15bf5    	ldp	x21, x22, [sp], #16
10003fe5c: a8c163f7    	ldp	x23, x24, [sp], #16
10003fe60: a8c16bf9    	ldp	x25, x26, [sp], #16
10003fe64: f84107fb    	ldr	x27, [sp], #16
10003fe68: a8c17bfd    	ldp	x29, x30, [sp], #16
10003fe6c: d65f0fff    	retab
10003fe70: 97ffece4    	bl	0x10003b200 <_mech_compact_generic_borrowed_product>
10003fe74: 910a03ff    	add	sp, sp, #640
10003fe78: a8c153f3    	ldp	x19, x20, [sp], #16
10003fe7c: a8c15bf5    	ldp	x21, x22, [sp], #16
10003fe80: a8c163f7    	ldp	x23, x24, [sp], #16
10003fe84: a8c16bf9    	ldp	x25, x26, [sp], #16
10003fe88: f84107fb    	ldr	x27, [sp], #16
10003fe8c: a8c17bfd    	ldp	x29, x30, [sp], #16
10003fe90: d65f0fff    	retab
10003fe94: aa1a03e0    	mov	x0, x26
10003fe98: aa1b03e1    	mov	x1, x27
10003fe9c: aa1903e2    	mov	x2, x25
10003fea0: 17fffff4    	b	0x10003fe70 <_mech_compact_borrowed_f64_packet_v1+0xe70>
10003fea4: aa1903e2    	mov	x2, x25
10003fea8: aa1a03e0    	mov	x0, x26
10003feac: aa1b03e1    	mov	x1, x27
10003feb0: 17fffff0    	b	0x10003fe70 <_mech_compact_borrowed_f64_packet_v1+0xe70>
		...
10003fec0: 00000010    	udf	#16
10003fec4: 00000000    	udf	#0
10003fec8: 00000016    	udf	#22
10003fecc: 00000000    	udf	#0
10003fed0: 00000016    	udf	#22
10003fed4: 00000000    	udf	#0
10003fed8: 00000012    	udf	#18
10003fedc: 00000000    	udf	#0
10003fee0: 00000012    	udf	#18
10003fee4: 00000000    	udf	#0
10003fee8: 00000018    	udf	#24
10003feec: 00000000    	udf	#0
10003fef0: 00000010    	udf	#16
10003fef4: 00000000    	udf	#0
10003fef8: 00000018    	udf	#24
10003fefc: 00000000    	udf	#0
