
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
    148c: f81f0ff5     	str	x21, [sp, #-16]!
    1490: a9bf53f3     	stp	x19, x20, [sp, #-16]!
    1494: f9400002     	ldr	x2, [x0]
    1498: f9400404     	ldr	x4, [x0, #8]
    149c: f9401006     	ldr	x6, [x0, #32]
    14a0: f9401415     	ldr	x21, [x0, #40]
    14a4: f9401c03     	ldr	x3, [x0, #56]
    14a8: b4000e75     	cbz	x21, 0x1674 <_mech_compact_f64_streamed_product_column+0x1f4>
    14ac: b50001c3     	cbnz	x3, 0x14e4 <_mech_compact_f64_streamed_product_column+0x64>
    14b0: d280000b     	mov	x11, #0
    14b4: d341fea2     	lsr	x2, x21, #1
    14b8: eb02017f     	cmp	x11, x2
    14bc: 540000c3     	b.lo	0x14d4 <_mech_compact_f64_streamed_product_column+0x54>
    14c0: 36000db5     	tbz	w21, #0, 0x1674 <_mech_compact_f64_streamed_product_column+0x1f4>
    14c4: 0f000400     	movi.2s	v0, #0
    14c8: d10006a0     	sub	x0, x21, #1
    14cc: fc207820     	str	d0, [x1, x0, lsl #3]
    14d0: 14000069     	b	0x1674 <_mech_compact_f64_streamed_product_column+0x1f4>
    14d4: 4f00e400     	movi.16b	v0, #0
    14d8: 3cab7820     	str	q0, [x1, x11, lsl #4]
    14dc: 9100056b     	add	x11, x11, #1
    14e0: 17fffff6     	b	0x14b8 <_mech_compact_f64_streamed_product_column+0x38>
    14e4: d2800028     	mov	x8, #1
    14e8: d341fcc5     	lsr	x5, x6, #1
    14ec: d2800009     	mov	x9, #0
    14f0: 0f000406     	movi.2s	v6, #0
    14f4: f10000bf     	cmp	x5, #0
    14f8: 540000c0     	b.eq	0x1510 <_mech_compact_f64_streamed_product_column+0x90>
    14fc: aa0503e7     	mov	x7, x5
    1500: aa0403ea     	mov	x10, x4
    1504: aa0203eb     	mov	x11, x2
    1508: 4ea61cc0     	mov.16b	v0, v6
    150c: 14000005     	b	0x1520 <_mech_compact_f64_streamed_product_column+0xa0>
    1510: aa0403ea     	mov	x10, x4
    1514: aa0203eb     	mov	x11, x2
    1518: 4ea61cc0     	mov.16b	v0, v6
    151c: 1400000e     	b	0x1554 <_mech_compact_f64_streamed_product_column+0xd4>
    1520: 3dc00161     	ldr	q1, [x11]
    1524: 3dc00142     	ldr	q2, [x10]
    1528: 9100416b     	add	x11, x11, #16
    152c: 9100414a     	add	x10, x10, #16
    1530: d10004ec     	sub	x12, x7, #1
    1534: 6e62dc21     	fmul.2d	v1, v1, v2
    1538: 1e612802     	fadd	d2, d0, d1
    153c: 5e180421     	mov	d1, v1[1]
    1540: 1e612840     	fadd	d0, d2, d1
    1544: f10004ff     	cmp	x7, #1
    1548: 54000060     	b.eq	0x1554 <_mech_compact_f64_streamed_product_column+0xd4>
    154c: aa0c03e7     	mov	x7, x12
    1550: 17fffff4     	b	0x1520 <_mech_compact_f64_streamed_product_column+0xa0>
    1554: 924000c7     	and	x7, x6, #0x1
    1558: f10000ff     	cmp	x7, #0
    155c: 540000a0     	b.eq	0x1570 <_mech_compact_f64_streamed_product_column+0xf0>
    1560: fd400170     	ldr	d16, [x11]
    1564: fd400151     	ldr	d17, [x10]
    1568: 1e710a10     	fmul	d16, d16, d17
    156c: 1e702800     	fadd	d0, d0, d16
    1570: d343feaa     	lsr	x10, x21, #3
    1574: aa0103eb     	mov	x11, x1
    1578: aa0903ec     	mov	x12, x9
    157c: aa0203ed     	mov	x13, x2
    1580: eb0a019f     	cmp	x12, x10
    1584: 54001a63     	b.lo	0x18d0 <_mech_compact_f64_streamed_product_column+0x450>
    1588: 92400aac     	and	x12, x21, #0x7
    158c: d341fd8c     	lsr	x12, x12, #1
    1590: aa0903ee     	mov	x14, x9
    1594: eb0c01df     	cmp	x14, x12
    1598: 540018e3     	b.lo	0x18b4 <_mech_compact_f64_streamed_product_column+0x434>
    159c: 360000f5     	tbz	w21, #0, 0x15b8 <_mech_compact_f64_streamed_product_column+0x138>
    15a0: 92400aa0     	and	x0, x21, #0x7
    15a4: d1000400     	sub	x0, x0, #1
    15a8: fc6079b1     	ldr	d17, [x13, x0, lsl #3]
    15ac: 1e600a31     	fmul	d17, d17, d0
    15b0: 1e7128d1     	fadd	d17, d6, d17
    15b4: fc207971     	str	d17, [x11, x0, lsl #3]
    15b8: d1000460     	sub	x0, x3, #1
    15bc: d341fc0b     	lsr	x11, x0, #1
    15c0: aa0903ed     	mov	x13, x9
    15c4: eb0b01bf     	cmp	x13, x11
    15c8: 540009c3     	b.lo	0x1700 <_mech_compact_f64_streamed_product_column+0x280>
    15cc: d1000460     	sub	x0, x3, #1
    15d0: 36000520     	tbz	w0, #0, 0x1674 <_mech_compact_f64_streamed_product_column+0x1f4>
    15d4: d1000460     	sub	x0, x3, #1
    15d8: 9b067c00     	mul	x0, x0, x6
    15dc: 8b000c46     	add	x6, x2, x0, lsl #3
    15e0: f10000bf     	cmp	x5, #0
    15e4: 540001c0     	b.eq	0x161c <_mech_compact_f64_streamed_product_column+0x19c>
    15e8: 3dc000dc     	ldr	q28, [x6]
    15ec: 3dc0009d     	ldr	q29, [x4]
    15f0: 910040c6     	add	x6, x6, #16
    15f4: 91004084     	add	x4, x4, #16
    15f8: d10004a8     	sub	x8, x5, #1
    15fc: 6e7ddf9c     	fmul.2d	v28, v28, v29
    1600: 1e7c28dd     	fadd	d29, d6, d28
    1604: 5e18079c     	mov	d28, v28[1]
    1608: 1e7c2ba6     	fadd	d6, d29, d28
    160c: f10004bf     	cmp	x5, #1
    1610: 54000060     	b.eq	0x161c <_mech_compact_f64_streamed_product_column+0x19c>
    1614: aa0803e5     	mov	x5, x8
    1618: 17fffff4     	b	0x15e8 <_mech_compact_f64_streamed_product_column+0x168>
    161c: f10000ff     	cmp	x7, #0
    1620: 540000a0     	b.eq	0x1634 <_mech_compact_f64_streamed_product_column+0x1b4>
    1624: fd4000c0     	ldr	d0, [x6]
    1628: fd400081     	ldr	d1, [x4]
    162c: 1e610800     	fmul	d0, d0, d1
    1630: 1e6028c6     	fadd	d6, d6, d0
    1634: d1000460     	sub	x0, x3, #1
    1638: 9b157c00     	mul	x0, x0, x21
    163c: 8b000c42     	add	x2, x2, x0, lsl #3
    1640: aa0903e3     	mov	x3, x9
    1644: eb0a007f     	cmp	x3, x10
    1648: 540002c3     	b.lo	0x16a0 <_mech_compact_f64_streamed_product_column+0x220>
    164c: eb0c013f     	cmp	x9, x12
    1650: 540001a3     	b.lo	0x1684 <_mech_compact_f64_streamed_product_column+0x204>
    1654: 36000115     	tbz	w21, #0, 0x1674 <_mech_compact_f64_streamed_product_column+0x1f4>
    1658: 92400aa0     	and	x0, x21, #0x7
    165c: d1000400     	sub	x0, x0, #1
    1660: fc607840     	ldr	d0, [x2, x0, lsl #3]
    1664: fc607821     	ldr	d1, [x1, x0, lsl #3]
    1668: 1e660800     	fmul	d0, d0, d6
    166c: 1e602820     	fadd	d0, d1, d0
    1670: fc207820     	str	d0, [x1, x0, lsl #3]
    1674: a8c153f3     	ldp	x19, x20, [sp], #16
    1678: f84107f5     	ldr	x21, [sp], #16
    167c: a8c17bfd     	ldp	x29, x30, [sp], #16
    1680: d65f0fff     	retab
    1684: 3ce97840     	ldr	q0, [x2, x9, lsl #4]
    1688: 3ce97821     	ldr	q1, [x1, x9, lsl #4]
    168c: 4fc69000     	fmul.2d	v0, v0, v6[0]
    1690: 4e60d420     	fadd.2d	v0, v1, v0
    1694: 3ca97820     	str	q0, [x1, x9, lsl #4]
    1698: 91000529     	add	x9, x9, #1
    169c: 17ffffec     	b	0x164c <_mech_compact_f64_streamed_product_column+0x1cc>
    16a0: 3dc00040     	ldr	q0, [x2]
    16a4: 3dc00021     	ldr	q1, [x1]
    16a8: 4fc69000     	fmul.2d	v0, v0, v6[0]
    16ac: 4e60d420     	fadd.2d	v0, v1, v0
    16b0: 3d800020     	str	q0, [x1]
    16b4: 3dc00440     	ldr	q0, [x2, #16]
    16b8: 3dc00421     	ldr	q1, [x1, #16]
    16bc: 4fc69000     	fmul.2d	v0, v0, v6[0]
    16c0: 4e60d420     	fadd.2d	v0, v1, v0
    16c4: 3d800420     	str	q0, [x1, #16]
    16c8: 3dc00840     	ldr	q0, [x2, #32]
    16cc: 3dc00821     	ldr	q1, [x1, #32]
    16d0: 4fc69000     	fmul.2d	v0, v0, v6[0]
    16d4: 4e60d420     	fadd.2d	v0, v1, v0
    16d8: 3d800820     	str	q0, [x1, #32]
    16dc: 3dc00c40     	ldr	q0, [x2, #48]
    16e0: 3dc00c21     	ldr	q1, [x1, #48]
    16e4: 4fc69000     	fmul.2d	v0, v0, v6[0]
    16e8: 4e60d420     	fadd.2d	v0, v1, v0
    16ec: 3d800c20     	str	q0, [x1, #48]
    16f0: 91000463     	add	x3, x3, #1
    16f4: 91010042     	add	x2, x2, #64
    16f8: 91010021     	add	x1, x1, #64
    16fc: 17ffffd2     	b	0x1644 <_mech_compact_f64_streamed_product_column+0x1c4>
    1700: 8b0d0500     	add	x0, x8, x13, lsl #1
    1704: 9b067c00     	mul	x0, x0, x6
    1708: 8b000c4f     	add	x15, x2, x0, lsl #3
    170c: 8b060dee     	add	x14, x15, x6, lsl #3
    1710: b40000c5     	cbz	x5, 0x1728 <_mech_compact_f64_streamed_product_column+0x2a8>
    1714: aa0403f3     	mov	x19, x4
    1718: aa0503f4     	mov	x20, x5
    171c: 4ea61cc7     	mov.16b	v7, v6
    1720: 4ea61cd0     	mov.16b	v16, v6
    1724: 14000005     	b	0x1738 <_mech_compact_f64_streamed_product_column+0x2b8>
    1728: aa0403f3     	mov	x19, x4
    172c: 4ea61cc7     	mov.16b	v7, v6
    1730: 4ea61cd0     	mov.16b	v16, v6
    1734: 14000011     	b	0x1778 <_mech_compact_f64_streamed_product_column+0x2f8>
    1738: 3dc00260     	ldr	q0, [x19]
    173c: 3dc001e2     	ldr	q2, [x15]
    1740: 3dc001c1     	ldr	q1, [x14]
    1744: d1000694     	sub	x20, x20, #1
    1748: 910041ef     	add	x15, x15, #16
    174c: 910041ce     	add	x14, x14, #16
    1750: 91004273     	add	x19, x19, #16
    1754: 6e60dc42     	fmul.2d	v2, v2, v0
    1758: 1e6228e3     	fadd	d3, d7, d2
    175c: 5e180442     	mov	d2, v2[1]
    1760: 1e622867     	fadd	d7, d3, d2
    1764: 6e60dc20     	fmul.2d	v0, v1, v0
    1768: 1e602a01     	fadd	d1, d16, d0
    176c: 5e180400     	mov	d0, v0[1]
    1770: 1e602830     	fadd	d16, d1, d0
    1774: b5fffe34     	cbnz	x20, 0x1738 <_mech_compact_f64_streamed_product_column+0x2b8>
    1778: 36000106     	tbz	w6, #0, 0x1798 <_mech_compact_f64_streamed_product_column+0x318>
    177c: fd400261     	ldr	d1, [x19]
    1780: fd4001e3     	ldr	d3, [x15]
    1784: fd4001c2     	ldr	d2, [x14]
    1788: 1e610863     	fmul	d3, d3, d1
    178c: 1e6328e7     	fadd	d7, d7, d3
    1790: 1e610841     	fmul	d1, d2, d1
    1794: 1e612a10     	fadd	d16, d16, d1
    1798: 8b0d050e     	add	x14, x8, x13, lsl #1
    179c: 9b157dce     	mul	x14, x14, x21
    17a0: 8b0e0c53     	add	x19, x2, x14, lsl #3
    17a4: 8b150e6f     	add	x15, x19, x21, lsl #3
    17a8: aa0103ee     	mov	x14, x1
    17ac: aa0903f4     	mov	x20, x9
    17b0: eb0a029f     	cmp	x20, x10
    17b4: 54000363     	b.lo	0x1820 <_mech_compact_f64_streamed_product_column+0x3a0>
    17b8: aa0903f4     	mov	x20, x9
    17bc: eb0c029f     	cmp	x20, x12
    17c0: 540001c3     	b.lo	0x17f8 <_mech_compact_f64_streamed_product_column+0x378>
    17c4: 36000175     	tbz	w21, #0, 0x17f0 <_mech_compact_f64_streamed_product_column+0x370>
    17c8: 92400aa0     	and	x0, x21, #0x7
    17cc: d1000414     	sub	x20, x0, #1
    17d0: fc747a72     	ldr	d18, [x19, x20, lsl #3]
    17d4: fc7479f1     	ldr	d17, [x15, x20, lsl #3]
    17d8: fc7479d3     	ldr	d19, [x14, x20, lsl #3]
    17dc: 1e670a52     	fmul	d18, d18, d7
    17e0: 1e722a72     	fadd	d18, d19, d18
    17e4: 1e700a30     	fmul	d16, d17, d16
    17e8: 1e702a50     	fadd	d16, d18, d16
    17ec: fc3479d0     	str	d16, [x14, x20, lsl #3]
    17f0: 910005ad     	add	x13, x13, #1
    17f4: 17ffff74     	b	0x15c4 <_mech_compact_f64_streamed_product_column+0x144>
    17f8: 3cf47a72     	ldr	q18, [x19, x20, lsl #4]
    17fc: 3cf479f1     	ldr	q17, [x15, x20, lsl #4]
    1800: 3cf479d3     	ldr	q19, [x14, x20, lsl #4]
    1804: 4fc79252     	fmul.2d	v18, v18, v7[0]
    1808: 4e72d672     	fadd.2d	v18, v19, v18
    180c: 4fd09231     	fmul.2d	v17, v17, v16[0]
    1810: 4e71d651     	fadd.2d	v17, v18, v17
    1814: 3cb479d1     	str	q17, [x14, x20, lsl #4]
    1818: 91000694     	add	x20, x20, #1
    181c: 17ffffe8     	b	0x17bc <_mech_compact_f64_streamed_product_column+0x33c>
    1820: 3dc00272     	ldr	q18, [x19]
    1824: 3dc001f1     	ldr	q17, [x15]
    1828: 3dc001d3     	ldr	q19, [x14]
    182c: 4fc79252     	fmul.2d	v18, v18, v7[0]
    1830: 4e72d672     	fadd.2d	v18, v19, v18
    1834: 4fd09231     	fmul.2d	v17, v17, v16[0]
    1838: 4e71d651     	fadd.2d	v17, v18, v17
    183c: 3d8001d1     	str	q17, [x14]
    1840: 3dc00672     	ldr	q18, [x19, #16]
    1844: 3dc005f1     	ldr	q17, [x15, #16]
    1848: 3dc005d3     	ldr	q19, [x14, #16]
    184c: 4fc79252     	fmul.2d	v18, v18, v7[0]
    1850: 4e72d672     	fadd.2d	v18, v19, v18
    1854: 4fd09231     	fmul.2d	v17, v17, v16[0]
    1858: 4e71d651     	fadd.2d	v17, v18, v17
    185c: 3d8005d1     	str	q17, [x14, #16]
    1860: 3dc00a72     	ldr	q18, [x19, #32]
    1864: 3dc009f1     	ldr	q17, [x15, #32]
    1868: 3dc009d3     	ldr	q19, [x14, #32]
    186c: 4fc79252     	fmul.2d	v18, v18, v7[0]
    1870: 4e72d672     	fadd.2d	v18, v19, v18
    1874: 4fd09231     	fmul.2d	v17, v17, v16[0]
    1878: 4e71d651     	fadd.2d	v17, v18, v17
    187c: 3d8009d1     	str	q17, [x14, #32]
    1880: 3dc00e73     	ldr	q19, [x19, #48]
    1884: 3dc00df2     	ldr	q18, [x15, #48]
    1888: 3dc00dd4     	ldr	q20, [x14, #48]
    188c: 4fc79273     	fmul.2d	v19, v19, v7[0]
    1890: 4e73d693     	fadd.2d	v19, v20, v19
    1894: 4fd09252     	fmul.2d	v18, v18, v16[0]
    1898: 4e72d672     	fadd.2d	v18, v19, v18
    189c: 3d800dd2     	str	q18, [x14, #48]
    18a0: 91000694     	add	x20, x20, #1
    18a4: 91010273     	add	x19, x19, #64
    18a8: 910101ef     	add	x15, x15, #64
    18ac: 910101ce     	add	x14, x14, #64
    18b0: 17ffffc0     	b	0x17b0 <_mech_compact_f64_streamed_product_column+0x330>
    18b4: 3cee79b4     	ldr	q20, [x13, x14, lsl #4]
    18b8: 4f00e415     	movi.16b	v21, #0
    18bc: 4fc09294     	fmul.2d	v20, v20, v0[0]
    18c0: 4e74d6b4     	fadd.2d	v20, v21, v20
    18c4: 3cae7974     	str	q20, [x11, x14, lsl #4]
    18c8: 910005ce     	add	x14, x14, #1
    18cc: 17ffff32     	b	0x1594 <_mech_compact_f64_streamed_product_column+0x114>
    18d0: 3dc001b7     	ldr	q23, [x13]
    18d4: 4f00e416     	movi.16b	v22, #0
    18d8: 4fc092f7     	fmul.2d	v23, v23, v0[0]
    18dc: 4e77d6d7     	fadd.2d	v23, v22, v23
    18e0: 3d800177     	str	q23, [x11]
    18e4: 3dc005b7     	ldr	q23, [x13, #16]
    18e8: 4fc092f7     	fmul.2d	v23, v23, v0[0]
    18ec: 4e77d6d7     	fadd.2d	v23, v22, v23
    18f0: 3d800577     	str	q23, [x11, #16]
    18f4: 3dc009b8     	ldr	q24, [x13, #32]
    18f8: 4fc09318     	fmul.2d	v24, v24, v0[0]
    18fc: 4e78d6d8     	fadd.2d	v24, v22, v24
    1900: 3d800978     	str	q24, [x11, #32]
    1904: 3dc00db9     	ldr	q25, [x13, #48]
    1908: 4fc09339     	fmul.2d	v25, v25, v0[0]
    190c: 4e79d6d9     	fadd.2d	v25, v22, v25
    1910: 3d800d79     	str	q25, [x11, #48]
    1914: 9100058c     	add	x12, x12, #1
    1918: 910101ad     	add	x13, x13, #64
    191c: 9101016b     	add	x11, x11, #64
    1920: 17ffff18     	b	0x1580 <_mech_compact_f64_streamed_product_column+0x100>
		...

0000000000001980 <_mech_compact_closed_v2>:
    1980: d503237f     	pacibsp
    1984: a9bf7bfd     	stp	x29, x30, [sp, #-16]!
    1988: 910003fd     	mov	x29, sp
    198c: a9bf73fb     	stp	x27, x28, [sp, #-16]!
    1990: a9bf6bf9     	stp	x25, x26, [sp, #-16]!
    1994: a9bf63f7     	stp	x23, x24, [sp, #-16]!
    1998: a9bf5bf5     	stp	x21, x22, [sp, #-16]!
    199c: a9bf53f3     	stp	x19, x20, [sp, #-16]!
    19a0: d102c3ff     	sub	sp, sp, #176
    19a4: aa0103fa     	mov	x26, x1
    19a8: aa0003fb     	mov	x27, x0
    19ac: f80a03e2     	stur	x2, [sp, #160]
    19b0: 90000001     	adrp	x1, 0x1000 <_mech_compact_closed_v2+0x30>
    19b4: f9400021     	ldr	x1, [x1]
    19b8: d63f0020     	blr	x1
    19bc: b40000a0     	cbz	x0, 0x19d0 <_mech_compact_closed_v2+0x50>
    19c0: aa1b03e0     	mov	x0, x27
    19c4: aa1a03e1     	mov	x1, x26
    19c8: f84a03e2     	ldur	x2, [sp, #160]
    19cc: 140000bb     	b	0x1cb8 <_mech_compact_closed_v2+0x338>
    19d0: aa1a03e1     	mov	x1, x26
    19d4: f9400035     	ldr	x21, [x1]
    19d8: f9400420     	ldr	x0, [x1, #8]
    19dc: f9400823     	ldr	x3, [x1, #16]
    19e0: f9400c34     	ldr	x20, [x1, #24]
    19e4: f9401033     	ldr	x19, [x1, #32]
    19e8: 9b137e84     	mul	x4, x20, x19
    19ec: 9bd37e82     	umulh	x2, x20, x19
    19f0: f100005f     	cmp	x2, #0
    19f4: 9a9f07e5     	cset	x5, ne
    19f8: 52928062     	mov	w2, #37891
    19fc: 72a00022     	movk	w2, #1, lsl #16
    1a00: 53001ca5     	uxtb	w5, w5
    1a04: 710000bf     	cmp	w5, #0
    1a08: 540016c1     	b.ne	0x1ce0 <_mech_compact_closed_v2+0x360>
    1a0c: 92fe0005     	mov	x5, #1152921504606846975
    1a10: 52928062     	mov	w2, #37891
    1a14: 72a00022     	movk	w2, #1, lsl #16
    1a18: eb00009f     	cmp	x4, x0
    1a1c: fa430002     	ccmp	x0, x3, #2, eq
    1a20: fa459002     	ccmp	x0, x5, #2, ls
    1a24: 540015e8     	b.hi	0x1ce0 <_mech_compact_closed_v2+0x360>
    1a28: d37df002     	lsl	x2, x0, #3
    1a2c: ab0202a2     	adds	x2, x21, x2
    1a30: 9a9f37e2     	cset	x2, hs
    1a34: f100001f     	cmp	x0, #0
    1a38: 9a9f17e0     	cset	x0, eq
    1a3c: f10002bf     	cmp	x21, #0
    1a40: 9a9f07e3     	cset	x3, ne
    1a44: 2a030003     	orr	w3, w0, w3
    1a48: 92400aa4     	and	x4, x21, #0x7
    1a4c: f100009f     	cmp	x4, #0
    1a50: 9a9f17e4     	cset	x4, eq
    1a54: 0a040063     	and	w3, w3, w4
    1a58: 53001c42     	uxtb	w2, w2
    1a5c: 7100005f     	cmp	w2, #0
    1a60: 9a9f17e4     	cset	x4, eq
    1a64: 0a040063     	and	w3, w3, w4
    1a68: 52928062     	mov	w2, #37891
    1a6c: 72a00022     	movk	w2, #1, lsl #16
    1a70: 53001c63     	uxtb	w3, w3
    1a74: b4001363     	cbz	x3, 0x1ce0 <_mech_compact_closed_v2+0x360>
    1a78: f9401837     	ldr	x23, [x1, #48]
    1a7c: f9401c27     	ldr	x7, [x1, #56]
    1a80: f9402028     	ldr	x8, [x1, #64]
    1a84: f9402426     	ldr	x6, [x1, #72]
    1a88: f9402836     	ldr	x22, [x1, #80]
    1a8c: 9b167cc4     	mul	x4, x6, x22
    1a90: 9bd67cc9     	umulh	x9, x6, x22
    1a94: f100013f     	cmp	x9, #0
    1a98: 9a9f07e9     	cset	x9, ne
    1a9c: 52928060     	mov	w0, #37891
    1aa0: 72a00020     	movk	w0, #1, lsl #16
    1aa4: 53001d29     	uxtb	w9, w9
    1aa8: 7100013f     	cmp	w9, #0
    1aac: 54001201     	b.ne	0x1cec <_mech_compact_closed_v2+0x36c>
    1ab0: 92fe000a     	mov	x10, #1152921504606846975
    1ab4: 52928060     	mov	w0, #37891
    1ab8: 72a00020     	movk	w0, #1, lsl #16
    1abc: eb07009f     	cmp	x4, x7
    1ac0: fa4800e2     	ccmp	x7, x8, #2, eq
    1ac4: fa4a90e2     	ccmp	x7, x10, #2, ls
    1ac8: 54001128     	b.hi	0x1cec <_mech_compact_closed_v2+0x36c>
    1acc: d37df0ef     	lsl	x15, x7, #3
    1ad0: ab0f02ee     	adds	x14, x23, x15
    1ad4: 9a9f37e0     	cset	x0, hs
    1ad8: f10000ff     	cmp	x7, #0
    1adc: 9a9f17e1     	cset	x1, eq
    1ae0: f10002ff     	cmp	x23, #0
    1ae4: 9a9f07e2     	cset	x2, ne
    1ae8: 2a020021     	orr	w1, w1, w2
    1aec: 92400ae2     	and	x2, x23, #0x7
    1af0: f100005f     	cmp	x2, #0
    1af4: 9a9f17e2     	cset	x2, eq
    1af8: 0a020021     	and	w1, w1, w2
    1afc: 53001c00     	uxtb	w0, w0
    1b00: 7100001f     	cmp	w0, #0
    1b04: 9a9f17e0     	cset	x0, eq
    1b08: 0a000021     	and	w1, w1, w0
    1b0c: 52928060     	mov	w0, #37891
    1b10: 72a00020     	movk	w0, #1, lsl #16
    1b14: 53001c21     	uxtb	w1, w1
    1b18: b4000ea1     	cbz	x1, 0x1cec <_mech_compact_closed_v2+0x36c>
    1b1c: 52928060     	mov	w0, #37891
    1b20: 72a00020     	movk	w0, #1, lsl #16
    1b24: eb06027f     	cmp	x19, x6
    1b28: 54000e21     	b.ne	0x1cec <_mech_compact_closed_v2+0x36c>
    1b2c: 9b167e98     	mul	x24, x20, x22
    1b30: 9bd67e80     	umulh	x0, x20, x22
    1b34: f100001f     	cmp	x0, #0
    1b38: 9a9f07e1     	cset	x1, ne
    1b3c: 52928060     	mov	w0, #37891
    1b40: 72a00020     	movk	w0, #1, lsl #16
    1b44: 53001c21     	uxtb	w1, w1
    1b48: 7100003f     	cmp	w1, #0
    1b4c: 54000d01     	b.ne	0x1cec <_mech_compact_closed_v2+0x36c>
    1b50: 52928060     	mov	w0, #37891
    1b54: 72a00020     	movk	w0, #1, lsl #16
    1b58: 92fe0001     	mov	x1, #1152921504606846975
    1b5c: eb01031f     	cmp	x24, x1
    1b60: 54000c68     	b.hi	0x1cec <_mech_compact_closed_v2+0x36c>
    1b64: 52800021     	mov	w1, #1
    1b68: 52928060     	mov	w0, #37891
    1b6c: 72a00020     	movk	w0, #1, lsl #16
    1b70: 53001c21     	uxtb	w1, w1
    1b74: b4000c41     	cbz	x1, 0x1cfc <_mech_compact_closed_v2+0x37c>
    1b78: 9b167e79     	mul	x25, x19, x22
    1b7c: 9bd67e60     	umulh	x0, x19, x22
    1b80: f100001f     	cmp	x0, #0
    1b84: 9a9f07e1     	cset	x1, ne
    1b88: 52928060     	mov	w0, #37891
    1b8c: 72a00020     	movk	w0, #1, lsl #16
    1b90: 53001c21     	uxtb	w1, w1
    1b94: 7100003f     	cmp	w1, #0
    1b98: 54000b21     	b.ne	0x1cfc <_mech_compact_closed_v2+0x37c>
    1b9c: 52928060     	mov	w0, #37891
    1ba0: 72a00020     	movk	w0, #1, lsl #16
    1ba4: 92fe0001     	mov	x1, #1152921504606846975
    1ba8: eb01033f     	cmp	x25, x1
    1bac: 54000a88     	b.hi	0x1cfc <_mech_compact_closed_v2+0x37c>
    1bb0: d2800000     	mov	x0, #0
    1bb4: d37df301     	lsl	x1, x24, #3
    1bb8: f10006df     	cmp	x22, #1
    1bbc: 9a810001     	csel	x1, x0, x1, eq
    1bc0: ab010000     	adds	x0, x0, x1
    1bc4: 9a9f37e2     	cset	x2, hs
    1bc8: d2840001     	mov	x1, #8192
    1bcc: 53001c42     	uxtb	w2, w2
    1bd0: 7100005f     	cmp	w2, #0
    1bd4: fa410002     	ccmp	x0, x1, #2, eq
    1bd8: 540009a8     	b.hi	0x1d0c <_mech_compact_closed_v2+0x38c>
    1bdc: d2800103     	mov	x3, #8
    1be0: d2800004     	mov	x4, #0
    1be4: 9100c3e5     	add	x5, sp, #48
    1be8: 90000006     	adrp	x6, 0x1000 <_mech_compact_closed_v2+0x268>
    1bec: f94000c6     	ldr	x6, [x6]
    1bf0: aa1b03e0     	mov	x0, x27
    1bf4: aa1903e1     	mov	x1, x25
    1bf8: aa0303e2     	mov	x2, x3
    1bfc: d63f00c0     	blr	x6
    1c00: b50008e0     	cbnz	x0, 0x1d1c <_mech_compact_closed_v2+0x39c>
    1c04: f84303fa     	ldur	x26, [sp, #48]
    1c08: f84383e0     	ldur	x0, [sp, #56]
    1c0c: f84403fb     	ldur	x27, [sp, #64]
    1c10: f84483e0     	ldur	x0, [sp, #72]
    1c14: f84503e0     	ldur	x0, [sp, #80]
    1c18: f84583fc     	ldur	x28, [sp, #88]
    1c1c: 910183e0     	add	x0, sp, #96
    1c20: f80603f5     	stur	x21, [sp, #96]
    1c24: f80683f7     	stur	x23, [sp, #104]
    1c28: f80703f8     	stur	x24, [sp, #112]
    1c2c: f80783f6     	stur	x22, [sp, #120]
    1c30: f80803f3     	stur	x19, [sp, #128]
    1c34: f80883f9     	stur	x25, [sp, #136]
    1c38: f80903f6     	stur	x22, [sp, #144]
    1c3c: f80983f4     	stur	x20, [sp, #152]
    1c40: f10006df     	cmp	x22, #1
    1c44: 54000080     	b.eq	0x1c54 <_mech_compact_closed_v2+0x2d4>
    1c48: aa1a03e1     	mov	x1, x26
    1c4c: 94000000     	bl	0x1c4c <_mech_compact_closed_v2+0x2cc>
    1c50: 14000003     	b	0x1c5c <_mech_compact_closed_v2+0x2dc>
    1c54: aa1a03e1     	mov	x1, x26
    1c58: 94000000     	bl	0x1c58 <_mech_compact_closed_v2+0x2d8>
    1c5c: b500007c     	cbnz	x28, 0x1c68 <_mech_compact_closed_v2+0x2e8>
    1c60: f84a03e2     	ldur	x2, [sp, #160]
    1c64: 14000005     	b	0x1c78 <_mech_compact_closed_v2+0x2f8>
    1c68: f9400381     	ldr	x1, [x28]
    1c6c: 91000421     	add	x1, x1, #1
    1c70: f9000381     	str	x1, [x28]
    1c74: f84a03e2     	ldur	x2, [sp, #160]
    1c78: f900005a     	str	x26, [x2]
    1c7c: f9000459     	str	x25, [x2, #8]
    1c80: f900085b     	str	x27, [x2, #16]
    1c84: f9000c53     	str	x19, [x2, #24]
    1c88: f9001056     	str	x22, [x2, #32]
    1c8c: f900145c     	str	x28, [x2, #40]
    1c90: d2800001     	mov	x1, #0
    1c94: aa0103e0     	mov	x0, x1
    1c98: 9102c3ff     	add	sp, sp, #176
    1c9c: a8c153f3     	ldp	x19, x20, [sp], #16
    1ca0: a8c15bf5     	ldp	x21, x22, [sp], #16
    1ca4: a8c163f7     	ldp	x23, x24, [sp], #16
    1ca8: a8c16bf9     	ldp	x25, x26, [sp], #16
    1cac: a8c173fb     	ldp	x27, x28, [sp], #16
    1cb0: a8c17bfd     	ldp	x29, x30, [sp], #16
    1cb4: d65f0fff     	retab
    1cb8: aa1b03e0     	mov	x0, x27
    1cbc: 94000000     	bl	0x1cbc <_mech_compact_closed_v2+0x33c>
    1cc0: 9102c3ff     	add	sp, sp, #176
    1cc4: a8c153f3     	ldp	x19, x20, [sp], #16
    1cc8: a8c15bf5     	ldp	x21, x22, [sp], #16
    1ccc: a8c163f7     	ldp	x23, x24, [sp], #16
    1cd0: a8c16bf9     	ldp	x25, x26, [sp], #16
    1cd4: a8c173fb     	ldp	x27, x28, [sp], #16
    1cd8: a8c17bfd     	ldp	x29, x30, [sp], #16
    1cdc: d65f0fff     	retab
    1ce0: aa1b03e0     	mov	x0, x27
    1ce4: f84a03e2     	ldur	x2, [sp, #160]
    1ce8: 17fffff4     	b	0x1cb8 <_mech_compact_closed_v2+0x338>
    1cec: aa1b03e0     	mov	x0, x27
    1cf0: aa1a03e1     	mov	x1, x26
    1cf4: f84a03e2     	ldur	x2, [sp, #160]
    1cf8: 17fffff0     	b	0x1cb8 <_mech_compact_closed_v2+0x338>
    1cfc: aa1b03e0     	mov	x0, x27
    1d00: aa1a03e1     	mov	x1, x26
    1d04: f84a03e2     	ldur	x2, [sp, #160]
    1d08: 17ffffec     	b	0x1cb8 <_mech_compact_closed_v2+0x338>
    1d0c: aa1b03e0     	mov	x0, x27
    1d10: aa1a03e1     	mov	x1, x26
    1d14: f84a03e2     	ldur	x2, [sp, #160]
    1d18: 17ffffe8     	b	0x1cb8 <_mech_compact_closed_v2+0x338>
    1d1c: f84a03e2     	ldur	x2, [sp, #160]
    1d20: aa1b03e0     	mov	x0, x27
    1d24: aa1a03e1     	mov	x1, x26
    1d28: 17ffffe4     	b	0x1cb8 <_mech_compact_closed_v2+0x338>
		...

0000000000001d80 <_mech_compact_f64_into_v1>:
    1d80: d503237f     	pacibsp
    1d84: a9bf7bfd     	stp	x29, x30, [sp, #-16]!
    1d88: 910003fd     	mov	x29, sp
    1d8c: d10103ff     	sub	sp, sp, #64
    1d90: aa0203ed     	mov	x13, x2
    1d94: f9400002     	ldr	x2, [x0]
    1d98: f9400407     	ldr	x7, [x0, #8]
    1d9c: f9400805     	ldr	x5, [x0, #16]
    1da0: f9400c04     	ldr	x4, [x0, #24]
    1da4: f9401003     	ldr	x3, [x0, #32]
    1da8: aa0003ee     	mov	x14, x0
    1dac: 9b037c86     	mul	x6, x4, x3
    1db0: 9bc37c80     	umulh	x0, x4, x3
    1db4: f100001f     	cmp	x0, #0
    1db8: 9a9f07e8     	cset	x8, ne
    1dbc: 52928060     	mov	w0, #37891
    1dc0: 72a00020     	movk	w0, #1, lsl #16
    1dc4: 53001d08     	uxtb	w8, w8
    1dc8: 7100011f     	cmp	w8, #0
    1dcc: 54001a01     	b.ne	0x210c <_mech_compact_f64_into_v1+0x38c>
    1dd0: 92fe0008     	mov	x8, #1152921504606846975
    1dd4: 52928060     	mov	w0, #37891
    1dd8: 72a00020     	movk	w0, #1, lsl #16
    1ddc: eb0700df     	cmp	x6, x7
    1de0: fa4500e2     	ccmp	x7, x5, #2, eq
    1de4: fa4890e2     	ccmp	x7, x8, #2, ls
    1de8: 54001928     	b.hi	0x210c <_mech_compact_f64_into_v1+0x38c>
    1dec: d37df0e0     	lsl	x0, x7, #3
    1df0: ab000040     	adds	x0, x2, x0
    1df4: 9a9f37e0     	cset	x0, hs
    1df8: f10000ff     	cmp	x7, #0
    1dfc: 9a9f17e5     	cset	x5, eq
    1e00: f100005f     	cmp	x2, #0
    1e04: 9a9f07e6     	cset	x6, ne
    1e08: 2a0600a5     	orr	w5, w5, w6
    1e0c: 92400846     	and	x6, x2, #0x7
    1e10: f10000df     	cmp	x6, #0
    1e14: 9a9f17e6     	cset	x6, eq
    1e18: 0a0600a5     	and	w5, w5, w6
    1e1c: 53001c00     	uxtb	w0, w0
    1e20: 7100001f     	cmp	w0, #0
    1e24: 9a9f17e0     	cset	x0, eq
    1e28: 0a0000a5     	and	w5, w5, w0
    1e2c: 52928060     	mov	w0, #37891
    1e30: 72a00020     	movk	w0, #1, lsl #16
    1e34: 53001ca5     	uxtb	w5, w5
    1e38: b40016a5     	cbz	x5, 0x210c <_mech_compact_f64_into_v1+0x38c>
    1e3c: aa0e03e0     	mov	x0, x14
    1e40: f9401806     	ldr	x6, [x0, #48]
    1e44: f9401c08     	ldr	x8, [x0, #56]
    1e48: f940200a     	ldr	x10, [x0, #64]
    1e4c: f9402409     	ldr	x9, [x0, #72]
    1e50: f9402805     	ldr	x5, [x0, #80]
    1e54: 9b057d2b     	mul	x11, x9, x5
    1e58: 9bc57d20     	umulh	x0, x9, x5
    1e5c: f100001f     	cmp	x0, #0
    1e60: 9a9f07ec     	cset	x12, ne
    1e64: 52928060     	mov	w0, #37891
    1e68: 72a00020     	movk	w0, #1, lsl #16
    1e6c: 53001d8c     	uxtb	w12, w12
    1e70: 7100019f     	cmp	w12, #0
    1e74: 54001541     	b.ne	0x211c <_mech_compact_f64_into_v1+0x39c>
    1e78: 92fe000c     	mov	x12, #1152921504606846975
    1e7c: 52928060     	mov	w0, #37891
    1e80: 72a00020     	movk	w0, #1, lsl #16
    1e84: eb08017f     	cmp	x11, x8
    1e88: fa4a0102     	ccmp	x8, x10, #2, eq
    1e8c: fa4c9102     	ccmp	x8, x12, #2, ls
    1e90: 54001468     	b.hi	0x211c <_mech_compact_f64_into_v1+0x39c>
    1e94: d37df100     	lsl	x0, x8, #3
    1e98: ab0000c0     	adds	x0, x6, x0
    1e9c: 9a9f37e0     	cset	x0, hs
    1ea0: f100011f     	cmp	x8, #0
    1ea4: 9a9f17ea     	cset	x10, eq
    1ea8: f10000df     	cmp	x6, #0
    1eac: 9a9f07eb     	cset	x11, ne
    1eb0: 2a0b014a     	orr	w10, w10, w11
    1eb4: 924008cb     	and	x11, x6, #0x7
    1eb8: f100017f     	cmp	x11, #0
    1ebc: 9a9f17eb     	cset	x11, eq
    1ec0: 0a0b014a     	and	w10, w10, w11
    1ec4: 53001c00     	uxtb	w0, w0
    1ec8: 7100001f     	cmp	w0, #0
    1ecc: 9a9f17e0     	cset	x0, eq
    1ed0: 0a00014a     	and	w10, w10, w0
    1ed4: 52928060     	mov	w0, #37891
    1ed8: 72a00020     	movk	w0, #1, lsl #16
    1edc: 53001d4a     	uxtb	w10, w10
    1ee0: b40011ea     	cbz	x10, 0x211c <_mech_compact_f64_into_v1+0x39c>
    1ee4: 52928060     	mov	w0, #37891
    1ee8: 72a00020     	movk	w0, #1, lsl #16
    1eec: eb09007f     	cmp	x3, x9
    1ef0: 54001161     	b.ne	0x211c <_mech_compact_f64_into_v1+0x39c>
    1ef4: 9b057c89     	mul	x9, x4, x5
    1ef8: 9bc57c80     	umulh	x0, x4, x5
    1efc: f100001f     	cmp	x0, #0
    1f00: 9a9f07ea     	cset	x10, ne
    1f04: 52928060     	mov	w0, #37891
    1f08: 72a00020     	movk	w0, #1, lsl #16
    1f0c: 53001d4a     	uxtb	w10, w10
    1f10: 7100015f     	cmp	w10, #0
    1f14: 54001041     	b.ne	0x211c <_mech_compact_f64_into_v1+0x39c>
    1f18: 52928060     	mov	w0, #37891
    1f1c: 72a00020     	movk	w0, #1, lsl #16
    1f20: 92fe000a     	mov	x10, #1152921504606846975
    1f24: eb0a013f     	cmp	x9, x10
    1f28: 54000fa8     	b.hi	0x211c <_mech_compact_f64_into_v1+0x39c>
    1f2c: 5280002a     	mov	w10, #1
    1f30: 52928060     	mov	w0, #37891
    1f34: 72a00020     	movk	w0, #1, lsl #16
    1f38: 53001d4a     	uxtb	w10, w10
    1f3c: b4000f8a     	cbz	x10, 0x212c <_mech_compact_f64_into_v1+0x3ac>
    1f40: 9b057c6a     	mul	x10, x3, x5
    1f44: 9bc57c6b     	umulh	x11, x3, x5
    1f48: f100017f     	cmp	x11, #0
    1f4c: 9a9f07eb     	cset	x11, ne
    1f50: 52928060     	mov	w0, #37891
    1f54: 72a00020     	movk	w0, #1, lsl #16
    1f58: 53001d6b     	uxtb	w11, w11
    1f5c: 7100017f     	cmp	w11, #0
    1f60: 54000e61     	b.ne	0x212c <_mech_compact_f64_into_v1+0x3ac>
    1f64: 52928060     	mov	w0, #37891
    1f68: 72a00020     	movk	w0, #1, lsl #16
    1f6c: 92fe000c     	mov	x12, #1152921504606846975
    1f70: eb0c015f     	cmp	x10, x12
    1f74: 54000dc8     	b.hi	0x212c <_mech_compact_f64_into_v1+0x3ac>
    1f78: d2800000     	mov	x0, #0
    1f7c: d37df12b     	lsl	x11, x9, #3
    1f80: f10004bf     	cmp	x5, #1
    1f84: 9a8b000b     	csel	x11, x0, x11, eq
    1f88: ab0b0000     	adds	x0, x0, x11
    1f8c: 9a9f37ec     	cset	x12, hs
    1f90: d284000b     	mov	x11, #8192
    1f94: 53001d8c     	uxtb	w12, w12
    1f98: 7100019f     	cmp	w12, #0
    1f9c: fa4b0002     	ccmp	x0, x11, #2, eq
    1fa0: 54000ce8     	b.hi	0x213c <_mech_compact_f64_into_v1+0x3bc>
    1fa4: 52928060     	mov	w0, #37891
    1fa8: 72a00020     	movk	w0, #1, lsl #16
    1fac: aa0d03eb     	mov	x11, x13
    1fb0: eb0a017f     	cmp	x11, x10
    1fb4: 54000d03     	b.lo	0x2154 <_mech_compact_f64_into_v1+0x3d4>
    1fb8: d37df14c     	lsl	x12, x10, #3
    1fbc: ab0c002b     	adds	x11, x1, x12
    1fc0: 9a9f37ed     	cset	x13, hs
    1fc4: 52928060     	mov	w0, #37891
    1fc8: 72a00020     	movk	w0, #1, lsl #16
    1fcc: 53001dad     	uxtb	w13, w13
    1fd0: 710001bf     	cmp	w13, #0
    1fd4: 54000c01     	b.ne	0x2154 <_mech_compact_f64_into_v1+0x3d4>
    1fd8: 92400820     	and	x0, x1, #0x7
    1fdc: f100001f     	cmp	x0, #0
    1fe0: 9a9f17e0     	cset	x0, eq
    1fe4: f100003f     	cmp	x1, #0
    1fe8: 9a9f07ed     	cset	x13, ne
    1fec: 0a0d0000     	and	w0, w0, w13
    1ff0: f100019f     	cmp	x12, #0
    1ff4: 9a9f17ec     	cset	x12, eq
    1ff8: 2a0c000c     	orr	w12, w0, w12
    1ffc: 52928060     	mov	w0, #37891
    2000: 72a00020     	movk	w0, #1, lsl #16
    2004: 53001d8c     	uxtb	w12, w12
    2008: b4000a6c     	cbz	x12, 0x2154 <_mech_compact_f64_into_v1+0x3d4>
    200c: eb02017f     	cmp	x11, x2
    2010: 9a9f87e0     	cset	x0, ls
    2014: 8b070c47     	add	x7, x2, x7, lsl #3
    2018: eb0100ff     	cmp	x7, x1
    201c: 9a9f87ec     	cset	x12, ls
    2020: 2a0c0000     	orr	w0, w0, w12
    2024: eb07005f     	cmp	x2, x7
    2028: 9a9f17ec     	cset	x12, eq
    202c: eb0b003f     	cmp	x1, x11
    2030: 9a9f17e7     	cset	x7, eq
    2034: 2a07018c     	orr	w12, w12, w7
    2038: 2a0c000c     	orr	w12, w0, w12
    203c: 52928060     	mov	w0, #37891
    2040: 72a00020     	movk	w0, #1, lsl #16
    2044: 53001d8c     	uxtb	w12, w12
    2048: b400086c     	cbz	x12, 0x2154 <_mech_compact_f64_into_v1+0x3d4>
    204c: eb06017f     	cmp	x11, x6
    2050: 9a9f87e0     	cset	x0, ls
    2054: 8b080cc8     	add	x8, x6, x8, lsl #3
    2058: eb01011f     	cmp	x8, x1
    205c: 9a9f87ec     	cset	x12, ls
    2060: 2a0c0000     	orr	w0, w0, w12
    2064: eb0800df     	cmp	x6, x8
    2068: 9a9f17e8     	cset	x8, eq
    206c: 2a070108     	orr	w8, w8, w7
    2070: 2a080008     	orr	w8, w0, w8
    2074: 52928060     	mov	w0, #37891
    2078: 72a00020     	movk	w0, #1, lsl #16
    207c: 53001d08     	uxtb	w8, w8
    2080: b40006a8     	cbz	x8, 0x2154 <_mech_compact_f64_into_v1+0x3d4>
    2084: aa0e03e0     	mov	x0, x14
    2088: eb00017f     	cmp	x11, x0
    208c: 9a9f87e8     	cset	x8, ls
    2090: 9101800b     	add	x11, x0, #96
    2094: eb01017f     	cmp	x11, x1
    2098: 9a9f87ec     	cset	x12, ls
    209c: 2a0c0108     	orr	w8, w8, w12
    20a0: eb0b001f     	cmp	x0, x11
    20a4: 9a9f17e0     	cset	x0, eq
    20a8: 2a070000     	orr	w0, w0, w7
    20ac: 2a000107     	orr	w7, w8, w0
    20b0: 52928060     	mov	w0, #37891
    20b4: 72a00020     	movk	w0, #1, lsl #16
    20b8: 53001ce7     	uxtb	w7, w7
    20bc: b40004c7     	cbz	x7, 0x2154 <_mech_compact_f64_into_v1+0x3d4>
    20c0: 910003e0     	mov	x0, sp
    20c4: f80003e2     	stur	x2, [sp]
    20c8: f80083e6     	stur	x6, [sp, #8]
    20cc: f80103e9     	stur	x9, [sp, #16]
    20d0: f80183e5     	stur	x5, [sp, #24]
    20d4: f80203e3     	stur	x3, [sp, #32]
    20d8: f80283ea     	stur	x10, [sp, #40]
    20dc: f80303e5     	stur	x5, [sp, #48]
    20e0: f80383e4     	stur	x4, [sp, #56]
    20e4: f10004bf     	cmp	x5, #1
    20e8: 54000060     	b.eq	0x20f4 <_mech_compact_f64_into_v1+0x374>
    20ec: 94000000     	bl	0x20ec <_mech_compact_f64_into_v1+0x36c>
    20f0: 14000002     	b	0x20f8 <_mech_compact_f64_into_v1+0x378>
    20f4: 94000000     	bl	0x20f4 <_mech_compact_f64_into_v1+0x374>
    20f8: d2800001     	mov	x1, #0
    20fc: aa0103e0     	mov	x0, x1
    2100: 910103ff     	add	sp, sp, #64
    2104: a8c17bfd     	ldp	x29, x30, [sp], #16
    2108: d65f0fff     	retab
    210c: d2800041     	mov	x1, #2
    2110: 910103ff     	add	sp, sp, #64
    2114: a8c17bfd     	ldp	x29, x30, [sp], #16
    2118: d65f0fff     	retab
    211c: d2800061     	mov	x1, #3
    2120: 910103ff     	add	sp, sp, #64
    2124: a8c17bfd     	ldp	x29, x30, [sp], #16
    2128: d65f0fff     	retab
    212c: d2800081     	mov	x1, #4
    2130: 910103ff     	add	sp, sp, #64
    2134: a8c17bfd     	ldp	x29, x30, [sp], #16
    2138: d65f0fff     	retab
    213c: 52926060     	mov	w0, #37635
    2140: 72a00020     	movk	w0, #1, lsl #16
    2144: d2800061     	mov	x1, #3
    2148: 910103ff     	add	sp, sp, #64
    214c: a8c17bfd     	ldp	x29, x30, [sp], #16
    2150: d65f0fff     	retab
    2154: d2800081     	mov	x1, #4
    2158: 910103ff     	add	sp, sp, #64
    215c: a8c17bfd     	ldp	x29, x30, [sp], #16
    2160: d65f0fff     	retab
