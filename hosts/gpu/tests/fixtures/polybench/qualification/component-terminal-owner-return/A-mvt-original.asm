
/private/tmp/mech-polybench-optimization/mvt-terminal-owner-release/full-baseline/entry/mvt/original/entry.o:	file format mach-o arm64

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
      24: d10703ff     	sub	sp, sp, #448
      28: f80603e0     	stur	x0, [sp, #96]
      2c: f80683e2     	stur	x2, [sp, #104]
      30: f9400035     	ldr	x21, [x1]
      34: f9400420     	ldr	x0, [x1, #8]
      38: f900dbe0     	str	x0, [sp, #432]
      3c: f9400820     	ldr	x0, [x1, #16]
      40: aa0003fa     	mov	x26, x0
      44: f9400c34     	ldr	x20, [x1, #24]
      48: f9401033     	ldr	x19, [x1, #32]
      4c: f9401420     	ldr	x0, [x1, #40]
      50: f900d7e0     	str	x0, [sp, #424]
      54: f9401820     	ldr	x0, [x1, #48]
      58: f900d3e0     	str	x0, [sp, #416]
      5c: f9401c20     	ldr	x0, [x1, #56]
      60: f900cfe0     	str	x0, [sp, #408]
      64: f9402020     	ldr	x0, [x1, #64]
      68: f900cbe0     	str	x0, [sp, #400]
      6c: f9402420     	ldr	x0, [x1, #72]
      70: f900c7e0     	str	x0, [sp, #392]
      74: f9402820     	ldr	x0, [x1, #80]
      78: f900c3e0     	str	x0, [sp, #384]
      7c: f9402c20     	ldr	x0, [x1, #88]
      80: f900bfe0     	str	x0, [sp, #376]
      84: f940303b     	ldr	x27, [x1, #96]
      88: f9403437     	ldr	x23, [x1, #104]
      8c: f9403820     	ldr	x0, [x1, #112]
      90: f80783e0     	stur	x0, [sp, #120]
      94: f9403c38     	ldr	x24, [x1, #120]
      98: f940403c     	ldr	x28, [x1, #128]
      9c: f9404420     	ldr	x0, [x1, #136]
      a0: f900bbe0     	str	x0, [sp, #368]
      a4: f9404820     	ldr	x0, [x1, #144]
      a8: f900b7e0     	str	x0, [sp, #360]
      ac: f9404c20     	ldr	x0, [x1, #152]
      b0: f900b3e0     	str	x0, [sp, #352]
      b4: f9405020     	ldr	x0, [x1, #160]
      b8: f900afe0     	str	x0, [sp, #344]
      bc: f9405420     	ldr	x0, [x1, #168]
      c0: f900abe0     	str	x0, [sp, #336]
      c4: f9405820     	ldr	x0, [x1, #176]
      c8: f900a7e0     	str	x0, [sp, #328]
      cc: f9405c20     	ldr	x0, [x1, #184]
      d0: f900a3e0     	str	x0, [sp, #320]
      d4: f9406036     	ldr	x22, [x1, #192]
      d8: f9406420     	ldr	x0, [x1, #200]
      dc: f9009fe0     	str	x0, [sp, #312]
      e0: f9406820     	ldr	x0, [x1, #208]
      e4: f9009be0     	str	x0, [sp, #304]
      e8: f9406c20     	ldr	x0, [x1, #216]
      ec: f90097e0     	str	x0, [sp, #296]
      f0: f9407039     	ldr	x25, [x1, #224]
      f4: f9407421     	ldr	x1, [x1, #232]
      f8: f90093e1     	str	x1, [sp, #288]
      fc: 90000001     	adrp	x1, 0x0 <_mech_compact_closed_v2+0xfc>
		00000000000000fc:  ARM64_RELOC_GOT_LOAD_PAGE21	_mech_compact_requires_source_allocations
     100: f9400021     	ldr	x1, [x1]
		0000000000000100:  ARM64_RELOC_GOT_LOAD_PAGEOFF12	_mech_compact_requires_source_allocations
     104: f84603e0     	ldur	x0, [sp, #96]
     108: d63f0020     	blr	x1
     10c: b4000060     	cbz	x0, 0x118 <_mech_compact_closed_v2+0x118>
     110: f940d7e1     	ldr	x1, [sp, #424]
     114: 14000406     	b	0x112c <_mech_compact_closed_v2+0x112c>
     118: 9b137e80     	mul	x0, x20, x19
     11c: 9bd37e81     	umulh	x1, x20, x19
     120: f100003f     	cmp	x1, #0
     124: 9a9f07e1     	cset	x1, ne
     128: 53001c21     	uxtb	w1, w1
     12c: 7100003f     	cmp	w1, #0
     130: 540164c1     	b.ne	0x2dc8 <_mech_compact_closed_v2+0x2dc8>
     134: 92fe0002     	mov	x2, #1152921504606846975
     138: f940dbe1     	ldr	x1, [sp, #432]
     13c: eb01001f     	cmp	x0, x1
     140: fa5a0022     	ccmp	x1, x26, #2, eq
     144: fa429022     	ccmp	x1, x2, #2, ls
     148: 54016408     	b.hi	0x2dc8 <_mech_compact_closed_v2+0x2dc8>
     14c: d37df020     	lsl	x0, x1, #3
     150: ab0002a0     	adds	x0, x21, x0
     154: 9a9f37e0     	cset	x0, hs
     158: f100003f     	cmp	x1, #0
     15c: 9a9f17e1     	cset	x1, eq
     160: f10002bf     	cmp	x21, #0
     164: 9a9f07e2     	cset	x2, ne
     168: 2a020021     	orr	w1, w1, w2
     16c: 92400aa2     	and	x2, x21, #0x7
     170: f100005f     	cmp	x2, #0
     174: 9a9f17e2     	cset	x2, eq
     178: 0a020021     	and	w1, w1, w2
     17c: 53001c00     	uxtb	w0, w0
     180: 7100001f     	cmp	w0, #0
     184: 9a9f17e0     	cset	x0, eq
     188: 0a000020     	and	w0, w1, w0
     18c: 53001c00     	uxtb	w0, w0
     190: b40161c0     	cbz	x0, 0x2dc8 <_mech_compact_closed_v2+0x2dc8>
     194: f940d7e1     	ldr	x1, [sp, #424]
     198: f100003f     	cmp	x1, #0
     19c: 54007d21     	b.ne	0x1140 <_mech_compact_closed_v2+0x1140>
     1a0: 9b1c7f00     	mul	x0, x24, x28
     1a4: 9bdc7f01     	umulh	x1, x24, x28
     1a8: f100003f     	cmp	x1, #0
     1ac: 9a9f07e1     	cset	x1, ne
     1b0: 53001c21     	uxtb	w1, w1
     1b4: 7100003f     	cmp	w1, #0
     1b8: 54016081     	b.ne	0x2dc8 <_mech_compact_closed_v2+0x2dc8>
     1bc: 92fe0001     	mov	x1, #1152921504606846975
     1c0: eb17001f     	cmp	x0, x23
     1c4: f84783eb     	ldur	x11, [sp, #120]
     1c8: fa4b02e2     	ccmp	x23, x11, #2, eq
     1cc: fa4192e2     	ccmp	x23, x1, #2, ls
     1d0: 54015fc8     	b.hi	0x2dc8 <_mech_compact_closed_v2+0x2dc8>
     1d4: d37df2e0     	lsl	x0, x23, #3
     1d8: ab000360     	adds	x0, x27, x0
     1dc: 9a9f37e0     	cset	x0, hs
     1e0: f10002ff     	cmp	x23, #0
     1e4: 9a9f17e1     	cset	x1, eq
     1e8: f100037f     	cmp	x27, #0
     1ec: 9a9f07e2     	cset	x2, ne
     1f0: 2a020021     	orr	w1, w1, w2
     1f4: 92400b62     	and	x2, x27, #0x7
     1f8: f100005f     	cmp	x2, #0
     1fc: 9a9f17e2     	cset	x2, eq
     200: 0a020021     	and	w1, w1, w2
     204: 53001c00     	uxtb	w0, w0
     208: 7100001f     	cmp	w0, #0
     20c: 9a9f17e0     	cset	x0, eq
     210: 0a000020     	and	w0, w1, w0
     214: 53001c00     	uxtb	w0, w0
     218: b4015d80     	cbz	x0, 0x2dc8 <_mech_compact_closed_v2+0x2dc8>
     21c: f940bbe1     	ldr	x1, [sp, #368]
     220: f100003f     	cmp	x1, #0
     224: 54015d21     	b.ne	0x2dc8 <_mech_compact_closed_v2+0x2dc8>
     228: f94097e0     	ldr	x0, [sp, #296]
     22c: 9b197c02     	mul	x2, x0, x25
     230: 9bd97c03     	umulh	x3, x0, x25
     234: f100007f     	cmp	x3, #0
     238: 9a9f07e6     	cset	x6, ne
     23c: 53001cc4     	uxtb	w4, w6
     240: 7100009f     	cmp	w4, #0
     244: 54015c21     	b.ne	0x2dc8 <_mech_compact_closed_v2+0x2dc8>
     248: 92fe0007     	mov	x7, #1152921504606846975
     24c: f9409fe1     	ldr	x1, [sp, #312]
     250: eb01005f     	cmp	x2, x1
     254: f9409be2     	ldr	x2, [sp, #304]
     258: fa420022     	ccmp	x1, x2, #2, eq
     25c: fa479022     	ccmp	x1, x7, #2, ls
     260: 54015b48     	b.hi	0x2dc8 <_mech_compact_closed_v2+0x2dc8>
     264: d37df02c     	lsl	x12, x1, #3
     268: ab0c02cb     	adds	x11, x22, x12
     26c: 9a9f37ed     	cset	x13, hs
     270: f100003f     	cmp	x1, #0
     274: 9a9f17ee     	cset	x14, eq
     278: f10002df     	cmp	x22, #0
     27c: 9a9f07ef     	cset	x15, ne
     280: 2a0f01ce     	orr	w14, w14, w15
     284: 92400acf     	and	x15, x22, #0x7
     288: f10001ff     	cmp	x15, #0
     28c: 9a9f17ef     	cset	x15, eq
     290: 0a0f01cf     	and	w15, w14, w15
     294: 53001dae     	uxtb	w14, w13
     298: 710001df     	cmp	w14, #0
     29c: 9a9f17e1     	cset	x1, eq
     2a0: 0a0101e1     	and	w1, w15, w1
     2a4: 53001c21     	uxtb	w1, w1
     2a8: b4015901     	cbz	x1, 0x2dc8 <_mech_compact_closed_v2+0x2dc8>
     2ac: f94093e1     	ldr	x1, [sp, #288]
     2b0: f100003f     	cmp	x1, #0
     2b4: 540158a1     	b.ne	0x2dc8 <_mech_compact_closed_v2+0x2dc8>
     2b8: f940c3e1     	ldr	x1, [sp, #384]
     2bc: f940c7e2     	ldr	x2, [sp, #392]
     2c0: 9b017c43     	mul	x3, x2, x1
     2c4: 9bc17c44     	umulh	x4, x2, x1
     2c8: f100009f     	cmp	x4, #0
     2cc: 9a9f07e4     	cset	x4, ne
     2d0: 53001c84     	uxtb	w4, w4
     2d4: 7100009f     	cmp	w4, #0
     2d8: 54015781     	b.ne	0x2dc8 <_mech_compact_closed_v2+0x2dc8>
     2dc: 92fe0005     	mov	x5, #1152921504606846975
     2e0: f940cfe4     	ldr	x4, [sp, #408]
     2e4: eb04007f     	cmp	x3, x4
     2e8: f940cbe3     	ldr	x3, [sp, #400]
     2ec: fa430082     	ccmp	x4, x3, #2, eq
     2f0: fa459082     	ccmp	x4, x5, #2, ls
     2f4: 540156a8     	b.hi	0x2dc8 <_mech_compact_closed_v2+0x2dc8>
     2f8: d37df083     	lsl	x3, x4, #3
     2fc: f940d3e5     	ldr	x5, [sp, #416]
     300: ab0300a3     	adds	x3, x5, x3
     304: 9a9f37e3     	cset	x3, hs
     308: f100009f     	cmp	x4, #0
     30c: 9a9f17e4     	cset	x4, eq
     310: f10000bf     	cmp	x5, #0
     314: 9a9f07e6     	cset	x6, ne
     318: 2a060084     	orr	w4, w4, w6
     31c: 924008a6     	and	x6, x5, #0x7
     320: f10000df     	cmp	x6, #0
     324: 9a9f17e5     	cset	x5, eq
     328: 0a050084     	and	w4, w4, w5
     32c: 53001c63     	uxtb	w3, w3
     330: 7100007f     	cmp	w3, #0
     334: 9a9f17e3     	cset	x3, eq
     338: 0a030083     	and	w3, w4, w3
     33c: 53001c63     	uxtb	w3, w3
     340: b4015443     	cbz	x3, 0x2dc8 <_mech_compact_closed_v2+0x2dc8>
     344: f940bfe3     	ldr	x3, [sp, #376]
     348: f100007f     	cmp	x3, #0
     34c: 540153e1     	b.ne	0x2dc8 <_mech_compact_closed_v2+0x2dc8>
     350: f940a7e3     	ldr	x3, [sp, #328]
     354: f940abe4     	ldr	x4, [sp, #336]
     358: 9b037c85     	mul	x5, x4, x3
     35c: 9bc37c86     	umulh	x6, x4, x3
     360: f10000df     	cmp	x6, #0
     364: 9a9f07e6     	cset	x6, ne
     368: 53001cc6     	uxtb	w6, w6
     36c: 710000df     	cmp	w6, #0
     370: 540152c1     	b.ne	0x2dc8 <_mech_compact_closed_v2+0x2dc8>
     374: 92fe0007     	mov	x7, #1152921504606846975
     378: f940b3e6     	ldr	x6, [sp, #352]
     37c: eb0600bf     	cmp	x5, x6
     380: f940afe5     	ldr	x5, [sp, #344]
     384: fa4500c2     	ccmp	x6, x5, #2, eq
     388: fa4790c2     	ccmp	x6, x7, #2, ls
     38c: 540151e8     	b.hi	0x2dc8 <_mech_compact_closed_v2+0x2dc8>
     390: d37df0c5     	lsl	x5, x6, #3
     394: f940b7e7     	ldr	x7, [sp, #360]
     398: ab0500e5     	adds	x5, x7, x5
     39c: 9a9f37e5     	cset	x5, hs
     3a0: f10000df     	cmp	x6, #0
     3a4: 9a9f17e6     	cset	x6, eq
     3a8: f10000ff     	cmp	x7, #0
     3ac: 9a9f07e8     	cset	x8, ne
     3b0: 2a0800c6     	orr	w6, w6, w8
     3b4: 924008e8     	and	x8, x7, #0x7
     3b8: f100011f     	cmp	x8, #0
     3bc: 9a9f17e7     	cset	x7, eq
     3c0: 0a0700c6     	and	w6, w6, w7
     3c4: 53001ca5     	uxtb	w5, w5
     3c8: 710000bf     	cmp	w5, #0
     3cc: 9a9f17e5     	cset	x5, eq
     3d0: 0a0500c5     	and	w5, w6, w5
     3d4: 53001ca5     	uxtb	w5, w5
     3d8: b4014f85     	cbz	x5, 0x2dc8 <_mech_compact_closed_v2+0x2dc8>
     3dc: f940a3e5     	ldr	x5, [sp, #320]
     3e0: f10000bf     	cmp	x5, #0
     3e4: 54014f21     	b.ne	0x2dc8 <_mech_compact_closed_v2+0x2dc8>
     3e8: f100029f     	cmp	x20, #0
     3ec: 54014ee0     	b.eq	0x2dc8 <_mech_compact_closed_v2+0x2dc8>
     3f0: f100027f     	cmp	x19, #0
     3f4: 54014ea0     	b.eq	0x2dc8 <_mech_compact_closed_v2+0x2dc8>
     3f8: eb13031f     	cmp	x24, x19
     3fc: 54014e61     	b.ne	0x2dc8 <_mech_compact_closed_v2+0x2dc8>
     400: f100079f     	cmp	x28, #1
     404: 54014e21     	b.ne	0x2dc8 <_mech_compact_closed_v2+0x2dc8>
     408: eb14005f     	cmp	x2, x20
     40c: 54014de1     	b.ne	0x2dc8 <_mech_compact_closed_v2+0x2dc8>
     410: f100043f     	cmp	x1, #1
     414: 54014da1     	b.ne	0x2dc8 <_mech_compact_closed_v2+0x2dc8>
     418: b2407fec     	mov	x12, #4294967295
     41c: eb0c029f     	cmp	x20, x12
     420: 54014d48     	b.hi	0x2dc8 <_mech_compact_closed_v2+0x2dc8>
     424: eb14001f     	cmp	x0, x20
     428: 54014d01     	b.ne	0x2dc8 <_mech_compact_closed_v2+0x2dc8>
     42c: f100073f     	cmp	x25, #1
     430: 54014cc1     	b.ne	0x2dc8 <_mech_compact_closed_v2+0x2dc8>
     434: eb13009f     	cmp	x4, x19
     438: 54014c81     	b.ne	0x2dc8 <_mech_compact_closed_v2+0x2dc8>
     43c: f100047f     	cmp	x3, #1
     440: 54014c41     	b.ne	0x2dc8 <_mech_compact_closed_v2+0x2dc8>
     444: b2407fe0     	mov	x0, #4294967295
     448: eb00027f     	cmp	x19, x0
     44c: 54014be8     	b.hi	0x2dc8 <_mech_compact_closed_v2+0x2dc8>
     450: 9100c3e3     	add	x3, sp, #48
     454: 90000004     	adrp	x4, 0x0 <_mech_compact_closed_v2+0x454>
		0000000000000454:  ARM64_RELOC_GOT_LOAD_PAGE21	_mech_compact_allocate_inline_f64_output_pair
     458: f9400084     	ldr	x4, [x4]
		0000000000000458:  ARM64_RELOC_GOT_LOAD_PAGEOFF12	_mech_compact_allocate_inline_f64_output_pair
     45c: f84603e0     	ldur	x0, [sp, #96]
     460: aa1403e1     	mov	x1, x20
     464: aa1303e2     	mov	x2, x19
     468: d63f0080     	blr	x4
     46c: b5014ae0     	cbnz	x0, 0x2dc8 <_mech_compact_closed_v2+0x2dc8>
     470: f84303e3     	ldur	x3, [sp, #48]
     474: f84383e2     	ldur	x2, [sp, #56]
     478: f84403e1     	ldur	x1, [sp, #64]
     47c: f84483e0     	ldur	x0, [sp, #72]
     480: d29999a4     	mov	x4, #52429
     484: f2b99984     	movk	x4, #52428, lsl #16
     488: f2d99984     	movk	x4, #52428, lsl #32
     48c: f2f99984     	movk	x4, #52428, lsl #48
     490: 9bc47e64     	umulh	x4, x19, x4
     494: d343fc84     	lsr	x4, x4, #3
     498: d2800145     	mov	x5, #10
     49c: 9b057c85     	mul	x5, x4, x5
     4a0: d2800046     	mov	x6, #2
     4a4: 92400287     	and	x7, x20, #0x1
     4a8: d2800008     	mov	x8, #0
     4ac: eb1300bf     	cmp	x5, x19
     4b0: fa460080     	ccmp	x4, x6, #0, eq
     4b4: fa4820e0     	ccmp	x7, x8, #0, hs
     4b8: 54004120     	b.eq	0xcdc <_mech_compact_closed_v2+0xcdc>
     4bc: d2955564     	mov	x4, #43691
     4c0: f2b55544     	movk	x4, #43690, lsl #16
     4c4: f2d55544     	movk	x4, #43690, lsl #32
     4c8: f2f55544     	movk	x4, #43690, lsl #48
     4cc: 9bc47e84     	umulh	x4, x20, x4
     4d0: d2800045     	mov	x5, #2
     4d4: d342fc89     	lsr	x9, x4, #2
     4d8: d28000c4     	mov	x4, #6
     4dc: 9b047d27     	mul	x7, x9, x4
     4e0: 92400268     	and	x8, x19, #0x1
     4e4: d280000a     	mov	x10, #0
     4e8: d280006c     	mov	x12, #3
     4ec: 9280000d     	mov	x13, #-1
     4f0: 9b0c3524     	madd	x4, x9, x12, x13
     4f4: 8b140286     	add	x6, x20, x20
     4f8: 9b041a6b     	madd	x11, x19, x4, x6
     4fc: d343fe66     	lsr	x6, x19, #3
     500: d341fe64     	lsr	x4, x19, #1
     504: 9240048e     	and	x14, x4, #0x3
     508: 8b0e00ce     	add	x14, x6, x14
     50c: 9b0c35cc     	madd	x12, x14, x12, x13
     510: 8b13026d     	add	x13, x19, x19
     514: 9b0c368c     	madd	x12, x20, x12, x13
     518: eb1400ff     	cmp	x7, x20
     51c: fa4a0100     	ccmp	x8, x10, #0, eq
     520: fa450120     	ccmp	x9, x5, #0, eq
     524: fa4c2162     	ccmp	x11, x12, #2, hs
     528: 54002cc3     	b.lo	0xac0 <_mech_compact_closed_v2+0xac0>
     52c: b5000646     	cbnz	x6, 0x5f4 <_mech_compact_closed_v2+0x5f4>
     530: f1000a7f     	cmp	x19, #2
     534: 540002e2     	b.hs	0x590 <_mech_compact_closed_v2+0x590>
     538: fd400360     	ldr	d0, [x27]
     53c: 0f000410     	movi.2s	v16, #0
     540: aa1403e4     	mov	x4, x20
     544: aa1603e5     	mov	x5, x22
     548: aa1503ee     	mov	x14, x21
     54c: aa0303ef     	mov	x15, x3
     550: fd4000a1     	ldr	d1, [x5]
     554: fd4001c2     	ldr	d2, [x14]
     558: 1e600843     	fmul	d3, d2, d0
     55c: 0f000404     	movi.2s	v4, #0
     560: 1e632883     	fadd	d3, d4, d3
     564: fd0001e3     	str	d3, [x15]
     568: d1000484     	sub	x4, x4, #1
     56c: 8b130dce     	add	x14, x14, x19, lsl #3
     570: 910021ef     	add	x15, x15, #8
     574: 910020a5     	add	x5, x5, #8
     578: 1e610841     	fmul	d1, d2, d1
     57c: 1e612a10     	fadd	d16, d16, d1
     580: b5fffe84     	cbnz	x4, 0x550 <_mech_compact_closed_v2+0x550>
     584: fd000030     	str	d16, [x1]
     588: d2800024     	mov	x4, #1
     58c: 14000098     	b	0x7ec <_mech_compact_closed_v2+0x7ec>
     590: 3dc00360     	ldr	q0, [x27]
     594: 4f00e41f     	movi.16b	v31, #0
     598: 0f000401     	movi.2s	v1, #0
     59c: aa1403e4     	mov	x4, x20
     5a0: aa1603e5     	mov	x5, x22
     5a4: aa0303e6     	mov	x6, x3
     5a8: aa1503e7     	mov	x7, x21
     5ac: fd4000a2     	ldr	d2, [x5]
     5b0: 3dc000e3     	ldr	q3, [x7]
     5b4: 6e60dc64     	fmul.2d	v4, v3, v0
     5b8: 1e642825     	fadd	d5, d1, d4
     5bc: 5e180484     	mov	d4, v4[1]
     5c0: 1e6428a4     	fadd	d4, d5, d4
     5c4: fd0000c4     	str	d4, [x6]
     5c8: d1000484     	sub	x4, x4, #1
     5cc: 8b130ce7     	add	x7, x7, x19, lsl #3
     5d0: 910020c6     	add	x6, x6, #8
     5d4: 910020a5     	add	x5, x5, #8
     5d8: 4e080442     	dup.2d	v2, v2[0]
     5dc: 6e62dc62     	fmul.2d	v2, v3, v2
     5e0: 4e62d7ff     	fadd.2d	v31, v31, v2
     5e4: b5fffe44     	cbnz	x4, 0x5ac <_mech_compact_closed_v2+0x5ac>
     5e8: 3d80003f     	str	q31, [x1]
     5ec: d2800044     	mov	x4, #2
     5f0: 1400007f     	b	0x7ec <_mech_compact_closed_v2+0x7ec>
     5f4: 3dc00370     	ldr	q16, [x27]
     5f8: 3dc00767     	ldr	q7, [x27, #16]
     5fc: 3dc00b66     	ldr	q6, [x27, #32]
     600: 3dc00f65     	ldr	q5, [x27, #48]
     604: d341fe84     	lsr	x4, x20, #1
     608: 4f00e400     	movi.16b	v0, #0
     60c: d37df265     	lsl	x5, x19, #3
     610: b4000144     	cbz	x4, 0x638 <_mech_compact_closed_v2+0x638>
     614: aa0303e7     	mov	x7, x3
     618: aa1603e8     	mov	x8, x22
     61c: aa0403e9     	mov	x9, x4
     620: aa1503ea     	mov	x10, x21
     624: 4ea01c01     	mov.16b	v1, v0
     628: 4ea01c02     	mov.16b	v2, v0
     62c: 4ea01c03     	mov.16b	v3, v0
     630: 4ea01c04     	mov.16b	v4, v0
     634: 14000009     	b	0x658 <_mech_compact_closed_v2+0x658>
     638: aa0303e7     	mov	x7, x3
     63c: aa1603e8     	mov	x8, x22
     640: aa1503ea     	mov	x10, x21
     644: 4ea01c01     	mov.16b	v1, v0
     648: 4ea01c02     	mov.16b	v2, v0
     64c: 4ea01c03     	mov.16b	v3, v0
     650: 4ea01c04     	mov.16b	v4, v0
     654: 1400003c     	b	0x744 <_mech_compact_closed_v2+0x744>
     658: 3dc00111     	ldr	q17, [x8]
     65c: 3dc00158     	ldr	q24, [x10]
     660: 8b130d4b     	add	x11, x10, x19, lsl #3
     664: 3ce56959     	ldr	q25, [x10, x5]
     668: 3dc00556     	ldr	q22, [x10, #16]
     66c: 9100414c     	add	x12, x10, #16
     670: 3ce56997     	ldr	q23, [x12, x5]
     674: 3dc00954     	ldr	q20, [x10, #32]
     678: 9100814c     	add	x12, x10, #32
     67c: 3ce56995     	ldr	q21, [x12, x5]
     680: 3dc00d52     	ldr	q18, [x10, #48]
     684: 9100c14a     	add	x10, x10, #48
     688: 3ce56953     	ldr	q19, [x10, x5]
     68c: 6e70df1a     	fmul.2d	v26, v24, v16
     690: 6e70df3b     	fmul.2d	v27, v25, v16
     694: 4edb1b5c     	uzp1.2d	v28, v26, v27
     698: 4e7cd41c     	fadd.2d	v28, v0, v28
     69c: 4edb5b5a     	uzp2.2d	v26, v26, v27
     6a0: 4e7ad79a     	fadd.2d	v26, v28, v26
     6a4: 6e67dedb     	fmul.2d	v27, v22, v7
     6a8: 6e67defc     	fmul.2d	v28, v23, v7
     6ac: 4edc1b7d     	uzp1.2d	v29, v27, v28
     6b0: 4e7dd75a     	fadd.2d	v26, v26, v29
     6b4: 4edc5b7b     	uzp2.2d	v27, v27, v28
     6b8: 4e7bd75a     	fadd.2d	v26, v26, v27
     6bc: 6e66de9b     	fmul.2d	v27, v20, v6
     6c0: 6e66debc     	fmul.2d	v28, v21, v6
     6c4: 4edc1b7d     	uzp1.2d	v29, v27, v28
     6c8: 4e7dd75a     	fadd.2d	v26, v26, v29
     6cc: 4edc5b7b     	uzp2.2d	v27, v27, v28
     6d0: 4e7bd75a     	fadd.2d	v26, v26, v27
     6d4: 6e65de5b     	fmul.2d	v27, v18, v5
     6d8: 6e65de7c     	fmul.2d	v28, v19, v5
     6dc: 4edc1b7d     	uzp1.2d	v29, v27, v28
     6e0: 4e7dd75a     	fadd.2d	v26, v26, v29
     6e4: 4edc5b7b     	uzp2.2d	v27, v27, v28
     6e8: 4e7bd75a     	fadd.2d	v26, v26, v27
     6ec: 3d8000fa     	str	q26, [x7]
     6f0: d1000529     	sub	x9, x9, #1
     6f4: 8b130d6a     	add	x10, x11, x19, lsl #3
     6f8: 910040e7     	add	x7, x7, #16
     6fc: 91004108     	add	x8, x8, #16
     700: 4fd19318     	fmul.2d	v24, v24, v17[0]
     704: 4e78d484     	fadd.2d	v4, v4, v24
     708: 4fd19b38     	fmul.2d	v24, v25, v17[1]
     70c: 4e78d484     	fadd.2d	v4, v4, v24
     710: 4fd192d6     	fmul.2d	v22, v22, v17[0]
     714: 4e76d463     	fadd.2d	v3, v3, v22
     718: 4fd19af6     	fmul.2d	v22, v23, v17[1]
     71c: 4e76d463     	fadd.2d	v3, v3, v22
     720: 4fd19294     	fmul.2d	v20, v20, v17[0]
     724: 4e74d442     	fadd.2d	v2, v2, v20
     728: 4fd19ab4     	fmul.2d	v20, v21, v17[1]
     72c: 4e74d442     	fadd.2d	v2, v2, v20
     730: 4fd19252     	fmul.2d	v18, v18, v17[0]
     734: 4e72d421     	fadd.2d	v1, v1, v18
     738: 4fd19a71     	fmul.2d	v17, v19, v17[1]
     73c: 4e71d421     	fadd.2d	v1, v1, v17
     740: b5fff8c9     	cbnz	x9, 0x658 <_mech_compact_closed_v2+0x658>
     744: 36000434     	tbz	w20, #0, 0x7c8 <_mech_compact_closed_v2+0x7c8>
     748: fd400114     	ldr	d20, [x8]
     74c: 3dc00155     	ldr	q21, [x10]
     750: 3dc00553     	ldr	q19, [x10, #16]
     754: 3dc00952     	ldr	q18, [x10, #32]
     758: 3dc00d51     	ldr	q17, [x10, #48]
     75c: 0f000416     	movi.2s	v22, #0
     760: 6e70deb0     	fmul.2d	v16, v21, v16
     764: 1e702ad6     	fadd	d22, d22, d16
     768: 5e180610     	mov	d16, v16[1]
     76c: 1e702ad0     	fadd	d16, d22, d16
     770: 6e67de67     	fmul.2d	v7, v19, v7
     774: 1e672a10     	fadd	d16, d16, d7
     778: 5e1804e7     	mov	d7, v7[1]
     77c: 1e672a07     	fadd	d7, d16, d7
     780: 6e66de46     	fmul.2d	v6, v18, v6
     784: 1e6628e7     	fadd	d7, d7, d6
     788: 5e1804c6     	mov	d6, v6[1]
     78c: 1e6628e6     	fadd	d6, d7, d6
     790: 6e65de25     	fmul.2d	v5, v17, v5
     794: 1e6528c6     	fadd	d6, d6, d5
     798: 5e1804a5     	mov	d5, v5[1]
     79c: 1e6528c5     	fadd	d5, d6, d5
     7a0: fd0000e5     	str	d5, [x7]
     7a4: 4e080685     	dup.2d	v5, v20[0]
     7a8: 6e65dea6     	fmul.2d	v6, v21, v5
     7ac: 4e66d484     	fadd.2d	v4, v4, v6
     7b0: 6e65de66     	fmul.2d	v6, v19, v5
     7b4: 4e66d463     	fadd.2d	v3, v3, v6
     7b8: 6e65de46     	fmul.2d	v6, v18, v5
     7bc: 4e66d442     	fadd.2d	v2, v2, v6
     7c0: 6e65de25     	fmul.2d	v5, v17, v5
     7c4: 4e65d421     	fadd.2d	v1, v1, v5
     7c8: 3d800024     	str	q4, [x1]
     7cc: 3d800423     	str	q3, [x1, #16]
     7d0: 3d800822     	str	q2, [x1, #32]
     7d4: 3d800c21     	str	q1, [x1, #48]
     7d8: d280000d     	mov	x13, #0
     7dc: d10004c8     	sub	x8, x6, #1
     7e0: eb0801bf     	cmp	x13, x8
     7e4: 54000703     	b.lo	0x8c4 <_mech_compact_closed_v2+0x8c4>
     7e8: 927df264     	and	x4, x19, #0xfffffffffffffff8
     7ec: d2800005     	mov	x5, #0
     7f0: cb04026c     	sub	x12, x19, x4
     7f4: d341fd8d     	lsr	x13, x12, #1
     7f8: eb0d00bf     	cmp	x5, x13
     7fc: 540002e3     	b.lo	0x858 <_mech_compact_closed_v2+0x858>
     800: 3600332c     	tbz	w12, #0, 0xe64 <_mech_compact_closed_v2+0xe64>
     804: d1000664     	sub	x4, x19, #1
     808: fc647b71     	ldr	d17, [x27, x4, lsl #3]
     80c: 8b040ea5     	add	x5, x21, x4, lsl #3
     810: 0f000410     	movi.2s	v16, #0
     814: aa0303e8     	mov	x8, x3
     818: aa1403ea     	mov	x10, x20
     81c: fd4002d2     	ldr	d18, [x22]
     820: fd400114     	ldr	d20, [x8]
     824: fd4000b3     	ldr	d19, [x5]
     828: 1e710a75     	fmul	d21, d19, d17
     82c: 1e752a94     	fadd	d20, d20, d21
     830: fd000114     	str	d20, [x8]
     834: d100054a     	sub	x10, x10, #1
     838: 8b130ca5     	add	x5, x5, x19, lsl #3
     83c: 91002108     	add	x8, x8, #8
     840: 910022d6     	add	x22, x22, #8
     844: 1e720a73     	fmul	d19, d19, d18
     848: 1e732a10     	fadd	d16, d16, d19
     84c: b5fffe8a     	cbnz	x10, 0x81c <_mech_compact_closed_v2+0x81c>
     850: fc247830     	str	d16, [x1, x4, lsl #3]
     854: 14000184     	b	0xe64 <_mech_compact_closed_v2+0xe64>
     858: 8b050487     	add	x7, x4, x5, lsl #1
     85c: d37df0e6     	lsl	x6, x7, #3
     860: 3ce66b78     	ldr	q24, [x27, x6]
     864: 8b070ea7     	add	x7, x21, x7, lsl #3
     868: 4f00e41b     	movi.16b	v27, #0
     86c: aa1403e8     	mov	x8, x20
     870: aa1603e9     	mov	x9, x22
     874: aa0303ea     	mov	x10, x3
     878: fd400139     	ldr	d25, [x9]
     87c: fd40015c     	ldr	d28, [x10]
     880: 3dc000fa     	ldr	q26, [x7]
     884: 6e78df5d     	fmul.2d	v29, v26, v24
     888: 1e7d2b9c     	fadd	d28, d28, d29
     88c: 5e1807bd     	mov	d29, v29[1]
     890: 1e7d2b9c     	fadd	d28, d28, d29
     894: fd00015c     	str	d28, [x10]
     898: d1000508     	sub	x8, x8, #1
     89c: 8b130ce7     	add	x7, x7, x19, lsl #3
     8a0: 9100214a     	add	x10, x10, #8
     8a4: 91002129     	add	x9, x9, #8
     8a8: 4e08073c     	dup.2d	v28, v25[0]
     8ac: 6e7cdf5a     	fmul.2d	v26, v26, v28
     8b0: 4e7ad77b     	fadd.2d	v27, v27, v26
     8b4: b5fffe28     	cbnz	x8, 0x878 <_mech_compact_closed_v2+0x878>
     8b8: 3ca6683b     	str	q27, [x1, x6]
     8bc: 910004a5     	add	x5, x5, #1
     8c0: 17ffffce     	b	0x7f8 <_mech_compact_closed_v2+0x7f8>
     8c4: 910005ad     	add	x13, x13, #1
     8c8: d37ae5a6     	lsl	x6, x13, #6
     8cc: 3ce66b7e     	ldr	q30, [x27, x6]
     8d0: 91004367     	add	x7, x27, #16
     8d4: 3ce668e6     	ldr	q6, [x7, x6]
     8d8: 91008367     	add	x7, x27, #32
     8dc: 3ce668e5     	ldr	q5, [x7, x6]
     8e0: 9100c367     	add	x7, x27, #48
     8e4: 3ce668ff     	ldr	q31, [x7, x6]
     8e8: 8b0d1aab     	add	x11, x21, x13, lsl #6
     8ec: b4000124     	cbz	x4, 0x910 <_mech_compact_closed_v2+0x910>
     8f0: aa0303e7     	mov	x7, x3
     8f4: aa1603e9     	mov	x9, x22
     8f8: aa0403ea     	mov	x10, x4
     8fc: 4ea01c01     	mov.16b	v1, v0
     900: 4ea01c02     	mov.16b	v2, v0
     904: 4ea01c03     	mov.16b	v3, v0
     908: 4ea01c04     	mov.16b	v4, v0
     90c: 14000008     	b	0x92c <_mech_compact_closed_v2+0x92c>
     910: aa0303e7     	mov	x7, x3
     914: aa1603e9     	mov	x9, x22
     918: 4ea01c01     	mov.16b	v1, v0
     91c: 4ea01c02     	mov.16b	v2, v0
     920: 4ea01c03     	mov.16b	v3, v0
     924: 4ea01c04     	mov.16b	v4, v0
     928: 1400003d     	b	0xa1c <_mech_compact_closed_v2+0xa1c>
     92c: 3dc00127     	ldr	q7, [x9]
     930: 3dc000f8     	ldr	q24, [x7]
     934: 3dc00176     	ldr	q22, [x11]
     938: 8b130d6c     	add	x12, x11, x19, lsl #3
     93c: 3ce56977     	ldr	q23, [x11, x5]
     940: 3dc00574     	ldr	q20, [x11, #16]
     944: 9100416e     	add	x14, x11, #16
     948: 3ce569d5     	ldr	q21, [x14, x5]
     94c: 3dc00972     	ldr	q18, [x11, #32]
     950: 9100816e     	add	x14, x11, #32
     954: 3ce569d3     	ldr	q19, [x14, x5]
     958: 3dc00d70     	ldr	q16, [x11, #48]
     95c: 9100c16b     	add	x11, x11, #48
     960: 3ce56971     	ldr	q17, [x11, x5]
     964: 6e7eded9     	fmul.2d	v25, v22, v30
     968: 6e7edefa     	fmul.2d	v26, v23, v30
     96c: 4eda1b3b     	uzp1.2d	v27, v25, v26
     970: 4e7bd718     	fadd.2d	v24, v24, v27
     974: 4eda5b39     	uzp2.2d	v25, v25, v26
     978: 4e79d718     	fadd.2d	v24, v24, v25
     97c: 6e66de99     	fmul.2d	v25, v20, v6
     980: 6e66deba     	fmul.2d	v26, v21, v6
     984: 4eda1b3b     	uzp1.2d	v27, v25, v26
     988: 4e7bd718     	fadd.2d	v24, v24, v27
     98c: 4eda5b39     	uzp2.2d	v25, v25, v26
     990: 4e79d718     	fadd.2d	v24, v24, v25
     994: 6e65de59     	fmul.2d	v25, v18, v5
     998: 6e65de7a     	fmul.2d	v26, v19, v5
     99c: 4eda1b3b     	uzp1.2d	v27, v25, v26
     9a0: 4e7bd718     	fadd.2d	v24, v24, v27
     9a4: 4eda5b39     	uzp2.2d	v25, v25, v26
     9a8: 4e79d718     	fadd.2d	v24, v24, v25
     9ac: 6e7fde19     	fmul.2d	v25, v16, v31
     9b0: 6e7fde3a     	fmul.2d	v26, v17, v31
     9b4: 4eda1b3b     	uzp1.2d	v27, v25, v26
     9b8: 4e7bd718     	fadd.2d	v24, v24, v27
     9bc: 4eda5b39     	uzp2.2d	v25, v25, v26
     9c0: 4e79d718     	fadd.2d	v24, v24, v25
     9c4: 3d8000f8     	str	q24, [x7]
     9c8: d100054a     	sub	x10, x10, #1
     9cc: 8b130d8b     	add	x11, x12, x19, lsl #3
     9d0: 910040e7     	add	x7, x7, #16
     9d4: 91004129     	add	x9, x9, #16
     9d8: 4fc792d6     	fmul.2d	v22, v22, v7[0]
     9dc: 4e76d484     	fadd.2d	v4, v4, v22
     9e0: 4fc79af6     	fmul.2d	v22, v23, v7[1]
     9e4: 4e76d484     	fadd.2d	v4, v4, v22
     9e8: 4fc79294     	fmul.2d	v20, v20, v7[0]
     9ec: 4e74d463     	fadd.2d	v3, v3, v20
     9f0: 4fc79ab4     	fmul.2d	v20, v21, v7[1]
     9f4: 4e74d463     	fadd.2d	v3, v3, v20
     9f8: 4fc79252     	fmul.2d	v18, v18, v7[0]
     9fc: 4e72d442     	fadd.2d	v2, v2, v18
     a00: 4fc79a72     	fmul.2d	v18, v19, v7[1]
     a04: 4e72d442     	fadd.2d	v2, v2, v18
     a08: 4fc79210     	fmul.2d	v16, v16, v7[0]
     a0c: 4e70d421     	fadd.2d	v1, v1, v16
     a10: 4fc79a27     	fmul.2d	v7, v17, v7[1]
     a14: 4e67d421     	fadd.2d	v1, v1, v7
     a18: b5fff8aa     	cbnz	x10, 0x92c <_mech_compact_closed_v2+0x92c>
     a1c: 36000434     	tbz	w20, #0, 0xaa0 <_mech_compact_closed_v2+0xaa0>
     a20: fd400131     	ldr	d17, [x9]
     a24: fd4000f4     	ldr	d20, [x7]
     a28: 3dc00173     	ldr	q19, [x11]
     a2c: 3dc00572     	ldr	q18, [x11, #16]
     a30: 3dc00970     	ldr	q16, [x11, #32]
     a34: 3dc00d67     	ldr	q7, [x11, #48]
     a38: 6e7ede75     	fmul.2d	v21, v19, v30
     a3c: 1e752a94     	fadd	d20, d20, d21
     a40: 5e1806b5     	mov	d21, v21[1]
     a44: 1e752a94     	fadd	d20, d20, d21
     a48: 6e66de46     	fmul.2d	v6, v18, v6
     a4c: 1e662a94     	fadd	d20, d20, d6
     a50: 5e1804c6     	mov	d6, v6[1]
     a54: 1e662a86     	fadd	d6, d20, d6
     a58: 6e65de05     	fmul.2d	v5, v16, v5
     a5c: 1e6528c6     	fadd	d6, d6, d5
     a60: 5e1804a5     	mov	d5, v5[1]
     a64: 1e6528c5     	fadd	d5, d6, d5
     a68: 6e7fdce6     	fmul.2d	v6, v7, v31
     a6c: 1e6628a5     	fadd	d5, d5, d6
     a70: 5e1804c6     	mov	d6, v6[1]
     a74: 1e6628a5     	fadd	d5, d5, d6
     a78: fd0000e5     	str	d5, [x7]
     a7c: 4e080625     	dup.2d	v5, v17[0]
     a80: 6e65de66     	fmul.2d	v6, v19, v5
     a84: 4e66d484     	fadd.2d	v4, v4, v6
     a88: 6e65de46     	fmul.2d	v6, v18, v5
     a8c: 4e66d463     	fadd.2d	v3, v3, v6
     a90: 6e65de06     	fmul.2d	v6, v16, v5
     a94: 4e66d442     	fadd.2d	v2, v2, v6
     a98: 6e65dce5     	fmul.2d	v5, v7, v5
     a9c: 4e65d421     	fadd.2d	v1, v1, v5
     aa0: 3ca66824     	str	q4, [x1, x6]
     aa4: 91004027     	add	x7, x1, #16
     aa8: 3ca668e3     	str	q3, [x7, x6]
     aac: 91008027     	add	x7, x1, #32
     ab0: 3ca668e2     	str	q2, [x7, x6]
     ab4: 9100c027     	add	x7, x1, #48
     ab8: 3ca668e1     	str	q1, [x7, x6]
     abc: 17ffff49     	b	0x7e0 <_mech_compact_closed_v2+0x7e0>
     ac0: 3dc002c1     	ldr	q1, [x22]
     ac4: 3dc006c2     	ldr	q2, [x22, #16]
     ac8: 3dc00ac3     	ldr	q3, [x22, #32]
     acc: 4f00e400     	movi.16b	v0, #0
     ad0: d37df265     	lsl	x5, x19, #3
     ad4: d2800306     	mov	x6, #24
     ad8: 9b067e66     	mul	x6, x19, x6
     adc: d37bea67     	lsl	x7, x19, #5
     ae0: d2800508     	mov	x8, #40
     ae4: 9b087e68     	mul	x8, x19, x8
     ae8: aa0403ea     	mov	x10, x4
     aec: aa0103eb     	mov	x11, x1
     af0: aa1b03ec     	mov	x12, x27
     af4: aa1503ed     	mov	x13, x21
     af8: 4ea01c04     	mov.16b	v4, v0
     afc: 4ea01c05     	mov.16b	v5, v0
     b00: 4ea01c06     	mov.16b	v6, v0
     b04: 3dc00187     	ldr	q7, [x12]
     b08: 3dc001b4     	ldr	q20, [x13]
     b0c: 3ce569b5     	ldr	q21, [x13, x5]
     b10: 3cf379b2     	ldr	q18, [x13, x19, lsl #4]
     b14: 3ce669b3     	ldr	q19, [x13, x6]
     b18: 3ce769b0     	ldr	q16, [x13, x7]
     b1c: 3ce869b1     	ldr	q17, [x13, x8]
     b20: 4fc19296     	fmul.2d	v22, v20, v1[0]
     b24: 4e76d416     	fadd.2d	v22, v0, v22
     b28: 4fc19ab7     	fmul.2d	v23, v21, v1[1]
     b2c: 4e77d6d6     	fadd.2d	v22, v22, v23
     b30: 4fc29257     	fmul.2d	v23, v18, v2[0]
     b34: 4e77d6d6     	fadd.2d	v22, v22, v23
     b38: 4fc29a77     	fmul.2d	v23, v19, v2[1]
     b3c: 4e77d6d6     	fadd.2d	v22, v22, v23
     b40: 4fc39217     	fmul.2d	v23, v16, v3[0]
     b44: 4e77d6d6     	fadd.2d	v22, v22, v23
     b48: 4fc39a37     	fmul.2d	v23, v17, v3[1]
     b4c: 4e77d6d6     	fadd.2d	v22, v22, v23
     b50: 3d800176     	str	q22, [x11]
     b54: d100054a     	sub	x10, x10, #1
     b58: 910041ad     	add	x13, x13, #16
     b5c: 9100418c     	add	x12, x12, #16
     b60: 9100416b     	add	x11, x11, #16
     b64: 6e67de94     	fmul.2d	v20, v20, v7
     b68: 6e67deb5     	fmul.2d	v21, v21, v7
     b6c: 4ed51a96     	uzp1.2d	v22, v20, v21
     b70: 4e76d4c6     	fadd.2d	v6, v6, v22
     b74: 4ed55a94     	uzp2.2d	v20, v20, v21
     b78: 4e74d4c6     	fadd.2d	v6, v6, v20
     b7c: 6e67de52     	fmul.2d	v18, v18, v7
     b80: 6e67de73     	fmul.2d	v19, v19, v7
     b84: 4ed31a54     	uzp1.2d	v20, v18, v19
     b88: 4e74d4a5     	fadd.2d	v5, v5, v20
     b8c: 4ed35a52     	uzp2.2d	v18, v18, v19
     b90: 4e72d4a5     	fadd.2d	v5, v5, v18
     b94: 6e67de10     	fmul.2d	v16, v16, v7
     b98: 6e67de27     	fmul.2d	v7, v17, v7
     b9c: 4ec71a11     	uzp1.2d	v17, v16, v7
     ba0: 4e71d484     	fadd.2d	v4, v4, v17
     ba4: 4ec75a07     	uzp2.2d	v7, v16, v7
     ba8: 4e67d484     	fadd.2d	v4, v4, v7
     bac: b5fffaca     	cbnz	x10, 0xb04 <_mech_compact_closed_v2+0xb04>
     bb0: 3d800066     	str	q6, [x3]
     bb4: 3d800465     	str	q5, [x3, #16]
     bb8: 3d800864     	str	q4, [x3, #32]
     bbc: d280000a     	mov	x10, #0
     bc0: d1000529     	sub	x9, x9, #1
     bc4: eb09015f     	cmp	x10, x9
     bc8: 540014e2     	b.hs	0xe64 <_mech_compact_closed_v2+0xe64>
     bcc: 9100054a     	add	x10, x10, #1
     bd0: d280060b     	mov	x11, #48
     bd4: 9b0b7d4b     	mul	x11, x10, x11
     bd8: 3ceb6ac1     	ldr	q1, [x22, x11]
     bdc: 910042cc     	add	x12, x22, #16
     be0: 3ceb6982     	ldr	q2, [x12, x11]
     be4: 910082cc     	add	x12, x22, #32
     be8: 3ceb6983     	ldr	q3, [x12, x11]
     bec: d28000cc     	mov	x12, #6
     bf0: 9b0c7d4c     	mul	x12, x10, x12
     bf4: 9b137d8c     	mul	x12, x12, x19
     bf8: 8b0c0eac     	add	x12, x21, x12, lsl #3
     bfc: aa0403ed     	mov	x13, x4
     c00: aa0103ee     	mov	x14, x1
     c04: aa1b03ef     	mov	x15, x27
     c08: 4ea01c04     	mov.16b	v4, v0
     c0c: 4ea01c05     	mov.16b	v5, v0
     c10: 4ea01c06     	mov.16b	v6, v0
     c14: 3dc001e7     	ldr	q7, [x15]
     c18: 3dc001d6     	ldr	q22, [x14]
     c1c: 3dc00194     	ldr	q20, [x12]
     c20: 3ce56995     	ldr	q21, [x12, x5]
     c24: 3cf37992     	ldr	q18, [x12, x19, lsl #4]
     c28: 3ce66993     	ldr	q19, [x12, x6]
     c2c: 3ce76990     	ldr	q16, [x12, x7]
     c30: 3ce86991     	ldr	q17, [x12, x8]
     c34: 4fc19297     	fmul.2d	v23, v20, v1[0]
     c38: 4e77d6d6     	fadd.2d	v22, v22, v23
     c3c: 4fc19ab7     	fmul.2d	v23, v21, v1[1]
     c40: 4e77d6d6     	fadd.2d	v22, v22, v23
     c44: 4fc29257     	fmul.2d	v23, v18, v2[0]
     c48: 4e77d6d6     	fadd.2d	v22, v22, v23
     c4c: 4fc29a77     	fmul.2d	v23, v19, v2[1]
     c50: 4e77d6d6     	fadd.2d	v22, v22, v23
     c54: 4fc39217     	fmul.2d	v23, v16, v3[0]
     c58: 4e77d6d6     	fadd.2d	v22, v22, v23
     c5c: 4fc39a37     	fmul.2d	v23, v17, v3[1]
     c60: 4e77d6d6     	fadd.2d	v22, v22, v23
     c64: 3d8001d6     	str	q22, [x14]
     c68: d10005ad     	sub	x13, x13, #1
     c6c: 9100418c     	add	x12, x12, #16
     c70: 910041ef     	add	x15, x15, #16
     c74: 910041ce     	add	x14, x14, #16
     c78: 6e67de94     	fmul.2d	v20, v20, v7
     c7c: 6e67deb5     	fmul.2d	v21, v21, v7
     c80: 4ed51a96     	uzp1.2d	v22, v20, v21
     c84: 4e76d4c6     	fadd.2d	v6, v6, v22
     c88: 4ed55a94     	uzp2.2d	v20, v20, v21
     c8c: 4e74d4c6     	fadd.2d	v6, v6, v20
     c90: 6e67de52     	fmul.2d	v18, v18, v7
     c94: 6e67de73     	fmul.2d	v19, v19, v7
     c98: 4ed31a54     	uzp1.2d	v20, v18, v19
     c9c: 4e74d4a5     	fadd.2d	v5, v5, v20
     ca0: 4ed35a52     	uzp2.2d	v18, v18, v19
     ca4: 4e72d4a5     	fadd.2d	v5, v5, v18
     ca8: 6e67de10     	fmul.2d	v16, v16, v7
     cac: 6e67de27     	fmul.2d	v7, v17, v7
     cb0: 4ec71a11     	uzp1.2d	v17, v16, v7
     cb4: 4e71d484     	fadd.2d	v4, v4, v17
     cb8: 4ec75a07     	uzp2.2d	v7, v16, v7
     cbc: 4e67d484     	fadd.2d	v4, v4, v7
     cc0: b5fffaad     	cbnz	x13, 0xc14 <_mech_compact_closed_v2+0xc14>
     cc4: 3cab6866     	str	q6, [x3, x11]
     cc8: 9100406c     	add	x12, x3, #16
     ccc: 3cab6985     	str	q5, [x12, x11]
     cd0: 9100806c     	add	x12, x3, #32
     cd4: 3cab6984     	str	q4, [x12, x11]
     cd8: 17ffffbb     	b	0xbc4 <_mech_compact_closed_v2+0xbc4>
     cdc: 3dc00363     	ldr	q3, [x27]
     ce0: 3dc00764     	ldr	q4, [x27, #16]
     ce4: 3dc00b65     	ldr	q5, [x27, #32]
     ce8: 3dc00f66     	ldr	q6, [x27, #48]
     cec: 3dc01367     	ldr	q7, [x27, #64]
     cf0: d341fe85     	lsr	x5, x20, #1
     cf4: 4f00e402     	movi.16b	v2, #0
     cf8: d37df266     	lsl	x6, x19, #3
     cfc: aa0503e7     	mov	x7, x5
     d00: aa1603e8     	mov	x8, x22
     d04: aa0303e9     	mov	x9, x3
     d08: aa1503eb     	mov	x11, x21
     d0c: 4ea21c40     	mov.16b	v0, v2
     d10: 4ea21c41     	mov.16b	v1, v2
     d14: 4ea21c50     	mov.16b	v16, v2
     d18: 4ea21c5e     	mov.16b	v30, v2
     d1c: 4ea21c5f     	mov.16b	v31, v2
     d20: 3dc00111     	ldr	q17, [x8]
     d24: 3dc0017a     	ldr	q26, [x11]
     d28: 8b130d6a     	add	x10, x11, x19, lsl #3
     d2c: 3ce6697b     	ldr	q27, [x11, x6]
     d30: 3dc00578     	ldr	q24, [x11, #16]
     d34: 9100416c     	add	x12, x11, #16
     d38: 3ce66999     	ldr	q25, [x12, x6]
     d3c: 3dc00976     	ldr	q22, [x11, #32]
     d40: 9100816c     	add	x12, x11, #32
     d44: 3ce66997     	ldr	q23, [x12, x6]
     d48: 3dc00d74     	ldr	q20, [x11, #48]
     d4c: 9100c16c     	add	x12, x11, #48
     d50: 3ce66995     	ldr	q21, [x12, x6]
     d54: 3dc01172     	ldr	q18, [x11, #64]
     d58: 9101016b     	add	x11, x11, #64
     d5c: 3ce66973     	ldr	q19, [x11, x6]
     d60: 6e63df5c     	fmul.2d	v28, v26, v3
     d64: 6e63df7d     	fmul.2d	v29, v27, v3
     d68: 4edd1b88     	uzp1.2d	v8, v28, v29
     d6c: 4e68d448     	fadd.2d	v8, v2, v8
     d70: 4edd5b9c     	uzp2.2d	v28, v28, v29
     d74: 4e7cd51c     	fadd.2d	v28, v8, v28
     d78: 6e64df1d     	fmul.2d	v29, v24, v4
     d7c: 6e64df28     	fmul.2d	v8, v25, v4
     d80: 4ec81ba9     	uzp1.2d	v9, v29, v8
     d84: 4e69d79c     	fadd.2d	v28, v28, v9
     d88: 4ec85bbd     	uzp2.2d	v29, v29, v8
     d8c: 4e7dd79c     	fadd.2d	v28, v28, v29
     d90: 6e65dedd     	fmul.2d	v29, v22, v5
     d94: 6e65dee8     	fmul.2d	v8, v23, v5
     d98: 4ec81ba9     	uzp1.2d	v9, v29, v8
     d9c: 4e69d79c     	fadd.2d	v28, v28, v9
     da0: 4ec85bbd     	uzp2.2d	v29, v29, v8
     da4: 4e7dd79c     	fadd.2d	v28, v28, v29
     da8: 6e66de9d     	fmul.2d	v29, v20, v6
     dac: 6e66dea8     	fmul.2d	v8, v21, v6
     db0: 4ec81ba9     	uzp1.2d	v9, v29, v8
     db4: 4e69d79c     	fadd.2d	v28, v28, v9
     db8: 4ec85bbd     	uzp2.2d	v29, v29, v8
     dbc: 4e7dd79c     	fadd.2d	v28, v28, v29
     dc0: 6e67de5d     	fmul.2d	v29, v18, v7
     dc4: 6e67de68     	fmul.2d	v8, v19, v7
     dc8: 4ec81ba9     	uzp1.2d	v9, v29, v8
     dcc: 4e69d79c     	fadd.2d	v28, v28, v9
     dd0: 4ec85bbd     	uzp2.2d	v29, v29, v8
     dd4: 4e7dd79c     	fadd.2d	v28, v28, v29
     dd8: 3d80013c     	str	q28, [x9]
     ddc: d10004e7     	sub	x7, x7, #1
     de0: 8b130d4b     	add	x11, x10, x19, lsl #3
     de4: 91004129     	add	x9, x9, #16
     de8: 91004108     	add	x8, x8, #16
     dec: 4fd1935a     	fmul.2d	v26, v26, v17[0]
     df0: 4e7ad7da     	fadd.2d	v26, v30, v26
     df4: 4fd19b7b     	fmul.2d	v27, v27, v17[1]
     df8: 4e7bd75e     	fadd.2d	v30, v26, v27
     dfc: 4fd19318     	fmul.2d	v24, v24, v17[0]
     e00: 4e78d7f8     	fadd.2d	v24, v31, v24
     e04: 4fd19b39     	fmul.2d	v25, v25, v17[1]
     e08: 4e79d71f     	fadd.2d	v31, v24, v25
     e0c: 4fd192d6     	fmul.2d	v22, v22, v17[0]
     e10: 4e76d610     	fadd.2d	v16, v16, v22
     e14: 4fd19af6     	fmul.2d	v22, v23, v17[1]
     e18: 4e76d610     	fadd.2d	v16, v16, v22
     e1c: 4fd19294     	fmul.2d	v20, v20, v17[0]
     e20: 4e74d434     	fadd.2d	v20, v1, v20
     e24: 4fd19ab5     	fmul.2d	v21, v21, v17[1]
     e28: 4e75d681     	fadd.2d	v1, v20, v21
     e2c: 4fd19252     	fmul.2d	v18, v18, v17[0]
     e30: 4e72d412     	fadd.2d	v18, v0, v18
     e34: 4fd19a71     	fmul.2d	v17, v19, v17[1]
     e38: 4e71d640     	fadd.2d	v0, v18, v17
     e3c: b5fff727     	cbnz	x7, 0xd20 <_mech_compact_closed_v2+0xd20>
     e40: 3d80003e     	str	q30, [x1]
     e44: 3d80043f     	str	q31, [x1, #16]
     e48: 3d800830     	str	q16, [x1, #32]
     e4c: 3d800c21     	str	q1, [x1, #48]
     e50: 3d801020     	str	q0, [x1, #64]
     e54: d2800007     	mov	x7, #0
     e58: d100048c     	sub	x12, x4, #1
     e5c: eb0c00ff     	cmp	x7, x12
     e60: 54000963     	b.lo	0xf8c <_mech_compact_closed_v2+0xf8c>
     e64: d2800004     	mov	x4, #0
     e68: cb040285     	sub	x5, x20, x4
     e6c: f10008bf     	cmp	x5, #2
     e70: 540007e2     	b.hs	0xf6c <_mech_compact_closed_v2+0xf6c>
     e74: eb14009f     	cmp	x4, x20
     e78: 540000c2     	b.hs	0xe90 <_mech_compact_closed_v2+0xe90>
     e7c: f940d3e5     	ldr	x5, [sp, #416]
     e80: fc6478b5     	ldr	d21, [x5, x4, lsl #3]
     e84: fc647876     	ldr	d22, [x3, x4, lsl #3]
     e88: 1e762ab5     	fadd	d21, d21, d22
     e8c: fc247875     	str	d21, [x3, x4, lsl #3]
     e90: d2800004     	mov	x4, #0
     e94: cb040265     	sub	x5, x19, x4
     e98: f10008bf     	cmp	x5, #2
     e9c: 54000582     	b.hs	0xf4c <_mech_compact_closed_v2+0xf4c>
     ea0: eb13009f     	cmp	x4, x19
     ea4: 540000c2     	b.hs	0xebc <_mech_compact_closed_v2+0xebc>
     ea8: f940b7e5     	ldr	x5, [sp, #360]
     eac: fc6478bd     	ldr	d29, [x5, x4, lsl #3]
     eb0: fc64783e     	ldr	d30, [x1, x4, lsl #3]
     eb4: 1e7e2bbd     	fadd	d29, d29, d30
     eb8: fc24783d     	str	d29, [x1, x4, lsl #3]
     ebc: b5000062     	cbnz	x2, 0xec8 <_mech_compact_closed_v2+0xec8>
     ec0: f84683e4     	ldur	x4, [sp, #104]
     ec4: 14000005     	b	0xed8 <_mech_compact_closed_v2+0xed8>
     ec8: f9400044     	ldr	x4, [x2]
     ecc: 91000484     	add	x4, x4, #1
     ed0: f9000044     	str	x4, [x2]
     ed4: f84683e4     	ldur	x4, [sp, #104]
     ed8: f9000083     	str	x3, [x4]
     edc: f9000494     	str	x20, [x4, #8]
     ee0: f9000894     	str	x20, [x4, #16]
     ee4: f9000c94     	str	x20, [x4, #24]
     ee8: d2800023     	mov	x3, #1
     eec: f9001083     	str	x3, [x4, #32]
     ef0: f9001482     	str	x2, [x4, #40]
     ef4: b4000080     	cbz	x0, 0xf04 <_mech_compact_closed_v2+0xf04>
     ef8: f9400002     	ldr	x2, [x0]
     efc: 91000442     	add	x2, x2, #1
     f00: f9000002     	str	x2, [x0]
     f04: f9001881     	str	x1, [x4, #48]
     f08: f9001c93     	str	x19, [x4, #56]
     f0c: f9002093     	str	x19, [x4, #64]
     f10: f9002493     	str	x19, [x4, #72]
     f14: d2800021     	mov	x1, #1
     f18: f9002881     	str	x1, [x4, #80]
     f1c: f9002c80     	str	x0, [x4, #88]
     f20: d2800001     	mov	x1, #0
     f24: aa0103e0     	mov	x0, x1
     f28: 910703ff     	add	sp, sp, #448
     f2c: 6cc127e8     	ldp	d8, d9, [sp], #16
     f30: a8c153f3     	ldp	x19, x20, [sp], #16
     f34: a8c15bf5     	ldp	x21, x22, [sp], #16
     f38: a8c163f7     	ldp	x23, x24, [sp], #16
     f3c: a8c16bf9     	ldp	x25, x26, [sp], #16
     f40: a8c173fb     	ldp	x27, x28, [sp], #16
     f44: a8c17bfd     	ldp	x29, x30, [sp], #16
     f48: d65f0fff     	retab
     f4c: d37df085     	lsl	x5, x4, #3
     f50: f940b7e6     	ldr	x6, [sp, #360]
     f54: 3ce568c0     	ldr	q0, [x6, x5]
     f58: 3ce56821     	ldr	q1, [x1, x5]
     f5c: 4e61d400     	fadd.2d	v0, v0, v1
     f60: 3ca56820     	str	q0, [x1, x5]
     f64: 91000884     	add	x4, x4, #2
     f68: 17ffffcb     	b	0xe94 <_mech_compact_closed_v2+0xe94>
     f6c: d37df085     	lsl	x5, x4, #3
     f70: f940d3e6     	ldr	x6, [sp, #416]
     f74: 3ce568c0     	ldr	q0, [x6, x5]
     f78: 3ce56861     	ldr	q1, [x3, x5]
     f7c: 4e61d400     	fadd.2d	v0, v0, v1
     f80: 3ca56860     	str	q0, [x3, x5]
     f84: 91000884     	add	x4, x4, #2
     f88: 17ffffb8     	b	0xe68 <_mech_compact_closed_v2+0xe68>
     f8c: 910004e7     	add	x7, x7, #1
     f90: d2800a09     	mov	x9, #80
     f94: 9b097ce8     	mul	x8, x7, x9
     f98: 3ce86b60     	ldr	q0, [x27, x8]
     f9c: 9100436a     	add	x10, x27, #16
     fa0: 3ce86941     	ldr	q1, [x10, x8]
     fa4: 9100836a     	add	x10, x27, #32
     fa8: 3ce86943     	ldr	q3, [x10, x8]
     fac: 9100c36a     	add	x10, x27, #48
     fb0: 3ce86944     	ldr	q4, [x10, x8]
     fb4: 9101036a     	add	x10, x27, #64
     fb8: 3ce86945     	ldr	q5, [x10, x8]
     fbc: 9b0954eb     	madd	x11, x7, x9, x21
     fc0: aa0503e9     	mov	x9, x5
     fc4: aa0303ee     	mov	x14, x3
     fc8: aa1603ef     	mov	x15, x22
     fcc: 4ea21c51     	mov.16b	v17, v2
     fd0: 4ea21c52     	mov.16b	v18, v2
     fd4: 4ea21c53     	mov.16b	v19, v2
     fd8: 4ea21c54     	mov.16b	v20, v2
     fdc: 4ea21c55     	mov.16b	v21, v2
     fe0: 3dc001e6     	ldr	q6, [x15]
     fe4: 3dc001de     	ldr	q30, [x14]
     fe8: 3dc0017c     	ldr	q28, [x11]
     fec: 8b130d6a     	add	x10, x11, x19, lsl #3
     ff0: 3ce6697d     	ldr	q29, [x11, x6]
     ff4: 3dc0057a     	ldr	q26, [x11, #16]
     ff8: 9100416c     	add	x12, x11, #16
     ffc: 3ce6699b     	ldr	q27, [x12, x6]
    1000: 3dc00978     	ldr	q24, [x11, #32]
    1004: 9100816c     	add	x12, x11, #32
    1008: 3ce66999     	ldr	q25, [x12, x6]
    100c: 3dc00d76     	ldr	q22, [x11, #48]
    1010: 9100c16c     	add	x12, x11, #48
    1014: 3ce66997     	ldr	q23, [x12, x6]
    1018: 3dc01167     	ldr	q7, [x11, #64]
    101c: 9101016b     	add	x11, x11, #64
    1020: 3ce66970     	ldr	q16, [x11, x6]
    1024: 6e60df9f     	fmul.2d	v31, v28, v0
    1028: 6e60dfa8     	fmul.2d	v8, v29, v0
    102c: 4ec81be9     	uzp1.2d	v9, v31, v8
    1030: 4e69d7de     	fadd.2d	v30, v30, v9
    1034: 4ec85bff     	uzp2.2d	v31, v31, v8
    1038: 4e7fd7de     	fadd.2d	v30, v30, v31
    103c: 6e61df5f     	fmul.2d	v31, v26, v1
    1040: 6e61df68     	fmul.2d	v8, v27, v1
    1044: 4ec81be9     	uzp1.2d	v9, v31, v8
    1048: 4e69d7de     	fadd.2d	v30, v30, v9
    104c: 4ec85bff     	uzp2.2d	v31, v31, v8
    1050: 4e7fd7de     	fadd.2d	v30, v30, v31
    1054: 6e63df1f     	fmul.2d	v31, v24, v3
    1058: 6e63df28     	fmul.2d	v8, v25, v3
    105c: 4ec81be9     	uzp1.2d	v9, v31, v8
    1060: 4e69d7de     	fadd.2d	v30, v30, v9
    1064: 4ec85bff     	uzp2.2d	v31, v31, v8
    1068: 4e7fd7de     	fadd.2d	v30, v30, v31
    106c: 6e64dedf     	fmul.2d	v31, v22, v4
    1070: 6e64dee8     	fmul.2d	v8, v23, v4
    1074: 4ec81be9     	uzp1.2d	v9, v31, v8
    1078: 4e69d7de     	fadd.2d	v30, v30, v9
    107c: 4ec85bff     	uzp2.2d	v31, v31, v8
    1080: 4e7fd7de     	fadd.2d	v30, v30, v31
    1084: 6e65dcff     	fmul.2d	v31, v7, v5
    1088: 6e65de08     	fmul.2d	v8, v16, v5
    108c: 4ec81be9     	uzp1.2d	v9, v31, v8
    1090: 4e69d7de     	fadd.2d	v30, v30, v9
    1094: 4ec85bff     	uzp2.2d	v31, v31, v8
    1098: 4e7fd7de     	fadd.2d	v30, v30, v31
    109c: 3d8001de     	str	q30, [x14]
    10a0: d1000529     	sub	x9, x9, #1
    10a4: 8b130d4b     	add	x11, x10, x19, lsl #3
    10a8: 910041ce     	add	x14, x14, #16
    10ac: 910041ef     	add	x15, x15, #16
    10b0: 4fc6939c     	fmul.2d	v28, v28, v6[0]
    10b4: 4e7cd631     	fadd.2d	v17, v17, v28
    10b8: 4fc69bbc     	fmul.2d	v28, v29, v6[1]
    10bc: 4e7cd631     	fadd.2d	v17, v17, v28
    10c0: 4fc6935a     	fmul.2d	v26, v26, v6[0]
    10c4: 4e7ad652     	fadd.2d	v18, v18, v26
    10c8: 4fc69b7a     	fmul.2d	v26, v27, v6[1]
    10cc: 4e7ad652     	fadd.2d	v18, v18, v26
    10d0: 4fc69318     	fmul.2d	v24, v24, v6[0]
    10d4: 4e78d673     	fadd.2d	v19, v19, v24
    10d8: 4fc69b38     	fmul.2d	v24, v25, v6[1]
    10dc: 4e78d673     	fadd.2d	v19, v19, v24
    10e0: 4fc692d6     	fmul.2d	v22, v22, v6[0]
    10e4: 4e76d694     	fadd.2d	v20, v20, v22
    10e8: 4fc69af6     	fmul.2d	v22, v23, v6[1]
    10ec: 4e76d694     	fadd.2d	v20, v20, v22
    10f0: 4fc690e7     	fmul.2d	v7, v7, v6[0]
    10f4: 4e67d6a7     	fadd.2d	v7, v21, v7
    10f8: 4fc69a06     	fmul.2d	v6, v16, v6[1]
    10fc: 4e66d4f5     	fadd.2d	v21, v7, v6
    1100: b5fff709     	cbnz	x9, 0xfe0 <_mech_compact_closed_v2+0xfe0>
    1104: 3ca86831     	str	q17, [x1, x8]
    1108: 91004029     	add	x9, x1, #16
    110c: 3ca86932     	str	q18, [x9, x8]
    1110: 91008029     	add	x9, x1, #32
    1114: 3ca86933     	str	q19, [x9, x8]
    1118: 9100c029     	add	x9, x1, #48
    111c: 3ca86934     	str	q20, [x9, x8]
    1120: 91010029     	add	x9, x1, #64
    1124: 3ca86935     	str	q21, [x9, x8]
    1128: 17ffff4c     	b	0xe58 <_mech_compact_closed_v2+0xe58>
    112c: b4000061     	cbz	x1, 0x1138 <_mech_compact_closed_v2+0x1138>
    1130: f940d7e1     	ldr	x1, [sp, #424]
    1134: 14000003     	b	0x1140 <_mech_compact_closed_v2+0x1140>
    1138: f940bfe1     	ldr	x1, [sp, #376]
    113c: 14000006     	b	0x1154 <_mech_compact_closed_v2+0x1154>
    1140: f940d7e1     	ldr	x1, [sp, #424]
    1144: f9400027     	ldr	x7, [x1]
    1148: 910004e7     	add	x7, x7, #1
    114c: f9000027     	str	x7, [x1]
    1150: f940bfe1     	ldr	x1, [sp, #376]
    1154: b5000061     	cbnz	x1, 0x1160 <_mech_compact_closed_v2+0x1160>
    1158: f940bbe1     	ldr	x1, [sp, #368]
    115c: 14000006     	b	0x1174 <_mech_compact_closed_v2+0x1174>
    1160: f940bfe1     	ldr	x1, [sp, #376]
    1164: f940002b     	ldr	x11, [x1]
    1168: 9100056b     	add	x11, x11, #1
    116c: f900002b     	str	x11, [x1]
    1170: f940bbe1     	ldr	x1, [sp, #368]
    1174: b5000061     	cbnz	x1, 0x1180 <_mech_compact_closed_v2+0x1180>
    1178: f940a3e1     	ldr	x1, [sp, #320]
    117c: 14000006     	b	0x1194 <_mech_compact_closed_v2+0x1194>
    1180: f940bbe1     	ldr	x1, [sp, #368]
    1184: f940002f     	ldr	x15, [x1]
    1188: 910005ef     	add	x15, x15, #1
    118c: f900002f     	str	x15, [x1]
    1190: f940a3e1     	ldr	x1, [sp, #320]
    1194: b5000061     	cbnz	x1, 0x11a0 <_mech_compact_closed_v2+0x11a0>
    1198: f94093e1     	ldr	x1, [sp, #288]
    119c: 14000006     	b	0x11b4 <_mech_compact_closed_v2+0x11b4>
    11a0: f940a3e1     	ldr	x1, [sp, #320]
    11a4: f9400020     	ldr	x0, [x1]
    11a8: 91000400     	add	x0, x0, #1
    11ac: f9000020     	str	x0, [x1]
    11b0: f94093e1     	ldr	x1, [sp, #288]
    11b4: b40000a1     	cbz	x1, 0x11c8 <_mech_compact_closed_v2+0x11c8>
    11b8: f94093e1     	ldr	x1, [sp, #288]
    11bc: f9400020     	ldr	x0, [x1]
    11c0: 91000400     	add	x0, x0, #1
    11c4: f9000020     	str	x0, [x1]
    11c8: 9b137e81     	mul	x1, x20, x19
    11cc: 9bd37e80     	umulh	x0, x20, x19
    11d0: f100001f     	cmp	x0, #0
    11d4: 9a9f07e2     	cset	x2, ne
    11d8: 52800000     	mov	w0, #0
    11dc: f80703e0     	stur	x0, [sp, #112]
    11e0: 52928060     	mov	w0, #37891
    11e4: 72a00020     	movk	w0, #1, lsl #16
    11e8: 53001c42     	uxtb	w2, w2
    11ec: 7100005f     	cmp	w2, #0
    11f0: 5400e921     	b.ne	0x2f14 <_mech_compact_closed_v2+0x2f14>
    11f4: f940dbe0     	ldr	x0, [sp, #432]
    11f8: eb00003f     	cmp	x1, x0
    11fc: 9a9f17e0     	cset	x0, eq
    1200: f940dbe1     	ldr	x1, [sp, #432]
    1204: eb1a003f     	cmp	x1, x26
    1208: 9a9f87e1     	cset	x1, ls
    120c: 0a010000     	and	w0, w0, w1
    1210: f9008fe1     	str	x1, [sp, #280]
    1214: 92fe0001     	mov	x1, #1152921504606846975
    1218: 92fe0002     	mov	x2, #1152921504606846975
    121c: f940dbe3     	ldr	x3, [sp, #432]
    1220: eb02007f     	cmp	x3, x2
    1224: 9a9f87e3     	cset	x3, ls
    1228: 0a030002     	and	w2, w0, w3
    122c: f90087e3     	str	x3, [sp, #264]
    1230: 52928060     	mov	w0, #37891
    1234: 72a00020     	movk	w0, #1, lsl #16
    1238: 53001c42     	uxtb	w2, w2
    123c: b400e6c2     	cbz	x2, 0x2f14 <_mech_compact_closed_v2+0x2f14>
    1240: d2800060     	mov	x0, #3
    1244: f90083e0     	str	x0, [sp, #256]
    1248: f940dbe0     	ldr	x0, [sp, #432]
    124c: d37df000     	lsl	x0, x0, #3
    1250: ab0002a2     	adds	x2, x21, x0
    1254: f80f83e0     	stur	x0, [sp, #248]
    1258: 9a9f37e0     	cset	x0, hs
    125c: d2800002     	mov	x2, #0
    1260: f80f03e2     	stur	x2, [sp, #240]
    1264: f940dbe2     	ldr	x2, [sp, #432]
    1268: f100005f     	cmp	x2, #0
    126c: 9a9f17e2     	cset	x2, eq
    1270: f10002bf     	cmp	x21, #0
    1274: 9a9f07e3     	cset	x3, ne
    1278: 2a030042     	orr	w2, w2, w3
    127c: 92400aa3     	and	x3, x21, #0x7
    1280: f100007f     	cmp	x3, #0
    1284: 9a9f17e3     	cset	x3, eq
    1288: 0a030042     	and	w2, w2, w3
    128c: 53001c00     	uxtb	w0, w0
    1290: 7100001f     	cmp	w0, #0
    1294: 9a9f17e0     	cset	x0, eq
    1298: 0a000043     	and	w3, w2, w0
    129c: f80e83e2     	stur	x2, [sp, #232]
    12a0: 52928060     	mov	w0, #37891
    12a4: 72a00020     	movk	w0, #1, lsl #16
    12a8: 53001c62     	uxtb	w2, w3
    12ac: b400e342     	cbz	x2, 0x2f14 <_mech_compact_closed_v2+0x2f14>
    12b0: 9b1c7f02     	mul	x2, x24, x28
    12b4: 9bdc7f00     	umulh	x0, x24, x28
    12b8: f100001f     	cmp	x0, #0
    12bc: 9a9f07e3     	cset	x3, ne
    12c0: 52928060     	mov	w0, #37891
    12c4: 72a00020     	movk	w0, #1, lsl #16
    12c8: 53001c63     	uxtb	w3, w3
    12cc: 7100007f     	cmp	w3, #0
    12d0: 5400e221     	b.ne	0x2f14 <_mech_compact_closed_v2+0x2f14>
    12d4: 52928060     	mov	w0, #37891
    12d8: 72a00020     	movk	w0, #1, lsl #16
    12dc: eb17005f     	cmp	x2, x23
    12e0: f84783eb     	ldur	x11, [sp, #120]
    12e4: fa4b02e2     	ccmp	x23, x11, #2, eq
    12e8: fa4192e2     	ccmp	x23, x1, #2, ls
    12ec: f9008be1     	str	x1, [sp, #272]
    12f0: 5400e128     	b.hi	0x2f14 <_mech_compact_closed_v2+0x2f14>
    12f4: d37df2e0     	lsl	x0, x23, #3
    12f8: ab000360     	adds	x0, x27, x0
    12fc: 9a9f37e0     	cset	x0, hs
    1300: f10002ff     	cmp	x23, #0
    1304: 9a9f17e1     	cset	x1, eq
    1308: f100037f     	cmp	x27, #0
    130c: 9a9f07e2     	cset	x2, ne
    1310: 2a020021     	orr	w1, w1, w2
    1314: 92400b62     	and	x2, x27, #0x7
    1318: f100005f     	cmp	x2, #0
    131c: 9a9f17e2     	cset	x2, eq
    1320: 0a020021     	and	w1, w1, w2
    1324: 53001c00     	uxtb	w0, w0
    1328: 7100001f     	cmp	w0, #0
    132c: 9a9f17e0     	cset	x0, eq
    1330: 0a000021     	and	w1, w1, w0
    1334: 52928060     	mov	w0, #37891
    1338: 72a00020     	movk	w0, #1, lsl #16
    133c: 53001c21     	uxtb	w1, w1
    1340: b400dea1     	cbz	x1, 0x2f14 <_mech_compact_closed_v2+0x2f14>
    1344: 52928060     	mov	w0, #37891
    1348: 72a00020     	movk	w0, #1, lsl #16
    134c: eb18027f     	cmp	x19, x24
    1350: 5400de21     	b.ne	0x2f14 <_mech_compact_closed_v2+0x2f14>
    1354: 9b1c7e9a     	mul	x26, x20, x28
    1358: 9bdc7e80     	umulh	x0, x20, x28
    135c: f100001f     	cmp	x0, #0
    1360: 9a9f07e1     	cset	x1, ne
    1364: 52928060     	mov	w0, #37891
    1368: 72a00020     	movk	w0, #1, lsl #16
    136c: 53001c21     	uxtb	w1, w1
    1370: 7100003f     	cmp	w1, #0
    1374: 5400dd01     	b.ne	0x2f14 <_mech_compact_closed_v2+0x2f14>
    1378: d2800101     	mov	x1, #8
    137c: f80e03e1     	stur	x1, [sp, #224]
    1380: 9100c3e5     	add	x5, sp, #48
    1384: f80d83e5     	stur	x5, [sp, #216]
    1388: 90000006     	adrp	x6, 0x1000 <_mech_compact_closed_v2+0x1388>
		0000000000001388:  ARM64_RELOC_GOT_LOAD_PAGE21	_mech_compact_allocate
    138c: f94000c6     	ldr	x6, [x6]
		000000000000138c:  ARM64_RELOC_GOT_LOAD_PAGEOFF12	_mech_compact_allocate
    1390: f84603e0     	ldur	x0, [sp, #96]
    1394: aa1a03e1     	mov	x1, x26
    1398: f84e03e2     	ldur	x2, [sp, #224]
    139c: f84e03e3     	ldur	x3, [sp, #224]
    13a0: f84f03e4     	ldur	x4, [sp, #240]
    13a4: d63f00c0     	blr	x6
    13a8: b500db60     	cbnz	x0, 0x2f14 <_mech_compact_closed_v2+0x2f14>
    13ac: f84303f8     	ldur	x24, [sp, #48]
    13b0: f84403e4     	ldur	x4, [sp, #64]
    13b4: aa0403f7     	mov	x23, x4
    13b8: f84583e1     	ldur	x1, [sp, #88]
    13bc: f100035f     	cmp	x26, #0
    13c0: 54000120     	b.eq	0x13e4 <_mech_compact_closed_v2+0x13e4>
    13c4: b400dbdc     	cbz	x28, 0x2f3c <_mech_compact_closed_v2+0x2f3c>
    13c8: 9adc0b48     	udiv	x8, x26, x28
    13cc: 0f000410     	movi.2s	v16, #0
    13d0: d37df389     	lsl	x9, x28, #3
    13d4: 4f00e411     	movi.16b	v17, #0
    13d8: f84f03e7     	ldur	x7, [sp, #240]
    13dc: eb0800ff     	cmp	x7, x8
    13e0: 5400b2e3     	b.lo	0x2a3c <_mech_compact_closed_v2+0x2a3c>
    13e4: b5000081     	cbnz	x1, 0x13f4 <_mech_compact_closed_v2+0x13f4>
    13e8: f80d03e1     	stur	x1, [sp, #208]
    13ec: f940bbe1     	ldr	x1, [sp, #368]
    13f0: 14000006     	b	0x1408 <_mech_compact_closed_v2+0x1408>
    13f4: f940002e     	ldr	x14, [x1]
    13f8: 910005ce     	add	x14, x14, #1
    13fc: f900002e     	str	x14, [x1]
    1400: f80d03e1     	stur	x1, [sp, #208]
    1404: f940bbe1     	ldr	x1, [sp, #368]
    1408: f940bbe1     	ldr	x1, [sp, #368]
    140c: b4000141     	cbz	x1, 0x1434 <_mech_compact_closed_v2+0x1434>
    1410: f9400020     	ldr	x0, [x1]
    1414: d1000400     	sub	x0, x0, #1
    1418: f9000020     	str	x0, [x1]
    141c: b50000c0     	cbnz	x0, 0x1434 <_mech_compact_closed_v2+0x1434>
    1420: 90000002     	adrp	x2, 0x1000 <_mech_compact_closed_v2+0x1420>
		0000000000001420:  ARM64_RELOC_GOT_LOAD_PAGE21	_mech_compact_free
    1424: f9400042     	ldr	x2, [x2]
		0000000000001424:  ARM64_RELOC_GOT_LOAD_PAGEOFF12	_mech_compact_free
    1428: f84603e0     	ldur	x0, [sp, #96]
    142c: d63f0040     	blr	x2
    1430: b500d720     	cbnz	x0, 0x2f14 <_mech_compact_closed_v2+0x2f14>
    1434: f940c7e2     	ldr	x2, [sp, #392]
    1438: f940c3e4     	ldr	x4, [sp, #384]
    143c: 9b047c41     	mul	x1, x2, x4
    1440: 9bc47c40     	umulh	x0, x2, x4
    1444: f100001f     	cmp	x0, #0
    1448: 9a9f07e2     	cset	x2, ne
    144c: 52928060     	mov	w0, #37891
    1450: 72a00020     	movk	w0, #1, lsl #16
    1454: 53001c42     	uxtb	w2, w2
    1458: 7100005f     	cmp	w2, #0
    145c: 5400cba1     	b.ne	0x2dd0 <_mech_compact_closed_v2+0x2dd0>
    1460: 52928060     	mov	w0, #37891
    1464: 72a00020     	movk	w0, #1, lsl #16
    1468: f940cfe6     	ldr	x6, [sp, #408]
    146c: eb06003f     	cmp	x1, x6
    1470: f940cbeb     	ldr	x11, [sp, #400]
    1474: fa4b00c2     	ccmp	x6, x11, #2, eq
    1478: f9408be1     	ldr	x1, [sp, #272]
    147c: fa4190c2     	ccmp	x6, x1, #2, ls
    1480: 5400cac8     	b.hi	0x2dd8 <_mech_compact_closed_v2+0x2dd8>
    1484: d37df0c0     	lsl	x0, x6, #3
    1488: f940d3e4     	ldr	x4, [sp, #416]
    148c: ab000080     	adds	x0, x4, x0
    1490: 9a9f37e0     	cset	x0, hs
    1494: f10000df     	cmp	x6, #0
    1498: 9a9f17e2     	cset	x2, eq
    149c: f100009f     	cmp	x4, #0
    14a0: 9a9f07e3     	cset	x3, ne
    14a4: 2a030042     	orr	w2, w2, w3
    14a8: 92400883     	and	x3, x4, #0x7
    14ac: f100007f     	cmp	x3, #0
    14b0: 9a9f17e3     	cset	x3, eq
    14b4: 0a030042     	and	w2, w2, w3
    14b8: 53001c00     	uxtb	w0, w0
    14bc: 7100001f     	cmp	w0, #0
    14c0: 9a9f17e0     	cset	x0, eq
    14c4: 0a000042     	and	w2, w2, w0
    14c8: 52928060     	mov	w0, #37891
    14cc: 72a00020     	movk	w0, #1, lsl #16
    14d0: 53001c42     	uxtb	w2, w2
    14d4: b400c862     	cbz	x2, 0x2de0 <_mech_compact_closed_v2+0x2de0>
    14d8: 9b1c7e82     	mul	x2, x20, x28
    14dc: 9bdc7e80     	umulh	x0, x20, x28
    14e0: f100001f     	cmp	x0, #0
    14e4: 9a9f07e3     	cset	x3, ne
    14e8: 52928060     	mov	w0, #37891
    14ec: 72a00020     	movk	w0, #1, lsl #16
    14f0: 53001c63     	uxtb	w3, w3
    14f4: 7100007f     	cmp	w3, #0
    14f8: 5400c781     	b.ne	0x2de8 <_mech_compact_closed_v2+0x2de8>
    14fc: 52928060     	mov	w0, #37891
    1500: 72a00020     	movk	w0, #1, lsl #16
    1504: eb1a005f     	cmp	x2, x26
    1508: aa1703ef     	mov	x15, x23
    150c: fa4f0342     	ccmp	x26, x15, #2, eq
    1510: fa419342     	ccmp	x26, x1, #2, ls
    1514: 5400c6e8     	b.hi	0x2df0 <_mech_compact_closed_v2+0x2df0>
    1518: d37df340     	lsl	x0, x26, #3
    151c: ab000300     	adds	x0, x24, x0
    1520: 9a9f37e0     	cset	x0, hs
    1524: f100035f     	cmp	x26, #0
    1528: 9a9f17e1     	cset	x1, eq
    152c: f100031f     	cmp	x24, #0
    1530: 9a9f07e2     	cset	x2, ne
    1534: 2a020021     	orr	w1, w1, w2
    1538: 92400b02     	and	x2, x24, #0x7
    153c: f100005f     	cmp	x2, #0
    1540: 9a9f17e2     	cset	x2, eq
    1544: 0a020021     	and	w1, w1, w2
    1548: 53001c00     	uxtb	w0, w0
    154c: 7100001f     	cmp	w0, #0
    1550: 9a9f17e0     	cset	x0, eq
    1554: 0a000021     	and	w1, w1, w0
    1558: 52928060     	mov	w0, #37891
    155c: 72a00020     	movk	w0, #1, lsl #16
    1560: 53001c21     	uxtb	w1, w1
    1564: b400c4a1     	cbz	x1, 0x2df8 <_mech_compact_closed_v2+0x2df8>
    1568: f940c7e2     	ldr	x2, [sp, #392]
    156c: eb14005f     	cmp	x2, x20
    1570: 9a9f17e0     	cset	x0, eq
    1574: d2800021     	mov	x1, #1
    1578: f80c83e1     	stur	x1, [sp, #200]
    157c: f100045f     	cmp	x2, #1
    1580: 9a9f17e2     	cset	x2, eq
    1584: f100069f     	cmp	x20, #1
    1588: 9a9f17e1     	cset	x1, eq
    158c: 2a010043     	orr	w3, w2, w1
    1590: f80783e1     	stur	x1, [sp, #120]
    1594: f80803e2     	stur	x2, [sp, #128]
    1598: 2a030001     	orr	w1, w0, w3
    159c: 52928060     	mov	w0, #37891
    15a0: 72a00020     	movk	w0, #1, lsl #16
    15a4: 53001c21     	uxtb	w1, w1
    15a8: b400c2c1     	cbz	x1, 0x2e00 <_mech_compact_closed_v2+0x2e00>
    15ac: f940c7e2     	ldr	x2, [sp, #392]
    15b0: f100045f     	cmp	x2, #1
    15b4: 9a820281     	csel	x1, x20, x2, eq
    15b8: 52928060     	mov	w0, #37891
    15bc: 72a00020     	movk	w0, #1, lsl #16
    15c0: b2407fe2     	mov	x2, #4294967295
    15c4: eb02003f     	cmp	x1, x2
    15c8: 5400c208     	b.hi	0x2e08 <_mech_compact_closed_v2+0x2e08>
    15cc: f940c3e4     	ldr	x4, [sp, #384]
    15d0: eb1c009f     	cmp	x4, x28
    15d4: 9a9f17e2     	cset	x2, eq
    15d8: f100049f     	cmp	x4, #1
    15dc: 9a9f17f7     	cset	x23, eq
    15e0: f100079f     	cmp	x28, #1
    15e4: 9a9f17fa     	cset	x26, eq
    15e8: 2a1a02e4     	orr	w4, w23, w26
    15ec: 2a040044     	orr	w4, w2, w4
    15f0: 52928060     	mov	w0, #37891
    15f4: 72a00020     	movk	w0, #1, lsl #16
    15f8: 53001c84     	uxtb	w4, w4
    15fc: b400c0a4     	cbz	x4, 0x2e10 <_mech_compact_closed_v2+0x2e10>
    1600: f940c3e4     	ldr	x4, [sp, #384]
    1604: f100049f     	cmp	x4, #1
    1608: 9a840387     	csel	x7, x28, x4, eq
    160c: 52928060     	mov	w0, #37891
    1610: 72a00020     	movk	w0, #1, lsl #16
    1614: b2407fe8     	mov	x8, #4294967295
    1618: eb0800ff     	cmp	x7, x8
    161c: 5400bfe8     	b.hi	0x2e18 <_mech_compact_closed_v2+0x2e18>
    1620: 9b077c3b     	mul	x27, x1, x7
    1624: 9bc77c2a     	umulh	x10, x1, x7
    1628: f80b83e7     	stur	x7, [sp, #184]
    162c: f80c03e1     	stur	x1, [sp, #192]
    1630: f100015f     	cmp	x10, #0
    1634: 9a9f07ed     	cset	x13, ne
    1638: 52928060     	mov	w0, #37891
    163c: 72a00020     	movk	w0, #1, lsl #16
    1640: 53001dab     	uxtb	w11, w13
    1644: 7100017f     	cmp	w11, #0
    1648: 5400bec1     	b.ne	0x2e20 <_mech_compact_closed_v2+0x2e20>
    164c: 9000000e     	adrp	x14, 0x1000 <_mech_compact_closed_v2+0x164c>
		000000000000164c:  ARM64_RELOC_GOT_LOAD_PAGE21	_mech_compact_allocate
    1650: f94001ce     	ldr	x14, [x14]
		0000000000001650:  ARM64_RELOC_GOT_LOAD_PAGEOFF12	_mech_compact_allocate
    1654: f84603e0     	ldur	x0, [sp, #96]
    1658: aa1b03e1     	mov	x1, x27
    165c: f84e03e2     	ldur	x2, [sp, #224]
    1660: f84e03e3     	ldur	x3, [sp, #224]
    1664: f84f03e4     	ldur	x4, [sp, #240]
    1668: f84d83e5     	ldur	x5, [sp, #216]
    166c: d63f01c0     	blr	x14
    1670: f80b03fb     	stur	x27, [sp, #176]
    1674: b500bda0     	cbnz	x0, 0x2e28 <_mech_compact_closed_v2+0x2e28>
    1678: f84303e7     	ldur	x7, [sp, #48]
    167c: f84403e0     	ldur	x0, [sp, #64]
    1680: f80a03e0     	stur	x0, [sp, #160]
    1684: f84583e0     	ldur	x0, [sp, #88]
    1688: f84803e2     	ldur	x2, [sp, #128]
    168c: 0a170041     	and	w1, w2, w23
    1690: 53001c21     	uxtb	w1, w1
    1694: b50000a1     	cbnz	x1, 0x16a8 <_mech_compact_closed_v2+0x16a8>
    1698: f84783e1     	ldur	x1, [sp, #120]
    169c: f84703e3     	ldur	x3, [sp, #112]
    16a0: f84f03e6     	ldur	x6, [sp, #240]
    16a4: 14000005     	b	0x16b8 <_mech_compact_closed_v2+0x16b8>
    16a8: f940d3e4     	ldr	x4, [sp, #416]
    16ac: f9400086     	ldr	x6, [x4]
    16b0: 52800023     	mov	w3, #1
    16b4: f84783e1     	ldur	x1, [sp, #120]
    16b8: 0a1a0021     	and	w1, w1, w26
    16bc: 53001c21     	uxtb	w1, w1
    16c0: b50000c1     	cbnz	x1, 0x16d8 <_mech_compact_closed_v2+0x16d8>
    16c4: f84c03e2     	ldur	x2, [sp, #192]
    16c8: f84f03e4     	ldur	x4, [sp, #240]
    16cc: f940c7e5     	ldr	x5, [sp, #392]
    16d0: f84703e9     	ldur	x9, [sp, #112]
    16d4: 14000005     	b	0x16e8 <_mech_compact_closed_v2+0x16e8>
    16d8: f9400304     	ldr	x4, [x24]
    16dc: 52800029     	mov	w9, #1
    16e0: f84c03e2     	ldur	x2, [sp, #192]
    16e4: f940c7e5     	ldr	x5, [sp, #392]
    16e8: f940c7e5     	ldr	x5, [sp, #392]
    16ec: eb0200bf     	cmp	x5, x2
    16f0: 9a9f17e1     	cset	x1, eq
    16f4: f940c3e5     	ldr	x5, [sp, #384]
    16f8: f84b83fb     	ldur	x27, [sp, #184]
    16fc: eb1b00bf     	cmp	x5, x27
    1700: 9a9f17e5     	cset	x5, eq
    1704: 0a050028     	and	w8, w1, w5
    1708: 0a170025     	and	w5, w1, w23
    170c: d2800041     	mov	x1, #2
    1710: 72001cbf     	tst	w5, #0xff
    1714: f94083e5     	ldr	x5, [sp, #256]
    1718: 9a85102a     	csel	x10, x1, x5, ne
    171c: 72001c7f     	tst	w3, #0xff
    1720: f84f03e3     	ldur	x3, [sp, #240]
    1724: 9a8a106a     	csel	x10, x3, x10, ne
    1728: 72001d1f     	tst	w8, #0xff
    172c: f84c83e3     	ldur	x3, [sp, #200]
    1730: 9a8a1077     	csel	x23, x3, x10, ne
    1734: f1000aff     	cmp	x23, #2
    1738: 9a9f17e8     	cset	x8, eq
    173c: f10002ff     	cmp	x23, #0
    1740: 9a9f17ea     	cset	x10, eq
    1744: 2a0a0108     	orr	w8, w8, w10
    1748: 53001d08     	uxtb	w8, w8
    174c: b5000f28     	cbnz	x8, 0x1930 <_mech_compact_closed_v2+0x1930>
    1750: eb02029f     	cmp	x20, x2
    1754: 9a9f17e8     	cset	x8, eq
    1758: eb1b039f     	cmp	x28, x27
    175c: 9a9f17e6     	cset	x6, eq
    1760: 0a060106     	and	w6, w8, w6
    1764: 0a1a0108     	and	w8, w8, w26
    1768: 72001d1f     	tst	w8, #0xff
    176c: 9a851028     	csel	x8, x1, x5, ne
    1770: 72001d3f     	tst	w9, #0xff
    1774: f84f03e9     	ldur	x9, [sp, #240]
    1778: 9a881128     	csel	x8, x9, x8, ne
    177c: 72001cdf     	tst	w6, #0xff
    1780: 9a881066     	csel	x6, x3, x8, ne
    1784: f10008df     	cmp	x6, #2
    1788: 9a9f17e8     	cset	x8, eq
    178c: f10000df     	cmp	x6, #0
    1790: 9a9f17e9     	cset	x9, eq
    1794: 2a090108     	orr	w8, w8, w9
    1798: 53001d08     	uxtb	w8, w8
    179c: b5000668     	cbnz	x8, 0x1868 <_mech_compact_closed_v2+0x1868>
    17a0: f84f03e4     	ldur	x4, [sp, #240]
    17a4: f84b03e8     	ldur	x8, [sp, #176]
    17a8: eb08009f     	cmp	x4, x8
    17ac: 54000103     	b.lo	0x17cc <_mech_compact_closed_v2+0x17cc>
    17b0: f80903e1     	stur	x1, [sp, #144]
    17b4: f80a83e7     	stur	x7, [sp, #168]
    17b8: f80b03e8     	stur	x8, [sp, #176]
    17bc: f80c03e2     	stur	x2, [sp, #192]
    17c0: f80c83e3     	stur	x3, [sp, #200]
    17c4: f90083e5     	str	x5, [sp, #256]
    17c8: 140000a4     	b	0x1a58 <_mech_compact_closed_v2+0x1a58>
    17cc: f84f03e9     	ldur	x9, [sp, #240]
    17d0: cb09036a     	sub	x10, x27, x9
    17d4: f100095f     	cmp	x10, #2
    17d8: 54000262     	b.hs	0x1824 <_mech_compact_closed_v2+0x1824>
    17dc: eb1b013f     	cmp	x9, x27
    17e0: 540001e2     	b.hs	0x181c <_mech_compact_closed_v2+0x181c>
    17e4: f10006ff     	cmp	x23, #1
    17e8: f84f03ea     	ldur	x10, [sp, #240]
    17ec: 9a8a008a     	csel	x10, x4, x10, eq
    17f0: f940d3eb     	ldr	x11, [sp, #416]
    17f4: 8b0a0d6a     	add	x10, x11, x10, lsl #3
    17f8: fc697940     	ldr	d0, [x10, x9, lsl #3]
    17fc: f10004df     	cmp	x6, #1
    1800: f84f03ea     	ldur	x10, [sp, #240]
    1804: 9a8a008a     	csel	x10, x4, x10, eq
    1808: 8b0a0f0a     	add	x10, x24, x10, lsl #3
    180c: fc697941     	ldr	d1, [x10, x9, lsl #3]
    1810: 1e612800     	fadd	d0, d0, d1
    1814: 8b040cea     	add	x10, x7, x4, lsl #3
    1818: fc297940     	str	d0, [x10, x9, lsl #3]
    181c: 8b1b0084     	add	x4, x4, x27
    1820: 17ffffe2     	b	0x17a8 <_mech_compact_closed_v2+0x17a8>
    1824: f10006ff     	cmp	x23, #1
    1828: f84f03ea     	ldur	x10, [sp, #240]
    182c: 9a8a008a     	csel	x10, x4, x10, eq
    1830: f940d3eb     	ldr	x11, [sp, #416]
    1834: 8b0a0d6b     	add	x11, x11, x10, lsl #3
    1838: d37df12a     	lsl	x10, x9, #3
    183c: 3cea6960     	ldr	q0, [x11, x10]
    1840: f10004df     	cmp	x6, #1
    1844: f84f03eb     	ldur	x11, [sp, #240]
    1848: 9a8b008b     	csel	x11, x4, x11, eq
    184c: 8b0b0f0b     	add	x11, x24, x11, lsl #3
    1850: 3cea6961     	ldr	q1, [x11, x10]
    1854: 4e61d400     	fadd.2d	v0, v0, v1
    1858: 8b040ceb     	add	x11, x7, x4, lsl #3
    185c: 3caa6960     	str	q0, [x11, x10]
    1860: 91000929     	add	x9, x9, #2
    1864: 17ffffdb     	b	0x17d0 <_mech_compact_closed_v2+0x17d0>
    1868: f84b03e8     	ldur	x8, [sp, #176]
    186c: f84f03e9     	ldur	x9, [sp, #240]
    1870: f84f03ea     	ldur	x10, [sp, #240]
    1874: eb08015f     	cmp	x10, x8
    1878: 54000103     	b.lo	0x1898 <_mech_compact_closed_v2+0x1898>
    187c: f80903e1     	stur	x1, [sp, #144]
    1880: f80a83e7     	stur	x7, [sp, #168]
    1884: f80b03e8     	stur	x8, [sp, #176]
    1888: f80c03e2     	stur	x2, [sp, #192]
    188c: f80c83e3     	stur	x3, [sp, #200]
    1890: f90083e5     	str	x5, [sp, #256]
    1894: 14000071     	b	0x1a58 <_mech_compact_closed_v2+0x1a58>
    1898: f10008df     	cmp	x6, #2
    189c: 54000060     	b.eq	0x18a8 <_mech_compact_closed_v2+0x18a8>
    18a0: aa0403ec     	mov	x12, x4
    18a4: 14000002     	b	0x18ac <_mech_compact_closed_v2+0x18ac>
    18a8: f8697b0c     	ldr	x12, [x24, x9, lsl #3]
    18ac: f84f03eb     	ldur	x11, [sp, #240]
    18b0: cb0b036d     	sub	x13, x27, x11
    18b4: f10009bf     	cmp	x13, #2
    18b8: 54000202     	b.hs	0x18f8 <_mech_compact_closed_v2+0x18f8>
    18bc: eb1b017f     	cmp	x11, x27
    18c0: 54000162     	b.hs	0x18ec <_mech_compact_closed_v2+0x18ec>
    18c4: f10006ff     	cmp	x23, #1
    18c8: f84f03ed     	ldur	x13, [sp, #240]
    18cc: 9a8d014d     	csel	x13, x10, x13, eq
    18d0: f940d3ee     	ldr	x14, [sp, #416]
    18d4: 8b0d0dcd     	add	x13, x14, x13, lsl #3
    18d8: fc6b79b0     	ldr	d16, [x13, x11, lsl #3]
    18dc: 9e670191     	fmov	d17, x12
    18e0: 1e712a10     	fadd	d16, d16, d17
    18e4: 8b0a0cec     	add	x12, x7, x10, lsl #3
    18e8: fc2b7990     	str	d16, [x12, x11, lsl #3]
    18ec: 8b1b014a     	add	x10, x10, x27
    18f0: 91000529     	add	x9, x9, #1
    18f4: 17ffffe0     	b	0x1874 <_mech_compact_closed_v2+0x1874>
    18f8: f10006ff     	cmp	x23, #1
    18fc: f84f03ed     	ldur	x13, [sp, #240]
    1900: 9a8d014d     	csel	x13, x10, x13, eq
    1904: f940d3ee     	ldr	x14, [sp, #416]
    1908: 8b0d0dce     	add	x14, x14, x13, lsl #3
    190c: d37df16d     	lsl	x13, x11, #3
    1910: 3ced69d0     	ldr	q16, [x14, x13]
    1914: 9e670191     	fmov	d17, x12
    1918: 4e080631     	dup.2d	v17, v17[0]
    191c: 4e71d610     	fadd.2d	v16, v16, v17
    1920: 8b0a0cee     	add	x14, x7, x10, lsl #3
    1924: 3cad69d0     	str	q16, [x14, x13]
    1928: 9100096b     	add	x11, x11, #2
    192c: 17ffffe1     	b	0x18b0 <_mech_compact_closed_v2+0x18b0>
    1930: f84b03e8     	ldur	x8, [sp, #176]
    1934: eb02029f     	cmp	x20, x2
    1938: f80c03e2     	stur	x2, [sp, #192]
    193c: 9a9f17ea     	cset	x10, eq
    1940: eb1b039f     	cmp	x28, x27
    1944: 9a9f17e2     	cset	x2, eq
    1948: 0a020142     	and	w2, w10, w2
    194c: 0a1a014a     	and	w10, w10, w26
    1950: 72001d5f     	tst	w10, #0xff
    1954: 9a85102a     	csel	x10, x1, x5, ne
    1958: f80903e1     	stur	x1, [sp, #144]
    195c: 72001d3f     	tst	w9, #0xff
    1960: f84f03e1     	ldur	x1, [sp, #240]
    1964: 9a8a1021     	csel	x1, x1, x10, ne
    1968: 72001c5f     	tst	w2, #0xff
    196c: 9a81107c     	csel	x28, x3, x1, ne
    1970: f1000b9f     	cmp	x28, #2
    1974: 9a9f17e1     	cset	x1, eq
    1978: f100039f     	cmp	x28, #0
    197c: 9a9f17e2     	cset	x2, eq
    1980: 2a020021     	orr	w1, w1, w2
    1984: 53001c21     	uxtb	w1, w1
    1988: b50005c1     	cbnz	x1, 0x1a40 <_mech_compact_closed_v2+0x1a40>
    198c: f84f03e1     	ldur	x1, [sp, #240]
    1990: f84f03e2     	ldur	x2, [sp, #240]
    1994: eb08005f     	cmp	x2, x8
    1998: 54000083     	b.lo	0x19a8 <_mech_compact_closed_v2+0x19a8>
    199c: f80a83e7     	stur	x7, [sp, #168]
    19a0: f80b03e8     	stur	x8, [sp, #176]
    19a4: 1400002d     	b	0x1a58 <_mech_compact_closed_v2+0x1a58>
    19a8: f1000aff     	cmp	x23, #2
    19ac: 54000060     	b.eq	0x19b8 <_mech_compact_closed_v2+0x19b8>
    19b0: aa0603e4     	mov	x4, x6
    19b4: 14000003     	b	0x19c0 <_mech_compact_closed_v2+0x19c0>
    19b8: f940d3e4     	ldr	x4, [sp, #416]
    19bc: f8617884     	ldr	x4, [x4, x1, lsl #3]
    19c0: f84f03e3     	ldur	x3, [sp, #240]
    19c4: cb030365     	sub	x5, x27, x3
    19c8: f10008bf     	cmp	x5, #2
    19cc: 540001e2     	b.hs	0x1a08 <_mech_compact_closed_v2+0x1a08>
    19d0: eb1b007f     	cmp	x3, x27
    19d4: 54000142     	b.hs	0x19fc <_mech_compact_closed_v2+0x19fc>
    19d8: f100079f     	cmp	x28, #1
    19dc: f84f03e9     	ldur	x9, [sp, #240]
    19e0: 9a890045     	csel	x5, x2, x9, eq
    19e4: 8b050f05     	add	x5, x24, x5, lsl #3
    19e8: fc6378a0     	ldr	d0, [x5, x3, lsl #3]
    19ec: 9e670081     	fmov	d1, x4
    19f0: 1e602820     	fadd	d0, d1, d0
    19f4: 8b020ce4     	add	x4, x7, x2, lsl #3
    19f8: fc237880     	str	d0, [x4, x3, lsl #3]
    19fc: 8b1b0042     	add	x2, x2, x27
    1a00: 91000421     	add	x1, x1, #1
    1a04: 17ffffe4     	b	0x1994 <_mech_compact_closed_v2+0x1994>
    1a08: f100079f     	cmp	x28, #1
    1a0c: f84f03e5     	ldur	x5, [sp, #240]
    1a10: 9a850045     	csel	x5, x2, x5, eq
    1a14: 8b050f09     	add	x9, x24, x5, lsl #3
    1a18: d37df065     	lsl	x5, x3, #3
    1a1c: 3ce56920     	ldr	q0, [x9, x5]
    1a20: 9e670081     	fmov	d1, x4
    1a24: 4e080421     	dup.2d	v1, v1[0]
    1a28: 4e60d420     	fadd.2d	v0, v1, v0
    1a2c: 8b020ce9     	add	x9, x7, x2, lsl #3
    1a30: f80a83e7     	stur	x7, [sp, #168]
    1a34: 3ca56920     	str	q0, [x9, x5]
    1a38: 91000863     	add	x3, x3, #2
    1a3c: 17ffffe2     	b	0x19c4 <_mech_compact_closed_v2+0x19c4>
    1a40: f80a83e7     	stur	x7, [sp, #168]
    1a44: f84f03eb     	ldur	x11, [sp, #240]
    1a48: f84f03ef     	ldur	x15, [sp, #240]
    1a4c: eb0801ff     	cmp	x15, x8
    1a50: f80b03e8     	stur	x8, [sp, #176]
    1a54: 54007883     	b.lo	0x2964 <_mech_compact_closed_v2+0x2964>
    1a58: b5000080     	cbnz	x0, 0x1a68 <_mech_compact_closed_v2+0x1a68>
    1a5c: f940bfe1     	ldr	x1, [sp, #376]
    1a60: f80983e0     	stur	x0, [sp, #152]
    1a64: 14000006     	b	0x1a7c <_mech_compact_closed_v2+0x1a7c>
    1a68: f9400001     	ldr	x1, [x0]
    1a6c: 91000421     	add	x1, x1, #1
    1a70: f9000001     	str	x1, [x0]
    1a74: f80983e0     	stur	x0, [sp, #152]
    1a78: f940bfe1     	ldr	x1, [sp, #376]
    1a7c: f940bfe1     	ldr	x1, [sp, #376]
    1a80: b5000061     	cbnz	x1, 0x1a8c <_mech_compact_closed_v2+0x1a8c>
    1a84: f84d03e1     	ldur	x1, [sp, #208]
    1a88: 1400000d     	b	0x1abc <_mech_compact_closed_v2+0x1abc>
    1a8c: f9400020     	ldr	x0, [x1]
    1a90: d1000400     	sub	x0, x0, #1
    1a94: f9000020     	str	x0, [x1]
    1a98: b4000060     	cbz	x0, 0x1aa4 <_mech_compact_closed_v2+0x1aa4>
    1a9c: f84d03e1     	ldur	x1, [sp, #208]
    1aa0: 14000007     	b	0x1abc <_mech_compact_closed_v2+0x1abc>
    1aa4: 90000002     	adrp	x2, 0x1000 <_mech_compact_closed_v2+0x1aa4>
		0000000000001aa4:  ARM64_RELOC_GOT_LOAD_PAGE21	_mech_compact_free
    1aa8: f9400042     	ldr	x2, [x2]
		0000000000001aa8:  ARM64_RELOC_GOT_LOAD_PAGEOFF12	_mech_compact_free
    1aac: f84603e0     	ldur	x0, [sp, #96]
    1ab0: d63f0040     	blr	x2
    1ab4: b5009be0     	cbnz	x0, 0x2e30 <_mech_compact_closed_v2+0x2e30>
    1ab8: f84d03e1     	ldur	x1, [sp, #208]
    1abc: b4000141     	cbz	x1, 0x1ae4 <_mech_compact_closed_v2+0x1ae4>
    1ac0: f9400020     	ldr	x0, [x1]
    1ac4: d1000400     	sub	x0, x0, #1
    1ac8: f9000020     	str	x0, [x1]
    1acc: b50000c0     	cbnz	x0, 0x1ae4 <_mech_compact_closed_v2+0x1ae4>
    1ad0: 90000002     	adrp	x2, 0x1000 <_mech_compact_closed_v2+0x1ad0>
		0000000000001ad0:  ARM64_RELOC_GOT_LOAD_PAGE21	_mech_compact_free
    1ad4: f9400042     	ldr	x2, [x2]
		0000000000001ad4:  ARM64_RELOC_GOT_LOAD_PAGEOFF12	_mech_compact_free
    1ad8: f84603e0     	ldur	x0, [sp, #96]
    1adc: d63f0040     	blr	x2
    1ae0: b5009ac0     	cbnz	x0, 0x2e38 <_mech_compact_closed_v2+0x2e38>
    1ae4: 9b137e84     	mul	x4, x20, x19
    1ae8: 9bd37e86     	umulh	x6, x20, x19
    1aec: f10000df     	cmp	x6, #0
    1af0: 9a9f07e9     	cset	x9, ne
    1af4: 52928060     	mov	w0, #37891
    1af8: 72a00020     	movk	w0, #1, lsl #16
    1afc: 53001d27     	uxtb	w7, w9
    1b00: 710000ff     	cmp	w7, #0
    1b04: 540099e1     	b.ne	0x2e40 <_mech_compact_closed_v2+0x2e40>
    1b08: f940dbe0     	ldr	x0, [sp, #432]
    1b0c: eb00009f     	cmp	x4, x0
    1b10: 9a9f17eb     	cset	x11, eq
    1b14: f9408fe0     	ldr	x0, [sp, #280]
    1b18: 0a00016b     	and	w11, w11, w0
    1b1c: f94087e0     	ldr	x0, [sp, #264]
    1b20: 0a00016b     	and	w11, w11, w0
    1b24: 52928060     	mov	w0, #37891
    1b28: 72a00020     	movk	w0, #1, lsl #16
    1b2c: 53001d6b     	uxtb	w11, w11
    1b30: b400988b     	cbz	x11, 0x2e40 <_mech_compact_closed_v2+0x2e40>
    1b34: f84f83e0     	ldur	x0, [sp, #248]
    1b38: ab0002ac     	adds	x12, x21, x0
    1b3c: 9a9f37ee     	cset	x14, hs
    1b40: 53001dcc     	uxtb	w12, w14
    1b44: 7100019f     	cmp	w12, #0
    1b48: 9a9f17ef     	cset	x15, eq
    1b4c: f84e83e0     	ldur	x0, [sp, #232]
    1b50: 0a0f000e     	and	w14, w0, w15
    1b54: 52928060     	mov	w0, #37891
    1b58: 72a00020     	movk	w0, #1, lsl #16
    1b5c: 53001dce     	uxtb	w14, w14
    1b60: b400970e     	cbz	x14, 0x2e40 <_mech_compact_closed_v2+0x2e40>
    1b64: f940d7e1     	ldr	x1, [sp, #424]
    1b68: b40001a1     	cbz	x1, 0x1b9c <_mech_compact_closed_v2+0x1b9c>
    1b6c: f9400020     	ldr	x0, [x1]
    1b70: 91000401     	add	x1, x0, #1
    1b74: f940d7e2     	ldr	x2, [sp, #424]
    1b78: f9000041     	str	x1, [x2]
    1b7c: f940d7e1     	ldr	x1, [sp, #424]
    1b80: f9000020     	str	x0, [x1]
    1b84: b50000c0     	cbnz	x0, 0x1b9c <_mech_compact_closed_v2+0x1b9c>
    1b88: 90000002     	adrp	x2, 0x1000 <_mech_compact_closed_v2+0x1b88>
		0000000000001b88:  ARM64_RELOC_GOT_LOAD_PAGE21	_mech_compact_free
    1b8c: f9400042     	ldr	x2, [x2]
		0000000000001b8c:  ARM64_RELOC_GOT_LOAD_PAGEOFF12	_mech_compact_free
    1b90: f84603e0     	ldur	x0, [sp, #96]
    1b94: d63f0040     	blr	x2
    1b98: b5009540     	cbnz	x0, 0x2e40 <_mech_compact_closed_v2+0x2e40>
    1b9c: 9b147e61     	mul	x1, x19, x20
    1ba0: 9bd47e60     	umulh	x0, x19, x20
    1ba4: f100001f     	cmp	x0, #0
    1ba8: 9a9f07e2     	cset	x2, ne
    1bac: 52928060     	mov	w0, #37891
    1bb0: 72a00020     	movk	w0, #1, lsl #16
    1bb4: 53001c42     	uxtb	w2, w2
    1bb8: 7100005f     	cmp	w2, #0
    1bbc: 54009841     	b.ne	0x2ec4 <_mech_compact_closed_v2+0x2ec4>
    1bc0: f940dbe0     	ldr	x0, [sp, #432]
    1bc4: eb00003f     	cmp	x1, x0
    1bc8: 9a9f17e0     	cset	x0, eq
    1bcc: f9408ffa     	ldr	x26, [sp, #280]
    1bd0: 0a1a0000     	and	w0, w0, w26
    1bd4: f94087e1     	ldr	x1, [sp, #264]
    1bd8: 0a010001     	and	w1, w0, w1
    1bdc: 52928060     	mov	w0, #37891
    1be0: 72a00020     	movk	w0, #1, lsl #16
    1be4: 53001c21     	uxtb	w1, w1
    1be8: b40096e1     	cbz	x1, 0x2ec4 <_mech_compact_closed_v2+0x2ec4>
    1bec: f84f83e0     	ldur	x0, [sp, #248]
    1bf0: ab0002a0     	adds	x0, x21, x0
    1bf4: 9a9f37e0     	cset	x0, hs
    1bf8: 53001c00     	uxtb	w0, w0
    1bfc: 7100001f     	cmp	w0, #0
    1c00: 9a9f17e0     	cset	x0, eq
    1c04: f84e83e1     	ldur	x1, [sp, #232]
    1c08: 0a000021     	and	w1, w1, w0
    1c0c: 52928060     	mov	w0, #37891
    1c10: 72a00020     	movk	w0, #1, lsl #16
    1c14: 53001c21     	uxtb	w1, w1
    1c18: b4009561     	cbz	x1, 0x2ec4 <_mech_compact_closed_v2+0x2ec4>
    1c1c: f94097e5     	ldr	x5, [sp, #296]
    1c20: 9b197ca1     	mul	x1, x5, x25
    1c24: 9bd97ca0     	umulh	x0, x5, x25
    1c28: f100001f     	cmp	x0, #0
    1c2c: 9a9f07e2     	cset	x2, ne
    1c30: 52928060     	mov	w0, #37891
    1c34: 72a00020     	movk	w0, #1, lsl #16
    1c38: 53001c42     	uxtb	w2, w2
    1c3c: 7100005f     	cmp	w2, #0
    1c40: 54009421     	b.ne	0x2ec4 <_mech_compact_closed_v2+0x2ec4>
    1c44: 52928060     	mov	w0, #37891
    1c48: 72a00020     	movk	w0, #1, lsl #16
    1c4c: f9409fea     	ldr	x10, [sp, #312]
    1c50: eb0a003f     	cmp	x1, x10
    1c54: f9409be1     	ldr	x1, [sp, #304]
    1c58: fa410142     	ccmp	x10, x1, #2, eq
    1c5c: f9408be1     	ldr	x1, [sp, #272]
    1c60: fa419142     	ccmp	x10, x1, #2, ls
    1c64: 54009308     	b.hi	0x2ec4 <_mech_compact_closed_v2+0x2ec4>
    1c68: d37df140     	lsl	x0, x10, #3
    1c6c: ab0002c0     	adds	x0, x22, x0
    1c70: 9a9f37e0     	cset	x0, hs
    1c74: f100015f     	cmp	x10, #0
    1c78: 9a9f17e1     	cset	x1, eq
    1c7c: f10002df     	cmp	x22, #0
    1c80: 9a9f07e2     	cset	x2, ne
    1c84: 2a020021     	orr	w1, w1, w2
    1c88: 92400ac2     	and	x2, x22, #0x7
    1c8c: f100005f     	cmp	x2, #0
    1c90: 9a9f17e2     	cset	x2, eq
    1c94: 0a020021     	and	w1, w1, w2
    1c98: 53001c00     	uxtb	w0, w0
    1c9c: 7100001f     	cmp	w0, #0
    1ca0: 9a9f17e0     	cset	x0, eq
    1ca4: 0a000021     	and	w1, w1, w0
    1ca8: 52928060     	mov	w0, #37891
    1cac: 72a00020     	movk	w0, #1, lsl #16
    1cb0: 53001c21     	uxtb	w1, w1
    1cb4: b4009081     	cbz	x1, 0x2ec4 <_mech_compact_closed_v2+0x2ec4>
    1cb8: 52928060     	mov	w0, #37891
    1cbc: 72a00020     	movk	w0, #1, lsl #16
    1cc0: eb05029f     	cmp	x20, x5
    1cc4: 54009001     	b.ne	0x2ec4 <_mech_compact_closed_v2+0x2ec4>
    1cc8: 9b197e78     	mul	x24, x19, x25
    1ccc: 9bd97e60     	umulh	x0, x19, x25
    1cd0: f100001f     	cmp	x0, #0
    1cd4: 9a9f07e1     	cset	x1, ne
    1cd8: 52928060     	mov	w0, #37891
    1cdc: 72a00020     	movk	w0, #1, lsl #16
    1ce0: 53001c21     	uxtb	w1, w1
    1ce4: 7100003f     	cmp	w1, #0
    1ce8: 54008ee1     	b.ne	0x2ec4 <_mech_compact_closed_v2+0x2ec4>
    1cec: 90000006     	adrp	x6, 0x1000 <_mech_compact_closed_v2+0x1cec>
		0000000000001cec:  ARM64_RELOC_GOT_LOAD_PAGE21	_mech_compact_allocate
    1cf0: f94000c6     	ldr	x6, [x6]
		0000000000001cf0:  ARM64_RELOC_GOT_LOAD_PAGEOFF12	_mech_compact_allocate
    1cf4: f84603e0     	ldur	x0, [sp, #96]
    1cf8: aa1803e1     	mov	x1, x24
    1cfc: f84e03e2     	ldur	x2, [sp, #224]
    1d00: f84e03e3     	ldur	x3, [sp, #224]
    1d04: f84f03e4     	ldur	x4, [sp, #240]
    1d08: f84d83e5     	ldur	x5, [sp, #216]
    1d0c: d63f00c0     	blr	x6
    1d10: b5008da0     	cbnz	x0, 0x2ec4 <_mech_compact_closed_v2+0x2ec4>
    1d14: f84303f7     	ldur	x23, [sp, #48]
    1d18: f84403fc     	ldur	x28, [sp, #64]
    1d1c: f84583e1     	ldur	x1, [sp, #88]
    1d20: f100031f     	cmp	x24, #0
    1d24: 54000140     	b.eq	0x1d4c <_mech_compact_closed_v2+0x1d4c>
    1d28: b40090d9     	cbz	x25, 0x2f40 <_mech_compact_closed_v2+0x2f40>
    1d2c: 9ad90b04     	udiv	x4, x24, x25
    1d30: 0f000404     	movi.2s	v4, #0
    1d34: d37df325     	lsl	x5, x25, #3
    1d38: d37df08a     	lsl	x10, x4, #3
    1d3c: 4f00e405     	movi.16b	v5, #0
    1d40: f84f03eb     	ldur	x11, [sp, #240]
    1d44: eb04017f     	cmp	x11, x4
    1d48: 54004563     	b.lo	0x25f4 <_mech_compact_closed_v2+0x25f4>
    1d4c: b5000081     	cbnz	x1, 0x1d5c <_mech_compact_closed_v2+0x1d5c>
    1d50: f80883e1     	stur	x1, [sp, #136]
    1d54: f94093e1     	ldr	x1, [sp, #288]
    1d58: 14000006     	b	0x1d70 <_mech_compact_closed_v2+0x1d70>
    1d5c: f940002a     	ldr	x10, [x1]
    1d60: 9100054a     	add	x10, x10, #1
    1d64: f900002a     	str	x10, [x1]
    1d68: f80883e1     	stur	x1, [sp, #136]
    1d6c: f94093e1     	ldr	x1, [sp, #288]
    1d70: f94093e1     	ldr	x1, [sp, #288]
    1d74: b5000061     	cbnz	x1, 0x1d80 <_mech_compact_closed_v2+0x1d80>
    1d78: f940d7e1     	ldr	x1, [sp, #424]
    1d7c: 1400000d     	b	0x1db0 <_mech_compact_closed_v2+0x1db0>
    1d80: f940002e     	ldr	x14, [x1]
    1d84: d10005ce     	sub	x14, x14, #1
    1d88: f900002e     	str	x14, [x1]
    1d8c: b400006e     	cbz	x14, 0x1d98 <_mech_compact_closed_v2+0x1d98>
    1d90: f940d7e1     	ldr	x1, [sp, #424]
    1d94: 14000007     	b	0x1db0 <_mech_compact_closed_v2+0x1db0>
    1d98: 90000002     	adrp	x2, 0x1000 <_mech_compact_closed_v2+0x1d98>
		0000000000001d98:  ARM64_RELOC_GOT_LOAD_PAGE21	_mech_compact_free
    1d9c: f9400042     	ldr	x2, [x2]
		0000000000001d9c:  ARM64_RELOC_GOT_LOAD_PAGEOFF12	_mech_compact_free
    1da0: f84603e0     	ldur	x0, [sp, #96]
    1da4: d63f0040     	blr	x2
    1da8: b50088e0     	cbnz	x0, 0x2ec4 <_mech_compact_closed_v2+0x2ec4>
    1dac: f940d7e1     	ldr	x1, [sp, #424]
    1db0: f940d7e1     	ldr	x1, [sp, #424]
    1db4: b4000141     	cbz	x1, 0x1ddc <_mech_compact_closed_v2+0x1ddc>
    1db8: f9400020     	ldr	x0, [x1]
    1dbc: d1000400     	sub	x0, x0, #1
    1dc0: f9000020     	str	x0, [x1]
    1dc4: b50000c0     	cbnz	x0, 0x1ddc <_mech_compact_closed_v2+0x1ddc>
    1dc8: 90000002     	adrp	x2, 0x1000 <_mech_compact_closed_v2+0x1dc8>
		0000000000001dc8:  ARM64_RELOC_GOT_LOAD_PAGE21	_mech_compact_free
    1dcc: f9400042     	ldr	x2, [x2]
		0000000000001dcc:  ARM64_RELOC_GOT_LOAD_PAGEOFF12	_mech_compact_free
    1dd0: f84603e0     	ldur	x0, [sp, #96]
    1dd4: d63f0040     	blr	x2
    1dd8: b5008760     	cbnz	x0, 0x2ec4 <_mech_compact_closed_v2+0x2ec4>
    1ddc: f940abe0     	ldr	x0, [sp, #336]
    1de0: f940a7e1     	ldr	x1, [sp, #328]
    1de4: 9b017c01     	mul	x1, x0, x1
    1de8: f940a7e3     	ldr	x3, [sp, #328]
    1dec: 9bc37c00     	umulh	x0, x0, x3
    1df0: f100001f     	cmp	x0, #0
    1df4: 9a9f07e2     	cset	x2, ne
    1df8: 52928060     	mov	w0, #37891
    1dfc: 72a00020     	movk	w0, #1, lsl #16
    1e00: 53001c42     	uxtb	w2, w2
    1e04: 7100005f     	cmp	w2, #0
    1e08: 540084a1     	b.ne	0x2e9c <_mech_compact_closed_v2+0x2e9c>
    1e0c: 52928060     	mov	w0, #37891
    1e10: 72a00020     	movk	w0, #1, lsl #16
    1e14: f940b3e3     	ldr	x3, [sp, #352]
    1e18: eb03003f     	cmp	x1, x3
    1e1c: f940afe1     	ldr	x1, [sp, #344]
    1e20: fa410062     	ccmp	x3, x1, #2, eq
    1e24: f9408be1     	ldr	x1, [sp, #272]
    1e28: fa419062     	ccmp	x3, x1, #2, ls
    1e2c: 54008388     	b.hi	0x2e9c <_mech_compact_closed_v2+0x2e9c>
    1e30: d37df060     	lsl	x0, x3, #3
    1e34: f940b7e4     	ldr	x4, [sp, #360]
    1e38: ab000080     	adds	x0, x4, x0
    1e3c: 9a9f37e0     	cset	x0, hs
    1e40: f100007f     	cmp	x3, #0
    1e44: 9a9f17e1     	cset	x1, eq
    1e48: f100009f     	cmp	x4, #0
    1e4c: 9a9f07e2     	cset	x2, ne
    1e50: 2a020021     	orr	w1, w1, w2
    1e54: 92400882     	and	x2, x4, #0x7
    1e58: f100005f     	cmp	x2, #0
    1e5c: 9a9f17e2     	cset	x2, eq
    1e60: 0a020021     	and	w1, w1, w2
    1e64: 53001c00     	uxtb	w0, w0
    1e68: 7100001f     	cmp	w0, #0
    1e6c: 9a9f17e0     	cset	x0, eq
    1e70: 0a000021     	and	w1, w1, w0
    1e74: 52928060     	mov	w0, #37891
    1e78: 72a00020     	movk	w0, #1, lsl #16
    1e7c: 53001c21     	uxtb	w1, w1
    1e80: b40080e1     	cbz	x1, 0x2e9c <_mech_compact_closed_v2+0x2e9c>
    1e84: 9b197e61     	mul	x1, x19, x25
    1e88: 9bd97e60     	umulh	x0, x19, x25
    1e8c: f100001f     	cmp	x0, #0
    1e90: 9a9f07e2     	cset	x2, ne
    1e94: 52928060     	mov	w0, #37891
    1e98: 72a00020     	movk	w0, #1, lsl #16
    1e9c: 53001c42     	uxtb	w2, w2
    1ea0: 7100005f     	cmp	w2, #0
    1ea4: 54007fc1     	b.ne	0x2e9c <_mech_compact_closed_v2+0x2e9c>
    1ea8: 52928060     	mov	w0, #37891
    1eac: 72a00020     	movk	w0, #1, lsl #16
    1eb0: eb18003f     	cmp	x1, x24
    1eb4: fa5c0302     	ccmp	x24, x28, #2, eq
    1eb8: f9408be6     	ldr	x6, [sp, #272]
    1ebc: fa469302     	ccmp	x24, x6, #2, ls
    1ec0: 54007ee8     	b.hi	0x2e9c <_mech_compact_closed_v2+0x2e9c>
    1ec4: d37df300     	lsl	x0, x24, #3
    1ec8: ab0002e0     	adds	x0, x23, x0
    1ecc: 9a9f37e0     	cset	x0, hs
    1ed0: f100031f     	cmp	x24, #0
    1ed4: 9a9f17e1     	cset	x1, eq
    1ed8: f10002ff     	cmp	x23, #0
    1edc: 9a9f07e2     	cset	x2, ne
    1ee0: 2a020021     	orr	w1, w1, w2
    1ee4: 92400ae2     	and	x2, x23, #0x7
    1ee8: f100005f     	cmp	x2, #0
    1eec: 9a9f17e2     	cset	x2, eq
    1ef0: 0a020021     	and	w1, w1, w2
    1ef4: 53001c00     	uxtb	w0, w0
    1ef8: 7100001f     	cmp	w0, #0
    1efc: 9a9f17e0     	cset	x0, eq
    1f00: 0a000021     	and	w1, w1, w0
    1f04: 52928060     	mov	w0, #37891
    1f08: 72a00020     	movk	w0, #1, lsl #16
    1f0c: 53001c21     	uxtb	w1, w1
    1f10: b4007c61     	cbz	x1, 0x2e9c <_mech_compact_closed_v2+0x2e9c>
    1f14: f940abe0     	ldr	x0, [sp, #336]
    1f18: eb13001f     	cmp	x0, x19
    1f1c: 9a9f17e0     	cset	x0, eq
    1f20: f940abe1     	ldr	x1, [sp, #336]
    1f24: f100043f     	cmp	x1, #1
    1f28: 9a9f17f6     	cset	x22, eq
    1f2c: f100067f     	cmp	x19, #1
    1f30: 9a9f17f4     	cset	x20, eq
    1f34: 2a1402c1     	orr	w1, w22, w20
    1f38: 2a010001     	orr	w1, w0, w1
    1f3c: 52928060     	mov	w0, #37891
    1f40: 72a00020     	movk	w0, #1, lsl #16
    1f44: 53001c21     	uxtb	w1, w1
    1f48: b4007aa1     	cbz	x1, 0x2e9c <_mech_compact_closed_v2+0x2e9c>
    1f4c: f940abe0     	ldr	x0, [sp, #336]
    1f50: f100041f     	cmp	x0, #1
    1f54: 9a800262     	csel	x2, x19, x0, eq
    1f58: 52928060     	mov	w0, #37891
    1f5c: 72a00020     	movk	w0, #1, lsl #16
    1f60: b2407fe3     	mov	x3, #4294967295
    1f64: eb03005f     	cmp	x2, x3
    1f68: 540079a8     	b.hi	0x2e9c <_mech_compact_closed_v2+0x2e9c>
    1f6c: f940a7e0     	ldr	x0, [sp, #328]
    1f70: eb19001f     	cmp	x0, x25
    1f74: 9a9f17e6     	cset	x6, eq
    1f78: f100041f     	cmp	x0, #1
    1f7c: 9a9f17f8     	cset	x24, eq
    1f80: f100073f     	cmp	x25, #1
    1f84: 9a9f17fa     	cset	x26, eq
    1f88: 2a1a0308     	orr	w8, w24, w26
    1f8c: 2a0800c8     	orr	w8, w6, w8
    1f90: 52928060     	mov	w0, #37891
    1f94: 72a00020     	movk	w0, #1, lsl #16
    1f98: 53001d08     	uxtb	w8, w8
    1f9c: b4007808     	cbz	x8, 0x2e9c <_mech_compact_closed_v2+0x2e9c>
    1fa0: f940a7e0     	ldr	x0, [sp, #328]
    1fa4: f100041f     	cmp	x0, #1
    1fa8: 9a800335     	csel	x21, x25, x0, eq
    1fac: 52928060     	mov	w0, #37891
    1fb0: 72a00020     	movk	w0, #1, lsl #16
    1fb4: b2407feb     	mov	x11, #4294967295
    1fb8: eb0b02bf     	cmp	x21, x11
    1fbc: 54007708     	b.hi	0x2e9c <_mech_compact_closed_v2+0x2e9c>
    1fc0: 9b157c5c     	mul	x28, x2, x21
    1fc4: 9bd57c4e     	umulh	x14, x2, x21
    1fc8: f80803e2     	stur	x2, [sp, #128]
    1fcc: f10001df     	cmp	x14, #0
    1fd0: 9a9f07e1     	cset	x1, ne
    1fd4: 52928060     	mov	w0, #37891
    1fd8: 72a00020     	movk	w0, #1, lsl #16
    1fdc: 53001c2f     	uxtb	w15, w1
    1fe0: 710001ff     	cmp	w15, #0
    1fe4: 540075c1     	b.ne	0x2e9c <_mech_compact_closed_v2+0x2e9c>
    1fe8: 90000006     	adrp	x6, 0x1000 <_mech_compact_closed_v2+0x1fe8>
		0000000000001fe8:  ARM64_RELOC_GOT_LOAD_PAGE21	_mech_compact_allocate
    1fec: f94000c6     	ldr	x6, [x6]
		0000000000001fec:  ARM64_RELOC_GOT_LOAD_PAGEOFF12	_mech_compact_allocate
    1ff0: f84d83e5     	ldur	x5, [sp, #216]
    1ff4: f84603e0     	ldur	x0, [sp, #96]
    1ff8: aa1c03e1     	mov	x1, x28
    1ffc: f84e03e2     	ldur	x2, [sp, #224]
    2000: f84e03e3     	ldur	x3, [sp, #224]
    2004: f84f03e4     	ldur	x4, [sp, #240]
    2008: d63f00c0     	blr	x6
    200c: aa1c03e8     	mov	x8, x28
    2010: b5007460     	cbnz	x0, 0x2e9c <_mech_compact_closed_v2+0x2e9c>
    2014: f84303fc     	ldur	x28, [sp, #48]
    2018: f84403e2     	ldur	x2, [sp, #64]
    201c: f80783e2     	stur	x2, [sp, #120]
    2020: f84583e1     	ldur	x1, [sp, #88]
    2024: 0a1802c0     	and	w0, w22, w24
    2028: 53001c00     	uxtb	w0, w0
    202c: b5000080     	cbnz	x0, 0x203c <_mech_compact_closed_v2+0x203c>
    2030: f84703e2     	ldur	x2, [sp, #112]
    2034: f84f03e5     	ldur	x5, [sp, #240]
    2038: 14000004     	b	0x2048 <_mech_compact_closed_v2+0x2048>
    203c: f940b7e4     	ldr	x4, [sp, #360]
    2040: f9400085     	ldr	x5, [x4]
    2044: 52800022     	mov	w2, #1
    2048: 0a1a0280     	and	w0, w20, w26
    204c: 53001c00     	uxtb	w0, w0
    2050: b50000a0     	cbnz	x0, 0x2064 <_mech_compact_closed_v2+0x2064>
    2054: f940abe0     	ldr	x0, [sp, #336]
    2058: f84f03e4     	ldur	x4, [sp, #240]
    205c: f84803f4     	ldur	x20, [sp, #128]
    2060: 14000006     	b	0x2078 <_mech_compact_closed_v2+0x2078>
    2064: f94002e4     	ldr	x4, [x23]
    2068: 52800020     	mov	w0, #1
    206c: f80703e0     	stur	x0, [sp, #112]
    2070: f940abe0     	ldr	x0, [sp, #336]
    2074: f84803f4     	ldur	x20, [sp, #128]
    2078: f940abe0     	ldr	x0, [sp, #336]
    207c: eb14001f     	cmp	x0, x20
    2080: 9a9f17e6     	cset	x6, eq
    2084: f940a7e0     	ldr	x0, [sp, #328]
    2088: eb15001f     	cmp	x0, x21
    208c: 9a9f17e3     	cset	x3, eq
    2090: 0a0300c3     	and	w3, w6, w3
    2094: 0a1800c6     	and	w6, w6, w24
    2098: 72001cdf     	tst	w6, #0xff
    209c: f94083e0     	ldr	x0, [sp, #256]
    20a0: f84903e9     	ldur	x9, [sp, #144]
    20a4: 9a801126     	csel	x6, x9, x0, ne
    20a8: 72001c5f     	tst	w2, #0xff
    20ac: f84f03e0     	ldur	x0, [sp, #240]
    20b0: 9a861002     	csel	x2, x0, x6, ne
    20b4: 72001c7f     	tst	w3, #0xff
    20b8: f84c83e7     	ldur	x7, [sp, #200]
    20bc: 9a8210e3     	csel	x3, x7, x2, ne
    20c0: f100087f     	cmp	x3, #2
    20c4: 9a9f17e2     	cset	x2, eq
    20c8: f100007f     	cmp	x3, #0
    20cc: 9a9f17e6     	cset	x6, eq
    20d0: 2a060042     	orr	w2, w2, w6
    20d4: 53001c42     	uxtb	w2, w2
    20d8: b5000da2     	cbnz	x2, 0x228c <_mech_compact_closed_v2+0x228c>
    20dc: eb14027f     	cmp	x19, x20
    20e0: 9a9f17e5     	cset	x5, eq
    20e4: eb15033f     	cmp	x25, x21
    20e8: 9a9f17e2     	cset	x2, eq
    20ec: 0a0200a2     	and	w2, w5, w2
    20f0: 0a1a00a5     	and	w5, w5, w26
    20f4: 72001cbf     	tst	w5, #0xff
    20f8: f94083e0     	ldr	x0, [sp, #256]
    20fc: 9a801125     	csel	x5, x9, x0, ne
    2100: f84703e0     	ldur	x0, [sp, #112]
    2104: 72001c1f     	tst	w0, #0xff
    2108: f84f03e0     	ldur	x0, [sp, #240]
    210c: 9a851000     	csel	x0, x0, x5, ne
    2110: 72001c5f     	tst	w2, #0xff
    2114: 9a8010e0     	csel	x0, x7, x0, ne
    2118: f100081f     	cmp	x0, #2
    211c: 9a9f17e2     	cset	x2, eq
    2120: f100001f     	cmp	x0, #0
    2124: 9a9f17e5     	cset	x5, eq
    2128: 2a050042     	orr	w2, w2, w5
    212c: 53001c42     	uxtb	w2, w2
    2130: b5000582     	cbnz	x2, 0x21e0 <_mech_compact_closed_v2+0x21e0>
    2134: f84f03e2     	ldur	x2, [sp, #240]
    2138: aa0803f6     	mov	x22, x8
    213c: eb16005f     	cmp	x2, x22
    2140: 540012e2     	b.hs	0x239c <_mech_compact_closed_v2+0x239c>
    2144: f84f03e4     	ldur	x4, [sp, #240]
    2148: cb0402a5     	sub	x5, x21, x4
    214c: f10008bf     	cmp	x5, #2
    2150: 54000262     	b.hs	0x219c <_mech_compact_closed_v2+0x219c>
    2154: eb15009f     	cmp	x4, x21
    2158: 540001e2     	b.hs	0x2194 <_mech_compact_closed_v2+0x2194>
    215c: f100047f     	cmp	x3, #1
    2160: f84f03e9     	ldur	x9, [sp, #240]
    2164: 9a890045     	csel	x5, x2, x9, eq
    2168: f940b7e6     	ldr	x6, [sp, #360]
    216c: 8b050cc5     	add	x5, x6, x5, lsl #3
    2170: fc6478a0     	ldr	d0, [x5, x4, lsl #3]
    2174: f100041f     	cmp	x0, #1
    2178: f84f03ee     	ldur	x14, [sp, #240]
    217c: 9a8e0045     	csel	x5, x2, x14, eq
    2180: 8b050ee5     	add	x5, x23, x5, lsl #3
    2184: fc6478a1     	ldr	d1, [x5, x4, lsl #3]
    2188: 1e612800     	fadd	d0, d0, d1
    218c: 8b020f85     	add	x5, x28, x2, lsl #3
    2190: fc2478a0     	str	d0, [x5, x4, lsl #3]
    2194: 8b150042     	add	x2, x2, x21
    2198: 17ffffe9     	b	0x213c <_mech_compact_closed_v2+0x213c>
    219c: f100047f     	cmp	x3, #1
    21a0: f84f03e5     	ldur	x5, [sp, #240]
    21a4: 9a850045     	csel	x5, x2, x5, eq
    21a8: f940b7e6     	ldr	x6, [sp, #360]
    21ac: 8b050cc6     	add	x6, x6, x5, lsl #3
    21b0: d37df085     	lsl	x5, x4, #3
    21b4: 3ce568c0     	ldr	q0, [x6, x5]
    21b8: f100041f     	cmp	x0, #1
    21bc: f84f03e6     	ldur	x6, [sp, #240]
    21c0: 9a860046     	csel	x6, x2, x6, eq
    21c4: 8b060ee6     	add	x6, x23, x6, lsl #3
    21c8: 3ce568c1     	ldr	q1, [x6, x5]
    21cc: 4e61d400     	fadd.2d	v0, v0, v1
    21d0: 8b020f86     	add	x6, x28, x2, lsl #3
    21d4: 3ca568c0     	str	q0, [x6, x5]
    21d8: 91000884     	add	x4, x4, #2
    21dc: 17ffffdb     	b	0x2148 <_mech_compact_closed_v2+0x2148>
    21e0: aa0803f6     	mov	x22, x8
    21e4: f84f03e2     	ldur	x2, [sp, #240]
    21e8: f84f03e5     	ldur	x5, [sp, #240]
    21ec: eb1600bf     	cmp	x5, x22
    21f0: 54000d62     	b.hs	0x239c <_mech_compact_closed_v2+0x239c>
    21f4: f100081f     	cmp	x0, #2
    21f8: 54000060     	b.eq	0x2204 <_mech_compact_closed_v2+0x2204>
    21fc: aa0403e7     	mov	x7, x4
    2200: 14000002     	b	0x2208 <_mech_compact_closed_v2+0x2208>
    2204: f8627ae7     	ldr	x7, [x23, x2, lsl #3]
    2208: f84f03e6     	ldur	x6, [sp, #240]
    220c: cb0602a8     	sub	x8, x21, x6
    2210: f100091f     	cmp	x8, #2
    2214: 54000202     	b.hs	0x2254 <_mech_compact_closed_v2+0x2254>
    2218: eb1500df     	cmp	x6, x21
    221c: 54000162     	b.hs	0x2248 <_mech_compact_closed_v2+0x2248>
    2220: f100047f     	cmp	x3, #1
    2224: f84f03e8     	ldur	x8, [sp, #240]
    2228: 9a8800ad     	csel	x13, x5, x8, eq
    222c: f940b7e8     	ldr	x8, [sp, #360]
    2230: 8b0d0d0d     	add	x13, x8, x13, lsl #3
    2234: fc6679b0     	ldr	d16, [x13, x6, lsl #3]
    2238: 9e6700f1     	fmov	d17, x7
    223c: 1e712a10     	fadd	d16, d16, d17
    2240: 8b050f8d     	add	x13, x28, x5, lsl #3
    2244: fc2679b0     	str	d16, [x13, x6, lsl #3]
    2248: 8b1500a5     	add	x5, x5, x21
    224c: 91000442     	add	x2, x2, #1
    2250: 17ffffe7     	b	0x21ec <_mech_compact_closed_v2+0x21ec>
    2254: f100047f     	cmp	x3, #1
    2258: f84f03e8     	ldur	x8, [sp, #240]
    225c: 9a8800a8     	csel	x8, x5, x8, eq
    2260: f940b7e9     	ldr	x9, [sp, #360]
    2264: 8b080d29     	add	x9, x9, x8, lsl #3
    2268: d37df0c8     	lsl	x8, x6, #3
    226c: 3ce86931     	ldr	q17, [x9, x8]
    2270: 9e6700f2     	fmov	d18, x7
    2274: 4e080652     	dup.2d	v18, v18[0]
    2278: 4e72d631     	fadd.2d	v17, v17, v18
    227c: 8b050f89     	add	x9, x28, x5, lsl #3
    2280: 3ca86931     	str	q17, [x9, x8]
    2284: 910008c6     	add	x6, x6, #2
    2288: 17ffffe1     	b	0x220c <_mech_compact_closed_v2+0x220c>
    228c: aa0803f6     	mov	x22, x8
    2290: eb14027f     	cmp	x19, x20
    2294: 9a9f17e6     	cset	x6, eq
    2298: eb15033f     	cmp	x25, x21
    229c: 9a9f17e2     	cset	x2, eq
    22a0: 0a0200c2     	and	w2, w6, w2
    22a4: 0a1a00c6     	and	w6, w6, w26
    22a8: 72001cdf     	tst	w6, #0xff
    22ac: f94083e0     	ldr	x0, [sp, #256]
    22b0: 9a801126     	csel	x6, x9, x0, ne
    22b4: f84703e0     	ldur	x0, [sp, #112]
    22b8: 72001c1f     	tst	w0, #0xff
    22bc: f84f03e0     	ldur	x0, [sp, #240]
    22c0: 9a861000     	csel	x0, x0, x6, ne
    22c4: 72001c5f     	tst	w2, #0xff
    22c8: 9a8010e0     	csel	x0, x7, x0, ne
    22cc: f100081f     	cmp	x0, #2
    22d0: 9a9f17e2     	cset	x2, eq
    22d4: f100001f     	cmp	x0, #0
    22d8: 9a9f17e6     	cset	x6, eq
    22dc: 2a060042     	orr	w2, w2, w6
    22e0: 53001c42     	uxtb	w2, w2
    22e4: b5000542     	cbnz	x2, 0x238c <_mech_compact_closed_v2+0x238c>
    22e8: f84f03eb     	ldur	x11, [sp, #240]
    22ec: f84f03ec     	ldur	x12, [sp, #240]
    22f0: eb16017f     	cmp	x11, x22
    22f4: 54000542     	b.hs	0x239c <_mech_compact_closed_v2+0x239c>
    22f8: f100087f     	cmp	x3, #2
    22fc: 54000060     	b.eq	0x2308 <_mech_compact_closed_v2+0x2308>
    2300: aa0503e4     	mov	x4, x5
    2304: 14000003     	b	0x2310 <_mech_compact_closed_v2+0x2310>
    2308: f940b7e4     	ldr	x4, [sp, #360]
    230c: f86c7884     	ldr	x4, [x4, x12, lsl #3]
    2310: f84f03e2     	ldur	x2, [sp, #240]
    2314: cb0202a6     	sub	x6, x21, x2
    2318: f10008df     	cmp	x6, #2
    231c: 540001e2     	b.hs	0x2358 <_mech_compact_closed_v2+0x2358>
    2320: eb15005f     	cmp	x2, x21
    2324: 54000142     	b.hs	0x234c <_mech_compact_closed_v2+0x234c>
    2328: f100041f     	cmp	x0, #1
    232c: f84f03e6     	ldur	x6, [sp, #240]
    2330: 9a860166     	csel	x6, x11, x6, eq
    2334: 8b060ee6     	add	x6, x23, x6, lsl #3
    2338: fc6278c0     	ldr	d0, [x6, x2, lsl #3]
    233c: 9e670081     	fmov	d1, x4
    2340: 1e602820     	fadd	d0, d1, d0
    2344: 8b0b0f84     	add	x4, x28, x11, lsl #3
    2348: fc227880     	str	d0, [x4, x2, lsl #3]
    234c: 8b15016b     	add	x11, x11, x21
    2350: 9100058c     	add	x12, x12, #1
    2354: 17ffffe7     	b	0x22f0 <_mech_compact_closed_v2+0x22f0>
    2358: f100041f     	cmp	x0, #1
    235c: f84f03e6     	ldur	x6, [sp, #240]
    2360: 9a860166     	csel	x6, x11, x6, eq
    2364: 8b060ee7     	add	x7, x23, x6, lsl #3
    2368: d37df046     	lsl	x6, x2, #3
    236c: 3ce668e0     	ldr	q0, [x7, x6]
    2370: 9e670081     	fmov	d1, x4
    2374: 4e080421     	dup.2d	v1, v1[0]
    2378: 4e60d420     	fadd.2d	v0, v1, v0
    237c: 8b0b0f87     	add	x7, x28, x11, lsl #3
    2380: 3ca668e0     	str	q0, [x7, x6]
    2384: 91000842     	add	x2, x2, #2
    2388: 17ffffe3     	b	0x2314 <_mech_compact_closed_v2+0x2314>
    238c: f84f03e6     	ldur	x6, [sp, #240]
    2390: f84f03e7     	ldur	x7, [sp, #240]
    2394: eb1600ff     	cmp	x7, x22
    2398: 54000d43     	b.lo	0x2540 <_mech_compact_closed_v2+0x2540>
    239c: b5000081     	cbnz	x1, 0x23ac <_mech_compact_closed_v2+0x23ac>
    23a0: aa0103f8     	mov	x24, x1
    23a4: f940a3e1     	ldr	x1, [sp, #320]
    23a8: 14000006     	b	0x23c0 <_mech_compact_closed_v2+0x23c0>
    23ac: f9400020     	ldr	x0, [x1]
    23b0: 91000400     	add	x0, x0, #1
    23b4: f9000020     	str	x0, [x1]
    23b8: aa0103f8     	mov	x24, x1
    23bc: f940a3e1     	ldr	x1, [sp, #320]
    23c0: f940a3e1     	ldr	x1, [sp, #320]
    23c4: b5000061     	cbnz	x1, 0x23d0 <_mech_compact_closed_v2+0x23d0>
    23c8: f84883e1     	ldur	x1, [sp, #136]
    23cc: 1400000d     	b	0x2400 <_mech_compact_closed_v2+0x2400>
    23d0: f9400020     	ldr	x0, [x1]
    23d4: d1000400     	sub	x0, x0, #1
    23d8: f9000020     	str	x0, [x1]
    23dc: b4000060     	cbz	x0, 0x23e8 <_mech_compact_closed_v2+0x23e8>
    23e0: f84883e1     	ldur	x1, [sp, #136]
    23e4: 14000007     	b	0x2400 <_mech_compact_closed_v2+0x2400>
    23e8: 90000002     	adrp	x2, 0x2000 <_mech_compact_closed_v2+0x23e8>
		00000000000023e8:  ARM64_RELOC_GOT_LOAD_PAGE21	_mech_compact_free
    23ec: f9400042     	ldr	x2, [x2]
		00000000000023ec:  ARM64_RELOC_GOT_LOAD_PAGEOFF12	_mech_compact_free
    23f0: f84603e0     	ldur	x0, [sp, #96]
    23f4: d63f0040     	blr	x2
    23f8: b5005520     	cbnz	x0, 0x2e9c <_mech_compact_closed_v2+0x2e9c>
    23fc: f84883e1     	ldur	x1, [sp, #136]
    2400: b4000141     	cbz	x1, 0x2428 <_mech_compact_closed_v2+0x2428>
    2404: f9400023     	ldr	x3, [x1]
    2408: d1000463     	sub	x3, x3, #1
    240c: f9000023     	str	x3, [x1]
    2410: b50000c3     	cbnz	x3, 0x2428 <_mech_compact_closed_v2+0x2428>
    2414: 90000006     	adrp	x6, 0x2000 <_mech_compact_closed_v2+0x2414>
		0000000000002414:  ARM64_RELOC_GOT_LOAD_PAGE21	_mech_compact_free
    2418: f94000c6     	ldr	x6, [x6]
		0000000000002418:  ARM64_RELOC_GOT_LOAD_PAGEOFF12	_mech_compact_free
    241c: f84603e0     	ldur	x0, [sp, #96]
    2420: d63f00c0     	blr	x6
    2424: b50053c0     	cbnz	x0, 0x2e9c <_mech_compact_closed_v2+0x2e9c>
    2428: f84983e0     	ldur	x0, [sp, #152]
    242c: b4000080     	cbz	x0, 0x243c <_mech_compact_closed_v2+0x243c>
    2430: f940000f     	ldr	x15, [x0]
    2434: 910005ef     	add	x15, x15, #1
    2438: f900000f     	str	x15, [x0]
    243c: b4000098     	cbz	x24, 0x244c <_mech_compact_closed_v2+0x244c>
    2440: f9400301     	ldr	x1, [x24]
    2444: 91000421     	add	x1, x1, #1
    2448: f9000301     	str	x1, [x24]
    244c: b5000060     	cbnz	x0, 0x2458 <_mech_compact_closed_v2+0x2458>
    2450: f80983e0     	stur	x0, [sp, #152]
    2454: 1400000c     	b	0x2484 <_mech_compact_closed_v2+0x2484>
    2458: f9400001     	ldr	x1, [x0]
    245c: d1000421     	sub	x1, x1, #1
    2460: f9000001     	str	x1, [x0]
    2464: f80983e0     	stur	x0, [sp, #152]
    2468: b50000e1     	cbnz	x1, 0x2484 <_mech_compact_closed_v2+0x2484>
    246c: 90000002     	adrp	x2, 0x2000 <_mech_compact_closed_v2+0x246c>
		000000000000246c:  ARM64_RELOC_GOT_LOAD_PAGE21	_mech_compact_free
    2470: f9400042     	ldr	x2, [x2]
		0000000000002470:  ARM64_RELOC_GOT_LOAD_PAGEOFF12	_mech_compact_free
    2474: f84603e0     	ldur	x0, [sp, #96]
    2478: f84983e1     	ldur	x1, [sp, #152]
    247c: d63f0040     	blr	x2
    2480: b5004f60     	cbnz	x0, 0x2e6c <_mech_compact_closed_v2+0x2e6c>
    2484: b5000098     	cbnz	x24, 0x2494 <_mech_compact_closed_v2+0x2494>
    2488: f84683e2     	ldur	x2, [sp, #104]
    248c: f84a83fa     	ldur	x26, [sp, #168]
    2490: 14000010     	b	0x24d0 <_mech_compact_closed_v2+0x24d0>
    2494: f9400300     	ldr	x0, [x24]
    2498: d1000400     	sub	x0, x0, #1
    249c: f9000300     	str	x0, [x24]
    24a0: b4000080     	cbz	x0, 0x24b0 <_mech_compact_closed_v2+0x24b0>
    24a4: f84683e2     	ldur	x2, [sp, #104]
    24a8: f84a83fa     	ldur	x26, [sp, #168]
    24ac: 14000009     	b	0x24d0 <_mech_compact_closed_v2+0x24d0>
    24b0: 90000002     	adrp	x2, 0x2000 <_mech_compact_closed_v2+0x24b0>
		00000000000024b0:  ARM64_RELOC_GOT_LOAD_PAGE21	_mech_compact_free
    24b4: f9400042     	ldr	x2, [x2]
		00000000000024b4:  ARM64_RELOC_GOT_LOAD_PAGEOFF12	_mech_compact_free
    24b8: f84603e0     	ldur	x0, [sp, #96]
    24bc: aa1803e1     	mov	x1, x24
    24c0: d63f0040     	blr	x2
    24c4: b5004d80     	cbnz	x0, 0x2e74 <_mech_compact_closed_v2+0x2e74>
    24c8: f84683e2     	ldur	x2, [sp, #104]
    24cc: f84a83fa     	ldur	x26, [sp, #168]
    24d0: f900005a     	str	x26, [x2]
    24d4: f84b03e0     	ldur	x0, [sp, #176]
    24d8: f9000440     	str	x0, [x2, #8]
    24dc: f84a03ef     	ldur	x15, [sp, #160]
    24e0: f900084f     	str	x15, [x2, #16]
    24e4: f84c03e0     	ldur	x0, [sp, #192]
    24e8: f9000c40     	str	x0, [x2, #24]
    24ec: f900105b     	str	x27, [x2, #32]
    24f0: f84983e0     	ldur	x0, [sp, #152]
    24f4: f9001440     	str	x0, [x2, #40]
    24f8: f900185c     	str	x28, [x2, #48]
    24fc: f9001c56     	str	x22, [x2, #56]
    2500: f84783e9     	ldur	x9, [sp, #120]
    2504: f9002049     	str	x9, [x2, #64]
    2508: f9002454     	str	x20, [x2, #72]
    250c: f9002855     	str	x21, [x2, #80]
    2510: f9002c58     	str	x24, [x2, #88]
    2514: f84f03e1     	ldur	x1, [sp, #240]
    2518: aa0103e0     	mov	x0, x1
    251c: 910703ff     	add	sp, sp, #448
    2520: 6cc127e8     	ldp	d8, d9, [sp], #16
    2524: a8c153f3     	ldp	x19, x20, [sp], #16
    2528: a8c15bf5     	ldp	x21, x22, [sp], #16
    252c: a8c163f7     	ldp	x23, x24, [sp], #16
    2530: a8c16bf9     	ldp	x25, x26, [sp], #16
    2534: a8c173fb     	ldp	x27, x28, [sp], #16
    2538: a8c17bfd     	ldp	x29, x30, [sp], #16
    253c: d65f0fff     	retab
    2540: f84a83fa     	ldur	x26, [sp, #168]
    2544: aa0103f8     	mov	x24, x1
    2548: f84783e9     	ldur	x9, [sp, #120]
    254c: f84683e2     	ldur	x2, [sp, #104]
    2550: f84883e1     	ldur	x1, [sp, #136]
    2554: f100087f     	cmp	x3, #2
    2558: 54000060     	b.eq	0x2564 <_mech_compact_closed_v2+0x2564>
    255c: aa0503ec     	mov	x12, x5
    2560: 14000003     	b	0x256c <_mech_compact_closed_v2+0x256c>
    2564: f940b7e8     	ldr	x8, [sp, #360]
    2568: f866790c     	ldr	x12, [x8, x6, lsl #3]
    256c: f100081f     	cmp	x0, #2
    2570: 54000060     	b.eq	0x257c <_mech_compact_closed_v2+0x257c>
    2574: aa0403ea     	mov	x10, x4
    2578: 14000002     	b	0x2580 <_mech_compact_closed_v2+0x2580>
    257c: f8667aea     	ldr	x10, [x23, x6, lsl #3]
    2580: f84f03e8     	ldur	x8, [sp, #240]
    2584: cb0802ab     	sub	x11, x21, x8
    2588: f100097f     	cmp	x11, #2
    258c: 54000202     	b.hs	0x25cc <_mech_compact_closed_v2+0x25cc>
    2590: eb15011f     	cmp	x8, x21
    2594: 540000c2     	b.hs	0x25ac <_mech_compact_closed_v2+0x25ac>
    2598: 9e670182     	fmov	d2, x12
    259c: 9e670143     	fmov	d3, x10
    25a0: 1e632842     	fadd	d2, d2, d3
    25a4: 8b070f8a     	add	x10, x28, x7, lsl #3
    25a8: fc287942     	str	d2, [x10, x8, lsl #3]
    25ac: 8b1500e7     	add	x7, x7, x21
    25b0: 910004c6     	add	x6, x6, #1
    25b4: f80a83fa     	stur	x26, [sp, #168]
    25b8: f80883e1     	stur	x1, [sp, #136]
    25bc: f80783e9     	stur	x9, [sp, #120]
    25c0: f80683e2     	stur	x2, [sp, #104]
    25c4: aa1803e1     	mov	x1, x24
    25c8: 17ffff73     	b	0x2394 <_mech_compact_closed_v2+0x2394>
    25cc: 9e670185     	fmov	d5, x12
    25d0: 4e0804a5     	dup.2d	v5, v5[0]
    25d4: 9e670146     	fmov	d6, x10
    25d8: 4e0804c6     	dup.2d	v6, v6[0]
    25dc: 4e66d4a5     	fadd.2d	v5, v5, v6
    25e0: 8b070f8b     	add	x11, x28, x7, lsl #3
    25e4: d37df10d     	lsl	x13, x8, #3
    25e8: 3cad6965     	str	q5, [x11, x13]
    25ec: 91000908     	add	x8, x8, #2
    25f0: 17ffffe5     	b	0x2584 <_mech_compact_closed_v2+0x2584>
    25f4: f84683e2     	ldur	x2, [sp, #104]
    25f8: f940b3e3     	ldr	x3, [sp, #352]
    25fc: f84c83e7     	ldur	x7, [sp, #200]
    2600: f84903e9     	ldur	x9, [sp, #144]
    2604: f84a83fa     	ldur	x26, [sp, #168]
    2608: cb0b0088     	sub	x8, x4, x11
    260c: f100111f     	cmp	x8, #4
    2610: 54000ec2     	b.hs	0x27e8 <_mech_compact_closed_v2+0x27e8>
    2614: f100091f     	cmp	x8, #2
    2618: 54000662     	b.hs	0x26e4 <_mech_compact_closed_v2+0x26e4>
    261c: f84f03e6     	ldur	x6, [sp, #240]
    2620: eb1900df     	cmp	x6, x25
    2624: 54000103     	b.lo	0x2644 <_mech_compact_closed_v2+0x2644>
    2628: 9100056b     	add	x11, x11, #1
    262c: f80683e2     	stur	x2, [sp, #104]
    2630: f80903e9     	stur	x9, [sp, #144]
    2634: f80a83fa     	stur	x26, [sp, #168]
    2638: f80c83e7     	stur	x7, [sp, #200]
    263c: f900b3e3     	str	x3, [sp, #352]
    2640: 17fffdc1     	b	0x1d44 <_mech_compact_closed_v2+0x1d44>
    2644: cb060328     	sub	x8, x25, x6
    2648: f100091f     	cmp	x8, #2
    264c: 54000262     	b.hs	0x2698 <_mech_compact_closed_v2+0x2698>
    2650: f84f03e8     	ldur	x8, [sp, #240]
    2654: 4ea41c80     	mov.16b	v0, v4
    2658: eb14011f     	cmp	x8, x20
    265c: 540000a3     	b.lo	0x2670 <_mech_compact_closed_v2+0x2670>
    2660: 9b191968     	madd	x8, x11, x25, x6
    2664: fc287ae0     	str	d0, [x23, x8, lsl #3]
    2668: 910004c6     	add	x6, x6, #1
    266c: 17ffffed     	b	0x2620 <_mech_compact_closed_v2+0x2620>
    2670: 8b060ecc     	add	x12, x22, x6, lsl #3
    2674: 9b057d0d     	mul	x13, x8, x5
    2678: fc6d6997     	ldr	d23, [x12, x13]
    267c: 8b0b0eac     	add	x12, x21, x11, lsl #3
    2680: 9b0a7d0d     	mul	x13, x8, x10
    2684: fc6d6998     	ldr	d24, [x12, x13]
    2688: 91000508     	add	x8, x8, #1
    268c: 1e770b17     	fmul	d23, d24, d23
    2690: 1e772800     	fadd	d0, d0, d23
    2694: 17fffff1     	b	0x2658 <_mech_compact_closed_v2+0x2658>
    2698: f84f03e8     	ldur	x8, [sp, #240]
    269c: 4ea51ca6     	mov.16b	v6, v5
    26a0: eb14011f     	cmp	x8, x20
    26a4: 540000c3     	b.lo	0x26bc <_mech_compact_closed_v2+0x26bc>
    26a8: 9b191968     	madd	x8, x11, x25, x6
    26ac: d37df108     	lsl	x8, x8, #3
    26b0: 3ca86ae6     	str	q6, [x23, x8]
    26b4: 910008c6     	add	x6, x6, #2
    26b8: 17ffffda     	b	0x2620 <_mech_compact_closed_v2+0x2620>
    26bc: 8b060ecc     	add	x12, x22, x6, lsl #3
    26c0: 9b057d0d     	mul	x13, x8, x5
    26c4: 3ced699d     	ldr	q29, [x12, x13]
    26c8: 8b0b0eac     	add	x12, x21, x11, lsl #3
    26cc: 9b0a310c     	madd	x12, x8, x10, x12
    26d0: 91000508     	add	x8, x8, #1
    26d4: 4d40cd9e     	ld1r.2d	{ v30 }, [x12]
    26d8: 6e7ddfdd     	fmul.2d	v29, v30, v29
    26dc: 4e7dd4c6     	fadd.2d	v6, v6, v29
    26e0: 17fffff0     	b	0x26a0 <_mech_compact_closed_v2+0x26a0>
    26e4: f84f03ee     	ldur	x14, [sp, #240]
    26e8: eb1901df     	cmp	x14, x25
    26ec: 54000103     	b.lo	0x270c <_mech_compact_closed_v2+0x270c>
    26f0: 9100096b     	add	x11, x11, #2
    26f4: f80683e2     	stur	x2, [sp, #104]
    26f8: f80903e9     	stur	x9, [sp, #144]
    26fc: f80a83fa     	stur	x26, [sp, #168]
    2700: f80c83e7     	stur	x7, [sp, #200]
    2704: f900b3e3     	str	x3, [sp, #352]
    2708: 17fffd8f     	b	0x1d44 <_mech_compact_closed_v2+0x1d44>
    270c: cb0e0326     	sub	x6, x25, x14
    2710: f10008df     	cmp	x6, #2
    2714: 54000342     	b.hs	0x277c <_mech_compact_closed_v2+0x277c>
    2718: f84f03e6     	ldur	x6, [sp, #240]
    271c: 4ea41c9b     	mov.16b	v27, v4
    2720: 4ea41c9c     	mov.16b	v28, v4
    2724: eb1400df     	cmp	x6, x20
    2728: 540000e3     	b.lo	0x2744 <_mech_compact_closed_v2+0x2744>
    272c: 9b193966     	madd	x6, x11, x25, x14
    2730: fc267afb     	str	d27, [x23, x6, lsl #3]
    2734: 8b1900c6     	add	x6, x6, x25
    2738: fc267afc     	str	d28, [x23, x6, lsl #3]
    273c: 910005ce     	add	x14, x14, #1
    2740: 17ffffea     	b	0x26e8 <_mech_compact_closed_v2+0x26e8>
    2744: 8b0e0ec8     	add	x8, x22, x14, lsl #3
    2748: 9b057ccc     	mul	x12, x6, x5
    274c: fc6c6900     	ldr	d0, [x8, x12]
    2750: 8b0b0ea8     	add	x8, x21, x11, lsl #3
    2754: 9b0a7ccc     	mul	x12, x6, x10
    2758: fc6c6901     	ldr	d1, [x8, x12]
    275c: 91002108     	add	x8, x8, #8
    2760: fc6c6902     	ldr	d2, [x8, x12]
    2764: 910004c6     	add	x6, x6, #1
    2768: 1e600821     	fmul	d1, d1, d0
    276c: 1e612b7b     	fadd	d27, d27, d1
    2770: 1e600840     	fmul	d0, d2, d0
    2774: 1e602b9c     	fadd	d28, d28, d0
    2778: 17ffffeb     	b	0x2724 <_mech_compact_closed_v2+0x2724>
    277c: f84f03e6     	ldur	x6, [sp, #240]
    2780: 4ea51ca0     	mov.16b	v0, v5
    2784: 4ea51ca1     	mov.16b	v1, v5
    2788: eb1400df     	cmp	x6, x20
    278c: 54000123     	b.lo	0x27b0 <_mech_compact_closed_v2+0x27b0>
    2790: 9b193966     	madd	x6, x11, x25, x14
    2794: d37df0c8     	lsl	x8, x6, #3
    2798: 3ca86ae1     	str	q1, [x23, x8]
    279c: 8b1900c6     	add	x6, x6, x25
    27a0: d37df0c6     	lsl	x6, x6, #3
    27a4: 3ca66ae0     	str	q0, [x23, x6]
    27a8: 910009ce     	add	x14, x14, #2
    27ac: 17ffffcf     	b	0x26e8 <_mech_compact_closed_v2+0x26e8>
    27b0: 8b0e0ec8     	add	x8, x22, x14, lsl #3
    27b4: 9b057ccc     	mul	x12, x6, x5
    27b8: 3cec6902     	ldr	q2, [x8, x12]
    27bc: 8b0b0ea8     	add	x8, x21, x11, lsl #3
    27c0: 9b0a20cc     	madd	x12, x6, x10, x8
    27c4: 91002188     	add	x8, x12, #8
    27c8: 910004c6     	add	x6, x6, #1
    27cc: 4d40cd83     	ld1r.2d	{ v3 }, [x12]
    27d0: 6e62dc63     	fmul.2d	v3, v3, v2
    27d4: 4e63d421     	fadd.2d	v1, v1, v3
    27d8: 4d40cd03     	ld1r.2d	{ v3 }, [x8]
    27dc: 6e62dc62     	fmul.2d	v2, v3, v2
    27e0: 4e62d400     	fadd.2d	v0, v0, v2
    27e4: 17ffffe9     	b	0x2788 <_mech_compact_closed_v2+0x2788>
    27e8: f84f03e6     	ldur	x6, [sp, #240]
    27ec: eb1900df     	cmp	x6, x25
    27f0: 54000103     	b.lo	0x2810 <_mech_compact_closed_v2+0x2810>
    27f4: 9100116b     	add	x11, x11, #4
    27f8: f80683e2     	stur	x2, [sp, #104]
    27fc: f80903e9     	stur	x9, [sp, #144]
    2800: f80a83fa     	stur	x26, [sp, #168]
    2804: f80c83e7     	stur	x7, [sp, #200]
    2808: f900b3e3     	str	x3, [sp, #352]
    280c: 17fffd4e     	b	0x1d44 <_mech_compact_closed_v2+0x1d44>
    2810: cb060328     	sub	x8, x25, x6
    2814: f100091f     	cmp	x8, #2
    2818: 54000502     	b.hs	0x28b8 <_mech_compact_closed_v2+0x28b8>
    281c: f84f03ec     	ldur	x12, [sp, #240]
    2820: 4ea41c90     	mov.16b	v16, v4
    2824: 4ea41c91     	mov.16b	v17, v4
    2828: 4ea41c92     	mov.16b	v18, v4
    282c: 4ea41c93     	mov.16b	v19, v4
    2830: eb14019f     	cmp	x12, x20
    2834: 54000163     	b.lo	0x2860 <_mech_compact_closed_v2+0x2860>
    2838: 9b191968     	madd	x8, x11, x25, x6
    283c: fc287af3     	str	d19, [x23, x8, lsl #3]
    2840: 8b190108     	add	x8, x8, x25
    2844: fc287af2     	str	d18, [x23, x8, lsl #3]
    2848: 8b190108     	add	x8, x8, x25
    284c: fc287af1     	str	d17, [x23, x8, lsl #3]
    2850: 8b190108     	add	x8, x8, x25
    2854: fc287af0     	str	d16, [x23, x8, lsl #3]
    2858: 910004c6     	add	x6, x6, #1
    285c: 17ffffe4     	b	0x27ec <_mech_compact_closed_v2+0x27ec>
    2860: 8b060ec8     	add	x8, x22, x6, lsl #3
    2864: 9b057d8d     	mul	x13, x12, x5
    2868: fc6d6901     	ldr	d1, [x8, x13]
    286c: 8b0b0ea8     	add	x8, x21, x11, lsl #3
    2870: 9b0a7d8d     	mul	x13, x12, x10
    2874: fc6d6902     	ldr	d2, [x8, x13]
    2878: 9100210e     	add	x14, x8, #8
    287c: fc6d69c3     	ldr	d3, [x14, x13]
    2880: 9100410e     	add	x14, x8, #16
    2884: fc6d69c6     	ldr	d6, [x14, x13]
    2888: 91006108     	add	x8, x8, #24
    288c: fc6d6907     	ldr	d7, [x8, x13]
    2890: 9100058c     	add	x12, x12, #1
    2894: 1e610842     	fmul	d2, d2, d1
    2898: 1e622a73     	fadd	d19, d19, d2
    289c: 1e610862     	fmul	d2, d3, d1
    28a0: 1e622a52     	fadd	d18, d18, d2
    28a4: 1e6108c2     	fmul	d2, d6, d1
    28a8: 1e622a31     	fadd	d17, d17, d2
    28ac: 1e6108e1     	fmul	d1, d7, d1
    28b0: 1e612a10     	fadd	d16, d16, d1
    28b4: 17ffffdf     	b	0x2830 <_mech_compact_closed_v2+0x2830>
    28b8: f84f03ec     	ldur	x12, [sp, #240]
    28bc: 4ea51ca0     	mov.16b	v0, v5
    28c0: 4ea51ca1     	mov.16b	v1, v5
    28c4: 4ea51ca2     	mov.16b	v2, v5
    28c8: 4ea51ca3     	mov.16b	v3, v5
    28cc: eb14019f     	cmp	x12, x20
    28d0: 540001e3     	b.lo	0x290c <_mech_compact_closed_v2+0x290c>
    28d4: 9b191968     	madd	x8, x11, x25, x6
    28d8: d37df10c     	lsl	x12, x8, #3
    28dc: 3cac6ae3     	str	q3, [x23, x12]
    28e0: 8b190108     	add	x8, x8, x25
    28e4: d37df10c     	lsl	x12, x8, #3
    28e8: 3cac6ae2     	str	q2, [x23, x12]
    28ec: 8b190108     	add	x8, x8, x25
    28f0: d37df10c     	lsl	x12, x8, #3
    28f4: 3cac6ae1     	str	q1, [x23, x12]
    28f8: 8b190108     	add	x8, x8, x25
    28fc: d37df108     	lsl	x8, x8, #3
    2900: 3ca86ae0     	str	q0, [x23, x8]
    2904: 910008c6     	add	x6, x6, #2
    2908: 17ffffb9     	b	0x27ec <_mech_compact_closed_v2+0x27ec>
    290c: 8b060ecd     	add	x13, x22, x6, lsl #3
    2910: 9b057d8e     	mul	x14, x12, x5
    2914: 3cee69b0     	ldr	q16, [x13, x14]
    2918: 8b0b0ead     	add	x13, x21, x11, lsl #3
    291c: 9b0a3588     	madd	x8, x12, x10, x13
    2920: 9100210f     	add	x15, x8, #8
    2924: 9100410e     	add	x14, x8, #16
    2928: 9100610d     	add	x13, x8, #24
    292c: 9100058c     	add	x12, x12, #1
    2930: 4d40cd11     	ld1r.2d	{ v17 }, [x8]
    2934: 6e70de31     	fmul.2d	v17, v17, v16
    2938: 4e71d463     	fadd.2d	v3, v3, v17
    293c: 4d40cdf1     	ld1r.2d	{ v17 }, [x15]
    2940: 6e70de31     	fmul.2d	v17, v17, v16
    2944: 4e71d442     	fadd.2d	v2, v2, v17
    2948: 4d40cdd1     	ld1r.2d	{ v17 }, [x14]
    294c: 6e70de31     	fmul.2d	v17, v17, v16
    2950: 4e71d421     	fadd.2d	v1, v1, v17
    2954: 4d40cdb1     	ld1r.2d	{ v17 }, [x13]
    2958: 6e70de30     	fmul.2d	v16, v17, v16
    295c: 4e70d400     	fadd.2d	v0, v0, v16
    2960: 17ffffdb     	b	0x28cc <_mech_compact_closed_v2+0x28cc>
    2964: f84d03e1     	ldur	x1, [sp, #208]
    2968: f84683e2     	ldur	x2, [sp, #104]
    296c: f940b3e3     	ldr	x3, [sp, #352]
    2970: f94097e5     	ldr	x5, [sp, #296]
    2974: f84c83e7     	ldur	x7, [sp, #200]
    2978: f84903e9     	ldur	x9, [sp, #144]
    297c: f9409fea     	ldr	x10, [sp, #312]
    2980: f84a83fa     	ldur	x26, [sp, #168]
    2984: f80983e0     	stur	x0, [sp, #152]
    2988: f1000aff     	cmp	x23, #2
    298c: 54000060     	b.eq	0x2998 <_mech_compact_closed_v2+0x2998>
    2990: aa0603e8     	mov	x8, x6
    2994: 14000003     	b	0x29a0 <_mech_compact_closed_v2+0x29a0>
    2998: f940d3e0     	ldr	x0, [sp, #416]
    299c: f86b7808     	ldr	x8, [x0, x11, lsl #3]
    29a0: f1000b9f     	cmp	x28, #2
    29a4: 54000060     	b.eq	0x29b0 <_mech_compact_closed_v2+0x29b0>
    29a8: aa0403ec     	mov	x12, x4
    29ac: 14000002     	b	0x29b4 <_mech_compact_closed_v2+0x29b4>
    29b0: f86b7b0c     	ldr	x12, [x24, x11, lsl #3]
    29b4: f84f03ed     	ldur	x13, [sp, #240]
    29b8: cb0d036e     	sub	x14, x27, x13
    29bc: f10009df     	cmp	x14, #2
    29c0: 540002a2     	b.hs	0x2a14 <_mech_compact_closed_v2+0x2a14>
    29c4: eb1b01bf     	cmp	x13, x27
    29c8: 540000c2     	b.hs	0x29e0 <_mech_compact_closed_v2+0x29e0>
    29cc: 9e67011a     	fmov	d26, x8
    29d0: 9e67019b     	fmov	d27, x12
    29d4: 1e7b2b5a     	fadd	d26, d26, d27
    29d8: 8b0f0f48     	add	x8, x26, x15, lsl #3
    29dc: fc2d791a     	str	d26, [x8, x13, lsl #3]
    29e0: 8b1b01ef     	add	x15, x15, x27
    29e4: 9100056b     	add	x11, x11, #1
    29e8: f84983e0     	ldur	x0, [sp, #152]
    29ec: f84b03e8     	ldur	x8, [sp, #176]
    29f0: f80683e2     	stur	x2, [sp, #104]
    29f4: f80903e9     	stur	x9, [sp, #144]
    29f8: f80a83fa     	stur	x26, [sp, #168]
    29fc: f80c83e7     	stur	x7, [sp, #200]
    2a00: f80d03e1     	stur	x1, [sp, #208]
    2a04: f90097e5     	str	x5, [sp, #296]
    2a08: f9009fea     	str	x10, [sp, #312]
    2a0c: f900b3e3     	str	x3, [sp, #352]
    2a10: 17fffc0f     	b	0x1a4c <_mech_compact_closed_v2+0x1a4c>
    2a14: 9e67011d     	fmov	d29, x8
    2a18: 4e0807bd     	dup.2d	v29, v29[0]
    2a1c: 9e67019e     	fmov	d30, x12
    2a20: 4e0807de     	dup.2d	v30, v30[0]
    2a24: 4e7ed7bd     	fadd.2d	v29, v29, v30
    2a28: 8b0f0f4e     	add	x14, x26, x15, lsl #3
    2a2c: d37df1a0     	lsl	x0, x13, #3
    2a30: 3ca069dd     	str	q29, [x14, x0]
    2a34: 910009ad     	add	x13, x13, #2
    2a38: 17ffffe0     	b	0x29b8 <_mech_compact_closed_v2+0x29b8>
    2a3c: f84683e2     	ldur	x2, [sp, #104]
    2a40: f940b3e3     	ldr	x3, [sp, #352]
    2a44: f94097e5     	ldr	x5, [sp, #296]
    2a48: f940cfe6     	ldr	x6, [sp, #408]
    2a4c: f9409fea     	ldr	x10, [sp, #312]
    2a50: aa1703ef     	mov	x15, x23
    2a54: cb070104     	sub	x4, x8, x7
    2a58: f100109f     	cmp	x4, #4
    2a5c: 54000f42     	b.hs	0x2c44 <_mech_compact_closed_v2+0x2c44>
    2a60: f100089f     	cmp	x4, #2
    2a64: 540006a2     	b.hs	0x2b38 <_mech_compact_closed_v2+0x2b38>
    2a68: f84f03eb     	ldur	x11, [sp, #240]
    2a6c: eb1c017f     	cmp	x11, x28
    2a70: 54000123     	b.lo	0x2a94 <_mech_compact_closed_v2+0x2a94>
    2a74: 910004e7     	add	x7, x7, #1
    2a78: aa0f03f7     	mov	x23, x15
    2a7c: f80683e2     	stur	x2, [sp, #104]
    2a80: f90097e5     	str	x5, [sp, #296]
    2a84: f9009fea     	str	x10, [sp, #312]
    2a88: f900b3e3     	str	x3, [sp, #352]
    2a8c: f900cfe6     	str	x6, [sp, #408]
    2a90: 17fffa53     	b	0x13dc <_mech_compact_closed_v2+0x13dc>
    2a94: cb0b0380     	sub	x0, x28, x11
    2a98: f100081f     	cmp	x0, #2
    2a9c: 54000262     	b.hs	0x2ae8 <_mech_compact_closed_v2+0x2ae8>
    2aa0: f84f03ec     	ldur	x12, [sp, #240]
    2aa4: 4eb01e00     	mov.16b	v0, v16
    2aa8: eb13019f     	cmp	x12, x19
    2aac: 540000a3     	b.lo	0x2ac0 <_mech_compact_closed_v2+0x2ac0>
    2ab0: 9b1c2ce0     	madd	x0, x7, x28, x11
    2ab4: fc207b00     	str	d0, [x24, x0, lsl #3]
    2ab8: 9100056b     	add	x11, x11, #1
    2abc: 17ffffec     	b	0x2a6c <_mech_compact_closed_v2+0x2a6c>
    2ac0: 8b0b0f64     	add	x4, x27, x11, lsl #3
    2ac4: 9b097d80     	mul	x0, x12, x9
    2ac8: fc606881     	ldr	d1, [x4, x0]
    2acc: 9b137ce0     	mul	x0, x7, x19
    2ad0: 8b000ea0     	add	x0, x21, x0, lsl #3
    2ad4: fc6c7802     	ldr	d2, [x0, x12, lsl #3]
    2ad8: 9100058c     	add	x12, x12, #1
    2adc: 1e610841     	fmul	d1, d2, d1
    2ae0: 1e612800     	fadd	d0, d0, d1
    2ae4: 17fffff1     	b	0x2aa8 <_mech_compact_closed_v2+0x2aa8>
    2ae8: f84f03ec     	ldur	x12, [sp, #240]
    2aec: 4eb11e20     	mov.16b	v0, v17
    2af0: eb13019f     	cmp	x12, x19
    2af4: 540000c3     	b.lo	0x2b0c <_mech_compact_closed_v2+0x2b0c>
    2af8: 9b1c2ce0     	madd	x0, x7, x28, x11
    2afc: d37df000     	lsl	x0, x0, #3
    2b00: 3ca06b00     	str	q0, [x24, x0]
    2b04: 9100096b     	add	x11, x11, #2
    2b08: 17ffffd9     	b	0x2a6c <_mech_compact_closed_v2+0x2a6c>
    2b0c: 8b0b0f64     	add	x4, x27, x11, lsl #3
    2b10: 9b097d80     	mul	x0, x12, x9
    2b14: 3ce06881     	ldr	q1, [x4, x0]
    2b18: 9b137ce0     	mul	x0, x7, x19
    2b1c: 8b000ea0     	add	x0, x21, x0, lsl #3
    2b20: 8b0c0c04     	add	x4, x0, x12, lsl #3
    2b24: 9100058c     	add	x12, x12, #1
    2b28: 4d40cc82     	ld1r.2d	{ v2 }, [x4]
    2b2c: 6e61dc41     	fmul.2d	v1, v2, v1
    2b30: 4e61d400     	fadd.2d	v0, v0, v1
    2b34: 17ffffef     	b	0x2af0 <_mech_compact_closed_v2+0x2af0>
    2b38: f84f03eb     	ldur	x11, [sp, #240]
    2b3c: eb1c017f     	cmp	x11, x28
    2b40: 54000123     	b.lo	0x2b64 <_mech_compact_closed_v2+0x2b64>
    2b44: 910008e7     	add	x7, x7, #2
    2b48: aa0f03f7     	mov	x23, x15
    2b4c: f80683e2     	stur	x2, [sp, #104]
    2b50: f90097e5     	str	x5, [sp, #296]
    2b54: f9009fea     	str	x10, [sp, #312]
    2b58: f900b3e3     	str	x3, [sp, #352]
    2b5c: f900cfe6     	str	x6, [sp, #408]
    2b60: 17fffa1f     	b	0x13dc <_mech_compact_closed_v2+0x13dc>
    2b64: cb0b0380     	sub	x0, x28, x11
    2b68: f100081f     	cmp	x0, #2
    2b6c: 54000342     	b.hs	0x2bd4 <_mech_compact_closed_v2+0x2bd4>
    2b70: f84f03ec     	ldur	x12, [sp, #240]
    2b74: 4eb01e12     	mov.16b	v18, v16
    2b78: 4eb01e13     	mov.16b	v19, v16
    2b7c: eb13019f     	cmp	x12, x19
    2b80: 540000e3     	b.lo	0x2b9c <_mech_compact_closed_v2+0x2b9c>
    2b84: 9b1c2ce4     	madd	x4, x7, x28, x11
    2b88: fc247b12     	str	d18, [x24, x4, lsl #3]
    2b8c: 8b1c0084     	add	x4, x4, x28
    2b90: fc247b13     	str	d19, [x24, x4, lsl #3]
    2b94: 9100056b     	add	x11, x11, #1
    2b98: 17ffffe9     	b	0x2b3c <_mech_compact_closed_v2+0x2b3c>
    2b9c: 8b0b0f64     	add	x4, x27, x11, lsl #3
    2ba0: 9b097d8d     	mul	x13, x12, x9
    2ba4: fc6d6883     	ldr	d3, [x4, x13]
    2ba8: 9b137ce4     	mul	x4, x7, x19
    2bac: 8b040ea4     	add	x4, x21, x4, lsl #3
    2bb0: 8b0c0c8d     	add	x13, x4, x12, lsl #3
    2bb4: fc6c7885     	ldr	d5, [x4, x12, lsl #3]
    2bb8: fc7379a4     	ldr	d4, [x13, x19, lsl #3]
    2bbc: 9100058c     	add	x12, x12, #1
    2bc0: 1e6308a5     	fmul	d5, d5, d3
    2bc4: 1e652a52     	fadd	d18, d18, d5
    2bc8: 1e630883     	fmul	d3, d4, d3
    2bcc: 1e632a73     	fadd	d19, d19, d3
    2bd0: 17ffffeb     	b	0x2b7c <_mech_compact_closed_v2+0x2b7c>
    2bd4: f84f03ec     	ldur	x12, [sp, #240]
    2bd8: 4eb11e20     	mov.16b	v0, v17
    2bdc: 4eb11e21     	mov.16b	v1, v17
    2be0: eb13019f     	cmp	x12, x19
    2be4: 54000123     	b.lo	0x2c08 <_mech_compact_closed_v2+0x2c08>
    2be8: 9b1c2cec     	madd	x12, x7, x28, x11
    2bec: d37df18d     	lsl	x13, x12, #3
    2bf0: 3cad6b01     	str	q1, [x24, x13]
    2bf4: 8b1c018c     	add	x12, x12, x28
    2bf8: d37df18c     	lsl	x12, x12, #3
    2bfc: 3cac6b00     	str	q0, [x24, x12]
    2c00: 9100096b     	add	x11, x11, #2
    2c04: 17ffffce     	b	0x2b3c <_mech_compact_closed_v2+0x2b3c>
    2c08: 8b0b0f6d     	add	x13, x27, x11, lsl #3
    2c0c: 9b097d8e     	mul	x14, x12, x9
    2c10: 3cee69b2     	ldr	q18, [x13, x14]
    2c14: 9b137ced     	mul	x13, x7, x19
    2c18: 8b0d0ead     	add	x13, x21, x13, lsl #3
    2c1c: 8b0c0dae     	add	x14, x13, x12, lsl #3
    2c20: 8b130dcd     	add	x13, x14, x19, lsl #3
    2c24: 9100058c     	add	x12, x12, #1
    2c28: 4d40cdd3     	ld1r.2d	{ v19 }, [x14]
    2c2c: 6e72de73     	fmul.2d	v19, v19, v18
    2c30: 4e73d421     	fadd.2d	v1, v1, v19
    2c34: 4d40cdb3     	ld1r.2d	{ v19 }, [x13]
    2c38: 6e72de72     	fmul.2d	v18, v19, v18
    2c3c: 4e72d400     	fadd.2d	v0, v0, v18
    2c40: 17ffffe8     	b	0x2be0 <_mech_compact_closed_v2+0x2be0>
    2c44: f84f03eb     	ldur	x11, [sp, #240]
    2c48: eb1c017f     	cmp	x11, x28
    2c4c: 54000123     	b.lo	0x2c70 <_mech_compact_closed_v2+0x2c70>
    2c50: 910010e7     	add	x7, x7, #4
    2c54: aa0f03f7     	mov	x23, x15
    2c58: f80683e2     	stur	x2, [sp, #104]
    2c5c: f90097e5     	str	x5, [sp, #296]
    2c60: f9009fea     	str	x10, [sp, #312]
    2c64: f900b3e3     	str	x3, [sp, #352]
    2c68: f900cfe6     	str	x6, [sp, #408]
    2c6c: 17fff9dc     	b	0x13dc <_mech_compact_closed_v2+0x13dc>
    2c70: cb0b0380     	sub	x0, x28, x11
    2c74: f100081f     	cmp	x0, #2
    2c78: 54000502     	b.hs	0x2d18 <_mech_compact_closed_v2+0x2d18>
    2c7c: f84f03f7     	ldur	x23, [sp, #240]
    2c80: 4eb01e03     	mov.16b	v3, v16
    2c84: 4eb01e04     	mov.16b	v4, v16
    2c88: 4eb01e05     	mov.16b	v5, v16
    2c8c: 4eb01e06     	mov.16b	v6, v16
    2c90: eb1302ff     	cmp	x23, x19
    2c94: 54000163     	b.lo	0x2cc0 <_mech_compact_closed_v2+0x2cc0>
    2c98: 9b1c2ce4     	madd	x4, x7, x28, x11
    2c9c: fc247b03     	str	d3, [x24, x4, lsl #3]
    2ca0: 8b1c0084     	add	x4, x4, x28
    2ca4: fc247b04     	str	d4, [x24, x4, lsl #3]
    2ca8: 8b1c0084     	add	x4, x4, x28
    2cac: fc247b05     	str	d5, [x24, x4, lsl #3]
    2cb0: 8b1c0080     	add	x0, x4, x28
    2cb4: fc207b06     	str	d6, [x24, x0, lsl #3]
    2cb8: 9100056b     	add	x11, x11, #1
    2cbc: 17ffffe3     	b	0x2c48 <_mech_compact_closed_v2+0x2c48>
    2cc0: 8b0b0f64     	add	x4, x27, x11, lsl #3
    2cc4: 9b097ee0     	mul	x0, x23, x9
    2cc8: fc606899     	ldr	d25, [x4, x0]
    2ccc: 9b137ce0     	mul	x0, x7, x19
    2cd0: 8b000eac     	add	x12, x21, x0, lsl #3
    2cd4: 8b170d84     	add	x4, x12, x23, lsl #3
    2cd8: fc77799b     	ldr	d27, [x12, x23, lsl #3]
    2cdc: 8b130c8c     	add	x12, x4, x19, lsl #3
    2ce0: fc73789c     	ldr	d28, [x4, x19, lsl #3]
    2ce4: 8b130d84     	add	x4, x12, x19, lsl #3
    2ce8: fc73799d     	ldr	d29, [x12, x19, lsl #3]
    2cec: fc73789a     	ldr	d26, [x4, x19, lsl #3]
    2cf0: 910006f7     	add	x23, x23, #1
    2cf4: 1e790b7b     	fmul	d27, d27, d25
    2cf8: 1e7b2863     	fadd	d3, d3, d27
    2cfc: 1e790b9b     	fmul	d27, d28, d25
    2d00: 1e7b2884     	fadd	d4, d4, d27
    2d04: 1e790bbb     	fmul	d27, d29, d25
    2d08: 1e7b28a5     	fadd	d5, d5, d27
    2d0c: 1e790b59     	fmul	d25, d26, d25
    2d10: 1e7928c6     	fadd	d6, d6, d25
    2d14: 17ffffdf     	b	0x2c90 <_mech_compact_closed_v2+0x2c90>
    2d18: f84f03f7     	ldur	x23, [sp, #240]
    2d1c: 4eb11e20     	mov.16b	v0, v17
    2d20: 4eb11e21     	mov.16b	v1, v17
    2d24: 4eb11e22     	mov.16b	v2, v17
    2d28: 4eb11e23     	mov.16b	v3, v17
    2d2c: eb1302ff     	cmp	x23, x19
    2d30: 540001e3     	b.lo	0x2d6c <_mech_compact_closed_v2+0x2d6c>
    2d34: 9b1c2ce4     	madd	x4, x7, x28, x11
    2d38: d37df080     	lsl	x0, x4, #3
    2d3c: 3ca06b03     	str	q3, [x24, x0]
    2d40: 8b1c0084     	add	x4, x4, x28
    2d44: d37df080     	lsl	x0, x4, #3
    2d48: 3ca06b02     	str	q2, [x24, x0]
    2d4c: 8b1c0084     	add	x4, x4, x28
    2d50: d37df080     	lsl	x0, x4, #3
    2d54: 3ca06b01     	str	q1, [x24, x0]
    2d58: 8b1c0080     	add	x0, x4, x28
    2d5c: d37df000     	lsl	x0, x0, #3
    2d60: 3ca06b00     	str	q0, [x24, x0]
    2d64: 9100096b     	add	x11, x11, #2
    2d68: 17ffffb8     	b	0x2c48 <_mech_compact_closed_v2+0x2c48>
    2d6c: 8b0b0f64     	add	x4, x27, x11, lsl #3
    2d70: 9b097ee0     	mul	x0, x23, x9
    2d74: 3ce06884     	ldr	q4, [x4, x0]
    2d78: 9b137ce0     	mul	x0, x7, x19
    2d7c: 8b000ea0     	add	x0, x21, x0, lsl #3
    2d80: 8b170c04     	add	x4, x0, x23, lsl #3
    2d84: 8b130c8e     	add	x14, x4, x19, lsl #3
    2d88: 8b130dcd     	add	x13, x14, x19, lsl #3
    2d8c: 8b130dac     	add	x12, x13, x19, lsl #3
    2d90: 910006f7     	add	x23, x23, #1
    2d94: 4d40cc85     	ld1r.2d	{ v5 }, [x4]
    2d98: 6e64dca5     	fmul.2d	v5, v5, v4
    2d9c: 4e65d463     	fadd.2d	v3, v3, v5
    2da0: 4d40cdc5     	ld1r.2d	{ v5 }, [x14]
    2da4: 6e64dca5     	fmul.2d	v5, v5, v4
    2da8: 4e65d442     	fadd.2d	v2, v2, v5
    2dac: 4d40cda5     	ld1r.2d	{ v5 }, [x13]
    2db0: 6e64dca5     	fmul.2d	v5, v5, v4
    2db4: 4e65d421     	fadd.2d	v1, v1, v5
    2db8: 4d40cd85     	ld1r.2d	{ v5 }, [x12]
    2dbc: 6e64dca4     	fmul.2d	v4, v5, v4
    2dc0: 4e64d400     	fadd.2d	v0, v0, v4
    2dc4: 17ffffda     	b	0x2d2c <_mech_compact_closed_v2+0x2d2c>
    2dc8: f940d7e1     	ldr	x1, [sp, #424]
    2dcc: 17fff8d8     	b	0x112c <_mech_compact_closed_v2+0x112c>
    2dd0: f94083e1     	ldr	x1, [sp, #256]
    2dd4: 14000046     	b	0x2eec <_mech_compact_closed_v2+0x2eec>
    2dd8: f94083e1     	ldr	x1, [sp, #256]
    2ddc: 14000044     	b	0x2eec <_mech_compact_closed_v2+0x2eec>
    2de0: f94083e1     	ldr	x1, [sp, #256]
    2de4: 14000042     	b	0x2eec <_mech_compact_closed_v2+0x2eec>
    2de8: f94083e1     	ldr	x1, [sp, #256]
    2dec: 14000040     	b	0x2eec <_mech_compact_closed_v2+0x2eec>
    2df0: f94083e1     	ldr	x1, [sp, #256]
    2df4: 1400003e     	b	0x2eec <_mech_compact_closed_v2+0x2eec>
    2df8: f94083e1     	ldr	x1, [sp, #256]
    2dfc: 1400003c     	b	0x2eec <_mech_compact_closed_v2+0x2eec>
    2e00: f94083e1     	ldr	x1, [sp, #256]
    2e04: 1400003a     	b	0x2eec <_mech_compact_closed_v2+0x2eec>
    2e08: f94083e1     	ldr	x1, [sp, #256]
    2e0c: 14000038     	b	0x2eec <_mech_compact_closed_v2+0x2eec>
    2e10: f94083e1     	ldr	x1, [sp, #256]
    2e14: 14000036     	b	0x2eec <_mech_compact_closed_v2+0x2eec>
    2e18: f94083e1     	ldr	x1, [sp, #256]
    2e1c: 14000034     	b	0x2eec <_mech_compact_closed_v2+0x2eec>
    2e20: f94083e1     	ldr	x1, [sp, #256]
    2e24: 14000032     	b	0x2eec <_mech_compact_closed_v2+0x2eec>
    2e28: f94083e1     	ldr	x1, [sp, #256]
    2e2c: 14000030     	b	0x2eec <_mech_compact_closed_v2+0x2eec>
    2e30: f94083e1     	ldr	x1, [sp, #256]
    2e34: 1400002e     	b	0x2eec <_mech_compact_closed_v2+0x2eec>
    2e38: f94083e1     	ldr	x1, [sp, #256]
    2e3c: 1400002c     	b	0x2eec <_mech_compact_closed_v2+0x2eec>
    2e40: d2800081     	mov	x1, #4
    2e44: 910703ff     	add	sp, sp, #448
    2e48: 6cc127e8     	ldp	d8, d9, [sp], #16
    2e4c: a8c153f3     	ldp	x19, x20, [sp], #16
    2e50: a8c15bf5     	ldp	x21, x22, [sp], #16
    2e54: a8c163f7     	ldp	x23, x24, [sp], #16
    2e58: a8c16bf9     	ldp	x25, x26, [sp], #16
    2e5c: a8c173fb     	ldp	x27, x28, [sp], #16
    2e60: a8c17bfd     	ldp	x29, x30, [sp], #16
    2e64: d65f0fff     	retab
    2e68: 14000017     	b	0x2ec4 <_mech_compact_closed_v2+0x2ec4>
    2e6c: f84e03e1     	ldur	x1, [sp, #224]
    2e70: 14000002     	b	0x2e78 <_mech_compact_closed_v2+0x2e78>
    2e74: f84e03e1     	ldur	x1, [sp, #224]
    2e78: 910703ff     	add	sp, sp, #448
    2e7c: 6cc127e8     	ldp	d8, d9, [sp], #16
    2e80: a8c153f3     	ldp	x19, x20, [sp], #16
    2e84: a8c15bf5     	ldp	x21, x22, [sp], #16
    2e88: a8c163f7     	ldp	x23, x24, [sp], #16
    2e8c: a8c16bf9     	ldp	x25, x26, [sp], #16
    2e90: a8c173fb     	ldp	x27, x28, [sp], #16
    2e94: a8c17bfd     	ldp	x29, x30, [sp], #16
    2e98: d65f0fff     	retab
    2e9c: d28000c1     	mov	x1, #6
    2ea0: 910703ff     	add	sp, sp, #448
    2ea4: 6cc127e8     	ldp	d8, d9, [sp], #16
    2ea8: a8c153f3     	ldp	x19, x20, [sp], #16
    2eac: a8c15bf5     	ldp	x21, x22, [sp], #16
    2eb0: a8c163f7     	ldp	x23, x24, [sp], #16
    2eb4: a8c16bf9     	ldp	x25, x26, [sp], #16
    2eb8: a8c173fb     	ldp	x27, x28, [sp], #16
    2ebc: a8c17bfd     	ldp	x29, x30, [sp], #16
    2ec0: d65f0fff     	retab
    2ec4: d28000a1     	mov	x1, #5
    2ec8: 910703ff     	add	sp, sp, #448
    2ecc: 6cc127e8     	ldp	d8, d9, [sp], #16
    2ed0: a8c153f3     	ldp	x19, x20, [sp], #16
    2ed4: a8c15bf5     	ldp	x21, x22, [sp], #16
    2ed8: a8c163f7     	ldp	x23, x24, [sp], #16
    2edc: a8c16bf9     	ldp	x25, x26, [sp], #16
    2ee0: a8c173fb     	ldp	x27, x28, [sp], #16
    2ee4: a8c17bfd     	ldp	x29, x30, [sp], #16
    2ee8: d65f0fff     	retab
    2eec: f94083e1     	ldr	x1, [sp, #256]
    2ef0: 910703ff     	add	sp, sp, #448
    2ef4: 6cc127e8     	ldp	d8, d9, [sp], #16
    2ef8: a8c153f3     	ldp	x19, x20, [sp], #16
    2efc: a8c15bf5     	ldp	x21, x22, [sp], #16
    2f00: a8c163f7     	ldp	x23, x24, [sp], #16
    2f04: a8c16bf9     	ldp	x25, x26, [sp], #16
    2f08: a8c173fb     	ldp	x27, x28, [sp], #16
    2f0c: a8c17bfd     	ldp	x29, x30, [sp], #16
    2f10: d65f0fff     	retab
    2f14: d2800041     	mov	x1, #2
    2f18: 910703ff     	add	sp, sp, #448
    2f1c: 6cc127e8     	ldp	d8, d9, [sp], #16
    2f20: a8c153f3     	ldp	x19, x20, [sp], #16
    2f24: a8c15bf5     	ldp	x21, x22, [sp], #16
    2f28: a8c163f7     	ldp	x23, x24, [sp], #16
    2f2c: a8c16bf9     	ldp	x25, x26, [sp], #16
    2f30: a8c173fb     	ldp	x27, x28, [sp], #16
    2f34: a8c17bfd     	ldp	x29, x30, [sp], #16
    2f38: d65f0fff     	retab
    2f3c: 0000c11f     	udf	#49439
    2f40: 0000c11f     	udf	#49439
