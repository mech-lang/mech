
/private/tmp/mech-polybench-unrolled-producer-aligned/all-entry/2mm/original/worker:	file format mach-o arm64

Disassembly of section __TEXT,__text:

000000010003f000 <_mech_compact_borrowed_f64_packet_v1>:
10003f000: d503237f    	pacibsp
10003f004: a9bf7bfd    	stp	x29, x30, [sp, #-16]!
10003f008: 910003fd    	mov	x29, sp
10003f00c: a9bf73fb    	stp	x27, x28, [sp, #-16]!
10003f010: a9bf6bf9    	stp	x25, x26, [sp, #-16]!
10003f014: a9bf63f7    	stp	x23, x24, [sp, #-16]!
10003f018: a9bf5bf5    	stp	x21, x22, [sp, #-16]!
10003f01c: a9bf53f3    	stp	x19, x20, [sp, #-16]!
10003f020: d10483ff    	sub	sp, sp, #288
10003f024: aa0203f9    	mov	x25, x2
10003f028: aa0003fb    	mov	x27, x0
10003f02c: f9400036    	ldr	x22, [x1]
10003f030: f940042b    	ldr	x11, [x1, #8]
10003f034: 3cc18030    	ldur	q16, [x1, #24]
10003f038: f9401833    	ldr	x19, [x1, #48]
10003f03c: f9401c2c    	ldr	x12, [x1, #56]
10003f040: 3cc48031    	ldur	q17, [x1, #72]
10003f044: f9403034    	ldr	x20, [x1, #96]
10003f048: f940342d    	ldr	x13, [x1, #104]
10003f04c: 3cc78032    	ldur	q18, [x1, #120]
10003f050: f9404835    	ldr	x21, [x1, #144]
10003f054: f9404c2e    	ldr	x14, [x1, #152]
10003f058: 3cca8033    	ldur	q19, [x1, #168]
10003f05c: f9406038    	ldr	x24, [x1, #192]
10003f060: f9406437    	ldr	x23, [x1, #200]
10003f064: aa0103fc    	mov	x28, x1
10003f068: 9c007354    	ldr	q20, 0x10003fed0 <_mech_compact_borrowed_f64_packet_v1+0xed0>
10003f06c: 6e341e10    	eor.16b	v16, v16, v20
10003f070: 9c007394    	ldr	q20, 0x10003fee0 <_mech_compact_borrowed_f64_packet_v1+0xee0>
10003f074: 6e341e31    	eor.16b	v17, v17, v20
10003f078: 4eb11e10    	orr.16b	v16, v16, v17
10003f07c: 9c0073b1    	ldr	q17, 0x10003fef0 <_mech_compact_borrowed_f64_packet_v1+0xef0>
10003f080: 6e311e51    	eor.16b	v17, v18, v17
10003f084: 4eb11e10    	orr.16b	v16, v16, v17
10003f088: 9c0073d1    	ldr	q17, 0x10003ff00 <_mech_compact_borrowed_f64_packet_v1+0xf00>
10003f08c: 6e311e71    	eor.16b	v17, v19, v17
10003f090: 4eb11e10    	orr.16b	v16, v16, v17
10003f094: d2802c0f    	mov	x15, #352
10003f098: ca0f016b    	eor	x11, x11, x15
10003f09c: d280318f    	mov	x15, #396
10003f0a0: ca0f018c    	eor	x12, x12, x15
10003f0a4: aa0c016b    	orr	x11, x11, x12
10003f0a8: d280360c    	mov	x12, #432
10003f0ac: ca0c01ac    	eor	x12, x13, x12
10003f0b0: aa0c016b    	orr	x11, x11, x12
10003f0b4: d27905cc    	eor	x12, x14, #0x180
10003f0b8: aa0c016b    	orr	x11, x11, x12
10003f0bc: 4e080d71    	dup.2d	v17, x11
10003f0c0: 4eb11e10    	orr.16b	v16, v16, v17
10003f0c4: 6eb0a610    	umaxp.4s	v16, v16, v16
10003f0c8: 4e083e0c    	mov.d	x12, v16[0]
10003f0cc: b5006e2c    	cbnz	x12, 0x10003fe90 <_mech_compact_borrowed_f64_packet_v1+0xe90>
10003f0d0: d2803001    	mov	x1, #384
10003f0d4: f0fffe0c    	adrp	x12, 0x100002000 <_mech_compact_generic_borrowed_product+0x3de0>
10003f0d8: 913af18c    	add	x12, x12, #3772
10003f0dc: d63f0180    	blr	x12
10003f0e0: aa0103fa    	mov	x26, x1
10003f0e4: b4006e80    	cbz	x0, 0x10003feb4 <_mech_compact_borrowed_f64_packet_v1+0xeb4>
10003f0e8: d2800102    	mov	x2, #8
10003f0ec: 9e670310    	fmov	d16, x24
10003f0f0: 4e080610    	dup.2d	v16, v16[0]
10003f0f4: 9e6702f1    	fmov	d17, x23
10003f0f8: 4e080631    	dup.2d	v17, v17[0]
10003f0fc: aa0003e3    	mov	x3, x0
10003f100: d2800004    	mov	x4, #0
10003f104: 4f00e412    	movi.16b	v18, #0
10003f108: 910022ce    	add	x14, x22, #8
10003f10c: 910003ef    	mov	x15, sp
10003f110: fd4002d3    	ldr	d19, [x22]
10003f114: 9102c2c1    	add	x1, x22, #176
10003f118: 4d408433    	ld1.d	{ v19 }[1], [x1]
10003f11c: d37df085    	lsl	x5, x4, #3
10003f120: 8b040e66    	add	x6, x19, x4, lsl #3
10003f124: ad405cd5    	ldp	q21, q23, [x6]
10003f128: 4fd59274    	fmul.2d	v20, v19, v21[0]
10003f12c: 4e74d654    	fadd.2d	v20, v18, v20
10003f130: 4fd59a75    	fmul.2d	v21, v19, v21[1]
10003f134: 4e75d655    	fadd.2d	v21, v18, v21
10003f138: 4fd79276    	fmul.2d	v22, v19, v23[0]
10003f13c: 4e76d656    	fadd.2d	v22, v18, v22
10003f140: 4fd79a77    	fmul.2d	v23, v19, v23[1]
10003f144: 4e77d657    	fadd.2d	v23, v18, v23
10003f148: 9100826d    	add	x13, x19, #32
10003f14c: 3ce569b9    	ldr	q25, [x13, x5]
10003f150: 4fd99278    	fmul.2d	v24, v19, v25[0]
10003f154: 4e78d658    	fadd.2d	v24, v18, v24
10003f158: 4fd99a73    	fmul.2d	v19, v19, v25[1]
10003f15c: 4e73d659    	fadd.2d	v25, v18, v19
10003f160: fd4006da    	ldr	d26, [x22, #8]
10003f164: 9102c1c1    	add	x1, x14, #176
10003f168: 4d40843a    	ld1.d	{ v26 }[1], [x1]
10003f16c: ad44ecdc    	ldp	q28, q27, [x6, #144]
10003f170: 4fdc9353    	fmul.2d	v19, v26, v28[0]
10003f174: 4e73d693    	fadd.2d	v19, v20, v19
10003f178: 4fdc9b54    	fmul.2d	v20, v26, v28[1]
10003f17c: 4e74d6b4    	fadd.2d	v20, v21, v20
10003f180: 4fdb9355    	fmul.2d	v21, v26, v27[0]
10003f184: 4e75d6d5    	fadd.2d	v21, v22, v21
10003f188: 4fdb9b56    	fmul.2d	v22, v26, v27[1]
10003f18c: 4e76d6f6    	fadd.2d	v22, v23, v22
10003f190: 9102c26c    	add	x12, x19, #176
10003f194: 3ce5699b    	ldr	q27, [x12, x5]
10003f198: 4fdb9357    	fmul.2d	v23, v26, v27[0]
10003f19c: 4e77d717    	fadd.2d	v23, v24, v23
10003f1a0: 4fdb9b58    	fmul.2d	v24, v26, v27[1]
10003f1a4: 4e78d738    	fadd.2d	v24, v25, v24
10003f1a8: 910042cd    	add	x13, x22, #16
10003f1ac: fd400ad9    	ldr	d25, [x22, #16]
10003f1b0: 9102c1ad    	add	x13, x13, #176
10003f1b4: 4d4085b9    	ld1.d	{ v25 }[1], [x13]
10003f1b8: ad4968db    	ldp	q27, q26, [x6, #288]
10003f1bc: 4fdb933c    	fmul.2d	v28, v25, v27[0]
10003f1c0: 4e7cd673    	fadd.2d	v19, v19, v28
10003f1c4: 4fdb9b3b    	fmul.2d	v27, v25, v27[1]
10003f1c8: 4e7bd694    	fadd.2d	v20, v20, v27
10003f1cc: 4fda933b    	fmul.2d	v27, v25, v26[0]
10003f1d0: 4e7bd6b5    	fadd.2d	v21, v21, v27
10003f1d4: 4fda9b3a    	fmul.2d	v26, v25, v26[1]
10003f1d8: 4e7ad6d6    	fadd.2d	v22, v22, v26
10003f1dc: 9105026b    	add	x11, x19, #320
10003f1e0: 3ce5697a    	ldr	q26, [x11, x5]
10003f1e4: 4fda933b    	fmul.2d	v27, v25, v26[0]
10003f1e8: 4e7bd6f7    	fadd.2d	v23, v23, v27
10003f1ec: 4fda9b39    	fmul.2d	v25, v25, v26[1]
10003f1f0: 4e79d718    	fadd.2d	v24, v24, v25
10003f1f4: 910062cc    	add	x12, x22, #24
10003f1f8: fd400ed9    	ldr	d25, [x22, #24]
10003f1fc: 9102c18c    	add	x12, x12, #176
10003f200: 4d408599    	ld1.d	{ v25 }[1], [x12]
10003f204: ad4de8db    	ldp	q27, q26, [x6, #432]
10003f208: 4fdb933c    	fmul.2d	v28, v25, v27[0]
10003f20c: 4e7cd673    	fadd.2d	v19, v19, v28
10003f210: 4fdb9b3b    	fmul.2d	v27, v25, v27[1]
10003f214: 4e7bd694    	fadd.2d	v20, v20, v27
10003f218: 4fda933b    	fmul.2d	v27, v25, v26[0]
10003f21c: 4e7bd6b5    	fadd.2d	v21, v21, v27
10003f220: 4fda9b3a    	fmul.2d	v26, v25, v26[1]
10003f224: 4e7ad6d6    	fadd.2d	v22, v22, v26
10003f228: 9107426a    	add	x10, x19, #464
10003f22c: 3ce5695a    	ldr	q26, [x10, x5]
10003f230: 4fda933b    	fmul.2d	v27, v25, v26[0]
10003f234: 4e7bd6f7    	fadd.2d	v23, v23, v27
10003f238: 4fda9b39    	fmul.2d	v25, v25, v26[1]
10003f23c: 4e79d718    	fadd.2d	v24, v24, v25
10003f240: 910082cb    	add	x11, x22, #32
10003f244: fd4012d9    	ldr	d25, [x22, #32]
10003f248: 9102c16b    	add	x11, x11, #176
10003f24c: 4d408579    	ld1.d	{ v25 }[1], [x11]
10003f250: ad5268db    	ldp	q27, q26, [x6, #576]
10003f254: 4fdb933c    	fmul.2d	v28, v25, v27[0]
10003f258: 4e7cd673    	fadd.2d	v19, v19, v28
10003f25c: 4fdb9b3b    	fmul.2d	v27, v25, v27[1]
10003f260: 4e7bd694    	fadd.2d	v20, v20, v27
10003f264: 4fda933b    	fmul.2d	v27, v25, v26[0]
10003f268: 4e7bd6b5    	fadd.2d	v21, v21, v27
10003f26c: 4fda9b3a    	fmul.2d	v26, v25, v26[1]
10003f270: 4e7ad6d6    	fadd.2d	v22, v22, v26
10003f274: 91098269    	add	x9, x19, #608
10003f278: 3ce5693a    	ldr	q26, [x9, x5]
10003f27c: 4fda933b    	fmul.2d	v27, v25, v26[0]
10003f280: 4e7bd6f7    	fadd.2d	v23, v23, v27
10003f284: 4fda9b39    	fmul.2d	v25, v25, v26[1]
10003f288: 4e79d718    	fadd.2d	v24, v24, v25
10003f28c: 9100a2ca    	add	x10, x22, #40
10003f290: fd4016d9    	ldr	d25, [x22, #40]
10003f294: 9102c14a    	add	x10, x10, #176
10003f298: 4d408559    	ld1.d	{ v25 }[1], [x10]
10003f29c: ad56e8db    	ldp	q27, q26, [x6, #720]
10003f2a0: 4fdb933c    	fmul.2d	v28, v25, v27[0]
10003f2a4: 4e7cd673    	fadd.2d	v19, v19, v28
10003f2a8: 4fdb9b3b    	fmul.2d	v27, v25, v27[1]
10003f2ac: 4e7bd694    	fadd.2d	v20, v20, v27
10003f2b0: 4fda933b    	fmul.2d	v27, v25, v26[0]
10003f2b4: 4e7bd6b5    	fadd.2d	v21, v21, v27
10003f2b8: 4fda9b3a    	fmul.2d	v26, v25, v26[1]
10003f2bc: 4e7ad6d6    	fadd.2d	v22, v22, v26
10003f2c0: 910bc268    	add	x8, x19, #752
10003f2c4: 3ce5691a    	ldr	q26, [x8, x5]
10003f2c8: 4fda933b    	fmul.2d	v27, v25, v26[0]
10003f2cc: 4e7bd6f7    	fadd.2d	v23, v23, v27
10003f2d0: 4fda9b39    	fmul.2d	v25, v25, v26[1]
10003f2d4: 4e79d718    	fadd.2d	v24, v24, v25
10003f2d8: 9100c2c9    	add	x9, x22, #48
10003f2dc: fd401ad9    	ldr	d25, [x22, #48]
10003f2e0: 9102c129    	add	x9, x9, #176
10003f2e4: 4d408539    	ld1.d	{ v25 }[1], [x9]
10003f2e8: ad5b68db    	ldp	q27, q26, [x6, #864]
10003f2ec: 4fdb933c    	fmul.2d	v28, v25, v27[0]
10003f2f0: 4e7cd673    	fadd.2d	v19, v19, v28
10003f2f4: 4fdb9b3b    	fmul.2d	v27, v25, v27[1]
10003f2f8: 4e7bd694    	fadd.2d	v20, v20, v27
10003f2fc: 4fda933b    	fmul.2d	v27, v25, v26[0]
10003f300: 4e7bd6b5    	fadd.2d	v21, v21, v27
10003f304: 4fda9b3a    	fmul.2d	v26, v25, v26[1]
10003f308: 4e7ad6d6    	fadd.2d	v22, v22, v26
10003f30c: 910e0267    	add	x7, x19, #896
10003f310: 3ce568fa    	ldr	q26, [x7, x5]
10003f314: 4fda933b    	fmul.2d	v27, v25, v26[0]
10003f318: 4e7bd6f7    	fadd.2d	v23, v23, v27
10003f31c: 4fda9b39    	fmul.2d	v25, v25, v26[1]
10003f320: 4e79d718    	fadd.2d	v24, v24, v25
10003f324: 9100e2c8    	add	x8, x22, #56
10003f328: fd401ed9    	ldr	d25, [x22, #56]
10003f32c: 9102c108    	add	x8, x8, #176
10003f330: 4d408519    	ld1.d	{ v25 }[1], [x8]
10003f334: 910fc0c8    	add	x8, x6, #1008
10003f338: ad40691b    	ldp	q27, q26, [x8]
10003f33c: 4fdb9327    	fmul.2d	v7, v25, v27[0]
10003f340: 4e67d667    	fadd.2d	v7, v19, v7
10003f344: 4fdb9b33    	fmul.2d	v19, v25, v27[1]
10003f348: 4e73d693    	fadd.2d	v19, v20, v19
10003f34c: 4fda9334    	fmul.2d	v20, v25, v26[0]
10003f350: 4e74d6b4    	fadd.2d	v20, v21, v20
10003f354: 4fda9b35    	fmul.2d	v21, v25, v26[1]
10003f358: 4e75d6d5    	fadd.2d	v21, v22, v21
10003f35c: 91104267    	add	x7, x19, #1040
10003f360: 3ce568fa    	ldr	q26, [x7, x5]
10003f364: 4fda9336    	fmul.2d	v22, v25, v26[0]
10003f368: 4e76d6f6    	fadd.2d	v22, v23, v22
10003f36c: 4fda9b37    	fmul.2d	v23, v25, v26[1]
10003f370: 4e77d717    	fadd.2d	v23, v24, v23
10003f374: 910102c7    	add	x7, x22, #64
10003f378: fd4022d8    	ldr	d24, [x22, #64]
10003f37c: 9102c0e7    	add	x7, x7, #176
10003f380: 4d4084f8    	ld1.d	{ v24 }[1], [x7]
10003f384: ad44e51a    	ldp	q26, q25, [x8, #144]
10003f388: 4fda9306    	fmul.2d	v6, v24, v26[0]
10003f38c: 4e66d4e6    	fadd.2d	v6, v7, v6
10003f390: 4fda9b07    	fmul.2d	v7, v24, v26[1]
10003f394: 4e67d667    	fadd.2d	v7, v19, v7
10003f398: 4fd99313    	fmul.2d	v19, v24, v25[0]
10003f39c: 4e73d693    	fadd.2d	v19, v20, v19
10003f3a0: 4fd99b14    	fmul.2d	v20, v24, v25[1]
10003f3a4: 4e74d6b4    	fadd.2d	v20, v21, v20
10003f3a8: 91128267    	add	x7, x19, #1184
10003f3ac: 3ce568f9    	ldr	q25, [x7, x5]
10003f3b0: 4fd99315    	fmul.2d	v21, v24, v25[0]
10003f3b4: 4e75d6d5    	fadd.2d	v21, v22, v21
10003f3b8: 4fd99b16    	fmul.2d	v22, v24, v25[1]
10003f3bc: 4e76d6f6    	fadd.2d	v22, v23, v22
10003f3c0: 910122c7    	add	x7, x22, #72
10003f3c4: fd4026d7    	ldr	d23, [x22, #72]
10003f3c8: 9102c0e7    	add	x7, x7, #176
10003f3cc: 4d4084f7    	ld1.d	{ v23 }[1], [x7]
10003f3d0: ad496119    	ldp	q25, q24, [x8, #288]
10003f3d4: 4fd992e5    	fmul.2d	v5, v23, v25[0]
10003f3d8: 4e65d4c5    	fadd.2d	v5, v6, v5
10003f3dc: 4fd99ae6    	fmul.2d	v6, v23, v25[1]
10003f3e0: 4e66d4e6    	fadd.2d	v6, v7, v6
10003f3e4: 4fd892e7    	fmul.2d	v7, v23, v24[0]
10003f3e8: 4e67d667    	fadd.2d	v7, v19, v7
10003f3ec: 4fd89af3    	fmul.2d	v19, v23, v24[1]
10003f3f0: 4e73d693    	fadd.2d	v19, v20, v19
10003f3f4: 9114c267    	add	x7, x19, #1328
10003f3f8: 3ce568f8    	ldr	q24, [x7, x5]
10003f3fc: 4fd892f4    	fmul.2d	v20, v23, v24[0]
10003f400: 4e74d6b4    	fadd.2d	v20, v21, v20
10003f404: 4fd89af5    	fmul.2d	v21, v23, v24[1]
10003f408: 4e75d6d5    	fadd.2d	v21, v22, v21
10003f40c: 910142c7    	add	x7, x22, #80
10003f410: fd402ad6    	ldr	d22, [x22, #80]
10003f414: 9102c0e7    	add	x7, x7, #176
10003f418: 4d4084f6    	ld1.d	{ v22 }[1], [x7]
10003f41c: ad4ddd18    	ldp	q24, q23, [x8, #432]
10003f420: 4fd892c4    	fmul.2d	v4, v22, v24[0]
10003f424: 4e64d4a4    	fadd.2d	v4, v5, v4
10003f428: 4fd89ac5    	fmul.2d	v5, v22, v24[1]
10003f42c: 4e65d4c5    	fadd.2d	v5, v6, v5
10003f430: 4fd792c6    	fmul.2d	v6, v22, v23[0]
10003f434: 4e66d4e6    	fadd.2d	v6, v7, v6
10003f438: 4fd79ac7    	fmul.2d	v7, v22, v23[1]
10003f43c: 4e67d667    	fadd.2d	v7, v19, v7
10003f440: 91170267    	add	x7, x19, #1472
10003f444: 3ce568f7    	ldr	q23, [x7, x5]
10003f448: 4fd792d3    	fmul.2d	v19, v22, v23[0]
10003f44c: 4e73d693    	fadd.2d	v19, v20, v19
10003f450: 4fd79ad4    	fmul.2d	v20, v22, v23[1]
10003f454: 4e74d6b4    	fadd.2d	v20, v21, v20
10003f458: 910162c7    	add	x7, x22, #88
10003f45c: fd402ed5    	ldr	d21, [x22, #88]
10003f460: 9102c0e7    	add	x7, x7, #176
10003f464: 4d4084f5    	ld1.d	{ v21 }[1], [x7]
10003f468: ad525917    	ldp	q23, q22, [x8, #576]
10003f46c: 4fd792a3    	fmul.2d	v3, v21, v23[0]
10003f470: 4e63d483    	fadd.2d	v3, v4, v3
10003f474: 4fd79aa4    	fmul.2d	v4, v21, v23[1]
10003f478: 4e64d4a4    	fadd.2d	v4, v5, v4
10003f47c: 4fd692a5    	fmul.2d	v5, v21, v22[0]
10003f480: 4e65d4c5    	fadd.2d	v5, v6, v5
10003f484: 4fd69aa6    	fmul.2d	v6, v21, v22[1]
10003f488: 4e66d4e6    	fadd.2d	v6, v7, v6
10003f48c: 91194267    	add	x7, x19, #1616
10003f490: 3ce568f6    	ldr	q22, [x7, x5]
10003f494: 4fd692a7    	fmul.2d	v7, v21, v22[0]
10003f498: 4e67d667    	fadd.2d	v7, v19, v7
10003f49c: 4fd69ab3    	fmul.2d	v19, v21, v22[1]
10003f4a0: 4e73d693    	fadd.2d	v19, v20, v19
10003f4a4: 910182c7    	add	x7, x22, #96
10003f4a8: fd4032d4    	ldr	d20, [x22, #96]
10003f4ac: 9102c0e7    	add	x7, x7, #176
10003f4b0: 4d4084f4    	ld1.d	{ v20 }[1], [x7]
10003f4b4: ad56d516    	ldp	q22, q21, [x8, #720]
10003f4b8: 4fd69282    	fmul.2d	v2, v20, v22[0]
10003f4bc: 4e62d462    	fadd.2d	v2, v3, v2
10003f4c0: 4fd69a83    	fmul.2d	v3, v20, v22[1]
10003f4c4: 4e63d483    	fadd.2d	v3, v4, v3
10003f4c8: 4fd59284    	fmul.2d	v4, v20, v21[0]
10003f4cc: 4e64d4a4    	fadd.2d	v4, v5, v4
10003f4d0: 4fd59a85    	fmul.2d	v5, v20, v21[1]
10003f4d4: 4e65d4c5    	fadd.2d	v5, v6, v5
10003f4d8: 911b8261    	add	x1, x19, #1760
10003f4dc: 3ce56835    	ldr	q21, [x1, x5]
10003f4e0: 4fd59286    	fmul.2d	v6, v20, v21[0]
10003f4e4: 4e66d4e6    	fadd.2d	v6, v7, v6
10003f4e8: 4fd59a87    	fmul.2d	v7, v20, v21[1]
10003f4ec: 4e67d667    	fadd.2d	v7, v19, v7
10003f4f0: 9101a2c7    	add	x7, x22, #104
10003f4f4: fd4036d3    	ldr	d19, [x22, #104]
10003f4f8: 9102c0e7    	add	x7, x7, #176
10003f4fc: 4d4084f3    	ld1.d	{ v19 }[1], [x7]
10003f500: ad5b5115    	ldp	q21, q20, [x8, #864]
10003f504: 4fd59261    	fmul.2d	v1, v19, v21[0]
10003f508: 4e61d441    	fadd.2d	v1, v2, v1
10003f50c: 4fd59a62    	fmul.2d	v2, v19, v21[1]
10003f510: 4e62d462    	fadd.2d	v2, v3, v2
10003f514: 4fd49263    	fmul.2d	v3, v19, v20[0]
10003f518: 4e63d483    	fadd.2d	v3, v4, v3
10003f51c: 4fd49a64    	fmul.2d	v4, v19, v20[1]
10003f520: 4e64d4a4    	fadd.2d	v4, v5, v4
10003f524: 911dc261    	add	x1, x19, #1904
10003f528: 3ce56834    	ldr	q20, [x1, x5]
10003f52c: 4fd49265    	fmul.2d	v5, v19, v20[0]
10003f530: 4e65d4c5    	fadd.2d	v5, v6, v5
10003f534: 4fd49a66    	fmul.2d	v6, v19, v20[1]
10003f538: 4e66d4e6    	fadd.2d	v6, v7, v6
10003f53c: 9101c2c1    	add	x1, x22, #112
10003f540: fd403ac7    	ldr	d7, [x22, #112]
10003f544: 9102c021    	add	x1, x1, #176
10003f548: 4d408427    	ld1.d	{ v7 }[1], [x1]
10003f54c: 911f80c7    	add	x7, x6, #2016
10003f550: ad404cf4    	ldp	q20, q19, [x7]
10003f554: 4fd490e0    	fmul.2d	v0, v7, v20[0]
10003f558: 4e60d420    	fadd.2d	v0, v1, v0
10003f55c: 4fd498e1    	fmul.2d	v1, v7, v20[1]
10003f560: 4e61d441    	fadd.2d	v1, v2, v1
10003f564: 4fd390e2    	fmul.2d	v2, v7, v19[0]
10003f568: 4e62d462    	fadd.2d	v2, v3, v2
10003f56c: 4fd398e3    	fmul.2d	v3, v7, v19[1]
10003f570: 4e63d483    	fadd.2d	v3, v4, v3
10003f574: 91200261    	add	x1, x19, #2048
10003f578: 3ce56833    	ldr	q19, [x1, x5]
10003f57c: 4fd390e4    	fmul.2d	v4, v7, v19[0]
10003f580: 4e64d4a4    	fadd.2d	v4, v5, v4
10003f584: 4fd398e5    	fmul.2d	v5, v7, v19[1]
10003f588: 4e65d4c5    	fadd.2d	v5, v6, v5
10003f58c: 9101e2c1    	add	x1, x22, #120
10003f590: fd403ec6    	ldr	d6, [x22, #120]
10003f594: 9102c021    	add	x1, x1, #176
10003f598: 4d408426    	ld1.d	{ v6 }[1], [x1]
10003f59c: ad449cf3    	ldp	q19, q7, [x7, #144]
10003f5a0: 4fd390d4    	fmul.2d	v20, v6, v19[0]
10003f5a4: 4e74d400    	fadd.2d	v0, v0, v20
10003f5a8: 4fd398d3    	fmul.2d	v19, v6, v19[1]
10003f5ac: 4e73d421    	fadd.2d	v1, v1, v19
10003f5b0: 4fc790d3    	fmul.2d	v19, v6, v7[0]
10003f5b4: 4e73d442    	fadd.2d	v2, v2, v19
10003f5b8: 4fc798c7    	fmul.2d	v7, v6, v7[1]
10003f5bc: 4e67d463    	fadd.2d	v3, v3, v7
10003f5c0: 91224261    	add	x1, x19, #2192
10003f5c4: 3ce56827    	ldr	q7, [x1, x5]
10003f5c8: 4fc790d3    	fmul.2d	v19, v6, v7[0]
10003f5cc: 4e73d484    	fadd.2d	v4, v4, v19
10003f5d0: 4fc798c6    	fmul.2d	v6, v6, v7[1]
10003f5d4: 4e66d4a5    	fadd.2d	v5, v5, v6
10003f5d8: 910202c1    	add	x1, x22, #128
10003f5dc: fd4042c6    	ldr	d6, [x22, #128]
10003f5e0: 9102c021    	add	x1, x1, #176
10003f5e4: 4d408426    	ld1.d	{ v6 }[1], [x1]
10003f5e8: ad491cf3    	ldp	q19, q7, [x7, #288]
10003f5ec: 4fd390d4    	fmul.2d	v20, v6, v19[0]
10003f5f0: 4e74d400    	fadd.2d	v0, v0, v20
10003f5f4: 4fd398d3    	fmul.2d	v19, v6, v19[1]
10003f5f8: 4e73d421    	fadd.2d	v1, v1, v19
10003f5fc: 4fc790d3    	fmul.2d	v19, v6, v7[0]
10003f600: 4e73d442    	fadd.2d	v2, v2, v19
10003f604: 4fc798c7    	fmul.2d	v7, v6, v7[1]
10003f608: 4e67d463    	fadd.2d	v3, v3, v7
10003f60c: 91248261    	add	x1, x19, #2336
10003f610: 3ce56827    	ldr	q7, [x1, x5]
10003f614: 4fc790d3    	fmul.2d	v19, v6, v7[0]
10003f618: 4e73d484    	fadd.2d	v4, v4, v19
10003f61c: 4fc798c6    	fmul.2d	v6, v6, v7[1]
10003f620: 4e66d4a5    	fadd.2d	v5, v5, v6
10003f624: 910222c1    	add	x1, x22, #136
10003f628: fd4046c6    	ldr	d6, [x22, #136]
10003f62c: 9102c021    	add	x1, x1, #176
10003f630: 4d408426    	ld1.d	{ v6 }[1], [x1]
10003f634: ad4d9cf3    	ldp	q19, q7, [x7, #432]
10003f638: 4fd390d4    	fmul.2d	v20, v6, v19[0]
10003f63c: 4e74d400    	fadd.2d	v0, v0, v20
10003f640: 4fd398d3    	fmul.2d	v19, v6, v19[1]
10003f644: 4e73d421    	fadd.2d	v1, v1, v19
10003f648: 4fc790d3    	fmul.2d	v19, v6, v7[0]
10003f64c: 4e73d442    	fadd.2d	v2, v2, v19
10003f650: 4fc798c7    	fmul.2d	v7, v6, v7[1]
10003f654: 4e67d463    	fadd.2d	v3, v3, v7
10003f658: 9126c261    	add	x1, x19, #2480
10003f65c: 3ce56827    	ldr	q7, [x1, x5]
10003f660: 4fc790d3    	fmul.2d	v19, v6, v7[0]
10003f664: 4e73d484    	fadd.2d	v4, v4, v19
10003f668: 4fc798c6    	fmul.2d	v6, v6, v7[1]
10003f66c: 4e66d4a5    	fadd.2d	v5, v5, v6
10003f670: 910242c1    	add	x1, x22, #144
10003f674: fd404ac6    	ldr	d6, [x22, #144]
10003f678: 9102c021    	add	x1, x1, #176
10003f67c: 4d408426    	ld1.d	{ v6 }[1], [x1]
10003f680: ad521cf3    	ldp	q19, q7, [x7, #576]
10003f684: 4fd390d4    	fmul.2d	v20, v6, v19[0]
10003f688: 4e74d400    	fadd.2d	v0, v0, v20
10003f68c: 4fd398d3    	fmul.2d	v19, v6, v19[1]
10003f690: 4e73d421    	fadd.2d	v1, v1, v19
10003f694: 4fc790d3    	fmul.2d	v19, v6, v7[0]
10003f698: 4e73d442    	fadd.2d	v2, v2, v19
10003f69c: 4fc798c7    	fmul.2d	v7, v6, v7[1]
10003f6a0: 4e67d463    	fadd.2d	v3, v3, v7
10003f6a4: 91290261    	add	x1, x19, #2624
10003f6a8: 3ce56827    	ldr	q7, [x1, x5]
10003f6ac: 4fc790d3    	fmul.2d	v19, v6, v7[0]
10003f6b0: 4e73d484    	fadd.2d	v4, v4, v19
10003f6b4: 4fc798c6    	fmul.2d	v6, v6, v7[1]
10003f6b8: 4e66d4a5    	fadd.2d	v5, v5, v6
10003f6bc: 910262c1    	add	x1, x22, #152
10003f6c0: fd404ec6    	ldr	d6, [x22, #152]
10003f6c4: 9102c021    	add	x1, x1, #176
10003f6c8: 4d408426    	ld1.d	{ v6 }[1], [x1]
10003f6cc: ad569cf3    	ldp	q19, q7, [x7, #720]
10003f6d0: 4fd390d4    	fmul.2d	v20, v6, v19[0]
10003f6d4: 4e74d400    	fadd.2d	v0, v0, v20
10003f6d8: 4fd398d3    	fmul.2d	v19, v6, v19[1]
10003f6dc: 4e73d421    	fadd.2d	v1, v1, v19
10003f6e0: 4fc790d3    	fmul.2d	v19, v6, v7[0]
10003f6e4: 4e73d442    	fadd.2d	v2, v2, v19
10003f6e8: 4fc798c7    	fmul.2d	v7, v6, v7[1]
10003f6ec: 4e67d463    	fadd.2d	v3, v3, v7
10003f6f0: 912b4261    	add	x1, x19, #2768
10003f6f4: 3ce56827    	ldr	q7, [x1, x5]
10003f6f8: 4fc790d3    	fmul.2d	v19, v6, v7[0]
10003f6fc: 4e73d484    	fadd.2d	v4, v4, v19
10003f700: 4fc798c6    	fmul.2d	v6, v6, v7[1]
10003f704: 4e66d4a5    	fadd.2d	v5, v5, v6
10003f708: 910282c1    	add	x1, x22, #160
10003f70c: fd4052c6    	ldr	d6, [x22, #160]
10003f710: 9102c021    	add	x1, x1, #176
10003f714: 4d408426    	ld1.d	{ v6 }[1], [x1]
10003f718: ad5b1cf3    	ldp	q19, q7, [x7, #864]
10003f71c: 4fd390d4    	fmul.2d	v20, v6, v19[0]
10003f720: 4e74d400    	fadd.2d	v0, v0, v20
10003f724: 4fd398d3    	fmul.2d	v19, v6, v19[1]
10003f728: 4e73d421    	fadd.2d	v1, v1, v19
10003f72c: 4fc790d3    	fmul.2d	v19, v6, v7[0]
10003f730: 4e73d442    	fadd.2d	v2, v2, v19
10003f734: 4fc798c7    	fmul.2d	v7, v6, v7[1]
10003f738: 4e67d463    	fadd.2d	v3, v3, v7
10003f73c: 912d8261    	add	x1, x19, #2912
10003f740: 3ce56827    	ldr	q7, [x1, x5]
10003f744: 4fc790d3    	fmul.2d	v19, v6, v7[0]
10003f748: 4e73d484    	fadd.2d	v4, v4, v19
10003f74c: 4fc798c6    	fmul.2d	v6, v6, v7[1]
10003f750: 4e66d4a5    	fadd.2d	v5, v5, v6
10003f754: 9102a2c1    	add	x1, x22, #168
10003f758: fd4056c6    	ldr	d6, [x22, #168]
10003f75c: 9102c021    	add	x1, x1, #176
10003f760: 4d408426    	ld1.d	{ v6 }[1], [x1]
10003f764: 912f40c1    	add	x1, x6, #3024
10003f768: ad404c27    	ldp	q7, q19, [x1]
10003f76c: 4fc790d4    	fmul.2d	v20, v6, v7[0]
10003f770: 4e74d400    	fadd.2d	v0, v0, v20
10003f774: 4fc798c7    	fmul.2d	v7, v6, v7[1]
10003f778: 4e67d427    	fadd.2d	v7, v1, v7
10003f77c: 4fd390c1    	fmul.2d	v1, v6, v19[0]
10003f780: 4e61d441    	fadd.2d	v1, v2, v1
10003f784: 4fd398c2    	fmul.2d	v2, v6, v19[1]
10003f788: 4e62d462    	fadd.2d	v2, v3, v2
10003f78c: 912fc261    	add	x1, x19, #3056
10003f790: 3ce56833    	ldr	q19, [x1, x5]
10003f794: 4fd390c3    	fmul.2d	v3, v6, v19[0]
10003f798: 4e63d483    	fadd.2d	v3, v4, v3
10003f79c: 4fd398c4    	fmul.2d	v4, v6, v19[1]
10003f7a0: 4e64d4a4    	fadd.2d	v4, v5, v4
10003f7a4: 6e60de00    	fmul.2d	v0, v16, v0
10003f7a8: 6e67de05    	fmul.2d	v5, v16, v7
10003f7ac: 8b0411e1    	add	x1, x15, x4, lsl #4
10003f7b0: ad001420    	stp	q0, q5, [x1]
10003f7b4: 6e61de00    	fmul.2d	v0, v16, v1
10003f7b8: 6e62de01    	fmul.2d	v1, v16, v2
10003f7bc: ad010420    	stp	q0, q1, [x1, #32]
10003f7c0: 6e63de00    	fmul.2d	v0, v16, v3
10003f7c4: 6e64de01    	fmul.2d	v1, v16, v4
10003f7c8: ad020420    	stp	q0, q1, [x1, #64]
10003f7cc: 91001884    	add	x4, x4, #6
10003f7d0: f100489f    	cmp	x4, #18
10003f7d4: 54ffc9e3    	b.lo	0x10003f110 <_mech_compact_borrowed_f64_packet_v1+0x110>
10003f7d8: d2800004    	mov	x4, #0
10003f7dc: 3cc003e0    	ldur	q0, [sp]
10003f7e0: d37df085    	lsl	x5, x4, #3
10003f7e4: 8b040e86    	add	x6, x20, x4, lsl #3
10003f7e8: ad4010c2    	ldp	q2, q4, [x6]
10003f7ec: 4fc29001    	fmul.2d	v1, v0, v2[0]
10003f7f0: 4e61d641    	fadd.2d	v1, v18, v1
10003f7f4: 4fc29802    	fmul.2d	v2, v0, v2[1]
10003f7f8: 4e62d642    	fadd.2d	v2, v18, v2
10003f7fc: 4fc49003    	fmul.2d	v3, v0, v4[0]
10003f800: 4e63d643    	fadd.2d	v3, v18, v3
10003f804: 4fc49804    	fmul.2d	v4, v0, v4[1]
10003f808: 4e64d644    	fadd.2d	v4, v18, v4
10003f80c: ad414cc6    	ldp	q6, q19, [x6, #32]
10003f810: 4fc69005    	fmul.2d	v5, v0, v6[0]
10003f814: 4e65d645    	fadd.2d	v5, v18, v5
10003f818: 4fc69806    	fmul.2d	v6, v0, v6[1]
10003f81c: 4e66d646    	fadd.2d	v6, v18, v6
10003f820: 4fd39007    	fmul.2d	v7, v0, v19[0]
10003f824: 4e67d647    	fadd.2d	v7, v18, v7
10003f828: 4fd39800    	fmul.2d	v0, v0, v19[1]
10003f82c: 4e60d640    	fadd.2d	v0, v18, v0
10003f830: 3cc103f3    	ldur	q19, [sp, #16]
10003f834: ad4650d5    	ldp	q21, q20, [x6, #192]
10003f838: 4fd59276    	fmul.2d	v22, v19, v21[0]
10003f83c: 4e76d421    	fadd.2d	v1, v1, v22
10003f840: 4fd59a75    	fmul.2d	v21, v19, v21[1]
10003f844: 4e75d442    	fadd.2d	v2, v2, v21
10003f848: 4fd49275    	fmul.2d	v21, v19, v20[0]
10003f84c: 4e75d463    	fadd.2d	v3, v3, v21
10003f850: 4fd49a74    	fmul.2d	v20, v19, v20[1]
10003f854: 4e74d484    	fadd.2d	v4, v4, v20
10003f858: ad4750d5    	ldp	q21, q20, [x6, #224]
10003f85c: 4fd59276    	fmul.2d	v22, v19, v21[0]
10003f860: 4e76d4a5    	fadd.2d	v5, v5, v22
10003f864: 4fd59a75    	fmul.2d	v21, v19, v21[1]
10003f868: 4e75d4c6    	fadd.2d	v6, v6, v21
10003f86c: 4fd49275    	fmul.2d	v21, v19, v20[0]
10003f870: 4e75d4e7    	fadd.2d	v7, v7, v21
10003f874: 4fd49a73    	fmul.2d	v19, v19, v20[1]
10003f878: 4e73d400    	fadd.2d	v0, v0, v19
10003f87c: 3cc203f3    	ldur	q19, [sp, #32]
10003f880: ad4c50d5    	ldp	q21, q20, [x6, #384]
10003f884: 4fd59276    	fmul.2d	v22, v19, v21[0]
10003f888: 4e76d421    	fadd.2d	v1, v1, v22
10003f88c: 4fd59a75    	fmul.2d	v21, v19, v21[1]
10003f890: 4e75d442    	fadd.2d	v2, v2, v21
10003f894: 4fd49275    	fmul.2d	v21, v19, v20[0]
10003f898: 4e75d463    	fadd.2d	v3, v3, v21
10003f89c: 4fd49a74    	fmul.2d	v20, v19, v20[1]
10003f8a0: 4e74d484    	fadd.2d	v4, v4, v20
10003f8a4: ad4d50d5    	ldp	q21, q20, [x6, #416]
10003f8a8: 4fd59276    	fmul.2d	v22, v19, v21[0]
10003f8ac: 4e76d4a5    	fadd.2d	v5, v5, v22
10003f8b0: 4fd59a75    	fmul.2d	v21, v19, v21[1]
10003f8b4: 4e75d4c6    	fadd.2d	v6, v6, v21
10003f8b8: 4fd49275    	fmul.2d	v21, v19, v20[0]
10003f8bc: 4e75d4e7    	fadd.2d	v7, v7, v21
10003f8c0: 4fd49a73    	fmul.2d	v19, v19, v20[1]
10003f8c4: 4e73d400    	fadd.2d	v0, v0, v19
10003f8c8: 3cc303f3    	ldur	q19, [sp, #48]
10003f8cc: ad5250d5    	ldp	q21, q20, [x6, #576]
10003f8d0: 4fd59276    	fmul.2d	v22, v19, v21[0]
10003f8d4: 4e76d421    	fadd.2d	v1, v1, v22
10003f8d8: 4fd59a75    	fmul.2d	v21, v19, v21[1]
10003f8dc: 4e75d442    	fadd.2d	v2, v2, v21
10003f8e0: 4fd49275    	fmul.2d	v21, v19, v20[0]
10003f8e4: 4e75d463    	fadd.2d	v3, v3, v21
10003f8e8: 4fd49a74    	fmul.2d	v20, v19, v20[1]
10003f8ec: 4e74d484    	fadd.2d	v4, v4, v20
10003f8f0: ad5350d5    	ldp	q21, q20, [x6, #608]
10003f8f4: 4fd59276    	fmul.2d	v22, v19, v21[0]
10003f8f8: 4e76d4a5    	fadd.2d	v5, v5, v22
10003f8fc: 4fd59a75    	fmul.2d	v21, v19, v21[1]
10003f900: 4e75d4c6    	fadd.2d	v6, v6, v21
10003f904: 4fd49275    	fmul.2d	v21, v19, v20[0]
10003f908: 4e75d4e7    	fadd.2d	v7, v7, v21
10003f90c: 4fd49a73    	fmul.2d	v19, v19, v20[1]
10003f910: 4e73d400    	fadd.2d	v0, v0, v19
10003f914: 3cc403f3    	ldur	q19, [sp, #64]
10003f918: ad5850d5    	ldp	q21, q20, [x6, #768]
10003f91c: 4fd59276    	fmul.2d	v22, v19, v21[0]
10003f920: 4e76d421    	fadd.2d	v1, v1, v22
10003f924: 4fd59a75    	fmul.2d	v21, v19, v21[1]
10003f928: 4e75d442    	fadd.2d	v2, v2, v21
10003f92c: 4fd49275    	fmul.2d	v21, v19, v20[0]
10003f930: 4e75d463    	fadd.2d	v3, v3, v21
10003f934: 4fd49a74    	fmul.2d	v20, v19, v20[1]
10003f938: 4e74d484    	fadd.2d	v4, v4, v20
10003f93c: ad5950d5    	ldp	q21, q20, [x6, #800]
10003f940: 4fd59276    	fmul.2d	v22, v19, v21[0]
10003f944: 4e76d4a5    	fadd.2d	v5, v5, v22
10003f948: 4fd59a75    	fmul.2d	v21, v19, v21[1]
10003f94c: 4e75d4c6    	fadd.2d	v6, v6, v21
10003f950: 4fd49275    	fmul.2d	v21, v19, v20[0]
10003f954: 4e75d4e7    	fadd.2d	v7, v7, v21
10003f958: 4fd49a73    	fmul.2d	v19, v19, v20[1]
10003f95c: 4e73d413    	fadd.2d	v19, v0, v19
10003f960: 3cc503f4    	ldur	q20, [sp, #80]
10003f964: ad5e54d6    	ldp	q22, q21, [x6, #960]
10003f968: 4fd69280    	fmul.2d	v0, v20, v22[0]
10003f96c: 4e60d420    	fadd.2d	v0, v1, v0
10003f970: 4fd69a81    	fmul.2d	v1, v20, v22[1]
10003f974: 4e61d441    	fadd.2d	v1, v2, v1
10003f978: 4fd59282    	fmul.2d	v2, v20, v21[0]
10003f97c: 4e62d462    	fadd.2d	v2, v3, v2
10003f980: 4fd59a83    	fmul.2d	v3, v20, v21[1]
10003f984: 4e63d483    	fadd.2d	v3, v4, v3
10003f988: ad5f54d6    	ldp	q22, q21, [x6, #992]
10003f98c: 4fd69284    	fmul.2d	v4, v20, v22[0]
10003f990: 4e64d4a4    	fadd.2d	v4, v5, v4
10003f994: 4fd69a85    	fmul.2d	v5, v20, v22[1]
10003f998: 4e65d4c5    	fadd.2d	v5, v6, v5
10003f99c: 4fd59286    	fmul.2d	v6, v20, v21[0]
10003f9a0: 4e66d4e6    	fadd.2d	v6, v7, v6
10003f9a4: 4fd59a87    	fmul.2d	v7, v20, v21[1]
10003f9a8: 4e67d667    	fadd.2d	v7, v19, v7
10003f9ac: 3cc603f3    	ldur	q19, [sp, #96]
10003f9b0: 911200c7    	add	x7, x6, #1152
10003f9b4: ad4050f5    	ldp	q21, q20, [x7]
10003f9b8: 4fd59276    	fmul.2d	v22, v19, v21[0]
10003f9bc: 4e76d400    	fadd.2d	v0, v0, v22
10003f9c0: 4fd59a75    	fmul.2d	v21, v19, v21[1]
10003f9c4: 4e75d421    	fadd.2d	v1, v1, v21
10003f9c8: 4fd49275    	fmul.2d	v21, v19, v20[0]
10003f9cc: 4e75d442    	fadd.2d	v2, v2, v21
10003f9d0: 4fd49a74    	fmul.2d	v20, v19, v20[1]
10003f9d4: 4e74d463    	fadd.2d	v3, v3, v20
10003f9d8: ad4150f5    	ldp	q21, q20, [x7, #32]
10003f9dc: 4fd59276    	fmul.2d	v22, v19, v21[0]
10003f9e0: 4e76d484    	fadd.2d	v4, v4, v22
10003f9e4: 4fd59a75    	fmul.2d	v21, v19, v21[1]
10003f9e8: 4e75d4a5    	fadd.2d	v5, v5, v21
10003f9ec: 4fd49275    	fmul.2d	v21, v19, v20[0]
10003f9f0: 4e75d4c6    	fadd.2d	v6, v6, v21
10003f9f4: 4fd49a73    	fmul.2d	v19, v19, v20[1]
10003f9f8: 4e73d4e7    	fadd.2d	v7, v7, v19
10003f9fc: 3cc703f3    	ldur	q19, [sp, #112]
10003fa00: ad4650f5    	ldp	q21, q20, [x7, #192]
10003fa04: 4fd59276    	fmul.2d	v22, v19, v21[0]
10003fa08: 4e76d400    	fadd.2d	v0, v0, v22
10003fa0c: 4fd59a75    	fmul.2d	v21, v19, v21[1]
10003fa10: 4e75d421    	fadd.2d	v1, v1, v21
10003fa14: 4fd49275    	fmul.2d	v21, v19, v20[0]
10003fa18: 4e75d442    	fadd.2d	v2, v2, v21
10003fa1c: 4fd49a74    	fmul.2d	v20, v19, v20[1]
10003fa20: 4e74d463    	fadd.2d	v3, v3, v20
10003fa24: ad4750f5    	ldp	q21, q20, [x7, #224]
10003fa28: 4fd59276    	fmul.2d	v22, v19, v21[0]
10003fa2c: 4e76d484    	fadd.2d	v4, v4, v22
10003fa30: 4fd59a75    	fmul.2d	v21, v19, v21[1]
10003fa34: 4e75d4a5    	fadd.2d	v5, v5, v21
10003fa38: 4fd49275    	fmul.2d	v21, v19, v20[0]
10003fa3c: 4e75d4c6    	fadd.2d	v6, v6, v21
10003fa40: 4fd49a73    	fmul.2d	v19, v19, v20[1]
10003fa44: 4e73d4e7    	fadd.2d	v7, v7, v19
10003fa48: 3cc803f3    	ldur	q19, [sp, #128]
10003fa4c: ad4c50f5    	ldp	q21, q20, [x7, #384]
10003fa50: 4fd59276    	fmul.2d	v22, v19, v21[0]
10003fa54: 4e76d400    	fadd.2d	v0, v0, v22
10003fa58: 4fd59a75    	fmul.2d	v21, v19, v21[1]
10003fa5c: 4e75d421    	fadd.2d	v1, v1, v21
10003fa60: 4fd49275    	fmul.2d	v21, v19, v20[0]
10003fa64: 4e75d442    	fadd.2d	v2, v2, v21
10003fa68: 4fd49a74    	fmul.2d	v20, v19, v20[1]
10003fa6c: 4e74d463    	fadd.2d	v3, v3, v20
10003fa70: ad4d50f5    	ldp	q21, q20, [x7, #416]
10003fa74: 4fd59276    	fmul.2d	v22, v19, v21[0]
10003fa78: 4e76d484    	fadd.2d	v4, v4, v22
10003fa7c: 4fd59a75    	fmul.2d	v21, v19, v21[1]
10003fa80: 4e75d4a5    	fadd.2d	v5, v5, v21
10003fa84: 4fd49275    	fmul.2d	v21, v19, v20[0]
10003fa88: 4e75d4c6    	fadd.2d	v6, v6, v21
10003fa8c: 4fd49a73    	fmul.2d	v19, v19, v20[1]
10003fa90: 4e73d4e7    	fadd.2d	v7, v7, v19
10003fa94: 3cc903f3    	ldur	q19, [sp, #144]
10003fa98: ad5250f5    	ldp	q21, q20, [x7, #576]
10003fa9c: 4fd59276    	fmul.2d	v22, v19, v21[0]
10003faa0: 4e76d400    	fadd.2d	v0, v0, v22
10003faa4: 4fd59a75    	fmul.2d	v21, v19, v21[1]
10003faa8: 4e75d421    	fadd.2d	v1, v1, v21
10003faac: 4fd49275    	fmul.2d	v21, v19, v20[0]
10003fab0: 4e75d442    	fadd.2d	v2, v2, v21
10003fab4: 4fd49a74    	fmul.2d	v20, v19, v20[1]
10003fab8: 4e74d463    	fadd.2d	v3, v3, v20
10003fabc: ad5350f5    	ldp	q21, q20, [x7, #608]
10003fac0: 4fd59276    	fmul.2d	v22, v19, v21[0]
10003fac4: 4e76d484    	fadd.2d	v4, v4, v22
10003fac8: 4fd59a75    	fmul.2d	v21, v19, v21[1]
10003facc: 4e75d4a5    	fadd.2d	v5, v5, v21
10003fad0: 4fd49275    	fmul.2d	v21, v19, v20[0]
10003fad4: 4e75d4c6    	fadd.2d	v6, v6, v21
10003fad8: 4fd49a73    	fmul.2d	v19, v19, v20[1]
10003fadc: 4e73d4e7    	fadd.2d	v7, v7, v19
10003fae0: 3cca03f3    	ldur	q19, [sp, #160]
10003fae4: ad5850f5    	ldp	q21, q20, [x7, #768]
10003fae8: 4fd59276    	fmul.2d	v22, v19, v21[0]
10003faec: 4e76d400    	fadd.2d	v0, v0, v22
10003faf0: 4fd59a75    	fmul.2d	v21, v19, v21[1]
10003faf4: 4e75d421    	fadd.2d	v1, v1, v21
10003faf8: 4fd49275    	fmul.2d	v21, v19, v20[0]
10003fafc: 4e75d442    	fadd.2d	v2, v2, v21
10003fb00: 4fd49a74    	fmul.2d	v20, v19, v20[1]
10003fb04: 4e74d463    	fadd.2d	v3, v3, v20
10003fb08: ad5950f5    	ldp	q21, q20, [x7, #800]
10003fb0c: 4fd59276    	fmul.2d	v22, v19, v21[0]
10003fb10: 4e76d484    	fadd.2d	v4, v4, v22
10003fb14: 4fd59a75    	fmul.2d	v21, v19, v21[1]
10003fb18: 4e75d4a5    	fadd.2d	v5, v5, v21
10003fb1c: 4fd49275    	fmul.2d	v21, v19, v20[0]
10003fb20: 4e75d4c6    	fadd.2d	v6, v6, v21
10003fb24: 4fd49a73    	fmul.2d	v19, v19, v20[1]
10003fb28: 4e73d4e7    	fadd.2d	v7, v7, v19
10003fb2c: 3ccb03f3    	ldur	q19, [sp, #176]
10003fb30: ad5e50f5    	ldp	q21, q20, [x7, #960]
10003fb34: 4fd59276    	fmul.2d	v22, v19, v21[0]
10003fb38: 4e76d400    	fadd.2d	v0, v0, v22
10003fb3c: 4fd59a75    	fmul.2d	v21, v19, v21[1]
10003fb40: 4e75d421    	fadd.2d	v1, v1, v21
10003fb44: 4fd49275    	fmul.2d	v21, v19, v20[0]
10003fb48: 4e75d442    	fadd.2d	v2, v2, v21
10003fb4c: 4fd49a74    	fmul.2d	v20, v19, v20[1]
10003fb50: 4e74d463    	fadd.2d	v3, v3, v20
10003fb54: ad5f50f5    	ldp	q21, q20, [x7, #992]
10003fb58: 4fd59276    	fmul.2d	v22, v19, v21[0]
10003fb5c: 4e76d484    	fadd.2d	v4, v4, v22
10003fb60: 4fd59a75    	fmul.2d	v21, v19, v21[1]
10003fb64: 4e75d4a5    	fadd.2d	v5, v5, v21
10003fb68: 4fd49275    	fmul.2d	v21, v19, v20[0]
10003fb6c: 4e75d4c6    	fadd.2d	v6, v6, v21
10003fb70: 4fd49a73    	fmul.2d	v19, v19, v20[1]
10003fb74: 4e73d4e7    	fadd.2d	v7, v7, v19
10003fb78: 3ccc03f3    	ldur	q19, [sp, #192]
10003fb7c: 912400c6    	add	x6, x6, #2304
10003fb80: ad4050d5    	ldp	q21, q20, [x6]
10003fb84: 4fd59276    	fmul.2d	v22, v19, v21[0]
10003fb88: 4e76d400    	fadd.2d	v0, v0, v22
10003fb8c: 4fd59a75    	fmul.2d	v21, v19, v21[1]
10003fb90: 4e75d421    	fadd.2d	v1, v1, v21
10003fb94: 4fd49275    	fmul.2d	v21, v19, v20[0]
10003fb98: 4e75d442    	fadd.2d	v2, v2, v21
10003fb9c: 4fd49a74    	fmul.2d	v20, v19, v20[1]
10003fba0: 4e74d463    	fadd.2d	v3, v3, v20
10003fba4: ad4150d5    	ldp	q21, q20, [x6, #32]
10003fba8: 4fd59276    	fmul.2d	v22, v19, v21[0]
10003fbac: 4e76d484    	fadd.2d	v4, v4, v22
10003fbb0: 4fd59a75    	fmul.2d	v21, v19, v21[1]
10003fbb4: 4e75d4a5    	fadd.2d	v5, v5, v21
10003fbb8: 4fd49275    	fmul.2d	v21, v19, v20[0]
10003fbbc: 4e75d4c6    	fadd.2d	v6, v6, v21
10003fbc0: 4fd49a73    	fmul.2d	v19, v19, v20[1]
10003fbc4: 4e73d4e7    	fadd.2d	v7, v7, v19
10003fbc8: 3ccd03f3    	ldur	q19, [sp, #208]
10003fbcc: ad4650d5    	ldp	q21, q20, [x6, #192]
10003fbd0: 4fd59276    	fmul.2d	v22, v19, v21[0]
10003fbd4: 4e76d400    	fadd.2d	v0, v0, v22
10003fbd8: 4fd59a75    	fmul.2d	v21, v19, v21[1]
10003fbdc: 4e75d421    	fadd.2d	v1, v1, v21
10003fbe0: 4fd49275    	fmul.2d	v21, v19, v20[0]
10003fbe4: 4e75d442    	fadd.2d	v2, v2, v21
10003fbe8: 4fd49a74    	fmul.2d	v20, v19, v20[1]
10003fbec: 4e74d463    	fadd.2d	v3, v3, v20
10003fbf0: ad4750d5    	ldp	q21, q20, [x6, #224]
10003fbf4: 4fd59276    	fmul.2d	v22, v19, v21[0]
10003fbf8: 4e76d484    	fadd.2d	v4, v4, v22
10003fbfc: 4fd59a75    	fmul.2d	v21, v19, v21[1]
10003fc00: 4e75d4a5    	fadd.2d	v5, v5, v21
10003fc04: 4fd49275    	fmul.2d	v21, v19, v20[0]
10003fc08: 4e75d4c6    	fadd.2d	v6, v6, v21
10003fc0c: 4fd49a73    	fmul.2d	v19, v19, v20[1]
10003fc10: 4e73d4e7    	fadd.2d	v7, v7, v19
10003fc14: 3cce03f3    	ldur	q19, [sp, #224]
10003fc18: ad4c50d5    	ldp	q21, q20, [x6, #384]
10003fc1c: 4fd59276    	fmul.2d	v22, v19, v21[0]
10003fc20: 4e76d400    	fadd.2d	v0, v0, v22
10003fc24: 4fd59a75    	fmul.2d	v21, v19, v21[1]
10003fc28: 4e75d421    	fadd.2d	v1, v1, v21
10003fc2c: 4fd49275    	fmul.2d	v21, v19, v20[0]
10003fc30: 4e75d442    	fadd.2d	v2, v2, v21
10003fc34: 4fd49a74    	fmul.2d	v20, v19, v20[1]
10003fc38: 4e74d463    	fadd.2d	v3, v3, v20
10003fc3c: ad4d50d5    	ldp	q21, q20, [x6, #416]
10003fc40: 4fd59276    	fmul.2d	v22, v19, v21[0]
10003fc44: 4e76d484    	fadd.2d	v4, v4, v22
10003fc48: 4fd59a75    	fmul.2d	v21, v19, v21[1]
10003fc4c: 4e75d4a5    	fadd.2d	v5, v5, v21
10003fc50: 4fd49275    	fmul.2d	v21, v19, v20[0]
10003fc54: 4e75d4c6    	fadd.2d	v6, v6, v21
10003fc58: 4fd49a73    	fmul.2d	v19, v19, v20[1]
10003fc5c: 4e73d4e7    	fadd.2d	v7, v7, v19
10003fc60: 3ccf03f3    	ldur	q19, [sp, #240]
10003fc64: ad5250d5    	ldp	q21, q20, [x6, #576]
10003fc68: 4fd59276    	fmul.2d	v22, v19, v21[0]
10003fc6c: 4e76d400    	fadd.2d	v0, v0, v22
10003fc70: 4fd59a75    	fmul.2d	v21, v19, v21[1]
10003fc74: 4e75d421    	fadd.2d	v1, v1, v21
10003fc78: 4fd49275    	fmul.2d	v21, v19, v20[0]
10003fc7c: 4e75d442    	fadd.2d	v2, v2, v21
10003fc80: 4fd49a74    	fmul.2d	v20, v19, v20[1]
10003fc84: 4e74d463    	fadd.2d	v3, v3, v20
10003fc88: ad5350d5    	ldp	q21, q20, [x6, #608]
10003fc8c: 4fd5927f    	fmul.2d	v31, v19, v21[0]
10003fc90: 4e7fd49f    	fadd.2d	v31, v4, v31
10003fc94: 4fd59a64    	fmul.2d	v4, v19, v21[1]
10003fc98: 4e64d4a4    	fadd.2d	v4, v5, v4
10003fc9c: 4fd49265    	fmul.2d	v5, v19, v20[0]
10003fca0: 4e65d4c5    	fadd.2d	v5, v6, v5
10003fca4: 4fd49a66    	fmul.2d	v6, v19, v20[1]
10003fca8: 4e66d4e6    	fadd.2d	v6, v7, v6
10003fcac: 3dc043e7    	ldr	q7, [sp, #256]
10003fcb0: ad584cd4    	ldp	q20, q19, [x6, #768]
10003fcb4: 4fd490fe    	fmul.2d	v30, v7, v20[0]
10003fcb8: 4e7ed41e    	fadd.2d	v30, v0, v30
10003fcbc: 4fd498e0    	fmul.2d	v0, v7, v20[1]
10003fcc0: 4e60d420    	fadd.2d	v0, v1, v0
10003fcc4: 4fd390e1    	fmul.2d	v1, v7, v19[0]
10003fcc8: 4e61d442    	fadd.2d	v2, v2, v1
10003fccc: 4fd398e1    	fmul.2d	v1, v7, v19[1]
10003fcd0: 4e61d463    	fadd.2d	v3, v3, v1
10003fcd4: ad5904d3    	ldp	q19, q1, [x6, #800]
10003fcd8: 4fd390fd    	fmul.2d	v29, v7, v19[0]
10003fcdc: 4e7dd7fd    	fadd.2d	v29, v31, v29
10003fce0: 4fd398ff    	fmul.2d	v31, v7, v19[1]
10003fce4: 4e7fd484    	fadd.2d	v4, v4, v31
10003fce8: 4fc190ff    	fmul.2d	v31, v7, v1[0]
10003fcec: 4e7fd4a5    	fadd.2d	v5, v5, v31
10003fcf0: 4fc198ff    	fmul.2d	v31, v7, v1[1]
10003fcf4: 4e7fd4c6    	fadd.2d	v6, v6, v31
10003fcf8: 3dc047e7    	ldr	q7, [sp, #272]
10003fcfc: ad5e4cdc    	ldp	q28, q19, [x6, #960]
10003fd00: 4fdc90ff    	fmul.2d	v31, v7, v28[0]
10003fd04: 4e7fd7df    	fadd.2d	v31, v30, v31
10003fd08: 4fdc98fc    	fmul.2d	v28, v7, v28[1]
10003fd0c: 4e7cd401    	fadd.2d	v1, v0, v28
10003fd10: 4fd390fc    	fmul.2d	v28, v7, v19[0]
10003fd14: 4e7cd440    	fadd.2d	v0, v2, v28
10003fd18: 4fd398fc    	fmul.2d	v28, v7, v19[1]
10003fd1c: 4e7cd462    	fadd.2d	v2, v3, v28
10003fd20: ad5f78dc    	ldp	q28, q30, [x6, #992]
10003fd24: 4fdc90fb    	fmul.2d	v27, v7, v28[0]
10003fd28: 4e7bd7bb    	fadd.2d	v27, v29, v27
10003fd2c: 4fdc98fc    	fmul.2d	v28, v7, v28[1]
10003fd30: 4e7cd49d    	fadd.2d	v29, v4, v28
10003fd34: 4fde90fc    	fmul.2d	v28, v7, v30[0]
10003fd38: 4e7cd4bc    	fadd.2d	v28, v5, v28
10003fd3c: 4fde98fe    	fmul.2d	v30, v7, v30[1]
10003fd40: 4e7ed4de    	fadd.2d	v30, v6, v30
10003fd44: 3ce56aa3    	ldr	q3, [x21, x5]
10003fd48: 91000881    	add	x1, x4, #2
10003fd4c: d37df021    	lsl	x1, x1, #3
10003fd50: 3ce16aa4    	ldr	q4, [x21, x1]
10003fd54: 4ec11be5    	uzp1.2d	v5, v31, v1
10003fd58: 6e63de23    	fmul.2d	v3, v17, v3
10003fd5c: 4e63d4a3    	fadd.2d	v3, v5, v3
10003fd60: 4ec21805    	uzp1.2d	v5, v0, v2
10003fd64: 6e64de24    	fmul.2d	v4, v17, v4
10003fd68: 4e64d4a4    	fadd.2d	v4, v5, v4
10003fd6c: 8b040c61    	add	x1, x3, x4, lsl #3
10003fd70: ad001023    	stp	q3, q4, [x1]
10003fd74: 91006081    	add	x1, x4, #24
10003fd78: d37df025    	lsl	x5, x1, #3
10003fd7c: 3ce56aa3    	ldr	q3, [x21, x5]
10003fd80: 91006885    	add	x5, x4, #26
10003fd84: d37df0a5    	lsl	x5, x5, #3
10003fd88: 3ce56aa4    	ldr	q4, [x21, x5]
10003fd8c: 4ec15bff    	uzp2.2d	v31, v31, v1
10003fd90: 6e63de21    	fmul.2d	v1, v17, v3
10003fd94: 4e61d7ff    	fadd.2d	v31, v31, v1
10003fd98: 4ec25800    	uzp2.2d	v0, v0, v2
10003fd9c: 6e64de21    	fmul.2d	v1, v17, v4
10003fda0: 4e61d400    	fadd.2d	v0, v0, v1
10003fda4: 8b010c61    	add	x1, x3, x1, lsl #3
10003fda8: ad00003f    	stp	q31, q0, [x1]
10003fdac: 91001081    	add	x1, x4, #4
10003fdb0: d37df025    	lsl	x5, x1, #3
10003fdb4: 3ce56abf    	ldr	q31, [x21, x5]
10003fdb8: 91001885    	add	x5, x4, #6
10003fdbc: d37df0a5    	lsl	x5, x5, #3
10003fdc0: 3ce56aa0    	ldr	q0, [x21, x5]
10003fdc4: 4edd1b61    	uzp1.2d	v1, v27, v29
10003fdc8: 6e7fde3f    	fmul.2d	v31, v17, v31
10003fdcc: 4e7fd43f    	fadd.2d	v31, v1, v31
10003fdd0: 4ede1b81    	uzp1.2d	v1, v28, v30
10003fdd4: 6e60de20    	fmul.2d	v0, v17, v0
10003fdd8: 4e60d420    	fadd.2d	v0, v1, v0
10003fddc: 8b010c61    	add	x1, x3, x1, lsl #3
10003fde0: ad00003f    	stp	q31, q0, [x1]
10003fde4: 91007081    	add	x1, x4, #28
10003fde8: d37df025    	lsl	x5, x1, #3
10003fdec: 3ce56abf    	ldr	q31, [x21, x5]
10003fdf0: 91007885    	add	x5, x4, #30
10003fdf4: d37df0a5    	lsl	x5, x5, #3
10003fdf8: 3ce56aa0    	ldr	q0, [x21, x5]
10003fdfc: 4edd5b61    	uzp2.2d	v1, v27, v29
10003fe00: 6e7fde3f    	fmul.2d	v31, v17, v31
10003fe04: 4e7fd43f    	fadd.2d	v31, v1, v31
10003fe08: 4ede5b9e    	uzp2.2d	v30, v28, v30
10003fe0c: 6e60de20    	fmul.2d	v0, v17, v0
10003fe10: 4e60d7de    	fadd.2d	v30, v30, v0
10003fe14: 8b010c61    	add	x1, x3, x1, lsl #3
10003fe18: ad00783f    	stp	q31, q30, [x1]
10003fe1c: 91002084    	add	x4, x4, #8
10003fe20: f100609f    	cmp	x4, #24
10003fe24: 54ffcdc3    	b.lo	0x10003f7dc <_mech_compact_borrowed_f64_packet_v1+0x7dc>
10003fe28: d1000442    	sub	x2, x2, #1
10003fe2c: 910582d6    	add	x22, x22, #352
10003fe30: 91060063    	add	x3, x3, #384
10003fe34: 910602b5    	add	x21, x21, #384
10003fe38: b5ff9642    	cbnz	x2, 0x10003f100 <_mech_compact_borrowed_f64_packet_v1+0x100>
10003fe3c: aa1903e2    	mov	x2, x25
10003fe40: f9000040    	str	x0, [x2]
10003fe44: d2803000    	mov	x0, #384
10003fe48: f9000440    	str	x0, [x2, #8]
10003fe4c: f9000840    	str	x0, [x2, #16]
10003fe50: d2800200    	mov	x0, #16
10003fe54: f9000c40    	str	x0, [x2, #24]
10003fe58: d2800300    	mov	x0, #24
10003fe5c: f9001040    	str	x0, [x2, #32]
10003fe60: aa1a03e1    	mov	x1, x26
10003fe64: f9001441    	str	x1, [x2, #40]
10003fe68: d2800001    	mov	x1, #0
10003fe6c: aa0103e0    	mov	x0, x1
10003fe70: 910483ff    	add	sp, sp, #288
10003fe74: a8c153f3    	ldp	x19, x20, [sp], #16
10003fe78: a8c15bf5    	ldp	x21, x22, [sp], #16
10003fe7c: a8c163f7    	ldp	x23, x24, [sp], #16
10003fe80: a8c16bf9    	ldp	x25, x26, [sp], #16
10003fe84: a8c173fb    	ldp	x27, x28, [sp], #16
10003fe88: a8c17bfd    	ldp	x29, x30, [sp], #16
10003fe8c: d65f0fff    	retab
10003fe90: 97ffecdc    	bl	0x10003b200 <_mech_compact_generic_borrowed_product>
10003fe94: 910483ff    	add	sp, sp, #288
10003fe98: a8c153f3    	ldp	x19, x20, [sp], #16
10003fe9c: a8c15bf5    	ldp	x21, x22, [sp], #16
10003fea0: a8c163f7    	ldp	x23, x24, [sp], #16
10003fea4: a8c16bf9    	ldp	x25, x26, [sp], #16
10003fea8: a8c173fb    	ldp	x27, x28, [sp], #16
10003feac: a8c17bfd    	ldp	x29, x30, [sp], #16
10003feb0: d65f0fff    	retab
10003feb4: aa1b03e0    	mov	x0, x27
10003feb8: aa1c03e1    	mov	x1, x28
10003febc: aa1903e2    	mov	x2, x25
10003fec0: 17fffff4    	b	0x10003fe90 <_mech_compact_borrowed_f64_packet_v1+0xe90>
		...
10003fed0: 00000010    	udf	#16
10003fed4: 00000000    	udf	#0
10003fed8: 00000016    	udf	#22
10003fedc: 00000000    	udf	#0
10003fee0: 00000016    	udf	#22
10003fee4: 00000000    	udf	#0
10003fee8: 00000012    	udf	#18
10003feec: 00000000    	udf	#0
10003fef0: 00000012    	udf	#18
10003fef4: 00000000    	udf	#0
10003fef8: 00000018    	udf	#24
10003fefc: 00000000    	udf	#0
10003ff00: 00000010    	udf	#16
10003ff04: 00000000    	udf	#0
10003ff08: 00000018    	udf	#24
10003ff0c: 00000000    	udf	#0
