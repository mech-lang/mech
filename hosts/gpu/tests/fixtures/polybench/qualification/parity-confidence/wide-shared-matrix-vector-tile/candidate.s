
/private/tmp/mech-polybench-wide-shared-tile/all-entry/mvt/original/worker:	file format mach-o arm64

Disassembly of section __TEXT,__text:

000000010003c680 <_mech_compact_borrowed_f64_inputs_v1>:
10003c680: d503237f    	pacibsp
10003c684: a9bf7bfd    	stp	x29, x30, [sp, #-16]!
10003c688: 910003fd    	mov	x29, sp
10003c68c: a9bf6bf9    	stp	x25, x26, [sp, #-16]!
10003c690: a9bf63f7    	stp	x23, x24, [sp, #-16]!
10003c694: a9bf5bf5    	stp	x21, x22, [sp, #-16]!
10003c698: a9bf53f3    	stp	x19, x20, [sp, #-16]!
10003c69c: 6dbf27e8    	stp	d8, d9, [sp, #-16]!
10003c6a0: d103c3ff    	sub	sp, sp, #240
10003c6a4: f9400034    	ldr	x20, [x1]
10003c6a8: f940042d    	ldr	x13, [x1, #8]
10003c6ac: f940082b    	ldr	x11, [x1, #16]
10003c6b0: f9400c2c    	ldr	x12, [x1, #24]
10003c6b4: d280c80e    	mov	x14, #1600
10003c6b8: ca0e01ad    	eor	x13, x13, x14
10003c6bc: d280050e    	mov	x14, #40
10003c6c0: ca0e016b    	eor	x11, x11, x14
10003c6c4: ca0e018c    	eor	x12, x12, x14
10003c6c8: aa0c016b    	orr	x11, x11, x12
10003c6cc: aa0b01ab    	orr	x11, x13, x11
10003c6d0: f100017f    	cmp	x11, #0
10003c6d4: 54003c81    	b.ne	0x10003ce64 <_mech_compact_borrowed_f64_inputs_v1+0x7e4>
10003c6d8: aa0203f8    	mov	x24, x2
10003c6dc: aa0003f9    	mov	x25, x0
10003c6e0: 5280002d    	mov	w13, #1
10003c6e4: 52928062    	mov	w2, #37891
10003c6e8: 72a00022    	movk	w2, #1, lsl #16
10003c6ec: 53001dad    	uxtb	w13, w13
10003c6f0: b4003ccd    	cbz	x13, 0x10003ce88 <_mech_compact_borrowed_f64_inputs_v1+0x808>
10003c6f4: 5280002f    	mov	w15, #1
10003c6f8: 52928062    	mov	w2, #37891
10003c6fc: 72a00022    	movk	w2, #1, lsl #16
10003c700: 53001def    	uxtb	w15, w15
10003c704: b4003c6f    	cbz	x15, 0x10003ce90 <_mech_compact_borrowed_f64_inputs_v1+0x810>
10003c708: f9402036    	ldr	x22, [x1, #64]
10003c70c: f940242a    	ldr	x10, [x1, #72]
10003c710: f940282b    	ldr	x11, [x1, #80]
10003c714: f9402c2c    	ldr	x12, [x1, #88]
10003c718: f9401035    	ldr	x21, [x1, #32]
10003c71c: f9401427    	ldr	x7, [x1, #40]
10003c720: f9401828    	ldr	x8, [x1, #48]
10003c724: f9401c29    	ldr	x9, [x1, #56]
10003c728: f9404037    	ldr	x23, [x1, #128]
10003c72c: f9404424    	ldr	x4, [x1, #136]
10003c730: f9404825    	ldr	x5, [x1, #144]
10003c734: f9404c26    	ldr	x6, [x1, #152]
10003c738: f9403033    	ldr	x19, [x1, #96]
10003c73c: f9403420    	ldr	x0, [x1, #104]
10003c740: f9403822    	ldr	x2, [x1, #112]
10003c744: f9403c23    	ldr	x3, [x1, #120]
10003c748: aa0103fa    	mov	x26, x1
10003c74c: d2800501    	mov	x1, #40
10003c750: ca01014a    	eor	x10, x10, x1
10003c754: ca01016b    	eor	x11, x11, x1
10003c758: d240018c    	eor	x12, x12, #0x1
10003c75c: aa0c016b    	orr	x11, x11, x12
10003c760: aa0b014a    	orr	x10, x10, x11
10003c764: ca0100e7    	eor	x7, x7, x1
10003c768: ca010108    	eor	x8, x8, x1
10003c76c: d2400129    	eor	x9, x9, #0x1
10003c770: aa090108    	orr	x8, x8, x9
10003c774: aa0800e7    	orr	x7, x7, x8
10003c778: aa070147    	orr	x7, x10, x7
10003c77c: ca010084    	eor	x4, x4, x1
10003c780: ca0100a5    	eor	x5, x5, x1
10003c784: d24000c6    	eor	x6, x6, #0x1
10003c788: aa0600a5    	orr	x5, x5, x6
10003c78c: aa050084    	orr	x4, x4, x5
10003c790: aa0400e4    	orr	x4, x7, x4
10003c794: ca010000    	eor	x0, x0, x1
10003c798: ca010041    	eor	x1, x2, x1
10003c79c: d2400062    	eor	x2, x3, #0x1
10003c7a0: aa020021    	orr	x1, x1, x2
10003c7a4: aa010000    	orr	x0, x0, x1
10003c7a8: aa000080    	orr	x0, x4, x0
10003c7ac: 52928062    	mov	w2, #37891
10003c7b0: 72a00022    	movk	w2, #1, lsl #16
10003c7b4: f100001f    	cmp	x0, #0
10003c7b8: 54003701    	b.ne	0x10003ce98 <_mech_compact_borrowed_f64_inputs_v1+0x818>
10003c7bc: f9800280    	prfm	pldl1keep, [x20]
10003c7c0: f98002c0    	prfm	pldl1keep, [x22]
10003c7c4: f98002e0    	prfm	pldl1keep, [x23]
10003c7c8: d2800502    	mov	x2, #40
10003c7cc: 90fffe43    	adrp	x3, 0x100004000 <_mech_compact_borrowed_f64_inputs_v1+0x6c>
10003c7d0: 91033063    	add	x3, x3, #204
10003c7d4: aa1903e0    	mov	x0, x25
10003c7d8: aa0203e1    	mov	x1, x2
10003c7dc: d63f0060    	blr	x3
10003c7e0: 52928062    	mov	w2, #37891
10003c7e4: 72a00022    	movk	w2, #1, lsl #16
10003c7e8: f100001f    	cmp	x0, #0
10003c7ec: 540035a0    	b.eq	0x10003cea0 <_mech_compact_borrowed_f64_inputs_v1+0x820>
10003c7f0: aa1803e2    	mov	x2, x24
10003c7f4: f9400803    	ldr	x3, [x0, #16]
10003c7f8: f9402001    	ldr	x1, [x0, #64]
10003c7fc: 3dc002c1    	ldr	q1, [x22]
10003c800: 3dc006c2    	ldr	q2, [x22, #16]
10003c804: 3dc00ac3    	ldr	q3, [x22, #32]
10003c808: 3dc00ec4    	ldr	q4, [x22, #48]
10003c80c: 3dc012c5    	ldr	q5, [x22, #64]
10003c810: 3dc016c6    	ldr	q6, [x22, #80]
10003c814: 3dc01ac7    	ldr	q7, [x22, #96]
10003c818: 3dc01ed1    	ldr	q17, [x22, #112]
10003c81c: 3dc022d3    	ldr	q19, [x22, #128]
10003c820: 3dc026d5    	ldr	q21, [x22, #144]
10003c824: d2800284    	mov	x4, #20
10003c828: 4f00e400    	movi.16b	v0, #0
10003c82c: aa1703e5    	mov	x5, x23
10003c830: aa0303e6    	mov	x6, x3
10003c834: aa1403e7    	mov	x7, x20
10003c838: 4ea01c10    	mov.16b	v16, v0
10003c83c: 4ea01c12    	mov.16b	v18, v0
10003c840: 4ea01c14    	mov.16b	v20, v0
10003c844: 4ea01c16    	mov.16b	v22, v0
10003c848: 4ea01c17    	mov.16b	v23, v0
10003c84c: 4ea01c18    	mov.16b	v24, v0
10003c850: 4ea01c19    	mov.16b	v25, v0
10003c854: 4ea01c1a    	mov.16b	v26, v0
10003c858: 4ea01c1b    	mov.16b	v27, v0
10003c85c: 4ea01c1c    	mov.16b	v28, v0
10003c860: 3dc000bd    	ldr	q29, [x5]
10003c864: 3dc000fe    	ldr	q30, [x7]
10003c868: 3dc050ff    	ldr	q31, [x7, #320]
10003c86c: 4fdd93c8    	fmul.2d	v8, v30, v29[0]
10003c870: 4e68d79c    	fadd.2d	v28, v28, v8
10003c874: 4fdd9be8    	fmul.2d	v8, v31, v29[1]
10003c878: 4e68d79c    	fadd.2d	v28, v28, v8
10003c87c: 6e61dfde    	fmul.2d	v30, v30, v1
10003c880: 6e61dfff    	fmul.2d	v31, v31, v1
10003c884: 4edf1bc8    	uzp1.2d	v8, v30, v31
10003c888: 4e68d408    	fadd.2d	v8, v0, v8
10003c88c: 4edf5bde    	uzp2.2d	v30, v30, v31
10003c890: 4e7ed51e    	fadd.2d	v30, v8, v30
10003c894: 3dc004ff    	ldr	q31, [x7, #16]
10003c898: 3dc054e8    	ldr	q8, [x7, #336]
10003c89c: 4fdd93e9    	fmul.2d	v9, v31, v29[0]
10003c8a0: 4e69d77b    	fadd.2d	v27, v27, v9
10003c8a4: 4fdd9909    	fmul.2d	v9, v8, v29[1]
10003c8a8: 4e69d77b    	fadd.2d	v27, v27, v9
10003c8ac: 6e62dfff    	fmul.2d	v31, v31, v2
10003c8b0: 6e62dd08    	fmul.2d	v8, v8, v2
10003c8b4: 4ec81be9    	uzp1.2d	v9, v31, v8
10003c8b8: 4e69d7de    	fadd.2d	v30, v30, v9
10003c8bc: 4ec85bff    	uzp2.2d	v31, v31, v8
10003c8c0: 4e7fd7de    	fadd.2d	v30, v30, v31
10003c8c4: 3dc008ff    	ldr	q31, [x7, #32]
10003c8c8: 3dc058e8    	ldr	q8, [x7, #352]
10003c8cc: 4fdd93e9    	fmul.2d	v9, v31, v29[0]
10003c8d0: 4e69d75a    	fadd.2d	v26, v26, v9
10003c8d4: 4fdd9909    	fmul.2d	v9, v8, v29[1]
10003c8d8: 4e69d75a    	fadd.2d	v26, v26, v9
10003c8dc: 6e63dfff    	fmul.2d	v31, v31, v3
10003c8e0: 6e63dd08    	fmul.2d	v8, v8, v3
10003c8e4: 4ec81be9    	uzp1.2d	v9, v31, v8
10003c8e8: 4e69d7de    	fadd.2d	v30, v30, v9
10003c8ec: 4ec85bff    	uzp2.2d	v31, v31, v8
10003c8f0: 4e7fd7de    	fadd.2d	v30, v30, v31
10003c8f4: 3dc00cff    	ldr	q31, [x7, #48]
10003c8f8: 3dc05ce8    	ldr	q8, [x7, #368]
10003c8fc: 4fdd93e9    	fmul.2d	v9, v31, v29[0]
10003c900: 4e69d739    	fadd.2d	v25, v25, v9
10003c904: 4fdd9909    	fmul.2d	v9, v8, v29[1]
10003c908: 4e69d739    	fadd.2d	v25, v25, v9
10003c90c: 6e64dfff    	fmul.2d	v31, v31, v4
10003c910: 6e64dd08    	fmul.2d	v8, v8, v4
10003c914: 4ec81be9    	uzp1.2d	v9, v31, v8
10003c918: 4e69d7de    	fadd.2d	v30, v30, v9
10003c91c: 4ec85bff    	uzp2.2d	v31, v31, v8
10003c920: 4e7fd7de    	fadd.2d	v30, v30, v31
10003c924: 3dc010ff    	ldr	q31, [x7, #64]
10003c928: 3dc060e8    	ldr	q8, [x7, #384]
10003c92c: 4fdd93e9    	fmul.2d	v9, v31, v29[0]
10003c930: 4e69d718    	fadd.2d	v24, v24, v9
10003c934: 4fdd9909    	fmul.2d	v9, v8, v29[1]
10003c938: 4e69d718    	fadd.2d	v24, v24, v9
10003c93c: 6e65dfff    	fmul.2d	v31, v31, v5
10003c940: 6e65dd08    	fmul.2d	v8, v8, v5
10003c944: 4ec81be9    	uzp1.2d	v9, v31, v8
10003c948: 4e69d7de    	fadd.2d	v30, v30, v9
10003c94c: 4ec85bff    	uzp2.2d	v31, v31, v8
10003c950: 4e7fd7de    	fadd.2d	v30, v30, v31
10003c954: 3dc014ff    	ldr	q31, [x7, #80]
10003c958: 3dc064e8    	ldr	q8, [x7, #400]
10003c95c: 4fdd93e9    	fmul.2d	v9, v31, v29[0]
10003c960: 4e69d6f7    	fadd.2d	v23, v23, v9
10003c964: 4fdd9909    	fmul.2d	v9, v8, v29[1]
10003c968: 4e69d6f7    	fadd.2d	v23, v23, v9
10003c96c: 6e66dfff    	fmul.2d	v31, v31, v6
10003c970: 6e66dd08    	fmul.2d	v8, v8, v6
10003c974: 4ec81be9    	uzp1.2d	v9, v31, v8
10003c978: 4e69d7de    	fadd.2d	v30, v30, v9
10003c97c: 4ec85bff    	uzp2.2d	v31, v31, v8
10003c980: 4e7fd7de    	fadd.2d	v30, v30, v31
10003c984: 3dc018ff    	ldr	q31, [x7, #96]
10003c988: 3dc068e8    	ldr	q8, [x7, #416]
10003c98c: 4fdd93e9    	fmul.2d	v9, v31, v29[0]
10003c990: 4e69d6d6    	fadd.2d	v22, v22, v9
10003c994: 4fdd9909    	fmul.2d	v9, v8, v29[1]
10003c998: 4e69d6d6    	fadd.2d	v22, v22, v9
10003c99c: 6e67dfff    	fmul.2d	v31, v31, v7
10003c9a0: 6e67dd08    	fmul.2d	v8, v8, v7
10003c9a4: 4ec81be9    	uzp1.2d	v9, v31, v8
10003c9a8: 4e69d7de    	fadd.2d	v30, v30, v9
10003c9ac: 4ec85bff    	uzp2.2d	v31, v31, v8
10003c9b0: 4e7fd7de    	fadd.2d	v30, v30, v31
10003c9b4: 3dc01cff    	ldr	q31, [x7, #112]
10003c9b8: 3dc06ce8    	ldr	q8, [x7, #432]
10003c9bc: 4fdd93e9    	fmul.2d	v9, v31, v29[0]
10003c9c0: 4e69d694    	fadd.2d	v20, v20, v9
10003c9c4: 4fdd9909    	fmul.2d	v9, v8, v29[1]
10003c9c8: 4e69d694    	fadd.2d	v20, v20, v9
10003c9cc: 6e71dfff    	fmul.2d	v31, v31, v17
10003c9d0: 6e71dd08    	fmul.2d	v8, v8, v17
10003c9d4: 4ec81be9    	uzp1.2d	v9, v31, v8
10003c9d8: 4e69d7de    	fadd.2d	v30, v30, v9
10003c9dc: 4ec85bff    	uzp2.2d	v31, v31, v8
10003c9e0: 4e7fd7de    	fadd.2d	v30, v30, v31
10003c9e4: 3dc020ff    	ldr	q31, [x7, #128]
10003c9e8: 3dc070e8    	ldr	q8, [x7, #448]
10003c9ec: 4fdd93e9    	fmul.2d	v9, v31, v29[0]
10003c9f0: 4e69d652    	fadd.2d	v18, v18, v9
10003c9f4: 4fdd9909    	fmul.2d	v9, v8, v29[1]
10003c9f8: 4e69d652    	fadd.2d	v18, v18, v9
10003c9fc: 6e73dfff    	fmul.2d	v31, v31, v19
10003ca00: 6e73dd08    	fmul.2d	v8, v8, v19
10003ca04: 4ec81be9    	uzp1.2d	v9, v31, v8
10003ca08: 4e69d7de    	fadd.2d	v30, v30, v9
10003ca0c: 4ec85bff    	uzp2.2d	v31, v31, v8
10003ca10: 4e7fd7de    	fadd.2d	v30, v30, v31
10003ca14: 3dc024ff    	ldr	q31, [x7, #144]
10003ca18: 3dc074e8    	ldr	q8, [x7, #464]
10003ca1c: 4fdd93e9    	fmul.2d	v9, v31, v29[0]
10003ca20: 4e69d610    	fadd.2d	v16, v16, v9
10003ca24: 4fdd991d    	fmul.2d	v29, v8, v29[1]
10003ca28: 4e7dd610    	fadd.2d	v16, v16, v29
10003ca2c: 6e75dffd    	fmul.2d	v29, v31, v21
10003ca30: 6e75dd1f    	fmul.2d	v31, v8, v21
10003ca34: 4edf1ba8    	uzp1.2d	v8, v29, v31
10003ca38: 4e68d7de    	fadd.2d	v30, v30, v8
10003ca3c: 4edf5bbd    	uzp2.2d	v29, v29, v31
10003ca40: 4e7dd7dd    	fadd.2d	v29, v30, v29
10003ca44: 3d8000dd    	str	q29, [x6]
10003ca48: d1000484    	sub	x4, x4, #1
10003ca4c: 910a00e7    	add	x7, x7, #640
10003ca50: 910040c6    	add	x6, x6, #16
10003ca54: 910040a5    	add	x5, x5, #16
10003ca58: b5fff044    	cbnz	x4, 0x10003c860 <_mech_compact_borrowed_f64_inputs_v1+0x1e0>
10003ca5c: 3d80003c    	str	q28, [x1]
10003ca60: 3d80043b    	str	q27, [x1, #16]
10003ca64: 3d80083a    	str	q26, [x1, #32]
10003ca68: 3d800c39    	str	q25, [x1, #48]
10003ca6c: 3d801038    	str	q24, [x1, #64]
10003ca70: 3d801437    	str	q23, [x1, #80]
10003ca74: 3d801836    	str	q22, [x1, #96]
10003ca78: 3d801c34    	str	q20, [x1, #112]
10003ca7c: 3d802032    	str	q18, [x1, #128]
10003ca80: 3d802430    	str	q16, [x1, #144]
10003ca84: d2800004    	mov	x4, #0
10003ca88: f100009f    	cmp	x4, #0
10003ca8c: 540007c0    	b.eq	0x10003cb84 <_mech_compact_borrowed_f64_inputs_v1+0x504>
10003ca90: d280000c    	mov	x12, #0
10003ca94: d280050b    	mov	x11, #40
10003ca98: cb0c016b    	sub	x11, x11, x12
10003ca9c: f100097f    	cmp	x11, #2
10003caa0: 54000642    	b.hs	0x10003cb68 <_mech_compact_borrowed_f64_inputs_v1+0x4e8>
10003caa4: f100a19f    	cmp	x12, #40
10003caa8: 540000a2    	b.hs	0x10003cabc <_mech_compact_borrowed_f64_inputs_v1+0x43c>
10003caac: fc6c7ab0    	ldr	d16, [x21, x12, lsl #3]
10003cab0: fc6c7871    	ldr	d17, [x3, x12, lsl #3]
10003cab4: 1e712a10    	fadd	d16, d16, d17
10003cab8: fc2c7870    	str	d16, [x3, x12, lsl #3]
10003cabc: d2800004    	mov	x4, #0
10003cac0: d2800505    	mov	x5, #40
10003cac4: cb0400a5    	sub	x5, x5, x4
10003cac8: f10008bf    	cmp	x5, #2
10003cacc: 54000402    	b.hs	0x10003cb4c <_mech_compact_borrowed_f64_inputs_v1+0x4cc>
10003cad0: f100a09f    	cmp	x4, #40
10003cad4: 540000a2    	b.hs	0x10003cae8 <_mech_compact_borrowed_f64_inputs_v1+0x468>
10003cad8: fc647a78    	ldr	d24, [x19, x4, lsl #3]
10003cadc: fc647839    	ldr	d25, [x1, x4, lsl #3]
10003cae0: 1e792b18    	fadd	d24, d24, d25
10003cae4: fc247838    	str	d24, [x1, x4, lsl #3]
10003cae8: f9000043    	str	x3, [x2]
10003caec: d2800503    	mov	x3, #40
10003caf0: f9000443    	str	x3, [x2, #8]
10003caf4: f9000843    	str	x3, [x2, #16]
10003caf8: f9000c43    	str	x3, [x2, #24]
10003cafc: d2800024    	mov	x4, #1
10003cb00: f9001044    	str	x4, [x2, #32]
10003cb04: f9001440    	str	x0, [x2, #40]
10003cb08: f9001841    	str	x1, [x2, #48]
10003cb0c: f9001c43    	str	x3, [x2, #56]
10003cb10: f9002043    	str	x3, [x2, #64]
10003cb14: f9002443    	str	x3, [x2, #72]
10003cb18: f9002844    	str	x4, [x2, #80]
10003cb1c: 9100c000    	add	x0, x0, #48
10003cb20: f9002c40    	str	x0, [x2, #88]
10003cb24: d2800001    	mov	x1, #0
10003cb28: aa0103e0    	mov	x0, x1
10003cb2c: 9103c3ff    	add	sp, sp, #240
10003cb30: 6cc127e8    	ldp	d8, d9, [sp], #16
10003cb34: a8c153f3    	ldp	x19, x20, [sp], #16
10003cb38: a8c15bf5    	ldp	x21, x22, [sp], #16
10003cb3c: a8c163f7    	ldp	x23, x24, [sp], #16
10003cb40: a8c16bf9    	ldp	x25, x26, [sp], #16
10003cb44: a8c17bfd    	ldp	x29, x30, [sp], #16
10003cb48: d65f0fff    	retab
10003cb4c: d37df085    	lsl	x5, x4, #3
10003cb50: 3ce56a60    	ldr	q0, [x19, x5]
10003cb54: 3ce56821    	ldr	q1, [x1, x5]
10003cb58: 4e61d400    	fadd.2d	v0, v0, v1
10003cb5c: 3ca56820    	str	q0, [x1, x5]
10003cb60: 91000884    	add	x4, x4, #2
10003cb64: 17ffffd7    	b	0x10003cac0 <_mech_compact_borrowed_f64_inputs_v1+0x440>
10003cb68: d37df184    	lsl	x4, x12, #3
10003cb6c: 3ce46aa0    	ldr	q0, [x21, x4]
10003cb70: 3ce46861    	ldr	q1, [x3, x4]
10003cb74: 4e61d400    	fadd.2d	v0, v0, v1
10003cb78: 3ca46860    	str	q0, [x3, x4]
10003cb7c: 9100098c    	add	x12, x12, #2
10003cb80: 17ffffc5    	b	0x10003ca94 <_mech_compact_borrowed_f64_inputs_v1+0x414>
10003cb84: 91000484    	add	x4, x4, #1
10003cb88: d2801406    	mov	x6, #160
10003cb8c: 9b067c85    	mul	x5, x4, x6
10003cb90: 3ce56ac1    	ldr	q1, [x22, x5]
10003cb94: 910042c7    	add	x7, x22, #16
10003cb98: 3ce568e2    	ldr	q2, [x7, x5]
10003cb9c: 910082c7    	add	x7, x22, #32
10003cba0: 3ce568e3    	ldr	q3, [x7, x5]
10003cba4: 9100c2c7    	add	x7, x22, #48
10003cba8: 3ce568e4    	ldr	q4, [x7, x5]
10003cbac: 910102c7    	add	x7, x22, #64
10003cbb0: 3ce568e6    	ldr	q6, [x7, x5]
10003cbb4: 910142c7    	add	x7, x22, #80
10003cbb8: 3ce568e7    	ldr	q7, [x7, x5]
10003cbbc: 910182c7    	add	x7, x22, #96
10003cbc0: 3ce568f0    	ldr	q16, [x7, x5]
10003cbc4: 9101c2c7    	add	x7, x22, #112
10003cbc8: 3ce568f1    	ldr	q17, [x7, x5]
10003cbcc: 910202c7    	add	x7, x22, #128
10003cbd0: 3ce568f2    	ldr	q18, [x7, x5]
10003cbd4: 910242c7    	add	x7, x22, #144
10003cbd8: 3ce568f3    	ldr	q19, [x7, x5]
10003cbdc: 9b065086    	madd	x6, x4, x6, x20
10003cbe0: d2800287    	mov	x7, #20
10003cbe4: aa1703e8    	mov	x8, x23
10003cbe8: aa0303e9    	mov	x9, x3
10003cbec: 4ea01c05    	mov.16b	v5, v0
10003cbf0: 4ea01c17    	mov.16b	v23, v0
10003cbf4: 4ea01c18    	mov.16b	v24, v0
10003cbf8: 4ea01c19    	mov.16b	v25, v0
10003cbfc: 4ea01c1a    	mov.16b	v26, v0
10003cc00: 4ea01c1b    	mov.16b	v27, v0
10003cc04: 4ea01c1c    	mov.16b	v28, v0
10003cc08: 4ea01c1d    	mov.16b	v29, v0
10003cc0c: 4ea01c1e    	mov.16b	v30, v0
10003cc10: 4ea01c1f    	mov.16b	v31, v0
10003cc14: 3dc00114    	ldr	q20, [x8]
10003cc18: 3dc00135    	ldr	q21, [x9]
10003cc1c: 3dc000d6    	ldr	q22, [x6]
10003cc20: 3dc050c8    	ldr	q8, [x6, #320]
10003cc24: 4fd492c9    	fmul.2d	v9, v22, v20[0]
10003cc28: 4e69d6f7    	fadd.2d	v23, v23, v9
10003cc2c: 4fd49909    	fmul.2d	v9, v8, v20[1]
10003cc30: 4e69d6f7    	fadd.2d	v23, v23, v9
10003cc34: 6e61ded6    	fmul.2d	v22, v22, v1
10003cc38: 6e61dd08    	fmul.2d	v8, v8, v1
10003cc3c: 4ec81ac9    	uzp1.2d	v9, v22, v8
10003cc40: 4e69d6b5    	fadd.2d	v21, v21, v9
10003cc44: 4ec85ad6    	uzp2.2d	v22, v22, v8
10003cc48: 4e76d6b5    	fadd.2d	v21, v21, v22
10003cc4c: 3dc004d6    	ldr	q22, [x6, #16]
10003cc50: 3dc054c8    	ldr	q8, [x6, #336]
10003cc54: 4fd492c9    	fmul.2d	v9, v22, v20[0]
10003cc58: 4e69d718    	fadd.2d	v24, v24, v9
10003cc5c: 4fd49909    	fmul.2d	v9, v8, v20[1]
10003cc60: 4e69d718    	fadd.2d	v24, v24, v9
10003cc64: 6e62ded6    	fmul.2d	v22, v22, v2
10003cc68: 6e62dd08    	fmul.2d	v8, v8, v2
10003cc6c: 4ec81ac9    	uzp1.2d	v9, v22, v8
10003cc70: 4e69d6b5    	fadd.2d	v21, v21, v9
10003cc74: 4ec85ad6    	uzp2.2d	v22, v22, v8
10003cc78: 4e76d6b5    	fadd.2d	v21, v21, v22
10003cc7c: 3dc008d6    	ldr	q22, [x6, #32]
10003cc80: 3dc058c8    	ldr	q8, [x6, #352]
10003cc84: 4fd492c9    	fmul.2d	v9, v22, v20[0]
10003cc88: 4e69d739    	fadd.2d	v25, v25, v9
10003cc8c: 4fd49909    	fmul.2d	v9, v8, v20[1]
10003cc90: 4e69d739    	fadd.2d	v25, v25, v9
10003cc94: 6e63ded6    	fmul.2d	v22, v22, v3
10003cc98: 6e63dd08    	fmul.2d	v8, v8, v3
10003cc9c: 4ec81ac9    	uzp1.2d	v9, v22, v8
10003cca0: 4e69d6b5    	fadd.2d	v21, v21, v9
10003cca4: 4ec85ad6    	uzp2.2d	v22, v22, v8
10003cca8: 4e76d6b5    	fadd.2d	v21, v21, v22
10003ccac: 3dc00cd6    	ldr	q22, [x6, #48]
10003ccb0: 3dc05cc8    	ldr	q8, [x6, #368]
10003ccb4: 4fd492c9    	fmul.2d	v9, v22, v20[0]
10003ccb8: 4e69d75a    	fadd.2d	v26, v26, v9
10003ccbc: 4fd49909    	fmul.2d	v9, v8, v20[1]
10003ccc0: 4e69d75a    	fadd.2d	v26, v26, v9
10003ccc4: 6e64ded6    	fmul.2d	v22, v22, v4
10003ccc8: 6e64dd08    	fmul.2d	v8, v8, v4
10003cccc: 4ec81ac9    	uzp1.2d	v9, v22, v8
10003ccd0: 4e69d6b5    	fadd.2d	v21, v21, v9
10003ccd4: 4ec85ad6    	uzp2.2d	v22, v22, v8
10003ccd8: 4e76d6b5    	fadd.2d	v21, v21, v22
10003ccdc: 3dc010d6    	ldr	q22, [x6, #64]
10003cce0: 3dc060c8    	ldr	q8, [x6, #384]
10003cce4: 4fd492c9    	fmul.2d	v9, v22, v20[0]
10003cce8: 4e69d77b    	fadd.2d	v27, v27, v9
10003ccec: 4fd49909    	fmul.2d	v9, v8, v20[1]
10003ccf0: 4e69d77b    	fadd.2d	v27, v27, v9
10003ccf4: 6e66ded6    	fmul.2d	v22, v22, v6
10003ccf8: 6e66dd08    	fmul.2d	v8, v8, v6
10003ccfc: 4ec81ac9    	uzp1.2d	v9, v22, v8
10003cd00: 4e69d6b5    	fadd.2d	v21, v21, v9
10003cd04: 4ec85ad6    	uzp2.2d	v22, v22, v8
10003cd08: 4e76d6b5    	fadd.2d	v21, v21, v22
10003cd0c: 3dc014d6    	ldr	q22, [x6, #80]
10003cd10: 3dc064c8    	ldr	q8, [x6, #400]
10003cd14: 4fd492c9    	fmul.2d	v9, v22, v20[0]
10003cd18: 4e69d79c    	fadd.2d	v28, v28, v9
10003cd1c: 4fd49909    	fmul.2d	v9, v8, v20[1]
10003cd20: 4e69d79c    	fadd.2d	v28, v28, v9
10003cd24: 6e67ded6    	fmul.2d	v22, v22, v7
10003cd28: 6e67dd08    	fmul.2d	v8, v8, v7
10003cd2c: 4ec81ac9    	uzp1.2d	v9, v22, v8
10003cd30: 4e69d6b5    	fadd.2d	v21, v21, v9
10003cd34: 4ec85ad6    	uzp2.2d	v22, v22, v8
10003cd38: 4e76d6b5    	fadd.2d	v21, v21, v22
10003cd3c: 3dc018d6    	ldr	q22, [x6, #96]
10003cd40: 3dc068c8    	ldr	q8, [x6, #416]
10003cd44: 4fd492c9    	fmul.2d	v9, v22, v20[0]
10003cd48: 4e69d7bd    	fadd.2d	v29, v29, v9
10003cd4c: 4fd49909    	fmul.2d	v9, v8, v20[1]
10003cd50: 4e69d7bd    	fadd.2d	v29, v29, v9
10003cd54: 6e70ded6    	fmul.2d	v22, v22, v16
10003cd58: 6e70dd08    	fmul.2d	v8, v8, v16
10003cd5c: 4ec81ac9    	uzp1.2d	v9, v22, v8
10003cd60: 4e69d6b5    	fadd.2d	v21, v21, v9
10003cd64: 4ec85ad6    	uzp2.2d	v22, v22, v8
10003cd68: 4e76d6b5    	fadd.2d	v21, v21, v22
10003cd6c: 3dc01cd6    	ldr	q22, [x6, #112]
10003cd70: 3dc06cc8    	ldr	q8, [x6, #432]
10003cd74: 4fd492c9    	fmul.2d	v9, v22, v20[0]
10003cd78: 4e69d7de    	fadd.2d	v30, v30, v9
10003cd7c: 4fd49909    	fmul.2d	v9, v8, v20[1]
10003cd80: 4e69d7de    	fadd.2d	v30, v30, v9
10003cd84: 6e71ded6    	fmul.2d	v22, v22, v17
10003cd88: 6e71dd08    	fmul.2d	v8, v8, v17
10003cd8c: 4ec81ac9    	uzp1.2d	v9, v22, v8
10003cd90: 4e69d6b5    	fadd.2d	v21, v21, v9
10003cd94: 4ec85ad6    	uzp2.2d	v22, v22, v8
10003cd98: 4e76d6b5    	fadd.2d	v21, v21, v22
10003cd9c: 3dc020d6    	ldr	q22, [x6, #128]
10003cda0: 3dc070c8    	ldr	q8, [x6, #448]
10003cda4: 4fd492c9    	fmul.2d	v9, v22, v20[0]
10003cda8: 4e69d7ff    	fadd.2d	v31, v31, v9
10003cdac: 4fd49909    	fmul.2d	v9, v8, v20[1]
10003cdb0: 4e69d7ff    	fadd.2d	v31, v31, v9
10003cdb4: 6e72ded6    	fmul.2d	v22, v22, v18
10003cdb8: 6e72dd08    	fmul.2d	v8, v8, v18
10003cdbc: 4ec81ac9    	uzp1.2d	v9, v22, v8
10003cdc0: 4e69d6b5    	fadd.2d	v21, v21, v9
10003cdc4: 4ec85ad6    	uzp2.2d	v22, v22, v8
10003cdc8: 4e76d6b5    	fadd.2d	v21, v21, v22
10003cdcc: 3dc024d6    	ldr	q22, [x6, #144]
10003cdd0: 3dc074c8    	ldr	q8, [x6, #464]
10003cdd4: 4fd492c9    	fmul.2d	v9, v22, v20[0]
10003cdd8: 4e69d4a5    	fadd.2d	v5, v5, v9
10003cddc: 4fd49914    	fmul.2d	v20, v8, v20[1]
10003cde0: 4e74d4a5    	fadd.2d	v5, v5, v20
10003cde4: 6e73ded4    	fmul.2d	v20, v22, v19
10003cde8: 6e73dd16    	fmul.2d	v22, v8, v19
10003cdec: 4ed61a88    	uzp1.2d	v8, v20, v22
10003cdf0: 4e68d6b5    	fadd.2d	v21, v21, v8
10003cdf4: 4ed65a94    	uzp2.2d	v20, v20, v22
10003cdf8: 4e74d6b4    	fadd.2d	v20, v21, v20
10003cdfc: 3d800134    	str	q20, [x9]
10003ce00: d10004e7    	sub	x7, x7, #1
10003ce04: 910a00c6    	add	x6, x6, #640
10003ce08: 91004129    	add	x9, x9, #16
10003ce0c: 91004108    	add	x8, x8, #16
10003ce10: b5fff027    	cbnz	x7, 0x10003cc14 <_mech_compact_borrowed_f64_inputs_v1+0x594>
10003ce14: 3ca56837    	str	q23, [x1, x5]
10003ce18: 91004026    	add	x6, x1, #16
10003ce1c: 3ca568d8    	str	q24, [x6, x5]
10003ce20: 91008026    	add	x6, x1, #32
10003ce24: 3ca568d9    	str	q25, [x6, x5]
10003ce28: 9100c026    	add	x6, x1, #48
10003ce2c: 3ca568da    	str	q26, [x6, x5]
10003ce30: 91010026    	add	x6, x1, #64
10003ce34: 3ca568db    	str	q27, [x6, x5]
10003ce38: 91014026    	add	x6, x1, #80
10003ce3c: 3ca568dc    	str	q28, [x6, x5]
10003ce40: 91018026    	add	x6, x1, #96
10003ce44: 3ca568dd    	str	q29, [x6, x5]
10003ce48: 9101c026    	add	x6, x1, #112
10003ce4c: 3ca568de    	str	q30, [x6, x5]
10003ce50: 91020026    	add	x6, x1, #128
10003ce54: 3ca568df    	str	q31, [x6, x5]
10003ce58: 91024026    	add	x6, x1, #144
10003ce5c: 3ca568c5    	str	q5, [x6, x5]
10003ce60: 17ffff0a    	b	0x10003ca88 <_mech_compact_borrowed_f64_inputs_v1+0x408>
10003ce64: 97fffa27    	bl	0x10003b700 <_mech_compact_borrowed_f64_inputs_dynamic>
10003ce68: 9103c3ff    	add	sp, sp, #240
10003ce6c: 6cc127e8    	ldp	d8, d9, [sp], #16
10003ce70: a8c153f3    	ldp	x19, x20, [sp], #16
10003ce74: a8c15bf5    	ldp	x21, x22, [sp], #16
10003ce78: a8c163f7    	ldp	x23, x24, [sp], #16
10003ce7c: a8c16bf9    	ldp	x25, x26, [sp], #16
10003ce80: a8c17bfd    	ldp	x29, x30, [sp], #16
10003ce84: d65f0fff    	retab
10003ce88: aa0103e0    	mov	x0, x1
10003ce8c: 14000006    	b	0x10003cea4 <_mech_compact_borrowed_f64_inputs_v1+0x824>
10003ce90: aa0103e0    	mov	x0, x1
10003ce94: 14000004    	b	0x10003cea4 <_mech_compact_borrowed_f64_inputs_v1+0x824>
10003ce98: aa1a03e0    	mov	x0, x26
10003ce9c: 14000002    	b	0x10003cea4 <_mech_compact_borrowed_f64_inputs_v1+0x824>
10003cea0: aa1a03e0    	mov	x0, x26
10003cea4: f9400005    	ldr	x5, [x0]
10003cea8: f9400402    	ldr	x2, [x0, #8]
10003ceac: f9400803    	ldr	x3, [x0, #16]
10003ceb0: f9400c04    	ldr	x4, [x0, #24]
10003ceb4: 910003e1    	mov	x1, sp
10003ceb8: f80003e5    	stur	x5, [sp]
10003cebc: f80083e2    	stur	x2, [sp, #8]
10003cec0: f80103e2    	stur	x2, [sp, #16]
10003cec4: f80183e3    	stur	x3, [sp, #24]
10003cec8: f80203e4    	stur	x4, [sp, #32]
10003cecc: d2800002    	mov	x2, #0
10003ced0: f80283e2    	stur	x2, [sp, #40]
10003ced4: f9401006    	ldr	x6, [x0, #32]
10003ced8: f9401403    	ldr	x3, [x0, #40]
10003cedc: f9401804    	ldr	x4, [x0, #48]
10003cee0: f9401c05    	ldr	x5, [x0, #56]
10003cee4: f80303e6    	stur	x6, [sp, #48]
10003cee8: f80383e3    	stur	x3, [sp, #56]
10003ceec: f80403e3    	stur	x3, [sp, #64]
10003cef0: f80483e4    	stur	x4, [sp, #72]
10003cef4: f80503e5    	stur	x5, [sp, #80]
10003cef8: f80583e2    	stur	x2, [sp, #88]
10003cefc: f9402006    	ldr	x6, [x0, #64]
10003cf00: f9402403    	ldr	x3, [x0, #72]
10003cf04: f9402804    	ldr	x4, [x0, #80]
10003cf08: f9402c05    	ldr	x5, [x0, #88]
10003cf0c: f80603e6    	stur	x6, [sp, #96]
10003cf10: f80683e3    	stur	x3, [sp, #104]
10003cf14: f80703e3    	stur	x3, [sp, #112]
10003cf18: f80783e4    	stur	x4, [sp, #120]
10003cf1c: f80803e5    	stur	x5, [sp, #128]
10003cf20: f80883e2    	stur	x2, [sp, #136]
10003cf24: f9403006    	ldr	x6, [x0, #96]
10003cf28: f9403403    	ldr	x3, [x0, #104]
10003cf2c: f9403804    	ldr	x4, [x0, #112]
10003cf30: f9403c05    	ldr	x5, [x0, #120]
10003cf34: f80903e6    	stur	x6, [sp, #144]
10003cf38: f80983e3    	stur	x3, [sp, #152]
10003cf3c: f80a03e3    	stur	x3, [sp, #160]
10003cf40: f80a83e4    	stur	x4, [sp, #168]
10003cf44: f80b03e5    	stur	x5, [sp, #176]
10003cf48: f80b83e2    	stur	x2, [sp, #184]
10003cf4c: f9404005    	ldr	x5, [x0, #128]
10003cf50: f9404403    	ldr	x3, [x0, #136]
10003cf54: f9404804    	ldr	x4, [x0, #144]
10003cf58: f9404c00    	ldr	x0, [x0, #152]
10003cf5c: f80c03e5    	stur	x5, [sp, #192]
10003cf60: f80c83e3    	stur	x3, [sp, #200]
10003cf64: f80d03e3    	stur	x3, [sp, #208]
10003cf68: f80d83e4    	stur	x4, [sp, #216]
10003cf6c: f80e03e0    	stur	x0, [sp, #224]
10003cf70: f80e83e2    	stur	x2, [sp, #232]
10003cf74: aa1903e0    	mov	x0, x25
10003cf78: aa1803e2    	mov	x2, x24
10003cf7c: 97fff1e1    	bl	0x100039700 <_mech_compact_shared_product_replay>
10003cf80: 9103c3ff    	add	sp, sp, #240
10003cf84: 6cc127e8    	ldp	d8, d9, [sp], #16
10003cf88: a8c153f3    	ldp	x19, x20, [sp], #16
10003cf8c: a8c15bf5    	ldp	x21, x22, [sp], #16
10003cf90: a8c163f7    	ldp	x23, x24, [sp], #16
10003cf94: a8c16bf9    	ldp	x25, x26, [sp], #16
10003cf98: a8c17bfd    	ldp	x29, x30, [sp], #16
10003cf9c: d65f0fff    	retab
