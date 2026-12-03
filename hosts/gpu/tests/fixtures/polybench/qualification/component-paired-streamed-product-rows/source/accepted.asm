
/private/tmp/mech-polybench-optimization/reflected-pointer-simd/qualified/entry/atax/original/entry.o:	file format mach-o arm64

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
    148c: f940000b     	ldr	x11, [x0]
    1490: f940040c     	ldr	x12, [x0, #8]
    1494: f940100d     	ldr	x13, [x0, #32]
    1498: f940140a     	ldr	x10, [x0, #40]
    149c: f9401c0e     	ldr	x14, [x0, #56]
    14a0: b40008ea     	cbz	x10, 0x15bc <_mech_compact_f64_streamed_product_column+0x13c>
    14a4: b50001ce     	cbnz	x14, 0x14dc <_mech_compact_f64_streamed_product_column+0x5c>
    14a8: d280000b     	mov	x11, #0
    14ac: d341fd4d     	lsr	x13, x10, #1
    14b0: eb0d017f     	cmp	x11, x13
    14b4: 540000c3     	b.lo	0x14cc <_mech_compact_f64_streamed_product_column+0x4c>
    14b8: 3600082a     	tbz	w10, #0, 0x15bc <_mech_compact_f64_streamed_product_column+0x13c>
    14bc: 0f000412     	movi.2s	v18, #0
    14c0: d1000540     	sub	x0, x10, #1
    14c4: fc207832     	str	d18, [x1, x0, lsl #3]
    14c8: 1400003d     	b	0x15bc <_mech_compact_f64_streamed_product_column+0x13c>
    14cc: 4f00e415     	movi.16b	v21, #0
    14d0: 3cab7835     	str	q21, [x1, x11, lsl #4]
    14d4: 9100056b     	add	x11, x11, #1
    14d8: 17fffff6     	b	0x14b0 <_mech_compact_f64_streamed_product_column+0x30>
    14dc: d341fda0     	lsr	x0, x13, #1
    14e0: d2800002     	mov	x2, #0
    14e4: 0f000417     	movi.2s	v23, #0
    14e8: f100001f     	cmp	x0, #0
    14ec: 540000c0     	b.eq	0x1504 <_mech_compact_f64_streamed_product_column+0x84>
    14f0: aa0003e3     	mov	x3, x0
    14f4: aa0c03e4     	mov	x4, x12
    14f8: aa0b03e5     	mov	x5, x11
    14fc: 4eb71ee0     	mov.16b	v0, v23
    1500: 14000005     	b	0x1514 <_mech_compact_f64_streamed_product_column+0x94>
    1504: aa0c03e4     	mov	x4, x12
    1508: aa0b03e5     	mov	x5, x11
    150c: 4eb71ee0     	mov.16b	v0, v23
    1510: 1400000e     	b	0x1548 <_mech_compact_f64_streamed_product_column+0xc8>
    1514: 3dc000bb     	ldr	q27, [x5]
    1518: 3dc0009c     	ldr	q28, [x4]
    151c: 910040a5     	add	x5, x5, #16
    1520: 91004084     	add	x4, x4, #16
    1524: d1000466     	sub	x6, x3, #1
    1528: 6e7cdf7b     	fmul.2d	v27, v27, v28
    152c: 1e7b281c     	fadd	d28, d0, d27
    1530: 5e18077b     	mov	d27, v27[1]
    1534: 1e7b2b80     	fadd	d0, d28, d27
    1538: f100047f     	cmp	x3, #1
    153c: 54000060     	b.eq	0x1548 <_mech_compact_f64_streamed_product_column+0xc8>
    1540: aa0603e3     	mov	x3, x6
    1544: 17fffff4     	b	0x1514 <_mech_compact_f64_streamed_product_column+0x94>
    1548: 924001a3     	and	x3, x13, #0x1
    154c: f100007f     	cmp	x3, #0
    1550: 540000a0     	b.eq	0x1564 <_mech_compact_f64_streamed_product_column+0xe4>
    1554: fd4000a1     	ldr	d1, [x5]
    1558: fd400082     	ldr	d2, [x4]
    155c: 1e620821     	fmul	d1, d1, d2
    1560: 1e612800     	fadd	d0, d0, d1
    1564: d343fd44     	lsr	x4, x10, #3
    1568: aa0203e5     	mov	x5, x2
    156c: aa0103e6     	mov	x6, x1
    1570: aa0b03e7     	mov	x7, x11
    1574: eb0400bf     	cmp	x5, x4
    1578: 54000d83     	b.lo	0x1728 <_mech_compact_f64_streamed_product_column+0x2a8>
    157c: 92400945     	and	x5, x10, #0x7
    1580: d341fca5     	lsr	x5, x5, #1
    1584: aa0203ef     	mov	x15, x2
    1588: eb0501ff     	cmp	x15, x5
    158c: 54000c03     	b.lo	0x170c <_mech_compact_f64_streamed_product_column+0x28c>
    1590: 360000ea     	tbz	w10, #0, 0x15ac <_mech_compact_f64_streamed_product_column+0x12c>
    1594: 92400948     	and	x8, x10, #0x7
    1598: d1000508     	sub	x8, x8, #1
    159c: fc6878e1     	ldr	d1, [x7, x8, lsl #3]
    15a0: 1e600820     	fmul	d0, d1, d0
    15a4: 1e602ae0     	fadd	d0, d23, d0
    15a8: fc2878c0     	str	d0, [x6, x8, lsl #3]
    15ac: aa0203e6     	mov	x6, x2
    15b0: d10005c7     	sub	x7, x14, #1
    15b4: eb0700df     	cmp	x6, x7
    15b8: 54000063     	b.lo	0x15c4 <_mech_compact_f64_streamed_product_column+0x144>
    15bc: a8c17bfd     	ldp	x29, x30, [sp], #16
    15c0: d65f0fff     	retab
    15c4: 910004c7     	add	x7, x6, #1
    15c8: 9b0d7ce7     	mul	x7, x7, x13
    15cc: 8b070d67     	add	x7, x11, x7, lsl #3
    15d0: f100001f     	cmp	x0, #0
    15d4: 540000a0     	b.eq	0x15e8 <_mech_compact_f64_streamed_product_column+0x168>
    15d8: aa0c03e8     	mov	x8, x12
    15dc: aa0003e9     	mov	x9, x0
    15e0: 4eb71ee0     	mov.16b	v0, v23
    15e4: 14000004     	b	0x15f4 <_mech_compact_f64_streamed_product_column+0x174>
    15e8: aa0c03e8     	mov	x8, x12
    15ec: 4eb71ee0     	mov.16b	v0, v23
    15f0: 1400000e     	b	0x1628 <_mech_compact_f64_streamed_product_column+0x1a8>
    15f4: 3dc000e1     	ldr	q1, [x7]
    15f8: 3dc00102     	ldr	q2, [x8]
    15fc: 910040e7     	add	x7, x7, #16
    1600: 91004108     	add	x8, x8, #16
    1604: d100052f     	sub	x15, x9, #1
    1608: 6e62dc21     	fmul.2d	v1, v1, v2
    160c: 1e612800     	fadd	d0, d0, d1
    1610: 5e180421     	mov	d1, v1[1]
    1614: 1e612800     	fadd	d0, d0, d1
    1618: f100053f     	cmp	x9, #1
    161c: 54000060     	b.eq	0x1628 <_mech_compact_f64_streamed_product_column+0x1a8>
    1620: aa0f03e9     	mov	x9, x15
    1624: 17fffff4     	b	0x15f4 <_mech_compact_f64_streamed_product_column+0x174>
    1628: f100007f     	cmp	x3, #0
    162c: 540000a0     	b.eq	0x1640 <_mech_compact_f64_streamed_product_column+0x1c0>
    1630: fd4000e1     	ldr	d1, [x7]
    1634: fd400102     	ldr	d2, [x8]
    1638: 1e620821     	fmul	d1, d1, d2
    163c: 1e612800     	fadd	d0, d0, d1
    1640: 910004c7     	add	x7, x6, #1
    1644: 9b0a7ce7     	mul	x7, x7, x10
    1648: 8b070d67     	add	x7, x11, x7, lsl #3
    164c: aa0203e8     	mov	x8, x2
    1650: aa0103ef     	mov	x15, x1
    1654: eb04011f     	cmp	x8, x4
    1658: 540002a3     	b.lo	0x16ac <_mech_compact_f64_streamed_product_column+0x22c>
    165c: aa0203e8     	mov	x8, x2
    1660: eb05011f     	cmp	x8, x5
    1664: 54000163     	b.lo	0x1690 <_mech_compact_f64_streamed_product_column+0x210>
    1668: 3600010a     	tbz	w10, #0, 0x1688 <_mech_compact_f64_streamed_product_column+0x208>
    166c: 92400948     	and	x8, x10, #0x7
    1670: d1000508     	sub	x8, x8, #1
    1674: fc6878e7     	ldr	d7, [x7, x8, lsl #3]
    1678: fc6879f0     	ldr	d16, [x15, x8, lsl #3]
    167c: 1e6008e7     	fmul	d7, d7, d0
    1680: 1e672a07     	fadd	d7, d16, d7
    1684: fc2879e7     	str	d7, [x15, x8, lsl #3]
    1688: 910004c6     	add	x6, x6, #1
    168c: 17ffffc9     	b	0x15b0 <_mech_compact_f64_streamed_product_column+0x130>
    1690: 3ce878f0     	ldr	q16, [x7, x8, lsl #4]
    1694: 3ce879f1     	ldr	q17, [x15, x8, lsl #4]
    1698: 4fc09210     	fmul.2d	v16, v16, v0[0]
    169c: 4e70d630     	fadd.2d	v16, v17, v16
    16a0: 3ca879f0     	str	q16, [x15, x8, lsl #4]
    16a4: 91000508     	add	x8, x8, #1
    16a8: 17ffffee     	b	0x1660 <_mech_compact_f64_streamed_product_column+0x1e0>
    16ac: 3dc000f0     	ldr	q16, [x7]
    16b0: 3dc001f1     	ldr	q17, [x15]
    16b4: 4fc09210     	fmul.2d	v16, v16, v0[0]
    16b8: 4e70d630     	fadd.2d	v16, v17, v16
    16bc: 3d8001f0     	str	q16, [x15]
    16c0: 3dc004f0     	ldr	q16, [x7, #16]
    16c4: 3dc005f1     	ldr	q17, [x15, #16]
    16c8: 4fc09210     	fmul.2d	v16, v16, v0[0]
    16cc: 4e70d630     	fadd.2d	v16, v17, v16
    16d0: 3d8005f0     	str	q16, [x15, #16]
    16d4: 3dc008f0     	ldr	q16, [x7, #32]
    16d8: 3dc009f1     	ldr	q17, [x15, #32]
    16dc: 4fc09210     	fmul.2d	v16, v16, v0[0]
    16e0: 4e70d630     	fadd.2d	v16, v17, v16
    16e4: 3d8009f0     	str	q16, [x15, #32]
    16e8: 3dc00cf0     	ldr	q16, [x7, #48]
    16ec: 3dc00df1     	ldr	q17, [x15, #48]
    16f0: 4fc09210     	fmul.2d	v16, v16, v0[0]
    16f4: 4e70d630     	fadd.2d	v16, v17, v16
    16f8: 3d800df0     	str	q16, [x15, #48]
    16fc: 91000508     	add	x8, x8, #1
    1700: 910100e7     	add	x7, x7, #64
    1704: 910101ef     	add	x15, x15, #64
    1708: 17ffffd3     	b	0x1654 <_mech_compact_f64_streamed_product_column+0x1d4>
    170c: 3cef78f1     	ldr	q17, [x7, x15, lsl #4]
    1710: 4f00e412     	movi.16b	v18, #0
    1714: 4fc09231     	fmul.2d	v17, v17, v0[0]
    1718: 4e71d651     	fadd.2d	v17, v18, v17
    171c: 3caf78d1     	str	q17, [x6, x15, lsl #4]
    1720: 910005ef     	add	x15, x15, #1
    1724: 17ffff99     	b	0x1588 <_mech_compact_f64_streamed_product_column+0x108>
    1728: 3dc000f4     	ldr	q20, [x7]
    172c: 4f00e413     	movi.16b	v19, #0
    1730: 4fc09294     	fmul.2d	v20, v20, v0[0]
    1734: 4e74d674     	fadd.2d	v20, v19, v20
    1738: 3d8000d4     	str	q20, [x6]
    173c: 3dc004f4     	ldr	q20, [x7, #16]
    1740: 4fc09294     	fmul.2d	v20, v20, v0[0]
    1744: 4e74d674     	fadd.2d	v20, v19, v20
    1748: 3d8004d4     	str	q20, [x6, #16]
    174c: 3dc008f5     	ldr	q21, [x7, #32]
    1750: 4fc092b5     	fmul.2d	v21, v21, v0[0]
    1754: 4e75d675     	fadd.2d	v21, v19, v21
    1758: 3d8008d5     	str	q21, [x6, #32]
    175c: 3dc00cf6     	ldr	q22, [x7, #48]
    1760: 4fc092d6     	fmul.2d	v22, v22, v0[0]
    1764: 4e76d676     	fadd.2d	v22, v19, v22
    1768: 3d800cd6     	str	q22, [x6, #48]
    176c: 910004a5     	add	x5, x5, #1
    1770: 910100e7     	add	x7, x7, #64
    1774: 910100c6     	add	x6, x6, #64
    1778: 17ffff7f     	b	0x1574 <_mech_compact_f64_streamed_product_column+0xf4>
    177c: 00000000     	udf	#0

0000000000001780 <_mech_compact_closed_v2>:
    1780: d503237f     	pacibsp
    1784: a9bf7bfd     	stp	x29, x30, [sp, #-16]!
    1788: 910003fd     	mov	x29, sp
    178c: a9bf73fb     	stp	x27, x28, [sp, #-16]!
    1790: a9bf6bf9     	stp	x25, x26, [sp, #-16]!
    1794: a9bf63f7     	stp	x23, x24, [sp, #-16]!
    1798: a9bf5bf5     	stp	x21, x22, [sp, #-16]!
    179c: a9bf53f3     	stp	x19, x20, [sp, #-16]!
    17a0: d102c3ff     	sub	sp, sp, #176
    17a4: aa0103fa     	mov	x26, x1
    17a8: aa0003fb     	mov	x27, x0
    17ac: f80a03e2     	stur	x2, [sp, #160]
    17b0: 90000001     	adrp	x1, 0x1000 <_mech_compact_closed_v2+0x30>
    17b4: f9400021     	ldr	x1, [x1]
    17b8: d63f0020     	blr	x1
    17bc: b40000a0     	cbz	x0, 0x17d0 <_mech_compact_closed_v2+0x50>
    17c0: aa1b03e0     	mov	x0, x27
    17c4: aa1a03e1     	mov	x1, x26
    17c8: f84a03e2     	ldur	x2, [sp, #160]
    17cc: 140000bb     	b	0x1ab8 <_mech_compact_closed_v2+0x338>
    17d0: aa1a03e1     	mov	x1, x26
    17d4: f9400035     	ldr	x21, [x1]
    17d8: f9400420     	ldr	x0, [x1, #8]
    17dc: f9400823     	ldr	x3, [x1, #16]
    17e0: f9400c34     	ldr	x20, [x1, #24]
    17e4: f9401033     	ldr	x19, [x1, #32]
    17e8: 9b137e84     	mul	x4, x20, x19
    17ec: 9bd37e82     	umulh	x2, x20, x19
    17f0: f100005f     	cmp	x2, #0
    17f4: 9a9f07e5     	cset	x5, ne
    17f8: 52928062     	mov	w2, #37891
    17fc: 72a00022     	movk	w2, #1, lsl #16
    1800: 53001ca5     	uxtb	w5, w5
    1804: 710000bf     	cmp	w5, #0
    1808: 540016c1     	b.ne	0x1ae0 <_mech_compact_closed_v2+0x360>
    180c: 92fe0005     	mov	x5, #1152921504606846975
    1810: 52928062     	mov	w2, #37891
    1814: 72a00022     	movk	w2, #1, lsl #16
    1818: eb00009f     	cmp	x4, x0
    181c: fa430002     	ccmp	x0, x3, #2, eq
    1820: fa459002     	ccmp	x0, x5, #2, ls
    1824: 540015e8     	b.hi	0x1ae0 <_mech_compact_closed_v2+0x360>
    1828: d37df002     	lsl	x2, x0, #3
    182c: ab0202a2     	adds	x2, x21, x2
    1830: 9a9f37e2     	cset	x2, hs
    1834: f100001f     	cmp	x0, #0
    1838: 9a9f17e0     	cset	x0, eq
    183c: f10002bf     	cmp	x21, #0
    1840: 9a9f07e3     	cset	x3, ne
    1844: 2a030003     	orr	w3, w0, w3
    1848: 92400aa4     	and	x4, x21, #0x7
    184c: f100009f     	cmp	x4, #0
    1850: 9a9f17e4     	cset	x4, eq
    1854: 0a040063     	and	w3, w3, w4
    1858: 53001c42     	uxtb	w2, w2
    185c: 7100005f     	cmp	w2, #0
    1860: 9a9f17e4     	cset	x4, eq
    1864: 0a040063     	and	w3, w3, w4
    1868: 52928062     	mov	w2, #37891
    186c: 72a00022     	movk	w2, #1, lsl #16
    1870: 53001c63     	uxtb	w3, w3
    1874: b4001363     	cbz	x3, 0x1ae0 <_mech_compact_closed_v2+0x360>
    1878: f9401837     	ldr	x23, [x1, #48]
    187c: f9401c27     	ldr	x7, [x1, #56]
    1880: f9402028     	ldr	x8, [x1, #64]
    1884: f9402426     	ldr	x6, [x1, #72]
    1888: f9402836     	ldr	x22, [x1, #80]
    188c: 9b167cc4     	mul	x4, x6, x22
    1890: 9bd67cc9     	umulh	x9, x6, x22
    1894: f100013f     	cmp	x9, #0
    1898: 9a9f07e9     	cset	x9, ne
    189c: 52928060     	mov	w0, #37891
    18a0: 72a00020     	movk	w0, #1, lsl #16
    18a4: 53001d29     	uxtb	w9, w9
    18a8: 7100013f     	cmp	w9, #0
    18ac: 54001201     	b.ne	0x1aec <_mech_compact_closed_v2+0x36c>
    18b0: 92fe000a     	mov	x10, #1152921504606846975
    18b4: 52928060     	mov	w0, #37891
    18b8: 72a00020     	movk	w0, #1, lsl #16
    18bc: eb07009f     	cmp	x4, x7
    18c0: fa4800e2     	ccmp	x7, x8, #2, eq
    18c4: fa4a90e2     	ccmp	x7, x10, #2, ls
    18c8: 54001128     	b.hi	0x1aec <_mech_compact_closed_v2+0x36c>
    18cc: d37df0ef     	lsl	x15, x7, #3
    18d0: ab0f02ee     	adds	x14, x23, x15
    18d4: 9a9f37e0     	cset	x0, hs
    18d8: f10000ff     	cmp	x7, #0
    18dc: 9a9f17e1     	cset	x1, eq
    18e0: f10002ff     	cmp	x23, #0
    18e4: 9a9f07e2     	cset	x2, ne
    18e8: 2a020021     	orr	w1, w1, w2
    18ec: 92400ae2     	and	x2, x23, #0x7
    18f0: f100005f     	cmp	x2, #0
    18f4: 9a9f17e2     	cset	x2, eq
    18f8: 0a020021     	and	w1, w1, w2
    18fc: 53001c00     	uxtb	w0, w0
    1900: 7100001f     	cmp	w0, #0
    1904: 9a9f17e0     	cset	x0, eq
    1908: 0a000021     	and	w1, w1, w0
    190c: 52928060     	mov	w0, #37891
    1910: 72a00020     	movk	w0, #1, lsl #16
    1914: 53001c21     	uxtb	w1, w1
    1918: b4000ea1     	cbz	x1, 0x1aec <_mech_compact_closed_v2+0x36c>
    191c: 52928060     	mov	w0, #37891
    1920: 72a00020     	movk	w0, #1, lsl #16
    1924: eb06027f     	cmp	x19, x6
    1928: 54000e21     	b.ne	0x1aec <_mech_compact_closed_v2+0x36c>
    192c: 9b167e98     	mul	x24, x20, x22
    1930: 9bd67e80     	umulh	x0, x20, x22
    1934: f100001f     	cmp	x0, #0
    1938: 9a9f07e1     	cset	x1, ne
    193c: 52928060     	mov	w0, #37891
    1940: 72a00020     	movk	w0, #1, lsl #16
    1944: 53001c21     	uxtb	w1, w1
    1948: 7100003f     	cmp	w1, #0
    194c: 54000d01     	b.ne	0x1aec <_mech_compact_closed_v2+0x36c>
    1950: 52928060     	mov	w0, #37891
    1954: 72a00020     	movk	w0, #1, lsl #16
    1958: 92fe0001     	mov	x1, #1152921504606846975
    195c: eb01031f     	cmp	x24, x1
    1960: 54000c68     	b.hi	0x1aec <_mech_compact_closed_v2+0x36c>
    1964: 52800021     	mov	w1, #1
    1968: 52928060     	mov	w0, #37891
    196c: 72a00020     	movk	w0, #1, lsl #16
    1970: 53001c21     	uxtb	w1, w1
    1974: b4000c41     	cbz	x1, 0x1afc <_mech_compact_closed_v2+0x37c>
    1978: 9b167e79     	mul	x25, x19, x22
    197c: 9bd67e60     	umulh	x0, x19, x22
    1980: f100001f     	cmp	x0, #0
    1984: 9a9f07e1     	cset	x1, ne
    1988: 52928060     	mov	w0, #37891
    198c: 72a00020     	movk	w0, #1, lsl #16
    1990: 53001c21     	uxtb	w1, w1
    1994: 7100003f     	cmp	w1, #0
    1998: 54000b21     	b.ne	0x1afc <_mech_compact_closed_v2+0x37c>
    199c: 52928060     	mov	w0, #37891
    19a0: 72a00020     	movk	w0, #1, lsl #16
    19a4: 92fe0001     	mov	x1, #1152921504606846975
    19a8: eb01033f     	cmp	x25, x1
    19ac: 54000a88     	b.hi	0x1afc <_mech_compact_closed_v2+0x37c>
    19b0: d2800000     	mov	x0, #0
    19b4: d37df301     	lsl	x1, x24, #3
    19b8: f10006df     	cmp	x22, #1
    19bc: 9a810001     	csel	x1, x0, x1, eq
    19c0: ab010000     	adds	x0, x0, x1
    19c4: 9a9f37e2     	cset	x2, hs
    19c8: d2840001     	mov	x1, #8192
    19cc: 53001c42     	uxtb	w2, w2
    19d0: 7100005f     	cmp	w2, #0
    19d4: fa410002     	ccmp	x0, x1, #2, eq
    19d8: 540009a8     	b.hi	0x1b0c <_mech_compact_closed_v2+0x38c>
    19dc: d2800103     	mov	x3, #8
    19e0: d2800004     	mov	x4, #0
    19e4: 9100c3e5     	add	x5, sp, #48
    19e8: 90000006     	adrp	x6, 0x1000 <_mech_compact_closed_v2+0x268>
    19ec: f94000c6     	ldr	x6, [x6]
    19f0: aa1b03e0     	mov	x0, x27
    19f4: aa1903e1     	mov	x1, x25
    19f8: aa0303e2     	mov	x2, x3
    19fc: d63f00c0     	blr	x6
    1a00: b50008e0     	cbnz	x0, 0x1b1c <_mech_compact_closed_v2+0x39c>
    1a04: f84303fa     	ldur	x26, [sp, #48]
    1a08: f84383e0     	ldur	x0, [sp, #56]
    1a0c: f84403fb     	ldur	x27, [sp, #64]
    1a10: f84483e0     	ldur	x0, [sp, #72]
    1a14: f84503e0     	ldur	x0, [sp, #80]
    1a18: f84583fc     	ldur	x28, [sp, #88]
    1a1c: 910183e0     	add	x0, sp, #96
    1a20: f80603f5     	stur	x21, [sp, #96]
    1a24: f80683f7     	stur	x23, [sp, #104]
    1a28: f80703f8     	stur	x24, [sp, #112]
    1a2c: f80783f6     	stur	x22, [sp, #120]
    1a30: f80803f3     	stur	x19, [sp, #128]
    1a34: f80883f9     	stur	x25, [sp, #136]
    1a38: f80903f6     	stur	x22, [sp, #144]
    1a3c: f80983f4     	stur	x20, [sp, #152]
    1a40: f10006df     	cmp	x22, #1
    1a44: 54000080     	b.eq	0x1a54 <_mech_compact_closed_v2+0x2d4>
    1a48: aa1a03e1     	mov	x1, x26
    1a4c: 94000000     	bl	0x1a4c <_mech_compact_closed_v2+0x2cc>
    1a50: 14000003     	b	0x1a5c <_mech_compact_closed_v2+0x2dc>
    1a54: aa1a03e1     	mov	x1, x26
    1a58: 94000000     	bl	0x1a58 <_mech_compact_closed_v2+0x2d8>
    1a5c: b500007c     	cbnz	x28, 0x1a68 <_mech_compact_closed_v2+0x2e8>
    1a60: f84a03e2     	ldur	x2, [sp, #160]
    1a64: 14000005     	b	0x1a78 <_mech_compact_closed_v2+0x2f8>
    1a68: f9400381     	ldr	x1, [x28]
    1a6c: 91000421     	add	x1, x1, #1
    1a70: f9000381     	str	x1, [x28]
    1a74: f84a03e2     	ldur	x2, [sp, #160]
    1a78: f900005a     	str	x26, [x2]
    1a7c: f9000459     	str	x25, [x2, #8]
    1a80: f900085b     	str	x27, [x2, #16]
    1a84: f9000c53     	str	x19, [x2, #24]
    1a88: f9001056     	str	x22, [x2, #32]
    1a8c: f900145c     	str	x28, [x2, #40]
    1a90: d2800001     	mov	x1, #0
    1a94: aa0103e0     	mov	x0, x1
    1a98: 9102c3ff     	add	sp, sp, #176
    1a9c: a8c153f3     	ldp	x19, x20, [sp], #16
    1aa0: a8c15bf5     	ldp	x21, x22, [sp], #16
    1aa4: a8c163f7     	ldp	x23, x24, [sp], #16
    1aa8: a8c16bf9     	ldp	x25, x26, [sp], #16
    1aac: a8c173fb     	ldp	x27, x28, [sp], #16
    1ab0: a8c17bfd     	ldp	x29, x30, [sp], #16
    1ab4: d65f0fff     	retab
    1ab8: aa1b03e0     	mov	x0, x27
    1abc: 94000000     	bl	0x1abc <_mech_compact_closed_v2+0x33c>
    1ac0: 9102c3ff     	add	sp, sp, #176
    1ac4: a8c153f3     	ldp	x19, x20, [sp], #16
    1ac8: a8c15bf5     	ldp	x21, x22, [sp], #16
    1acc: a8c163f7     	ldp	x23, x24, [sp], #16
    1ad0: a8c16bf9     	ldp	x25, x26, [sp], #16
    1ad4: a8c173fb     	ldp	x27, x28, [sp], #16
    1ad8: a8c17bfd     	ldp	x29, x30, [sp], #16
    1adc: d65f0fff     	retab
    1ae0: aa1b03e0     	mov	x0, x27
    1ae4: f84a03e2     	ldur	x2, [sp, #160]
    1ae8: 17fffff4     	b	0x1ab8 <_mech_compact_closed_v2+0x338>
    1aec: aa1b03e0     	mov	x0, x27
    1af0: aa1a03e1     	mov	x1, x26
    1af4: f84a03e2     	ldur	x2, [sp, #160]
    1af8: 17fffff0     	b	0x1ab8 <_mech_compact_closed_v2+0x338>
    1afc: aa1b03e0     	mov	x0, x27
    1b00: aa1a03e1     	mov	x1, x26
    1b04: f84a03e2     	ldur	x2, [sp, #160]
    1b08: 17ffffec     	b	0x1ab8 <_mech_compact_closed_v2+0x338>
    1b0c: aa1b03e0     	mov	x0, x27
    1b10: aa1a03e1     	mov	x1, x26
    1b14: f84a03e2     	ldur	x2, [sp, #160]
    1b18: 17ffffe8     	b	0x1ab8 <_mech_compact_closed_v2+0x338>
    1b1c: f84a03e2     	ldur	x2, [sp, #160]
    1b20: aa1b03e0     	mov	x0, x27
    1b24: aa1a03e1     	mov	x1, x26
    1b28: 17ffffe4     	b	0x1ab8 <_mech_compact_closed_v2+0x338>
		...

0000000000001b80 <_mech_compact_f64_into_v1>:
    1b80: d503237f     	pacibsp
    1b84: a9bf7bfd     	stp	x29, x30, [sp, #-16]!
    1b88: 910003fd     	mov	x29, sp
    1b8c: d10103ff     	sub	sp, sp, #64
    1b90: aa0203ed     	mov	x13, x2
    1b94: f9400002     	ldr	x2, [x0]
    1b98: f9400407     	ldr	x7, [x0, #8]
    1b9c: f9400805     	ldr	x5, [x0, #16]
    1ba0: f9400c04     	ldr	x4, [x0, #24]
    1ba4: f9401003     	ldr	x3, [x0, #32]
    1ba8: aa0003ee     	mov	x14, x0
    1bac: 9b037c86     	mul	x6, x4, x3
    1bb0: 9bc37c80     	umulh	x0, x4, x3
    1bb4: f100001f     	cmp	x0, #0
    1bb8: 9a9f07e8     	cset	x8, ne
    1bbc: 52928060     	mov	w0, #37891
    1bc0: 72a00020     	movk	w0, #1, lsl #16
    1bc4: 53001d08     	uxtb	w8, w8
    1bc8: 7100011f     	cmp	w8, #0
    1bcc: 54001a01     	b.ne	0x1f0c <_mech_compact_f64_into_v1+0x38c>
    1bd0: 92fe0008     	mov	x8, #1152921504606846975
    1bd4: 52928060     	mov	w0, #37891
    1bd8: 72a00020     	movk	w0, #1, lsl #16
    1bdc: eb0700df     	cmp	x6, x7
    1be0: fa4500e2     	ccmp	x7, x5, #2, eq
    1be4: fa4890e2     	ccmp	x7, x8, #2, ls
    1be8: 54001928     	b.hi	0x1f0c <_mech_compact_f64_into_v1+0x38c>
    1bec: d37df0e0     	lsl	x0, x7, #3
    1bf0: ab000040     	adds	x0, x2, x0
    1bf4: 9a9f37e0     	cset	x0, hs
    1bf8: f10000ff     	cmp	x7, #0
    1bfc: 9a9f17e5     	cset	x5, eq
    1c00: f100005f     	cmp	x2, #0
    1c04: 9a9f07e6     	cset	x6, ne
    1c08: 2a0600a5     	orr	w5, w5, w6
    1c0c: 92400846     	and	x6, x2, #0x7
    1c10: f10000df     	cmp	x6, #0
    1c14: 9a9f17e6     	cset	x6, eq
    1c18: 0a0600a5     	and	w5, w5, w6
    1c1c: 53001c00     	uxtb	w0, w0
    1c20: 7100001f     	cmp	w0, #0
    1c24: 9a9f17e0     	cset	x0, eq
    1c28: 0a0000a5     	and	w5, w5, w0
    1c2c: 52928060     	mov	w0, #37891
    1c30: 72a00020     	movk	w0, #1, lsl #16
    1c34: 53001ca5     	uxtb	w5, w5
    1c38: b40016a5     	cbz	x5, 0x1f0c <_mech_compact_f64_into_v1+0x38c>
    1c3c: aa0e03e0     	mov	x0, x14
    1c40: f9401806     	ldr	x6, [x0, #48]
    1c44: f9401c08     	ldr	x8, [x0, #56]
    1c48: f940200a     	ldr	x10, [x0, #64]
    1c4c: f9402409     	ldr	x9, [x0, #72]
    1c50: f9402805     	ldr	x5, [x0, #80]
    1c54: 9b057d2b     	mul	x11, x9, x5
    1c58: 9bc57d20     	umulh	x0, x9, x5
    1c5c: f100001f     	cmp	x0, #0
    1c60: 9a9f07ec     	cset	x12, ne
    1c64: 52928060     	mov	w0, #37891
    1c68: 72a00020     	movk	w0, #1, lsl #16
    1c6c: 53001d8c     	uxtb	w12, w12
    1c70: 7100019f     	cmp	w12, #0
    1c74: 54001541     	b.ne	0x1f1c <_mech_compact_f64_into_v1+0x39c>
    1c78: 92fe000c     	mov	x12, #1152921504606846975
    1c7c: 52928060     	mov	w0, #37891
    1c80: 72a00020     	movk	w0, #1, lsl #16
    1c84: eb08017f     	cmp	x11, x8
    1c88: fa4a0102     	ccmp	x8, x10, #2, eq
    1c8c: fa4c9102     	ccmp	x8, x12, #2, ls
    1c90: 54001468     	b.hi	0x1f1c <_mech_compact_f64_into_v1+0x39c>
    1c94: d37df100     	lsl	x0, x8, #3
    1c98: ab0000c0     	adds	x0, x6, x0
    1c9c: 9a9f37e0     	cset	x0, hs
    1ca0: f100011f     	cmp	x8, #0
    1ca4: 9a9f17ea     	cset	x10, eq
    1ca8: f10000df     	cmp	x6, #0
    1cac: 9a9f07eb     	cset	x11, ne
    1cb0: 2a0b014a     	orr	w10, w10, w11
    1cb4: 924008cb     	and	x11, x6, #0x7
    1cb8: f100017f     	cmp	x11, #0
    1cbc: 9a9f17eb     	cset	x11, eq
    1cc0: 0a0b014a     	and	w10, w10, w11
    1cc4: 53001c00     	uxtb	w0, w0
    1cc8: 7100001f     	cmp	w0, #0
    1ccc: 9a9f17e0     	cset	x0, eq
    1cd0: 0a00014a     	and	w10, w10, w0
    1cd4: 52928060     	mov	w0, #37891
    1cd8: 72a00020     	movk	w0, #1, lsl #16
    1cdc: 53001d4a     	uxtb	w10, w10
    1ce0: b40011ea     	cbz	x10, 0x1f1c <_mech_compact_f64_into_v1+0x39c>
    1ce4: 52928060     	mov	w0, #37891
    1ce8: 72a00020     	movk	w0, #1, lsl #16
    1cec: eb09007f     	cmp	x3, x9
    1cf0: 54001161     	b.ne	0x1f1c <_mech_compact_f64_into_v1+0x39c>
    1cf4: 9b057c89     	mul	x9, x4, x5
    1cf8: 9bc57c80     	umulh	x0, x4, x5
    1cfc: f100001f     	cmp	x0, #0
    1d00: 9a9f07ea     	cset	x10, ne
    1d04: 52928060     	mov	w0, #37891
    1d08: 72a00020     	movk	w0, #1, lsl #16
    1d0c: 53001d4a     	uxtb	w10, w10
    1d10: 7100015f     	cmp	w10, #0
    1d14: 54001041     	b.ne	0x1f1c <_mech_compact_f64_into_v1+0x39c>
    1d18: 52928060     	mov	w0, #37891
    1d1c: 72a00020     	movk	w0, #1, lsl #16
    1d20: 92fe000a     	mov	x10, #1152921504606846975
    1d24: eb0a013f     	cmp	x9, x10
    1d28: 54000fa8     	b.hi	0x1f1c <_mech_compact_f64_into_v1+0x39c>
    1d2c: 5280002a     	mov	w10, #1
    1d30: 52928060     	mov	w0, #37891
    1d34: 72a00020     	movk	w0, #1, lsl #16
    1d38: 53001d4a     	uxtb	w10, w10
    1d3c: b4000f8a     	cbz	x10, 0x1f2c <_mech_compact_f64_into_v1+0x3ac>
    1d40: 9b057c6a     	mul	x10, x3, x5
    1d44: 9bc57c6b     	umulh	x11, x3, x5
    1d48: f100017f     	cmp	x11, #0
    1d4c: 9a9f07eb     	cset	x11, ne
    1d50: 52928060     	mov	w0, #37891
    1d54: 72a00020     	movk	w0, #1, lsl #16
    1d58: 53001d6b     	uxtb	w11, w11
    1d5c: 7100017f     	cmp	w11, #0
    1d60: 54000e61     	b.ne	0x1f2c <_mech_compact_f64_into_v1+0x3ac>
    1d64: 52928060     	mov	w0, #37891
    1d68: 72a00020     	movk	w0, #1, lsl #16
    1d6c: 92fe000c     	mov	x12, #1152921504606846975
    1d70: eb0c015f     	cmp	x10, x12
    1d74: 54000dc8     	b.hi	0x1f2c <_mech_compact_f64_into_v1+0x3ac>
    1d78: d2800000     	mov	x0, #0
    1d7c: d37df12b     	lsl	x11, x9, #3
    1d80: f10004bf     	cmp	x5, #1
    1d84: 9a8b000b     	csel	x11, x0, x11, eq
    1d88: ab0b0000     	adds	x0, x0, x11
    1d8c: 9a9f37ec     	cset	x12, hs
    1d90: d284000b     	mov	x11, #8192
    1d94: 53001d8c     	uxtb	w12, w12
    1d98: 7100019f     	cmp	w12, #0
    1d9c: fa4b0002     	ccmp	x0, x11, #2, eq
    1da0: 54000ce8     	b.hi	0x1f3c <_mech_compact_f64_into_v1+0x3bc>
    1da4: 52928060     	mov	w0, #37891
    1da8: 72a00020     	movk	w0, #1, lsl #16
    1dac: aa0d03eb     	mov	x11, x13
    1db0: eb0a017f     	cmp	x11, x10
    1db4: 54000d03     	b.lo	0x1f54 <_mech_compact_f64_into_v1+0x3d4>
    1db8: d37df14c     	lsl	x12, x10, #3
    1dbc: ab0c002b     	adds	x11, x1, x12
    1dc0: 9a9f37ed     	cset	x13, hs
    1dc4: 52928060     	mov	w0, #37891
    1dc8: 72a00020     	movk	w0, #1, lsl #16
    1dcc: 53001dad     	uxtb	w13, w13
    1dd0: 710001bf     	cmp	w13, #0
    1dd4: 54000c01     	b.ne	0x1f54 <_mech_compact_f64_into_v1+0x3d4>
    1dd8: 92400820     	and	x0, x1, #0x7
    1ddc: f100001f     	cmp	x0, #0
    1de0: 9a9f17e0     	cset	x0, eq
    1de4: f100003f     	cmp	x1, #0
    1de8: 9a9f07ed     	cset	x13, ne
    1dec: 0a0d0000     	and	w0, w0, w13
    1df0: f100019f     	cmp	x12, #0
    1df4: 9a9f17ec     	cset	x12, eq
    1df8: 2a0c000c     	orr	w12, w0, w12
    1dfc: 52928060     	mov	w0, #37891
    1e00: 72a00020     	movk	w0, #1, lsl #16
    1e04: 53001d8c     	uxtb	w12, w12
    1e08: b4000a6c     	cbz	x12, 0x1f54 <_mech_compact_f64_into_v1+0x3d4>
    1e0c: eb02017f     	cmp	x11, x2
    1e10: 9a9f87e0     	cset	x0, ls
    1e14: 8b070c47     	add	x7, x2, x7, lsl #3
    1e18: eb0100ff     	cmp	x7, x1
    1e1c: 9a9f87ec     	cset	x12, ls
    1e20: 2a0c0000     	orr	w0, w0, w12
    1e24: eb07005f     	cmp	x2, x7
    1e28: 9a9f17ec     	cset	x12, eq
    1e2c: eb0b003f     	cmp	x1, x11
    1e30: 9a9f17e7     	cset	x7, eq
    1e34: 2a07018c     	orr	w12, w12, w7
    1e38: 2a0c000c     	orr	w12, w0, w12
    1e3c: 52928060     	mov	w0, #37891
    1e40: 72a00020     	movk	w0, #1, lsl #16
    1e44: 53001d8c     	uxtb	w12, w12
    1e48: b400086c     	cbz	x12, 0x1f54 <_mech_compact_f64_into_v1+0x3d4>
    1e4c: eb06017f     	cmp	x11, x6
    1e50: 9a9f87e0     	cset	x0, ls
    1e54: 8b080cc8     	add	x8, x6, x8, lsl #3
    1e58: eb01011f     	cmp	x8, x1
    1e5c: 9a9f87ec     	cset	x12, ls
    1e60: 2a0c0000     	orr	w0, w0, w12
    1e64: eb0800df     	cmp	x6, x8
    1e68: 9a9f17e8     	cset	x8, eq
    1e6c: 2a070108     	orr	w8, w8, w7
    1e70: 2a080008     	orr	w8, w0, w8
    1e74: 52928060     	mov	w0, #37891
    1e78: 72a00020     	movk	w0, #1, lsl #16
    1e7c: 53001d08     	uxtb	w8, w8
    1e80: b40006a8     	cbz	x8, 0x1f54 <_mech_compact_f64_into_v1+0x3d4>
    1e84: aa0e03e0     	mov	x0, x14
    1e88: eb00017f     	cmp	x11, x0
    1e8c: 9a9f87e8     	cset	x8, ls
    1e90: 9101800b     	add	x11, x0, #96
    1e94: eb01017f     	cmp	x11, x1
    1e98: 9a9f87ec     	cset	x12, ls
    1e9c: 2a0c0108     	orr	w8, w8, w12
    1ea0: eb0b001f     	cmp	x0, x11
    1ea4: 9a9f17e0     	cset	x0, eq
    1ea8: 2a070000     	orr	w0, w0, w7
    1eac: 2a000107     	orr	w7, w8, w0
    1eb0: 52928060     	mov	w0, #37891
    1eb4: 72a00020     	movk	w0, #1, lsl #16
    1eb8: 53001ce7     	uxtb	w7, w7
    1ebc: b40004c7     	cbz	x7, 0x1f54 <_mech_compact_f64_into_v1+0x3d4>
    1ec0: 910003e0     	mov	x0, sp
    1ec4: f80003e2     	stur	x2, [sp]
    1ec8: f80083e6     	stur	x6, [sp, #8]
    1ecc: f80103e9     	stur	x9, [sp, #16]
    1ed0: f80183e5     	stur	x5, [sp, #24]
    1ed4: f80203e3     	stur	x3, [sp, #32]
    1ed8: f80283ea     	stur	x10, [sp, #40]
    1edc: f80303e5     	stur	x5, [sp, #48]
    1ee0: f80383e4     	stur	x4, [sp, #56]
    1ee4: f10004bf     	cmp	x5, #1
    1ee8: 54000060     	b.eq	0x1ef4 <_mech_compact_f64_into_v1+0x374>
    1eec: 94000000     	bl	0x1eec <_mech_compact_f64_into_v1+0x36c>
    1ef0: 14000002     	b	0x1ef8 <_mech_compact_f64_into_v1+0x378>
    1ef4: 94000000     	bl	0x1ef4 <_mech_compact_f64_into_v1+0x374>
    1ef8: d2800001     	mov	x1, #0
    1efc: aa0103e0     	mov	x0, x1
    1f00: 910103ff     	add	sp, sp, #64
    1f04: a8c17bfd     	ldp	x29, x30, [sp], #16
    1f08: d65f0fff     	retab
    1f0c: d2800041     	mov	x1, #2
    1f10: 910103ff     	add	sp, sp, #64
    1f14: a8c17bfd     	ldp	x29, x30, [sp], #16
    1f18: d65f0fff     	retab
    1f1c: d2800061     	mov	x1, #3
    1f20: 910103ff     	add	sp, sp, #64
    1f24: a8c17bfd     	ldp	x29, x30, [sp], #16
    1f28: d65f0fff     	retab
    1f2c: d2800081     	mov	x1, #4
    1f30: 910103ff     	add	sp, sp, #64
    1f34: a8c17bfd     	ldp	x29, x30, [sp], #16
    1f38: d65f0fff     	retab
    1f3c: 52926060     	mov	w0, #37635
    1f40: 72a00020     	movk	w0, #1, lsl #16
    1f44: d2800061     	mov	x1, #3
    1f48: 910103ff     	add	sp, sp, #64
    1f4c: a8c17bfd     	ldp	x29, x30, [sp], #16
    1f50: d65f0fff     	retab
    1f54: d2800081     	mov	x1, #4
    1f58: 910103ff     	add	sp, sp, #64
    1f5c: a8c17bfd     	ldp	x29, x30, [sp], #16
    1f60: d65f0fff     	retab
