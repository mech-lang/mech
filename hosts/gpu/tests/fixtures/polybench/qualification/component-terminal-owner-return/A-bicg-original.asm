
/private/tmp/mech-polybench-optimization/mvt-terminal-owner-release/full-baseline/entry/bicg/original/entry.o:	file format mach-o arm64

Disassembly of section __TEXT,__text:

0000000000000000 <_mech_compact_closed_v2>:
       0: d503237f     	pacibsp
       4: a9bf7bfd     	stp	x29, x30, [sp, #-16]!
       8: 910003fd     	mov	x29, sp
       c: a9bf73fb     	stp	x27, x28, [sp, #-16]!
      10: a9bf6bf9     	stp	x25, x26, [sp, #-16]!
      14: a9bf63f7     	stp	x23, x24, [sp, #-16]!
      18: a9bf5bf5     	stp	x21, x22, [sp, #-16]!
      1c: a9bf53f3     	stp	x19, x20, [sp, #-16]!
      20: 6dbf27e8     	stp	d8, d9, [sp, #-16]!
      24: d10443ff     	sub	sp, sp, #272
      28: aa0203fa     	mov	x26, x2
      2c: f80603e0     	stur	x0, [sp, #96]
      30: f9400035     	ldr	x21, [x1]
      34: f9400420     	ldr	x0, [x1, #8]
      38: f90087e0     	str	x0, [sp, #264]
      3c: f9400820     	ldr	x0, [x1, #16]
      40: f80703e0     	stur	x0, [sp, #112]
      44: f9400c33     	ldr	x19, [x1, #24]
      48: f9401034     	ldr	x20, [x1, #32]
      4c: f9401420     	ldr	x0, [x1, #40]
      50: f90083e0     	str	x0, [sp, #256]
      54: f9401837     	ldr	x23, [x1, #48]
      58: f9401c3c     	ldr	x28, [x1, #56]
      5c: f9402020     	ldr	x0, [x1, #64]
      60: f80683e0     	stur	x0, [sp, #104]
      64: f940243b     	ldr	x27, [x1, #72]
      68: f9402838     	ldr	x24, [x1, #80]
      6c: f9402c20     	ldr	x0, [x1, #88]
      70: f80f83e0     	stur	x0, [sp, #248]
      74: f9403036     	ldr	x22, [x1, #96]
      78: f9403420     	ldr	x0, [x1, #104]
      7c: f80f03e0     	stur	x0, [sp, #240]
      80: f9403820     	ldr	x0, [x1, #112]
      84: f80e83e0     	stur	x0, [sp, #232]
      88: f9403c20     	ldr	x0, [x1, #120]
      8c: f80e03e0     	stur	x0, [sp, #224]
      90: f9404039     	ldr	x25, [x1, #128]
      94: f9404421     	ldr	x1, [x1, #136]
      98: f80d83e1     	stur	x1, [sp, #216]
      9c: 90000001     	adrp	x1, 0x0 <_mech_compact_closed_v2+0x9c>
		000000000000009c:  ARM64_RELOC_GOT_LOAD_PAGE21	_mech_compact_requires_source_allocations
      a0: f9400021     	ldr	x1, [x1]
		00000000000000a0:  ARM64_RELOC_GOT_LOAD_PAGEOFF12	_mech_compact_requires_source_allocations
      a4: f84603e0     	ldur	x0, [sp, #96]
      a8: d63f0020     	blr	x1
      ac: b4000060     	cbz	x0, 0xb8 <_mech_compact_closed_v2+0xb8>
      b0: f94083e1     	ldr	x1, [sp, #256]
      b4: 14000384     	b	0xec4 <_mech_compact_closed_v2+0xec4>
      b8: 9b147e61     	mul	x1, x19, x20
      bc: 9bd47e62     	umulh	x2, x19, x20
      c0: f100005f     	cmp	x2, #0
      c4: 9a9f07e5     	cset	x5, ne
      c8: 53001ca3     	uxtb	w3, w5
      cc: 7100007f     	cmp	w3, #0
      d0: 5400dce1     	b.ne	0x1c6c <_mech_compact_closed_v2+0x1c6c>
      d4: 92fe0006     	mov	x6, #1152921504606846975
      d8: f94087e0     	ldr	x0, [sp, #264]
      dc: eb00003f     	cmp	x1, x0
      e0: f84703ef     	ldur	x15, [sp, #112]
      e4: fa4f0002     	ccmp	x0, x15, #2, eq
      e8: fa469002     	ccmp	x0, x6, #2, ls
      ec: 5400dc08     	b.hi	0x1c6c <_mech_compact_closed_v2+0x1c6c>
      f0: d37df00b     	lsl	x11, x0, #3
      f4: ab0b02aa     	adds	x10, x21, x11
      f8: 9a9f37ec     	cset	x12, hs
      fc: f100001f     	cmp	x0, #0
     100: 9a9f17ed     	cset	x13, eq
     104: f10002bf     	cmp	x21, #0
     108: 9a9f07ee     	cset	x14, ne
     10c: 2a0e01ad     	orr	w13, w13, w14
     110: 92400aae     	and	x14, x21, #0x7
     114: f10001df     	cmp	x14, #0
     118: 9a9f17ee     	cset	x14, eq
     11c: 0a0e01ae     	and	w14, w13, w14
     120: 53001d8d     	uxtb	w13, w12
     124: 710001bf     	cmp	w13, #0
     128: 9a9f17e0     	cset	x0, eq
     12c: 0a0001cf     	and	w15, w14, w0
     130: 53001def     	uxtb	w15, w15
     134: b400d9cf     	cbz	x15, 0x1c6c <_mech_compact_closed_v2+0x1c6c>
     138: f94083e1     	ldr	x1, [sp, #256]
     13c: f100003f     	cmp	x1, #0
     140: 54006cc1     	b.ne	0xed8 <_mech_compact_closed_v2+0xed8>
     144: 9b187f60     	mul	x0, x27, x24
     148: 9bd87f61     	umulh	x1, x27, x24
     14c: f100003f     	cmp	x1, #0
     150: 9a9f07e1     	cset	x1, ne
     154: 53001c21     	uxtb	w1, w1
     158: 7100003f     	cmp	w1, #0
     15c: 5400d881     	b.ne	0x1c6c <_mech_compact_closed_v2+0x1c6c>
     160: 92fe0001     	mov	x1, #1152921504606846975
     164: eb1c001f     	cmp	x0, x28
     168: f84683e0     	ldur	x0, [sp, #104]
     16c: fa400382     	ccmp	x28, x0, #2, eq
     170: fa419382     	ccmp	x28, x1, #2, ls
     174: 5400d7c8     	b.hi	0x1c6c <_mech_compact_closed_v2+0x1c6c>
     178: d37df380     	lsl	x0, x28, #3
     17c: ab0002e0     	adds	x0, x23, x0
     180: 9a9f37e0     	cset	x0, hs
     184: f100039f     	cmp	x28, #0
     188: 9a9f17e1     	cset	x1, eq
     18c: f10002ff     	cmp	x23, #0
     190: 9a9f07e2     	cset	x2, ne
     194: 2a020021     	orr	w1, w1, w2
     198: 92400ae2     	and	x2, x23, #0x7
     19c: f100005f     	cmp	x2, #0
     1a0: 9a9f17e2     	cset	x2, eq
     1a4: 0a020021     	and	w1, w1, w2
     1a8: 53001c00     	uxtb	w0, w0
     1ac: 7100001f     	cmp	w0, #0
     1b0: 9a9f17e0     	cset	x0, eq
     1b4: 0a000020     	and	w0, w1, w0
     1b8: 53001c00     	uxtb	w0, w0
     1bc: b400d580     	cbz	x0, 0x1c6c <_mech_compact_closed_v2+0x1c6c>
     1c0: f84f83e1     	ldur	x1, [sp, #248]
     1c4: f100003f     	cmp	x1, #0
     1c8: 5400d521     	b.ne	0x1c6c <_mech_compact_closed_v2+0x1c6c>
     1cc: f84e03e0     	ldur	x0, [sp, #224]
     1d0: 9b197c01     	mul	x1, x0, x25
     1d4: 9bd97c02     	umulh	x2, x0, x25
     1d8: f100005f     	cmp	x2, #0
     1dc: 9a9f07e2     	cset	x2, ne
     1e0: 53001c42     	uxtb	w2, w2
     1e4: 7100005f     	cmp	w2, #0
     1e8: 5400d421     	b.ne	0x1c6c <_mech_compact_closed_v2+0x1c6c>
     1ec: 92fe0003     	mov	x3, #1152921504606846975
     1f0: f84f03e2     	ldur	x2, [sp, #240]
     1f4: eb02003f     	cmp	x1, x2
     1f8: f84e83e1     	ldur	x1, [sp, #232]
     1fc: fa410042     	ccmp	x2, x1, #2, eq
     200: fa439042     	ccmp	x2, x3, #2, ls
     204: 5400d348     	b.hi	0x1c6c <_mech_compact_closed_v2+0x1c6c>
     208: d37df041     	lsl	x1, x2, #3
     20c: ab0102c1     	adds	x1, x22, x1
     210: 9a9f37e1     	cset	x1, hs
     214: f100005f     	cmp	x2, #0
     218: 9a9f17e2     	cset	x2, eq
     21c: f10002df     	cmp	x22, #0
     220: 9a9f07e3     	cset	x3, ne
     224: 2a030042     	orr	w2, w2, w3
     228: 92400ac3     	and	x3, x22, #0x7
     22c: f100007f     	cmp	x3, #0
     230: 9a9f17e3     	cset	x3, eq
     234: 0a030042     	and	w2, w2, w3
     238: 53001c21     	uxtb	w1, w1
     23c: 7100003f     	cmp	w1, #0
     240: 9a9f17e1     	cset	x1, eq
     244: 0a010041     	and	w1, w2, w1
     248: 53001c21     	uxtb	w1, w1
     24c: b400d101     	cbz	x1, 0x1c6c <_mech_compact_closed_v2+0x1c6c>
     250: f84d83e1     	ldur	x1, [sp, #216]
     254: f100003f     	cmp	x1, #0
     258: 5400d0a1     	b.ne	0x1c6c <_mech_compact_closed_v2+0x1c6c>
     25c: f100027f     	cmp	x19, #0
     260: 5400d060     	b.eq	0x1c6c <_mech_compact_closed_v2+0x1c6c>
     264: f100029f     	cmp	x20, #0
     268: 5400d020     	b.eq	0x1c6c <_mech_compact_closed_v2+0x1c6c>
     26c: eb13037f     	cmp	x27, x19
     270: 5400cfe1     	b.ne	0x1c6c <_mech_compact_closed_v2+0x1c6c>
     274: f100071f     	cmp	x24, #1
     278: 5400cfa1     	b.ne	0x1c6c <_mech_compact_closed_v2+0x1c6c>
     27c: eb14001f     	cmp	x0, x20
     280: 5400cf61     	b.ne	0x1c6c <_mech_compact_closed_v2+0x1c6c>
     284: f100073f     	cmp	x25, #1
     288: 5400cf21     	b.ne	0x1c6c <_mech_compact_closed_v2+0x1c6c>
     28c: 9100c3e3     	add	x3, sp, #48
     290: 9000000b     	adrp	x11, 0x0 <_mech_compact_closed_v2+0x290>
		0000000000000290:  ARM64_RELOC_GOT_LOAD_PAGE21	_mech_compact_allocate_inline_f64_output_pair
     294: f940016b     	ldr	x11, [x11]
		0000000000000294:  ARM64_RELOC_GOT_LOAD_PAGEOFF12	_mech_compact_allocate_inline_f64_output_pair
     298: f84603e0     	ldur	x0, [sp, #96]
     29c: aa1403e1     	mov	x1, x20
     2a0: aa1303e2     	mov	x2, x19
     2a4: d63f0160     	blr	x11
     2a8: b500ce20     	cbnz	x0, 0x1c6c <_mech_compact_closed_v2+0x1c6c>
     2ac: f84303e0     	ldur	x0, [sp, #48]
     2b0: f84383ef     	ldur	x15, [sp, #56]
     2b4: f84403ee     	ldur	x14, [sp, #64]
     2b8: f84483ed     	ldur	x13, [sp, #72]
     2bc: d29999a1     	mov	x1, #52429
     2c0: f2b99981     	movk	x1, #52428, lsl #16
     2c4: f2d99981     	movk	x1, #52428, lsl #32
     2c8: f2f99981     	movk	x1, #52428, lsl #48
     2cc: 9bc17e81     	umulh	x1, x20, x1
     2d0: d343fc21     	lsr	x1, x1, #3
     2d4: d2800142     	mov	x2, #10
     2d8: 9b027c22     	mul	x2, x1, x2
     2dc: d2800043     	mov	x3, #2
     2e0: 92400264     	and	x4, x19, #0x1
     2e4: d2800005     	mov	x5, #0
     2e8: eb14005f     	cmp	x2, x20
     2ec: fa430020     	ccmp	x1, x3, #0, eq
     2f0: fa452080     	ccmp	x4, x5, #0, hs
     2f4: 54004120     	b.eq	0xb18 <_mech_compact_closed_v2+0xb18>
     2f8: d2955561     	mov	x1, #43691
     2fc: f2b55541     	movk	x1, #43690, lsl #16
     300: f2d55541     	movk	x1, #43690, lsl #32
     304: f2f55541     	movk	x1, #43690, lsl #48
     308: 9bc17e61     	umulh	x1, x19, x1
     30c: d2800042     	mov	x2, #2
     310: d342fc26     	lsr	x6, x1, #2
     314: d28000c1     	mov	x1, #6
     318: 9b017cc4     	mul	x4, x6, x1
     31c: 92400285     	and	x5, x20, #0x1
     320: d2800007     	mov	x7, #0
     324: d2800069     	mov	x9, #3
     328: 9280000a     	mov	x10, #-1
     32c: 9b0928c1     	madd	x1, x6, x9, x10
     330: 8b130263     	add	x3, x19, x19
     334: 9b010e88     	madd	x8, x20, x1, x3
     338: d343fe83     	lsr	x3, x20, #3
     33c: d341fe81     	lsr	x1, x20, #1
     340: 9240042b     	and	x11, x1, #0x3
     344: 8b0b006b     	add	x11, x3, x11
     348: 9b092969     	madd	x9, x11, x9, x10
     34c: 8b14028a     	add	x10, x20, x20
     350: 9b092a69     	madd	x9, x19, x9, x10
     354: eb13009f     	cmp	x4, x19
     358: fa4700a0     	ccmp	x5, x7, #0, eq
     35c: fa4200c0     	ccmp	x6, x2, #0, eq
     360: fa492102     	ccmp	x8, x9, #2, hs
     364: 54002cc3     	b.lo	0x8fc <_mech_compact_closed_v2+0x8fc>
     368: b5000643     	cbnz	x3, 0x430 <_mech_compact_closed_v2+0x430>
     36c: f1000a9f     	cmp	x20, #2
     370: 540002e2     	b.hs	0x3cc <_mech_compact_closed_v2+0x3cc>
     374: fd4002d9     	ldr	d25, [x22]
     378: 0f000400     	movi.2s	v0, #0
     37c: aa1303e1     	mov	x1, x19
     380: aa1703e2     	mov	x2, x23
     384: aa0e03e3     	mov	x3, x14
     388: aa1503e4     	mov	x4, x21
     38c: fd40005a     	ldr	d26, [x2]
     390: fd40009b     	ldr	d27, [x4]
     394: 1e790b7c     	fmul	d28, d27, d25
     398: 0f00041d     	movi.2s	v29, #0
     39c: 1e7c2bbc     	fadd	d28, d29, d28
     3a0: fd00007c     	str	d28, [x3]
     3a4: d1000421     	sub	x1, x1, #1
     3a8: 8b140c84     	add	x4, x4, x20, lsl #3
     3ac: 91002063     	add	x3, x3, #8
     3b0: 91002042     	add	x2, x2, #8
     3b4: 1e7a0b7b     	fmul	d27, d27, d26
     3b8: 1e7b2800     	fadd	d0, d0, d27
     3bc: b5fffe81     	cbnz	x1, 0x38c <_mech_compact_closed_v2+0x38c>
     3c0: fd000000     	str	d0, [x0]
     3c4: d2800021     	mov	x1, #1
     3c8: 14000098     	b	0x628 <_mech_compact_closed_v2+0x628>
     3cc: 3dc002df     	ldr	q31, [x22]
     3d0: 4f00e400     	movi.16b	v0, #0
     3d4: 0f000401     	movi.2s	v1, #0
     3d8: aa1303e1     	mov	x1, x19
     3dc: aa1703e2     	mov	x2, x23
     3e0: aa0e03e3     	mov	x3, x14
     3e4: aa1503e4     	mov	x4, x21
     3e8: fd400042     	ldr	d2, [x2]
     3ec: 3dc00083     	ldr	q3, [x4]
     3f0: 6e7fdc64     	fmul.2d	v4, v3, v31
     3f4: 1e642825     	fadd	d5, d1, d4
     3f8: 5e180484     	mov	d4, v4[1]
     3fc: 1e6428a4     	fadd	d4, d5, d4
     400: fd000064     	str	d4, [x3]
     404: d1000421     	sub	x1, x1, #1
     408: 8b140c84     	add	x4, x4, x20, lsl #3
     40c: 91002063     	add	x3, x3, #8
     410: 91002042     	add	x2, x2, #8
     414: 4e080442     	dup.2d	v2, v2[0]
     418: 6e62dc62     	fmul.2d	v2, v3, v2
     41c: 4e62d400     	fadd.2d	v0, v0, v2
     420: b5fffe41     	cbnz	x1, 0x3e8 <_mech_compact_closed_v2+0x3e8>
     424: 3d800000     	str	q0, [x0]
     428: d2800041     	mov	x1, #2
     42c: 1400007f     	b	0x628 <_mech_compact_closed_v2+0x628>
     430: 3dc002d0     	ldr	q16, [x22]
     434: 3dc006c7     	ldr	q7, [x22, #16]
     438: 3dc00ac6     	ldr	q6, [x22, #32]
     43c: 3dc00ec5     	ldr	q5, [x22, #48]
     440: d341fe61     	lsr	x1, x19, #1
     444: 4f00e400     	movi.16b	v0, #0
     448: d37df282     	lsl	x2, x20, #3
     44c: b4000141     	cbz	x1, 0x474 <_mech_compact_closed_v2+0x474>
     450: aa0e03e4     	mov	x4, x14
     454: aa1703e5     	mov	x5, x23
     458: aa0103e6     	mov	x6, x1
     45c: aa1503e7     	mov	x7, x21
     460: 4ea01c01     	mov.16b	v1, v0
     464: 4ea01c02     	mov.16b	v2, v0
     468: 4ea01c03     	mov.16b	v3, v0
     46c: 4ea01c04     	mov.16b	v4, v0
     470: 14000009     	b	0x494 <_mech_compact_closed_v2+0x494>
     474: aa0e03e4     	mov	x4, x14
     478: aa1703e5     	mov	x5, x23
     47c: aa1503e7     	mov	x7, x21
     480: 4ea01c01     	mov.16b	v1, v0
     484: 4ea01c02     	mov.16b	v2, v0
     488: 4ea01c03     	mov.16b	v3, v0
     48c: 4ea01c04     	mov.16b	v4, v0
     490: 1400003c     	b	0x580 <_mech_compact_closed_v2+0x580>
     494: 3dc000b1     	ldr	q17, [x5]
     498: 3dc000f8     	ldr	q24, [x7]
     49c: 8b140ce8     	add	x8, x7, x20, lsl #3
     4a0: 3ce268f9     	ldr	q25, [x7, x2]
     4a4: 3dc004f6     	ldr	q22, [x7, #16]
     4a8: 910040e9     	add	x9, x7, #16
     4ac: 3ce26937     	ldr	q23, [x9, x2]
     4b0: 3dc008f4     	ldr	q20, [x7, #32]
     4b4: 910080e9     	add	x9, x7, #32
     4b8: 3ce26935     	ldr	q21, [x9, x2]
     4bc: 3dc00cf2     	ldr	q18, [x7, #48]
     4c0: 9100c0e7     	add	x7, x7, #48
     4c4: 3ce268f3     	ldr	q19, [x7, x2]
     4c8: 6e70df1a     	fmul.2d	v26, v24, v16
     4cc: 6e70df3b     	fmul.2d	v27, v25, v16
     4d0: 4edb1b5c     	uzp1.2d	v28, v26, v27
     4d4: 4e7cd41c     	fadd.2d	v28, v0, v28
     4d8: 4edb5b5a     	uzp2.2d	v26, v26, v27
     4dc: 4e7ad79a     	fadd.2d	v26, v28, v26
     4e0: 6e67dedb     	fmul.2d	v27, v22, v7
     4e4: 6e67defc     	fmul.2d	v28, v23, v7
     4e8: 4edc1b7d     	uzp1.2d	v29, v27, v28
     4ec: 4e7dd75a     	fadd.2d	v26, v26, v29
     4f0: 4edc5b7b     	uzp2.2d	v27, v27, v28
     4f4: 4e7bd75a     	fadd.2d	v26, v26, v27
     4f8: 6e66de9b     	fmul.2d	v27, v20, v6
     4fc: 6e66debc     	fmul.2d	v28, v21, v6
     500: 4edc1b7d     	uzp1.2d	v29, v27, v28
     504: 4e7dd75a     	fadd.2d	v26, v26, v29
     508: 4edc5b7b     	uzp2.2d	v27, v27, v28
     50c: 4e7bd75a     	fadd.2d	v26, v26, v27
     510: 6e65de5b     	fmul.2d	v27, v18, v5
     514: 6e65de7c     	fmul.2d	v28, v19, v5
     518: 4edc1b7d     	uzp1.2d	v29, v27, v28
     51c: 4e7dd75a     	fadd.2d	v26, v26, v29
     520: 4edc5b7b     	uzp2.2d	v27, v27, v28
     524: 4e7bd75a     	fadd.2d	v26, v26, v27
     528: 3d80009a     	str	q26, [x4]
     52c: d10004c6     	sub	x6, x6, #1
     530: 8b140d07     	add	x7, x8, x20, lsl #3
     534: 91004084     	add	x4, x4, #16
     538: 910040a5     	add	x5, x5, #16
     53c: 4fd19318     	fmul.2d	v24, v24, v17[0]
     540: 4e78d484     	fadd.2d	v4, v4, v24
     544: 4fd19b38     	fmul.2d	v24, v25, v17[1]
     548: 4e78d484     	fadd.2d	v4, v4, v24
     54c: 4fd192d6     	fmul.2d	v22, v22, v17[0]
     550: 4e76d463     	fadd.2d	v3, v3, v22
     554: 4fd19af6     	fmul.2d	v22, v23, v17[1]
     558: 4e76d463     	fadd.2d	v3, v3, v22
     55c: 4fd19294     	fmul.2d	v20, v20, v17[0]
     560: 4e74d442     	fadd.2d	v2, v2, v20
     564: 4fd19ab4     	fmul.2d	v20, v21, v17[1]
     568: 4e74d442     	fadd.2d	v2, v2, v20
     56c: 4fd19252     	fmul.2d	v18, v18, v17[0]
     570: 4e72d421     	fadd.2d	v1, v1, v18
     574: 4fd19a71     	fmul.2d	v17, v19, v17[1]
     578: 4e71d421     	fadd.2d	v1, v1, v17
     57c: b5fff8c6     	cbnz	x6, 0x494 <_mech_compact_closed_v2+0x494>
     580: 36000433     	tbz	w19, #0, 0x604 <_mech_compact_closed_v2+0x604>
     584: fd4000b4     	ldr	d20, [x5]
     588: 3dc000f5     	ldr	q21, [x7]
     58c: 3dc004f3     	ldr	q19, [x7, #16]
     590: 3dc008f2     	ldr	q18, [x7, #32]
     594: 3dc00cf1     	ldr	q17, [x7, #48]
     598: 0f000416     	movi.2s	v22, #0
     59c: 6e70deb0     	fmul.2d	v16, v21, v16
     5a0: 1e702ad6     	fadd	d22, d22, d16
     5a4: 5e180610     	mov	d16, v16[1]
     5a8: 1e702ad0     	fadd	d16, d22, d16
     5ac: 6e67de67     	fmul.2d	v7, v19, v7
     5b0: 1e672a10     	fadd	d16, d16, d7
     5b4: 5e1804e7     	mov	d7, v7[1]
     5b8: 1e672a07     	fadd	d7, d16, d7
     5bc: 6e66de46     	fmul.2d	v6, v18, v6
     5c0: 1e6628e7     	fadd	d7, d7, d6
     5c4: 5e1804c6     	mov	d6, v6[1]
     5c8: 1e6628e6     	fadd	d6, d7, d6
     5cc: 6e65de25     	fmul.2d	v5, v17, v5
     5d0: 1e6528c6     	fadd	d6, d6, d5
     5d4: 5e1804a5     	mov	d5, v5[1]
     5d8: 1e6528c5     	fadd	d5, d6, d5
     5dc: fd000085     	str	d5, [x4]
     5e0: 4e080685     	dup.2d	v5, v20[0]
     5e4: 6e65dea6     	fmul.2d	v6, v21, v5
     5e8: 4e66d484     	fadd.2d	v4, v4, v6
     5ec: 6e65de66     	fmul.2d	v6, v19, v5
     5f0: 4e66d463     	fadd.2d	v3, v3, v6
     5f4: 6e65de46     	fmul.2d	v6, v18, v5
     5f8: 4e66d442     	fadd.2d	v2, v2, v6
     5fc: 6e65de25     	fmul.2d	v5, v17, v5
     600: 4e65d421     	fadd.2d	v1, v1, v5
     604: 3d800004     	str	q4, [x0]
     608: 3d800403     	str	q3, [x0, #16]
     60c: 3d800802     	str	q2, [x0, #32]
     610: 3d800c01     	str	q1, [x0, #48]
     614: d2800004     	mov	x4, #0
     618: d1000463     	sub	x3, x3, #1
     61c: eb03009f     	cmp	x4, x3
     620: 54000703     	b.lo	0x700 <_mech_compact_closed_v2+0x700>
     624: 927df281     	and	x1, x20, #0xfffffffffffffff8
     628: d280000a     	mov	x10, #0
     62c: cb010282     	sub	x2, x20, x1
     630: d341fc43     	lsr	x3, x2, #1
     634: eb03015f     	cmp	x10, x3
     638: 540002e3     	b.lo	0x694 <_mech_compact_closed_v2+0x694>
     63c: 36003322     	tbz	w2, #0, 0xca0 <_mech_compact_closed_v2+0xca0>
     640: d1000681     	sub	x1, x20, #1
     644: fc617ac0     	ldr	d0, [x22, x1, lsl #3]
     648: 8b010ea2     	add	x2, x21, x1, lsl #3
     64c: 0f00041f     	movi.2s	v31, #0
     650: aa1303e3     	mov	x3, x19
     654: aa0e03e4     	mov	x4, x14
     658: fd4002e1     	ldr	d1, [x23]
     65c: fd400083     	ldr	d3, [x4]
     660: fd400042     	ldr	d2, [x2]
     664: 1e600844     	fmul	d4, d2, d0
     668: 1e642863     	fadd	d3, d3, d4
     66c: fd000083     	str	d3, [x4]
     670: d1000463     	sub	x3, x3, #1
     674: 8b140c42     	add	x2, x2, x20, lsl #3
     678: 91002084     	add	x4, x4, #8
     67c: 910022f7     	add	x23, x23, #8
     680: 1e610841     	fmul	d1, d2, d1
     684: 1e612bff     	fadd	d31, d31, d1
     688: b5fffe83     	cbnz	x3, 0x658 <_mech_compact_closed_v2+0x658>
     68c: fc21781f     	str	d31, [x0, x1, lsl #3]
     690: 14000184     	b	0xca0 <_mech_compact_closed_v2+0xca0>
     694: 8b0a0426     	add	x6, x1, x10, lsl #1
     698: d37df0c5     	lsl	x5, x6, #3
     69c: 3ce56ac5     	ldr	q5, [x22, x5]
     6a0: 8b060ea4     	add	x4, x21, x6, lsl #3
     6a4: 4f00e400     	movi.16b	v0, #0
     6a8: aa1303e6     	mov	x6, x19
     6ac: aa1703e7     	mov	x7, x23
     6b0: aa0e03e8     	mov	x8, x14
     6b4: fd4000e6     	ldr	d6, [x7]
     6b8: fd400110     	ldr	d16, [x8]
     6bc: 3dc00087     	ldr	q7, [x4]
     6c0: 6e65dcf1     	fmul.2d	v17, v7, v5
     6c4: 1e712a10     	fadd	d16, d16, d17
     6c8: 5e180631     	mov	d17, v17[1]
     6cc: 1e712a10     	fadd	d16, d16, d17
     6d0: fd000110     	str	d16, [x8]
     6d4: d10004c6     	sub	x6, x6, #1
     6d8: 8b140c84     	add	x4, x4, x20, lsl #3
     6dc: 91002108     	add	x8, x8, #8
     6e0: 910020e7     	add	x7, x7, #8
     6e4: 4e0804d0     	dup.2d	v16, v6[0]
     6e8: 6e70dce7     	fmul.2d	v7, v7, v16
     6ec: 4e67d400     	fadd.2d	v0, v0, v7
     6f0: b5fffe26     	cbnz	x6, 0x6b4 <_mech_compact_closed_v2+0x6b4>
     6f4: 3ca56800     	str	q0, [x0, x5]
     6f8: 9100054a     	add	x10, x10, #1
     6fc: 17ffffce     	b	0x634 <_mech_compact_closed_v2+0x634>
     700: 91000484     	add	x4, x4, #1
     704: d37ae48b     	lsl	x11, x4, #6
     708: 3ceb6ad3     	ldr	q19, [x22, x11]
     70c: 910042ca     	add	x10, x22, #16
     710: 3ceb6952     	ldr	q18, [x10, x11]
     714: 910082ca     	add	x10, x22, #32
     718: 3ceb6951     	ldr	q17, [x10, x11]
     71c: 9100c2ca     	add	x10, x22, #48
     720: 3ceb6950     	ldr	q16, [x10, x11]
     724: 8b041aa8     	add	x8, x21, x4, lsl #6
     728: b4000121     	cbz	x1, 0x74c <_mech_compact_closed_v2+0x74c>
     72c: aa0e03e5     	mov	x5, x14
     730: aa1703e6     	mov	x6, x23
     734: aa0103e7     	mov	x7, x1
     738: 4ea01c01     	mov.16b	v1, v0
     73c: 4ea01c02     	mov.16b	v2, v0
     740: 4ea01c03     	mov.16b	v3, v0
     744: 4ea01c04     	mov.16b	v4, v0
     748: 14000008     	b	0x768 <_mech_compact_closed_v2+0x768>
     74c: aa0e03e5     	mov	x5, x14
     750: aa1703e6     	mov	x6, x23
     754: 4ea01c01     	mov.16b	v1, v0
     758: 4ea01c02     	mov.16b	v2, v0
     75c: 4ea01c03     	mov.16b	v3, v0
     760: 4ea01c04     	mov.16b	v4, v0
     764: 1400003d     	b	0x858 <_mech_compact_closed_v2+0x858>
     768: 3dc000d4     	ldr	q20, [x6]
     76c: 3dc000bd     	ldr	q29, [x5]
     770: 3dc0011b     	ldr	q27, [x8]
     774: 8b140d09     	add	x9, x8, x20, lsl #3
     778: 3ce2691c     	ldr	q28, [x8, x2]
     77c: 3dc00519     	ldr	q25, [x8, #16]
     780: 9100410a     	add	x10, x8, #16
     784: 3ce2695a     	ldr	q26, [x10, x2]
     788: 3dc00917     	ldr	q23, [x8, #32]
     78c: 9100810a     	add	x10, x8, #32
     790: 3ce26958     	ldr	q24, [x10, x2]
     794: 3dc00d15     	ldr	q21, [x8, #48]
     798: 9100c108     	add	x8, x8, #48
     79c: 3ce26916     	ldr	q22, [x8, x2]
     7a0: 6e73df7e     	fmul.2d	v30, v27, v19
     7a4: 6e73df9f     	fmul.2d	v31, v28, v19
     7a8: 4edf1bc5     	uzp1.2d	v5, v30, v31
     7ac: 4e65d7bd     	fadd.2d	v29, v29, v5
     7b0: 4edf5bde     	uzp2.2d	v30, v30, v31
     7b4: 4e7ed7bd     	fadd.2d	v29, v29, v30
     7b8: 6e72df3e     	fmul.2d	v30, v25, v18
     7bc: 6e72df5f     	fmul.2d	v31, v26, v18
     7c0: 4edf1bc5     	uzp1.2d	v5, v30, v31
     7c4: 4e65d7bd     	fadd.2d	v29, v29, v5
     7c8: 4edf5bde     	uzp2.2d	v30, v30, v31
     7cc: 4e7ed7bd     	fadd.2d	v29, v29, v30
     7d0: 6e71defe     	fmul.2d	v30, v23, v17
     7d4: 6e71df1f     	fmul.2d	v31, v24, v17
     7d8: 4edf1bc5     	uzp1.2d	v5, v30, v31
     7dc: 4e65d7bd     	fadd.2d	v29, v29, v5
     7e0: 4edf5bde     	uzp2.2d	v30, v30, v31
     7e4: 4e7ed7bd     	fadd.2d	v29, v29, v30
     7e8: 6e70debe     	fmul.2d	v30, v21, v16
     7ec: 6e70dedf     	fmul.2d	v31, v22, v16
     7f0: 4edf1bc5     	uzp1.2d	v5, v30, v31
     7f4: 4e65d7bd     	fadd.2d	v29, v29, v5
     7f8: 4edf5bde     	uzp2.2d	v30, v30, v31
     7fc: 4e7ed7bd     	fadd.2d	v29, v29, v30
     800: 3d8000bd     	str	q29, [x5]
     804: d10004e7     	sub	x7, x7, #1
     808: 8b140d28     	add	x8, x9, x20, lsl #3
     80c: 910040a5     	add	x5, x5, #16
     810: 910040c6     	add	x6, x6, #16
     814: 4fd4937b     	fmul.2d	v27, v27, v20[0]
     818: 4e7bd43b     	fadd.2d	v27, v1, v27
     81c: 4fd49b9c     	fmul.2d	v28, v28, v20[1]
     820: 4e7cd761     	fadd.2d	v1, v27, v28
     824: 4fd49339     	fmul.2d	v25, v25, v20[0]
     828: 4e79d459     	fadd.2d	v25, v2, v25
     82c: 4fd49b5a     	fmul.2d	v26, v26, v20[1]
     830: 4e7ad722     	fadd.2d	v2, v25, v26
     834: 4fd492f7     	fmul.2d	v23, v23, v20[0]
     838: 4e77d477     	fadd.2d	v23, v3, v23
     83c: 4fd49b18     	fmul.2d	v24, v24, v20[1]
     840: 4e78d6e3     	fadd.2d	v3, v23, v24
     844: 4fd492b5     	fmul.2d	v21, v21, v20[0]
     848: 4e75d495     	fadd.2d	v21, v4, v21
     84c: 4fd49ad4     	fmul.2d	v20, v22, v20[1]
     850: 4e74d6a4     	fadd.2d	v4, v21, v20
     854: b5fff8a7     	cbnz	x7, 0x768 <_mech_compact_closed_v2+0x768>
     858: 36000433     	tbz	w19, #0, 0x8dc <_mech_compact_closed_v2+0x8dc>
     85c: fd4000d6     	ldr	d22, [x6]
     860: fd4000b9     	ldr	d25, [x5]
     864: 3dc00118     	ldr	q24, [x8]
     868: 3dc00517     	ldr	q23, [x8, #16]
     86c: 3dc00915     	ldr	q21, [x8, #32]
     870: 3dc00d14     	ldr	q20, [x8, #48]
     874: 6e73df1a     	fmul.2d	v26, v24, v19
     878: 1e7a2b39     	fadd	d25, d25, d26
     87c: 5e18075a     	mov	d26, v26[1]
     880: 1e7a2b39     	fadd	d25, d25, d26
     884: 6e72defa     	fmul.2d	v26, v23, v18
     888: 1e7a2b39     	fadd	d25, d25, d26
     88c: 5e18075a     	mov	d26, v26[1]
     890: 1e7a2b39     	fadd	d25, d25, d26
     894: 6e71deba     	fmul.2d	v26, v21, v17
     898: 1e7a2b39     	fadd	d25, d25, d26
     89c: 5e18075a     	mov	d26, v26[1]
     8a0: 1e7a2b39     	fadd	d25, d25, d26
     8a4: 6e70de9a     	fmul.2d	v26, v20, v16
     8a8: 1e7a2b39     	fadd	d25, d25, d26
     8ac: 5e18075a     	mov	d26, v26[1]
     8b0: 1e7a2b39     	fadd	d25, d25, d26
     8b4: fd0000b9     	str	d25, [x5]
     8b8: 4e0806d6     	dup.2d	v22, v22[0]
     8bc: 6e76df18     	fmul.2d	v24, v24, v22
     8c0: 4e78d421     	fadd.2d	v1, v1, v24
     8c4: 6e76def7     	fmul.2d	v23, v23, v22
     8c8: 4e77d442     	fadd.2d	v2, v2, v23
     8cc: 6e76deb5     	fmul.2d	v21, v21, v22
     8d0: 4e75d463     	fadd.2d	v3, v3, v21
     8d4: 6e76de95     	fmul.2d	v21, v20, v22
     8d8: 4e75d484     	fadd.2d	v4, v4, v21
     8dc: 3cab6801     	str	q1, [x0, x11]
     8e0: 91004005     	add	x5, x0, #16
     8e4: 3cab68a2     	str	q2, [x5, x11]
     8e8: 91008005     	add	x5, x0, #32
     8ec: 3cab68a3     	str	q3, [x5, x11]
     8f0: 9100c005     	add	x5, x0, #48
     8f4: 3cab68a4     	str	q4, [x5, x11]
     8f8: 17ffff49     	b	0x61c <_mech_compact_closed_v2+0x61c>
     8fc: 3dc002fc     	ldr	q28, [x23]
     900: 3dc006fd     	ldr	q29, [x23, #16]
     904: 3dc00afe     	ldr	q30, [x23, #32]
     908: 4f00e41b     	movi.16b	v27, #0
     90c: d37df282     	lsl	x2, x20, #3
     910: d2800303     	mov	x3, #24
     914: 9b037e83     	mul	x3, x20, x3
     918: d37bea84     	lsl	x4, x20, #5
     91c: d2800505     	mov	x5, #40
     920: 9b057e85     	mul	x5, x20, x5
     924: aa0103e7     	mov	x7, x1
     928: aa0003e8     	mov	x8, x0
     92c: aa1603e9     	mov	x9, x22
     930: aa1503ea     	mov	x10, x21
     934: 4ebb1f70     	mov.16b	v16, v27
     938: 4ebb1f71     	mov.16b	v17, v27
     93c: 4ebb1f72     	mov.16b	v18, v27
     940: 3dc0013f     	ldr	q31, [x9]
     944: 3dc00144     	ldr	q4, [x10]
     948: 3ce26945     	ldr	q5, [x10, x2]
     94c: 3cf47942     	ldr	q2, [x10, x20, lsl #4]
     950: 3ce36943     	ldr	q3, [x10, x3]
     954: 3ce46940     	ldr	q0, [x10, x4]
     958: 3ce56941     	ldr	q1, [x10, x5]
     95c: 4fdc9086     	fmul.2d	v6, v4, v28[0]
     960: 4e66d766     	fadd.2d	v6, v27, v6
     964: 4fdc98a7     	fmul.2d	v7, v5, v28[1]
     968: 4e67d4c6     	fadd.2d	v6, v6, v7
     96c: 4fdd9047     	fmul.2d	v7, v2, v29[0]
     970: 4e67d4c6     	fadd.2d	v6, v6, v7
     974: 4fdd9867     	fmul.2d	v7, v3, v29[1]
     978: 4e67d4c6     	fadd.2d	v6, v6, v7
     97c: 4fde9007     	fmul.2d	v7, v0, v30[0]
     980: 4e67d4c6     	fadd.2d	v6, v6, v7
     984: 4fde9827     	fmul.2d	v7, v1, v30[1]
     988: 4e67d4c6     	fadd.2d	v6, v6, v7
     98c: 3d800106     	str	q6, [x8]
     990: d10004e7     	sub	x7, x7, #1
     994: 9100414a     	add	x10, x10, #16
     998: 91004129     	add	x9, x9, #16
     99c: 91004108     	add	x8, x8, #16
     9a0: 6e7fdc84     	fmul.2d	v4, v4, v31
     9a4: 6e7fdca5     	fmul.2d	v5, v5, v31
     9a8: 4ec51886     	uzp1.2d	v6, v4, v5
     9ac: 4e66d646     	fadd.2d	v6, v18, v6
     9b0: 4ec55884     	uzp2.2d	v4, v4, v5
     9b4: 4e64d4d2     	fadd.2d	v18, v6, v4
     9b8: 6e7fdc42     	fmul.2d	v2, v2, v31
     9bc: 6e7fdc63     	fmul.2d	v3, v3, v31
     9c0: 4ec31844     	uzp1.2d	v4, v2, v3
     9c4: 4e64d624     	fadd.2d	v4, v17, v4
     9c8: 4ec35842     	uzp2.2d	v2, v2, v3
     9cc: 4e62d491     	fadd.2d	v17, v4, v2
     9d0: 6e7fdc00     	fmul.2d	v0, v0, v31
     9d4: 6e7fdc3f     	fmul.2d	v31, v1, v31
     9d8: 4edf1801     	uzp1.2d	v1, v0, v31
     9dc: 4e61d601     	fadd.2d	v1, v16, v1
     9e0: 4edf581f     	uzp2.2d	v31, v0, v31
     9e4: 4e7fd430     	fadd.2d	v16, v1, v31
     9e8: b5fffac7     	cbnz	x7, 0x940 <_mech_compact_closed_v2+0x940>
     9ec: 3d8001d2     	str	q18, [x14]
     9f0: 3d8005d1     	str	q17, [x14, #16]
     9f4: 3d8009d0     	str	q16, [x14, #32]
     9f8: d2800007     	mov	x7, #0
     9fc: d10004c6     	sub	x6, x6, #1
     a00: eb0600ff     	cmp	x7, x6
     a04: 540014e2     	b.hs	0xca0 <_mech_compact_closed_v2+0xca0>
     a08: 910004e7     	add	x7, x7, #1
     a0c: d2800608     	mov	x8, #48
     a10: 9b087ce8     	mul	x8, x7, x8
     a14: 3ce86ae0     	ldr	q0, [x23, x8]
     a18: 910042e9     	add	x9, x23, #16
     a1c: 3ce86921     	ldr	q1, [x9, x8]
     a20: 910082e9     	add	x9, x23, #32
     a24: 3ce86922     	ldr	q2, [x9, x8]
     a28: d28000c9     	mov	x9, #6
     a2c: 9b097ce9     	mul	x9, x7, x9
     a30: 9b147d29     	mul	x9, x9, x20
     a34: 8b090ea9     	add	x9, x21, x9, lsl #3
     a38: aa0103ea     	mov	x10, x1
     a3c: aa0003eb     	mov	x11, x0
     a40: aa1603ec     	mov	x12, x22
     a44: 4ebb1f73     	mov.16b	v19, v27
     a48: 4ebb1f74     	mov.16b	v20, v27
     a4c: 4ebb1f75     	mov.16b	v21, v27
     a50: 3dc00183     	ldr	q3, [x12]
     a54: 3dc00172     	ldr	q18, [x11]
     a58: 3dc00130     	ldr	q16, [x9]
     a5c: 3ce26931     	ldr	q17, [x9, x2]
     a60: 3cf47926     	ldr	q6, [x9, x20, lsl #4]
     a64: 3ce36927     	ldr	q7, [x9, x3]
     a68: 3ce46924     	ldr	q4, [x9, x4]
     a6c: 3ce56925     	ldr	q5, [x9, x5]
     a70: 4fc09216     	fmul.2d	v22, v16, v0[0]
     a74: 4e76d652     	fadd.2d	v18, v18, v22
     a78: 4fc09a36     	fmul.2d	v22, v17, v0[1]
     a7c: 4e76d652     	fadd.2d	v18, v18, v22
     a80: 4fc190d6     	fmul.2d	v22, v6, v1[0]
     a84: 4e76d652     	fadd.2d	v18, v18, v22
     a88: 4fc198f6     	fmul.2d	v22, v7, v1[1]
     a8c: 4e76d652     	fadd.2d	v18, v18, v22
     a90: 4fc29096     	fmul.2d	v22, v4, v2[0]
     a94: 4e76d652     	fadd.2d	v18, v18, v22
     a98: 4fc298b6     	fmul.2d	v22, v5, v2[1]
     a9c: 4e76d652     	fadd.2d	v18, v18, v22
     aa0: 3d800172     	str	q18, [x11]
     aa4: d100054a     	sub	x10, x10, #1
     aa8: 91004129     	add	x9, x9, #16
     aac: 9100418c     	add	x12, x12, #16
     ab0: 9100416b     	add	x11, x11, #16
     ab4: 6e63de10     	fmul.2d	v16, v16, v3
     ab8: 6e63de31     	fmul.2d	v17, v17, v3
     abc: 4ed11a12     	uzp1.2d	v18, v16, v17
     ac0: 4e72d672     	fadd.2d	v18, v19, v18
     ac4: 4ed15a10     	uzp2.2d	v16, v16, v17
     ac8: 4e70d653     	fadd.2d	v19, v18, v16
     acc: 6e63dcc6     	fmul.2d	v6, v6, v3
     ad0: 6e63dce7     	fmul.2d	v7, v7, v3
     ad4: 4ec718d0     	uzp1.2d	v16, v6, v7
     ad8: 4e70d690     	fadd.2d	v16, v20, v16
     adc: 4ec758c6     	uzp2.2d	v6, v6, v7
     ae0: 4e66d614     	fadd.2d	v20, v16, v6
     ae4: 6e63dc84     	fmul.2d	v4, v4, v3
     ae8: 6e63dca3     	fmul.2d	v3, v5, v3
     aec: 4ec31885     	uzp1.2d	v5, v4, v3
     af0: 4e65d6a5     	fadd.2d	v5, v21, v5
     af4: 4ec35883     	uzp2.2d	v3, v4, v3
     af8: 4e63d4b5     	fadd.2d	v21, v5, v3
     afc: b5fffaaa     	cbnz	x10, 0xa50 <_mech_compact_closed_v2+0xa50>
     b00: 3ca869d3     	str	q19, [x14, x8]
     b04: 910041c9     	add	x9, x14, #16
     b08: 3ca86934     	str	q20, [x9, x8]
     b0c: 910081c9     	add	x9, x14, #32
     b10: 3ca86935     	str	q21, [x9, x8]
     b14: 17ffffbb     	b	0xa00 <_mech_compact_closed_v2+0xa00>
     b18: 3dc002c1     	ldr	q1, [x22]
     b1c: 3dc006c2     	ldr	q2, [x22, #16]
     b20: 3dc00ac3     	ldr	q3, [x22, #32]
     b24: 3dc00ec4     	ldr	q4, [x22, #48]
     b28: 3dc012c5     	ldr	q5, [x22, #64]
     b2c: d341fe62     	lsr	x2, x19, #1
     b30: 4f00e400     	movi.16b	v0, #0
     b34: d37df283     	lsl	x3, x20, #3
     b38: aa0203e4     	mov	x4, x2
     b3c: aa1703e5     	mov	x5, x23
     b40: aa0e03e6     	mov	x6, x14
     b44: aa1503e8     	mov	x8, x21
     b48: 4ea01c06     	mov.16b	v6, v0
     b4c: 4ea01c07     	mov.16b	v7, v0
     b50: 4ea01c10     	mov.16b	v16, v0
     b54: 4ea01c11     	mov.16b	v17, v0
     b58: 4ea01c12     	mov.16b	v18, v0
     b5c: 3dc000b3     	ldr	q19, [x5]
     b60: 3dc0011c     	ldr	q28, [x8]
     b64: 8b140d07     	add	x7, x8, x20, lsl #3
     b68: 3ce3691d     	ldr	q29, [x8, x3]
     b6c: 3dc0051a     	ldr	q26, [x8, #16]
     b70: 91004109     	add	x9, x8, #16
     b74: 3ce3693b     	ldr	q27, [x9, x3]
     b78: 3dc00918     	ldr	q24, [x8, #32]
     b7c: 91008109     	add	x9, x8, #32
     b80: 3ce36939     	ldr	q25, [x9, x3]
     b84: 3dc00d16     	ldr	q22, [x8, #48]
     b88: 9100c109     	add	x9, x8, #48
     b8c: 3ce36937     	ldr	q23, [x9, x3]
     b90: 3dc01114     	ldr	q20, [x8, #64]
     b94: 91010108     	add	x8, x8, #64
     b98: 3ce36915     	ldr	q21, [x8, x3]
     b9c: 6e61df9e     	fmul.2d	v30, v28, v1
     ba0: 6e61dfbf     	fmul.2d	v31, v29, v1
     ba4: 4edf1bc8     	uzp1.2d	v8, v30, v31
     ba8: 4e68d408     	fadd.2d	v8, v0, v8
     bac: 4edf5bde     	uzp2.2d	v30, v30, v31
     bb0: 4e7ed51e     	fadd.2d	v30, v8, v30
     bb4: 6e62df5f     	fmul.2d	v31, v26, v2
     bb8: 6e62df68     	fmul.2d	v8, v27, v2
     bbc: 4ec81be9     	uzp1.2d	v9, v31, v8
     bc0: 4e69d7de     	fadd.2d	v30, v30, v9
     bc4: 4ec85bff     	uzp2.2d	v31, v31, v8
     bc8: 4e7fd7de     	fadd.2d	v30, v30, v31
     bcc: 6e63df1f     	fmul.2d	v31, v24, v3
     bd0: 6e63df28     	fmul.2d	v8, v25, v3
     bd4: 4ec81be9     	uzp1.2d	v9, v31, v8
     bd8: 4e69d7de     	fadd.2d	v30, v30, v9
     bdc: 4ec85bff     	uzp2.2d	v31, v31, v8
     be0: 4e7fd7de     	fadd.2d	v30, v30, v31
     be4: 6e64dedf     	fmul.2d	v31, v22, v4
     be8: 6e64dee8     	fmul.2d	v8, v23, v4
     bec: 4ec81be9     	uzp1.2d	v9, v31, v8
     bf0: 4e69d7de     	fadd.2d	v30, v30, v9
     bf4: 4ec85bff     	uzp2.2d	v31, v31, v8
     bf8: 4e7fd7de     	fadd.2d	v30, v30, v31
     bfc: 6e65de9f     	fmul.2d	v31, v20, v5
     c00: 6e65dea8     	fmul.2d	v8, v21, v5
     c04: 4ec81be9     	uzp1.2d	v9, v31, v8
     c08: 4e69d7de     	fadd.2d	v30, v30, v9
     c0c: 4ec85bff     	uzp2.2d	v31, v31, v8
     c10: 4e7fd7de     	fadd.2d	v30, v30, v31
     c14: 3d8000de     	str	q30, [x6]
     c18: d1000484     	sub	x4, x4, #1
     c1c: 8b140ce8     	add	x8, x7, x20, lsl #3
     c20: 910040c6     	add	x6, x6, #16
     c24: 910040a5     	add	x5, x5, #16
     c28: 4fd3939c     	fmul.2d	v28, v28, v19[0]
     c2c: 4e7cd652     	fadd.2d	v18, v18, v28
     c30: 4fd39bbc     	fmul.2d	v28, v29, v19[1]
     c34: 4e7cd652     	fadd.2d	v18, v18, v28
     c38: 4fd3935a     	fmul.2d	v26, v26, v19[0]
     c3c: 4e7ad631     	fadd.2d	v17, v17, v26
     c40: 4fd39b7a     	fmul.2d	v26, v27, v19[1]
     c44: 4e7ad631     	fadd.2d	v17, v17, v26
     c48: 4fd39318     	fmul.2d	v24, v24, v19[0]
     c4c: 4e78d610     	fadd.2d	v16, v16, v24
     c50: 4fd39b38     	fmul.2d	v24, v25, v19[1]
     c54: 4e78d610     	fadd.2d	v16, v16, v24
     c58: 4fd392d6     	fmul.2d	v22, v22, v19[0]
     c5c: 4e76d4e7     	fadd.2d	v7, v7, v22
     c60: 4fd39af6     	fmul.2d	v22, v23, v19[1]
     c64: 4e76d4e7     	fadd.2d	v7, v7, v22
     c68: 4fd39294     	fmul.2d	v20, v20, v19[0]
     c6c: 4e74d4c6     	fadd.2d	v6, v6, v20
     c70: 4fd39ab3     	fmul.2d	v19, v21, v19[1]
     c74: 4e73d4c6     	fadd.2d	v6, v6, v19
     c78: b5fff724     	cbnz	x4, 0xb5c <_mech_compact_closed_v2+0xb5c>
     c7c: 3d800012     	str	q18, [x0]
     c80: 3d800411     	str	q17, [x0, #16]
     c84: 3d800810     	str	q16, [x0, #32]
     c88: 3d800c07     	str	q7, [x0, #48]
     c8c: 3d801006     	str	q6, [x0, #64]
     c90: d2800009     	mov	x9, #0
     c94: d1000424     	sub	x4, x1, #1
     c98: eb04013f     	cmp	x9, x4
     c9c: 54000443     	b.lo	0xd24 <_mech_compact_closed_v2+0xd24>
     ca0: b400008f     	cbz	x15, 0xcb0 <_mech_compact_closed_v2+0xcb0>
     ca4: f94001e1     	ldr	x1, [x15]
     ca8: 91000421     	add	x1, x1, #1
     cac: f90001e1     	str	x1, [x15]
     cb0: f9000340     	str	x0, [x26]
     cb4: f9000754     	str	x20, [x26, #8]
     cb8: f9000b54     	str	x20, [x26, #16]
     cbc: f9000f54     	str	x20, [x26, #24]
     cc0: d2800024     	mov	x4, #1
     cc4: f9001344     	str	x4, [x26, #32]
     cc8: f900174f     	str	x15, [x26, #40]
     ccc: b400008d     	cbz	x13, 0xcdc <_mech_compact_closed_v2+0xcdc>
     cd0: f94001a8     	ldr	x8, [x13]
     cd4: 91000508     	add	x8, x8, #1
     cd8: f90001a8     	str	x8, [x13]
     cdc: f9001b4e     	str	x14, [x26, #48]
     ce0: f9001f53     	str	x19, [x26, #56]
     ce4: f9002353     	str	x19, [x26, #64]
     ce8: f9002753     	str	x19, [x26, #72]
     cec: d280002e     	mov	x14, #1
     cf0: f9002b4e     	str	x14, [x26, #80]
     cf4: f9002f4d     	str	x13, [x26, #88]
     cf8: d2800001     	mov	x1, #0
     cfc: aa0103e0     	mov	x0, x1
     d00: 910443ff     	add	sp, sp, #272
     d04: 6cc127e8     	ldp	d8, d9, [sp], #16
     d08: a8c153f3     	ldp	x19, x20, [sp], #16
     d0c: a8c15bf5     	ldp	x21, x22, [sp], #16
     d10: a8c163f7     	ldp	x23, x24, [sp], #16
     d14: a8c16bf9     	ldp	x25, x26, [sp], #16
     d18: a8c173fb     	ldp	x27, x28, [sp], #16
     d1c: a8c17bfd     	ldp	x29, x30, [sp], #16
     d20: d65f0fff     	retab
     d24: 91000529     	add	x9, x9, #1
     d28: d2800a05     	mov	x5, #80
     d2c: 9b057d24     	mul	x4, x9, x5
     d30: 3ce46ad1     	ldr	q17, [x22, x4]
     d34: 910042c6     	add	x6, x22, #16
     d38: 3ce468d2     	ldr	q18, [x6, x4]
     d3c: 910082c6     	add	x6, x22, #32
     d40: 3ce468d3     	ldr	q19, [x6, x4]
     d44: 9100c2c6     	add	x6, x22, #48
     d48: 3ce468d4     	ldr	q20, [x6, x4]
     d4c: 910102c6     	add	x6, x22, #64
     d50: 3ce468d5     	ldr	q21, [x6, x4]
     d54: 9b05552a     	madd	x10, x9, x5, x21
     d58: aa0203e5     	mov	x5, x2
     d5c: aa1703e6     	mov	x6, x23
     d60: aa0e03e7     	mov	x7, x14
     d64: 4ea01c01     	mov.16b	v1, v0
     d68: 4ea01c02     	mov.16b	v2, v0
     d6c: 4ea01c03     	mov.16b	v3, v0
     d70: 4ea01c04     	mov.16b	v4, v0
     d74: 4ea01c05     	mov.16b	v5, v0
     d78: 3dc000d6     	ldr	q22, [x6]
     d7c: 3dc000e7     	ldr	q7, [x7]
     d80: 3dc0015f     	ldr	q31, [x10]
     d84: 8b140d48     	add	x8, x10, x20, lsl #3
     d88: 3ce36946     	ldr	q6, [x10, x3]
     d8c: 3dc0055d     	ldr	q29, [x10, #16]
     d90: 9100414b     	add	x11, x10, #16
     d94: 3ce3697e     	ldr	q30, [x11, x3]
     d98: 3dc0095b     	ldr	q27, [x10, #32]
     d9c: 9100814b     	add	x11, x10, #32
     da0: 3ce3697c     	ldr	q28, [x11, x3]
     da4: 3dc00d59     	ldr	q25, [x10, #48]
     da8: 9100c14b     	add	x11, x10, #48
     dac: 3ce3697a     	ldr	q26, [x11, x3]
     db0: 3dc01157     	ldr	q23, [x10, #64]
     db4: 9101014a     	add	x10, x10, #64
     db8: 3ce36958     	ldr	q24, [x10, x3]
     dbc: 6e71dff0     	fmul.2d	v16, v31, v17
     dc0: 6e71dcc8     	fmul.2d	v8, v6, v17
     dc4: 4ec81a09     	uzp1.2d	v9, v16, v8
     dc8: 4e69d4e7     	fadd.2d	v7, v7, v9
     dcc: 4ec85a10     	uzp2.2d	v16, v16, v8
     dd0: 4e70d4e7     	fadd.2d	v7, v7, v16
     dd4: 6e72dfb0     	fmul.2d	v16, v29, v18
     dd8: 6e72dfc8     	fmul.2d	v8, v30, v18
     ddc: 4ec81a09     	uzp1.2d	v9, v16, v8
     de0: 4e69d4e7     	fadd.2d	v7, v7, v9
     de4: 4ec85a10     	uzp2.2d	v16, v16, v8
     de8: 4e70d4e7     	fadd.2d	v7, v7, v16
     dec: 6e73df70     	fmul.2d	v16, v27, v19
     df0: 6e73df88     	fmul.2d	v8, v28, v19
     df4: 4ec81a09     	uzp1.2d	v9, v16, v8
     df8: 4e69d4e7     	fadd.2d	v7, v7, v9
     dfc: 4ec85a10     	uzp2.2d	v16, v16, v8
     e00: 4e70d4e7     	fadd.2d	v7, v7, v16
     e04: 6e74df30     	fmul.2d	v16, v25, v20
     e08: 6e74df48     	fmul.2d	v8, v26, v20
     e0c: 4ec81a09     	uzp1.2d	v9, v16, v8
     e10: 4e69d4e7     	fadd.2d	v7, v7, v9
     e14: 4ec85a10     	uzp2.2d	v16, v16, v8
     e18: 4e70d4e7     	fadd.2d	v7, v7, v16
     e1c: 6e75def0     	fmul.2d	v16, v23, v21
     e20: 6e75df08     	fmul.2d	v8, v24, v21
     e24: 4ec81a09     	uzp1.2d	v9, v16, v8
     e28: 4e69d4e7     	fadd.2d	v7, v7, v9
     e2c: 4ec85a10     	uzp2.2d	v16, v16, v8
     e30: 4e70d4e7     	fadd.2d	v7, v7, v16
     e34: 3d8000e7     	str	q7, [x7]
     e38: d10004a5     	sub	x5, x5, #1
     e3c: 8b140d0a     	add	x10, x8, x20, lsl #3
     e40: 910040e7     	add	x7, x7, #16
     e44: 910040c6     	add	x6, x6, #16
     e48: 4fd693ff     	fmul.2d	v31, v31, v22[0]
     e4c: 4e7fd4bf     	fadd.2d	v31, v5, v31
     e50: 4fd698c5     	fmul.2d	v5, v6, v22[1]
     e54: 4e65d7e5     	fadd.2d	v5, v31, v5
     e58: 4fd693bd     	fmul.2d	v29, v29, v22[0]
     e5c: 4e7dd49d     	fadd.2d	v29, v4, v29
     e60: 4fd69bde     	fmul.2d	v30, v30, v22[1]
     e64: 4e7ed7a4     	fadd.2d	v4, v29, v30
     e68: 4fd6937b     	fmul.2d	v27, v27, v22[0]
     e6c: 4e7bd43b     	fadd.2d	v27, v1, v27
     e70: 4fd69b9c     	fmul.2d	v28, v28, v22[1]
     e74: 4e7cd761     	fadd.2d	v1, v27, v28
     e78: 4fd69339     	fmul.2d	v25, v25, v22[0]
     e7c: 4e79d459     	fadd.2d	v25, v2, v25
     e80: 4fd69b5a     	fmul.2d	v26, v26, v22[1]
     e84: 4e7ad722     	fadd.2d	v2, v25, v26
     e88: 4fd692f7     	fmul.2d	v23, v23, v22[0]
     e8c: 4e77d477     	fadd.2d	v23, v3, v23
     e90: 4fd69b16     	fmul.2d	v22, v24, v22[1]
     e94: 4e76d6e3     	fadd.2d	v3, v23, v22
     e98: b5fff705     	cbnz	x5, 0xd78 <_mech_compact_closed_v2+0xd78>
     e9c: 3ca46805     	str	q5, [x0, x4]
     ea0: 91004005     	add	x5, x0, #16
     ea4: 3ca468a4     	str	q4, [x5, x4]
     ea8: 91008005     	add	x5, x0, #32
     eac: 3ca468a1     	str	q1, [x5, x4]
     eb0: 9100c005     	add	x5, x0, #48
     eb4: 3ca468a2     	str	q2, [x5, x4]
     eb8: 91010005     	add	x5, x0, #64
     ebc: 3ca468a3     	str	q3, [x5, x4]
     ec0: 17ffff75     	b	0xc94 <_mech_compact_closed_v2+0xc94>
     ec4: b4000061     	cbz	x1, 0xed0 <_mech_compact_closed_v2+0xed0>
     ec8: f94083e1     	ldr	x1, [sp, #256]
     ecc: 14000003     	b	0xed8 <_mech_compact_closed_v2+0xed8>
     ed0: f84f83e1     	ldur	x1, [sp, #248]
     ed4: 14000006     	b	0xeec <_mech_compact_closed_v2+0xeec>
     ed8: f94083e1     	ldr	x1, [sp, #256]
     edc: f9400020     	ldr	x0, [x1]
     ee0: 91000400     	add	x0, x0, #1
     ee4: f9000020     	str	x0, [x1]
     ee8: f84f83e1     	ldur	x1, [sp, #248]
     eec: b5000061     	cbnz	x1, 0xef8 <_mech_compact_closed_v2+0xef8>
     ef0: f84d83e1     	ldur	x1, [sp, #216]
     ef4: 14000006     	b	0xf0c <_mech_compact_closed_v2+0xf0c>
     ef8: f84f83e1     	ldur	x1, [sp, #248]
     efc: f9400020     	ldr	x0, [x1]
     f00: 91000400     	add	x0, x0, #1
     f04: f9000020     	str	x0, [x1]
     f08: f84d83e1     	ldur	x1, [sp, #216]
     f0c: b40000a1     	cbz	x1, 0xf20 <_mech_compact_closed_v2+0xf20>
     f10: f84d83e1     	ldur	x1, [sp, #216]
     f14: f9400020     	ldr	x0, [x1]
     f18: 91000400     	add	x0, x0, #1
     f1c: f9000020     	str	x0, [x1]
     f20: 9b147e61     	mul	x1, x19, x20
     f24: 9bd47e60     	umulh	x0, x19, x20
     f28: f100001f     	cmp	x0, #0
     f2c: 9a9f07e2     	cset	x2, ne
     f30: 52928060     	mov	w0, #37891
     f34: 72a00020     	movk	w0, #1, lsl #16
     f38: 53001c42     	uxtb	w2, w2
     f3c: 7100005f     	cmp	w2, #0
     f40: 540069a1     	b.ne	0x1c74 <_mech_compact_closed_v2+0x1c74>
     f44: f94087e0     	ldr	x0, [sp, #264]
     f48: eb00003f     	cmp	x1, x0
     f4c: 9a9f17e0     	cset	x0, eq
     f50: f84703e1     	ldur	x1, [sp, #112]
     f54: f94087e9     	ldr	x9, [sp, #264]
     f58: eb01013f     	cmp	x9, x1
     f5c: 9a9f87e2     	cset	x2, ls
     f60: 0a020000     	and	w0, w0, w2
     f64: 92fe0001     	mov	x1, #1152921504606846975
     f68: 92fe0003     	mov	x3, #1152921504606846975
     f6c: f94087ef     	ldr	x15, [sp, #264]
     f70: eb0301ff     	cmp	x15, x3
     f74: 9a9f87e3     	cset	x3, ls
     f78: 0a030004     	and	w4, w0, w3
     f7c: 52928060     	mov	w0, #37891
     f80: 72a00020     	movk	w0, #1, lsl #16
     f84: 53001c84     	uxtb	w4, w4
     f88: b4006764     	cbz	x4, 0x1c74 <_mech_compact_closed_v2+0x1c74>
     f8c: d2800060     	mov	x0, #3
     f90: f80b83e0     	stur	x0, [sp, #184]
     f94: f94087e0     	ldr	x0, [sp, #264]
     f98: d37df004     	lsl	x4, x0, #3
     f9c: ab0402a0     	adds	x0, x21, x4
     fa0: 9a9f37e0     	cset	x0, hs
     fa4: d2800005     	mov	x5, #0
     fa8: f80a83e5     	stur	x5, [sp, #168]
     fac: f94087e5     	ldr	x5, [sp, #264]
     fb0: f10000bf     	cmp	x5, #0
     fb4: 9a9f17e5     	cset	x5, eq
     fb8: f10002bf     	cmp	x21, #0
     fbc: 9a9f07e6     	cset	x6, ne
     fc0: 2a0600a5     	orr	w5, w5, w6
     fc4: 92400aa6     	and	x6, x21, #0x7
     fc8: f10000df     	cmp	x6, #0
     fcc: 9a9f17e6     	cset	x6, eq
     fd0: 0a0600a5     	and	w5, w5, w6
     fd4: 53001c00     	uxtb	w0, w0
     fd8: 7100001f     	cmp	w0, #0
     fdc: 9a9f17e0     	cset	x0, eq
     fe0: 0a0000a6     	and	w6, w5, w0
     fe4: 52928060     	mov	w0, #37891
     fe8: 72a00020     	movk	w0, #1, lsl #16
     fec: 53001cc6     	uxtb	w6, w6
     ff0: b4006426     	cbz	x6, 0x1c74 <_mech_compact_closed_v2+0x1c74>
     ff4: f94083e0     	ldr	x0, [sp, #256]
     ff8: b40000a0     	cbz	x0, 0x100c <_mech_compact_closed_v2+0x100c>
     ffc: f9400000     	ldr	x0, [x0]
    1000: 91000400     	add	x0, x0, #1
    1004: f94083e6     	ldr	x6, [sp, #256]
    1008: f90000c0     	str	x0, [x6]
    100c: 9b137e86     	mul	x6, x20, x19
    1010: 9bd37e87     	umulh	x7, x20, x19
    1014: f10000ff     	cmp	x7, #0
    1018: 9a9f07e7     	cset	x7, ne
    101c: 52928060     	mov	w0, #37891
    1020: 72a00020     	movk	w0, #1, lsl #16
    1024: 53001ce7     	uxtb	w7, w7
    1028: 710000ff     	cmp	w7, #0
    102c: 54006381     	b.ne	0x1c9c <_mech_compact_closed_v2+0x1c9c>
    1030: f94087e0     	ldr	x0, [sp, #264]
    1034: eb0000df     	cmp	x6, x0
    1038: 9a9f17e7     	cset	x7, eq
    103c: 0a0200e7     	and	w7, w7, w2
    1040: f80d03e2     	stur	x2, [sp, #208]
    1044: 0a0300e7     	and	w7, w7, w3
    1048: f80c03e3     	stur	x3, [sp, #192]
    104c: 52928060     	mov	w0, #37891
    1050: 72a00020     	movk	w0, #1, lsl #16
    1054: 53001ce7     	uxtb	w7, w7
    1058: b4006267     	cbz	x7, 0x1ca4 <_mech_compact_closed_v2+0x1ca4>
    105c: ab0402a8     	adds	x8, x21, x4
    1060: f80b03e4     	stur	x4, [sp, #176]
    1064: 9a9f37ea     	cset	x10, hs
    1068: 53001d48     	uxtb	w8, w10
    106c: 7100011f     	cmp	w8, #0
    1070: 9a9f17eb     	cset	x11, eq
    1074: 0a0b00aa     	and	w10, w5, w11
    1078: f80a03e5     	stur	x5, [sp, #160]
    107c: 52928060     	mov	w0, #37891
    1080: 72a00020     	movk	w0, #1, lsl #16
    1084: 53001d4a     	uxtb	w10, w10
    1088: b400612a     	cbz	x10, 0x1cac <_mech_compact_closed_v2+0x1cac>
    108c: 9b187f6a     	mul	x10, x27, x24
    1090: 9bd87f6c     	umulh	x12, x27, x24
    1094: f100019f     	cmp	x12, #0
    1098: 9a9f07ef     	cset	x15, ne
    109c: 52928060     	mov	w0, #37891
    10a0: 72a00020     	movk	w0, #1, lsl #16
    10a4: 53001ded     	uxtb	w13, w15
    10a8: 710001bf     	cmp	w13, #0
    10ac: 54006041     	b.ne	0x1cb4 <_mech_compact_closed_v2+0x1cb4>
    10b0: 52928060     	mov	w0, #37891
    10b4: 72a00020     	movk	w0, #1, lsl #16
    10b8: eb1c015f     	cmp	x10, x28
    10bc: f84683e2     	ldur	x2, [sp, #104]
    10c0: fa420382     	ccmp	x28, x2, #2, eq
    10c4: fa419382     	ccmp	x28, x1, #2, ls
    10c8: f80c83e1     	stur	x1, [sp, #200]
    10cc: 54005f88     	b.hi	0x1cbc <_mech_compact_closed_v2+0x1cbc>
    10d0: d37df380     	lsl	x0, x28, #3
    10d4: ab0002e0     	adds	x0, x23, x0
    10d8: 9a9f37e0     	cset	x0, hs
    10dc: f100039f     	cmp	x28, #0
    10e0: 9a9f17e1     	cset	x1, eq
    10e4: f10002ff     	cmp	x23, #0
    10e8: 9a9f07e2     	cset	x2, ne
    10ec: 2a020021     	orr	w1, w1, w2
    10f0: 92400ae2     	and	x2, x23, #0x7
    10f4: f100005f     	cmp	x2, #0
    10f8: 9a9f17e2     	cset	x2, eq
    10fc: 0a020021     	and	w1, w1, w2
    1100: 53001c00     	uxtb	w0, w0
    1104: 7100001f     	cmp	w0, #0
    1108: 9a9f17e0     	cset	x0, eq
    110c: 0a000021     	and	w1, w1, w0
    1110: 52928060     	mov	w0, #37891
    1114: 72a00020     	movk	w0, #1, lsl #16
    1118: 53001c21     	uxtb	w1, w1
    111c: b4005d41     	cbz	x1, 0x1cc4 <_mech_compact_closed_v2+0x1cc4>
    1120: 52928060     	mov	w0, #37891
    1124: 72a00020     	movk	w0, #1, lsl #16
    1128: eb1b027f     	cmp	x19, x27
    112c: 54005d01     	b.ne	0x1ccc <_mech_compact_closed_v2+0x1ccc>
    1130: 9b187e80     	mul	x0, x20, x24
    1134: f80983e0     	stur	x0, [sp, #152]
    1138: 9bd87e80     	umulh	x0, x20, x24
    113c: f100001f     	cmp	x0, #0
    1140: 9a9f07e1     	cset	x1, ne
    1144: 52928060     	mov	w0, #37891
    1148: 72a00020     	movk	w0, #1, lsl #16
    114c: 53001c21     	uxtb	w1, w1
    1150: 7100003f     	cmp	w1, #0
    1154: 54005c01     	b.ne	0x1cd4 <_mech_compact_closed_v2+0x1cd4>
    1158: d2800103     	mov	x3, #8
    115c: f80903e3     	stur	x3, [sp, #144]
    1160: 9100c3e5     	add	x5, sp, #48
    1164: f80883e5     	stur	x5, [sp, #136]
    1168: 90000006     	adrp	x6, 0x1000 <_mech_compact_closed_v2+0x1168>
		0000000000001168:  ARM64_RELOC_GOT_LOAD_PAGE21	_mech_compact_allocate
    116c: f94000c6     	ldr	x6, [x6]
		000000000000116c:  ARM64_RELOC_GOT_LOAD_PAGEOFF12	_mech_compact_allocate
    1170: f84603e0     	ldur	x0, [sp, #96]
    1174: f84983e1     	ldur	x1, [sp, #152]
    1178: f84903e2     	ldur	x2, [sp, #144]
    117c: f84a83e4     	ldur	x4, [sp, #168]
    1180: d63f00c0     	blr	x6
    1184: b5005ac0     	cbnz	x0, 0x1cdc <_mech_compact_closed_v2+0x1cdc>
    1188: f84303fb     	ldur	x27, [sp, #48]
    118c: f84403e0     	ldur	x0, [sp, #64]
    1190: f80803e0     	stur	x0, [sp, #128]
    1194: f84583e0     	ldur	x0, [sp, #88]
    1198: f84983e1     	ldur	x1, [sp, #152]
    119c: f100003f     	cmp	x1, #0
    11a0: 54000140     	b.eq	0x11c8 <_mech_compact_closed_v2+0x11c8>
    11a4: b4005e38     	cbz	x24, 0x1d68 <_mech_compact_closed_v2+0x1d68>
    11a8: 9ad80822     	udiv	x2, x1, x24
    11ac: 0f000400     	movi.2s	v0, #0
    11b0: d37df304     	lsl	x4, x24, #3
    11b4: d37df045     	lsl	x5, x2, #3
    11b8: 4f00e401     	movi.16b	v1, #0
    11bc: f84a83e6     	ldur	x6, [sp, #168]
    11c0: eb0200df     	cmp	x6, x2
    11c4: 54003843     	b.lo	0x18cc <_mech_compact_closed_v2+0x18cc>
    11c8: b5000080     	cbnz	x0, 0x11d8 <_mech_compact_closed_v2+0x11d8>
    11cc: f84f83e1     	ldur	x1, [sp, #248]
    11d0: f80783e0     	stur	x0, [sp, #120]
    11d4: 14000006     	b	0x11ec <_mech_compact_closed_v2+0x11ec>
    11d8: f9400001     	ldr	x1, [x0]
    11dc: 91000421     	add	x1, x1, #1
    11e0: f9000001     	str	x1, [x0]
    11e4: f80783e0     	stur	x0, [sp, #120]
    11e8: f84f83e1     	ldur	x1, [sp, #248]
    11ec: f84f83e1     	ldur	x1, [sp, #248]
    11f0: b5000061     	cbnz	x1, 0x11fc <_mech_compact_closed_v2+0x11fc>
    11f4: f94083e1     	ldr	x1, [sp, #256]
    11f8: 1400000d     	b	0x122c <_mech_compact_closed_v2+0x122c>
    11fc: f9400020     	ldr	x0, [x1]
    1200: d1000400     	sub	x0, x0, #1
    1204: f9000020     	str	x0, [x1]
    1208: b4000060     	cbz	x0, 0x1214 <_mech_compact_closed_v2+0x1214>
    120c: f94083e1     	ldr	x1, [sp, #256]
    1210: 14000007     	b	0x122c <_mech_compact_closed_v2+0x122c>
    1214: 90000002     	adrp	x2, 0x1000 <_mech_compact_closed_v2+0x1214>
		0000000000001214:  ARM64_RELOC_GOT_LOAD_PAGE21	_mech_compact_free
    1218: f9400042     	ldr	x2, [x2]
		0000000000001218:  ARM64_RELOC_GOT_LOAD_PAGEOFF12	_mech_compact_free
    121c: f84603e0     	ldur	x0, [sp, #96]
    1220: d63f0040     	blr	x2
    1224: b5005600     	cbnz	x0, 0x1ce4 <_mech_compact_closed_v2+0x1ce4>
    1228: f94083e1     	ldr	x1, [sp, #256]
    122c: f94083e1     	ldr	x1, [sp, #256]
    1230: b4000141     	cbz	x1, 0x1258 <_mech_compact_closed_v2+0x1258>
    1234: f9400020     	ldr	x0, [x1]
    1238: d1000400     	sub	x0, x0, #1
    123c: f9000020     	str	x0, [x1]
    1240: b50000c0     	cbnz	x0, 0x1258 <_mech_compact_closed_v2+0x1258>
    1244: 90000002     	adrp	x2, 0x1000 <_mech_compact_closed_v2+0x1244>
		0000000000001244:  ARM64_RELOC_GOT_LOAD_PAGE21	_mech_compact_free
    1248: f9400042     	ldr	x2, [x2]
		0000000000001248:  ARM64_RELOC_GOT_LOAD_PAGEOFF12	_mech_compact_free
    124c: f84603e0     	ldur	x0, [sp, #96]
    1250: d63f0040     	blr	x2
    1254: b50054c0     	cbnz	x0, 0x1cec <_mech_compact_closed_v2+0x1cec>
    1258: 9b147e61     	mul	x1, x19, x20
    125c: 9bd47e62     	umulh	x2, x19, x20
    1260: f100005f     	cmp	x2, #0
    1264: 9a9f07e5     	cset	x5, ne
    1268: 52928060     	mov	w0, #37891
    126c: 72a00020     	movk	w0, #1, lsl #16
    1270: 53001ca3     	uxtb	w3, w5
    1274: 7100007f     	cmp	w3, #0
    1278: 54005521     	b.ne	0x1d1c <_mech_compact_closed_v2+0x1d1c>
    127c: f94087e0     	ldr	x0, [sp, #264]
    1280: eb00003f     	cmp	x1, x0
    1284: 9a9f17e7     	cset	x7, eq
    1288: f84d03ea     	ldur	x10, [sp, #208]
    128c: 0a0a00e7     	and	w7, w7, w10
    1290: f84c03e9     	ldur	x9, [sp, #192]
    1294: 0a0900e7     	and	w7, w7, w9
    1298: 52928060     	mov	w0, #37891
    129c: 72a00020     	movk	w0, #1, lsl #16
    12a0: 53001ce7     	uxtb	w7, w7
    12a4: b40053c7     	cbz	x7, 0x1d1c <_mech_compact_closed_v2+0x1d1c>
    12a8: f84b03e8     	ldur	x8, [sp, #176]
    12ac: ab0802a8     	adds	x8, x21, x8
    12b0: 9a9f37ea     	cset	x10, hs
    12b4: 53001d48     	uxtb	w8, w10
    12b8: 7100011f     	cmp	w8, #0
    12bc: 9a9f17eb     	cset	x11, eq
    12c0: f84a03e3     	ldur	x3, [sp, #160]
    12c4: 0a0b006a     	and	w10, w3, w11
    12c8: 52928060     	mov	w0, #37891
    12cc: 72a00020     	movk	w0, #1, lsl #16
    12d0: 53001d4a     	uxtb	w10, w10
    12d4: b400524a     	cbz	x10, 0x1d1c <_mech_compact_closed_v2+0x1d1c>
    12d8: f84e03e1     	ldur	x1, [sp, #224]
    12dc: 9b197c2a     	mul	x10, x1, x25
    12e0: 9bd97c2c     	umulh	x12, x1, x25
    12e4: f100019f     	cmp	x12, #0
    12e8: 9a9f07ef     	cset	x15, ne
    12ec: 52928060     	mov	w0, #37891
    12f0: 72a00020     	movk	w0, #1, lsl #16
    12f4: 53001ded     	uxtb	w13, w15
    12f8: 710001bf     	cmp	w13, #0
    12fc: 54005101     	b.ne	0x1d1c <_mech_compact_closed_v2+0x1d1c>
    1300: 52928060     	mov	w0, #37891
    1304: 72a00020     	movk	w0, #1, lsl #16
    1308: f84f03e3     	ldur	x3, [sp, #240]
    130c: eb03015f     	cmp	x10, x3
    1310: f84e83ec     	ldur	x12, [sp, #232]
    1314: fa4c0062     	ccmp	x3, x12, #2, eq
    1318: f84c83eb     	ldur	x11, [sp, #200]
    131c: fa4b9062     	ccmp	x3, x11, #2, ls
    1320: 54004fe8     	b.hi	0x1d1c <_mech_compact_closed_v2+0x1d1c>
    1324: d37df060     	lsl	x0, x3, #3
    1328: ab0002c0     	adds	x0, x22, x0
    132c: 9a9f37e0     	cset	x0, hs
    1330: f100007f     	cmp	x3, #0
    1334: 9a9f17e2     	cset	x2, eq
    1338: f10002df     	cmp	x22, #0
    133c: 9a9f07e3     	cset	x3, ne
    1340: 2a030042     	orr	w2, w2, w3
    1344: 92400ac3     	and	x3, x22, #0x7
    1348: f100007f     	cmp	x3, #0
    134c: 9a9f17e3     	cset	x3, eq
    1350: 0a030042     	and	w2, w2, w3
    1354: 53001c00     	uxtb	w0, w0
    1358: 7100001f     	cmp	w0, #0
    135c: 9a9f17e0     	cset	x0, eq
    1360: 0a000042     	and	w2, w2, w0
    1364: 52928060     	mov	w0, #37891
    1368: 72a00020     	movk	w0, #1, lsl #16
    136c: 53001c42     	uxtb	w2, w2
    1370: b4004d62     	cbz	x2, 0x1d1c <_mech_compact_closed_v2+0x1d1c>
    1374: 52928060     	mov	w0, #37891
    1378: 72a00020     	movk	w0, #1, lsl #16
    137c: eb01029f     	cmp	x20, x1
    1380: 54004ce1     	b.ne	0x1d1c <_mech_compact_closed_v2+0x1d1c>
    1384: 9b197e60     	mul	x0, x19, x25
    1388: f80703e0     	stur	x0, [sp, #112]
    138c: 9bd97e60     	umulh	x0, x19, x25
    1390: f100001f     	cmp	x0, #0
    1394: 9a9f07e1     	cset	x1, ne
    1398: 52928060     	mov	w0, #37891
    139c: 72a00020     	movk	w0, #1, lsl #16
    13a0: 53001c21     	uxtb	w1, w1
    13a4: 7100003f     	cmp	w1, #0
    13a8: 54004ba1     	b.ne	0x1d1c <_mech_compact_closed_v2+0x1d1c>
    13ac: 90000006     	adrp	x6, 0x1000 <_mech_compact_closed_v2+0x13ac>
		00000000000013ac:  ARM64_RELOC_GOT_LOAD_PAGE21	_mech_compact_allocate
    13b0: f94000c6     	ldr	x6, [x6]
		00000000000013b0:  ARM64_RELOC_GOT_LOAD_PAGEOFF12	_mech_compact_allocate
    13b4: f84903e3     	ldur	x3, [sp, #144]
    13b8: f84883e5     	ldur	x5, [sp, #136]
    13bc: f84603e0     	ldur	x0, [sp, #96]
    13c0: f84703e1     	ldur	x1, [sp, #112]
    13c4: f84a83e4     	ldur	x4, [sp, #168]
    13c8: aa0303e2     	mov	x2, x3
    13cc: d63f00c0     	blr	x6
    13d0: b5004a60     	cbnz	x0, 0x1d1c <_mech_compact_closed_v2+0x1d1c>
    13d4: f84303fc     	ldur	x28, [sp, #48]
    13d8: f84403e0     	ldur	x0, [sp, #64]
    13dc: f80683e0     	stur	x0, [sp, #104]
    13e0: f84583f7     	ldur	x23, [sp, #88]
    13e4: f84703e0     	ldur	x0, [sp, #112]
    13e8: f100001f     	cmp	x0, #0
    13ec: 54000120     	b.eq	0x1410 <_mech_compact_closed_v2+0x1410>
    13f0: b4004bf9     	cbz	x25, 0x1d6c <_mech_compact_closed_v2+0x1d6c>
    13f4: 9ad90801     	udiv	x1, x0, x25
    13f8: 0f000400     	movi.2s	v0, #0
    13fc: d37df322     	lsl	x2, x25, #3
    1400: 4f00e401     	movi.16b	v1, #0
    1404: f84a83e3     	ldur	x3, [sp, #168]
    1408: eb01007f     	cmp	x3, x1
    140c: 54000c23     	b.lo	0x1590 <_mech_compact_closed_v2+0x1590>
    1410: b5000077     	cbnz	x23, 0x141c <_mech_compact_closed_v2+0x141c>
    1414: f94083e1     	ldr	x1, [sp, #256]
    1418: 14000005     	b	0x142c <_mech_compact_closed_v2+0x142c>
    141c: f94002e0     	ldr	x0, [x23]
    1420: 91000400     	add	x0, x0, #1
    1424: f90002e0     	str	x0, [x23]
    1428: f94083e1     	ldr	x1, [sp, #256]
    142c: f94083e1     	ldr	x1, [sp, #256]
    1430: b5000061     	cbnz	x1, 0x143c <_mech_compact_closed_v2+0x143c>
    1434: f84d83e1     	ldur	x1, [sp, #216]
    1438: 1400000d     	b	0x146c <_mech_compact_closed_v2+0x146c>
    143c: f9400020     	ldr	x0, [x1]
    1440: d1000400     	sub	x0, x0, #1
    1444: f9000020     	str	x0, [x1]
    1448: b4000060     	cbz	x0, 0x1454 <_mech_compact_closed_v2+0x1454>
    144c: f84d83e1     	ldur	x1, [sp, #216]
    1450: 14000007     	b	0x146c <_mech_compact_closed_v2+0x146c>
    1454: 90000002     	adrp	x2, 0x1000 <_mech_compact_closed_v2+0x1454>
		0000000000001454:  ARM64_RELOC_GOT_LOAD_PAGE21	_mech_compact_free
    1458: f9400042     	ldr	x2, [x2]
		0000000000001458:  ARM64_RELOC_GOT_LOAD_PAGEOFF12	_mech_compact_free
    145c: f84603e0     	ldur	x0, [sp, #96]
    1460: d63f0040     	blr	x2
    1464: b50045c0     	cbnz	x0, 0x1d1c <_mech_compact_closed_v2+0x1d1c>
    1468: f84d83e1     	ldur	x1, [sp, #216]
    146c: f84d83e1     	ldur	x1, [sp, #216]
    1470: b4000141     	cbz	x1, 0x1498 <_mech_compact_closed_v2+0x1498>
    1474: f9400020     	ldr	x0, [x1]
    1478: d1000400     	sub	x0, x0, #1
    147c: f9000020     	str	x0, [x1]
    1480: b50000c0     	cbnz	x0, 0x1498 <_mech_compact_closed_v2+0x1498>
    1484: 90000002     	adrp	x2, 0x1000 <_mech_compact_closed_v2+0x1484>
		0000000000001484:  ARM64_RELOC_GOT_LOAD_PAGE21	_mech_compact_free
    1488: f9400042     	ldr	x2, [x2]
		0000000000001488:  ARM64_RELOC_GOT_LOAD_PAGEOFF12	_mech_compact_free
    148c: f84603e0     	ldur	x0, [sp, #96]
    1490: d63f0040     	blr	x2
    1494: b5004440     	cbnz	x0, 0x1d1c <_mech_compact_closed_v2+0x1d1c>
    1498: f84783e0     	ldur	x0, [sp, #120]
    149c: b4000080     	cbz	x0, 0x14ac <_mech_compact_closed_v2+0x14ac>
    14a0: f9400007     	ldr	x7, [x0]
    14a4: 910004e7     	add	x7, x7, #1
    14a8: f9000007     	str	x7, [x0]
    14ac: b4000097     	cbz	x23, 0x14bc <_mech_compact_closed_v2+0x14bc>
    14b0: f94002eb     	ldr	x11, [x23]
    14b4: 9100056b     	add	x11, x11, #1
    14b8: f90002eb     	str	x11, [x23]
    14bc: b5000060     	cbnz	x0, 0x14c8 <_mech_compact_closed_v2+0x14c8>
    14c0: f80783e0     	stur	x0, [sp, #120]
    14c4: 1400000c     	b	0x14f4 <_mech_compact_closed_v2+0x14f4>
    14c8: f940000f     	ldr	x15, [x0]
    14cc: d10005ef     	sub	x15, x15, #1
    14d0: f900000f     	str	x15, [x0]
    14d4: f80783e0     	stur	x0, [sp, #120]
    14d8: b50000ef     	cbnz	x15, 0x14f4 <_mech_compact_closed_v2+0x14f4>
    14dc: 90000002     	adrp	x2, 0x1000 <_mech_compact_closed_v2+0x14dc>
		00000000000014dc:  ARM64_RELOC_GOT_LOAD_PAGE21	_mech_compact_free
    14e0: f9400042     	ldr	x2, [x2]
		00000000000014e0:  ARM64_RELOC_GOT_LOAD_PAGEOFF12	_mech_compact_free
    14e4: f84603e0     	ldur	x0, [sp, #96]
    14e8: f84783e1     	ldur	x1, [sp, #120]
    14ec: d63f0040     	blr	x2
    14f0: b5004020     	cbnz	x0, 0x1cf4 <_mech_compact_closed_v2+0x1cf4>
    14f4: b4000177     	cbz	x23, 0x1520 <_mech_compact_closed_v2+0x1520>
    14f8: f94002e0     	ldr	x0, [x23]
    14fc: d1000400     	sub	x0, x0, #1
    1500: f90002e0     	str	x0, [x23]
    1504: b50000e0     	cbnz	x0, 0x1520 <_mech_compact_closed_v2+0x1520>
    1508: 90000002     	adrp	x2, 0x1000 <_mech_compact_closed_v2+0x1508>
		0000000000001508:  ARM64_RELOC_GOT_LOAD_PAGE21	_mech_compact_free
    150c: f9400042     	ldr	x2, [x2]
		000000000000150c:  ARM64_RELOC_GOT_LOAD_PAGEOFF12	_mech_compact_free
    1510: f84603e0     	ldur	x0, [sp, #96]
    1514: aa1703e1     	mov	x1, x23
    1518: d63f0040     	blr	x2
    151c: b5003ec0     	cbnz	x0, 0x1cf4 <_mech_compact_closed_v2+0x1cf4>
    1520: f900035b     	str	x27, [x26]
    1524: f84983e0     	ldur	x0, [sp, #152]
    1528: f9000740     	str	x0, [x26, #8]
    152c: f84803e0     	ldur	x0, [sp, #128]
    1530: f9000b40     	str	x0, [x26, #16]
    1534: f9000f54     	str	x20, [x26, #24]
    1538: f9001358     	str	x24, [x26, #32]
    153c: f84783e0     	ldur	x0, [sp, #120]
    1540: f9001740     	str	x0, [x26, #40]
    1544: f9001b5c     	str	x28, [x26, #48]
    1548: f84703e0     	ldur	x0, [sp, #112]
    154c: f9001f40     	str	x0, [x26, #56]
    1550: f84683e4     	ldur	x4, [sp, #104]
    1554: f9002344     	str	x4, [x26, #64]
    1558: f9002753     	str	x19, [x26, #72]
    155c: f9002b59     	str	x25, [x26, #80]
    1560: f9002f57     	str	x23, [x26, #88]
    1564: f84a83e1     	ldur	x1, [sp, #168]
    1568: aa0103e0     	mov	x0, x1
    156c: 910443ff     	add	sp, sp, #272
    1570: 6cc127e8     	ldp	d8, d9, [sp], #16
    1574: a8c153f3     	ldp	x19, x20, [sp], #16
    1578: a8c15bf5     	ldp	x21, x22, [sp], #16
    157c: a8c163f7     	ldp	x23, x24, [sp], #16
    1580: a8c16bf9     	ldp	x25, x26, [sp], #16
    1584: a8c173fb     	ldp	x27, x28, [sp], #16
    1588: a8c17bfd     	ldp	x29, x30, [sp], #16
    158c: d65f0fff     	retab
    1590: f84683e4     	ldur	x4, [sp, #104]
    1594: cb030020     	sub	x0, x1, x3
    1598: f100101f     	cmp	x0, #4
    159c: 54000e02     	b.hs	0x175c <_mech_compact_closed_v2+0x175c>
    15a0: f100081f     	cmp	x0, #2
    15a4: 54000602     	b.hs	0x1664 <_mech_compact_closed_v2+0x1664>
    15a8: f84a83e5     	ldur	x5, [sp, #168]
    15ac: eb1900bf     	cmp	x5, x25
    15b0: 54000083     	b.lo	0x15c0 <_mech_compact_closed_v2+0x15c0>
    15b4: 91000463     	add	x3, x3, #1
    15b8: f80683e4     	stur	x4, [sp, #104]
    15bc: 17ffff93     	b	0x1408 <_mech_compact_closed_v2+0x1408>
    15c0: cb050320     	sub	x0, x25, x5
    15c4: f100081f     	cmp	x0, #2
    15c8: 54000262     	b.hs	0x1614 <_mech_compact_closed_v2+0x1614>
    15cc: f84a83e6     	ldur	x6, [sp, #168]
    15d0: 4ea01c02     	mov.16b	v2, v0
    15d4: eb1400df     	cmp	x6, x20
    15d8: 540000a3     	b.lo	0x15ec <_mech_compact_closed_v2+0x15ec>
    15dc: 9b191460     	madd	x0, x3, x25, x5
    15e0: fc207b82     	str	d2, [x28, x0, lsl #3]
    15e4: 910004a5     	add	x5, x5, #1
    15e8: 17fffff1     	b	0x15ac <_mech_compact_closed_v2+0x15ac>
    15ec: 8b050ec0     	add	x0, x22, x5, lsl #3
    15f0: 9b027cc7     	mul	x7, x6, x2
    15f4: fc676803     	ldr	d3, [x0, x7]
    15f8: 9b147c60     	mul	x0, x3, x20
    15fc: 8b000ea0     	add	x0, x21, x0, lsl #3
    1600: fc667804     	ldr	d4, [x0, x6, lsl #3]
    1604: 910004c6     	add	x6, x6, #1
    1608: 1e630883     	fmul	d3, d4, d3
    160c: 1e632842     	fadd	d2, d2, d3
    1610: 17fffff1     	b	0x15d4 <_mech_compact_closed_v2+0x15d4>
    1614: f84a83ee     	ldur	x14, [sp, #168]
    1618: 4ea11c30     	mov.16b	v16, v1
    161c: eb1401df     	cmp	x14, x20
    1620: 540000c3     	b.lo	0x1638 <_mech_compact_closed_v2+0x1638>
    1624: 9b191460     	madd	x0, x3, x25, x5
    1628: d37df000     	lsl	x0, x0, #3
    162c: 3ca06b90     	str	q16, [x28, x0]
    1630: 910008a5     	add	x5, x5, #2
    1634: 17ffffde     	b	0x15ac <_mech_compact_closed_v2+0x15ac>
    1638: 8b050ec6     	add	x6, x22, x5, lsl #3
    163c: 9b027dc7     	mul	x7, x14, x2
    1640: 3ce768c2     	ldr	q2, [x6, x7]
    1644: 9b147c66     	mul	x6, x3, x20
    1648: 8b060ea6     	add	x6, x21, x6, lsl #3
    164c: 8b0e0cc6     	add	x6, x6, x14, lsl #3
    1650: 910005ce     	add	x14, x14, #1
    1654: 4d40ccc3     	ld1r.2d	{ v3 }, [x6]
    1658: 6e62dc62     	fmul.2d	v2, v3, v2
    165c: 4e62d610     	fadd.2d	v16, v16, v2
    1660: 17ffffef     	b	0x161c <_mech_compact_closed_v2+0x161c>
    1664: f84a83e5     	ldur	x5, [sp, #168]
    1668: eb1900bf     	cmp	x5, x25
    166c: 54000083     	b.lo	0x167c <_mech_compact_closed_v2+0x167c>
    1670: 91000863     	add	x3, x3, #2
    1674: f80683e4     	stur	x4, [sp, #104]
    1678: 17ffff64     	b	0x1408 <_mech_compact_closed_v2+0x1408>
    167c: cb050326     	sub	x6, x25, x5
    1680: f10008df     	cmp	x6, #2
    1684: 54000342     	b.hs	0x16ec <_mech_compact_closed_v2+0x16ec>
    1688: f84a83e6     	ldur	x6, [sp, #168]
    168c: 4ea01c02     	mov.16b	v2, v0
    1690: 4ea01c03     	mov.16b	v3, v0
    1694: eb1400df     	cmp	x6, x20
    1698: 540000e3     	b.lo	0x16b4 <_mech_compact_closed_v2+0x16b4>
    169c: 9b19146b     	madd	x11, x3, x25, x5
    16a0: fc2b7b83     	str	d3, [x28, x11, lsl #3]
    16a4: 8b19016c     	add	x12, x11, x25
    16a8: fc2c7b82     	str	d2, [x28, x12, lsl #3]
    16ac: 910004a5     	add	x5, x5, #1
    16b0: 17ffffee     	b	0x1668 <_mech_compact_closed_v2+0x1668>
    16b4: 8b050ece     	add	x14, x22, x5, lsl #3
    16b8: 9b027ccf     	mul	x15, x6, x2
    16bc: fc6f69d0     	ldr	d16, [x14, x15]
    16c0: 9b147c6e     	mul	x14, x3, x20
    16c4: 8b0e0eae     	add	x14, x21, x14, lsl #3
    16c8: 8b060dcf     	add	x15, x14, x6, lsl #3
    16cc: fc6679d2     	ldr	d18, [x14, x6, lsl #3]
    16d0: fc7479f1     	ldr	d17, [x15, x20, lsl #3]
    16d4: 910004c6     	add	x6, x6, #1
    16d8: 1e700a52     	fmul	d18, d18, d16
    16dc: 1e722863     	fadd	d3, d3, d18
    16e0: 1e700a30     	fmul	d16, d17, d16
    16e4: 1e702842     	fadd	d2, d2, d16
    16e8: 17ffffeb     	b	0x1694 <_mech_compact_closed_v2+0x1694>
    16ec: f84a83e6     	ldur	x6, [sp, #168]
    16f0: 4ea11c22     	mov.16b	v2, v1
    16f4: 4ea11c23     	mov.16b	v3, v1
    16f8: eb1400df     	cmp	x6, x20
    16fc: 54000123     	b.lo	0x1720 <_mech_compact_closed_v2+0x1720>
    1700: 9b191460     	madd	x0, x3, x25, x5
    1704: d37df006     	lsl	x6, x0, #3
    1708: 3ca66b83     	str	q3, [x28, x6]
    170c: 8b190000     	add	x0, x0, x25
    1710: d37df000     	lsl	x0, x0, #3
    1714: 3ca06b82     	str	q2, [x28, x0]
    1718: 910008a5     	add	x5, x5, #2
    171c: 17ffffd3     	b	0x1668 <_mech_compact_closed_v2+0x1668>
    1720: 8b050ec0     	add	x0, x22, x5, lsl #3
    1724: 9b027cc7     	mul	x7, x6, x2
    1728: 3ce76815     	ldr	q21, [x0, x7]
    172c: 9b147c60     	mul	x0, x3, x20
    1730: 8b000ea0     	add	x0, x21, x0, lsl #3
    1734: 8b060c07     	add	x7, x0, x6, lsl #3
    1738: 8b140ce0     	add	x0, x7, x20, lsl #3
    173c: 910004c6     	add	x6, x6, #1
    1740: 4d40ccf6     	ld1r.2d	{ v22 }, [x7]
    1744: 6e75ded6     	fmul.2d	v22, v22, v21
    1748: 4e76d463     	fadd.2d	v3, v3, v22
    174c: 4d40cc16     	ld1r.2d	{ v22 }, [x0]
    1750: 6e75ded5     	fmul.2d	v21, v22, v21
    1754: 4e75d442     	fadd.2d	v2, v2, v21
    1758: 17ffffe8     	b	0x16f8 <_mech_compact_closed_v2+0x16f8>
    175c: f84a83e8     	ldur	x8, [sp, #168]
    1760: eb19011f     	cmp	x8, x25
    1764: 54000083     	b.lo	0x1774 <_mech_compact_closed_v2+0x1774>
    1768: 91001063     	add	x3, x3, #4
    176c: f80683e4     	stur	x4, [sp, #104]
    1770: 17ffff26     	b	0x1408 <_mech_compact_closed_v2+0x1408>
    1774: cb080320     	sub	x0, x25, x8
    1778: f100081f     	cmp	x0, #2
    177c: 54000502     	b.hs	0x181c <_mech_compact_closed_v2+0x181c>
    1780: f84a83e5     	ldur	x5, [sp, #168]
    1784: 4ea01c17     	mov.16b	v23, v0
    1788: 4ea01c18     	mov.16b	v24, v0
    178c: 4ea01c19     	mov.16b	v25, v0
    1790: 4ea01c1a     	mov.16b	v26, v0
    1794: eb1400bf     	cmp	x5, x20
    1798: 54000163     	b.lo	0x17c4 <_mech_compact_closed_v2+0x17c4>
    179c: 9b192060     	madd	x0, x3, x25, x8
    17a0: fc207b97     	str	d23, [x28, x0, lsl #3]
    17a4: 8b190000     	add	x0, x0, x25
    17a8: fc207b98     	str	d24, [x28, x0, lsl #3]
    17ac: 8b190000     	add	x0, x0, x25
    17b0: fc207b99     	str	d25, [x28, x0, lsl #3]
    17b4: 8b190000     	add	x0, x0, x25
    17b8: fc207b9a     	str	d26, [x28, x0, lsl #3]
    17bc: 91000508     	add	x8, x8, #1
    17c0: 17ffffe8     	b	0x1760 <_mech_compact_closed_v2+0x1760>
    17c4: 8b080ec0     	add	x0, x22, x8, lsl #3
    17c8: 9b027ca6     	mul	x6, x5, x2
    17cc: fc666802     	ldr	d2, [x0, x6]
    17d0: 9b147c60     	mul	x0, x3, x20
    17d4: 8b000ea6     	add	x6, x21, x0, lsl #3
    17d8: 8b050cc0     	add	x0, x6, x5, lsl #3
    17dc: fc6578c4     	ldr	d4, [x6, x5, lsl #3]
    17e0: 8b140c06     	add	x6, x0, x20, lsl #3
    17e4: fc747805     	ldr	d5, [x0, x20, lsl #3]
    17e8: 8b140cc0     	add	x0, x6, x20, lsl #3
    17ec: fc7478c6     	ldr	d6, [x6, x20, lsl #3]
    17f0: fc747803     	ldr	d3, [x0, x20, lsl #3]
    17f4: 910004a5     	add	x5, x5, #1
    17f8: 1e620884     	fmul	d4, d4, d2
    17fc: 1e642af7     	fadd	d23, d23, d4
    1800: 1e6208a4     	fmul	d4, d5, d2
    1804: 1e642b18     	fadd	d24, d24, d4
    1808: 1e6208c4     	fmul	d4, d6, d2
    180c: 1e642b39     	fadd	d25, d25, d4
    1810: 1e620862     	fmul	d2, d3, d2
    1814: 1e622b5a     	fadd	d26, d26, d2
    1818: 17ffffdf     	b	0x1794 <_mech_compact_closed_v2+0x1794>
    181c: f84a83e5     	ldur	x5, [sp, #168]
    1820: 4ea11c22     	mov.16b	v2, v1
    1824: 4ea11c23     	mov.16b	v3, v1
    1828: 4ea11c24     	mov.16b	v4, v1
    182c: 4ea11c25     	mov.16b	v5, v1
    1830: eb1400bf     	cmp	x5, x20
    1834: 540001e3     	b.lo	0x1870 <_mech_compact_closed_v2+0x1870>
    1838: 9b192060     	madd	x0, x3, x25, x8
    183c: d37df005     	lsl	x5, x0, #3
    1840: 3ca56b85     	str	q5, [x28, x5]
    1844: 8b190000     	add	x0, x0, x25
    1848: d37df005     	lsl	x5, x0, #3
    184c: 3ca56b84     	str	q4, [x28, x5]
    1850: 8b190000     	add	x0, x0, x25
    1854: d37df005     	lsl	x5, x0, #3
    1858: 3ca56b83     	str	q3, [x28, x5]
    185c: 8b190000     	add	x0, x0, x25
    1860: d37df000     	lsl	x0, x0, #3
    1864: 3ca06b82     	str	q2, [x28, x0]
    1868: 91000908     	add	x8, x8, #2
    186c: 17ffffbd     	b	0x1760 <_mech_compact_closed_v2+0x1760>
    1870: 8b080ec0     	add	x0, x22, x8, lsl #3
    1874: 9b027ca6     	mul	x6, x5, x2
    1878: 3ce66806     	ldr	q6, [x0, x6]
    187c: 9b147c60     	mul	x0, x3, x20
    1880: 8b000ea0     	add	x0, x21, x0, lsl #3
    1884: 8b050c00     	add	x0, x0, x5, lsl #3
    1888: 8b140c09     	add	x9, x0, x20, lsl #3
    188c: 8b140d27     	add	x7, x9, x20, lsl #3
    1890: 8b140ce6     	add	x6, x7, x20, lsl #3
    1894: 910004a5     	add	x5, x5, #1
    1898: 4d40cc07     	ld1r.2d	{ v7 }, [x0]
    189c: 6e66dce7     	fmul.2d	v7, v7, v6
    18a0: 4e67d4a5     	fadd.2d	v5, v5, v7
    18a4: 4d40cd27     	ld1r.2d	{ v7 }, [x9]
    18a8: 6e66dce7     	fmul.2d	v7, v7, v6
    18ac: 4e67d484     	fadd.2d	v4, v4, v7
    18b0: 4d40cce7     	ld1r.2d	{ v7 }, [x7]
    18b4: 6e66dce7     	fmul.2d	v7, v7, v6
    18b8: 4e67d463     	fadd.2d	v3, v3, v7
    18bc: 4d40ccc7     	ld1r.2d	{ v7 }, [x6]
    18c0: 6e66dce6     	fmul.2d	v6, v7, v6
    18c4: 4e66d442     	fadd.2d	v2, v2, v6
    18c8: 17ffffda     	b	0x1830 <_mech_compact_closed_v2+0x1830>
    18cc: f84e03e1     	ldur	x1, [sp, #224]
    18d0: f84f03e3     	ldur	x3, [sp, #240]
    18d4: f84b03e8     	ldur	x8, [sp, #176]
    18d8: f84c03e9     	ldur	x9, [sp, #192]
    18dc: f84d03ea     	ldur	x10, [sp, #208]
    18e0: f84c83eb     	ldur	x11, [sp, #200]
    18e4: f84e83ec     	ldur	x12, [sp, #232]
    18e8: f80783e0     	stur	x0, [sp, #120]
    18ec: cb060040     	sub	x0, x2, x6
    18f0: f100101f     	cmp	x0, #4
    18f4: 54000f82     	b.hs	0x1ae4 <_mech_compact_closed_v2+0x1ae4>
    18f8: f100081f     	cmp	x0, #2
    18fc: 540006c2     	b.hs	0x19d4 <_mech_compact_closed_v2+0x19d4>
    1900: f84a83ed     	ldur	x13, [sp, #168]
    1904: eb1801bf     	cmp	x13, x24
    1908: 54000163     	b.lo	0x1934 <_mech_compact_closed_v2+0x1934>
    190c: 910004c6     	add	x6, x6, #1
    1910: f84783e0     	ldur	x0, [sp, #120]
    1914: f80b03e8     	stur	x8, [sp, #176]
    1918: f80c03e9     	stur	x9, [sp, #192]
    191c: f80c83eb     	stur	x11, [sp, #200]
    1920: f80d03ea     	stur	x10, [sp, #208]
    1924: f80e03e1     	stur	x1, [sp, #224]
    1928: f80e83ec     	stur	x12, [sp, #232]
    192c: f80f03e3     	stur	x3, [sp, #240]
    1930: 17fffe24     	b	0x11c0 <_mech_compact_closed_v2+0x11c0>
    1934: cb0d0300     	sub	x0, x24, x13
    1938: f100081f     	cmp	x0, #2
    193c: 54000262     	b.hs	0x1988 <_mech_compact_closed_v2+0x1988>
    1940: f84a83ee     	ldur	x14, [sp, #168]
    1944: 4ea01c02     	mov.16b	v2, v0
    1948: eb1301df     	cmp	x14, x19
    194c: 540000a3     	b.lo	0x1960 <_mech_compact_closed_v2+0x1960>
    1950: 9b1834c0     	madd	x0, x6, x24, x13
    1954: fc207b62     	str	d2, [x27, x0, lsl #3]
    1958: 910005ad     	add	x13, x13, #1
    195c: 17ffffea     	b	0x1904 <_mech_compact_closed_v2+0x1904>
    1960: 8b0d0ee0     	add	x0, x23, x13, lsl #3
    1964: 9b047dc7     	mul	x7, x14, x4
    1968: fc676803     	ldr	d3, [x0, x7]
    196c: 8b060ea0     	add	x0, x21, x6, lsl #3
    1970: 9b057dc7     	mul	x7, x14, x5
    1974: fc676804     	ldr	d4, [x0, x7]
    1978: 910005ce     	add	x14, x14, #1
    197c: 1e630883     	fmul	d3, d4, d3
    1980: 1e632842     	fadd	d2, d2, d3
    1984: 17fffff1     	b	0x1948 <_mech_compact_closed_v2+0x1948>
    1988: f84a83ee     	ldur	x14, [sp, #168]
    198c: 4ea11c22     	mov.16b	v2, v1
    1990: eb1301df     	cmp	x14, x19
    1994: 540000c3     	b.lo	0x19ac <_mech_compact_closed_v2+0x19ac>
    1998: 9b1834c7     	madd	x7, x6, x24, x13
    199c: d37df0e7     	lsl	x7, x7, #3
    19a0: 3ca76b62     	str	q2, [x27, x7]
    19a4: 910009ad     	add	x13, x13, #2
    19a8: 17ffffd7     	b	0x1904 <_mech_compact_closed_v2+0x1904>
    19ac: 8b0d0ee7     	add	x7, x23, x13, lsl #3
    19b0: 9b047dcf     	mul	x15, x14, x4
    19b4: 3cef68e5     	ldr	q5, [x7, x15]
    19b8: 8b060ea7     	add	x7, x21, x6, lsl #3
    19bc: 9b051dc7     	madd	x7, x14, x5, x7
    19c0: 910005ce     	add	x14, x14, #1
    19c4: 4d40cce6     	ld1r.2d	{ v6 }, [x7]
    19c8: 6e65dcc5     	fmul.2d	v5, v6, v5
    19cc: 4e65d442     	fadd.2d	v2, v2, v5
    19d0: 17fffff0     	b	0x1990 <_mech_compact_closed_v2+0x1990>
    19d4: f84a83ed     	ldur	x13, [sp, #168]
    19d8: eb1801bf     	cmp	x13, x24
    19dc: 54000163     	b.lo	0x1a08 <_mech_compact_closed_v2+0x1a08>
    19e0: 910008c6     	add	x6, x6, #2
    19e4: f84783e0     	ldur	x0, [sp, #120]
    19e8: f80b03e8     	stur	x8, [sp, #176]
    19ec: f80c03e9     	stur	x9, [sp, #192]
    19f0: f80c83eb     	stur	x11, [sp, #200]
    19f4: f80d03ea     	stur	x10, [sp, #208]
    19f8: f80e03e1     	stur	x1, [sp, #224]
    19fc: f80e83ec     	stur	x12, [sp, #232]
    1a00: f80f03e3     	stur	x3, [sp, #240]
    1a04: 17fffdef     	b	0x11c0 <_mech_compact_closed_v2+0x11c0>
    1a08: cb0d030e     	sub	x14, x24, x13
    1a0c: f10009df     	cmp	x14, #2
    1a10: 54000342     	b.hs	0x1a78 <_mech_compact_closed_v2+0x1a78>
    1a14: f84a83ee     	ldur	x14, [sp, #168]
    1a18: 4ea01c10     	mov.16b	v16, v0
    1a1c: 4ea01c11     	mov.16b	v17, v0
    1a20: eb1301df     	cmp	x14, x19
    1a24: 540000e3     	b.lo	0x1a40 <_mech_compact_closed_v2+0x1a40>
    1a28: 9b1834cf     	madd	x15, x6, x24, x13
    1a2c: fc2f7b71     	str	d17, [x27, x15, lsl #3]
    1a30: 8b1801e0     	add	x0, x15, x24
    1a34: fc207b70     	str	d16, [x27, x0, lsl #3]
    1a38: 910005ad     	add	x13, x13, #1
    1a3c: 17ffffe7     	b	0x19d8 <_mech_compact_closed_v2+0x19d8>
    1a40: 8b0d0ee0     	add	x0, x23, x13, lsl #3
    1a44: 9b047dc7     	mul	x7, x14, x4
    1a48: fc676812     	ldr	d18, [x0, x7]
    1a4c: 8b060ea0     	add	x0, x21, x6, lsl #3
    1a50: 9b057dc7     	mul	x7, x14, x5
    1a54: fc676813     	ldr	d19, [x0, x7]
    1a58: 91002000     	add	x0, x0, #8
    1a5c: fc676814     	ldr	d20, [x0, x7]
    1a60: 910005ce     	add	x14, x14, #1
    1a64: 1e720a73     	fmul	d19, d19, d18
    1a68: 1e732a31     	fadd	d17, d17, d19
    1a6c: 1e720a92     	fmul	d18, d20, d18
    1a70: 1e722a10     	fadd	d16, d16, d18
    1a74: 17ffffeb     	b	0x1a20 <_mech_compact_closed_v2+0x1a20>
    1a78: f84a83ee     	ldur	x14, [sp, #168]
    1a7c: 4ea11c22     	mov.16b	v2, v1
    1a80: 4ea11c23     	mov.16b	v3, v1
    1a84: eb1301df     	cmp	x14, x19
    1a88: 54000123     	b.lo	0x1aac <_mech_compact_closed_v2+0x1aac>
    1a8c: 9b1834c0     	madd	x0, x6, x24, x13
    1a90: d37df007     	lsl	x7, x0, #3
    1a94: 3ca76b63     	str	q3, [x27, x7]
    1a98: 8b180000     	add	x0, x0, x24
    1a9c: d37df000     	lsl	x0, x0, #3
    1aa0: 3ca06b62     	str	q2, [x27, x0]
    1aa4: 910009ad     	add	x13, x13, #2
    1aa8: 17ffffcc     	b	0x19d8 <_mech_compact_closed_v2+0x19d8>
    1aac: 8b0d0ee0     	add	x0, x23, x13, lsl #3
    1ab0: 9b047dc7     	mul	x7, x14, x4
    1ab4: 3ce76819     	ldr	q25, [x0, x7]
    1ab8: 8b060ea0     	add	x0, x21, x6, lsl #3
    1abc: 9b0501c7     	madd	x7, x14, x5, x0
    1ac0: 910020e0     	add	x0, x7, #8
    1ac4: 910005ce     	add	x14, x14, #1
    1ac8: 4d40ccfa     	ld1r.2d	{ v26 }, [x7]
    1acc: 6e79df5a     	fmul.2d	v26, v26, v25
    1ad0: 4e7ad463     	fadd.2d	v3, v3, v26
    1ad4: 4d40cc1a     	ld1r.2d	{ v26 }, [x0]
    1ad8: 6e79df59     	fmul.2d	v25, v26, v25
    1adc: 4e79d442     	fadd.2d	v2, v2, v25
    1ae0: 17ffffe9     	b	0x1a84 <_mech_compact_closed_v2+0x1a84>
    1ae4: f84a83ed     	ldur	x13, [sp, #168]
    1ae8: eb1801bf     	cmp	x13, x24
    1aec: 54000163     	b.lo	0x1b18 <_mech_compact_closed_v2+0x1b18>
    1af0: 910010c6     	add	x6, x6, #4
    1af4: f84783e0     	ldur	x0, [sp, #120]
    1af8: f80b03e8     	stur	x8, [sp, #176]
    1afc: f80c03e9     	stur	x9, [sp, #192]
    1b00: f80c83eb     	stur	x11, [sp, #200]
    1b04: f80d03ea     	stur	x10, [sp, #208]
    1b08: f80e03e1     	stur	x1, [sp, #224]
    1b0c: f80e83ec     	stur	x12, [sp, #232]
    1b10: f80f03e3     	stur	x3, [sp, #240]
    1b14: 17fffdab     	b	0x11c0 <_mech_compact_closed_v2+0x11c0>
    1b18: cb0d0300     	sub	x0, x24, x13
    1b1c: f100081f     	cmp	x0, #2
    1b20: 54000502     	b.hs	0x1bc0 <_mech_compact_closed_v2+0x1bc0>
    1b24: f84a83ee     	ldur	x14, [sp, #168]
    1b28: 4ea01c02     	mov.16b	v2, v0
    1b2c: 4ea01c03     	mov.16b	v3, v0
    1b30: 4ea01c04     	mov.16b	v4, v0
    1b34: 4ea01c05     	mov.16b	v5, v0
    1b38: eb1301df     	cmp	x14, x19
    1b3c: 54000163     	b.lo	0x1b68 <_mech_compact_closed_v2+0x1b68>
    1b40: 9b1834c0     	madd	x0, x6, x24, x13
    1b44: fc207b65     	str	d5, [x27, x0, lsl #3]
    1b48: 8b180000     	add	x0, x0, x24
    1b4c: fc207b64     	str	d4, [x27, x0, lsl #3]
    1b50: 8b180000     	add	x0, x0, x24
    1b54: fc207b63     	str	d3, [x27, x0, lsl #3]
    1b58: 8b180000     	add	x0, x0, x24
    1b5c: fc207b62     	str	d2, [x27, x0, lsl #3]
    1b60: 910005ad     	add	x13, x13, #1
    1b64: 17ffffe1     	b	0x1ae8 <_mech_compact_closed_v2+0x1ae8>
    1b68: 8b0d0ee0     	add	x0, x23, x13, lsl #3
    1b6c: 9b047dc7     	mul	x7, x14, x4
    1b70: fc676806     	ldr	d6, [x0, x7]
    1b74: 8b060eaf     	add	x15, x21, x6, lsl #3
    1b78: 9b057ddc     	mul	x28, x14, x5
    1b7c: fc7c69e7     	ldr	d7, [x15, x28]
    1b80: 910021e0     	add	x0, x15, #8
    1b84: fc7c6810     	ldr	d16, [x0, x28]
    1b88: 910041e0     	add	x0, x15, #16
    1b8c: fc7c6811     	ldr	d17, [x0, x28]
    1b90: 910061e0     	add	x0, x15, #24
    1b94: fc7c6812     	ldr	d18, [x0, x28]
    1b98: 910005ce     	add	x14, x14, #1
    1b9c: 1e6608e7     	fmul	d7, d7, d6
    1ba0: 1e6728a5     	fadd	d5, d5, d7
    1ba4: 1e660a07     	fmul	d7, d16, d6
    1ba8: 1e672884     	fadd	d4, d4, d7
    1bac: 1e660a27     	fmul	d7, d17, d6
    1bb0: 1e672863     	fadd	d3, d3, d7
    1bb4: 1e660a46     	fmul	d6, d18, d6
    1bb8: 1e662842     	fadd	d2, d2, d6
    1bbc: 17ffffdf     	b	0x1b38 <_mech_compact_closed_v2+0x1b38>
    1bc0: f84a83ee     	ldur	x14, [sp, #168]
    1bc4: 4ea11c3c     	mov.16b	v28, v1
    1bc8: 4ea11c3d     	mov.16b	v29, v1
    1bcc: 4ea11c3e     	mov.16b	v30, v1
    1bd0: 4ea11c3f     	mov.16b	v31, v1
    1bd4: eb1301df     	cmp	x14, x19
    1bd8: 540001e3     	b.lo	0x1c14 <_mech_compact_closed_v2+0x1c14>
    1bdc: 9b1834c0     	madd	x0, x6, x24, x13
    1be0: d37df007     	lsl	x7, x0, #3
    1be4: 3ca76b7c     	str	q28, [x27, x7]
    1be8: 8b180000     	add	x0, x0, x24
    1bec: d37df007     	lsl	x7, x0, #3
    1bf0: 3ca76b7d     	str	q29, [x27, x7]
    1bf4: 8b180000     	add	x0, x0, x24
    1bf8: d37df007     	lsl	x7, x0, #3
    1bfc: 3ca76b7e     	str	q30, [x27, x7]
    1c00: 8b180000     	add	x0, x0, x24
    1c04: d37df000     	lsl	x0, x0, #3
    1c08: 3ca06b7f     	str	q31, [x27, x0]
    1c0c: 910009ad     	add	x13, x13, #2
    1c10: 17ffffb6     	b	0x1ae8 <_mech_compact_closed_v2+0x1ae8>
    1c14: 8b0d0ee0     	add	x0, x23, x13, lsl #3
    1c18: 9b047dc7     	mul	x7, x14, x4
    1c1c: 3ce76802     	ldr	q2, [x0, x7]
    1c20: 8b060ea0     	add	x0, x21, x6, lsl #3
    1c24: 9b0501c7     	madd	x7, x14, x5, x0
    1c28: 910020e0     	add	x0, x7, #8
    1c2c: 910040fc     	add	x28, x7, #16
    1c30: 910060ef     	add	x15, x7, #24
    1c34: 910005ce     	add	x14, x14, #1
    1c38: 4d40cce3     	ld1r.2d	{ v3 }, [x7]
    1c3c: 6e62dc63     	fmul.2d	v3, v3, v2
    1c40: 4e63d79c     	fadd.2d	v28, v28, v3
    1c44: 4d40cc03     	ld1r.2d	{ v3 }, [x0]
    1c48: 6e62dc63     	fmul.2d	v3, v3, v2
    1c4c: 4e63d7bd     	fadd.2d	v29, v29, v3
    1c50: 4d40cf83     	ld1r.2d	{ v3 }, [x28]
    1c54: 6e62dc63     	fmul.2d	v3, v3, v2
    1c58: 4e63d7de     	fadd.2d	v30, v30, v3
    1c5c: 4d40cde3     	ld1r.2d	{ v3 }, [x15]
    1c60: 6e62dc62     	fmul.2d	v2, v3, v2
    1c64: 4e62d7ff     	fadd.2d	v31, v31, v2
    1c68: 17ffffdb     	b	0x1bd4 <_mech_compact_closed_v2+0x1bd4>
    1c6c: f94083e1     	ldr	x1, [sp, #256]
    1c70: 17fffc95     	b	0xec4 <_mech_compact_closed_v2+0xec4>
    1c74: d2800041     	mov	x1, #2
    1c78: 910443ff     	add	sp, sp, #272
    1c7c: 6cc127e8     	ldp	d8, d9, [sp], #16
    1c80: a8c153f3     	ldp	x19, x20, [sp], #16
    1c84: a8c15bf5     	ldp	x21, x22, [sp], #16
    1c88: a8c163f7     	ldp	x23, x24, [sp], #16
    1c8c: a8c16bf9     	ldp	x25, x26, [sp], #16
    1c90: a8c173fb     	ldp	x27, x28, [sp], #16
    1c94: a8c17bfd     	ldp	x29, x30, [sp], #16
    1c98: d65f0fff     	retab
    1c9c: f84b83e1     	ldur	x1, [sp, #184]
    1ca0: 14000029     	b	0x1d44 <_mech_compact_closed_v2+0x1d44>
    1ca4: f84b83e1     	ldur	x1, [sp, #184]
    1ca8: 14000027     	b	0x1d44 <_mech_compact_closed_v2+0x1d44>
    1cac: f84b83e1     	ldur	x1, [sp, #184]
    1cb0: 14000025     	b	0x1d44 <_mech_compact_closed_v2+0x1d44>
    1cb4: f84b83e1     	ldur	x1, [sp, #184]
    1cb8: 14000023     	b	0x1d44 <_mech_compact_closed_v2+0x1d44>
    1cbc: f84b83e1     	ldur	x1, [sp, #184]
    1cc0: 14000021     	b	0x1d44 <_mech_compact_closed_v2+0x1d44>
    1cc4: f84b83e1     	ldur	x1, [sp, #184]
    1cc8: 1400001f     	b	0x1d44 <_mech_compact_closed_v2+0x1d44>
    1ccc: f84b83e1     	ldur	x1, [sp, #184]
    1cd0: 1400001d     	b	0x1d44 <_mech_compact_closed_v2+0x1d44>
    1cd4: f84b83e1     	ldur	x1, [sp, #184]
    1cd8: 1400001b     	b	0x1d44 <_mech_compact_closed_v2+0x1d44>
    1cdc: f84b83e1     	ldur	x1, [sp, #184]
    1ce0: 14000019     	b	0x1d44 <_mech_compact_closed_v2+0x1d44>
    1ce4: f84b83e1     	ldur	x1, [sp, #184]
    1ce8: 14000017     	b	0x1d44 <_mech_compact_closed_v2+0x1d44>
    1cec: f84b83e1     	ldur	x1, [sp, #184]
    1cf0: 14000015     	b	0x1d44 <_mech_compact_closed_v2+0x1d44>
    1cf4: d28000c1     	mov	x1, #6
    1cf8: 910443ff     	add	sp, sp, #272
    1cfc: 6cc127e8     	ldp	d8, d9, [sp], #16
    1d00: a8c153f3     	ldp	x19, x20, [sp], #16
    1d04: a8c15bf5     	ldp	x21, x22, [sp], #16
    1d08: a8c163f7     	ldp	x23, x24, [sp], #16
    1d0c: a8c16bf9     	ldp	x25, x26, [sp], #16
    1d10: a8c173fb     	ldp	x27, x28, [sp], #16
    1d14: a8c17bfd     	ldp	x29, x30, [sp], #16
    1d18: d65f0fff     	retab
    1d1c: d2800081     	mov	x1, #4
    1d20: 910443ff     	add	sp, sp, #272
    1d24: 6cc127e8     	ldp	d8, d9, [sp], #16
    1d28: a8c153f3     	ldp	x19, x20, [sp], #16
    1d2c: a8c15bf5     	ldp	x21, x22, [sp], #16
    1d30: a8c163f7     	ldp	x23, x24, [sp], #16
    1d34: a8c16bf9     	ldp	x25, x26, [sp], #16
    1d38: a8c173fb     	ldp	x27, x28, [sp], #16
    1d3c: a8c17bfd     	ldp	x29, x30, [sp], #16
    1d40: d65f0fff     	retab
    1d44: 910443ff     	add	sp, sp, #272
    1d48: 6cc127e8     	ldp	d8, d9, [sp], #16
    1d4c: a8c153f3     	ldp	x19, x20, [sp], #16
    1d50: a8c15bf5     	ldp	x21, x22, [sp], #16
    1d54: a8c163f7     	ldp	x23, x24, [sp], #16
    1d58: a8c16bf9     	ldp	x25, x26, [sp], #16
    1d5c: a8c173fb     	ldp	x27, x28, [sp], #16
    1d60: a8c17bfd     	ldp	x29, x30, [sp], #16
    1d64: d65f0fff     	retab
    1d68: 0000c11f     	udf	#49439
    1d6c: 0000c11f     	udf	#49439
