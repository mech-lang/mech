
/private/tmp/mech-polybench-optimization/restored-optimization/wide-dense-product/full-entry/seidel-2d/original/worker:	file format mach-o arm64

Disassembly of section __TEXT,__text:

0000000100039800 <_mech_compact_numeric_5>:
100039800: d503237f    	pacibsp
100039804: a9bf7bfd    	stp	x29, x30, [sp, #-16]!
100039808: 910003fd    	mov	x29, sp
10003980c: a9bf5bf5    	stp	x21, x22, [sp, #-16]!
100039810: a9bf53f3    	stp	x19, x20, [sp, #-16]!
100039814: d10183ff    	sub	sp, sp, #96
100039818: f9402420    	ldr	x0, [x1, #72]
10003981c: f9402820    	ldr	x0, [x1, #80]
100039820: f9402034    	ldr	x20, [x1, #64]
100039824: f940002a    	ldr	x10, [x1]
100039828: f9400425    	ldr	x5, [x1, #8]
10003982c: f9400826    	ldr	x6, [x1, #16]
100039830: f9400c36    	ldr	x22, [x1, #24]
100039834: f9401020    	ldr	x0, [x1, #32]
100039838: f9401423    	ldr	x3, [x1, #40]
10003983c: f9401824    	ldr	x4, [x1, #48]
100039840: f9401c2d    	ldr	x13, [x1, #56]
100039844: f10001bf    	cmp	x13, #0
100039848: 54000080    	b.eq	0x100039858 <_mech_compact_numeric_5+0x58>
10003984c: f10005bf    	cmp	x13, #1
100039850: 540023e1    	b.ne	0x100039ccc <_mech_compact_numeric_5+0x4cc>
100039854: 14000117    	b	0x100039cb0 <_mech_compact_numeric_5+0x4b0>
100039858: f100015f    	cmp	x10, #0
10003985c: 540022a0    	b.eq	0x100039cb0 <_mech_compact_numeric_5+0x4b0>
100039860: eb1400bf    	cmp	x5, x20
100039864: 540021c2    	b.hs	0x100039c9c <_mech_compact_numeric_5+0x49c>
100039868: eb1400df    	cmp	x6, x20
10003986c: 54002122    	b.hs	0x100039c90 <_mech_compact_numeric_5+0x490>
100039870: eb1400df    	cmp	x6, x20
100039874: 54002342    	b.hs	0x100039cdc <_mech_compact_numeric_5+0x4dc>
100039878: f10008bf    	cmp	x5, #2
10003987c: 9a9f37e0    	cset	x0, hs
100039880: eb0300bf    	cmp	x5, x3
100039884: 9a9f87e1    	cset	x1, ls
100039888: 0a010000    	and	w0, w0, w1
10003988c: cb050061    	sub	x1, x3, x5
100039890: f100003f    	cmp	x1, #0
100039894: 9a9f07e1    	cset	x1, ne
100039898: 0a010000    	and	w0, w0, w1
10003989c: f10008df    	cmp	x6, #2
1000398a0: 9a9f37e1    	cset	x1, hs
1000398a4: eb0400df    	cmp	x6, x4
1000398a8: 9a9f87e7    	cset	x7, ls
1000398ac: 0a070021    	and	w1, w1, w7
1000398b0: cb060087    	sub	x7, x4, x6
1000398b4: f10000ff    	cmp	x7, #0
1000398b8: 9a9f07e7    	cset	x7, ne
1000398bc: 0a070027    	and	w7, w1, w7
1000398c0: d1000681    	sub	x1, x20, #1
1000398c4: f100083f    	cmp	x1, #2
1000398c8: 9a9f37e8    	cset	x8, hs
1000398cc: eb04003f    	cmp	x1, x4
1000398d0: 9a9f87e9    	cset	x9, ls
1000398d4: 0a090108    	and	w8, w8, w9
1000398d8: cb010081    	sub	x1, x4, x1
1000398dc: f100003f    	cmp	x1, #0
1000398e0: 9a9f07e1    	cset	x1, ne
1000398e4: 0a010101    	and	w1, w8, w1
1000398e8: 0a0100e1    	and	w1, w7, w1
1000398ec: 0a010000    	and	w0, w0, w1
1000398f0: 53001c00    	uxtb	w0, w0
1000398f4: b5001280    	cbnz	x0, 0x100039b44 <_mech_compact_numeric_5+0x344>
1000398f8: 140000f9    	b	0x100039cdc <_mech_compact_numeric_5+0x4dc>
1000398fc: f10000bf    	cmp	x5, #0
100039900: 54002060    	b.eq	0x100039d0c <_mech_compact_numeric_5+0x50c>
100039904: f10000df    	cmp	x6, #0
100039908: 540020a0    	b.eq	0x100039d1c <_mech_compact_numeric_5+0x51c>
10003990c: d10008a8    	sub	x8, x5, #2
100039910: eb03011f    	cmp	x8, x3
100039914: 9a9f27ed    	cset	x13, lo
100039918: d10008c9    	sub	x9, x6, #2
10003991c: eb04013f    	cmp	x9, x4
100039920: 9a9f27eb    	cset	x11, lo
100039924: 0a0b01ac    	and	w12, w13, w11
100039928: 53001d8c    	uxtb	w12, w12
10003992c: b400200c    	cbz	x12, 0x100039d2c <_mech_compact_numeric_5+0x52c>
100039930: d10008af    	sub	x15, x5, #2
100039934: d10008ce    	sub	x14, x6, #2
100039938: 9b0439ee    	madd	x14, x15, x4, x14
10003993c: f86e7ace    	ldr	x14, [x22, x14, lsl #3]
100039940: d10004c0    	sub	x0, x6, #1
100039944: eb04001f    	cmp	x0, x4
100039948: 9a9f27e9    	cset	x9, lo
10003994c: 0a0901a0    	and	w0, w13, w9
100039950: 53001c00    	uxtb	w0, w0
100039954: b4001f60    	cbz	x0, 0x100039d40 <_mech_compact_numeric_5+0x540>
100039958: d10004c0    	sub	x0, x6, #1
10003995c: 9b0401e0    	madd	x0, x15, x4, x0
100039960: f8607ac7    	ldr	x7, [x22, x0, lsl #3]
100039964: eb0400df    	cmp	x6, x4
100039968: 9a9f27ec    	cset	x12, lo
10003996c: 0a0c01a0    	and	w0, w13, w12
100039970: 53001c00    	uxtb	w0, w0
100039974: b4001f00    	cbz	x0, 0x100039d54 <_mech_compact_numeric_5+0x554>
100039978: 9b0419e0    	madd	x0, x15, x4, x6
10003997c: f8607ac8    	ldr	x8, [x22, x0, lsl #3]
100039980: d10004a0    	sub	x0, x5, #1
100039984: eb03001f    	cmp	x0, x3
100039988: 9a9f27e0    	cset	x0, lo
10003998c: 0a0b0001    	and	w1, w0, w11
100039990: 53001c21    	uxtb	w1, w1
100039994: b4001ea1    	cbz	x1, 0x100039d68 <_mech_compact_numeric_5+0x568>
100039998: d10004b3    	sub	x19, x5, #1
10003999c: d10008c1    	sub	x1, x6, #2
1000399a0: 9b040661    	madd	x1, x19, x4, x1
1000399a4: f8617acd    	ldr	x13, [x22, x1, lsl #3]
1000399a8: 0a090001    	and	w1, w0, w9
1000399ac: 53001c21    	uxtb	w1, w1
1000399b0: b4001e61    	cbz	x1, 0x100039d7c <_mech_compact_numeric_5+0x57c>
1000399b4: d10004c1    	sub	x1, x6, #1
1000399b8: 9b040661    	madd	x1, x19, x4, x1
1000399bc: f8617acf    	ldr	x15, [x22, x1, lsl #3]
1000399c0: 0a0c0000    	and	w0, w0, w12
1000399c4: 53001c00    	uxtb	w0, w0
1000399c8: b4001e40    	cbz	x0, 0x100039d90 <_mech_compact_numeric_5+0x590>
1000399cc: 9b041a60    	madd	x0, x19, x4, x6
1000399d0: f8607ad3    	ldr	x19, [x22, x0, lsl #3]
1000399d4: eb0300bf    	cmp	x5, x3
1000399d8: 9a9f27f5    	cset	x21, lo
1000399dc: 0a0b02ab    	and	w11, w21, w11
1000399e0: 53001d6b    	uxtb	w11, w11
1000399e4: b4001e0b    	cbz	x11, 0x100039da4 <_mech_compact_numeric_5+0x5a4>
1000399e8: d10008cb    	sub	x11, x6, #2
1000399ec: 9b042cab    	madd	x11, x5, x4, x11
1000399f0: f86b7acb    	ldr	x11, [x22, x11, lsl #3]
1000399f4: 0a0902a0    	and	w0, w21, w9
1000399f8: 53001c00    	uxtb	w0, w0
1000399fc: b4001de0    	cbz	x0, 0x100039db8 <_mech_compact_numeric_5+0x5b8>
100039a00: d10004c0    	sub	x0, x6, #1
100039a04: 9b0400a0    	madd	x0, x5, x4, x0
100039a08: f8607ac0    	ldr	x0, [x22, x0, lsl #3]
100039a0c: 0a0c02a1    	and	w1, w21, w12
100039a10: 53001c21    	uxtb	w1, w1
100039a14: b4001dc1    	cbz	x1, 0x100039dcc <_mech_compact_numeric_5+0x5cc>
100039a18: 9b0418a1    	madd	x1, x5, x4, x6
100039a1c: f8617ac9    	ldr	x9, [x22, x1, lsl #3]
100039a20: 9e6701c0    	fmov	d0, x14
100039a24: 9e6700e1    	fmov	d1, x7
100039a28: 1e612800    	fadd	d0, d0, d1
100039a2c: 9e670101    	fmov	d1, x8
100039a30: 1e612800    	fadd	d0, d0, d1
100039a34: 9e6701a1    	fmov	d1, x13
100039a38: 1e612800    	fadd	d0, d0, d1
100039a3c: 9e6701e1    	fmov	d1, x15
100039a40: 1e612800    	fadd	d0, d0, d1
100039a44: 9e670261    	fmov	d1, x19
100039a48: 1e612800    	fadd	d0, d0, d1
100039a4c: 9e670161    	fmov	d1, x11
100039a50: 1e612800    	fadd	d0, d0, d1
100039a54: 9e670001    	fmov	d1, x0
100039a58: 1e612800    	fadd	d0, d0, d1
100039a5c: 9e670121    	fmov	d1, x9
100039a60: 1e612800    	fadd	d0, d0, d1
100039a64: d2e80440    	mov	x0, #4621256167635550208
100039a68: 9e670001    	fmov	d1, x0
100039a6c: 1e611800    	fdiv	d0, d0, d1
100039a70: 4e083c00    	mov.d	x0, v0[0]
100039a74: 1400002a    	b	0x100039b1c <_mech_compact_numeric_5+0x31c>
100039a78: d10004a0    	sub	x0, x5, #1
100039a7c: d10004c1    	sub	x1, x6, #1
100039a80: 9b040408    	madd	x8, x0, x4, x1
100039a84: 8b080ecb    	add	x11, x22, x8, lsl #3
100039a88: cb040d60    	sub	x0, x11, x4, lsl #3
100039a8c: f85f800c    	ldur	x12, [x0, #-8]
100039a90: f940000d    	ldr	x13, [x0]
100039a94: f9400400    	ldr	x0, [x0, #8]
100039a98: 928000e1    	mov	x1, #-8
100039a9c: 8b0102c1    	add	x1, x22, x1
100039aa0: f868782e    	ldr	x14, [x1, x8, lsl #3]
100039aa4: f8687ac7    	ldr	x7, [x22, x8, lsl #3]
100039aa8: 910022c1    	add	x1, x22, #8
100039aac: f8687828    	ldr	x8, [x1, x8, lsl #3]
100039ab0: 928000e1    	mov	x1, #-8
100039ab4: 8b010161    	add	x1, x11, x1
100039ab8: f864782f    	ldr	x15, [x1, x4, lsl #3]
100039abc: f8647969    	ldr	x9, [x11, x4, lsl #3]
100039ac0: 91002161    	add	x1, x11, #8
100039ac4: f864782b    	ldr	x11, [x1, x4, lsl #3]
100039ac8: 9e670180    	fmov	d0, x12
100039acc: 9e6701a1    	fmov	d1, x13
100039ad0: 1e612800    	fadd	d0, d0, d1
100039ad4: 9e670001    	fmov	d1, x0
100039ad8: 1e612800    	fadd	d0, d0, d1
100039adc: 9e6701c1    	fmov	d1, x14
100039ae0: 1e612800    	fadd	d0, d0, d1
100039ae4: 9e6700e1    	fmov	d1, x7
100039ae8: 1e612800    	fadd	d0, d0, d1
100039aec: 9e670101    	fmov	d1, x8
100039af0: 1e612800    	fadd	d0, d0, d1
100039af4: 9e6701e1    	fmov	d1, x15
100039af8: 1e612800    	fadd	d0, d0, d1
100039afc: 9e670121    	fmov	d1, x9
100039b00: 1e612800    	fadd	d0, d0, d1
100039b04: 9e670161    	fmov	d1, x11
100039b08: 1e612800    	fadd	d0, d0, d1
100039b0c: d2e80440    	mov	x0, #4621256167635550208
100039b10: 9e670001    	fmov	d1, x0
100039b14: 1e611800    	fdiv	d0, d0, d1
100039b18: 4e083c00    	mov.d	x0, v0[0]
100039b1c: d10004a1    	sub	x1, x5, #1
100039b20: d10004c7    	sub	x7, x6, #1
100039b24: eb03003f    	cmp	x1, x3
100039b28: fa4430e2    	ccmp	x7, x4, #2, lo
100039b2c: 540015a2    	b.hs	0x100039de0 <_mech_compact_numeric_5+0x5e0>
100039b30: d10004a1    	sub	x1, x5, #1
100039b34: d10004c7    	sub	x7, x6, #1
100039b38: 9b041c21    	madd	x1, x1, x4, x7
100039b3c: f8217ac0    	str	x0, [x22, x1, lsl #3]
100039b40: 1400004e    	b	0x100039c78 <_mech_compact_numeric_5+0x478>
100039b44: d10004a0    	sub	x0, x5, #1
100039b48: d10004c1    	sub	x1, x6, #1
100039b4c: 9b040400    	madd	x0, x0, x4, x1
100039b50: 8b000ec7    	add	x7, x22, x0, lsl #3
100039b54: cb040ce8    	sub	x8, x7, x4, lsl #3
100039b58: fc5f8111    	ldur	d17, [x8, #-8]
100039b5c: fd400113    	ldr	d19, [x8]
100039b60: 928000e1    	mov	x1, #-8
100039b64: 8b0102c1    	add	x1, x22, x1
100039b68: fc607824    	ldr	d4, [x1, x0, lsl #3]
100039b6c: fc607ac1    	ldr	d1, [x22, x0, lsl #3]
100039b70: 8b040ce9    	add	x9, x7, x4, lsl #3
100039b74: 928000e0    	mov	x0, #-8
100039b78: 8b0000e0    	add	x0, x7, x0
100039b7c: fc64781e    	ldr	d30, [x0, x4, lsl #3]
100039b80: fc6478e5    	ldr	d5, [x7, x4, lsl #3]
100039b84: cb060280    	sub	x0, x20, x6
100039b88: d341fc06    	lsr	x6, x0, #1
100039b8c: d2e80441    	mov	x1, #4621256167635550208
100039b90: 9e670020    	fmov	d0, x1
100039b94: b50000c6    	cbnz	x6, 0x100039bac <_mech_compact_numeric_5+0x3ac>
100039b98: 4ebe1fc2    	mov.16b	v2, v30
100039b9c: 4eb11e23    	mov.16b	v3, v17
100039ba0: 4ea51ca6    	mov.16b	v6, v5
100039ba4: 4eb31e67    	mov.16b	v7, v19
100039ba8: 14000026    	b	0x100039c40 <_mech_compact_numeric_5+0x440>
100039bac: fd400503    	ldr	d3, [x8, #8]
100039bb0: fd4004f0    	ldr	d16, [x7, #8]
100039bb4: fd400522    	ldr	d2, [x9, #8]
100039bb8: 1e732a26    	fadd	d6, d17, d19
100039bbc: 1e6328c6    	fadd	d6, d6, d3
100039bc0: 1e6428c4    	fadd	d4, d6, d4
100039bc4: 1e612881    	fadd	d1, d4, d1
100039bc8: 1e702821    	fadd	d1, d1, d16
100039bcc: 1e7e2821    	fadd	d1, d1, d30
100039bd0: 1e652821    	fadd	d1, d1, d5
100039bd4: 1e622821    	fadd	d1, d1, d2
100039bd8: 1e601824    	fdiv	d4, d1, d0
100039bdc: fd0000e4    	str	d4, [x7]
100039be0: fd400907    	ldr	d7, [x8, #16]
100039be4: fd4008e1    	ldr	d1, [x7, #16]
100039be8: fd400926    	ldr	d6, [x9, #16]
100039bec: 1e632a71    	fadd	d17, d19, d3
100039bf0: 1e672a31    	fadd	d17, d17, d7
100039bf4: 1e642a24    	fadd	d4, d17, d4
100039bf8: 1e702884    	fadd	d4, d4, d16
100039bfc: 1e612884    	fadd	d4, d4, d1
100039c00: 1e652884    	fadd	d4, d4, d5
100039c04: 1e622884    	fadd	d4, d4, d2
100039c08: 1e662884    	fadd	d4, d4, d6
100039c0c: 1e601884    	fdiv	d4, d4, d0
100039c10: fd0004e4    	str	d4, [x7, #8]
100039c14: d10004c6    	sub	x6, x6, #1
100039c18: 91004108    	add	x8, x8, #16
100039c1c: 910040e7    	add	x7, x7, #16
100039c20: 91004129    	add	x9, x9, #16
100039c24: b40000c6    	cbz	x6, 0x100039c3c <_mech_compact_numeric_5+0x43c>
100039c28: 4ea61cc5    	mov.16b	v5, v6
100039c2c: 4ea31c71    	mov.16b	v17, v3
100039c30: 4ea71cf3    	mov.16b	v19, v7
100039c34: 4ea21c5e    	mov.16b	v30, v2
100039c38: 17ffffdd    	b	0x100039bac <_mech_compact_numeric_5+0x3ac>
100039c3c: 360001c0    	tbz	w0, #0, 0x100039c74 <_mech_compact_numeric_5+0x474>
100039c40: fd400511    	ldr	d17, [x8, #8]
100039c44: fd4004f0    	ldr	d16, [x7, #8]
100039c48: fd400525    	ldr	d5, [x9, #8]
100039c4c: 1e672863    	fadd	d3, d3, d7
100039c50: 1e712863    	fadd	d3, d3, d17
100039c54: 1e642863    	fadd	d3, d3, d4
100039c58: 1e612861    	fadd	d1, d3, d1
100039c5c: 1e702821    	fadd	d1, d1, d16
100039c60: 1e622821    	fadd	d1, d1, d2
100039c64: 1e662821    	fadd	d1, d1, d6
100039c68: 1e652821    	fadd	d1, d1, d5
100039c6c: 1e601820    	fdiv	d0, d1, d0
100039c70: fd0000e0    	str	d0, [x7]
100039c74: d1000686    	sub	x6, x20, #1
100039c78: d2800020    	mov	x0, #1
100039c7c: 910004c1    	add	x1, x6, #1
100039c80: eb06003f    	cmp	x1, x6
100039c84: 54000b83    	b.lo	0x100039df4 <_mech_compact_numeric_5+0x5f4>
100039c88: 910004c6    	add	x6, x6, #1
100039c8c: 14000007    	b	0x100039ca8 <_mech_compact_numeric_5+0x4a8>
100039c90: 910004a5    	add	x5, x5, #1
100039c94: d2800046    	mov	x6, #2
100039c98: 14000004    	b	0x100039ca8 <_mech_compact_numeric_5+0x4a8>
100039c9c: d100054a    	sub	x10, x10, #1
100039ca0: d2800045    	mov	x5, #2
100039ca4: aa0503e6    	mov	x6, x5
100039ca8: d280000d    	mov	x13, #0
100039cac: 17fffee6    	b	0x100039844 <_mech_compact_numeric_5+0x44>
100039cb0: d2800001    	mov	x1, #0
100039cb4: aa0103e0    	mov	x0, x1
100039cb8: 910183ff    	add	sp, sp, #96
100039cbc: a8c153f3    	ldp	x19, x20, [sp], #16
100039cc0: a8c15bf5    	ldp	x21, x22, [sp], #16
100039cc4: a8c17bfd    	ldp	x29, x30, [sp], #16
100039cc8: d65f0fff    	retab
100039ccc: d2800b80    	mov	x0, #92
100039cd0: f9000040    	str	x0, [x2]
100039cd4: d2800080    	mov	x0, #4
100039cd8: 14000049    	b	0x100039dfc <_mech_compact_numeric_5+0x5fc>
100039cdc: d2800040    	mov	x0, #2
100039ce0: cb050068    	sub	x8, x3, x5
100039ce4: d2800001    	mov	x1, #0
100039ce8: cb060087    	sub	x7, x4, x6
100039cec: f10008bf    	cmp	x5, #2
100039cf0: fa4320a2    	ccmp	x5, x3, #2, hs
100039cf4: fa419104    	ccmp	x8, x1, #4, ls
100039cf8: fa4010c0    	ccmp	x6, x0, #0, ne
100039cfc: fa4420c2    	ccmp	x6, x4, #2, hs
100039d00: fa4190e4    	ccmp	x7, x1, #4, ls
100039d04: 54ffeba1    	b.ne	0x100039a78 <_mech_compact_numeric_5+0x278>
100039d08: 17fffefd    	b	0x1000398fc <_mech_compact_numeric_5+0xfc>
100039d0c: d2800720    	mov	x0, #57
100039d10: f9000040    	str	x0, [x2]
100039d14: d2800020    	mov	x0, #1
100039d18: 14000039    	b	0x100039dfc <_mech_compact_numeric_5+0x5fc>
100039d1c: d2800745    	mov	x5, #58
100039d20: f9000045    	str	x5, [x2]
100039d24: d2800020    	mov	x0, #1
100039d28: 14000035    	b	0x100039dfc <_mech_compact_numeric_5+0x5fc>
100039d2c: d280076c    	mov	x12, #59
100039d30: f900004c    	str	x12, [x2]
100039d34: 52926020    	mov	w0, #37633
100039d38: 72a00020    	movk	w0, #1, lsl #16
100039d3c: 14000030    	b	0x100039dfc <_mech_compact_numeric_5+0x5fc>
100039d40: d28007a0    	mov	x0, #61
100039d44: f9000040    	str	x0, [x2]
100039d48: 52926020    	mov	w0, #37633
100039d4c: 72a00020    	movk	w0, #1, lsl #16
100039d50: 1400002b    	b	0x100039dfc <_mech_compact_numeric_5+0x5fc>
100039d54: d2800820    	mov	x0, #65
100039d58: f9000040    	str	x0, [x2]
100039d5c: 52926020    	mov	w0, #37633
100039d60: 72a00020    	movk	w0, #1, lsl #16
100039d64: 14000026    	b	0x100039dfc <_mech_compact_numeric_5+0x5fc>
100039d68: d2800880    	mov	x0, #68
100039d6c: f9000040    	str	x0, [x2]
100039d70: 52926020    	mov	w0, #37633
100039d74: 72a00020    	movk	w0, #1, lsl #16
100039d78: 14000021    	b	0x100039dfc <_mech_compact_numeric_5+0x5fc>
100039d7c: d28008c0    	mov	x0, #70
100039d80: f9000040    	str	x0, [x2]
100039d84: 52926020    	mov	w0, #37633
100039d88: 72a00020    	movk	w0, #1, lsl #16
100039d8c: 1400001c    	b	0x100039dfc <_mech_compact_numeric_5+0x5fc>
100039d90: d2800920    	mov	x0, #73
100039d94: f9000040    	str	x0, [x2]
100039d98: 52926020    	mov	w0, #37633
100039d9c: 72a00020    	movk	w0, #1, lsl #16
100039da0: 14000017    	b	0x100039dfc <_mech_compact_numeric_5+0x5fc>
100039da4: d28009a8    	mov	x8, #77
100039da8: f9000048    	str	x8, [x2]
100039dac: 52926020    	mov	w0, #37633
100039db0: 72a00020    	movk	w0, #1, lsl #16
100039db4: 14000012    	b	0x100039dfc <_mech_compact_numeric_5+0x5fc>
100039db8: d2800a00    	mov	x0, #80
100039dbc: f9000040    	str	x0, [x2]
100039dc0: 52926020    	mov	w0, #37633
100039dc4: 72a00020    	movk	w0, #1, lsl #16
100039dc8: 1400000d    	b	0x100039dfc <_mech_compact_numeric_5+0x5fc>
100039dcc: d2800a80    	mov	x0, #84
100039dd0: f9000040    	str	x0, [x2]
100039dd4: 52926020    	mov	w0, #37633
100039dd8: 72a00020    	movk	w0, #1, lsl #16
100039ddc: 14000008    	b	0x100039dfc <_mech_compact_numeric_5+0x5fc>
100039de0: d2800ae0    	mov	x0, #87
100039de4: f9000040    	str	x0, [x2]
100039de8: 52926020    	mov	w0, #37633
100039dec: 72a00020    	movk	w0, #1, lsl #16
100039df0: 14000003    	b	0x100039dfc <_mech_compact_numeric_5+0x5fc>
100039df4: d2800b01    	mov	x1, #88
100039df8: f9000041    	str	x1, [x2]
100039dfc: f9400041    	ldr	x1, [x2]
100039e00: 910183ff    	add	sp, sp, #96
100039e04: a8c153f3    	ldp	x19, x20, [sp], #16
100039e08: a8c15bf5    	ldp	x21, x22, [sp], #16
100039e0c: a8c17bfd    	ldp	x29, x30, [sp], #16
100039e10: d65f0fff    	retab
		...
