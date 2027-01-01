
qualified/entry/durbin/original/entry.o:	file format mach-o arm64

Disassembly of section __TEXT,__text:

0000000000000000 <_mech_compact_numeric_4>:
       0: d503237f     	pacibsp
       4: a9bf7bfd     	stp	x29, x30, [sp, #-16]!
       8: 910003fd     	mov	x29, sp
       c: a9bf73fb     	stp	x27, x28, [sp, #-16]!
      10: a9bf6bf9     	stp	x25, x26, [sp, #-16]!
      14: a9bf63f7     	stp	x23, x24, [sp, #-16]!
      18: a9bf5bf5     	stp	x21, x22, [sp, #-16]!
      1c: a9bf53f3     	stp	x19, x20, [sp, #-16]!
      20: d10b83ff     	sub	sp, sp, #736
      24: f9403420     	ldr	x0, [x1, #104]
      28: f9403820     	ldr	x0, [x1, #112]
      2c: f9403020     	ldr	x0, [x1, #96]
      30: f9400027     	ldr	x7, [x1]
      34: f940042e     	ldr	x14, [x1, #8]
      38: f940083b     	ldr	x27, [x1, #16]
      3c: f9400c23     	ldr	x3, [x1, #24]
      40: f9401024     	ldr	x4, [x1, #32]
      44: f9401425     	ldr	x5, [x1, #40]
      48: f9401826     	ldr	x6, [x1, #48]
      4c: f9401c28     	ldr	x8, [x1, #56]
      50: f9402029     	ldr	x9, [x1, #64]
      54: f940242a     	ldr	x10, [x1, #72]
      58: f940282b     	ldr	x11, [x1, #80]
      5c: f9402c2f     	ldr	x15, [x1, #88]
      60: d280002c     	mov	x12, #1
      64: 92800001     	mov	x1, #-1
      68: cb0c03ec     	neg	x12, x12
      6c: d37df18c     	lsl	x12, x12, #3
      70: cb0103e1     	neg	x1, x1
      74: d37df02d     	lsl	x13, x1, #3
      78: f10001ff     	cmp	x15, #0
      7c: 54003760     	b.eq	0x768 <_mech_compact_numeric_4+0x768>
      80: f10005ff     	cmp	x15, #1
      84: 54000061     	b.ne	0x90 <_mech_compact_numeric_4+0x90>
      88: eb00037f     	cmp	x27, x0
      8c: 540001e9     	b.ls	0xc8 <_mech_compact_numeric_4+0xc8>
      90: f10005ff     	cmp	x15, #1
      94: 54000060     	b.eq	0xa0 <_mech_compact_numeric_4+0xa0>
      98: f10009ff     	cmp	x15, #2
      9c: 54003901     	b.ne	0x7bc <_mech_compact_numeric_4+0x7bc>
      a0: d2800001     	mov	x1, #0
      a4: aa0103e0     	mov	x0, x1
      a8: 910b83ff     	add	sp, sp, #736
      ac: a8c153f3     	ldp	x19, x20, [sp], #16
      b0: a8c15bf5     	ldp	x21, x22, [sp], #16
      b4: a8c163f7     	ldp	x23, x24, [sp], #16
      b8: a8c16bf9     	ldp	x25, x26, [sp], #16
      bc: a8c173fb     	ldp	x27, x28, [sp], #16
      c0: a8c17bfd     	ldp	x29, x30, [sp], #16
      c4: d65f0fff     	retab
      c8: d2800021     	mov	x1, #1
      cc: eb01036f     	subs	x15, x27, x1
      d0: 9a9f27e1     	cset	x1, lo
      d4: 53001c21     	uxtb	w1, w1
      d8: 7100003f     	cmp	w1, #0
      dc: 54003781     	b.ne	0x7cc <_mech_compact_numeric_4+0x7cc>
      e0: f10001ff     	cmp	x15, #0
      e4: 54003740     	b.eq	0x7cc <_mech_compact_numeric_4+0x7cc>
      e8: f100a1ff     	cmp	x15, #40
      ec: 54003708     	b.hi	0x7cc <_mech_compact_numeric_4+0x7cc>
      f0: f100a13f     	cmp	x9, #40
      f4: 540036c1     	b.ne	0x7cc <_mech_compact_numeric_4+0x7cc>
      f8: f100a15f     	cmp	x10, #40
      fc: 54003681     	b.ne	0x7cc <_mech_compact_numeric_4+0x7cc>
     100: f100057f     	cmp	x11, #1
     104: 54003641     	b.ne	0x7cc <_mech_compact_numeric_4+0x7cc>
     108: f100011f     	cmp	x8, #0
     10c: 54003600     	b.eq	0x7cc <_mech_compact_numeric_4+0x7cc>
     110: d2802801     	mov	x1, #320
     114: ab010101     	adds	x1, x8, x1
     118: 9a9f37e1     	cset	x1, hs
     11c: 53001c21     	uxtb	w1, w1
     120: 7100003f     	cmp	w1, #0
     124: 54003541     	b.ne	0x7cc <_mech_compact_numeric_4+0x7cc>
     128: f100037f     	cmp	x27, #0
     12c: 54003500     	b.eq	0x7cc <_mech_compact_numeric_4+0x7cc>
     130: d1000b61     	sub	x1, x27, #2
     134: f100a03f     	cmp	x1, #40
     138: 540034a2     	b.hs	0x7cc <_mech_compact_numeric_4+0x7cc>
     13c: eb0f037f     	cmp	x27, x15
     140: 54003463     	b.lo	0x7cc <_mech_compact_numeric_4+0x7cc>
     144: cb0f0373     	sub	x19, x27, x15
     148: d1000673     	sub	x19, x19, #1
     14c: f100a27f     	cmp	x19, #40
     150: 540033e2     	b.hs	0x7cc <_mech_compact_numeric_4+0x7cc>
     154: d10005f3     	sub	x19, x15, #1
     158: f100a27f     	cmp	x19, #40
     15c: 54003382     	b.hs	0x7cc <_mech_compact_numeric_4+0x7cc>
     160: d341fdf4     	lsr	x20, x15, #1
     164: 8b010d13     	add	x19, x8, x1, lsl #3
     168: 0f000410     	movi.2s	v16, #0
     16c: f100029f     	cmp	x20, #0
     170: 54000060     	b.eq	0x17c <_mech_compact_numeric_4+0x17c>
     174: aa0303f5     	mov	x21, x3
     178: 14000003     	b	0x184 <_mech_compact_numeric_4+0x184>
     17c: aa0303f5     	mov	x21, x3
     180: 1400000c     	b	0x1b0 <_mech_compact_numeric_4+0x1b0>
     184: 3cdf8260     	ldur	q0, [x19, #-8]
     188: 3dc002a1     	ldr	q1, [x21]
     18c: d1000694     	sub	x20, x20, #1
     190: d1004273     	sub	x19, x19, #16
     194: 910042b5     	add	x21, x21, #16
     198: 6e004000     	ext.16b	v0, v0, v0, #8
     19c: 6e61dc00     	fmul.2d	v0, v0, v1
     1a0: 1e602a01     	fadd	d1, d16, d0
     1a4: 5e180400     	mov	d0, v0[1]
     1a8: 1e602830     	fadd	d16, d1, d0
     1ac: b5fffed4     	cbnz	x20, 0x184 <_mech_compact_numeric_4+0x184>
     1b0: 360000af     	tbz	w15, #0, 0x1c4 <_mech_compact_numeric_4+0x1c4>
     1b4: fd400260     	ldr	d0, [x19]
     1b8: fd4002a1     	ldr	d1, [x21]
     1bc: 1e610800     	fmul	d0, d0, d1
     1c0: 1e602a10     	fadd	d16, d16, d0
     1c4: 4e083e13     	mov.d	x19, v16[0]
     1c8: 924c2a61     	and	x1, x19, #0x7ff0000000000000
     1cc: d2effe0f     	mov	x15, #9218868437227405312
     1d0: eb0f003f     	cmp	x1, x15
     1d4: 54002fc0     	b.eq	0x7cc <_mech_compact_numeric_4+0x7cc>
     1d8: 14000116     	b	0x630 <_mech_compact_numeric_4+0x630>
     1dc: f10001ff     	cmp	x15, #0
     1e0: 54003020     	b.eq	0x7e4 <_mech_compact_numeric_4+0x7e4>
     1e4: f100a1ff     	cmp	x15, #40
     1e8: 54002fe8     	b.hi	0x7e4 <_mech_compact_numeric_4+0x7e4>
     1ec: d2800001     	mov	x1, #0
     1f0: f9016be1     	str	x1, [sp, #720]
     1f4: d2800033     	mov	x19, #1
     1f8: f9016ff3     	str	x19, [sp, #728]
     1fc: f80603e1     	stur	x1, [sp, #96]
     200: f80683e1     	stur	x1, [sp, #104]
     204: f80703e1     	stur	x1, [sp, #112]
     208: f80783e1     	stur	x1, [sp, #120]
     20c: f80903e1     	stur	x1, [sp, #144]
     210: f80983e1     	stur	x1, [sp, #152]
     214: f80c03e1     	stur	x1, [sp, #192]
     218: f80803ef     	stur	x15, [sp, #128]
     21c: f80883ef     	stur	x15, [sp, #136]
     220: f80b03f3     	stur	x19, [sp, #176]
     224: f80b83f3     	stur	x19, [sp, #184]
     228: f80c83f3     	stur	x19, [sp, #200]
     22c: d280010f     	mov	x15, #8
     230: f80a03ef     	stur	x15, [sp, #160]
     234: f80a83ef     	stur	x15, [sp, #168]
     238: f80d03e8     	stur	x8, [sp, #208]
     23c: f80d83e9     	stur	x9, [sp, #216]
     240: f80e03ea     	stur	x10, [sp, #224]
     244: f80e83eb     	stur	x11, [sp, #232]
     248: f80f03e3     	stur	x3, [sp, #240]
     24c: f80f83e4     	stur	x4, [sp, #248]
     250: f90083e5     	str	x5, [sp, #256]
     254: f90087e6     	str	x6, [sp, #264]
     258: f84803ef     	ldur	x15, [sp, #128]
     25c: f84883f9     	ldur	x25, [sp, #136]
     260: 9b137f21     	mul	x1, x25, x19
     264: 9bd37f3a     	umulh	x26, x25, x19
     268: f100035f     	cmp	x26, #0
     26c: 9a9f07fc     	cset	x28, ne
     270: 53001f9a     	uxtb	w26, w28
     274: 7100035f     	cmp	w26, #0
     278: 54002b61     	b.ne	0x7e4 <_mech_compact_numeric_4+0x7e4>
     27c: eb0f003f     	cmp	x1, x15
     280: 54002b21     	b.ne	0x7e4 <_mech_compact_numeric_4+0x7e4>
     284: f84603f4     	ldur	x20, [sp, #96]
     288: f84703f3     	ldur	x19, [sp, #112]
     28c: f84a03e1     	ldur	x1, [sp, #160]
     290: f100203f     	cmp	x1, #8
     294: 54002a81     	b.ne	0x7e4 <_mech_compact_numeric_4+0x7e4>
     298: f84a83e1     	ldur	x1, [sp, #168]
     29c: f100203f     	cmp	x1, #8
     2a0: 54002a21     	b.ne	0x7e4 <_mech_compact_numeric_4+0x7e4>
     2a4: f84b03e1     	ldur	x1, [sp, #176]
     2a8: f84b83f6     	ldur	x22, [sp, #184]
     2ac: f84c03f5     	ldur	x21, [sp, #192]
     2b0: eb16003f     	cmp	x1, x22
     2b4: 54002981     	b.ne	0x7e4 <_mech_compact_numeric_4+0x7e4>
     2b8: f100003f     	cmp	x1, #0
     2bc: 54002940     	b.eq	0x7e4 <_mech_compact_numeric_4+0x7e4>
     2c0: f10002bf     	cmp	x21, #0
     2c4: 54002901     	b.ne	0x7e4 <_mech_compact_numeric_4+0x7e4>
     2c8: f84903f6     	ldur	x22, [sp, #144]
     2cc: f10002df     	cmp	x22, #0
     2d0: 9a9f17f5     	cset	x21, eq
     2d4: f10002df     	cmp	x22, #0
     2d8: 54002861     	b.ne	0x7e4 <_mech_compact_numeric_4+0x7e4>
     2dc: f84983e1     	ldur	x1, [sp, #152]
     2e0: f100003f     	cmp	x1, #0
     2e4: 54002801     	b.ne	0x7e4 <_mech_compact_numeric_4+0x7e4>
     2e8: f84683e1     	ldur	x1, [sp, #104]
     2ec: f100003f     	cmp	x1, #0
     2f0: 540027a1     	b.ne	0x7e4 <_mech_compact_numeric_4+0x7e4>
     2f4: f100029f     	cmp	x20, #0
     2f8: 54002761     	b.ne	0x7e4 <_mech_compact_numeric_4+0x7e4>
     2fc: f84783f4     	ldur	x20, [sp, #120]
     300: d37df2c1     	lsl	x1, x22, #3
     304: eb14003f     	cmp	x1, x20
     308: 540026e1     	b.ne	0x7e4 <_mech_compact_numeric_4+0x7e4>
     30c: f100027f     	cmp	x19, #0
     310: 9a9f07f4     	cset	x20, ne
     314: 2a1402b4     	orr	w20, w21, w20
     318: 53001e94     	uxtb	w20, w20
     31c: b4002654     	cbz	x20, 0x7e4 <_mech_compact_numeric_4+0x7e4>
     320: ab010261     	adds	x1, x19, x1
     324: 9a9f37e1     	cset	x1, hs
     328: 53001c21     	uxtb	w1, w1
     32c: 7100003f     	cmp	w1, #0
     330: 540025a1     	b.ne	0x7e4 <_mech_compact_numeric_4+0x7e4>
     334: f84d03f3     	ldur	x19, [sp, #208]
     338: f84d83f6     	ldur	x22, [sp, #216]
     33c: f84e03f5     	ldur	x21, [sp, #224]
     340: f84e83f4     	ldur	x20, [sp, #232]
     344: 9b147ea1     	mul	x1, x21, x20
     348: 9bd47eb7     	umulh	x23, x21, x20
     34c: f10002ff     	cmp	x23, #0
     350: 9a9f07f7     	cset	x23, ne
     354: 53001ef7     	uxtb	w23, w23
     358: 710002ff     	cmp	w23, #0
     35c: 54002441     	b.ne	0x7e4 <_mech_compact_numeric_4+0x7e4>
     360: eb16003f     	cmp	x1, x22
     364: 54002401     	b.ne	0x7e4 <_mech_compact_numeric_4+0x7e4>
     368: 92fe0001     	mov	x1, #1152921504606846975
     36c: eb0102df     	cmp	x22, x1
     370: 540023a8     	b.hi	0x7e4 <_mech_compact_numeric_4+0x7e4>
     374: f10002df     	cmp	x22, #0
     378: 9a9f17e1     	cset	x1, eq
     37c: f100027f     	cmp	x19, #0
     380: 9a9f07f7     	cset	x23, ne
     384: 2a170021     	orr	w1, w1, w23
     388: 53001c21     	uxtb	w1, w1
     38c: b40022c1     	cbz	x1, 0x7e4 <_mech_compact_numeric_4+0x7e4>
     390: d37df2c1     	lsl	x1, x22, #3
     394: ab010261     	adds	x1, x19, x1
     398: 9a9f37e1     	cset	x1, hs
     39c: 53001c21     	uxtb	w1, w1
     3a0: 7100003f     	cmp	w1, #0
     3a4: 54002201     	b.ne	0x7e4 <_mech_compact_numeric_4+0x7e4>
     3a8: f100a2bf     	cmp	x21, #40
     3ac: 540021c1     	b.ne	0x7e4 <_mech_compact_numeric_4+0x7e4>
     3b0: f100069f     	cmp	x20, #1
     3b4: 54002181     	b.ne	0x7e4 <_mech_compact_numeric_4+0x7e4>
     3b8: f84f03f4     	ldur	x20, [sp, #240]
     3bc: f84f83f6     	ldur	x22, [sp, #248]
     3c0: f94083f5     	ldr	x21, [sp, #256]
     3c4: 9b067ea1     	mul	x1, x21, x6
     3c8: 9bc67eb7     	umulh	x23, x21, x6
     3cc: f10002ff     	cmp	x23, #0
     3d0: 9a9f07f7     	cset	x23, ne
     3d4: 53001ef7     	uxtb	w23, w23
     3d8: 710002ff     	cmp	w23, #0
     3dc: 54002041     	b.ne	0x7e4 <_mech_compact_numeric_4+0x7e4>
     3e0: eb16003f     	cmp	x1, x22
     3e4: 54002001     	b.ne	0x7e4 <_mech_compact_numeric_4+0x7e4>
     3e8: 92fe0001     	mov	x1, #1152921504606846975
     3ec: eb0102df     	cmp	x22, x1
     3f0: 54001fa8     	b.hi	0x7e4 <_mech_compact_numeric_4+0x7e4>
     3f4: f10002df     	cmp	x22, #0
     3f8: 9a9f17e1     	cset	x1, eq
     3fc: f100029f     	cmp	x20, #0
     400: 9a9f07f7     	cset	x23, ne
     404: 2a170021     	orr	w1, w1, w23
     408: 53001c21     	uxtb	w1, w1
     40c: b4001ec1     	cbz	x1, 0x7e4 <_mech_compact_numeric_4+0x7e4>
     410: d37df2c1     	lsl	x1, x22, #3
     414: ab010281     	adds	x1, x20, x1
     418: 9a9f37e1     	cset	x1, hs
     41c: 53001c21     	uxtb	w1, w1
     420: 7100003f     	cmp	w1, #0
     424: 54001e01     	b.ne	0x7e4 <_mech_compact_numeric_4+0x7e4>
     428: f100a2bf     	cmp	x21, #40
     42c: 54001dc1     	b.ne	0x7e4 <_mech_compact_numeric_4+0x7e4>
     430: f10004df     	cmp	x6, #1
     434: 54001d81     	b.ne	0x7e4 <_mech_compact_numeric_4+0x7e4>
     438: f84c83f5     	ldur	x21, [sp, #200]
     43c: d1000721     	sub	x1, x25, #1
     440: ab0102a1     	adds	x1, x21, x1
     444: 9a9f37f6     	cset	x22, hs
     448: f100033f     	cmp	x25, #0
     44c: 9a9f17e1     	cset	x1, eq
     450: 53001ed6     	uxtb	w22, w22
     454: 710002df     	cmp	w22, #0
     458: 9a9f17f6     	cset	x22, eq
     45c: 2a160021     	orr	w1, w1, w22
     460: 53001c21     	uxtb	w1, w1
     464: b4001c01     	cbz	x1, 0x7e4 <_mech_compact_numeric_4+0x7e4>
     468: f10001ff     	cmp	x15, #0
     46c: 54000de0     	b.eq	0x628 <_mech_compact_numeric_4+0x628>
     470: eb15037f     	cmp	x27, x21
     474: 54000923     	b.lo	0x598 <_mech_compact_numeric_4+0x598>
     478: cb150361     	sub	x1, x27, x21
     47c: d1000436     	sub	x22, x1, #1
     480: f100a2df     	cmp	x22, #40
     484: 540008a2     	b.hs	0x598 <_mech_compact_numeric_4+0x598>
     488: d10005e1     	sub	x1, x15, #1
     48c: 8b0102b9     	add	x25, x21, x1
     490: eb19037f     	cmp	x27, x25
     494: 54000823     	b.lo	0x598 <_mech_compact_numeric_4+0x598>
     498: cb190361     	sub	x1, x27, x25
     49c: d1000421     	sub	x1, x1, #1
     4a0: f100a03f     	cmp	x1, #40
     4a4: 540007a2     	b.hs	0x598 <_mech_compact_numeric_4+0x598>
     4a8: d29999b7     	mov	x23, #52429
     4ac: f2b99997     	movk	x23, #52428, lsl #16
     4b0: f2d99997     	movk	x23, #52428, lsl #32
     4b4: f2f99997     	movk	x23, #52428, lsl #48
     4b8: 9bd77ed8     	umulh	x24, x22, x23
     4bc: d345ff18     	lsr	x24, x24, #5
     4c0: 9bd77c21     	umulh	x1, x1, x23
     4c4: d345fc21     	lsr	x1, x1, #5
     4c8: eb01031f     	cmp	x24, x1
     4cc: 9a9f17e1     	cset	x1, eq
     4d0: 32000021     	orr	w1, w1, #0x1
     4d4: 53001c21     	uxtb	w1, w1
     4d8: b4000601     	cbz	x1, 0x598 <_mech_compact_numeric_4+0x598>
     4dc: d2800017     	mov	x23, #0
     4e0: f10005ff     	cmp	x15, #1
     4e4: 54000129     	b.ls	0x508 <_mech_compact_numeric_4+0x508>
     4e8: 910006a1     	add	x1, x21, #1
     4ec: eb01037f     	cmp	x27, x1
     4f0: 54000543     	b.lo	0x598 <_mech_compact_numeric_4+0x598>
     4f4: cb010361     	sub	x1, x27, x1
     4f8: d1000421     	sub	x1, x1, #1
     4fc: f100a03f     	cmp	x1, #40
     500: 540004c2     	b.hs	0x598 <_mech_compact_numeric_4+0x598>
     504: aa0c03f7     	mov	x23, x12
     508: d10006b8     	sub	x24, x21, #1
     50c: f100a31f     	cmp	x24, #40
     510: 54000442     	b.hs	0x598 <_mech_compact_numeric_4+0x598>
     514: d1000721     	sub	x1, x25, #1
     518: f100a03f     	cmp	x1, #40
     51c: 540003e2     	b.hs	0x598 <_mech_compact_numeric_4+0x598>
     520: d29999b9     	mov	x25, #52429
     524: f2b99999     	movk	x25, #52428, lsl #16
     528: f2d99999     	movk	x25, #52428, lsl #32
     52c: f2f99999     	movk	x25, #52428, lsl #48
     530: 9bd97f1a     	umulh	x26, x24, x25
     534: d345ff5a     	lsr	x26, x26, #5
     538: 9bd97c21     	umulh	x1, x1, x25
     53c: d345fc21     	lsr	x1, x1, #5
     540: eb01035f     	cmp	x26, x1
     544: 9a9f17e1     	cset	x1, eq
     548: 32000021     	orr	w1, w1, #0x1
     54c: 53001c21     	uxtb	w1, w1
     550: b4000241     	cbz	x1, 0x598 <_mech_compact_numeric_4+0x598>
     554: d2800019     	mov	x25, #0
     558: f10005ff     	cmp	x15, #1
     55c: 54000089     	b.ls	0x56c <_mech_compact_numeric_4+0x56c>
     560: f100a2bf     	cmp	x21, #40
     564: 540001a2     	b.hs	0x598 <_mech_compact_numeric_4+0x598>
     568: aa0d03f9     	mov	x25, x13
     56c: d280001a     	mov	x26, #0
     570: 0f000417     	movi.2s	v23, #0
     574: eb0f035f     	cmp	x26, x15
     578: 54000443     	b.lo	0x600 <_mech_compact_numeric_4+0x600>
     57c: 4e083ee1     	mov.d	x1, v23[0]
     580: 924c2836     	and	x22, x1, #0x7ff0000000000000
     584: d2effe17     	mov	x23, #9218868437227405312
     588: eb1702df     	cmp	x22, x23
     58c: 54000060     	b.eq	0x598 <_mech_compact_numeric_4+0x598>
     590: f80983e1     	stur	x1, [sp, #152]
     594: 14000025     	b	0x628 <_mech_compact_numeric_4+0x628>
     598: d2800016     	mov	x22, #0
     59c: 0f000400     	movi.2s	v0, #0
     5a0: eb0f02df     	cmp	x22, x15
     5a4: 540000a3     	b.lo	0x5b8 <_mech_compact_numeric_4+0x5b8>
     5a8: 4e083c01     	mov.d	x1, v0[0]
     5ac: f80983e1     	stur	x1, [sp, #152]
     5b0: f80c03ef     	stur	x15, [sp, #192]
     5b4: 1400001e     	b	0x62c <_mech_compact_numeric_4+0x62c>
     5b8: 8b1602a1     	add	x1, x21, x22
     5bc: eb01037f     	cmp	x27, x1
     5c0: 54001123     	b.lo	0x7e4 <_mech_compact_numeric_4+0x7e4>
     5c4: cb010377     	sub	x23, x27, x1
     5c8: d10006f7     	sub	x23, x23, #1
     5cc: f100a2ff     	cmp	x23, #40
     5d0: 540010a2     	b.hs	0x7e4 <_mech_compact_numeric_4+0x7e4>
     5d4: f8777a77     	ldr	x23, [x19, x23, lsl #3]
     5d8: d1000421     	sub	x1, x1, #1
     5dc: f100a03f     	cmp	x1, #40
     5e0: 54001022     	b.hs	0x7e4 <_mech_compact_numeric_4+0x7e4>
     5e4: f8617a81     	ldr	x1, [x20, x1, lsl #3]
     5e8: 910006d6     	add	x22, x22, #1
     5ec: 9e6702f0     	fmov	d16, x23
     5f0: 9e670031     	fmov	d17, x1
     5f4: 1e710a10     	fmul	d16, d16, d17
     5f8: 1e702800     	fadd	d0, d0, d16
     5fc: 17ffffe9     	b	0x5a0 <_mech_compact_numeric_4+0x5a0>
     600: 8b180e81     	add	x1, x20, x24, lsl #3
     604: 9b197f5c     	mul	x28, x26, x25
     608: fc7c6830     	ldr	d16, [x1, x28]
     60c: 8b160e61     	add	x1, x19, x22, lsl #3
     610: 9b177f5c     	mul	x28, x26, x23
     614: fc7c6831     	ldr	d17, [x1, x28]
     618: 9100075a     	add	x26, x26, #1
     61c: 1e700a30     	fmul	d16, d17, d16
     620: 1e702af7     	fadd	d23, d23, d16
     624: 17ffffd4     	b	0x574 <_mech_compact_numeric_4+0x574>
     628: f80c03ef     	stur	x15, [sp, #192]
     62c: f84983f3     	ldur	x19, [sp, #152]
     630: d100076f     	sub	x15, x27, #1
     634: eb0901ff     	cmp	x15, x9
     638: 54001002     	b.hs	0x838 <_mech_compact_numeric_4+0x838>
     63c: f86f7901     	ldr	x1, [x8, x15, lsl #3]
     640: d280001a     	mov	x26, #0
     644: 9e67035a     	fmov	d26, x26
     648: 9e67003b     	fmov	d27, x1
     64c: 9e67027c     	fmov	d28, x19
     650: 1e7c2b7b     	fadd	d27, d27, d28
     654: 1e7b3b5b     	fsub	d27, d26, d27
     658: d2e7fe01     	mov	x1, #4607182418800017408
     65c: 9e67003a     	fmov	d26, x1
     660: 9e6700fc     	fmov	d28, x7
     664: 1e7c0b9c     	fmul	d28, d28, d28
     668: 1e7c3b5a     	fsub	d26, d26, d28
     66c: 9e6701dc     	fmov	d28, x14
     670: 1e7c0b5a     	fmul	d26, d26, d28
     674: 1e7a1b7b     	fdiv	d27, d27, d26
     678: d1000b61     	sub	x1, x27, #2
     67c: f100983f     	cmp	x1, #38
     680: 54000e68     	b.hi	0x84c <_mech_compact_numeric_4+0x84c>
     684: d342fdf3     	lsr	x19, x15, #2
     688: d280000e     	mov	x14, #0
     68c: 4e083f67     	mov.d	x7, v27[0]
     690: 9240f8e1     	and	x1, x7, #0x7fffffffffffffff
     694: d2effe14     	mov	x20, #9218868437227405312
     698: f100027f     	cmp	x19, #0
     69c: fa541022     	ccmp	x1, x20, #2, ne
     6a0: 54000282     	b.hs	0x6f0 <_mech_compact_numeric_4+0x6f0>
     6a4: d1000f61     	sub	x1, x27, #3
     6a8: 8b010c74     	add	x20, x3, x1, lsl #3
     6ac: d341fde1     	lsr	x1, x15, #1
     6b0: 927ff82e     	and	x14, x1, #0xfffffffffffffffe
     6b4: aa0303f5     	mov	x21, x3
     6b8: 3dc002a1     	ldr	q1, [x21]
     6bc: 3dc00280     	ldr	q0, [x20]
     6c0: 6e004002     	ext.16b	v2, v0, v0, #8
     6c4: 4fdb9042     	fmul.2d	v2, v2, v27[0]
     6c8: 4e62d422     	fadd.2d	v2, v1, v2
     6cc: 3d8002a2     	str	q2, [x21]
     6d0: 6e014021     	ext.16b	v1, v1, v1, #8
     6d4: 4fdb9021     	fmul.2d	v1, v1, v27[0]
     6d8: 4e61d400     	fadd.2d	v0, v0, v1
     6dc: 3d800280     	str	q0, [x20]
     6e0: d1000673     	sub	x19, x19, #1
     6e4: 910042b5     	add	x21, x21, #16
     6e8: d1004294     	sub	x20, x20, #16
     6ec: b5fffe73     	cbnz	x19, 0x6b8 <_mech_compact_numeric_4+0x6b8>
     6f0: d341fdf3     	lsr	x19, x15, #1
     6f4: eb1301df     	cmp	x14, x19
     6f8: 540001e3     	b.lo	0x734 <_mech_compact_numeric_4+0x734>
     6fc: 370000fb     	tbnz	w27, #0, 0x718 <_mech_compact_numeric_4+0x718>
     700: d341ff61     	lsr	x1, x27, #1
     704: d1000421     	sub	x1, x1, #1
     708: fc617860     	ldr	d0, [x3, x1, lsl #3]
     70c: 1e600b61     	fmul	d1, d27, d0
     710: 1e612800     	fadd	d0, d0, d1
     714: fc217860     	str	d0, [x3, x1, lsl #3]
     718: fc2f787b     	str	d27, [x3, x15, lsl #3]
     71c: 91000761     	add	x1, x27, #1
     720: eb1b003f     	cmp	x1, x27
     724: 54000b43     	b.lo	0x88c <_mech_compact_numeric_4+0x88c>
     728: 4e083f4e     	mov.d	x14, v26[0]
     72c: aa0103fb     	mov	x27, x1
     730: 14000021     	b	0x7b4 <_mech_compact_numeric_4+0x7b4>
     734: fc6e7860     	ldr	d0, [x3, x14, lsl #3]
     738: 910005c1     	add	x1, x14, #1
     73c: cb010374     	sub	x20, x27, x1
     740: d1000694     	sub	x20, x20, #1
     744: fc747861     	ldr	d1, [x3, x20, lsl #3]
     748: 1e610b62     	fmul	d2, d27, d1
     74c: 1e622802     	fadd	d2, d0, d2
     750: fc2e7862     	str	d2, [x3, x14, lsl #3]
     754: 1e600b60     	fmul	d0, d27, d0
     758: 1e602820     	fadd	d0, d1, d0
     75c: fc347860     	str	d0, [x3, x20, lsl #3]
     760: aa0103ee     	mov	x14, x1
     764: 17ffffe4     	b	0x6f4 <_mech_compact_numeric_4+0x6f4>
     768: f100013f     	cmp	x9, #0
     76c: 54000980     	b.eq	0x89c <_mech_compact_numeric_4+0x89c>
     770: f940010e     	ldr	x14, [x8]
     774: f100009f     	cmp	x4, #0
     778: 540009c0     	b.eq	0x8b0 <_mech_compact_numeric_4+0x8b0>
     77c: d2800001     	mov	x1, #0
     780: 9e670030     	fmov	d16, x1
     784: 9e6701d1     	fmov	d17, x14
     788: 1e713a11     	fsub	d17, d16, d17
     78c: 4e083e21     	mov.d	x1, v17[0]
     790: f9000061     	str	x1, [x3]
     794: f100013f     	cmp	x9, #0
     798: 54000960     	b.eq	0x8c4 <_mech_compact_numeric_4+0x8c4>
     79c: f9400101     	ldr	x1, [x8]
     7a0: 9e67003e     	fmov	d30, x1
     7a4: 1e7e3a1e     	fsub	d30, d16, d30
     7a8: 4e083fc7     	mov.d	x7, v30[0]
     7ac: d2e7fe0e     	mov	x14, #4607182418800017408
     7b0: d280005b     	mov	x27, #2
     7b4: d280002f     	mov	x15, #1
     7b8: 17fffe30     	b	0x78 <_mech_compact_numeric_4+0x78>
     7bc: d2800d20     	mov	x0, #105
     7c0: f9000040     	str	x0, [x2]
     7c4: d2800080     	mov	x0, #4
     7c8: 14000043     	b	0x8d4 <_mech_compact_numeric_4+0x8d4>
     7cc: d2800021     	mov	x1, #1
     7d0: eb01036f     	subs	x15, x27, x1
     7d4: 9a9f27e1     	cset	x1, lo
     7d8: 53001c21     	uxtb	w1, w1
     7dc: 7100003f     	cmp	w1, #0
     7e0: 54ffcfe0     	b.eq	0x1dc <_mech_compact_numeric_4+0x1dc>
     7e4: f900045b     	str	x27, [x2, #8]
     7e8: d2e7fe08     	mov	x8, #4607182418800017408
     7ec: 9e670107     	fmov	d7, x8
     7f0: 9e6700f0     	fmov	d16, x7
     7f4: 1e700a10     	fmul	d16, d16, d16
     7f8: 1e7038e7     	fsub	d7, d7, d16
     7fc: 9e6701d0     	fmov	d16, x14
     800: 1e7008e7     	fmul	d7, d7, d16
     804: 4e083ce7     	mov.d	x7, v7[0]
     808: f9000847     	str	x7, [x2, #16]
     80c: 52926080     	mov	w0, #37636
     810: 72a00020     	movk	w0, #1, lsl #16
     814: d2800401     	mov	x1, #32
     818: 910b83ff     	add	sp, sp, #736
     81c: a8c153f3     	ldp	x19, x20, [sp], #16
     820: a8c15bf5     	ldp	x21, x22, [sp], #16
     824: a8c163f7     	ldp	x23, x24, [sp], #16
     828: a8c16bf9     	ldp	x25, x26, [sp], #16
     82c: a8c173fb     	ldp	x27, x28, [sp], #16
     830: a8c17bfd     	ldp	x29, x30, [sp], #16
     834: d65f0fff     	retab
     838: d2800620     	mov	x0, #49
     83c: f9000040     	str	x0, [x2]
     840: 52926020     	mov	w0, #37633
     844: 72a00020     	movk	w0, #1, lsl #16
     848: 14000023     	b	0x8d4 <_mech_compact_numeric_4+0x8d4>
     84c: f900045b     	str	x27, [x2, #8]
     850: 4e083f40     	mov.d	x0, v26[0]
     854: f9000840     	str	x0, [x2, #16]
     858: 4e083f60     	mov.d	x0, v27[0]
     85c: f9000c40     	str	x0, [x2, #24]
     860: 52926080     	mov	w0, #37636
     864: 72a00020     	movk	w0, #1, lsl #16
     868: d28006a1     	mov	x1, #53
     86c: 910b83ff     	add	sp, sp, #736
     870: a8c153f3     	ldp	x19, x20, [sp], #16
     874: a8c15bf5     	ldp	x21, x22, [sp], #16
     878: a8c163f7     	ldp	x23, x24, [sp], #16
     87c: a8c16bf9     	ldp	x25, x26, [sp], #16
     880: a8c173fb     	ldp	x27, x28, [sp], #16
     884: a8c17bfd     	ldp	x29, x30, [sp], #16
     888: d65f0fff     	retab
     88c: d2800b20     	mov	x0, #89
     890: f9000040     	str	x0, [x2]
     894: d2800020     	mov	x0, #1
     898: 1400000f     	b	0x8d4 <_mech_compact_numeric_4+0x8d4>
     89c: d28001a6     	mov	x6, #13
     8a0: f9000046     	str	x6, [x2]
     8a4: 52926020     	mov	w0, #37633
     8a8: 72a00020     	movk	w0, #1, lsl #16
     8ac: 1400000a     	b	0x8d4 <_mech_compact_numeric_4+0x8d4>
     8b0: d28001ed     	mov	x13, #15
     8b4: f900004d     	str	x13, [x2]
     8b8: 52926020     	mov	w0, #37633
     8bc: 72a00020     	movk	w0, #1, lsl #16
     8c0: 14000005     	b	0x8d4 <_mech_compact_numeric_4+0x8d4>
     8c4: d2800200     	mov	x0, #16
     8c8: f9000040     	str	x0, [x2]
     8cc: 52926020     	mov	w0, #37633
     8d0: 72a00020     	movk	w0, #1, lsl #16
     8d4: f9400041     	ldr	x1, [x2]
     8d8: 910b83ff     	add	sp, sp, #736
     8dc: a8c153f3     	ldp	x19, x20, [sp], #16
     8e0: a8c15bf5     	ldp	x21, x22, [sp], #16
     8e4: a8c163f7     	ldp	x23, x24, [sp], #16
     8e8: a8c16bf9     	ldp	x25, x26, [sp], #16
     8ec: a8c173fb     	ldp	x27, x28, [sp], #16
     8f0: a8c17bfd     	ldp	x29, x30, [sp], #16
     8f4: d65f0fff     	retab
		...

0000000000000900 <_.Lfn6>:
     900: d503237f     	pacibsp
     904: a9bf7bfd     	stp	x29, x30, [sp, #-16]!
     908: 910003fd     	mov	x29, sp
     90c: f81f0ffb     	str	x27, [sp, #-16]!
     910: a9bf6bf9     	stp	x25, x26, [sp, #-16]!
     914: a9bf63f7     	stp	x23, x24, [sp, #-16]!
     918: a9bf5bf5     	stp	x21, x22, [sp, #-16]!
     91c: a9bf53f3     	stp	x19, x20, [sp, #-16]!
     920: d10a03ff     	sub	sp, sp, #640
     924: f9400044     	ldr	x4, [x2]
     928: f9400446     	ldr	x6, [x2, #8]
     92c: f9400847     	ldr	x7, [x2, #16]
     930: f9400c45     	ldr	x5, [x2, #24]
     934: f9401057     	ldr	x23, [x2, #32]
     938: f9401458     	ldr	x24, [x2, #40]
     93c: f940185a     	ldr	x26, [x2, #48]
     940: f9401c59     	ldr	x25, [x2, #56]
     944: d2800009     	mov	x9, #0
     948: f9013be9     	str	x9, [sp, #624]
     94c: d2800028     	mov	x8, #1
     950: f9013fe8     	str	x8, [sp, #632]
     954: f80003e9     	stur	x9, [sp]
     958: f80083e9     	stur	x9, [sp, #8]
     95c: f80103e9     	stur	x9, [sp, #16]
     960: f80183e9     	stur	x9, [sp, #24]
     964: f80303e9     	stur	x9, [sp, #48]
     968: f80383e9     	stur	x9, [sp, #56]
     96c: f80603e9     	stur	x9, [sp, #96]
     970: f80303e1     	stur	x1, [sp, #48]
     974: f80103e3     	stur	x3, [sp, #16]
     978: d37df022     	lsl	x2, x1, #3
     97c: f80183e2     	stur	x2, [sp, #24]
     980: f80203e1     	stur	x1, [sp, #32]
     984: f80283e1     	stur	x1, [sp, #40]
     988: f80503e8     	stur	x8, [sp, #80]
     98c: f80583e8     	stur	x8, [sp, #88]
     990: f80683e0     	stur	x0, [sp, #104]
     994: d2800100     	mov	x0, #8
     998: f80403e0     	stur	x0, [sp, #64]
     99c: f80483e0     	stur	x0, [sp, #72]
     9a0: f80703e4     	stur	x4, [sp, #112]
     9a4: f80783e6     	stur	x6, [sp, #120]
     9a8: f80803e7     	stur	x7, [sp, #128]
     9ac: f80883e5     	stur	x5, [sp, #136]
     9b0: f84203e6     	ldur	x6, [sp, #32]
     9b4: f84283e7     	ldur	x7, [sp, #40]
     9b8: 9b087ce4     	mul	x4, x7, x8
     9bc: 9bc87ce8     	umulh	x8, x7, x8
     9c0: f100011f     	cmp	x8, #0
     9c4: 9a9f07e9     	cset	x9, ne
     9c8: 53001d28     	uxtb	w8, w9
     9cc: 7100011f     	cmp	w8, #0
     9d0: 54003ee1     	b.ne	0x11ac <_.Lfn6+0x8ac>
     9d4: eb06009f     	cmp	x4, x6
     9d8: 54003ea1     	b.ne	0x11ac <_.Lfn6+0x8ac>
     9dc: f84003ee     	ldur	x14, [sp]
     9e0: f84103ed     	ldur	x13, [sp, #16]
     9e4: f84403ef     	ldur	x15, [sp, #64]
     9e8: f10021ff     	cmp	x15, #8
     9ec: 54003e01     	b.ne	0x11ac <_.Lfn6+0x8ac>
     9f0: f84483e0     	ldur	x0, [sp, #72]
     9f4: f100201f     	cmp	x0, #8
     9f8: 54003da1     	b.ne	0x11ac <_.Lfn6+0x8ac>
     9fc: f84503e0     	ldur	x0, [sp, #80]
     a00: f84583e2     	ldur	x2, [sp, #88]
     a04: f84603e1     	ldur	x1, [sp, #96]
     a08: eb02001f     	cmp	x0, x2
     a0c: 54003d01     	b.ne	0x11ac <_.Lfn6+0x8ac>
     a10: f100001f     	cmp	x0, #0
     a14: 54003cc0     	b.eq	0x11ac <_.Lfn6+0x8ac>
     a18: f100003f     	cmp	x1, #0
     a1c: 54003c81     	b.ne	0x11ac <_.Lfn6+0x8ac>
     a20: f84303e0     	ldur	x0, [sp, #48]
     a24: eb06001f     	cmp	x0, x6
     a28: 54003c21     	b.ne	0x11ac <_.Lfn6+0x8ac>
     a2c: f84383e1     	ldur	x1, [sp, #56]
     a30: f100003f     	cmp	x1, #0
     a34: 54003bc1     	b.ne	0x11ac <_.Lfn6+0x8ac>
     a38: f84083e1     	ldur	x1, [sp, #8]
     a3c: f100003f     	cmp	x1, #0
     a40: 54003b61     	b.ne	0x11ac <_.Lfn6+0x8ac>
     a44: f10001df     	cmp	x14, #0
     a48: 54003b21     	b.ne	0x11ac <_.Lfn6+0x8ac>
     a4c: 92fe0001     	mov	x1, #1152921504606846975
     a50: eb01001f     	cmp	x0, x1
     a54: 54003ac8     	b.hi	0x11ac <_.Lfn6+0x8ac>
     a58: f84183e2     	ldur	x2, [sp, #24]
     a5c: d37df001     	lsl	x1, x0, #3
     a60: eb02003f     	cmp	x1, x2
     a64: 54003a41     	b.ne	0x11ac <_.Lfn6+0x8ac>
     a68: f100001f     	cmp	x0, #0
     a6c: 9a9f17e0     	cset	x0, eq
     a70: f10001bf     	cmp	x13, #0
     a74: 9a9f07e2     	cset	x2, ne
     a78: 2a020000     	orr	w0, w0, w2
     a7c: 53001c00     	uxtb	w0, w0
     a80: b4003960     	cbz	x0, 0x11ac <_.Lfn6+0x8ac>
     a84: ab0101a0     	adds	x0, x13, x1
     a88: 9a9f37e0     	cset	x0, hs
     a8c: 53001c00     	uxtb	w0, w0
     a90: 7100001f     	cmp	w0, #0
     a94: 540038c1     	b.ne	0x11ac <_.Lfn6+0x8ac>
     a98: f84703e4     	ldur	x4, [sp, #112]
     a9c: f84783e1     	ldur	x1, [sp, #120]
     aa0: f84803e0     	ldur	x0, [sp, #128]
     aa4: 9b057c02     	mul	x2, x0, x5
     aa8: 9bc57c03     	umulh	x3, x0, x5
     aac: f100007f     	cmp	x3, #0
     ab0: 9a9f07e3     	cset	x3, ne
     ab4: 53001c63     	uxtb	w3, w3
     ab8: 7100007f     	cmp	w3, #0
     abc: 54003781     	b.ne	0x11ac <_.Lfn6+0x8ac>
     ac0: eb01005f     	cmp	x2, x1
     ac4: 54003741     	b.ne	0x11ac <_.Lfn6+0x8ac>
     ac8: 92fe0002     	mov	x2, #1152921504606846975
     acc: eb02003f     	cmp	x1, x2
     ad0: 540036e8     	b.hi	0x11ac <_.Lfn6+0x8ac>
     ad4: f100003f     	cmp	x1, #0
     ad8: 9a9f17e2     	cset	x2, eq
     adc: f100009f     	cmp	x4, #0
     ae0: 9a9f07e3     	cset	x3, ne
     ae4: 2a030042     	orr	w2, w2, w3
     ae8: 53001c42     	uxtb	w2, w2
     aec: b4003602     	cbz	x2, 0x11ac <_.Lfn6+0x8ac>
     af0: d37df028     	lsl	x8, x1, #3
     af4: ab080083     	adds	x3, x4, x8
     af8: 9a9f37e8     	cset	x8, hs
     afc: 53001d08     	uxtb	w8, w8
     b00: 7100011f     	cmp	w8, #0
     b04: 54003541     	b.ne	0x11ac <_.Lfn6+0x8ac>
     b08: f100a01f     	cmp	x0, #40
     b0c: 54003501     	b.ne	0x11ac <_.Lfn6+0x8ac>
     b10: f10004bf     	cmp	x5, #1
     b14: 540034c1     	b.ne	0x11ac <_.Lfn6+0x8ac>
     b18: f84683ee     	ldur	x14, [sp, #104]
     b1c: d10004ef     	sub	x15, x7, #1
     b20: ab0f01cc     	adds	x12, x14, x15
     b24: 9a9f37e0     	cset	x0, hs
     b28: f10000ff     	cmp	x7, #0
     b2c: 9a9f17ef     	cset	x15, eq
     b30: 53001c00     	uxtb	w0, w0
     b34: 7100001f     	cmp	w0, #0
     b38: 9a9f17e0     	cset	x0, eq
     b3c: 2a0001ef     	orr	w15, w15, w0
     b40: 53001def     	uxtb	w15, w15
     b44: b400334f     	cbz	x15, 0x11ac <_.Lfn6+0x8ac>
     b48: 8b060da0     	add	x0, x13, x6, lsl #3
     b4c: eb04001f     	cmp	x0, x4
     b50: 9a9f87e0     	cset	x0, ls
     b54: 91050081     	add	x1, x4, #320
     b58: eb0d003f     	cmp	x1, x13
     b5c: 9a9f87e1     	cset	x1, ls
     b60: 2a010000     	orr	w0, w0, w1
     b64: 53001c00     	uxtb	w0, w0
     b68: b4001b80     	cbz	x0, 0xed8 <_.Lfn6+0x5d8>
     b6c: d10004e0     	sub	x0, x7, #1
     b70: 8b0001c0     	add	x0, x14, x0
     b74: cb0e034b     	sub	x11, x26, x14
     b78: eb00035f     	cmp	x26, x0
     b7c: 9a8b80e1     	csel	x1, x7, x11, hi
     b80: d2800000     	mov	x0, #0
     b84: eb0e035f     	cmp	x26, x14
     b88: 9a813001     	csel	x1, x0, x1, lo
     b8c: f10000ff     	cmp	x7, #0
     b90: 9a810008     	csel	x8, x0, x1, eq
     b94: 4f00e41c     	movi.16b	v28, #0
     b98: 52800005     	mov	w5, #0
     b9c: f100011f     	cmp	x8, #0
     ba0: 540009e0     	b.eq	0xcdc <_.Lfn6+0x3dc>
     ba4: d10005ca     	sub	x10, x14, #1
     ba8: f100a15f     	cmp	x10, #40
     bac: 54001962     	b.hs	0xed8 <_.Lfn6+0x5d8>
     bb0: d1000500     	sub	x0, x8, #1
     bb4: 8b0001c5     	add	x5, x14, x0
     bb8: d10004a0     	sub	x0, x5, #1
     bbc: f100a01f     	cmp	x0, #40
     bc0: 540018c2     	b.hs	0xed8 <_.Lfn6+0x5d8>
     bc4: d29999a1     	mov	x1, #52429
     bc8: f2b99981     	movk	x1, #52428, lsl #16
     bcc: f2d99981     	movk	x1, #52428, lsl #32
     bd0: f2f99981     	movk	x1, #52428, lsl #48
     bd4: 9bc17d42     	umulh	x2, x10, x1
     bd8: d345fc42     	lsr	x2, x2, #5
     bdc: 9bc17c00     	umulh	x0, x0, x1
     be0: d345fc00     	lsr	x0, x0, #5
     be4: eb00005f     	cmp	x2, x0
     be8: 9a9f17e0     	cset	x0, eq
     bec: 32000000     	orr	w0, w0, #0x1
     bf0: 53001c00     	uxtb	w0, w0
     bf4: b4001720     	cbz	x0, 0xed8 <_.Lfn6+0x5d8>
     bf8: d2800009     	mov	x9, #0
     bfc: f100051f     	cmp	x8, #1
     c00: 54000089     	b.ls	0xc10 <_.Lfn6+0x310>
     c04: f100a1df     	cmp	x14, #40
     c08: 54001682     	b.hs	0xed8 <_.Lfn6+0x5d8>
     c0c: d2800109     	mov	x9, #8
     c10: d280002c     	mov	x12, #1
     c14: eb0e035f     	cmp	x26, x14
     c18: 54001603     	b.lo	0xed8 <_.Lfn6+0x5d8>
     c1c: d1000573     	sub	x19, x11, #1
     c20: f100a27f     	cmp	x19, #40
     c24: 540015a2     	b.hs	0xed8 <_.Lfn6+0x5d8>
     c28: d280002c     	mov	x12, #1
     c2c: eb05035f     	cmp	x26, x5
     c30: 54001543     	b.lo	0xed8 <_.Lfn6+0x5d8>
     c34: cb050340     	sub	x0, x26, x5
     c38: d1000400     	sub	x0, x0, #1
     c3c: f100a01f     	cmp	x0, #40
     c40: 540014c2     	b.hs	0xed8 <_.Lfn6+0x5d8>
     c44: d29999a1     	mov	x1, #52429
     c48: f2b99981     	movk	x1, #52428, lsl #16
     c4c: f2d99981     	movk	x1, #52428, lsl #32
     c50: f2f99981     	movk	x1, #52428, lsl #48
     c54: 9bc17e62     	umulh	x2, x19, x1
     c58: d345fc42     	lsr	x2, x2, #5
     c5c: 9bc17c00     	umulh	x0, x0, x1
     c60: d345fc00     	lsr	x0, x0, #5
     c64: eb00005f     	cmp	x2, x0
     c68: 9a9f17e0     	cset	x0, eq
     c6c: 32000000     	orr	w0, w0, #0x1
     c70: 53001c00     	uxtb	w0, w0
     c74: b4001320     	cbz	x0, 0xed8 <_.Lfn6+0x5d8>
     c78: d280000b     	mov	x11, #0
     c7c: f100051f     	cmp	x8, #1
     c80: 54000189     	b.ls	0xcb0 <_.Lfn6+0x3b0>
     c84: d280002c     	mov	x12, #1
     c88: 910005c0     	add	x0, x14, #1
     c8c: eb00035f     	cmp	x26, x0
     c90: 54001243     	b.lo	0xed8 <_.Lfn6+0x5d8>
     c94: cb000342     	sub	x2, x26, x0
     c98: d1000442     	sub	x2, x2, #1
     c9c: f100a05f     	cmp	x2, #40
     ca0: 540011c2     	b.hs	0xed8 <_.Lfn6+0x5d8>
     ca4: d2800025     	mov	x5, #1
     ca8: cb0503e5     	neg	x5, x5
     cac: d37df0ab     	lsl	x11, x5, #3
     cb0: d280000c     	mov	x12, #0
     cb4: 52800005     	mov	w5, #0
     cb8: d280010f     	mov	x15, #8
     cbc: 8b0a0c8a     	add	x10, x4, x10, lsl #3
     cc0: 8b130c93     	add	x19, x4, x19, lsl #3
     cc4: 9e670326     	fmov	d6, x25
     cc8: 4e0804c7     	dup.2d	v7, v6[0]
     ccc: d2effe00     	mov	x0, #9218868437227405312
     cd0: 4e080c10     	dup.2d	v16, x0
     cd4: f100019f     	cmp	x12, #0
     cd8: 540021a0     	b.eq	0x110c <_.Lfn6+0x80c>
     cdc: cb0800eb     	sub	x11, x7, x8
     ce0: d280000c     	mov	x12, #0
     ce4: 8b0801ca     	add	x10, x14, x8
     ce8: d100056f     	sub	x15, x11, #1
     cec: 8b0f0140     	add	x0, x10, x15
     cf0: cb0a0341     	sub	x1, x26, x10
     cf4: 9100042f     	add	x15, x1, #1
     cf8: eb00035f     	cmp	x26, x0
     cfc: 9a8f216f     	csel	x15, x11, x15, hs
     d00: eb0a035f     	cmp	x26, x10
     d04: 9a8f318f     	csel	x15, x12, x15, lo
     d08: f100017f     	cmp	x11, #0
     d0c: 9a8f018f     	csel	x15, x12, x15, eq
     d10: eb00035f     	cmp	x26, x0
     d14: 9a818160     	csel	x0, x11, x1, hi
     d18: eb0a035f     	cmp	x26, x10
     d1c: 9a803180     	csel	x0, x12, x0, lo
     d20: f100017f     	cmp	x11, #0
     d24: 9a800189     	csel	x9, x12, x0, eq
     d28: cb0901ec     	sub	x12, x15, x9
     d2c: f100019f     	cmp	x12, #0
     d30: 54000240     	b.eq	0xd78 <_.Lfn6+0x478>
     d34: d2800013     	mov	x19, #0
     d38: 9e670333     	fmov	d19, x25
     d3c: 8b090140     	add	x0, x10, x9
     d40: cb0e0000     	sub	x0, x0, x14
     d44: 8b000db4     	add	x20, x13, x0, lsl #3
     d48: 4e083e60     	mov.d	x0, v19[0]
     d4c: 924c2800     	and	x0, x0, #0x7ff0000000000000
     d50: d2effe01     	mov	x1, #9218868437227405312
     d54: eb01001f     	cmp	x0, x1
     d58: 9a9f17f5     	cset	x21, eq
     d5c: 4e080674     	dup.2d	v20, v19[0]
     d60: d2effe00     	mov	x0, #9218868437227405312
     d64: 4e080c15     	dup.2d	v21, x0
     d68: 4e351e96     	and.16b	v22, v20, v21
     d6c: 6ef58ed5     	cmeq.2d	v21, v22, v21
     d70: f100027f     	cmp	x19, #0
     d74: 54001a60     	b.eq	0x10c0 <_.Lfn6+0x7c0>
     d78: f100013f     	cmp	x9, #0
     d7c: 54000480     	b.eq	0xe0c <_.Lfn6+0x50c>
     d80: d100055b     	sub	x27, x10, #1
     d84: f100a37f     	cmp	x27, #40
     d88: 54000a82     	b.hs	0xed8 <_.Lfn6+0x5d8>
     d8c: d1000520     	sub	x0, x9, #1
     d90: 8b000140     	add	x0, x10, x0
     d94: d1000400     	sub	x0, x0, #1
     d98: f100a01f     	cmp	x0, #40
     d9c: 540009e2     	b.hs	0xed8 <_.Lfn6+0x5d8>
     da0: d29999a1     	mov	x1, #52429
     da4: f2b99981     	movk	x1, #52428, lsl #16
     da8: f2d99981     	movk	x1, #52428, lsl #32
     dac: f2f99981     	movk	x1, #52428, lsl #48
     db0: 9bc17f62     	umulh	x2, x27, x1
     db4: d345fc42     	lsr	x2, x2, #5
     db8: 9bc17c00     	umulh	x0, x0, x1
     dbc: d345fc00     	lsr	x0, x0, #5
     dc0: eb00005f     	cmp	x2, x0
     dc4: 9a9f17e0     	cset	x0, eq
     dc8: 32000000     	orr	w0, w0, #0x1
     dcc: 53001c00     	uxtb	w0, w0
     dd0: b4000840     	cbz	x0, 0xed8 <_.Lfn6+0x5d8>
     dd4: d280000c     	mov	x12, #0
     dd8: f100053f     	cmp	x9, #1
     ddc: 54000089     	b.ls	0xdec <_.Lfn6+0x4ec>
     de0: f100a15f     	cmp	x10, #40
     de4: 540007a2     	b.hs	0xed8 <_.Lfn6+0x5d8>
     de8: d280010c     	mov	x12, #8
     dec: d2800013     	mov	x19, #0
     df0: d2800114     	mov	x20, #8
     df4: 8b1b0c95     	add	x21, x4, x27, lsl #3
     df8: 8b080da8     	add	x8, x13, x8, lsl #3
     dfc: d2effe00     	mov	x0, #9218868437227405312
     e00: 4e080c00     	dup.2d	v0, x0
     e04: f100027f     	cmp	x19, #0
     e08: 540011e0     	b.eq	0x1044 <_.Lfn6+0x744>
     e0c: cb0f0168     	sub	x8, x11, x15
     e10: f100011f     	cmp	x8, #0
     e14: 54000500     	b.eq	0xeb4 <_.Lfn6+0x5b4>
     e18: 8b0f014f     	add	x15, x10, x15
     e1c: d10005ec     	sub	x12, x15, #1
     e20: f100a19f     	cmp	x12, #40
     e24: 540005a2     	b.hs	0xed8 <_.Lfn6+0x5d8>
     e28: d1000500     	sub	x0, x8, #1
     e2c: 8b0001e0     	add	x0, x15, x0
     e30: d1000400     	sub	x0, x0, #1
     e34: f100a01f     	cmp	x0, #40
     e38: 54000502     	b.hs	0xed8 <_.Lfn6+0x5d8>
     e3c: d29999a1     	mov	x1, #52429
     e40: f2b99981     	movk	x1, #52428, lsl #16
     e44: f2d99981     	movk	x1, #52428, lsl #32
     e48: f2f99981     	movk	x1, #52428, lsl #48
     e4c: 9bc17d82     	umulh	x2, x12, x1
     e50: d345fc42     	lsr	x2, x2, #5
     e54: 9bc17c00     	umulh	x0, x0, x1
     e58: d345fc00     	lsr	x0, x0, #5
     e5c: eb00005f     	cmp	x2, x0
     e60: 9a9f17e0     	cset	x0, eq
     e64: 32000000     	orr	w0, w0, #0x1
     e68: 53001c00     	uxtb	w0, w0
     e6c: b4000360     	cbz	x0, 0xed8 <_.Lfn6+0x5d8>
     e70: d2800009     	mov	x9, #0
     e74: f100051f     	cmp	x8, #1
     e78: 540000c9     	b.ls	0xe90 <_.Lfn6+0x590>
     e7c: f100a1ff     	cmp	x15, #40
     e80: 540002c2     	b.hs	0xed8 <_.Lfn6+0x5d8>
     e84: 92800002     	mov	x2, #-1
     e88: cb0203e2     	neg	x2, x2
     e8c: d37df049     	lsl	x9, x2, #3
     e90: d280000a     	mov	x10, #0
     e94: d280010b     	mov	x11, #8
     e98: 8b0c0c8c     	add	x12, x4, x12, lsl #3
     e9c: cb0e01e3     	sub	x3, x15, x14
     ea0: 8b030daf     	add	x15, x13, x3, lsl #3
     ea4: d2effe02     	mov	x2, #9218868437227405312
     ea8: 4e080c44     	dup.2d	v4, x2
     eac: f100015f     	cmp	x10, #0
     eb0: 540008c0     	b.eq	0xfc8 <_.Lfn6+0x6c8>
     eb4: 6ebca785     	umaxp.4s	v5, v28, v28
     eb8: 4e083ca7     	mov.d	x7, v5[0]
     ebc: f10000ff     	cmp	x7, #0
     ec0: 9a9f07ea     	cset	x10, ne
     ec4: 2a0a00a8     	orr	w8, w5, w10
     ec8: 53001d08     	uxtb	w8, w8
     ecc: b5000068     	cbnz	x8, 0xed8 <_.Lfn6+0x5d8>
     ed0: f80603e6     	stur	x6, [sp, #96]
     ed4: 14000005     	b	0xee8 <_.Lfn6+0x5e8>
     ed8: d2800005     	mov	x5, #0
     edc: eb0600bf     	cmp	x5, x6
     ee0: 54000163     	b.lo	0xf0c <_.Lfn6+0x60c>
     ee4: f80603e6     	stur	x6, [sp, #96]
     ee8: d2800000     	mov	x0, #0
     eec: 910a03ff     	add	sp, sp, #640
     ef0: a8c153f3     	ldp	x19, x20, [sp], #16
     ef4: a8c15bf5     	ldp	x21, x22, [sp], #16
     ef8: a8c163f7     	ldp	x23, x24, [sp], #16
     efc: a8c16bf9     	ldp	x25, x26, [sp], #16
     f00: f84107fb     	ldr	x27, [sp], #16
     f04: a8c17bfd     	ldp	x29, x30, [sp], #16
     f08: d65f0fff     	retab
     f0c: 8b0501c7     	add	x7, x14, x5
     f10: eb1a00ff     	cmp	x7, x26
     f14: 9a9f27e0     	cset	x0, lo
     f18: 53001c00     	uxtb	w0, w0
     f1c: eb18001f     	cmp	x0, x24
     f20: 54000220     	b.eq	0xf64 <_.Lfn6+0x664>
     f24: eb17001f     	cmp	x0, x23
     f28: 54000341     	b.ne	0xf90 <_.Lfn6+0x690>
     f2c: eb1a00ff     	cmp	x7, x26
     f30: 9a9f17e0     	cset	x0, eq
     f34: 53001c00     	uxtb	w0, w0
     f38: eb18001f     	cmp	x0, x24
     f3c: 54000100     	b.eq	0xf5c <_.Lfn6+0x65c>
     f40: eb17001f     	cmp	x0, x23
     f44: 54000261     	b.ne	0xf90 <_.Lfn6+0x690>
     f48: d10004e0     	sub	x0, x7, #1
     f4c: f100a01f     	cmp	x0, #40
     f50: 54000202     	b.hs	0xf90 <_.Lfn6+0x690>
     f54: f8607887     	ldr	x7, [x4, x0, lsl #3]
     f58: 14000019     	b	0xfbc <_.Lfn6+0x6bc>
     f5c: aa1903e7     	mov	x7, x25
     f60: 14000017     	b	0xfbc <_.Lfn6+0x6bc>
     f64: d10004e0     	sub	x0, x7, #1
     f68: f100a01f     	cmp	x0, #40
     f6c: 54000122     	b.hs	0xf90 <_.Lfn6+0x690>
     f70: f8607880     	ldr	x0, [x4, x0, lsl #3]
     f74: d2800021     	mov	x1, #1
     f78: eb07035f     	cmp	x26, x7
     f7c: 54001183     	b.lo	0x11ac <_.Lfn6+0x8ac>
     f80: cb070341     	sub	x1, x26, x7
     f84: d1000421     	sub	x1, x1, #1
     f88: f100a03f     	cmp	x1, #40
     f8c: 54000063     	b.lo	0xf98 <_.Lfn6+0x698>
     f90: d2800001     	mov	x1, #0
     f94: 14000086     	b	0x11ac <_.Lfn6+0x8ac>
     f98: f8617881     	ldr	x1, [x4, x1, lsl #3]
     f9c: 9e670001     	fmov	d1, x0
     fa0: 9e670322     	fmov	d2, x25
     fa4: 9e670023     	fmov	d3, x1
     fa8: 1e630842     	fmul	d2, d2, d3
     fac: 4e083c41     	mov.d	x1, v2[0]
     fb0: 9e670022     	fmov	d2, x1
     fb4: 1e622821     	fadd	d1, d1, d2
     fb8: 4e083c27     	mov.d	x7, v1[0]
     fbc: f82579a7     	str	x7, [x13, x5, lsl #3]
     fc0: 910004a5     	add	x5, x5, #1
     fc4: 17ffffc6     	b	0xedc <_.Lfn6+0x5dc>
     fc8: d2800013     	mov	x19, #0
     fcc: eb08027f     	cmp	x19, x8
     fd0: 54000063     	b.lo	0xfdc <_.Lfn6+0x6dc>
     fd4: 9100054a     	add	x10, x10, #1
     fd8: 17ffffb5     	b	0xeac <_.Lfn6+0x5ac>
     fdc: cb130100     	sub	x0, x8, x19
     fe0: f100081f     	cmp	x0, #2
     fe4: fa4b2120     	ccmp	x9, x11, #0, hs
     fe8: 540001a0     	b.eq	0x101c <_.Lfn6+0x71c>
     fec: 9b097e60     	mul	x0, x19, x9
     ff0: fc606990     	ldr	d16, [x12, x0]
     ff4: 9b074d40     	madd	x0, x10, x7, x19
     ff8: fc2079f0     	str	d16, [x15, x0, lsl #3]
     ffc: 91000673     	add	x19, x19, #1
    1000: 4e083e00     	mov.d	x0, v16[0]
    1004: 924c2800     	and	x0, x0, #0x7ff0000000000000
    1008: d2effe01     	mov	x1, #9218868437227405312
    100c: eb01001f     	cmp	x0, x1
    1010: 9a9f17e0     	cset	x0, eq
    1014: 2a0000a5     	orr	w5, w5, w0
    1018: 17ffffed     	b	0xfcc <_.Lfn6+0x6cc>
    101c: 9b097e60     	mul	x0, x19, x9
    1020: 3ce06990     	ldr	q16, [x12, x0]
    1024: 9b074d40     	madd	x0, x10, x7, x19
    1028: d37df000     	lsl	x0, x0, #3
    102c: 3ca069f0     	str	q16, [x15, x0]
    1030: 91000a73     	add	x19, x19, #2
    1034: 4e241e11     	and.16b	v17, v16, v4
    1038: 6ee48e31     	cmeq.2d	v17, v17, v4
    103c: 4eb11f9c     	orr.16b	v28, v28, v17
    1040: 17ffffe3     	b	0xfcc <_.Lfn6+0x6cc>
    1044: d2800016     	mov	x22, #0
    1048: eb0902df     	cmp	x22, x9
    104c: 54000063     	b.lo	0x1058 <_.Lfn6+0x758>
    1050: 91000673     	add	x19, x19, #1
    1054: 17ffff6c     	b	0xe04 <_.Lfn6+0x504>
    1058: cb160120     	sub	x0, x9, x22
    105c: f100081f     	cmp	x0, #2
    1060: fa542180     	ccmp	x12, x20, #0, hs
    1064: 540001a0     	b.eq	0x1098 <_.Lfn6+0x798>
    1068: 9b0c7ec0     	mul	x0, x22, x12
    106c: fc606ab9     	ldr	d25, [x21, x0]
    1070: 9b075a60     	madd	x0, x19, x7, x22
    1074: fc207919     	str	d25, [x8, x0, lsl #3]
    1078: 910006d6     	add	x22, x22, #1
    107c: 4e083f20     	mov.d	x0, v25[0]
    1080: 924c2800     	and	x0, x0, #0x7ff0000000000000
    1084: d2effe01     	mov	x1, #9218868437227405312
    1088: eb01001f     	cmp	x0, x1
    108c: 9a9f17e0     	cset	x0, eq
    1090: 2a0000a5     	orr	w5, w5, w0
    1094: 17ffffed     	b	0x1048 <_.Lfn6+0x748>
    1098: 9b0c7ec0     	mul	x0, x22, x12
    109c: 3ce06abd     	ldr	q29, [x21, x0]
    10a0: 9b075a60     	madd	x0, x19, x7, x22
    10a4: d37df000     	lsl	x0, x0, #3
    10a8: 3ca0691d     	str	q29, [x8, x0]
    10ac: 91000ad6     	add	x22, x22, #2
    10b0: 4e201fbd     	and.16b	v29, v29, v0
    10b4: 6ee08fbd     	cmeq.2d	v29, v29, v0
    10b8: 4ebd1f9c     	orr.16b	v28, v28, v29
    10bc: 17ffffe3     	b	0x1048 <_.Lfn6+0x748>
    10c0: d2800000     	mov	x0, #0
    10c4: eb0c001f     	cmp	x0, x12
    10c8: 54000063     	b.lo	0x10d4 <_.Lfn6+0x7d4>
    10cc: 91000673     	add	x19, x19, #1
    10d0: 17ffff28     	b	0xd70 <_.Lfn6+0x470>
    10d4: cb000181     	sub	x1, x12, x0
    10d8: f100083f     	cmp	x1, #2
    10dc: 540000c2     	b.hs	0x10f4 <_.Lfn6+0x7f4>
    10e0: 9b070261     	madd	x1, x19, x7, x0
    10e4: fc217a93     	str	d19, [x20, x1, lsl #3]
    10e8: 91000400     	add	x0, x0, #1
    10ec: 2a1500a5     	orr	w5, w5, w21
    10f0: 17fffff5     	b	0x10c4 <_.Lfn6+0x7c4>
    10f4: 9b070261     	madd	x1, x19, x7, x0
    10f8: d37df021     	lsl	x1, x1, #3
    10fc: 3ca16a94     	str	q20, [x20, x1]
    1100: 91000800     	add	x0, x0, #2
    1104: 4eb51f9c     	orr.16b	v28, v28, v21
    1108: 17ffffef     	b	0x10c4 <_.Lfn6+0x7c4>
    110c: d2800014     	mov	x20, #0
    1110: eb08029f     	cmp	x20, x8
    1114: 54000063     	b.lo	0x1120 <_.Lfn6+0x820>
    1118: 9100058c     	add	x12, x12, #1
    111c: 17fffeee     	b	0xcd4 <_.Lfn6+0x3d4>
    1120: cb140100     	sub	x0, x8, x20
    1124: f100081f     	cmp	x0, #2
    1128: fa4f2120     	ccmp	x9, x15, #0, hs
    112c: fa4f0160     	ccmp	x11, x15, #0, eq
    1130: 54000220     	b.eq	0x1174 <_.Lfn6+0x874>
    1134: 9b097e80     	mul	x0, x20, x9
    1138: fc606940     	ldr	d0, [x10, x0]
    113c: 9b0b7e80     	mul	x0, x20, x11
    1140: fc606a61     	ldr	d1, [x19, x0]
    1144: 1e6108c1     	fmul	d1, d6, d1
    1148: 1e612800     	fadd	d0, d0, d1
    114c: 9b075180     	madd	x0, x12, x7, x20
    1150: fc2079a0     	str	d0, [x13, x0, lsl #3]
    1154: 91000694     	add	x20, x20, #1
    1158: 4e083c00     	mov.d	x0, v0[0]
    115c: 924c2800     	and	x0, x0, #0x7ff0000000000000
    1160: d2effe01     	mov	x1, #9218868437227405312
    1164: eb01001f     	cmp	x0, x1
    1168: 9a9f17e0     	cset	x0, eq
    116c: 2a0000a5     	orr	w5, w5, w0
    1170: 17ffffe8     	b	0x1110 <_.Lfn6+0x810>
    1174: 9b097e80     	mul	x0, x20, x9
    1178: 3ce06940     	ldr	q0, [x10, x0]
    117c: 9b0b7e80     	mul	x0, x20, x11
    1180: 3ce06a61     	ldr	q1, [x19, x0]
    1184: 6e61dce1     	fmul.2d	v1, v7, v1
    1188: 4e61d400     	fadd.2d	v0, v0, v1
    118c: 9b075180     	madd	x0, x12, x7, x20
    1190: d37df000     	lsl	x0, x0, #3
    1194: 3ca069a0     	str	q0, [x13, x0]
    1198: 91000a94     	add	x20, x20, #2
    119c: 4e301c00     	and.16b	v0, v0, v16
    11a0: 6ef08c00     	cmeq.2d	v0, v0, v16
    11a4: 4ea01f9c     	orr.16b	v28, v28, v0
    11a8: 17ffffda     	b	0x1110 <_.Lfn6+0x810>
    11ac: d2800020     	mov	x0, #1
    11b0: 910a03ff     	add	sp, sp, #640
    11b4: a8c153f3     	ldp	x19, x20, [sp], #16
    11b8: a8c15bf5     	ldp	x21, x22, [sp], #16
    11bc: a8c163f7     	ldp	x23, x24, [sp], #16
    11c0: a8c16bf9     	ldp	x25, x26, [sp], #16
    11c4: f84107fb     	ldr	x27, [sp], #16
    11c8: a8c17bfd     	ldp	x29, x30, [sp], #16
    11cc: d65f0fff     	retab
		...

0000000000001200 <_mech_compact_closed_v2>:
    1200: d503237f     	pacibsp
    1204: a9bf7bfd     	stp	x29, x30, [sp, #-16]!
    1208: 910003fd     	mov	x29, sp
    120c: a9bf73fb     	stp	x27, x28, [sp, #-16]!
    1210: a9bf6bf9     	stp	x25, x26, [sp, #-16]!
    1214: a9bf63f7     	stp	x23, x24, [sp, #-16]!
    1218: a9bf5bf5     	stp	x21, x22, [sp, #-16]!
    121c: a9bf53f3     	stp	x19, x20, [sp, #-16]!
    1220: d11483ff     	sub	sp, sp, #1312
    1224: f901fbe0     	str	x0, [sp, #1008]
    1228: f901ffe2     	str	x2, [sp, #1016]
    122c: f9403020     	ldr	x0, [x1, #96]
    1230: f9028fe0     	str	x0, [sp, #1304]
    1234: f9400025     	ldr	x5, [x1]
    1238: f9400426     	ldr	x6, [x1, #8]
    123c: f9400820     	ldr	x0, [x1, #16]
    1240: f90283e0     	str	x0, [sp, #1280]
    1244: f9400c20     	ldr	x0, [x1, #24]
    1248: f9027fe0     	str	x0, [sp, #1272]
    124c: f9401020     	ldr	x0, [x1, #32]
    1250: f9027be0     	str	x0, [sp, #1264]
    1254: f9401428     	ldr	x8, [x1, #40]
    1258: f9401820     	ldr	x0, [x1, #48]
    125c: f9401c24     	ldr	x4, [x1, #56]
    1260: f9402023     	ldr	x3, [x1, #64]
    1264: f9402422     	ldr	x2, [x1, #72]
    1268: f9402827     	ldr	x7, [x1, #80]
    126c: f9402c3a     	ldr	x26, [x1, #88]
    1270: b5000068     	cbnz	x8, 0x127c <_mech_compact_closed_v2+0x7c>
    1274: f90277e8     	str	x8, [sp, #1256]
    1278: 14000005     	b	0x128c <_mech_compact_closed_v2+0x8c>
    127c: f9400101     	ldr	x1, [x8]
    1280: 91000421     	add	x1, x1, #1
    1284: f9000101     	str	x1, [x8]
    1288: f90277e8     	str	x8, [sp, #1256]
    128c: b400009a     	cbz	x26, 0x129c <_mech_compact_closed_v2+0x9c>
    1290: f9400341     	ldr	x1, [x26]
    1294: 91000421     	add	x1, x1, #1
    1298: f9000341     	str	x1, [x26]
    129c: f10000df     	cmp	x6, #0
    12a0: f90287e6     	str	x6, [sp, #1288]
    12a4: 5400c140     	b.eq	0x2acc <_mech_compact_closed_v2+0x18cc>
    12a8: f94000a1     	ldr	x1, [x5]
    12ac: f9028be5     	str	x5, [sp, #1296]
    12b0: 52928025     	mov	w5, #37889
    12b4: 72a00025     	movk	w5, #1, lsl #16
    12b8: f90273e5     	str	x5, [sp, #1248]
    12bc: f100009f     	cmp	x4, #0
    12c0: 5400c1c0     	b.eq	0x2af8 <_mech_compact_closed_v2+0x18f8>
    12c4: f9400005     	ldr	x5, [x0]
    12c8: d2800006     	mov	x6, #0
    12cc: 9e6700c0     	fmov	d0, x6
    12d0: 9e670021     	fmov	d1, x1
    12d4: 1e613801     	fsub	d1, d0, d1
    12d8: 3d8137e0     	str	q0, [sp, #1232]
    12dc: 4e083c33     	mov.d	x19, v1[0]
    12e0: eb1300bf     	cmp	x5, x19
    12e4: 54000101     	b.ne	0x1304 <_mech_compact_closed_v2+0x104>
    12e8: aa1a03e1     	mov	x1, x26
    12ec: f90223e0     	str	x0, [sp, #1088]
    12f0: f90227e4     	str	x4, [sp, #1096]
    12f4: f9022be3     	str	x3, [sp, #1104]
    12f8: f9022fe2     	str	x2, [sp, #1112]
    12fc: f90233e7     	str	x7, [sp, #1120]
    1300: 14000027     	b	0x139c <_mech_compact_closed_v2+0x19c>
    1304: b400015a     	cbz	x26, 0x132c <_mech_compact_closed_v2+0x12c>
    1308: f9400341     	ldr	x1, [x26]
    130c: f100043f     	cmp	x1, #1
    1310: 540000e1     	b.ne	0x132c <_mech_compact_closed_v2+0x12c>
    1314: aa1a03e1     	mov	x1, x26
    1318: f90227e4     	str	x4, [sp, #1096]
    131c: f9022be3     	str	x3, [sp, #1104]
    1320: f9022fe2     	str	x2, [sp, #1112]
    1324: f90233e7     	str	x7, [sp, #1120]
    1328: 1400001b     	b	0x1394 <_mech_compact_closed_v2+0x194>
    132c: 910003e1     	mov	x1, sp
    1330: f80003e0     	stur	x0, [sp]
    1334: f80083e4     	stur	x4, [sp, #8]
    1338: f80103e3     	stur	x3, [sp, #16]
    133c: f80183e2     	stur	x2, [sp, #24]
    1340: f80203e7     	stur	x7, [sp, #32]
    1344: f80283fa     	stur	x26, [sp, #40]
    1348: d2800022     	mov	x2, #1
    134c: d2800105     	mov	x5, #8
    1350: 9100c3e6     	add	x6, sp, #48
    1354: 90000007     	adrp	x7, 0x1000 <_mech_compact_closed_v2+0x154>
    1358: f94000e7     	ldr	x7, [x7]
    135c: f941fbe0     	ldr	x0, [sp, #1008]
    1360: aa0503e4     	mov	x4, x5
    1364: d63f00e0     	blr	x7
    1368: b500bca0     	cbnz	x0, 0x2afc <_mech_compact_closed_v2+0x18fc>
    136c: f84303e0     	ldur	x0, [sp, #48]
    1370: f84383e4     	ldur	x4, [sp, #56]
    1374: f90227e4     	str	x4, [sp, #1096]
    1378: f84403e3     	ldur	x3, [sp, #64]
    137c: f9022be3     	str	x3, [sp, #1104]
    1380: f84483e2     	ldur	x2, [sp, #72]
    1384: f9022fe2     	str	x2, [sp, #1112]
    1388: f84503e7     	ldur	x7, [sp, #80]
    138c: f90233e7     	str	x7, [sp, #1120]
    1390: f84583e1     	ldur	x1, [sp, #88]
    1394: f9000013     	str	x19, [x0]
    1398: f90223e0     	str	x0, [sp, #1088]
    139c: d280000b     	mov	x11, #0
    13a0: eb01035f     	cmp	x26, x1
    13a4: 9a81016c     	csel	x12, x11, x1, eq
    13a8: b400008c     	cbz	x12, 0x13b8 <_mech_compact_closed_v2+0x1b8>
    13ac: f940018e     	ldr	x14, [x12]
    13b0: 910005ce     	add	x14, x14, #1
    13b4: f900018e     	str	x14, [x12]
    13b8: d2800000     	mov	x0, #0
    13bc: eb01035f     	cmp	x26, x1
    13c0: f90237e1     	str	x1, [sp, #1128]
    13c4: 9a9a0001     	csel	x1, x0, x26, eq
    13c8: b4000141     	cbz	x1, 0x13f0 <_mech_compact_closed_v2+0x1f0>
    13cc: f9400020     	ldr	x0, [x1]
    13d0: d1000400     	sub	x0, x0, #1
    13d4: f9000020     	str	x0, [x1]
    13d8: b50000c0     	cbnz	x0, 0x13f0 <_mech_compact_closed_v2+0x1f0>
    13dc: 90000002     	adrp	x2, 0x1000 <_mech_compact_closed_v2+0x1dc>
    13e0: f9400042     	ldr	x2, [x2]
    13e4: f941fbe0     	ldr	x0, [sp, #1008]
    13e8: d63f0040     	blr	x2
    13ec: b500b880     	cbnz	x0, 0x2afc <_mech_compact_closed_v2+0x18fc>
    13f0: f94287f6     	ldr	x22, [sp, #1288]
    13f4: f10002df     	cmp	x22, #0
    13f8: 5400b940     	b.eq	0x2b20 <_mech_compact_closed_v2+0x1920>
    13fc: f9428bfc     	ldr	x28, [sp, #1296]
    1400: f9400380     	ldr	x0, [x28]
    1404: 9e670001     	fmov	d1, x0
    1408: 3dc137e0     	ldr	q0, [sp, #1232]
    140c: 1e613801     	fsub	d1, d0, d1
    1410: 4e083c3a     	mov.d	x26, v1[0]
    1414: f90203fa     	str	x26, [sp, #1024]
    1418: d2e7fe17     	mov	x23, #4607182418800017408
    141c: f90207f7     	str	x23, [sp, #1032]
    1420: d2800044     	mov	x4, #2
    1424: f90213e4     	str	x4, [sp, #1056]
    1428: d2800001     	mov	x1, #0
    142c: f90217e1     	str	x1, [sp, #1064]
    1430: d2800020     	mov	x0, #1
    1434: f90263e0     	str	x0, [sp, #1216]
    1438: d37df2da     	lsl	x26, x22, #3
    143c: f9025ffa     	str	x26, [sp, #1208]
    1440: 92fe0000     	mov	x0, #1152921504606846975
    1444: eb0002df     	cmp	x22, x0
    1448: 9a9f87fa     	cset	x26, ls
    144c: f9025bfa     	str	x26, [sp, #1200]
    1450: f10002df     	cmp	x22, #0
    1454: 9a9f17fa     	cset	x26, eq
    1458: f90257fa     	str	x26, [sp, #1192]
    145c: 910283fa     	add	x26, sp, #160
    1460: f90253fa     	str	x26, [sp, #1184]
    1464: 910463fa     	add	x26, sp, #280
    1468: f9024ffa     	str	x26, [sp, #1176]
    146c: f94217e0     	ldr	x0, [sp, #1064]
    1470: f9020fe0     	str	x0, [sp, #1048]
    1474: f94237e1     	ldr	x1, [sp, #1128]
    1478: b40006e1     	cbz	x1, 0x1554 <_mech_compact_closed_v2+0x354>
    147c: f9400020     	ldr	x0, [x1]
    1480: f100041f     	cmp	x0, #1
    1484: 54000681     	b.ne	0x1554 <_mech_compact_closed_v2+0x354>
    1488: d2802802     	mov	x2, #320
    148c: f94223e0     	ldr	x0, [sp, #1088]
    1490: ab020002     	adds	x2, x0, x2
    1494: 9a9f37e5     	cset	x5, hs
    1498: f9428be3     	ldr	x3, [sp, #1296]
    149c: f9425fe4     	ldr	x4, [sp, #1208]
    14a0: ab040063     	adds	x3, x3, x4
    14a4: 9a9f37e4     	cset	x4, hs
    14a8: f94227e6     	ldr	x6, [sp, #1096]
    14ac: f9422beb     	ldr	x11, [sp, #1104]
    14b0: eb0b00df     	cmp	x6, x11
    14b4: 9a9f87e7     	cset	x7, ls
    14b8: f100a0df     	cmp	x6, #40
    14bc: 9a9f17e6     	cset	x6, eq
    14c0: 0a0600e6     	and	w6, w7, w6
    14c4: f9422fe7     	ldr	x7, [sp, #1112]
    14c8: f100a0ff     	cmp	x7, #40
    14cc: 9a9f17e7     	cset	x7, eq
    14d0: 0a0700c6     	and	w6, w6, w7
    14d4: f94233e7     	ldr	x7, [sp, #1120]
    14d8: f10004ff     	cmp	x7, #1
    14dc: 9a9f17e7     	cset	x7, eq
    14e0: 0a0700c6     	and	w6, w6, w7
    14e4: f100001f     	cmp	x0, #0
    14e8: 9a9f07e7     	cset	x7, ne
    14ec: 0a0700c6     	and	w6, w6, w7
    14f0: 92400807     	and	x7, x0, #0x7
    14f4: f10000ff     	cmp	x7, #0
    14f8: 9a9f17e7     	cset	x7, eq
    14fc: 0a0700c6     	and	w6, w6, w7
    1500: 53001ca5     	uxtb	w5, w5
    1504: 710000bf     	cmp	w5, #0
    1508: 9a9f17e5     	cset	x5, eq
    150c: 0a0500c5     	and	w5, w6, w5
    1510: f9425be6     	ldr	x6, [sp, #1200]
    1514: 0a0600a5     	and	w5, w5, w6
    1518: 53001c84     	uxtb	w4, w4
    151c: 7100009f     	cmp	w4, #0
    1520: 9a9f17e4     	cset	x4, eq
    1524: 0a0400a4     	and	w4, w5, w4
    1528: f9428be5     	ldr	x5, [sp, #1296]
    152c: eb05005f     	cmp	x2, x5
    1530: 9a9f87e2     	cset	x2, ls
    1534: eb00007f     	cmp	x3, x0
    1538: 9a9f87e3     	cset	x3, ls
    153c: 2a030042     	orr	w2, w2, w3
    1540: f94257e0     	ldr	x0, [sp, #1192]
    1544: 2a020002     	orr	w2, w0, w2
    1548: 0a020082     	and	w2, w4, w2
    154c: 53001c42     	uxtb	w2, w2
    1550: b50007e2     	cbnz	x2, 0x164c <_mech_compact_closed_v2+0x44c>
    1554: b4000081     	cbz	x1, 0x1564 <_mech_compact_closed_v2+0x364>
    1558: f940002e     	ldr	x14, [x1]
    155c: 910005ce     	add	x14, x14, #1
    1560: f900002e     	str	x14, [x1]
    1564: f9428fe0     	ldr	x0, [sp, #1304]
    1568: f94213e4     	ldr	x4, [sp, #1056]
    156c: eb00009f     	cmp	x4, x0
    1570: 540003e9     	b.ls	0x15ec <_mech_compact_closed_v2+0x3ec>
    1574: b5000061     	cbnz	x1, 0x1580 <_mech_compact_closed_v2+0x380>
    1578: f90237e1     	str	x1, [sp, #1128]
    157c: 1400000b     	b	0x15a8 <_mech_compact_closed_v2+0x3a8>
    1580: f9400020     	ldr	x0, [x1]
    1584: d1000400     	sub	x0, x0, #1
    1588: f9000020     	str	x0, [x1]
    158c: f90237e1     	str	x1, [sp, #1128]
    1590: b50000c0     	cbnz	x0, 0x15a8 <_mech_compact_closed_v2+0x3a8>
    1594: 90000002     	adrp	x2, 0x1000 <_mech_compact_closed_v2+0x394>
    1598: f9400042     	ldr	x2, [x2]
    159c: f941fbe0     	ldr	x0, [sp, #1008]
    15a0: d63f0040     	blr	x2
    15a4: b500ae60     	cbnz	x0, 0x2b70 <_mech_compact_closed_v2+0x1970>
    15a8: f94277e1     	ldr	x1, [sp, #1256]
    15ac: b5000061     	cbnz	x1, 0x15b8 <_mech_compact_closed_v2+0x3b8>
    15b0: f94237e1     	ldr	x1, [sp, #1128]
    15b4: 14000066     	b	0x174c <_mech_compact_closed_v2+0x54c>
    15b8: f9400020     	ldr	x0, [x1]
    15bc: d1000400     	sub	x0, x0, #1
    15c0: f9000020     	str	x0, [x1]
    15c4: b4000060     	cbz	x0, 0x15d0 <_mech_compact_closed_v2+0x3d0>
    15c8: f94237e1     	ldr	x1, [sp, #1128]
    15cc: 14000060     	b	0x174c <_mech_compact_closed_v2+0x54c>
    15d0: 90000002     	adrp	x2, 0x1000 <_mech_compact_closed_v2+0x3d0>
    15d4: f9400042     	ldr	x2, [x2]
    15d8: f941fbe0     	ldr	x0, [sp, #1008]
    15dc: d63f0040     	blr	x2
    15e0: b500ab60     	cbnz	x0, 0x2b4c <_mech_compact_closed_v2+0x194c>
    15e4: f94237e1     	ldr	x1, [sp, #1128]
    15e8: 14000059     	b	0x174c <_mech_compact_closed_v2+0x54c>
    15ec: f90237e1     	str	x1, [sp, #1128]
    15f0: b4000141     	cbz	x1, 0x1618 <_mech_compact_closed_v2+0x418>
    15f4: f9400025     	ldr	x5, [x1]
    15f8: d10004a5     	sub	x5, x5, #1
    15fc: f9000025     	str	x5, [x1]
    1600: b50000c5     	cbnz	x5, 0x1618 <_mech_compact_closed_v2+0x418>
    1604: 90000008     	adrp	x8, 0x1000 <_mech_compact_closed_v2+0x404>
    1608: f9400108     	ldr	x8, [x8]
    160c: f941fbe0     	ldr	x0, [sp, #1008]
    1610: d63f0100     	blr	x8
    1614: b500aae0     	cbnz	x0, 0x2b70 <_mech_compact_closed_v2+0x1970>
    1618: d2e7fe00     	mov	x0, #4607182418800017408
    161c: 9e670011     	fmov	d17, x0
    1620: f94203e1     	ldr	x1, [sp, #1024]
    1624: 9e670032     	fmov	d18, x1
    1628: 1e720a52     	fmul	d18, d18, d18
    162c: 1e723a31     	fsub	d17, d17, d18
    1630: f94207e0     	ldr	x0, [sp, #1032]
    1634: 9e670012     	fmov	d18, x0
    1638: 1e720a31     	fmul	d17, d17, d18
    163c: 4e083e20     	mov.d	x0, v17[0]
    1640: f94217e1     	ldr	x1, [sp, #1064]
    1644: f90207e0     	str	x0, [sp, #1032]
    1648: 140000a0     	b	0x18c8 <_mech_compact_closed_v2+0x6c8>
    164c: f94203e1     	ldr	x1, [sp, #1024]
    1650: f94207e0     	ldr	x0, [sp, #1032]
    1654: f80a03e1     	stur	x1, [sp, #160]
    1658: f80a83e0     	stur	x0, [sp, #168]
    165c: f94213e4     	ldr	x4, [sp, #1056]
    1660: f80b03e4     	stur	x4, [sp, #176]
    1664: f94223e0     	ldr	x0, [sp, #1088]
    1668: f80b83e0     	stur	x0, [sp, #184]
    166c: f94227e0     	ldr	x0, [sp, #1096]
    1670: f80c03e0     	stur	x0, [sp, #192]
    1674: f9422fe0     	ldr	x0, [sp, #1112]
    1678: f80c83e0     	stur	x0, [sp, #200]
    167c: f94233e0     	ldr	x0, [sp, #1120]
    1680: f80d03e0     	stur	x0, [sp, #208]
    1684: f9428be0     	ldr	x0, [sp, #1296]
    1688: f80d83e0     	stur	x0, [sp, #216]
    168c: f94287f6     	ldr	x22, [sp, #1288]
    1690: f80e03f6     	stur	x22, [sp, #224]
    1694: f9427fe0     	ldr	x0, [sp, #1272]
    1698: f80e83e0     	stur	x0, [sp, #232]
    169c: f9427be0     	ldr	x0, [sp, #1264]
    16a0: f80f03e0     	stur	x0, [sp, #240]
    16a4: f94263e0     	ldr	x0, [sp, #1216]
    16a8: f80f83e0     	stur	x0, [sp, #248]
    16ac: f9428fe0     	ldr	x0, [sp, #1304]
    16b0: f90083e0     	str	x0, [sp, #256]
    16b4: f94237e1     	ldr	x1, [sp, #1128]
    16b8: f90087e1     	str	x1, [sp, #264]
    16bc: f9008beb     	str	x11, [sp, #272]
    16c0: f941fbe0     	ldr	x0, [sp, #1008]
    16c4: f94253e1     	ldr	x1, [sp, #1184]
    16c8: f9424fe2     	ldr	x2, [sp, #1176]
    16cc: 94000000     	bl	0x16cc <_mech_compact_closed_v2+0x4cc>
    16d0: 52926082     	mov	w2, #37636
    16d4: 72a00022     	movk	w2, #1, lsl #16
    16d8: eb02001f     	cmp	x0, x2
    16dc: 54000900     	b.eq	0x17fc <_mech_compact_closed_v2+0x5fc>
    16e0: b500a6e0     	cbnz	x0, 0x2bbc <_mech_compact_closed_v2+0x19bc>
    16e4: f94237e1     	ldr	x1, [sp, #1128]
    16e8: f9400020     	ldr	x0, [x1]
    16ec: 91000400     	add	x0, x0, #1
    16f0: f9000020     	str	x0, [x1]
    16f4: f94277e1     	ldr	x1, [sp, #1256]
    16f8: b4000141     	cbz	x1, 0x1720 <_mech_compact_closed_v2+0x520>
    16fc: f9400020     	ldr	x0, [x1]
    1700: d1000400     	sub	x0, x0, #1
    1704: f9000020     	str	x0, [x1]
    1708: b50000c0     	cbnz	x0, 0x1720 <_mech_compact_closed_v2+0x520>
    170c: 90000002     	adrp	x2, 0x1000 <_mech_compact_closed_v2+0x50c>
    1710: f9400042     	ldr	x2, [x2]
    1714: f941fbe0     	ldr	x0, [sp, #1008]
    1718: d63f0040     	blr	x2
    171c: b500a6a0     	cbnz	x0, 0x2bf0 <_mech_compact_closed_v2+0x19f0>
    1720: f94237e1     	ldr	x1, [sp, #1128]
    1724: f9400020     	ldr	x0, [x1]
    1728: d1000400     	sub	x0, x0, #1
    172c: f9000020     	str	x0, [x1]
    1730: b50000c0     	cbnz	x0, 0x1748 <_mech_compact_closed_v2+0x548>
    1734: 90000002     	adrp	x2, 0x1000 <_mech_compact_closed_v2+0x534>
    1738: f9400042     	ldr	x2, [x2]
    173c: f941fbe0     	ldr	x0, [sp, #1008]
    1740: d63f0040     	blr	x2
    1744: b500a560     	cbnz	x0, 0x2bf0 <_mech_compact_closed_v2+0x19f0>
    1748: f94237e1     	ldr	x1, [sp, #1128]
    174c: b5000081     	cbnz	x1, 0x175c <_mech_compact_closed_v2+0x55c>
    1750: f94223e0     	ldr	x0, [sp, #1088]
    1754: f941fff4     	ldr	x20, [sp, #1016]
    1758: 14000013     	b	0x17a4 <_mech_compact_closed_v2+0x5a4>
    175c: f94237e1     	ldr	x1, [sp, #1128]
    1760: f9400020     	ldr	x0, [x1]
    1764: 91000401     	add	x1, x0, #1
    1768: f94237e2     	ldr	x2, [sp, #1128]
    176c: f9000041     	str	x1, [x2]
    1770: f94237e1     	ldr	x1, [sp, #1128]
    1774: f9000020     	str	x0, [x1]
    1778: b4000080     	cbz	x0, 0x1788 <_mech_compact_closed_v2+0x588>
    177c: f94223e0     	ldr	x0, [sp, #1088]
    1780: f941fff4     	ldr	x20, [sp, #1016]
    1784: 14000008     	b	0x17a4 <_mech_compact_closed_v2+0x5a4>
    1788: 90000003     	adrp	x3, 0x1000 <_mech_compact_closed_v2+0x588>
    178c: f9400063     	ldr	x3, [x3]
    1790: f941fbe0     	ldr	x0, [sp, #1008]
    1794: d63f0060     	blr	x3
    1798: b500a000     	cbnz	x0, 0x2b98 <_mech_compact_closed_v2+0x1998>
    179c: f94223e0     	ldr	x0, [sp, #1088]
    17a0: f941fff4     	ldr	x20, [sp, #1016]
    17a4: f9000280     	str	x0, [x20]
    17a8: f94227e0     	ldr	x0, [sp, #1096]
    17ac: f901fff4     	str	x20, [sp, #1016]
    17b0: f9000680     	str	x0, [x20, #8]
    17b4: f9422beb     	ldr	x11, [sp, #1104]
    17b8: f9000a8b     	str	x11, [x20, #16]
    17bc: f9422fe0     	ldr	x0, [sp, #1112]
    17c0: f9000e80     	str	x0, [x20, #24]
    17c4: f94233e0     	ldr	x0, [sp, #1120]
    17c8: f9001280     	str	x0, [x20, #32]
    17cc: f94237e1     	ldr	x1, [sp, #1128]
    17d0: f9001681     	str	x1, [x20, #40]
    17d4: d2800001     	mov	x1, #0
    17d8: aa0103e0     	mov	x0, x1
    17dc: 911483ff     	add	sp, sp, #1312
    17e0: a8c153f3     	ldp	x19, x20, [sp], #16
    17e4: a8c15bf5     	ldp	x21, x22, [sp], #16
    17e8: a8c163f7     	ldp	x23, x24, [sp], #16
    17ec: a8c16bf9     	ldp	x25, x26, [sp], #16
    17f0: a8c173fb     	ldp	x27, x28, [sp], #16
    17f4: a8c17bfd     	ldp	x29, x30, [sp], #16
    17f8: d65f0fff     	retab
    17fc: f100803f     	cmp	x1, #32
    1800: 54000400     	b.eq	0x1880 <_mech_compact_closed_v2+0x680>
    1804: f100d43f     	cmp	x1, #53
    1808: 54000120     	b.eq	0x182c <_mech_compact_closed_v2+0x62c>
    180c: 911483ff     	add	sp, sp, #1312
    1810: a8c153f3     	ldp	x19, x20, [sp], #16
    1814: a8c15bf5     	ldp	x21, x22, [sp], #16
    1818: a8c163f7     	ldp	x23, x24, [sp], #16
    181c: a8c16bf9     	ldp	x25, x26, [sp], #16
    1820: a8c173fb     	ldp	x27, x28, [sp], #16
    1824: a8c17bfd     	ldp	x29, x30, [sp], #16
    1828: d65f0fff     	retab
    182c: f94093e4     	ldr	x4, [sp, #288]
    1830: f90213e4     	str	x4, [sp, #1056]
    1834: f94097e0     	ldr	x0, [sp, #296]
    1838: f90207e0     	str	x0, [sp, #1032]
    183c: f9409be1     	ldr	x1, [sp, #304]
    1840: f90203e1     	str	x1, [sp, #1024]
    1844: f94237e1     	ldr	x1, [sp, #1128]
    1848: f9400020     	ldr	x0, [x1]
    184c: 91000401     	add	x1, x0, #1
    1850: f94237e2     	ldr	x2, [sp, #1128]
    1854: f9000041     	str	x1, [x2]
    1858: f94237e1     	ldr	x1, [sp, #1128]
    185c: f9000020     	str	x0, [x1]
    1860: b50000c0     	cbnz	x0, 0x1878 <_mech_compact_closed_v2+0x678>
    1864: 90000002     	adrp	x2, 0x1000 <_mech_compact_closed_v2+0x664>
    1868: f9400042     	ldr	x2, [x2]
    186c: f941fbe0     	ldr	x0, [sp, #1008]
    1870: d63f0040     	blr	x2
    1874: b5009be0     	cbnz	x0, 0x2bf0 <_mech_compact_closed_v2+0x19f0>
    1878: f9420fe0     	ldr	x0, [sp, #1048]
    187c: 14000314     	b	0x24cc <_mech_compact_closed_v2+0x12cc>
    1880: f94093e4     	ldr	x4, [sp, #288]
    1884: f90213e4     	str	x4, [sp, #1056]
    1888: f94097e0     	ldr	x0, [sp, #296]
    188c: f90207e0     	str	x0, [sp, #1032]
    1890: f94237e1     	ldr	x1, [sp, #1128]
    1894: f9400020     	ldr	x0, [x1]
    1898: 91000401     	add	x1, x0, #1
    189c: f94237e2     	ldr	x2, [sp, #1128]
    18a0: f9000041     	str	x1, [x2]
    18a4: f94237e1     	ldr	x1, [sp, #1128]
    18a8: f9000020     	str	x0, [x1]
    18ac: b50000c0     	cbnz	x0, 0x18c4 <_mech_compact_closed_v2+0x6c4>
    18b0: 90000002     	adrp	x2, 0x1000 <_mech_compact_closed_v2+0x6b0>
    18b4: f9400042     	ldr	x2, [x2]
    18b8: f941fbe0     	ldr	x0, [sp, #1008]
    18bc: d63f0040     	blr	x2
    18c0: b5009980     	cbnz	x0, 0x2bf0 <_mech_compact_closed_v2+0x19f0>
    18c4: f94217e1     	ldr	x1, [sp, #1064]
    18c8: b4000141     	cbz	x1, 0x18f0 <_mech_compact_closed_v2+0x6f0>
    18cc: f9400020     	ldr	x0, [x1]
    18d0: d1000400     	sub	x0, x0, #1
    18d4: f9000020     	str	x0, [x1]
    18d8: b50000c0     	cbnz	x0, 0x18f0 <_mech_compact_closed_v2+0x6f0>
    18dc: 90000002     	adrp	x2, 0x1000 <_mech_compact_closed_v2+0x6dc>
    18e0: f9400042     	ldr	x2, [x2]
    18e4: f941fbe0     	ldr	x0, [sp, #1008]
    18e8: d63f0040     	blr	x2
    18ec: b5009940     	cbnz	x0, 0x2c14 <_mech_compact_closed_v2+0x1a14>
    18f0: 52928060     	mov	w0, #37891
    18f4: 72a00020     	movk	w0, #1, lsl #16
    18f8: f94213e4     	ldr	x4, [sp, #1056]
    18fc: f100009f     	cmp	x4, #0
    1900: 540099c0     	b.eq	0x2c38 <_mech_compact_closed_v2+0x1a38>
    1904: 52928060     	mov	w0, #37891
    1908: 72a00020     	movk	w0, #1, lsl #16
    190c: f100049f     	cmp	x4, #1
    1910: 54009940     	b.eq	0x2c38 <_mech_compact_closed_v2+0x1a38>
    1914: d1000481     	sub	x1, x4, #1
    1918: 52928060     	mov	w0, #37891
    191c: 72a00020     	movk	w0, #1, lsl #16
    1920: 92800042     	mov	x2, #-3
    1924: f2e03fe2     	movk	x2, #511, lsl #48
    1928: eb02003f     	cmp	x1, x2
    192c: 54009868     	b.hi	0x2c38 <_mech_compact_closed_v2+0x1a38>
    1930: d280001a     	mov	x26, #0
    1934: f9020bfa     	str	x26, [sp, #1040]
    1938: d2800103     	mov	x3, #8
    193c: 92800005     	mov	x5, #-1
    1940: f94263e0     	ldr	x0, [sp, #1216]
    1944: cb0003e6     	neg	x6, x0
    1948: d37df0db     	lsl	x27, x6, #3
    194c: f9021bfb     	str	x27, [sp, #1072]
    1950: cb0503e5     	neg	x5, x5
    1954: d37df0bb     	lsl	x27, x5, #3
    1958: f9024bfb     	str	x27, [sp, #1168]
    195c: f9420be1     	ldr	x1, [sp, #1040]
    1960: f9420be8     	ldr	x8, [sp, #1040]
    1964: f9420bea     	ldr	x10, [sp, #1040]
    1968: f9420bf3     	ldr	x19, [sp, #1040]
    196c: f9420bf4     	ldr	x20, [sp, #1040]
    1970: f9420bf5     	ldr	x21, [sp, #1040]
    1974: f94263fc     	ldr	x28, [sp, #1216]
    1978: f100015f     	cmp	x10, #0
    197c: 9a9f17e7     	cset	x7, eq
    1980: f100027f     	cmp	x19, #0
    1984: 9a9f17f6     	cset	x22, eq
    1988: 0a1600eb     	and	w11, w7, w22
    198c: f100011f     	cmp	x8, #0
    1990: aa0803f7     	mov	x23, x8
    1994: 9a9f17e9     	cset	x9, eq
    1998: 0a09016b     	and	w11, w11, w9
    199c: f100003f     	cmp	x1, #0
    19a0: 9a9f17ec     	cset	x12, eq
    19a4: 0a0c016b     	and	w11, w11, w12
    19a8: 53001d6b     	uxtb	w11, w11
    19ac: b500008b     	cbnz	x11, 0x19bc <_mech_compact_closed_v2+0x7bc>
    19b0: f94213e4     	ldr	x4, [sp, #1056]
    19b4: aa0303fa     	mov	x26, x3
    19b8: 14000165     	b	0x1f4c <_mech_compact_closed_v2+0xd4c>
    19bc: f94283e0     	ldr	x0, [sp, #1280]
    19c0: f94287e2     	ldr	x2, [sp, #1288]
    19c4: eb00005f     	cmp	x2, x0
    19c8: 54000089     	b.ls	0x19d8 <_mech_compact_closed_v2+0x7d8>
    19cc: f94213e4     	ldr	x4, [sp, #1056]
    19d0: aa0303fa     	mov	x26, x3
    19d4: 1400015e     	b	0x1f4c <_mech_compact_closed_v2+0xd4c>
    19d8: f94227e0     	ldr	x0, [sp, #1096]
    19dc: f9422beb     	ldr	x11, [sp, #1104]
    19e0: eb0b001f     	cmp	x0, x11
    19e4: 54000089     	b.ls	0x19f4 <_mech_compact_closed_v2+0x7f4>
    19e8: f94213e4     	ldr	x4, [sp, #1056]
    19ec: aa0303fa     	mov	x26, x3
    19f0: 14000157     	b	0x1f4c <_mech_compact_closed_v2+0xd4c>
    19f4: d2800000     	mov	x0, #0
    19f8: f901f3e0     	str	x0, [sp, #992]
    19fc: f94263e2     	ldr	x2, [sp, #1216]
    1a00: f901f7e2     	str	x2, [sp, #1000]
    1a04: f900bbe0     	str	x0, [sp, #368]
    1a08: f900bfe0     	str	x0, [sp, #376]
    1a0c: f900c3e0     	str	x0, [sp, #384]
    1a10: f900c7e0     	str	x0, [sp, #392]
    1a14: f900d3e0     	str	x0, [sp, #416]
    1a18: f900d7e0     	str	x0, [sp, #424]
    1a1c: f900ebe0     	str	x0, [sp, #464]
    1a20: f94213e4     	ldr	x4, [sp, #1056]
    1a24: d1000480     	sub	x0, x4, #1
    1a28: f900cbe0     	str	x0, [sp, #400]
    1a2c: f900cfe0     	str	x0, [sp, #408]
    1a30: f94263e0     	ldr	x0, [sp, #1216]
    1a34: f900e3e0     	str	x0, [sp, #448]
    1a38: f900e7e0     	str	x0, [sp, #456]
    1a3c: f900efe0     	str	x0, [sp, #472]
    1a40: f900dbe3     	str	x3, [sp, #432]
    1a44: f900dfe3     	str	x3, [sp, #440]
    1a48: f9428be0     	ldr	x0, [sp, #1296]
    1a4c: aa0303fa     	mov	x26, x3
    1a50: f900f3e0     	str	x0, [sp, #480]
    1a54: f94287e0     	ldr	x0, [sp, #1288]
    1a58: f900f7e0     	str	x0, [sp, #488]
    1a5c: f9427fe0     	ldr	x0, [sp, #1272]
    1a60: f900fbe0     	str	x0, [sp, #496]
    1a64: f9427be0     	ldr	x0, [sp, #1264]
    1a68: f900ffe0     	str	x0, [sp, #504]
    1a6c: f94223e0     	ldr	x0, [sp, #1088]
    1a70: f90103e0     	str	x0, [sp, #512]
    1a74: f94227e0     	ldr	x0, [sp, #1096]
    1a78: f90107e0     	str	x0, [sp, #520]
    1a7c: f9422fe0     	ldr	x0, [sp, #1112]
    1a80: f9010be0     	str	x0, [sp, #528]
    1a84: f94233e0     	ldr	x0, [sp, #1120]
    1a88: f9010fe0     	str	x0, [sp, #536]
    1a8c: f940cbe0     	ldr	x0, [sp, #400]
    1a90: f940cfe4     	ldr	x4, [sp, #408]
    1a94: 9b027c82     	mul	x2, x4, x2
    1a98: f94263e3     	ldr	x3, [sp, #1216]
    1a9c: 9bc37c83     	umulh	x3, x4, x3
    1aa0: f100007f     	cmp	x3, #0
    1aa4: 9a9f07e3     	cset	x3, ne
    1aa8: 53001c63     	uxtb	w3, w3
    1aac: 7100007f     	cmp	w3, #0
    1ab0: 54000060     	b.eq	0x1abc <_mech_compact_closed_v2+0x8bc>
    1ab4: f94213e4     	ldr	x4, [sp, #1056]
    1ab8: 14000125     	b	0x1f4c <_mech_compact_closed_v2+0xd4c>
    1abc: eb00005f     	cmp	x2, x0
    1ac0: 54000060     	b.eq	0x1acc <_mech_compact_closed_v2+0x8cc>
    1ac4: f94213e4     	ldr	x4, [sp, #1056]
    1ac8: 14000121     	b	0x1f4c <_mech_compact_closed_v2+0xd4c>
    1acc: f940bbe3     	ldr	x3, [sp, #368]
    1ad0: f940c3e2     	ldr	x2, [sp, #384]
    1ad4: f940dbe5     	ldr	x5, [sp, #432]
    1ad8: f10020bf     	cmp	x5, #8
    1adc: 54000060     	b.eq	0x1ae8 <_mech_compact_closed_v2+0x8e8>
    1ae0: f94213e4     	ldr	x4, [sp, #1056]
    1ae4: 1400011a     	b	0x1f4c <_mech_compact_closed_v2+0xd4c>
    1ae8: f940dfe5     	ldr	x5, [sp, #440]
    1aec: f10020bf     	cmp	x5, #8
    1af0: 54000060     	b.eq	0x1afc <_mech_compact_closed_v2+0x8fc>
    1af4: f94213e4     	ldr	x4, [sp, #1056]
    1af8: 14000115     	b	0x1f4c <_mech_compact_closed_v2+0xd4c>
    1afc: f940e3e5     	ldr	x5, [sp, #448]
    1b00: f940e7e7     	ldr	x7, [sp, #456]
    1b04: f940ebe6     	ldr	x6, [sp, #464]
    1b08: eb0700bf     	cmp	x5, x7
    1b0c: 54000060     	b.eq	0x1b18 <_mech_compact_closed_v2+0x918>
    1b10: f94213e4     	ldr	x4, [sp, #1056]
    1b14: 1400010e     	b	0x1f4c <_mech_compact_closed_v2+0xd4c>
    1b18: f10000bf     	cmp	x5, #0
    1b1c: 54000061     	b.ne	0x1b28 <_mech_compact_closed_v2+0x928>
    1b20: f94213e4     	ldr	x4, [sp, #1056]
    1b24: 1400010a     	b	0x1f4c <_mech_compact_closed_v2+0xd4c>
    1b28: f10000df     	cmp	x6, #0
    1b2c: 54000060     	b.eq	0x1b38 <_mech_compact_closed_v2+0x938>
    1b30: f94213e4     	ldr	x4, [sp, #1056]
    1b34: 14000106     	b	0x1f4c <_mech_compact_closed_v2+0xd4c>
    1b38: f940d3e6     	ldr	x6, [sp, #416]
    1b3c: f10000df     	cmp	x6, #0
    1b40: 9a9f17e5     	cset	x5, eq
    1b44: f10000df     	cmp	x6, #0
    1b48: 54000060     	b.eq	0x1b54 <_mech_compact_closed_v2+0x954>
    1b4c: f94213e4     	ldr	x4, [sp, #1056]
    1b50: 140000ff     	b	0x1f4c <_mech_compact_closed_v2+0xd4c>
    1b54: f940d7e7     	ldr	x7, [sp, #424]
    1b58: f10000ff     	cmp	x7, #0
    1b5c: 54000060     	b.eq	0x1b68 <_mech_compact_closed_v2+0x968>
    1b60: f94213e4     	ldr	x4, [sp, #1056]
    1b64: 140000fa     	b	0x1f4c <_mech_compact_closed_v2+0xd4c>
    1b68: f940bfe8     	ldr	x8, [sp, #376]
    1b6c: f100011f     	cmp	x8, #0
    1b70: 54000060     	b.eq	0x1b7c <_mech_compact_closed_v2+0x97c>
    1b74: f94213e4     	ldr	x4, [sp, #1056]
    1b78: 140000f5     	b	0x1f4c <_mech_compact_closed_v2+0xd4c>
    1b7c: f100007f     	cmp	x3, #0
    1b80: 54000060     	b.eq	0x1b8c <_mech_compact_closed_v2+0x98c>
    1b84: f94213e4     	ldr	x4, [sp, #1056]
    1b88: 140000f1     	b	0x1f4c <_mech_compact_closed_v2+0xd4c>
    1b8c: f940c7e3     	ldr	x3, [sp, #392]
    1b90: d37df0cf     	lsl	x15, x6, #3
    1b94: eb0301ff     	cmp	x15, x3
    1b98: 54000060     	b.eq	0x1ba4 <_mech_compact_closed_v2+0x9a4>
    1b9c: f94213e4     	ldr	x4, [sp, #1056]
    1ba0: 140000eb     	b	0x1f4c <_mech_compact_closed_v2+0xd4c>
    1ba4: f100005f     	cmp	x2, #0
    1ba8: 9a9f07e3     	cset	x3, ne
    1bac: 2a0300a3     	orr	w3, w5, w3
    1bb0: 53001c63     	uxtb	w3, w3
    1bb4: b5000063     	cbnz	x3, 0x1bc0 <_mech_compact_closed_v2+0x9c0>
    1bb8: f94213e4     	ldr	x4, [sp, #1056]
    1bbc: 140000e4     	b	0x1f4c <_mech_compact_closed_v2+0xd4c>
    1bc0: ab0f0042     	adds	x2, x2, x15
    1bc4: 9a9f37e2     	cset	x2, hs
    1bc8: 53001c42     	uxtb	w2, w2
    1bcc: 7100005f     	cmp	w2, #0
    1bd0: 54000060     	b.eq	0x1bdc <_mech_compact_closed_v2+0x9dc>
    1bd4: f94213e4     	ldr	x4, [sp, #1056]
    1bd8: 140000dd     	b	0x1f4c <_mech_compact_closed_v2+0xd4c>
    1bdc: f940f3e2     	ldr	x2, [sp, #480]
    1be0: f940f7e6     	ldr	x6, [sp, #488]
    1be4: f940fbe5     	ldr	x5, [sp, #496]
    1be8: f940ffe3     	ldr	x3, [sp, #504]
    1bec: 9b037ca7     	mul	x7, x5, x3
    1bf0: 9bc37ca8     	umulh	x8, x5, x3
    1bf4: f100011f     	cmp	x8, #0
    1bf8: 9a9f07e8     	cset	x8, ne
    1bfc: 53001d08     	uxtb	w8, w8
    1c00: 7100011f     	cmp	w8, #0
    1c04: 54000060     	b.eq	0x1c10 <_mech_compact_closed_v2+0xa10>
    1c08: f94213e4     	ldr	x4, [sp, #1056]
    1c0c: 140000d0     	b	0x1f4c <_mech_compact_closed_v2+0xd4c>
    1c10: eb0600ff     	cmp	x7, x6
    1c14: 54000060     	b.eq	0x1c20 <_mech_compact_closed_v2+0xa20>
    1c18: f94213e4     	ldr	x4, [sp, #1056]
    1c1c: 140000cc     	b	0x1f4c <_mech_compact_closed_v2+0xd4c>
    1c20: 92fe0007     	mov	x7, #1152921504606846975
    1c24: eb0700df     	cmp	x6, x7
    1c28: 54000069     	b.ls	0x1c34 <_mech_compact_closed_v2+0xa34>
    1c2c: f94213e4     	ldr	x4, [sp, #1056]
    1c30: 140000c7     	b	0x1f4c <_mech_compact_closed_v2+0xd4c>
    1c34: f10000df     	cmp	x6, #0
    1c38: 9a9f17e7     	cset	x7, eq
    1c3c: f100005f     	cmp	x2, #0
    1c40: 9a9f07e8     	cset	x8, ne
    1c44: 2a0800e7     	orr	w7, w7, w8
    1c48: 53001ce7     	uxtb	w7, w7
    1c4c: b5000067     	cbnz	x7, 0x1c58 <_mech_compact_closed_v2+0xa58>
    1c50: f94213e4     	ldr	x4, [sp, #1056]
    1c54: 140000be     	b	0x1f4c <_mech_compact_closed_v2+0xd4c>
    1c58: d37df0c6     	lsl	x6, x6, #3
    1c5c: ab060046     	adds	x6, x2, x6
    1c60: 9a9f37e6     	cset	x6, hs
    1c64: 53001cc6     	uxtb	w6, w6
    1c68: 710000df     	cmp	w6, #0
    1c6c: 54000060     	b.eq	0x1c78 <_mech_compact_closed_v2+0xa78>
    1c70: f94213e4     	ldr	x4, [sp, #1056]
    1c74: 140000b6     	b	0x1f4c <_mech_compact_closed_v2+0xd4c>
    1c78: f100a0bf     	cmp	x5, #40
    1c7c: 54000060     	b.eq	0x1c88 <_mech_compact_closed_v2+0xa88>
    1c80: f94213e4     	ldr	x4, [sp, #1056]
    1c84: 140000b2     	b	0x1f4c <_mech_compact_closed_v2+0xd4c>
    1c88: f100047f     	cmp	x3, #1
    1c8c: 54000060     	b.eq	0x1c98 <_mech_compact_closed_v2+0xa98>
    1c90: f94213e4     	ldr	x4, [sp, #1056]
    1c94: 140000ae     	b	0x1f4c <_mech_compact_closed_v2+0xd4c>
    1c98: f94103e3     	ldr	x3, [sp, #512]
    1c9c: f94107e6     	ldr	x6, [sp, #520]
    1ca0: f9410be5     	ldr	x5, [sp, #528]
    1ca4: f94233e7     	ldr	x7, [sp, #1120]
    1ca8: 9b077ca7     	mul	x7, x5, x7
    1cac: f94233e8     	ldr	x8, [sp, #1120]
    1cb0: 9bc87ca8     	umulh	x8, x5, x8
    1cb4: f100011f     	cmp	x8, #0
    1cb8: 9a9f07e8     	cset	x8, ne
    1cbc: 53001d08     	uxtb	w8, w8
    1cc0: 7100011f     	cmp	w8, #0
    1cc4: 54000060     	b.eq	0x1cd0 <_mech_compact_closed_v2+0xad0>
    1cc8: f94213e4     	ldr	x4, [sp, #1056]
    1ccc: 140000a0     	b	0x1f4c <_mech_compact_closed_v2+0xd4c>
    1cd0: eb0600ff     	cmp	x7, x6
    1cd4: 54000060     	b.eq	0x1ce0 <_mech_compact_closed_v2+0xae0>
    1cd8: f94213e4     	ldr	x4, [sp, #1056]
    1cdc: 1400009c     	b	0x1f4c <_mech_compact_closed_v2+0xd4c>
    1ce0: 92fe0007     	mov	x7, #1152921504606846975
    1ce4: eb0700df     	cmp	x6, x7
    1ce8: 54000069     	b.ls	0x1cf4 <_mech_compact_closed_v2+0xaf4>
    1cec: f94213e4     	ldr	x4, [sp, #1056]
    1cf0: 14000097     	b	0x1f4c <_mech_compact_closed_v2+0xd4c>
    1cf4: f10000df     	cmp	x6, #0
    1cf8: 9a9f17e7     	cset	x7, eq
    1cfc: f100007f     	cmp	x3, #0
    1d00: 9a9f07e8     	cset	x8, ne
    1d04: 2a0800e7     	orr	w7, w7, w8
    1d08: 53001ce7     	uxtb	w7, w7
    1d0c: b5000067     	cbnz	x7, 0x1d18 <_mech_compact_closed_v2+0xb18>
    1d10: f94213e4     	ldr	x4, [sp, #1056]
    1d14: 1400008e     	b	0x1f4c <_mech_compact_closed_v2+0xd4c>
    1d18: d37df0c6     	lsl	x6, x6, #3
    1d1c: ab060066     	adds	x6, x3, x6
    1d20: 9a9f37e6     	cset	x6, hs
    1d24: 53001cc6     	uxtb	w6, w6
    1d28: 710000df     	cmp	w6, #0
    1d2c: 54000060     	b.eq	0x1d38 <_mech_compact_closed_v2+0xb38>
    1d30: f94213e4     	ldr	x4, [sp, #1056]
    1d34: 14000086     	b	0x1f4c <_mech_compact_closed_v2+0xd4c>
    1d38: f100a0bf     	cmp	x5, #40
    1d3c: 54000060     	b.eq	0x1d48 <_mech_compact_closed_v2+0xb48>
    1d40: f94213e4     	ldr	x4, [sp, #1056]
    1d44: 14000082     	b	0x1f4c <_mech_compact_closed_v2+0xd4c>
    1d48: f94233e5     	ldr	x5, [sp, #1120]
    1d4c: f10004bf     	cmp	x5, #1
    1d50: 54000060     	b.eq	0x1d5c <_mech_compact_closed_v2+0xb5c>
    1d54: f94213e4     	ldr	x4, [sp, #1056]
    1d58: 1400007d     	b	0x1f4c <_mech_compact_closed_v2+0xd4c>
    1d5c: f940efe7     	ldr	x7, [sp, #472]
    1d60: d1000488     	sub	x8, x4, #1
    1d64: ab0800e6     	adds	x6, x7, x8
    1d68: 9a9f37eb     	cset	x11, hs
    1d6c: f100009f     	cmp	x4, #0
    1d70: 9a9f17e8     	cset	x8, eq
    1d74: 53001d6b     	uxtb	w11, w11
    1d78: 7100017f     	cmp	w11, #0
    1d7c: 9a9f17eb     	cset	x11, eq
    1d80: 2a0b010b     	orr	w11, w8, w11
    1d84: 53001d6b     	uxtb	w11, w11
    1d88: b500006b     	cbnz	x11, 0x1d94 <_mech_compact_closed_v2+0xb94>
    1d8c: f94213e4     	ldr	x4, [sp, #1056]
    1d90: 1400006f     	b	0x1f4c <_mech_compact_closed_v2+0xd4c>
    1d94: f100001f     	cmp	x0, #0
    1d98: 54000061     	b.ne	0x1da4 <_mech_compact_closed_v2+0xba4>
    1d9c: f90217e1     	str	x1, [sp, #1064]
    1da0: 140001b5     	b	0x2474 <_mech_compact_closed_v2+0x1274>
    1da4: f94213e4     	ldr	x4, [sp, #1056]
    1da8: eb07009f     	cmp	x4, x7
    1dac: 54000a23     	b.lo	0x1ef0 <_mech_compact_closed_v2+0xcf0>
    1db0: cb070084     	sub	x4, x4, x7
    1db4: d1000485     	sub	x5, x4, #1
    1db8: f100a0bf     	cmp	x5, #40
    1dbc: 540009a2     	b.hs	0x1ef0 <_mech_compact_closed_v2+0xcf0>
    1dc0: d1000405     	sub	x5, x0, #1
    1dc4: 8b0500e6     	add	x6, x7, x5
    1dc8: f94213e5     	ldr	x5, [sp, #1056]
    1dcc: eb0600bf     	cmp	x5, x6
    1dd0: 54000903     	b.lo	0x1ef0 <_mech_compact_closed_v2+0xcf0>
    1dd4: cb0600a5     	sub	x5, x5, x6
    1dd8: d10004a8     	sub	x8, x5, #1
    1ddc: f100a11f     	cmp	x8, #40
    1de0: 54000882     	b.hs	0x1ef0 <_mech_compact_closed_v2+0xcf0>
    1de4: d100048b     	sub	x11, x4, #1
    1de8: d29999a8     	mov	x8, #52429
    1dec: f2b99988     	movk	x8, #52428, lsl #16
    1df0: f2d99988     	movk	x8, #52428, lsl #32
    1df4: f2f99988     	movk	x8, #52428, lsl #48
    1df8: 9bc87d6b     	umulh	x11, x11, x8
    1dfc: d345fd6b     	lsr	x11, x11, #5
    1e00: d10004a5     	sub	x5, x5, #1
    1e04: 9bc87ca5     	umulh	x5, x5, x8
    1e08: d345fca5     	lsr	x5, x5, #5
    1e0c: eb05017f     	cmp	x11, x5
    1e10: 9a9f17e5     	cset	x5, eq
    1e14: 320000a5     	orr	w5, w5, #0x1
    1e18: 53001ca5     	uxtb	w5, w5
    1e1c: b40006a5     	cbz	x5, 0x1ef0 <_mech_compact_closed_v2+0xcf0>
    1e20: d2800005     	mov	x5, #0
    1e24: f100041f     	cmp	x0, #1
    1e28: 54000169     	b.ls	0x1e54 <_mech_compact_closed_v2+0xc54>
    1e2c: 910004e5     	add	x5, x7, #1
    1e30: f94213e8     	ldr	x8, [sp, #1056]
    1e34: eb05011f     	cmp	x8, x5
    1e38: 540005c3     	b.lo	0x1ef0 <_mech_compact_closed_v2+0xcf0>
    1e3c: 910004e5     	add	x5, x7, #1
    1e40: cb050105     	sub	x5, x8, x5
    1e44: d10004a5     	sub	x5, x5, #1
    1e48: f100a0bf     	cmp	x5, #40
    1e4c: 54000522     	b.hs	0x1ef0 <_mech_compact_closed_v2+0xcf0>
    1e50: f9421be5     	ldr	x5, [sp, #1072]
    1e54: d10004e8     	sub	x8, x7, #1
    1e58: f100a11f     	cmp	x8, #40
    1e5c: 540004a2     	b.hs	0x1ef0 <_mech_compact_closed_v2+0xcf0>
    1e60: d10004c8     	sub	x8, x6, #1
    1e64: f100a11f     	cmp	x8, #40
    1e68: 54000442     	b.hs	0x1ef0 <_mech_compact_closed_v2+0xcf0>
    1e6c: d10004eb     	sub	x11, x7, #1
    1e70: d29999a8     	mov	x8, #52429
    1e74: f2b99988     	movk	x8, #52428, lsl #16
    1e78: f2d99988     	movk	x8, #52428, lsl #32
    1e7c: f2f99988     	movk	x8, #52428, lsl #48
    1e80: 9bc87d6b     	umulh	x11, x11, x8
    1e84: d345fd6b     	lsr	x11, x11, #5
    1e88: d10004c6     	sub	x6, x6, #1
    1e8c: 9bc87cc6     	umulh	x6, x6, x8
    1e90: d345fcc6     	lsr	x6, x6, #5
    1e94: eb06017f     	cmp	x11, x6
    1e98: 9a9f17e6     	cset	x6, eq
    1e9c: 320000c6     	orr	w6, w6, #0x1
    1ea0: 53001cc6     	uxtb	w6, w6
    1ea4: b4000266     	cbz	x6, 0x1ef0 <_mech_compact_closed_v2+0xcf0>
    1ea8: d2800006     	mov	x6, #0
    1eac: f100041f     	cmp	x0, #1
    1eb0: 54000089     	b.ls	0x1ec0 <_mech_compact_closed_v2+0xcc0>
    1eb4: f100a0ff     	cmp	x7, #40
    1eb8: 540001c2     	b.hs	0x1ef0 <_mech_compact_closed_v2+0xcf0>
    1ebc: f9424be6     	ldr	x6, [sp, #1168]
    1ec0: d280000b     	mov	x11, #0
    1ec4: 0f000410     	movi.2s	v16, #0
    1ec8: eb00017f     	cmp	x11, x0
    1ecc: 54002b63     	b.lo	0x2438 <_mech_compact_closed_v2+0x1238>
    1ed0: 4e083e04     	mov.d	x4, v16[0]
    1ed4: 924c2885     	and	x5, x4, #0x7ff0000000000000
    1ed8: d2effe06     	mov	x6, #9218868437227405312
    1edc: eb0600bf     	cmp	x5, x6
    1ee0: 54000080     	b.eq	0x1ef0 <_mech_compact_closed_v2+0xcf0>
    1ee4: f900d7e4     	str	x4, [sp, #424]
    1ee8: f90217e1     	str	x1, [sp, #1064]
    1eec: 14000162     	b	0x2474 <_mech_compact_closed_v2+0x1274>
    1ef0: d2800004     	mov	x4, #0
    1ef4: 0f00041c     	movi.2s	v28, #0
    1ef8: eb00009f     	cmp	x4, x0
    1efc: 540000c3     	b.lo	0x1f14 <_mech_compact_closed_v2+0xd14>
    1f00: 4e083f84     	mov.d	x4, v28[0]
    1f04: f900d7e4     	str	x4, [sp, #424]
    1f08: f900ebe0     	str	x0, [sp, #464]
    1f0c: f90217e1     	str	x1, [sp, #1064]
    1f10: 1400015a     	b	0x2478 <_mech_compact_closed_v2+0x1278>
    1f14: 8b0400eb     	add	x11, x7, x4
    1f18: f94213e5     	ldr	x5, [sp, #1056]
    1f1c: eb0b00bf     	cmp	x5, x11
    1f20: 54000143     	b.lo	0x1f48 <_mech_compact_closed_v2+0xd48>
    1f24: cb0b00ae     	sub	x14, x5, x11
    1f28: d10005cf     	sub	x15, x14, #1
    1f2c: f100a1ff     	cmp	x15, #40
    1f30: 540000c2     	b.hs	0x1f48 <_mech_compact_closed_v2+0xd48>
    1f34: d10005c5     	sub	x5, x14, #1
    1f38: f8657845     	ldr	x5, [x2, x5, lsl #3]
    1f3c: d1000566     	sub	x6, x11, #1
    1f40: f100a0df     	cmp	x6, #40
    1f44: 54002643     	b.lo	0x240c <_mech_compact_closed_v2+0x120c>
    1f48: f94213e4     	ldr	x4, [sp, #1056]
    1f4c: f94213e4     	ldr	x4, [sp, #1056]
    1f50: d1000480     	sub	x0, x4, #1
    1f54: eb00015f     	cmp	x10, x0
    1f58: 54001283     	b.lo	0x21a8 <_mech_compact_closed_v2+0xfa8>
    1f5c: b5000081     	cbnz	x1, 0x1f6c <_mech_compact_closed_v2+0xd6c>
    1f60: f94263e0     	ldr	x0, [sp, #1216]
    1f64: f90217e1     	str	x1, [sp, #1064]
    1f68: 1400000d     	b	0x1f9c <_mech_compact_closed_v2+0xd9c>
    1f6c: f9400020     	ldr	x0, [x1]
    1f70: 91000402     	add	x2, x0, #1
    1f74: f9000022     	str	x2, [x1]
    1f78: f9000020     	str	x0, [x1]
    1f7c: f90217e1     	str	x1, [sp, #1064]
    1f80: b50000c0     	cbnz	x0, 0x1f98 <_mech_compact_closed_v2+0xd98>
    1f84: 90000002     	adrp	x2, 0x1000 <_mech_compact_closed_v2+0xd84>
    1f88: f9400042     	ldr	x2, [x2]
    1f8c: f941fbe0     	ldr	x0, [sp, #1008]
    1f90: d63f0040     	blr	x2
    1f94: b5006640     	cbnz	x0, 0x2c5c <_mech_compact_closed_v2+0x1a5c>
    1f98: f94263e0     	ldr	x0, [sp, #1216]
    1f9c: f94263e0     	ldr	x0, [sp, #1216]
    1fa0: 9b137c01     	mul	x1, x0, x19
    1fa4: 9bd37c00     	umulh	x0, x0, x19
    1fa8: f100001f     	cmp	x0, #0
    1fac: 9a9f07e2     	cset	x2, ne
    1fb0: 52928060     	mov	w0, #37891
    1fb4: 72a00020     	movk	w0, #1, lsl #16
    1fb8: 53001c42     	uxtb	w2, w2
    1fbc: 7100005f     	cmp	w2, #0
    1fc0: 54006761     	b.ne	0x2cac <_mech_compact_closed_v2+0x1aac>
    1fc4: 92fe0002     	mov	x2, #1152921504606846975
    1fc8: 52928060     	mov	w0, #37891
    1fcc: 72a00020     	movk	w0, #1, lsl #16
    1fd0: eb13003f     	cmp	x1, x19
    1fd4: fa570262     	ccmp	x19, x23, #2, eq
    1fd8: fa429262     	ccmp	x19, x2, #2, ls
    1fdc: 54006688     	b.hi	0x2cac <_mech_compact_closed_v2+0x1aac>
    1fe0: d37df260     	lsl	x0, x19, #3
    1fe4: ab0002a0     	adds	x0, x21, x0
    1fe8: 9a9f37e0     	cset	x0, hs
    1fec: f10002bf     	cmp	x21, #0
    1ff0: 9a9f07e1     	cset	x1, ne
    1ff4: 2a0102c1     	orr	w1, w22, w1
    1ff8: 92400aa2     	and	x2, x21, #0x7
    1ffc: f100005f     	cmp	x2, #0
    2000: 9a9f17e2     	cset	x2, eq
    2004: 0a020021     	and	w1, w1, w2
    2008: 53001c00     	uxtb	w0, w0
    200c: 7100001f     	cmp	w0, #0
    2010: 9a9f17e0     	cset	x0, eq
    2014: 0a000021     	and	w1, w1, w0
    2018: 52928060     	mov	w0, #37891
    201c: 72a00020     	movk	w0, #1, lsl #16
    2020: 53001c21     	uxtb	w1, w1
    2024: b4006441     	cbz	x1, 0x2cac <_mech_compact_closed_v2+0x1aac>
    2028: f94263e0     	ldr	x0, [sp, #1216]
    202c: f94263e1     	ldr	x1, [sp, #1216]
    2030: 9b017c14     	mul	x20, x0, x1
    2034: 9bc17c00     	umulh	x0, x0, x1
    2038: f100001f     	cmp	x0, #0
    203c: 9a9f07e1     	cset	x1, ne
    2040: 52928060     	mov	w0, #37891
    2044: 72a00020     	movk	w0, #1, lsl #16
    2048: 53001c21     	uxtb	w1, w1
    204c: 7100003f     	cmp	w1, #0
    2050: 540062e1     	b.ne	0x2cac <_mech_compact_closed_v2+0x1aac>
    2054: d2800004     	mov	x4, #0
    2058: 9100c3e5     	add	x5, sp, #48
    205c: 90000006     	adrp	x6, 0x2000 <_mech_compact_closed_v2+0xe5c>
    2060: f94000c6     	ldr	x6, [x6]
    2064: aa1a03e3     	mov	x3, x26
    2068: f941fbe0     	ldr	x0, [sp, #1008]
    206c: aa1403e1     	mov	x1, x20
    2070: aa0303e2     	mov	x2, x3
    2074: d63f00c0     	blr	x6
    2078: b50061a0     	cbnz	x0, 0x2cac <_mech_compact_closed_v2+0x1aac>
    207c: f84303f6     	ldur	x22, [sp, #48]
    2080: f84583e1     	ldur	x1, [sp, #88]
    2084: d2800000     	mov	x0, #0
    2088: eb14001f     	cmp	x0, x20
    208c: 540004e3     	b.lo	0x2128 <_mech_compact_closed_v2+0xf28>
    2090: b5000081     	cbnz	x1, 0x20a0 <_mech_compact_closed_v2+0xea0>
    2094: aa0103fb     	mov	x27, x1
    2098: f94217e1     	ldr	x1, [sp, #1064]
    209c: 14000006     	b	0x20b4 <_mech_compact_closed_v2+0xeb4>
    20a0: f9400022     	ldr	x2, [x1]
    20a4: 91000442     	add	x2, x2, #1
    20a8: f9000022     	str	x2, [x1]
    20ac: aa0103fb     	mov	x27, x1
    20b0: f94217e1     	ldr	x1, [sp, #1064]
    20b4: f94217e1     	ldr	x1, [sp, #1064]
    20b8: b4000141     	cbz	x1, 0x20e0 <_mech_compact_closed_v2+0xee0>
    20bc: f9400026     	ldr	x6, [x1]
    20c0: d10004c6     	sub	x6, x6, #1
    20c4: f9000026     	str	x6, [x1]
    20c8: b50000c6     	cbnz	x6, 0x20e0 <_mech_compact_closed_v2+0xee0>
    20cc: 90000009     	adrp	x9, 0x2000 <_mech_compact_closed_v2+0xecc>
    20d0: f9400129     	ldr	x9, [x9]
    20d4: f941fbe0     	ldr	x0, [sp, #1008]
    20d8: d63f0120     	blr	x9
    20dc: b5005e80     	cbnz	x0, 0x2cac <_mech_compact_closed_v2+0x1aac>
    20e0: f100029f     	cmp	x20, #0
    20e4: 54005d00     	b.eq	0x2c84 <_mech_compact_closed_v2+0x1a84>
    20e8: f94002d3     	ldr	x19, [x22]
    20ec: aa1b03e1     	mov	x1, x27
    20f0: b4000141     	cbz	x1, 0x2118 <_mech_compact_closed_v2+0xf18>
    20f4: f9400020     	ldr	x0, [x1]
    20f8: d1000400     	sub	x0, x0, #1
    20fc: f9000020     	str	x0, [x1]
    2100: b50000c0     	cbnz	x0, 0x2118 <_mech_compact_closed_v2+0xf18>
    2104: 90000002     	adrp	x2, 0x2000 <_mech_compact_closed_v2+0xf04>
    2108: f9400042     	ldr	x2, [x2]
    210c: f941fbe0     	ldr	x0, [sp, #1008]
    2110: d63f0040     	blr	x2
    2114: b5005ba0     	cbnz	x0, 0x2c88 <_mech_compact_closed_v2+0x1a88>
    2118: d2800001     	mov	x1, #0
    211c: f90217e1     	str	x1, [sp, #1064]
    2120: f94213e4     	ldr	x4, [sp, #1056]
    2124: 140000d7     	b	0x2480 <_mech_compact_closed_v2+0x1280>
    2128: cb000282     	sub	x2, x20, x0
    212c: f100085f     	cmp	x2, #2
    2130: 540001a2     	b.hs	0x2164 <_mech_compact_closed_v2+0xf64>
    2134: d280000e     	mov	x14, #0
    2138: 0f000410     	movi.2s	v16, #0
    213c: eb1301df     	cmp	x14, x19
    2140: 54000083     	b.lo	0x2150 <_mech_compact_closed_v2+0xf50>
    2144: fc207ad0     	str	d16, [x22, x0, lsl #3]
    2148: 91000400     	add	x0, x0, #1
    214c: 17ffffcf     	b	0x2088 <_mech_compact_closed_v2+0xe88>
    2150: 9b133802     	madd	x2, x0, x19, x14
    2154: fc627aa0     	ldr	d0, [x21, x2, lsl #3]
    2158: 910005ce     	add	x14, x14, #1
    215c: 1e602a10     	fadd	d16, d16, d0
    2160: 17fffff7     	b	0x213c <_mech_compact_closed_v2+0xf3c>
    2164: d2800002     	mov	x2, #0
    2168: 4f00e41b     	movi.16b	v27, #0
    216c: eb13005f     	cmp	x2, x19
    2170: 540000a3     	b.lo	0x2184 <_mech_compact_closed_v2+0xf84>
    2174: d37df002     	lsl	x2, x0, #3
    2178: 3ca26adb     	str	q27, [x22, x2]
    217c: 91000800     	add	x0, x0, #2
    2180: 17ffffc2     	b	0x2088 <_mech_compact_closed_v2+0xe88>
    2184: 9b130803     	madd	x3, x0, x19, x2
    2188: fc637aa0     	ldr	d0, [x21, x3, lsl #3]
    218c: 8b130063     	add	x3, x3, x19
    2190: fc637aa1     	ldr	d1, [x21, x3, lsl #3]
    2194: 91000442     	add	x2, x2, #1
    2198: 4e080400     	dup.2d	v0, v0[0]
    219c: 6e180420     	mov.d	v0[1], v1[0]
    21a0: 4e60d77b     	fadd.2d	v27, v27, v0
    21a4: 17fffff2     	b	0x216c <_mech_compact_closed_v2+0xf6c>
    21a8: f90217e1     	str	x1, [sp, #1064]
    21ac: eb00015f     	cmp	x10, x0
    21b0: 54005902     	b.hs	0x2cd0 <_mech_compact_closed_v2+0x1ad0>
    21b4: 91000540     	add	x0, x10, #1
    21b8: eb00009f     	cmp	x4, x0
    21bc: 540059e3     	b.lo	0x2cf8 <_mech_compact_closed_v2+0x1af8>
    21c0: 91000540     	add	x0, x10, #1
    21c4: cb000080     	sub	x0, x4, x0
    21c8: d1000401     	sub	x1, x0, #1
    21cc: f94287f6     	ldr	x22, [sp, #1288]
    21d0: eb16003f     	cmp	x1, x22
    21d4: 54005a62     	b.hs	0x2d20 <_mech_compact_closed_v2+0x1b20>
    21d8: d1000400     	sub	x0, x0, #1
    21dc: f9428be1     	ldr	x1, [sp, #1296]
    21e0: f8607836     	ldr	x22, [x1, x0, lsl #3]
    21e4: f94227e0     	ldr	x0, [sp, #1096]
    21e8: eb00015f     	cmp	x10, x0
    21ec: 54005ae2     	b.hs	0x2d48 <_mech_compact_closed_v2+0x1b48>
    21f0: f94223e0     	ldr	x0, [sp, #1088]
    21f4: f86a7818     	ldr	x24, [x0, x10, lsl #3]
    21f8: f9020bea     	str	x10, [sp, #1040]
    21fc: eb17027f     	cmp	x19, x23
    2200: 54000ea3     	b.lo	0x23d4 <_mech_compact_closed_v2+0x11d4>
    2204: d280009b     	mov	x27, #4
    2208: d1000480     	sub	x0, x4, #1
    220c: f100101f     	cmp	x0, #4
    2210: 9a9f97e1     	cset	x1, hi
    2214: 0a010121     	and	w1, w9, w1
    2218: 92fe0002     	mov	x2, #1152921504606846975
    221c: eb02001f     	cmp	x0, x2
    2220: 9a9f87e2     	cset	x2, ls
    2224: 0a020020     	and	w0, w1, w2
    2228: 53001c00     	uxtb	w0, w0
    222c: b5000060     	cbnz	x0, 0x2238 <_mech_compact_closed_v2+0x1038>
    2230: f94263e0     	ldr	x0, [sp, #1216]
    2234: 1400001c     	b	0x22a4 <_mech_compact_closed_v2+0x10a4>
    2238: d2800802     	mov	x2, #64
    223c: d1000883     	sub	x3, x4, #2
    2240: dac01063     	clz	x3, x3
    2244: cb030042     	sub	x2, x2, x3
    2248: f94263e0     	ldr	x0, [sp, #1216]
    224c: 9ac22001     	lsl	x1, x0, x2
    2250: d2800004     	mov	x4, #0
    2254: 9100c3e5     	add	x5, sp, #48
    2258: 90000006     	adrp	x6, 0x2000 <_mech_compact_closed_v2+0x1058>
    225c: f94000c6     	ldr	x6, [x6]
    2260: f941fbe0     	ldr	x0, [sp, #1008]
    2264: aa1a03e2     	mov	x2, x26
    2268: aa1a03e3     	mov	x3, x26
    226c: d63f00c0     	blr	x6
    2270: b5005800     	cbnz	x0, 0x2d70 <_mech_compact_closed_v2+0x1b70>
    2274: f84303f5     	ldur	x21, [sp, #48]
    2278: f84403f7     	ldur	x23, [sp, #64]
    227c: f84483fc     	ldur	x28, [sp, #72]
    2280: f84583f4     	ldur	x20, [sp, #88]
    2284: 9e6702c3     	fmov	d3, x22
    2288: 9e670304     	fmov	d4, x24
    228c: 1e640863     	fmul	d3, d3, d4
    2290: 4e083c63     	mov.d	x3, v3[0]
    2294: f90002a3     	str	x3, [x21]
    2298: f94263f3     	ldr	x19, [sp, #1216]
    229c: f94263fb     	ldr	x27, [sp, #1216]
    22a0: 14000039     	b	0x2384 <_mech_compact_closed_v2+0x1184>
    22a4: f94263e0     	ldr	x0, [sp, #1216]
    22a8: ab000279     	adds	x25, x19, x0
    22ac: 9a9f37e7     	cset	x7, hs
    22b0: 53001ce6     	uxtb	w6, w7
    22b4: 710000df     	cmp	w6, #0
    22b8: 54005601     	b.ne	0x2d78 <_mech_compact_closed_v2+0x1b78>
    22bc: eb17033f     	cmp	x25, x23
    22c0: 54000088     	b.hi	0x22d0 <_mech_compact_closed_v2+0x10d0>
    22c4: f94217e1     	ldr	x1, [sp, #1064]
    22c8: aa1703e3     	mov	x3, x23
    22cc: 14000009     	b	0x22f0 <_mech_compact_closed_v2+0x10f0>
    22d0: ab1702eb     	adds	x11, x23, x23
    22d4: 9a9f37ed     	cset	x13, hs
    22d8: 53001dac     	uxtb	w12, w13
    22dc: 7100019f     	cmp	w12, #0
    22e0: 540054c1     	b.ne	0x2d78 <_mech_compact_closed_v2+0x1b78>
    22e4: eb1b017f     	cmp	x11, x27
    22e8: 9a9b8163     	csel	x3, x11, x27, hi
    22ec: f94217e1     	ldr	x1, [sp, #1064]
    22f0: f94217e1     	ldr	x1, [sp, #1064]
    22f4: b40000e1     	cbz	x1, 0x2310 <_mech_compact_closed_v2+0x1110>
    22f8: f9400020     	ldr	x0, [x1]
    22fc: f100041f     	cmp	x0, #1
    2300: fa570062     	ccmp	x3, x23, #2, eq
    2304: 54000068     	b.hi	0x2310 <_mech_compact_closed_v2+0x1110>
    2308: f94217f4     	ldr	x20, [sp, #1064]
    230c: 14000016     	b	0x2364 <_mech_compact_closed_v2+0x1164>
    2310: 910003e1     	mov	x1, sp
    2314: f80003f5     	stur	x21, [sp]
    2318: f80083f3     	stur	x19, [sp, #8]
    231c: f80103f7     	stur	x23, [sp, #16]
    2320: f80183fc     	stur	x28, [sp, #24]
    2324: aa1403fb     	mov	x27, x20
    2328: f80203fb     	stur	x27, [sp, #32]
    232c: f94217e0     	ldr	x0, [sp, #1064]
    2330: f80283e0     	stur	x0, [sp, #40]
    2334: 9100c3e6     	add	x6, sp, #48
    2338: 90000007     	adrp	x7, 0x2000 <_mech_compact_closed_v2+0x1138>
    233c: f94000e7     	ldr	x7, [x7]
    2340: f941fbe0     	ldr	x0, [sp, #1008]
    2344: f94263e2     	ldr	x2, [sp, #1216]
    2348: aa1a03e4     	mov	x4, x26
    234c: aa1a03e5     	mov	x5, x26
    2350: d63f00e0     	blr	x7
    2354: b5005120     	cbnz	x0, 0x2d78 <_mech_compact_closed_v2+0x1b78>
    2358: f84303f5     	ldur	x21, [sp, #48]
    235c: f84403f7     	ldur	x23, [sp, #64]
    2360: f84583f4     	ldur	x20, [sp, #88]
    2364: 9e6702c0     	fmov	d0, x22
    2368: 9e670301     	fmov	d1, x24
    236c: 1e610800     	fmul	d0, d0, d1
    2370: 4e083c00     	mov.d	x0, v0[0]
    2374: f8337aa0     	str	x0, [x21, x19, lsl #3]
    2378: aa1903f3     	mov	x19, x25
    237c: aa1903fb     	mov	x27, x25
    2380: f94263fc     	ldr	x28, [sp, #1216]
    2384: b5000074     	cbnz	x20, 0x2390 <_mech_compact_closed_v2+0x1190>
    2388: f94217e1     	ldr	x1, [sp, #1064]
    238c: 14000005     	b	0x23a0 <_mech_compact_closed_v2+0x11a0>
    2390: f9400280     	ldr	x0, [x20]
    2394: 91000400     	add	x0, x0, #1
    2398: f9000280     	str	x0, [x20]
    239c: f94217e1     	ldr	x1, [sp, #1064]
    23a0: f94217e1     	ldr	x1, [sp, #1064]
    23a4: b4000141     	cbz	x1, 0x23cc <_mech_compact_closed_v2+0x11cc>
    23a8: f9400020     	ldr	x0, [x1]
    23ac: d1000400     	sub	x0, x0, #1
    23b0: f9000020     	str	x0, [x1]
    23b4: b50000c0     	cbnz	x0, 0x23cc <_mech_compact_closed_v2+0x11cc>
    23b8: 90000002     	adrp	x2, 0x2000 <_mech_compact_closed_v2+0x11b8>
    23bc: f9400042     	ldr	x2, [x2]
    23c0: f941fbe0     	ldr	x0, [sp, #1008]
    23c4: d63f0040     	blr	x2
    23c8: b5004d80     	cbnz	x0, 0x2d78 <_mech_compact_closed_v2+0x1b78>
    23cc: f90217f4     	str	x20, [sp, #1064]
    23d0: 14000008     	b	0x23f0 <_mech_compact_closed_v2+0x11f0>
    23d4: 9e6702c0     	fmov	d0, x22
    23d8: 9e670301     	fmov	d1, x24
    23dc: 1e610800     	fmul	d0, d0, d1
    23e0: 4e083c00     	mov.d	x0, v0[0]
    23e4: f8337aa0     	str	x0, [x21, x19, lsl #3]
    23e8: 91000673     	add	x19, x19, #1
    23ec: aa1303fb     	mov	x27, x19
    23f0: f9420bea     	ldr	x10, [sp, #1040]
    23f4: 9100054a     	add	x10, x10, #1
    23f8: f94217e1     	ldr	x1, [sp, #1064]
    23fc: aa1a03e3     	mov	x3, x26
    2400: aa1703e8     	mov	x8, x23
    2404: aa1b03f4     	mov	x20, x27
    2408: 17fffd5c     	b	0x1978 <_mech_compact_closed_v2+0x778>
    240c: aa1403fb     	mov	x27, x20
    2410: f90217e1     	str	x1, [sp, #1064]
    2414: d1000561     	sub	x1, x11, #1
    2418: f8617861     	ldr	x1, [x3, x1, lsl #3]
    241c: 91000484     	add	x4, x4, #1
    2420: 9e6700a0     	fmov	d0, x5
    2424: 9e670021     	fmov	d1, x1
    2428: 1e610800     	fmul	d0, d0, d1
    242c: 1e602b9c     	fadd	d28, d28, d0
    2430: f94217e1     	ldr	x1, [sp, #1064]
    2434: 17fffeb1     	b	0x1ef8 <_mech_compact_closed_v2+0xcf8>
    2438: aa1403fb     	mov	x27, x20
    243c: f90217e1     	str	x1, [sp, #1064]
    2440: d10004e1     	sub	x1, x7, #1
    2444: 8b010c61     	add	x1, x3, x1, lsl #3
    2448: 9b067d68     	mul	x8, x11, x6
    244c: fc686820     	ldr	d0, [x1, x8]
    2450: d1000481     	sub	x1, x4, #1
    2454: 8b010c41     	add	x1, x2, x1, lsl #3
    2458: 9b057d68     	mul	x8, x11, x5
    245c: fc686821     	ldr	d1, [x1, x8]
    2460: 9100056b     	add	x11, x11, #1
    2464: 1e600820     	fmul	d0, d1, d0
    2468: 1e602a10     	fadd	d16, d16, d0
    246c: f94217e1     	ldr	x1, [sp, #1064]
    2470: 17fffe96     	b	0x1ec8 <_mech_compact_closed_v2+0xcc8>
    2474: f900ebe0     	str	x0, [sp, #464]
    2478: f940d7f3     	ldr	x19, [sp, #424]
    247c: f94213e4     	ldr	x4, [sp, #1056]
    2480: f94213e4     	ldr	x4, [sp, #1056]
    2484: d1000480     	sub	x0, x4, #1
    2488: f94287f6     	ldr	x22, [sp, #1288]
    248c: eb16001f     	cmp	x0, x22
    2490: 54004862     	b.hs	0x2d9c <_mech_compact_closed_v2+0x1b9c>
    2494: d1000481     	sub	x1, x4, #1
    2498: f9428be0     	ldr	x0, [sp, #1296]
    249c: f8617801     	ldr	x1, [x0, x1, lsl #3]
    24a0: 9e670024     	fmov	d4, x1
    24a4: 9e670265     	fmov	d5, x19
    24a8: 1e652884     	fadd	d4, d4, d5
    24ac: 3dc137e0     	ldr	q0, [sp, #1232]
    24b0: 1e643804     	fsub	d4, d0, d4
    24b4: f94207e0     	ldr	x0, [sp, #1032]
    24b8: 9e670005     	fmov	d5, x0
    24bc: 1e651884     	fdiv	d4, d4, d5
    24c0: 4e083c80     	mov.d	x0, v4[0]
    24c4: f90203e0     	str	x0, [sp, #1024]
    24c8: f9420fe0     	ldr	x0, [sp, #1048]
    24cc: b4000180     	cbz	x0, 0x24fc <_mech_compact_closed_v2+0x12fc>
    24d0: f94263e0     	ldr	x0, [sp, #1216]
    24d4: f9400007     	ldr	x7, [x0]
    24d8: d10004e7     	sub	x7, x7, #1
    24dc: f9000007     	str	x7, [x0]
    24e0: b50000e7     	cbnz	x7, 0x24fc <_mech_compact_closed_v2+0x12fc>
    24e4: 9000000a     	adrp	x10, 0x2000 <_mech_compact_closed_v2+0x12e4>
    24e8: f940014a     	ldr	x10, [x10]
    24ec: f941fbe0     	ldr	x0, [sp, #1008]
    24f0: f94263e1     	ldr	x1, [sp, #1216]
    24f4: d63f0140     	blr	x10
    24f8: b5004660     	cbnz	x0, 0x2dc4 <_mech_compact_closed_v2+0x1bc4>
    24fc: d28004e0     	mov	x0, #39
    2500: f94263e1     	ldr	x1, [sp, #1216]
    2504: ab01001b     	adds	x27, x0, x1
    2508: 9a9f37e1     	cset	x1, hs
    250c: 52928060     	mov	w0, #37891
    2510: 72a00020     	movk	w0, #1, lsl #16
    2514: 53001c21     	uxtb	w1, w1
    2518: 7100003f     	cmp	w1, #0
    251c: 54004661     	b.ne	0x2de8 <_mech_compact_closed_v2+0x1be8>
    2520: f100037f     	cmp	x27, #0
    2524: 9a9f07e1     	cset	x1, ne
    2528: f100037f     	cmp	x27, #0
    252c: 540045e0     	b.eq	0x2de8 <_mech_compact_closed_v2+0x1be8>
    2530: 92800042     	mov	x2, #-3
    2534: f2e03fe2     	movk	x2, #511, lsl #48
    2538: eb02037f     	cmp	x27, x2
    253c: 54004568     	b.hi	0x2de8 <_mech_compact_closed_v2+0x1be8>
    2540: f9021fe0     	str	x0, [sp, #1080]
    2544: d280001c     	mov	x28, #0
    2548: 92fe0000     	mov	x0, #1152921504606846975
    254c: eb00037f     	cmp	x27, x0
    2550: 9a9f87f6     	cset	x22, ls
    2554: 0a160038     	and	w24, w1, w22
    2558: f90247f8     	str	x24, [sp, #1160]
    255c: f9024bf6     	str	x22, [sp, #1168]
    2560: d2800100     	mov	x0, #8
    2564: f90243e0     	str	x0, [sp, #1152]
    2568: 9100c3fa     	add	x26, sp, #48
    256c: f9023ffa     	str	x26, [sp, #1144]
    2570: 910183f3     	add	x19, sp, #96
    2574: f9023bf3     	str	x19, [sp, #1136]
    2578: aa1c03e1     	mov	x1, x28
    257c: aa1c03f4     	mov	x20, x28
    2580: aa1c03f5     	mov	x21, x28
    2584: f94263f8     	ldr	x24, [sp, #1216]
    2588: aa1c03fa     	mov	x26, x28
    258c: f9020bfc     	str	x28, [sp, #1040]
    2590: f100039f     	cmp	x28, #0
    2594: 9a9f17e0     	cset	x0, eq
    2598: f94247e5     	ldr	x5, [sp, #1160]
    259c: 0a0000a0     	and	w0, w5, w0
    25a0: f100029f     	cmp	x20, #0
    25a4: 9a9f17e2     	cset	x2, eq
    25a8: 0a020000     	and	w0, w0, w2
    25ac: f10002bf     	cmp	x21, #0
    25b0: 9a9f17f6     	cset	x22, eq
    25b4: 0a160000     	and	w0, w0, w22
    25b8: f100003f     	cmp	x1, #0
    25bc: f9021be1     	str	x1, [sp, #1072]
    25c0: 9a9f17e1     	cset	x1, eq
    25c4: 0a010000     	and	w0, w0, w1
    25c8: 53001c00     	uxtb	w0, w0
    25cc: b40007c0     	cbz	x0, 0x26c4 <_mech_compact_closed_v2+0x14c4>
    25d0: 90000001     	adrp	x1, 0x2000 <_mech_compact_closed_v2+0x13d0>
    25d4: f9400021     	ldr	x1, [x1]
    25d8: f941fbe0     	ldr	x0, [sp, #1008]
    25dc: d63f0020     	blr	x1
    25e0: b5000720     	cbnz	x0, 0x26c4 <_mech_compact_closed_v2+0x14c4>
    25e4: f94227e0     	ldr	x0, [sp, #1096]
    25e8: f9422beb     	ldr	x11, [sp, #1104]
    25ec: eb0b001f     	cmp	x0, x11
    25f0: 540006a8     	b.hi	0x26c4 <_mech_compact_closed_v2+0x14c4>
    25f4: d2800004     	mov	x4, #0
    25f8: 90000006     	adrp	x6, 0x2000 <_mech_compact_closed_v2+0x13f8>
    25fc: f94000c6     	ldr	x6, [x6]
    2600: f941fbe0     	ldr	x0, [sp, #1008]
    2604: aa1b03e1     	mov	x1, x27
    2608: f94243e2     	ldr	x2, [sp, #1152]
    260c: f94243e3     	ldr	x3, [sp, #1152]
    2610: f9423fe5     	ldr	x5, [sp, #1144]
    2614: d63f00c0     	blr	x6
    2618: b5000560     	cbnz	x0, 0x26c4 <_mech_compact_closed_v2+0x14c4>
    261c: f84303f3     	ldur	x19, [sp, #48]
    2620: f84403f7     	ldur	x23, [sp, #64]
    2624: f84583e1     	ldur	x1, [sp, #88]
    2628: f94223e0     	ldr	x0, [sp, #1088]
    262c: aa0103f9     	mov	x25, x1
    2630: f80603e0     	stur	x0, [sp, #96]
    2634: f94227e0     	ldr	x0, [sp, #1096]
    2638: f80683e0     	stur	x0, [sp, #104]
    263c: f9422fe0     	ldr	x0, [sp, #1112]
    2640: f80703e0     	stur	x0, [sp, #112]
    2644: f94233e0     	ldr	x0, [sp, #1120]
    2648: f80783e0     	stur	x0, [sp, #120]
    264c: d2800000     	mov	x0, #0
    2650: f80803e0     	stur	x0, [sp, #128]
    2654: f94263e0     	ldr	x0, [sp, #1216]
    2658: f80883e0     	stur	x0, [sp, #136]
    265c: f94213e4     	ldr	x4, [sp, #1056]
    2660: f80903e4     	stur	x4, [sp, #144]
    2664: f94203e0     	ldr	x0, [sp, #1024]
    2668: f80983e0     	stur	x0, [sp, #152]
    266c: f94263e0     	ldr	x0, [sp, #1216]
    2670: aa1b03e1     	mov	x1, x27
    2674: f9423be2     	ldr	x2, [sp, #1136]
    2678: aa1303e3     	mov	x3, x19
    267c: 94000000     	bl	0x267c <_mech_compact_closed_v2+0x147c>
    2680: b5003c60     	cbnz	x0, 0x2e0c <_mech_compact_closed_v2+0x1c0c>
    2684: aa1903e1     	mov	x1, x25
    2688: b4000081     	cbz	x1, 0x2698 <_mech_compact_closed_v2+0x1498>
    268c: f9400020     	ldr	x0, [x1]
    2690: 91000400     	add	x0, x0, #1
    2694: f9000020     	str	x0, [x1]
    2698: f9021be1     	str	x1, [sp, #1072]
    269c: aa1303fa     	mov	x26, x19
    26a0: aa1703f5     	mov	x21, x23
    26a4: aa1b03f4     	mov	x20, x27
    26a8: f94237e1     	ldr	x1, [sp, #1128]
    26ac: 14000009     	b	0x26d0 <_mech_compact_closed_v2+0x14d0>
    26b0: 90000002     	adrp	x2, 0x2000 <_mech_compact_closed_v2+0x14b0>
    26b4: f9400042     	ldr	x2, [x2]
    26b8: f941fbe0     	ldr	x0, [sp, #1008]
    26bc: d63f0040     	blr	x2
    26c0: b5003ac0     	cbnz	x0, 0x2e18 <_mech_compact_closed_v2+0x1c18>
    26c4: eb1b039f     	cmp	x28, x27
    26c8: 54000c23     	b.lo	0x284c <_mech_compact_closed_v2+0x164c>
    26cc: f94237e1     	ldr	x1, [sp, #1128]
    26d0: f94237e1     	ldr	x1, [sp, #1128]
    26d4: b4000141     	cbz	x1, 0x26fc <_mech_compact_closed_v2+0x14fc>
    26d8: f9400026     	ldr	x6, [x1]
    26dc: d10004c6     	sub	x6, x6, #1
    26e0: f9000026     	str	x6, [x1]
    26e4: b50000c6     	cbnz	x6, 0x26fc <_mech_compact_closed_v2+0x14fc>
    26e8: 90000009     	adrp	x9, 0x2000 <_mech_compact_closed_v2+0x14e8>
    26ec: f9400129     	ldr	x9, [x9]
    26f0: f941fbe0     	ldr	x0, [sp, #1008]
    26f4: d63f0120     	blr	x9
    26f8: b5003900     	cbnz	x0, 0x2e18 <_mech_compact_closed_v2+0x1c18>
    26fc: f9421be1     	ldr	x1, [sp, #1072]
    2700: b5000061     	cbnz	x1, 0x270c <_mech_compact_closed_v2+0x150c>
    2704: f94263e0     	ldr	x0, [sp, #1216]
    2708: 1400000c     	b	0x2738 <_mech_compact_closed_v2+0x1538>
    270c: f9400020     	ldr	x0, [x1]
    2710: 91000402     	add	x2, x0, #1
    2714: f9000022     	str	x2, [x1]
    2718: f9000020     	str	x0, [x1]
    271c: b50000c0     	cbnz	x0, 0x2734 <_mech_compact_closed_v2+0x1534>
    2720: 90000002     	adrp	x2, 0x2000 <_mech_compact_closed_v2+0x1520>
    2724: f9400042     	ldr	x2, [x2]
    2728: f941fbe0     	ldr	x0, [sp, #1008]
    272c: d63f0040     	blr	x2
    2730: b5003860     	cbnz	x0, 0x2e3c <_mech_compact_closed_v2+0x1c3c>
    2734: f94263e0     	ldr	x0, [sp, #1216]
    2738: f94263e0     	ldr	x0, [sp, #1216]
    273c: 9b147c00     	mul	x0, x0, x20
    2740: f94263e1     	ldr	x1, [sp, #1216]
    2744: 9bd47c21     	umulh	x1, x1, x20
    2748: f100003f     	cmp	x1, #0
    274c: 9a9f07e1     	cset	x1, ne
    2750: 53001c21     	uxtb	w1, w1
    2754: 7100003f     	cmp	w1, #0
    2758: 54003841     	b.ne	0x2e60 <_mech_compact_closed_v2+0x1c60>
    275c: 92fe0001     	mov	x1, #1152921504606846975
    2760: eb14001f     	cmp	x0, x20
    2764: fa550282     	ccmp	x20, x21, #2, eq
    2768: fa419282     	ccmp	x20, x1, #2, ls
    276c: 540037e8     	b.hi	0x2e68 <_mech_compact_closed_v2+0x1c68>
    2770: d37df280     	lsl	x0, x20, #3
    2774: aa1a03f9     	mov	x25, x26
    2778: ab000320     	adds	x0, x25, x0
    277c: 9a9f37e0     	cset	x0, hs
    2780: f100029f     	cmp	x20, #0
    2784: 9a9f17e1     	cset	x1, eq
    2788: f100033f     	cmp	x25, #0
    278c: 9a9f07e2     	cset	x2, ne
    2790: 2a020021     	orr	w1, w1, w2
    2794: 92400b22     	and	x2, x25, #0x7
    2798: f100005f     	cmp	x2, #0
    279c: 9a9f17e2     	cset	x2, eq
    27a0: 0a020021     	and	w1, w1, w2
    27a4: 53001c00     	uxtb	w0, w0
    27a8: 7100001f     	cmp	w0, #0
    27ac: 9a9f17e0     	cset	x0, eq
    27b0: 0a000020     	and	w0, w1, w0
    27b4: 53001c00     	uxtb	w0, w0
    27b8: b40035c0     	cbz	x0, 0x2e70 <_mech_compact_closed_v2+0x1c70>
    27bc: f100a29f     	cmp	x20, #40
    27c0: 540035c1     	b.ne	0x2e78 <_mech_compact_closed_v2+0x1c78>
    27c4: f9421be1     	ldr	x1, [sp, #1072]
    27c8: b5000061     	cbnz	x1, 0x27d4 <_mech_compact_closed_v2+0x15d4>
    27cc: f94213e4     	ldr	x4, [sp, #1056]
    27d0: 1400000e     	b	0x2808 <_mech_compact_closed_v2+0x1608>
    27d4: f9400020     	ldr	x0, [x1]
    27d8: 91000401     	add	x1, x0, #1
    27dc: f9421be2     	ldr	x2, [sp, #1072]
    27e0: f9000041     	str	x1, [x2]
    27e4: f9421be1     	ldr	x1, [sp, #1072]
    27e8: f9000020     	str	x0, [x1]
    27ec: b50000c0     	cbnz	x0, 0x2804 <_mech_compact_closed_v2+0x1604>
    27f0: 90000002     	adrp	x2, 0x2000 <_mech_compact_closed_v2+0x15f0>
    27f4: f9400042     	ldr	x2, [x2]
    27f8: f941fbe0     	ldr	x0, [sp, #1008]
    27fc: d63f0040     	blr	x2
    2800: b50033e0     	cbnz	x0, 0x2e7c <_mech_compact_closed_v2+0x1c7c>
    2804: f94213e4     	ldr	x4, [sp, #1056]
    2808: f94213e4     	ldr	x4, [sp, #1056]
    280c: 91000480     	add	x0, x4, #1
    2810: eb04001f     	cmp	x0, x4
    2814: 54003463     	b.lo	0x2ea0 <_mech_compact_closed_v2+0x1ca0>
    2818: 91000484     	add	x4, x4, #1
    281c: f90213e4     	str	x4, [sp, #1056]
    2820: d2800000     	mov	x0, #0
    2824: f9020fe0     	str	x0, [sp, #1048]
    2828: f90223f9     	str	x25, [sp, #1088]
    282c: f90227f4     	str	x20, [sp, #1096]
    2830: f9022bf5     	str	x21, [sp, #1104]
    2834: f9022ff4     	str	x20, [sp, #1112]
    2838: f94263e1     	ldr	x1, [sp, #1216]
    283c: f90233e1     	str	x1, [sp, #1120]
    2840: f9421be1     	ldr	x1, [sp, #1072]
    2844: f90237e1     	str	x1, [sp, #1128]
    2848: 17fffb0b     	b	0x1474 <_mech_compact_closed_v2+0x274>
    284c: aa1a03f9     	mov	x25, x26
    2850: eb1b039f     	cmp	x28, x27
    2854: 540033a2     	b.hs	0x2ec8 <_mech_compact_closed_v2+0x1cc8>
    2858: 91000780     	add	x0, x28, #1
    285c: f94213e4     	ldr	x4, [sp, #1056]
    2860: eb04001f     	cmp	x0, x4
    2864: 54000183     	b.lo	0x2894 <_mech_compact_closed_v2+0x1694>
    2868: 91000780     	add	x0, x28, #1
    286c: eb04001f     	cmp	x0, x4
    2870: 540000e0     	b.eq	0x288c <_mech_compact_closed_v2+0x168c>
    2874: f94227e0     	ldr	x0, [sp, #1096]
    2878: eb00039f     	cmp	x28, x0
    287c: 540033a2     	b.hs	0x2ef0 <_mech_compact_closed_v2+0x1cf0>
    2880: f94223e0     	ldr	x0, [sp, #1088]
    2884: f87c7813     	ldr	x19, [x0, x28, lsl #3]
    2888: 1400001b     	b	0x28f4 <_mech_compact_closed_v2+0x16f4>
    288c: f94203f3     	ldr	x19, [sp, #1024]
    2890: 14000019     	b	0x28f4 <_mech_compact_closed_v2+0x16f4>
    2894: f94227e0     	ldr	x0, [sp, #1096]
    2898: eb00039f     	cmp	x28, x0
    289c: 540033e2     	b.hs	0x2f18 <_mech_compact_closed_v2+0x1d18>
    28a0: f94223e0     	ldr	x0, [sp, #1088]
    28a4: f87c7800     	ldr	x0, [x0, x28, lsl #3]
    28a8: 91000781     	add	x1, x28, #1
    28ac: eb01009f     	cmp	x4, x1
    28b0: 54003483     	b.lo	0x2f40 <_mech_compact_closed_v2+0x1d40>
    28b4: 91000781     	add	x1, x28, #1
    28b8: cb010081     	sub	x1, x4, x1
    28bc: d1000422     	sub	x2, x1, #1
    28c0: f94227e3     	ldr	x3, [sp, #1096]
    28c4: eb03005f     	cmp	x2, x3
    28c8: 54003502     	b.hs	0x2f68 <_mech_compact_closed_v2+0x1d68>
    28cc: d1000421     	sub	x1, x1, #1
    28d0: f94223e2     	ldr	x2, [sp, #1088]
    28d4: f8617841     	ldr	x1, [x2, x1, lsl #3]
    28d8: 9e670000     	fmov	d0, x0
    28dc: f94203e0     	ldr	x0, [sp, #1024]
    28e0: 9e670001     	fmov	d1, x0
    28e4: 9e670022     	fmov	d2, x1
    28e8: 1e620821     	fmul	d1, d1, d2
    28ec: 1e612800     	fadd	d0, d0, d1
    28f0: 4e083c13     	mov.d	x19, v0[0]
    28f4: eb15029f     	cmp	x20, x21
    28f8: 54000d63     	b.lo	0x2aa4 <_mech_compact_closed_v2+0x18a4>
    28fc: d280009a     	mov	x26, #4
    2900: f100137f     	cmp	x27, #4
    2904: 9a9f97e0     	cset	x0, hi
    2908: 0a0002c0     	and	w0, w22, w0
    290c: f9424be6     	ldr	x6, [sp, #1168]
    2910: 0a060000     	and	w0, w0, w6
    2914: 53001c00     	uxtb	w0, w0
    2918: b5000080     	cbnz	x0, 0x2928 <_mech_compact_closed_v2+0x1728>
    291c: f94263e0     	ldr	x0, [sp, #1216]
    2920: aa1803f6     	mov	x22, x24
    2924: 14000018     	b	0x2984 <_mech_compact_closed_v2+0x1784>
    2928: d2800800     	mov	x0, #64
    292c: d1000761     	sub	x1, x27, #1
    2930: dac01021     	clz	x1, x1
    2934: cb010000     	sub	x0, x0, x1
    2938: f94263ef     	ldr	x15, [sp, #1216]
    293c: 9ac021e1     	lsl	x1, x15, x0
    2940: d2800004     	mov	x4, #0
    2944: 90000006     	adrp	x6, 0x2000 <_mech_compact_closed_v2+0x1744>
    2948: f94000c6     	ldr	x6, [x6]
    294c: f941fbe0     	ldr	x0, [sp, #1008]
    2950: f94243e2     	ldr	x2, [sp, #1152]
    2954: f94243e3     	ldr	x3, [sp, #1152]
    2958: f9423fe5     	ldr	x5, [sp, #1144]
    295c: d63f00c0     	blr	x6
    2960: b5003180     	cbnz	x0, 0x2f90 <_mech_compact_closed_v2+0x1d90>
    2964: f84303f9     	ldur	x25, [sp, #48]
    2968: f84403f5     	ldur	x21, [sp, #64]
    296c: f84483f6     	ldur	x22, [sp, #72]
    2970: f84583fa     	ldur	x26, [sp, #88]
    2974: f9000333     	str	x19, [x25]
    2978: f94263f4     	ldr	x20, [sp, #1216]
    297c: f94263f7     	ldr	x23, [sp, #1216]
    2980: 14000035     	b	0x2a54 <_mech_compact_closed_v2+0x1854>
    2984: f94263e0     	ldr	x0, [sp, #1216]
    2988: ab000298     	adds	x24, x20, x0
    298c: 9a9f37e0     	cset	x0, hs
    2990: 53001c00     	uxtb	w0, w0
    2994: 7100001f     	cmp	w0, #0
    2998: 54003021     	b.ne	0x2f9c <_mech_compact_closed_v2+0x1d9c>
    299c: eb15031f     	cmp	x24, x21
    29a0: 54000088     	b.hi	0x29b0 <_mech_compact_closed_v2+0x17b0>
    29a4: f9421be1     	ldr	x1, [sp, #1072]
    29a8: aa1503e3     	mov	x3, x21
    29ac: 14000009     	b	0x29d0 <_mech_compact_closed_v2+0x17d0>
    29b0: ab1502a2     	adds	x2, x21, x21
    29b4: 9a9f37e4     	cset	x4, hs
    29b8: 53001c83     	uxtb	w3, w4
    29bc: 7100007f     	cmp	w3, #0
    29c0: 54002f21     	b.ne	0x2fa4 <_mech_compact_closed_v2+0x1da4>
    29c4: eb1a005f     	cmp	x2, x26
    29c8: 9a9a8043     	csel	x3, x2, x26, hi
    29cc: f9421be1     	ldr	x1, [sp, #1072]
    29d0: f9421be1     	ldr	x1, [sp, #1072]
    29d4: b40000e1     	cbz	x1, 0x29f0 <_mech_compact_closed_v2+0x17f0>
    29d8: f940002a     	ldr	x10, [x1]
    29dc: f100055f     	cmp	x10, #1
    29e0: fa550062     	ccmp	x3, x21, #2, eq
    29e4: 54000068     	b.hi	0x29f0 <_mech_compact_closed_v2+0x17f0>
    29e8: f9421bfa     	ldr	x26, [sp, #1072]
    29ec: 14000016     	b	0x2a44 <_mech_compact_closed_v2+0x1844>
    29f0: 910003e1     	mov	x1, sp
    29f4: f80003f9     	stur	x25, [sp]
    29f8: f80083f4     	stur	x20, [sp, #8]
    29fc: f80103f5     	stur	x21, [sp, #16]
    2a00: f80183f6     	stur	x22, [sp, #24]
    2a04: f9420bf7     	ldr	x23, [sp, #1040]
    2a08: f80203f7     	stur	x23, [sp, #32]
    2a0c: f9421beb     	ldr	x11, [sp, #1072]
    2a10: f80283eb     	stur	x11, [sp, #40]
    2a14: 90000007     	adrp	x7, 0x2000 <_mech_compact_closed_v2+0x1814>
    2a18: f94000e7     	ldr	x7, [x7]
    2a1c: f941fbe0     	ldr	x0, [sp, #1008]
    2a20: f94263e2     	ldr	x2, [sp, #1216]
    2a24: f94243e4     	ldr	x4, [sp, #1152]
    2a28: f94243e5     	ldr	x5, [sp, #1152]
    2a2c: f9423fe6     	ldr	x6, [sp, #1144]
    2a30: d63f00e0     	blr	x7
    2a34: b5002ba0     	cbnz	x0, 0x2fa8 <_mech_compact_closed_v2+0x1da8>
    2a38: f84303f9     	ldur	x25, [sp, #48]
    2a3c: f84403f5     	ldur	x21, [sp, #64]
    2a40: f84583fa     	ldur	x26, [sp, #88]
    2a44: f8347b33     	str	x19, [x25, x20, lsl #3]
    2a48: aa1803f4     	mov	x20, x24
    2a4c: f94263f6     	ldr	x22, [sp, #1216]
    2a50: aa1803f7     	mov	x23, x24
    2a54: b500007a     	cbnz	x26, 0x2a60 <_mech_compact_closed_v2+0x1860>
    2a58: f9421be1     	ldr	x1, [sp, #1072]
    2a5c: 14000005     	b	0x2a70 <_mech_compact_closed_v2+0x1870>
    2a60: f9400340     	ldr	x0, [x26]
    2a64: 91000400     	add	x0, x0, #1
    2a68: f9000340     	str	x0, [x26]
    2a6c: f9421be1     	ldr	x1, [sp, #1072]
    2a70: f9421be1     	ldr	x1, [sp, #1072]
    2a74: b4000141     	cbz	x1, 0x2a9c <_mech_compact_closed_v2+0x189c>
    2a78: f9400020     	ldr	x0, [x1]
    2a7c: d1000400     	sub	x0, x0, #1
    2a80: f9000020     	str	x0, [x1]
    2a84: b50000c0     	cbnz	x0, 0x2a9c <_mech_compact_closed_v2+0x189c>
    2a88: 90000002     	adrp	x2, 0x2000 <_mech_compact_closed_v2+0x1888>
    2a8c: f9400042     	ldr	x2, [x2]
    2a90: f941fbe0     	ldr	x0, [sp, #1008]
    2a94: d63f0040     	blr	x2
    2a98: b5002880     	cbnz	x0, 0x2fa8 <_mech_compact_closed_v2+0x1da8>
    2a9c: f9021bfa     	str	x26, [sp, #1072]
    2aa0: 14000005     	b	0x2ab4 <_mech_compact_closed_v2+0x18b4>
    2aa4: aa1803f6     	mov	x22, x24
    2aa8: f8347b33     	str	x19, [x25, x20, lsl #3]
    2aac: 91000694     	add	x20, x20, #1
    2ab0: aa1403f7     	mov	x23, x20
    2ab4: 9100079c     	add	x28, x28, #1
    2ab8: f9421be1     	ldr	x1, [sp, #1072]
    2abc: aa1603f8     	mov	x24, x22
    2ac0: aa1903fa     	mov	x26, x25
    2ac4: f9020bf7     	str	x23, [sp, #1040]
    2ac8: 17fffeb2     	b	0x2590 <_mech_compact_closed_v2+0x1390>
    2acc: 52928020     	mov	w0, #37889
    2ad0: 72a00020     	movk	w0, #1, lsl #16
    2ad4: d28001a1     	mov	x1, #13
    2ad8: 911483ff     	add	sp, sp, #1312
    2adc: a8c153f3     	ldp	x19, x20, [sp], #16
    2ae0: a8c15bf5     	ldp	x21, x22, [sp], #16
    2ae4: a8c163f7     	ldp	x23, x24, [sp], #16
    2ae8: a8c16bf9     	ldp	x25, x26, [sp], #16
    2aec: a8c173fb     	ldp	x27, x28, [sp], #16
    2af0: a8c17bfd     	ldp	x29, x30, [sp], #16
    2af4: d65f0fff     	retab
    2af8: f94273e0     	ldr	x0, [sp, #1248]
    2afc: d28001e1     	mov	x1, #15
    2b00: 911483ff     	add	sp, sp, #1312
    2b04: a8c153f3     	ldp	x19, x20, [sp], #16
    2b08: a8c15bf5     	ldp	x21, x22, [sp], #16
    2b0c: a8c163f7     	ldp	x23, x24, [sp], #16
    2b10: a8c16bf9     	ldp	x25, x26, [sp], #16
    2b14: a8c173fb     	ldp	x27, x28, [sp], #16
    2b18: a8c17bfd     	ldp	x29, x30, [sp], #16
    2b1c: d65f0fff     	retab
    2b20: d2800201     	mov	x1, #16
    2b24: f94273e0     	ldr	x0, [sp, #1248]
    2b28: 911483ff     	add	sp, sp, #1312
    2b2c: a8c153f3     	ldp	x19, x20, [sp], #16
    2b30: a8c15bf5     	ldp	x21, x22, [sp], #16
    2b34: a8c163f7     	ldp	x23, x24, [sp], #16
    2b38: a8c16bf9     	ldp	x25, x26, [sp], #16
    2b3c: a8c173fb     	ldp	x27, x28, [sp], #16
    2b40: a8c17bfd     	ldp	x29, x30, [sp], #16
    2b44: d65f0fff     	retab
    2b48: 1400000a     	b	0x2b70 <_mech_compact_closed_v2+0x1970>
    2b4c: d2800c01     	mov	x1, #96
    2b50: 911483ff     	add	sp, sp, #1312
    2b54: a8c153f3     	ldp	x19, x20, [sp], #16
    2b58: a8c15bf5     	ldp	x21, x22, [sp], #16
    2b5c: a8c163f7     	ldp	x23, x24, [sp], #16
    2b60: a8c16bf9     	ldp	x25, x26, [sp], #16
    2b64: a8c173fb     	ldp	x27, x28, [sp], #16
    2b68: a8c17bfd     	ldp	x29, x30, [sp], #16
    2b6c: d65f0fff     	retab
    2b70: d2800bc1     	mov	x1, #94
    2b74: 911483ff     	add	sp, sp, #1312
    2b78: a8c153f3     	ldp	x19, x20, [sp], #16
    2b7c: a8c15bf5     	ldp	x21, x22, [sp], #16
    2b80: a8c163f7     	ldp	x23, x24, [sp], #16
    2b84: a8c16bf9     	ldp	x25, x26, [sp], #16
    2b88: a8c173fb     	ldp	x27, x28, [sp], #16
    2b8c: a8c17bfd     	ldp	x29, x30, [sp], #16
    2b90: d65f0fff     	retab
    2b94: 14000017     	b	0x2bf0 <_mech_compact_closed_v2+0x19f0>
    2b98: d2800e01     	mov	x1, #112
    2b9c: 911483ff     	add	sp, sp, #1312
    2ba0: a8c153f3     	ldp	x19, x20, [sp], #16
    2ba4: a8c15bf5     	ldp	x21, x22, [sp], #16
    2ba8: a8c163f7     	ldp	x23, x24, [sp], #16
    2bac: a8c16bf9     	ldp	x25, x26, [sp], #16
    2bb0: a8c173fb     	ldp	x27, x28, [sp], #16
    2bb4: a8c17bfd     	ldp	x29, x30, [sp], #16
    2bb8: d65f0fff     	retab
    2bbc: 5292602c     	mov	w12, #37633
    2bc0: 72a0002c     	movk	w12, #1, lsl #16
    2bc4: eb0c001f     	cmp	x0, x12
    2bc8: f94273e2     	ldr	x2, [sp, #1248]
    2bcc: 9a800040     	csel	x0, x2, x0, eq
    2bd0: 911483ff     	add	sp, sp, #1312
    2bd4: a8c153f3     	ldp	x19, x20, [sp], #16
    2bd8: a8c15bf5     	ldp	x21, x22, [sp], #16
    2bdc: a8c163f7     	ldp	x23, x24, [sp], #16
    2be0: a8c16bf9     	ldp	x25, x26, [sp], #16
    2be4: a8c173fb     	ldp	x27, x28, [sp], #16
    2be8: a8c17bfd     	ldp	x29, x30, [sp], #16
    2bec: d65f0fff     	retab
    2bf0: d2800081     	mov	x1, #4
    2bf4: 911483ff     	add	sp, sp, #1312
    2bf8: a8c153f3     	ldp	x19, x20, [sp], #16
    2bfc: a8c15bf5     	ldp	x21, x22, [sp], #16
    2c00: a8c163f7     	ldp	x23, x24, [sp], #16
    2c04: a8c16bf9     	ldp	x25, x26, [sp], #16
    2c08: a8c173fb     	ldp	x27, x28, [sp], #16
    2c0c: a8c17bfd     	ldp	x29, x30, [sp], #16
    2c10: d65f0fff     	retab
    2c14: d2800401     	mov	x1, #32
    2c18: 911483ff     	add	sp, sp, #1312
    2c1c: a8c153f3     	ldp	x19, x20, [sp], #16
    2c20: a8c15bf5     	ldp	x21, x22, [sp], #16
    2c24: a8c163f7     	ldp	x23, x24, [sp], #16
    2c28: a8c16bf9     	ldp	x25, x26, [sp], #16
    2c2c: a8c173fb     	ldp	x27, x28, [sp], #16
    2c30: a8c17bfd     	ldp	x29, x30, [sp], #16
    2c34: d65f0fff     	retab
    2c38: d2800461     	mov	x1, #35
    2c3c: 911483ff     	add	sp, sp, #1312
    2c40: a8c153f3     	ldp	x19, x20, [sp], #16
    2c44: a8c15bf5     	ldp	x21, x22, [sp], #16
    2c48: a8c163f7     	ldp	x23, x24, [sp], #16
    2c4c: a8c16bf9     	ldp	x25, x26, [sp], #16
    2c50: a8c173fb     	ldp	x27, x28, [sp], #16
    2c54: a8c17bfd     	ldp	x29, x30, [sp], #16
    2c58: d65f0fff     	retab
    2c5c: d2800421     	mov	x1, #33
    2c60: 911483ff     	add	sp, sp, #1312
    2c64: a8c153f3     	ldp	x19, x20, [sp], #16
    2c68: a8c15bf5     	ldp	x21, x22, [sp], #16
    2c6c: a8c163f7     	ldp	x23, x24, [sp], #16
    2c70: a8c16bf9     	ldp	x25, x26, [sp], #16
    2c74: a8c173fb     	ldp	x27, x28, [sp], #16
    2c78: a8c17bfd     	ldp	x29, x30, [sp], #16
    2c7c: d65f0fff     	retab
    2c80: 1400000b     	b	0x2cac <_mech_compact_closed_v2+0x1aac>
    2c84: f94273e0     	ldr	x0, [sp, #1248]
    2c88: d2800601     	mov	x1, #48
    2c8c: 911483ff     	add	sp, sp, #1312
    2c90: a8c153f3     	ldp	x19, x20, [sp], #16
    2c94: a8c15bf5     	ldp	x21, x22, [sp], #16
    2c98: a8c163f7     	ldp	x23, x24, [sp], #16
    2c9c: a8c16bf9     	ldp	x25, x26, [sp], #16
    2ca0: a8c173fb     	ldp	x27, x28, [sp], #16
    2ca4: a8c17bfd     	ldp	x29, x30, [sp], #16
    2ca8: d65f0fff     	retab
    2cac: d28005e1     	mov	x1, #47
    2cb0: 911483ff     	add	sp, sp, #1312
    2cb4: a8c153f3     	ldp	x19, x20, [sp], #16
    2cb8: a8c15bf5     	ldp	x21, x22, [sp], #16
    2cbc: a8c163f7     	ldp	x23, x24, [sp], #16
    2cc0: a8c16bf9     	ldp	x25, x26, [sp], #16
    2cc4: a8c173fb     	ldp	x27, x28, [sp], #16
    2cc8: a8c17bfd     	ldp	x29, x30, [sp], #16
    2ccc: d65f0fff     	retab
    2cd0: d28004c1     	mov	x1, #38
    2cd4: f94273e0     	ldr	x0, [sp, #1248]
    2cd8: 911483ff     	add	sp, sp, #1312
    2cdc: a8c153f3     	ldp	x19, x20, [sp], #16
    2ce0: a8c15bf5     	ldp	x21, x22, [sp], #16
    2ce4: a8c163f7     	ldp	x23, x24, [sp], #16
    2ce8: a8c16bf9     	ldp	x25, x26, [sp], #16
    2cec: a8c173fb     	ldp	x27, x28, [sp], #16
    2cf0: a8c17bfd     	ldp	x29, x30, [sp], #16
    2cf4: d65f0fff     	retab
    2cf8: d2800521     	mov	x1, #41
    2cfc: f94263e0     	ldr	x0, [sp, #1216]
    2d00: 911483ff     	add	sp, sp, #1312
    2d04: a8c153f3     	ldp	x19, x20, [sp], #16
    2d08: a8c15bf5     	ldp	x21, x22, [sp], #16
    2d0c: a8c163f7     	ldp	x23, x24, [sp], #16
    2d10: a8c16bf9     	ldp	x25, x26, [sp], #16
    2d14: a8c173fb     	ldp	x27, x28, [sp], #16
    2d18: a8c17bfd     	ldp	x29, x30, [sp], #16
    2d1c: d65f0fff     	retab
    2d20: d2800541     	mov	x1, #42
    2d24: f94273e0     	ldr	x0, [sp, #1248]
    2d28: 911483ff     	add	sp, sp, #1312
    2d2c: a8c153f3     	ldp	x19, x20, [sp], #16
    2d30: a8c15bf5     	ldp	x21, x22, [sp], #16
    2d34: a8c163f7     	ldp	x23, x24, [sp], #16
    2d38: a8c16bf9     	ldp	x25, x26, [sp], #16
    2d3c: a8c173fb     	ldp	x27, x28, [sp], #16
    2d40: a8c17bfd     	ldp	x29, x30, [sp], #16
    2d44: d65f0fff     	retab
    2d48: d2800561     	mov	x1, #43
    2d4c: f94273e0     	ldr	x0, [sp, #1248]
    2d50: 911483ff     	add	sp, sp, #1312
    2d54: a8c153f3     	ldp	x19, x20, [sp], #16
    2d58: a8c15bf5     	ldp	x21, x22, [sp], #16
    2d5c: a8c163f7     	ldp	x23, x24, [sp], #16
    2d60: a8c16bf9     	ldp	x25, x26, [sp], #16
    2d64: a8c173fb     	ldp	x27, x28, [sp], #16
    2d68: a8c17bfd     	ldp	x29, x30, [sp], #16
    2d6c: d65f0fff     	retab
    2d70: f94263e0     	ldr	x0, [sp, #1216]
    2d74: 17fffd4c     	b	0x22a4 <_mech_compact_closed_v2+0x10a4>
    2d78: d28005a1     	mov	x1, #45
    2d7c: 911483ff     	add	sp, sp, #1312
    2d80: a8c153f3     	ldp	x19, x20, [sp], #16
    2d84: a8c15bf5     	ldp	x21, x22, [sp], #16
    2d88: a8c163f7     	ldp	x23, x24, [sp], #16
    2d8c: a8c16bf9     	ldp	x25, x26, [sp], #16
    2d90: a8c173fb     	ldp	x27, x28, [sp], #16
    2d94: a8c17bfd     	ldp	x29, x30, [sp], #16
    2d98: d65f0fff     	retab
    2d9c: d2800621     	mov	x1, #49
    2da0: f94273e0     	ldr	x0, [sp, #1248]
    2da4: 911483ff     	add	sp, sp, #1312
    2da8: a8c153f3     	ldp	x19, x20, [sp], #16
    2dac: a8c15bf5     	ldp	x21, x22, [sp], #16
    2db0: a8c163f7     	ldp	x23, x24, [sp], #16
    2db4: a8c16bf9     	ldp	x25, x26, [sp], #16
    2db8: a8c173fb     	ldp	x27, x28, [sp], #16
    2dbc: a8c17bfd     	ldp	x29, x30, [sp], #16
    2dc0: d65f0fff     	retab
    2dc4: d28006a1     	mov	x1, #53
    2dc8: 911483ff     	add	sp, sp, #1312
    2dcc: a8c153f3     	ldp	x19, x20, [sp], #16
    2dd0: a8c15bf5     	ldp	x21, x22, [sp], #16
    2dd4: a8c163f7     	ldp	x23, x24, [sp], #16
    2dd8: a8c16bf9     	ldp	x25, x26, [sp], #16
    2ddc: a8c173fb     	ldp	x27, x28, [sp], #16
    2de0: a8c17bfd     	ldp	x29, x30, [sp], #16
    2de4: d65f0fff     	retab
    2de8: d2800701     	mov	x1, #56
    2dec: 911483ff     	add	sp, sp, #1312
    2df0: a8c153f3     	ldp	x19, x20, [sp], #16
    2df4: a8c15bf5     	ldp	x21, x22, [sp], #16
    2df8: a8c163f7     	ldp	x23, x24, [sp], #16
    2dfc: a8c16bf9     	ldp	x25, x26, [sp], #16
    2e00: a8c173fb     	ldp	x27, x28, [sp], #16
    2e04: a8c17bfd     	ldp	x29, x30, [sp], #16
    2e08: d65f0fff     	retab
    2e0c: aa1903e1     	mov	x1, x25
    2e10: b5ffc501     	cbnz	x1, 0x26b0 <_mech_compact_closed_v2+0x14b0>
    2e14: 17fffe2c     	b	0x26c4 <_mech_compact_closed_v2+0x14c4>
    2e18: d2800741     	mov	x1, #58
    2e1c: 911483ff     	add	sp, sp, #1312
    2e20: a8c153f3     	ldp	x19, x20, [sp], #16
    2e24: a8c15bf5     	ldp	x21, x22, [sp], #16
    2e28: a8c163f7     	ldp	x23, x24, [sp], #16
    2e2c: a8c16bf9     	ldp	x25, x26, [sp], #16
    2e30: a8c173fb     	ldp	x27, x28, [sp], #16
    2e34: a8c17bfd     	ldp	x29, x30, [sp], #16
    2e38: d65f0fff     	retab
    2e3c: d28006c1     	mov	x1, #54
    2e40: 911483ff     	add	sp, sp, #1312
    2e44: a8c153f3     	ldp	x19, x20, [sp], #16
    2e48: a8c15bf5     	ldp	x21, x22, [sp], #16
    2e4c: a8c163f7     	ldp	x23, x24, [sp], #16
    2e50: a8c16bf9     	ldp	x25, x26, [sp], #16
    2e54: a8c173fb     	ldp	x27, x28, [sp], #16
    2e58: a8c17bfd     	ldp	x29, x30, [sp], #16
    2e5c: d65f0fff     	retab
    2e60: f9421fe0     	ldr	x0, [sp, #1080]
    2e64: 14000006     	b	0x2e7c <_mech_compact_closed_v2+0x1c7c>
    2e68: f9421fe0     	ldr	x0, [sp, #1080]
    2e6c: 14000004     	b	0x2e7c <_mech_compact_closed_v2+0x1c7c>
    2e70: f9421fe0     	ldr	x0, [sp, #1080]
    2e74: 14000002     	b	0x2e7c <_mech_compact_closed_v2+0x1c7c>
    2e78: f9421fe0     	ldr	x0, [sp, #1080]
    2e7c: d2800b01     	mov	x1, #88
    2e80: 911483ff     	add	sp, sp, #1312
    2e84: a8c153f3     	ldp	x19, x20, [sp], #16
    2e88: a8c15bf5     	ldp	x21, x22, [sp], #16
    2e8c: a8c163f7     	ldp	x23, x24, [sp], #16
    2e90: a8c16bf9     	ldp	x25, x26, [sp], #16
    2e94: a8c173fb     	ldp	x27, x28, [sp], #16
    2e98: a8c17bfd     	ldp	x29, x30, [sp], #16
    2e9c: d65f0fff     	retab
    2ea0: d2800b21     	mov	x1, #89
    2ea4: f94263e0     	ldr	x0, [sp, #1216]
    2ea8: 911483ff     	add	sp, sp, #1312
    2eac: a8c153f3     	ldp	x19, x20, [sp], #16
    2eb0: a8c15bf5     	ldp	x21, x22, [sp], #16
    2eb4: a8c163f7     	ldp	x23, x24, [sp], #16
    2eb8: a8c16bf9     	ldp	x25, x26, [sp], #16
    2ebc: a8c173fb     	ldp	x27, x28, [sp], #16
    2ec0: a8c17bfd     	ldp	x29, x30, [sp], #16
    2ec4: d65f0fff     	retab
    2ec8: d2800761     	mov	x1, #59
    2ecc: f94273e0     	ldr	x0, [sp, #1248]
    2ed0: 911483ff     	add	sp, sp, #1312
    2ed4: a8c153f3     	ldp	x19, x20, [sp], #16
    2ed8: a8c15bf5     	ldp	x21, x22, [sp], #16
    2edc: a8c163f7     	ldp	x23, x24, [sp], #16
    2ee0: a8c16bf9     	ldp	x25, x26, [sp], #16
    2ee4: a8c173fb     	ldp	x27, x28, [sp], #16
    2ee8: a8c17bfd     	ldp	x29, x30, [sp], #16
    2eec: d65f0fff     	retab
    2ef0: d2800a61     	mov	x1, #83
    2ef4: f94273e0     	ldr	x0, [sp, #1248]
    2ef8: 911483ff     	add	sp, sp, #1312
    2efc: a8c153f3     	ldp	x19, x20, [sp], #16
    2f00: a8c15bf5     	ldp	x21, x22, [sp], #16
    2f04: a8c163f7     	ldp	x23, x24, [sp], #16
    2f08: a8c16bf9     	ldp	x25, x26, [sp], #16
    2f0c: a8c173fb     	ldp	x27, x28, [sp], #16
    2f10: a8c17bfd     	ldp	x29, x30, [sp], #16
    2f14: d65f0fff     	retab
    2f18: d2800861     	mov	x1, #67
    2f1c: f94273e0     	ldr	x0, [sp, #1248]
    2f20: 911483ff     	add	sp, sp, #1312
    2f24: a8c153f3     	ldp	x19, x20, [sp], #16
    2f28: a8c15bf5     	ldp	x21, x22, [sp], #16
    2f2c: a8c163f7     	ldp	x23, x24, [sp], #16
    2f30: a8c16bf9     	ldp	x25, x26, [sp], #16
    2f34: a8c173fb     	ldp	x27, x28, [sp], #16
    2f38: a8c17bfd     	ldp	x29, x30, [sp], #16
    2f3c: d65f0fff     	retab
    2f40: d2800881     	mov	x1, #68
    2f44: f94263e0     	ldr	x0, [sp, #1216]
    2f48: 911483ff     	add	sp, sp, #1312
    2f4c: a8c153f3     	ldp	x19, x20, [sp], #16
    2f50: a8c15bf5     	ldp	x21, x22, [sp], #16
    2f54: a8c163f7     	ldp	x23, x24, [sp], #16
    2f58: a8c16bf9     	ldp	x25, x26, [sp], #16
    2f5c: a8c173fb     	ldp	x27, x28, [sp], #16
    2f60: a8c17bfd     	ldp	x29, x30, [sp], #16
    2f64: d65f0fff     	retab
    2f68: d28008a1     	mov	x1, #69
    2f6c: f94273e0     	ldr	x0, [sp, #1248]
    2f70: 911483ff     	add	sp, sp, #1312
    2f74: a8c153f3     	ldp	x19, x20, [sp], #16
    2f78: a8c15bf5     	ldp	x21, x22, [sp], #16
    2f7c: a8c163f7     	ldp	x23, x24, [sp], #16
    2f80: a8c16bf9     	ldp	x25, x26, [sp], #16
    2f84: a8c173fb     	ldp	x27, x28, [sp], #16
    2f88: a8c17bfd     	ldp	x29, x30, [sp], #16
    2f8c: d65f0fff     	retab
    2f90: aa1803f6     	mov	x22, x24
    2f94: f94263e0     	ldr	x0, [sp, #1216]
    2f98: 17fffe7b     	b	0x2984 <_mech_compact_closed_v2+0x1784>
    2f9c: f94263e0     	ldr	x0, [sp, #1216]
    2fa0: 14000002     	b	0x2fa8 <_mech_compact_closed_v2+0x1da8>
    2fa4: f94263e0     	ldr	x0, [sp, #1216]
    2fa8: d2800ac1     	mov	x1, #86
    2fac: 911483ff     	add	sp, sp, #1312
    2fb0: a8c153f3     	ldp	x19, x20, [sp], #16
    2fb4: a8c15bf5     	ldp	x21, x22, [sp], #16
    2fb8: a8c163f7     	ldp	x23, x24, [sp], #16
    2fbc: a8c16bf9     	ldp	x25, x26, [sp], #16
    2fc0: a8c173fb     	ldp	x27, x28, [sp], #16
    2fc4: a8c17bfd     	ldp	x29, x30, [sp], #16
    2fc8: d65f0fff     	retab
