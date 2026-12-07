
/private/tmp/mech-polybench-margin/paired-stencil/entry/seidel-2d/original/worker:	file format mach-o arm64

Disassembly of section __TEXT,__text:

0000000100039580 <_mech_compact_numeric_5>:
100039580: d503237f    	pacibsp
100039584: a9bf7bfd    	stp	x29, x30, [sp, #-16]!
100039588: 910003fd    	mov	x29, sp
10003958c: a9bf6bf5    	stp	x21, x26, [sp, #-16]!
100039590: a9bf53f3    	stp	x19, x20, [sp, #-16]!
100039594: d10183ff    	sub	sp, sp, #96
100039598: f9402420    	ldr	x0, [x1, #72]
10003959c: f9402820    	ldr	x0, [x1, #80]
1000395a0: f9402033    	ldr	x19, [x1, #64]
1000395a4: f940002a    	ldr	x10, [x1]
1000395a8: f9400425    	ldr	x5, [x1, #8]
1000395ac: f9400826    	ldr	x6, [x1, #16]
1000395b0: f9400c35    	ldr	x21, [x1, #24]
1000395b4: f9401020    	ldr	x0, [x1, #32]
1000395b8: f9401423    	ldr	x3, [x1, #40]
1000395bc: f9401824    	ldr	x4, [x1, #48]
1000395c0: f9401c2d    	ldr	x13, [x1, #56]
1000395c4: f10001bf    	cmp	x13, #0
1000395c8: 54000080    	b.eq	0x1000395d8 <_mech_compact_numeric_5+0x58>
1000395cc: f10005bf    	cmp	x13, #1
1000395d0: 540038a1    	b.ne	0x100039ce4 <_mech_compact_numeric_5+0x764>
1000395d4: 140001bd    	b	0x100039cc8 <_mech_compact_numeric_5+0x748>
1000395d8: f100015f    	cmp	x10, #0
1000395dc: 54003760    	b.eq	0x100039cc8 <_mech_compact_numeric_5+0x748>
1000395e0: eb1300bf    	cmp	x5, x19
1000395e4: 54003682    	b.hs	0x100039cb4 <_mech_compact_numeric_5+0x734>
1000395e8: eb1300df    	cmp	x6, x19
1000395ec: 540035e2    	b.hs	0x100039ca8 <_mech_compact_numeric_5+0x728>
1000395f0: eb1300df    	cmp	x6, x19
1000395f4: 54003802    	b.hs	0x100039cf4 <_mech_compact_numeric_5+0x774>
1000395f8: f10008bf    	cmp	x5, #2
1000395fc: 9a9f37e8    	cset	x8, hs
100039600: eb0300bf    	cmp	x5, x3
100039604: 9a9f87e9    	cset	x9, ls
100039608: 0a090109    	and	w9, w8, w9
10003960c: cb05006b    	sub	x11, x3, x5
100039610: f100017f    	cmp	x11, #0
100039614: 9a9f07eb    	cset	x11, ne
100039618: 0a0b012b    	and	w11, w9, w11
10003961c: f10008df    	cmp	x6, #2
100039620: 9a9f37ec    	cset	x12, hs
100039624: eb0400df    	cmp	x6, x4
100039628: 9a9f87ed    	cset	x13, ls
10003962c: 0a0d018c    	and	w12, w12, w13
100039630: cb06008d    	sub	x13, x4, x6
100039634: f10001bf    	cmp	x13, #0
100039638: 9a9f07ed    	cset	x13, ne
10003963c: 0a0d018d    	and	w13, w12, w13
100039640: d100066e    	sub	x14, x19, #1
100039644: f10009df    	cmp	x14, #2
100039648: 9a9f37ef    	cset	x15, hs
10003964c: eb0401df    	cmp	x14, x4
100039650: 9a9f87e0    	cset	x0, ls
100039654: 0a0001ef    	and	w15, w15, w0
100039658: cb0e0080    	sub	x0, x4, x14
10003965c: f100001f    	cmp	x0, #0
100039660: 9a9f07e0    	cset	x0, ne
100039664: 0a0001e0    	and	w0, w15, w0
100039668: 0a0001a0    	and	w0, w13, w0
10003966c: 0a000160    	and	w0, w11, w0
100039670: 53001c00    	uxtb	w0, w0
100039674: b5001280    	cbnz	x0, 0x1000398c4 <_mech_compact_numeric_5+0x344>
100039678: 1400019f    	b	0x100039cf4 <_mech_compact_numeric_5+0x774>
10003967c: f10000bf    	cmp	x5, #0
100039680: 54003520    	b.eq	0x100039d24 <_mech_compact_numeric_5+0x7a4>
100039684: f10000df    	cmp	x6, #0
100039688: 54003560    	b.eq	0x100039d34 <_mech_compact_numeric_5+0x7b4>
10003968c: d10008a0    	sub	x0, x5, #2
100039690: eb03001f    	cmp	x0, x3
100039694: 9a9f27e0    	cset	x0, lo
100039698: d10008c1    	sub	x1, x6, #2
10003969c: eb04003f    	cmp	x1, x4
1000396a0: 9a9f27eb    	cset	x11, lo
1000396a4: 0a0b0001    	and	w1, w0, w11
1000396a8: 53001c21    	uxtb	w1, w1
1000396ac: b40034c1    	cbz	x1, 0x100039d44 <_mech_compact_numeric_5+0x7c4>
1000396b0: d10008a9    	sub	x9, x5, #2
1000396b4: d10008c1    	sub	x1, x6, #2
1000396b8: 9b040521    	madd	x1, x9, x4, x1
1000396bc: f8617aa7    	ldr	x7, [x21, x1, lsl #3]
1000396c0: d10004c1    	sub	x1, x6, #1
1000396c4: eb04003f    	cmp	x1, x4
1000396c8: 9a9f27ec    	cset	x12, lo
1000396cc: 0a0c0001    	and	w1, w0, w12
1000396d0: 53001c21    	uxtb	w1, w1
1000396d4: b4003421    	cbz	x1, 0x100039d58 <_mech_compact_numeric_5+0x7d8>
1000396d8: d10004c1    	sub	x1, x6, #1
1000396dc: 9b040521    	madd	x1, x9, x4, x1
1000396e0: f8617aa8    	ldr	x8, [x21, x1, lsl #3]
1000396e4: eb0400df    	cmp	x6, x4
1000396e8: 9a9f27ed    	cset	x13, lo
1000396ec: 0a0d0000    	and	w0, w0, w13
1000396f0: 53001c00    	uxtb	w0, w0
1000396f4: b40033c0    	cbz	x0, 0x100039d6c <_mech_compact_numeric_5+0x7ec>
1000396f8: 9b041920    	madd	x0, x9, x4, x6
1000396fc: f8607aa9    	ldr	x9, [x21, x0, lsl #3]
100039700: d10004ae    	sub	x14, x5, #1
100039704: eb0301df    	cmp	x14, x3
100039708: 9a9f27e0    	cset	x0, lo
10003970c: 0a0b000e    	and	w14, w0, w11
100039710: 53001dce    	uxtb	w14, w14
100039714: b400336e    	cbz	x14, 0x100039d80 <_mech_compact_numeric_5+0x800>
100039718: d10004b4    	sub	x20, x5, #1
10003971c: d10008ce    	sub	x14, x6, #2
100039720: 9b043a8e    	madd	x14, x20, x4, x14
100039724: f86e7aae    	ldr	x14, [x21, x14, lsl #3]
100039728: 0a0c000f    	and	w15, w0, w12
10003972c: 53001def    	uxtb	w15, w15
100039730: b400332f    	cbz	x15, 0x100039d94 <_mech_compact_numeric_5+0x814>
100039734: d10004c1    	sub	x1, x6, #1
100039738: 9b040681    	madd	x1, x20, x4, x1
10003973c: f8617aaf    	ldr	x15, [x21, x1, lsl #3]
100039740: 0a0d0000    	and	w0, w0, w13
100039744: 53001c00    	uxtb	w0, w0
100039748: b4003300    	cbz	x0, 0x100039da8 <_mech_compact_numeric_5+0x828>
10003974c: 9b041a80    	madd	x0, x20, x4, x6
100039750: f8607aba    	ldr	x26, [x21, x0, lsl #3]
100039754: eb0300bf    	cmp	x5, x3
100039758: 9a9f27f4    	cset	x20, lo
10003975c: 0a0b0280    	and	w0, w20, w11
100039760: 53001c00    	uxtb	w0, w0
100039764: b40032c0    	cbz	x0, 0x100039dbc <_mech_compact_numeric_5+0x83c>
100039768: d10008c0    	sub	x0, x6, #2
10003976c: 9b0400a0    	madd	x0, x5, x4, x0
100039770: f8607aa0    	ldr	x0, [x21, x0, lsl #3]
100039774: 0a0c0281    	and	w1, w20, w12
100039778: 53001c21    	uxtb	w1, w1
10003977c: b40032a1    	cbz	x1, 0x100039dd0 <_mech_compact_numeric_5+0x850>
100039780: d10004c1    	sub	x1, x6, #1
100039784: 9b0404a1    	madd	x1, x5, x4, x1
100039788: f8617aab    	ldr	x11, [x21, x1, lsl #3]
10003978c: 0a0d0281    	and	w1, w20, w13
100039790: 53001c21    	uxtb	w1, w1
100039794: b4003281    	cbz	x1, 0x100039de4 <_mech_compact_numeric_5+0x864>
100039798: 9b0418a1    	madd	x1, x5, x4, x6
10003979c: f8617aac    	ldr	x12, [x21, x1, lsl #3]
1000397a0: 9e6700e0    	fmov	d0, x7
1000397a4: 9e670101    	fmov	d1, x8
1000397a8: 1e612800    	fadd	d0, d0, d1
1000397ac: 9e670121    	fmov	d1, x9
1000397b0: 1e612800    	fadd	d0, d0, d1
1000397b4: 9e6701c1    	fmov	d1, x14
1000397b8: 1e612800    	fadd	d0, d0, d1
1000397bc: 9e6701e1    	fmov	d1, x15
1000397c0: 1e612800    	fadd	d0, d0, d1
1000397c4: 9e670341    	fmov	d1, x26
1000397c8: 1e612800    	fadd	d0, d0, d1
1000397cc: 9e670001    	fmov	d1, x0
1000397d0: 1e612800    	fadd	d0, d0, d1
1000397d4: 9e670161    	fmov	d1, x11
1000397d8: 1e612800    	fadd	d0, d0, d1
1000397dc: 9e670181    	fmov	d1, x12
1000397e0: 1e612800    	fadd	d0, d0, d1
1000397e4: d2e80440    	mov	x0, #4621256167635550208
1000397e8: 9e670001    	fmov	d1, x0
1000397ec: 1e611800    	fdiv	d0, d0, d1
1000397f0: 4e083c00    	mov.d	x0, v0[0]
1000397f4: 1400002a    	b	0x10003989c <_mech_compact_numeric_5+0x31c>
1000397f8: d10004a0    	sub	x0, x5, #1
1000397fc: d10004c1    	sub	x1, x6, #1
100039800: 9b040408    	madd	x8, x0, x4, x1
100039804: 8b080eab    	add	x11, x21, x8, lsl #3
100039808: cb040d60    	sub	x0, x11, x4, lsl #3
10003980c: f85f800c    	ldur	x12, [x0, #-8]
100039810: f940000d    	ldr	x13, [x0]
100039814: f9400400    	ldr	x0, [x0, #8]
100039818: 928000e1    	mov	x1, #-8
10003981c: 8b0102a1    	add	x1, x21, x1
100039820: f868782e    	ldr	x14, [x1, x8, lsl #3]
100039824: f8687aa7    	ldr	x7, [x21, x8, lsl #3]
100039828: 910022a1    	add	x1, x21, #8
10003982c: f8687828    	ldr	x8, [x1, x8, lsl #3]
100039830: 928000e1    	mov	x1, #-8
100039834: 8b010161    	add	x1, x11, x1
100039838: f864782f    	ldr	x15, [x1, x4, lsl #3]
10003983c: f8647969    	ldr	x9, [x11, x4, lsl #3]
100039840: 91002161    	add	x1, x11, #8
100039844: f864782b    	ldr	x11, [x1, x4, lsl #3]
100039848: 9e670180    	fmov	d0, x12
10003984c: 9e6701a1    	fmov	d1, x13
100039850: 1e612800    	fadd	d0, d0, d1
100039854: 9e670001    	fmov	d1, x0
100039858: 1e612800    	fadd	d0, d0, d1
10003985c: 9e6701c1    	fmov	d1, x14
100039860: 1e612800    	fadd	d0, d0, d1
100039864: 9e6700e1    	fmov	d1, x7
100039868: 1e612800    	fadd	d0, d0, d1
10003986c: 9e670101    	fmov	d1, x8
100039870: 1e612800    	fadd	d0, d0, d1
100039874: 9e6701e1    	fmov	d1, x15
100039878: 1e612800    	fadd	d0, d0, d1
10003987c: 9e670121    	fmov	d1, x9
100039880: 1e612800    	fadd	d0, d0, d1
100039884: 9e670161    	fmov	d1, x11
100039888: 1e612800    	fadd	d0, d0, d1
10003988c: d2e80440    	mov	x0, #4621256167635550208
100039890: 9e670001    	fmov	d1, x0
100039894: 1e611800    	fdiv	d0, d0, d1
100039898: 4e083c00    	mov.d	x0, v0[0]
10003989c: d10004a1    	sub	x1, x5, #1
1000398a0: d10004c7    	sub	x7, x6, #1
1000398a4: eb03003f    	cmp	x1, x3
1000398a8: fa4430e2    	ccmp	x7, x4, #2, lo
1000398ac: 54002a62    	b.hs	0x100039df8 <_mech_compact_numeric_5+0x878>
1000398b0: d10004a7    	sub	x7, x5, #1
1000398b4: d10004c8    	sub	x8, x6, #1
1000398b8: 9b0420e7    	madd	x7, x7, x4, x8
1000398bc: f8277aa0    	str	x0, [x21, x7, lsl #3]
1000398c0: 140000f4    	b	0x100039c90 <_mech_compact_numeric_5+0x710>
1000398c4: 910004ac    	add	x12, x5, #1
1000398c8: d280004b    	mov	x11, #2
1000398cc: cb0c006d    	sub	x13, x3, x12
1000398d0: d280000e    	mov	x14, #0
1000398d4: cb060269    	sub	x9, x19, x6
1000398d8: eb13019f    	cmp	x12, x19
1000398dc: fa4b3180    	ccmp	x12, x11, #0, lo
1000398e0: fa432182    	ccmp	x12, x3, #2, hs
1000398e4: fa4e91a4    	ccmp	x13, x14, #4, ls
1000398e8: fa4b10c0    	ccmp	x6, x11, #0, ne
1000398ec: fa4b0120    	ccmp	x9, x11, #0, eq
1000398f0: 540009c8    	b.hi	0x100039a28 <_mech_compact_numeric_5+0x4a8>
1000398f4: d10004a0    	sub	x0, x5, #1
1000398f8: d10004c1    	sub	x1, x6, #1
1000398fc: 9b040400    	madd	x0, x0, x4, x1
100039900: 8b000ea6    	add	x6, x21, x0, lsl #3
100039904: cb040cc7    	sub	x7, x6, x4, lsl #3
100039908: fc5f80e4    	ldur	d4, [x7, #-8]
10003990c: fd4000e2    	ldr	d2, [x7]
100039910: 928000ee    	mov	x14, #-8
100039914: 8b0e02a1    	add	x1, x21, x14
100039918: fc607821    	ldr	d1, [x1, x0, lsl #3]
10003991c: fc607aa0    	ldr	d0, [x21, x0, lsl #3]
100039920: 8b040cc8    	add	x8, x6, x4, lsl #3
100039924: 928000ee    	mov	x14, #-8
100039928: 8b0e00c0    	add	x0, x6, x14
10003992c: fc647806    	ldr	d6, [x0, x4, lsl #3]
100039930: fc6478c3    	ldr	d3, [x6, x4, lsl #3]
100039934: d341fd20    	lsr	x0, x9, #1
100039938: d2e80441    	mov	x1, #4621256167635550208
10003993c: 9e670030    	fmov	d16, x1
100039940: b50000c0    	cbnz	x0, 0x100039958 <_mech_compact_numeric_5+0x3d8>
100039944: 4ea41c85    	mov.16b	v5, v4
100039948: 4ea61cd1    	mov.16b	v17, v6
10003994c: 4ea21c53    	mov.16b	v19, v2
100039950: 4ea31c79    	mov.16b	v25, v3
100039954: 14000026    	b	0x1000399ec <_mech_compact_numeric_5+0x46c>
100039958: fd4004e5    	ldr	d5, [x7, #8]
10003995c: fd4004d4    	ldr	d20, [x6, #8]
100039960: fd400511    	ldr	d17, [x8, #8]
100039964: 1e622893    	fadd	d19, d4, d2
100039968: 1e652a73    	fadd	d19, d19, d5
10003996c: 1e612a73    	fadd	d19, d19, d1
100039970: 1e602a73    	fadd	d19, d19, d0
100039974: 1e742a73    	fadd	d19, d19, d20
100039978: 1e662a73    	fadd	d19, d19, d6
10003997c: 1e632a73    	fadd	d19, d19, d3
100039980: 1e712a73    	fadd	d19, d19, d17
100039984: 1e701a75    	fdiv	d21, d19, d16
100039988: fd0000d5    	str	d21, [x6]
10003998c: fd4008f3    	ldr	d19, [x7, #16]
100039990: fd4008c0    	ldr	d0, [x6, #16]
100039994: fd400919    	ldr	d25, [x8, #16]
100039998: 1e652856    	fadd	d22, d2, d5
10003999c: 1e732ad6    	fadd	d22, d22, d19
1000399a0: 1e752ad5    	fadd	d21, d22, d21
1000399a4: 1e742ab4    	fadd	d20, d21, d20
1000399a8: 1e602a94    	fadd	d20, d20, d0
1000399ac: 1e632a94    	fadd	d20, d20, d3
1000399b0: 1e712a94    	fadd	d20, d20, d17
1000399b4: 1e792a94    	fadd	d20, d20, d25
1000399b8: 1e701a81    	fdiv	d1, d20, d16
1000399bc: fd0004c1    	str	d1, [x6, #8]
1000399c0: d1000400    	sub	x0, x0, #1
1000399c4: 910040e7    	add	x7, x7, #16
1000399c8: 910040c6    	add	x6, x6, #16
1000399cc: 91004108    	add	x8, x8, #16
1000399d0: b40000c0    	cbz	x0, 0x1000399e8 <_mech_compact_numeric_5+0x468>
1000399d4: 4eb31e62    	mov.16b	v2, v19
1000399d8: 4eb91f23    	mov.16b	v3, v25
1000399dc: 4ea51ca4    	mov.16b	v4, v5
1000399e0: 4eb11e26    	mov.16b	v6, v17
1000399e4: 17ffffdd    	b	0x100039958 <_mech_compact_numeric_5+0x3d8>
1000399e8: 360001c9    	tbz	w9, #0, 0x100039a20 <_mech_compact_numeric_5+0x4a0>
1000399ec: fd4004fc    	ldr	d28, [x7, #8]
1000399f0: fd4004db    	ldr	d27, [x6, #8]
1000399f4: fd40051a    	ldr	d26, [x8, #8]
1000399f8: 1e7328bd    	fadd	d29, d5, d19
1000399fc: 1e7c2bbc    	fadd	d28, d29, d28
100039a00: 1e612b9c    	fadd	d28, d28, d1
100039a04: 1e602b9c    	fadd	d28, d28, d0
100039a08: 1e7b2b9b    	fadd	d27, d28, d27
100039a0c: 1e712b7b    	fadd	d27, d27, d17
100039a10: 1e792b7b    	fadd	d27, d27, d25
100039a14: 1e7a2b7a    	fadd	d26, d27, d26
100039a18: 1e701b5a    	fdiv	d26, d26, d16
100039a1c: fd0000da    	str	d26, [x6]
100039a20: d1000666    	sub	x6, x19, #1
100039a24: 1400009b    	b	0x100039c90 <_mech_compact_numeric_5+0x710>
100039a28: d10004a0    	sub	x0, x5, #1
100039a2c: d10004c1    	sub	x1, x6, #1
100039a30: 9b040408    	madd	x8, x0, x4, x1
100039a34: 8b080ea7    	add	x7, x21, x8, lsl #3
100039a38: cb040ceb    	sub	x11, x7, x4, lsl #3
100039a3c: fc5f817d    	ldur	d29, [x11, #-8]
100039a40: fd400163    	ldr	d3, [x11]
100039a44: 928000e0    	mov	x0, #-8
100039a48: 8b0002a0    	add	x0, x21, x0
100039a4c: fc687800    	ldr	d0, [x0, x8, lsl #3]
100039a50: fc687aa1    	ldr	d1, [x21, x8, lsl #3]
100039a54: 8b040ce6    	add	x6, x7, x4, lsl #3
100039a58: 928000e0    	mov	x0, #-8
100039a5c: 8b0000e0    	add	x0, x7, x0
100039a60: fc647802    	ldr	d2, [x0, x4, lsl #3]
100039a64: fc6478e4    	ldr	d4, [x7, x4, lsl #3]
100039a68: fd40057f    	ldr	d31, [x11, #8]
100039a6c: 910022a0    	add	x0, x21, #8
100039a70: fc687805    	ldr	d5, [x0, x8, lsl #3]
100039a74: 910020e0    	add	x0, x7, #8
100039a78: fc64781e    	ldr	d30, [x0, x4, lsl #3]
100039a7c: 1e632bbd    	fadd	d29, d29, d3
100039a80: 1e7f2bbd    	fadd	d29, d29, d31
100039a84: 1e602bbd    	fadd	d29, d29, d0
100039a88: 1e612bbd    	fadd	d29, d29, d1
100039a8c: 1e652bbd    	fadd	d29, d29, d5
100039a90: 1e622bbd    	fadd	d29, d29, d2
100039a94: 1e642bbd    	fadd	d29, d29, d4
100039a98: 1e7e2ba0    	fadd	d0, d29, d30
100039a9c: d2e80440    	mov	x0, #4621256167635550208
100039aa0: 9e67001d    	fmov	d29, x0
100039aa4: 1e7d1806    	fdiv	d6, d0, d29
100039aa8: fc287aa6    	str	d6, [x21, x8, lsl #3]
100039aac: fd400962    	ldr	d2, [x11, #16]
100039ab0: 910042a0    	add	x0, x21, #16
100039ab4: fc687801    	ldr	d1, [x0, x8, lsl #3]
100039ab8: 910040e0    	add	x0, x7, #16
100039abc: fc647800    	ldr	d0, [x0, x4, lsl #3]
100039ac0: 1e7f2863    	fadd	d3, d3, d31
100039ac4: 1e622863    	fadd	d3, d3, d2
100039ac8: 1e662863    	fadd	d3, d3, d6
100039acc: 1e652863    	fadd	d3, d3, d5
100039ad0: 1e612863    	fadd	d3, d3, d1
100039ad4: 1e642863    	fadd	d3, d3, d4
100039ad8: 1e7e2863    	fadd	d3, d3, d30
100039adc: 1e602863    	fadd	d3, d3, d0
100039ae0: 1e7d1863    	fdiv	d3, d3, d29
100039ae4: 910022a0    	add	x0, x21, #8
100039ae8: fc287803    	str	d3, [x0, x8, lsl #3]
100039aec: 928000e0    	mov	x0, #-8
100039af0: 8b0002a0    	add	x0, x21, x0
100039af4: fc687807    	ldr	d7, [x0, x8, lsl #3]
100039af8: fc687aa5    	ldr	d5, [x21, x8, lsl #3]
100039afc: 928000e0    	mov	x0, #-8
100039b00: 8b0000e0    	add	x0, x7, x0
100039b04: fc647810    	ldr	d16, [x0, x4, lsl #3]
100039b08: fc6478e6    	ldr	d6, [x7, x4, lsl #3]
100039b0c: 8b040cc8    	add	x8, x6, x4, lsl #3
100039b10: 928000e0    	mov	x0, #-8
100039b14: 8b0000c0    	add	x0, x6, x0
100039b18: fc647812    	ldr	d18, [x0, x4, lsl #3]
100039b1c: fc6478d1    	ldr	d17, [x6, x4, lsl #3]
100039b20: d1000929    	sub	x9, x9, #2
100039b24: 9100416b    	add	x11, x11, #16
100039b28: 910040ec    	add	x12, x7, #16
100039b2c: 910040cd    	add	x13, x6, #16
100039b30: 1e6043e4    	fmov	d4, d31
100039b34: 6e1804e4    	mov.d	v4[1], v7[0]
100039b38: 1e604042    	fmov	d2, d2
100039b3c: 6e1804a2    	mov.d	v2[1], v5[0]
100039b40: 1e604063    	fmov	d3, d3
100039b44: 6e180603    	mov.d	v3[1], v16[0]
100039b48: 1e604021    	fmov	d1, d1
100039b4c: 6e1804c1    	mov.d	v1[1], v6[0]
100039b50: 1e6043c5    	fmov	d5, d30
100039b54: 6e180645    	mov.d	v5[1], v18[0]
100039b58: 1e604000    	fmov	d0, d0
100039b5c: 6e180620    	mov.d	v0[1], v17[0]
100039b60: 4e0807bf    	dup.2d	v31, v29[0]
100039b64: fd400573    	ldr	d19, [x11, #8]
100039b68: fd4004f2    	ldr	d18, [x7, #8]
100039b6c: fd400591    	ldr	d17, [x12, #8]
100039b70: fd4004d0    	ldr	d16, [x6, #8]
100039b74: fd4005a7    	ldr	d7, [x13, #8]
100039b78: fd400506    	ldr	d6, [x8, #8]
100039b7c: 4e62d494    	fadd.2d	v20, v4, v2
100039b80: 1e604264    	fmov	d4, d19
100039b84: 6e180644    	mov.d	v4[1], v18[0]
100039b88: 4e64d692    	fadd.2d	v18, v20, v4
100039b8c: 4e63d643    	fadd.2d	v3, v18, v3
100039b90: 4e61d463    	fadd.2d	v3, v3, v1
100039b94: 1e604221    	fmov	d1, d17
100039b98: 6e180601    	mov.d	v1[1], v16[0]
100039b9c: 4e61d463    	fadd.2d	v3, v3, v1
100039ba0: 4e65d463    	fadd.2d	v3, v3, v5
100039ba4: 4e60d463    	fadd.2d	v3, v3, v0
100039ba8: 1e6040e5    	fmov	d5, d7
100039bac: 6e1804c5    	mov.d	v5[1], v6[0]
100039bb0: 4e65d463    	fadd.2d	v3, v3, v5
100039bb4: 6e7ffc63    	fdiv.2d	v3, v3, v31
100039bb8: fd000183    	str	d3, [x12]
100039bbc: 5e180470    	mov	d16, v3[1]
100039bc0: fd0000d0    	str	d16, [x6]
100039bc4: d1000529    	sub	x9, x9, #1
100039bc8: 9100216b    	add	x11, x11, #8
100039bcc: 9100218c    	add	x12, x12, #8
100039bd0: 910021ad    	add	x13, x13, #8
100039bd4: 910020e0    	add	x0, x7, #8
100039bd8: 910020c1    	add	x1, x6, #8
100039bdc: 9100210e    	add	x14, x8, #8
100039be0: b4000169    	cbz	x9, 0x100039c0c <_mech_compact_numeric_5+0x68c>
100039be4: aa0103e6    	mov	x6, x1
100039be8: aa0003e7    	mov	x7, x0
100039bec: aa0e03e8    	mov	x8, x14
100039bf0: 4ea21c46    	mov.16b	v6, v2
100039bf4: 4ea41c82    	mov.16b	v2, v4
100039bf8: 4ea61cc4    	mov.16b	v4, v6
100039bfc: 4ea01c06    	mov.16b	v6, v0
100039c00: 4ea51ca0    	mov.16b	v0, v5
100039c04: 4ea61cc5    	mov.16b	v5, v6
100039c08: 17ffffd7    	b	0x100039b64 <_mech_compact_numeric_5+0x5e4>
100039c0c: fd4008e7    	ldr	d7, [x7, #16]
100039c10: fd4008c6    	ldr	d6, [x6, #16]
100039c14: fd400903    	ldr	d3, [x8, #16]
100039c18: 5e180451    	mov	d17, v2[1]
100039c1c: 5e180482    	mov	d2, v4[1]
100039c20: 1e622a24    	fadd	d4, d17, d2
100039c24: 1e672884    	fadd	d4, d4, d7
100039c28: 1e702884    	fadd	d4, d4, d16
100039c2c: 5e180421    	mov	d1, v1[1]
100039c30: 1e612881    	fadd	d1, d4, d1
100039c34: 1e662821    	fadd	d1, d1, d6
100039c38: 5e180400    	mov	d0, v0[1]
100039c3c: 1e602821    	fadd	d1, d1, d0
100039c40: 5e1804a0    	mov	d0, v5[1]
100039c44: 1e602821    	fadd	d1, d1, d0
100039c48: 1e632821    	fadd	d1, d1, d3
100039c4c: 1e7d1824    	fdiv	d4, d1, d29
100039c50: fd0004c4    	str	d4, [x6, #8]
100039c54: fd400cf0    	ldr	d16, [x7, #24]
100039c58: fd400cc5    	ldr	d5, [x6, #24]
100039c5c: fd400d01    	ldr	d1, [x8, #24]
100039c60: 1e672842    	fadd	d2, d2, d7
100039c64: 1e702842    	fadd	d2, d2, d16
100039c68: 1e642842    	fadd	d2, d2, d4
100039c6c: 1e662842    	fadd	d2, d2, d6
100039c70: 1e652842    	fadd	d2, d2, d5
100039c74: 1e602840    	fadd	d0, d2, d0
100039c78: 1e632800    	fadd	d0, d0, d3
100039c7c: 1e612800    	fadd	d0, d0, d1
100039c80: 1e7d1800    	fdiv	d0, d0, d29
100039c84: fd0008c0    	str	d0, [x6, #16]
100039c88: d1000666    	sub	x6, x19, #1
100039c8c: 910004a5    	add	x5, x5, #1
100039c90: d2800020    	mov	x0, #1
100039c94: 910004c1    	add	x1, x6, #1
100039c98: eb06003f    	cmp	x1, x6
100039c9c: 54000b83    	b.lo	0x100039e0c <_mech_compact_numeric_5+0x88c>
100039ca0: 910004c6    	add	x6, x6, #1
100039ca4: 14000007    	b	0x100039cc0 <_mech_compact_numeric_5+0x740>
100039ca8: 910004a5    	add	x5, x5, #1
100039cac: d2800046    	mov	x6, #2
100039cb0: 14000004    	b	0x100039cc0 <_mech_compact_numeric_5+0x740>
100039cb4: d100054a    	sub	x10, x10, #1
100039cb8: d2800045    	mov	x5, #2
100039cbc: aa0503e6    	mov	x6, x5
100039cc0: d280000d    	mov	x13, #0
100039cc4: 17fffe40    	b	0x1000395c4 <_mech_compact_numeric_5+0x44>
100039cc8: d2800001    	mov	x1, #0
100039ccc: aa0103e0    	mov	x0, x1
100039cd0: 910183ff    	add	sp, sp, #96
100039cd4: a8c153f3    	ldp	x19, x20, [sp], #16
100039cd8: a8c16bf5    	ldp	x21, x26, [sp], #16
100039cdc: a8c17bfd    	ldp	x29, x30, [sp], #16
100039ce0: d65f0fff    	retab
100039ce4: d2800b80    	mov	x0, #92
100039ce8: f9000040    	str	x0, [x2]
100039cec: d2800080    	mov	x0, #4
100039cf0: 14000049    	b	0x100039e14 <_mech_compact_numeric_5+0x894>
100039cf4: d2800040    	mov	x0, #2
100039cf8: cb050068    	sub	x8, x3, x5
100039cfc: d2800001    	mov	x1, #0
100039d00: cb060087    	sub	x7, x4, x6
100039d04: f10008bf    	cmp	x5, #2
100039d08: fa4320a2    	ccmp	x5, x3, #2, hs
100039d0c: fa419104    	ccmp	x8, x1, #4, ls
100039d10: fa4010c0    	ccmp	x6, x0, #0, ne
100039d14: fa4420c2    	ccmp	x6, x4, #2, hs
100039d18: fa4190e4    	ccmp	x7, x1, #4, ls
100039d1c: 54ffd6e1    	b.ne	0x1000397f8 <_mech_compact_numeric_5+0x278>
100039d20: 17fffe57    	b	0x10003967c <_mech_compact_numeric_5+0xfc>
100039d24: d2800720    	mov	x0, #57
100039d28: f9000040    	str	x0, [x2]
100039d2c: d2800020    	mov	x0, #1
100039d30: 14000039    	b	0x100039e14 <_mech_compact_numeric_5+0x894>
100039d34: d2800740    	mov	x0, #58
100039d38: f9000040    	str	x0, [x2]
100039d3c: d2800020    	mov	x0, #1
100039d40: 14000035    	b	0x100039e14 <_mech_compact_numeric_5+0x894>
100039d44: d2800760    	mov	x0, #59
100039d48: f9000040    	str	x0, [x2]
100039d4c: 52926020    	mov	w0, #37633
100039d50: 72a00020    	movk	w0, #1, lsl #16
100039d54: 14000030    	b	0x100039e14 <_mech_compact_numeric_5+0x894>
100039d58: d28007a0    	mov	x0, #61
100039d5c: f9000040    	str	x0, [x2]
100039d60: 52926020    	mov	w0, #37633
100039d64: 72a00020    	movk	w0, #1, lsl #16
100039d68: 1400002b    	b	0x100039e14 <_mech_compact_numeric_5+0x894>
100039d6c: d2800820    	mov	x0, #65
100039d70: f9000040    	str	x0, [x2]
100039d74: 52926020    	mov	w0, #37633
100039d78: 72a00020    	movk	w0, #1, lsl #16
100039d7c: 14000026    	b	0x100039e14 <_mech_compact_numeric_5+0x894>
100039d80: d2800888    	mov	x8, #68
100039d84: f9000048    	str	x8, [x2]
100039d88: 52926020    	mov	w0, #37633
100039d8c: 72a00020    	movk	w0, #1, lsl #16
100039d90: 14000021    	b	0x100039e14 <_mech_compact_numeric_5+0x894>
100039d94: d28008cf    	mov	x15, #70
100039d98: f900004f    	str	x15, [x2]
100039d9c: 52926020    	mov	w0, #37633
100039da0: 72a00020    	movk	w0, #1, lsl #16
100039da4: 1400001c    	b	0x100039e14 <_mech_compact_numeric_5+0x894>
100039da8: d2800920    	mov	x0, #73
100039dac: f9000040    	str	x0, [x2]
100039db0: 52926020    	mov	w0, #37633
100039db4: 72a00020    	movk	w0, #1, lsl #16
100039db8: 14000017    	b	0x100039e14 <_mech_compact_numeric_5+0x894>
100039dbc: d28009a0    	mov	x0, #77
100039dc0: f9000040    	str	x0, [x2]
100039dc4: 52926020    	mov	w0, #37633
100039dc8: 72a00020    	movk	w0, #1, lsl #16
100039dcc: 14000012    	b	0x100039e14 <_mech_compact_numeric_5+0x894>
100039dd0: d2800a00    	mov	x0, #80
100039dd4: f9000040    	str	x0, [x2]
100039dd8: 52926020    	mov	w0, #37633
100039ddc: 72a00020    	movk	w0, #1, lsl #16
100039de0: 1400000d    	b	0x100039e14 <_mech_compact_numeric_5+0x894>
100039de4: d2800a80    	mov	x0, #84
100039de8: f9000040    	str	x0, [x2]
100039dec: 52926020    	mov	w0, #37633
100039df0: 72a00020    	movk	w0, #1, lsl #16
100039df4: 14000008    	b	0x100039e14 <_mech_compact_numeric_5+0x894>
100039df8: d2800ae4    	mov	x4, #87
100039dfc: f9000044    	str	x4, [x2]
100039e00: 52926020    	mov	w0, #37633
100039e04: 72a00020    	movk	w0, #1, lsl #16
100039e08: 14000003    	b	0x100039e14 <_mech_compact_numeric_5+0x894>
100039e0c: d2800b01    	mov	x1, #88
100039e10: f9000041    	str	x1, [x2]
100039e14: f9400041    	ldr	x1, [x2]
100039e18: 910183ff    	add	sp, sp, #96
100039e1c: a8c153f3    	ldp	x19, x20, [sp], #16
100039e20: a8c16bf5    	ldp	x21, x26, [sp], #16
100039e24: a8c17bfd    	ldp	x29, x30, [sp], #16
100039e28: d65f0fff    	retab
		...
