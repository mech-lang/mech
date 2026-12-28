
/private/tmp/mech-polybench-caller-output-matvec/all-arm/whole/arm/mvt/original/worker:	file format mach-o arm64

Disassembly of section __TEXT,__text:

000000010003c700 <_mech_compact_f64_group_into_v1>:
10003c700: d503237f    	pacibsp
10003c704: a9bf7bfd    	stp	x29, x30, [sp, #-16]!
10003c708: 910003fd    	mov	x29, sp
10003c70c: f81f0ffc    	str	x28, [sp, #-16]!
10003c710: a9bf6ffa    	stp	x26, x27, [sp, #-16]!
10003c714: a9bf67f5    	stp	x21, x25, [sp, #-16]!
10003c718: a9bf53f3    	stp	x19, x20, [sp, #-16]!
10003c71c: 6dbf3fee    	stp	d14, d15, [sp, #-16]!
10003c720: 6dbf27e8    	stp	d8, d9, [sp, #-16]!
10003c724: f9400003    	ldr	x3, [x0]
10003c728: f9400407    	ldr	x7, [x0, #8]
10003c72c: f9400806    	ldr	x6, [x0, #16]
10003c730: f9400c04    	ldr	x4, [x0, #24]
10003c734: aa0003e8    	mov	x8, x0
10003c738: d280c800    	mov	x0, #1600
10003c73c: ca0000e5    	eor	x5, x7, x0
10003c740: d2800500    	mov	x0, #40
10003c744: ca0000c6    	eor	x6, x6, x0
10003c748: ca000080    	eor	x0, x4, x0
10003c74c: aa0000c0    	orr	x0, x6, x0
10003c750: aa0000a4    	orr	x4, x5, x0
10003c754: 52928060    	mov	w0, #37891
10003c758: 72a00020    	movk	w0, #1, lsl #16
10003c75c: f100009f    	cmp	x4, #0
10003c760: 54006a81    	b.ne	0x10003d4b0 <_mech_compact_f64_group_into_v1+0xdb0>
10003c764: 52800024    	mov	w4, #1
10003c768: 52928060    	mov	w0, #37891
10003c76c: 72a00020    	movk	w0, #1, lsl #16
10003c770: 53001c84    	uxtb	w4, w4
10003c774: b40069e4    	cbz	x4, 0x10003d4b0 <_mech_compact_f64_group_into_v1+0xdb0>
10003c778: 52800024    	mov	w4, #1
10003c77c: 52928060    	mov	w0, #37891
10003c780: 72a00020    	movk	w0, #1, lsl #16
10003c784: 53001c84    	uxtb	w4, w4
10003c788: b4006944    	cbz	x4, 0x10003d4b0 <_mech_compact_f64_group_into_v1+0xdb0>
10003c78c: aa0803f3    	mov	x19, x8
10003c790: f9402264    	ldr	x4, [x19, #64]
10003c794: f9402669    	ldr	x9, [x19, #72]
10003c798: f9402a7c    	ldr	x28, [x19, #80]
10003c79c: f9402e74    	ldr	x20, [x19, #88]
10003c7a0: f940126a    	ldr	x10, [x19, #32]
10003c7a4: f940166c    	ldr	x12, [x19, #40]
10003c7a8: f9401a7a    	ldr	x26, [x19, #48]
10003c7ac: f9401e7b    	ldr	x27, [x19, #56]
10003c7b0: f9404266    	ldr	x6, [x19, #128]
10003c7b4: f9404668    	ldr	x8, [x19, #136]
10003c7b8: f9404a6e    	ldr	x14, [x19, #144]
10003c7bc: f9404e6f    	ldr	x15, [x19, #152]
10003c7c0: f9403265    	ldr	x5, [x19, #96]
10003c7c4: f940366b    	ldr	x11, [x19, #104]
10003c7c8: f9403a60    	ldr	x0, [x19, #112]
10003c7cc: f9403e6d    	ldr	x13, [x19, #120]
10003c7d0: d2800519    	mov	x25, #40
10003c7d4: ca190135    	eor	x21, x9, x25
10003c7d8: ca19039c    	eor	x28, x28, x25
10003c7dc: d2400294    	eor	x20, x20, #0x1
10003c7e0: aa14039c    	orr	x28, x28, x20
10003c7e4: aa1c02bc    	orr	x28, x21, x28
10003c7e8: ca190194    	eor	x20, x12, x25
10003c7ec: ca19035a    	eor	x26, x26, x25
10003c7f0: d240037b    	eor	x27, x27, #0x1
10003c7f4: aa1b035a    	orr	x26, x26, x27
10003c7f8: aa1a029a    	orr	x26, x20, x26
10003c7fc: aa1a039a    	orr	x26, x28, x26
10003c800: ca19011b    	eor	x27, x8, x25
10003c804: ca1901ce    	eor	x14, x14, x25
10003c808: d24001ef    	eor	x15, x15, #0x1
10003c80c: aa0f01ce    	orr	x14, x14, x15
10003c810: aa0e036e    	orr	x14, x27, x14
10003c814: aa0e034e    	orr	x14, x26, x14
10003c818: ca19016f    	eor	x15, x11, x25
10003c81c: ca190000    	eor	x0, x0, x25
10003c820: d24001ad    	eor	x13, x13, #0x1
10003c824: aa0d0000    	orr	x0, x0, x13
10003c828: aa0001e0    	orr	x0, x15, x0
10003c82c: aa0001cd    	orr	x13, x14, x0
10003c830: 52928060    	mov	w0, #37891
10003c834: 72a00020    	movk	w0, #1, lsl #16
10003c838: f10001bf    	cmp	x13, #0
10003c83c: 540063a1    	b.ne	0x10003d4b0 <_mech_compact_f64_group_into_v1+0xdb0>
10003c840: f9800060    	prfm	pldl1keep, [x3]
10003c844: f9800080    	prfm	pldl1keep, [x4]
10003c848: f98000c0    	prfm	pldl1keep, [x6]
10003c84c: d2805000    	mov	x0, #640
10003c850: ab00002d    	adds	x13, x1, x0
10003c854: 9a9f37e0    	cset	x0, hs
10003c858: d280140e    	mov	x14, #160
10003c85c: ab0e026e    	adds	x14, x19, x14
10003c860: 9a9f37ef    	cset	x15, hs
10003c864: f101405f    	cmp	x2, #80
10003c868: 9a9f17e2    	cset	x2, eq
10003c86c: f100003f    	cmp	x1, #0
10003c870: 9a9f07f4    	cset	x20, ne
10003c874: 0a140042    	and	w2, w2, w20
10003c878: 92400834    	and	x20, x1, #0x7
10003c87c: f100029f    	cmp	x20, #0
10003c880: 9a9f17f4    	cset	x20, eq
10003c884: 0a140042    	and	w2, w2, w20
10003c888: 53001c00    	uxtb	w0, w0
10003c88c: 7100001f    	cmp	w0, #0
10003c890: 9a9f17e0    	cset	x0, eq
10003c894: 0a000040    	and	w0, w2, w0
10003c898: eb0301bf    	cmp	x13, x3
10003c89c: 9a9f87e2    	cset	x2, ls
10003c8a0: 8b070c67    	add	x7, x3, x7, lsl #3
10003c8a4: eb0100ff    	cmp	x7, x1
10003c8a8: 9a9f87e7    	cset	x7, ls
10003c8ac: 2a070042    	orr	w2, w2, w7
10003c8b0: 0a020000    	and	w0, w0, w2
10003c8b4: eb0a01bf    	cmp	x13, x10
10003c8b8: 9a9f87e2    	cset	x2, ls
10003c8bc: 8b0c0d47    	add	x7, x10, x12, lsl #3
10003c8c0: eb0100ff    	cmp	x7, x1
10003c8c4: 9a9f87e7    	cset	x7, ls
10003c8c8: 2a070042    	orr	w2, w2, w7
10003c8cc: 0a020000    	and	w0, w0, w2
10003c8d0: eb0401bf    	cmp	x13, x4
10003c8d4: 9a9f87e2    	cset	x2, ls
10003c8d8: 8b090c87    	add	x7, x4, x9, lsl #3
10003c8dc: eb0100ff    	cmp	x7, x1
10003c8e0: 9a9f87e7    	cset	x7, ls
10003c8e4: 2a070042    	orr	w2, w2, w7
10003c8e8: 0a020000    	and	w0, w0, w2
10003c8ec: eb0501bf    	cmp	x13, x5
10003c8f0: 9a9f87e2    	cset	x2, ls
10003c8f4: 8b0b0ca7    	add	x7, x5, x11, lsl #3
10003c8f8: eb0100ff    	cmp	x7, x1
10003c8fc: 9a9f87e7    	cset	x7, ls
10003c900: 2a070042    	orr	w2, w2, w7
10003c904: 0a020000    	and	w0, w0, w2
10003c908: eb0601bf    	cmp	x13, x6
10003c90c: 9a9f87e2    	cset	x2, ls
10003c910: 8b080cc7    	add	x7, x6, x8, lsl #3
10003c914: eb0100ff    	cmp	x7, x1
10003c918: 9a9f87e7    	cset	x7, ls
10003c91c: 2a070042    	orr	w2, w2, w7
10003c920: 0a020000    	and	w0, w0, w2
10003c924: 53001de2    	uxtb	w2, w15
10003c928: 7100005f    	cmp	w2, #0
10003c92c: 9a9f17e2    	cset	x2, eq
10003c930: eb1301bf    	cmp	x13, x19
10003c934: 9a9f87e7    	cset	x7, ls
10003c938: eb0101df    	cmp	x14, x1
10003c93c: 9a9f87e8    	cset	x8, ls
10003c940: 2a0800e7    	orr	w7, w7, w8
10003c944: 0a070042    	and	w2, w2, w7
10003c948: 0a020002    	and	w2, w0, w2
10003c94c: 52928060    	mov	w0, #37891
10003c950: 72a00020    	movk	w0, #1, lsl #16
10003c954: 53001c42    	uxtb	w2, w2
10003c958: b4005ac2    	cbz	x2, 0x10003d4b0 <_mech_compact_f64_group_into_v1+0xdb0>
10003c95c: 52800020    	mov	w0, #1
10003c960: 53001c00    	uxtb	w0, w0
10003c964: b5003c80    	cbnz	x0, 0x10003d0f4 <_mech_compact_f64_group_into_v1+0x9f4>
10003c968: 52800000    	mov	w0, #0
10003c96c: 53001c00    	uxtb	w0, w0
10003c970: b5002c20    	cbnz	x0, 0x10003cef4 <_mech_compact_f64_group_into_v1+0x7f4>
10003c974: d28000a0    	mov	x0, #5
10003c978: b5000660    	cbnz	x0, 0x10003ca44 <_mech_compact_f64_group_into_v1+0x344>
10003c97c: 52800020    	mov	w0, #1
10003c980: 53001c00    	uxtb	w0, w0
10003c984: b50002e0    	cbnz	x0, 0x10003c9e0 <_mech_compact_f64_group_into_v1+0x2e0>
10003c988: fd400080    	ldr	d0, [x4]
10003c98c: d2800500    	mov	x0, #40
10003c990: 0f000401    	movi.2s	v1, #0
10003c994: aa0603e2    	mov	x2, x6
10003c998: aa0103e7    	mov	x7, x1
10003c99c: aa0303e8    	mov	x8, x3
10003c9a0: fd400042    	ldr	d2, [x2]
10003c9a4: fd400103    	ldr	d3, [x8]
10003c9a8: 1e600864    	fmul	d4, d3, d0
10003c9ac: 0f000405    	movi.2s	v5, #0
10003c9b0: 1e6428a4    	fadd	d4, d5, d4
10003c9b4: fd0000e4    	str	d4, [x7]
10003c9b8: d1000400    	sub	x0, x0, #1
10003c9bc: 91050108    	add	x8, x8, #320
10003c9c0: 910020e7    	add	x7, x7, #8
10003c9c4: 91002042    	add	x2, x2, #8
10003c9c8: 1e620862    	fmul	d2, d3, d2
10003c9cc: 1e622821    	fadd	d1, d1, d2
10003c9d0: b5fffe80    	cbnz	x0, 0x10003c9a0 <_mech_compact_f64_group_into_v1+0x2a0>
10003c9d4: fd00a021    	str	d1, [x1, #320]
10003c9d8: d280002c    	mov	x12, #1
10003c9dc: 14000093    	b	0x10003cc28 <_mech_compact_f64_group_into_v1+0x528>
10003c9e0: 3dc00080    	ldr	q0, [x4]
10003c9e4: d2800508    	mov	x8, #40
10003c9e8: 4f00e410    	movi.16b	v16, #0
10003c9ec: 0f000401    	movi.2s	v1, #0
10003c9f0: aa0303e9    	mov	x9, x3
10003c9f4: aa0603eb    	mov	x11, x6
10003c9f8: aa0103ec    	mov	x12, x1
10003c9fc: fd400162    	ldr	d2, [x11]
10003ca00: 3dc00123    	ldr	q3, [x9]
10003ca04: 6e60dc64    	fmul.2d	v4, v3, v0
10003ca08: 1e642825    	fadd	d5, d1, d4
10003ca0c: 5e180484    	mov	d4, v4[1]
10003ca10: 1e6428a4    	fadd	d4, d5, d4
10003ca14: fd000184    	str	d4, [x12]
10003ca18: d1000508    	sub	x8, x8, #1
10003ca1c: 91050129    	add	x9, x9, #320
10003ca20: 9100218c    	add	x12, x12, #8
10003ca24: 9100216b    	add	x11, x11, #8
10003ca28: 4e080442    	dup.2d	v2, v2[0]
10003ca2c: 6e62dc62    	fmul.2d	v2, v3, v2
10003ca30: 4e62d610    	fadd.2d	v16, v16, v2
10003ca34: b5fffe48    	cbnz	x8, 0x10003c9fc <_mech_compact_f64_group_into_v1+0x2fc>
10003ca38: 3d805030    	str	q16, [x1, #320]
10003ca3c: d280004c    	mov	x12, #2
10003ca40: 1400007a    	b	0x10003cc28 <_mech_compact_f64_group_into_v1+0x528>
10003ca44: 3dc00094    	ldr	q20, [x4]
10003ca48: 3dc00487    	ldr	q7, [x4, #16]
10003ca4c: 3dc00886    	ldr	q6, [x4, #32]
10003ca50: 3dc00c85    	ldr	q5, [x4, #48]
10003ca54: d2800280    	mov	x0, #20
10003ca58: 4f00e404    	movi.16b	v4, #0
10003ca5c: b4000120    	cbz	x0, 0x10003ca80 <_mech_compact_f64_group_into_v1+0x380>
10003ca60: aa0103e7    	mov	x7, x1
10003ca64: aa0303e8    	mov	x8, x3
10003ca68: aa0603e9    	mov	x9, x6
10003ca6c: 4ea41c90    	mov.16b	v16, v4
10003ca70: 4ea41c91    	mov.16b	v17, v4
10003ca74: 4ea41c92    	mov.16b	v18, v4
10003ca78: 4ea41c93    	mov.16b	v19, v4
10003ca7c: 14000009    	b	0x10003caa0 <_mech_compact_f64_group_into_v1+0x3a0>
10003ca80: aa0103e7    	mov	x7, x1
10003ca84: aa0303e8    	mov	x8, x3
10003ca88: aa0603e9    	mov	x9, x6
10003ca8c: 4ea41c90    	mov.16b	v16, v4
10003ca90: 4ea41c91    	mov.16b	v17, v4
10003ca94: 4ea41c92    	mov.16b	v18, v4
10003ca98: 4ea41c93    	mov.16b	v19, v4
10003ca9c: 14000038    	b	0x10003cb7c <_mech_compact_f64_group_into_v1+0x47c>
10003caa0: 3dc00135    	ldr	q21, [x9]
10003caa4: 3dc0011d    	ldr	q29, [x8]
10003caa8: 3dc0511c    	ldr	q28, [x8, #320]
10003caac: 3dc0051b    	ldr	q27, [x8, #16]
10003cab0: 3dc0551a    	ldr	q26, [x8, #336]
10003cab4: 3dc00919    	ldr	q25, [x8, #32]
10003cab8: 3dc05918    	ldr	q24, [x8, #352]
10003cabc: 3dc00d17    	ldr	q23, [x8, #48]
10003cac0: 3dc05d16    	ldr	q22, [x8, #368]
10003cac4: 6e74dfbe    	fmul.2d	v30, v29, v20
10003cac8: 6e74df9f    	fmul.2d	v31, v28, v20
10003cacc: 4edf1bc0    	uzp1.2d	v0, v30, v31
10003cad0: 4e60d480    	fadd.2d	v0, v4, v0
10003cad4: 4edf5bde    	uzp2.2d	v30, v30, v31
10003cad8: 4e7ed41e    	fadd.2d	v30, v0, v30
10003cadc: 6e67df7f    	fmul.2d	v31, v27, v7
10003cae0: 6e67df40    	fmul.2d	v0, v26, v7
10003cae4: 4ec01be1    	uzp1.2d	v1, v31, v0
10003cae8: 4e61d7de    	fadd.2d	v30, v30, v1
10003caec: 4ec05bff    	uzp2.2d	v31, v31, v0
10003caf0: 4e7fd7de    	fadd.2d	v30, v30, v31
10003caf4: 6e66df3f    	fmul.2d	v31, v25, v6
10003caf8: 6e66df00    	fmul.2d	v0, v24, v6
10003cafc: 4ec01be1    	uzp1.2d	v1, v31, v0
10003cb00: 4e61d7de    	fadd.2d	v30, v30, v1
10003cb04: 4ec05bff    	uzp2.2d	v31, v31, v0
10003cb08: 4e7fd7de    	fadd.2d	v30, v30, v31
10003cb0c: 6e65deff    	fmul.2d	v31, v23, v5
10003cb10: 6e65dec0    	fmul.2d	v0, v22, v5
10003cb14: 4ec01be1    	uzp1.2d	v1, v31, v0
10003cb18: 4e61d7de    	fadd.2d	v30, v30, v1
10003cb1c: 4ec05bff    	uzp2.2d	v31, v31, v0
10003cb20: 4e7fd7de    	fadd.2d	v30, v30, v31
10003cb24: 3d8000fe    	str	q30, [x7]
10003cb28: d1000400    	sub	x0, x0, #1
10003cb2c: 910a0108    	add	x8, x8, #640
10003cb30: 910040e7    	add	x7, x7, #16
10003cb34: 91004129    	add	x9, x9, #16
10003cb38: 4fd593bd    	fmul.2d	v29, v29, v21[0]
10003cb3c: 4e7dd673    	fadd.2d	v19, v19, v29
10003cb40: 4fd59b9c    	fmul.2d	v28, v28, v21[1]
10003cb44: 4e7cd673    	fadd.2d	v19, v19, v28
10003cb48: 4fd5937b    	fmul.2d	v27, v27, v21[0]
10003cb4c: 4e7bd652    	fadd.2d	v18, v18, v27
10003cb50: 4fd59b5a    	fmul.2d	v26, v26, v21[1]
10003cb54: 4e7ad652    	fadd.2d	v18, v18, v26
10003cb58: 4fd59339    	fmul.2d	v25, v25, v21[0]
10003cb5c: 4e79d631    	fadd.2d	v17, v17, v25
10003cb60: 4fd59b18    	fmul.2d	v24, v24, v21[1]
10003cb64: 4e78d631    	fadd.2d	v17, v17, v24
10003cb68: 4fd592f7    	fmul.2d	v23, v23, v21[0]
10003cb6c: 4e77d610    	fadd.2d	v16, v16, v23
10003cb70: 4fd59ad5    	fmul.2d	v21, v22, v21[1]
10003cb74: 4e75d610    	fadd.2d	v16, v16, v21
10003cb78: b5fff940    	cbnz	x0, 0x10003caa0 <_mech_compact_f64_group_into_v1+0x3a0>
10003cb7c: d280000b    	mov	x11, #0
10003cb80: b400042b    	cbz	x11, 0x10003cc04 <_mech_compact_f64_group_into_v1+0x504>
10003cb84: fd400138    	ldr	d24, [x9]
10003cb88: 3dc00119    	ldr	q25, [x8]
10003cb8c: 3dc00517    	ldr	q23, [x8, #16]
10003cb90: 3dc00916    	ldr	q22, [x8, #32]
10003cb94: 3dc00d15    	ldr	q21, [x8, #48]
10003cb98: 0f00041a    	movi.2s	v26, #0
10003cb9c: 6e74df34    	fmul.2d	v20, v25, v20
10003cba0: 1e742b5a    	fadd	d26, d26, d20
10003cba4: 5e180694    	mov	d20, v20[1]
10003cba8: 1e742b54    	fadd	d20, d26, d20
10003cbac: 6e67defa    	fmul.2d	v26, v23, v7
10003cbb0: 1e7a2a94    	fadd	d20, d20, d26
10003cbb4: 5e18075a    	mov	d26, v26[1]
10003cbb8: 1e7a2a94    	fadd	d20, d20, d26
10003cbbc: 6e66deda    	fmul.2d	v26, v22, v6
10003cbc0: 1e7a2a94    	fadd	d20, d20, d26
10003cbc4: 5e18075a    	mov	d26, v26[1]
10003cbc8: 1e7a2a94    	fadd	d20, d20, d26
10003cbcc: 6e65deba    	fmul.2d	v26, v21, v5
10003cbd0: 1e7a2a94    	fadd	d20, d20, d26
10003cbd4: 5e18075a    	mov	d26, v26[1]
10003cbd8: 1e7a2a94    	fadd	d20, d20, d26
10003cbdc: fd0000f4    	str	d20, [x7]
10003cbe0: 4e080714    	dup.2d	v20, v24[0]
10003cbe4: 6e74df38    	fmul.2d	v24, v25, v20
10003cbe8: 4e78d673    	fadd.2d	v19, v19, v24
10003cbec: 6e74def7    	fmul.2d	v23, v23, v20
10003cbf0: 4e77d652    	fadd.2d	v18, v18, v23
10003cbf4: 6e74ded6    	fmul.2d	v22, v22, v20
10003cbf8: 4e76d631    	fadd.2d	v17, v17, v22
10003cbfc: 6e74deb4    	fmul.2d	v20, v21, v20
10003cc00: 4e74d610    	fadd.2d	v16, v16, v20
10003cc04: 9105002f    	add	x15, x1, #320
10003cc08: 3d805033    	str	q19, [x1, #320]
10003cc0c: 3d805432    	str	q18, [x1, #336]
10003cc10: 3d805831    	str	q17, [x1, #352]
10003cc14: 3d805c30    	str	q16, [x1, #368]
10003cc18: d2800000    	mov	x0, #0
10003cc1c: f100101f    	cmp	x0, #4
10003cc20: 54000723    	b.lo	0x10003cd04 <_mech_compact_f64_group_into_v1+0x604>
10003cc24: d280050c    	mov	x12, #40
10003cc28: d2800000    	mov	x0, #0
10003cc2c: d2800502    	mov	x2, #40
10003cc30: cb0c0042    	sub	x2, x2, x12
10003cc34: d341fc47    	lsr	x7, x2, #1
10003cc38: eb07001f    	cmp	x0, x7
10003cc3c: 540002c3    	b.lo	0x10003cc94 <_mech_compact_f64_group_into_v1+0x594>
10003cc40: 36003122    	tbz	w2, #0, 0x10003d264 <_mech_compact_f64_group_into_v1+0xb64>
10003cc44: fd409c9c    	ldr	d28, [x4, #312]
10003cc48: 9104e060    	add	x0, x3, #312
10003cc4c: d2800502    	mov	x2, #40
10003cc50: 0f000400    	movi.2s	v0, #0
10003cc54: aa0103e3    	mov	x3, x1
10003cc58: fd4000dd    	ldr	d29, [x6]
10003cc5c: fd40007f    	ldr	d31, [x3]
10003cc60: fd40001e    	ldr	d30, [x0]
10003cc64: 1e7c0bc1    	fmul	d1, d30, d28
10003cc68: 1e612bff    	fadd	d31, d31, d1
10003cc6c: fd00007f    	str	d31, [x3]
10003cc70: d1000442    	sub	x2, x2, #1
10003cc74: 91050000    	add	x0, x0, #320
10003cc78: 91002063    	add	x3, x3, #8
10003cc7c: 910020c6    	add	x6, x6, #8
10003cc80: 1e7d0bde    	fmul	d30, d30, d29
10003cc84: 1e7e2800    	fadd	d0, d0, d30
10003cc88: b5fffe82    	cbnz	x2, 0x10003cc58 <_mech_compact_f64_group_into_v1+0x558>
10003cc8c: fd013c20    	str	d0, [x1, #632]
10003cc90: 14000175    	b	0x10003d264 <_mech_compact_f64_group_into_v1+0xb64>
10003cc94: 8b000589    	add	x9, x12, x0, lsl #1
10003cc98: d37df128    	lsl	x8, x9, #3
10003cc9c: 3ce86880    	ldr	q0, [x4, x8]
10003cca0: 8b090c69    	add	x9, x3, x9, lsl #3
10003cca4: d280050b    	mov	x11, #40
10003cca8: 4f00e404    	movi.16b	v4, #0
10003ccac: aa0603ed    	mov	x13, x6
10003ccb0: aa0103ee    	mov	x14, x1
10003ccb4: fd4001a1    	ldr	d1, [x13]
10003ccb8: fd4001c3    	ldr	d3, [x14]
10003ccbc: 3dc00122    	ldr	q2, [x9]
10003ccc0: 6e60dc45    	fmul.2d	v5, v2, v0
10003ccc4: 1e652863    	fadd	d3, d3, d5
10003ccc8: 5e1804a5    	mov	d5, v5[1]
10003cccc: 1e652863    	fadd	d3, d3, d5
10003ccd0: fd0001c3    	str	d3, [x14]
10003ccd4: d100056b    	sub	x11, x11, #1
10003ccd8: 91050129    	add	x9, x9, #320
10003ccdc: 910021ce    	add	x14, x14, #8
10003cce0: 910021ad    	add	x13, x13, #8
10003cce4: 4e080421    	dup.2d	v1, v1[0]
10003cce8: 6e61dc41    	fmul.2d	v1, v2, v1
10003ccec: 4e61d484    	fadd.2d	v4, v4, v1
10003ccf0: b5fffe2b    	cbnz	x11, 0x10003ccb4 <_mech_compact_f64_group_into_v1+0x5b4>
10003ccf4: 91050029    	add	x9, x1, #320
10003ccf8: 3ca86924    	str	q4, [x9, x8]
10003ccfc: 91000400    	add	x0, x0, #1
10003cd00: 17ffffce    	b	0x10003cc38 <_mech_compact_f64_group_into_v1+0x538>
10003cd04: 91000400    	add	x0, x0, #1
10003cd08: d37ae407    	lsl	x7, x0, #6
10003cd0c: 3ce76883    	ldr	q3, [x4, x7]
10003cd10: 91004082    	add	x2, x4, #16
10003cd14: 3ce76842    	ldr	q2, [x2, x7]
10003cd18: 91008082    	add	x2, x4, #32
10003cd1c: 3ce76841    	ldr	q1, [x2, x7]
10003cd20: 9100c082    	add	x2, x4, #48
10003cd24: 3ce76840    	ldr	q0, [x2, x7]
10003cd28: d2800289    	mov	x9, #20
10003cd2c: 8b00186b    	add	x11, x3, x0, lsl #6
10003cd30: b4000109    	cbz	x9, 0x10003cd50 <_mech_compact_f64_group_into_v1+0x650>
10003cd34: aa0603e2    	mov	x2, x6
10003cd38: aa0103e8    	mov	x8, x1
10003cd3c: 4ea41c95    	mov.16b	v21, v4
10003cd40: 4ea41c96    	mov.16b	v22, v4
10003cd44: 4ea41c97    	mov.16b	v23, v4
10003cd48: 4ea41c98    	mov.16b	v24, v4
10003cd4c: 14000008    	b	0x10003cd6c <_mech_compact_f64_group_into_v1+0x66c>
10003cd50: aa0603e2    	mov	x2, x6
10003cd54: aa0103e8    	mov	x8, x1
10003cd58: 4ea41c95    	mov.16b	v21, v4
10003cd5c: 4ea41c96    	mov.16b	v22, v4
10003cd60: 4ea41c97    	mov.16b	v23, v4
10003cd64: 4ea41c98    	mov.16b	v24, v4
10003cd68: 14000039    	b	0x10003ce4c <_mech_compact_f64_group_into_v1+0x74c>
10003cd6c: 3dc00045    	ldr	q5, [x2]
10003cd70: 3dc0011a    	ldr	q26, [x8]
10003cd74: 3dc00179    	ldr	q25, [x11]
10003cd78: 3dc05174    	ldr	q20, [x11, #320]
10003cd7c: 3dc00573    	ldr	q19, [x11, #16]
10003cd80: 3dc05572    	ldr	q18, [x11, #336]
10003cd84: 3dc00971    	ldr	q17, [x11, #32]
10003cd88: 3dc05970    	ldr	q16, [x11, #352]
10003cd8c: 3dc00d67    	ldr	q7, [x11, #48]
10003cd90: 3dc05d66    	ldr	q6, [x11, #368]
10003cd94: 6e63df3b    	fmul.2d	v27, v25, v3
10003cd98: 6e63de9c    	fmul.2d	v28, v20, v3
10003cd9c: 4edc1b7d    	uzp1.2d	v29, v27, v28
10003cda0: 4e7dd75a    	fadd.2d	v26, v26, v29
10003cda4: 4edc5b7b    	uzp2.2d	v27, v27, v28
10003cda8: 4e7bd75a    	fadd.2d	v26, v26, v27
10003cdac: 6e62de7b    	fmul.2d	v27, v19, v2
10003cdb0: 6e62de5c    	fmul.2d	v28, v18, v2
10003cdb4: 4edc1b7d    	uzp1.2d	v29, v27, v28
10003cdb8: 4e7dd75a    	fadd.2d	v26, v26, v29
10003cdbc: 4edc5b7b    	uzp2.2d	v27, v27, v28
10003cdc0: 4e7bd75a    	fadd.2d	v26, v26, v27
10003cdc4: 6e61de3b    	fmul.2d	v27, v17, v1
10003cdc8: 6e61de1c    	fmul.2d	v28, v16, v1
10003cdcc: 4edc1b7d    	uzp1.2d	v29, v27, v28
10003cdd0: 4e7dd75a    	fadd.2d	v26, v26, v29
10003cdd4: 4edc5b7b    	uzp2.2d	v27, v27, v28
10003cdd8: 4e7bd75a    	fadd.2d	v26, v26, v27
10003cddc: 6e60dcfb    	fmul.2d	v27, v7, v0
10003cde0: 6e60dcdc    	fmul.2d	v28, v6, v0
10003cde4: 4edc1b7d    	uzp1.2d	v29, v27, v28
10003cde8: 4e7dd75a    	fadd.2d	v26, v26, v29
10003cdec: 4edc5b7b    	uzp2.2d	v27, v27, v28
10003cdf0: 4e7bd75a    	fadd.2d	v26, v26, v27
10003cdf4: 3d80011a    	str	q26, [x8]
10003cdf8: d1000529    	sub	x9, x9, #1
10003cdfc: 910a016b    	add	x11, x11, #640
10003ce00: 91004108    	add	x8, x8, #16
10003ce04: 91004042    	add	x2, x2, #16
10003ce08: 4fc59339    	fmul.2d	v25, v25, v5[0]
10003ce0c: 4e79d6b5    	fadd.2d	v21, v21, v25
10003ce10: 4fc59a94    	fmul.2d	v20, v20, v5[1]
10003ce14: 4e74d6b5    	fadd.2d	v21, v21, v20
10003ce18: 4fc59273    	fmul.2d	v19, v19, v5[0]
10003ce1c: 4e73d6d3    	fadd.2d	v19, v22, v19
10003ce20: 4fc59a52    	fmul.2d	v18, v18, v5[1]
10003ce24: 4e72d676    	fadd.2d	v22, v19, v18
10003ce28: 4fc59231    	fmul.2d	v17, v17, v5[0]
10003ce2c: 4e71d6f1    	fadd.2d	v17, v23, v17
10003ce30: 4fc59a10    	fmul.2d	v16, v16, v5[1]
10003ce34: 4e70d637    	fadd.2d	v23, v17, v16
10003ce38: 4fc590e7    	fmul.2d	v7, v7, v5[0]
10003ce3c: 4e67d707    	fadd.2d	v7, v24, v7
10003ce40: 4fc598c5    	fmul.2d	v5, v6, v5[1]
10003ce44: 4e65d4f8    	fadd.2d	v24, v7, v5
10003ce48: b5fff929    	cbnz	x9, 0x10003cd6c <_mech_compact_f64_group_into_v1+0x66c>
10003ce4c: d2800009    	mov	x9, #0
10003ce50: b4000429    	cbz	x9, 0x10003ced4 <_mech_compact_f64_group_into_v1+0x7d4>
10003ce54: fd400047    	ldr	d7, [x2]
10003ce58: fd400112    	ldr	d18, [x8]
10003ce5c: 3dc00171    	ldr	q17, [x11]
10003ce60: 3dc00570    	ldr	q16, [x11, #16]
10003ce64: 3dc00966    	ldr	q6, [x11, #32]
10003ce68: 3dc00d65    	ldr	q5, [x11, #48]
10003ce6c: 6e63de23    	fmul.2d	v3, v17, v3
10003ce70: 1e632a52    	fadd	d18, d18, d3
10003ce74: 5e180463    	mov	d3, v3[1]
10003ce78: 1e632a43    	fadd	d3, d18, d3
10003ce7c: 6e62de02    	fmul.2d	v2, v16, v2
10003ce80: 1e622863    	fadd	d3, d3, d2
10003ce84: 5e180442    	mov	d2, v2[1]
10003ce88: 1e622862    	fadd	d2, d3, d2
10003ce8c: 6e61dcc1    	fmul.2d	v1, v6, v1
10003ce90: 1e612842    	fadd	d2, d2, d1
10003ce94: 5e180421    	mov	d1, v1[1]
10003ce98: 1e612841    	fadd	d1, d2, d1
10003ce9c: 6e60dca0    	fmul.2d	v0, v5, v0
10003cea0: 1e602821    	fadd	d1, d1, d0
10003cea4: 5e180400    	mov	d0, v0[1]
10003cea8: 1e602820    	fadd	d0, d1, d0
10003ceac: fd000100    	str	d0, [x8]
10003ceb0: 4e0804e0    	dup.2d	v0, v7[0]
10003ceb4: 6e60de21    	fmul.2d	v1, v17, v0
10003ceb8: 4e61d6b5    	fadd.2d	v21, v21, v1
10003cebc: 6e60de01    	fmul.2d	v1, v16, v0
10003cec0: 4e61d6d6    	fadd.2d	v22, v22, v1
10003cec4: 6e60dcc1    	fmul.2d	v1, v6, v0
10003cec8: 4e61d6f7    	fadd.2d	v23, v23, v1
10003cecc: 6e60dca0    	fmul.2d	v0, v5, v0
10003ced0: 4e60d718    	fadd.2d	v24, v24, v0
10003ced4: 3ca769f5    	str	q21, [x15, x7]
10003ced8: 910041e2    	add	x2, x15, #16
10003cedc: 3ca76856    	str	q22, [x2, x7]
10003cee0: 910081e2    	add	x2, x15, #32
10003cee4: 3ca76857    	str	q23, [x2, x7]
10003cee8: 9100c1e2    	add	x2, x15, #48
10003ceec: 3ca76858    	str	q24, [x2, x7]
10003cef0: 17ffff4b    	b	0x10003cc1c <_mech_compact_f64_group_into_v1+0x51c>
10003cef4: 3dc000c1    	ldr	q1, [x6]
10003cef8: 3dc004c2    	ldr	q2, [x6, #16]
10003cefc: 3dc008c3    	ldr	q3, [x6, #32]
10003cf00: 91050020    	add	x0, x1, #320
10003cf04: d2800287    	mov	x7, #20
10003cf08: 4f00e400    	movi.16b	v0, #0
10003cf0c: aa0703e2    	mov	x2, x7
10003cf10: aa0003e8    	mov	x8, x0
10003cf14: aa0403e9    	mov	x9, x4
10003cf18: aa0303eb    	mov	x11, x3
10003cf1c: 4ea01c15    	mov.16b	v21, v0
10003cf20: 4ea01c16    	mov.16b	v22, v0
10003cf24: 4ea01c17    	mov.16b	v23, v0
10003cf28: 3dc00124    	ldr	q4, [x9]
10003cf2c: 3dc00171    	ldr	q17, [x11]
10003cf30: 3dc05172    	ldr	q18, [x11, #320]
10003cf34: 3dc0a167    	ldr	q7, [x11, #640]
10003cf38: 3dc0f170    	ldr	q16, [x11, #960]
10003cf3c: 3dc14165    	ldr	q5, [x11, #1280]
10003cf40: 3dc19166    	ldr	q6, [x11, #1600]
10003cf44: 4fc19233    	fmul.2d	v19, v17, v1[0]
10003cf48: 4e73d413    	fadd.2d	v19, v0, v19
10003cf4c: 4fc19a54    	fmul.2d	v20, v18, v1[1]
10003cf50: 4e74d673    	fadd.2d	v19, v19, v20
10003cf54: 4fc290f4    	fmul.2d	v20, v7, v2[0]
10003cf58: 4e74d673    	fadd.2d	v19, v19, v20
10003cf5c: 4fc29a14    	fmul.2d	v20, v16, v2[1]
10003cf60: 4e74d673    	fadd.2d	v19, v19, v20
10003cf64: 4fc390b4    	fmul.2d	v20, v5, v3[0]
10003cf68: 4e74d673    	fadd.2d	v19, v19, v20
10003cf6c: 4fc398d4    	fmul.2d	v20, v6, v3[1]
10003cf70: 4e74d673    	fadd.2d	v19, v19, v20
10003cf74: 3d800113    	str	q19, [x8]
10003cf78: d1000442    	sub	x2, x2, #1
10003cf7c: 9100416b    	add	x11, x11, #16
10003cf80: 91004129    	add	x9, x9, #16
10003cf84: 91004108    	add	x8, x8, #16
10003cf88: 6e64de31    	fmul.2d	v17, v17, v4
10003cf8c: 6e64de52    	fmul.2d	v18, v18, v4
10003cf90: 4ed21a33    	uzp1.2d	v19, v17, v18
10003cf94: 4e73d6b3    	fadd.2d	v19, v21, v19
10003cf98: 4ed25a31    	uzp2.2d	v17, v17, v18
10003cf9c: 4e71d675    	fadd.2d	v21, v19, v17
10003cfa0: 6e64dce7    	fmul.2d	v7, v7, v4
10003cfa4: 6e64de10    	fmul.2d	v16, v16, v4
10003cfa8: 4ed018f1    	uzp1.2d	v17, v7, v16
10003cfac: 4e71d6d1    	fadd.2d	v17, v22, v17
10003cfb0: 4ed058e7    	uzp2.2d	v7, v7, v16
10003cfb4: 4e67d636    	fadd.2d	v22, v17, v7
10003cfb8: 6e64dca5    	fmul.2d	v5, v5, v4
10003cfbc: 6e64dcc4    	fmul.2d	v4, v6, v4
10003cfc0: 4ec418a6    	uzp1.2d	v6, v5, v4
10003cfc4: 4e66d6e6    	fadd.2d	v6, v23, v6
10003cfc8: 4ec458a4    	uzp2.2d	v4, v5, v4
10003cfcc: 4e64d4d7    	fadd.2d	v23, v6, v4
10003cfd0: b5fffac2    	cbnz	x2, 0x10003cf28 <_mech_compact_f64_group_into_v1+0x828>
10003cfd4: 3d800035    	str	q21, [x1]
10003cfd8: 3d800436    	str	q22, [x1, #16]
10003cfdc: 3d800837    	str	q23, [x1, #32]
10003cfe0: d2800008    	mov	x8, #0
10003cfe4: f100151f    	cmp	x8, #5
10003cfe8: 540013e2    	b.hs	0x10003d264 <_mech_compact_f64_group_into_v1+0xb64>
10003cfec: 91000508    	add	x8, x8, #1
10003cff0: d2800609    	mov	x9, #48
10003cff4: 9b097d09    	mul	x9, x8, x9
10003cff8: 3ce968c5    	ldr	q5, [x6, x9]
10003cffc: 910040cb    	add	x11, x6, #16
10003d000: 3ce96966    	ldr	q6, [x11, x9]
10003d004: 910080cb    	add	x11, x6, #32
10003d008: 3ce96967    	ldr	q7, [x11, x9]
10003d00c: d280f00b    	mov	x11, #1920
10003d010: 9b0b0d02    	madd	x2, x8, x11, x3
10003d014: aa0703eb    	mov	x11, x7
10003d018: aa0003ec    	mov	x12, x0
10003d01c: aa0403ed    	mov	x13, x4
10003d020: 4ea01c1d    	mov.16b	v29, v0
10003d024: 4ea01c1e    	mov.16b	v30, v0
10003d028: 4ea01c1f    	mov.16b	v31, v0
10003d02c: 3dc001b0    	ldr	q16, [x13]
10003d030: 3dc00197    	ldr	q23, [x12]
10003d034: 3dc00055    	ldr	q21, [x2]
10003d038: 3dc05056    	ldr	q22, [x2, #320]
10003d03c: 3dc0a053    	ldr	q19, [x2, #640]
10003d040: 3dc0f054    	ldr	q20, [x2, #960]
10003d044: 3dc14051    	ldr	q17, [x2, #1280]
10003d048: 3dc19052    	ldr	q18, [x2, #1600]
10003d04c: 4fc592b8    	fmul.2d	v24, v21, v5[0]
10003d050: 4e78d6f7    	fadd.2d	v23, v23, v24
10003d054: 4fc59ad8    	fmul.2d	v24, v22, v5[1]
10003d058: 4e78d6f7    	fadd.2d	v23, v23, v24
10003d05c: 4fc69278    	fmul.2d	v24, v19, v6[0]
10003d060: 4e78d6f7    	fadd.2d	v23, v23, v24
10003d064: 4fc69a98    	fmul.2d	v24, v20, v6[1]
10003d068: 4e78d6f7    	fadd.2d	v23, v23, v24
10003d06c: 4fc79238    	fmul.2d	v24, v17, v7[0]
10003d070: 4e78d6f7    	fadd.2d	v23, v23, v24
10003d074: 4fc79a58    	fmul.2d	v24, v18, v7[1]
10003d078: 4e78d6f7    	fadd.2d	v23, v23, v24
10003d07c: 3d800197    	str	q23, [x12]
10003d080: d100056b    	sub	x11, x11, #1
10003d084: 91004042    	add	x2, x2, #16
10003d088: 910041ad    	add	x13, x13, #16
10003d08c: 9100418c    	add	x12, x12, #16
10003d090: 6e70deb5    	fmul.2d	v21, v21, v16
10003d094: 6e70ded6    	fmul.2d	v22, v22, v16
10003d098: 4ed61ab7    	uzp1.2d	v23, v21, v22
10003d09c: 4e77d7b7    	fadd.2d	v23, v29, v23
10003d0a0: 4ed65ab5    	uzp2.2d	v21, v21, v22
10003d0a4: 4e75d6fd    	fadd.2d	v29, v23, v21
10003d0a8: 6e70de73    	fmul.2d	v19, v19, v16
10003d0ac: 6e70de94    	fmul.2d	v20, v20, v16
10003d0b0: 4ed41a75    	uzp1.2d	v21, v19, v20
10003d0b4: 4e75d7d5    	fadd.2d	v21, v30, v21
10003d0b8: 4ed45a73    	uzp2.2d	v19, v19, v20
10003d0bc: 4e73d6be    	fadd.2d	v30, v21, v19
10003d0c0: 6e70de31    	fmul.2d	v17, v17, v16
10003d0c4: 6e70de50    	fmul.2d	v16, v18, v16
10003d0c8: 4ed01a32    	uzp1.2d	v18, v17, v16
10003d0cc: 4e72d7f2    	fadd.2d	v18, v31, v18
10003d0d0: 4ed05a30    	uzp2.2d	v16, v17, v16
10003d0d4: 4e70d65f    	fadd.2d	v31, v18, v16
10003d0d8: b5fffaab    	cbnz	x11, 0x10003d02c <_mech_compact_f64_group_into_v1+0x92c>
10003d0dc: 3ca9683d    	str	q29, [x1, x9]
10003d0e0: 9100402b    	add	x11, x1, #16
10003d0e4: 3ca9697e    	str	q30, [x11, x9]
10003d0e8: 9100802b    	add	x11, x1, #32
10003d0ec: 3ca9697f    	str	q31, [x11, x9]
10003d0f0: 17ffffbd    	b	0x10003cfe4 <_mech_compact_f64_group_into_v1+0x8e4>
10003d0f4: 3dc00091    	ldr	q17, [x4]
10003d0f8: 3dc00492    	ldr	q18, [x4, #16]
10003d0fc: 3dc00893    	ldr	q19, [x4, #32]
10003d100: 3dc00c94    	ldr	q20, [x4, #48]
10003d104: 3dc01095    	ldr	q21, [x4, #64]
10003d108: d280028d    	mov	x13, #20
10003d10c: 4f00e410    	movi.16b	v16, #0
10003d110: aa0d03e0    	mov	x0, x13
10003d114: aa0603e2    	mov	x2, x6
10003d118: aa0103e7    	mov	x7, x1
10003d11c: aa0303e8    	mov	x8, x3
10003d120: 4eb01e00    	mov.16b	v0, v16
10003d124: 4eb01e01    	mov.16b	v1, v16
10003d128: 4eb01e02    	mov.16b	v2, v16
10003d12c: 4eb01e03    	mov.16b	v3, v16
10003d130: 4eb01e04    	mov.16b	v4, v16
10003d134: 3dc00056    	ldr	q22, [x2]
10003d138: 3dc00105    	ldr	q5, [x8]
10003d13c: 3dc0511f    	ldr	q31, [x8, #320]
10003d140: 3dc0051e    	ldr	q30, [x8, #16]
10003d144: 3dc0551d    	ldr	q29, [x8, #336]
10003d148: 3dc0091c    	ldr	q28, [x8, #32]
10003d14c: 3dc0591b    	ldr	q27, [x8, #352]
10003d150: 3dc00d1a    	ldr	q26, [x8, #48]
10003d154: 3dc05d19    	ldr	q25, [x8, #368]
10003d158: 3dc01118    	ldr	q24, [x8, #64]
10003d15c: 3dc06117    	ldr	q23, [x8, #384]
10003d160: 6e71dca6    	fmul.2d	v6, v5, v17
10003d164: 6e71dfe7    	fmul.2d	v7, v31, v17
10003d168: 4ec718ce    	uzp1.2d	v14, v6, v7
10003d16c: 4e6ed60e    	fadd.2d	v14, v16, v14
10003d170: 4ec758c6    	uzp2.2d	v6, v6, v7
10003d174: 4e66d5c6    	fadd.2d	v6, v14, v6
10003d178: 6e72dfc7    	fmul.2d	v7, v30, v18
10003d17c: 6e72dfae    	fmul.2d	v14, v29, v18
10003d180: 4ece18ef    	uzp1.2d	v15, v7, v14
10003d184: 4e6fd4c6    	fadd.2d	v6, v6, v15
10003d188: 4ece58e7    	uzp2.2d	v7, v7, v14
10003d18c: 4e67d4c6    	fadd.2d	v6, v6, v7
10003d190: 6e73df87    	fmul.2d	v7, v28, v19
10003d194: 6e73df6e    	fmul.2d	v14, v27, v19
10003d198: 4ece18ef    	uzp1.2d	v15, v7, v14
10003d19c: 4e6fd4c6    	fadd.2d	v6, v6, v15
10003d1a0: 4ece58e7    	uzp2.2d	v7, v7, v14
10003d1a4: 4e67d4c6    	fadd.2d	v6, v6, v7
10003d1a8: 6e74df47    	fmul.2d	v7, v26, v20
10003d1ac: 6e74df2e    	fmul.2d	v14, v25, v20
10003d1b0: 4ece18ef    	uzp1.2d	v15, v7, v14
10003d1b4: 4e6fd4c6    	fadd.2d	v6, v6, v15
10003d1b8: 4ece58e7    	uzp2.2d	v7, v7, v14
10003d1bc: 4e67d4c6    	fadd.2d	v6, v6, v7
10003d1c0: 6e75df07    	fmul.2d	v7, v24, v21
10003d1c4: 6e75deee    	fmul.2d	v14, v23, v21
10003d1c8: 4ece18ef    	uzp1.2d	v15, v7, v14
10003d1cc: 4e6fd4c6    	fadd.2d	v6, v6, v15
10003d1d0: 4ece58e7    	uzp2.2d	v7, v7, v14
10003d1d4: 4e67d4c6    	fadd.2d	v6, v6, v7
10003d1d8: 3d8000e6    	str	q6, [x7]
10003d1dc: d1000400    	sub	x0, x0, #1
10003d1e0: 910a0108    	add	x8, x8, #640
10003d1e4: 910040e7    	add	x7, x7, #16
10003d1e8: 91004042    	add	x2, x2, #16
10003d1ec: 4fd690a5    	fmul.2d	v5, v5, v22[0]
10003d1f0: 4e65d484    	fadd.2d	v4, v4, v5
10003d1f4: 4fd69bff    	fmul.2d	v31, v31, v22[1]
10003d1f8: 4e7fd484    	fadd.2d	v4, v4, v31
10003d1fc: 4fd693de    	fmul.2d	v30, v30, v22[0]
10003d200: 4e7ed47e    	fadd.2d	v30, v3, v30
10003d204: 4fd69bbd    	fmul.2d	v29, v29, v22[1]
10003d208: 4e7dd7c3    	fadd.2d	v3, v30, v29
10003d20c: 4fd6939c    	fmul.2d	v28, v28, v22[0]
10003d210: 4e7cd41c    	fadd.2d	v28, v0, v28
10003d214: 4fd69b7b    	fmul.2d	v27, v27, v22[1]
10003d218: 4e7bd780    	fadd.2d	v0, v28, v27
10003d21c: 4fd6935a    	fmul.2d	v26, v26, v22[0]
10003d220: 4e7ad43a    	fadd.2d	v26, v1, v26
10003d224: 4fd69b39    	fmul.2d	v25, v25, v22[1]
10003d228: 4e79d741    	fadd.2d	v1, v26, v25
10003d22c: 4fd69318    	fmul.2d	v24, v24, v22[0]
10003d230: 4e78d458    	fadd.2d	v24, v2, v24
10003d234: 4fd69af6    	fmul.2d	v22, v23, v22[1]
10003d238: 4e76d702    	fadd.2d	v2, v24, v22
10003d23c: b5fff7c0    	cbnz	x0, 0x10003d134 <_mech_compact_f64_group_into_v1+0xa34>
10003d240: 91050020    	add	x0, x1, #320
10003d244: 3d805024    	str	q4, [x1, #320]
10003d248: 3d805423    	str	q3, [x1, #336]
10003d24c: 3d805820    	str	q0, [x1, #352]
10003d250: 3d805c21    	str	q1, [x1, #368]
10003d254: 3d806022    	str	q2, [x1, #384]
10003d258: d280000e    	mov	x14, #0
10003d25c: f1000ddf    	cmp	x14, #3
10003d260: 54000623    	b.lo	0x10003d324 <_mech_compact_f64_group_into_v1+0xc24>
10003d264: d2800000    	mov	x0, #0
10003d268: d2800502    	mov	x2, #40
10003d26c: cb000042    	sub	x2, x2, x0
10003d270: f100085f    	cmp	x2, #2
10003d274: 540004a2    	b.hs	0x10003d308 <_mech_compact_f64_group_into_v1+0xc08>
10003d278: f100a01f    	cmp	x0, #40
10003d27c: 540000a2    	b.hs	0x10003d290 <_mech_compact_f64_group_into_v1+0xb90>
10003d280: fc607940    	ldr	d0, [x10, x0, lsl #3]
10003d284: fc607821    	ldr	d1, [x1, x0, lsl #3]
10003d288: 1e612800    	fadd	d0, d0, d1
10003d28c: fc207820    	str	d0, [x1, x0, lsl #3]
10003d290: d2800000    	mov	x0, #0
10003d294: d2800502    	mov	x2, #40
10003d298: cb000042    	sub	x2, x2, x0
10003d29c: f100085f    	cmp	x2, #2
10003d2a0: 54000242    	b.hs	0x10003d2e8 <_mech_compact_f64_group_into_v1+0xbe8>
10003d2a4: f100a01f    	cmp	x0, #40
10003d2a8: 540000c2    	b.hs	0x10003d2c0 <_mech_compact_f64_group_into_v1+0xbc0>
10003d2ac: fc6078a0    	ldr	d0, [x5, x0, lsl #3]
10003d2b0: 91050021    	add	x1, x1, #320
10003d2b4: fc607821    	ldr	d1, [x1, x0, lsl #3]
10003d2b8: 1e612800    	fadd	d0, d0, d1
10003d2bc: fc207820    	str	d0, [x1, x0, lsl #3]
10003d2c0: d2800001    	mov	x1, #0
10003d2c4: aa0103e0    	mov	x0, x1
10003d2c8: 6cc127e8    	ldp	d8, d9, [sp], #16
10003d2cc: 6cc13fee    	ldp	d14, d15, [sp], #16
10003d2d0: a8c153f3    	ldp	x19, x20, [sp], #16
10003d2d4: a8c167f5    	ldp	x21, x25, [sp], #16
10003d2d8: a8c16ffa    	ldp	x26, x27, [sp], #16
10003d2dc: f84107fc    	ldr	x28, [sp], #16
10003d2e0: a8c17bfd    	ldp	x29, x30, [sp], #16
10003d2e4: d65f0fff    	retab
10003d2e8: d37df002    	lsl	x2, x0, #3
10003d2ec: 3ce268a0    	ldr	q0, [x5, x2]
10003d2f0: 91050023    	add	x3, x1, #320
10003d2f4: 3ce26861    	ldr	q1, [x3, x2]
10003d2f8: 4e61d400    	fadd.2d	v0, v0, v1
10003d2fc: 3ca26860    	str	q0, [x3, x2]
10003d300: 91000800    	add	x0, x0, #2
10003d304: 17ffffe4    	b	0x10003d294 <_mech_compact_f64_group_into_v1+0xb94>
10003d308: d37df002    	lsl	x2, x0, #3
10003d30c: 3ce26940    	ldr	q0, [x10, x2]
10003d310: 3ce26821    	ldr	q1, [x1, x2]
10003d314: 4e61d400    	fadd.2d	v0, v0, v1
10003d318: 3ca26820    	str	q0, [x1, x2]
10003d31c: 91000800    	add	x0, x0, #2
10003d320: 17ffffd2    	b	0x10003d268 <_mech_compact_f64_group_into_v1+0xb68>
10003d324: 910005ce    	add	x14, x14, #1
10003d328: d2800a02    	mov	x2, #80
10003d32c: 9b027dc7    	mul	x7, x14, x2
10003d330: 3ce76880    	ldr	q0, [x4, x7]
10003d334: 91004088    	add	x8, x4, #16
10003d338: 3ce76901    	ldr	q1, [x8, x7]
10003d33c: 91008088    	add	x8, x4, #32
10003d340: 3ce76902    	ldr	q2, [x8, x7]
10003d344: 9100c088    	add	x8, x4, #48
10003d348: 3ce76903    	ldr	q3, [x8, x7]
10003d34c: 91010088    	add	x8, x4, #64
10003d350: 3ce76904    	ldr	q4, [x8, x7]
10003d354: 9b020dcf    	madd	x15, x14, x2, x3
10003d358: aa0d03e2    	mov	x2, x13
10003d35c: aa0603e8    	mov	x8, x6
10003d360: aa0103e9    	mov	x9, x1
10003d364: 4eb01e15    	mov.16b	v21, v16
10003d368: 4eb01e16    	mov.16b	v22, v16
10003d36c: 4eb01e17    	mov.16b	v23, v16
10003d370: 4eb01e18    	mov.16b	v24, v16
10003d374: 4eb01e19    	mov.16b	v25, v16
10003d378: 3dc00105    	ldr	q5, [x8]
10003d37c: 3dc0013e    	ldr	q30, [x9]
10003d380: 3dc001fd    	ldr	q29, [x15]
10003d384: 3dc051fc    	ldr	q28, [x15, #320]
10003d388: 3dc005fb    	ldr	q27, [x15, #16]
10003d38c: 3dc055fa    	ldr	q26, [x15, #336]
10003d390: 3dc009f4    	ldr	q20, [x15, #32]
10003d394: 3dc059f3    	ldr	q19, [x15, #352]
10003d398: 3dc00df2    	ldr	q18, [x15, #48]
10003d39c: 3dc05df1    	ldr	q17, [x15, #368]
10003d3a0: 3dc011e7    	ldr	q7, [x15, #64]
10003d3a4: 3dc061e6    	ldr	q6, [x15, #384]
10003d3a8: 6e60dfbf    	fmul.2d	v31, v29, v0
10003d3ac: 6e60df88    	fmul.2d	v8, v28, v0
10003d3b0: 4ec81be9    	uzp1.2d	v9, v31, v8
10003d3b4: 4e69d7de    	fadd.2d	v30, v30, v9
10003d3b8: 4ec85bff    	uzp2.2d	v31, v31, v8
10003d3bc: 4e7fd7de    	fadd.2d	v30, v30, v31
10003d3c0: 6e61df7f    	fmul.2d	v31, v27, v1
10003d3c4: 6e61df48    	fmul.2d	v8, v26, v1
10003d3c8: 4ec81be9    	uzp1.2d	v9, v31, v8
10003d3cc: 4e69d7de    	fadd.2d	v30, v30, v9
10003d3d0: 4ec85bff    	uzp2.2d	v31, v31, v8
10003d3d4: 4e7fd7de    	fadd.2d	v30, v30, v31
10003d3d8: 6e62de9f    	fmul.2d	v31, v20, v2
10003d3dc: 6e62de68    	fmul.2d	v8, v19, v2
10003d3e0: 4ec81be9    	uzp1.2d	v9, v31, v8
10003d3e4: 4e69d7de    	fadd.2d	v30, v30, v9
10003d3e8: 4ec85bff    	uzp2.2d	v31, v31, v8
10003d3ec: 4e7fd7de    	fadd.2d	v30, v30, v31
10003d3f0: 6e63de5f    	fmul.2d	v31, v18, v3
10003d3f4: 6e63de28    	fmul.2d	v8, v17, v3
10003d3f8: 4ec81be9    	uzp1.2d	v9, v31, v8
10003d3fc: 4e69d7de    	fadd.2d	v30, v30, v9
10003d400: 4ec85bff    	uzp2.2d	v31, v31, v8
10003d404: 4e7fd7de    	fadd.2d	v30, v30, v31
10003d408: 6e64dcff    	fmul.2d	v31, v7, v4
10003d40c: 6e64dcc8    	fmul.2d	v8, v6, v4
10003d410: 4ec81be9    	uzp1.2d	v9, v31, v8
10003d414: 4e69d7de    	fadd.2d	v30, v30, v9
10003d418: 4ec85bff    	uzp2.2d	v31, v31, v8
10003d41c: 4e7fd7de    	fadd.2d	v30, v30, v31
10003d420: 3d80013e    	str	q30, [x9]
10003d424: d1000442    	sub	x2, x2, #1
10003d428: 910a01ef    	add	x15, x15, #640
10003d42c: 91004129    	add	x9, x9, #16
10003d430: 91004108    	add	x8, x8, #16
10003d434: 4fc593bd    	fmul.2d	v29, v29, v5[0]
10003d438: 4e7dd6b5    	fadd.2d	v21, v21, v29
10003d43c: 4fc59b9c    	fmul.2d	v28, v28, v5[1]
10003d440: 4e7cd6b5    	fadd.2d	v21, v21, v28
10003d444: 4fc5937b    	fmul.2d	v27, v27, v5[0]
10003d448: 4e7bd6d6    	fadd.2d	v22, v22, v27
10003d44c: 4fc59b5a    	fmul.2d	v26, v26, v5[1]
10003d450: 4e7ad6d6    	fadd.2d	v22, v22, v26
10003d454: 4fc59294    	fmul.2d	v20, v20, v5[0]
10003d458: 4e74d6f4    	fadd.2d	v20, v23, v20
10003d45c: 4fc59a73    	fmul.2d	v19, v19, v5[1]
10003d460: 4e73d697    	fadd.2d	v23, v20, v19
10003d464: 4fc59252    	fmul.2d	v18, v18, v5[0]
10003d468: 4e72d712    	fadd.2d	v18, v24, v18
10003d46c: 4fc59a31    	fmul.2d	v17, v17, v5[1]
10003d470: 4e71d658    	fadd.2d	v24, v18, v17
10003d474: 4fc590e7    	fmul.2d	v7, v7, v5[0]
10003d478: 4e67d727    	fadd.2d	v7, v25, v7
10003d47c: 4fc598c5    	fmul.2d	v5, v6, v5[1]
10003d480: 4e65d4f9    	fadd.2d	v25, v7, v5
10003d484: b5fff7a2    	cbnz	x2, 0x10003d378 <_mech_compact_f64_group_into_v1+0xc78>
10003d488: 3ca76815    	str	q21, [x0, x7]
10003d48c: 91004002    	add	x2, x0, #16
10003d490: 3ca76856    	str	q22, [x2, x7]
10003d494: 91008002    	add	x2, x0, #32
10003d498: 3ca76857    	str	q23, [x2, x7]
10003d49c: 9100c002    	add	x2, x0, #48
10003d4a0: 3ca76858    	str	q24, [x2, x7]
10003d4a4: 91010002    	add	x2, x0, #64
10003d4a8: 3ca76859    	str	q25, [x2, x7]
10003d4ac: 17ffff6c    	b	0x10003d25c <_mech_compact_f64_group_into_v1+0xb5c>
10003d4b0: d2800001    	mov	x1, #0
10003d4b4: 6cc127e8    	ldp	d8, d9, [sp], #16
10003d4b8: 6cc13fee    	ldp	d14, d15, [sp], #16
10003d4bc: a8c153f3    	ldp	x19, x20, [sp], #16
10003d4c0: a8c167f5    	ldp	x21, x25, [sp], #16
10003d4c4: a8c16ffa    	ldp	x26, x27, [sp], #16
10003d4c8: f84107fc    	ldr	x28, [sp], #16
10003d4cc: a8c17bfd    	ldp	x29, x30, [sp], #16
10003d4d0: d65f0fff    	retab
