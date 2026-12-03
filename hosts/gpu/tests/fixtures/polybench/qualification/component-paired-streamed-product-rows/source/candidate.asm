
qualified/entry/atax/original/entry.o:	file format mach-o arm64

Disassembly of section __TEXT,__text:

0000000000000000 <_mech_compact_closed_dynamic>:
       0: d503237f     	pacibsp
       4: a9bf7bfd     	stp	x29, x30, [sp, #-16]!
       8: 910003fd     	mov	x29, sp
       c: a9bf73fb     	stp	x27, x28, [sp, #-16]!
      10: a9bf6bf9     	stp	x25, x26, [sp, #-16]!
      14: a9bf63f7     	stp	x23, x24, [sp, #-16]!
      18: a9bf5bf5     	stp	x21, x22, [sp, #-16]!
      1c: a9bf53f3     	stp	x19, x20, [sp, #-16]!
      20: d102c3ff     	sub	sp, sp, #176
      24: f80603e0     	stur	x0, [sp, #96]
      28: f80683e2     	stur	x2, [sp, #104]
      2c: f9400035     	ldr	x21, [x1]
      30: f9400438     	ldr	x24, [x1, #8]
      34: f9400825     	ldr	x5, [x1, #16]
      38: f9400c36     	ldr	x22, [x1, #24]
      3c: f9401033     	ldr	x19, [x1, #32]
      40: f9401423     	ldr	x3, [x1, #40]
      44: f940183c     	ldr	x28, [x1, #48]
      48: f9401c27     	ldr	x7, [x1, #56]
      4c: f9402022     	ldr	x2, [x1, #64]
      50: f9402424     	ldr	x4, [x1, #72]
      54: f9402834     	ldr	x20, [x1, #80]
      58: f9402c20     	ldr	x0, [x1, #88]
      5c: b4000083     	cbz	x3, 0x6c <_mech_compact_closed_dynamic+0x6c>
      60: f9400061     	ldr	x1, [x3]
      64: 91000421     	add	x1, x1, #1
      68: f9000061     	str	x1, [x3]
      6c: b5000060     	cbnz	x0, 0x78 <_mech_compact_closed_dynamic+0x78>
      70: f80983e0     	stur	x0, [sp, #152]
      74: 14000005     	b	0x88 <_mech_compact_closed_dynamic+0x88>
      78: f9400001     	ldr	x1, [x0]
      7c: 91000421     	add	x1, x1, #1
      80: f9000001     	str	x1, [x0]
      84: f80983e0     	stur	x0, [sp, #152]
      88: 9b137ec1     	mul	x1, x22, x19
      8c: 9bd37ec0     	umulh	x0, x22, x19
      90: f100001f     	cmp	x0, #0
      94: 9a9f07e6     	cset	x6, ne
      98: 52928060     	mov	w0, #37891
      9c: 72a00020     	movk	w0, #1, lsl #16
      a0: 53001cc6     	uxtb	w6, w6
      a4: 710000df     	cmp	w6, #0
      a8: 540060e1     	b.ne	0xcc4 <_mech_compact_closed_dynamic+0xcc4>
      ac: eb18003f     	cmp	x1, x24
      b0: 9a9f17e0     	cset	x0, eq
      b4: eb05031f     	cmp	x24, x5
      b8: 9a9f87e5     	cset	x5, ls
      bc: 0a050000     	and	w0, w0, w5
      c0: 92fe0001     	mov	x1, #1152921504606846975
      c4: eb01031f     	cmp	x24, x1
      c8: 9a9f87e6     	cset	x6, ls
      cc: 0a060001     	and	w1, w0, w6
      d0: 52928060     	mov	w0, #37891
      d4: 72a00020     	movk	w0, #1, lsl #16
      d8: 53001c21     	uxtb	w1, w1
      dc: b4005f41     	cbz	x1, 0xcc4 <_mech_compact_closed_dynamic+0xcc4>
      e0: d37df31b     	lsl	x27, x24, #3
      e4: ab1b02a0     	adds	x0, x21, x27
      e8: 9a9f37e0     	cset	x0, hs
      ec: f100031f     	cmp	x24, #0
      f0: 9a9f17e1     	cset	x1, eq
      f4: f10002bf     	cmp	x21, #0
      f8: 9a9f07e8     	cset	x8, ne
      fc: 2a080021     	orr	w1, w1, w8
     100: 92400aa8     	and	x8, x21, #0x7
     104: f100011f     	cmp	x8, #0
     108: 9a9f17e8     	cset	x8, eq
     10c: 0a080039     	and	w25, w1, w8
     110: 53001c00     	uxtb	w0, w0
     114: 7100001f     	cmp	w0, #0
     118: 9a9f17e0     	cset	x0, eq
     11c: 0a000321     	and	w1, w25, w0
     120: 52928060     	mov	w0, #37891
     124: 72a00020     	movk	w0, #1, lsl #16
     128: 53001c21     	uxtb	w1, w1
     12c: b4005cc1     	cbz	x1, 0xcc4 <_mech_compact_closed_dynamic+0xcc4>
     130: b5000063     	cbnz	x3, 0x13c <_mech_compact_closed_dynamic+0x13c>
     134: f80a03e3     	stur	x3, [sp, #160]
     138: 14000005     	b	0x14c <_mech_compact_closed_dynamic+0x14c>
     13c: f9400060     	ldr	x0, [x3]
     140: 91000400     	add	x0, x0, #1
     144: f9000060     	str	x0, [x3]
     148: f80a03e3     	stur	x3, [sp, #160]
     14c: 9b137ec1     	mul	x1, x22, x19
     150: 9bd37ec0     	umulh	x0, x22, x19
     154: f100001f     	cmp	x0, #0
     158: 9a9f07e3     	cset	x3, ne
     15c: 52928060     	mov	w0, #37891
     160: 72a00020     	movk	w0, #1, lsl #16
     164: 53001c63     	uxtb	w3, w3
     168: 7100007f     	cmp	w3, #0
     16c: 54005e41     	b.ne	0xd34 <_mech_compact_closed_dynamic+0xd34>
     170: eb18003f     	cmp	x1, x24
     174: 9a9f17e0     	cset	x0, eq
     178: 0a050000     	and	w0, w0, w5
     17c: f80903e5     	stur	x5, [sp, #144]
     180: 0a060001     	and	w1, w0, w6
     184: f80883e6     	stur	x6, [sp, #136]
     188: 52928060     	mov	w0, #37891
     18c: 72a00020     	movk	w0, #1, lsl #16
     190: 53001c21     	uxtb	w1, w1
     194: b4005d01     	cbz	x1, 0xd34 <_mech_compact_closed_dynamic+0xd34>
     198: ab1b02a0     	adds	x0, x21, x27
     19c: 9a9f37e0     	cset	x0, hs
     1a0: 53001c00     	uxtb	w0, w0
     1a4: 7100001f     	cmp	w0, #0
     1a8: 9a9f17e0     	cset	x0, eq
     1ac: 0a000321     	and	w1, w25, w0
     1b0: 52928060     	mov	w0, #37891
     1b4: 72a00020     	movk	w0, #1, lsl #16
     1b8: 53001c21     	uxtb	w1, w1
     1bc: b4005bc1     	cbz	x1, 0xd34 <_mech_compact_closed_dynamic+0xd34>
     1c0: 9b147c83     	mul	x3, x4, x20
     1c4: 9bd47c80     	umulh	x0, x4, x20
     1c8: f100001f     	cmp	x0, #0
     1cc: 9a9f07e1     	cset	x1, ne
     1d0: 52928060     	mov	w0, #37891
     1d4: 72a00020     	movk	w0, #1, lsl #16
     1d8: 53001c21     	uxtb	w1, w1
     1dc: 7100003f     	cmp	w1, #0
     1e0: 54005aa1     	b.ne	0xd34 <_mech_compact_closed_dynamic+0xd34>
     1e4: 92fe0001     	mov	x1, #1152921504606846975
     1e8: 52928060     	mov	w0, #37891
     1ec: 72a00020     	movk	w0, #1, lsl #16
     1f0: eb07007f     	cmp	x3, x7
     1f4: fa4200e2     	ccmp	x7, x2, #2, eq
     1f8: fa4190e2     	ccmp	x7, x1, #2, ls
     1fc: 540059c8     	b.hi	0xd34 <_mech_compact_closed_dynamic+0xd34>
     200: d37df0e6     	lsl	x6, x7, #3
     204: ab060385     	adds	x5, x28, x6
     208: 9a9f37e8     	cset	x8, hs
     20c: f10000ff     	cmp	x7, #0
     210: 9a9f17e7     	cset	x7, eq
     214: f100039f     	cmp	x28, #0
     218: 9a9f07e9     	cset	x9, ne
     21c: 2a0900e9     	orr	w9, w7, w9
     220: 92400b8a     	and	x10, x28, #0x7
     224: f100015f     	cmp	x10, #0
     228: 9a9f17ea     	cset	x10, eq
     22c: 0a0a0129     	and	w9, w9, w10
     230: 53001d08     	uxtb	w8, w8
     234: 7100011f     	cmp	w8, #0
     238: 9a9f17eb     	cset	x11, eq
     23c: 0a0b012a     	and	w10, w9, w11
     240: 52928060     	mov	w0, #37891
     244: 72a00020     	movk	w0, #1, lsl #16
     248: 53001d4a     	uxtb	w10, w10
     24c: b400574a     	cbz	x10, 0xd34 <_mech_compact_closed_dynamic+0xd34>
     250: 52928060     	mov	w0, #37891
     254: 72a00020     	movk	w0, #1, lsl #16
     258: eb04027f     	cmp	x19, x4
     25c: 540056c1     	b.ne	0xd34 <_mech_compact_closed_dynamic+0xd34>
     260: 9b147eda     	mul	x26, x22, x20
     264: 9bd47ecf     	umulh	x15, x22, x20
     268: f10001ff     	cmp	x15, #0
     26c: 9a9f07e1     	cset	x1, ne
     270: 52928060     	mov	w0, #37891
     274: 72a00020     	movk	w0, #1, lsl #16
     278: 53001c21     	uxtb	w1, w1
     27c: 7100003f     	cmp	w1, #0
     280: 540055a1     	b.ne	0xd34 <_mech_compact_closed_dynamic+0xd34>
     284: d2800103     	mov	x3, #8
     288: d2800004     	mov	x4, #0
     28c: 9100c3e5     	add	x5, sp, #48
     290: f80803e5     	stur	x5, [sp, #128]
     294: 90000006     	adrp	x6, 0x0 <_mech_compact_closed_dynamic+0x294>
     298: f94000c6     	ldr	x6, [x6]
     29c: f84603e0     	ldur	x0, [sp, #96]
     2a0: aa1a03e1     	mov	x1, x26
     2a4: aa0303e2     	mov	x2, x3
     2a8: d63f00c0     	blr	x6
     2ac: b5005440     	cbnz	x0, 0xd34 <_mech_compact_closed_dynamic+0xd34>
     2b0: f84303f7     	ldur	x23, [sp, #48]
     2b4: f84403e0     	ldur	x0, [sp, #64]
     2b8: f80783e0     	stur	x0, [sp, #120]
     2bc: f84583e1     	ldur	x1, [sp, #88]
     2c0: f100035f     	cmp	x26, #0
     2c4: 54000100     	b.eq	0x2e4 <_mech_compact_closed_dynamic+0x2e4>
     2c8: b4005494     	cbz	x20, 0xd58 <_mech_compact_closed_dynamic+0xd58>
     2cc: 9ad40b40     	udiv	x0, x26, x20
     2d0: d2800003     	mov	x3, #0
     2d4: d37df284     	lsl	x4, x20, #3
     2d8: 4f00e419     	movi.16b	v25, #0
     2dc: eb00007f     	cmp	x3, x0
     2e0: 540032c3     	b.lo	0x938 <_mech_compact_closed_dynamic+0x938>
     2e4: b5000081     	cbnz	x1, 0x2f4 <_mech_compact_closed_dynamic+0x2f4>
     2e8: f80703e1     	stur	x1, [sp, #112]
     2ec: f84a03e1     	ldur	x1, [sp, #160]
     2f0: 14000006     	b	0x308 <_mech_compact_closed_dynamic+0x308>
     2f4: f9400020     	ldr	x0, [x1]
     2f8: 91000400     	add	x0, x0, #1
     2fc: f9000020     	str	x0, [x1]
     300: f80703e1     	stur	x1, [sp, #112]
     304: f84a03e1     	ldur	x1, [sp, #160]
     308: b5000081     	cbnz	x1, 0x318 <_mech_compact_closed_dynamic+0x318>
     30c: f80a03e1     	stur	x1, [sp, #160]
     310: f84983e1     	ldur	x1, [sp, #152]
     314: 1400000e     	b	0x34c <_mech_compact_closed_dynamic+0x34c>
     318: f9400020     	ldr	x0, [x1]
     31c: d1000400     	sub	x0, x0, #1
     320: f9000020     	str	x0, [x1]
     324: f80a03e1     	stur	x1, [sp, #160]
     328: b4000060     	cbz	x0, 0x334 <_mech_compact_closed_dynamic+0x334>
     32c: f84983e1     	ldur	x1, [sp, #152]
     330: 14000007     	b	0x34c <_mech_compact_closed_dynamic+0x34c>
     334: 90000002     	adrp	x2, 0x0 <_mech_compact_closed_dynamic+0x334>
     338: f9400042     	ldr	x2, [x2]
     33c: f84603e0     	ldur	x0, [sp, #96]
     340: d63f0040     	blr	x2
     344: b5004f80     	cbnz	x0, 0xd34 <_mech_compact_closed_dynamic+0xd34>
     348: f84983e1     	ldur	x1, [sp, #152]
     34c: b4000141     	cbz	x1, 0x374 <_mech_compact_closed_dynamic+0x374>
     350: f9400020     	ldr	x0, [x1]
     354: d1000400     	sub	x0, x0, #1
     358: f9000020     	str	x0, [x1]
     35c: b50000c0     	cbnz	x0, 0x374 <_mech_compact_closed_dynamic+0x374>
     360: 90000002     	adrp	x2, 0x0 <_mech_compact_closed_dynamic+0x360>
     364: f9400042     	ldr	x2, [x2]
     368: f84603e0     	ldur	x0, [sp, #96]
     36c: d63f0040     	blr	x2
     370: b5004e20     	cbnz	x0, 0xd34 <_mech_compact_closed_dynamic+0xd34>
     374: 9b167e61     	mul	x1, x19, x22
     378: 9bd67e60     	umulh	x0, x19, x22
     37c: f100001f     	cmp	x0, #0
     380: 9a9f07e2     	cset	x2, ne
     384: 52928060     	mov	w0, #37891
     388: 72a00020     	movk	w0, #1, lsl #16
     38c: 53001c42     	uxtb	w2, w2
     390: 7100005f     	cmp	w2, #0
     394: 54004be1     	b.ne	0xd10 <_mech_compact_closed_dynamic+0xd10>
     398: eb18003f     	cmp	x1, x24
     39c: 9a9f17e0     	cset	x0, eq
     3a0: f84903ee     	ldur	x14, [sp, #144]
     3a4: 0a0e0000     	and	w0, w0, w14
     3a8: f84883e6     	ldur	x6, [sp, #136]
     3ac: 0a060001     	and	w1, w0, w6
     3b0: 52928060     	mov	w0, #37891
     3b4: 72a00020     	movk	w0, #1, lsl #16
     3b8: 53001c21     	uxtb	w1, w1
     3bc: b4004aa1     	cbz	x1, 0xd10 <_mech_compact_closed_dynamic+0xd10>
     3c0: ab1b02a0     	adds	x0, x21, x27
     3c4: 9a9f37e0     	cset	x0, hs
     3c8: 53001c00     	uxtb	w0, w0
     3cc: 7100001f     	cmp	w0, #0
     3d0: 9a9f17e0     	cset	x0, eq
     3d4: 0a000321     	and	w1, w25, w0
     3d8: 52928060     	mov	w0, #37891
     3dc: 72a00020     	movk	w0, #1, lsl #16
     3e0: 53001c21     	uxtb	w1, w1
     3e4: b4004961     	cbz	x1, 0xd10 <_mech_compact_closed_dynamic+0xd10>
     3e8: 9b147ec1     	mul	x1, x22, x20
     3ec: 9bd47ec0     	umulh	x0, x22, x20
     3f0: f100001f     	cmp	x0, #0
     3f4: 9a9f07e2     	cset	x2, ne
     3f8: 52928060     	mov	w0, #37891
     3fc: 72a00020     	movk	w0, #1, lsl #16
     400: 53001c42     	uxtb	w2, w2
     404: 7100005f     	cmp	w2, #0
     408: 54004841     	b.ne	0xd10 <_mech_compact_closed_dynamic+0xd10>
     40c: 92fe0002     	mov	x2, #1152921504606846975
     410: 52928060     	mov	w0, #37891
     414: 72a00020     	movk	w0, #1, lsl #16
     418: eb1a003f     	cmp	x1, x26
     41c: f84783e5     	ldur	x5, [sp, #120]
     420: fa450342     	ccmp	x26, x5, #2, eq
     424: fa429342     	ccmp	x26, x2, #2, ls
     428: 54004748     	b.hi	0xd10 <_mech_compact_closed_dynamic+0xd10>
     42c: d37df346     	lsl	x6, x26, #3
     430: ab0602e5     	adds	x5, x23, x6
     434: 9a9f37e7     	cset	x7, hs
     438: f100035f     	cmp	x26, #0
     43c: 9a9f17e8     	cset	x8, eq
     440: f10002ff     	cmp	x23, #0
     444: 9a9f07e9     	cset	x9, ne
     448: 2a090108     	orr	w8, w8, w9
     44c: 92400ae9     	and	x9, x23, #0x7
     450: f100013f     	cmp	x9, #0
     454: 9a9f17e9     	cset	x9, eq
     458: 0a090109     	and	w9, w8, w9
     45c: 53001ce8     	uxtb	w8, w7
     460: 7100011f     	cmp	w8, #0
     464: 9a9f17eb     	cset	x11, eq
     468: 0a0b012a     	and	w10, w9, w11
     46c: 52928060     	mov	w0, #37891
     470: 72a00020     	movk	w0, #1, lsl #16
     474: 53001d4a     	uxtb	w10, w10
     478: b40044ca     	cbz	x10, 0xd10 <_mech_compact_closed_dynamic+0xd10>
     47c: 9b147e78     	mul	x24, x19, x20
     480: 9bd47e6d     	umulh	x13, x19, x20
     484: f10001bf     	cmp	x13, #0
     488: 9a9f07e1     	cset	x1, ne
     48c: 52928060     	mov	w0, #37891
     490: 72a00020     	movk	w0, #1, lsl #16
     494: 53001c2e     	uxtb	w14, w1
     498: 710001df     	cmp	w14, #0
     49c: 540043a1     	b.ne	0xd10 <_mech_compact_closed_dynamic+0xd10>
     4a0: d2800103     	mov	x3, #8
     4a4: d2800004     	mov	x4, #0
     4a8: 90000006     	adrp	x6, 0x0 <_mech_compact_closed_dynamic+0x4a8>
     4ac: f94000c6     	ldr	x6, [x6]
     4b0: f84803e5     	ldur	x5, [sp, #128]
     4b4: f84603e0     	ldur	x0, [sp, #96]
     4b8: aa1803e1     	mov	x1, x24
     4bc: aa0303e2     	mov	x2, x3
     4c0: d63f00c0     	blr	x6
     4c4: b5004260     	cbnz	x0, 0xd10 <_mech_compact_closed_dynamic+0xd10>
     4c8: f84303fb     	ldur	x27, [sp, #48]
     4cc: f84403fa     	ldur	x26, [sp, #64]
     4d0: f84583f9     	ldur	x25, [sp, #88]
     4d4: f100031f     	cmp	x24, #0
     4d8: 54000140     	b.eq	0x500 <_mech_compact_closed_dynamic+0x500>
     4dc: b4004414     	cbz	x20, 0xd5c <_mech_compact_closed_dynamic+0xd5c>
     4e0: 9ad40b00     	udiv	x0, x24, x20
     4e4: d2800001     	mov	x1, #0
     4e8: 0f000417     	movi.2s	v23, #0
     4ec: d37df283     	lsl	x3, x20, #3
     4f0: d37df004     	lsl	x4, x0, #3
     4f4: 4f00e418     	movi.16b	v24, #0
     4f8: eb00003f     	cmp	x1, x0
     4fc: 54000863     	b.lo	0x608 <_mech_compact_closed_dynamic+0x608>
     500: b5000079     	cbnz	x25, 0x50c <_mech_compact_closed_dynamic+0x50c>
     504: f84a03e1     	ldur	x1, [sp, #160]
     508: 14000005     	b	0x51c <_mech_compact_closed_dynamic+0x51c>
     50c: f9400320     	ldr	x0, [x25]
     510: 91000400     	add	x0, x0, #1
     514: f9000320     	str	x0, [x25]
     518: f84a03e1     	ldur	x1, [sp, #160]
     51c: f84a03e1     	ldur	x1, [sp, #160]
     520: b5000061     	cbnz	x1, 0x52c <_mech_compact_closed_dynamic+0x52c>
     524: f84703e1     	ldur	x1, [sp, #112]
     528: 1400000d     	b	0x55c <_mech_compact_closed_dynamic+0x55c>
     52c: f9400020     	ldr	x0, [x1]
     530: d1000400     	sub	x0, x0, #1
     534: f9000020     	str	x0, [x1]
     538: b4000060     	cbz	x0, 0x544 <_mech_compact_closed_dynamic+0x544>
     53c: f84703e1     	ldur	x1, [sp, #112]
     540: 14000007     	b	0x55c <_mech_compact_closed_dynamic+0x55c>
     544: 90000002     	adrp	x2, 0x0 <_mech_compact_closed_dynamic+0x544>
     548: f9400042     	ldr	x2, [x2]
     54c: f84603e0     	ldur	x0, [sp, #96]
     550: d63f0040     	blr	x2
     554: b5003de0     	cbnz	x0, 0xd10 <_mech_compact_closed_dynamic+0xd10>
     558: f84703e1     	ldur	x1, [sp, #112]
     55c: b4000141     	cbz	x1, 0x584 <_mech_compact_closed_dynamic+0x584>
     560: f9400020     	ldr	x0, [x1]
     564: d1000400     	sub	x0, x0, #1
     568: f9000020     	str	x0, [x1]
     56c: b50000c0     	cbnz	x0, 0x584 <_mech_compact_closed_dynamic+0x584>
     570: 90000002     	adrp	x2, 0x0 <_mech_compact_closed_dynamic+0x570>
     574: f9400042     	ldr	x2, [x2]
     578: f84603e0     	ldur	x0, [sp, #96]
     57c: d63f0040     	blr	x2
     580: b5003c80     	cbnz	x0, 0xd10 <_mech_compact_closed_dynamic+0xd10>
     584: b5000079     	cbnz	x25, 0x590 <_mech_compact_closed_dynamic+0x590>
     588: f84683e2     	ldur	x2, [sp, #104]
     58c: 1400000f     	b	0x5c8 <_mech_compact_closed_dynamic+0x5c8>
     590: f9400320     	ldr	x0, [x25]
     594: 91000401     	add	x1, x0, #1
     598: f9000321     	str	x1, [x25]
     59c: f9000320     	str	x0, [x25]
     5a0: b4000060     	cbz	x0, 0x5ac <_mech_compact_closed_dynamic+0x5ac>
     5a4: f84683e2     	ldur	x2, [sp, #104]
     5a8: 14000008     	b	0x5c8 <_mech_compact_closed_dynamic+0x5c8>
     5ac: 90000002     	adrp	x2, 0x0 <_mech_compact_closed_dynamic+0x5ac>
     5b0: f9400042     	ldr	x2, [x2]
     5b4: f84603e0     	ldur	x0, [sp, #96]
     5b8: aa1903e1     	mov	x1, x25
     5bc: d63f0040     	blr	x2
     5c0: b5003960     	cbnz	x0, 0xcec <_mech_compact_closed_dynamic+0xcec>
     5c4: f84683e2     	ldur	x2, [sp, #104]
     5c8: f900005b     	str	x27, [x2]
     5cc: f9000458     	str	x24, [x2, #8]
     5d0: f900085a     	str	x26, [x2, #16]
     5d4: f9000c53     	str	x19, [x2, #24]
     5d8: f9001054     	str	x20, [x2, #32]
     5dc: f9001459     	str	x25, [x2, #40]
     5e0: d2800001     	mov	x1, #0
     5e4: aa0103e0     	mov	x0, x1
     5e8: 9102c3ff     	add	sp, sp, #176
     5ec: a8c153f3     	ldp	x19, x20, [sp], #16
     5f0: a8c15bf5     	ldp	x21, x22, [sp], #16
     5f4: a8c163f7     	ldp	x23, x24, [sp], #16
     5f8: a8c16bf9     	ldp	x25, x26, [sp], #16
     5fc: a8c173fb     	ldp	x27, x28, [sp], #16
     600: a8c17bfd     	ldp	x29, x30, [sp], #16
     604: d65f0fff     	retab
     608: f84683e2     	ldur	x2, [sp, #104]
     60c: cb010005     	sub	x5, x0, x1
     610: f10010bf     	cmp	x5, #4
     614: 54000dc2     	b.hs	0x7cc <_mech_compact_closed_dynamic+0x7cc>
     618: f10008bf     	cmp	x5, #2
     61c: 540005e2     	b.hs	0x6d8 <_mech_compact_closed_dynamic+0x6d8>
     620: d2800005     	mov	x5, #0
     624: eb1400bf     	cmp	x5, x20
     628: 54000083     	b.lo	0x638 <_mech_compact_closed_dynamic+0x638>
     62c: 91000421     	add	x1, x1, #1
     630: f80683e2     	stur	x2, [sp, #104]
     634: 17ffffb1     	b	0x4f8 <_mech_compact_closed_dynamic+0x4f8>
     638: cb05028b     	sub	x11, x20, x5
     63c: f100097f     	cmp	x11, #2
     640: 54000262     	b.hs	0x68c <_mech_compact_closed_dynamic+0x68c>
     644: d2800006     	mov	x6, #0
     648: 4eb71ee4     	mov.16b	v4, v23
     64c: eb1600df     	cmp	x6, x22
     650: 540000a3     	b.lo	0x664 <_mech_compact_closed_dynamic+0x664>
     654: 9b141426     	madd	x6, x1, x20, x5
     658: fc267b64     	str	d4, [x27, x6, lsl #3]
     65c: 910004a5     	add	x5, x5, #1
     660: 17fffff1     	b	0x624 <_mech_compact_closed_dynamic+0x624>
     664: 8b050ee7     	add	x7, x23, x5, lsl #3
     668: 9b037cc8     	mul	x8, x6, x3
     66c: fc6868f2     	ldr	d18, [x7, x8]
     670: 8b010ea7     	add	x7, x21, x1, lsl #3
     674: 9b047cc8     	mul	x8, x6, x4
     678: fc6868f3     	ldr	d19, [x7, x8]
     67c: 910004c6     	add	x6, x6, #1
     680: 1e720a72     	fmul	d18, d19, d18
     684: 1e722884     	fadd	d4, d4, d18
     688: 17fffff1     	b	0x64c <_mech_compact_closed_dynamic+0x64c>
     68c: d2800006     	mov	x6, #0
     690: 4eb81f14     	mov.16b	v20, v24
     694: eb1600df     	cmp	x6, x22
     698: 540000c3     	b.lo	0x6b0 <_mech_compact_closed_dynamic+0x6b0>
     69c: 9b141426     	madd	x6, x1, x20, x5
     6a0: d37df0c6     	lsl	x6, x6, #3
     6a4: 3ca66b74     	str	q20, [x27, x6]
     6a8: 910008a5     	add	x5, x5, #2
     6ac: 17ffffde     	b	0x624 <_mech_compact_closed_dynamic+0x624>
     6b0: 8b050ee7     	add	x7, x23, x5, lsl #3
     6b4: 9b037cc8     	mul	x8, x6, x3
     6b8: 3ce868f9     	ldr	q25, [x7, x8]
     6bc: 8b010ea7     	add	x7, x21, x1, lsl #3
     6c0: 9b041cc7     	madd	x7, x6, x4, x7
     6c4: 910004c6     	add	x6, x6, #1
     6c8: 4d40ccfa     	ld1r.2d	{ v26 }, [x7]
     6cc: 6e79df59     	fmul.2d	v25, v26, v25
     6d0: 4e79d694     	fadd.2d	v20, v20, v25
     6d4: 17fffff0     	b	0x694 <_mech_compact_closed_dynamic+0x694>
     6d8: d2800005     	mov	x5, #0
     6dc: eb1400bf     	cmp	x5, x20
     6e0: 54000083     	b.lo	0x6f0 <_mech_compact_closed_dynamic+0x6f0>
     6e4: 91000821     	add	x1, x1, #2
     6e8: f80683e2     	stur	x2, [sp, #104]
     6ec: 17ffff83     	b	0x4f8 <_mech_compact_closed_dynamic+0x4f8>
     6f0: cb050286     	sub	x6, x20, x5
     6f4: f10008df     	cmp	x6, #2
     6f8: 54000342     	b.hs	0x760 <_mech_compact_closed_dynamic+0x760>
     6fc: d2800006     	mov	x6, #0
     700: 4eb71ee0     	mov.16b	v0, v23
     704: 4eb71ee1     	mov.16b	v1, v23
     708: eb1600df     	cmp	x6, x22
     70c: 540000e3     	b.lo	0x728 <_mech_compact_closed_dynamic+0x728>
     710: 9b141426     	madd	x6, x1, x20, x5
     714: fc267b61     	str	d1, [x27, x6, lsl #3]
     718: 8b1400c6     	add	x6, x6, x20
     71c: fc267b60     	str	d0, [x27, x6, lsl #3]
     720: 910004a5     	add	x5, x5, #1
     724: 17ffffee     	b	0x6dc <_mech_compact_closed_dynamic+0x6dc>
     728: 8b050ee7     	add	x7, x23, x5, lsl #3
     72c: 9b037cc8     	mul	x8, x6, x3
     730: fc6868e2     	ldr	d2, [x7, x8]
     734: 8b010ea7     	add	x7, x21, x1, lsl #3
     738: 9b047cc8     	mul	x8, x6, x4
     73c: fc6868e3     	ldr	d3, [x7, x8]
     740: 910020e7     	add	x7, x7, #8
     744: fc6868e4     	ldr	d4, [x7, x8]
     748: 910004c6     	add	x6, x6, #1
     74c: 1e620863     	fmul	d3, d3, d2
     750: 1e632821     	fadd	d1, d1, d3
     754: 1e620882     	fmul	d2, d4, d2
     758: 1e622800     	fadd	d0, d0, d2
     75c: 17ffffeb     	b	0x708 <_mech_compact_closed_dynamic+0x708>
     760: d2800006     	mov	x6, #0
     764: 4eb81f02     	mov.16b	v2, v24
     768: 4eb81f03     	mov.16b	v3, v24
     76c: eb1600df     	cmp	x6, x22
     770: 54000123     	b.lo	0x794 <_mech_compact_closed_dynamic+0x794>
     774: 9b141426     	madd	x6, x1, x20, x5
     778: d37df0c7     	lsl	x7, x6, #3
     77c: 3ca76b62     	str	q2, [x27, x7]
     780: 8b1400c6     	add	x6, x6, x20
     784: d37df0c6     	lsl	x6, x6, #3
     788: 3ca66b63     	str	q3, [x27, x6]
     78c: 910008a5     	add	x5, x5, #2
     790: 17ffffd3     	b	0x6dc <_mech_compact_closed_dynamic+0x6dc>
     794: 8b050ee7     	add	x7, x23, x5, lsl #3
     798: 9b037cc8     	mul	x8, x6, x3
     79c: 3ce868e0     	ldr	q0, [x7, x8]
     7a0: 8b010ea7     	add	x7, x21, x1, lsl #3
     7a4: 9b041cc8     	madd	x8, x6, x4, x7
     7a8: 91002107     	add	x7, x8, #8
     7ac: 910004c6     	add	x6, x6, #1
     7b0: 4d40cd01     	ld1r.2d	{ v1 }, [x8]
     7b4: 6e60dc21     	fmul.2d	v1, v1, v0
     7b8: 4e61d442     	fadd.2d	v2, v2, v1
     7bc: 4d40cce1     	ld1r.2d	{ v1 }, [x7]
     7c0: 6e60dc20     	fmul.2d	v0, v1, v0
     7c4: 4e60d463     	fadd.2d	v3, v3, v0
     7c8: 17ffffe9     	b	0x76c <_mech_compact_closed_dynamic+0x76c>
     7cc: d280000d     	mov	x13, #0
     7d0: eb1401bf     	cmp	x13, x20
     7d4: 54000083     	b.lo	0x7e4 <_mech_compact_closed_dynamic+0x7e4>
     7d8: 91001021     	add	x1, x1, #4
     7dc: f80683e2     	stur	x2, [sp, #104]
     7e0: 17ffff46     	b	0x4f8 <_mech_compact_closed_dynamic+0x4f8>
     7e4: cb0d0285     	sub	x5, x20, x13
     7e8: f10008bf     	cmp	x5, #2
     7ec: 54000502     	b.hs	0x88c <_mech_compact_closed_dynamic+0x88c>
     7f0: d2800005     	mov	x5, #0
     7f4: 4eb71ee0     	mov.16b	v0, v23
     7f8: 4eb71ee1     	mov.16b	v1, v23
     7fc: 4eb71ee2     	mov.16b	v2, v23
     800: 4eb71eff     	mov.16b	v31, v23
     804: eb1600bf     	cmp	x5, x22
     808: 54000163     	b.lo	0x834 <_mech_compact_closed_dynamic+0x834>
     80c: 9b143425     	madd	x5, x1, x20, x13
     810: fc257b7f     	str	d31, [x27, x5, lsl #3]
     814: 8b1400a5     	add	x5, x5, x20
     818: fc257b62     	str	d2, [x27, x5, lsl #3]
     81c: 8b1400a5     	add	x5, x5, x20
     820: fc257b61     	str	d1, [x27, x5, lsl #3]
     824: 8b1400a5     	add	x5, x5, x20
     828: fc257b60     	str	d0, [x27, x5, lsl #3]
     82c: 910005ad     	add	x13, x13, #1
     830: 17ffffe8     	b	0x7d0 <_mech_compact_closed_dynamic+0x7d0>
     834: 8b0d0ee6     	add	x6, x23, x13, lsl #3
     838: 9b037ca7     	mul	x7, x5, x3
     83c: fc6768c3     	ldr	d3, [x6, x7]
     840: 8b010ea6     	add	x6, x21, x1, lsl #3
     844: 9b047ca7     	mul	x7, x5, x4
     848: fc6768c4     	ldr	d4, [x6, x7]
     84c: 910020c8     	add	x8, x6, #8
     850: fc676905     	ldr	d5, [x8, x7]
     854: 910040c8     	add	x8, x6, #16
     858: fc676906     	ldr	d6, [x8, x7]
     85c: 910060c6     	add	x6, x6, #24
     860: fc6768c7     	ldr	d7, [x6, x7]
     864: 910004a5     	add	x5, x5, #1
     868: 1e630884     	fmul	d4, d4, d3
     86c: 1e642bff     	fadd	d31, d31, d4
     870: 1e6308a4     	fmul	d4, d5, d3
     874: 1e642842     	fadd	d2, d2, d4
     878: 1e6308c4     	fmul	d4, d6, d3
     87c: 1e642821     	fadd	d1, d1, d4
     880: 1e6308e3     	fmul	d3, d7, d3
     884: 1e632800     	fadd	d0, d0, d3
     888: 17ffffdf     	b	0x804 <_mech_compact_closed_dynamic+0x804>
     88c: d2800005     	mov	x5, #0
     890: 4eb81f00     	mov.16b	v0, v24
     894: 4eb81f01     	mov.16b	v1, v24
     898: 4eb81f02     	mov.16b	v2, v24
     89c: 4eb81f03     	mov.16b	v3, v24
     8a0: eb1600bf     	cmp	x5, x22
     8a4: 540001e3     	b.lo	0x8e0 <_mech_compact_closed_dynamic+0x8e0>
     8a8: 9b143425     	madd	x5, x1, x20, x13
     8ac: d37df0a6     	lsl	x6, x5, #3
     8b0: 3ca66b63     	str	q3, [x27, x6]
     8b4: 8b1400a5     	add	x5, x5, x20
     8b8: d37df0a6     	lsl	x6, x5, #3
     8bc: 3ca66b60     	str	q0, [x27, x6]
     8c0: 8b1400a5     	add	x5, x5, x20
     8c4: d37df0a6     	lsl	x6, x5, #3
     8c8: 3ca66b61     	str	q1, [x27, x6]
     8cc: 8b1400a5     	add	x5, x5, x20
     8d0: d37df0a5     	lsl	x5, x5, #3
     8d4: 3ca56b62     	str	q2, [x27, x5]
     8d8: 910009ad     	add	x13, x13, #2
     8dc: 17ffffbd     	b	0x7d0 <_mech_compact_closed_dynamic+0x7d0>
     8e0: 8b0d0ee6     	add	x6, x23, x13, lsl #3
     8e4: 9b037ca7     	mul	x7, x5, x3
     8e8: 3ce768c5     	ldr	q5, [x6, x7]
     8ec: 8b010ea6     	add	x6, x21, x1, lsl #3
     8f0: 9b0418a9     	madd	x9, x5, x4, x6
     8f4: 91002128     	add	x8, x9, #8
     8f8: 91004127     	add	x7, x9, #16
     8fc: 91006126     	add	x6, x9, #24
     900: 910004a5     	add	x5, x5, #1
     904: 4d40cd26     	ld1r.2d	{ v6 }, [x9]
     908: 6e65dcc6     	fmul.2d	v6, v6, v5
     90c: 4e66d463     	fadd.2d	v3, v3, v6
     910: 4d40cd06     	ld1r.2d	{ v6 }, [x8]
     914: 6e65dcc6     	fmul.2d	v6, v6, v5
     918: 4e66d400     	fadd.2d	v0, v0, v6
     91c: 4d40cce6     	ld1r.2d	{ v6 }, [x7]
     920: 6e65dcc6     	fmul.2d	v6, v6, v5
     924: 4e66d421     	fadd.2d	v1, v1, v6
     928: 4d40ccc6     	ld1r.2d	{ v6 }, [x6]
     92c: 6e65dcc5     	fmul.2d	v5, v6, v5
     930: 4e65d442     	fadd.2d	v2, v2, v5
     934: 17ffffdb     	b	0x8a0 <_mech_compact_closed_dynamic+0x8a0>
     938: f80703e1     	stur	x1, [sp, #112]
     93c: f84903ee     	ldur	x14, [sp, #144]
     940: f84883e6     	ldur	x6, [sp, #136]
     944: f84783e5     	ldur	x5, [sp, #120]
     948: f84683e2     	ldur	x2, [sp, #104]
     94c: f84983e1     	ldur	x1, [sp, #152]
     950: cb030007     	sub	x7, x0, x3
     954: f10010ff     	cmp	x7, #4
     958: 54000f42     	b.hs	0xb40 <_mech_compact_closed_dynamic+0xb40>
     95c: f10008ff     	cmp	x7, #2
     960: 540006a2     	b.hs	0xa34 <_mech_compact_closed_dynamic+0xa34>
     964: d2800007     	mov	x7, #0
     968: eb1400ff     	cmp	x7, x20
     96c: 54000123     	b.lo	0x990 <_mech_compact_closed_dynamic+0x990>
     970: 91000463     	add	x3, x3, #1
     974: f80983e1     	stur	x1, [sp, #152]
     978: f80903ee     	stur	x14, [sp, #144]
     97c: f80883e6     	stur	x6, [sp, #136]
     980: f80783e5     	stur	x5, [sp, #120]
     984: f80683e2     	stur	x2, [sp, #104]
     988: f84703e1     	ldur	x1, [sp, #112]
     98c: 17fffe54     	b	0x2dc <_mech_compact_closed_dynamic+0x2dc>
     990: cb07028f     	sub	x15, x20, x7
     994: f10009ff     	cmp	x15, #2
     998: 54000262     	b.hs	0x9e4 <_mech_compact_closed_dynamic+0x9e4>
     99c: d2800008     	mov	x8, #0
     9a0: 0f000400     	movi.2s	v0, #0
     9a4: eb13011f     	cmp	x8, x19
     9a8: 540000a3     	b.lo	0x9bc <_mech_compact_closed_dynamic+0x9bc>
     9ac: 9b141c68     	madd	x8, x3, x20, x7
     9b0: fc287ae0     	str	d0, [x23, x8, lsl #3]
     9b4: 910004e7     	add	x7, x7, #1
     9b8: 17ffffec     	b	0x968 <_mech_compact_closed_dynamic+0x968>
     9bc: 8b070f89     	add	x9, x28, x7, lsl #3
     9c0: 9b047d0a     	mul	x10, x8, x4
     9c4: fc6a6936     	ldr	d22, [x9, x10]
     9c8: 9b137c69     	mul	x9, x3, x19
     9cc: 8b090ea9     	add	x9, x21, x9, lsl #3
     9d0: fc687937     	ldr	d23, [x9, x8, lsl #3]
     9d4: 91000508     	add	x8, x8, #1
     9d8: 1e760af6     	fmul	d22, d23, d22
     9dc: 1e762800     	fadd	d0, d0, d22
     9e0: 17fffff1     	b	0x9a4 <_mech_compact_closed_dynamic+0x9a4>
     9e4: d2800008     	mov	x8, #0
     9e8: 4eb91f24     	mov.16b	v4, v25
     9ec: eb13011f     	cmp	x8, x19
     9f0: 540000c3     	b.lo	0xa08 <_mech_compact_closed_dynamic+0xa08>
     9f4: 9b141c68     	madd	x8, x3, x20, x7
     9f8: d37df108     	lsl	x8, x8, #3
     9fc: 3ca86ae4     	str	q4, [x23, x8]
     a00: 910008e7     	add	x7, x7, #2
     a04: 17ffffd9     	b	0x968 <_mech_compact_closed_dynamic+0x968>
     a08: 8b070f89     	add	x9, x28, x7, lsl #3
     a0c: 9b047d0a     	mul	x10, x8, x4
     a10: 3cea693c     	ldr	q28, [x9, x10]
     a14: 9b137c69     	mul	x9, x3, x19
     a18: 8b090ea9     	add	x9, x21, x9, lsl #3
     a1c: 8b080d29     	add	x9, x9, x8, lsl #3
     a20: 91000508     	add	x8, x8, #1
     a24: 4d40cd3d     	ld1r.2d	{ v29 }, [x9]
     a28: 6e7cdfbc     	fmul.2d	v28, v29, v28
     a2c: 4e7cd484     	fadd.2d	v4, v4, v28
     a30: 17ffffef     	b	0x9ec <_mech_compact_closed_dynamic+0x9ec>
     a34: d280000d     	mov	x13, #0
     a38: eb1401bf     	cmp	x13, x20
     a3c: 54000123     	b.lo	0xa60 <_mech_compact_closed_dynamic+0xa60>
     a40: 91000863     	add	x3, x3, #2
     a44: f80983e1     	stur	x1, [sp, #152]
     a48: f80903ee     	stur	x14, [sp, #144]
     a4c: f80883e6     	stur	x6, [sp, #136]
     a50: f80783e5     	stur	x5, [sp, #120]
     a54: f80683e2     	stur	x2, [sp, #104]
     a58: f84703e1     	ldur	x1, [sp, #112]
     a5c: 17fffe20     	b	0x2dc <_mech_compact_closed_dynamic+0x2dc>
     a60: cb0d0287     	sub	x7, x20, x13
     a64: f10008ff     	cmp	x7, #2
     a68: 54000342     	b.hs	0xad0 <_mech_compact_closed_dynamic+0xad0>
     a6c: d2800007     	mov	x7, #0
     a70: 0f00041c     	movi.2s	v28, #0
     a74: 4ebc1f9f     	mov.16b	v31, v28
     a78: eb1300ff     	cmp	x7, x19
     a7c: 540000e3     	b.lo	0xa98 <_mech_compact_closed_dynamic+0xa98>
     a80: 9b143467     	madd	x7, x3, x20, x13
     a84: fc277afc     	str	d28, [x23, x7, lsl #3]
     a88: 8b1400e7     	add	x7, x7, x20
     a8c: fc277aff     	str	d31, [x23, x7, lsl #3]
     a90: 910005ad     	add	x13, x13, #1
     a94: 17ffffe9     	b	0xa38 <_mech_compact_closed_dynamic+0xa38>
     a98: 8b0d0f88     	add	x8, x28, x13, lsl #3
     a9c: 9b047ce9     	mul	x9, x7, x4
     aa0: fc696900     	ldr	d0, [x8, x9]
     aa4: 9b137c68     	mul	x8, x3, x19
     aa8: 8b080ea8     	add	x8, x21, x8, lsl #3
     aac: 8b070d09     	add	x9, x8, x7, lsl #3
     ab0: fc677902     	ldr	d2, [x8, x7, lsl #3]
     ab4: fc737921     	ldr	d1, [x9, x19, lsl #3]
     ab8: 910004e7     	add	x7, x7, #1
     abc: 1e600842     	fmul	d2, d2, d0
     ac0: 1e622b9c     	fadd	d28, d28, d2
     ac4: 1e600820     	fmul	d0, d1, d0
     ac8: 1e602bff     	fadd	d31, d31, d0
     acc: 17ffffeb     	b	0xa78 <_mech_compact_closed_dynamic+0xa78>
     ad0: d2800007     	mov	x7, #0
     ad4: 4eb91f20     	mov.16b	v0, v25
     ad8: 4eb91f21     	mov.16b	v1, v25
     adc: eb1300ff     	cmp	x7, x19
     ae0: 54000123     	b.lo	0xb04 <_mech_compact_closed_dynamic+0xb04>
     ae4: 9b143467     	madd	x7, x3, x20, x13
     ae8: d37df0e8     	lsl	x8, x7, #3
     aec: 3ca86ae1     	str	q1, [x23, x8]
     af0: 8b1400e7     	add	x7, x7, x20
     af4: d37df0e7     	lsl	x7, x7, #3
     af8: 3ca76ae0     	str	q0, [x23, x7]
     afc: 910009ad     	add	x13, x13, #2
     b00: 17ffffce     	b	0xa38 <_mech_compact_closed_dynamic+0xa38>
     b04: 8b0d0f88     	add	x8, x28, x13, lsl #3
     b08: 9b047ce9     	mul	x9, x7, x4
     b0c: 3ce96902     	ldr	q2, [x8, x9]
     b10: 9b137c68     	mul	x8, x3, x19
     b14: 8b080ea8     	add	x8, x21, x8, lsl #3
     b18: 8b070d09     	add	x9, x8, x7, lsl #3
     b1c: 8b130d28     	add	x8, x9, x19, lsl #3
     b20: 910004e7     	add	x7, x7, #1
     b24: 4d40cd23     	ld1r.2d	{ v3 }, [x9]
     b28: 6e62dc63     	fmul.2d	v3, v3, v2
     b2c: 4e63d421     	fadd.2d	v1, v1, v3
     b30: 4d40cd03     	ld1r.2d	{ v3 }, [x8]
     b34: 6e62dc62     	fmul.2d	v2, v3, v2
     b38: 4e62d400     	fadd.2d	v0, v0, v2
     b3c: 17ffffe8     	b	0xadc <_mech_compact_closed_dynamic+0xadc>
     b40: d2800007     	mov	x7, #0
     b44: eb1400ff     	cmp	x7, x20
     b48: 54000123     	b.lo	0xb6c <_mech_compact_closed_dynamic+0xb6c>
     b4c: 91001063     	add	x3, x3, #4
     b50: f80983e1     	stur	x1, [sp, #152]
     b54: f80903ee     	stur	x14, [sp, #144]
     b58: f80883e6     	stur	x6, [sp, #136]
     b5c: f80783e5     	stur	x5, [sp, #120]
     b60: f80683e2     	stur	x2, [sp, #104]
     b64: f84703e1     	ldur	x1, [sp, #112]
     b68: 17fffddd     	b	0x2dc <_mech_compact_closed_dynamic+0x2dc>
     b6c: cb070288     	sub	x8, x20, x7
     b70: f100091f     	cmp	x8, #2
     b74: 54000502     	b.hs	0xc14 <_mech_compact_closed_dynamic+0xc14>
     b78: d280000f     	mov	x15, #0
     b7c: 0f000411     	movi.2s	v17, #0
     b80: 4eb11e34     	mov.16b	v20, v17
     b84: 4eb11e35     	mov.16b	v21, v17
     b88: 4eb11e36     	mov.16b	v22, v17
     b8c: eb1301ff     	cmp	x15, x19
     b90: 54000163     	b.lo	0xbbc <_mech_compact_closed_dynamic+0xbbc>
     b94: 9b141c68     	madd	x8, x3, x20, x7
     b98: fc287af1     	str	d17, [x23, x8, lsl #3]
     b9c: 8b140108     	add	x8, x8, x20
     ba0: fc287af4     	str	d20, [x23, x8, lsl #3]
     ba4: 8b140108     	add	x8, x8, x20
     ba8: fc287af5     	str	d21, [x23, x8, lsl #3]
     bac: 8b140108     	add	x8, x8, x20
     bb0: fc287af6     	str	d22, [x23, x8, lsl #3]
     bb4: 910004e7     	add	x7, x7, #1
     bb8: 17ffffe3     	b	0xb44 <_mech_compact_closed_dynamic+0xb44>
     bbc: 8b070f88     	add	x8, x28, x7, lsl #3
     bc0: 9b047de9     	mul	x9, x15, x4
     bc4: fc696900     	ldr	d0, [x8, x9]
     bc8: 9b137c68     	mul	x8, x3, x19
     bcc: 8b080ea9     	add	x9, x21, x8, lsl #3
     bd0: 8b0f0d28     	add	x8, x9, x15, lsl #3
     bd4: fc6f7922     	ldr	d2, [x9, x15, lsl #3]
     bd8: 8b130d09     	add	x9, x8, x19, lsl #3
     bdc: fc737903     	ldr	d3, [x8, x19, lsl #3]
     be0: 8b130d28     	add	x8, x9, x19, lsl #3
     be4: fc737924     	ldr	d4, [x9, x19, lsl #3]
     be8: fc737901     	ldr	d1, [x8, x19, lsl #3]
     bec: 910005ef     	add	x15, x15, #1
     bf0: 1e600842     	fmul	d2, d2, d0
     bf4: 1e622a31     	fadd	d17, d17, d2
     bf8: 1e600862     	fmul	d2, d3, d0
     bfc: 1e622a94     	fadd	d20, d20, d2
     c00: 1e600882     	fmul	d2, d4, d0
     c04: 1e622ab5     	fadd	d21, d21, d2
     c08: 1e600820     	fmul	d0, d1, d0
     c0c: 1e602ad6     	fadd	d22, d22, d0
     c10: 17ffffdf     	b	0xb8c <_mech_compact_closed_dynamic+0xb8c>
     c14: d2800008     	mov	x8, #0
     c18: 4eb91f20     	mov.16b	v0, v25
     c1c: 4eb91f21     	mov.16b	v1, v25
     c20: 4eb91f22     	mov.16b	v2, v25
     c24: 4eb91f23     	mov.16b	v3, v25
     c28: eb13011f     	cmp	x8, x19
     c2c: 540001e3     	b.lo	0xc68 <_mech_compact_closed_dynamic+0xc68>
     c30: 9b141c68     	madd	x8, x3, x20, x7
     c34: d37df109     	lsl	x9, x8, #3
     c38: 3ca96ae3     	str	q3, [x23, x9]
     c3c: 8b140108     	add	x8, x8, x20
     c40: d37df109     	lsl	x9, x8, #3
     c44: 3ca96ae2     	str	q2, [x23, x9]
     c48: 8b140108     	add	x8, x8, x20
     c4c: d37df109     	lsl	x9, x8, #3
     c50: 3ca96ae1     	str	q1, [x23, x9]
     c54: 8b140108     	add	x8, x8, x20
     c58: d37df108     	lsl	x8, x8, #3
     c5c: 3ca86ae0     	str	q0, [x23, x8]
     c60: 910008e7     	add	x7, x7, #2
     c64: 17ffffb8     	b	0xb44 <_mech_compact_closed_dynamic+0xb44>
     c68: 8b070f89     	add	x9, x28, x7, lsl #3
     c6c: 9b047d0a     	mul	x10, x8, x4
     c70: 3cea6930     	ldr	q16, [x9, x10]
     c74: 9b137c69     	mul	x9, x3, x19
     c78: 8b090ea9     	add	x9, x21, x9, lsl #3
     c7c: 8b080d2c     	add	x12, x9, x8, lsl #3
     c80: 8b130d8b     	add	x11, x12, x19, lsl #3
     c84: 8b130d6a     	add	x10, x11, x19, lsl #3
     c88: 8b130d49     	add	x9, x10, x19, lsl #3
     c8c: 91000508     	add	x8, x8, #1
     c90: 4d40cd91     	ld1r.2d	{ v17 }, [x12]
     c94: 6e70de31     	fmul.2d	v17, v17, v16
     c98: 4e71d463     	fadd.2d	v3, v3, v17
     c9c: 4d40cd71     	ld1r.2d	{ v17 }, [x11]
     ca0: 6e70de31     	fmul.2d	v17, v17, v16
     ca4: 4e71d442     	fadd.2d	v2, v2, v17
     ca8: 4d40cd51     	ld1r.2d	{ v17 }, [x10]
     cac: 6e70de31     	fmul.2d	v17, v17, v16
     cb0: 4e71d421     	fadd.2d	v1, v1, v17
     cb4: 4d40cd31     	ld1r.2d	{ v17 }, [x9]
     cb8: 6e70de30     	fmul.2d	v16, v17, v16
     cbc: 4e70d400     	fadd.2d	v0, v0, v16
     cc0: 17ffffda     	b	0xc28 <_mech_compact_closed_dynamic+0xc28>
     cc4: d2800041     	mov	x1, #2
     cc8: 9102c3ff     	add	sp, sp, #176
     ccc: a8c153f3     	ldp	x19, x20, [sp], #16
     cd0: a8c15bf5     	ldp	x21, x22, [sp], #16
     cd4: a8c163f7     	ldp	x23, x24, [sp], #16
     cd8: a8c16bf9     	ldp	x25, x26, [sp], #16
     cdc: a8c173fb     	ldp	x27, x28, [sp], #16
     ce0: a8c17bfd     	ldp	x29, x30, [sp], #16
     ce4: d65f0fff     	retab
     ce8: 14000013     	b	0xd34 <_mech_compact_closed_dynamic+0xd34>
     cec: d28000a1     	mov	x1, #5
     cf0: 9102c3ff     	add	sp, sp, #176
     cf4: a8c153f3     	ldp	x19, x20, [sp], #16
     cf8: a8c15bf5     	ldp	x21, x22, [sp], #16
     cfc: a8c163f7     	ldp	x23, x24, [sp], #16
     d00: a8c16bf9     	ldp	x25, x26, [sp], #16
     d04: a8c173fb     	ldp	x27, x28, [sp], #16
     d08: a8c17bfd     	ldp	x29, x30, [sp], #16
     d0c: d65f0fff     	retab
     d10: d2800081     	mov	x1, #4
     d14: 9102c3ff     	add	sp, sp, #176
     d18: a8c153f3     	ldp	x19, x20, [sp], #16
     d1c: a8c15bf5     	ldp	x21, x22, [sp], #16
     d20: a8c163f7     	ldp	x23, x24, [sp], #16
     d24: a8c16bf9     	ldp	x25, x26, [sp], #16
     d28: a8c173fb     	ldp	x27, x28, [sp], #16
     d2c: a8c17bfd     	ldp	x29, x30, [sp], #16
     d30: d65f0fff     	retab
     d34: d2800061     	mov	x1, #3
     d38: 9102c3ff     	add	sp, sp, #176
     d3c: a8c153f3     	ldp	x19, x20, [sp], #16
     d40: a8c15bf5     	ldp	x21, x22, [sp], #16
     d44: a8c163f7     	ldp	x23, x24, [sp], #16
     d48: a8c16bf9     	ldp	x25, x26, [sp], #16
     d4c: a8c173fb     	ldp	x27, x28, [sp], #16
     d50: a8c17bfd     	ldp	x29, x30, [sp], #16
     d54: d65f0fff     	retab
     d58: 0000c11f     	udf	#49439
     d5c: 0000c11f     	udf	#49439
		...

0000000000000d80 <_mech_compact_f64_products>:
     d80: d503237f     	pacibsp
     d84: a9bf7bfd     	stp	x29, x30, [sp, #-16]!
     d88: 910003fd     	mov	x29, sp
     d8c: f81f0ff3     	str	x19, [sp, #-16]!
     d90: d1400bff     	sub	sp, sp, #2, lsl #12     ; =8192
     d94: f9400013     	ldr	x19, [x0]
     d98: aa0003e2     	mov	x2, x0
     d9c: f9400443     	ldr	x3, [x2, #8]
     da0: f9400846     	ldr	x6, [x2, #16]
     da4: f9400c44     	ldr	x4, [x2, #24]
     da8: f9401045     	ldr	x5, [x2, #32]
     dac: f10000df     	cmp	x6, #0
     db0: 54000120     	b.eq	0xdd4 <_mech_compact_f64_products+0x54>
     db4: b40035c4     	cbz	x4, 0x146c <_mech_compact_f64_products+0x6ec>
     db8: 9ac408c6     	udiv	x6, x6, x4
     dbc: d280000d     	mov	x13, #0
     dc0: 910003e7     	mov	x7, sp
     dc4: d37df088     	lsl	x8, x4, #3
     dc8: 4f00e417     	movi.16b	v23, #0
     dcc: eb0601bf     	cmp	x13, x6
     dd0: 54001b83     	b.lo	0x1140 <_mech_compact_f64_products+0x3c0>
     dd4: f9401444     	ldr	x4, [x2, #40]
     dd8: f9401843     	ldr	x3, [x2, #48]
     ddc: f9401c42     	ldr	x2, [x2, #56]
     de0: f100009f     	cmp	x4, #0
     de4: 54000160     	b.eq	0xe10 <_mech_compact_f64_products+0x90>
     de8: b4003443     	cbz	x3, 0x1470 <_mech_compact_f64_products+0x6f0>
     dec: 9ac30884     	udiv	x4, x4, x3
     df0: d2800005     	mov	x5, #0
     df4: 0f00041f     	movi.2s	v31, #0
     df8: 910003e6     	mov	x6, sp
     dfc: d37df067     	lsl	x7, x3, #3
     e00: d37df088     	lsl	x8, x4, #3
     e04: 4f00e400     	movi.16b	v0, #0
     e08: eb0400bf     	cmp	x5, x4
     e0c: 540000a3     	b.lo	0xe20 <_mech_compact_f64_products+0xa0>
     e10: 91400bff     	add	sp, sp, #2, lsl #12     ; =8192
     e14: f84107f3     	ldr	x19, [sp], #16
     e18: a8c17bfd     	ldp	x29, x30, [sp], #16
     e1c: d65f0fff     	retab
     e20: cb050089     	sub	x9, x4, x5
     e24: f100113f     	cmp	x9, #4
     e28: 54000d82     	b.hs	0xfd8 <_mech_compact_f64_products+0x258>
     e2c: f100093f     	cmp	x9, #2
     e30: 540005c2     	b.hs	0xee8 <_mech_compact_f64_products+0x168>
     e34: d2800009     	mov	x9, #0
     e38: eb03013f     	cmp	x9, x3
     e3c: 54000063     	b.lo	0xe48 <_mech_compact_f64_products+0xc8>
     e40: 910004a5     	add	x5, x5, #1
     e44: 17fffff1     	b	0xe08 <_mech_compact_f64_products+0x88>
     e48: cb090060     	sub	x0, x3, x9
     e4c: f100081f     	cmp	x0, #2
     e50: 54000262     	b.hs	0xe9c <_mech_compact_f64_products+0x11c>
     e54: d280000a     	mov	x10, #0
     e58: 4ebf1fe1     	mov.16b	v1, v31
     e5c: eb02015f     	cmp	x10, x2
     e60: 540000a3     	b.lo	0xe74 <_mech_compact_f64_products+0xf4>
     e64: 9b0324a0     	madd	x0, x5, x3, x9
     e68: fc207821     	str	d1, [x1, x0, lsl #3]
     e6c: 91000529     	add	x9, x9, #1
     e70: 17fffff2     	b	0xe38 <_mech_compact_f64_products+0xb8>
     e74: 8b090ccb     	add	x11, x6, x9, lsl #3
     e78: 9b077d40     	mul	x0, x10, x7
     e7c: fc606962     	ldr	d2, [x11, x0]
     e80: 8b050e6b     	add	x11, x19, x5, lsl #3
     e84: 9b087d40     	mul	x0, x10, x8
     e88: fc606963     	ldr	d3, [x11, x0]
     e8c: 9100054a     	add	x10, x10, #1
     e90: 1e620862     	fmul	d2, d3, d2
     e94: 1e622821     	fadd	d1, d1, d2
     e98: 17fffff1     	b	0xe5c <_mech_compact_f64_products+0xdc>
     e9c: d280000a     	mov	x10, #0
     ea0: 4ea01c01     	mov.16b	v1, v0
     ea4: eb02015f     	cmp	x10, x2
     ea8: 540000c3     	b.lo	0xec0 <_mech_compact_f64_products+0x140>
     eac: 9b0324a0     	madd	x0, x5, x3, x9
     eb0: d37df000     	lsl	x0, x0, #3
     eb4: 3ca06821     	str	q1, [x1, x0]
     eb8: 91000929     	add	x9, x9, #2
     ebc: 17ffffdf     	b	0xe38 <_mech_compact_f64_products+0xb8>
     ec0: 8b090ccb     	add	x11, x6, x9, lsl #3
     ec4: 9b077d40     	mul	x0, x10, x7
     ec8: 3ce06962     	ldr	q2, [x11, x0]
     ecc: 8b050e60     	add	x0, x19, x5, lsl #3
     ed0: 9b08014b     	madd	x11, x10, x8, x0
     ed4: 9100054a     	add	x10, x10, #1
     ed8: 4d40cd63     	ld1r.2d	{ v3 }, [x11]
     edc: 6e62dc62     	fmul.2d	v2, v3, v2
     ee0: 4e62d421     	fadd.2d	v1, v1, v2
     ee4: 17fffff0     	b	0xea4 <_mech_compact_f64_products+0x124>
     ee8: d2800009     	mov	x9, #0
     eec: eb03013f     	cmp	x9, x3
     ef0: 54000063     	b.lo	0xefc <_mech_compact_f64_products+0x17c>
     ef4: 910008a5     	add	x5, x5, #2
     ef8: 17ffffc4     	b	0xe08 <_mech_compact_f64_products+0x88>
     efc: cb090060     	sub	x0, x3, x9
     f00: f100081f     	cmp	x0, #2
     f04: 54000342     	b.hs	0xf6c <_mech_compact_f64_products+0x1ec>
     f08: d280000e     	mov	x14, #0
     f0c: 4ebf1ff1     	mov.16b	v17, v31
     f10: 4ebf1ff2     	mov.16b	v18, v31
     f14: eb0201df     	cmp	x14, x2
     f18: 540000e3     	b.lo	0xf34 <_mech_compact_f64_products+0x1b4>
     f1c: 9b0324aa     	madd	x10, x5, x3, x9
     f20: fc2a7831     	str	d17, [x1, x10, lsl #3]
     f24: 8b03014a     	add	x10, x10, x3
     f28: fc2a7832     	str	d18, [x1, x10, lsl #3]
     f2c: 91000529     	add	x9, x9, #1
     f30: 17ffffef     	b	0xeec <_mech_compact_f64_products+0x16c>
     f34: 8b090cca     	add	x10, x6, x9, lsl #3
     f38: 9b077dcb     	mul	x11, x14, x7
     f3c: fc6b6947     	ldr	d7, [x10, x11]
     f40: 8b050e6a     	add	x10, x19, x5, lsl #3
     f44: 9b087dcb     	mul	x11, x14, x8
     f48: fc6b6950     	ldr	d16, [x10, x11]
     f4c: 9100214a     	add	x10, x10, #8
     f50: fc6b6953     	ldr	d19, [x10, x11]
     f54: 910005ce     	add	x14, x14, #1
     f58: 1e670a10     	fmul	d16, d16, d7
     f5c: 1e702a31     	fadd	d17, d17, d16
     f60: 1e670a67     	fmul	d7, d19, d7
     f64: 1e672a52     	fadd	d18, d18, d7
     f68: 17ffffeb     	b	0xf14 <_mech_compact_f64_products+0x194>
     f6c: d280000a     	mov	x10, #0
     f70: 4ea01c01     	mov.16b	v1, v0
     f74: 4ea01c02     	mov.16b	v2, v0
     f78: eb02015f     	cmp	x10, x2
     f7c: 54000123     	b.lo	0xfa0 <_mech_compact_f64_products+0x220>
     f80: 9b0324ab     	madd	x11, x5, x3, x9
     f84: d37df16c     	lsl	x12, x11, #3
     f88: 3cac6822     	str	q2, [x1, x12]
     f8c: 8b03016c     	add	x12, x11, x3
     f90: d37df18c     	lsl	x12, x12, #3
     f94: 3cac6821     	str	q1, [x1, x12]
     f98: 91000929     	add	x9, x9, #2
     f9c: 17ffffd4     	b	0xeec <_mech_compact_f64_products+0x16c>
     fa0: 8b090cce     	add	x14, x6, x9, lsl #3
     fa4: 9b077d4f     	mul	x15, x10, x7
     fa8: 3cef69d0     	ldr	q16, [x14, x15]
     fac: 8b050e6e     	add	x14, x19, x5, lsl #3
     fb0: 9b08394f     	madd	x15, x10, x8, x14
     fb4: 910021ee     	add	x14, x15, #8
     fb8: 9100054a     	add	x10, x10, #1
     fbc: 4d40cdf1     	ld1r.2d	{ v17 }, [x15]
     fc0: 6e70de31     	fmul.2d	v17, v17, v16
     fc4: 4e71d442     	fadd.2d	v2, v2, v17
     fc8: 4d40cdd1     	ld1r.2d	{ v17 }, [x14]
     fcc: 6e70de30     	fmul.2d	v16, v17, v16
     fd0: 4e70d421     	fadd.2d	v1, v1, v16
     fd4: 17ffffe9     	b	0xf78 <_mech_compact_f64_products+0x1f8>
     fd8: d2800009     	mov	x9, #0
     fdc: eb03013f     	cmp	x9, x3
     fe0: 54000063     	b.lo	0xfec <_mech_compact_f64_products+0x26c>
     fe4: 910010a5     	add	x5, x5, #4
     fe8: 17ffff88     	b	0xe08 <_mech_compact_f64_products+0x88>
     fec: cb090060     	sub	x0, x3, x9
     ff0: f100081f     	cmp	x0, #2
     ff4: 54000502     	b.hs	0x1094 <_mech_compact_f64_products+0x314>
     ff8: d280000a     	mov	x10, #0
     ffc: 4ebf1fe4     	mov.16b	v4, v31
    1000: 4ebf1fe5     	mov.16b	v5, v31
    1004: 4ebf1fe6     	mov.16b	v6, v31
    1008: 4ebf1fe7     	mov.16b	v7, v31
    100c: eb02015f     	cmp	x10, x2
    1010: 54000163     	b.lo	0x103c <_mech_compact_f64_products+0x2bc>
    1014: 9b0324aa     	madd	x10, x5, x3, x9
    1018: fc2a7824     	str	d4, [x1, x10, lsl #3]
    101c: 8b03014a     	add	x10, x10, x3
    1020: fc2a7825     	str	d5, [x1, x10, lsl #3]
    1024: 8b03014a     	add	x10, x10, x3
    1028: fc2a7826     	str	d6, [x1, x10, lsl #3]
    102c: 8b030140     	add	x0, x10, x3
    1030: fc207827     	str	d7, [x1, x0, lsl #3]
    1034: 91000529     	add	x9, x9, #1
    1038: 17ffffe9     	b	0xfdc <_mech_compact_f64_products+0x25c>
    103c: 8b090ccb     	add	x11, x6, x9, lsl #3
    1040: 9b077d40     	mul	x0, x10, x7
    1044: fc60697d     	ldr	d29, [x11, x0]
    1048: 8b050e6b     	add	x11, x19, x5, lsl #3
    104c: 9b087d4c     	mul	x12, x10, x8
    1050: fc6c697e     	ldr	d30, [x11, x12]
    1054: 91002160     	add	x0, x11, #8
    1058: fc6c6801     	ldr	d1, [x0, x12]
    105c: 91004160     	add	x0, x11, #16
    1060: fc6c6802     	ldr	d2, [x0, x12]
    1064: 91006160     	add	x0, x11, #24
    1068: fc6c6803     	ldr	d3, [x0, x12]
    106c: 9100054a     	add	x10, x10, #1
    1070: 1e7d0bde     	fmul	d30, d30, d29
    1074: 1e7e2884     	fadd	d4, d4, d30
    1078: 1e7d083e     	fmul	d30, d1, d29
    107c: 1e7e28a5     	fadd	d5, d5, d30
    1080: 1e7d085e     	fmul	d30, d2, d29
    1084: 1e7e28c6     	fadd	d6, d6, d30
    1088: 1e7d087d     	fmul	d29, d3, d29
    108c: 1e7d28e7     	fadd	d7, d7, d29
    1090: 17ffffdf     	b	0x100c <_mech_compact_f64_products+0x28c>
    1094: d280000a     	mov	x10, #0
    1098: 4ea01c01     	mov.16b	v1, v0
    109c: 4ea01c02     	mov.16b	v2, v0
    10a0: 4ea01c03     	mov.16b	v3, v0
    10a4: 4ea01c04     	mov.16b	v4, v0
    10a8: eb02015f     	cmp	x10, x2
    10ac: 540001e3     	b.lo	0x10e8 <_mech_compact_f64_products+0x368>
    10b0: 9b0324aa     	madd	x10, x5, x3, x9
    10b4: d37df140     	lsl	x0, x10, #3
    10b8: 3ca06824     	str	q4, [x1, x0]
    10bc: 8b03014a     	add	x10, x10, x3
    10c0: d37df140     	lsl	x0, x10, #3
    10c4: 3ca06823     	str	q3, [x1, x0]
    10c8: 8b03014a     	add	x10, x10, x3
    10cc: d37df140     	lsl	x0, x10, #3
    10d0: 3ca06822     	str	q2, [x1, x0]
    10d4: 8b030140     	add	x0, x10, x3
    10d8: d37df000     	lsl	x0, x0, #3
    10dc: 3ca06821     	str	q1, [x1, x0]
    10e0: 91000929     	add	x9, x9, #2
    10e4: 17ffffbe     	b	0xfdc <_mech_compact_f64_products+0x25c>
    10e8: 8b090ccb     	add	x11, x6, x9, lsl #3
    10ec: 9b077d40     	mul	x0, x10, x7
    10f0: 3ce06965     	ldr	q5, [x11, x0]
    10f4: 8b050e60     	add	x0, x19, x5, lsl #3
    10f8: 9b08014e     	madd	x14, x10, x8, x0
    10fc: 910021cd     	add	x13, x14, #8
    1100: 910041cc     	add	x12, x14, #16
    1104: 910061cb     	add	x11, x14, #24
    1108: 9100054a     	add	x10, x10, #1
    110c: 4d40cdc6     	ld1r.2d	{ v6 }, [x14]
    1110: 6e65dcc6     	fmul.2d	v6, v6, v5
    1114: 4e66d484     	fadd.2d	v4, v4, v6
    1118: 4d40cda6     	ld1r.2d	{ v6 }, [x13]
    111c: 6e65dcc6     	fmul.2d	v6, v6, v5
    1120: 4e66d463     	fadd.2d	v3, v3, v6
    1124: 4d40cd86     	ld1r.2d	{ v6 }, [x12]
    1128: 6e65dcc6     	fmul.2d	v6, v6, v5
    112c: 4e66d442     	fadd.2d	v2, v2, v6
    1130: 4d40cd66     	ld1r.2d	{ v6 }, [x11]
    1134: 6e65dcc5     	fmul.2d	v5, v6, v5
    1138: 4e65d421     	fadd.2d	v1, v1, v5
    113c: 17ffffdb     	b	0x10a8 <_mech_compact_f64_products+0x328>
    1140: cb0d00c9     	sub	x9, x6, x13
    1144: f100113f     	cmp	x9, #4
    1148: 54000dc2     	b.hs	0x1300 <_mech_compact_f64_products+0x580>
    114c: f100093f     	cmp	x9, #2
    1150: 540005e2     	b.hs	0x120c <_mech_compact_f64_products+0x48c>
    1154: d2800009     	mov	x9, #0
    1158: eb04013f     	cmp	x9, x4
    115c: 54000063     	b.lo	0x1168 <_mech_compact_f64_products+0x3e8>
    1160: 910005ad     	add	x13, x13, #1
    1164: 17ffff1a     	b	0xdcc <_mech_compact_f64_products+0x4c>
    1168: cb090080     	sub	x0, x4, x9
    116c: f100081f     	cmp	x0, #2
    1170: 54000262     	b.hs	0x11bc <_mech_compact_f64_products+0x43c>
    1174: d280000a     	mov	x10, #0
    1178: 0f000415     	movi.2s	v21, #0
    117c: eb05015f     	cmp	x10, x5
    1180: 540000a3     	b.lo	0x1194 <_mech_compact_f64_products+0x414>
    1184: 9b0425a0     	madd	x0, x13, x4, x9
    1188: fc2078f5     	str	d21, [x7, x0, lsl #3]
    118c: 91000529     	add	x9, x9, #1
    1190: 17fffff2     	b	0x1158 <_mech_compact_f64_products+0x3d8>
    1194: 8b090c6b     	add	x11, x3, x9, lsl #3
    1198: 9b087d40     	mul	x0, x10, x8
    119c: fc606960     	ldr	d0, [x11, x0]
    11a0: 9b057da0     	mul	x0, x13, x5
    11a4: 8b000e60     	add	x0, x19, x0, lsl #3
    11a8: fc6a7801     	ldr	d1, [x0, x10, lsl #3]
    11ac: 9100054a     	add	x10, x10, #1
    11b0: 1e600820     	fmul	d0, d1, d0
    11b4: 1e602ab5     	fadd	d21, d21, d0
    11b8: 17fffff1     	b	0x117c <_mech_compact_f64_products+0x3fc>
    11bc: d280000a     	mov	x10, #0
    11c0: 4eb71ee0     	mov.16b	v0, v23
    11c4: eb05015f     	cmp	x10, x5
    11c8: 540000c3     	b.lo	0x11e0 <_mech_compact_f64_products+0x460>
    11cc: 9b0425a0     	madd	x0, x13, x4, x9
    11d0: d37df000     	lsl	x0, x0, #3
    11d4: 3ca068e0     	str	q0, [x7, x0]
    11d8: 91000929     	add	x9, x9, #2
    11dc: 17ffffdf     	b	0x1158 <_mech_compact_f64_products+0x3d8>
    11e0: 8b090c6b     	add	x11, x3, x9, lsl #3
    11e4: 9b087d40     	mul	x0, x10, x8
    11e8: 3ce06961     	ldr	q1, [x11, x0]
    11ec: 9b057da0     	mul	x0, x13, x5
    11f0: 8b000e60     	add	x0, x19, x0, lsl #3
    11f4: 8b0a0c0b     	add	x11, x0, x10, lsl #3
    11f8: 9100054a     	add	x10, x10, #1
    11fc: 4d40cd62     	ld1r.2d	{ v2 }, [x11]
    1200: 6e61dc41     	fmul.2d	v1, v2, v1
    1204: 4e61d400     	fadd.2d	v0, v0, v1
    1208: 17ffffef     	b	0x11c4 <_mech_compact_f64_products+0x444>
    120c: d2800009     	mov	x9, #0
    1210: eb04013f     	cmp	x9, x4
    1214: 54000063     	b.lo	0x1220 <_mech_compact_f64_products+0x4a0>
    1218: 910009ad     	add	x13, x13, #2
    121c: 17fffeec     	b	0xdcc <_mech_compact_f64_products+0x4c>
    1220: cb09008a     	sub	x10, x4, x9
    1224: f100095f     	cmp	x10, #2
    1228: 54000342     	b.hs	0x1290 <_mech_compact_f64_products+0x510>
    122c: d280000a     	mov	x10, #0
    1230: 0f000400     	movi.2s	v0, #0
    1234: 4ea01c03     	mov.16b	v3, v0
    1238: eb05015f     	cmp	x10, x5
    123c: 540000e3     	b.lo	0x1258 <_mech_compact_f64_products+0x4d8>
    1240: 9b0425aa     	madd	x10, x13, x4, x9
    1244: fc2a78e0     	str	d0, [x7, x10, lsl #3]
    1248: 8b04014a     	add	x10, x10, x4
    124c: fc2a78e3     	str	d3, [x7, x10, lsl #3]
    1250: 91000529     	add	x9, x9, #1
    1254: 17ffffef     	b	0x1210 <_mech_compact_f64_products+0x490>
    1258: 8b090c6b     	add	x11, x3, x9, lsl #3
    125c: 9b087d4c     	mul	x12, x10, x8
    1260: fc6c6970     	ldr	d16, [x11, x12]
    1264: 9b057dab     	mul	x11, x13, x5
    1268: 8b0b0e6b     	add	x11, x19, x11, lsl #3
    126c: 8b0a0d6c     	add	x12, x11, x10, lsl #3
    1270: fc6a7972     	ldr	d18, [x11, x10, lsl #3]
    1274: fc657991     	ldr	d17, [x12, x5, lsl #3]
    1278: 9100054a     	add	x10, x10, #1
    127c: 1e700a52     	fmul	d18, d18, d16
    1280: 1e722800     	fadd	d0, d0, d18
    1284: 1e700a30     	fmul	d16, d17, d16
    1288: 1e702863     	fadd	d3, d3, d16
    128c: 17ffffeb     	b	0x1238 <_mech_compact_f64_products+0x4b8>
    1290: d280000a     	mov	x10, #0
    1294: 4eb71ef8     	mov.16b	v24, v23
    1298: 4eb71ef9     	mov.16b	v25, v23
    129c: eb05015f     	cmp	x10, x5
    12a0: 54000123     	b.lo	0x12c4 <_mech_compact_f64_products+0x544>
    12a4: 9b0425ae     	madd	x14, x13, x4, x9
    12a8: d37df1cf     	lsl	x15, x14, #3
    12ac: 3caf68f9     	str	q25, [x7, x15]
    12b0: 8b0401cf     	add	x15, x14, x4
    12b4: d37df1ef     	lsl	x15, x15, #3
    12b8: 3caf68f8     	str	q24, [x7, x15]
    12bc: 91000929     	add	x9, x9, #2
    12c0: 17ffffd4     	b	0x1210 <_mech_compact_f64_products+0x490>
    12c4: 8b090c6b     	add	x11, x3, x9, lsl #3
    12c8: 9b087d40     	mul	x0, x10, x8
    12cc: 3ce06971     	ldr	q17, [x11, x0]
    12d0: 9b057da0     	mul	x0, x13, x5
    12d4: 8b000e60     	add	x0, x19, x0, lsl #3
    12d8: 8b0a0c0c     	add	x12, x0, x10, lsl #3
    12dc: 8b050d8b     	add	x11, x12, x5, lsl #3
    12e0: 9100054a     	add	x10, x10, #1
    12e4: 4d40cd92     	ld1r.2d	{ v18 }, [x12]
    12e8: 6e71de52     	fmul.2d	v18, v18, v17
    12ec: 4e72d739     	fadd.2d	v25, v25, v18
    12f0: 4d40cd72     	ld1r.2d	{ v18 }, [x11]
    12f4: 6e71de51     	fmul.2d	v17, v18, v17
    12f8: 4e71d718     	fadd.2d	v24, v24, v17
    12fc: 17ffffe8     	b	0x129c <_mech_compact_f64_products+0x51c>
    1300: d2800009     	mov	x9, #0
    1304: eb04013f     	cmp	x9, x4
    1308: 54000063     	b.lo	0x1314 <_mech_compact_f64_products+0x594>
    130c: 910011ad     	add	x13, x13, #4
    1310: 17fffeaf     	b	0xdcc <_mech_compact_f64_products+0x4c>
    1314: cb090080     	sub	x0, x4, x9
    1318: f100081f     	cmp	x0, #2
    131c: 54000502     	b.hs	0x13bc <_mech_compact_f64_products+0x63c>
    1320: d280000a     	mov	x10, #0
    1324: 0f000403     	movi.2s	v3, #0
    1328: 4ea31c60     	mov.16b	v0, v3
    132c: 4ea31c61     	mov.16b	v1, v3
    1330: 4ea31c62     	mov.16b	v2, v3
    1334: eb05015f     	cmp	x10, x5
    1338: 54000163     	b.lo	0x1364 <_mech_compact_f64_products+0x5e4>
    133c: 9b0425aa     	madd	x10, x13, x4, x9
    1340: fc2a78e3     	str	d3, [x7, x10, lsl #3]
    1344: 8b04014a     	add	x10, x10, x4
    1348: fc2a78e2     	str	d2, [x7, x10, lsl #3]
    134c: 8b04014a     	add	x10, x10, x4
    1350: fc2a78e1     	str	d1, [x7, x10, lsl #3]
    1354: 8b040140     	add	x0, x10, x4
    1358: fc2078e0     	str	d0, [x7, x0, lsl #3]
    135c: 91000529     	add	x9, x9, #1
    1360: 17ffffe9     	b	0x1304 <_mech_compact_f64_products+0x584>
    1364: 8b090c6b     	add	x11, x3, x9, lsl #3
    1368: 9b087d40     	mul	x0, x10, x8
    136c: fc606964     	ldr	d4, [x11, x0]
    1370: 9b057da0     	mul	x0, x13, x5
    1374: 8b000e6c     	add	x12, x19, x0, lsl #3
    1378: 8b0a0d8b     	add	x11, x12, x10, lsl #3
    137c: fc6a7986     	ldr	d6, [x12, x10, lsl #3]
    1380: 8b050d6c     	add	x12, x11, x5, lsl #3
    1384: fc657967     	ldr	d7, [x11, x5, lsl #3]
    1388: 8b050d8b     	add	x11, x12, x5, lsl #3
    138c: fc657990     	ldr	d16, [x12, x5, lsl #3]
    1390: fc657965     	ldr	d5, [x11, x5, lsl #3]
    1394: 9100054a     	add	x10, x10, #1
    1398: 1e6408c6     	fmul	d6, d6, d4
    139c: 1e662863     	fadd	d3, d3, d6
    13a0: 1e6408e6     	fmul	d6, d7, d4
    13a4: 1e662842     	fadd	d2, d2, d6
    13a8: 1e640a06     	fmul	d6, d16, d4
    13ac: 1e662821     	fadd	d1, d1, d6
    13b0: 1e6408a4     	fmul	d4, d5, d4
    13b4: 1e642800     	fadd	d0, d0, d4
    13b8: 17ffffdf     	b	0x1334 <_mech_compact_f64_products+0x5b4>
    13bc: d280000a     	mov	x10, #0
    13c0: 4eb71ef6     	mov.16b	v22, v23
    13c4: 4eb71ef8     	mov.16b	v24, v23
    13c8: 4eb71ef9     	mov.16b	v25, v23
    13cc: 4eb71efa     	mov.16b	v26, v23
    13d0: eb05015f     	cmp	x10, x5
    13d4: 540001e3     	b.lo	0x1410 <_mech_compact_f64_products+0x690>
    13d8: 9b0425aa     	madd	x10, x13, x4, x9
    13dc: d37df140     	lsl	x0, x10, #3
    13e0: 3ca068f6     	str	q22, [x7, x0]
    13e4: 8b04014a     	add	x10, x10, x4
    13e8: d37df140     	lsl	x0, x10, #3
    13ec: 3ca068fa     	str	q26, [x7, x0]
    13f0: 8b04014a     	add	x10, x10, x4
    13f4: d37df140     	lsl	x0, x10, #3
    13f8: 3ca068f8     	str	q24, [x7, x0]
    13fc: 8b040140     	add	x0, x10, x4
    1400: d37df000     	lsl	x0, x0, #3
    1404: 3ca068f9     	str	q25, [x7, x0]
    1408: 91000929     	add	x9, x9, #2
    140c: 17ffffbe     	b	0x1304 <_mech_compact_f64_products+0x584>
    1410: 8b090c6b     	add	x11, x3, x9, lsl #3
    1414: 9b087d40     	mul	x0, x10, x8
    1418: 3ce06960     	ldr	q0, [x11, x0]
    141c: 9b057da0     	mul	x0, x13, x5
    1420: 8b000e60     	add	x0, x19, x0, lsl #3
    1424: 8b0a0c0f     	add	x15, x0, x10, lsl #3
    1428: 8b050dee     	add	x14, x15, x5, lsl #3
    142c: 8b050dcc     	add	x12, x14, x5, lsl #3
    1430: 8b050d8b     	add	x11, x12, x5, lsl #3
    1434: 9100054a     	add	x10, x10, #1
    1438: 4d40cde1     	ld1r.2d	{ v1 }, [x15]
    143c: 6e60dc21     	fmul.2d	v1, v1, v0
    1440: 4e61d6d6     	fadd.2d	v22, v22, v1
    1444: 4d40cdc1     	ld1r.2d	{ v1 }, [x14]
    1448: 6e60dc21     	fmul.2d	v1, v1, v0
    144c: 4e61d75a     	fadd.2d	v26, v26, v1
    1450: 4d40cd81     	ld1r.2d	{ v1 }, [x12]
    1454: 6e60dc21     	fmul.2d	v1, v1, v0
    1458: 4e61d718     	fadd.2d	v24, v24, v1
    145c: 4d40cd61     	ld1r.2d	{ v1 }, [x11]
    1460: 6e60dc20     	fmul.2d	v0, v1, v0
    1464: 4e60d739     	fadd.2d	v25, v25, v0
    1468: 17ffffda     	b	0x13d0 <_mech_compact_f64_products+0x650>
    146c: 0000c11f     	udf	#49439
    1470: 0000c11f     	udf	#49439
		...

0000000000001480 <_mech_compact_f64_streamed_product_column>:
    1480: d503237f     	pacibsp
    1484: a9bf7bfd     	stp	x29, x30, [sp, #-16]!
    1488: 910003fd     	mov	x29, sp
    148c: a9bf5bf5     	stp	x21, x22, [sp, #-16]!
    1490: a9bf53f3     	stp	x19, x20, [sp, #-16]!
    1494: f9400002     	ldr	x2, [x0]
    1498: f9400404     	ldr	x4, [x0, #8]
    149c: f9401008     	ldr	x8, [x0, #32]
    14a0: f9401416     	ldr	x22, [x0, #40]
    14a4: f9401c03     	ldr	x3, [x0, #56]
    14a8: b4000e76     	cbz	x22, 0x1674 <_mech_compact_f64_streamed_product_column+0x1f4>
    14ac: b50001c3     	cbnz	x3, 0x14e4 <_mech_compact_f64_streamed_product_column+0x64>
    14b0: d280000b     	mov	x11, #0
    14b4: d341fec2     	lsr	x2, x22, #1
    14b8: eb02017f     	cmp	x11, x2
    14bc: 540000c3     	b.lo	0x14d4 <_mech_compact_f64_streamed_product_column+0x54>
    14c0: 36000db6     	tbz	w22, #0, 0x1674 <_mech_compact_f64_streamed_product_column+0x1f4>
    14c4: 0f000404     	movi.2s	v4, #0
    14c8: d10006c4     	sub	x4, x22, #1
    14cc: fc247824     	str	d4, [x1, x4, lsl #3]
    14d0: 14000069     	b	0x1674 <_mech_compact_f64_streamed_product_column+0x1f4>
    14d4: 4f00e407     	movi.16b	v7, #0
    14d8: 3cab7827     	str	q7, [x1, x11, lsl #4]
    14dc: 9100056b     	add	x11, x11, #1
    14e0: 17fffff6     	b	0x14b8 <_mech_compact_f64_streamed_product_column+0x38>
    14e4: d280002a     	mov	x10, #1
    14e8: d341fd06     	lsr	x6, x8, #1
    14ec: d280000c     	mov	x12, #0
    14f0: 0f000410     	movi.2s	v16, #0
    14f4: f10000df     	cmp	x6, #0
    14f8: 540000c0     	b.eq	0x1510 <_mech_compact_f64_streamed_product_column+0x90>
    14fc: aa0403e5     	mov	x5, x4
    1500: aa0203e7     	mov	x7, x2
    1504: aa0603e9     	mov	x9, x6
    1508: 4eb01e00     	mov.16b	v0, v16
    150c: 14000005     	b	0x1520 <_mech_compact_f64_streamed_product_column+0xa0>
    1510: aa0403e5     	mov	x5, x4
    1514: aa0203e7     	mov	x7, x2
    1518: 4eb01e00     	mov.16b	v0, v16
    151c: 1400000e     	b	0x1554 <_mech_compact_f64_streamed_product_column+0xd4>
    1520: 3dc000f1     	ldr	q17, [x7]
    1524: 3dc000b2     	ldr	q18, [x5]
    1528: 910040e7     	add	x7, x7, #16
    152c: 910040a5     	add	x5, x5, #16
    1530: d100052d     	sub	x13, x9, #1
    1534: 6e72de31     	fmul.2d	v17, v17, v18
    1538: 1e712812     	fadd	d18, d0, d17
    153c: 5e180631     	mov	d17, v17[1]
    1540: 1e712a40     	fadd	d0, d18, d17
    1544: f100053f     	cmp	x9, #1
    1548: 54000060     	b.eq	0x1554 <_mech_compact_f64_streamed_product_column+0xd4>
    154c: aa0d03e9     	mov	x9, x13
    1550: 17fffff4     	b	0x1520 <_mech_compact_f64_streamed_product_column+0xa0>
    1554: 92400109     	and	x9, x8, #0x1
    1558: f100013f     	cmp	x9, #0
    155c: 540000a0     	b.eq	0x1570 <_mech_compact_f64_streamed_product_column+0xf0>
    1560: fd4000f4     	ldr	d20, [x7]
    1564: fd4000b5     	ldr	d21, [x5]
    1568: 1e750a94     	fmul	d20, d20, d21
    156c: 1e742800     	fadd	d0, d0, d20
    1570: d343fec5     	lsr	x5, x22, #3
    1574: aa0c03e7     	mov	x7, x12
    1578: aa0103eb     	mov	x11, x1
    157c: aa0203ed     	mov	x13, x2
    1580: eb0500ff     	cmp	x7, x5
    1584: 54001dc3     	b.lo	0x193c <_mech_compact_f64_streamed_product_column+0x4bc>
    1588: 92400ac0     	and	x0, x22, #0x7
    158c: d341fc07     	lsr	x7, x0, #1
    1590: aa0c03ee     	mov	x14, x12
    1594: eb0701df     	cmp	x14, x7
    1598: 54001c43     	b.lo	0x1920 <_mech_compact_f64_streamed_product_column+0x4a0>
    159c: 360000f6     	tbz	w22, #0, 0x15b8 <_mech_compact_f64_streamed_product_column+0x138>
    15a0: 92400ac0     	and	x0, x22, #0x7
    15a4: d1000400     	sub	x0, x0, #1
    15a8: fc6079bd     	ldr	d29, [x13, x0, lsl #3]
    15ac: 1e600bbd     	fmul	d29, d29, d0
    15b0: 1e7d2a1d     	fadd	d29, d16, d29
    15b4: fc20797d     	str	d29, [x11, x0, lsl #3]
    15b8: d1000460     	sub	x0, x3, #1
    15bc: d341fc0b     	lsr	x11, x0, #1
    15c0: aa0c03ed     	mov	x13, x12
    15c4: eb0b01bf     	cmp	x13, x11
    15c8: 540009c3     	b.lo	0x1700 <_mech_compact_f64_streamed_product_column+0x280>
    15cc: d1000460     	sub	x0, x3, #1
    15d0: 36000520     	tbz	w0, #0, 0x1674 <_mech_compact_f64_streamed_product_column+0x1f4>
    15d4: d1000460     	sub	x0, x3, #1
    15d8: 9b087c00     	mul	x0, x0, x8
    15dc: 8b000c48     	add	x8, x2, x0, lsl #3
    15e0: f10000df     	cmp	x6, #0
    15e4: 540001c0     	b.eq	0x161c <_mech_compact_f64_streamed_product_column+0x19c>
    15e8: 3dc00100     	ldr	q0, [x8]
    15ec: 3dc00081     	ldr	q1, [x4]
    15f0: 91004108     	add	x8, x8, #16
    15f4: 91004084     	add	x4, x4, #16
    15f8: d10004ca     	sub	x10, x6, #1
    15fc: 6e61dc00     	fmul.2d	v0, v0, v1
    1600: 1e602a01     	fadd	d1, d16, d0
    1604: 5e180400     	mov	d0, v0[1]
    1608: 1e602830     	fadd	d16, d1, d0
    160c: f10004df     	cmp	x6, #1
    1610: 54000060     	b.eq	0x161c <_mech_compact_f64_streamed_product_column+0x19c>
    1614: aa0a03e6     	mov	x6, x10
    1618: 17fffff4     	b	0x15e8 <_mech_compact_f64_streamed_product_column+0x168>
    161c: f100013f     	cmp	x9, #0
    1620: 540000a0     	b.eq	0x1634 <_mech_compact_f64_streamed_product_column+0x1b4>
    1624: fd400100     	ldr	d0, [x8]
    1628: fd400081     	ldr	d1, [x4]
    162c: 1e610800     	fmul	d0, d0, d1
    1630: 1e602a10     	fadd	d16, d16, d0
    1634: d1000460     	sub	x0, x3, #1
    1638: 9b167c00     	mul	x0, x0, x22
    163c: 8b000c42     	add	x2, x2, x0, lsl #3
    1640: aa0c03e3     	mov	x3, x12
    1644: eb05007f     	cmp	x3, x5
    1648: 540002c3     	b.lo	0x16a0 <_mech_compact_f64_streamed_product_column+0x220>
    164c: eb07019f     	cmp	x12, x7
    1650: 540001a3     	b.lo	0x1684 <_mech_compact_f64_streamed_product_column+0x204>
    1654: 36000116     	tbz	w22, #0, 0x1674 <_mech_compact_f64_streamed_product_column+0x1f4>
    1658: 92400ac0     	and	x0, x22, #0x7
    165c: d1000400     	sub	x0, x0, #1
    1660: fc607840     	ldr	d0, [x2, x0, lsl #3]
    1664: fc607821     	ldr	d1, [x1, x0, lsl #3]
    1668: 1e700800     	fmul	d0, d0, d16
    166c: 1e602820     	fadd	d0, d1, d0
    1670: fc207820     	str	d0, [x1, x0, lsl #3]
    1674: a8c153f3     	ldp	x19, x20, [sp], #16
    1678: a8c15bf5     	ldp	x21, x22, [sp], #16
    167c: a8c17bfd     	ldp	x29, x30, [sp], #16
    1680: d65f0fff     	retab
    1684: 3cec7840     	ldr	q0, [x2, x12, lsl #4]
    1688: 3cec7821     	ldr	q1, [x1, x12, lsl #4]
    168c: 4fd09000     	fmul.2d	v0, v0, v16[0]
    1690: 4e60d420     	fadd.2d	v0, v1, v0
    1694: 3cac7820     	str	q0, [x1, x12, lsl #4]
    1698: 9100058c     	add	x12, x12, #1
    169c: 17ffffec     	b	0x164c <_mech_compact_f64_streamed_product_column+0x1cc>
    16a0: 3dc00040     	ldr	q0, [x2]
    16a4: 3dc00021     	ldr	q1, [x1]
    16a8: 4fd09000     	fmul.2d	v0, v0, v16[0]
    16ac: 4e60d420     	fadd.2d	v0, v1, v0
    16b0: 3d800020     	str	q0, [x1]
    16b4: 3dc00441     	ldr	q1, [x2, #16]
    16b8: 3dc00422     	ldr	q2, [x1, #16]
    16bc: 4fd09021     	fmul.2d	v1, v1, v16[0]
    16c0: 4e61d441     	fadd.2d	v1, v2, v1
    16c4: 3d800421     	str	q1, [x1, #16]
    16c8: 3dc00842     	ldr	q2, [x2, #32]
    16cc: 3dc00823     	ldr	q3, [x1, #32]
    16d0: 4fd09042     	fmul.2d	v2, v2, v16[0]
    16d4: 4e62d462     	fadd.2d	v2, v3, v2
    16d8: 3d800822     	str	q2, [x1, #32]
    16dc: 3dc00c43     	ldr	q3, [x2, #48]
    16e0: 3dc00c24     	ldr	q4, [x1, #48]
    16e4: 4fd09063     	fmul.2d	v3, v3, v16[0]
    16e8: 4e63d483     	fadd.2d	v3, v4, v3
    16ec: 3d800c23     	str	q3, [x1, #48]
    16f0: 91000463     	add	x3, x3, #1
    16f4: 91010042     	add	x2, x2, #64
    16f8: 91010021     	add	x1, x1, #64
    16fc: 17ffffd2     	b	0x1644 <_mech_compact_f64_streamed_product_column+0x1c4>
    1700: 8b0d054e     	add	x14, x10, x13, lsl #1
    1704: 9b087dce     	mul	x14, x14, x8
    1708: 8b0e0c4e     	add	x14, x2, x14, lsl #3
    170c: f10000df     	cmp	x6, #0
    1710: 540000a0     	b.eq	0x1724 <_mech_compact_f64_streamed_product_column+0x2a4>
    1714: aa0403ef     	mov	x15, x4
    1718: aa0603f3     	mov	x19, x6
    171c: 4eb01e03     	mov.16b	v3, v16
    1720: 14000004     	b	0x1730 <_mech_compact_f64_streamed_product_column+0x2b0>
    1724: aa0403ef     	mov	x15, x4
    1728: 4eb01e03     	mov.16b	v3, v16
    172c: 1400000e     	b	0x1764 <_mech_compact_f64_streamed_product_column+0x2e4>
    1730: 3dc001d1     	ldr	q17, [x14]
    1734: 3dc001f2     	ldr	q18, [x15]
    1738: 910041ce     	add	x14, x14, #16
    173c: 910041ef     	add	x15, x15, #16
    1740: d1000674     	sub	x20, x19, #1
    1744: 6e72de31     	fmul.2d	v17, v17, v18
    1748: 1e712872     	fadd	d18, d3, d17
    174c: 5e180631     	mov	d17, v17[1]
    1750: 1e712a43     	fadd	d3, d18, d17
    1754: f100067f     	cmp	x19, #1
    1758: 54000060     	b.eq	0x1764 <_mech_compact_f64_streamed_product_column+0x2e4>
    175c: aa1403f3     	mov	x19, x20
    1760: 17fffff4     	b	0x1730 <_mech_compact_f64_streamed_product_column+0x2b0>
    1764: f100013f     	cmp	x9, #0
    1768: 540000a0     	b.eq	0x177c <_mech_compact_f64_streamed_product_column+0x2fc>
    176c: fd4001d1     	ldr	d17, [x14]
    1770: fd4001f2     	ldr	d18, [x15]
    1774: 1e720a31     	fmul	d17, d17, d18
    1778: 1e712863     	fadd	d3, d3, d17
    177c: d280004e     	mov	x14, #2
    1780: 8b0d05c0     	add	x0, x14, x13, lsl #1
    1784: 9b087c00     	mul	x0, x0, x8
    1788: 8b000c4f     	add	x15, x2, x0, lsl #3
    178c: f10000df     	cmp	x6, #0
    1790: 540000a0     	b.eq	0x17a4 <_mech_compact_f64_streamed_product_column+0x324>
    1794: aa0403f3     	mov	x19, x4
    1798: aa0603f4     	mov	x20, x6
    179c: 4eb01e00     	mov.16b	v0, v16
    17a0: 14000004     	b	0x17b0 <_mech_compact_f64_streamed_product_column+0x330>
    17a4: aa0403f3     	mov	x19, x4
    17a8: 4eb01e00     	mov.16b	v0, v16
    17ac: 1400000e     	b	0x17e4 <_mech_compact_f64_streamed_product_column+0x364>
    17b0: 3dc001f5     	ldr	q21, [x15]
    17b4: 3dc00276     	ldr	q22, [x19]
    17b8: 910041ef     	add	x15, x15, #16
    17bc: 91004273     	add	x19, x19, #16
    17c0: d1000695     	sub	x21, x20, #1
    17c4: 6e76deb5     	fmul.2d	v21, v21, v22
    17c8: 1e752816     	fadd	d22, d0, d21
    17cc: 5e1806b5     	mov	d21, v21[1]
    17d0: 1e752ac0     	fadd	d0, d22, d21
    17d4: f100069f     	cmp	x20, #1
    17d8: 54000060     	b.eq	0x17e4 <_mech_compact_f64_streamed_product_column+0x364>
    17dc: aa1503f4     	mov	x20, x21
    17e0: 17fffff4     	b	0x17b0 <_mech_compact_f64_streamed_product_column+0x330>
    17e4: f100013f     	cmp	x9, #0
    17e8: 540000a0     	b.eq	0x17fc <_mech_compact_f64_streamed_product_column+0x37c>
    17ec: fd4001fc     	ldr	d28, [x15]
    17f0: fd40027d     	ldr	d29, [x19]
    17f4: 1e7d0b9c     	fmul	d28, d28, d29
    17f8: 1e7c2800     	fadd	d0, d0, d28
    17fc: 8b0d0540     	add	x0, x10, x13, lsl #1
    1800: 9b167c00     	mul	x0, x0, x22
    1804: 8b000c4f     	add	x15, x2, x0, lsl #3
    1808: 8b0d05c0     	add	x0, x14, x13, lsl #1
    180c: 9b167c00     	mul	x0, x0, x22
    1810: 8b000c53     	add	x19, x2, x0, lsl #3
    1814: aa0103ee     	mov	x14, x1
    1818: aa0c03f4     	mov	x20, x12
    181c: eb05029f     	cmp	x20, x5
    1820: 54000363     	b.lo	0x188c <_mech_compact_f64_streamed_product_column+0x40c>
    1824: aa0c03f4     	mov	x20, x12
    1828: eb07029f     	cmp	x20, x7
    182c: 540001c3     	b.lo	0x1864 <_mech_compact_f64_streamed_product_column+0x3e4>
    1830: 36000176     	tbz	w22, #0, 0x185c <_mech_compact_f64_streamed_product_column+0x3dc>
    1834: 92400ac0     	and	x0, x22, #0x7
    1838: d1000414     	sub	x20, x0, #1
    183c: fc7479e2     	ldr	d2, [x15, x20, lsl #3]
    1840: fc747a61     	ldr	d1, [x19, x20, lsl #3]
    1844: fc7479c4     	ldr	d4, [x14, x20, lsl #3]
    1848: 1e630842     	fmul	d2, d2, d3
    184c: 1e622882     	fadd	d2, d4, d2
    1850: 1e600820     	fmul	d0, d1, d0
    1854: 1e602840     	fadd	d0, d2, d0
    1858: fc3479c0     	str	d0, [x14, x20, lsl #3]
    185c: 910005ad     	add	x13, x13, #1
    1860: 17ffff59     	b	0x15c4 <_mech_compact_f64_streamed_product_column+0x144>
    1864: 3cf479e2     	ldr	q2, [x15, x20, lsl #4]
    1868: 3cf47a61     	ldr	q1, [x19, x20, lsl #4]
    186c: 3cf479c4     	ldr	q4, [x14, x20, lsl #4]
    1870: 4fc39042     	fmul.2d	v2, v2, v3[0]
    1874: 4e62d482     	fadd.2d	v2, v4, v2
    1878: 4fc09021     	fmul.2d	v1, v1, v0[0]
    187c: 4e61d441     	fadd.2d	v1, v2, v1
    1880: 3cb479c1     	str	q1, [x14, x20, lsl #4]
    1884: 91000694     	add	x20, x20, #1
    1888: 17ffffe8     	b	0x1828 <_mech_compact_f64_streamed_product_column+0x3a8>
    188c: 3dc001e2     	ldr	q2, [x15]
    1890: 3dc00261     	ldr	q1, [x19]
    1894: 3dc001c4     	ldr	q4, [x14]
    1898: 4fc39042     	fmul.2d	v2, v2, v3[0]
    189c: 4e62d482     	fadd.2d	v2, v4, v2
    18a0: 4fc09021     	fmul.2d	v1, v1, v0[0]
    18a4: 4e61d441     	fadd.2d	v1, v2, v1
    18a8: 3d8001c1     	str	q1, [x14]
    18ac: 3dc005e2     	ldr	q2, [x15, #16]
    18b0: 3dc00661     	ldr	q1, [x19, #16]
    18b4: 3dc005c4     	ldr	q4, [x14, #16]
    18b8: 4fc39042     	fmul.2d	v2, v2, v3[0]
    18bc: 4e62d482     	fadd.2d	v2, v4, v2
    18c0: 4fc09021     	fmul.2d	v1, v1, v0[0]
    18c4: 4e61d441     	fadd.2d	v1, v2, v1
    18c8: 3d8005c1     	str	q1, [x14, #16]
    18cc: 3dc009e2     	ldr	q2, [x15, #32]
    18d0: 3dc00a61     	ldr	q1, [x19, #32]
    18d4: 3dc009c4     	ldr	q4, [x14, #32]
    18d8: 4fc39042     	fmul.2d	v2, v2, v3[0]
    18dc: 4e62d482     	fadd.2d	v2, v4, v2
    18e0: 4fc09021     	fmul.2d	v1, v1, v0[0]
    18e4: 4e61d441     	fadd.2d	v1, v2, v1
    18e8: 3d8009c1     	str	q1, [x14, #32]
    18ec: 3dc00de2     	ldr	q2, [x15, #48]
    18f0: 3dc00e61     	ldr	q1, [x19, #48]
    18f4: 3dc00dc4     	ldr	q4, [x14, #48]
    18f8: 4fc39042     	fmul.2d	v2, v2, v3[0]
    18fc: 4e62d482     	fadd.2d	v2, v4, v2
    1900: 4fc09021     	fmul.2d	v1, v1, v0[0]
    1904: 4e61d441     	fadd.2d	v1, v2, v1
    1908: 3d800dc1     	str	q1, [x14, #48]
    190c: 91000694     	add	x20, x20, #1
    1910: 910101ef     	add	x15, x15, #64
    1914: 91010273     	add	x19, x19, #64
    1918: 910101ce     	add	x14, x14, #64
    191c: 17ffffc0     	b	0x181c <_mech_compact_f64_streamed_product_column+0x39c>
    1920: 3cee79a1     	ldr	q1, [x13, x14, lsl #4]
    1924: 4f00e402     	movi.16b	v2, #0
    1928: 4fc09021     	fmul.2d	v1, v1, v0[0]
    192c: 4e61d441     	fadd.2d	v1, v2, v1
    1930: 3cae7961     	str	q1, [x11, x14, lsl #4]
    1934: 910005ce     	add	x14, x14, #1
    1938: 17ffff17     	b	0x1594 <_mech_compact_f64_streamed_product_column+0x114>
    193c: 3dc001a2     	ldr	q2, [x13]
    1940: 4f00e401     	movi.16b	v1, #0
    1944: 4fc09042     	fmul.2d	v2, v2, v0[0]
    1948: 4e62d422     	fadd.2d	v2, v1, v2
    194c: 3d800162     	str	q2, [x11]
    1950: 3dc005a2     	ldr	q2, [x13, #16]
    1954: 4fc09042     	fmul.2d	v2, v2, v0[0]
    1958: 4e62d422     	fadd.2d	v2, v1, v2
    195c: 3d800562     	str	q2, [x11, #16]
    1960: 3dc009a2     	ldr	q2, [x13, #32]
    1964: 4fc09042     	fmul.2d	v2, v2, v0[0]
    1968: 4e62d422     	fadd.2d	v2, v1, v2
    196c: 3d800962     	str	q2, [x11, #32]
    1970: 3dc00da2     	ldr	q2, [x13, #48]
    1974: 4fc09042     	fmul.2d	v2, v2, v0[0]
    1978: 4e62d421     	fadd.2d	v1, v1, v2
    197c: 3d800d61     	str	q1, [x11, #48]
    1980: 910004e7     	add	x7, x7, #1
    1984: 910101ad     	add	x13, x13, #64
    1988: 9101016b     	add	x11, x11, #64
    198c: 17fffefd     	b	0x1580 <_mech_compact_f64_streamed_product_column+0x100>
		...

0000000000001a00 <_mech_compact_closed_v2>:
    1a00: d503237f     	pacibsp
    1a04: a9bf7bfd     	stp	x29, x30, [sp, #-16]!
    1a08: 910003fd     	mov	x29, sp
    1a0c: a9bf73fb     	stp	x27, x28, [sp, #-16]!
    1a10: a9bf6bf9     	stp	x25, x26, [sp, #-16]!
    1a14: a9bf63f7     	stp	x23, x24, [sp, #-16]!
    1a18: a9bf5bf5     	stp	x21, x22, [sp, #-16]!
    1a1c: a9bf53f3     	stp	x19, x20, [sp, #-16]!
    1a20: d102c3ff     	sub	sp, sp, #176
    1a24: aa0103fa     	mov	x26, x1
    1a28: aa0003fb     	mov	x27, x0
    1a2c: f80a03e2     	stur	x2, [sp, #160]
    1a30: 90000001     	adrp	x1, 0x1000 <_mech_compact_closed_v2+0x30>
    1a34: f9400021     	ldr	x1, [x1]
    1a38: d63f0020     	blr	x1
    1a3c: b40000a0     	cbz	x0, 0x1a50 <_mech_compact_closed_v2+0x50>
    1a40: aa1b03e0     	mov	x0, x27
    1a44: aa1a03e1     	mov	x1, x26
    1a48: f84a03e2     	ldur	x2, [sp, #160]
    1a4c: 140000bb     	b	0x1d38 <_mech_compact_closed_v2+0x338>
    1a50: aa1a03e1     	mov	x1, x26
    1a54: f9400035     	ldr	x21, [x1]
    1a58: f9400420     	ldr	x0, [x1, #8]
    1a5c: f9400823     	ldr	x3, [x1, #16]
    1a60: f9400c34     	ldr	x20, [x1, #24]
    1a64: f9401033     	ldr	x19, [x1, #32]
    1a68: 9b137e84     	mul	x4, x20, x19
    1a6c: 9bd37e82     	umulh	x2, x20, x19
    1a70: f100005f     	cmp	x2, #0
    1a74: 9a9f07e5     	cset	x5, ne
    1a78: 52928062     	mov	w2, #37891
    1a7c: 72a00022     	movk	w2, #1, lsl #16
    1a80: 53001ca5     	uxtb	w5, w5
    1a84: 710000bf     	cmp	w5, #0
    1a88: 540016c1     	b.ne	0x1d60 <_mech_compact_closed_v2+0x360>
    1a8c: 92fe0005     	mov	x5, #1152921504606846975
    1a90: 52928062     	mov	w2, #37891
    1a94: 72a00022     	movk	w2, #1, lsl #16
    1a98: eb00009f     	cmp	x4, x0
    1a9c: fa430002     	ccmp	x0, x3, #2, eq
    1aa0: fa459002     	ccmp	x0, x5, #2, ls
    1aa4: 540015e8     	b.hi	0x1d60 <_mech_compact_closed_v2+0x360>
    1aa8: d37df002     	lsl	x2, x0, #3
    1aac: ab0202a2     	adds	x2, x21, x2
    1ab0: 9a9f37e2     	cset	x2, hs
    1ab4: f100001f     	cmp	x0, #0
    1ab8: 9a9f17e0     	cset	x0, eq
    1abc: f10002bf     	cmp	x21, #0
    1ac0: 9a9f07e3     	cset	x3, ne
    1ac4: 2a030003     	orr	w3, w0, w3
    1ac8: 92400aa4     	and	x4, x21, #0x7
    1acc: f100009f     	cmp	x4, #0
    1ad0: 9a9f17e4     	cset	x4, eq
    1ad4: 0a040063     	and	w3, w3, w4
    1ad8: 53001c42     	uxtb	w2, w2
    1adc: 7100005f     	cmp	w2, #0
    1ae0: 9a9f17e4     	cset	x4, eq
    1ae4: 0a040063     	and	w3, w3, w4
    1ae8: 52928062     	mov	w2, #37891
    1aec: 72a00022     	movk	w2, #1, lsl #16
    1af0: 53001c63     	uxtb	w3, w3
    1af4: b4001363     	cbz	x3, 0x1d60 <_mech_compact_closed_v2+0x360>
    1af8: f9401837     	ldr	x23, [x1, #48]
    1afc: f9401c27     	ldr	x7, [x1, #56]
    1b00: f9402028     	ldr	x8, [x1, #64]
    1b04: f9402426     	ldr	x6, [x1, #72]
    1b08: f9402836     	ldr	x22, [x1, #80]
    1b0c: 9b167cc4     	mul	x4, x6, x22
    1b10: 9bd67cc9     	umulh	x9, x6, x22
    1b14: f100013f     	cmp	x9, #0
    1b18: 9a9f07e9     	cset	x9, ne
    1b1c: 52928060     	mov	w0, #37891
    1b20: 72a00020     	movk	w0, #1, lsl #16
    1b24: 53001d29     	uxtb	w9, w9
    1b28: 7100013f     	cmp	w9, #0
    1b2c: 54001201     	b.ne	0x1d6c <_mech_compact_closed_v2+0x36c>
    1b30: 92fe000a     	mov	x10, #1152921504606846975
    1b34: 52928060     	mov	w0, #37891
    1b38: 72a00020     	movk	w0, #1, lsl #16
    1b3c: eb07009f     	cmp	x4, x7
    1b40: fa4800e2     	ccmp	x7, x8, #2, eq
    1b44: fa4a90e2     	ccmp	x7, x10, #2, ls
    1b48: 54001128     	b.hi	0x1d6c <_mech_compact_closed_v2+0x36c>
    1b4c: d37df0ef     	lsl	x15, x7, #3
    1b50: ab0f02ee     	adds	x14, x23, x15
    1b54: 9a9f37e0     	cset	x0, hs
    1b58: f10000ff     	cmp	x7, #0
    1b5c: 9a9f17e1     	cset	x1, eq
    1b60: f10002ff     	cmp	x23, #0
    1b64: 9a9f07e2     	cset	x2, ne
    1b68: 2a020021     	orr	w1, w1, w2
    1b6c: 92400ae2     	and	x2, x23, #0x7
    1b70: f100005f     	cmp	x2, #0
    1b74: 9a9f17e2     	cset	x2, eq
    1b78: 0a020021     	and	w1, w1, w2
    1b7c: 53001c00     	uxtb	w0, w0
    1b80: 7100001f     	cmp	w0, #0
    1b84: 9a9f17e0     	cset	x0, eq
    1b88: 0a000021     	and	w1, w1, w0
    1b8c: 52928060     	mov	w0, #37891
    1b90: 72a00020     	movk	w0, #1, lsl #16
    1b94: 53001c21     	uxtb	w1, w1
    1b98: b4000ea1     	cbz	x1, 0x1d6c <_mech_compact_closed_v2+0x36c>
    1b9c: 52928060     	mov	w0, #37891
    1ba0: 72a00020     	movk	w0, #1, lsl #16
    1ba4: eb06027f     	cmp	x19, x6
    1ba8: 54000e21     	b.ne	0x1d6c <_mech_compact_closed_v2+0x36c>
    1bac: 9b167e98     	mul	x24, x20, x22
    1bb0: 9bd67e80     	umulh	x0, x20, x22
    1bb4: f100001f     	cmp	x0, #0
    1bb8: 9a9f07e1     	cset	x1, ne
    1bbc: 52928060     	mov	w0, #37891
    1bc0: 72a00020     	movk	w0, #1, lsl #16
    1bc4: 53001c21     	uxtb	w1, w1
    1bc8: 7100003f     	cmp	w1, #0
    1bcc: 54000d01     	b.ne	0x1d6c <_mech_compact_closed_v2+0x36c>
    1bd0: 52928060     	mov	w0, #37891
    1bd4: 72a00020     	movk	w0, #1, lsl #16
    1bd8: 92fe0001     	mov	x1, #1152921504606846975
    1bdc: eb01031f     	cmp	x24, x1
    1be0: 54000c68     	b.hi	0x1d6c <_mech_compact_closed_v2+0x36c>
    1be4: 52800021     	mov	w1, #1
    1be8: 52928060     	mov	w0, #37891
    1bec: 72a00020     	movk	w0, #1, lsl #16
    1bf0: 53001c21     	uxtb	w1, w1
    1bf4: b4000c41     	cbz	x1, 0x1d7c <_mech_compact_closed_v2+0x37c>
    1bf8: 9b167e79     	mul	x25, x19, x22
    1bfc: 9bd67e60     	umulh	x0, x19, x22
    1c00: f100001f     	cmp	x0, #0
    1c04: 9a9f07e1     	cset	x1, ne
    1c08: 52928060     	mov	w0, #37891
    1c0c: 72a00020     	movk	w0, #1, lsl #16
    1c10: 53001c21     	uxtb	w1, w1
    1c14: 7100003f     	cmp	w1, #0
    1c18: 54000b21     	b.ne	0x1d7c <_mech_compact_closed_v2+0x37c>
    1c1c: 52928060     	mov	w0, #37891
    1c20: 72a00020     	movk	w0, #1, lsl #16
    1c24: 92fe0001     	mov	x1, #1152921504606846975
    1c28: eb01033f     	cmp	x25, x1
    1c2c: 54000a88     	b.hi	0x1d7c <_mech_compact_closed_v2+0x37c>
    1c30: d2800000     	mov	x0, #0
    1c34: d37df301     	lsl	x1, x24, #3
    1c38: f10006df     	cmp	x22, #1
    1c3c: 9a810001     	csel	x1, x0, x1, eq
    1c40: ab010000     	adds	x0, x0, x1
    1c44: 9a9f37e2     	cset	x2, hs
    1c48: d2840001     	mov	x1, #8192
    1c4c: 53001c42     	uxtb	w2, w2
    1c50: 7100005f     	cmp	w2, #0
    1c54: fa410002     	ccmp	x0, x1, #2, eq
    1c58: 540009a8     	b.hi	0x1d8c <_mech_compact_closed_v2+0x38c>
    1c5c: d2800103     	mov	x3, #8
    1c60: d2800004     	mov	x4, #0
    1c64: 9100c3e5     	add	x5, sp, #48
    1c68: 90000006     	adrp	x6, 0x1000 <_mech_compact_closed_v2+0x268>
    1c6c: f94000c6     	ldr	x6, [x6]
    1c70: aa1b03e0     	mov	x0, x27
    1c74: aa1903e1     	mov	x1, x25
    1c78: aa0303e2     	mov	x2, x3
    1c7c: d63f00c0     	blr	x6
    1c80: b50008e0     	cbnz	x0, 0x1d9c <_mech_compact_closed_v2+0x39c>
    1c84: f84303fa     	ldur	x26, [sp, #48]
    1c88: f84383e0     	ldur	x0, [sp, #56]
    1c8c: f84403fb     	ldur	x27, [sp, #64]
    1c90: f84483e0     	ldur	x0, [sp, #72]
    1c94: f84503e0     	ldur	x0, [sp, #80]
    1c98: f84583fc     	ldur	x28, [sp, #88]
    1c9c: 910183e0     	add	x0, sp, #96
    1ca0: f80603f5     	stur	x21, [sp, #96]
    1ca4: f80683f7     	stur	x23, [sp, #104]
    1ca8: f80703f8     	stur	x24, [sp, #112]
    1cac: f80783f6     	stur	x22, [sp, #120]
    1cb0: f80803f3     	stur	x19, [sp, #128]
    1cb4: f80883f9     	stur	x25, [sp, #136]
    1cb8: f80903f6     	stur	x22, [sp, #144]
    1cbc: f80983f4     	stur	x20, [sp, #152]
    1cc0: f10006df     	cmp	x22, #1
    1cc4: 54000080     	b.eq	0x1cd4 <_mech_compact_closed_v2+0x2d4>
    1cc8: aa1a03e1     	mov	x1, x26
    1ccc: 94000000     	bl	0x1ccc <_mech_compact_closed_v2+0x2cc>
    1cd0: 14000003     	b	0x1cdc <_mech_compact_closed_v2+0x2dc>
    1cd4: aa1a03e1     	mov	x1, x26
    1cd8: 94000000     	bl	0x1cd8 <_mech_compact_closed_v2+0x2d8>
    1cdc: b500007c     	cbnz	x28, 0x1ce8 <_mech_compact_closed_v2+0x2e8>
    1ce0: f84a03e2     	ldur	x2, [sp, #160]
    1ce4: 14000005     	b	0x1cf8 <_mech_compact_closed_v2+0x2f8>
    1ce8: f9400381     	ldr	x1, [x28]
    1cec: 91000421     	add	x1, x1, #1
    1cf0: f9000381     	str	x1, [x28]
    1cf4: f84a03e2     	ldur	x2, [sp, #160]
    1cf8: f900005a     	str	x26, [x2]
    1cfc: f9000459     	str	x25, [x2, #8]
    1d00: f900085b     	str	x27, [x2, #16]
    1d04: f9000c53     	str	x19, [x2, #24]
    1d08: f9001056     	str	x22, [x2, #32]
    1d0c: f900145c     	str	x28, [x2, #40]
    1d10: d2800001     	mov	x1, #0
    1d14: aa0103e0     	mov	x0, x1
    1d18: 9102c3ff     	add	sp, sp, #176
    1d1c: a8c153f3     	ldp	x19, x20, [sp], #16
    1d20: a8c15bf5     	ldp	x21, x22, [sp], #16
    1d24: a8c163f7     	ldp	x23, x24, [sp], #16
    1d28: a8c16bf9     	ldp	x25, x26, [sp], #16
    1d2c: a8c173fb     	ldp	x27, x28, [sp], #16
    1d30: a8c17bfd     	ldp	x29, x30, [sp], #16
    1d34: d65f0fff     	retab
    1d38: aa1b03e0     	mov	x0, x27
    1d3c: 94000000     	bl	0x1d3c <_mech_compact_closed_v2+0x33c>
    1d40: 9102c3ff     	add	sp, sp, #176
    1d44: a8c153f3     	ldp	x19, x20, [sp], #16
    1d48: a8c15bf5     	ldp	x21, x22, [sp], #16
    1d4c: a8c163f7     	ldp	x23, x24, [sp], #16
    1d50: a8c16bf9     	ldp	x25, x26, [sp], #16
    1d54: a8c173fb     	ldp	x27, x28, [sp], #16
    1d58: a8c17bfd     	ldp	x29, x30, [sp], #16
    1d5c: d65f0fff     	retab
    1d60: aa1b03e0     	mov	x0, x27
    1d64: f84a03e2     	ldur	x2, [sp, #160]
    1d68: 17fffff4     	b	0x1d38 <_mech_compact_closed_v2+0x338>
    1d6c: aa1b03e0     	mov	x0, x27
    1d70: aa1a03e1     	mov	x1, x26
    1d74: f84a03e2     	ldur	x2, [sp, #160]
    1d78: 17fffff0     	b	0x1d38 <_mech_compact_closed_v2+0x338>
    1d7c: aa1b03e0     	mov	x0, x27
    1d80: aa1a03e1     	mov	x1, x26
    1d84: f84a03e2     	ldur	x2, [sp, #160]
    1d88: 17ffffec     	b	0x1d38 <_mech_compact_closed_v2+0x338>
    1d8c: aa1b03e0     	mov	x0, x27
    1d90: aa1a03e1     	mov	x1, x26
    1d94: f84a03e2     	ldur	x2, [sp, #160]
    1d98: 17ffffe8     	b	0x1d38 <_mech_compact_closed_v2+0x338>
    1d9c: f84a03e2     	ldur	x2, [sp, #160]
    1da0: aa1b03e0     	mov	x0, x27
    1da4: aa1a03e1     	mov	x1, x26
    1da8: 17ffffe4     	b	0x1d38 <_mech_compact_closed_v2+0x338>
		...

0000000000001e00 <_mech_compact_f64_into_v1>:
    1e00: d503237f     	pacibsp
    1e04: a9bf7bfd     	stp	x29, x30, [sp, #-16]!
    1e08: 910003fd     	mov	x29, sp
    1e0c: d10103ff     	sub	sp, sp, #64
    1e10: aa0203ed     	mov	x13, x2
    1e14: f9400002     	ldr	x2, [x0]
    1e18: f9400407     	ldr	x7, [x0, #8]
    1e1c: f9400805     	ldr	x5, [x0, #16]
    1e20: f9400c04     	ldr	x4, [x0, #24]
    1e24: f9401003     	ldr	x3, [x0, #32]
    1e28: aa0003ee     	mov	x14, x0
    1e2c: 9b037c86     	mul	x6, x4, x3
    1e30: 9bc37c80     	umulh	x0, x4, x3
    1e34: f100001f     	cmp	x0, #0
    1e38: 9a9f07e8     	cset	x8, ne
    1e3c: 52928060     	mov	w0, #37891
    1e40: 72a00020     	movk	w0, #1, lsl #16
    1e44: 53001d08     	uxtb	w8, w8
    1e48: 7100011f     	cmp	w8, #0
    1e4c: 54001a01     	b.ne	0x218c <_mech_compact_f64_into_v1+0x38c>
    1e50: 92fe0008     	mov	x8, #1152921504606846975
    1e54: 52928060     	mov	w0, #37891
    1e58: 72a00020     	movk	w0, #1, lsl #16
    1e5c: eb0700df     	cmp	x6, x7
    1e60: fa4500e2     	ccmp	x7, x5, #2, eq
    1e64: fa4890e2     	ccmp	x7, x8, #2, ls
    1e68: 54001928     	b.hi	0x218c <_mech_compact_f64_into_v1+0x38c>
    1e6c: d37df0e0     	lsl	x0, x7, #3
    1e70: ab000040     	adds	x0, x2, x0
    1e74: 9a9f37e0     	cset	x0, hs
    1e78: f10000ff     	cmp	x7, #0
    1e7c: 9a9f17e5     	cset	x5, eq
    1e80: f100005f     	cmp	x2, #0
    1e84: 9a9f07e6     	cset	x6, ne
    1e88: 2a0600a5     	orr	w5, w5, w6
    1e8c: 92400846     	and	x6, x2, #0x7
    1e90: f10000df     	cmp	x6, #0
    1e94: 9a9f17e6     	cset	x6, eq
    1e98: 0a0600a5     	and	w5, w5, w6
    1e9c: 53001c00     	uxtb	w0, w0
    1ea0: 7100001f     	cmp	w0, #0
    1ea4: 9a9f17e0     	cset	x0, eq
    1ea8: 0a0000a5     	and	w5, w5, w0
    1eac: 52928060     	mov	w0, #37891
    1eb0: 72a00020     	movk	w0, #1, lsl #16
    1eb4: 53001ca5     	uxtb	w5, w5
    1eb8: b40016a5     	cbz	x5, 0x218c <_mech_compact_f64_into_v1+0x38c>
    1ebc: aa0e03e0     	mov	x0, x14
    1ec0: f9401806     	ldr	x6, [x0, #48]
    1ec4: f9401c08     	ldr	x8, [x0, #56]
    1ec8: f940200a     	ldr	x10, [x0, #64]
    1ecc: f9402409     	ldr	x9, [x0, #72]
    1ed0: f9402805     	ldr	x5, [x0, #80]
    1ed4: 9b057d2b     	mul	x11, x9, x5
    1ed8: 9bc57d20     	umulh	x0, x9, x5
    1edc: f100001f     	cmp	x0, #0
    1ee0: 9a9f07ec     	cset	x12, ne
    1ee4: 52928060     	mov	w0, #37891
    1ee8: 72a00020     	movk	w0, #1, lsl #16
    1eec: 53001d8c     	uxtb	w12, w12
    1ef0: 7100019f     	cmp	w12, #0
    1ef4: 54001541     	b.ne	0x219c <_mech_compact_f64_into_v1+0x39c>
    1ef8: 92fe000c     	mov	x12, #1152921504606846975
    1efc: 52928060     	mov	w0, #37891
    1f00: 72a00020     	movk	w0, #1, lsl #16
    1f04: eb08017f     	cmp	x11, x8
    1f08: fa4a0102     	ccmp	x8, x10, #2, eq
    1f0c: fa4c9102     	ccmp	x8, x12, #2, ls
    1f10: 54001468     	b.hi	0x219c <_mech_compact_f64_into_v1+0x39c>
    1f14: d37df100     	lsl	x0, x8, #3
    1f18: ab0000c0     	adds	x0, x6, x0
    1f1c: 9a9f37e0     	cset	x0, hs
    1f20: f100011f     	cmp	x8, #0
    1f24: 9a9f17ea     	cset	x10, eq
    1f28: f10000df     	cmp	x6, #0
    1f2c: 9a9f07eb     	cset	x11, ne
    1f30: 2a0b014a     	orr	w10, w10, w11
    1f34: 924008cb     	and	x11, x6, #0x7
    1f38: f100017f     	cmp	x11, #0
    1f3c: 9a9f17eb     	cset	x11, eq
    1f40: 0a0b014a     	and	w10, w10, w11
    1f44: 53001c00     	uxtb	w0, w0
    1f48: 7100001f     	cmp	w0, #0
    1f4c: 9a9f17e0     	cset	x0, eq
    1f50: 0a00014a     	and	w10, w10, w0
    1f54: 52928060     	mov	w0, #37891
    1f58: 72a00020     	movk	w0, #1, lsl #16
    1f5c: 53001d4a     	uxtb	w10, w10
    1f60: b40011ea     	cbz	x10, 0x219c <_mech_compact_f64_into_v1+0x39c>
    1f64: 52928060     	mov	w0, #37891
    1f68: 72a00020     	movk	w0, #1, lsl #16
    1f6c: eb09007f     	cmp	x3, x9
    1f70: 54001161     	b.ne	0x219c <_mech_compact_f64_into_v1+0x39c>
    1f74: 9b057c89     	mul	x9, x4, x5
    1f78: 9bc57c80     	umulh	x0, x4, x5
    1f7c: f100001f     	cmp	x0, #0
    1f80: 9a9f07ea     	cset	x10, ne
    1f84: 52928060     	mov	w0, #37891
    1f88: 72a00020     	movk	w0, #1, lsl #16
    1f8c: 53001d4a     	uxtb	w10, w10
    1f90: 7100015f     	cmp	w10, #0
    1f94: 54001041     	b.ne	0x219c <_mech_compact_f64_into_v1+0x39c>
    1f98: 52928060     	mov	w0, #37891
    1f9c: 72a00020     	movk	w0, #1, lsl #16
    1fa0: 92fe000a     	mov	x10, #1152921504606846975
    1fa4: eb0a013f     	cmp	x9, x10
    1fa8: 54000fa8     	b.hi	0x219c <_mech_compact_f64_into_v1+0x39c>
    1fac: 5280002a     	mov	w10, #1
    1fb0: 52928060     	mov	w0, #37891
    1fb4: 72a00020     	movk	w0, #1, lsl #16
    1fb8: 53001d4a     	uxtb	w10, w10
    1fbc: b4000f8a     	cbz	x10, 0x21ac <_mech_compact_f64_into_v1+0x3ac>
    1fc0: 9b057c6a     	mul	x10, x3, x5
    1fc4: 9bc57c6b     	umulh	x11, x3, x5
    1fc8: f100017f     	cmp	x11, #0
    1fcc: 9a9f07eb     	cset	x11, ne
    1fd0: 52928060     	mov	w0, #37891
    1fd4: 72a00020     	movk	w0, #1, lsl #16
    1fd8: 53001d6b     	uxtb	w11, w11
    1fdc: 7100017f     	cmp	w11, #0
    1fe0: 54000e61     	b.ne	0x21ac <_mech_compact_f64_into_v1+0x3ac>
    1fe4: 52928060     	mov	w0, #37891
    1fe8: 72a00020     	movk	w0, #1, lsl #16
    1fec: 92fe000c     	mov	x12, #1152921504606846975
    1ff0: eb0c015f     	cmp	x10, x12
    1ff4: 54000dc8     	b.hi	0x21ac <_mech_compact_f64_into_v1+0x3ac>
    1ff8: d2800000     	mov	x0, #0
    1ffc: d37df12b     	lsl	x11, x9, #3
    2000: f10004bf     	cmp	x5, #1
    2004: 9a8b000b     	csel	x11, x0, x11, eq
    2008: ab0b0000     	adds	x0, x0, x11
    200c: 9a9f37ec     	cset	x12, hs
    2010: d284000b     	mov	x11, #8192
    2014: 53001d8c     	uxtb	w12, w12
    2018: 7100019f     	cmp	w12, #0
    201c: fa4b0002     	ccmp	x0, x11, #2, eq
    2020: 54000ce8     	b.hi	0x21bc <_mech_compact_f64_into_v1+0x3bc>
    2024: 52928060     	mov	w0, #37891
    2028: 72a00020     	movk	w0, #1, lsl #16
    202c: aa0d03eb     	mov	x11, x13
    2030: eb0a017f     	cmp	x11, x10
    2034: 54000d03     	b.lo	0x21d4 <_mech_compact_f64_into_v1+0x3d4>
    2038: d37df14c     	lsl	x12, x10, #3
    203c: ab0c002b     	adds	x11, x1, x12
    2040: 9a9f37ed     	cset	x13, hs
    2044: 52928060     	mov	w0, #37891
    2048: 72a00020     	movk	w0, #1, lsl #16
    204c: 53001dad     	uxtb	w13, w13
    2050: 710001bf     	cmp	w13, #0
    2054: 54000c01     	b.ne	0x21d4 <_mech_compact_f64_into_v1+0x3d4>
    2058: 92400820     	and	x0, x1, #0x7
    205c: f100001f     	cmp	x0, #0
    2060: 9a9f17e0     	cset	x0, eq
    2064: f100003f     	cmp	x1, #0
    2068: 9a9f07ed     	cset	x13, ne
    206c: 0a0d0000     	and	w0, w0, w13
    2070: f100019f     	cmp	x12, #0
    2074: 9a9f17ec     	cset	x12, eq
    2078: 2a0c000c     	orr	w12, w0, w12
    207c: 52928060     	mov	w0, #37891
    2080: 72a00020     	movk	w0, #1, lsl #16
    2084: 53001d8c     	uxtb	w12, w12
    2088: b4000a6c     	cbz	x12, 0x21d4 <_mech_compact_f64_into_v1+0x3d4>
    208c: eb02017f     	cmp	x11, x2
    2090: 9a9f87e0     	cset	x0, ls
    2094: 8b070c47     	add	x7, x2, x7, lsl #3
    2098: eb0100ff     	cmp	x7, x1
    209c: 9a9f87ec     	cset	x12, ls
    20a0: 2a0c0000     	orr	w0, w0, w12
    20a4: eb07005f     	cmp	x2, x7
    20a8: 9a9f17ec     	cset	x12, eq
    20ac: eb0b003f     	cmp	x1, x11
    20b0: 9a9f17e7     	cset	x7, eq
    20b4: 2a07018c     	orr	w12, w12, w7
    20b8: 2a0c000c     	orr	w12, w0, w12
    20bc: 52928060     	mov	w0, #37891
    20c0: 72a00020     	movk	w0, #1, lsl #16
    20c4: 53001d8c     	uxtb	w12, w12
    20c8: b400086c     	cbz	x12, 0x21d4 <_mech_compact_f64_into_v1+0x3d4>
    20cc: eb06017f     	cmp	x11, x6
    20d0: 9a9f87e0     	cset	x0, ls
    20d4: 8b080cc8     	add	x8, x6, x8, lsl #3
    20d8: eb01011f     	cmp	x8, x1
    20dc: 9a9f87ec     	cset	x12, ls
    20e0: 2a0c0000     	orr	w0, w0, w12
    20e4: eb0800df     	cmp	x6, x8
    20e8: 9a9f17e8     	cset	x8, eq
    20ec: 2a070108     	orr	w8, w8, w7
    20f0: 2a080008     	orr	w8, w0, w8
    20f4: 52928060     	mov	w0, #37891
    20f8: 72a00020     	movk	w0, #1, lsl #16
    20fc: 53001d08     	uxtb	w8, w8
    2100: b40006a8     	cbz	x8, 0x21d4 <_mech_compact_f64_into_v1+0x3d4>
    2104: aa0e03e0     	mov	x0, x14
    2108: eb00017f     	cmp	x11, x0
    210c: 9a9f87e8     	cset	x8, ls
    2110: 9101800b     	add	x11, x0, #96
    2114: eb01017f     	cmp	x11, x1
    2118: 9a9f87ec     	cset	x12, ls
    211c: 2a0c0108     	orr	w8, w8, w12
    2120: eb0b001f     	cmp	x0, x11
    2124: 9a9f17e0     	cset	x0, eq
    2128: 2a070000     	orr	w0, w0, w7
    212c: 2a000107     	orr	w7, w8, w0
    2130: 52928060     	mov	w0, #37891
    2134: 72a00020     	movk	w0, #1, lsl #16
    2138: 53001ce7     	uxtb	w7, w7
    213c: b40004c7     	cbz	x7, 0x21d4 <_mech_compact_f64_into_v1+0x3d4>
    2140: 910003e0     	mov	x0, sp
    2144: f80003e2     	stur	x2, [sp]
    2148: f80083e6     	stur	x6, [sp, #8]
    214c: f80103e9     	stur	x9, [sp, #16]
    2150: f80183e5     	stur	x5, [sp, #24]
    2154: f80203e3     	stur	x3, [sp, #32]
    2158: f80283ea     	stur	x10, [sp, #40]
    215c: f80303e5     	stur	x5, [sp, #48]
    2160: f80383e4     	stur	x4, [sp, #56]
    2164: f10004bf     	cmp	x5, #1
    2168: 54000060     	b.eq	0x2174 <_mech_compact_f64_into_v1+0x374>
    216c: 94000000     	bl	0x216c <_mech_compact_f64_into_v1+0x36c>
    2170: 14000002     	b	0x2178 <_mech_compact_f64_into_v1+0x378>
    2174: 94000000     	bl	0x2174 <_mech_compact_f64_into_v1+0x374>
    2178: d2800001     	mov	x1, #0
    217c: aa0103e0     	mov	x0, x1
    2180: 910103ff     	add	sp, sp, #64
    2184: a8c17bfd     	ldp	x29, x30, [sp], #16
    2188: d65f0fff     	retab
    218c: d2800041     	mov	x1, #2
    2190: 910103ff     	add	sp, sp, #64
    2194: a8c17bfd     	ldp	x29, x30, [sp], #16
    2198: d65f0fff     	retab
    219c: d2800061     	mov	x1, #3
    21a0: 910103ff     	add	sp, sp, #64
    21a4: a8c17bfd     	ldp	x29, x30, [sp], #16
    21a8: d65f0fff     	retab
    21ac: d2800081     	mov	x1, #4
    21b0: 910103ff     	add	sp, sp, #64
    21b4: a8c17bfd     	ldp	x29, x30, [sp], #16
    21b8: d65f0fff     	retab
    21bc: 52926060     	mov	w0, #37635
    21c0: 72a00020     	movk	w0, #1, lsl #16
    21c4: d2800061     	mov	x1, #3
    21c8: 910103ff     	add	sp, sp, #64
    21cc: a8c17bfd     	ldp	x29, x30, [sp], #16
    21d0: d65f0fff     	retab
    21d4: d2800081     	mov	x1, #4
    21d8: 910103ff     	add	sp, sp, #64
    21dc: a8c17bfd     	ldp	x29, x30, [sp], #16
    21e0: d65f0fff     	retab
