
/private/tmp/mech-polybench-optimization/mvt-terminal-owner-release/full-selected/entry/bicg/original/entry.o:	file format mach-o arm64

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
      28: f80603e0     	stur	x0, [sp, #96]
      2c: f80683e2     	stur	x2, [sp, #104]
      30: f9400035     	ldr	x21, [x1]
      34: f940043b     	ldr	x27, [x1, #8]
      38: f9400827     	ldr	x7, [x1, #16]
      3c: f9400c33     	ldr	x19, [x1, #24]
      40: f9401034     	ldr	x20, [x1, #32]
      44: f9401426     	ldr	x6, [x1, #40]
      48: f9401837     	ldr	x23, [x1, #48]
      4c: f9401c3c     	ldr	x28, [x1, #56]
      50: f9402025     	ldr	x5, [x1, #64]
      54: f940243a     	ldr	x26, [x1, #72]
      58: f9402838     	ldr	x24, [x1, #80]
      5c: f9402c24     	ldr	x4, [x1, #88]
      60: f9403036     	ldr	x22, [x1, #96]
      64: f9403422     	ldr	x2, [x1, #104]
      68: f9403823     	ldr	x3, [x1, #112]
      6c: f9403c20     	ldr	x0, [x1, #120]
      70: f9404039     	ldr	x25, [x1, #128]
      74: f9404421     	ldr	x1, [x1, #136]
      78: 9b147e68     	mul	x8, x19, x20
      7c: 9bd47e69     	umulh	x9, x19, x20
      80: f100013f     	cmp	x9, #0
      84: 9a9f07e9     	cset	x9, ne
      88: 53001d29     	uxtb	w9, w9
      8c: 7100013f     	cmp	w9, #0
      90: 5400db41     	b.ne	0x1bf8 <_mech_compact_closed_v2+0x1bf8>
      94: 92fe0009     	mov	x9, #1152921504606846975
      98: eb1b011f     	cmp	x8, x27
      9c: fa470362     	ccmp	x27, x7, #2, eq
      a0: f80783e7     	stur	x7, [sp, #120]
      a4: fa499362     	ccmp	x27, x9, #2, ls
      a8: 5400dba8     	b.hi	0x1c1c <_mech_compact_closed_v2+0x1c1c>
      ac: d37df367     	lsl	x7, x27, #3
      b0: ab0702a7     	adds	x7, x21, x7
      b4: 9a9f37e7     	cset	x7, hs
      b8: f100037f     	cmp	x27, #0
      bc: 9a9f17e8     	cset	x8, eq
      c0: f10002bf     	cmp	x21, #0
      c4: 9a9f07e9     	cset	x9, ne
      c8: 2a090108     	orr	w8, w8, w9
      cc: 92400aa9     	and	x9, x21, #0x7
      d0: f100013f     	cmp	x9, #0
      d4: 9a9f17e9     	cset	x9, eq
      d8: 0a090108     	and	w8, w8, w9
      dc: 53001ce7     	uxtb	w7, w7
      e0: 710000ff     	cmp	w7, #0
      e4: 9a9f17e7     	cset	x7, eq
      e8: 0a070107     	and	w7, w8, w7
      ec: 53001ce7     	uxtb	w7, w7
      f0: b400da67     	cbz	x7, 0x1c3c <_mech_compact_closed_v2+0x1c3c>
      f4: f10000df     	cmp	x6, #0
      f8: f90083e6     	str	x6, [sp, #256]
      fc: 54000120     	b.eq	0x120 <_mech_compact_closed_v2+0x120>
     100: f80f83e4     	stur	x4, [sp, #248]
     104: f80f03e2     	stur	x2, [sp, #240]
     108: f80e83e3     	stur	x3, [sp, #232]
     10c: f80e03e0     	stur	x0, [sp, #224]
     110: f80d83e1     	stur	x1, [sp, #216]
     114: f80703e5     	stur	x5, [sp, #112]
     118: f94083e1     	ldr	x1, [sp, #256]
     11c: 14000060     	b	0x29c <_mech_compact_closed_v2+0x29c>
     120: 9b187f47     	mul	x7, x26, x24
     124: 9bd87f49     	umulh	x9, x26, x24
     128: f100013f     	cmp	x9, #0
     12c: 9a9f07ec     	cset	x12, ne
     130: 53001d8a     	uxtb	w10, w12
     134: 7100015f     	cmp	w10, #0
     138: 5400d921     	b.ne	0x1c5c <_mech_compact_closed_v2+0x1c5c>
     13c: 92fe000d     	mov	x13, #1152921504606846975
     140: eb1c00ff     	cmp	x7, x28
     144: fa450382     	ccmp	x28, x5, #2, eq
     148: f80703e5     	stur	x5, [sp, #112]
     14c: fa4d9382     	ccmp	x28, x13, #2, ls
     150: 5400d948     	b.hi	0x1c78 <_mech_compact_closed_v2+0x1c78>
     154: d37df385     	lsl	x5, x28, #3
     158: ab0502e5     	adds	x5, x23, x5
     15c: 9a9f37e5     	cset	x5, hs
     160: f100039f     	cmp	x28, #0
     164: 9a9f17e6     	cset	x6, eq
     168: f10002ff     	cmp	x23, #0
     16c: 9a9f07e7     	cset	x7, ne
     170: 2a0700c6     	orr	w6, w6, w7
     174: 92400ae7     	and	x7, x23, #0x7
     178: f10000ff     	cmp	x7, #0
     17c: 9a9f17e7     	cset	x7, eq
     180: 0a0700c6     	and	w6, w6, w7
     184: 53001ca5     	uxtb	w5, w5
     188: 710000bf     	cmp	w5, #0
     18c: 9a9f17e5     	cset	x5, eq
     190: 0a0500c5     	and	w5, w6, w5
     194: 53001ca5     	uxtb	w5, w5
     198: b400d7c5     	cbz	x5, 0x1c90 <_mech_compact_closed_v2+0x1c90>
     19c: f100009f     	cmp	x4, #0
     1a0: f80f83e4     	stur	x4, [sp, #248]
     1a4: 5400d821     	b.ne	0x1ca8 <_mech_compact_closed_v2+0x1ca8>
     1a8: 9b197c04     	mul	x4, x0, x25
     1ac: 9bd97c05     	umulh	x5, x0, x25
     1b0: f10000bf     	cmp	x5, #0
     1b4: 9a9f07e5     	cset	x5, ne
     1b8: 53001ca5     	uxtb	w5, w5
     1bc: 710000bf     	cmp	w5, #0
     1c0: 5400d7e1     	b.ne	0x1cbc <_mech_compact_closed_v2+0x1cbc>
     1c4: 92fe0005     	mov	x5, #1152921504606846975
     1c8: eb02009f     	cmp	x4, x2
     1cc: fa430042     	ccmp	x2, x3, #2, eq
     1d0: f80e83e3     	stur	x3, [sp, #232]
     1d4: fa459042     	ccmp	x2, x5, #2, ls
     1d8: 5400d7c8     	b.hi	0x1cd0 <_mech_compact_closed_v2+0x1cd0>
     1dc: d37df043     	lsl	x3, x2, #3
     1e0: ab0302c3     	adds	x3, x22, x3
     1e4: 9a9f37e3     	cset	x3, hs
     1e8: f100005f     	cmp	x2, #0
     1ec: f80f03e2     	stur	x2, [sp, #240]
     1f0: 9a9f17e2     	cset	x2, eq
     1f4: f10002df     	cmp	x22, #0
     1f8: 9a9f07e4     	cset	x4, ne
     1fc: 2a040042     	orr	w2, w2, w4
     200: 92400ac4     	and	x4, x22, #0x7
     204: f100009f     	cmp	x4, #0
     208: 9a9f17e4     	cset	x4, eq
     20c: 0a040042     	and	w2, w2, w4
     210: 53001c63     	uxtb	w3, w3
     214: 7100007f     	cmp	w3, #0
     218: 9a9f17e3     	cset	x3, eq
     21c: 0a030042     	and	w2, w2, w3
     220: 53001c42     	uxtb	w2, w2
     224: b400d5e2     	cbz	x2, 0x1ce0 <_mech_compact_closed_v2+0x1ce0>
     228: f100003f     	cmp	x1, #0
     22c: f80d83e1     	stur	x1, [sp, #216]
     230: 5400d5e1     	b.ne	0x1cec <_mech_compact_closed_v2+0x1cec>
     234: f100027f     	cmp	x19, #0
     238: 5400d5e0     	b.eq	0x1cf4 <_mech_compact_closed_v2+0x1cf4>
     23c: f100029f     	cmp	x20, #0
     240: 5400d5e0     	b.eq	0x1cfc <_mech_compact_closed_v2+0x1cfc>
     244: eb13035f     	cmp	x26, x19
     248: 5400d5e1     	b.ne	0x1d04 <_mech_compact_closed_v2+0x1d04>
     24c: f100071f     	cmp	x24, #1
     250: 5400d5e1     	b.ne	0x1d0c <_mech_compact_closed_v2+0x1d0c>
     254: eb14001f     	cmp	x0, x20
     258: f80e03e0     	stur	x0, [sp, #224]
     25c: 54000181     	b.ne	0x28c <_mech_compact_closed_v2+0x28c>
     260: f100073f     	cmp	x25, #1
     264: 54000141     	b.ne	0x28c <_mech_compact_closed_v2+0x28c>
     268: 90000003     	adrp	x3, 0x0 <_mech_compact_closed_v2+0x268>
		0000000000000268:  ARM64_RELOC_GOT_LOAD_PAGE21	_mech_compact_allocate_owned_inline_f64_output_pair
     26c: f9400063     	ldr	x3, [x3]
		000000000000026c:  ARM64_RELOC_GOT_LOAD_PAGEOFF12	_mech_compact_allocate_owned_inline_f64_output_pair
     270: f84603e0     	ldur	x0, [sp, #96]
     274: aa1403e1     	mov	x1, x20
     278: aa1303e2     	mov	x2, x19
     27c: d63f0060     	blr	x3
     280: f100001f     	cmp	x0, #0
     284: 54006c01     	b.ne	0x1004 <_mech_compact_closed_v2+0x1004>
     288: 14000001     	b	0x28c <_mech_compact_closed_v2+0x28c>
     28c: f94083e1     	ldr	x1, [sp, #256]
     290: b5000061     	cbnz	x1, 0x29c <_mech_compact_closed_v2+0x29c>
     294: f84f83e0     	ldur	x0, [sp, #248]
     298: 14000005     	b	0x2ac <_mech_compact_closed_v2+0x2ac>
     29c: f9400027     	ldr	x7, [x1]
     2a0: 910004e7     	add	x7, x7, #1
     2a4: f9000027     	str	x7, [x1]
     2a8: f84f83e0     	ldur	x0, [sp, #248]
     2ac: b5000080     	cbnz	x0, 0x2bc <_mech_compact_closed_v2+0x2bc>
     2b0: f80f83e0     	stur	x0, [sp, #248]
     2b4: f84d83e0     	ldur	x0, [sp, #216]
     2b8: 14000006     	b	0x2d0 <_mech_compact_closed_v2+0x2d0>
     2bc: f940000b     	ldr	x11, [x0]
     2c0: 9100056b     	add	x11, x11, #1
     2c4: f900000b     	str	x11, [x0]
     2c8: f80f83e0     	stur	x0, [sp, #248]
     2cc: f84d83e0     	ldur	x0, [sp, #216]
     2d0: b5000060     	cbnz	x0, 0x2dc <_mech_compact_closed_v2+0x2dc>
     2d4: f80d83e0     	stur	x0, [sp, #216]
     2d8: 14000005     	b	0x2ec <_mech_compact_closed_v2+0x2ec>
     2dc: f940000f     	ldr	x15, [x0]
     2e0: 910005ef     	add	x15, x15, #1
     2e4: f900000f     	str	x15, [x0]
     2e8: f80d83e0     	stur	x0, [sp, #216]
     2ec: 9b147e62     	mul	x2, x19, x20
     2f0: 9bd47e60     	umulh	x0, x19, x20
     2f4: f100001f     	cmp	x0, #0
     2f8: 9a9f07e3     	cset	x3, ne
     2fc: 52928060     	mov	w0, #37891
     300: 72a00020     	movk	w0, #1, lsl #16
     304: 53001c63     	uxtb	w3, w3
     308: 7100007f     	cmp	w3, #0
     30c: 5400d041     	b.ne	0x1d14 <_mech_compact_closed_v2+0x1d14>
     310: eb1b005f     	cmp	x2, x27
     314: 9a9f17e0     	cset	x0, eq
     318: f84783e2     	ldur	x2, [sp, #120]
     31c: eb02037f     	cmp	x27, x2
     320: 9a9f87e3     	cset	x3, ls
     324: 0a030000     	and	w0, w0, w3
     328: 92fe0002     	mov	x2, #1152921504606846975
     32c: 92fe0004     	mov	x4, #1152921504606846975
     330: eb04037f     	cmp	x27, x4
     334: 9a9f87e4     	cset	x4, ls
     338: 0a040005     	and	w5, w0, w4
     33c: 52928060     	mov	w0, #37891
     340: 72a00020     	movk	w0, #1, lsl #16
     344: 53001ca5     	uxtb	w5, w5
     348: b400ce65     	cbz	x5, 0x1d14 <_mech_compact_closed_v2+0x1d14>
     34c: d2800060     	mov	x0, #3
     350: f80b83e0     	stur	x0, [sp, #184]
     354: d37df365     	lsl	x5, x27, #3
     358: ab0502a0     	adds	x0, x21, x5
     35c: 9a9f37e0     	cset	x0, hs
     360: d2800006     	mov	x6, #0
     364: f80a83e6     	stur	x6, [sp, #168]
     368: f100037f     	cmp	x27, #0
     36c: 9a9f17e6     	cset	x6, eq
     370: f10002bf     	cmp	x21, #0
     374: 9a9f07e7     	cset	x7, ne
     378: 2a0700c6     	orr	w6, w6, w7
     37c: 92400aa7     	and	x7, x21, #0x7
     380: f10000ff     	cmp	x7, #0
     384: 9a9f17e7     	cset	x7, eq
     388: 0a0700c6     	and	w6, w6, w7
     38c: 53001c00     	uxtb	w0, w0
     390: 7100001f     	cmp	w0, #0
     394: 9a9f17e0     	cset	x0, eq
     398: 0a0000c7     	and	w7, w6, w0
     39c: 52928060     	mov	w0, #37891
     3a0: 72a00020     	movk	w0, #1, lsl #16
     3a4: 53001ce7     	uxtb	w7, w7
     3a8: b400cb67     	cbz	x7, 0x1d14 <_mech_compact_closed_v2+0x1d14>
     3ac: b5000061     	cbnz	x1, 0x3b8 <_mech_compact_closed_v2+0x3b8>
     3b0: f90083e1     	str	x1, [sp, #256]
     3b4: 14000005     	b	0x3c8 <_mech_compact_closed_v2+0x3c8>
     3b8: f9400020     	ldr	x0, [x1]
     3bc: 91000400     	add	x0, x0, #1
     3c0: f9000020     	str	x0, [x1]
     3c4: f90083e1     	str	x1, [sp, #256]
     3c8: 9b137e81     	mul	x1, x20, x19
     3cc: 9bd37e80     	umulh	x0, x20, x19
     3d0: f100001f     	cmp	x0, #0
     3d4: 9a9f07e7     	cset	x7, ne
     3d8: 52928060     	mov	w0, #37891
     3dc: 72a00020     	movk	w0, #1, lsl #16
     3e0: 53001ce7     	uxtb	w7, w7
     3e4: 710000ff     	cmp	w7, #0
     3e8: 5400caa1     	b.ne	0x1d3c <_mech_compact_closed_v2+0x1d3c>
     3ec: eb1b003f     	cmp	x1, x27
     3f0: 9a9f17e0     	cset	x0, eq
     3f4: 0a030000     	and	w0, w0, w3
     3f8: f80d03e3     	stur	x3, [sp, #208]
     3fc: 0a040001     	and	w1, w0, w4
     400: f80c03e4     	stur	x4, [sp, #192]
     404: 52928060     	mov	w0, #37891
     408: 72a00020     	movk	w0, #1, lsl #16
     40c: 53001c21     	uxtb	w1, w1
     410: b400c9a1     	cbz	x1, 0x1d44 <_mech_compact_closed_v2+0x1d44>
     414: ab0502a0     	adds	x0, x21, x5
     418: f80b03e5     	stur	x5, [sp, #176]
     41c: 9a9f37e0     	cset	x0, hs
     420: 53001c00     	uxtb	w0, w0
     424: 7100001f     	cmp	w0, #0
     428: 9a9f17e0     	cset	x0, eq
     42c: 0a0000c1     	and	w1, w6, w0
     430: f80a03e6     	stur	x6, [sp, #160]
     434: 52928060     	mov	w0, #37891
     438: 72a00020     	movk	w0, #1, lsl #16
     43c: 53001c21     	uxtb	w1, w1
     440: b400c861     	cbz	x1, 0x1d4c <_mech_compact_closed_v2+0x1d4c>
     444: 9b187f41     	mul	x1, x26, x24
     448: 9bd87f40     	umulh	x0, x26, x24
     44c: f100001f     	cmp	x0, #0
     450: 9a9f07e3     	cset	x3, ne
     454: 52928060     	mov	w0, #37891
     458: 72a00020     	movk	w0, #1, lsl #16
     45c: 53001c63     	uxtb	w3, w3
     460: 7100007f     	cmp	w3, #0
     464: 5400c781     	b.ne	0x1d54 <_mech_compact_closed_v2+0x1d54>
     468: 52928060     	mov	w0, #37891
     46c: 72a00020     	movk	w0, #1, lsl #16
     470: eb1c003f     	cmp	x1, x28
     474: f84703ef     	ldur	x15, [sp, #112]
     478: fa4f0382     	ccmp	x28, x15, #2, eq
     47c: fa429382     	ccmp	x28, x2, #2, ls
     480: f80c83e2     	stur	x2, [sp, #200]
     484: 5400c6c8     	b.hi	0x1d5c <_mech_compact_closed_v2+0x1d5c>
     488: d37df380     	lsl	x0, x28, #3
     48c: ab0002e0     	adds	x0, x23, x0
     490: 9a9f37e0     	cset	x0, hs
     494: f100039f     	cmp	x28, #0
     498: 9a9f17e1     	cset	x1, eq
     49c: f10002ff     	cmp	x23, #0
     4a0: 9a9f07e2     	cset	x2, ne
     4a4: 2a020021     	orr	w1, w1, w2
     4a8: 92400ae2     	and	x2, x23, #0x7
     4ac: f100005f     	cmp	x2, #0
     4b0: 9a9f17e2     	cset	x2, eq
     4b4: 0a020021     	and	w1, w1, w2
     4b8: 53001c00     	uxtb	w0, w0
     4bc: 7100001f     	cmp	w0, #0
     4c0: 9a9f17e2     	cset	x2, eq
     4c4: 0a020021     	and	w1, w1, w2
     4c8: 52928060     	mov	w0, #37891
     4cc: 72a00020     	movk	w0, #1, lsl #16
     4d0: 53001c21     	uxtb	w1, w1
     4d4: b400c481     	cbz	x1, 0x1d64 <_mech_compact_closed_v2+0x1d64>
     4d8: 52928060     	mov	w0, #37891
     4dc: 72a00020     	movk	w0, #1, lsl #16
     4e0: eb1a027f     	cmp	x19, x26
     4e4: 5400c441     	b.ne	0x1d6c <_mech_compact_closed_v2+0x1d6c>
     4e8: 9b187e84     	mul	x4, x20, x24
     4ec: f80983e4     	stur	x4, [sp, #152]
     4f0: 9bd87e86     	umulh	x6, x20, x24
     4f4: f10000df     	cmp	x6, #0
     4f8: 9a9f07e9     	cset	x9, ne
     4fc: 52928060     	mov	w0, #37891
     500: 72a00020     	movk	w0, #1, lsl #16
     504: 53001d27     	uxtb	w7, w9
     508: 710000ff     	cmp	w7, #0
     50c: 5400c341     	b.ne	0x1d74 <_mech_compact_closed_v2+0x1d74>
     510: d2800103     	mov	x3, #8
     514: f80903e3     	stur	x3, [sp, #144]
     518: 9100c3e5     	add	x5, sp, #48
     51c: f80883e5     	stur	x5, [sp, #136]
     520: 9000000a     	adrp	x10, 0x0 <_mech_compact_closed_v2+0x520>
		0000000000000520:  ARM64_RELOC_GOT_LOAD_PAGE21	_mech_compact_allocate
     524: f940014a     	ldr	x10, [x10]
		0000000000000524:  ARM64_RELOC_GOT_LOAD_PAGEOFF12	_mech_compact_allocate
     528: f84603e0     	ldur	x0, [sp, #96]
     52c: f84983e1     	ldur	x1, [sp, #152]
     530: f84903e2     	ldur	x2, [sp, #144]
     534: f84a83e4     	ldur	x4, [sp, #168]
     538: d63f0140     	blr	x10
     53c: b500c200     	cbnz	x0, 0x1d7c <_mech_compact_closed_v2+0x1d7c>
     540: f84303fa     	ldur	x26, [sp, #48]
     544: f84403ec     	ldur	x12, [sp, #64]
     548: f80803ec     	stur	x12, [sp, #128]
     54c: f84583fc     	ldur	x28, [sp, #88]
     550: f84983e4     	ldur	x4, [sp, #152]
     554: f100009f     	cmp	x4, #0
     558: 54000140     	b.eq	0x580 <_mech_compact_closed_v2+0x580>
     55c: b400c578     	cbz	x24, 0x1e08 <_mech_compact_closed_v2+0x1e08>
     560: 9ad80883     	udiv	x3, x4, x24
     564: 0f000410     	movi.2s	v16, #0
     568: d37df305     	lsl	x5, x24, #3
     56c: d37df066     	lsl	x6, x3, #3
     570: 4f00e411     	movi.16b	v17, #0
     574: f84a83e7     	ldur	x7, [sp, #168]
     578: eb0300ff     	cmp	x7, x3
     57c: 54003843     	b.lo	0xc84 <_mech_compact_closed_v2+0xc84>
     580: b500007c     	cbnz	x28, 0x58c <_mech_compact_closed_v2+0x58c>
     584: f84f83e1     	ldur	x1, [sp, #248]
     588: 14000005     	b	0x59c <_mech_compact_closed_v2+0x59c>
     58c: f9400380     	ldr	x0, [x28]
     590: 91000400     	add	x0, x0, #1
     594: f9000380     	str	x0, [x28]
     598: f84f83e1     	ldur	x1, [sp, #248]
     59c: b5000061     	cbnz	x1, 0x5a8 <_mech_compact_closed_v2+0x5a8>
     5a0: f94083e1     	ldr	x1, [sp, #256]
     5a4: 1400000d     	b	0x5d8 <_mech_compact_closed_v2+0x5d8>
     5a8: f9400020     	ldr	x0, [x1]
     5ac: d1000400     	sub	x0, x0, #1
     5b0: f9000020     	str	x0, [x1]
     5b4: b4000060     	cbz	x0, 0x5c0 <_mech_compact_closed_v2+0x5c0>
     5b8: f94083e1     	ldr	x1, [sp, #256]
     5bc: 14000007     	b	0x5d8 <_mech_compact_closed_v2+0x5d8>
     5c0: 90000002     	adrp	x2, 0x0 <_mech_compact_closed_v2+0x5c0>
		00000000000005c0:  ARM64_RELOC_GOT_LOAD_PAGE21	_mech_compact_free
     5c4: f9400042     	ldr	x2, [x2]
		00000000000005c4:  ARM64_RELOC_GOT_LOAD_PAGEOFF12	_mech_compact_free
     5c8: f84603e0     	ldur	x0, [sp, #96]
     5cc: d63f0040     	blr	x2
     5d0: b500bda0     	cbnz	x0, 0x1d84 <_mech_compact_closed_v2+0x1d84>
     5d4: f94083e1     	ldr	x1, [sp, #256]
     5d8: b4000161     	cbz	x1, 0x604 <_mech_compact_closed_v2+0x604>
     5dc: f94083e1     	ldr	x1, [sp, #256]
     5e0: f9400020     	ldr	x0, [x1]
     5e4: d1000400     	sub	x0, x0, #1
     5e8: f9000020     	str	x0, [x1]
     5ec: b50000c0     	cbnz	x0, 0x604 <_mech_compact_closed_v2+0x604>
     5f0: 90000002     	adrp	x2, 0x0 <_mech_compact_closed_v2+0x5f0>
		00000000000005f0:  ARM64_RELOC_GOT_LOAD_PAGE21	_mech_compact_free
     5f4: f9400042     	ldr	x2, [x2]
		00000000000005f4:  ARM64_RELOC_GOT_LOAD_PAGEOFF12	_mech_compact_free
     5f8: f84603e0     	ldur	x0, [sp, #96]
     5fc: d63f0040     	blr	x2
     600: b500bc60     	cbnz	x0, 0x1d8c <_mech_compact_closed_v2+0x1d8c>
     604: 9b147e61     	mul	x1, x19, x20
     608: 9bd47e60     	umulh	x0, x19, x20
     60c: f100001f     	cmp	x0, #0
     610: 9a9f07e2     	cset	x2, ne
     614: 52928060     	mov	w0, #37891
     618: 72a00020     	movk	w0, #1, lsl #16
     61c: 53001c42     	uxtb	w2, w2
     620: 7100005f     	cmp	w2, #0
     624: 5400bcc1     	b.ne	0x1dbc <_mech_compact_closed_v2+0x1dbc>
     628: eb1b003f     	cmp	x1, x27
     62c: 9a9f17e0     	cset	x0, eq
     630: f84d03e1     	ldur	x1, [sp, #208]
     634: 0a010000     	and	w0, w0, w1
     638: f84c03e1     	ldur	x1, [sp, #192]
     63c: 0a010001     	and	w1, w0, w1
     640: 52928060     	mov	w0, #37891
     644: 72a00020     	movk	w0, #1, lsl #16
     648: 53001c21     	uxtb	w1, w1
     64c: b400bb81     	cbz	x1, 0x1dbc <_mech_compact_closed_v2+0x1dbc>
     650: f84b03e0     	ldur	x0, [sp, #176]
     654: ab0002a0     	adds	x0, x21, x0
     658: 9a9f37e0     	cset	x0, hs
     65c: 53001c00     	uxtb	w0, w0
     660: 7100001f     	cmp	w0, #0
     664: 9a9f17e0     	cset	x0, eq
     668: f84a03e1     	ldur	x1, [sp, #160]
     66c: 0a000021     	and	w1, w1, w0
     670: 52928060     	mov	w0, #37891
     674: 72a00020     	movk	w0, #1, lsl #16
     678: 53001c21     	uxtb	w1, w1
     67c: b400ba01     	cbz	x1, 0x1dbc <_mech_compact_closed_v2+0x1dbc>
     680: f84e03ec     	ldur	x12, [sp, #224]
     684: 9b197d81     	mul	x1, x12, x25
     688: 9bd97d80     	umulh	x0, x12, x25
     68c: f100001f     	cmp	x0, #0
     690: 9a9f07e2     	cset	x2, ne
     694: 52928060     	mov	w0, #37891
     698: 72a00020     	movk	w0, #1, lsl #16
     69c: 53001c42     	uxtb	w2, w2
     6a0: 7100005f     	cmp	w2, #0
     6a4: 5400b8c1     	b.ne	0x1dbc <_mech_compact_closed_v2+0x1dbc>
     6a8: 52928060     	mov	w0, #37891
     6ac: 72a00020     	movk	w0, #1, lsl #16
     6b0: f84f03e4     	ldur	x4, [sp, #240]
     6b4: eb04003f     	cmp	x1, x4
     6b8: f84e83ee     	ldur	x14, [sp, #232]
     6bc: fa4e0082     	ccmp	x4, x14, #2, eq
     6c0: f84c83ed     	ldur	x13, [sp, #200]
     6c4: fa4d9082     	ccmp	x4, x13, #2, ls
     6c8: 5400b7a8     	b.hi	0x1dbc <_mech_compact_closed_v2+0x1dbc>
     6cc: d37df080     	lsl	x0, x4, #3
     6d0: ab0002c0     	adds	x0, x22, x0
     6d4: 9a9f37e0     	cset	x0, hs
     6d8: f100009f     	cmp	x4, #0
     6dc: 9a9f17e1     	cset	x1, eq
     6e0: f10002df     	cmp	x22, #0
     6e4: 9a9f07e2     	cset	x2, ne
     6e8: 2a020021     	orr	w1, w1, w2
     6ec: 92400ac2     	and	x2, x22, #0x7
     6f0: f100005f     	cmp	x2, #0
     6f4: 9a9f17e2     	cset	x2, eq
     6f8: 0a020021     	and	w1, w1, w2
     6fc: 53001c00     	uxtb	w0, w0
     700: 7100001f     	cmp	w0, #0
     704: 9a9f17e2     	cset	x2, eq
     708: 0a020021     	and	w1, w1, w2
     70c: 52928060     	mov	w0, #37891
     710: 72a00020     	movk	w0, #1, lsl #16
     714: 53001c21     	uxtb	w1, w1
     718: b400b521     	cbz	x1, 0x1dbc <_mech_compact_closed_v2+0x1dbc>
     71c: 52928060     	mov	w0, #37891
     720: 72a00020     	movk	w0, #1, lsl #16
     724: eb0c029f     	cmp	x20, x12
     728: 5400b4a1     	b.ne	0x1dbc <_mech_compact_closed_v2+0x1dbc>
     72c: 9b197e64     	mul	x4, x19, x25
     730: f80783e4     	stur	x4, [sp, #120]
     734: 9bd97e66     	umulh	x6, x19, x25
     738: f10000df     	cmp	x6, #0
     73c: 9a9f07e9     	cset	x9, ne
     740: 52928060     	mov	w0, #37891
     744: 72a00020     	movk	w0, #1, lsl #16
     748: 53001d27     	uxtb	w7, w9
     74c: 710000ff     	cmp	w7, #0
     750: 5400b361     	b.ne	0x1dbc <_mech_compact_closed_v2+0x1dbc>
     754: 9000000a     	adrp	x10, 0x0 <_mech_compact_closed_v2+0x754>
		0000000000000754:  ARM64_RELOC_GOT_LOAD_PAGE21	_mech_compact_allocate
     758: f940014a     	ldr	x10, [x10]
		0000000000000758:  ARM64_RELOC_GOT_LOAD_PAGEOFF12	_mech_compact_allocate
     75c: f84903e3     	ldur	x3, [sp, #144]
     760: f84883e5     	ldur	x5, [sp, #136]
     764: f84603e0     	ldur	x0, [sp, #96]
     768: f84783e1     	ldur	x1, [sp, #120]
     76c: f84a83e4     	ldur	x4, [sp, #168]
     770: aa0303e2     	mov	x2, x3
     774: d63f0140     	blr	x10
     778: b500b220     	cbnz	x0, 0x1dbc <_mech_compact_closed_v2+0x1dbc>
     77c: f84303f7     	ldur	x23, [sp, #48]
     780: f84403ec     	ldur	x12, [sp, #64]
     784: f80703ec     	stur	x12, [sp, #112]
     788: f84583fb     	ldur	x27, [sp, #88]
     78c: f84783e4     	ldur	x4, [sp, #120]
     790: f100009f     	cmp	x4, #0
     794: 54000120     	b.eq	0x7b8 <_mech_compact_closed_v2+0x7b8>
     798: b400b3b9     	cbz	x25, 0x1e0c <_mech_compact_closed_v2+0x1e0c>
     79c: 9ad90880     	udiv	x0, x4, x25
     7a0: 0f000410     	movi.2s	v16, #0
     7a4: d37df323     	lsl	x3, x25, #3
     7a8: 4f00e411     	movi.16b	v17, #0
     7ac: f84a83e1     	ldur	x1, [sp, #168]
     7b0: eb00003f     	cmp	x1, x0
     7b4: 54000c23     	b.lo	0x938 <_mech_compact_closed_v2+0x938>
     7b8: b500007b     	cbnz	x27, 0x7c4 <_mech_compact_closed_v2+0x7c4>
     7bc: f94083e1     	ldr	x1, [sp, #256]
     7c0: 14000005     	b	0x7d4 <_mech_compact_closed_v2+0x7d4>
     7c4: f9400360     	ldr	x0, [x27]
     7c8: 91000400     	add	x0, x0, #1
     7cc: f9000360     	str	x0, [x27]
     7d0: f94083e1     	ldr	x1, [sp, #256]
     7d4: f94083e1     	ldr	x1, [sp, #256]
     7d8: b5000061     	cbnz	x1, 0x7e4 <_mech_compact_closed_v2+0x7e4>
     7dc: f84d83e1     	ldur	x1, [sp, #216]
     7e0: 1400000d     	b	0x814 <_mech_compact_closed_v2+0x814>
     7e4: f9400020     	ldr	x0, [x1]
     7e8: d1000400     	sub	x0, x0, #1
     7ec: f9000020     	str	x0, [x1]
     7f0: b4000060     	cbz	x0, 0x7fc <_mech_compact_closed_v2+0x7fc>
     7f4: f84d83e1     	ldur	x1, [sp, #216]
     7f8: 14000007     	b	0x814 <_mech_compact_closed_v2+0x814>
     7fc: 90000002     	adrp	x2, 0x0 <_mech_compact_closed_v2+0x7fc>
		00000000000007fc:  ARM64_RELOC_GOT_LOAD_PAGE21	_mech_compact_free
     800: f9400042     	ldr	x2, [x2]
		0000000000000800:  ARM64_RELOC_GOT_LOAD_PAGEOFF12	_mech_compact_free
     804: f84603e0     	ldur	x0, [sp, #96]
     808: d63f0040     	blr	x2
     80c: b500ad80     	cbnz	x0, 0x1dbc <_mech_compact_closed_v2+0x1dbc>
     810: f84d83e1     	ldur	x1, [sp, #216]
     814: b4000161     	cbz	x1, 0x840 <_mech_compact_closed_v2+0x840>
     818: f84d83e1     	ldur	x1, [sp, #216]
     81c: f9400020     	ldr	x0, [x1]
     820: d1000400     	sub	x0, x0, #1
     824: f9000020     	str	x0, [x1]
     828: b50000c0     	cbnz	x0, 0x840 <_mech_compact_closed_v2+0x840>
     82c: 90000002     	adrp	x2, 0x0 <_mech_compact_closed_v2+0x82c>
		000000000000082c:  ARM64_RELOC_GOT_LOAD_PAGE21	_mech_compact_free
     830: f9400042     	ldr	x2, [x2]
		0000000000000830:  ARM64_RELOC_GOT_LOAD_PAGEOFF12	_mech_compact_free
     834: f84603e0     	ldur	x0, [sp, #96]
     838: d63f0040     	blr	x2
     83c: b500ac00     	cbnz	x0, 0x1dbc <_mech_compact_closed_v2+0x1dbc>
     840: b400009c     	cbz	x28, 0x850 <_mech_compact_closed_v2+0x850>
     844: f9400380     	ldr	x0, [x28]
     848: 91000400     	add	x0, x0, #1
     84c: f9000380     	str	x0, [x28]
     850: b400009b     	cbz	x27, 0x860 <_mech_compact_closed_v2+0x860>
     854: f9400360     	ldr	x0, [x27]
     858: 91000400     	add	x0, x0, #1
     85c: f9000360     	str	x0, [x27]
     860: b400017c     	cbz	x28, 0x88c <_mech_compact_closed_v2+0x88c>
     864: f9400380     	ldr	x0, [x28]
     868: d1000400     	sub	x0, x0, #1
     86c: f9000380     	str	x0, [x28]
     870: b50000e0     	cbnz	x0, 0x88c <_mech_compact_closed_v2+0x88c>
     874: 90000002     	adrp	x2, 0x0 <_mech_compact_closed_v2+0x874>
		0000000000000874:  ARM64_RELOC_GOT_LOAD_PAGE21	_mech_compact_free
     878: f9400042     	ldr	x2, [x2]
		0000000000000878:  ARM64_RELOC_GOT_LOAD_PAGEOFF12	_mech_compact_free
     87c: f84603e0     	ldur	x0, [sp, #96]
     880: aa1c03e1     	mov	x1, x28
     884: d63f0040     	blr	x2
     888: b500a860     	cbnz	x0, 0x1d94 <_mech_compact_closed_v2+0x1d94>
     88c: b500007b     	cbnz	x27, 0x898 <_mech_compact_closed_v2+0x898>
     890: f84683e2     	ldur	x2, [sp, #104]
     894: 1400000e     	b	0x8cc <_mech_compact_closed_v2+0x8cc>
     898: f9400360     	ldr	x0, [x27]
     89c: d1000400     	sub	x0, x0, #1
     8a0: f9000360     	str	x0, [x27]
     8a4: b4000060     	cbz	x0, 0x8b0 <_mech_compact_closed_v2+0x8b0>
     8a8: f84683e2     	ldur	x2, [sp, #104]
     8ac: 14000008     	b	0x8cc <_mech_compact_closed_v2+0x8cc>
     8b0: 90000002     	adrp	x2, 0x0 <_mech_compact_closed_v2+0x8b0>
		00000000000008b0:  ARM64_RELOC_GOT_LOAD_PAGE21	_mech_compact_free
     8b4: f9400042     	ldr	x2, [x2]
		00000000000008b4:  ARM64_RELOC_GOT_LOAD_PAGEOFF12	_mech_compact_free
     8b8: f84603e0     	ldur	x0, [sp, #96]
     8bc: aa1b03e1     	mov	x1, x27
     8c0: d63f0040     	blr	x2
     8c4: b500a680     	cbnz	x0, 0x1d94 <_mech_compact_closed_v2+0x1d94>
     8c8: f84683e2     	ldur	x2, [sp, #104]
     8cc: f900005a     	str	x26, [x2]
     8d0: f84983e4     	ldur	x4, [sp, #152]
     8d4: f9000444     	str	x4, [x2, #8]
     8d8: f84803e0     	ldur	x0, [sp, #128]
     8dc: f9000840     	str	x0, [x2, #16]
     8e0: f9000c54     	str	x20, [x2, #24]
     8e4: f9001058     	str	x24, [x2, #32]
     8e8: f900145c     	str	x28, [x2, #40]
     8ec: f9001857     	str	x23, [x2, #48]
     8f0: f84783e4     	ldur	x4, [sp, #120]
     8f4: f9001c44     	str	x4, [x2, #56]
     8f8: f84703e4     	ldur	x4, [sp, #112]
     8fc: f9002044     	str	x4, [x2, #64]
     900: f9002453     	str	x19, [x2, #72]
     904: f9002859     	str	x25, [x2, #80]
     908: f9002c5b     	str	x27, [x2, #88]
     90c: f84a83e1     	ldur	x1, [sp, #168]
     910: aa0103e0     	mov	x0, x1
     914: 910443ff     	add	sp, sp, #272
     918: 6cc127e8     	ldp	d8, d9, [sp], #16
     91c: a8c153f3     	ldp	x19, x20, [sp], #16
     920: a8c15bf5     	ldp	x21, x22, [sp], #16
     924: a8c163f7     	ldp	x23, x24, [sp], #16
     928: a8c16bf9     	ldp	x25, x26, [sp], #16
     92c: a8c173fb     	ldp	x27, x28, [sp], #16
     930: a8c17bfd     	ldp	x29, x30, [sp], #16
     934: d65f0fff     	retab
     938: f84683e2     	ldur	x2, [sp, #104]
     93c: f84703e4     	ldur	x4, [sp, #112]
     940: cb010005     	sub	x5, x0, x1
     944: f10010bf     	cmp	x5, #4
     948: 54000e42     	b.hs	0xb10 <_mech_compact_closed_v2+0xb10>
     94c: f10008bf     	cmp	x5, #2
     950: 54000622     	b.hs	0xa14 <_mech_compact_closed_v2+0xa14>
     954: f84a83e9     	ldur	x9, [sp, #168]
     958: eb19013f     	cmp	x9, x25
     95c: 540000a3     	b.lo	0x970 <_mech_compact_closed_v2+0x970>
     960: 91000421     	add	x1, x1, #1
     964: f80683e2     	stur	x2, [sp, #104]
     968: f80703e4     	stur	x4, [sp, #112]
     96c: 17ffff91     	b	0x7b0 <_mech_compact_closed_v2+0x7b0>
     970: cb090325     	sub	x5, x25, x9
     974: f10008bf     	cmp	x5, #2
     978: 54000262     	b.hs	0x9c4 <_mech_compact_closed_v2+0x9c4>
     97c: f84a83e5     	ldur	x5, [sp, #168]
     980: 4eb01e15     	mov.16b	v21, v16
     984: eb1400bf     	cmp	x5, x20
     988: 540000a3     	b.lo	0x99c <_mech_compact_closed_v2+0x99c>
     98c: 9b192425     	madd	x5, x1, x25, x9
     990: fc257af5     	str	d21, [x23, x5, lsl #3]
     994: 91000529     	add	x9, x9, #1
     998: 17fffff0     	b	0x958 <_mech_compact_closed_v2+0x958>
     99c: 8b090ec6     	add	x6, x22, x9, lsl #3
     9a0: 9b037ca7     	mul	x7, x5, x3
     9a4: fc6768c0     	ldr	d0, [x6, x7]
     9a8: 9b147c26     	mul	x6, x1, x20
     9ac: 8b060ea6     	add	x6, x21, x6, lsl #3
     9b0: fc6578c1     	ldr	d1, [x6, x5, lsl #3]
     9b4: 910004a5     	add	x5, x5, #1
     9b8: 1e600820     	fmul	d0, d1, d0
     9bc: 1e602ab5     	fadd	d21, d21, d0
     9c0: 17fffff1     	b	0x984 <_mech_compact_closed_v2+0x984>
     9c4: f84a83e5     	ldur	x5, [sp, #168]
     9c8: 4eb11e20     	mov.16b	v0, v17
     9cc: eb1400bf     	cmp	x5, x20
     9d0: 540000c3     	b.lo	0x9e8 <_mech_compact_closed_v2+0x9e8>
     9d4: 9b192425     	madd	x5, x1, x25, x9
     9d8: d37df0a5     	lsl	x5, x5, #3
     9dc: 3ca56ae0     	str	q0, [x23, x5]
     9e0: 91000929     	add	x9, x9, #2
     9e4: 17ffffdd     	b	0x958 <_mech_compact_closed_v2+0x958>
     9e8: 8b090ec6     	add	x6, x22, x9, lsl #3
     9ec: 9b037ca7     	mul	x7, x5, x3
     9f0: 3ce768c1     	ldr	q1, [x6, x7]
     9f4: 9b147c26     	mul	x6, x1, x20
     9f8: 8b060ea6     	add	x6, x21, x6, lsl #3
     9fc: 8b050cc6     	add	x6, x6, x5, lsl #3
     a00: 910004a5     	add	x5, x5, #1
     a04: 4d40ccc2     	ld1r.2d	{ v2 }, [x6]
     a08: 6e61dc41     	fmul.2d	v1, v2, v1
     a0c: 4e61d400     	fadd.2d	v0, v0, v1
     a10: 17ffffef     	b	0x9cc <_mech_compact_closed_v2+0x9cc>
     a14: f84a83e5     	ldur	x5, [sp, #168]
     a18: eb1900bf     	cmp	x5, x25
     a1c: 540000a3     	b.lo	0xa30 <_mech_compact_closed_v2+0xa30>
     a20: 91000821     	add	x1, x1, #2
     a24: f80683e2     	stur	x2, [sp, #104]
     a28: f80703e4     	stur	x4, [sp, #112]
     a2c: 17ffff61     	b	0x7b0 <_mech_compact_closed_v2+0x7b0>
     a30: cb050326     	sub	x6, x25, x5
     a34: f10008df     	cmp	x6, #2
     a38: 54000342     	b.hs	0xaa0 <_mech_compact_closed_v2+0xaa0>
     a3c: f84a83e6     	ldur	x6, [sp, #168]
     a40: 4eb01e00     	mov.16b	v0, v16
     a44: 4eb01e01     	mov.16b	v1, v16
     a48: eb1400df     	cmp	x6, x20
     a4c: 540000e3     	b.lo	0xa68 <_mech_compact_closed_v2+0xa68>
     a50: 9b191426     	madd	x6, x1, x25, x5
     a54: fc267ae1     	str	d1, [x23, x6, lsl #3]
     a58: 8b1900c6     	add	x6, x6, x25
     a5c: fc267ae0     	str	d0, [x23, x6, lsl #3]
     a60: 910004a5     	add	x5, x5, #1
     a64: 17ffffed     	b	0xa18 <_mech_compact_closed_v2+0xa18>
     a68: 8b050ec7     	add	x7, x22, x5, lsl #3
     a6c: 9b037cc8     	mul	x8, x6, x3
     a70: fc6868e2     	ldr	d2, [x7, x8]
     a74: 9b147c27     	mul	x7, x1, x20
     a78: 8b070ea7     	add	x7, x21, x7, lsl #3
     a7c: 8b060ce8     	add	x8, x7, x6, lsl #3
     a80: fc6678e4     	ldr	d4, [x7, x6, lsl #3]
     a84: fc747903     	ldr	d3, [x8, x20, lsl #3]
     a88: 910004c6     	add	x6, x6, #1
     a8c: 1e620884     	fmul	d4, d4, d2
     a90: 1e642821     	fadd	d1, d1, d4
     a94: 1e620862     	fmul	d2, d3, d2
     a98: 1e622800     	fadd	d0, d0, d2
     a9c: 17ffffeb     	b	0xa48 <_mech_compact_closed_v2+0xa48>
     aa0: f84a83ef     	ldur	x15, [sp, #168]
     aa4: 4eb11e32     	mov.16b	v18, v17
     aa8: 4eb11e33     	mov.16b	v19, v17
     aac: eb1401ff     	cmp	x15, x20
     ab0: 54000123     	b.lo	0xad4 <_mech_compact_closed_v2+0xad4>
     ab4: 9b191426     	madd	x6, x1, x25, x5
     ab8: d37df0c7     	lsl	x7, x6, #3
     abc: 3ca76af3     	str	q19, [x23, x7]
     ac0: 8b1900c6     	add	x6, x6, x25
     ac4: d37df0c6     	lsl	x6, x6, #3
     ac8: 3ca66af2     	str	q18, [x23, x6]
     acc: 910008a5     	add	x5, x5, #2
     ad0: 17ffffd2     	b	0xa18 <_mech_compact_closed_v2+0xa18>
     ad4: 8b050ec6     	add	x6, x22, x5, lsl #3
     ad8: 9b037de7     	mul	x7, x15, x3
     adc: 3ce768c0     	ldr	q0, [x6, x7]
     ae0: 9b147c26     	mul	x6, x1, x20
     ae4: 8b060ea6     	add	x6, x21, x6, lsl #3
     ae8: 8b0f0cc7     	add	x7, x6, x15, lsl #3
     aec: 8b140ce6     	add	x6, x7, x20, lsl #3
     af0: 910005ef     	add	x15, x15, #1
     af4: 4d40cce1     	ld1r.2d	{ v1 }, [x7]
     af8: 6e60dc21     	fmul.2d	v1, v1, v0
     afc: 4e61d673     	fadd.2d	v19, v19, v1
     b00: 4d40ccc1     	ld1r.2d	{ v1 }, [x6]
     b04: 6e60dc20     	fmul.2d	v0, v1, v0
     b08: 4e60d652     	fadd.2d	v18, v18, v0
     b0c: 17ffffe8     	b	0xaac <_mech_compact_closed_v2+0xaac>
     b10: f84a83e5     	ldur	x5, [sp, #168]
     b14: eb1900bf     	cmp	x5, x25
     b18: 540000a3     	b.lo	0xb2c <_mech_compact_closed_v2+0xb2c>
     b1c: 91001021     	add	x1, x1, #4
     b20: f80683e2     	stur	x2, [sp, #104]
     b24: f80703e4     	stur	x4, [sp, #112]
     b28: 17ffff22     	b	0x7b0 <_mech_compact_closed_v2+0x7b0>
     b2c: cb050326     	sub	x6, x25, x5
     b30: f10008df     	cmp	x6, #2
     b34: 54000502     	b.hs	0xbd4 <_mech_compact_closed_v2+0xbd4>
     b38: f84a83e6     	ldur	x6, [sp, #168]
     b3c: 4eb01e00     	mov.16b	v0, v16
     b40: 4eb01e01     	mov.16b	v1, v16
     b44: 4eb01e02     	mov.16b	v2, v16
     b48: 4eb01e03     	mov.16b	v3, v16
     b4c: eb1400df     	cmp	x6, x20
     b50: 54000163     	b.lo	0xb7c <_mech_compact_closed_v2+0xb7c>
     b54: 9b191427     	madd	x7, x1, x25, x5
     b58: fc277ae3     	str	d3, [x23, x7, lsl #3]
     b5c: 8b1900e8     	add	x8, x7, x25
     b60: fc287ae2     	str	d2, [x23, x8, lsl #3]
     b64: 8b190109     	add	x9, x8, x25
     b68: fc297ae1     	str	d1, [x23, x9, lsl #3]
     b6c: 8b19012a     	add	x10, x9, x25
     b70: fc2a7ae0     	str	d0, [x23, x10, lsl #3]
     b74: 910004a5     	add	x5, x5, #1
     b78: 17ffffe7     	b	0xb14 <_mech_compact_closed_v2+0xb14>
     b7c: 8b050ecc     	add	x12, x22, x5, lsl #3
     b80: 9b037ccd     	mul	x13, x6, x3
     b84: fc6d6992     	ldr	d18, [x12, x13]
     b88: 9b147c2c     	mul	x12, x1, x20
     b8c: 8b0c0ead     	add	x13, x21, x12, lsl #3
     b90: 8b060dac     	add	x12, x13, x6, lsl #3
     b94: fc6679b4     	ldr	d20, [x13, x6, lsl #3]
     b98: 8b140d8d     	add	x13, x12, x20, lsl #3
     b9c: fc747995     	ldr	d21, [x12, x20, lsl #3]
     ba0: 8b140dac     	add	x12, x13, x20, lsl #3
     ba4: fc7479b6     	ldr	d22, [x13, x20, lsl #3]
     ba8: fc747993     	ldr	d19, [x12, x20, lsl #3]
     bac: 910004c6     	add	x6, x6, #1
     bb0: 1e720a94     	fmul	d20, d20, d18
     bb4: 1e742863     	fadd	d3, d3, d20
     bb8: 1e720ab4     	fmul	d20, d21, d18
     bbc: 1e742842     	fadd	d2, d2, d20
     bc0: 1e720ad4     	fmul	d20, d22, d18
     bc4: 1e742821     	fadd	d1, d1, d20
     bc8: 1e720a72     	fmul	d18, d19, d18
     bcc: 1e722800     	fadd	d0, d0, d18
     bd0: 17ffffdf     	b	0xb4c <_mech_compact_closed_v2+0xb4c>
     bd4: f84a83ea     	ldur	x10, [sp, #168]
     bd8: 4eb11e32     	mov.16b	v18, v17
     bdc: 4eb11e33     	mov.16b	v19, v17
     be0: 4eb11e34     	mov.16b	v20, v17
     be4: 4eb11e35     	mov.16b	v21, v17
     be8: eb14015f     	cmp	x10, x20
     bec: 540001e3     	b.lo	0xc28 <_mech_compact_closed_v2+0xc28>
     bf0: 9b191426     	madd	x6, x1, x25, x5
     bf4: d37df0c7     	lsl	x7, x6, #3
     bf8: 3ca76af5     	str	q21, [x23, x7]
     bfc: 8b1900c6     	add	x6, x6, x25
     c00: d37df0c7     	lsl	x7, x6, #3
     c04: 3ca76af4     	str	q20, [x23, x7]
     c08: 8b1900c6     	add	x6, x6, x25
     c0c: d37df0c7     	lsl	x7, x6, #3
     c10: 3ca76af3     	str	q19, [x23, x7]
     c14: 8b1900c6     	add	x6, x6, x25
     c18: d37df0c6     	lsl	x6, x6, #3
     c1c: 3ca66af2     	str	q18, [x23, x6]
     c20: 910008a5     	add	x5, x5, #2
     c24: 17ffffbc     	b	0xb14 <_mech_compact_closed_v2+0xb14>
     c28: 8b050ec6     	add	x6, x22, x5, lsl #3
     c2c: 9b037d47     	mul	x7, x10, x3
     c30: 3ce768d6     	ldr	q22, [x6, x7]
     c34: 9b147c26     	mul	x6, x1, x20
     c38: 8b060ea6     	add	x6, x21, x6, lsl #3
     c3c: 8b0a0cc9     	add	x9, x6, x10, lsl #3
     c40: 8b140d28     	add	x8, x9, x20, lsl #3
     c44: 8b140d07     	add	x7, x8, x20, lsl #3
     c48: 8b140ce6     	add	x6, x7, x20, lsl #3
     c4c: 9100054a     	add	x10, x10, #1
     c50: 4d40cd37     	ld1r.2d	{ v23 }, [x9]
     c54: 6e76def7     	fmul.2d	v23, v23, v22
     c58: 4e77d6b5     	fadd.2d	v21, v21, v23
     c5c: 4d40cd17     	ld1r.2d	{ v23 }, [x8]
     c60: 6e76def7     	fmul.2d	v23, v23, v22
     c64: 4e77d694     	fadd.2d	v20, v20, v23
     c68: 4d40ccf7     	ld1r.2d	{ v23 }, [x7]
     c6c: 6e76def7     	fmul.2d	v23, v23, v22
     c70: 4e77d673     	fadd.2d	v19, v19, v23
     c74: 4d40ccd7     	ld1r.2d	{ v23 }, [x6]
     c78: 6e76def6     	fmul.2d	v22, v23, v22
     c7c: 4e76d652     	fadd.2d	v18, v18, v22
     c80: 17ffffda     	b	0xbe8 <_mech_compact_closed_v2+0xbe8>
     c84: f84f83e1     	ldur	x1, [sp, #248]
     c88: f84683e2     	ldur	x2, [sp, #104]
     c8c: f84f03e4     	ldur	x4, [sp, #240]
     c90: f84e03ec     	ldur	x12, [sp, #224]
     c94: f84c83ed     	ldur	x13, [sp, #200]
     c98: f84e83ee     	ldur	x14, [sp, #232]
     c9c: cb070060     	sub	x0, x3, x7
     ca0: f100101f     	cmp	x0, #4
     ca4: 54000f02     	b.hs	0xe84 <_mech_compact_closed_v2+0xe84>
     ca8: f100081f     	cmp	x0, #2
     cac: 54000682     	b.hs	0xd7c <_mech_compact_closed_v2+0xd7c>
     cb0: f84a83e0     	ldur	x0, [sp, #168]
     cb4: eb18001f     	cmp	x0, x24
     cb8: 54000123     	b.lo	0xcdc <_mech_compact_closed_v2+0xcdc>
     cbc: 910004e7     	add	x7, x7, #1
     cc0: f80683e2     	stur	x2, [sp, #104]
     cc4: f80c83ed     	stur	x13, [sp, #200]
     cc8: f80e03ec     	stur	x12, [sp, #224]
     ccc: f80e83ee     	stur	x14, [sp, #232]
     cd0: f80f03e4     	stur	x4, [sp, #240]
     cd4: f80f83e1     	stur	x1, [sp, #248]
     cd8: 17fffe28     	b	0x578 <_mech_compact_closed_v2+0x578>
     cdc: cb000308     	sub	x8, x24, x0
     ce0: f100091f     	cmp	x8, #2
     ce4: 54000262     	b.hs	0xd30 <_mech_compact_closed_v2+0xd30>
     ce8: f84a83ef     	ldur	x15, [sp, #168]
     cec: 4eb01e00     	mov.16b	v0, v16
     cf0: eb1301ff     	cmp	x15, x19
     cf4: 540000a3     	b.lo	0xd08 <_mech_compact_closed_v2+0xd08>
     cf8: 9b1800e8     	madd	x8, x7, x24, x0
     cfc: fc287b40     	str	d0, [x26, x8, lsl #3]
     d00: 91000400     	add	x0, x0, #1
     d04: 17ffffec     	b	0xcb4 <_mech_compact_closed_v2+0xcb4>
     d08: 8b000ee8     	add	x8, x23, x0, lsl #3
     d0c: 9b057de9     	mul	x9, x15, x5
     d10: fc696901     	ldr	d1, [x8, x9]
     d14: 8b070ea8     	add	x8, x21, x7, lsl #3
     d18: 9b067de9     	mul	x9, x15, x6
     d1c: fc696902     	ldr	d2, [x8, x9]
     d20: 910005ef     	add	x15, x15, #1
     d24: 1e610841     	fmul	d1, d2, d1
     d28: 1e612800     	fadd	d0, d0, d1
     d2c: 17fffff1     	b	0xcf0 <_mech_compact_closed_v2+0xcf0>
     d30: f84a83ef     	ldur	x15, [sp, #168]
     d34: 4eb11e32     	mov.16b	v18, v17
     d38: eb1301ff     	cmp	x15, x19
     d3c: 540000c3     	b.lo	0xd54 <_mech_compact_closed_v2+0xd54>
     d40: 9b1800e8     	madd	x8, x7, x24, x0
     d44: d37df108     	lsl	x8, x8, #3
     d48: 3ca86b52     	str	q18, [x26, x8]
     d4c: 91000800     	add	x0, x0, #2
     d50: 17ffffd9     	b	0xcb4 <_mech_compact_closed_v2+0xcb4>
     d54: 8b000ee8     	add	x8, x23, x0, lsl #3
     d58: 9b057de9     	mul	x9, x15, x5
     d5c: 3ce96900     	ldr	q0, [x8, x9]
     d60: 8b070ea8     	add	x8, x21, x7, lsl #3
     d64: 9b0621e8     	madd	x8, x15, x6, x8
     d68: 910005ef     	add	x15, x15, #1
     d6c: 4d40cd01     	ld1r.2d	{ v1 }, [x8]
     d70: 6e60dc20     	fmul.2d	v0, v1, v0
     d74: 4e60d652     	fadd.2d	v18, v18, v0
     d78: 17fffff0     	b	0xd38 <_mech_compact_closed_v2+0xd38>
     d7c: f84a83e0     	ldur	x0, [sp, #168]
     d80: eb18001f     	cmp	x0, x24
     d84: 54000123     	b.lo	0xda8 <_mech_compact_closed_v2+0xda8>
     d88: 910008e7     	add	x7, x7, #2
     d8c: f80683e2     	stur	x2, [sp, #104]
     d90: f80c83ed     	stur	x13, [sp, #200]
     d94: f80e03ec     	stur	x12, [sp, #224]
     d98: f80e83ee     	stur	x14, [sp, #232]
     d9c: f80f03e4     	stur	x4, [sp, #240]
     da0: f80f83e1     	stur	x1, [sp, #248]
     da4: 17fffdf5     	b	0x578 <_mech_compact_closed_v2+0x578>
     da8: cb000308     	sub	x8, x24, x0
     dac: f100091f     	cmp	x8, #2
     db0: 54000342     	b.hs	0xe18 <_mech_compact_closed_v2+0xe18>
     db4: f84a83ef     	ldur	x15, [sp, #168]
     db8: 4eb01e00     	mov.16b	v0, v16
     dbc: 4eb01e01     	mov.16b	v1, v16
     dc0: eb1301ff     	cmp	x15, x19
     dc4: 540000e3     	b.lo	0xde0 <_mech_compact_closed_v2+0xde0>
     dc8: 9b1800e8     	madd	x8, x7, x24, x0
     dcc: fc287b41     	str	d1, [x26, x8, lsl #3]
     dd0: 8b180108     	add	x8, x8, x24
     dd4: fc287b40     	str	d0, [x26, x8, lsl #3]
     dd8: 91000400     	add	x0, x0, #1
     ddc: 17ffffe9     	b	0xd80 <_mech_compact_closed_v2+0xd80>
     de0: 8b000ee8     	add	x8, x23, x0, lsl #3
     de4: 9b057de9     	mul	x9, x15, x5
     de8: fc696902     	ldr	d2, [x8, x9]
     dec: 8b070ea8     	add	x8, x21, x7, lsl #3
     df0: 9b067de9     	mul	x9, x15, x6
     df4: fc696903     	ldr	d3, [x8, x9]
     df8: 91002108     	add	x8, x8, #8
     dfc: fc696904     	ldr	d4, [x8, x9]
     e00: 910005ef     	add	x15, x15, #1
     e04: 1e620863     	fmul	d3, d3, d2
     e08: 1e632821     	fadd	d1, d1, d3
     e0c: 1e620882     	fmul	d2, d4, d2
     e10: 1e622800     	fadd	d0, d0, d2
     e14: 17ffffeb     	b	0xdc0 <_mech_compact_closed_v2+0xdc0>
     e18: f84a83ef     	ldur	x15, [sp, #168]
     e1c: 4eb11e20     	mov.16b	v0, v17
     e20: 4eb11e21     	mov.16b	v1, v17
     e24: eb1301ff     	cmp	x15, x19
     e28: 54000123     	b.lo	0xe4c <_mech_compact_closed_v2+0xe4c>
     e2c: 9b1800e8     	madd	x8, x7, x24, x0
     e30: d37df109     	lsl	x9, x8, #3
     e34: 3ca96b41     	str	q1, [x26, x9]
     e38: 8b180108     	add	x8, x8, x24
     e3c: d37df108     	lsl	x8, x8, #3
     e40: 3ca86b40     	str	q0, [x26, x8]
     e44: 91000800     	add	x0, x0, #2
     e48: 17ffffce     	b	0xd80 <_mech_compact_closed_v2+0xd80>
     e4c: 8b000ee8     	add	x8, x23, x0, lsl #3
     e50: 9b057de9     	mul	x9, x15, x5
     e54: 3ce96902     	ldr	q2, [x8, x9]
     e58: 8b070ea8     	add	x8, x21, x7, lsl #3
     e5c: 9b0621e9     	madd	x9, x15, x6, x8
     e60: 91002128     	add	x8, x9, #8
     e64: 910005ef     	add	x15, x15, #1
     e68: 4d40cd23     	ld1r.2d	{ v3 }, [x9]
     e6c: 6e62dc63     	fmul.2d	v3, v3, v2
     e70: 4e63d421     	fadd.2d	v1, v1, v3
     e74: 4d40cd03     	ld1r.2d	{ v3 }, [x8]
     e78: 6e62dc62     	fmul.2d	v2, v3, v2
     e7c: 4e62d400     	fadd.2d	v0, v0, v2
     e80: 17ffffe9     	b	0xe24 <_mech_compact_closed_v2+0xe24>
     e84: f84a83ef     	ldur	x15, [sp, #168]
     e88: eb1801ff     	cmp	x15, x24
     e8c: 54000123     	b.lo	0xeb0 <_mech_compact_closed_v2+0xeb0>
     e90: 910010e7     	add	x7, x7, #4
     e94: f80683e2     	stur	x2, [sp, #104]
     e98: f80c83ed     	stur	x13, [sp, #200]
     e9c: f80e03ec     	stur	x12, [sp, #224]
     ea0: f80e83ee     	stur	x14, [sp, #232]
     ea4: f80f03e4     	stur	x4, [sp, #240]
     ea8: f80f83e1     	stur	x1, [sp, #248]
     eac: 17fffdb3     	b	0x578 <_mech_compact_closed_v2+0x578>
     eb0: cb0f0308     	sub	x8, x24, x15
     eb4: f100091f     	cmp	x8, #2
     eb8: 54000502     	b.hs	0xf58 <_mech_compact_closed_v2+0xf58>
     ebc: f84a83e0     	ldur	x0, [sp, #168]
     ec0: 4eb01e13     	mov.16b	v19, v16
     ec4: 4eb01e14     	mov.16b	v20, v16
     ec8: 4eb01e15     	mov.16b	v21, v16
     ecc: 4eb01e16     	mov.16b	v22, v16
     ed0: eb13001f     	cmp	x0, x19
     ed4: 54000163     	b.lo	0xf00 <_mech_compact_closed_v2+0xf00>
     ed8: 9b183ceb     	madd	x11, x7, x24, x15
     edc: fc2b7b53     	str	d19, [x26, x11, lsl #3]
     ee0: 8b180160     	add	x0, x11, x24
     ee4: fc207b54     	str	d20, [x26, x0, lsl #3]
     ee8: 8b180000     	add	x0, x0, x24
     eec: fc207b55     	str	d21, [x26, x0, lsl #3]
     ef0: 8b180000     	add	x0, x0, x24
     ef4: fc207b56     	str	d22, [x26, x0, lsl #3]
     ef8: 910005ef     	add	x15, x15, #1
     efc: 17ffffe3     	b	0xe88 <_mech_compact_closed_v2+0xe88>
     f00: 8b0f0ee8     	add	x8, x23, x15, lsl #3
     f04: 9b057c09     	mul	x9, x0, x5
     f08: fc696912     	ldr	d18, [x8, x9]
     f0c: 8b070ea8     	add	x8, x21, x7, lsl #3
     f10: 9b067c09     	mul	x9, x0, x6
     f14: fc696917     	ldr	d23, [x8, x9]
     f18: 9100210a     	add	x10, x8, #8
     f1c: fc696958     	ldr	d24, [x10, x9]
     f20: 9100410a     	add	x10, x8, #16
     f24: fc696959     	ldr	d25, [x10, x9]
     f28: 91006108     	add	x8, x8, #24
     f2c: fc69691a     	ldr	d26, [x8, x9]
     f30: 91000400     	add	x0, x0, #1
     f34: 1e720af7     	fmul	d23, d23, d18
     f38: 1e772a73     	fadd	d19, d19, d23
     f3c: 1e720b17     	fmul	d23, d24, d18
     f40: 1e772a94     	fadd	d20, d20, d23
     f44: 1e720b37     	fmul	d23, d25, d18
     f48: 1e772ab5     	fadd	d21, d21, d23
     f4c: 1e720b52     	fmul	d18, d26, d18
     f50: 1e722ad6     	fadd	d22, d22, d18
     f54: 17ffffdf     	b	0xed0 <_mech_compact_closed_v2+0xed0>
     f58: f84a83e0     	ldur	x0, [sp, #168]
     f5c: 4eb11e20     	mov.16b	v0, v17
     f60: 4eb11e21     	mov.16b	v1, v17
     f64: 4eb11e22     	mov.16b	v2, v17
     f68: 4eb11e23     	mov.16b	v3, v17
     f6c: eb13001f     	cmp	x0, x19
     f70: 540001e3     	b.lo	0xfac <_mech_compact_closed_v2+0xfac>
     f74: 9b183ce0     	madd	x0, x7, x24, x15
     f78: d37df008     	lsl	x8, x0, #3
     f7c: 3ca86b43     	str	q3, [x26, x8]
     f80: 8b180000     	add	x0, x0, x24
     f84: d37df008     	lsl	x8, x0, #3
     f88: 3ca86b42     	str	q2, [x26, x8]
     f8c: 8b180000     	add	x0, x0, x24
     f90: d37df008     	lsl	x8, x0, #3
     f94: 3ca86b41     	str	q1, [x26, x8]
     f98: 8b180000     	add	x0, x0, x24
     f9c: d37df000     	lsl	x0, x0, #3
     fa0: 3ca06b40     	str	q0, [x26, x0]
     fa4: 910009ef     	add	x15, x15, #2
     fa8: 17ffffb8     	b	0xe88 <_mech_compact_closed_v2+0xe88>
     fac: 8b0f0ee8     	add	x8, x23, x15, lsl #3
     fb0: 9b057c09     	mul	x9, x0, x5
     fb4: 3ce96919     	ldr	q25, [x8, x9]
     fb8: 8b070ea8     	add	x8, x21, x7, lsl #3
     fbc: 9b06200b     	madd	x11, x0, x6, x8
     fc0: 9100216a     	add	x10, x11, #8
     fc4: 91004169     	add	x9, x11, #16
     fc8: 91006168     	add	x8, x11, #24
     fcc: 91000400     	add	x0, x0, #1
     fd0: 4d40cd7a     	ld1r.2d	{ v26 }, [x11]
     fd4: 6e79df5a     	fmul.2d	v26, v26, v25
     fd8: 4e7ad463     	fadd.2d	v3, v3, v26
     fdc: 4d40cd5a     	ld1r.2d	{ v26 }, [x10]
     fe0: 6e79df5a     	fmul.2d	v26, v26, v25
     fe4: 4e7ad442     	fadd.2d	v2, v2, v26
     fe8: 4d40cd3a     	ld1r.2d	{ v26 }, [x9]
     fec: 6e79df5a     	fmul.2d	v26, v26, v25
     ff0: 4e7ad421     	fadd.2d	v1, v1, v26
     ff4: 4d40cd1a     	ld1r.2d	{ v26 }, [x8]
     ff8: 6e79df59     	fmul.2d	v25, v26, v25
     ffc: 4e79d400     	fadd.2d	v0, v0, v25
    1000: 17ffffdb     	b	0xf6c <_mech_compact_closed_v2+0xf6c>
    1004: f84683e2     	ldur	x2, [sp, #104]
    1008: f9400803     	ldr	x3, [x0, #16]
    100c: f9402001     	ldr	x1, [x0, #64]
    1010: d29999a4     	mov	x4, #52429
    1014: f2b99984     	movk	x4, #52428, lsl #16
    1018: f2d99984     	movk	x4, #52428, lsl #32
    101c: f2f99984     	movk	x4, #52428, lsl #48
    1020: 9bc47e84     	umulh	x4, x20, x4
    1024: d343fc84     	lsr	x4, x4, #3
    1028: d2800145     	mov	x5, #10
    102c: 9b057c85     	mul	x5, x4, x5
    1030: d2800046     	mov	x6, #2
    1034: 92400267     	and	x7, x19, #0x1
    1038: d2800008     	mov	x8, #0
    103c: eb1400bf     	cmp	x5, x20
    1040: fa460080     	ccmp	x4, x6, #0, eq
    1044: fa4820e0     	ccmp	x7, x8, #0, hs
    1048: 54004120     	b.eq	0x186c <_mech_compact_closed_v2+0x186c>
    104c: d2955564     	mov	x4, #43691
    1050: f2b55544     	movk	x4, #43690, lsl #16
    1054: f2d55544     	movk	x4, #43690, lsl #32
    1058: f2f55544     	movk	x4, #43690, lsl #48
    105c: 9bc47e64     	umulh	x4, x19, x4
    1060: d2800045     	mov	x5, #2
    1064: d342fc89     	lsr	x9, x4, #2
    1068: d28000c4     	mov	x4, #6
    106c: 9b047d27     	mul	x7, x9, x4
    1070: 92400288     	and	x8, x20, #0x1
    1074: d280000a     	mov	x10, #0
    1078: d280006c     	mov	x12, #3
    107c: 9280000d     	mov	x13, #-1
    1080: 9b0c3524     	madd	x4, x9, x12, x13
    1084: 8b130266     	add	x6, x19, x19
    1088: 9b041a8b     	madd	x11, x20, x4, x6
    108c: d343fe86     	lsr	x6, x20, #3
    1090: d341fe84     	lsr	x4, x20, #1
    1094: 9240048e     	and	x14, x4, #0x3
    1098: 8b0e00ce     	add	x14, x6, x14
    109c: 9b0c35cc     	madd	x12, x14, x12, x13
    10a0: 8b14028d     	add	x13, x20, x20
    10a4: 9b0c366c     	madd	x12, x19, x12, x13
    10a8: eb1300ff     	cmp	x7, x19
    10ac: fa4a0100     	ccmp	x8, x10, #0, eq
    10b0: fa450120     	ccmp	x9, x5, #0, eq
    10b4: fa4c2162     	ccmp	x11, x12, #2, hs
    10b8: 54002cc3     	b.lo	0x1650 <_mech_compact_closed_v2+0x1650>
    10bc: b5000646     	cbnz	x6, 0x1184 <_mech_compact_closed_v2+0x1184>
    10c0: f1000a9f     	cmp	x20, #2
    10c4: 540002e2     	b.hs	0x1120 <_mech_compact_closed_v2+0x1120>
    10c8: fd4002c0     	ldr	d0, [x22]
    10cc: 0f000401     	movi.2s	v1, #0
    10d0: aa1303e4     	mov	x4, x19
    10d4: aa1703e5     	mov	x5, x23
    10d8: aa0103e6     	mov	x6, x1
    10dc: aa1503e7     	mov	x7, x21
    10e0: fd4000a2     	ldr	d2, [x5]
    10e4: fd4000e3     	ldr	d3, [x7]
    10e8: 1e600864     	fmul	d4, d3, d0
    10ec: 0f000405     	movi.2s	v5, #0
    10f0: 1e6428a4     	fadd	d4, d5, d4
    10f4: fd0000c4     	str	d4, [x6]
    10f8: d1000484     	sub	x4, x4, #1
    10fc: 8b140ce7     	add	x7, x7, x20, lsl #3
    1100: 910020c6     	add	x6, x6, #8
    1104: 910020a5     	add	x5, x5, #8
    1108: 1e620862     	fmul	d2, d3, d2
    110c: 1e622821     	fadd	d1, d1, d2
    1110: b5fffe84     	cbnz	x4, 0x10e0 <_mech_compact_closed_v2+0x10e0>
    1114: fd000061     	str	d1, [x3]
    1118: d280002c     	mov	x12, #1
    111c: 14000098     	b	0x137c <_mech_compact_closed_v2+0x137c>
    1120: 3dc002c0     	ldr	q0, [x22]
    1124: 4f00e410     	movi.16b	v16, #0
    1128: 0f000401     	movi.2s	v1, #0
    112c: aa1503e8     	mov	x8, x21
    1130: aa0103e9     	mov	x9, x1
    1134: aa1703ea     	mov	x10, x23
    1138: aa1303eb     	mov	x11, x19
    113c: fd400142     	ldr	d2, [x10]
    1140: 3dc00103     	ldr	q3, [x8]
    1144: 6e60dc64     	fmul.2d	v4, v3, v0
    1148: 1e642825     	fadd	d5, d1, d4
    114c: 5e180484     	mov	d4, v4[1]
    1150: 1e6428a4     	fadd	d4, d5, d4
    1154: fd000124     	str	d4, [x9]
    1158: d100056b     	sub	x11, x11, #1
    115c: 8b140d08     	add	x8, x8, x20, lsl #3
    1160: 91002129     	add	x9, x9, #8
    1164: 9100214a     	add	x10, x10, #8
    1168: 4e080442     	dup.2d	v2, v2[0]
    116c: 6e62dc62     	fmul.2d	v2, v3, v2
    1170: 4e62d610     	fadd.2d	v16, v16, v2
    1174: b5fffe4b     	cbnz	x11, 0x113c <_mech_compact_closed_v2+0x113c>
    1178: 3d800070     	str	q16, [x3]
    117c: d280004c     	mov	x12, #2
    1180: 1400007f     	b	0x137c <_mech_compact_closed_v2+0x137c>
    1184: 3dc002c4     	ldr	q4, [x22]
    1188: 3dc006c3     	ldr	q3, [x22, #16]
    118c: 3dc00ac2     	ldr	q2, [x22, #32]
    1190: 3dc00ec1     	ldr	q1, [x22, #48]
    1194: d341fe64     	lsr	x4, x19, #1
    1198: 4f00e400     	movi.16b	v0, #0
    119c: d37df285     	lsl	x5, x20, #3
    11a0: b4000144     	cbz	x4, 0x11c8 <_mech_compact_closed_v2+0x11c8>
    11a4: aa0103e7     	mov	x7, x1
    11a8: aa1703e8     	mov	x8, x23
    11ac: aa0403e9     	mov	x9, x4
    11b0: aa1503ea     	mov	x10, x21
    11b4: 4ea01c10     	mov.16b	v16, v0
    11b8: 4ea01c11     	mov.16b	v17, v0
    11bc: 4ea01c12     	mov.16b	v18, v0
    11c0: 4ea01c13     	mov.16b	v19, v0
    11c4: 14000009     	b	0x11e8 <_mech_compact_closed_v2+0x11e8>
    11c8: aa0103e7     	mov	x7, x1
    11cc: aa1703e8     	mov	x8, x23
    11d0: aa1503ea     	mov	x10, x21
    11d4: 4ea01c10     	mov.16b	v16, v0
    11d8: 4ea01c11     	mov.16b	v17, v0
    11dc: 4ea01c12     	mov.16b	v18, v0
    11e0: 4ea01c13     	mov.16b	v19, v0
    11e4: 1400003c     	b	0x12d4 <_mech_compact_closed_v2+0x12d4>
    11e8: 3dc00105     	ldr	q5, [x8]
    11ec: 3dc00158     	ldr	q24, [x10]
    11f0: 8b140d4b     	add	x11, x10, x20, lsl #3
    11f4: 3ce56959     	ldr	q25, [x10, x5]
    11f8: 3dc00556     	ldr	q22, [x10, #16]
    11fc: 9100414c     	add	x12, x10, #16
    1200: 3ce56997     	ldr	q23, [x12, x5]
    1204: 3dc00954     	ldr	q20, [x10, #32]
    1208: 9100814c     	add	x12, x10, #32
    120c: 3ce56995     	ldr	q21, [x12, x5]
    1210: 3dc00d46     	ldr	q6, [x10, #48]
    1214: 9100c14a     	add	x10, x10, #48
    1218: 3ce56947     	ldr	q7, [x10, x5]
    121c: 6e64df1a     	fmul.2d	v26, v24, v4
    1220: 6e64df3b     	fmul.2d	v27, v25, v4
    1224: 4edb1b5c     	uzp1.2d	v28, v26, v27
    1228: 4e7cd41c     	fadd.2d	v28, v0, v28
    122c: 4edb5b5a     	uzp2.2d	v26, v26, v27
    1230: 4e7ad79a     	fadd.2d	v26, v28, v26
    1234: 6e63dedb     	fmul.2d	v27, v22, v3
    1238: 6e63defc     	fmul.2d	v28, v23, v3
    123c: 4edc1b7d     	uzp1.2d	v29, v27, v28
    1240: 4e7dd75a     	fadd.2d	v26, v26, v29
    1244: 4edc5b7b     	uzp2.2d	v27, v27, v28
    1248: 4e7bd75a     	fadd.2d	v26, v26, v27
    124c: 6e62de9b     	fmul.2d	v27, v20, v2
    1250: 6e62debc     	fmul.2d	v28, v21, v2
    1254: 4edc1b7d     	uzp1.2d	v29, v27, v28
    1258: 4e7dd75a     	fadd.2d	v26, v26, v29
    125c: 4edc5b7b     	uzp2.2d	v27, v27, v28
    1260: 4e7bd75a     	fadd.2d	v26, v26, v27
    1264: 6e61dcdb     	fmul.2d	v27, v6, v1
    1268: 6e61dcfc     	fmul.2d	v28, v7, v1
    126c: 4edc1b7d     	uzp1.2d	v29, v27, v28
    1270: 4e7dd75a     	fadd.2d	v26, v26, v29
    1274: 4edc5b7b     	uzp2.2d	v27, v27, v28
    1278: 4e7bd75a     	fadd.2d	v26, v26, v27
    127c: 3d8000fa     	str	q26, [x7]
    1280: d1000529     	sub	x9, x9, #1
    1284: 8b140d6a     	add	x10, x11, x20, lsl #3
    1288: 910040e7     	add	x7, x7, #16
    128c: 91004108     	add	x8, x8, #16
    1290: 4fc59318     	fmul.2d	v24, v24, v5[0]
    1294: 4e78d673     	fadd.2d	v19, v19, v24
    1298: 4fc59b38     	fmul.2d	v24, v25, v5[1]
    129c: 4e78d673     	fadd.2d	v19, v19, v24
    12a0: 4fc592d6     	fmul.2d	v22, v22, v5[0]
    12a4: 4e76d652     	fadd.2d	v18, v18, v22
    12a8: 4fc59af6     	fmul.2d	v22, v23, v5[1]
    12ac: 4e76d652     	fadd.2d	v18, v18, v22
    12b0: 4fc59294     	fmul.2d	v20, v20, v5[0]
    12b4: 4e74d631     	fadd.2d	v17, v17, v20
    12b8: 4fc59ab4     	fmul.2d	v20, v21, v5[1]
    12bc: 4e74d631     	fadd.2d	v17, v17, v20
    12c0: 4fc590c6     	fmul.2d	v6, v6, v5[0]
    12c4: 4e66d606     	fadd.2d	v6, v16, v6
    12c8: 4fc598e5     	fmul.2d	v5, v7, v5[1]
    12cc: 4e65d4d0     	fadd.2d	v16, v6, v5
    12d0: b5fff8c9     	cbnz	x9, 0x11e8 <_mech_compact_closed_v2+0x11e8>
    12d4: 36000433     	tbz	w19, #0, 0x1358 <_mech_compact_closed_v2+0x1358>
    12d8: fd400114     	ldr	d20, [x8]
    12dc: 3dc00155     	ldr	q21, [x10]
    12e0: 3dc00547     	ldr	q7, [x10, #16]
    12e4: 3dc00946     	ldr	q6, [x10, #32]
    12e8: 3dc00d45     	ldr	q5, [x10, #48]
    12ec: 0f000416     	movi.2s	v22, #0
    12f0: 6e64dea4     	fmul.2d	v4, v21, v4
    12f4: 1e642ad6     	fadd	d22, d22, d4
    12f8: 5e180484     	mov	d4, v4[1]
    12fc: 1e642ac4     	fadd	d4, d22, d4
    1300: 6e63dce3     	fmul.2d	v3, v7, v3
    1304: 1e632884     	fadd	d4, d4, d3
    1308: 5e180463     	mov	d3, v3[1]
    130c: 1e632883     	fadd	d3, d4, d3
    1310: 6e62dcc2     	fmul.2d	v2, v6, v2
    1314: 1e622863     	fadd	d3, d3, d2
    1318: 5e180442     	mov	d2, v2[1]
    131c: 1e622862     	fadd	d2, d3, d2
    1320: 6e61dca1     	fmul.2d	v1, v5, v1
    1324: 1e612842     	fadd	d2, d2, d1
    1328: 5e180421     	mov	d1, v1[1]
    132c: 1e612841     	fadd	d1, d2, d1
    1330: fd0000e1     	str	d1, [x7]
    1334: 4e080681     	dup.2d	v1, v20[0]
    1338: 6e61dea2     	fmul.2d	v2, v21, v1
    133c: 4e62d673     	fadd.2d	v19, v19, v2
    1340: 6e61dce2     	fmul.2d	v2, v7, v1
    1344: 4e62d652     	fadd.2d	v18, v18, v2
    1348: 6e61dcc2     	fmul.2d	v2, v6, v1
    134c: 4e62d631     	fadd.2d	v17, v17, v2
    1350: 6e61dca1     	fmul.2d	v1, v5, v1
    1354: 4e61d610     	fadd.2d	v16, v16, v1
    1358: 3d800073     	str	q19, [x3]
    135c: 3d800472     	str	q18, [x3, #16]
    1360: 3d800871     	str	q17, [x3, #32]
    1364: 3d800c70     	str	q16, [x3, #48]
    1368: d2800007     	mov	x7, #0
    136c: d10004c6     	sub	x6, x6, #1
    1370: eb0600ff     	cmp	x7, x6
    1374: 54000703     	b.lo	0x1454 <_mech_compact_closed_v2+0x1454>
    1378: 927df28c     	and	x12, x20, #0xfffffffffffffff8
    137c: d2800004     	mov	x4, #0
    1380: cb0c0287     	sub	x7, x20, x12
    1384: d341fce8     	lsr	x8, x7, #1
    1388: eb08009f     	cmp	x4, x8
    138c: 540002e3     	b.lo	0x13e8 <_mech_compact_closed_v2+0x13e8>
    1390: 36003327     	tbz	w7, #0, 0x19f4 <_mech_compact_closed_v2+0x19f4>
    1394: d100068c     	sub	x12, x20, #1
    1398: fc6c7ad0     	ldr	d16, [x22, x12, lsl #3]
    139c: 8b0c0ea4     	add	x4, x21, x12, lsl #3
    13a0: 0f000400     	movi.2s	v0, #0
    13a4: aa1303e5     	mov	x5, x19
    13a8: aa0103e6     	mov	x6, x1
    13ac: fd4002f1     	ldr	d17, [x23]
    13b0: fd4000d3     	ldr	d19, [x6]
    13b4: fd400092     	ldr	d18, [x4]
    13b8: 1e700a54     	fmul	d20, d18, d16
    13bc: 1e742a73     	fadd	d19, d19, d20
    13c0: fd0000d3     	str	d19, [x6]
    13c4: d10004a5     	sub	x5, x5, #1
    13c8: 8b140c84     	add	x4, x4, x20, lsl #3
    13cc: 910020c6     	add	x6, x6, #8
    13d0: 910022f7     	add	x23, x23, #8
    13d4: 1e710a51     	fmul	d17, d18, d17
    13d8: 1e712800     	fadd	d0, d0, d17
    13dc: b5fffe85     	cbnz	x5, 0x13ac <_mech_compact_closed_v2+0x13ac>
    13e0: fc2c7860     	str	d0, [x3, x12, lsl #3]
    13e4: 14000184     	b	0x19f4 <_mech_compact_closed_v2+0x19f4>
    13e8: 8b040586     	add	x6, x12, x4, lsl #1
    13ec: d37df0c5     	lsl	x5, x6, #3
    13f0: 3ce56ad3     	ldr	q19, [x22, x5]
    13f4: 8b060ea6     	add	x6, x21, x6, lsl #3
    13f8: 4f00e405     	movi.16b	v5, #0
    13fc: aa1303e9     	mov	x9, x19
    1400: aa1703ea     	mov	x10, x23
    1404: aa0103eb     	mov	x11, x1
    1408: fd400154     	ldr	d20, [x10]
    140c: fd400176     	ldr	d22, [x11]
    1410: 3dc000d5     	ldr	q21, [x6]
    1414: 6e73deb7     	fmul.2d	v23, v21, v19
    1418: 1e772ad6     	fadd	d22, d22, d23
    141c: 5e1806f7     	mov	d23, v23[1]
    1420: 1e772ad6     	fadd	d22, d22, d23
    1424: fd000176     	str	d22, [x11]
    1428: d1000529     	sub	x9, x9, #1
    142c: 8b140cc6     	add	x6, x6, x20, lsl #3
    1430: 9100216b     	add	x11, x11, #8
    1434: 9100214a     	add	x10, x10, #8
    1438: 4e080696     	dup.2d	v22, v20[0]
    143c: 6e76deb5     	fmul.2d	v21, v21, v22
    1440: 4e75d4a5     	fadd.2d	v5, v5, v21
    1444: b5fffe29     	cbnz	x9, 0x1408 <_mech_compact_closed_v2+0x1408>
    1448: 3ca56865     	str	q5, [x3, x5]
    144c: 91000484     	add	x4, x4, #1
    1450: 17ffffce     	b	0x1388 <_mech_compact_closed_v2+0x1388>
    1454: 910004e7     	add	x7, x7, #1
    1458: d37ae4e8     	lsl	x8, x7, #6
    145c: 3ce86ad9     	ldr	q25, [x22, x8]
    1460: 910042c9     	add	x9, x22, #16
    1464: 3ce8693c     	ldr	q28, [x9, x8]
    1468: 910082c9     	add	x9, x22, #32
    146c: 3ce8693b     	ldr	q27, [x9, x8]
    1470: 9100c2c9     	add	x9, x22, #48
    1474: 3ce8693a     	ldr	q26, [x9, x8]
    1478: 8b071aaa     	add	x10, x21, x7, lsl #6
    147c: b4000124     	cbz	x4, 0x14a0 <_mech_compact_closed_v2+0x14a0>
    1480: aa0403e9     	mov	x9, x4
    1484: aa0103ee     	mov	x14, x1
    1488: aa1703ef     	mov	x15, x23
    148c: 4ea01c14     	mov.16b	v20, v0
    1490: 4ea01c15     	mov.16b	v21, v0
    1494: 4ea01c16     	mov.16b	v22, v0
    1498: 4ea01c17     	mov.16b	v23, v0
    149c: 14000008     	b	0x14bc <_mech_compact_closed_v2+0x14bc>
    14a0: aa0103ee     	mov	x14, x1
    14a4: aa1703ef     	mov	x15, x23
    14a8: 4ea01c14     	mov.16b	v20, v0
    14ac: 4ea01c15     	mov.16b	v21, v0
    14b0: 4ea01c16     	mov.16b	v22, v0
    14b4: 4ea01c17     	mov.16b	v23, v0
    14b8: 1400003d     	b	0x15ac <_mech_compact_closed_v2+0x15ac>
    14bc: 3dc001fd     	ldr	q29, [x15]
    14c0: 3dc001c7     	ldr	q7, [x14]
    14c4: 3dc00145     	ldr	q5, [x10]
    14c8: 8b140d4b     	add	x11, x10, x20, lsl #3
    14cc: 3ce56946     	ldr	q6, [x10, x5]
    14d0: 3dc00543     	ldr	q3, [x10, #16]
    14d4: 9100414c     	add	x12, x10, #16
    14d8: 3ce56984     	ldr	q4, [x12, x5]
    14dc: 3dc00941     	ldr	q1, [x10, #32]
    14e0: 9100814c     	add	x12, x10, #32
    14e4: 3ce56982     	ldr	q2, [x12, x5]
    14e8: 3dc00d5e     	ldr	q30, [x10, #48]
    14ec: 9100c14a     	add	x10, x10, #48
    14f0: 3ce5695f     	ldr	q31, [x10, x5]
    14f4: 6e79dcb0     	fmul.2d	v16, v5, v25
    14f8: 6e79dcd1     	fmul.2d	v17, v6, v25
    14fc: 4ed11a12     	uzp1.2d	v18, v16, v17
    1500: 4e72d4e7     	fadd.2d	v7, v7, v18
    1504: 4ed15a10     	uzp2.2d	v16, v16, v17
    1508: 4e70d4e7     	fadd.2d	v7, v7, v16
    150c: 6e7cdc70     	fmul.2d	v16, v3, v28
    1510: 6e7cdc91     	fmul.2d	v17, v4, v28
    1514: 4ed11a12     	uzp1.2d	v18, v16, v17
    1518: 4e72d4e7     	fadd.2d	v7, v7, v18
    151c: 4ed15a10     	uzp2.2d	v16, v16, v17
    1520: 4e70d4e7     	fadd.2d	v7, v7, v16
    1524: 6e7bdc30     	fmul.2d	v16, v1, v27
    1528: 6e7bdc51     	fmul.2d	v17, v2, v27
    152c: 4ed11a12     	uzp1.2d	v18, v16, v17
    1530: 4e72d4e7     	fadd.2d	v7, v7, v18
    1534: 4ed15a10     	uzp2.2d	v16, v16, v17
    1538: 4e70d4e7     	fadd.2d	v7, v7, v16
    153c: 6e7adfd0     	fmul.2d	v16, v30, v26
    1540: 6e7adff1     	fmul.2d	v17, v31, v26
    1544: 4ed11a12     	uzp1.2d	v18, v16, v17
    1548: 4e72d4e7     	fadd.2d	v7, v7, v18
    154c: 4ed15a10     	uzp2.2d	v16, v16, v17
    1550: 4e70d4e7     	fadd.2d	v7, v7, v16
    1554: 3d8001c7     	str	q7, [x14]
    1558: d1000529     	sub	x9, x9, #1
    155c: 8b140d6a     	add	x10, x11, x20, lsl #3
    1560: 910041ce     	add	x14, x14, #16
    1564: 910041ef     	add	x15, x15, #16
    1568: 4fdd90a5     	fmul.2d	v5, v5, v29[0]
    156c: 4e65d685     	fadd.2d	v5, v20, v5
    1570: 4fdd98c6     	fmul.2d	v6, v6, v29[1]
    1574: 4e66d4b4     	fadd.2d	v20, v5, v6
    1578: 4fdd9063     	fmul.2d	v3, v3, v29[0]
    157c: 4e63d6a3     	fadd.2d	v3, v21, v3
    1580: 4fdd9884     	fmul.2d	v4, v4, v29[1]
    1584: 4e64d475     	fadd.2d	v21, v3, v4
    1588: 4fdd9021     	fmul.2d	v1, v1, v29[0]
    158c: 4e61d6c1     	fadd.2d	v1, v22, v1
    1590: 4fdd9842     	fmul.2d	v2, v2, v29[1]
    1594: 4e62d436     	fadd.2d	v22, v1, v2
    1598: 4fdd93de     	fmul.2d	v30, v30, v29[0]
    159c: 4e7ed6fe     	fadd.2d	v30, v23, v30
    15a0: 4fdd9bfd     	fmul.2d	v29, v31, v29[1]
    15a4: 4e7dd7d7     	fadd.2d	v23, v30, v29
    15a8: b5fff8a9     	cbnz	x9, 0x14bc <_mech_compact_closed_v2+0x14bc>
    15ac: 36000433     	tbz	w19, #0, 0x1630 <_mech_compact_closed_v2+0x1630>
    15b0: fd4001e3     	ldr	d3, [x15]
    15b4: fd4001c6     	ldr	d6, [x14]
    15b8: 3dc00145     	ldr	q5, [x10]
    15bc: 3dc00544     	ldr	q4, [x10, #16]
    15c0: 3dc00942     	ldr	q2, [x10, #32]
    15c4: 3dc00d41     	ldr	q1, [x10, #48]
    15c8: 6e79dca7     	fmul.2d	v7, v5, v25
    15cc: 1e6728c6     	fadd	d6, d6, d7
    15d0: 5e1804e7     	mov	d7, v7[1]
    15d4: 1e6728c6     	fadd	d6, d6, d7
    15d8: 6e7cdc87     	fmul.2d	v7, v4, v28
    15dc: 1e6728c6     	fadd	d6, d6, d7
    15e0: 5e1804e7     	mov	d7, v7[1]
    15e4: 1e6728c6     	fadd	d6, d6, d7
    15e8: 6e7bdc47     	fmul.2d	v7, v2, v27
    15ec: 1e6728c6     	fadd	d6, d6, d7
    15f0: 5e1804e7     	mov	d7, v7[1]
    15f4: 1e6728c6     	fadd	d6, d6, d7
    15f8: 6e7adc27     	fmul.2d	v7, v1, v26
    15fc: 1e6728c6     	fadd	d6, d6, d7
    1600: 5e1804e7     	mov	d7, v7[1]
    1604: 1e6728c6     	fadd	d6, d6, d7
    1608: fd0001c6     	str	d6, [x14]
    160c: 4e080463     	dup.2d	v3, v3[0]
    1610: 6e63dca5     	fmul.2d	v5, v5, v3
    1614: 4e65d694     	fadd.2d	v20, v20, v5
    1618: 6e63dc84     	fmul.2d	v4, v4, v3
    161c: 4e64d6b5     	fadd.2d	v21, v21, v4
    1620: 6e63dc42     	fmul.2d	v2, v2, v3
    1624: 4e62d6d6     	fadd.2d	v22, v22, v2
    1628: 6e63dc21     	fmul.2d	v1, v1, v3
    162c: 4e61d6f7     	fadd.2d	v23, v23, v1
    1630: 3ca86874     	str	q20, [x3, x8]
    1634: 91004069     	add	x9, x3, #16
    1638: 3ca86935     	str	q21, [x9, x8]
    163c: 91008069     	add	x9, x3, #32
    1640: 3ca86936     	str	q22, [x9, x8]
    1644: 9100c069     	add	x9, x3, #48
    1648: 3ca86937     	str	q23, [x9, x8]
    164c: 17ffff49     	b	0x1370 <_mech_compact_closed_v2+0x1370>
    1650: 3dc002e1     	ldr	q1, [x23]
    1654: 3dc006e2     	ldr	q2, [x23, #16]
    1658: 3dc00ae3     	ldr	q3, [x23, #32]
    165c: 4f00e400     	movi.16b	v0, #0
    1660: d37df285     	lsl	x5, x20, #3
    1664: d2800306     	mov	x6, #24
    1668: 9b067e86     	mul	x6, x20, x6
    166c: d37bea87     	lsl	x7, x20, #5
    1670: d2800508     	mov	x8, #40
    1674: 9b087e88     	mul	x8, x20, x8
    1678: aa0403ea     	mov	x10, x4
    167c: aa0303eb     	mov	x11, x3
    1680: aa1603ec     	mov	x12, x22
    1684: aa1503ed     	mov	x13, x21
    1688: 4ea01c1b     	mov.16b	v27, v0
    168c: 4ea01c1c     	mov.16b	v28, v0
    1690: 4ea01c1d     	mov.16b	v29, v0
    1694: 3dc00184     	ldr	q4, [x12]
    1698: 3dc001b1     	ldr	q17, [x13]
    169c: 3ce569b2     	ldr	q18, [x13, x5]
    16a0: 3cf479a7     	ldr	q7, [x13, x20, lsl #4]
    16a4: 3ce669b0     	ldr	q16, [x13, x6]
    16a8: 3ce769a5     	ldr	q5, [x13, x7]
    16ac: 3ce869a6     	ldr	q6, [x13, x8]
    16b0: 4fc19233     	fmul.2d	v19, v17, v1[0]
    16b4: 4e73d413     	fadd.2d	v19, v0, v19
    16b8: 4fc19a54     	fmul.2d	v20, v18, v1[1]
    16bc: 4e74d673     	fadd.2d	v19, v19, v20
    16c0: 4fc290f4     	fmul.2d	v20, v7, v2[0]
    16c4: 4e74d673     	fadd.2d	v19, v19, v20
    16c8: 4fc29a14     	fmul.2d	v20, v16, v2[1]
    16cc: 4e74d673     	fadd.2d	v19, v19, v20
    16d0: 4fc390b4     	fmul.2d	v20, v5, v3[0]
    16d4: 4e74d673     	fadd.2d	v19, v19, v20
    16d8: 4fc398d4     	fmul.2d	v20, v6, v3[1]
    16dc: 4e74d673     	fadd.2d	v19, v19, v20
    16e0: 3d800173     	str	q19, [x11]
    16e4: d100054a     	sub	x10, x10, #1
    16e8: 910041ad     	add	x13, x13, #16
    16ec: 9100418c     	add	x12, x12, #16
    16f0: 9100416b     	add	x11, x11, #16
    16f4: 6e64de31     	fmul.2d	v17, v17, v4
    16f8: 6e64de52     	fmul.2d	v18, v18, v4
    16fc: 4ed21a33     	uzp1.2d	v19, v17, v18
    1700: 4e73d773     	fadd.2d	v19, v27, v19
    1704: 4ed25a31     	uzp2.2d	v17, v17, v18
    1708: 4e71d67b     	fadd.2d	v27, v19, v17
    170c: 6e64dce7     	fmul.2d	v7, v7, v4
    1710: 6e64de10     	fmul.2d	v16, v16, v4
    1714: 4ed018f1     	uzp1.2d	v17, v7, v16
    1718: 4e71d791     	fadd.2d	v17, v28, v17
    171c: 4ed058e7     	uzp2.2d	v7, v7, v16
    1720: 4e67d63c     	fadd.2d	v28, v17, v7
    1724: 6e64dca5     	fmul.2d	v5, v5, v4
    1728: 6e64dcc4     	fmul.2d	v4, v6, v4
    172c: 4ec418a6     	uzp1.2d	v6, v5, v4
    1730: 4e66d7a6     	fadd.2d	v6, v29, v6
    1734: 4ec458a4     	uzp2.2d	v4, v5, v4
    1738: 4e64d4dd     	fadd.2d	v29, v6, v4
    173c: b5fffaca     	cbnz	x10, 0x1694 <_mech_compact_closed_v2+0x1694>
    1740: 3d80003b     	str	q27, [x1]
    1744: 3d80043c     	str	q28, [x1, #16]
    1748: 3d80083d     	str	q29, [x1, #32]
    174c: d280000e     	mov	x14, #0
    1750: d1000529     	sub	x9, x9, #1
    1754: eb0901df     	cmp	x14, x9
    1758: 540014e2     	b.hs	0x19f4 <_mech_compact_closed_v2+0x19f4>
    175c: 910005ce     	add	x14, x14, #1
    1760: d280060a     	mov	x10, #48
    1764: 9b0a7dca     	mul	x10, x14, x10
    1768: 3cea6ae1     	ldr	q1, [x23, x10]
    176c: 910042eb     	add	x11, x23, #16
    1770: 3cea6962     	ldr	q2, [x11, x10]
    1774: 910082eb     	add	x11, x23, #32
    1778: 3cea6963     	ldr	q3, [x11, x10]
    177c: d28000cb     	mov	x11, #6
    1780: 9b0b7dcb     	mul	x11, x14, x11
    1784: 9b147d6b     	mul	x11, x11, x20
    1788: 8b0b0eab     	add	x11, x21, x11, lsl #3
    178c: aa0403ec     	mov	x12, x4
    1790: aa0303ed     	mov	x13, x3
    1794: aa1603ef     	mov	x15, x22
    1798: 4ea01c04     	mov.16b	v4, v0
    179c: 4ea01c05     	mov.16b	v5, v0
    17a0: 4ea01c06     	mov.16b	v6, v0
    17a4: 3dc001e7     	ldr	q7, [x15]
    17a8: 3dc001b6     	ldr	q22, [x13]
    17ac: 3dc00174     	ldr	q20, [x11]
    17b0: 3ce56975     	ldr	q21, [x11, x5]
    17b4: 3cf47972     	ldr	q18, [x11, x20, lsl #4]
    17b8: 3ce66973     	ldr	q19, [x11, x6]
    17bc: 3ce76970     	ldr	q16, [x11, x7]
    17c0: 3ce86971     	ldr	q17, [x11, x8]
    17c4: 4fc19297     	fmul.2d	v23, v20, v1[0]
    17c8: 4e77d6d6     	fadd.2d	v22, v22, v23
    17cc: 4fc19ab7     	fmul.2d	v23, v21, v1[1]
    17d0: 4e77d6d6     	fadd.2d	v22, v22, v23
    17d4: 4fc29257     	fmul.2d	v23, v18, v2[0]
    17d8: 4e77d6d6     	fadd.2d	v22, v22, v23
    17dc: 4fc29a77     	fmul.2d	v23, v19, v2[1]
    17e0: 4e77d6d6     	fadd.2d	v22, v22, v23
    17e4: 4fc39217     	fmul.2d	v23, v16, v3[0]
    17e8: 4e77d6d6     	fadd.2d	v22, v22, v23
    17ec: 4fc39a37     	fmul.2d	v23, v17, v3[1]
    17f0: 4e77d6d6     	fadd.2d	v22, v22, v23
    17f4: 3d8001b6     	str	q22, [x13]
    17f8: d100058c     	sub	x12, x12, #1
    17fc: 9100416b     	add	x11, x11, #16
    1800: 910041ef     	add	x15, x15, #16
    1804: 910041ad     	add	x13, x13, #16
    1808: 6e67de94     	fmul.2d	v20, v20, v7
    180c: 6e67deb5     	fmul.2d	v21, v21, v7
    1810: 4ed51a96     	uzp1.2d	v22, v20, v21
    1814: 4e76d4c6     	fadd.2d	v6, v6, v22
    1818: 4ed55a94     	uzp2.2d	v20, v20, v21
    181c: 4e74d4c6     	fadd.2d	v6, v6, v20
    1820: 6e67de52     	fmul.2d	v18, v18, v7
    1824: 6e67de73     	fmul.2d	v19, v19, v7
    1828: 4ed31a54     	uzp1.2d	v20, v18, v19
    182c: 4e74d4a5     	fadd.2d	v5, v5, v20
    1830: 4ed35a52     	uzp2.2d	v18, v18, v19
    1834: 4e72d4a5     	fadd.2d	v5, v5, v18
    1838: 6e67de10     	fmul.2d	v16, v16, v7
    183c: 6e67de27     	fmul.2d	v7, v17, v7
    1840: 4ec71a11     	uzp1.2d	v17, v16, v7
    1844: 4e71d484     	fadd.2d	v4, v4, v17
    1848: 4ec75a07     	uzp2.2d	v7, v16, v7
    184c: 4e67d484     	fadd.2d	v4, v4, v7
    1850: b5fffaac     	cbnz	x12, 0x17a4 <_mech_compact_closed_v2+0x17a4>
    1854: 3caa6826     	str	q6, [x1, x10]
    1858: 9100402b     	add	x11, x1, #16
    185c: 3caa6965     	str	q5, [x11, x10]
    1860: 9100802b     	add	x11, x1, #32
    1864: 3caa6964     	str	q4, [x11, x10]
    1868: 17ffffbb     	b	0x1754 <_mech_compact_closed_v2+0x1754>
    186c: 3dc002c1     	ldr	q1, [x22]
    1870: 3dc006c2     	ldr	q2, [x22, #16]
    1874: 3dc00ac3     	ldr	q3, [x22, #32]
    1878: 3dc00ec4     	ldr	q4, [x22, #48]
    187c: 3dc012c5     	ldr	q5, [x22, #64]
    1880: d341fe65     	lsr	x5, x19, #1
    1884: 4f00e400     	movi.16b	v0, #0
    1888: d37df286     	lsl	x6, x20, #3
    188c: aa0503e7     	mov	x7, x5
    1890: aa1703e8     	mov	x8, x23
    1894: aa0103e9     	mov	x9, x1
    1898: aa1503eb     	mov	x11, x21
    189c: 4ea01c10     	mov.16b	v16, v0
    18a0: 4ea01c11     	mov.16b	v17, v0
    18a4: 4ea01c12     	mov.16b	v18, v0
    18a8: 4ea01c13     	mov.16b	v19, v0
    18ac: 4ea01c14     	mov.16b	v20, v0
    18b0: 3dc00106     	ldr	q6, [x8]
    18b4: 3dc0017c     	ldr	q28, [x11]
    18b8: 8b140d6a     	add	x10, x11, x20, lsl #3
    18bc: 3ce6697d     	ldr	q29, [x11, x6]
    18c0: 3dc0057a     	ldr	q26, [x11, #16]
    18c4: 9100416c     	add	x12, x11, #16
    18c8: 3ce6699b     	ldr	q27, [x12, x6]
    18cc: 3dc00978     	ldr	q24, [x11, #32]
    18d0: 9100816c     	add	x12, x11, #32
    18d4: 3ce66999     	ldr	q25, [x12, x6]
    18d8: 3dc00d76     	ldr	q22, [x11, #48]
    18dc: 9100c16c     	add	x12, x11, #48
    18e0: 3ce66997     	ldr	q23, [x12, x6]
    18e4: 3dc01167     	ldr	q7, [x11, #64]
    18e8: 9101016b     	add	x11, x11, #64
    18ec: 3ce66975     	ldr	q21, [x11, x6]
    18f0: 6e61df9e     	fmul.2d	v30, v28, v1
    18f4: 6e61dfbf     	fmul.2d	v31, v29, v1
    18f8: 4edf1bc8     	uzp1.2d	v8, v30, v31
    18fc: 4e68d408     	fadd.2d	v8, v0, v8
    1900: 4edf5bde     	uzp2.2d	v30, v30, v31
    1904: 4e7ed51e     	fadd.2d	v30, v8, v30
    1908: 6e62df5f     	fmul.2d	v31, v26, v2
    190c: 6e62df68     	fmul.2d	v8, v27, v2
    1910: 4ec81be9     	uzp1.2d	v9, v31, v8
    1914: 4e69d7de     	fadd.2d	v30, v30, v9
    1918: 4ec85bff     	uzp2.2d	v31, v31, v8
    191c: 4e7fd7de     	fadd.2d	v30, v30, v31
    1920: 6e63df1f     	fmul.2d	v31, v24, v3
    1924: 6e63df28     	fmul.2d	v8, v25, v3
    1928: 4ec81be9     	uzp1.2d	v9, v31, v8
    192c: 4e69d7de     	fadd.2d	v30, v30, v9
    1930: 4ec85bff     	uzp2.2d	v31, v31, v8
    1934: 4e7fd7de     	fadd.2d	v30, v30, v31
    1938: 6e64dedf     	fmul.2d	v31, v22, v4
    193c: 6e64dee8     	fmul.2d	v8, v23, v4
    1940: 4ec81be9     	uzp1.2d	v9, v31, v8
    1944: 4e69d7de     	fadd.2d	v30, v30, v9
    1948: 4ec85bff     	uzp2.2d	v31, v31, v8
    194c: 4e7fd7de     	fadd.2d	v30, v30, v31
    1950: 6e65dcff     	fmul.2d	v31, v7, v5
    1954: 6e65dea8     	fmul.2d	v8, v21, v5
    1958: 4ec81be9     	uzp1.2d	v9, v31, v8
    195c: 4e69d7de     	fadd.2d	v30, v30, v9
    1960: 4ec85bff     	uzp2.2d	v31, v31, v8
    1964: 4e7fd7de     	fadd.2d	v30, v30, v31
    1968: 3d80013e     	str	q30, [x9]
    196c: d10004e7     	sub	x7, x7, #1
    1970: 8b140d4b     	add	x11, x10, x20, lsl #3
    1974: 91004129     	add	x9, x9, #16
    1978: 91004108     	add	x8, x8, #16
    197c: 4fc6939c     	fmul.2d	v28, v28, v6[0]
    1980: 4e7cd694     	fadd.2d	v20, v20, v28
    1984: 4fc69bbc     	fmul.2d	v28, v29, v6[1]
    1988: 4e7cd694     	fadd.2d	v20, v20, v28
    198c: 4fc6935a     	fmul.2d	v26, v26, v6[0]
    1990: 4e7ad673     	fadd.2d	v19, v19, v26
    1994: 4fc69b7a     	fmul.2d	v26, v27, v6[1]
    1998: 4e7ad673     	fadd.2d	v19, v19, v26
    199c: 4fc69318     	fmul.2d	v24, v24, v6[0]
    19a0: 4e78d652     	fadd.2d	v18, v18, v24
    19a4: 4fc69b38     	fmul.2d	v24, v25, v6[1]
    19a8: 4e78d652     	fadd.2d	v18, v18, v24
    19ac: 4fc692d6     	fmul.2d	v22, v22, v6[0]
    19b0: 4e76d631     	fadd.2d	v17, v17, v22
    19b4: 4fc69af6     	fmul.2d	v22, v23, v6[1]
    19b8: 4e76d631     	fadd.2d	v17, v17, v22
    19bc: 4fc690e7     	fmul.2d	v7, v7, v6[0]
    19c0: 4e67d607     	fadd.2d	v7, v16, v7
    19c4: 4fc69aa6     	fmul.2d	v6, v21, v6[1]
    19c8: 4e66d4f0     	fadd.2d	v16, v7, v6
    19cc: b5fff727     	cbnz	x7, 0x18b0 <_mech_compact_closed_v2+0x18b0>
    19d0: 3d800074     	str	q20, [x3]
    19d4: 3d800473     	str	q19, [x3, #16]
    19d8: 3d800872     	str	q18, [x3, #32]
    19dc: 3d800c71     	str	q17, [x3, #48]
    19e0: 3d801070     	str	q16, [x3, #64]
    19e4: d2800007     	mov	x7, #0
    19e8: d1000488     	sub	x8, x4, #1
    19ec: eb0800ff     	cmp	x7, x8
    19f0: 54000343     	b.lo	0x1a58 <_mech_compact_closed_v2+0x1a58>
    19f4: f9000043     	str	x3, [x2]
    19f8: f9000454     	str	x20, [x2, #8]
    19fc: f9000854     	str	x20, [x2, #16]
    1a00: f9000c54     	str	x20, [x2, #24]
    1a04: d280002e     	mov	x14, #1
    1a08: f900104e     	str	x14, [x2, #32]
    1a0c: f9001440     	str	x0, [x2, #40]
    1a10: f9001841     	str	x1, [x2, #48]
    1a14: f9001c53     	str	x19, [x2, #56]
    1a18: f9002053     	str	x19, [x2, #64]
    1a1c: f9002453     	str	x19, [x2, #72]
    1a20: f900284e     	str	x14, [x2, #80]
    1a24: 9100c000     	add	x0, x0, #48
    1a28: f9002c40     	str	x0, [x2, #88]
    1a2c: d2800001     	mov	x1, #0
    1a30: aa0103e0     	mov	x0, x1
    1a34: 910443ff     	add	sp, sp, #272
    1a38: 6cc127e8     	ldp	d8, d9, [sp], #16
    1a3c: a8c153f3     	ldp	x19, x20, [sp], #16
    1a40: a8c15bf5     	ldp	x21, x22, [sp], #16
    1a44: a8c163f7     	ldp	x23, x24, [sp], #16
    1a48: a8c16bf9     	ldp	x25, x26, [sp], #16
    1a4c: a8c173fb     	ldp	x27, x28, [sp], #16
    1a50: a8c17bfd     	ldp	x29, x30, [sp], #16
    1a54: d65f0fff     	retab
    1a58: 910004e7     	add	x7, x7, #1
    1a5c: d2800a09     	mov	x9, #80
    1a60: 9b097ce8     	mul	x8, x7, x9
    1a64: 3ce86ad7     	ldr	q23, [x22, x8]
    1a68: 910042ca     	add	x10, x22, #16
    1a6c: 3ce86958     	ldr	q24, [x10, x8]
    1a70: 910082ca     	add	x10, x22, #32
    1a74: 3ce86959     	ldr	q25, [x10, x8]
    1a78: 9100c2ca     	add	x10, x22, #48
    1a7c: 3ce8695a     	ldr	q26, [x10, x8]
    1a80: 910102ca     	add	x10, x22, #64
    1a84: 3ce8695b     	ldr	q27, [x10, x8]
    1a88: 9b0954ed     	madd	x13, x7, x9, x21
    1a8c: aa0503e9     	mov	x9, x5
    1a90: aa1703ea     	mov	x10, x23
    1a94: aa0103eb     	mov	x11, x1
    1a98: 4ea01c06     	mov.16b	v6, v0
    1a9c: 4ea01c07     	mov.16b	v7, v0
    1aa0: 4ea01c10     	mov.16b	v16, v0
    1aa4: 4ea01c11     	mov.16b	v17, v0
    1aa8: 4ea01c12     	mov.16b	v18, v0
    1aac: 3dc0015c     	ldr	q28, [x10]
    1ab0: 3dc00175     	ldr	q21, [x11]
    1ab4: 3dc001b3     	ldr	q19, [x13]
    1ab8: 8b140dac     	add	x12, x13, x20, lsl #3
    1abc: 3ce669b4     	ldr	q20, [x13, x6]
    1ac0: 3dc005a4     	ldr	q4, [x13, #16]
    1ac4: 910041ae     	add	x14, x13, #16
    1ac8: 3ce669c5     	ldr	q5, [x14, x6]
    1acc: 3dc009a2     	ldr	q2, [x13, #32]
    1ad0: 910081ae     	add	x14, x13, #32
    1ad4: 3ce669c3     	ldr	q3, [x14, x6]
    1ad8: 3dc00dbf     	ldr	q31, [x13, #48]
    1adc: 9100c1ae     	add	x14, x13, #48
    1ae0: 3ce669c1     	ldr	q1, [x14, x6]
    1ae4: 3dc011bd     	ldr	q29, [x13, #64]
    1ae8: 910101ad     	add	x13, x13, #64
    1aec: 3ce669be     	ldr	q30, [x13, x6]
    1af0: 6e77de76     	fmul.2d	v22, v19, v23
    1af4: 6e77de88     	fmul.2d	v8, v20, v23
    1af8: 4ec81ac9     	uzp1.2d	v9, v22, v8
    1afc: 4e69d6b5     	fadd.2d	v21, v21, v9
    1b00: 4ec85ad6     	uzp2.2d	v22, v22, v8
    1b04: 4e76d6b5     	fadd.2d	v21, v21, v22
    1b08: 6e78dc96     	fmul.2d	v22, v4, v24
    1b0c: 6e78dca8     	fmul.2d	v8, v5, v24
    1b10: 4ec81ac9     	uzp1.2d	v9, v22, v8
    1b14: 4e69d6b5     	fadd.2d	v21, v21, v9
    1b18: 4ec85ad6     	uzp2.2d	v22, v22, v8
    1b1c: 4e76d6b5     	fadd.2d	v21, v21, v22
    1b20: 6e79dc56     	fmul.2d	v22, v2, v25
    1b24: 6e79dc68     	fmul.2d	v8, v3, v25
    1b28: 4ec81ac9     	uzp1.2d	v9, v22, v8
    1b2c: 4e69d6b5     	fadd.2d	v21, v21, v9
    1b30: 4ec85ad6     	uzp2.2d	v22, v22, v8
    1b34: 4e76d6b5     	fadd.2d	v21, v21, v22
    1b38: 6e7adff6     	fmul.2d	v22, v31, v26
    1b3c: 6e7adc28     	fmul.2d	v8, v1, v26
    1b40: 4ec81ac9     	uzp1.2d	v9, v22, v8
    1b44: 4e69d6b5     	fadd.2d	v21, v21, v9
    1b48: 4ec85ad6     	uzp2.2d	v22, v22, v8
    1b4c: 4e76d6b5     	fadd.2d	v21, v21, v22
    1b50: 6e7bdfb6     	fmul.2d	v22, v29, v27
    1b54: 6e7bdfc8     	fmul.2d	v8, v30, v27
    1b58: 4ec81ac9     	uzp1.2d	v9, v22, v8
    1b5c: 4e69d6b5     	fadd.2d	v21, v21, v9
    1b60: 4ec85ad6     	uzp2.2d	v22, v22, v8
    1b64: 4e76d6b5     	fadd.2d	v21, v21, v22
    1b68: 3d800175     	str	q21, [x11]
    1b6c: d1000529     	sub	x9, x9, #1
    1b70: 8b140d8d     	add	x13, x12, x20, lsl #3
    1b74: 9100416b     	add	x11, x11, #16
    1b78: 9100414a     	add	x10, x10, #16
    1b7c: 4fdc9273     	fmul.2d	v19, v19, v28[0]
    1b80: 4e73d4c6     	fadd.2d	v6, v6, v19
    1b84: 4fdc9a93     	fmul.2d	v19, v20, v28[1]
    1b88: 4e73d4c6     	fadd.2d	v6, v6, v19
    1b8c: 4fdc9084     	fmul.2d	v4, v4, v28[0]
    1b90: 4e64d4e4     	fadd.2d	v4, v7, v4
    1b94: 4fdc98a5     	fmul.2d	v5, v5, v28[1]
    1b98: 4e65d487     	fadd.2d	v7, v4, v5
    1b9c: 4fdc9042     	fmul.2d	v2, v2, v28[0]
    1ba0: 4e62d642     	fadd.2d	v2, v18, v2
    1ba4: 4fdc9863     	fmul.2d	v3, v3, v28[1]
    1ba8: 4e63d452     	fadd.2d	v18, v2, v3
    1bac: 4fdc93ff     	fmul.2d	v31, v31, v28[0]
    1bb0: 4e7fd63f     	fadd.2d	v31, v17, v31
    1bb4: 4fdc9821     	fmul.2d	v1, v1, v28[1]
    1bb8: 4e61d7f1     	fadd.2d	v17, v31, v1
    1bbc: 4fdc93bd     	fmul.2d	v29, v29, v28[0]
    1bc0: 4e7dd61d     	fadd.2d	v29, v16, v29
    1bc4: 4fdc9bdc     	fmul.2d	v28, v30, v28[1]
    1bc8: 4e7cd7b0     	fadd.2d	v16, v29, v28
    1bcc: b5fff709     	cbnz	x9, 0x1aac <_mech_compact_closed_v2+0x1aac>
    1bd0: 3ca86866     	str	q6, [x3, x8]
    1bd4: 91004069     	add	x9, x3, #16
    1bd8: 3ca86927     	str	q7, [x9, x8]
    1bdc: 91008069     	add	x9, x3, #32
    1be0: 3ca86932     	str	q18, [x9, x8]
    1be4: 9100c069     	add	x9, x3, #48
    1be8: 3ca86931     	str	q17, [x9, x8]
    1bec: 91010069     	add	x9, x3, #64
    1bf0: 3ca86930     	str	q16, [x9, x8]
    1bf4: 17ffff7d     	b	0x19e8 <_mech_compact_closed_v2+0x19e8>
    1bf8: f80703e5     	stur	x5, [sp, #112]
    1bfc: f80783e7     	stur	x7, [sp, #120]
    1c00: f80d83e1     	stur	x1, [sp, #216]
    1c04: f80e03e0     	stur	x0, [sp, #224]
    1c08: f80e83e3     	stur	x3, [sp, #232]
    1c0c: f80f03e2     	stur	x2, [sp, #240]
    1c10: f80f83e4     	stur	x4, [sp, #248]
    1c14: f90083e6     	str	x6, [sp, #256]
    1c18: 17fff99d     	b	0x28c <_mech_compact_closed_v2+0x28c>
    1c1c: f80703e5     	stur	x5, [sp, #112]
    1c20: f80d83e1     	stur	x1, [sp, #216]
    1c24: f80e03e0     	stur	x0, [sp, #224]
    1c28: f80e83e3     	stur	x3, [sp, #232]
    1c2c: f80f03e2     	stur	x2, [sp, #240]
    1c30: f80f83e4     	stur	x4, [sp, #248]
    1c34: f90083e6     	str	x6, [sp, #256]
    1c38: 17fff995     	b	0x28c <_mech_compact_closed_v2+0x28c>
    1c3c: f80703e5     	stur	x5, [sp, #112]
    1c40: f80d83e1     	stur	x1, [sp, #216]
    1c44: f80e03e0     	stur	x0, [sp, #224]
    1c48: f80e83e3     	stur	x3, [sp, #232]
    1c4c: f80f03e2     	stur	x2, [sp, #240]
    1c50: f80f83e4     	stur	x4, [sp, #248]
    1c54: f90083e6     	str	x6, [sp, #256]
    1c58: 17fff98d     	b	0x28c <_mech_compact_closed_v2+0x28c>
    1c5c: f80703e5     	stur	x5, [sp, #112]
    1c60: f80d83e1     	stur	x1, [sp, #216]
    1c64: f80e03e0     	stur	x0, [sp, #224]
    1c68: f80e83e3     	stur	x3, [sp, #232]
    1c6c: f80f03e2     	stur	x2, [sp, #240]
    1c70: f80f83e4     	stur	x4, [sp, #248]
    1c74: 17fff986     	b	0x28c <_mech_compact_closed_v2+0x28c>
    1c78: f80d83e1     	stur	x1, [sp, #216]
    1c7c: f80e03e0     	stur	x0, [sp, #224]
    1c80: f80e83e3     	stur	x3, [sp, #232]
    1c84: f80f03e2     	stur	x2, [sp, #240]
    1c88: f80f83e4     	stur	x4, [sp, #248]
    1c8c: 17fff980     	b	0x28c <_mech_compact_closed_v2+0x28c>
    1c90: f80d83e1     	stur	x1, [sp, #216]
    1c94: f80e03e0     	stur	x0, [sp, #224]
    1c98: f80e83e3     	stur	x3, [sp, #232]
    1c9c: f80f03e2     	stur	x2, [sp, #240]
    1ca0: f80f83e4     	stur	x4, [sp, #248]
    1ca4: 17fff97a     	b	0x28c <_mech_compact_closed_v2+0x28c>
    1ca8: f80d83e1     	stur	x1, [sp, #216]
    1cac: f80e03e0     	stur	x0, [sp, #224]
    1cb0: f80e83e3     	stur	x3, [sp, #232]
    1cb4: f80f03e2     	stur	x2, [sp, #240]
    1cb8: 17fff975     	b	0x28c <_mech_compact_closed_v2+0x28c>
    1cbc: f80d83e1     	stur	x1, [sp, #216]
    1cc0: f80e03e0     	stur	x0, [sp, #224]
    1cc4: f80e83e3     	stur	x3, [sp, #232]
    1cc8: f80f03e2     	stur	x2, [sp, #240]
    1ccc: 17fff970     	b	0x28c <_mech_compact_closed_v2+0x28c>
    1cd0: f80d83e1     	stur	x1, [sp, #216]
    1cd4: f80e03e0     	stur	x0, [sp, #224]
    1cd8: f80f03e2     	stur	x2, [sp, #240]
    1cdc: 17fff96c     	b	0x28c <_mech_compact_closed_v2+0x28c>
    1ce0: f80d83e1     	stur	x1, [sp, #216]
    1ce4: f80e03e0     	stur	x0, [sp, #224]
    1ce8: 17fff969     	b	0x28c <_mech_compact_closed_v2+0x28c>
    1cec: f80e03e0     	stur	x0, [sp, #224]
    1cf0: 17fff967     	b	0x28c <_mech_compact_closed_v2+0x28c>
    1cf4: f80e03e0     	stur	x0, [sp, #224]
    1cf8: 17fff965     	b	0x28c <_mech_compact_closed_v2+0x28c>
    1cfc: f80e03e0     	stur	x0, [sp, #224]
    1d00: 17fff963     	b	0x28c <_mech_compact_closed_v2+0x28c>
    1d04: f80e03e0     	stur	x0, [sp, #224]
    1d08: 17fff961     	b	0x28c <_mech_compact_closed_v2+0x28c>
    1d0c: f80e03e0     	stur	x0, [sp, #224]
    1d10: 17fff95f     	b	0x28c <_mech_compact_closed_v2+0x28c>
    1d14: d2800041     	mov	x1, #2
    1d18: 910443ff     	add	sp, sp, #272
    1d1c: 6cc127e8     	ldp	d8, d9, [sp], #16
    1d20: a8c153f3     	ldp	x19, x20, [sp], #16
    1d24: a8c15bf5     	ldp	x21, x22, [sp], #16
    1d28: a8c163f7     	ldp	x23, x24, [sp], #16
    1d2c: a8c16bf9     	ldp	x25, x26, [sp], #16
    1d30: a8c173fb     	ldp	x27, x28, [sp], #16
    1d34: a8c17bfd     	ldp	x29, x30, [sp], #16
    1d38: d65f0fff     	retab
    1d3c: f84b83e1     	ldur	x1, [sp, #184]
    1d40: 14000029     	b	0x1de4 <_mech_compact_closed_v2+0x1de4>
    1d44: f84b83e1     	ldur	x1, [sp, #184]
    1d48: 14000027     	b	0x1de4 <_mech_compact_closed_v2+0x1de4>
    1d4c: f84b83e1     	ldur	x1, [sp, #184]
    1d50: 14000025     	b	0x1de4 <_mech_compact_closed_v2+0x1de4>
    1d54: f84b83e1     	ldur	x1, [sp, #184]
    1d58: 14000023     	b	0x1de4 <_mech_compact_closed_v2+0x1de4>
    1d5c: f84b83e1     	ldur	x1, [sp, #184]
    1d60: 14000021     	b	0x1de4 <_mech_compact_closed_v2+0x1de4>
    1d64: f84b83e1     	ldur	x1, [sp, #184]
    1d68: 1400001f     	b	0x1de4 <_mech_compact_closed_v2+0x1de4>
    1d6c: f84b83e1     	ldur	x1, [sp, #184]
    1d70: 1400001d     	b	0x1de4 <_mech_compact_closed_v2+0x1de4>
    1d74: f84b83e1     	ldur	x1, [sp, #184]
    1d78: 1400001b     	b	0x1de4 <_mech_compact_closed_v2+0x1de4>
    1d7c: f84b83e1     	ldur	x1, [sp, #184]
    1d80: 14000019     	b	0x1de4 <_mech_compact_closed_v2+0x1de4>
    1d84: f84b83e1     	ldur	x1, [sp, #184]
    1d88: 14000017     	b	0x1de4 <_mech_compact_closed_v2+0x1de4>
    1d8c: f84b83e1     	ldur	x1, [sp, #184]
    1d90: 14000015     	b	0x1de4 <_mech_compact_closed_v2+0x1de4>
    1d94: d28000c1     	mov	x1, #6
    1d98: 910443ff     	add	sp, sp, #272
    1d9c: 6cc127e8     	ldp	d8, d9, [sp], #16
    1da0: a8c153f3     	ldp	x19, x20, [sp], #16
    1da4: a8c15bf5     	ldp	x21, x22, [sp], #16
    1da8: a8c163f7     	ldp	x23, x24, [sp], #16
    1dac: a8c16bf9     	ldp	x25, x26, [sp], #16
    1db0: a8c173fb     	ldp	x27, x28, [sp], #16
    1db4: a8c17bfd     	ldp	x29, x30, [sp], #16
    1db8: d65f0fff     	retab
    1dbc: d2800081     	mov	x1, #4
    1dc0: 910443ff     	add	sp, sp, #272
    1dc4: 6cc127e8     	ldp	d8, d9, [sp], #16
    1dc8: a8c153f3     	ldp	x19, x20, [sp], #16
    1dcc: a8c15bf5     	ldp	x21, x22, [sp], #16
    1dd0: a8c163f7     	ldp	x23, x24, [sp], #16
    1dd4: a8c16bf9     	ldp	x25, x26, [sp], #16
    1dd8: a8c173fb     	ldp	x27, x28, [sp], #16
    1ddc: a8c17bfd     	ldp	x29, x30, [sp], #16
    1de0: d65f0fff     	retab
    1de4: 910443ff     	add	sp, sp, #272
    1de8: 6cc127e8     	ldp	d8, d9, [sp], #16
    1dec: a8c153f3     	ldp	x19, x20, [sp], #16
    1df0: a8c15bf5     	ldp	x21, x22, [sp], #16
    1df4: a8c163f7     	ldp	x23, x24, [sp], #16
    1df8: a8c16bf9     	ldp	x25, x26, [sp], #16
    1dfc: a8c173fb     	ldp	x27, x28, [sp], #16
    1e00: a8c17bfd     	ldp	x29, x30, [sp], #16
    1e04: d65f0fff     	retab
    1e08: 0000c11f     	udf	#49439
    1e0c: 0000c11f     	udf	#49439
