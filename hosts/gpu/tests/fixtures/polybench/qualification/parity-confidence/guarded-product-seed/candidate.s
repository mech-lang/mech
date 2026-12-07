
/private/tmp/mech-polybench-guarded-product-seed-hoisted/all-entry/2mm/original/worker:	file format mach-o arm64

Disassembly of section __TEXT,__text:

0000000100040100 <_mech_compact_borrowed_f64_packet_v1>:
100040100: d503237f    	pacibsp
100040104: a9bf7bfd    	stp	x29, x30, [sp, #-16]!
100040108: 910003fd    	mov	x29, sp
10004010c: f81f0ffb    	str	x27, [sp, #-16]!
100040110: a9bf6bf9    	stp	x25, x26, [sp, #-16]!
100040114: a9bf63f7    	stp	x23, x24, [sp, #-16]!
100040118: a9bf5bf5    	stp	x21, x22, [sp, #-16]!
10004011c: a9bf53f3    	stp	x19, x20, [sp, #-16]!
100040120: fc1f0fed    	str	d13, [sp, #-16]!
100040124: 6dbf33eb    	stp	d11, d12, [sp, #-16]!
100040128: 6dbf2be9    	stp	d9, d10, [sp, #-16]!
10004012c: d10483ff    	sub	sp, sp, #288
100040130: aa0203f9    	mov	x25, x2
100040134: aa0003fa    	mov	x26, x0
100040138: f9400038    	ldr	x24, [x1]
10004013c: f9400420    	ldr	x0, [x1, #8]
100040140: 3cc18020    	ldur	q0, [x1, #24]
100040144: f9401833    	ldr	x19, [x1, #48]
100040148: f9401c22    	ldr	x2, [x1, #56]
10004014c: 3cc48021    	ldur	q1, [x1, #72]
100040150: f9403034    	ldr	x20, [x1, #96]
100040154: f9403423    	ldr	x3, [x1, #104]
100040158: 3cc78022    	ldur	q2, [x1, #120]
10004015c: f9404835    	ldr	x21, [x1, #144]
100040160: f9404c24    	ldr	x4, [x1, #152]
100040164: 3cca8023    	ldur	q3, [x1, #168]
100040168: f9406037    	ldr	x23, [x1, #192]
10004016c: f9406436    	ldr	x22, [x1, #200]
100040170: aa0103fb    	mov	x27, x1
100040174: 9c005d64    	ldr	q4, 0x100040d20 <_mech_compact_borrowed_f64_packet_v1+0xc20>
100040178: 6e241c00    	eor.16b	v0, v0, v4
10004017c: 9c005da4    	ldr	q4, 0x100040d30 <_mech_compact_borrowed_f64_packet_v1+0xc30>
100040180: 6e241c21    	eor.16b	v1, v1, v4
100040184: 4ea11c00    	orr.16b	v0, v0, v1
100040188: 9c005dc1    	ldr	q1, 0x100040d40 <_mech_compact_borrowed_f64_packet_v1+0xc40>
10004018c: 6e211c41    	eor.16b	v1, v2, v1
100040190: 4ea11c00    	orr.16b	v0, v0, v1
100040194: 9c005de1    	ldr	q1, 0x100040d50 <_mech_compact_borrowed_f64_packet_v1+0xc50>
100040198: 6e211c61    	eor.16b	v1, v3, v1
10004019c: 4ea11c00    	orr.16b	v0, v0, v1
1000401a0: d2802c01    	mov	x1, #352
1000401a4: ca010000    	eor	x0, x0, x1
1000401a8: d2803181    	mov	x1, #396
1000401ac: ca010041    	eor	x1, x2, x1
1000401b0: aa010000    	orr	x0, x0, x1
1000401b4: d2803601    	mov	x1, #432
1000401b8: ca010061    	eor	x1, x3, x1
1000401bc: aa010000    	orr	x0, x0, x1
1000401c0: d2790481    	eor	x1, x4, #0x180
1000401c4: aa010000    	orr	x0, x0, x1
1000401c8: 4e080c01    	dup.2d	v1, x0
1000401cc: 4ea11c00    	orr.16b	v0, v0, v1
1000401d0: 6ea0a400    	umaxp.4s	v0, v0, v0
1000401d4: 4e083c00    	mov.d	x0, v0[0]
1000401d8: b50059c0    	cbnz	x0, 0x100040d10 <_mech_compact_borrowed_f64_packet_v1+0xc10>
1000401dc: d2803001    	mov	x1, #384
1000401e0: b0fffe22    	adrp	x2, 0x100005000 <_mech_compact_generic_borrowed_product+0x3774>
1000401e4: 9102f042    	add	x2, x2, #188
1000401e8: aa1a03e0    	mov	x0, x26
1000401ec: d63f0040    	blr	x2
1000401f0: aa0103ef    	mov	x15, x1
1000401f4: b40054e0    	cbz	x0, 0x100040c90 <_mech_compact_borrowed_f64_packet_v1+0xb90>
1000401f8: 3dc00262    	ldr	q2, [x19]
1000401fc: 3dc00664    	ldr	q4, [x19, #16]
100040200: 3dc00a77    	ldr	q23, [x19, #32]
100040204: 3dc00e78    	ldr	q24, [x19, #48]
100040208: 3dc01279    	ldr	q25, [x19, #64]
10004020c: 3dc0167a    	ldr	q26, [x19, #80]
100040210: 3dc01a7b    	ldr	q27, [x19, #96]
100040214: 3dc01e7c    	ldr	q28, [x19, #112]
100040218: 3dc0227d    	ldr	q29, [x19, #128]
10004021c: 3dc00280    	ldr	q0, [x20]
100040220: 3dc00683    	ldr	q3, [x20, #16]
100040224: 3dc00a85    	ldr	q5, [x20, #32]
100040228: 3dc00e86    	ldr	q6, [x20, #48]
10004022c: 3dc01287    	ldr	q7, [x20, #64]
100040230: 3dc01690    	ldr	q16, [x20, #80]
100040234: 3dc01a91    	ldr	q17, [x20, #96]
100040238: 3dc01e92    	ldr	q18, [x20, #112]
10004023c: 3dc02293    	ldr	q19, [x20, #128]
100040240: 3dc02694    	ldr	q20, [x20, #144]
100040244: 3dc02a95    	ldr	q21, [x20, #160]
100040248: 3dc02e96    	ldr	q22, [x20, #176]
10004024c: d2800107    	mov	x7, #8
100040250: d2effe01    	mov	x1, #9218868437227405312
100040254: 4e080c21    	dup.2d	v1, x1
100040258: 4ea41c42    	orr.16b	v2, v2, v4
10004025c: 4eb71c42    	orr.16b	v2, v2, v23
100040260: 4eb81c42    	orr.16b	v2, v2, v24
100040264: 4eb91c42    	orr.16b	v2, v2, v25
100040268: 4eba1c42    	orr.16b	v2, v2, v26
10004026c: 4ebb1c42    	orr.16b	v2, v2, v27
100040270: 4ebc1c42    	orr.16b	v2, v2, v28
100040274: 4ebd1c44    	orr.16b	v4, v2, v29
100040278: 6ea4a482    	umaxp.4s	v2, v4, v4
10004027c: 4e083c41    	mov.d	x1, v2[0]
100040280: f100003f    	cmp	x1, #0
100040284: 9a9f07e3    	cset	x3, ne
100040288: 53001c61    	uxtb	w1, w3
10004028c: 7100003f    	cmp	w1, #0
100040290: 9a9f17e3    	cset	x3, eq
100040294: 4f00e402    	movi.16b	v2, #0
100040298: 6ee13c84    	cmhs.2d	v4, v4, v1
10004029c: 6ea4a484    	umaxp.4s	v4, v4, v4
1000402a0: 4e083c82    	mov.d	x2, v4[0]
1000402a4: f100005f    	cmp	x2, #0
1000402a8: 9a9f07e5    	cset	x5, ne
1000402ac: 53001ca2    	uxtb	w2, w5
1000402b0: 7100005f    	cmp	w2, #0
1000402b4: 9a9f17e5    	cset	x5, eq
1000402b8: 9e6702e4    	fmov	d4, x23
1000402bc: 4e080484    	dup.2d	v4, v4[0]
1000402c0: 910003e4    	mov	x4, sp
1000402c4: 4ea31c17    	orr.16b	v23, v0, v3
1000402c8: 4ea51ee5    	orr.16b	v5, v23, v5
1000402cc: 4ea61ca5    	orr.16b	v5, v5, v6
1000402d0: 4ea71ca5    	orr.16b	v5, v5, v7
1000402d4: 4eb01ca5    	orr.16b	v5, v5, v16
1000402d8: 4eb11ca5    	orr.16b	v5, v5, v17
1000402dc: 4eb21ca5    	orr.16b	v5, v5, v18
1000402e0: 4eb31ca5    	orr.16b	v5, v5, v19
1000402e4: 4eb41ca5    	orr.16b	v5, v5, v20
1000402e8: 4eb51ca5    	orr.16b	v5, v5, v21
1000402ec: 4eb61ca5    	orr.16b	v5, v5, v22
1000402f0: 6ea5a4a3    	umaxp.4s	v3, v5, v5
1000402f4: 4e083c66    	mov.d	x6, v3[0]
1000402f8: f10000df    	cmp	x6, #0
1000402fc: 9a9f07e8    	cset	x8, ne
100040300: 53001d06    	uxtb	w6, w8
100040304: 710000df    	cmp	w6, #0
100040308: 9a9f17e8    	cset	x8, eq
10004030c: 6ee13ca6    	cmhs.2d	v6, v5, v1
100040310: 6ea6a4c5    	umaxp.4s	v5, v6, v6
100040314: 4e083ca6    	mov.d	x6, v5[0]
100040318: f10000df    	cmp	x6, #0
10004031c: 9a9f07e9    	cset	x9, ne
100040320: 53001d26    	uxtb	w6, w9
100040324: 710000df    	cmp	w6, #0
100040328: 9a9f17e9    	cset	x9, eq
10004032c: 9e6702d0    	fmov	d16, x22
100040330: 4e080610    	dup.2d	v16, v16[0]
100040334: aa0003e6    	mov	x6, x0
100040338: fd400313    	ldr	d19, [x24]
10004033c: 9102c30a    	add	x10, x24, #176
100040340: 4d408553    	ld1.d	{ v19 }[1], [x10]
100040344: 6ee13e71    	cmhs.2d	v17, v19, v1
100040348: 6eb1a627    	umaxp.4s	v7, v17, v17
10004034c: 4e083cea    	mov.d	x10, v7[0]
100040350: f100015f    	cmp	x10, #0
100040354: 9a9f07ec    	cset	x12, ne
100040358: 53001d8a    	uxtb	w10, w12
10004035c: 7100015f    	cmp	w10, #0
100040360: 9a9f17ec    	cset	x12, eq
100040364: 0a03018b    	and	w11, w12, w3
100040368: 53001d6b    	uxtb	w11, w11
10004036c: b400028b    	cbz	x11, 0x1000403bc <_mech_compact_borrowed_f64_packet_v1+0x2bc>
100040370: 4ea21c40    	mov.16b	v0, v2
100040374: 4ea21c43    	mov.16b	v3, v2
100040378: 4ea21c45    	mov.16b	v5, v2
10004037c: 4ea21c46    	mov.16b	v6, v2
100040380: 4ea21c47    	mov.16b	v7, v2
100040384: 4ea21c51    	mov.16b	v17, v2
100040388: 4ea21c52    	mov.16b	v18, v2
10004038c: 4ea21c53    	mov.16b	v19, v2
100040390: 4ea21c54    	mov.16b	v20, v2
100040394: 4ea21c55    	mov.16b	v21, v2
100040398: 4ea21c56    	mov.16b	v22, v2
10004039c: 4ea21c57    	mov.16b	v23, v2
1000403a0: 4ea21c58    	mov.16b	v24, v2
1000403a4: 4ea21c59    	mov.16b	v25, v2
1000403a8: 4ea21c5a    	mov.16b	v26, v2
1000403ac: 4ea21c5b    	mov.16b	v27, v2
1000403b0: 4ea21c5c    	mov.16b	v28, v2
1000403b4: 4ea21c5d    	mov.16b	v29, v2
1000403b8: 1400001b    	b	0x100040424 <_mech_compact_borrowed_f64_packet_v1+0x324>
1000403bc: ad404672    	ldp	q18, q17, [x19]
1000403c0: 4fd2927d    	fmul.2d	v29, v19, v18[0]
1000403c4: 4fd29a7c    	fmul.2d	v28, v19, v18[1]
1000403c8: 4fd1927b    	fmul.2d	v27, v19, v17[0]
1000403cc: 4fd19a7a    	fmul.2d	v26, v19, v17[1]
1000403d0: ad414672    	ldp	q18, q17, [x19, #32]
1000403d4: 4fd29279    	fmul.2d	v25, v19, v18[0]
1000403d8: 4fd29a78    	fmul.2d	v24, v19, v18[1]
1000403dc: 4fd19277    	fmul.2d	v23, v19, v17[0]
1000403e0: 4fd19a67    	fmul.2d	v7, v19, v17[1]
1000403e4: ad424672    	ldp	q18, q17, [x19, #64]
1000403e8: 4fd29260    	fmul.2d	v0, v19, v18[0]
1000403ec: 4fd29a66    	fmul.2d	v6, v19, v18[1]
1000403f0: 4fd19263    	fmul.2d	v3, v19, v17[0]
1000403f4: 4fd19a65    	fmul.2d	v5, v19, v17[1]
1000403f8: ad434672    	ldp	q18, q17, [x19, #96]
1000403fc: 4fd29276    	fmul.2d	v22, v19, v18[0]
100040400: 4fd29a75    	fmul.2d	v21, v19, v18[1]
100040404: 4fd19274    	fmul.2d	v20, v19, v17[0]
100040408: 4fd19a72    	fmul.2d	v18, v19, v17[1]
10004040c: 3dc0227e    	ldr	q30, [x19, #128]
100040410: 4fde9271    	fmul.2d	v17, v19, v30[0]
100040414: 4fde9a73    	fmul.2d	v19, v19, v30[1]
100040418: 0a05018a    	and	w10, w12, w5
10004041c: 53001d4a    	uxtb	w10, w10
100040420: b400440a    	cbz	x10, 0x100040ca0 <_mech_compact_borrowed_f64_packet_v1+0xba0>
100040424: 91002302    	add	x2, x24, #8
100040428: 9102426a    	add	x10, x19, #144
10004042c: d28002ab    	mov	x11, #21
100040430: fd40005e    	ldr	d30, [x2]
100040434: 9102c04d    	add	x13, x2, #176
100040438: 4d4085be    	ld1.d	{ v30 }[1], [x13]
10004043c: ad407d4c    	ldp	q12, q31, [x10]
100040440: 4fcc93cd    	fmul.2d	v13, v30, v12[0]
100040444: 4e6dd7bd    	fadd.2d	v29, v29, v13
100040448: 4fcc9bcc    	fmul.2d	v12, v30, v12[1]
10004044c: 4e6cd79c    	fadd.2d	v28, v28, v12
100040450: 4fdf93cc    	fmul.2d	v12, v30, v31[0]
100040454: 4e6cd77b    	fadd.2d	v27, v27, v12
100040458: 4fdf9bdf    	fmul.2d	v31, v30, v31[1]
10004045c: 4e7fd75a    	fadd.2d	v26, v26, v31
100040460: ad417d4b    	ldp	q11, q31, [x10, #32]
100040464: 4fcb93cc    	fmul.2d	v12, v30, v11[0]
100040468: 4e6cd739    	fadd.2d	v25, v25, v12
10004046c: 4fcb9bcb    	fmul.2d	v11, v30, v11[1]
100040470: 4e6bd718    	fadd.2d	v24, v24, v11
100040474: 4fdf93cb    	fmul.2d	v11, v30, v31[0]
100040478: 4e6bd6f7    	fadd.2d	v23, v23, v11
10004047c: 4fdf9bdf    	fmul.2d	v31, v30, v31[1]
100040480: 4e7fd4e7    	fadd.2d	v7, v7, v31
100040484: ad427d4a    	ldp	q10, q31, [x10, #64]
100040488: 4fca93cb    	fmul.2d	v11, v30, v10[0]
10004048c: 4e6bd400    	fadd.2d	v0, v0, v11
100040490: 4fca9bca    	fmul.2d	v10, v30, v10[1]
100040494: 4e6ad4c6    	fadd.2d	v6, v6, v10
100040498: 4fdf93ca    	fmul.2d	v10, v30, v31[0]
10004049c: 4e6ad463    	fadd.2d	v3, v3, v10
1000404a0: 4fdf9bdf    	fmul.2d	v31, v30, v31[1]
1000404a4: 4e7fd4a5    	fadd.2d	v5, v5, v31
1000404a8: ad437d49    	ldp	q9, q31, [x10, #96]
1000404ac: 4fc993ca    	fmul.2d	v10, v30, v9[0]
1000404b0: 4e6ad6d6    	fadd.2d	v22, v22, v10
1000404b4: 4fc99bc9    	fmul.2d	v9, v30, v9[1]
1000404b8: 4e69d6b5    	fadd.2d	v21, v21, v9
1000404bc: 4fdf93c9    	fmul.2d	v9, v30, v31[0]
1000404c0: 4e69d694    	fadd.2d	v20, v20, v9
1000404c4: 4fdf9bdf    	fmul.2d	v31, v30, v31[1]
1000404c8: 4e7fd652    	fadd.2d	v18, v18, v31
1000404cc: 3dc0215f    	ldr	q31, [x10, #128]
1000404d0: 4fdf93c9    	fmul.2d	v9, v30, v31[0]
1000404d4: 4e69d631    	fadd.2d	v17, v17, v9
1000404d8: 4fdf9bde    	fmul.2d	v30, v30, v31[1]
1000404dc: 4e7ed673    	fadd.2d	v19, v19, v30
1000404e0: d100056b    	sub	x11, x11, #1
1000404e4: 91002042    	add	x2, x2, #8
1000404e8: 9102414a    	add	x10, x10, #144
1000404ec: b5fffa2b    	cbnz	x11, 0x100040430 <_mech_compact_borrowed_f64_packet_v1+0x330>
1000404f0: 6e7ddc9d    	fmul.2d	v29, v4, v29
1000404f4: 6e7cdc9c    	fmul.2d	v28, v4, v28
1000404f8: ad00709d    	stp	q29, q28, [x4]
1000404fc: 6e7bdc9b    	fmul.2d	v27, v4, v27
100040500: 6e7adc9a    	fmul.2d	v26, v4, v26
100040504: ad01689b    	stp	q27, q26, [x4, #32]
100040508: 6e79dc99    	fmul.2d	v25, v4, v25
10004050c: 6e78dc98    	fmul.2d	v24, v4, v24
100040510: ad026099    	stp	q25, q24, [x4, #64]
100040514: 6e77dc97    	fmul.2d	v23, v4, v23
100040518: 6e67dc98    	fmul.2d	v24, v4, v7
10004051c: ad036097    	stp	q23, q24, [x4, #96]
100040520: 6e60dc97    	fmul.2d	v23, v4, v0
100040524: 6e66dc98    	fmul.2d	v24, v4, v6
100040528: ad046097    	stp	q23, q24, [x4, #128]
10004052c: 6e63dc97    	fmul.2d	v23, v4, v3
100040530: 6e65dc98    	fmul.2d	v24, v4, v5
100040534: ad056097    	stp	q23, q24, [x4, #160]
100040538: 6e76dc96    	fmul.2d	v22, v4, v22
10004053c: 6e75dc95    	fmul.2d	v21, v4, v21
100040540: ad065496    	stp	q22, q21, [x4, #192]
100040544: 6e74dc94    	fmul.2d	v20, v4, v20
100040548: 6e72dc92    	fmul.2d	v18, v4, v18
10004054c: ad074894    	stp	q20, q18, [x4, #224]
100040550: 6e71dc94    	fmul.2d	v20, v4, v17
100040554: 6e73dc93    	fmul.2d	v19, v4, v19
100040558: ad084c94    	stp	q20, q19, [x4, #256]
10004055c: 3cc003f5    	ldur	q21, [sp]
100040560: d2800002    	mov	x2, #0
100040564: 6ee13eb6    	cmhs.2d	v22, v21, v1
100040568: 6eb6a6d3    	umaxp.4s	v19, v22, v22
10004056c: 4e083e61    	mov.d	x1, v19[0]
100040570: f100003f    	cmp	x1, #0
100040574: 9a9f07e1    	cset	x1, ne
100040578: 53001c21    	uxtb	w1, w1
10004057c: 7100003f    	cmp	w1, #0
100040580: 9a9f17e1    	cset	x1, eq
100040584: 0a08002a    	and	w10, w1, w8
100040588: 0a09002b    	and	w11, w1, w9
10004058c: 53001d41    	uxtb	w1, w10
100040590: b4000141    	cbz	x1, 0x1000405b8 <_mech_compact_borrowed_f64_packet_v1+0x4b8>
100040594: 4ea21c40    	mov.16b	v0, v2
100040598: 4ea21c52    	mov.16b	v18, v2
10004059c: 4ea21c54    	mov.16b	v20, v2
1000405a0: 4ea21c56    	mov.16b	v22, v2
1000405a4: 4ea21c58    	mov.16b	v24, v2
1000405a8: 4ea21c5b    	mov.16b	v27, v2
1000405ac: 4ea21c5d    	mov.16b	v29, v2
1000405b0: 4ea21c5f    	mov.16b	v31, v2
1000405b4: 1400000e    	b	0x1000405ec <_mech_compact_borrowed_f64_packet_v1+0x4ec>
1000405b8: 8b020e81    	add	x1, x20, x2, lsl #3
1000405bc: ad406839    	ldp	q25, q26, [x1]
1000405c0: 4fd992b2    	fmul.2d	v18, v21, v25[0]
1000405c4: 4fd99ab4    	fmul.2d	v20, v21, v25[1]
1000405c8: 4fda92b6    	fmul.2d	v22, v21, v26[0]
1000405cc: 4fda9ab8    	fmul.2d	v24, v21, v26[1]
1000405d0: ad41643a    	ldp	q26, q25, [x1, #32]
1000405d4: 4fda92bb    	fmul.2d	v27, v21, v26[0]
1000405d8: 4fda9abd    	fmul.2d	v29, v21, v26[1]
1000405dc: 4fd992bf    	fmul.2d	v31, v21, v25[0]
1000405e0: 4fd99aa0    	fmul.2d	v0, v21, v25[1]
1000405e4: 53001d61    	uxtb	w1, w11
1000405e8: b4003821    	cbz	x1, 0x100040cec <_mech_compact_borrowed_f64_packet_v1+0xbec>
1000405ec: 3cc103fc    	ldur	q28, [sp, #16]
1000405f0: d37df04c    	lsl	x12, x2, #3
1000405f4: 8b020e8d    	add	x13, x20, x2, lsl #3
1000405f8: ad4615be    	ldp	q30, q5, [x13, #192]
1000405fc: 4fde939a    	fmul.2d	v26, v28, v30[0]
100040600: 4e7ad65a    	fadd.2d	v26, v18, v26
100040604: 4fde9b9e    	fmul.2d	v30, v28, v30[1]
100040608: 4e7ed69e    	fadd.2d	v30, v20, v30
10004060c: 4fc59383    	fmul.2d	v3, v28, v5[0]
100040610: 4e63d6c3    	fadd.2d	v3, v22, v3
100040614: 4fc59b85    	fmul.2d	v5, v28, v5[1]
100040618: 4e65d705    	fadd.2d	v5, v24, v5
10004061c: ad4719a7    	ldp	q7, q6, [x13, #224]
100040620: 4fc79399    	fmul.2d	v25, v28, v7[0]
100040624: 4e79d779    	fadd.2d	v25, v27, v25
100040628: 4fc79b9b    	fmul.2d	v27, v28, v7[1]
10004062c: 4e7bd7bb    	fadd.2d	v27, v29, v27
100040630: 4fc6939d    	fmul.2d	v29, v28, v6[0]
100040634: 4e7dd7fd    	fadd.2d	v29, v31, v29
100040638: 4fc69b9c    	fmul.2d	v28, v28, v6[1]
10004063c: 4e7cd41c    	fadd.2d	v28, v0, v28
100040640: 3cc203e0    	ldur	q0, [sp, #32]
100040644: ad4c7da6    	ldp	q6, q31, [x13, #384]
100040648: 4fc69018    	fmul.2d	v24, v0, v6[0]
10004064c: 4e78d758    	fadd.2d	v24, v26, v24
100040650: 4fc6981a    	fmul.2d	v26, v0, v6[1]
100040654: 4e7ad7da    	fadd.2d	v26, v30, v26
100040658: 4fdf901e    	fmul.2d	v30, v0, v31[0]
10004065c: 4e7ed47e    	fadd.2d	v30, v3, v30
100040660: 4fdf981f    	fmul.2d	v31, v0, v31[1]
100040664: 4e7fd4bf    	fadd.2d	v31, v5, v31
100040668: ad4d0da5    	ldp	q5, q3, [x13, #416]
10004066c: 4fc59017    	fmul.2d	v23, v0, v5[0]
100040670: 4e77d737    	fadd.2d	v23, v25, v23
100040674: 4fc59819    	fmul.2d	v25, v0, v5[1]
100040678: 4e79d779    	fadd.2d	v25, v27, v25
10004067c: 4fc3901b    	fmul.2d	v27, v0, v3[0]
100040680: 4e7bd7bb    	fadd.2d	v27, v29, v27
100040684: 4fc3981d    	fmul.2d	v29, v0, v3[1]
100040688: 4e7dd79c    	fadd.2d	v28, v28, v29
10004068c: 3cc303e0    	ldur	q0, [sp, #48]
100040690: ad5275a3    	ldp	q3, q29, [x13, #576]
100040694: 4fc39016    	fmul.2d	v22, v0, v3[0]
100040698: 4e76d716    	fadd.2d	v22, v24, v22
10004069c: 4fc39818    	fmul.2d	v24, v0, v3[1]
1000406a0: 4e78d758    	fadd.2d	v24, v26, v24
1000406a4: 4fdd901a    	fmul.2d	v26, v0, v29[0]
1000406a8: 4e7ad7da    	fadd.2d	v26, v30, v26
1000406ac: 4fdd981d    	fmul.2d	v29, v0, v29[1]
1000406b0: 4e7dd7fd    	fadd.2d	v29, v31, v29
1000406b4: ad5379bf    	ldp	q31, q30, [x13, #608]
1000406b8: 4fdf9003    	fmul.2d	v3, v0, v31[0]
1000406bc: 4e63d6f7    	fadd.2d	v23, v23, v3
1000406c0: 4fdf981f    	fmul.2d	v31, v0, v31[1]
1000406c4: 4e7fd739    	fadd.2d	v25, v25, v31
1000406c8: 4fde901f    	fmul.2d	v31, v0, v30[0]
1000406cc: 4e7fd77b    	fadd.2d	v27, v27, v31
1000406d0: 4fde981e    	fmul.2d	v30, v0, v30[1]
1000406d4: 4e7ed79c    	fadd.2d	v28, v28, v30
1000406d8: 3cc403fe    	ldur	q30, [sp, #64]
1000406dc: ad587da0    	ldp	q0, q31, [x13, #768]
1000406e0: 4fc093d4    	fmul.2d	v20, v30, v0[0]
1000406e4: 4e74d6d4    	fadd.2d	v20, v22, v20
1000406e8: 4fc09bd6    	fmul.2d	v22, v30, v0[1]
1000406ec: 4e76d716    	fadd.2d	v22, v24, v22
1000406f0: 4fdf93d8    	fmul.2d	v24, v30, v31[0]
1000406f4: 4e78d758    	fadd.2d	v24, v26, v24
1000406f8: 4fdf9bda    	fmul.2d	v26, v30, v31[1]
1000406fc: 4e7ad7ba    	fadd.2d	v26, v29, v26
100040700: ad5975b3    	ldp	q19, q29, [x13, #800]
100040704: 4fd393df    	fmul.2d	v31, v30, v19[0]
100040708: 4e7fd6f7    	fadd.2d	v23, v23, v31
10004070c: 4fd39bd3    	fmul.2d	v19, v30, v19[1]
100040710: 4e73d739    	fadd.2d	v25, v25, v19
100040714: 4fdd93d3    	fmul.2d	v19, v30, v29[0]
100040718: 4e73d77b    	fadd.2d	v27, v27, v19
10004071c: 4fdd9bd3    	fmul.2d	v19, v30, v29[1]
100040720: 4e73d79c    	fadd.2d	v28, v28, v19
100040724: 3cc503fd    	ldur	q29, [sp, #80]
100040728: ad5e79b3    	ldp	q19, q30, [x13, #960]
10004072c: 4fd393b2    	fmul.2d	v18, v29, v19[0]
100040730: 4e72d692    	fadd.2d	v18, v20, v18
100040734: 4fd39bb3    	fmul.2d	v19, v29, v19[1]
100040738: 4e73d6d3    	fadd.2d	v19, v22, v19
10004073c: 4fde93b4    	fmul.2d	v20, v29, v30[0]
100040740: 4e74d714    	fadd.2d	v20, v24, v20
100040744: 4fde9bb6    	fmul.2d	v22, v29, v30[1]
100040748: 4e76d756    	fadd.2d	v22, v26, v22
10004074c: ad5f69b8    	ldp	q24, q26, [x13, #992]
100040750: 4fd893b1    	fmul.2d	v17, v29, v24[0]
100040754: 4e71d6f1    	fadd.2d	v17, v23, v17
100040758: 4fd89bb7    	fmul.2d	v23, v29, v24[1]
10004075c: 4e77d737    	fadd.2d	v23, v25, v23
100040760: 4fda93b8    	fmul.2d	v24, v29, v26[0]
100040764: 4e78d778    	fadd.2d	v24, v27, v24
100040768: 4fda9bb9    	fmul.2d	v25, v29, v26[1]
10004076c: 4e79d799    	fadd.2d	v25, v28, v25
100040770: 3cc603fa    	ldur	q26, [sp, #96]
100040774: 911201ae    	add	x14, x13, #1152
100040778: ad406ddc    	ldp	q28, q27, [x14]
10004077c: 4fdc935d    	fmul.2d	v29, v26, v28[0]
100040780: 4e7dd652    	fadd.2d	v18, v18, v29
100040784: 4fdc9b5c    	fmul.2d	v28, v26, v28[1]
100040788: 4e7cd673    	fadd.2d	v19, v19, v28
10004078c: 4fdb935c    	fmul.2d	v28, v26, v27[0]
100040790: 4e7cd694    	fadd.2d	v20, v20, v28
100040794: 4fdb9b5b    	fmul.2d	v27, v26, v27[1]
100040798: 4e7bd6d6    	fadd.2d	v22, v22, v27
10004079c: ad416ddc    	ldp	q28, q27, [x14, #32]
1000407a0: 4fdc935d    	fmul.2d	v29, v26, v28[0]
1000407a4: 4e7dd631    	fadd.2d	v17, v17, v29
1000407a8: 4fdc9b5c    	fmul.2d	v28, v26, v28[1]
1000407ac: 4e7cd6f7    	fadd.2d	v23, v23, v28
1000407b0: 4fdb935c    	fmul.2d	v28, v26, v27[0]
1000407b4: 4e7cd718    	fadd.2d	v24, v24, v28
1000407b8: 4fdb9b5a    	fmul.2d	v26, v26, v27[1]
1000407bc: 4e7ad739    	fadd.2d	v25, v25, v26
1000407c0: 3cc703fa    	ldur	q26, [sp, #112]
1000407c4: ad466ddc    	ldp	q28, q27, [x14, #192]
1000407c8: 4fdc935d    	fmul.2d	v29, v26, v28[0]
1000407cc: 4e7dd652    	fadd.2d	v18, v18, v29
1000407d0: 4fdc9b5c    	fmul.2d	v28, v26, v28[1]
1000407d4: 4e7cd673    	fadd.2d	v19, v19, v28
1000407d8: 4fdb935c    	fmul.2d	v28, v26, v27[0]
1000407dc: 4e7cd694    	fadd.2d	v20, v20, v28
1000407e0: 4fdb9b5b    	fmul.2d	v27, v26, v27[1]
1000407e4: 4e7bd6d6    	fadd.2d	v22, v22, v27
1000407e8: ad476ddc    	ldp	q28, q27, [x14, #224]
1000407ec: 4fdc935d    	fmul.2d	v29, v26, v28[0]
1000407f0: 4e7dd631    	fadd.2d	v17, v17, v29
1000407f4: 4fdc9b5c    	fmul.2d	v28, v26, v28[1]
1000407f8: 4e7cd6f7    	fadd.2d	v23, v23, v28
1000407fc: 4fdb935c    	fmul.2d	v28, v26, v27[0]
100040800: 4e7cd718    	fadd.2d	v24, v24, v28
100040804: 4fdb9b5a    	fmul.2d	v26, v26, v27[1]
100040808: 4e7ad739    	fadd.2d	v25, v25, v26
10004080c: 3cc803fa    	ldur	q26, [sp, #128]
100040810: ad4c6ddc    	ldp	q28, q27, [x14, #384]
100040814: 4fdc935d    	fmul.2d	v29, v26, v28[0]
100040818: 4e7dd652    	fadd.2d	v18, v18, v29
10004081c: 4fdc9b5c    	fmul.2d	v28, v26, v28[1]
100040820: 4e7cd673    	fadd.2d	v19, v19, v28
100040824: 4fdb935c    	fmul.2d	v28, v26, v27[0]
100040828: 4e7cd694    	fadd.2d	v20, v20, v28
10004082c: 4fdb9b5b    	fmul.2d	v27, v26, v27[1]
100040830: 4e7bd6d6    	fadd.2d	v22, v22, v27
100040834: ad4d6ddc    	ldp	q28, q27, [x14, #416]
100040838: 4fdc935d    	fmul.2d	v29, v26, v28[0]
10004083c: 4e7dd631    	fadd.2d	v17, v17, v29
100040840: 4fdc9b5c    	fmul.2d	v28, v26, v28[1]
100040844: 4e7cd6f7    	fadd.2d	v23, v23, v28
100040848: 4fdb935c    	fmul.2d	v28, v26, v27[0]
10004084c: 4e7cd718    	fadd.2d	v24, v24, v28
100040850: 4fdb9b5a    	fmul.2d	v26, v26, v27[1]
100040854: 4e7ad739    	fadd.2d	v25, v25, v26
100040858: 3cc903fa    	ldur	q26, [sp, #144]
10004085c: ad526ddc    	ldp	q28, q27, [x14, #576]
100040860: 4fdc935d    	fmul.2d	v29, v26, v28[0]
100040864: 4e7dd652    	fadd.2d	v18, v18, v29
100040868: 4fdc9b5c    	fmul.2d	v28, v26, v28[1]
10004086c: 4e7cd673    	fadd.2d	v19, v19, v28
100040870: 4fdb935c    	fmul.2d	v28, v26, v27[0]
100040874: 4e7cd694    	fadd.2d	v20, v20, v28
100040878: 4fdb9b5b    	fmul.2d	v27, v26, v27[1]
10004087c: 4e7bd6d6    	fadd.2d	v22, v22, v27
100040880: ad536ddc    	ldp	q28, q27, [x14, #608]
100040884: 4fdc935d    	fmul.2d	v29, v26, v28[0]
100040888: 4e7dd631    	fadd.2d	v17, v17, v29
10004088c: 4fdc9b5c    	fmul.2d	v28, v26, v28[1]
100040890: 4e7cd6f7    	fadd.2d	v23, v23, v28
100040894: 4fdb935c    	fmul.2d	v28, v26, v27[0]
100040898: 4e7cd718    	fadd.2d	v24, v24, v28
10004089c: 4fdb9b5a    	fmul.2d	v26, v26, v27[1]
1000408a0: 4e7ad739    	fadd.2d	v25, v25, v26
1000408a4: 3cca03fb    	ldur	q27, [sp, #160]
1000408a8: ad5869dc    	ldp	q28, q26, [x14, #768]
1000408ac: 4fdc937d    	fmul.2d	v29, v27, v28[0]
1000408b0: 4e7dd652    	fadd.2d	v18, v18, v29
1000408b4: 4fdc9b7c    	fmul.2d	v28, v27, v28[1]
1000408b8: 4e7cd673    	fadd.2d	v19, v19, v28
1000408bc: 4fda937c    	fmul.2d	v28, v27, v26[0]
1000408c0: 4e7cd694    	fadd.2d	v20, v20, v28
1000408c4: 4fda9b7a    	fmul.2d	v26, v27, v26[1]
1000408c8: 4e7ad6d6    	fadd.2d	v22, v22, v26
1000408cc: ad5971c7    	ldp	q7, q28, [x14, #800]
1000408d0: 4fc7937a    	fmul.2d	v26, v27, v7[0]
1000408d4: 4e7ad63a    	fadd.2d	v26, v17, v26
1000408d8: 4fc79b67    	fmul.2d	v7, v27, v7[1]
1000408dc: 4e67d6f7    	fadd.2d	v23, v23, v7
1000408e0: 4fdc9367    	fmul.2d	v7, v27, v28[0]
1000408e4: 4e67d718    	fadd.2d	v24, v24, v7
1000408e8: 4fdc9b67    	fmul.2d	v7, v27, v28[1]
1000408ec: 4e67d739    	fadd.2d	v25, v25, v7
1000408f0: 3ccb03fb    	ldur	q27, [sp, #176]
1000408f4: ad5e71c7    	ldp	q7, q28, [x14, #960]
1000408f8: 4fc79366    	fmul.2d	v6, v27, v7[0]
1000408fc: 4e66d646    	fadd.2d	v6, v18, v6
100040900: 4fc79b67    	fmul.2d	v7, v27, v7[1]
100040904: 4e67d667    	fadd.2d	v7, v19, v7
100040908: 4fdc9371    	fmul.2d	v17, v27, v28[0]
10004090c: 4e71d691    	fadd.2d	v17, v20, v17
100040910: 4fdc9b72    	fmul.2d	v18, v27, v28[1]
100040914: 4e72d6d2    	fadd.2d	v18, v22, v18
100040918: ad5f59d3    	ldp	q19, q22, [x14, #992]
10004091c: 4fd39365    	fmul.2d	v5, v27, v19[0]
100040920: 4e65d745    	fadd.2d	v5, v26, v5
100040924: 4fd39b73    	fmul.2d	v19, v27, v19[1]
100040928: 4e73d6f3    	fadd.2d	v19, v23, v19
10004092c: 4fd69374    	fmul.2d	v20, v27, v22[0]
100040930: 4e74d714    	fadd.2d	v20, v24, v20
100040934: 4fd69b76    	fmul.2d	v22, v27, v22[1]
100040938: 4e76d736    	fadd.2d	v22, v25, v22
10004093c: 3ccc03f7    	ldur	q23, [sp, #192]
100040940: 912401ad    	add	x13, x13, #2304
100040944: ad4061b9    	ldp	q25, q24, [x13]
100040948: 4fd992fa    	fmul.2d	v26, v23, v25[0]
10004094c: 4e7ad4c6    	fadd.2d	v6, v6, v26
100040950: 4fd99af9    	fmul.2d	v25, v23, v25[1]
100040954: 4e79d4e7    	fadd.2d	v7, v7, v25
100040958: 4fd892f9    	fmul.2d	v25, v23, v24[0]
10004095c: 4e79d631    	fadd.2d	v17, v17, v25
100040960: 4fd89af8    	fmul.2d	v24, v23, v24[1]
100040964: 4e78d652    	fadd.2d	v18, v18, v24
100040968: ad4161b9    	ldp	q25, q24, [x13, #32]
10004096c: 4fd992e3    	fmul.2d	v3, v23, v25[0]
100040970: 4e63d4a3    	fadd.2d	v3, v5, v3
100040974: 4fd99ae5    	fmul.2d	v5, v23, v25[1]
100040978: 4e65d665    	fadd.2d	v5, v19, v5
10004097c: 4fd892f3    	fmul.2d	v19, v23, v24[0]
100040980: 4e73d693    	fadd.2d	v19, v20, v19
100040984: 4fd89af4    	fmul.2d	v20, v23, v24[1]
100040988: 4e74d6d4    	fadd.2d	v20, v22, v20
10004098c: 3ccd03f6    	ldur	q22, [sp, #208]
100040990: ad465db8    	ldp	q24, q23, [x13, #192]
100040994: 4fd892d9    	fmul.2d	v25, v22, v24[0]
100040998: 4e79d4c6    	fadd.2d	v6, v6, v25
10004099c: 4fd89ad8    	fmul.2d	v24, v22, v24[1]
1000409a0: 4e78d4e7    	fadd.2d	v7, v7, v24
1000409a4: 4fd792d8    	fmul.2d	v24, v22, v23[0]
1000409a8: 4e78d631    	fadd.2d	v17, v17, v24
1000409ac: 4fd79ad7    	fmul.2d	v23, v22, v23[1]
1000409b0: 4e77d652    	fadd.2d	v18, v18, v23
1000409b4: ad475db8    	ldp	q24, q23, [x13, #224]
1000409b8: 4fd892d9    	fmul.2d	v25, v22, v24[0]
1000409bc: 4e79d463    	fadd.2d	v3, v3, v25
1000409c0: 4fd89ad8    	fmul.2d	v24, v22, v24[1]
1000409c4: 4e78d4a5    	fadd.2d	v5, v5, v24
1000409c8: 4fd792d8    	fmul.2d	v24, v22, v23[0]
1000409cc: 4e78d673    	fadd.2d	v19, v19, v24
1000409d0: 4fd79ad6    	fmul.2d	v22, v22, v23[1]
1000409d4: 4e76d694    	fadd.2d	v20, v20, v22
1000409d8: 3cce03f6    	ldur	q22, [sp, #224]
1000409dc: ad4c5db8    	ldp	q24, q23, [x13, #384]
1000409e0: 4fd892c0    	fmul.2d	v0, v22, v24[0]
1000409e4: 4e60d4c0    	fadd.2d	v0, v6, v0
1000409e8: 4fd89ac6    	fmul.2d	v6, v22, v24[1]
1000409ec: 4e66d4e6    	fadd.2d	v6, v7, v6
1000409f0: 4fd792c7    	fmul.2d	v7, v22, v23[0]
1000409f4: 4e67d627    	fadd.2d	v7, v17, v7
1000409f8: 4fd79ad1    	fmul.2d	v17, v22, v23[1]
1000409fc: 4e71d651    	fadd.2d	v17, v18, v17
100040a00: ad4d5db2    	ldp	q18, q23, [x13, #416]
100040a04: 4fd292d8    	fmul.2d	v24, v22, v18[0]
100040a08: 4e78d463    	fadd.2d	v3, v3, v24
100040a0c: 4fd29ad2    	fmul.2d	v18, v22, v18[1]
100040a10: 4e72d4a5    	fadd.2d	v5, v5, v18
100040a14: 4fd792d2    	fmul.2d	v18, v22, v23[0]
100040a18: 4e72d672    	fadd.2d	v18, v19, v18
100040a1c: 4fd79ad3    	fmul.2d	v19, v22, v23[1]
100040a20: 4e73d693    	fadd.2d	v19, v20, v19
100040a24: 3ccf03f4    	ldur	q20, [sp, #240]
100040a28: ad5259b7    	ldp	q23, q22, [x13, #576]
100040a2c: 4fd79298    	fmul.2d	v24, v20, v23[0]
100040a30: 4e78d400    	fadd.2d	v0, v0, v24
100040a34: 4fd79a97    	fmul.2d	v23, v20, v23[1]
100040a38: 4e77d4c6    	fadd.2d	v6, v6, v23
100040a3c: 4fd69297    	fmul.2d	v23, v20, v22[0]
100040a40: 4e77d4e7    	fadd.2d	v7, v7, v23
100040a44: 4fd69a96    	fmul.2d	v22, v20, v22[1]
100040a48: 4e76d631    	fadd.2d	v17, v17, v22
100040a4c: ad5359b7    	ldp	q23, q22, [x13, #608]
100040a50: 4fd79298    	fmul.2d	v24, v20, v23[0]
100040a54: 4e78d463    	fadd.2d	v3, v3, v24
100040a58: 4fd79a97    	fmul.2d	v23, v20, v23[1]
100040a5c: 4e77d4a5    	fadd.2d	v5, v5, v23
100040a60: 4fd69297    	fmul.2d	v23, v20, v22[0]
100040a64: 4e77d652    	fadd.2d	v18, v18, v23
100040a68: 4fd69a94    	fmul.2d	v20, v20, v22[1]
100040a6c: 4e74d673    	fadd.2d	v19, v19, v20
100040a70: 3dc043f8    	ldr	q24, [sp, #256]
100040a74: ad5859b4    	ldp	q20, q22, [x13, #768]
100040a78: 4fd49317    	fmul.2d	v23, v24, v20[0]
100040a7c: 4e77d400    	fadd.2d	v0, v0, v23
100040a80: 4fd49b14    	fmul.2d	v20, v24, v20[1]
100040a84: 4e74d4c6    	fadd.2d	v6, v6, v20
100040a88: 4fd69314    	fmul.2d	v20, v24, v22[0]
100040a8c: 4e74d4f4    	fadd.2d	v20, v7, v20
100040a90: 4fd69b07    	fmul.2d	v7, v24, v22[1]
100040a94: 4e67d636    	fadd.2d	v22, v17, v7
100040a98: ad591db1    	ldp	q17, q7, [x13, #800]
100040a9c: 4fd19317    	fmul.2d	v23, v24, v17[0]
100040aa0: 4e77d463    	fadd.2d	v3, v3, v23
100040aa4: 4fd19b11    	fmul.2d	v17, v24, v17[1]
100040aa8: 4e71d4a5    	fadd.2d	v5, v5, v17
100040aac: 4fc79311    	fmul.2d	v17, v24, v7[0]
100040ab0: 4e71d657    	fadd.2d	v23, v18, v17
100040ab4: 4fc79b07    	fmul.2d	v7, v24, v7[1]
100040ab8: 4e67d678    	fadd.2d	v24, v19, v7
100040abc: 3dc047f9    	ldr	q25, [sp, #272]
100040ac0: ad5e4db1    	ldp	q17, q19, [x13, #960]
100040ac4: 4fd19327    	fmul.2d	v7, v25, v17[0]
100040ac8: 4e67d407    	fadd.2d	v7, v0, v7
100040acc: 4fd19b20    	fmul.2d	v0, v25, v17[1]
100040ad0: 4e60d4d2    	fadd.2d	v18, v6, v0
100040ad4: 4fd39320    	fmul.2d	v0, v25, v19[0]
100040ad8: 4e60d691    	fadd.2d	v17, v20, v0
100040adc: 4fd39b20    	fmul.2d	v0, v25, v19[1]
100040ae0: 4e60d6d3    	fadd.2d	v19, v22, v0
100040ae4: ad5f19b4    	ldp	q20, q6, [x13, #992]
100040ae8: 4fd49320    	fmul.2d	v0, v25, v20[0]
100040aec: 4e60d460    	fadd.2d	v0, v3, v0
100040af0: 4fd49b23    	fmul.2d	v3, v25, v20[1]
100040af4: 4e63d4a5    	fadd.2d	v5, v5, v3
100040af8: 4fc69323    	fmul.2d	v3, v25, v6[0]
100040afc: 4e63d6e3    	fadd.2d	v3, v23, v3
100040b00: 4fc69b26    	fmul.2d	v6, v25, v6[1]
100040b04: 4e66d706    	fadd.2d	v6, v24, v6
100040b08: 3cec6ab4    	ldr	q20, [x21, x12]
100040b0c: 91000841    	add	x1, x2, #2
100040b10: d37df021    	lsl	x1, x1, #3
100040b14: 3ce16ab6    	ldr	q22, [x21, x1]
100040b18: 4ed218f7    	uzp1.2d	v23, v7, v18
100040b1c: 6e74de14    	fmul.2d	v20, v16, v20
100040b20: 4e74d6f4    	fadd.2d	v20, v23, v20
100040b24: 4ed31a37    	uzp1.2d	v23, v17, v19
100040b28: 6e76de16    	fmul.2d	v22, v16, v22
100040b2c: 4e76d6f6    	fadd.2d	v22, v23, v22
100040b30: 8b020cc1    	add	x1, x6, x2, lsl #3
100040b34: ad005834    	stp	q20, q22, [x1]
100040b38: 91006041    	add	x1, x2, #24
100040b3c: d37df02c    	lsl	x12, x1, #3
100040b40: 3cec6ab4    	ldr	q20, [x21, x12]
100040b44: 9100684c    	add	x12, x2, #26
100040b48: d37df18c    	lsl	x12, x12, #3
100040b4c: 3cec6ab6    	ldr	q22, [x21, x12]
100040b50: 4ed258e7    	uzp2.2d	v7, v7, v18
100040b54: 6e74de12    	fmul.2d	v18, v16, v20
100040b58: 4e72d4e7    	fadd.2d	v7, v7, v18
100040b5c: 4ed35a31    	uzp2.2d	v17, v17, v19
100040b60: 6e76de12    	fmul.2d	v18, v16, v22
100040b64: 4e72d631    	fadd.2d	v17, v17, v18
100040b68: 8b010cc1    	add	x1, x6, x1, lsl #3
100040b6c: ad004427    	stp	q7, q17, [x1]
100040b70: 91001041    	add	x1, x2, #4
100040b74: d37df02c    	lsl	x12, x1, #3
100040b78: 3cec6aa7    	ldr	q7, [x21, x12]
100040b7c: 9100184c    	add	x12, x2, #6
100040b80: d37df18c    	lsl	x12, x12, #3
100040b84: 3cec6ab1    	ldr	q17, [x21, x12]
100040b88: 4ec51812    	uzp1.2d	v18, v0, v5
100040b8c: 6e67de07    	fmul.2d	v7, v16, v7
100040b90: 4e67d647    	fadd.2d	v7, v18, v7
100040b94: 4ec61872    	uzp1.2d	v18, v3, v6
100040b98: 6e71de11    	fmul.2d	v17, v16, v17
100040b9c: 4e71d651    	fadd.2d	v17, v18, v17
100040ba0: 8b010cc1    	add	x1, x6, x1, lsl #3
100040ba4: ad004427    	stp	q7, q17, [x1]
100040ba8: 91007041    	add	x1, x2, #28
100040bac: d37df02c    	lsl	x12, x1, #3
100040bb0: 3cec6aa7    	ldr	q7, [x21, x12]
100040bb4: 9100784c    	add	x12, x2, #30
100040bb8: d37df18c    	lsl	x12, x12, #3
100040bbc: 3cec6ab1    	ldr	q17, [x21, x12]
100040bc0: 4ec55800    	uzp2.2d	v0, v0, v5
100040bc4: 6e67de05    	fmul.2d	v5, v16, v7
100040bc8: 4e65d400    	fadd.2d	v0, v0, v5
100040bcc: 4ec65863    	uzp2.2d	v3, v3, v6
100040bd0: 6e71de05    	fmul.2d	v5, v16, v17
100040bd4: 4e65d463    	fadd.2d	v3, v3, v5
100040bd8: 8b010cc1    	add	x1, x6, x1, lsl #3
100040bdc: ad000c20    	stp	q0, q3, [x1]
100040be0: 91002042    	add	x2, x2, #8
100040be4: f100605f    	cmp	x2, #24
100040be8: 54ffcd23    	b.lo	0x10004058c <_mech_compact_borrowed_f64_packet_v1+0x48c>
100040bec: d10004e7    	sub	x7, x7, #1
100040bf0: 91058318    	add	x24, x24, #352
100040bf4: 910600c6    	add	x6, x6, #384
100040bf8: 910602b5    	add	x21, x21, #384
100040bfc: b5ffb9e7    	cbnz	x7, 0x100040338 <_mech_compact_borrowed_f64_packet_v1+0x238>
100040c00: aa1903e2    	mov	x2, x25
100040c04: f9000040    	str	x0, [x2]
100040c08: d2803003    	mov	x3, #384
100040c0c: f9000443    	str	x3, [x2, #8]
100040c10: f9000843    	str	x3, [x2, #16]
100040c14: d2800205    	mov	x5, #16
100040c18: f9000c45    	str	x5, [x2, #24]
100040c1c: d2800306    	mov	x6, #24
100040c20: f9001046    	str	x6, [x2, #32]
100040c24: aa0f03e1    	mov	x1, x15
100040c28: f9001441    	str	x1, [x2, #40]
100040c2c: d2800001    	mov	x1, #0
100040c30: aa0103e0    	mov	x0, x1
100040c34: 910483ff    	add	sp, sp, #288
100040c38: 6cc12be9    	ldp	d9, d10, [sp], #16
100040c3c: 6cc133eb    	ldp	d11, d12, [sp], #16
100040c40: fc4107ed    	ldr	d13, [sp], #16
100040c44: a8c153f3    	ldp	x19, x20, [sp], #16
100040c48: a8c15bf5    	ldp	x21, x22, [sp], #16
100040c4c: a8c163f7    	ldp	x23, x24, [sp], #16
100040c50: a8c16bf9    	ldp	x25, x26, [sp], #16
100040c54: f84107fb    	ldr	x27, [sp], #16
100040c58: a8c17bfd    	ldp	x29, x30, [sp], #16
100040c5c: d65f0fff    	retab
100040c60: 97ffef48    	bl	0x10003c980 <_mech_compact_generic_borrowed_product>
100040c64: 910483ff    	add	sp, sp, #288
100040c68: 6cc12be9    	ldp	d9, d10, [sp], #16
100040c6c: 6cc133eb    	ldp	d11, d12, [sp], #16
100040c70: fc4107ed    	ldr	d13, [sp], #16
100040c74: a8c153f3    	ldp	x19, x20, [sp], #16
100040c78: a8c15bf5    	ldp	x21, x22, [sp], #16
100040c7c: a8c163f7    	ldp	x23, x24, [sp], #16
100040c80: a8c16bf9    	ldp	x25, x26, [sp], #16
100040c84: f84107fb    	ldr	x27, [sp], #16
100040c88: a8c17bfd    	ldp	x29, x30, [sp], #16
100040c8c: d65f0fff    	retab
100040c90: aa1a03e0    	mov	x0, x26
100040c94: aa1b03e1    	mov	x1, x27
100040c98: aa1903e2    	mov	x2, x25
100040c9c: 17fffff1    	b	0x100040c60 <_mech_compact_borrowed_f64_packet_v1+0xb60>
100040ca0: 4e7dd45d    	fadd.2d	v29, v2, v29
100040ca4: 4e7cd45c    	fadd.2d	v28, v2, v28
100040ca8: 4e7bd45b    	fadd.2d	v27, v2, v27
100040cac: 4e7ad45a    	fadd.2d	v26, v2, v26
100040cb0: 4e79d459    	fadd.2d	v25, v2, v25
100040cb4: 4e78d458    	fadd.2d	v24, v2, v24
100040cb8: 4e77d457    	fadd.2d	v23, v2, v23
100040cbc: 4e67d447    	fadd.2d	v7, v2, v7
100040cc0: 4e60d440    	fadd.2d	v0, v2, v0
100040cc4: 4e66d446    	fadd.2d	v6, v2, v6
100040cc8: 4e63d443    	fadd.2d	v3, v2, v3
100040ccc: 4e65d445    	fadd.2d	v5, v2, v5
100040cd0: 4e76d456    	fadd.2d	v22, v2, v22
100040cd4: 4e75d455    	fadd.2d	v21, v2, v21
100040cd8: 4e74d454    	fadd.2d	v20, v2, v20
100040cdc: 4e72d452    	fadd.2d	v18, v2, v18
100040ce0: 4e71d451    	fadd.2d	v17, v2, v17
100040ce4: 4e73d453    	fadd.2d	v19, v2, v19
100040ce8: 17fffdcf    	b	0x100040424 <_mech_compact_borrowed_f64_packet_v1+0x324>
100040cec: 4e72d452    	fadd.2d	v18, v2, v18
100040cf0: 4e74d454    	fadd.2d	v20, v2, v20
100040cf4: 4e76d456    	fadd.2d	v22, v2, v22
100040cf8: 4e78d458    	fadd.2d	v24, v2, v24
100040cfc: 4e7bd45b    	fadd.2d	v27, v2, v27
100040d00: 4e7dd45d    	fadd.2d	v29, v2, v29
100040d04: 4e7fd45f    	fadd.2d	v31, v2, v31
100040d08: 4e60d440    	fadd.2d	v0, v2, v0
100040d0c: 17fffe38    	b	0x1000405ec <_mech_compact_borrowed_f64_packet_v1+0x4ec>
100040d10: aa1903e2    	mov	x2, x25
100040d14: aa1a03e0    	mov	x0, x26
100040d18: aa1b03e1    	mov	x1, x27
100040d1c: 17ffffd1    	b	0x100040c60 <_mech_compact_borrowed_f64_packet_v1+0xb60>
100040d20: 00000010    	udf	#16
100040d24: 00000000    	udf	#0
100040d28: 00000016    	udf	#22
100040d2c: 00000000    	udf	#0
100040d30: 00000016    	udf	#22
100040d34: 00000000    	udf	#0
100040d38: 00000012    	udf	#18
100040d3c: 00000000    	udf	#0
100040d40: 00000012    	udf	#18
100040d44: 00000000    	udf	#0
100040d48: 00000018    	udf	#24
100040d4c: 00000000    	udf	#0
100040d50: 00000010    	udf	#16
100040d54: 00000000    	udf	#0
100040d58: 00000018    	udf	#24
100040d5c: 00000000    	udf	#0
