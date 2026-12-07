
/private/tmp/mech-polybench-unrolled-producer-fixed-offsets/all-entry/2mm/original/worker:	file format mach-o arm64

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
10003f020: d10483ff    	sub	sp, sp, #288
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
10003f068: 9c007144    	ldr	q4, 0x10003fe90 <_mech_compact_borrowed_f64_packet_v1+0xe90>
10003f06c: 6e241c00    	eor.16b	v0, v0, v4
10003f070: 9c007184    	ldr	q4, 0x10003fea0 <_mech_compact_borrowed_f64_packet_v1+0xea0>
10003f074: 6e241c21    	eor.16b	v1, v1, v4
10003f078: 4ea11c00    	orr.16b	v0, v0, v1
10003f07c: 9c0071a1    	ldr	q1, 0x10003feb0 <_mech_compact_borrowed_f64_packet_v1+0xeb0>
10003f080: 6e211c41    	eor.16b	v1, v2, v1
10003f084: 4ea11c00    	orr.16b	v0, v0, v1
10003f088: 9c0071c1    	ldr	q1, 0x10003fec0 <_mech_compact_borrowed_f64_packet_v1+0xec0>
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
10003f0cc: b5006d40    	cbnz	x0, 0x10003fe74 <_mech_compact_borrowed_f64_packet_v1+0xe74>
10003f0d0: d2803001    	mov	x1, #384
10003f0d4: f0fffe02    	adrp	x2, 0x100002000 <_mech_compact_generic_borrowed_product+0x3de0>
10003f0d8: 913af042    	add	x2, x2, #3772
10003f0dc: aa1a03e0    	mov	x0, x26
10003f0e0: d63f0040    	blr	x2
10003f0e4: aa0103eb    	mov	x11, x1
10003f0e8: b4006be0    	cbz	x0, 0x10003fe64 <_mech_compact_borrowed_f64_packet_v1+0xe64>
10003f0ec: d2800102    	mov	x2, #8
10003f0f0: 9e670300    	fmov	d0, x24
10003f0f4: 4e080400    	dup.2d	v0, v0[0]
10003f0f8: 9e6702e1    	fmov	d1, x23
10003f0fc: 4e080421    	dup.2d	v1, v1[0]
10003f100: aa0003e3    	mov	x3, x0
10003f104: d2800004    	mov	x4, #0
10003f108: 4f00e402    	movi.16b	v2, #0
10003f10c: 910003e5    	mov	x5, sp
10003f110: fd4002c3    	ldr	d3, [x22]
10003f114: fd405ac4    	ldr	d4, [x22, #176]
10003f118: 4ec41870    	uzp1.2d	v16, v3, v4
10003f11c: d37df086    	lsl	x6, x4, #3
10003f120: 8b040e67    	add	x7, x19, x4, lsl #3
10003f124: ad4018e4    	ldp	q4, q6, [x7]
10003f128: 4fc49203    	fmul.2d	v3, v16, v4[0]
10003f12c: 4e63d443    	fadd.2d	v3, v2, v3
10003f130: 4fc49a04    	fmul.2d	v4, v16, v4[1]
10003f134: 4e64d444    	fadd.2d	v4, v2, v4
10003f138: 4fc69205    	fmul.2d	v5, v16, v6[0]
10003f13c: 4e65d445    	fadd.2d	v5, v2, v5
10003f140: 4fc69a06    	fmul.2d	v6, v16, v6[1]
10003f144: 4e66d446    	fadd.2d	v6, v2, v6
10003f148: 91008261    	add	x1, x19, #32
10003f14c: 3ce66831    	ldr	q17, [x1, x6]
10003f150: 4fd19207    	fmul.2d	v7, v16, v17[0]
10003f154: 4e67d447    	fadd.2d	v7, v2, v7
10003f158: 4fd19a10    	fmul.2d	v16, v16, v17[1]
10003f15c: 4e70d450    	fadd.2d	v16, v2, v16
10003f160: fd4006d1    	ldr	d17, [x22, #8]
10003f164: fd405ed2    	ldr	d18, [x22, #184]
10003f168: 4ed21a31    	uzp1.2d	v17, v17, v18
10003f16c: ad44c8f3    	ldp	q19, q18, [x7, #144]
10003f170: 4fd39234    	fmul.2d	v20, v17, v19[0]
10003f174: 4e74d463    	fadd.2d	v3, v3, v20
10003f178: 4fd39a33    	fmul.2d	v19, v17, v19[1]
10003f17c: 4e73d484    	fadd.2d	v4, v4, v19
10003f180: 4fd29233    	fmul.2d	v19, v17, v18[0]
10003f184: 4e73d4a5    	fadd.2d	v5, v5, v19
10003f188: 4fd29a32    	fmul.2d	v18, v17, v18[1]
10003f18c: 4e72d4c6    	fadd.2d	v6, v6, v18
10003f190: 9102c261    	add	x1, x19, #176
10003f194: 3ce66832    	ldr	q18, [x1, x6]
10003f198: 4fd29233    	fmul.2d	v19, v17, v18[0]
10003f19c: 4e73d4e7    	fadd.2d	v7, v7, v19
10003f1a0: 4fd29a31    	fmul.2d	v17, v17, v18[1]
10003f1a4: 4e71d610    	fadd.2d	v16, v16, v17
10003f1a8: fd400ad1    	ldr	d17, [x22, #16]
10003f1ac: fd4062d2    	ldr	d18, [x22, #192]
10003f1b0: 4ed21a31    	uzp1.2d	v17, v17, v18
10003f1b4: ad4948f3    	ldp	q19, q18, [x7, #288]
10003f1b8: 4fd39234    	fmul.2d	v20, v17, v19[0]
10003f1bc: 4e74d463    	fadd.2d	v3, v3, v20
10003f1c0: 4fd39a33    	fmul.2d	v19, v17, v19[1]
10003f1c4: 4e73d484    	fadd.2d	v4, v4, v19
10003f1c8: 4fd29233    	fmul.2d	v19, v17, v18[0]
10003f1cc: 4e73d4a5    	fadd.2d	v5, v5, v19
10003f1d0: 4fd29a32    	fmul.2d	v18, v17, v18[1]
10003f1d4: 4e72d4c6    	fadd.2d	v6, v6, v18
10003f1d8: 91050261    	add	x1, x19, #320
10003f1dc: 3ce66832    	ldr	q18, [x1, x6]
10003f1e0: 4fd29233    	fmul.2d	v19, v17, v18[0]
10003f1e4: 4e73d4e7    	fadd.2d	v7, v7, v19
10003f1e8: 4fd29a31    	fmul.2d	v17, v17, v18[1]
10003f1ec: 4e71d610    	fadd.2d	v16, v16, v17
10003f1f0: fd400ed1    	ldr	d17, [x22, #24]
10003f1f4: fd4066d2    	ldr	d18, [x22, #200]
10003f1f8: 4ed21a31    	uzp1.2d	v17, v17, v18
10003f1fc: ad4dc8f3    	ldp	q19, q18, [x7, #432]
10003f200: 4fd39234    	fmul.2d	v20, v17, v19[0]
10003f204: 4e74d463    	fadd.2d	v3, v3, v20
10003f208: 4fd39a33    	fmul.2d	v19, v17, v19[1]
10003f20c: 4e73d484    	fadd.2d	v4, v4, v19
10003f210: 4fd29233    	fmul.2d	v19, v17, v18[0]
10003f214: 4e73d4a5    	fadd.2d	v5, v5, v19
10003f218: 4fd29a32    	fmul.2d	v18, v17, v18[1]
10003f21c: 4e72d4c6    	fadd.2d	v6, v6, v18
10003f220: 91074261    	add	x1, x19, #464
10003f224: 3ce66832    	ldr	q18, [x1, x6]
10003f228: 4fd29233    	fmul.2d	v19, v17, v18[0]
10003f22c: 4e73d4e7    	fadd.2d	v7, v7, v19
10003f230: 4fd29a31    	fmul.2d	v17, v17, v18[1]
10003f234: 4e71d610    	fadd.2d	v16, v16, v17
10003f238: fd4012d1    	ldr	d17, [x22, #32]
10003f23c: fd406ad2    	ldr	d18, [x22, #208]
10003f240: 4ed21a31    	uzp1.2d	v17, v17, v18
10003f244: ad5248f3    	ldp	q19, q18, [x7, #576]
10003f248: 4fd39234    	fmul.2d	v20, v17, v19[0]
10003f24c: 4e74d463    	fadd.2d	v3, v3, v20
10003f250: 4fd39a33    	fmul.2d	v19, v17, v19[1]
10003f254: 4e73d484    	fadd.2d	v4, v4, v19
10003f258: 4fd29233    	fmul.2d	v19, v17, v18[0]
10003f25c: 4e73d4a5    	fadd.2d	v5, v5, v19
10003f260: 4fd29a32    	fmul.2d	v18, v17, v18[1]
10003f264: 4e72d4c6    	fadd.2d	v6, v6, v18
10003f268: 91098261    	add	x1, x19, #608
10003f26c: 3ce66832    	ldr	q18, [x1, x6]
10003f270: 4fd29233    	fmul.2d	v19, v17, v18[0]
10003f274: 4e73d4e7    	fadd.2d	v7, v7, v19
10003f278: 4fd29a31    	fmul.2d	v17, v17, v18[1]
10003f27c: 4e71d610    	fadd.2d	v16, v16, v17
10003f280: fd4016d1    	ldr	d17, [x22, #40]
10003f284: fd406ed2    	ldr	d18, [x22, #216]
10003f288: 4ed21a31    	uzp1.2d	v17, v17, v18
10003f28c: ad56c8f3    	ldp	q19, q18, [x7, #720]
10003f290: 4fd39234    	fmul.2d	v20, v17, v19[0]
10003f294: 4e74d463    	fadd.2d	v3, v3, v20
10003f298: 4fd39a33    	fmul.2d	v19, v17, v19[1]
10003f29c: 4e73d484    	fadd.2d	v4, v4, v19
10003f2a0: 4fd29233    	fmul.2d	v19, v17, v18[0]
10003f2a4: 4e73d4a5    	fadd.2d	v5, v5, v19
10003f2a8: 4fd29a32    	fmul.2d	v18, v17, v18[1]
10003f2ac: 4e72d4c6    	fadd.2d	v6, v6, v18
10003f2b0: 910bc261    	add	x1, x19, #752
10003f2b4: 3ce66832    	ldr	q18, [x1, x6]
10003f2b8: 4fd29233    	fmul.2d	v19, v17, v18[0]
10003f2bc: 4e73d4e7    	fadd.2d	v7, v7, v19
10003f2c0: 4fd29a31    	fmul.2d	v17, v17, v18[1]
10003f2c4: 4e71d610    	fadd.2d	v16, v16, v17
10003f2c8: fd401ad1    	ldr	d17, [x22, #48]
10003f2cc: fd4072d2    	ldr	d18, [x22, #224]
10003f2d0: 4ed21a31    	uzp1.2d	v17, v17, v18
10003f2d4: ad5b48f3    	ldp	q19, q18, [x7, #864]
10003f2d8: 4fd39234    	fmul.2d	v20, v17, v19[0]
10003f2dc: 4e74d463    	fadd.2d	v3, v3, v20
10003f2e0: 4fd39a33    	fmul.2d	v19, v17, v19[1]
10003f2e4: 4e73d484    	fadd.2d	v4, v4, v19
10003f2e8: 4fd29233    	fmul.2d	v19, v17, v18[0]
10003f2ec: 4e73d4a5    	fadd.2d	v5, v5, v19
10003f2f0: 4fd29a32    	fmul.2d	v18, v17, v18[1]
10003f2f4: 4e72d4c6    	fadd.2d	v6, v6, v18
10003f2f8: 910e0261    	add	x1, x19, #896
10003f2fc: 3ce66832    	ldr	q18, [x1, x6]
10003f300: 4fd29233    	fmul.2d	v19, v17, v18[0]
10003f304: 4e73d4e7    	fadd.2d	v7, v7, v19
10003f308: 4fd29a31    	fmul.2d	v17, v17, v18[1]
10003f30c: 4e71d610    	fadd.2d	v16, v16, v17
10003f310: fd401ed1    	ldr	d17, [x22, #56]
10003f314: fd4076d2    	ldr	d18, [x22, #232]
10003f318: 4ed21a31    	uzp1.2d	v17, v17, v18
10003f31c: 910fc0e8    	add	x8, x7, #1008
10003f320: ad404913    	ldp	q19, q18, [x8]
10003f324: 4fd39234    	fmul.2d	v20, v17, v19[0]
10003f328: 4e74d463    	fadd.2d	v3, v3, v20
10003f32c: 4fd39a33    	fmul.2d	v19, v17, v19[1]
10003f330: 4e73d484    	fadd.2d	v4, v4, v19
10003f334: 4fd29233    	fmul.2d	v19, v17, v18[0]
10003f338: 4e73d4a5    	fadd.2d	v5, v5, v19
10003f33c: 4fd29a32    	fmul.2d	v18, v17, v18[1]
10003f340: 4e72d4c6    	fadd.2d	v6, v6, v18
10003f344: 91104261    	add	x1, x19, #1040
10003f348: 3ce66832    	ldr	q18, [x1, x6]
10003f34c: 4fd29233    	fmul.2d	v19, v17, v18[0]
10003f350: 4e73d4e7    	fadd.2d	v7, v7, v19
10003f354: 4fd29a31    	fmul.2d	v17, v17, v18[1]
10003f358: 4e71d610    	fadd.2d	v16, v16, v17
10003f35c: fd4022d1    	ldr	d17, [x22, #64]
10003f360: fd407ad2    	ldr	d18, [x22, #240]
10003f364: 4ed21a31    	uzp1.2d	v17, v17, v18
10003f368: ad44c913    	ldp	q19, q18, [x8, #144]
10003f36c: 4fd39234    	fmul.2d	v20, v17, v19[0]
10003f370: 4e74d463    	fadd.2d	v3, v3, v20
10003f374: 4fd39a33    	fmul.2d	v19, v17, v19[1]
10003f378: 4e73d484    	fadd.2d	v4, v4, v19
10003f37c: 4fd29233    	fmul.2d	v19, v17, v18[0]
10003f380: 4e73d4a5    	fadd.2d	v5, v5, v19
10003f384: 4fd29a32    	fmul.2d	v18, v17, v18[1]
10003f388: 4e72d4c6    	fadd.2d	v6, v6, v18
10003f38c: 91128261    	add	x1, x19, #1184
10003f390: 3ce66832    	ldr	q18, [x1, x6]
10003f394: 4fd29233    	fmul.2d	v19, v17, v18[0]
10003f398: 4e73d4e7    	fadd.2d	v7, v7, v19
10003f39c: 4fd29a31    	fmul.2d	v17, v17, v18[1]
10003f3a0: 4e71d610    	fadd.2d	v16, v16, v17
10003f3a4: fd4026d1    	ldr	d17, [x22, #72]
10003f3a8: fd407ed2    	ldr	d18, [x22, #248]
10003f3ac: 4ed21a31    	uzp1.2d	v17, v17, v18
10003f3b0: ad494913    	ldp	q19, q18, [x8, #288]
10003f3b4: 4fd39234    	fmul.2d	v20, v17, v19[0]
10003f3b8: 4e74d463    	fadd.2d	v3, v3, v20
10003f3bc: 4fd39a33    	fmul.2d	v19, v17, v19[1]
10003f3c0: 4e73d484    	fadd.2d	v4, v4, v19
10003f3c4: 4fd29233    	fmul.2d	v19, v17, v18[0]
10003f3c8: 4e73d4a5    	fadd.2d	v5, v5, v19
10003f3cc: 4fd29a32    	fmul.2d	v18, v17, v18[1]
10003f3d0: 4e72d4c6    	fadd.2d	v6, v6, v18
10003f3d4: 9114c261    	add	x1, x19, #1328
10003f3d8: 3ce66832    	ldr	q18, [x1, x6]
10003f3dc: 4fd29233    	fmul.2d	v19, v17, v18[0]
10003f3e0: 4e73d4e7    	fadd.2d	v7, v7, v19
10003f3e4: 4fd29a31    	fmul.2d	v17, v17, v18[1]
10003f3e8: 4e71d610    	fadd.2d	v16, v16, v17
10003f3ec: fd402ad1    	ldr	d17, [x22, #80]
10003f3f0: fd4082d2    	ldr	d18, [x22, #256]
10003f3f4: 4ed21a31    	uzp1.2d	v17, v17, v18
10003f3f8: ad4dc913    	ldp	q19, q18, [x8, #432]
10003f3fc: 4fd39234    	fmul.2d	v20, v17, v19[0]
10003f400: 4e74d463    	fadd.2d	v3, v3, v20
10003f404: 4fd39a33    	fmul.2d	v19, v17, v19[1]
10003f408: 4e73d484    	fadd.2d	v4, v4, v19
10003f40c: 4fd29233    	fmul.2d	v19, v17, v18[0]
10003f410: 4e73d4a5    	fadd.2d	v5, v5, v19
10003f414: 4fd29a32    	fmul.2d	v18, v17, v18[1]
10003f418: 4e72d4c6    	fadd.2d	v6, v6, v18
10003f41c: 91170261    	add	x1, x19, #1472
10003f420: 3ce66832    	ldr	q18, [x1, x6]
10003f424: 4fd29233    	fmul.2d	v19, v17, v18[0]
10003f428: 4e73d4e7    	fadd.2d	v7, v7, v19
10003f42c: 4fd29a31    	fmul.2d	v17, v17, v18[1]
10003f430: 4e71d610    	fadd.2d	v16, v16, v17
10003f434: fd402ed1    	ldr	d17, [x22, #88]
10003f438: fd4086d2    	ldr	d18, [x22, #264]
10003f43c: 4ed21a31    	uzp1.2d	v17, v17, v18
10003f440: ad524913    	ldp	q19, q18, [x8, #576]
10003f444: 4fd39234    	fmul.2d	v20, v17, v19[0]
10003f448: 4e74d463    	fadd.2d	v3, v3, v20
10003f44c: 4fd39a33    	fmul.2d	v19, v17, v19[1]
10003f450: 4e73d484    	fadd.2d	v4, v4, v19
10003f454: 4fd29233    	fmul.2d	v19, v17, v18[0]
10003f458: 4e73d4a5    	fadd.2d	v5, v5, v19
10003f45c: 4fd29a32    	fmul.2d	v18, v17, v18[1]
10003f460: 4e72d4c6    	fadd.2d	v6, v6, v18
10003f464: 91194261    	add	x1, x19, #1616
10003f468: 3ce66832    	ldr	q18, [x1, x6]
10003f46c: 4fd29233    	fmul.2d	v19, v17, v18[0]
10003f470: 4e73d4e7    	fadd.2d	v7, v7, v19
10003f474: 4fd29a31    	fmul.2d	v17, v17, v18[1]
10003f478: 4e71d610    	fadd.2d	v16, v16, v17
10003f47c: fd4032d1    	ldr	d17, [x22, #96]
10003f480: fd408ad2    	ldr	d18, [x22, #272]
10003f484: 4ed21a31    	uzp1.2d	v17, v17, v18
10003f488: ad56c913    	ldp	q19, q18, [x8, #720]
10003f48c: 4fd39234    	fmul.2d	v20, v17, v19[0]
10003f490: 4e74d463    	fadd.2d	v3, v3, v20
10003f494: 4fd39a33    	fmul.2d	v19, v17, v19[1]
10003f498: 4e73d484    	fadd.2d	v4, v4, v19
10003f49c: 4fd29233    	fmul.2d	v19, v17, v18[0]
10003f4a0: 4e73d4a5    	fadd.2d	v5, v5, v19
10003f4a4: 4fd29a32    	fmul.2d	v18, v17, v18[1]
10003f4a8: 4e72d4c6    	fadd.2d	v6, v6, v18
10003f4ac: 911b8261    	add	x1, x19, #1760
10003f4b0: 3ce66832    	ldr	q18, [x1, x6]
10003f4b4: 4fd29233    	fmul.2d	v19, v17, v18[0]
10003f4b8: 4e73d4e7    	fadd.2d	v7, v7, v19
10003f4bc: 4fd29a31    	fmul.2d	v17, v17, v18[1]
10003f4c0: 4e71d610    	fadd.2d	v16, v16, v17
10003f4c4: fd4036d1    	ldr	d17, [x22, #104]
10003f4c8: fd408ed2    	ldr	d18, [x22, #280]
10003f4cc: 4ed21a31    	uzp1.2d	v17, v17, v18
10003f4d0: ad5b4913    	ldp	q19, q18, [x8, #864]
10003f4d4: 4fd39234    	fmul.2d	v20, v17, v19[0]
10003f4d8: 4e74d463    	fadd.2d	v3, v3, v20
10003f4dc: 4fd39a33    	fmul.2d	v19, v17, v19[1]
10003f4e0: 4e73d484    	fadd.2d	v4, v4, v19
10003f4e4: 4fd29233    	fmul.2d	v19, v17, v18[0]
10003f4e8: 4e73d4a5    	fadd.2d	v5, v5, v19
10003f4ec: 4fd29a32    	fmul.2d	v18, v17, v18[1]
10003f4f0: 4e72d4c6    	fadd.2d	v6, v6, v18
10003f4f4: 911dc261    	add	x1, x19, #1904
10003f4f8: 3ce66832    	ldr	q18, [x1, x6]
10003f4fc: 4fd29233    	fmul.2d	v19, v17, v18[0]
10003f500: 4e73d4e7    	fadd.2d	v7, v7, v19
10003f504: 4fd29a31    	fmul.2d	v17, v17, v18[1]
10003f508: 4e71d610    	fadd.2d	v16, v16, v17
10003f50c: fd403ad1    	ldr	d17, [x22, #112]
10003f510: fd4092d2    	ldr	d18, [x22, #288]
10003f514: 4ed21a31    	uzp1.2d	v17, v17, v18
10003f518: 911f80e8    	add	x8, x7, #2016
10003f51c: ad404913    	ldp	q19, q18, [x8]
10003f520: 4fd39234    	fmul.2d	v20, v17, v19[0]
10003f524: 4e74d463    	fadd.2d	v3, v3, v20
10003f528: 4fd39a33    	fmul.2d	v19, v17, v19[1]
10003f52c: 4e73d484    	fadd.2d	v4, v4, v19
10003f530: 4fd29233    	fmul.2d	v19, v17, v18[0]
10003f534: 4e73d4a5    	fadd.2d	v5, v5, v19
10003f538: 4fd29a32    	fmul.2d	v18, v17, v18[1]
10003f53c: 4e72d4c6    	fadd.2d	v6, v6, v18
10003f540: 91200261    	add	x1, x19, #2048
10003f544: 3ce66832    	ldr	q18, [x1, x6]
10003f548: 4fd29233    	fmul.2d	v19, v17, v18[0]
10003f54c: 4e73d4e7    	fadd.2d	v7, v7, v19
10003f550: 4fd29a31    	fmul.2d	v17, v17, v18[1]
10003f554: 4e71d610    	fadd.2d	v16, v16, v17
10003f558: fd403ed1    	ldr	d17, [x22, #120]
10003f55c: fd4096d2    	ldr	d18, [x22, #296]
10003f560: 4ed21a31    	uzp1.2d	v17, v17, v18
10003f564: ad44c913    	ldp	q19, q18, [x8, #144]
10003f568: 4fd39234    	fmul.2d	v20, v17, v19[0]
10003f56c: 4e74d463    	fadd.2d	v3, v3, v20
10003f570: 4fd39a33    	fmul.2d	v19, v17, v19[1]
10003f574: 4e73d484    	fadd.2d	v4, v4, v19
10003f578: 4fd29233    	fmul.2d	v19, v17, v18[0]
10003f57c: 4e73d4a5    	fadd.2d	v5, v5, v19
10003f580: 4fd29a32    	fmul.2d	v18, v17, v18[1]
10003f584: 4e72d4c6    	fadd.2d	v6, v6, v18
10003f588: 91224261    	add	x1, x19, #2192
10003f58c: 3ce66832    	ldr	q18, [x1, x6]
10003f590: 4fd29233    	fmul.2d	v19, v17, v18[0]
10003f594: 4e73d4e7    	fadd.2d	v7, v7, v19
10003f598: 4fd29a31    	fmul.2d	v17, v17, v18[1]
10003f59c: 4e71d610    	fadd.2d	v16, v16, v17
10003f5a0: fd4042d1    	ldr	d17, [x22, #128]
10003f5a4: fd409ad2    	ldr	d18, [x22, #304]
10003f5a8: 4ed21a31    	uzp1.2d	v17, v17, v18
10003f5ac: ad494913    	ldp	q19, q18, [x8, #288]
10003f5b0: 4fd39234    	fmul.2d	v20, v17, v19[0]
10003f5b4: 4e74d463    	fadd.2d	v3, v3, v20
10003f5b8: 4fd39a33    	fmul.2d	v19, v17, v19[1]
10003f5bc: 4e73d484    	fadd.2d	v4, v4, v19
10003f5c0: 4fd29233    	fmul.2d	v19, v17, v18[0]
10003f5c4: 4e73d4a5    	fadd.2d	v5, v5, v19
10003f5c8: 4fd29a32    	fmul.2d	v18, v17, v18[1]
10003f5cc: 4e72d4c6    	fadd.2d	v6, v6, v18
10003f5d0: 91248261    	add	x1, x19, #2336
10003f5d4: 3ce66832    	ldr	q18, [x1, x6]
10003f5d8: 4fd29233    	fmul.2d	v19, v17, v18[0]
10003f5dc: 4e73d4e7    	fadd.2d	v7, v7, v19
10003f5e0: 4fd29a31    	fmul.2d	v17, v17, v18[1]
10003f5e4: 4e71d610    	fadd.2d	v16, v16, v17
10003f5e8: fd4046d1    	ldr	d17, [x22, #136]
10003f5ec: fd409ed2    	ldr	d18, [x22, #312]
10003f5f0: 4ed21a31    	uzp1.2d	v17, v17, v18
10003f5f4: ad4dc913    	ldp	q19, q18, [x8, #432]
10003f5f8: 4fd39234    	fmul.2d	v20, v17, v19[0]
10003f5fc: 4e74d463    	fadd.2d	v3, v3, v20
10003f600: 4fd39a33    	fmul.2d	v19, v17, v19[1]
10003f604: 4e73d484    	fadd.2d	v4, v4, v19
10003f608: 4fd29233    	fmul.2d	v19, v17, v18[0]
10003f60c: 4e73d4a5    	fadd.2d	v5, v5, v19
10003f610: 4fd29a32    	fmul.2d	v18, v17, v18[1]
10003f614: 4e72d4c6    	fadd.2d	v6, v6, v18
10003f618: 9126c261    	add	x1, x19, #2480
10003f61c: 3ce66832    	ldr	q18, [x1, x6]
10003f620: 4fd29233    	fmul.2d	v19, v17, v18[0]
10003f624: 4e73d4e7    	fadd.2d	v7, v7, v19
10003f628: 4fd29a31    	fmul.2d	v17, v17, v18[1]
10003f62c: 4e71d610    	fadd.2d	v16, v16, v17
10003f630: fd404ad1    	ldr	d17, [x22, #144]
10003f634: fd40a2d2    	ldr	d18, [x22, #320]
10003f638: 4ed21a31    	uzp1.2d	v17, v17, v18
10003f63c: ad524913    	ldp	q19, q18, [x8, #576]
10003f640: 4fd39234    	fmul.2d	v20, v17, v19[0]
10003f644: 4e74d463    	fadd.2d	v3, v3, v20
10003f648: 4fd39a33    	fmul.2d	v19, v17, v19[1]
10003f64c: 4e73d484    	fadd.2d	v4, v4, v19
10003f650: 4fd29233    	fmul.2d	v19, v17, v18[0]
10003f654: 4e73d4a5    	fadd.2d	v5, v5, v19
10003f658: 4fd29a32    	fmul.2d	v18, v17, v18[1]
10003f65c: 4e72d4c6    	fadd.2d	v6, v6, v18
10003f660: 91290261    	add	x1, x19, #2624
10003f664: 3ce66832    	ldr	q18, [x1, x6]
10003f668: 4fd29233    	fmul.2d	v19, v17, v18[0]
10003f66c: 4e73d4e7    	fadd.2d	v7, v7, v19
10003f670: 4fd29a31    	fmul.2d	v17, v17, v18[1]
10003f674: 4e71d610    	fadd.2d	v16, v16, v17
10003f678: fd404ed1    	ldr	d17, [x22, #152]
10003f67c: fd40a6d2    	ldr	d18, [x22, #328]
10003f680: 4ed21a31    	uzp1.2d	v17, v17, v18
10003f684: ad56c913    	ldp	q19, q18, [x8, #720]
10003f688: 4fd39234    	fmul.2d	v20, v17, v19[0]
10003f68c: 4e74d463    	fadd.2d	v3, v3, v20
10003f690: 4fd39a33    	fmul.2d	v19, v17, v19[1]
10003f694: 4e73d484    	fadd.2d	v4, v4, v19
10003f698: 4fd29233    	fmul.2d	v19, v17, v18[0]
10003f69c: 4e73d4a5    	fadd.2d	v5, v5, v19
10003f6a0: 4fd29a32    	fmul.2d	v18, v17, v18[1]
10003f6a4: 4e72d4c6    	fadd.2d	v6, v6, v18
10003f6a8: 912b4261    	add	x1, x19, #2768
10003f6ac: 3ce66832    	ldr	q18, [x1, x6]
10003f6b0: 4fd29233    	fmul.2d	v19, v17, v18[0]
10003f6b4: 4e73d4e7    	fadd.2d	v7, v7, v19
10003f6b8: 4fd29a31    	fmul.2d	v17, v17, v18[1]
10003f6bc: 4e71d610    	fadd.2d	v16, v16, v17
10003f6c0: fd4052d1    	ldr	d17, [x22, #160]
10003f6c4: fd40aad2    	ldr	d18, [x22, #336]
10003f6c8: 4ed21a31    	uzp1.2d	v17, v17, v18
10003f6cc: ad5b4913    	ldp	q19, q18, [x8, #864]
10003f6d0: 4fd39234    	fmul.2d	v20, v17, v19[0]
10003f6d4: 4e74d463    	fadd.2d	v3, v3, v20
10003f6d8: 4fd39a33    	fmul.2d	v19, v17, v19[1]
10003f6dc: 4e73d484    	fadd.2d	v4, v4, v19
10003f6e0: 4fd29233    	fmul.2d	v19, v17, v18[0]
10003f6e4: 4e73d4a5    	fadd.2d	v5, v5, v19
10003f6e8: 4fd29a32    	fmul.2d	v18, v17, v18[1]
10003f6ec: 4e72d4c6    	fadd.2d	v6, v6, v18
10003f6f0: 912d8261    	add	x1, x19, #2912
10003f6f4: 3ce66832    	ldr	q18, [x1, x6]
10003f6f8: 4fd29233    	fmul.2d	v19, v17, v18[0]
10003f6fc: 4e73d4e7    	fadd.2d	v7, v7, v19
10003f700: 4fd29a31    	fmul.2d	v17, v17, v18[1]
10003f704: 4e71d610    	fadd.2d	v16, v16, v17
10003f708: fd4056d1    	ldr	d17, [x22, #168]
10003f70c: fd40aed2    	ldr	d18, [x22, #344]
10003f710: 4ed21a31    	uzp1.2d	v17, v17, v18
10003f714: 912f40e1    	add	x1, x7, #3024
10003f718: ad404c32    	ldp	q18, q19, [x1]
10003f71c: 4fd29234    	fmul.2d	v20, v17, v18[0]
10003f720: 4e74d463    	fadd.2d	v3, v3, v20
10003f724: 4fd29a32    	fmul.2d	v18, v17, v18[1]
10003f728: 4e72d492    	fadd.2d	v18, v4, v18
10003f72c: 4fd39224    	fmul.2d	v4, v17, v19[0]
10003f730: 4e64d4a4    	fadd.2d	v4, v5, v4
10003f734: 4fd39a25    	fmul.2d	v5, v17, v19[1]
10003f738: 4e65d4c5    	fadd.2d	v5, v6, v5
10003f73c: 912fc261    	add	x1, x19, #3056
10003f740: 3ce66833    	ldr	q19, [x1, x6]
10003f744: 4fd39226    	fmul.2d	v6, v17, v19[0]
10003f748: 4e66d4e6    	fadd.2d	v6, v7, v6
10003f74c: 4fd39a27    	fmul.2d	v7, v17, v19[1]
10003f750: 4e67d607    	fadd.2d	v7, v16, v7
10003f754: 6e63dc03    	fmul.2d	v3, v0, v3
10003f758: 6e72dc10    	fmul.2d	v16, v0, v18
10003f75c: 8b0410a1    	add	x1, x5, x4, lsl #4
10003f760: ad004023    	stp	q3, q16, [x1]
10003f764: 6e64dc03    	fmul.2d	v3, v0, v4
10003f768: 6e65dc04    	fmul.2d	v4, v0, v5
10003f76c: ad011023    	stp	q3, q4, [x1, #32]
10003f770: 6e66dc03    	fmul.2d	v3, v0, v6
10003f774: 6e67dc04    	fmul.2d	v4, v0, v7
10003f778: ad021023    	stp	q3, q4, [x1, #64]
10003f77c: 91001884    	add	x4, x4, #6
10003f780: f100489f    	cmp	x4, #18
10003f784: 54ffcc63    	b.lo	0x10003f110 <_mech_compact_borrowed_f64_packet_v1+0x110>
10003f788: d2800004    	mov	x4, #0
10003f78c: 3cc003e3    	ldur	q3, [sp]
10003f790: d37df085    	lsl	x5, x4, #3
10003f794: 8b040e86    	add	x6, x20, x4, lsl #3
10003f798: ad401cc5    	ldp	q5, q7, [x6]
10003f79c: 4fc59064    	fmul.2d	v4, v3, v5[0]
10003f7a0: 4e64d444    	fadd.2d	v4, v2, v4
10003f7a4: 4fc59865    	fmul.2d	v5, v3, v5[1]
10003f7a8: 4e65d445    	fadd.2d	v5, v2, v5
10003f7ac: 4fc79066    	fmul.2d	v6, v3, v7[0]
10003f7b0: 4e66d446    	fadd.2d	v6, v2, v6
10003f7b4: 4fc79867    	fmul.2d	v7, v3, v7[1]
10003f7b8: 4e67d447    	fadd.2d	v7, v2, v7
10003f7bc: ad414cd1    	ldp	q17, q19, [x6, #32]
10003f7c0: 4fd19070    	fmul.2d	v16, v3, v17[0]
10003f7c4: 4e70d450    	fadd.2d	v16, v2, v16
10003f7c8: 4fd19871    	fmul.2d	v17, v3, v17[1]
10003f7cc: 4e71d451    	fadd.2d	v17, v2, v17
10003f7d0: 4fd39072    	fmul.2d	v18, v3, v19[0]
10003f7d4: 4e72d452    	fadd.2d	v18, v2, v18
10003f7d8: 4fd39863    	fmul.2d	v3, v3, v19[1]
10003f7dc: 4e63d443    	fadd.2d	v3, v2, v3
10003f7e0: 3cc103f3    	ldur	q19, [sp, #16]
10003f7e4: ad4650d5    	ldp	q21, q20, [x6, #192]
10003f7e8: 4fd59276    	fmul.2d	v22, v19, v21[0]
10003f7ec: 4e76d484    	fadd.2d	v4, v4, v22
10003f7f0: 4fd59a75    	fmul.2d	v21, v19, v21[1]
10003f7f4: 4e75d4a5    	fadd.2d	v5, v5, v21
10003f7f8: 4fd49275    	fmul.2d	v21, v19, v20[0]
10003f7fc: 4e75d4c6    	fadd.2d	v6, v6, v21
10003f800: 4fd49a74    	fmul.2d	v20, v19, v20[1]
10003f804: 4e74d4e7    	fadd.2d	v7, v7, v20
10003f808: ad4750d5    	ldp	q21, q20, [x6, #224]
10003f80c: 4fd59276    	fmul.2d	v22, v19, v21[0]
10003f810: 4e76d610    	fadd.2d	v16, v16, v22
10003f814: 4fd59a75    	fmul.2d	v21, v19, v21[1]
10003f818: 4e75d631    	fadd.2d	v17, v17, v21
10003f81c: 4fd49275    	fmul.2d	v21, v19, v20[0]
10003f820: 4e75d652    	fadd.2d	v18, v18, v21
10003f824: 4fd49a73    	fmul.2d	v19, v19, v20[1]
10003f828: 4e73d463    	fadd.2d	v3, v3, v19
10003f82c: 3cc203f3    	ldur	q19, [sp, #32]
10003f830: ad4c50d5    	ldp	q21, q20, [x6, #384]
10003f834: 4fd59276    	fmul.2d	v22, v19, v21[0]
10003f838: 4e76d484    	fadd.2d	v4, v4, v22
10003f83c: 4fd59a75    	fmul.2d	v21, v19, v21[1]
10003f840: 4e75d4a5    	fadd.2d	v5, v5, v21
10003f844: 4fd49275    	fmul.2d	v21, v19, v20[0]
10003f848: 4e75d4c6    	fadd.2d	v6, v6, v21
10003f84c: 4fd49a74    	fmul.2d	v20, v19, v20[1]
10003f850: 4e74d4e7    	fadd.2d	v7, v7, v20
10003f854: ad4d50d5    	ldp	q21, q20, [x6, #416]
10003f858: 4fd59276    	fmul.2d	v22, v19, v21[0]
10003f85c: 4e76d610    	fadd.2d	v16, v16, v22
10003f860: 4fd59a75    	fmul.2d	v21, v19, v21[1]
10003f864: 4e75d631    	fadd.2d	v17, v17, v21
10003f868: 4fd49275    	fmul.2d	v21, v19, v20[0]
10003f86c: 4e75d652    	fadd.2d	v18, v18, v21
10003f870: 4fd49a73    	fmul.2d	v19, v19, v20[1]
10003f874: 4e73d463    	fadd.2d	v3, v3, v19
10003f878: 3cc303f3    	ldur	q19, [sp, #48]
10003f87c: ad5250d5    	ldp	q21, q20, [x6, #576]
10003f880: 4fd59276    	fmul.2d	v22, v19, v21[0]
10003f884: 4e76d484    	fadd.2d	v4, v4, v22
10003f888: 4fd59a75    	fmul.2d	v21, v19, v21[1]
10003f88c: 4e75d4a5    	fadd.2d	v5, v5, v21
10003f890: 4fd49275    	fmul.2d	v21, v19, v20[0]
10003f894: 4e75d4c6    	fadd.2d	v6, v6, v21
10003f898: 4fd49a74    	fmul.2d	v20, v19, v20[1]
10003f89c: 4e74d4e7    	fadd.2d	v7, v7, v20
10003f8a0: ad5350d5    	ldp	q21, q20, [x6, #608]
10003f8a4: 4fd59276    	fmul.2d	v22, v19, v21[0]
10003f8a8: 4e76d610    	fadd.2d	v16, v16, v22
10003f8ac: 4fd59a75    	fmul.2d	v21, v19, v21[1]
10003f8b0: 4e75d631    	fadd.2d	v17, v17, v21
10003f8b4: 4fd49275    	fmul.2d	v21, v19, v20[0]
10003f8b8: 4e75d652    	fadd.2d	v18, v18, v21
10003f8bc: 4fd49a73    	fmul.2d	v19, v19, v20[1]
10003f8c0: 4e73d463    	fadd.2d	v3, v3, v19
10003f8c4: 3cc403f3    	ldur	q19, [sp, #64]
10003f8c8: ad5850d5    	ldp	q21, q20, [x6, #768]
10003f8cc: 4fd59276    	fmul.2d	v22, v19, v21[0]
10003f8d0: 4e76d484    	fadd.2d	v4, v4, v22
10003f8d4: 4fd59a75    	fmul.2d	v21, v19, v21[1]
10003f8d8: 4e75d4a5    	fadd.2d	v5, v5, v21
10003f8dc: 4fd49275    	fmul.2d	v21, v19, v20[0]
10003f8e0: 4e75d4c6    	fadd.2d	v6, v6, v21
10003f8e4: 4fd49a74    	fmul.2d	v20, v19, v20[1]
10003f8e8: 4e74d4e7    	fadd.2d	v7, v7, v20
10003f8ec: ad5950d5    	ldp	q21, q20, [x6, #800]
10003f8f0: 4fd59276    	fmul.2d	v22, v19, v21[0]
10003f8f4: 4e76d610    	fadd.2d	v16, v16, v22
10003f8f8: 4fd59a75    	fmul.2d	v21, v19, v21[1]
10003f8fc: 4e75d631    	fadd.2d	v17, v17, v21
10003f900: 4fd49275    	fmul.2d	v21, v19, v20[0]
10003f904: 4e75d652    	fadd.2d	v18, v18, v21
10003f908: 4fd49a73    	fmul.2d	v19, v19, v20[1]
10003f90c: 4e73d473    	fadd.2d	v19, v3, v19
10003f910: 3cc503f4    	ldur	q20, [sp, #80]
10003f914: ad5e54c3    	ldp	q3, q21, [x6, #960]
10003f918: 4fc3929f    	fmul.2d	v31, v20, v3[0]
10003f91c: 4e7fd49f    	fadd.2d	v31, v4, v31
10003f920: 4fc39a83    	fmul.2d	v3, v20, v3[1]
10003f924: 4e63d4a3    	fadd.2d	v3, v5, v3
10003f928: 4fd59284    	fmul.2d	v4, v20, v21[0]
10003f92c: 4e64d4c4    	fadd.2d	v4, v6, v4
10003f930: 4fd59a85    	fmul.2d	v5, v20, v21[1]
10003f934: 4e65d4e5    	fadd.2d	v5, v7, v5
10003f938: ad5f54c6    	ldp	q6, q21, [x6, #992]
10003f93c: 4fc6929e    	fmul.2d	v30, v20, v6[0]
10003f940: 4e7ed61e    	fadd.2d	v30, v16, v30
10003f944: 4fc69a86    	fmul.2d	v6, v20, v6[1]
10003f948: 4e66d626    	fadd.2d	v6, v17, v6
10003f94c: 4fd59287    	fmul.2d	v7, v20, v21[0]
10003f950: 4e67d647    	fadd.2d	v7, v18, v7
10003f954: 4fd59a90    	fmul.2d	v16, v20, v21[1]
10003f958: 4e70d670    	fadd.2d	v16, v19, v16
10003f95c: 3cc603f1    	ldur	q17, [sp, #96]
10003f960: 911200c7    	add	x7, x6, #1152
10003f964: ad4048f3    	ldp	q19, q18, [x7]
10003f968: 4fd3923d    	fmul.2d	v29, v17, v19[0]
10003f96c: 4e7dd7fd    	fadd.2d	v29, v31, v29
10003f970: 4fd39a3f    	fmul.2d	v31, v17, v19[1]
10003f974: 4e7fd47f    	fadd.2d	v31, v3, v31
10003f978: 4fd29223    	fmul.2d	v3, v17, v18[0]
10003f97c: 4e63d483    	fadd.2d	v3, v4, v3
10003f980: 4fd29a24    	fmul.2d	v4, v17, v18[1]
10003f984: 4e64d4a4    	fadd.2d	v4, v5, v4
10003f988: ad4148e5    	ldp	q5, q18, [x7, #32]
10003f98c: 4fc5923c    	fmul.2d	v28, v17, v5[0]
10003f990: 4e7cd7dc    	fadd.2d	v28, v30, v28
10003f994: 4fc59a3e    	fmul.2d	v30, v17, v5[1]
10003f998: 4e7ed4de    	fadd.2d	v30, v6, v30
10003f99c: 4fd29225    	fmul.2d	v5, v17, v18[0]
10003f9a0: 4e65d4e5    	fadd.2d	v5, v7, v5
10003f9a4: 4fd29a26    	fmul.2d	v6, v17, v18[1]
10003f9a8: 4e66d606    	fadd.2d	v6, v16, v6
10003f9ac: 3cc703e7    	ldur	q7, [sp, #112]
10003f9b0: ad4640f1    	ldp	q17, q16, [x7, #192]
10003f9b4: 4fd190fb    	fmul.2d	v27, v7, v17[0]
10003f9b8: 4e7bd7bb    	fadd.2d	v27, v29, v27
10003f9bc: 4fd198fd    	fmul.2d	v29, v7, v17[1]
10003f9c0: 4e7dd7fd    	fadd.2d	v29, v31, v29
10003f9c4: 4fd090ff    	fmul.2d	v31, v7, v16[0]
10003f9c8: 4e7fd47f    	fadd.2d	v31, v3, v31
10003f9cc: 4fd098e3    	fmul.2d	v3, v7, v16[1]
10003f9d0: 4e63d483    	fadd.2d	v3, v4, v3
10003f9d4: ad4710f0    	ldp	q16, q4, [x7, #224]
10003f9d8: 4fd090fa    	fmul.2d	v26, v7, v16[0]
10003f9dc: 4e7ad79a    	fadd.2d	v26, v28, v26
10003f9e0: 4fd098fc    	fmul.2d	v28, v7, v16[1]
10003f9e4: 4e7cd7dc    	fadd.2d	v28, v30, v28
10003f9e8: 4fc490fe    	fmul.2d	v30, v7, v4[0]
10003f9ec: 4e7ed4be    	fadd.2d	v30, v5, v30
10003f9f0: 4fc498e4    	fmul.2d	v4, v7, v4[1]
10003f9f4: 4e64d4c4    	fadd.2d	v4, v6, v4
10003f9f8: 3cc803e5    	ldur	q5, [sp, #128]
10003f9fc: ad4c18e7    	ldp	q7, q6, [x7, #384]
10003fa00: 4fc790b9    	fmul.2d	v25, v5, v7[0]
10003fa04: 4e79d779    	fadd.2d	v25, v27, v25
10003fa08: 4fc798bb    	fmul.2d	v27, v5, v7[1]
10003fa0c: 4e7bd7bb    	fadd.2d	v27, v29, v27
10003fa10: 4fc690bd    	fmul.2d	v29, v5, v6[0]
10003fa14: 4e7dd7fd    	fadd.2d	v29, v31, v29
10003fa18: 4fc698bf    	fmul.2d	v31, v5, v6[1]
10003fa1c: 4e7fd47f    	fadd.2d	v31, v3, v31
10003fa20: ad4d0ce6    	ldp	q6, q3, [x7, #416]
10003fa24: 4fc690b8    	fmul.2d	v24, v5, v6[0]
10003fa28: 4e78d758    	fadd.2d	v24, v26, v24
10003fa2c: 4fc698ba    	fmul.2d	v26, v5, v6[1]
10003fa30: 4e7ad79a    	fadd.2d	v26, v28, v26
10003fa34: 4fc390bc    	fmul.2d	v28, v5, v3[0]
10003fa38: 4e7cd7dc    	fadd.2d	v28, v30, v28
10003fa3c: 4fc398be    	fmul.2d	v30, v5, v3[1]
10003fa40: 4e7ed49e    	fadd.2d	v30, v4, v30
10003fa44: 3cc903e3    	ldur	q3, [sp, #144]
10003fa48: ad5210e5    	ldp	q5, q4, [x7, #576]
10003fa4c: 4fc59077    	fmul.2d	v23, v3, v5[0]
10003fa50: 4e77d737    	fadd.2d	v23, v25, v23
10003fa54: 4fc59879    	fmul.2d	v25, v3, v5[1]
10003fa58: 4e79d779    	fadd.2d	v25, v27, v25
10003fa5c: 4fc4907b    	fmul.2d	v27, v3, v4[0]
10003fa60: 4e7bd7bb    	fadd.2d	v27, v29, v27
10003fa64: 4fc4987d    	fmul.2d	v29, v3, v4[1]
10003fa68: 4e7dd7fd    	fadd.2d	v29, v31, v29
10003fa6c: ad537ce4    	ldp	q4, q31, [x7, #608]
10003fa70: 4fc49076    	fmul.2d	v22, v3, v4[0]
10003fa74: 4e76d716    	fadd.2d	v22, v24, v22
10003fa78: 4fc49878    	fmul.2d	v24, v3, v4[1]
10003fa7c: 4e78d758    	fadd.2d	v24, v26, v24
10003fa80: 4fdf907a    	fmul.2d	v26, v3, v31[0]
10003fa84: 4e7ad79a    	fadd.2d	v26, v28, v26
10003fa88: 4fdf987c    	fmul.2d	v28, v3, v31[1]
10003fa8c: 4e7cd7dc    	fadd.2d	v28, v30, v28
10003fa90: 3cca03fe    	ldur	q30, [sp, #160]
10003fa94: ad587ce3    	ldp	q3, q31, [x7, #768]
10003fa98: 4fc393d5    	fmul.2d	v21, v30, v3[0]
10003fa9c: 4e75d6f5    	fadd.2d	v21, v23, v21
10003faa0: 4fc39bd7    	fmul.2d	v23, v30, v3[1]
10003faa4: 4e77d737    	fadd.2d	v23, v25, v23
10003faa8: 4fdf93d9    	fmul.2d	v25, v30, v31[0]
10003faac: 4e79d779    	fadd.2d	v25, v27, v25
10003fab0: 4fdf9bdb    	fmul.2d	v27, v30, v31[1]
10003fab4: 4e7bd7bb    	fadd.2d	v27, v29, v27
10003fab8: ad597cf4    	ldp	q20, q31, [x7, #800]
10003fabc: 4fd493dd    	fmul.2d	v29, v30, v20[0]
10003fac0: 4e7dd6dd    	fadd.2d	v29, v22, v29
10003fac4: 4fd49bd4    	fmul.2d	v20, v30, v20[1]
10003fac8: 4e74d718    	fadd.2d	v24, v24, v20
10003facc: 4fdf93d4    	fmul.2d	v20, v30, v31[0]
10003fad0: 4e74d75a    	fadd.2d	v26, v26, v20
10003fad4: 4fdf9bd4    	fmul.2d	v20, v30, v31[1]
10003fad8: 4e74d79c    	fadd.2d	v28, v28, v20
10003fadc: 3ccb03fe    	ldur	q30, [sp, #176]
10003fae0: ad5e58f4    	ldp	q20, q22, [x7, #960]
10003fae4: 4fd493d3    	fmul.2d	v19, v30, v20[0]
10003fae8: 4e73d6b3    	fadd.2d	v19, v21, v19
10003faec: 4fd49bd4    	fmul.2d	v20, v30, v20[1]
10003faf0: 4e74d6f4    	fadd.2d	v20, v23, v20
10003faf4: 4fd693d5    	fmul.2d	v21, v30, v22[0]
10003faf8: 4e75d735    	fadd.2d	v21, v25, v21
10003fafc: 4fd69bd6    	fmul.2d	v22, v30, v22[1]
10003fb00: 4e76d776    	fadd.2d	v22, v27, v22
10003fb04: ad5f64f7    	ldp	q23, q25, [x7, #992]
10003fb08: 4fd793d2    	fmul.2d	v18, v30, v23[0]
10003fb0c: 4e72d7b2    	fadd.2d	v18, v29, v18
10003fb10: 4fd79bd7    	fmul.2d	v23, v30, v23[1]
10003fb14: 4e77d717    	fadd.2d	v23, v24, v23
10003fb18: 4fd993d8    	fmul.2d	v24, v30, v25[0]
10003fb1c: 4e78d758    	fadd.2d	v24, v26, v24
10003fb20: 4fd99bd9    	fmul.2d	v25, v30, v25[1]
10003fb24: 4e79d799    	fadd.2d	v25, v28, v25
10003fb28: 3ccc03fa    	ldur	q26, [sp, #192]
10003fb2c: 912400c6    	add	x6, x6, #2304
10003fb30: ad406cdc    	ldp	q28, q27, [x6]
10003fb34: 4fdc9351    	fmul.2d	v17, v26, v28[0]
10003fb38: 4e71d671    	fadd.2d	v17, v19, v17
10003fb3c: 4fdc9b53    	fmul.2d	v19, v26, v28[1]
10003fb40: 4e73d693    	fadd.2d	v19, v20, v19
10003fb44: 4fdb9354    	fmul.2d	v20, v26, v27[0]
10003fb48: 4e74d6b4    	fadd.2d	v20, v21, v20
10003fb4c: 4fdb9b55    	fmul.2d	v21, v26, v27[1]
10003fb50: 4e75d6d5    	fadd.2d	v21, v22, v21
10003fb54: ad416cd6    	ldp	q22, q27, [x6, #32]
10003fb58: 4fd69350    	fmul.2d	v16, v26, v22[0]
10003fb5c: 4e70d650    	fadd.2d	v16, v18, v16
10003fb60: 4fd69b52    	fmul.2d	v18, v26, v22[1]
10003fb64: 4e72d6f2    	fadd.2d	v18, v23, v18
10003fb68: 4fdb9356    	fmul.2d	v22, v26, v27[0]
10003fb6c: 4e76d716    	fadd.2d	v22, v24, v22
10003fb70: 4fdb9b57    	fmul.2d	v23, v26, v27[1]
10003fb74: 4e77d737    	fadd.2d	v23, v25, v23
10003fb78: 3ccd03f8    	ldur	q24, [sp, #208]
10003fb7c: ad4664da    	ldp	q26, q25, [x6, #192]
10003fb80: 4fda931b    	fmul.2d	v27, v24, v26[0]
10003fb84: 4e7bd631    	fadd.2d	v17, v17, v27
10003fb88: 4fda9b1a    	fmul.2d	v26, v24, v26[1]
10003fb8c: 4e7ad673    	fadd.2d	v19, v19, v26
10003fb90: 4fd9931a    	fmul.2d	v26, v24, v25[0]
10003fb94: 4e7ad694    	fadd.2d	v20, v20, v26
10003fb98: 4fd99b19    	fmul.2d	v25, v24, v25[1]
10003fb9c: 4e79d6b5    	fadd.2d	v21, v21, v25
10003fba0: ad4764da    	ldp	q26, q25, [x6, #224]
10003fba4: 4fda931b    	fmul.2d	v27, v24, v26[0]
10003fba8: 4e7bd610    	fadd.2d	v16, v16, v27
10003fbac: 4fda9b1a    	fmul.2d	v26, v24, v26[1]
10003fbb0: 4e7ad652    	fadd.2d	v18, v18, v26
10003fbb4: 4fd9931a    	fmul.2d	v26, v24, v25[0]
10003fbb8: 4e7ad6d6    	fadd.2d	v22, v22, v26
10003fbbc: 4fd99b18    	fmul.2d	v24, v24, v25[1]
10003fbc0: 4e78d6f7    	fadd.2d	v23, v23, v24
10003fbc4: 3cce03f8    	ldur	q24, [sp, #224]
10003fbc8: ad4c64da    	ldp	q26, q25, [x6, #384]
10003fbcc: 4fda931b    	fmul.2d	v27, v24, v26[0]
10003fbd0: 4e7bd631    	fadd.2d	v17, v17, v27
10003fbd4: 4fda9b1a    	fmul.2d	v26, v24, v26[1]
10003fbd8: 4e7ad673    	fadd.2d	v19, v19, v26
10003fbdc: 4fd9931a    	fmul.2d	v26, v24, v25[0]
10003fbe0: 4e7ad694    	fadd.2d	v20, v20, v26
10003fbe4: 4fd99b19    	fmul.2d	v25, v24, v25[1]
10003fbe8: 4e79d6b5    	fadd.2d	v21, v21, v25
10003fbec: ad4d64da    	ldp	q26, q25, [x6, #416]
10003fbf0: 4fda931b    	fmul.2d	v27, v24, v26[0]
10003fbf4: 4e7bd610    	fadd.2d	v16, v16, v27
10003fbf8: 4fda9b1a    	fmul.2d	v26, v24, v26[1]
10003fbfc: 4e7ad652    	fadd.2d	v18, v18, v26
10003fc00: 4fd9931a    	fmul.2d	v26, v24, v25[0]
10003fc04: 4e7ad6d6    	fadd.2d	v22, v22, v26
10003fc08: 4fd99b18    	fmul.2d	v24, v24, v25[1]
10003fc0c: 4e78d6f7    	fadd.2d	v23, v23, v24
10003fc10: 3ccf03f8    	ldur	q24, [sp, #240]
10003fc14: ad5264da    	ldp	q26, q25, [x6, #576]
10003fc18: 4fda931b    	fmul.2d	v27, v24, v26[0]
10003fc1c: 4e7bd631    	fadd.2d	v17, v17, v27
10003fc20: 4fda9b1a    	fmul.2d	v26, v24, v26[1]
10003fc24: 4e7ad673    	fadd.2d	v19, v19, v26
10003fc28: 4fd9931a    	fmul.2d	v26, v24, v25[0]
10003fc2c: 4e7ad694    	fadd.2d	v20, v20, v26
10003fc30: 4fd99b19    	fmul.2d	v25, v24, v25[1]
10003fc34: 4e79d6b5    	fadd.2d	v21, v21, v25
10003fc38: ad5364da    	ldp	q26, q25, [x6, #608]
10003fc3c: 4fda931b    	fmul.2d	v27, v24, v26[0]
10003fc40: 4e7bd610    	fadd.2d	v16, v16, v27
10003fc44: 4fda9b1a    	fmul.2d	v26, v24, v26[1]
10003fc48: 4e7ad652    	fadd.2d	v18, v18, v26
10003fc4c: 4fd9931a    	fmul.2d	v26, v24, v25[0]
10003fc50: 4e7ad6d6    	fadd.2d	v22, v22, v26
10003fc54: 4fd99b18    	fmul.2d	v24, v24, v25[1]
10003fc58: 4e78d6f7    	fadd.2d	v23, v23, v24
10003fc5c: 3dc043fa    	ldr	q26, [sp, #256]
10003fc60: ad5864d8    	ldp	q24, q25, [x6, #768]
10003fc64: 4fd8935b    	fmul.2d	v27, v26, v24[0]
10003fc68: 4e7bd631    	fadd.2d	v17, v17, v27
10003fc6c: 4fd89b58    	fmul.2d	v24, v26, v24[1]
10003fc70: 4e78d673    	fadd.2d	v19, v19, v24
10003fc74: 4fd99358    	fmul.2d	v24, v26, v25[0]
10003fc78: 4e78d698    	fadd.2d	v24, v20, v24
10003fc7c: 4fd99b54    	fmul.2d	v20, v26, v25[1]
10003fc80: 4e74d6b5    	fadd.2d	v21, v21, v20
10003fc84: ad5950d9    	ldp	q25, q20, [x6, #800]
10003fc88: 4fd9935b    	fmul.2d	v27, v26, v25[0]
10003fc8c: 4e7bd610    	fadd.2d	v16, v16, v27
10003fc90: 4fd99b59    	fmul.2d	v25, v26, v25[1]
10003fc94: 4e79d659    	fadd.2d	v25, v18, v25
10003fc98: 4fd49352    	fmul.2d	v18, v26, v20[0]
10003fc9c: 4e72d6d6    	fadd.2d	v22, v22, v18
10003fca0: 4fd49b52    	fmul.2d	v18, v26, v20[1]
10003fca4: 4e72d6f7    	fadd.2d	v23, v23, v18
10003fca8: 3dc047fa    	ldr	q26, [sp, #272]
10003fcac: ad5e6cc7    	ldp	q7, q27, [x6, #960]
10003fcb0: 4fc79352    	fmul.2d	v18, v26, v7[0]
10003fcb4: 4e72d632    	fadd.2d	v18, v17, v18
10003fcb8: 4fc79b47    	fmul.2d	v7, v26, v7[1]
10003fcbc: 4e67d674    	fadd.2d	v20, v19, v7
10003fcc0: 4fdb9347    	fmul.2d	v7, v26, v27[0]
10003fcc4: 4e67d713    	fadd.2d	v19, v24, v7
10003fcc8: 4fdb9b47    	fmul.2d	v7, v26, v27[1]
10003fccc: 4e67d6b5    	fadd.2d	v21, v21, v7
10003fcd0: ad5f44c7    	ldp	q7, q17, [x6, #992]
10003fcd4: 4fc79346    	fmul.2d	v6, v26, v7[0]
10003fcd8: 4e66d606    	fadd.2d	v6, v16, v6
10003fcdc: 4fc79b47    	fmul.2d	v7, v26, v7[1]
10003fce0: 4e67d730    	fadd.2d	v16, v25, v7
10003fce4: 4fd19347    	fmul.2d	v7, v26, v17[0]
10003fce8: 4e67d6c7    	fadd.2d	v7, v22, v7
10003fcec: 4fd19b51    	fmul.2d	v17, v26, v17[1]
10003fcf0: 4e71d6f1    	fadd.2d	v17, v23, v17
10003fcf4: 3ce56ab6    	ldr	q22, [x21, x5]
10003fcf8: 91000886    	add	x6, x4, #2
10003fcfc: d37df0c6    	lsl	x6, x6, #3
10003fd00: 3ce66ab7    	ldr	q23, [x21, x6]
10003fd04: 4ed41a58    	uzp1.2d	v24, v18, v20
10003fd08: 6e76dc36    	fmul.2d	v22, v1, v22
10003fd0c: 4e76d716    	fadd.2d	v22, v24, v22
10003fd10: 4ed51a78    	uzp1.2d	v24, v19, v21
10003fd14: 6e77dc37    	fmul.2d	v23, v1, v23
10003fd18: 4e77d717    	fadd.2d	v23, v24, v23
10003fd1c: 8b040c66    	add	x6, x3, x4, lsl #3
10003fd20: ad005cd6    	stp	q22, q23, [x6]
10003fd24: 91006087    	add	x7, x4, #24
10003fd28: d37df0e8    	lsl	x8, x7, #3
10003fd2c: 3ce86ab6    	ldr	q22, [x21, x8]
10003fd30: 91006888    	add	x8, x4, #26
10003fd34: d37df108    	lsl	x8, x8, #3
10003fd38: 3ce86ab7    	ldr	q23, [x21, x8]
10003fd3c: 4ed45a52    	uzp2.2d	v18, v18, v20
10003fd40: 6e76dc34    	fmul.2d	v20, v1, v22
10003fd44: 4e74d652    	fadd.2d	v18, v18, v20
10003fd48: 4ed55a73    	uzp2.2d	v19, v19, v21
10003fd4c: 6e77dc34    	fmul.2d	v20, v1, v23
10003fd50: 4e74d673    	fadd.2d	v19, v19, v20
10003fd54: 8b070c67    	add	x7, x3, x7, lsl #3
10003fd58: ad004cf2    	stp	q18, q19, [x7]
10003fd5c: 91001088    	add	x8, x4, #4
10003fd60: d37df109    	lsl	x9, x8, #3
10003fd64: 3ce96ab2    	ldr	q18, [x21, x9]
10003fd68: 91001889    	add	x9, x4, #6
10003fd6c: d37df129    	lsl	x9, x9, #3
10003fd70: 3ce96ab3    	ldr	q19, [x21, x9]
10003fd74: 4ed018d4    	uzp1.2d	v20, v6, v16
10003fd78: 6e72dc32    	fmul.2d	v18, v1, v18
10003fd7c: 4e72d692    	fadd.2d	v18, v20, v18
10003fd80: 4ed118f4    	uzp1.2d	v20, v7, v17
10003fd84: 6e73dc33    	fmul.2d	v19, v1, v19
10003fd88: 4e73d693    	fadd.2d	v19, v20, v19
10003fd8c: 8b080c68    	add	x8, x3, x8, lsl #3
10003fd90: ad004d12    	stp	q18, q19, [x8]
10003fd94: 91007089    	add	x9, x4, #28
10003fd98: d37df12a    	lsl	x10, x9, #3
10003fd9c: 3cea6ab2    	ldr	q18, [x21, x10]
10003fda0: 9100788a    	add	x10, x4, #30
10003fda4: d37df14a    	lsl	x10, x10, #3
10003fda8: 3cea6ab3    	ldr	q19, [x21, x10]
10003fdac: 4ed058d0    	uzp2.2d	v16, v6, v16
10003fdb0: 6e72dc32    	fmul.2d	v18, v1, v18
10003fdb4: 4e72d610    	fadd.2d	v16, v16, v18
10003fdb8: 4ed158f1    	uzp2.2d	v17, v7, v17
10003fdbc: 6e73dc32    	fmul.2d	v18, v1, v19
10003fdc0: 4e72d631    	fadd.2d	v17, v17, v18
10003fdc4: 8b090c69    	add	x9, x3, x9, lsl #3
10003fdc8: ad004530    	stp	q16, q17, [x9]
10003fdcc: 91002084    	add	x4, x4, #8
10003fdd0: f100609f    	cmp	x4, #24
10003fdd4: 54ffcdc3    	b.lo	0x10003f78c <_mech_compact_borrowed_f64_packet_v1+0x78c>
10003fdd8: d1000442    	sub	x2, x2, #1
10003fddc: 910582d6    	add	x22, x22, #352
10003fde0: 91060063    	add	x3, x3, #384
10003fde4: 910602b5    	add	x21, x21, #384
10003fde8: b5ff98e2    	cbnz	x2, 0x10003f104 <_mech_compact_borrowed_f64_packet_v1+0x104>
10003fdec: aa1903e2    	mov	x2, x25
10003fdf0: f9000040    	str	x0, [x2]
10003fdf4: d2803000    	mov	x0, #384
10003fdf8: f9000440    	str	x0, [x2, #8]
10003fdfc: f9000840    	str	x0, [x2, #16]
10003fe00: d2800200    	mov	x0, #16
10003fe04: f9000c40    	str	x0, [x2, #24]
10003fe08: d2800300    	mov	x0, #24
10003fe0c: f9001040    	str	x0, [x2, #32]
10003fe10: aa0b03e1    	mov	x1, x11
10003fe14: f9001441    	str	x1, [x2, #40]
10003fe18: d2800001    	mov	x1, #0
10003fe1c: aa0103e0    	mov	x0, x1
10003fe20: 910483ff    	add	sp, sp, #288
10003fe24: a8c153f3    	ldp	x19, x20, [sp], #16
10003fe28: a8c15bf5    	ldp	x21, x22, [sp], #16
10003fe2c: a8c163f7    	ldp	x23, x24, [sp], #16
10003fe30: a8c16bf9    	ldp	x25, x26, [sp], #16
10003fe34: f84107fb    	ldr	x27, [sp], #16
10003fe38: a8c17bfd    	ldp	x29, x30, [sp], #16
10003fe3c: d65f0fff    	retab
10003fe40: 97ffecf0    	bl	0x10003b200 <_mech_compact_generic_borrowed_product>
10003fe44: 910483ff    	add	sp, sp, #288
10003fe48: a8c153f3    	ldp	x19, x20, [sp], #16
10003fe4c: a8c15bf5    	ldp	x21, x22, [sp], #16
10003fe50: a8c163f7    	ldp	x23, x24, [sp], #16
10003fe54: a8c16bf9    	ldp	x25, x26, [sp], #16
10003fe58: f84107fb    	ldr	x27, [sp], #16
10003fe5c: a8c17bfd    	ldp	x29, x30, [sp], #16
10003fe60: d65f0fff    	retab
10003fe64: aa1a03e0    	mov	x0, x26
10003fe68: aa1b03e1    	mov	x1, x27
10003fe6c: aa1903e2    	mov	x2, x25
10003fe70: 17fffff4    	b	0x10003fe40 <_mech_compact_borrowed_f64_packet_v1+0xe40>
10003fe74: aa1903e2    	mov	x2, x25
10003fe78: aa1a03e0    	mov	x0, x26
10003fe7c: aa1b03e1    	mov	x1, x27
10003fe80: 17fffff0    	b	0x10003fe40 <_mech_compact_borrowed_f64_packet_v1+0xe40>
		...
10003fe90: 00000010    	udf	#16
10003fe94: 00000000    	udf	#0
10003fe98: 00000016    	udf	#22
10003fe9c: 00000000    	udf	#0
10003fea0: 00000016    	udf	#22
10003fea4: 00000000    	udf	#0
10003fea8: 00000012    	udf	#18
10003feac: 00000000    	udf	#0
10003feb0: 00000012    	udf	#18
10003feb4: 00000000    	udf	#0
10003feb8: 00000018    	udf	#24
10003febc: 00000000    	udf	#0
10003fec0: 00000010    	udf	#16
10003fec4: 00000000    	udf	#0
10003fec8: 00000018    	udf	#24
10003fecc: 00000000    	udf	#0
