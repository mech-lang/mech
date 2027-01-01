
/private/tmp/mech-polybench-optimization/mvt-terminal-owner-release/full-selected/entry/mvt/original/entry.o:	file format mach-o arm64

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
      20: 6dbf37ec     	stp	d12, d13, [sp, #-16]!
      24: 6dbf27e8     	stp	d8, d9, [sp, #-16]!
      28: d10703ff     	sub	sp, sp, #448
      2c: f80603e0     	stur	x0, [sp, #96]
      30: f80683e2     	stur	x2, [sp, #104]
      34: f9400039     	ldr	x25, [x1]
      38: f9400429     	ldr	x9, [x1, #8]
      3c: f940082c     	ldr	x12, [x1, #16]
      40: f9400c38     	ldr	x24, [x1, #24]
      44: f9401037     	ldr	x23, [x1, #32]
      48: f9401428     	ldr	x8, [x1, #40]
      4c: f940182a     	ldr	x10, [x1, #48]
      50: f9401c2b     	ldr	x11, [x1, #56]
      54: f9402020     	ldr	x0, [x1, #64]
      58: f900cfe0     	str	x0, [sp, #408]
      5c: f9402423     	ldr	x3, [x1, #72]
      60: f9402822     	ldr	x2, [x1, #80]
      64: f9402c20     	ldr	x0, [x1, #88]
      68: f900c3e0     	str	x0, [sp, #384]
      6c: f940303c     	ldr	x28, [x1, #96]
      70: f940343a     	ldr	x26, [x1, #104]
      74: f9403825     	ldr	x5, [x1, #112]
      78: f9403c35     	ldr	x21, [x1, #120]
      7c: f9404036     	ldr	x22, [x1, #128]
      80: f9404434     	ldr	x20, [x1, #136]
      84: f9404826     	ldr	x6, [x1, #144]
      88: f9404c27     	ldr	x7, [x1, #152]
      8c: f9405020     	ldr	x0, [x1, #160]
      90: f900b3e0     	str	x0, [sp, #352]
      94: f9405424     	ldr	x4, [x1, #168]
      98: f900afe4     	str	x4, [sp, #344]
      9c: f9405820     	ldr	x0, [x1, #176]
      a0: f900abe0     	str	x0, [sp, #336]
      a4: f9405c20     	ldr	x0, [x1, #184]
      a8: f900a7e0     	str	x0, [sp, #328]
      ac: f9406033     	ldr	x19, [x1, #192]
      b0: f940642e     	ldr	x14, [x1, #200]
      b4: f940682f     	ldr	x15, [x1, #208]
      b8: f9406c24     	ldr	x4, [x1, #216]
      bc: f940703b     	ldr	x27, [x1, #224]
      c0: f940742d     	ldr	x13, [x1, #232]
      c4: 9b177f01     	mul	x1, x24, x23
      c8: 9bd77f00     	umulh	x0, x24, x23
      cc: f100001f     	cmp	x0, #0
      d0: 9a9f07e0     	cset	x0, ne
      d4: 53001c00     	uxtb	w0, w0
      d8: 7100001f     	cmp	w0, #0
      dc: 540166c1     	b.ne	0x2db4 <_mech_compact_closed_v2+0x2db4>
      e0: 92fe0000     	mov	x0, #1152921504606846975
      e4: eb09003f     	cmp	x1, x9
      e8: fa4c0122     	ccmp	x9, x12, #2, eq
      ec: f80783ec     	stur	x12, [sp, #120]
      f0: fa409122     	ccmp	x9, x0, #2, ls
      f4: 54016808     	b.hi	0x2df4 <_mech_compact_closed_v2+0x2df4>
      f8: d37df120     	lsl	x0, x9, #3
      fc: ab000320     	adds	x0, x25, x0
     100: 9a9f37e1     	cset	x1, hs
     104: f100013f     	cmp	x9, #0
     108: f900dfe9     	str	x9, [sp, #440]
     10c: 9a9f17e0     	cset	x0, eq
     110: f100033f     	cmp	x25, #0
     114: 9a9f07e9     	cset	x9, ne
     118: 2a090009     	orr	w9, w0, w9
     11c: 92400b20     	and	x0, x25, #0x7
     120: f100001f     	cmp	x0, #0
     124: 9a9f17e0     	cset	x0, eq
     128: 0a000129     	and	w9, w9, w0
     12c: 53001c20     	uxtb	w0, w1
     130: 7100001f     	cmp	w0, #0
     134: 9a9f17e0     	cset	x0, eq
     138: 0a000120     	and	w0, w9, w0
     13c: 53001c00     	uxtb	w0, w0
     140: b4016780     	cbz	x0, 0x2e30 <_mech_compact_closed_v2+0x2e30>
     144: f100011f     	cmp	x8, #0
     148: f900dbe8     	str	x8, [sp, #432]
     14c: 540001e0     	b.eq	0x188 <_mech_compact_closed_v2+0x188>
     150: f940dbe1     	ldr	x1, [sp, #432]
     154: f80703e5     	stur	x5, [sp, #112]
     158: f90097ed     	str	x13, [sp, #296]
     15c: f9009be4     	str	x4, [sp, #304]
     160: f9009fef     	str	x15, [sp, #312]
     164: f900a3ee     	str	x14, [sp, #320]
     168: f900b7e7     	str	x7, [sp, #360]
     16c: f900bbe6     	str	x6, [sp, #368]
     170: f900bff4     	str	x20, [sp, #376]
     174: f900c7e2     	str	x2, [sp, #392]
     178: f900cbe3     	str	x3, [sp, #400]
     17c: f900d3eb     	str	x11, [sp, #416]
     180: f900d7ea     	str	x10, [sp, #424]
     184: 140000bd     	b	0x478 <_mech_compact_closed_v2+0x478>
     188: 9b167ea1     	mul	x1, x21, x22
     18c: 9bd67ea0     	umulh	x0, x21, x22
     190: f100001f     	cmp	x0, #0
     194: 9a9f07e0     	cset	x0, ne
     198: 53001c00     	uxtb	w0, w0
     19c: 7100001f     	cmp	w0, #0
     1a0: 54016641     	b.ne	0x2e68 <_mech_compact_closed_v2+0x2e68>
     1a4: 92fe0000     	mov	x0, #1152921504606846975
     1a8: eb1a003f     	cmp	x1, x26
     1ac: fa450342     	ccmp	x26, x5, #2, eq
     1b0: f80703e5     	stur	x5, [sp, #112]
     1b4: fa409342     	ccmp	x26, x0, #2, ls
     1b8: 54016728     	b.hi	0x2e9c <_mech_compact_closed_v2+0x2e9c>
     1bc: d37df340     	lsl	x0, x26, #3
     1c0: ab000380     	adds	x0, x28, x0
     1c4: 9a9f37e1     	cset	x1, hs
     1c8: f100035f     	cmp	x26, #0
     1cc: 9a9f17e0     	cset	x0, eq
     1d0: f100039f     	cmp	x28, #0
     1d4: 9a9f07e5     	cset	x5, ne
     1d8: 2a050005     	orr	w5, w0, w5
     1dc: 92400b80     	and	x0, x28, #0x7
     1e0: f100001f     	cmp	x0, #0
     1e4: 9a9f17e0     	cset	x0, eq
     1e8: 0a0000a5     	and	w5, w5, w0
     1ec: 53001c20     	uxtb	w0, w1
     1f0: 7100001f     	cmp	w0, #0
     1f4: 9a9f17e0     	cset	x0, eq
     1f8: 0a0000a0     	and	w0, w5, w0
     1fc: 53001c00     	uxtb	w0, w0
     200: b4016660     	cbz	x0, 0x2ecc <_mech_compact_closed_v2+0x2ecc>
     204: f100029f     	cmp	x20, #0
     208: f900bff4     	str	x20, [sp, #376]
     20c: 54016781     	b.ne	0x2efc <_mech_compact_closed_v2+0x2efc>
     210: 9b1b7c81     	mul	x1, x4, x27
     214: 9bdb7c80     	umulh	x0, x4, x27
     218: f100001f     	cmp	x0, #0
     21c: 9a9f07e0     	cset	x0, ne
     220: 53001c00     	uxtb	w0, w0
     224: 7100001f     	cmp	w0, #0
     228: 54016801     	b.ne	0x2f28 <_mech_compact_closed_v2+0x2f28>
     22c: 92fe0000     	mov	x0, #1152921504606846975
     230: eb0e003f     	cmp	x1, x14
     234: fa4f01c2     	ccmp	x14, x15, #2, eq
     238: f9009fef     	str	x15, [sp, #312]
     23c: fa4091c2     	ccmp	x14, x0, #2, ls
     240: 540168a8     	b.hi	0x2f54 <_mech_compact_closed_v2+0x2f54>
     244: d37df1c5     	lsl	x5, x14, #3
     248: ab050265     	adds	x5, x19, x5
     24c: 9a9f37e5     	cset	x5, hs
     250: f10001df     	cmp	x14, #0
     254: f900a3ee     	str	x14, [sp, #320]
     258: 9a9f17e8     	cset	x8, eq
     25c: f100027f     	cmp	x19, #0
     260: 9a9f07e9     	cset	x9, ne
     264: 2a090108     	orr	w8, w8, w9
     268: 92400a69     	and	x9, x19, #0x7
     26c: f100013f     	cmp	x9, #0
     270: 9a9f17e9     	cset	x9, eq
     274: 0a090108     	and	w8, w8, w9
     278: 53001ca9     	uxtb	w9, w5
     27c: 7100013f     	cmp	w9, #0
     280: 9a9f17e9     	cset	x9, eq
     284: 0a090108     	and	w8, w8, w9
     288: 53001d08     	uxtb	w8, w8
     28c: b4016788     	cbz	x8, 0x2f7c <_mech_compact_closed_v2+0x2f7c>
     290: f10001bf     	cmp	x13, #0
     294: f90097ed     	str	x13, [sp, #296]
     298: 54016841     	b.ne	0x2fa0 <_mech_compact_closed_v2+0x2fa0>
     29c: 9b027c6c     	mul	x12, x3, x2
     2a0: 9bc27c6d     	umulh	x13, x3, x2
     2a4: f10001bf     	cmp	x13, #0
     2a8: 9a9f07e0     	cset	x0, ne
     2ac: 53001c0e     	uxtb	w14, w0
     2b0: 710001df     	cmp	w14, #0
     2b4: 54016861     	b.ne	0x2fc0 <_mech_compact_closed_v2+0x2fc0>
     2b8: 92fe0000     	mov	x0, #1152921504606846975
     2bc: eb0b019f     	cmp	x12, x11
     2c0: f940cfe1     	ldr	x1, [sp, #408]
     2c4: fa410162     	ccmp	x11, x1, #2, eq
     2c8: fa409162     	ccmp	x11, x0, #2, ls
     2cc: 540168a8     	b.hi	0x2fe0 <_mech_compact_closed_v2+0x2fe0>
     2d0: d37df160     	lsl	x0, x11, #3
     2d4: ab000140     	adds	x0, x10, x0
     2d8: 9a9f37e1     	cset	x1, hs
     2dc: f100017f     	cmp	x11, #0
     2e0: f900d3eb     	str	x11, [sp, #416]
     2e4: 9a9f17e0     	cset	x0, eq
     2e8: f100015f     	cmp	x10, #0
     2ec: 9a9f07e5     	cset	x5, ne
     2f0: 2a050005     	orr	w5, w0, w5
     2f4: 92400940     	and	x0, x10, #0x7
     2f8: f900d7ea     	str	x10, [sp, #424]
     2fc: f100001f     	cmp	x0, #0
     300: 9a9f17e0     	cset	x0, eq
     304: 0a0000a5     	and	w5, w5, w0
     308: 53001c20     	uxtb	w0, w1
     30c: 7100001f     	cmp	w0, #0
     310: 9a9f17e0     	cset	x0, eq
     314: 0a0000a0     	and	w0, w5, w0
     318: 53001c00     	uxtb	w0, w0
     31c: b4016720     	cbz	x0, 0x3000 <_mech_compact_closed_v2+0x3000>
     320: f940c3ec     	ldr	x12, [sp, #384]
     324: f100019f     	cmp	x12, #0
     328: 54016781     	b.ne	0x3018 <_mech_compact_closed_v2+0x3018>
     32c: f940afe0     	ldr	x0, [sp, #344]
     330: f940abe1     	ldr	x1, [sp, #336]
     334: 9b017c01     	mul	x1, x0, x1
     338: f940abe5     	ldr	x5, [sp, #336]
     33c: 9bc57c00     	umulh	x0, x0, x5
     340: f100001f     	cmp	x0, #0
     344: 9a9f07e0     	cset	x0, ne
     348: 53001c00     	uxtb	w0, w0
     34c: 7100001f     	cmp	w0, #0
     350: 54016701     	b.ne	0x3030 <_mech_compact_closed_v2+0x3030>
     354: 92fe0000     	mov	x0, #1152921504606846975
     358: eb07003f     	cmp	x1, x7
     35c: f940b3e9     	ldr	x9, [sp, #352]
     360: fa4900e2     	ccmp	x7, x9, #2, eq
     364: fa4090e2     	ccmp	x7, x0, #2, ls
     368: 54016708     	b.hi	0x3048 <_mech_compact_closed_v2+0x3048>
     36c: d37df0e0     	lsl	x0, x7, #3
     370: ab0000c0     	adds	x0, x6, x0
     374: 9a9f37e1     	cset	x1, hs
     378: f10000ff     	cmp	x7, #0
     37c: f900b7e7     	str	x7, [sp, #360]
     380: 9a9f17e0     	cset	x0, eq
     384: f10000df     	cmp	x6, #0
     388: 9a9f07e5     	cset	x5, ne
     38c: 2a050005     	orr	w5, w0, w5
     390: 924008c0     	and	x0, x6, #0x7
     394: f900bbe6     	str	x6, [sp, #368]
     398: f100001f     	cmp	x0, #0
     39c: 9a9f17e0     	cset	x0, eq
     3a0: 0a0000a5     	and	w5, w5, w0
     3a4: 53001c20     	uxtb	w0, w1
     3a8: 7100001f     	cmp	w0, #0
     3ac: 9a9f17e0     	cset	x0, eq
     3b0: 0a0000a0     	and	w0, w5, w0
     3b4: 53001c00     	uxtb	w0, w0
     3b8: b4016540     	cbz	x0, 0x3060 <_mech_compact_closed_v2+0x3060>
     3bc: f940a7e8     	ldr	x8, [sp, #328]
     3c0: f100011f     	cmp	x8, #0
     3c4: 54016561     	b.ne	0x3070 <_mech_compact_closed_v2+0x3070>
     3c8: f100031f     	cmp	x24, #0
     3cc: 540165a0     	b.eq	0x3080 <_mech_compact_closed_v2+0x3080>
     3d0: f10002ff     	cmp	x23, #0
     3d4: 540165e0     	b.eq	0x3090 <_mech_compact_closed_v2+0x3090>
     3d8: eb1702bf     	cmp	x21, x23
     3dc: 54016621     	b.ne	0x30a0 <_mech_compact_closed_v2+0x30a0>
     3e0: f10006df     	cmp	x22, #1
     3e4: 54016661     	b.ne	0x30b0 <_mech_compact_closed_v2+0x30b0>
     3e8: eb18007f     	cmp	x3, x24
     3ec: f900cbe3     	str	x3, [sp, #400]
     3f0: 54016681     	b.ne	0x30c0 <_mech_compact_closed_v2+0x30c0>
     3f4: f100045f     	cmp	x2, #1
     3f8: f900c7e2     	str	x2, [sp, #392]
     3fc: 54016681     	b.ne	0x30cc <_mech_compact_closed_v2+0x30cc>
     400: b2407fe5     	mov	x5, #4294967295
     404: eb05031f     	cmp	x24, x5
     408: 54016668     	b.hi	0x30d4 <_mech_compact_closed_v2+0x30d4>
     40c: eb18009f     	cmp	x4, x24
     410: f9009be4     	str	x4, [sp, #304]
     414: 540002a1     	b.ne	0x468 <_mech_compact_closed_v2+0x468>
     418: f100077f     	cmp	x27, #1
     41c: 54000261     	b.ne	0x468 <_mech_compact_closed_v2+0x468>
     420: f940afe2     	ldr	x2, [sp, #344]
     424: eb17005f     	cmp	x2, x23
     428: 54000201     	b.ne	0x468 <_mech_compact_closed_v2+0x468>
     42c: f940abe0     	ldr	x0, [sp, #336]
     430: f100041f     	cmp	x0, #1
     434: 540001a1     	b.ne	0x468 <_mech_compact_closed_v2+0x468>
     438: b2407fe0     	mov	x0, #4294967295
     43c: eb0002ff     	cmp	x23, x0
     440: 54000148     	b.hi	0x468 <_mech_compact_closed_v2+0x468>
     444: 90000003     	adrp	x3, 0x0 <_mech_compact_closed_v2+0x444>
		0000000000000444:  ARM64_RELOC_GOT_LOAD_PAGE21	_mech_compact_allocate_owned_inline_f64_output_pair
     448: f9400063     	ldr	x3, [x3]
		0000000000000448:  ARM64_RELOC_GOT_LOAD_PAGEOFF12	_mech_compact_allocate_owned_inline_f64_output_pair
     44c: f84603e0     	ldur	x0, [sp, #96]
     450: aa1803e1     	mov	x1, x24
     454: aa1703e2     	mov	x2, x23
     458: d63f0060     	blr	x3
     45c: f100001f     	cmp	x0, #0
     460: 5400e661     	b.ne	0x212c <_mech_compact_closed_v2+0x212c>
     464: 14000001     	b	0x468 <_mech_compact_closed_v2+0x468>
     468: f940dbe1     	ldr	x1, [sp, #432]
     46c: b5000061     	cbnz	x1, 0x478 <_mech_compact_closed_v2+0x478>
     470: f940c3e1     	ldr	x1, [sp, #384]
     474: 14000006     	b	0x48c <_mech_compact_closed_v2+0x48c>
     478: f9400020     	ldr	x0, [x1]
     47c: 91000400     	add	x0, x0, #1
     480: f9000020     	str	x0, [x1]
     484: f900dbe1     	str	x1, [sp, #432]
     488: f940c3e1     	ldr	x1, [sp, #384]
     48c: b5000081     	cbnz	x1, 0x49c <_mech_compact_closed_v2+0x49c>
     490: f900c3e1     	str	x1, [sp, #384]
     494: f940bfe1     	ldr	x1, [sp, #376]
     498: 14000006     	b	0x4b0 <_mech_compact_closed_v2+0x4b0>
     49c: f9400020     	ldr	x0, [x1]
     4a0: 91000400     	add	x0, x0, #1
     4a4: f9000020     	str	x0, [x1]
     4a8: f900c3e1     	str	x1, [sp, #384]
     4ac: f940bfe1     	ldr	x1, [sp, #376]
     4b0: b5000081     	cbnz	x1, 0x4c0 <_mech_compact_closed_v2+0x4c0>
     4b4: f900bfe1     	str	x1, [sp, #376]
     4b8: f940a7e1     	ldr	x1, [sp, #328]
     4bc: 14000006     	b	0x4d4 <_mech_compact_closed_v2+0x4d4>
     4c0: f9400020     	ldr	x0, [x1]
     4c4: 91000400     	add	x0, x0, #1
     4c8: f9000020     	str	x0, [x1]
     4cc: f900bfe1     	str	x1, [sp, #376]
     4d0: f940a7e1     	ldr	x1, [sp, #328]
     4d4: b5000081     	cbnz	x1, 0x4e4 <_mech_compact_closed_v2+0x4e4>
     4d8: f900a7e1     	str	x1, [sp, #328]
     4dc: f94097e1     	ldr	x1, [sp, #296]
     4e0: 14000006     	b	0x4f8 <_mech_compact_closed_v2+0x4f8>
     4e4: f9400020     	ldr	x0, [x1]
     4e8: 91000400     	add	x0, x0, #1
     4ec: f9000020     	str	x0, [x1]
     4f0: f900a7e1     	str	x1, [sp, #328]
     4f4: f94097e1     	ldr	x1, [sp, #296]
     4f8: b5000061     	cbnz	x1, 0x504 <_mech_compact_closed_v2+0x504>
     4fc: f90097e1     	str	x1, [sp, #296]
     500: 14000005     	b	0x514 <_mech_compact_closed_v2+0x514>
     504: f9400020     	ldr	x0, [x1]
     508: 91000400     	add	x0, x0, #1
     50c: f9000020     	str	x0, [x1]
     510: f90097e1     	str	x1, [sp, #296]
     514: 9b177f01     	mul	x1, x24, x23
     518: 9bd77f00     	umulh	x0, x24, x23
     51c: f100001f     	cmp	x0, #0
     520: 9a9f07e2     	cset	x2, ne
     524: 52928060     	mov	w0, #37891
     528: 72a00020     	movk	w0, #1, lsl #16
     52c: 53001c42     	uxtb	w2, w2
     530: 7100005f     	cmp	w2, #0
     534: 54016801     	b.ne	0x3234 <_mech_compact_closed_v2+0x3234>
     538: f940dfe2     	ldr	x2, [sp, #440]
     53c: eb02003f     	cmp	x1, x2
     540: 9a9f17e0     	cset	x0, eq
     544: f84783e1     	ldur	x1, [sp, #120]
     548: eb01005f     	cmp	x2, x1
     54c: 9a9f87e1     	cset	x1, ls
     550: 0a010000     	and	w0, w0, w1
     554: f90093e1     	str	x1, [sp, #288]
     558: 92fe0001     	mov	x1, #1152921504606846975
     55c: 92fe0003     	mov	x3, #1152921504606846975
     560: eb03005f     	cmp	x2, x3
     564: 9a9f87e4     	cset	x4, ls
     568: 0a040003     	and	w3, w0, w4
     56c: f9008be4     	str	x4, [sp, #272]
     570: 52928060     	mov	w0, #37891
     574: 72a00020     	movk	w0, #1, lsl #16
     578: 53001c63     	uxtb	w3, w3
     57c: b40165c3     	cbz	x3, 0x3234 <_mech_compact_closed_v2+0x3234>
     580: d2800060     	mov	x0, #3
     584: f90087e0     	str	x0, [sp, #264]
     588: d37df040     	lsl	x0, x2, #3
     58c: ab000323     	adds	x3, x25, x0
     590: f90083e0     	str	x0, [sp, #256]
     594: 9a9f37e0     	cset	x0, hs
     598: d2800003     	mov	x3, #0
     59c: f80f83e3     	stur	x3, [sp, #248]
     5a0: f100005f     	cmp	x2, #0
     5a4: 9a9f17e2     	cset	x2, eq
     5a8: f100033f     	cmp	x25, #0
     5ac: 9a9f07e3     	cset	x3, ne
     5b0: 2a030042     	orr	w2, w2, w3
     5b4: 92400b23     	and	x3, x25, #0x7
     5b8: f100007f     	cmp	x3, #0
     5bc: 9a9f17e3     	cset	x3, eq
     5c0: 0a030042     	and	w2, w2, w3
     5c4: 53001c00     	uxtb	w0, w0
     5c8: 7100001f     	cmp	w0, #0
     5cc: 9a9f17e3     	cset	x3, eq
     5d0: 0a030043     	and	w3, w2, w3
     5d4: f80f03e2     	stur	x2, [sp, #240]
     5d8: 52928060     	mov	w0, #37891
     5dc: 72a00020     	movk	w0, #1, lsl #16
     5e0: 53001c62     	uxtb	w2, w3
     5e4: b4016282     	cbz	x2, 0x3234 <_mech_compact_closed_v2+0x3234>
     5e8: 9b167ea2     	mul	x2, x21, x22
     5ec: 9bd67ea3     	umulh	x3, x21, x22
     5f0: f100007f     	cmp	x3, #0
     5f4: 9a9f07e5     	cset	x5, ne
     5f8: 52928060     	mov	w0, #37891
     5fc: 72a00020     	movk	w0, #1, lsl #16
     600: 53001ca3     	uxtb	w3, w5
     604: 7100007f     	cmp	w3, #0
     608: 54016161     	b.ne	0x3234 <_mech_compact_closed_v2+0x3234>
     60c: 52928060     	mov	w0, #37891
     610: 72a00020     	movk	w0, #1, lsl #16
     614: eb1a005f     	cmp	x2, x26
     618: f84703eb     	ldur	x11, [sp, #112]
     61c: fa4b0342     	ccmp	x26, x11, #2, eq
     620: fa419342     	ccmp	x26, x1, #2, ls
     624: f9008fe1     	str	x1, [sp, #280]
     628: 54016068     	b.hi	0x3234 <_mech_compact_closed_v2+0x3234>
     62c: d37df34b     	lsl	x11, x26, #3
     630: ab0b038a     	adds	x10, x28, x11
     634: 9a9f37ec     	cset	x12, hs
     638: f100035f     	cmp	x26, #0
     63c: 9a9f17ed     	cset	x13, eq
     640: f100039f     	cmp	x28, #0
     644: 9a9f07ee     	cset	x14, ne
     648: 2a0e01ad     	orr	w13, w13, w14
     64c: 92400b8e     	and	x14, x28, #0x7
     650: f10001df     	cmp	x14, #0
     654: 9a9f17ee     	cset	x14, eq
     658: 0a0e01ae     	and	w14, w13, w14
     65c: 53001d8d     	uxtb	w13, w12
     660: 710001bf     	cmp	w13, #0
     664: 9a9f17e0     	cset	x0, eq
     668: 0a0001cf     	and	w15, w14, w0
     66c: 52928060     	mov	w0, #37891
     670: 72a00020     	movk	w0, #1, lsl #16
     674: 53001def     	uxtb	w15, w15
     678: b4015def     	cbz	x15, 0x3234 <_mech_compact_closed_v2+0x3234>
     67c: 52928060     	mov	w0, #37891
     680: 72a00020     	movk	w0, #1, lsl #16
     684: eb1502ff     	cmp	x23, x21
     688: 54015d61     	b.ne	0x3234 <_mech_compact_closed_v2+0x3234>
     68c: 9b167f14     	mul	x20, x24, x22
     690: 9bd67f00     	umulh	x0, x24, x22
     694: f100001f     	cmp	x0, #0
     698: 9a9f07e1     	cset	x1, ne
     69c: 52928060     	mov	w0, #37891
     6a0: 72a00020     	movk	w0, #1, lsl #16
     6a4: 53001c21     	uxtb	w1, w1
     6a8: 7100003f     	cmp	w1, #0
     6ac: 54015c41     	b.ne	0x3234 <_mech_compact_closed_v2+0x3234>
     6b0: d2800101     	mov	x1, #8
     6b4: f80e83e1     	stur	x1, [sp, #232]
     6b8: 9100c3e5     	add	x5, sp, #48
     6bc: f80e03e5     	stur	x5, [sp, #224]
     6c0: 90000006     	adrp	x6, 0x0 <_mech_compact_closed_v2+0x6c0>
		00000000000006c0:  ARM64_RELOC_GOT_LOAD_PAGE21	_mech_compact_allocate
     6c4: f94000c6     	ldr	x6, [x6]
		00000000000006c4:  ARM64_RELOC_GOT_LOAD_PAGEOFF12	_mech_compact_allocate
     6c8: f84603e0     	ldur	x0, [sp, #96]
     6cc: aa1403e1     	mov	x1, x20
     6d0: f84e83e2     	ldur	x2, [sp, #232]
     6d4: f84e83e3     	ldur	x3, [sp, #232]
     6d8: f84f83e4     	ldur	x4, [sp, #248]
     6dc: d63f00c0     	blr	x6
     6e0: b5015aa0     	cbnz	x0, 0x3234 <_mech_compact_closed_v2+0x3234>
     6e4: f84303f5     	ldur	x21, [sp, #48]
     6e8: f84403e0     	ldur	x0, [sp, #64]
     6ec: f80d83e0     	stur	x0, [sp, #216]
     6f0: f84583e1     	ldur	x1, [sp, #88]
     6f4: f100029f     	cmp	x20, #0
     6f8: 54000120     	b.eq	0x71c <_mech_compact_closed_v2+0x71c>
     6fc: b4015b36     	cbz	x22, 0x3260 <_mech_compact_closed_v2+0x3260>
     700: 9ad60a87     	udiv	x7, x20, x22
     704: 0f00041e     	movi.2s	v30, #0
     708: d37df2c9     	lsl	x9, x22, #3
     70c: 4f00e41f     	movi.16b	v31, #0
     710: f84f83ea     	ldur	x10, [sp, #248]
     714: eb07015f     	cmp	x10, x7
     718: 5400b343     	b.lo	0x1d80 <_mech_compact_closed_v2+0x1d80>
     71c: b5000081     	cbnz	x1, 0x72c <_mech_compact_closed_v2+0x72c>
     720: f80d03e1     	stur	x1, [sp, #208]
     724: f940bfe1     	ldr	x1, [sp, #376]
     728: 14000006     	b	0x740 <_mech_compact_closed_v2+0x740>
     72c: f9400020     	ldr	x0, [x1]
     730: 91000400     	add	x0, x0, #1
     734: f9000020     	str	x0, [x1]
     738: f80d03e1     	stur	x1, [sp, #208]
     73c: f940bfe1     	ldr	x1, [sp, #376]
     740: b4000141     	cbz	x1, 0x768 <_mech_compact_closed_v2+0x768>
     744: f9400020     	ldr	x0, [x1]
     748: d1000400     	sub	x0, x0, #1
     74c: f9000020     	str	x0, [x1]
     750: b50000c0     	cbnz	x0, 0x768 <_mech_compact_closed_v2+0x768>
     754: 90000002     	adrp	x2, 0x0 <_mech_compact_closed_v2+0x754>
		0000000000000754:  ARM64_RELOC_GOT_LOAD_PAGE21	_mech_compact_free
     758: f9400042     	ldr	x2, [x2]
		0000000000000758:  ARM64_RELOC_GOT_LOAD_PAGEOFF12	_mech_compact_free
     75c: f84603e0     	ldur	x0, [sp, #96]
     760: d63f0040     	blr	x2
     764: b5015680     	cbnz	x0, 0x3234 <_mech_compact_closed_v2+0x3234>
     768: f940cbe1     	ldr	x1, [sp, #400]
     76c: f940c7e2     	ldr	x2, [sp, #392]
     770: 9b027c23     	mul	x3, x1, x2
     774: 9bc27c20     	umulh	x0, x1, x2
     778: f100001f     	cmp	x0, #0
     77c: 9a9f07e4     	cset	x4, ne
     780: 52928060     	mov	w0, #37891
     784: 72a00020     	movk	w0, #1, lsl #16
     788: 53001c84     	uxtb	w4, w4
     78c: 7100009f     	cmp	w4, #0
     790: 54014a61     	b.ne	0x30dc <_mech_compact_closed_v2+0x30dc>
     794: 52928060     	mov	w0, #37891
     798: 72a00020     	movk	w0, #1, lsl #16
     79c: f940d3e6     	ldr	x6, [sp, #416]
     7a0: eb06007f     	cmp	x3, x6
     7a4: f940cfe3     	ldr	x3, [sp, #408]
     7a8: fa4300c2     	ccmp	x6, x3, #2, eq
     7ac: f9408feb     	ldr	x11, [sp, #280]
     7b0: fa4b90c2     	ccmp	x6, x11, #2, ls
     7b4: 54014988     	b.hi	0x30e4 <_mech_compact_closed_v2+0x30e4>
     7b8: d37df0c0     	lsl	x0, x6, #3
     7bc: f940d7ea     	ldr	x10, [sp, #424]
     7c0: ab000140     	adds	x0, x10, x0
     7c4: 9a9f37e0     	cset	x0, hs
     7c8: f10000df     	cmp	x6, #0
     7cc: 9a9f17e3     	cset	x3, eq
     7d0: f100015f     	cmp	x10, #0
     7d4: 9a9f07e4     	cset	x4, ne
     7d8: 2a040063     	orr	w3, w3, w4
     7dc: 92400944     	and	x4, x10, #0x7
     7e0: f100009f     	cmp	x4, #0
     7e4: 9a9f17e4     	cset	x4, eq
     7e8: 0a040063     	and	w3, w3, w4
     7ec: 53001c00     	uxtb	w0, w0
     7f0: 7100001f     	cmp	w0, #0
     7f4: 9a9f17e0     	cset	x0, eq
     7f8: 0a000063     	and	w3, w3, w0
     7fc: 52928060     	mov	w0, #37891
     800: 72a00020     	movk	w0, #1, lsl #16
     804: 53001c63     	uxtb	w3, w3
     808: b4014723     	cbz	x3, 0x30ec <_mech_compact_closed_v2+0x30ec>
     80c: 9b167f03     	mul	x3, x24, x22
     810: 9bd67f00     	umulh	x0, x24, x22
     814: f100001f     	cmp	x0, #0
     818: 9a9f07e4     	cset	x4, ne
     81c: 52928060     	mov	w0, #37891
     820: 72a00020     	movk	w0, #1, lsl #16
     824: 53001c84     	uxtb	w4, w4
     828: 7100009f     	cmp	w4, #0
     82c: 54014641     	b.ne	0x30f4 <_mech_compact_closed_v2+0x30f4>
     830: 52928060     	mov	w0, #37891
     834: 72a00020     	movk	w0, #1, lsl #16
     838: eb14007f     	cmp	x3, x20
     83c: f84d83e3     	ldur	x3, [sp, #216]
     840: fa430282     	ccmp	x20, x3, #2, eq
     844: fa4b9282     	ccmp	x20, x11, #2, ls
     848: 540145a8     	b.hi	0x30fc <_mech_compact_closed_v2+0x30fc>
     84c: d37df288     	lsl	x8, x20, #3
     850: ab0802a7     	adds	x7, x21, x8
     854: 9a9f37e9     	cset	x9, hs
     858: f100029f     	cmp	x20, #0
     85c: 9a9f17ea     	cset	x10, eq
     860: f10002bf     	cmp	x21, #0
     864: 9a9f07eb     	cset	x11, ne
     868: 2a0b014a     	orr	w10, w10, w11
     86c: 92400aab     	and	x11, x21, #0x7
     870: f100017f     	cmp	x11, #0
     874: 9a9f17eb     	cset	x11, eq
     878: 0a0b014b     	and	w11, w10, w11
     87c: 53001d2a     	uxtb	w10, w9
     880: 7100015f     	cmp	w10, #0
     884: 9a9f17ed     	cset	x13, eq
     888: 0a0d016c     	and	w12, w11, w13
     88c: 52928060     	mov	w0, #37891
     890: 72a00020     	movk	w0, #1, lsl #16
     894: 53001d8c     	uxtb	w12, w12
     898: b401436c     	cbz	x12, 0x3104 <_mech_compact_closed_v2+0x3104>
     89c: eb18003f     	cmp	x1, x24
     8a0: 9a9f17ef     	cset	x15, eq
     8a4: d2800020     	mov	x0, #1
     8a8: f80c83e0     	stur	x0, [sp, #200]
     8ac: f100043f     	cmp	x1, #1
     8b0: 9a9f17fc     	cset	x28, eq
     8b4: f100071f     	cmp	x24, #1
     8b8: 9a9f17e3     	cset	x3, eq
     8bc: 2a030380     	orr	w0, w28, w3
     8c0: f80703e3     	stur	x3, [sp, #112]
     8c4: 2a0001e3     	orr	w3, w15, w0
     8c8: 52928060     	mov	w0, #37891
     8cc: 72a00020     	movk	w0, #1, lsl #16
     8d0: 53001c63     	uxtb	w3, w3
     8d4: b40141c3     	cbz	x3, 0x310c <_mech_compact_closed_v2+0x310c>
     8d8: f100043f     	cmp	x1, #1
     8dc: 9a810303     	csel	x3, x24, x1, eq
     8e0: 52928060     	mov	w0, #37891
     8e4: 72a00020     	movk	w0, #1, lsl #16
     8e8: b2407fe1     	mov	x1, #4294967295
     8ec: eb01007f     	cmp	x3, x1
     8f0: 54014128     	b.hi	0x3114 <_mech_compact_closed_v2+0x3114>
     8f4: eb16005f     	cmp	x2, x22
     8f8: 9a9f17e0     	cset	x0, eq
     8fc: f100045f     	cmp	x2, #1
     900: 9a9f17f4     	cset	x20, eq
     904: f10006df     	cmp	x22, #1
     908: 9a9f17fa     	cset	x26, eq
     90c: 2a1a0281     	orr	w1, w20, w26
     910: 2a010001     	orr	w1, w0, w1
     914: 52928060     	mov	w0, #37891
     918: 72a00020     	movk	w0, #1, lsl #16
     91c: 53001c21     	uxtb	w1, w1
     920: b4013fe1     	cbz	x1, 0x311c <_mech_compact_closed_v2+0x311c>
     924: f100045f     	cmp	x2, #1
     928: 9a8202c1     	csel	x1, x22, x2, eq
     92c: 52928060     	mov	w0, #37891
     930: 72a00020     	movk	w0, #1, lsl #16
     934: b2407fe2     	mov	x2, #4294967295
     938: eb02003f     	cmp	x1, x2
     93c: 54013f48     	b.hi	0x3124 <_mech_compact_closed_v2+0x3124>
     940: 9b017c60     	mul	x0, x3, x1
     944: f80b03e0     	stur	x0, [sp, #176]
     948: 9bc17c60     	umulh	x0, x3, x1
     94c: f80b83e1     	stur	x1, [sp, #184]
     950: f80c03e3     	stur	x3, [sp, #192]
     954: f100001f     	cmp	x0, #0
     958: 9a9f07e1     	cset	x1, ne
     95c: 52928060     	mov	w0, #37891
     960: 72a00020     	movk	w0, #1, lsl #16
     964: 53001c21     	uxtb	w1, w1
     968: 7100003f     	cmp	w1, #0
     96c: 54013e01     	b.ne	0x312c <_mech_compact_closed_v2+0x312c>
     970: 90000006     	adrp	x6, 0x0 <_mech_compact_closed_v2+0x970>
		0000000000000970:  ARM64_RELOC_GOT_LOAD_PAGE21	_mech_compact_allocate
     974: f94000c6     	ldr	x6, [x6]
		0000000000000974:  ARM64_RELOC_GOT_LOAD_PAGEOFF12	_mech_compact_allocate
     978: f84603e0     	ldur	x0, [sp, #96]
     97c: f84b03e1     	ldur	x1, [sp, #176]
     980: f84e83e2     	ldur	x2, [sp, #232]
     984: f84e83e3     	ldur	x3, [sp, #232]
     988: f84f83e4     	ldur	x4, [sp, #248]
     98c: f84e03e5     	ldur	x5, [sp, #224]
     990: d63f00c0     	blr	x6
     994: b5013d00     	cbnz	x0, 0x3134 <_mech_compact_closed_v2+0x3134>
     998: f84303e6     	ldur	x6, [sp, #48]
     99c: f84403e0     	ldur	x0, [sp, #64]
     9a0: f80a03e0     	stur	x0, [sp, #160]
     9a4: f84583e0     	ldur	x0, [sp, #88]
     9a8: 0a140381     	and	w1, w28, w20
     9ac: 52800005     	mov	w5, #0
     9b0: 53001c21     	uxtb	w1, w1
     9b4: b50000a1     	cbnz	x1, 0x9c8 <_mech_compact_closed_v2+0x9c8>
     9b8: f84703e3     	ldur	x3, [sp, #112]
     9bc: f84f83ec     	ldur	x12, [sp, #248]
     9c0: f940d7ee     	ldr	x14, [sp, #424]
     9c4: 14000005     	b	0x9d8 <_mech_compact_closed_v2+0x9d8>
     9c8: f940d7ee     	ldr	x14, [sp, #424]
     9cc: f94001cc     	ldr	x12, [x14]
     9d0: 52800025     	mov	w5, #1
     9d4: f84703e3     	ldur	x3, [sp, #112]
     9d8: 0a1a0061     	and	w1, w3, w26
     9dc: 5280000a     	mov	w10, #0
     9e0: 53001c21     	uxtb	w1, w1
     9e4: b50000a1     	cbnz	x1, 0x9f8 <_mech_compact_closed_v2+0x9f8>
     9e8: f84f83e1     	ldur	x1, [sp, #248]
     9ec: f940cbe2     	ldr	x2, [sp, #400]
     9f0: f84c03e4     	ldur	x4, [sp, #192]
     9f4: 14000005     	b	0xa08 <_mech_compact_closed_v2+0xa08>
     9f8: f94002a1     	ldr	x1, [x21]
     9fc: 5280002a     	mov	w10, #1
     a00: f940cbe2     	ldr	x2, [sp, #400]
     a04: f84c03e4     	ldur	x4, [sp, #192]
     a08: eb04005f     	cmp	x2, x4
     a0c: 9a9f17e2     	cset	x2, eq
     a10: f940c7e3     	ldr	x3, [sp, #392]
     a14: f84b83e7     	ldur	x7, [sp, #184]
     a18: eb07007f     	cmp	x3, x7
     a1c: 9a9f17e3     	cset	x3, eq
     a20: 0a030048     	and	w8, w2, w3
     a24: 0a140043     	and	w3, w2, w20
     a28: d2800042     	mov	x2, #2
     a2c: 72001c7f     	tst	w3, #0xff
     a30: f94087e3     	ldr	x3, [sp, #264]
     a34: 9a831049     	csel	x9, x2, x3, ne
     a38: 72001cbf     	tst	w5, #0xff
     a3c: f84f83eb     	ldur	x11, [sp, #248]
     a40: 9a891165     	csel	x5, x11, x9, ne
     a44: 72001d1f     	tst	w8, #0xff
     a48: f84c83ef     	ldur	x15, [sp, #200]
     a4c: 9a8511e9     	csel	x9, x15, x5, ne
     a50: f100093f     	cmp	x9, #2
     a54: 9a9f17e5     	cset	x5, eq
     a58: f100013f     	cmp	x9, #0
     a5c: 9a9f17e8     	cset	x8, eq
     a60: 2a0800a5     	orr	w5, w5, w8
     a64: 53001ca5     	uxtb	w5, w5
     a68: b5000ee5     	cbnz	x5, 0xc44 <_mech_compact_closed_v2+0xc44>
     a6c: eb04031f     	cmp	x24, x4
     a70: 9a9f17e8     	cset	x8, eq
     a74: eb0702df     	cmp	x22, x7
     a78: 9a9f17e5     	cset	x5, eq
     a7c: 0a050105     	and	w5, w8, w5
     a80: 0a1a0108     	and	w8, w8, w26
     a84: 72001d1f     	tst	w8, #0xff
     a88: 9a831048     	csel	x8, x2, x3, ne
     a8c: 72001d5f     	tst	w10, #0xff
     a90: f84f83ea     	ldur	x10, [sp, #248]
     a94: 9a881148     	csel	x8, x10, x8, ne
     a98: 72001cbf     	tst	w5, #0xff
     a9c: 9a8811e5     	csel	x5, x15, x8, ne
     aa0: f10008bf     	cmp	x5, #2
     aa4: 9a9f17e8     	cset	x8, eq
     aa8: f10000bf     	cmp	x5, #0
     aac: 9a9f17ea     	cset	x10, eq
     ab0: 2a0a0108     	orr	w8, w8, w10
     ab4: 53001d08     	uxtb	w8, w8
     ab8: b5000628     	cbnz	x8, 0xb7c <_mech_compact_closed_v2+0xb7c>
     abc: f84b03e1     	ldur	x1, [sp, #176]
     ac0: f84f83e8     	ldur	x8, [sp, #248]
     ac4: eb01011f     	cmp	x8, x1
     ac8: 54000103     	b.lo	0xae8 <_mech_compact_closed_v2+0xae8>
     acc: f80903e2     	stur	x2, [sp, #144]
     ad0: f80a83e6     	stur	x6, [sp, #168]
     ad4: f80b83e7     	stur	x7, [sp, #184]
     ad8: f80c03e4     	stur	x4, [sp, #192]
     adc: f80c83ef     	stur	x15, [sp, #200]
     ae0: f90087e3     	str	x3, [sp, #264]
     ae4: 140000a6     	b	0xd7c <_mech_compact_closed_v2+0xd7c>
     ae8: f84f83ed     	ldur	x13, [sp, #248]
     aec: cb0d00ea     	sub	x10, x7, x13
     af0: f100095f     	cmp	x10, #2
     af4: 54000242     	b.hs	0xb3c <_mech_compact_closed_v2+0xb3c>
     af8: eb0701bf     	cmp	x13, x7
     afc: 540001a2     	b.hs	0xb30 <_mech_compact_closed_v2+0xb30>
     b00: f100053f     	cmp	x9, #1
     b04: f84f83e1     	ldur	x1, [sp, #248]
     b08: 9a81010a     	csel	x10, x8, x1, eq
     b0c: 8b0a0dca     	add	x10, x14, x10, lsl #3
     b10: fc6d7950     	ldr	d16, [x10, x13, lsl #3]
     b14: f10004bf     	cmp	x5, #1
     b18: 9a81010a     	csel	x10, x8, x1, eq
     b1c: 8b0a0eaa     	add	x10, x21, x10, lsl #3
     b20: fc6d7951     	ldr	d17, [x10, x13, lsl #3]
     b24: 1e712a10     	fadd	d16, d16, d17
     b28: 8b080cca     	add	x10, x6, x8, lsl #3
     b2c: fc2d7950     	str	d16, [x10, x13, lsl #3]
     b30: 8b070108     	add	x8, x8, x7
     b34: f84b03e1     	ldur	x1, [sp, #176]
     b38: 17ffffe3     	b	0xac4 <_mech_compact_closed_v2+0xac4>
     b3c: f100053f     	cmp	x9, #1
     b40: f84f83e1     	ldur	x1, [sp, #248]
     b44: 9a810101     	csel	x1, x8, x1, eq
     b48: 8b010dca     	add	x10, x14, x1, lsl #3
     b4c: d37df1a1     	lsl	x1, x13, #3
     b50: 3ce16950     	ldr	q16, [x10, x1]
     b54: f10004bf     	cmp	x5, #1
     b58: f84f83ea     	ldur	x10, [sp, #248]
     b5c: 9a8a010a     	csel	x10, x8, x10, eq
     b60: 8b0a0eaa     	add	x10, x21, x10, lsl #3
     b64: 3ce16951     	ldr	q17, [x10, x1]
     b68: 4e71d610     	fadd.2d	v16, v16, v17
     b6c: 8b080cca     	add	x10, x6, x8, lsl #3
     b70: 3ca16950     	str	q16, [x10, x1]
     b74: 910009ad     	add	x13, x13, #2
     b78: 17ffffdd     	b	0xaec <_mech_compact_closed_v2+0xaec>
     b7c: f84f83e8     	ldur	x8, [sp, #248]
     b80: f84f83ea     	ldur	x10, [sp, #248]
     b84: f84b03eb     	ldur	x11, [sp, #176]
     b88: f84b03eb     	ldur	x11, [sp, #176]
     b8c: eb0b015f     	cmp	x10, x11
     b90: 54000103     	b.lo	0xbb0 <_mech_compact_closed_v2+0xbb0>
     b94: f80903e2     	stur	x2, [sp, #144]
     b98: f80a83e6     	stur	x6, [sp, #168]
     b9c: f80b83e7     	stur	x7, [sp, #184]
     ba0: f80c03e4     	stur	x4, [sp, #192]
     ba4: f80c83ef     	stur	x15, [sp, #200]
     ba8: f90087e3     	str	x3, [sp, #264]
     bac: 14000074     	b	0xd7c <_mech_compact_closed_v2+0xd7c>
     bb0: f10008bf     	cmp	x5, #2
     bb4: 54000060     	b.eq	0xbc0 <_mech_compact_closed_v2+0xbc0>
     bb8: aa0103ec     	mov	x12, x1
     bbc: 14000002     	b	0xbc4 <_mech_compact_closed_v2+0xbc4>
     bc0: f8687aac     	ldr	x12, [x21, x8, lsl #3]
     bc4: f84f83eb     	ldur	x11, [sp, #248]
     bc8: cb0b00ed     	sub	x13, x7, x11
     bcc: f10009bf     	cmp	x13, #2
     bd0: 54000202     	b.hs	0xc10 <_mech_compact_closed_v2+0xc10>
     bd4: eb07017f     	cmp	x11, x7
     bd8: 54000142     	b.hs	0xc00 <_mech_compact_closed_v2+0xc00>
     bdc: f100053f     	cmp	x9, #1
     be0: f84f83ed     	ldur	x13, [sp, #248]
     be4: 9a8d014d     	csel	x13, x10, x13, eq
     be8: 8b0d0dcd     	add	x13, x14, x13, lsl #3
     bec: fc6b79bf     	ldr	d31, [x13, x11, lsl #3]
     bf0: 9e670180     	fmov	d0, x12
     bf4: 1e602bff     	fadd	d31, d31, d0
     bf8: 8b0a0ccc     	add	x12, x6, x10, lsl #3
     bfc: fc2b799f     	str	d31, [x12, x11, lsl #3]
     c00: 8b07014a     	add	x10, x10, x7
     c04: 91000508     	add	x8, x8, #1
     c08: f84b03eb     	ldur	x11, [sp, #176]
     c0c: 17ffffdf     	b	0xb88 <_mech_compact_closed_v2+0xb88>
     c10: f100053f     	cmp	x9, #1
     c14: f84f83ed     	ldur	x13, [sp, #248]
     c18: 9a8d014d     	csel	x13, x10, x13, eq
     c1c: 8b0d0dd4     	add	x20, x14, x13, lsl #3
     c20: d37df16d     	lsl	x13, x11, #3
     c24: 3ced6a80     	ldr	q0, [x20, x13]
     c28: 9e670181     	fmov	d1, x12
     c2c: 4e080421     	dup.2d	v1, v1[0]
     c30: 4e61d400     	fadd.2d	v0, v0, v1
     c34: 8b0a0cd4     	add	x20, x6, x10, lsl #3
     c38: 3cad6a80     	str	q0, [x20, x13]
     c3c: 9100096b     	add	x11, x11, #2
     c40: 17ffffe2     	b	0xbc8 <_mech_compact_closed_v2+0xbc8>
     c44: eb04031f     	cmp	x24, x4
     c48: f80c03e4     	stur	x4, [sp, #192]
     c4c: 9a9f17e5     	cset	x5, eq
     c50: eb0702df     	cmp	x22, x7
     c54: 9a9f17e4     	cset	x4, eq
     c58: 0a0400a4     	and	w4, w5, w4
     c5c: 0a1a00a5     	and	w5, w5, w26
     c60: 72001cbf     	tst	w5, #0xff
     c64: 9a831045     	csel	x5, x2, x3, ne
     c68: f80903e2     	stur	x2, [sp, #144]
     c6c: 72001d5f     	tst	w10, #0xff
     c70: f84f83e8     	ldur	x8, [sp, #248]
     c74: 9a851102     	csel	x2, x8, x5, ne
     c78: 72001c9f     	tst	w4, #0xff
     c7c: 9a8211e3     	csel	x3, x15, x2, ne
     c80: f100087f     	cmp	x3, #2
     c84: 9a9f17e2     	cset	x2, eq
     c88: f100007f     	cmp	x3, #0
     c8c: 9a9f17e4     	cset	x4, eq
     c90: 2a040042     	orr	w2, w2, w4
     c94: 53001c42     	uxtb	w2, w2
     c98: b5000662     	cbnz	x2, 0xd64 <_mech_compact_closed_v2+0xd64>
     c9c: f84f83e1     	ldur	x1, [sp, #248]
     ca0: f84f83e2     	ldur	x2, [sp, #248]
     ca4: f84b03e4     	ldur	x4, [sp, #176]
     ca8: f84b03e4     	ldur	x4, [sp, #176]
     cac: eb04005f     	cmp	x2, x4
     cb0: 54000083     	b.lo	0xcc0 <_mech_compact_closed_v2+0xcc0>
     cb4: f80a83e6     	stur	x6, [sp, #168]
     cb8: f80b83e7     	stur	x7, [sp, #184]
     cbc: 14000030     	b	0xd7c <_mech_compact_closed_v2+0xd7c>
     cc0: f100093f     	cmp	x9, #2
     cc4: 54000060     	b.eq	0xcd0 <_mech_compact_closed_v2+0xcd0>
     cc8: aa0c03e5     	mov	x5, x12
     ccc: 14000002     	b	0xcd4 <_mech_compact_closed_v2+0xcd4>
     cd0: f86179c5     	ldr	x5, [x14, x1, lsl #3]
     cd4: f84f83e4     	ldur	x4, [sp, #248]
     cd8: cb0400e8     	sub	x8, x7, x4
     cdc: f100091f     	cmp	x8, #2
     ce0: 54000222     	b.hs	0xd24 <_mech_compact_closed_v2+0xd24>
     ce4: eb07009f     	cmp	x4, x7
     ce8: 54000142     	b.hs	0xd10 <_mech_compact_closed_v2+0xd10>
     cec: f100047f     	cmp	x3, #1
     cf0: f84f83e8     	ldur	x8, [sp, #248]
     cf4: 9a880048     	csel	x8, x2, x8, eq
     cf8: 8b080ea8     	add	x8, x21, x8, lsl #3
     cfc: fc647900     	ldr	d0, [x8, x4, lsl #3]
     d00: 9e6700a1     	fmov	d1, x5
     d04: 1e602820     	fadd	d0, d1, d0
     d08: 8b020cc5     	add	x5, x6, x2, lsl #3
     d0c: fc2478a0     	str	d0, [x5, x4, lsl #3]
     d10: 8b070042     	add	x2, x2, x7
     d14: f80b83e7     	stur	x7, [sp, #184]
     d18: 91000421     	add	x1, x1, #1
     d1c: f84b03e4     	ldur	x4, [sp, #176]
     d20: 17ffffe2     	b	0xca8 <_mech_compact_closed_v2+0xca8>
     d24: f80b83e7     	stur	x7, [sp, #184]
     d28: f100047f     	cmp	x3, #1
     d2c: f84f83e7     	ldur	x7, [sp, #248]
     d30: 9a870047     	csel	x7, x2, x7, eq
     d34: 8b070ea8     	add	x8, x21, x7, lsl #3
     d38: d37df087     	lsl	x7, x4, #3
     d3c: 3ce76901     	ldr	q1, [x8, x7]
     d40: 9e6700a2     	fmov	d2, x5
     d44: 4e080442     	dup.2d	v2, v2[0]
     d48: 4e61d441     	fadd.2d	v1, v2, v1
     d4c: 8b020cc8     	add	x8, x6, x2, lsl #3
     d50: f80a83e6     	stur	x6, [sp, #168]
     d54: 3ca76901     	str	q1, [x8, x7]
     d58: 91000884     	add	x4, x4, #2
     d5c: f84b83e7     	ldur	x7, [sp, #184]
     d60: 17ffffde     	b	0xcd8 <_mech_compact_closed_v2+0xcd8>
     d64: f80a83e6     	stur	x6, [sp, #168]
     d68: f84b03e2     	ldur	x2, [sp, #176]
     d6c: f84f83f4     	ldur	x20, [sp, #248]
     d70: f84b03e2     	ldur	x2, [sp, #176]
     d74: eb02029f     	cmp	x20, x2
     d78: 540079a3     	b.lo	0x1cac <_mech_compact_closed_v2+0x1cac>
     d7c: b5000080     	cbnz	x0, 0xd8c <_mech_compact_closed_v2+0xd8c>
     d80: f940c3e1     	ldr	x1, [sp, #384]
     d84: f80983e0     	stur	x0, [sp, #152]
     d88: 14000006     	b	0xda0 <_mech_compact_closed_v2+0xda0>
     d8c: f9400009     	ldr	x9, [x0]
     d90: 91000529     	add	x9, x9, #1
     d94: f9000009     	str	x9, [x0]
     d98: f80983e0     	stur	x0, [sp, #152]
     d9c: f940c3e1     	ldr	x1, [sp, #384]
     da0: b5000061     	cbnz	x1, 0xdac <_mech_compact_closed_v2+0xdac>
     da4: f84d03e1     	ldur	x1, [sp, #208]
     da8: 1400000e     	b	0xde0 <_mech_compact_closed_v2+0xde0>
     dac: f940c3e1     	ldr	x1, [sp, #384]
     db0: f940002d     	ldr	x13, [x1]
     db4: d10005ad     	sub	x13, x13, #1
     db8: f900002d     	str	x13, [x1]
     dbc: b400006d     	cbz	x13, 0xdc8 <_mech_compact_closed_v2+0xdc8>
     dc0: f84d03e1     	ldur	x1, [sp, #208]
     dc4: 14000007     	b	0xde0 <_mech_compact_closed_v2+0xde0>
     dc8: 90000002     	adrp	x2, 0x0 <_mech_compact_closed_v2+0xdc8>
		0000000000000dc8:  ARM64_RELOC_GOT_LOAD_PAGE21	_mech_compact_free
     dcc: f9400042     	ldr	x2, [x2]
		0000000000000dcc:  ARM64_RELOC_GOT_LOAD_PAGEOFF12	_mech_compact_free
     dd0: f84603e0     	ldur	x0, [sp, #96]
     dd4: d63f0040     	blr	x2
     dd8: b5011b20     	cbnz	x0, 0x313c <_mech_compact_closed_v2+0x313c>
     ddc: f84d03e1     	ldur	x1, [sp, #208]
     de0: b4000141     	cbz	x1, 0xe08 <_mech_compact_closed_v2+0xe08>
     de4: f9400020     	ldr	x0, [x1]
     de8: d1000400     	sub	x0, x0, #1
     dec: f9000020     	str	x0, [x1]
     df0: b50000c0     	cbnz	x0, 0xe08 <_mech_compact_closed_v2+0xe08>
     df4: 90000002     	adrp	x2, 0x0 <_mech_compact_closed_v2+0xdf4>
		0000000000000df4:  ARM64_RELOC_GOT_LOAD_PAGE21	_mech_compact_free
     df8: f9400042     	ldr	x2, [x2]
		0000000000000df8:  ARM64_RELOC_GOT_LOAD_PAGEOFF12	_mech_compact_free
     dfc: f84603e0     	ldur	x0, [sp, #96]
     e00: d63f0040     	blr	x2
     e04: b5011a00     	cbnz	x0, 0x3144 <_mech_compact_closed_v2+0x3144>
     e08: 9b177f01     	mul	x1, x24, x23
     e0c: 9bd77f00     	umulh	x0, x24, x23
     e10: f100001f     	cmp	x0, #0
     e14: 9a9f07e2     	cset	x2, ne
     e18: 52928060     	mov	w0, #37891
     e1c: 72a00020     	movk	w0, #1, lsl #16
     e20: 53001c42     	uxtb	w2, w2
     e24: 7100005f     	cmp	w2, #0
     e28: 54011921     	b.ne	0x314c <_mech_compact_closed_v2+0x314c>
     e2c: f940dfe0     	ldr	x0, [sp, #440]
     e30: eb00003f     	cmp	x1, x0
     e34: 9a9f17e1     	cset	x1, eq
     e38: f94093e0     	ldr	x0, [sp, #288]
     e3c: 0a000021     	and	w1, w1, w0
     e40: f9408be0     	ldr	x0, [sp, #272]
     e44: 0a000021     	and	w1, w1, w0
     e48: 52928060     	mov	w0, #37891
     e4c: 72a00020     	movk	w0, #1, lsl #16
     e50: 53001c21     	uxtb	w1, w1
     e54: b40117c1     	cbz	x1, 0x314c <_mech_compact_closed_v2+0x314c>
     e58: f94083e0     	ldr	x0, [sp, #256]
     e5c: ab000321     	adds	x1, x25, x0
     e60: 9a9f37e0     	cset	x0, hs
     e64: 53001c00     	uxtb	w0, w0
     e68: 7100001f     	cmp	w0, #0
     e6c: 9a9f17e1     	cset	x1, eq
     e70: f84f03e0     	ldur	x0, [sp, #240]
     e74: 0a010001     	and	w1, w0, w1
     e78: 52928060     	mov	w0, #37891
     e7c: 72a00020     	movk	w0, #1, lsl #16
     e80: 53001c21     	uxtb	w1, w1
     e84: b4011641     	cbz	x1, 0x314c <_mech_compact_closed_v2+0x314c>
     e88: f940dbe1     	ldr	x1, [sp, #432]
     e8c: b40001a1     	cbz	x1, 0xec0 <_mech_compact_closed_v2+0xec0>
     e90: f9400020     	ldr	x0, [x1]
     e94: 91000401     	add	x1, x0, #1
     e98: f940dbe2     	ldr	x2, [sp, #432]
     e9c: f9000041     	str	x1, [x2]
     ea0: f940dbe1     	ldr	x1, [sp, #432]
     ea4: f9000020     	str	x0, [x1]
     ea8: b50000c0     	cbnz	x0, 0xec0 <_mech_compact_closed_v2+0xec0>
     eac: 90000002     	adrp	x2, 0x0 <_mech_compact_closed_v2+0xeac>
		0000000000000eac:  ARM64_RELOC_GOT_LOAD_PAGE21	_mech_compact_free
     eb0: f9400042     	ldr	x2, [x2]
		0000000000000eb0:  ARM64_RELOC_GOT_LOAD_PAGEOFF12	_mech_compact_free
     eb4: f84603e0     	ldur	x0, [sp, #96]
     eb8: d63f0040     	blr	x2
     ebc: b5011480     	cbnz	x0, 0x314c <_mech_compact_closed_v2+0x314c>
     ec0: 9b187ee1     	mul	x1, x23, x24
     ec4: 9bd87ee0     	umulh	x0, x23, x24
     ec8: f100001f     	cmp	x0, #0
     ecc: 9a9f07e2     	cset	x2, ne
     ed0: 52928060     	mov	w0, #37891
     ed4: 72a00020     	movk	w0, #1, lsl #16
     ed8: 53001c42     	uxtb	w2, w2
     edc: 7100005f     	cmp	w2, #0
     ee0: 540117e1     	b.ne	0x31dc <_mech_compact_closed_v2+0x31dc>
     ee4: f940dfe0     	ldr	x0, [sp, #440]
     ee8: eb00003f     	cmp	x1, x0
     eec: 9a9f17e0     	cset	x0, eq
     ef0: f94093f4     	ldr	x20, [sp, #288]
     ef4: 0a140000     	and	w0, w0, w20
     ef8: f9408bf4     	ldr	x20, [sp, #272]
     efc: 0a140001     	and	w1, w0, w20
     f00: 52928060     	mov	w0, #37891
     f04: 72a00020     	movk	w0, #1, lsl #16
     f08: 53001c21     	uxtb	w1, w1
     f0c: b4011681     	cbz	x1, 0x31dc <_mech_compact_closed_v2+0x31dc>
     f10: f94083e0     	ldr	x0, [sp, #256]
     f14: ab000320     	adds	x0, x25, x0
     f18: 9a9f37e0     	cset	x0, hs
     f1c: 53001c00     	uxtb	w0, w0
     f20: 7100001f     	cmp	w0, #0
     f24: 9a9f17e0     	cset	x0, eq
     f28: f84f03f4     	ldur	x20, [sp, #240]
     f2c: 0a000281     	and	w1, w20, w0
     f30: 52928060     	mov	w0, #37891
     f34: 72a00020     	movk	w0, #1, lsl #16
     f38: 53001c21     	uxtb	w1, w1
     f3c: b4011501     	cbz	x1, 0x31dc <_mech_compact_closed_v2+0x31dc>
     f40: f9409be4     	ldr	x4, [sp, #304]
     f44: 9b1b7c81     	mul	x1, x4, x27
     f48: aa0403e0     	mov	x0, x4
     f4c: 9bdb7c00     	umulh	x0, x0, x27
     f50: f100001f     	cmp	x0, #0
     f54: 9a9f07e2     	cset	x2, ne
     f58: 52928060     	mov	w0, #37891
     f5c: 72a00020     	movk	w0, #1, lsl #16
     f60: 53001c42     	uxtb	w2, w2
     f64: 7100005f     	cmp	w2, #0
     f68: 540113a1     	b.ne	0x31dc <_mech_compact_closed_v2+0x31dc>
     f6c: 52928060     	mov	w0, #37891
     f70: 72a00020     	movk	w0, #1, lsl #16
     f74: f940a3eb     	ldr	x11, [sp, #320]
     f78: eb0b003f     	cmp	x1, x11
     f7c: f9409fe5     	ldr	x5, [sp, #312]
     f80: fa450162     	ccmp	x11, x5, #2, eq
     f84: f9408fe1     	ldr	x1, [sp, #280]
     f88: fa419162     	ccmp	x11, x1, #2, ls
     f8c: 54011288     	b.hi	0x31dc <_mech_compact_closed_v2+0x31dc>
     f90: d37df167     	lsl	x7, x11, #3
     f94: ab070266     	adds	x6, x19, x7
     f98: 9a9f37e8     	cset	x8, hs
     f9c: f100017f     	cmp	x11, #0
     fa0: 9a9f17e9     	cset	x9, eq
     fa4: f100027f     	cmp	x19, #0
     fa8: 9a9f07ea     	cset	x10, ne
     fac: 2a0a0129     	orr	w9, w9, w10
     fb0: 92400a6a     	and	x10, x19, #0x7
     fb4: f100015f     	cmp	x10, #0
     fb8: 9a9f17ea     	cset	x10, eq
     fbc: 0a0a012a     	and	w10, w9, w10
     fc0: 53001d09     	uxtb	w9, w8
     fc4: 7100013f     	cmp	w9, #0
     fc8: 9a9f17ec     	cset	x12, eq
     fcc: 0a0c014b     	and	w11, w10, w12
     fd0: 52928060     	mov	w0, #37891
     fd4: 72a00020     	movk	w0, #1, lsl #16
     fd8: 53001d6b     	uxtb	w11, w11
     fdc: b401100b     	cbz	x11, 0x31dc <_mech_compact_closed_v2+0x31dc>
     fe0: 52928060     	mov	w0, #37891
     fe4: 72a00020     	movk	w0, #1, lsl #16
     fe8: f9409be1     	ldr	x1, [sp, #304]
     fec: eb01031f     	cmp	x24, x1
     ff0: 54010f61     	b.ne	0x31dc <_mech_compact_closed_v2+0x31dc>
     ff4: 9b1b7ef5     	mul	x21, x23, x27
     ff8: 9bdb7ee0     	umulh	x0, x23, x27
     ffc: f100001f     	cmp	x0, #0
    1000: 9a9f07e1     	cset	x1, ne
    1004: 52928060     	mov	w0, #37891
    1008: 72a00020     	movk	w0, #1, lsl #16
    100c: 53001c21     	uxtb	w1, w1
    1010: 7100003f     	cmp	w1, #0
    1014: 54010e41     	b.ne	0x31dc <_mech_compact_closed_v2+0x31dc>
    1018: 90000006     	adrp	x6, 0x1000 <_mech_compact_closed_v2+0x1018>
		0000000000001018:  ARM64_RELOC_GOT_LOAD_PAGE21	_mech_compact_allocate
    101c: f94000c6     	ldr	x6, [x6]
		000000000000101c:  ARM64_RELOC_GOT_LOAD_PAGEOFF12	_mech_compact_allocate
    1020: f84603e0     	ldur	x0, [sp, #96]
    1024: aa1503e1     	mov	x1, x21
    1028: f84e83e2     	ldur	x2, [sp, #232]
    102c: f84e83e3     	ldur	x3, [sp, #232]
    1030: f84f83e4     	ldur	x4, [sp, #248]
    1034: f84e03e5     	ldur	x5, [sp, #224]
    1038: d63f00c0     	blr	x6
    103c: b5010d00     	cbnz	x0, 0x31dc <_mech_compact_closed_v2+0x31dc>
    1040: f84303f6     	ldur	x22, [sp, #48]
    1044: f84403e0     	ldur	x0, [sp, #64]
    1048: aa0003f4     	mov	x20, x0
    104c: f84583e1     	ldur	x1, [sp, #88]
    1050: f10002bf     	cmp	x21, #0
    1054: 54000140     	b.eq	0x107c <_mech_compact_closed_v2+0x107c>
    1058: b401107b     	cbz	x27, 0x3264 <_mech_compact_closed_v2+0x3264>
    105c: 9adb0aa3     	udiv	x3, x21, x27
    1060: 0f00041a     	movi.2s	v26, #0
    1064: d37df365     	lsl	x5, x27, #3
    1068: d37df068     	lsl	x8, x3, #3
    106c: 4f00e41b     	movi.16b	v27, #0
    1070: f84f83e9     	ldur	x9, [sp, #248]
    1074: eb03013f     	cmp	x9, x3
    1078: 540044a3     	b.lo	0x190c <_mech_compact_closed_v2+0x190c>
    107c: b5000081     	cbnz	x1, 0x108c <_mech_compact_closed_v2+0x108c>
    1080: f80883e1     	stur	x1, [sp, #136]
    1084: f94097e1     	ldr	x1, [sp, #296]
    1088: 14000006     	b	0x10a0 <_mech_compact_closed_v2+0x10a0>
    108c: f9400020     	ldr	x0, [x1]
    1090: 91000400     	add	x0, x0, #1
    1094: f9000020     	str	x0, [x1]
    1098: f80883e1     	stur	x1, [sp, #136]
    109c: f94097e1     	ldr	x1, [sp, #296]
    10a0: b5000061     	cbnz	x1, 0x10ac <_mech_compact_closed_v2+0x10ac>
    10a4: f940dbe1     	ldr	x1, [sp, #432]
    10a8: 1400000e     	b	0x10e0 <_mech_compact_closed_v2+0x10e0>
    10ac: f94097e1     	ldr	x1, [sp, #296]
    10b0: f9400020     	ldr	x0, [x1]
    10b4: d1000400     	sub	x0, x0, #1
    10b8: f9000020     	str	x0, [x1]
    10bc: b4000060     	cbz	x0, 0x10c8 <_mech_compact_closed_v2+0x10c8>
    10c0: f940dbe1     	ldr	x1, [sp, #432]
    10c4: 14000007     	b	0x10e0 <_mech_compact_closed_v2+0x10e0>
    10c8: 90000002     	adrp	x2, 0x1000 <_mech_compact_closed_v2+0x10c8>
		00000000000010c8:  ARM64_RELOC_GOT_LOAD_PAGE21	_mech_compact_free
    10cc: f9400042     	ldr	x2, [x2]
		00000000000010cc:  ARM64_RELOC_GOT_LOAD_PAGEOFF12	_mech_compact_free
    10d0: f84603e0     	ldur	x0, [sp, #96]
    10d4: d63f0040     	blr	x2
    10d8: b5010820     	cbnz	x0, 0x31dc <_mech_compact_closed_v2+0x31dc>
    10dc: f940dbe1     	ldr	x1, [sp, #432]
    10e0: f940dbe1     	ldr	x1, [sp, #432]
    10e4: b4000141     	cbz	x1, 0x110c <_mech_compact_closed_v2+0x110c>
    10e8: f9400020     	ldr	x0, [x1]
    10ec: d1000400     	sub	x0, x0, #1
    10f0: f9000020     	str	x0, [x1]
    10f4: b50000c0     	cbnz	x0, 0x110c <_mech_compact_closed_v2+0x110c>
    10f8: 90000002     	adrp	x2, 0x1000 <_mech_compact_closed_v2+0x10f8>
		00000000000010f8:  ARM64_RELOC_GOT_LOAD_PAGE21	_mech_compact_free
    10fc: f9400042     	ldr	x2, [x2]
		00000000000010fc:  ARM64_RELOC_GOT_LOAD_PAGEOFF12	_mech_compact_free
    1100: f84603e0     	ldur	x0, [sp, #96]
    1104: d63f0040     	blr	x2
    1108: b50106a0     	cbnz	x0, 0x31dc <_mech_compact_closed_v2+0x31dc>
    110c: f940afe1     	ldr	x1, [sp, #344]
    1110: f940abeb     	ldr	x11, [sp, #336]
    1114: 9b0b7c22     	mul	x2, x1, x11
    1118: 9bcb7c20     	umulh	x0, x1, x11
    111c: f100001f     	cmp	x0, #0
    1120: 9a9f07e3     	cset	x3, ne
    1124: 52928060     	mov	w0, #37891
    1128: 72a00020     	movk	w0, #1, lsl #16
    112c: 53001c63     	uxtb	w3, w3
    1130: 7100007f     	cmp	w3, #0
    1134: 540103e1     	b.ne	0x31b0 <_mech_compact_closed_v2+0x31b0>
    1138: 52928060     	mov	w0, #37891
    113c: 72a00020     	movk	w0, #1, lsl #16
    1140: f940b7fa     	ldr	x26, [sp, #360]
    1144: eb1a005f     	cmp	x2, x26
    1148: f940b3e2     	ldr	x2, [sp, #352]
    114c: fa420342     	ccmp	x26, x2, #2, eq
    1150: f9408fe7     	ldr	x7, [sp, #280]
    1154: fa479342     	ccmp	x26, x7, #2, ls
    1158: 540102c8     	b.hi	0x31b0 <_mech_compact_closed_v2+0x31b0>
    115c: d37df340     	lsl	x0, x26, #3
    1160: f940bbe2     	ldr	x2, [sp, #368]
    1164: ab000040     	adds	x0, x2, x0
    1168: 9a9f37e0     	cset	x0, hs
    116c: f100035f     	cmp	x26, #0
    1170: 9a9f17e3     	cset	x3, eq
    1174: f100005f     	cmp	x2, #0
    1178: 9a9f07e4     	cset	x4, ne
    117c: 2a040063     	orr	w3, w3, w4
    1180: 92400844     	and	x4, x2, #0x7
    1184: f100009f     	cmp	x4, #0
    1188: 9a9f17e2     	cset	x2, eq
    118c: 0a020062     	and	w2, w3, w2
    1190: 53001c00     	uxtb	w0, w0
    1194: 7100001f     	cmp	w0, #0
    1198: 9a9f17e3     	cset	x3, eq
    119c: 0a030042     	and	w2, w2, w3
    11a0: 52928060     	mov	w0, #37891
    11a4: 72a00020     	movk	w0, #1, lsl #16
    11a8: 53001c42     	uxtb	w2, w2
    11ac: b4010022     	cbz	x2, 0x31b0 <_mech_compact_closed_v2+0x31b0>
    11b0: 9b1b7ee2     	mul	x2, x23, x27
    11b4: 9bdb7ee3     	umulh	x3, x23, x27
    11b8: f100007f     	cmp	x3, #0
    11bc: 9a9f07e6     	cset	x6, ne
    11c0: 52928060     	mov	w0, #37891
    11c4: 72a00020     	movk	w0, #1, lsl #16
    11c8: 53001cc4     	uxtb	w4, w6
    11cc: 7100009f     	cmp	w4, #0
    11d0: 5400ff01     	b.ne	0x31b0 <_mech_compact_closed_v2+0x31b0>
    11d4: 52928060     	mov	w0, #37891
    11d8: 72a00020     	movk	w0, #1, lsl #16
    11dc: eb15005f     	cmp	x2, x21
    11e0: aa1403ec     	mov	x12, x20
    11e4: fa4c02a2     	ccmp	x21, x12, #2, eq
    11e8: f9408fe2     	ldr	x2, [sp, #280]
    11ec: fa4292a2     	ccmp	x21, x2, #2, ls
    11f0: 5400fe08     	b.hi	0x31b0 <_mech_compact_closed_v2+0x31b0>
    11f4: d37df2ac     	lsl	x12, x21, #3
    11f8: ab0c02cc     	adds	x12, x22, x12
    11fc: 9a9f37ed     	cset	x13, hs
    1200: f10002bf     	cmp	x21, #0
    1204: 9a9f17ee     	cset	x14, eq
    1208: f10002df     	cmp	x22, #0
    120c: 9a9f07ef     	cset	x15, ne
    1210: 2a0f01ce     	orr	w14, w14, w15
    1214: 92400acf     	and	x15, x22, #0x7
    1218: f10001ff     	cmp	x15, #0
    121c: 9a9f17ef     	cset	x15, eq
    1220: 0a0f01cf     	and	w15, w14, w15
    1224: 53001dae     	uxtb	w14, w13
    1228: 710001df     	cmp	w14, #0
    122c: 9a9f17e0     	cset	x0, eq
    1230: 0a0001e2     	and	w2, w15, w0
    1234: 52928060     	mov	w0, #37891
    1238: 72a00020     	movk	w0, #1, lsl #16
    123c: 53001c42     	uxtb	w2, w2
    1240: b400fb82     	cbz	x2, 0x31b0 <_mech_compact_closed_v2+0x31b0>
    1244: eb17003f     	cmp	x1, x23
    1248: 9a9f17e0     	cset	x0, eq
    124c: f100043f     	cmp	x1, #1
    1250: 9a9f17f5     	cset	x21, eq
    1254: f10006ff     	cmp	x23, #1
    1258: 9a9f17fc     	cset	x28, eq
    125c: 2a1c02a2     	orr	w2, w21, w28
    1260: 2a020002     	orr	w2, w0, w2
    1264: 52928060     	mov	w0, #37891
    1268: 72a00020     	movk	w0, #1, lsl #16
    126c: 53001c42     	uxtb	w2, w2
    1270: b400fa02     	cbz	x2, 0x31b0 <_mech_compact_closed_v2+0x31b0>
    1274: f100043f     	cmp	x1, #1
    1278: 9a8102e2     	csel	x2, x23, x1, eq
    127c: 52928060     	mov	w0, #37891
    1280: 72a00020     	movk	w0, #1, lsl #16
    1284: b2407fe1     	mov	x1, #4294967295
    1288: eb01005f     	cmp	x2, x1
    128c: 5400f928     	b.hi	0x31b0 <_mech_compact_closed_v2+0x31b0>
    1290: eb1b017f     	cmp	x11, x27
    1294: 9a9f17e0     	cset	x0, eq
    1298: f100057f     	cmp	x11, #1
    129c: 9a9f17f4     	cset	x20, eq
    12a0: f100077f     	cmp	x27, #1
    12a4: 9a9f17f8     	cset	x24, eq
    12a8: 2a180281     	orr	w1, w20, w24
    12ac: 2a010001     	orr	w1, w0, w1
    12b0: 52928060     	mov	w0, #37891
    12b4: 72a00020     	movk	w0, #1, lsl #16
    12b8: 53001c21     	uxtb	w1, w1
    12bc: b400f7a1     	cbz	x1, 0x31b0 <_mech_compact_closed_v2+0x31b0>
    12c0: f100057f     	cmp	x11, #1
    12c4: 9a8b0373     	csel	x19, x27, x11, eq
    12c8: 52928060     	mov	w0, #37891
    12cc: 72a00020     	movk	w0, #1, lsl #16
    12d0: b2407fe1     	mov	x1, #4294967295
    12d4: eb01027f     	cmp	x19, x1
    12d8: 5400f6c8     	b.hi	0x31b0 <_mech_compact_closed_v2+0x31b0>
    12dc: 9b137c41     	mul	x1, x2, x19
    12e0: f80783e1     	stur	x1, [sp, #120]
    12e4: 9bd37c40     	umulh	x0, x2, x19
    12e8: f80803e2     	stur	x2, [sp, #128]
    12ec: f100001f     	cmp	x0, #0
    12f0: 9a9f07e1     	cset	x1, ne
    12f4: 52928060     	mov	w0, #37891
    12f8: 72a00020     	movk	w0, #1, lsl #16
    12fc: 53001c21     	uxtb	w1, w1
    1300: 7100003f     	cmp	w1, #0
    1304: 5400f561     	b.ne	0x31b0 <_mech_compact_closed_v2+0x31b0>
    1308: 90000006     	adrp	x6, 0x1000 <_mech_compact_closed_v2+0x1308>
		0000000000001308:  ARM64_RELOC_GOT_LOAD_PAGE21	_mech_compact_allocate
    130c: f94000c6     	ldr	x6, [x6]
		000000000000130c:  ARM64_RELOC_GOT_LOAD_PAGEOFF12	_mech_compact_allocate
    1310: f84e03e5     	ldur	x5, [sp, #224]
    1314: f84603e0     	ldur	x0, [sp, #96]
    1318: f84783e1     	ldur	x1, [sp, #120]
    131c: f84e83e2     	ldur	x2, [sp, #232]
    1320: f84e83e3     	ldur	x3, [sp, #232]
    1324: f84f83e4     	ldur	x4, [sp, #248]
    1328: d63f00c0     	blr	x6
    132c: b500f420     	cbnz	x0, 0x31b0 <_mech_compact_closed_v2+0x31b0>
    1330: f84303fa     	ldur	x26, [sp, #48]
    1334: f84403e0     	ldur	x0, [sp, #64]
    1338: f80703e0     	stur	x0, [sp, #112]
    133c: f84583f9     	ldur	x25, [sp, #88]
    1340: 0a1402a1     	and	w1, w21, w20
    1344: 52800000     	mov	w0, #0
    1348: 53001c21     	uxtb	w1, w1
    134c: b5000081     	cbnz	x1, 0x135c <_mech_compact_closed_v2+0x135c>
    1350: f940bbe4     	ldr	x4, [sp, #368]
    1354: f84f83e5     	ldur	x5, [sp, #248]
    1358: 14000004     	b	0x1368 <_mech_compact_closed_v2+0x1368>
    135c: f940bbe4     	ldr	x4, [sp, #368]
    1360: f9400085     	ldr	x5, [x4]
    1364: 52800020     	mov	w0, #1
    1368: 0a180382     	and	w2, w28, w24
    136c: 52800001     	mov	w1, #0
    1370: 53001c42     	uxtb	w2, w2
    1374: b50000a2     	cbnz	x2, 0x1388 <_mech_compact_closed_v2+0x1388>
    1378: f940afe2     	ldr	x2, [sp, #344]
    137c: f84f83e3     	ldur	x3, [sp, #248]
    1380: f84803e6     	ldur	x6, [sp, #128]
    1384: 14000005     	b	0x1398 <_mech_compact_closed_v2+0x1398>
    1388: f94002c3     	ldr	x3, [x22]
    138c: 52800021     	mov	w1, #1
    1390: f940afe2     	ldr	x2, [sp, #344]
    1394: f84803e6     	ldur	x6, [sp, #128]
    1398: eb06005f     	cmp	x2, x6
    139c: 9a9f17e7     	cset	x7, eq
    13a0: f940abe2     	ldr	x2, [sp, #336]
    13a4: eb13005f     	cmp	x2, x19
    13a8: 9a9f17e2     	cset	x2, eq
    13ac: 0a0200e2     	and	w2, w7, w2
    13b0: 0a1400e7     	and	w7, w7, w20
    13b4: 72001cff     	tst	w7, #0xff
    13b8: f94087e7     	ldr	x7, [sp, #264]
    13bc: f84903ea     	ldur	x10, [sp, #144]
    13c0: 9a871147     	csel	x7, x10, x7, ne
    13c4: 72001c1f     	tst	w0, #0xff
    13c8: f84f83e0     	ldur	x0, [sp, #248]
    13cc: 9a871000     	csel	x0, x0, x7, ne
    13d0: 72001c5f     	tst	w2, #0xff
    13d4: f84c83ef     	ldur	x15, [sp, #200]
    13d8: 9a8011e0     	csel	x0, x15, x0, ne
    13dc: f100081f     	cmp	x0, #2
    13e0: 9a9f17e2     	cset	x2, eq
    13e4: f100001f     	cmp	x0, #0
    13e8: 9a9f17e7     	cset	x7, eq
    13ec: 2a070042     	orr	w2, w2, w7
    13f0: 53001c42     	uxtb	w2, w2
    13f4: b5000d62     	cbnz	x2, 0x15a0 <_mech_compact_closed_v2+0x15a0>
    13f8: eb0602ff     	cmp	x23, x6
    13fc: 9a9f17e5     	cset	x5, eq
    1400: eb13037f     	cmp	x27, x19
    1404: 9a9f17e2     	cset	x2, eq
    1408: 0a0200a2     	and	w2, w5, w2
    140c: 0a1800a5     	and	w5, w5, w24
    1410: 72001cbf     	tst	w5, #0xff
    1414: f94087e5     	ldr	x5, [sp, #264]
    1418: 9a851145     	csel	x5, x10, x5, ne
    141c: 72001c3f     	tst	w1, #0xff
    1420: f84f83e1     	ldur	x1, [sp, #248]
    1424: 9a851021     	csel	x1, x1, x5, ne
    1428: 72001c5f     	tst	w2, #0xff
    142c: 9a8111e1     	csel	x1, x15, x1, ne
    1430: f100083f     	cmp	x1, #2
    1434: 9a9f17e2     	cset	x2, eq
    1438: f100003f     	cmp	x1, #0
    143c: 9a9f17e5     	cset	x5, eq
    1440: 2a050042     	orr	w2, w2, w5
    1444: 53001c42     	uxtb	w2, w2
    1448: b5000562     	cbnz	x2, 0x14f4 <_mech_compact_closed_v2+0x14f4>
    144c: f84f83e2     	ldur	x2, [sp, #248]
    1450: f84783f4     	ldur	x20, [sp, #120]
    1454: eb14005f     	cmp	x2, x20
    1458: 54000063     	b.lo	0x1464 <_mech_compact_closed_v2+0x1464>
    145c: f80803e6     	stur	x6, [sp, #128]
    1460: 14000093     	b	0x16ac <_mech_compact_closed_v2+0x16ac>
    1464: f84f83e3     	ldur	x3, [sp, #248]
    1468: cb030267     	sub	x7, x19, x3
    146c: f10008ff     	cmp	x7, #2
    1470: 54000222     	b.hs	0x14b4 <_mech_compact_closed_v2+0x14b4>
    1474: eb13007f     	cmp	x3, x19
    1478: 540001a2     	b.hs	0x14ac <_mech_compact_closed_v2+0x14ac>
    147c: f100041f     	cmp	x0, #1
    1480: f84f83e5     	ldur	x5, [sp, #248]
    1484: 9a85004c     	csel	x12, x2, x5, eq
    1488: 8b0c0c8c     	add	x12, x4, x12, lsl #3
    148c: fc637990     	ldr	d16, [x12, x3, lsl #3]
    1490: f100043f     	cmp	x1, #1
    1494: 9a85004d     	csel	x13, x2, x5, eq
    1498: 8b0d0ecd     	add	x13, x22, x13, lsl #3
    149c: fc6379b1     	ldr	d17, [x13, x3, lsl #3]
    14a0: 1e712a10     	fadd	d16, d16, d17
    14a4: 8b020f4d     	add	x13, x26, x2, lsl #3
    14a8: fc2379b0     	str	d16, [x13, x3, lsl #3]
    14ac: 8b130042     	add	x2, x2, x19
    14b0: 17ffffe9     	b	0x1454 <_mech_compact_closed_v2+0x1454>
    14b4: f100041f     	cmp	x0, #1
    14b8: f84f83e5     	ldur	x5, [sp, #248]
    14bc: 9a850045     	csel	x5, x2, x5, eq
    14c0: 8b050c87     	add	x7, x4, x5, lsl #3
    14c4: d37df065     	lsl	x5, x3, #3
    14c8: 3ce568f1     	ldr	q17, [x7, x5]
    14cc: f100043f     	cmp	x1, #1
    14d0: f84f83e7     	ldur	x7, [sp, #248]
    14d4: 9a870047     	csel	x7, x2, x7, eq
    14d8: 8b070ec7     	add	x7, x22, x7, lsl #3
    14dc: 3ce568f2     	ldr	q18, [x7, x5]
    14e0: 4e72d632     	fadd.2d	v18, v17, v18
    14e4: 8b020f47     	add	x7, x26, x2, lsl #3
    14e8: 3ca568f2     	str	q18, [x7, x5]
    14ec: 91000863     	add	x3, x3, #2
    14f0: 17ffffde     	b	0x1468 <_mech_compact_closed_v2+0x1468>
    14f4: f84783f4     	ldur	x20, [sp, #120]
    14f8: f84f83e5     	ldur	x5, [sp, #248]
    14fc: f84f83e7     	ldur	x7, [sp, #248]
    1500: eb1400ff     	cmp	x7, x20
    1504: 54000063     	b.lo	0x1510 <_mech_compact_closed_v2+0x1510>
    1508: f80803e6     	stur	x6, [sp, #128]
    150c: 14000068     	b	0x16ac <_mech_compact_closed_v2+0x16ac>
    1510: f100083f     	cmp	x1, #2
    1514: 54000060     	b.eq	0x1520 <_mech_compact_closed_v2+0x1520>
    1518: aa0303eb     	mov	x11, x3
    151c: 14000002     	b	0x1524 <_mech_compact_closed_v2+0x1524>
    1520: f8657acb     	ldr	x11, [x22, x5, lsl #3]
    1524: f84f83ef     	ldur	x15, [sp, #248]
    1528: cb0f0262     	sub	x2, x19, x15
    152c: f100085f     	cmp	x2, #2
    1530: 540001e2     	b.hs	0x156c <_mech_compact_closed_v2+0x156c>
    1534: eb1301ff     	cmp	x15, x19
    1538: 54000142     	b.hs	0x1560 <_mech_compact_closed_v2+0x1560>
    153c: f100041f     	cmp	x0, #1
    1540: f84f83e2     	ldur	x2, [sp, #248]
    1544: 9a8200e2     	csel	x2, x7, x2, eq
    1548: 8b020c82     	add	x2, x4, x2, lsl #3
    154c: fc6f7840     	ldr	d0, [x2, x15, lsl #3]
    1550: 9e670161     	fmov	d1, x11
    1554: 1e612800     	fadd	d0, d0, d1
    1558: 8b070f42     	add	x2, x26, x7, lsl #3
    155c: fc2f7840     	str	d0, [x2, x15, lsl #3]
    1560: 8b1300e7     	add	x7, x7, x19
    1564: 910004a5     	add	x5, x5, #1
    1568: 17ffffe6     	b	0x1500 <_mech_compact_closed_v2+0x1500>
    156c: f100041f     	cmp	x0, #1
    1570: f84f83e2     	ldur	x2, [sp, #248]
    1574: 9a8200e2     	csel	x2, x7, x2, eq
    1578: 8b020c88     	add	x8, x4, x2, lsl #3
    157c: d37df1e2     	lsl	x2, x15, #3
    1580: 3ce26900     	ldr	q0, [x8, x2]
    1584: 9e670161     	fmov	d1, x11
    1588: 4e080421     	dup.2d	v1, v1[0]
    158c: 4e61d400     	fadd.2d	v0, v0, v1
    1590: 8b070f48     	add	x8, x26, x7, lsl #3
    1594: 3ca26900     	str	q0, [x8, x2]
    1598: 910009ef     	add	x15, x15, #2
    159c: 17ffffe3     	b	0x1528 <_mech_compact_closed_v2+0x1528>
    15a0: f84783f4     	ldur	x20, [sp, #120]
    15a4: eb0602ff     	cmp	x23, x6
    15a8: f80803e6     	stur	x6, [sp, #128]
    15ac: 9a9f17e6     	cset	x6, eq
    15b0: eb13037f     	cmp	x27, x19
    15b4: 9a9f17e2     	cset	x2, eq
    15b8: 0a0200c2     	and	w2, w6, w2
    15bc: 0a1800c6     	and	w6, w6, w24
    15c0: 72001cdf     	tst	w6, #0xff
    15c4: f94087e6     	ldr	x6, [sp, #264]
    15c8: 9a861146     	csel	x6, x10, x6, ne
    15cc: 72001c3f     	tst	w1, #0xff
    15d0: f84f83e1     	ldur	x1, [sp, #248]
    15d4: 9a861021     	csel	x1, x1, x6, ne
    15d8: 72001c5f     	tst	w2, #0xff
    15dc: 9a8111e8     	csel	x8, x15, x1, ne
    15e0: f100091f     	cmp	x8, #2
    15e4: 9a9f17e1     	cset	x1, eq
    15e8: f100011f     	cmp	x8, #0
    15ec: 9a9f17e2     	cset	x2, eq
    15f0: 2a020021     	orr	w1, w1, w2
    15f4: 53001c21     	uxtb	w1, w1
    15f8: b5000521     	cbnz	x1, 0x169c <_mech_compact_closed_v2+0x169c>
    15fc: f84f83e1     	ldur	x1, [sp, #248]
    1600: f84f83e2     	ldur	x2, [sp, #248]
    1604: eb14005f     	cmp	x2, x20
    1608: 54000522     	b.hs	0x16ac <_mech_compact_closed_v2+0x16ac>
    160c: f100081f     	cmp	x0, #2
    1610: 54000060     	b.eq	0x161c <_mech_compact_closed_v2+0x161c>
    1614: aa0503e3     	mov	x3, x5
    1618: 14000002     	b	0x1620 <_mech_compact_closed_v2+0x1620>
    161c: f8617883     	ldr	x3, [x4, x1, lsl #3]
    1620: f84f83e7     	ldur	x7, [sp, #248]
    1624: cb070266     	sub	x6, x19, x7
    1628: f10008df     	cmp	x6, #2
    162c: 540001e2     	b.hs	0x1668 <_mech_compact_closed_v2+0x1668>
    1630: eb1300ff     	cmp	x7, x19
    1634: 54000142     	b.hs	0x165c <_mech_compact_closed_v2+0x165c>
    1638: f100051f     	cmp	x8, #1
    163c: f84f83e6     	ldur	x6, [sp, #248]
    1640: 9a860046     	csel	x6, x2, x6, eq
    1644: 8b060ec6     	add	x6, x22, x6, lsl #3
    1648: fc6778c1     	ldr	d1, [x6, x7, lsl #3]
    164c: 9e670062     	fmov	d2, x3
    1650: 1e612841     	fadd	d1, d2, d1
    1654: 8b020f43     	add	x3, x26, x2, lsl #3
    1658: fc277861     	str	d1, [x3, x7, lsl #3]
    165c: 8b130042     	add	x2, x2, x19
    1660: 91000421     	add	x1, x1, #1
    1664: 17ffffe8     	b	0x1604 <_mech_compact_closed_v2+0x1604>
    1668: f100051f     	cmp	x8, #1
    166c: f84f83e6     	ldur	x6, [sp, #248]
    1670: 9a860046     	csel	x6, x2, x6, eq
    1674: 8b060ec9     	add	x9, x22, x6, lsl #3
    1678: d37df0e6     	lsl	x6, x7, #3
    167c: 3ce66925     	ldr	q5, [x9, x6]
    1680: 9e670066     	fmov	d6, x3
    1684: 4e0804c6     	dup.2d	v6, v6[0]
    1688: 4e65d4c5     	fadd.2d	v5, v6, v5
    168c: 8b020f49     	add	x9, x26, x2, lsl #3
    1690: 3ca66925     	str	q5, [x9, x6]
    1694: 910008e7     	add	x7, x7, #2
    1698: 17ffffe3     	b	0x1624 <_mech_compact_closed_v2+0x1624>
    169c: f84f83e9     	ldur	x9, [sp, #248]
    16a0: f84f83ea     	ldur	x10, [sp, #248]
    16a4: eb14015f     	cmp	x10, x20
    16a8: 54000d63     	b.lo	0x1854 <_mech_compact_closed_v2+0x1854>
    16ac: b5000079     	cbnz	x25, 0x16b8 <_mech_compact_closed_v2+0x16b8>
    16b0: f940a7e1     	ldr	x1, [sp, #328]
    16b4: 14000005     	b	0x16c8 <_mech_compact_closed_v2+0x16c8>
    16b8: f940032d     	ldr	x13, [x25]
    16bc: 910005ad     	add	x13, x13, #1
    16c0: f900032d     	str	x13, [x25]
    16c4: f940a7e1     	ldr	x1, [sp, #328]
    16c8: b5000061     	cbnz	x1, 0x16d4 <_mech_compact_closed_v2+0x16d4>
    16cc: f84883e1     	ldur	x1, [sp, #136]
    16d0: 1400000e     	b	0x1708 <_mech_compact_closed_v2+0x1708>
    16d4: f940a7e1     	ldr	x1, [sp, #328]
    16d8: f9400020     	ldr	x0, [x1]
    16dc: d1000400     	sub	x0, x0, #1
    16e0: f9000020     	str	x0, [x1]
    16e4: b4000060     	cbz	x0, 0x16f0 <_mech_compact_closed_v2+0x16f0>
    16e8: f84883e1     	ldur	x1, [sp, #136]
    16ec: 14000007     	b	0x1708 <_mech_compact_closed_v2+0x1708>
    16f0: 90000002     	adrp	x2, 0x1000 <_mech_compact_closed_v2+0x16f0>
		00000000000016f0:  ARM64_RELOC_GOT_LOAD_PAGE21	_mech_compact_free
    16f4: f9400042     	ldr	x2, [x2]
		00000000000016f4:  ARM64_RELOC_GOT_LOAD_PAGEOFF12	_mech_compact_free
    16f8: f84603e0     	ldur	x0, [sp, #96]
    16fc: d63f0040     	blr	x2
    1700: b500d580     	cbnz	x0, 0x31b0 <_mech_compact_closed_v2+0x31b0>
    1704: f84883e1     	ldur	x1, [sp, #136]
    1708: b4000141     	cbz	x1, 0x1730 <_mech_compact_closed_v2+0x1730>
    170c: f9400020     	ldr	x0, [x1]
    1710: d1000400     	sub	x0, x0, #1
    1714: f9000020     	str	x0, [x1]
    1718: b50000c0     	cbnz	x0, 0x1730 <_mech_compact_closed_v2+0x1730>
    171c: 90000002     	adrp	x2, 0x1000 <_mech_compact_closed_v2+0x171c>
		000000000000171c:  ARM64_RELOC_GOT_LOAD_PAGE21	_mech_compact_free
    1720: f9400042     	ldr	x2, [x2]
		0000000000001720:  ARM64_RELOC_GOT_LOAD_PAGEOFF12	_mech_compact_free
    1724: f84603e0     	ldur	x0, [sp, #96]
    1728: d63f0040     	blr	x2
    172c: b500d420     	cbnz	x0, 0x31b0 <_mech_compact_closed_v2+0x31b0>
    1730: f84983e0     	ldur	x0, [sp, #152]
    1734: b4000080     	cbz	x0, 0x1744 <_mech_compact_closed_v2+0x1744>
    1738: f9400001     	ldr	x1, [x0]
    173c: 91000421     	add	x1, x1, #1
    1740: f9000001     	str	x1, [x0]
    1744: b4000099     	cbz	x25, 0x1754 <_mech_compact_closed_v2+0x1754>
    1748: f9400321     	ldr	x1, [x25]
    174c: 91000421     	add	x1, x1, #1
    1750: f9000321     	str	x1, [x25]
    1754: b5000060     	cbnz	x0, 0x1760 <_mech_compact_closed_v2+0x1760>
    1758: f80983e0     	stur	x0, [sp, #152]
    175c: 1400000c     	b	0x178c <_mech_compact_closed_v2+0x178c>
    1760: f9400001     	ldr	x1, [x0]
    1764: d1000421     	sub	x1, x1, #1
    1768: f9000001     	str	x1, [x0]
    176c: f80983e0     	stur	x0, [sp, #152]
    1770: b50000e1     	cbnz	x1, 0x178c <_mech_compact_closed_v2+0x178c>
    1774: 90000002     	adrp	x2, 0x1000 <_mech_compact_closed_v2+0x1774>
		0000000000001774:  ARM64_RELOC_GOT_LOAD_PAGE21	_mech_compact_free
    1778: f9400042     	ldr	x2, [x2]
		0000000000001778:  ARM64_RELOC_GOT_LOAD_PAGEOFF12	_mech_compact_free
    177c: f84603e0     	ldur	x0, [sp, #96]
    1780: f84983e1     	ldur	x1, [sp, #152]
    1784: d63f0040     	blr	x2
    1788: b500cfa0     	cbnz	x0, 0x317c <_mech_compact_closed_v2+0x317c>
    178c: b5000099     	cbnz	x25, 0x179c <_mech_compact_closed_v2+0x179c>
    1790: f84683e2     	ldur	x2, [sp, #104]
    1794: f84a83ed     	ldur	x13, [sp, #168]
    1798: 14000010     	b	0x17d8 <_mech_compact_closed_v2+0x17d8>
    179c: f9400320     	ldr	x0, [x25]
    17a0: d1000400     	sub	x0, x0, #1
    17a4: f9000320     	str	x0, [x25]
    17a8: b4000080     	cbz	x0, 0x17b8 <_mech_compact_closed_v2+0x17b8>
    17ac: f84683e2     	ldur	x2, [sp, #104]
    17b0: f84a83ed     	ldur	x13, [sp, #168]
    17b4: 14000009     	b	0x17d8 <_mech_compact_closed_v2+0x17d8>
    17b8: 90000002     	adrp	x2, 0x1000 <_mech_compact_closed_v2+0x17b8>
		00000000000017b8:  ARM64_RELOC_GOT_LOAD_PAGE21	_mech_compact_free
    17bc: f9400042     	ldr	x2, [x2]
		00000000000017bc:  ARM64_RELOC_GOT_LOAD_PAGEOFF12	_mech_compact_free
    17c0: f84603e0     	ldur	x0, [sp, #96]
    17c4: aa1903e1     	mov	x1, x25
    17c8: d63f0040     	blr	x2
    17cc: b500cdc0     	cbnz	x0, 0x3184 <_mech_compact_closed_v2+0x3184>
    17d0: f84683e2     	ldur	x2, [sp, #104]
    17d4: f84a83ed     	ldur	x13, [sp, #168]
    17d8: f900004d     	str	x13, [x2]
    17dc: f84b03e0     	ldur	x0, [sp, #176]
    17e0: f9000440     	str	x0, [x2, #8]
    17e4: f84a03e0     	ldur	x0, [sp, #160]
    17e8: f9000840     	str	x0, [x2, #16]
    17ec: f84c03e0     	ldur	x0, [sp, #192]
    17f0: f9000c40     	str	x0, [x2, #24]
    17f4: f84b83fc     	ldur	x28, [sp, #184]
    17f8: f900105c     	str	x28, [x2, #32]
    17fc: f84983e0     	ldur	x0, [sp, #152]
    1800: f9001440     	str	x0, [x2, #40]
    1804: f900185a     	str	x26, [x2, #48]
    1808: f9001c54     	str	x20, [x2, #56]
    180c: f84703eb     	ldur	x11, [sp, #112]
    1810: f900204b     	str	x11, [x2, #64]
    1814: f84803ef     	ldur	x15, [sp, #128]
    1818: f900244f     	str	x15, [x2, #72]
    181c: f9002853     	str	x19, [x2, #80]
    1820: f9002c59     	str	x25, [x2, #88]
    1824: f84f83e1     	ldur	x1, [sp, #248]
    1828: aa0103e0     	mov	x0, x1
    182c: 910703ff     	add	sp, sp, #448
    1830: 6cc127e8     	ldp	d8, d9, [sp], #16
    1834: 6cc137ec     	ldp	d12, d13, [sp], #16
    1838: a8c153f3     	ldp	x19, x20, [sp], #16
    183c: a8c15bf5     	ldp	x21, x22, [sp], #16
    1840: a8c163f7     	ldp	x23, x24, [sp], #16
    1844: a8c16bf9     	ldp	x25, x26, [sp], #16
    1848: a8c173fb     	ldp	x27, x28, [sp], #16
    184c: a8c17bfd     	ldp	x29, x30, [sp], #16
    1850: d65f0fff     	retab
    1854: f84883e1     	ldur	x1, [sp, #136]
    1858: f84683e2     	ldur	x2, [sp, #104]
    185c: f84703eb     	ldur	x11, [sp, #112]
    1860: f84a83ed     	ldur	x13, [sp, #168]
    1864: f84803ef     	ldur	x15, [sp, #128]
    1868: f84b83fc     	ldur	x28, [sp, #184]
    186c: f100081f     	cmp	x0, #2
    1870: 54000060     	b.eq	0x187c <_mech_compact_closed_v2+0x187c>
    1874: aa0503ec     	mov	x12, x5
    1878: 14000002     	b	0x1880 <_mech_compact_closed_v2+0x1880>
    187c: f869788c     	ldr	x12, [x4, x9, lsl #3]
    1880: f100091f     	cmp	x8, #2
    1884: 54000060     	b.eq	0x1890 <_mech_compact_closed_v2+0x1890>
    1888: aa0303f5     	mov	x21, x3
    188c: 14000002     	b	0x1894 <_mech_compact_closed_v2+0x1894>
    1890: f8697ad5     	ldr	x21, [x22, x9, lsl #3]
    1894: f84f83ee     	ldur	x14, [sp, #248]
    1898: cb0e0266     	sub	x6, x19, x14
    189c: f10008df     	cmp	x6, #2
    18a0: 54000222     	b.hs	0x18e4 <_mech_compact_closed_v2+0x18e4>
    18a4: eb1301df     	cmp	x14, x19
    18a8: 540000c2     	b.hs	0x18c0 <_mech_compact_closed_v2+0x18c0>
    18ac: 9e670198     	fmov	d24, x12
    18b0: 9e6702b9     	fmov	d25, x21
    18b4: 1e792b18     	fadd	d24, d24, d25
    18b8: 8b0a0f46     	add	x6, x26, x10, lsl #3
    18bc: fc2e78d8     	str	d24, [x6, x14, lsl #3]
    18c0: 8b13014a     	add	x10, x10, x19
    18c4: 91000529     	add	x9, x9, #1
    18c8: f80683e2     	stur	x2, [sp, #104]
    18cc: f80703eb     	stur	x11, [sp, #112]
    18d0: f80803ef     	stur	x15, [sp, #128]
    18d4: f80883e1     	stur	x1, [sp, #136]
    18d8: f80a83ed     	stur	x13, [sp, #168]
    18dc: f80b83fc     	stur	x28, [sp, #184]
    18e0: 17ffff71     	b	0x16a4 <_mech_compact_closed_v2+0x16a4>
    18e4: 9e67019b     	fmov	d27, x12
    18e8: 4e08077b     	dup.2d	v27, v27[0]
    18ec: 9e6702bc     	fmov	d28, x21
    18f0: 4e08079c     	dup.2d	v28, v28[0]
    18f4: 4e7cd77b     	fadd.2d	v27, v27, v28
    18f8: 8b0a0f46     	add	x6, x26, x10, lsl #3
    18fc: d37df1c7     	lsl	x7, x14, #3
    1900: 3ca768db     	str	q27, [x6, x7]
    1904: 910009ce     	add	x14, x14, #2
    1908: 17ffffe4     	b	0x1898 <_mech_compact_closed_v2+0x1898>
    190c: f84683e2     	ldur	x2, [sp, #104]
    1910: f940bbe4     	ldr	x4, [sp, #368]
    1914: f84903ea     	ldur	x10, [sp, #144]
    1918: aa1403ec     	mov	x12, x20
    191c: f84a83ed     	ldur	x13, [sp, #168]
    1920: f84c83ef     	ldur	x15, [sp, #200]
    1924: f940b7fa     	ldr	x26, [sp, #360]
    1928: f84b83fc     	ldur	x28, [sp, #184]
    192c: cb090060     	sub	x0, x3, x9
    1930: f100101f     	cmp	x0, #4
    1934: 54000f82     	b.hs	0x1b24 <_mech_compact_closed_v2+0x1b24>
    1938: f100081f     	cmp	x0, #2
    193c: 540006c2     	b.hs	0x1a14 <_mech_compact_closed_v2+0x1a14>
    1940: f84f83e0     	ldur	x0, [sp, #248]
    1944: eb1b001f     	cmp	x0, x27
    1948: 54000163     	b.lo	0x1974 <_mech_compact_closed_v2+0x1974>
    194c: 91000529     	add	x9, x9, #1
    1950: aa0c03f4     	mov	x20, x12
    1954: f80683e2     	stur	x2, [sp, #104]
    1958: f80903ea     	stur	x10, [sp, #144]
    195c: f80a83ed     	stur	x13, [sp, #168]
    1960: f80b83fc     	stur	x28, [sp, #184]
    1964: f80c83ef     	stur	x15, [sp, #200]
    1968: f900b7fa     	str	x26, [sp, #360]
    196c: f900bbe4     	str	x4, [sp, #368]
    1970: 17fffdc1     	b	0x1074 <_mech_compact_closed_v2+0x1074>
    1974: cb000366     	sub	x6, x27, x0
    1978: f10008df     	cmp	x6, #2
    197c: 54000262     	b.hs	0x19c8 <_mech_compact_closed_v2+0x19c8>
    1980: f84f83e6     	ldur	x6, [sp, #248]
    1984: 4eba1f40     	mov.16b	v0, v26
    1988: eb1800df     	cmp	x6, x24
    198c: 540000a3     	b.lo	0x19a0 <_mech_compact_closed_v2+0x19a0>
    1990: 9b1b0126     	madd	x6, x9, x27, x0
    1994: fc267ac0     	str	d0, [x22, x6, lsl #3]
    1998: 91000400     	add	x0, x0, #1
    199c: 17ffffea     	b	0x1944 <_mech_compact_closed_v2+0x1944>
    19a0: 8b000e67     	add	x7, x19, x0, lsl #3
    19a4: 9b057ccb     	mul	x11, x6, x5
    19a8: fc6b68e1     	ldr	d1, [x7, x11]
    19ac: 8b090f27     	add	x7, x25, x9, lsl #3
    19b0: 9b087ccb     	mul	x11, x6, x8
    19b4: fc6b68e2     	ldr	d2, [x7, x11]
    19b8: 910004c6     	add	x6, x6, #1
    19bc: 1e610841     	fmul	d1, d2, d1
    19c0: 1e612800     	fadd	d0, d0, d1
    19c4: 17fffff1     	b	0x1988 <_mech_compact_closed_v2+0x1988>
    19c8: f84f83e6     	ldur	x6, [sp, #248]
    19cc: 4ebb1f60     	mov.16b	v0, v27
    19d0: eb1800df     	cmp	x6, x24
    19d4: 540000c3     	b.lo	0x19ec <_mech_compact_closed_v2+0x19ec>
    19d8: 9b1b0126     	madd	x6, x9, x27, x0
    19dc: d37df0c6     	lsl	x6, x6, #3
    19e0: 3ca66ac0     	str	q0, [x22, x6]
    19e4: 91000800     	add	x0, x0, #2
    19e8: 17ffffd7     	b	0x1944 <_mech_compact_closed_v2+0x1944>
    19ec: 8b000e67     	add	x7, x19, x0, lsl #3
    19f0: 9b057ccb     	mul	x11, x6, x5
    19f4: 3ceb68e1     	ldr	q1, [x7, x11]
    19f8: 8b090f27     	add	x7, x25, x9, lsl #3
    19fc: 9b081cc7     	madd	x7, x6, x8, x7
    1a00: 910004c6     	add	x6, x6, #1
    1a04: 4d40cce2     	ld1r.2d	{ v2 }, [x7]
    1a08: 6e61dc41     	fmul.2d	v1, v2, v1
    1a0c: 4e61d400     	fadd.2d	v0, v0, v1
    1a10: 17fffff0     	b	0x19d0 <_mech_compact_closed_v2+0x19d0>
    1a14: f84f83e0     	ldur	x0, [sp, #248]
    1a18: eb1b001f     	cmp	x0, x27
    1a1c: 54000163     	b.lo	0x1a48 <_mech_compact_closed_v2+0x1a48>
    1a20: 91000929     	add	x9, x9, #2
    1a24: aa0c03f4     	mov	x20, x12
    1a28: f80683e2     	stur	x2, [sp, #104]
    1a2c: f80903ea     	stur	x10, [sp, #144]
    1a30: f80a83ed     	stur	x13, [sp, #168]
    1a34: f80b83fc     	stur	x28, [sp, #184]
    1a38: f80c83ef     	stur	x15, [sp, #200]
    1a3c: f900b7fa     	str	x26, [sp, #360]
    1a40: f900bbe4     	str	x4, [sp, #368]
    1a44: 17fffd8c     	b	0x1074 <_mech_compact_closed_v2+0x1074>
    1a48: cb000366     	sub	x6, x27, x0
    1a4c: f10008df     	cmp	x6, #2
    1a50: 54000342     	b.hs	0x1ab8 <_mech_compact_closed_v2+0x1ab8>
    1a54: f84f83eb     	ldur	x11, [sp, #248]
    1a58: 4eba1f50     	mov.16b	v16, v26
    1a5c: 4eba1f51     	mov.16b	v17, v26
    1a60: eb18017f     	cmp	x11, x24
    1a64: 540000e3     	b.lo	0x1a80 <_mech_compact_closed_v2+0x1a80>
    1a68: 9b1b0126     	madd	x6, x9, x27, x0
    1a6c: fc267ad1     	str	d17, [x22, x6, lsl #3]
    1a70: 8b1b00c6     	add	x6, x6, x27
    1a74: fc267ad0     	str	d16, [x22, x6, lsl #3]
    1a78: 91000400     	add	x0, x0, #1
    1a7c: 17ffffe7     	b	0x1a18 <_mech_compact_closed_v2+0x1a18>
    1a80: 8b000e66     	add	x6, x19, x0, lsl #3
    1a84: 9b057d67     	mul	x7, x11, x5
    1a88: fc6768c1     	ldr	d1, [x6, x7]
    1a8c: 8b090f26     	add	x6, x25, x9, lsl #3
    1a90: 9b087d67     	mul	x7, x11, x8
    1a94: fc6768c2     	ldr	d2, [x6, x7]
    1a98: 910020c6     	add	x6, x6, #8
    1a9c: fc6768c3     	ldr	d3, [x6, x7]
    1aa0: 9100056b     	add	x11, x11, #1
    1aa4: 1e610842     	fmul	d2, d2, d1
    1aa8: 1e622a31     	fadd	d17, d17, d2
    1aac: 1e610861     	fmul	d1, d3, d1
    1ab0: 1e612a10     	fadd	d16, d16, d1
    1ab4: 17ffffeb     	b	0x1a60 <_mech_compact_closed_v2+0x1a60>
    1ab8: f84f83e6     	ldur	x6, [sp, #248]
    1abc: 4ebb1f60     	mov.16b	v0, v27
    1ac0: 4ebb1f7f     	mov.16b	v31, v27
    1ac4: eb1800df     	cmp	x6, x24
    1ac8: 54000123     	b.lo	0x1aec <_mech_compact_closed_v2+0x1aec>
    1acc: 9b1b0126     	madd	x6, x9, x27, x0
    1ad0: d37df0c7     	lsl	x7, x6, #3
    1ad4: 3ca76adf     	str	q31, [x22, x7]
    1ad8: 8b1b00c6     	add	x6, x6, x27
    1adc: d37df0c6     	lsl	x6, x6, #3
    1ae0: 3ca66ac0     	str	q0, [x22, x6]
    1ae4: 91000800     	add	x0, x0, #2
    1ae8: 17ffffcc     	b	0x1a18 <_mech_compact_closed_v2+0x1a18>
    1aec: 8b000e6b     	add	x11, x19, x0, lsl #3
    1af0: 9b057cce     	mul	x14, x6, x5
    1af4: 3cee6970     	ldr	q16, [x11, x14]
    1af8: 8b090f2b     	add	x11, x25, x9, lsl #3
    1afc: 9b082cce     	madd	x14, x6, x8, x11
    1b00: 910021cb     	add	x11, x14, #8
    1b04: 910004c6     	add	x6, x6, #1
    1b08: 4d40cdd1     	ld1r.2d	{ v17 }, [x14]
    1b0c: 6e70de31     	fmul.2d	v17, v17, v16
    1b10: 4e71d7ff     	fadd.2d	v31, v31, v17
    1b14: 4d40cd71     	ld1r.2d	{ v17 }, [x11]
    1b18: 6e70de30     	fmul.2d	v16, v17, v16
    1b1c: 4e70d400     	fadd.2d	v0, v0, v16
    1b20: 17ffffe9     	b	0x1ac4 <_mech_compact_closed_v2+0x1ac4>
    1b24: f84f83eb     	ldur	x11, [sp, #248]
    1b28: eb1b017f     	cmp	x11, x27
    1b2c: 54000163     	b.lo	0x1b58 <_mech_compact_closed_v2+0x1b58>
    1b30: 91001129     	add	x9, x9, #4
    1b34: aa0c03f4     	mov	x20, x12
    1b38: f80683e2     	stur	x2, [sp, #104]
    1b3c: f80903ea     	stur	x10, [sp, #144]
    1b40: f80a83ed     	stur	x13, [sp, #168]
    1b44: f80b83fc     	stur	x28, [sp, #184]
    1b48: f80c83ef     	stur	x15, [sp, #200]
    1b4c: f900b7fa     	str	x26, [sp, #360]
    1b50: f900bbe4     	str	x4, [sp, #368]
    1b54: 17fffd48     	b	0x1074 <_mech_compact_closed_v2+0x1074>
    1b58: cb0b036e     	sub	x14, x27, x11
    1b5c: f10009df     	cmp	x14, #2
    1b60: 54000502     	b.hs	0x1c00 <_mech_compact_closed_v2+0x1c00>
    1b64: f84f83e0     	ldur	x0, [sp, #248]
    1b68: 4eba1f40     	mov.16b	v0, v26
    1b6c: 4eba1f41     	mov.16b	v1, v26
    1b70: 4eba1f42     	mov.16b	v2, v26
    1b74: 4eba1f43     	mov.16b	v3, v26
    1b78: eb18001f     	cmp	x0, x24
    1b7c: 54000163     	b.lo	0x1ba8 <_mech_compact_closed_v2+0x1ba8>
    1b80: 9b1b2d20     	madd	x0, x9, x27, x11
    1b84: fc207ac3     	str	d3, [x22, x0, lsl #3]
    1b88: 8b1b0000     	add	x0, x0, x27
    1b8c: fc207ac2     	str	d2, [x22, x0, lsl #3]
    1b90: 8b1b0000     	add	x0, x0, x27
    1b94: fc207ac1     	str	d1, [x22, x0, lsl #3]
    1b98: 8b1b0000     	add	x0, x0, x27
    1b9c: fc207ac0     	str	d0, [x22, x0, lsl #3]
    1ba0: 9100056b     	add	x11, x11, #1
    1ba4: 17ffffe1     	b	0x1b28 <_mech_compact_closed_v2+0x1b28>
    1ba8: 8b0b0e66     	add	x6, x19, x11, lsl #3
    1bac: 9b057c07     	mul	x7, x0, x5
    1bb0: fc6768d7     	ldr	d23, [x6, x7]
    1bb4: 8b090f26     	add	x6, x25, x9, lsl #3
    1bb8: 9b087c0e     	mul	x14, x0, x8
    1bbc: fc6e68d8     	ldr	d24, [x6, x14]
    1bc0: 910020c7     	add	x7, x6, #8
    1bc4: fc6e68f9     	ldr	d25, [x7, x14]
    1bc8: 910040c7     	add	x7, x6, #16
    1bcc: fc6e68fc     	ldr	d28, [x7, x14]
    1bd0: 910060c6     	add	x6, x6, #24
    1bd4: fc6e68dd     	ldr	d29, [x6, x14]
    1bd8: 91000400     	add	x0, x0, #1
    1bdc: 1e770b18     	fmul	d24, d24, d23
    1be0: 1e782863     	fadd	d3, d3, d24
    1be4: 1e770b38     	fmul	d24, d25, d23
    1be8: 1e782842     	fadd	d2, d2, d24
    1bec: 1e770b98     	fmul	d24, d28, d23
    1bf0: 1e782821     	fadd	d1, d1, d24
    1bf4: 1e770bb7     	fmul	d23, d29, d23
    1bf8: 1e772800     	fadd	d0, d0, d23
    1bfc: 17ffffdf     	b	0x1b78 <_mech_compact_closed_v2+0x1b78>
    1c00: f84f83e0     	ldur	x0, [sp, #248]
    1c04: 4ebb1f79     	mov.16b	v25, v27
    1c08: 4ebb1f7c     	mov.16b	v28, v27
    1c0c: 4ebb1f7d     	mov.16b	v29, v27
    1c10: 4ebb1f7e     	mov.16b	v30, v27
    1c14: eb18001f     	cmp	x0, x24
    1c18: 540001e3     	b.lo	0x1c54 <_mech_compact_closed_v2+0x1c54>
    1c1c: 9b1b2d20     	madd	x0, x9, x27, x11
    1c20: d37df006     	lsl	x6, x0, #3
    1c24: 3ca66ad9     	str	q25, [x22, x6]
    1c28: 8b1b0000     	add	x0, x0, x27
    1c2c: d37df006     	lsl	x6, x0, #3
    1c30: 3ca66ade     	str	q30, [x22, x6]
    1c34: 8b1b0000     	add	x0, x0, x27
    1c38: d37df006     	lsl	x6, x0, #3
    1c3c: 3ca66add     	str	q29, [x22, x6]
    1c40: 8b1b0000     	add	x0, x0, x27
    1c44: d37df000     	lsl	x0, x0, #3
    1c48: 3ca06adc     	str	q28, [x22, x0]
    1c4c: 9100096b     	add	x11, x11, #2
    1c50: 17ffffb6     	b	0x1b28 <_mech_compact_closed_v2+0x1b28>
    1c54: 8b0b0e66     	add	x6, x19, x11, lsl #3
    1c58: 9b057c07     	mul	x7, x0, x5
    1c5c: 3ce768c0     	ldr	q0, [x6, x7]
    1c60: 8b090f26     	add	x6, x25, x9, lsl #3
    1c64: 9b081807     	madd	x7, x0, x8, x6
    1c68: 910020f4     	add	x20, x7, #8
    1c6c: 910040ee     	add	x14, x7, #16
    1c70: 910060e6     	add	x6, x7, #24
    1c74: 91000400     	add	x0, x0, #1
    1c78: 4d40cce1     	ld1r.2d	{ v1 }, [x7]
    1c7c: 6e60dc21     	fmul.2d	v1, v1, v0
    1c80: 4e61d739     	fadd.2d	v25, v25, v1
    1c84: 4d40ce81     	ld1r.2d	{ v1 }, [x20]
    1c88: 6e60dc21     	fmul.2d	v1, v1, v0
    1c8c: 4e61d7de     	fadd.2d	v30, v30, v1
    1c90: 4d40cdc1     	ld1r.2d	{ v1 }, [x14]
    1c94: 6e60dc21     	fmul.2d	v1, v1, v0
    1c98: 4e61d7bd     	fadd.2d	v29, v29, v1
    1c9c: 4d40ccc1     	ld1r.2d	{ v1 }, [x6]
    1ca0: 6e60dc20     	fmul.2d	v0, v1, v0
    1ca4: 4e60d79c     	fadd.2d	v28, v28, v0
    1ca8: 17ffffdb     	b	0x1c14 <_mech_compact_closed_v2+0x1c14>
    1cac: f84683e2     	ldur	x2, [sp, #104]
    1cb0: f940bbe4     	ldr	x4, [sp, #368]
    1cb4: f84903ea     	ldur	x10, [sp, #144]
    1cb8: f940a3eb     	ldr	x11, [sp, #320]
    1cbc: f84a83ed     	ldur	x13, [sp, #168]
    1cc0: f84c83ef     	ldur	x15, [sp, #200]
    1cc4: f940b7fa     	ldr	x26, [sp, #360]
    1cc8: f84b83fc     	ldur	x28, [sp, #184]
    1ccc: f80983e0     	stur	x0, [sp, #152]
    1cd0: f100093f     	cmp	x9, #2
    1cd4: 54000060     	b.eq	0x1ce0 <_mech_compact_closed_v2+0x1ce0>
    1cd8: aa0c03e0     	mov	x0, x12
    1cdc: 14000002     	b	0x1ce4 <_mech_compact_closed_v2+0x1ce4>
    1ce0: f86879c0     	ldr	x0, [x14, x8, lsl #3]
    1ce4: f100087f     	cmp	x3, #2
    1ce8: 54000060     	b.eq	0x1cf4 <_mech_compact_closed_v2+0x1cf4>
    1cec: aa0103e6     	mov	x6, x1
    1cf0: 14000002     	b	0x1cf8 <_mech_compact_closed_v2+0x1cf8>
    1cf4: f8687aa6     	ldr	x6, [x21, x8, lsl #3]
    1cf8: f84f83f6     	ldur	x22, [sp, #248]
    1cfc: cb160387     	sub	x7, x28, x22
    1d00: f10008ff     	cmp	x7, #2
    1d04: 540002a2     	b.hs	0x1d58 <_mech_compact_closed_v2+0x1d58>
    1d08: eb1c02df     	cmp	x22, x28
    1d0c: 540000c2     	b.hs	0x1d24 <_mech_compact_closed_v2+0x1d24>
    1d10: 9e670000     	fmov	d0, x0
    1d14: 9e6700c1     	fmov	d1, x6
    1d18: 1e612800     	fadd	d0, d0, d1
    1d1c: 8b140da0     	add	x0, x13, x20, lsl #3
    1d20: fc367800     	str	d0, [x0, x22, lsl #3]
    1d24: 8b1c0294     	add	x20, x20, x28
    1d28: 91000508     	add	x8, x8, #1
    1d2c: f900bbe4     	str	x4, [sp, #368]
    1d30: f900b7fa     	str	x26, [sp, #360]
    1d34: f900a3eb     	str	x11, [sp, #320]
    1d38: f80c83ef     	stur	x15, [sp, #200]
    1d3c: f80b83fc     	stur	x28, [sp, #184]
    1d40: f80a83ed     	stur	x13, [sp, #168]
    1d44: f80903ea     	stur	x10, [sp, #144]
    1d48: f80683e2     	stur	x2, [sp, #104]
    1d4c: f84b03e2     	ldur	x2, [sp, #176]
    1d50: f84983e0     	ldur	x0, [sp, #152]
    1d54: 17fffc07     	b	0xd70 <_mech_compact_closed_v2+0xd70>
    1d58: 9e670000     	fmov	d0, x0
    1d5c: 4e080400     	dup.2d	v0, v0[0]
    1d60: 9e6700c1     	fmov	d1, x6
    1d64: 4e080421     	dup.2d	v1, v1[0]
    1d68: 4e61d400     	fadd.2d	v0, v0, v1
    1d6c: 8b140da7     	add	x7, x13, x20, lsl #3
    1d70: d37df2c5     	lsl	x5, x22, #3
    1d74: 3ca568e0     	str	q0, [x7, x5]
    1d78: 91000ad6     	add	x22, x22, #2
    1d7c: 17ffffe0     	b	0x1cfc <_mech_compact_closed_v2+0x1cfc>
    1d80: f80d03e1     	stur	x1, [sp, #208]
    1d84: f940b7fa     	ldr	x26, [sp, #360]
    1d88: f940d7ee     	ldr	x14, [sp, #424]
    1d8c: f940a3eb     	ldr	x11, [sp, #320]
    1d90: f940d3e6     	ldr	x6, [sp, #416]
    1d94: f940bbe4     	ldr	x4, [sp, #368]
    1d98: f84683e2     	ldur	x2, [sp, #104]
    1d9c: f940bfe1     	ldr	x1, [sp, #376]
    1da0: cb0a00e0     	sub	x0, x7, x10
    1da4: f100101f     	cmp	x0, #4
    1da8: 54000fc2     	b.hs	0x1fa0 <_mech_compact_closed_v2+0x1fa0>
    1dac: f100081f     	cmp	x0, #2
    1db0: 540006e2     	b.hs	0x1e8c <_mech_compact_closed_v2+0x1e8c>
    1db4: f84f83ed     	ldur	x13, [sp, #248]
    1db8: eb1601bf     	cmp	x13, x22
    1dbc: 54000163     	b.lo	0x1de8 <_mech_compact_closed_v2+0x1de8>
    1dc0: 9100054a     	add	x10, x10, #1
    1dc4: f900d7ee     	str	x14, [sp, #424]
    1dc8: f900d3e6     	str	x6, [sp, #416]
    1dcc: f900bfe1     	str	x1, [sp, #376]
    1dd0: f900bbe4     	str	x4, [sp, #368]
    1dd4: f900b7fa     	str	x26, [sp, #360]
    1dd8: f900a3eb     	str	x11, [sp, #320]
    1ddc: f80683e2     	stur	x2, [sp, #104]
    1de0: f84d03e1     	ldur	x1, [sp, #208]
    1de4: 17fffa4c     	b	0x714 <_mech_compact_closed_v2+0x714>
    1de8: cb0d02c0     	sub	x0, x22, x13
    1dec: f100081f     	cmp	x0, #2
    1df0: 54000262     	b.hs	0x1e3c <_mech_compact_closed_v2+0x1e3c>
    1df4: f84f83e0     	ldur	x0, [sp, #248]
    1df8: 4ebe1fdb     	mov.16b	v27, v30
    1dfc: eb17001f     	cmp	x0, x23
    1e00: 540000a3     	b.lo	0x1e14 <_mech_compact_closed_v2+0x1e14>
    1e04: 9b163545     	madd	x5, x10, x22, x13
    1e08: fc257abb     	str	d27, [x21, x5, lsl #3]
    1e0c: 910005ad     	add	x13, x13, #1
    1e10: 17ffffea     	b	0x1db8 <_mech_compact_closed_v2+0x1db8>
    1e14: 8b0d0f88     	add	x8, x28, x13, lsl #3
    1e18: 9b097c0c     	mul	x12, x0, x9
    1e1c: fc6c6906     	ldr	d6, [x8, x12]
    1e20: 9b177d48     	mul	x8, x10, x23
    1e24: 8b080f28     	add	x8, x25, x8, lsl #3
    1e28: fc607907     	ldr	d7, [x8, x0, lsl #3]
    1e2c: 91000400     	add	x0, x0, #1
    1e30: 1e6608e6     	fmul	d6, d7, d6
    1e34: 1e662b7b     	fadd	d27, d27, d6
    1e38: 17fffff1     	b	0x1dfc <_mech_compact_closed_v2+0x1dfc>
    1e3c: f84f83e0     	ldur	x0, [sp, #248]
    1e40: 4ebf1fe0     	mov.16b	v0, v31
    1e44: eb17001f     	cmp	x0, x23
    1e48: 540000c3     	b.lo	0x1e60 <_mech_compact_closed_v2+0x1e60>
    1e4c: 9b16354c     	madd	x12, x10, x22, x13
    1e50: d37df18c     	lsl	x12, x12, #3
    1e54: 3cac6aa0     	str	q0, [x21, x12]
    1e58: 910009ad     	add	x13, x13, #2
    1e5c: 17ffffd7     	b	0x1db8 <_mech_compact_closed_v2+0x1db8>
    1e60: 8b0d0f8c     	add	x12, x28, x13, lsl #3
    1e64: 9b097c0f     	mul	x15, x0, x9
    1e68: 3cef6990     	ldr	q16, [x12, x15]
    1e6c: 9b177d4c     	mul	x12, x10, x23
    1e70: 8b0c0f2c     	add	x12, x25, x12, lsl #3
    1e74: 8b000d8c     	add	x12, x12, x0, lsl #3
    1e78: 91000400     	add	x0, x0, #1
    1e7c: 4d40cd91     	ld1r.2d	{ v17 }, [x12]
    1e80: 6e70de30     	fmul.2d	v16, v17, v16
    1e84: 4e70d400     	fadd.2d	v0, v0, v16
    1e88: 17ffffef     	b	0x1e44 <_mech_compact_closed_v2+0x1e44>
    1e8c: f84f83ed     	ldur	x13, [sp, #248]
    1e90: eb1601bf     	cmp	x13, x22
    1e94: 54000163     	b.lo	0x1ec0 <_mech_compact_closed_v2+0x1ec0>
    1e98: 9100094a     	add	x10, x10, #2
    1e9c: f900d7ee     	str	x14, [sp, #424]
    1ea0: f900d3e6     	str	x6, [sp, #416]
    1ea4: f900bfe1     	str	x1, [sp, #376]
    1ea8: f900bbe4     	str	x4, [sp, #368]
    1eac: f900b7fa     	str	x26, [sp, #360]
    1eb0: f900a3eb     	str	x11, [sp, #320]
    1eb4: f80683e2     	stur	x2, [sp, #104]
    1eb8: f84d03e1     	ldur	x1, [sp, #208]
    1ebc: 17fffa16     	b	0x714 <_mech_compact_closed_v2+0x714>
    1ec0: cb0d02c0     	sub	x0, x22, x13
    1ec4: f100081f     	cmp	x0, #2
    1ec8: 54000342     	b.hs	0x1f30 <_mech_compact_closed_v2+0x1f30>
    1ecc: f84f83e0     	ldur	x0, [sp, #248]
    1ed0: 4ebe1fc2     	mov.16b	v2, v30
    1ed4: 4ebe1fc3     	mov.16b	v3, v30
    1ed8: eb17001f     	cmp	x0, x23
    1edc: 540000e3     	b.lo	0x1ef8 <_mech_compact_closed_v2+0x1ef8>
    1ee0: 9b163540     	madd	x0, x10, x22, x13
    1ee4: fc207aa2     	str	d2, [x21, x0, lsl #3]
    1ee8: 8b160000     	add	x0, x0, x22
    1eec: fc207aa3     	str	d3, [x21, x0, lsl #3]
    1ef0: 910005ad     	add	x13, x13, #1
    1ef4: 17ffffe7     	b	0x1e90 <_mech_compact_closed_v2+0x1e90>
    1ef8: 8b0d0f83     	add	x3, x28, x13, lsl #3
    1efc: 9b097c05     	mul	x5, x0, x9
    1f00: fc656879     	ldr	d25, [x3, x5]
    1f04: 9b177d43     	mul	x3, x10, x23
    1f08: 8b030f23     	add	x3, x25, x3, lsl #3
    1f0c: 8b000c68     	add	x8, x3, x0, lsl #3
    1f10: fc60787b     	ldr	d27, [x3, x0, lsl #3]
    1f14: fc77791a     	ldr	d26, [x8, x23, lsl #3]
    1f18: 91000400     	add	x0, x0, #1
    1f1c: 1e790b7b     	fmul	d27, d27, d25
    1f20: 1e7b2842     	fadd	d2, d2, d27
    1f24: 1e790b59     	fmul	d25, d26, d25
    1f28: 1e792863     	fadd	d3, d3, d25
    1f2c: 17ffffeb     	b	0x1ed8 <_mech_compact_closed_v2+0x1ed8>
    1f30: f84f83e0     	ldur	x0, [sp, #248]
    1f34: 4ebf1ff6     	mov.16b	v22, v31
    1f38: 4ebf1ff7     	mov.16b	v23, v31
    1f3c: eb17001f     	cmp	x0, x23
    1f40: 54000123     	b.lo	0x1f64 <_mech_compact_closed_v2+0x1f64>
    1f44: 9b163540     	madd	x0, x10, x22, x13
    1f48: d37df003     	lsl	x3, x0, #3
    1f4c: 3ca36ab6     	str	q22, [x21, x3]
    1f50: 8b160000     	add	x0, x0, x22
    1f54: d37df000     	lsl	x0, x0, #3
    1f58: 3ca06ab7     	str	q23, [x21, x0]
    1f5c: 910009ad     	add	x13, x13, #2
    1f60: 17ffffcc     	b	0x1e90 <_mech_compact_closed_v2+0x1e90>
    1f64: 8b0d0f83     	add	x3, x28, x13, lsl #3
    1f68: 9b097c05     	mul	x5, x0, x9
    1f6c: 3ce56860     	ldr	q0, [x3, x5]
    1f70: 9b177d43     	mul	x3, x10, x23
    1f74: 8b030f23     	add	x3, x25, x3, lsl #3
    1f78: 8b000c68     	add	x8, x3, x0, lsl #3
    1f7c: 8b170d03     	add	x3, x8, x23, lsl #3
    1f80: 91000400     	add	x0, x0, #1
    1f84: 4d40cd01     	ld1r.2d	{ v1 }, [x8]
    1f88: 6e60dc21     	fmul.2d	v1, v1, v0
    1f8c: 4e61d6d6     	fadd.2d	v22, v22, v1
    1f90: 4d40cc61     	ld1r.2d	{ v1 }, [x3]
    1f94: 6e60dc20     	fmul.2d	v0, v1, v0
    1f98: 4e60d6f7     	fadd.2d	v23, v23, v0
    1f9c: 17ffffe8     	b	0x1f3c <_mech_compact_closed_v2+0x1f3c>
    1fa0: f84f83ed     	ldur	x13, [sp, #248]
    1fa4: eb1601bf     	cmp	x13, x22
    1fa8: 54000163     	b.lo	0x1fd4 <_mech_compact_closed_v2+0x1fd4>
    1fac: 9100114a     	add	x10, x10, #4
    1fb0: f900d7ee     	str	x14, [sp, #424]
    1fb4: f900d3e6     	str	x6, [sp, #416]
    1fb8: f900bfe1     	str	x1, [sp, #376]
    1fbc: f900bbe4     	str	x4, [sp, #368]
    1fc0: f900b7fa     	str	x26, [sp, #360]
    1fc4: f900a3eb     	str	x11, [sp, #320]
    1fc8: f80683e2     	stur	x2, [sp, #104]
    1fcc: f84d03e1     	ldur	x1, [sp, #208]
    1fd0: 17fff9d1     	b	0x714 <_mech_compact_closed_v2+0x714>
    1fd4: cb0d02c0     	sub	x0, x22, x13
    1fd8: f100081f     	cmp	x0, #2
    1fdc: 54000502     	b.hs	0x207c <_mech_compact_closed_v2+0x207c>
    1fe0: f84f83e0     	ldur	x0, [sp, #248]
    1fe4: 4ebe1fc0     	mov.16b	v0, v30
    1fe8: 4ebe1fc1     	mov.16b	v1, v30
    1fec: 4ebe1fc2     	mov.16b	v2, v30
    1ff0: 4ebe1fc3     	mov.16b	v3, v30
    1ff4: eb17001f     	cmp	x0, x23
    1ff8: 54000163     	b.lo	0x2024 <_mech_compact_closed_v2+0x2024>
    1ffc: 9b163540     	madd	x0, x10, x22, x13
    2000: fc207aa3     	str	d3, [x21, x0, lsl #3]
    2004: 8b160000     	add	x0, x0, x22
    2008: fc207aa2     	str	d2, [x21, x0, lsl #3]
    200c: 8b160000     	add	x0, x0, x22
    2010: fc207aa1     	str	d1, [x21, x0, lsl #3]
    2014: 8b160000     	add	x0, x0, x22
    2018: fc207aa0     	str	d0, [x21, x0, lsl #3]
    201c: 910005ad     	add	x13, x13, #1
    2020: 17ffffe1     	b	0x1fa4 <_mech_compact_closed_v2+0x1fa4>
    2024: 8b0d0f83     	add	x3, x28, x13, lsl #3
    2028: 9b097c05     	mul	x5, x0, x9
    202c: fc656864     	ldr	d4, [x3, x5]
    2030: 9b177d43     	mul	x3, x10, x23
    2034: 8b030f28     	add	x8, x25, x3, lsl #3
    2038: 8b000d03     	add	x3, x8, x0, lsl #3
    203c: fc607906     	ldr	d6, [x8, x0, lsl #3]
    2040: 8b170c68     	add	x8, x3, x23, lsl #3
    2044: fc777867     	ldr	d7, [x3, x23, lsl #3]
    2048: 8b170d03     	add	x3, x8, x23, lsl #3
    204c: fc777910     	ldr	d16, [x8, x23, lsl #3]
    2050: fc777865     	ldr	d5, [x3, x23, lsl #3]
    2054: 91000400     	add	x0, x0, #1
    2058: 1e6408c6     	fmul	d6, d6, d4
    205c: 1e662863     	fadd	d3, d3, d6
    2060: 1e6408e6     	fmul	d6, d7, d4
    2064: 1e662842     	fadd	d2, d2, d6
    2068: 1e640a06     	fmul	d6, d16, d4
    206c: 1e662821     	fadd	d1, d1, d6
    2070: 1e6408a4     	fmul	d4, d5, d4
    2074: 1e642800     	fadd	d0, d0, d4
    2078: 17ffffdf     	b	0x1ff4 <_mech_compact_closed_v2+0x1ff4>
    207c: f84f83e0     	ldur	x0, [sp, #248]
    2080: 4ebf1ff1     	mov.16b	v17, v31
    2084: 4ebf1ff2     	mov.16b	v18, v31
    2088: 4ebf1ff3     	mov.16b	v19, v31
    208c: 4ebf1ff4     	mov.16b	v20, v31
    2090: eb17001f     	cmp	x0, x23
    2094: 540001e3     	b.lo	0x20d0 <_mech_compact_closed_v2+0x20d0>
    2098: 9b163540     	madd	x0, x10, x22, x13
    209c: d37df003     	lsl	x3, x0, #3
    20a0: 3ca36ab1     	str	q17, [x21, x3]
    20a4: 8b160000     	add	x0, x0, x22
    20a8: d37df003     	lsl	x3, x0, #3
    20ac: 3ca36ab2     	str	q18, [x21, x3]
    20b0: 8b160000     	add	x0, x0, x22
    20b4: d37df003     	lsl	x3, x0, #3
    20b8: 3ca36ab3     	str	q19, [x21, x3]
    20bc: 8b160000     	add	x0, x0, x22
    20c0: d37df000     	lsl	x0, x0, #3
    20c4: 3ca06ab4     	str	q20, [x21, x0]
    20c8: 910009ad     	add	x13, x13, #2
    20cc: 17ffffb6     	b	0x1fa4 <_mech_compact_closed_v2+0x1fa4>
    20d0: 8b0d0f83     	add	x3, x28, x13, lsl #3
    20d4: 9b097c05     	mul	x5, x0, x9
    20d8: 3ce56860     	ldr	q0, [x3, x5]
    20dc: 9b177d43     	mul	x3, x10, x23
    20e0: 8b030f23     	add	x3, x25, x3, lsl #3
    20e4: 8b000c6f     	add	x15, x3, x0, lsl #3
    20e8: 8b170dec     	add	x12, x15, x23, lsl #3
    20ec: 8b170d88     	add	x8, x12, x23, lsl #3
    20f0: 8b170d03     	add	x3, x8, x23, lsl #3
    20f4: 91000400     	add	x0, x0, #1
    20f8: 4d40cde1     	ld1r.2d	{ v1 }, [x15]
    20fc: 6e60dc21     	fmul.2d	v1, v1, v0
    2100: 4e61d631     	fadd.2d	v17, v17, v1
    2104: 4d40cd81     	ld1r.2d	{ v1 }, [x12]
    2108: 6e60dc21     	fmul.2d	v1, v1, v0
    210c: 4e61d652     	fadd.2d	v18, v18, v1
    2110: 4d40cd01     	ld1r.2d	{ v1 }, [x8]
    2114: 6e60dc21     	fmul.2d	v1, v1, v0
    2118: 4e61d673     	fadd.2d	v19, v19, v1
    211c: 4d40cc61     	ld1r.2d	{ v1 }, [x3]
    2120: 6e60dc20     	fmul.2d	v0, v1, v0
    2124: 4e60d694     	fadd.2d	v20, v20, v0
    2128: 17ffffda     	b	0x2090 <_mech_compact_closed_v2+0x2090>
    212c: f84683e2     	ldur	x2, [sp, #104]
    2130: f940bbe4     	ldr	x4, [sp, #368]
    2134: f940d7ee     	ldr	x14, [sp, #424]
    2138: f9400803     	ldr	x3, [x0, #16]
    213c: f9402001     	ldr	x1, [x0, #64]
    2140: d29999a5     	mov	x5, #52429
    2144: f2b99985     	movk	x5, #52428, lsl #16
    2148: f2d99985     	movk	x5, #52428, lsl #32
    214c: f2f99985     	movk	x5, #52428, lsl #48
    2150: 9bc57ee5     	umulh	x5, x23, x5
    2154: d343fca5     	lsr	x5, x5, #3
    2158: d2800146     	mov	x6, #10
    215c: 9b067ca6     	mul	x6, x5, x6
    2160: d2800047     	mov	x7, #2
    2164: 92400308     	and	x8, x24, #0x1
    2168: d2800009     	mov	x9, #0
    216c: eb1700df     	cmp	x6, x23
    2170: fa4700a0     	ccmp	x5, x7, #0, eq
    2174: fa492100     	ccmp	x8, x9, #0, hs
    2178: 54004120     	b.eq	0x299c <_mech_compact_closed_v2+0x299c>
    217c: d2955565     	mov	x5, #43691
    2180: f2b55545     	movk	x5, #43690, lsl #16
    2184: f2d55545     	movk	x5, #43690, lsl #32
    2188: f2f55545     	movk	x5, #43690, lsl #48
    218c: 9bc57f05     	umulh	x5, x24, x5
    2190: d2800048     	mov	x8, #2
    2194: d342fca6     	lsr	x6, x5, #2
    2198: d28000c5     	mov	x5, #6
    219c: 9b057cc9     	mul	x9, x6, x5
    21a0: 924002ea     	and	x10, x23, #0x1
    21a4: d280000b     	mov	x11, #0
    21a8: d280006d     	mov	x13, #3
    21ac: 9280000f     	mov	x15, #-1
    21b0: 9b0d3cc5     	madd	x5, x6, x13, x15
    21b4: 8b180307     	add	x7, x24, x24
    21b8: 9b051eec     	madd	x12, x23, x5, x7
    21bc: d343fee7     	lsr	x7, x23, #3
    21c0: d341fee5     	lsr	x5, x23, #1
    21c4: 924004b4     	and	x20, x5, #0x3
    21c8: 8b1400f4     	add	x20, x7, x20
    21cc: 9b0d3e8d     	madd	x13, x20, x13, x15
    21d0: 8b1702ef     	add	x15, x23, x23
    21d4: 9b0d3f0d     	madd	x13, x24, x13, x15
    21d8: eb18013f     	cmp	x9, x24
    21dc: fa4b0140     	ccmp	x10, x11, #0, eq
    21e0: fa4800c0     	ccmp	x6, x8, #0, eq
    21e4: fa4d2182     	ccmp	x12, x13, #2, hs
    21e8: 54002cc3     	b.lo	0x2780 <_mech_compact_closed_v2+0x2780>
    21ec: b5000647     	cbnz	x7, 0x22b4 <_mech_compact_closed_v2+0x22b4>
    21f0: f1000aff     	cmp	x23, #2
    21f4: 540002e2     	b.hs	0x2250 <_mech_compact_closed_v2+0x2250>
    21f8: fd400387     	ldr	d7, [x28]
    21fc: 0f00041a     	movi.2s	v26, #0
    2200: aa1803e5     	mov	x5, x24
    2204: aa1303e6     	mov	x6, x19
    2208: aa0303e7     	mov	x7, x3
    220c: aa1903e8     	mov	x8, x25
    2210: fd4000d0     	ldr	d16, [x6]
    2214: fd400111     	ldr	d17, [x8]
    2218: 1e670a32     	fmul	d18, d17, d7
    221c: 0f000413     	movi.2s	v19, #0
    2220: 1e722a72     	fadd	d18, d19, d18
    2224: fd0000f2     	str	d18, [x7]
    2228: d10004a5     	sub	x5, x5, #1
    222c: 8b170d08     	add	x8, x8, x23, lsl #3
    2230: 910020e7     	add	x7, x7, #8
    2234: 910020c6     	add	x6, x6, #8
    2238: 1e700a30     	fmul	d16, d17, d16
    223c: 1e702b5a     	fadd	d26, d26, d16
    2240: b5fffe85     	cbnz	x5, 0x2210 <_mech_compact_closed_v2+0x2210>
    2244: fd00003a     	str	d26, [x1]
    2248: d2800025     	mov	x5, #1
    224c: 14000098     	b	0x24ac <_mech_compact_closed_v2+0x24ac>
    2250: 3dc00390     	ldr	q16, [x28]
    2254: 4f00e400     	movi.16b	v0, #0
    2258: 0f000411     	movi.2s	v17, #0
    225c: aa1803e5     	mov	x5, x24
    2260: aa1303e6     	mov	x6, x19
    2264: aa0303e7     	mov	x7, x3
    2268: aa1903e8     	mov	x8, x25
    226c: fd4000d2     	ldr	d18, [x6]
    2270: 3dc00113     	ldr	q19, [x8]
    2274: 6e70de74     	fmul.2d	v20, v19, v16
    2278: 1e742a35     	fadd	d21, d17, d20
    227c: 5e180694     	mov	d20, v20[1]
    2280: 1e742ab4     	fadd	d20, d21, d20
    2284: fd0000f4     	str	d20, [x7]
    2288: d10004a5     	sub	x5, x5, #1
    228c: 8b170d08     	add	x8, x8, x23, lsl #3
    2290: 910020e7     	add	x7, x7, #8
    2294: 910020c6     	add	x6, x6, #8
    2298: 4e080652     	dup.2d	v18, v18[0]
    229c: 6e72de72     	fmul.2d	v18, v19, v18
    22a0: 4e72d400     	fadd.2d	v0, v0, v18
    22a4: b5fffe45     	cbnz	x5, 0x226c <_mech_compact_closed_v2+0x226c>
    22a8: 3d800020     	str	q0, [x1]
    22ac: d2800045     	mov	x5, #2
    22b0: 1400007f     	b	0x24ac <_mech_compact_closed_v2+0x24ac>
    22b4: 3dc00397     	ldr	q23, [x28]
    22b8: 3dc00796     	ldr	q22, [x28, #16]
    22bc: 3dc00b95     	ldr	q21, [x28, #32]
    22c0: 3dc00f94     	ldr	q20, [x28, #48]
    22c4: d341ff05     	lsr	x5, x24, #1
    22c8: 4f00e413     	movi.16b	v19, #0
    22cc: d37df2e6     	lsl	x6, x23, #3
    22d0: b4000145     	cbz	x5, 0x22f8 <_mech_compact_closed_v2+0x22f8>
    22d4: aa0303e8     	mov	x8, x3
    22d8: aa1303e9     	mov	x9, x19
    22dc: aa0503ea     	mov	x10, x5
    22e0: aa1903eb     	mov	x11, x25
    22e4: 4eb31e60     	mov.16b	v0, v19
    22e8: 4eb31e61     	mov.16b	v1, v19
    22ec: 4eb31e62     	mov.16b	v2, v19
    22f0: 4eb31e63     	mov.16b	v3, v19
    22f4: 14000009     	b	0x2318 <_mech_compact_closed_v2+0x2318>
    22f8: aa0303e8     	mov	x8, x3
    22fc: aa1303e9     	mov	x9, x19
    2300: aa1903eb     	mov	x11, x25
    2304: 4eb31e60     	mov.16b	v0, v19
    2308: 4eb31e61     	mov.16b	v1, v19
    230c: 4eb31e62     	mov.16b	v2, v19
    2310: 4eb31e63     	mov.16b	v3, v19
    2314: 1400003c     	b	0x2404 <_mech_compact_closed_v2+0x2404>
    2318: 3dc00138     	ldr	q24, [x9]
    231c: 3dc0017f     	ldr	q31, [x11]
    2320: 8b170d6c     	add	x12, x11, x23, lsl #3
    2324: 3ce66964     	ldr	q4, [x11, x6]
    2328: 3dc0057d     	ldr	q29, [x11, #16]
    232c: 9100416d     	add	x13, x11, #16
    2330: 3ce669be     	ldr	q30, [x13, x6]
    2334: 3dc0097b     	ldr	q27, [x11, #32]
    2338: 9100816d     	add	x13, x11, #32
    233c: 3ce669bc     	ldr	q28, [x13, x6]
    2340: 3dc00d79     	ldr	q25, [x11, #48]
    2344: 9100c16b     	add	x11, x11, #48
    2348: 3ce6697a     	ldr	q26, [x11, x6]
    234c: 6e77dfe5     	fmul.2d	v5, v31, v23
    2350: 6e77dc86     	fmul.2d	v6, v4, v23
    2354: 4ec618a7     	uzp1.2d	v7, v5, v6
    2358: 4e67d667     	fadd.2d	v7, v19, v7
    235c: 4ec658a5     	uzp2.2d	v5, v5, v6
    2360: 4e65d4e5     	fadd.2d	v5, v7, v5
    2364: 6e76dfa6     	fmul.2d	v6, v29, v22
    2368: 6e76dfc7     	fmul.2d	v7, v30, v22
    236c: 4ec718d0     	uzp1.2d	v16, v6, v7
    2370: 4e70d4a5     	fadd.2d	v5, v5, v16
    2374: 4ec758c6     	uzp2.2d	v6, v6, v7
    2378: 4e66d4a5     	fadd.2d	v5, v5, v6
    237c: 6e75df66     	fmul.2d	v6, v27, v21
    2380: 6e75df87     	fmul.2d	v7, v28, v21
    2384: 4ec718d0     	uzp1.2d	v16, v6, v7
    2388: 4e70d4a5     	fadd.2d	v5, v5, v16
    238c: 4ec758c6     	uzp2.2d	v6, v6, v7
    2390: 4e66d4a5     	fadd.2d	v5, v5, v6
    2394: 6e74df26     	fmul.2d	v6, v25, v20
    2398: 6e74df47     	fmul.2d	v7, v26, v20
    239c: 4ec718d0     	uzp1.2d	v16, v6, v7
    23a0: 4e70d4a5     	fadd.2d	v5, v5, v16
    23a4: 4ec758c6     	uzp2.2d	v6, v6, v7
    23a8: 4e66d4a5     	fadd.2d	v5, v5, v6
    23ac: 3d800105     	str	q5, [x8]
    23b0: d100054a     	sub	x10, x10, #1
    23b4: 8b170d8b     	add	x11, x12, x23, lsl #3
    23b8: 91004108     	add	x8, x8, #16
    23bc: 91004129     	add	x9, x9, #16
    23c0: 4fd893ff     	fmul.2d	v31, v31, v24[0]
    23c4: 4e7fd47f     	fadd.2d	v31, v3, v31
    23c8: 4fd89883     	fmul.2d	v3, v4, v24[1]
    23cc: 4e63d7e3     	fadd.2d	v3, v31, v3
    23d0: 4fd893bd     	fmul.2d	v29, v29, v24[0]
    23d4: 4e7dd45d     	fadd.2d	v29, v2, v29
    23d8: 4fd89bde     	fmul.2d	v30, v30, v24[1]
    23dc: 4e7ed7a2     	fadd.2d	v2, v29, v30
    23e0: 4fd8937b     	fmul.2d	v27, v27, v24[0]
    23e4: 4e7bd43b     	fadd.2d	v27, v1, v27
    23e8: 4fd89b9c     	fmul.2d	v28, v28, v24[1]
    23ec: 4e7cd761     	fadd.2d	v1, v27, v28
    23f0: 4fd89339     	fmul.2d	v25, v25, v24[0]
    23f4: 4e79d419     	fadd.2d	v25, v0, v25
    23f8: 4fd89b58     	fmul.2d	v24, v26, v24[1]
    23fc: 4e78d720     	fadd.2d	v0, v25, v24
    2400: b5fff8ca     	cbnz	x10, 0x2318 <_mech_compact_closed_v2+0x2318>
    2404: 36000438     	tbz	w24, #0, 0x2488 <_mech_compact_closed_v2+0x2488>
    2408: fd40013f     	ldr	d31, [x9]
    240c: 3dc00164     	ldr	q4, [x11]
    2410: 3dc0057e     	ldr	q30, [x11, #16]
    2414: 3dc0097d     	ldr	q29, [x11, #32]
    2418: 3dc00d7c     	ldr	q28, [x11, #48]
    241c: 0f000405     	movi.2s	v5, #0
    2420: 6e77dc86     	fmul.2d	v6, v4, v23
    2424: 1e6628a5     	fadd	d5, d5, d6
    2428: 5e1804c6     	mov	d6, v6[1]
    242c: 1e6628a5     	fadd	d5, d5, d6
    2430: 6e76dfc6     	fmul.2d	v6, v30, v22
    2434: 1e6628a5     	fadd	d5, d5, d6
    2438: 5e1804c6     	mov	d6, v6[1]
    243c: 1e6628a5     	fadd	d5, d5, d6
    2440: 6e75dfa6     	fmul.2d	v6, v29, v21
    2444: 1e6628a5     	fadd	d5, d5, d6
    2448: 5e1804c6     	mov	d6, v6[1]
    244c: 1e6628a5     	fadd	d5, d5, d6
    2450: 6e74df86     	fmul.2d	v6, v28, v20
    2454: 1e6628a5     	fadd	d5, d5, d6
    2458: 5e1804c6     	mov	d6, v6[1]
    245c: 1e6628a5     	fadd	d5, d5, d6
    2460: fd000105     	str	d5, [x8]
    2464: 4e0807ff     	dup.2d	v31, v31[0]
    2468: 6e7fdc84     	fmul.2d	v4, v4, v31
    246c: 4e64d463     	fadd.2d	v3, v3, v4
    2470: 6e7fdfde     	fmul.2d	v30, v30, v31
    2474: 4e7ed442     	fadd.2d	v2, v2, v30
    2478: 6e7fdfbd     	fmul.2d	v29, v29, v31
    247c: 4e7dd421     	fadd.2d	v1, v1, v29
    2480: 6e7fdf9d     	fmul.2d	v29, v28, v31
    2484: 4e7dd400     	fadd.2d	v0, v0, v29
    2488: 3d800023     	str	q3, [x1]
    248c: 3d800422     	str	q2, [x1, #16]
    2490: 3d800821     	str	q1, [x1, #32]
    2494: 3d800c20     	str	q0, [x1, #48]
    2498: d2800008     	mov	x8, #0
    249c: d10004e7     	sub	x7, x7, #1
    24a0: eb07011f     	cmp	x8, x7
    24a4: 54000703     	b.lo	0x2584 <_mech_compact_closed_v2+0x2584>
    24a8: 927df2e5     	and	x5, x23, #0xfffffffffffffff8
    24ac: d2800006     	mov	x6, #0
    24b0: cb0502e7     	sub	x7, x23, x5
    24b4: d341fce8     	lsr	x8, x7, #1
    24b8: eb0800df     	cmp	x6, x8
    24bc: 540002e3     	b.lo	0x2518 <_mech_compact_closed_v2+0x2518>
    24c0: 36003327     	tbz	w7, #0, 0x2b24 <_mech_compact_closed_v2+0x2b24>
    24c4: d10006e5     	sub	x5, x23, #1
    24c8: fc657b80     	ldr	d0, [x28, x5, lsl #3]
    24cc: 8b050f2f     	add	x15, x25, x5, lsl #3
    24d0: 0f000413     	movi.2s	v19, #0
    24d4: aa1803e6     	mov	x6, x24
    24d8: aa0303e7     	mov	x7, x3
    24dc: fd400261     	ldr	d1, [x19]
    24e0: fd4000e3     	ldr	d3, [x7]
    24e4: fd4001e2     	ldr	d2, [x15]
    24e8: 1e600844     	fmul	d4, d2, d0
    24ec: 1e642863     	fadd	d3, d3, d4
    24f0: fd0000e3     	str	d3, [x7]
    24f4: d10004c6     	sub	x6, x6, #1
    24f8: 8b170def     	add	x15, x15, x23, lsl #3
    24fc: 910020e7     	add	x7, x7, #8
    2500: 91002273     	add	x19, x19, #8
    2504: 1e610841     	fmul	d1, d2, d1
    2508: 1e612a73     	fadd	d19, d19, d1
    250c: b5fffe86     	cbnz	x6, 0x24dc <_mech_compact_closed_v2+0x24dc>
    2510: fc257833     	str	d19, [x1, x5, lsl #3]
    2514: 14000184     	b	0x2b24 <_mech_compact_closed_v2+0x2b24>
    2518: 8b0604aa     	add	x10, x5, x6, lsl #1
    251c: d37df149     	lsl	x9, x10, #3
    2520: 3ce96b80     	ldr	q0, [x28, x9]
    2524: 8b0a0f2a     	add	x10, x25, x10, lsl #3
    2528: 4f00e401     	movi.16b	v1, #0
    252c: aa1803eb     	mov	x11, x24
    2530: aa1303ec     	mov	x12, x19
    2534: aa0303ed     	mov	x13, x3
    2538: fd400182     	ldr	d2, [x12]
    253c: fd4001a4     	ldr	d4, [x13]
    2540: 3dc00143     	ldr	q3, [x10]
    2544: 6e60dc65     	fmul.2d	v5, v3, v0
    2548: 1e652884     	fadd	d4, d4, d5
    254c: 5e1804a5     	mov	d5, v5[1]
    2550: 1e652884     	fadd	d4, d4, d5
    2554: fd0001a4     	str	d4, [x13]
    2558: d100056b     	sub	x11, x11, #1
    255c: 8b170d4a     	add	x10, x10, x23, lsl #3
    2560: 910021ad     	add	x13, x13, #8
    2564: 9100218c     	add	x12, x12, #8
    2568: 4e080442     	dup.2d	v2, v2[0]
    256c: 6e62dc62     	fmul.2d	v2, v3, v2
    2570: 4e62d421     	fadd.2d	v1, v1, v2
    2574: b5fffe2b     	cbnz	x11, 0x2538 <_mech_compact_closed_v2+0x2538>
    2578: 3ca96821     	str	q1, [x1, x9]
    257c: 910004c6     	add	x6, x6, #1
    2580: 17ffffce     	b	0x24b8 <_mech_compact_closed_v2+0x24b8>
    2584: 91000508     	add	x8, x8, #1
    2588: d37ae509     	lsl	x9, x8, #6
    258c: 3ce96b87     	ldr	q7, [x28, x9]
    2590: 9100438a     	add	x10, x28, #16
    2594: 3ce96946     	ldr	q6, [x10, x9]
    2598: 9100838a     	add	x10, x28, #32
    259c: 3ce96945     	ldr	q5, [x10, x9]
    25a0: 9100c38a     	add	x10, x28, #48
    25a4: 3ce96944     	ldr	q4, [x10, x9]
    25a8: 8b081b2d     	add	x13, x25, x8, lsl #6
    25ac: b4000125     	cbz	x5, 0x25d0 <_mech_compact_closed_v2+0x25d0>
    25b0: aa0303ea     	mov	x10, x3
    25b4: aa1303eb     	mov	x11, x19
    25b8: aa0503ec     	mov	x12, x5
    25bc: 4eb31e60     	mov.16b	v0, v19
    25c0: 4eb31e61     	mov.16b	v1, v19
    25c4: 4eb31e62     	mov.16b	v2, v19
    25c8: 4eb31e63     	mov.16b	v3, v19
    25cc: 14000008     	b	0x25ec <_mech_compact_closed_v2+0x25ec>
    25d0: aa0303ea     	mov	x10, x3
    25d4: aa1303eb     	mov	x11, x19
    25d8: 4eb31e60     	mov.16b	v0, v19
    25dc: 4eb31e61     	mov.16b	v1, v19
    25e0: 4eb31e62     	mov.16b	v2, v19
    25e4: 4eb31e63     	mov.16b	v3, v19
    25e8: 1400003d     	b	0x26dc <_mech_compact_closed_v2+0x26dc>
    25ec: 3dc00170     	ldr	q16, [x11]
    25f0: 3dc0015a     	ldr	q26, [x10]
    25f4: 3dc001b8     	ldr	q24, [x13]
    25f8: 8b170daf     	add	x15, x13, x23, lsl #3
    25fc: 3ce669b9     	ldr	q25, [x13, x6]
    2600: 3dc005b6     	ldr	q22, [x13, #16]
    2604: 910041b4     	add	x20, x13, #16
    2608: 3ce66a97     	ldr	q23, [x20, x6]
    260c: 3dc009b4     	ldr	q20, [x13, #32]
    2610: 910081b4     	add	x20, x13, #32
    2614: 3ce66a95     	ldr	q21, [x20, x6]
    2618: 3dc00db1     	ldr	q17, [x13, #48]
    261c: 9100c1ad     	add	x13, x13, #48
    2620: 3ce669b2     	ldr	q18, [x13, x6]
    2624: 6e67df1b     	fmul.2d	v27, v24, v7
    2628: 6e67df3c     	fmul.2d	v28, v25, v7
    262c: 4edc1b7d     	uzp1.2d	v29, v27, v28
    2630: 4e7dd75a     	fadd.2d	v26, v26, v29
    2634: 4edc5b7b     	uzp2.2d	v27, v27, v28
    2638: 4e7bd75a     	fadd.2d	v26, v26, v27
    263c: 6e66dedb     	fmul.2d	v27, v22, v6
    2640: 6e66defc     	fmul.2d	v28, v23, v6
    2644: 4edc1b7d     	uzp1.2d	v29, v27, v28
    2648: 4e7dd75a     	fadd.2d	v26, v26, v29
    264c: 4edc5b7b     	uzp2.2d	v27, v27, v28
    2650: 4e7bd75a     	fadd.2d	v26, v26, v27
    2654: 6e65de9b     	fmul.2d	v27, v20, v5
    2658: 6e65debc     	fmul.2d	v28, v21, v5
    265c: 4edc1b7d     	uzp1.2d	v29, v27, v28
    2660: 4e7dd75a     	fadd.2d	v26, v26, v29
    2664: 4edc5b7b     	uzp2.2d	v27, v27, v28
    2668: 4e7bd75a     	fadd.2d	v26, v26, v27
    266c: 6e64de3b     	fmul.2d	v27, v17, v4
    2670: 6e64de5c     	fmul.2d	v28, v18, v4
    2674: 4edc1b7d     	uzp1.2d	v29, v27, v28
    2678: 4e7dd75a     	fadd.2d	v26, v26, v29
    267c: 4edc5b7b     	uzp2.2d	v27, v27, v28
    2680: 4e7bd75a     	fadd.2d	v26, v26, v27
    2684: 3d80015a     	str	q26, [x10]
    2688: d100058c     	sub	x12, x12, #1
    268c: 8b170ded     	add	x13, x15, x23, lsl #3
    2690: 9100414a     	add	x10, x10, #16
    2694: 9100416b     	add	x11, x11, #16
    2698: 4fd09318     	fmul.2d	v24, v24, v16[0]
    269c: 4e78d463     	fadd.2d	v3, v3, v24
    26a0: 4fd09b38     	fmul.2d	v24, v25, v16[1]
    26a4: 4e78d463     	fadd.2d	v3, v3, v24
    26a8: 4fd092d6     	fmul.2d	v22, v22, v16[0]
    26ac: 4e76d442     	fadd.2d	v2, v2, v22
    26b0: 4fd09af6     	fmul.2d	v22, v23, v16[1]
    26b4: 4e76d442     	fadd.2d	v2, v2, v22
    26b8: 4fd09294     	fmul.2d	v20, v20, v16[0]
    26bc: 4e74d421     	fadd.2d	v1, v1, v20
    26c0: 4fd09ab4     	fmul.2d	v20, v21, v16[1]
    26c4: 4e74d421     	fadd.2d	v1, v1, v20
    26c8: 4fd09231     	fmul.2d	v17, v17, v16[0]
    26cc: 4e71d400     	fadd.2d	v0, v0, v17
    26d0: 4fd09a50     	fmul.2d	v16, v18, v16[1]
    26d4: 4e70d400     	fadd.2d	v0, v0, v16
    26d8: b5fff8ac     	cbnz	x12, 0x25ec <_mech_compact_closed_v2+0x25ec>
    26dc: 36000438     	tbz	w24, #0, 0x2760 <_mech_compact_closed_v2+0x2760>
    26e0: fd400172     	ldr	d18, [x11]
    26e4: fd400156     	ldr	d22, [x10]
    26e8: 3dc001b5     	ldr	q21, [x13]
    26ec: 3dc005b4     	ldr	q20, [x13, #16]
    26f0: 3dc009b1     	ldr	q17, [x13, #32]
    26f4: 3dc00db0     	ldr	q16, [x13, #48]
    26f8: 6e67dea7     	fmul.2d	v7, v21, v7
    26fc: 1e672ad6     	fadd	d22, d22, d7
    2700: 5e1804e7     	mov	d7, v7[1]
    2704: 1e672ac7     	fadd	d7, d22, d7
    2708: 6e66de86     	fmul.2d	v6, v20, v6
    270c: 1e6628e7     	fadd	d7, d7, d6
    2710: 5e1804c6     	mov	d6, v6[1]
    2714: 1e6628e6     	fadd	d6, d7, d6
    2718: 6e65de25     	fmul.2d	v5, v17, v5
    271c: 1e6528c6     	fadd	d6, d6, d5
    2720: 5e1804a5     	mov	d5, v5[1]
    2724: 1e6528c5     	fadd	d5, d6, d5
    2728: 6e64de04     	fmul.2d	v4, v16, v4
    272c: 1e6428a5     	fadd	d5, d5, d4
    2730: 5e180484     	mov	d4, v4[1]
    2734: 1e6428a4     	fadd	d4, d5, d4
    2738: fd000144     	str	d4, [x10]
    273c: 4e080644     	dup.2d	v4, v18[0]
    2740: 6e64dea5     	fmul.2d	v5, v21, v4
    2744: 4e65d463     	fadd.2d	v3, v3, v5
    2748: 6e64de85     	fmul.2d	v5, v20, v4
    274c: 4e65d442     	fadd.2d	v2, v2, v5
    2750: 6e64de25     	fmul.2d	v5, v17, v4
    2754: 4e65d421     	fadd.2d	v1, v1, v5
    2758: 6e64de04     	fmul.2d	v4, v16, v4
    275c: 4e64d400     	fadd.2d	v0, v0, v4
    2760: 3ca96823     	str	q3, [x1, x9]
    2764: 9100402a     	add	x10, x1, #16
    2768: 3ca96942     	str	q2, [x10, x9]
    276c: 9100802a     	add	x10, x1, #32
    2770: 3ca96941     	str	q1, [x10, x9]
    2774: 9100c02a     	add	x10, x1, #48
    2778: 3ca96940     	str	q0, [x10, x9]
    277c: 17ffff49     	b	0x24a0 <_mech_compact_closed_v2+0x24a0>
    2780: 3dc00271     	ldr	q17, [x19]
    2784: 3dc00672     	ldr	q18, [x19, #16]
    2788: 3dc00a73     	ldr	q19, [x19, #32]
    278c: 4f00e410     	movi.16b	v16, #0
    2790: d37df2e9     	lsl	x9, x23, #3
    2794: d280030a     	mov	x10, #24
    2798: 9b0a7eea     	mul	x10, x23, x10
    279c: d37beaeb     	lsl	x11, x23, #5
    27a0: d280050c     	mov	x12, #40
    27a4: 9b0c7eec     	mul	x12, x23, x12
    27a8: aa0503e7     	mov	x7, x5
    27ac: aa0103e8     	mov	x8, x1
    27b0: aa1c03ed     	mov	x13, x28
    27b4: aa1903ef     	mov	x15, x25
    27b8: 4eb01e00     	mov.16b	v0, v16
    27bc: 4eb01e01     	mov.16b	v1, v16
    27c0: 4eb01e02     	mov.16b	v2, v16
    27c4: 3dc001b4     	ldr	q20, [x13]
    27c8: 3dc001f9     	ldr	q25, [x15]
    27cc: 3ce969fa     	ldr	q26, [x15, x9]
    27d0: 3cf779f7     	ldr	q23, [x15, x23, lsl #4]
    27d4: 3cea69f8     	ldr	q24, [x15, x10]
    27d8: 3ceb69f5     	ldr	q21, [x15, x11]
    27dc: 3cec69f6     	ldr	q22, [x15, x12]
    27e0: 4fd1933b     	fmul.2d	v27, v25, v17[0]
    27e4: 4e7bd61b     	fadd.2d	v27, v16, v27
    27e8: 4fd19b5c     	fmul.2d	v28, v26, v17[1]
    27ec: 4e7cd77b     	fadd.2d	v27, v27, v28
    27f0: 4fd292fc     	fmul.2d	v28, v23, v18[0]
    27f4: 4e7cd77b     	fadd.2d	v27, v27, v28
    27f8: 4fd29b1c     	fmul.2d	v28, v24, v18[1]
    27fc: 4e7cd77b     	fadd.2d	v27, v27, v28
    2800: 4fd392bc     	fmul.2d	v28, v21, v19[0]
    2804: 4e7cd77b     	fadd.2d	v27, v27, v28
    2808: 4fd39adc     	fmul.2d	v28, v22, v19[1]
    280c: 4e7cd77b     	fadd.2d	v27, v27, v28
    2810: 3d80011b     	str	q27, [x8]
    2814: d10004e7     	sub	x7, x7, #1
    2818: 910041ef     	add	x15, x15, #16
    281c: 910041ad     	add	x13, x13, #16
    2820: 91004108     	add	x8, x8, #16
    2824: 6e74df39     	fmul.2d	v25, v25, v20
    2828: 6e74df5a     	fmul.2d	v26, v26, v20
    282c: 4eda1b3b     	uzp1.2d	v27, v25, v26
    2830: 4e7bd45b     	fadd.2d	v27, v2, v27
    2834: 4eda5b39     	uzp2.2d	v25, v25, v26
    2838: 4e79d762     	fadd.2d	v2, v27, v25
    283c: 6e74def7     	fmul.2d	v23, v23, v20
    2840: 6e74df18     	fmul.2d	v24, v24, v20
    2844: 4ed81af9     	uzp1.2d	v25, v23, v24
    2848: 4e79d439     	fadd.2d	v25, v1, v25
    284c: 4ed85af7     	uzp2.2d	v23, v23, v24
    2850: 4e77d721     	fadd.2d	v1, v25, v23
    2854: 6e74deb5     	fmul.2d	v21, v21, v20
    2858: 6e74ded4     	fmul.2d	v20, v22, v20
    285c: 4ed41ab6     	uzp1.2d	v22, v21, v20
    2860: 4e76d416     	fadd.2d	v22, v0, v22
    2864: 4ed45ab4     	uzp2.2d	v20, v21, v20
    2868: 4e74d6c0     	fadd.2d	v0, v22, v20
    286c: b5fffac7     	cbnz	x7, 0x27c4 <_mech_compact_closed_v2+0x27c4>
    2870: 3d800062     	str	q2, [x3]
    2874: 3d800461     	str	q1, [x3, #16]
    2878: 3d800860     	str	q0, [x3, #32]
    287c: d2800007     	mov	x7, #0
    2880: d10004c6     	sub	x6, x6, #1
    2884: eb0600ff     	cmp	x7, x6
    2888: 540014e2     	b.hs	0x2b24 <_mech_compact_closed_v2+0x2b24>
    288c: 910004e7     	add	x7, x7, #1
    2890: d2800608     	mov	x8, #48
    2894: 9b087ce8     	mul	x8, x7, x8
    2898: 3ce86a74     	ldr	q20, [x19, x8]
    289c: 9100426d     	add	x13, x19, #16
    28a0: 3ce869b5     	ldr	q21, [x13, x8]
    28a4: 9100826d     	add	x13, x19, #32
    28a8: 3ce869b6     	ldr	q22, [x13, x8]
    28ac: d28000cd     	mov	x13, #6
    28b0: 9b0d7ced     	mul	x13, x7, x13
    28b4: 9b177dad     	mul	x13, x13, x23
    28b8: 8b0d0f2d     	add	x13, x25, x13, lsl #3
    28bc: aa0503ef     	mov	x15, x5
    28c0: aa0103f4     	mov	x20, x1
    28c4: aa1c03f5     	mov	x21, x28
    28c8: 4eb01e07     	mov.16b	v7, v16
    28cc: 4eb01e11     	mov.16b	v17, v16
    28d0: 4eb01e12     	mov.16b	v18, v16
    28d4: 3dc002b7     	ldr	q23, [x21]
    28d8: 3dc0029e     	ldr	q30, [x20]
    28dc: 3dc001bc     	ldr	q28, [x13]
    28e0: 3ce969bd     	ldr	q29, [x13, x9]
    28e4: 3cf779ba     	ldr	q26, [x13, x23, lsl #4]
    28e8: 3cea69bb     	ldr	q27, [x13, x10]
    28ec: 3ceb69b8     	ldr	q24, [x13, x11]
    28f0: 3cec69b9     	ldr	q25, [x13, x12]
    28f4: 4fd4939f     	fmul.2d	v31, v28, v20[0]
    28f8: 4e7fd7de     	fadd.2d	v30, v30, v31
    28fc: 4fd49bbf     	fmul.2d	v31, v29, v20[1]
    2900: 4e7fd7de     	fadd.2d	v30, v30, v31
    2904: 4fd5935f     	fmul.2d	v31, v26, v21[0]
    2908: 4e7fd7de     	fadd.2d	v30, v30, v31
    290c: 4fd59b7f     	fmul.2d	v31, v27, v21[1]
    2910: 4e7fd7de     	fadd.2d	v30, v30, v31
    2914: 4fd6931f     	fmul.2d	v31, v24, v22[0]
    2918: 4e7fd7de     	fadd.2d	v30, v30, v31
    291c: 4fd69b3f     	fmul.2d	v31, v25, v22[1]
    2920: 4e7fd7de     	fadd.2d	v30, v30, v31
    2924: 3d80029e     	str	q30, [x20]
    2928: d10005ef     	sub	x15, x15, #1
    292c: 910041ad     	add	x13, x13, #16
    2930: 910042b5     	add	x21, x21, #16
    2934: 91004294     	add	x20, x20, #16
    2938: 6e77df9c     	fmul.2d	v28, v28, v23
    293c: 6e77dfbd     	fmul.2d	v29, v29, v23
    2940: 4edd1b9e     	uzp1.2d	v30, v28, v29
    2944: 4e7ed4fe     	fadd.2d	v30, v7, v30
    2948: 4edd5b9c     	uzp2.2d	v28, v28, v29
    294c: 4e7cd7c7     	fadd.2d	v7, v30, v28
    2950: 6e77df5a     	fmul.2d	v26, v26, v23
    2954: 6e77df7b     	fmul.2d	v27, v27, v23
    2958: 4edb1b5c     	uzp1.2d	v28, v26, v27
    295c: 4e7cd65c     	fadd.2d	v28, v18, v28
    2960: 4edb5b5a     	uzp2.2d	v26, v26, v27
    2964: 4e7ad792     	fadd.2d	v18, v28, v26
    2968: 6e77df18     	fmul.2d	v24, v24, v23
    296c: 6e77df37     	fmul.2d	v23, v25, v23
    2970: 4ed71b19     	uzp1.2d	v25, v24, v23
    2974: 4e79d639     	fadd.2d	v25, v17, v25
    2978: 4ed75b17     	uzp2.2d	v23, v24, v23
    297c: 4e77d731     	fadd.2d	v17, v25, v23
    2980: b5fffaaf     	cbnz	x15, 0x28d4 <_mech_compact_closed_v2+0x28d4>
    2984: 3ca86867     	str	q7, [x3, x8]
    2988: 9100406d     	add	x13, x3, #16
    298c: 3ca869b2     	str	q18, [x13, x8]
    2990: 9100806d     	add	x13, x3, #32
    2994: 3ca869b1     	str	q17, [x13, x8]
    2998: 17ffffbb     	b	0x2884 <_mech_compact_closed_v2+0x2884>
    299c: 3dc0039d     	ldr	q29, [x28]
    29a0: 3dc0079e     	ldr	q30, [x28, #16]
    29a4: 3dc00b9f     	ldr	q31, [x28, #32]
    29a8: 3dc00f80     	ldr	q0, [x28, #48]
    29ac: 3dc01381     	ldr	q1, [x28, #64]
    29b0: d341ff06     	lsr	x6, x24, #1
    29b4: 4f00e41c     	movi.16b	v28, #0
    29b8: d37df2e7     	lsl	x7, x23, #3
    29bc: aa0603e8     	mov	x8, x6
    29c0: aa1303e9     	mov	x9, x19
    29c4: aa0303ea     	mov	x10, x3
    29c8: aa1903ec     	mov	x12, x25
    29cc: 4ebc1f82     	mov.16b	v2, v28
    29d0: 4ebc1f83     	mov.16b	v3, v28
    29d4: 4ebc1f84     	mov.16b	v4, v28
    29d8: 4ebc1f85     	mov.16b	v5, v28
    29dc: 4ebc1f86     	mov.16b	v6, v28
    29e0: 3dc00127     	ldr	q7, [x9]
    29e4: 3dc00198     	ldr	q24, [x12]
    29e8: 8b170d8b     	add	x11, x12, x23, lsl #3
    29ec: 3ce76999     	ldr	q25, [x12, x7]
    29f0: 3dc00596     	ldr	q22, [x12, #16]
    29f4: 9100418d     	add	x13, x12, #16
    29f8: 3ce769b7     	ldr	q23, [x13, x7]
    29fc: 3dc00994     	ldr	q20, [x12, #32]
    2a00: 9100818d     	add	x13, x12, #32
    2a04: 3ce769b5     	ldr	q21, [x13, x7]
    2a08: 3dc00d92     	ldr	q18, [x12, #48]
    2a0c: 9100c18d     	add	x13, x12, #48
    2a10: 3ce769b3     	ldr	q19, [x13, x7]
    2a14: 3dc01190     	ldr	q16, [x12, #64]
    2a18: 9101018c     	add	x12, x12, #64
    2a1c: 3ce76991     	ldr	q17, [x12, x7]
    2a20: 6e7ddf1a     	fmul.2d	v26, v24, v29
    2a24: 6e7ddf3b     	fmul.2d	v27, v25, v29
    2a28: 4edb1b48     	uzp1.2d	v8, v26, v27
    2a2c: 4e68d788     	fadd.2d	v8, v28, v8
    2a30: 4edb5b5a     	uzp2.2d	v26, v26, v27
    2a34: 4e7ad51a     	fadd.2d	v26, v8, v26
    2a38: 6e7ededb     	fmul.2d	v27, v22, v30
    2a3c: 6e7edee8     	fmul.2d	v8, v23, v30
    2a40: 4ec81b69     	uzp1.2d	v9, v27, v8
    2a44: 4e69d75a     	fadd.2d	v26, v26, v9
    2a48: 4ec85b7b     	uzp2.2d	v27, v27, v8
    2a4c: 4e7bd75a     	fadd.2d	v26, v26, v27
    2a50: 6e7fde9b     	fmul.2d	v27, v20, v31
    2a54: 6e7fdea8     	fmul.2d	v8, v21, v31
    2a58: 4ec81b69     	uzp1.2d	v9, v27, v8
    2a5c: 4e69d75a     	fadd.2d	v26, v26, v9
    2a60: 4ec85b7b     	uzp2.2d	v27, v27, v8
    2a64: 4e7bd75a     	fadd.2d	v26, v26, v27
    2a68: 6e60de5b     	fmul.2d	v27, v18, v0
    2a6c: 6e60de68     	fmul.2d	v8, v19, v0
    2a70: 4ec81b69     	uzp1.2d	v9, v27, v8
    2a74: 4e69d75a     	fadd.2d	v26, v26, v9
    2a78: 4ec85b7b     	uzp2.2d	v27, v27, v8
    2a7c: 4e7bd75a     	fadd.2d	v26, v26, v27
    2a80: 6e61de1b     	fmul.2d	v27, v16, v1
    2a84: 6e61de28     	fmul.2d	v8, v17, v1
    2a88: 4ec81b69     	uzp1.2d	v9, v27, v8
    2a8c: 4e69d75a     	fadd.2d	v26, v26, v9
    2a90: 4ec85b7b     	uzp2.2d	v27, v27, v8
    2a94: 4e7bd75a     	fadd.2d	v26, v26, v27
    2a98: 3d80015a     	str	q26, [x10]
    2a9c: d1000508     	sub	x8, x8, #1
    2aa0: 8b170d6c     	add	x12, x11, x23, lsl #3
    2aa4: 9100414a     	add	x10, x10, #16
    2aa8: 91004129     	add	x9, x9, #16
    2aac: 4fc79318     	fmul.2d	v24, v24, v7[0]
    2ab0: 4e78d4c6     	fadd.2d	v6, v6, v24
    2ab4: 4fc79b38     	fmul.2d	v24, v25, v7[1]
    2ab8: 4e78d4c6     	fadd.2d	v6, v6, v24
    2abc: 4fc792d6     	fmul.2d	v22, v22, v7[0]
    2ac0: 4e76d4a5     	fadd.2d	v5, v5, v22
    2ac4: 4fc79af6     	fmul.2d	v22, v23, v7[1]
    2ac8: 4e76d4a5     	fadd.2d	v5, v5, v22
    2acc: 4fc79294     	fmul.2d	v20, v20, v7[0]
    2ad0: 4e74d484     	fadd.2d	v4, v4, v20
    2ad4: 4fc79ab4     	fmul.2d	v20, v21, v7[1]
    2ad8: 4e74d484     	fadd.2d	v4, v4, v20
    2adc: 4fc79252     	fmul.2d	v18, v18, v7[0]
    2ae0: 4e72d463     	fadd.2d	v3, v3, v18
    2ae4: 4fc79a72     	fmul.2d	v18, v19, v7[1]
    2ae8: 4e72d463     	fadd.2d	v3, v3, v18
    2aec: 4fc79210     	fmul.2d	v16, v16, v7[0]
    2af0: 4e70d442     	fadd.2d	v2, v2, v16
    2af4: 4fc79a27     	fmul.2d	v7, v17, v7[1]
    2af8: 4e67d442     	fadd.2d	v2, v2, v7
    2afc: b5fff728     	cbnz	x8, 0x29e0 <_mech_compact_closed_v2+0x29e0>
    2b00: 3d800026     	str	q6, [x1]
    2b04: 3d800425     	str	q5, [x1, #16]
    2b08: 3d800824     	str	q4, [x1, #32]
    2b0c: 3d800c23     	str	q3, [x1, #48]
    2b10: 3d801022     	str	q2, [x1, #64]
    2b14: d2800008     	mov	x8, #0
    2b18: d10004a9     	sub	x9, x5, #1
    2b1c: eb09011f     	cmp	x8, x9
    2b20: 540007a3     	b.lo	0x2c14 <_mech_compact_closed_v2+0x2c14>
    2b24: d2800005     	mov	x5, #0
    2b28: cb050306     	sub	x6, x24, x5
    2b2c: f10008df     	cmp	x6, #2
    2b30: 54000642     	b.hs	0x2bf8 <_mech_compact_closed_v2+0x2bf8>
    2b34: eb1800bf     	cmp	x5, x24
    2b38: 540000a2     	b.hs	0x2b4c <_mech_compact_closed_v2+0x2b4c>
    2b3c: fc6579c0     	ldr	d0, [x14, x5, lsl #3]
    2b40: fc657861     	ldr	d1, [x3, x5, lsl #3]
    2b44: 1e612800     	fadd	d0, d0, d1
    2b48: fc257860     	str	d0, [x3, x5, lsl #3]
    2b4c: d2800005     	mov	x5, #0
    2b50: cb0502e6     	sub	x6, x23, x5
    2b54: f10008df     	cmp	x6, #2
    2b58: 54000422     	b.hs	0x2bdc <_mech_compact_closed_v2+0x2bdc>
    2b5c: eb1700bf     	cmp	x5, x23
    2b60: 540000a2     	b.hs	0x2b74 <_mech_compact_closed_v2+0x2b74>
    2b64: fc657880     	ldr	d0, [x4, x5, lsl #3]
    2b68: fc657821     	ldr	d1, [x1, x5, lsl #3]
    2b6c: 1e612800     	fadd	d0, d0, d1
    2b70: fc257820     	str	d0, [x1, x5, lsl #3]
    2b74: f9000043     	str	x3, [x2]
    2b78: f9000458     	str	x24, [x2, #8]
    2b7c: f9000858     	str	x24, [x2, #16]
    2b80: f9000c58     	str	x24, [x2, #24]
    2b84: d2800023     	mov	x3, #1
    2b88: f9001043     	str	x3, [x2, #32]
    2b8c: f9001440     	str	x0, [x2, #40]
    2b90: f9001841     	str	x1, [x2, #48]
    2b94: f9001c57     	str	x23, [x2, #56]
    2b98: f9002057     	str	x23, [x2, #64]
    2b9c: f9002457     	str	x23, [x2, #72]
    2ba0: f9002843     	str	x3, [x2, #80]
    2ba4: 9100c005     	add	x5, x0, #48
    2ba8: f9002c45     	str	x5, [x2, #88]
    2bac: d2800001     	mov	x1, #0
    2bb0: aa0103e0     	mov	x0, x1
    2bb4: 910703ff     	add	sp, sp, #448
    2bb8: 6cc127e8     	ldp	d8, d9, [sp], #16
    2bbc: 6cc137ec     	ldp	d12, d13, [sp], #16
    2bc0: a8c153f3     	ldp	x19, x20, [sp], #16
    2bc4: a8c15bf5     	ldp	x21, x22, [sp], #16
    2bc8: a8c163f7     	ldp	x23, x24, [sp], #16
    2bcc: a8c16bf9     	ldp	x25, x26, [sp], #16
    2bd0: a8c173fb     	ldp	x27, x28, [sp], #16
    2bd4: a8c17bfd     	ldp	x29, x30, [sp], #16
    2bd8: d65f0fff     	retab
    2bdc: d37df0a7     	lsl	x7, x5, #3
    2be0: 3ce76887     	ldr	q7, [x4, x7]
    2be4: 3ce76830     	ldr	q16, [x1, x7]
    2be8: 4e70d4e7     	fadd.2d	v7, v7, v16
    2bec: 3ca76827     	str	q7, [x1, x7]
    2bf0: 910008a5     	add	x5, x5, #2
    2bf4: 17ffffd7     	b	0x2b50 <_mech_compact_closed_v2+0x2b50>
    2bf8: d37df0a9     	lsl	x9, x5, #3
    2bfc: 3ce969d0     	ldr	q16, [x14, x9]
    2c00: 3ce96871     	ldr	q17, [x3, x9]
    2c04: 4e71d610     	fadd.2d	v16, v16, v17
    2c08: 3ca96870     	str	q16, [x3, x9]
    2c0c: 910008a5     	add	x5, x5, #2
    2c10: 17ffffc6     	b	0x2b28 <_mech_compact_closed_v2+0x2b28>
    2c14: 91000508     	add	x8, x8, #1
    2c18: d2800a0c     	mov	x12, #80
    2c1c: 9b0c7d0b     	mul	x11, x8, x12
    2c20: 3ceb6b90     	ldr	q16, [x28, x11]
    2c24: 9100438a     	add	x10, x28, #16
    2c28: 3ceb6951     	ldr	q17, [x10, x11]
    2c2c: 9100838a     	add	x10, x28, #32
    2c30: 3ceb6952     	ldr	q18, [x10, x11]
    2c34: 9100c38a     	add	x10, x28, #48
    2c38: 3ceb6954     	ldr	q20, [x10, x11]
    2c3c: 9101038a     	add	x10, x28, #64
    2c40: 3ceb6956     	ldr	q22, [x10, x11]
    2c44: 9b0c650a     	madd	x10, x8, x12, x25
    2c48: aa0303ec     	mov	x12, x3
    2c4c: aa1303ed     	mov	x13, x19
    2c50: aa0603ef     	mov	x15, x6
    2c54: 4ebc1f93     	mov.16b	v19, v28
    2c58: 4ebc1f95     	mov.16b	v21, v28
    2c5c: 4ebc1f97     	mov.16b	v23, v28
    2c60: 4ebc1f98     	mov.16b	v24, v28
    2c64: 4ebc1f99     	mov.16b	v25, v28
    2c68: 3dc001ba     	ldr	q26, [x13]
    2c6c: 3dc00186     	ldr	q6, [x12]
    2c70: 3dc00144     	ldr	q4, [x10]
    2c74: 8b170d49     	add	x9, x10, x23, lsl #3
    2c78: 3ce76945     	ldr	q5, [x10, x7]
    2c7c: 3dc00542     	ldr	q2, [x10, #16]
    2c80: 91004154     	add	x20, x10, #16
    2c84: 3ce76a83     	ldr	q3, [x20, x7]
    2c88: 3dc00940     	ldr	q0, [x10, #32]
    2c8c: 91008154     	add	x20, x10, #32
    2c90: 3ce76a81     	ldr	q1, [x20, x7]
    2c94: 3dc00d5e     	ldr	q30, [x10, #48]
    2c98: 9100c154     	add	x20, x10, #48
    2c9c: 3ce76a9f     	ldr	q31, [x20, x7]
    2ca0: 3dc0115b     	ldr	q27, [x10, #64]
    2ca4: 9101014a     	add	x10, x10, #64
    2ca8: 3ce7695d     	ldr	q29, [x10, x7]
    2cac: 6e70dc87     	fmul.2d	v7, v4, v16
    2cb0: 6e70dcac     	fmul.2d	v12, v5, v16
    2cb4: 4ecc18ed     	uzp1.2d	v13, v7, v12
    2cb8: 4e6dd4c6     	fadd.2d	v6, v6, v13
    2cbc: 4ecc58e7     	uzp2.2d	v7, v7, v12
    2cc0: 4e67d4c6     	fadd.2d	v6, v6, v7
    2cc4: 6e71dc47     	fmul.2d	v7, v2, v17
    2cc8: 6e71dc6c     	fmul.2d	v12, v3, v17
    2ccc: 4ecc18ed     	uzp1.2d	v13, v7, v12
    2cd0: 4e6dd4c6     	fadd.2d	v6, v6, v13
    2cd4: 4ecc58e7     	uzp2.2d	v7, v7, v12
    2cd8: 4e67d4c6     	fadd.2d	v6, v6, v7
    2cdc: 6e72dc07     	fmul.2d	v7, v0, v18
    2ce0: 6e72dc2c     	fmul.2d	v12, v1, v18
    2ce4: 4ecc18ed     	uzp1.2d	v13, v7, v12
    2ce8: 4e6dd4c6     	fadd.2d	v6, v6, v13
    2cec: 4ecc58e7     	uzp2.2d	v7, v7, v12
    2cf0: 4e67d4c6     	fadd.2d	v6, v6, v7
    2cf4: 6e74dfc7     	fmul.2d	v7, v30, v20
    2cf8: 6e74dfec     	fmul.2d	v12, v31, v20
    2cfc: 4ecc18ed     	uzp1.2d	v13, v7, v12
    2d00: 4e6dd4c6     	fadd.2d	v6, v6, v13
    2d04: 4ecc58e7     	uzp2.2d	v7, v7, v12
    2d08: 4e67d4c6     	fadd.2d	v6, v6, v7
    2d0c: 6e76df67     	fmul.2d	v7, v27, v22
    2d10: 6e76dfac     	fmul.2d	v12, v29, v22
    2d14: 4ecc18ed     	uzp1.2d	v13, v7, v12
    2d18: 4e6dd4c6     	fadd.2d	v6, v6, v13
    2d1c: 4ecc58e7     	uzp2.2d	v7, v7, v12
    2d20: 4e67d4c6     	fadd.2d	v6, v6, v7
    2d24: 3d800186     	str	q6, [x12]
    2d28: d10005ef     	sub	x15, x15, #1
    2d2c: 8b170d2a     	add	x10, x9, x23, lsl #3
    2d30: 9100418c     	add	x12, x12, #16
    2d34: 910041ad     	add	x13, x13, #16
    2d38: 4fda9084     	fmul.2d	v4, v4, v26[0]
    2d3c: 4e64d739     	fadd.2d	v25, v25, v4
    2d40: 4fda98a4     	fmul.2d	v4, v5, v26[1]
    2d44: 4e64d739     	fadd.2d	v25, v25, v4
    2d48: 4fda9042     	fmul.2d	v2, v2, v26[0]
    2d4c: 4e62d718     	fadd.2d	v24, v24, v2
    2d50: 4fda9862     	fmul.2d	v2, v3, v26[1]
    2d54: 4e62d718     	fadd.2d	v24, v24, v2
    2d58: 4fda9000     	fmul.2d	v0, v0, v26[0]
    2d5c: 4e60d6f7     	fadd.2d	v23, v23, v0
    2d60: 4fda9820     	fmul.2d	v0, v1, v26[1]
    2d64: 4e60d6f7     	fadd.2d	v23, v23, v0
    2d68: 4fda93de     	fmul.2d	v30, v30, v26[0]
    2d6c: 4e7ed6b5     	fadd.2d	v21, v21, v30
    2d70: 4fda9bfe     	fmul.2d	v30, v31, v26[1]
    2d74: 4e7ed6b5     	fadd.2d	v21, v21, v30
    2d78: 4fda937b     	fmul.2d	v27, v27, v26[0]
    2d7c: 4e7bd673     	fadd.2d	v19, v19, v27
    2d80: 4fda9bba     	fmul.2d	v26, v29, v26[1]
    2d84: 4e7ad673     	fadd.2d	v19, v19, v26
    2d88: b5fff70f     	cbnz	x15, 0x2c68 <_mech_compact_closed_v2+0x2c68>
    2d8c: 3cab6839     	str	q25, [x1, x11]
    2d90: 91004029     	add	x9, x1, #16
    2d94: 3cab6938     	str	q24, [x9, x11]
    2d98: 91008029     	add	x9, x1, #32
    2d9c: 3cab6937     	str	q23, [x9, x11]
    2da0: 9100c029     	add	x9, x1, #48
    2da4: 3cab6935     	str	q21, [x9, x11]
    2da8: 91010029     	add	x9, x1, #64
    2dac: 3cab6933     	str	q19, [x9, x11]
    2db0: 17ffff5a     	b	0x2b18 <_mech_compact_closed_v2+0x2b18>
    2db4: f80703e5     	stur	x5, [sp, #112]
    2db8: f80783ec     	stur	x12, [sp, #120]
    2dbc: f90097ed     	str	x13, [sp, #296]
    2dc0: f9009be4     	str	x4, [sp, #304]
    2dc4: f9009fef     	str	x15, [sp, #312]
    2dc8: f900a3ee     	str	x14, [sp, #320]
    2dcc: f900b7e7     	str	x7, [sp, #360]
    2dd0: f900bbe6     	str	x6, [sp, #368]
    2dd4: f900bff4     	str	x20, [sp, #376]
    2dd8: f900c7e2     	str	x2, [sp, #392]
    2ddc: f900cbe3     	str	x3, [sp, #400]
    2de0: f900d3eb     	str	x11, [sp, #416]
    2de4: f900d7ea     	str	x10, [sp, #424]
    2de8: f900dbe8     	str	x8, [sp, #432]
    2dec: f900dfe9     	str	x9, [sp, #440]
    2df0: 17fff59e     	b	0x468 <_mech_compact_closed_v2+0x468>
    2df4: f80703e5     	stur	x5, [sp, #112]
    2df8: f90097ed     	str	x13, [sp, #296]
    2dfc: f9009be4     	str	x4, [sp, #304]
    2e00: f9009fef     	str	x15, [sp, #312]
    2e04: f900a3ee     	str	x14, [sp, #320]
    2e08: f900b7e7     	str	x7, [sp, #360]
    2e0c: f900bbe6     	str	x6, [sp, #368]
    2e10: f900bff4     	str	x20, [sp, #376]
    2e14: f900c7e2     	str	x2, [sp, #392]
    2e18: f900cbe3     	str	x3, [sp, #400]
    2e1c: f900d3eb     	str	x11, [sp, #416]
    2e20: f900d7ea     	str	x10, [sp, #424]
    2e24: f900dbe8     	str	x8, [sp, #432]
    2e28: f900dfe9     	str	x9, [sp, #440]
    2e2c: 17fff58f     	b	0x468 <_mech_compact_closed_v2+0x468>
    2e30: f80703e5     	stur	x5, [sp, #112]
    2e34: f90097ed     	str	x13, [sp, #296]
    2e38: f9009be4     	str	x4, [sp, #304]
    2e3c: f9009fef     	str	x15, [sp, #312]
    2e40: f900a3ee     	str	x14, [sp, #320]
    2e44: f900b7e7     	str	x7, [sp, #360]
    2e48: f900bbe6     	str	x6, [sp, #368]
    2e4c: f900bff4     	str	x20, [sp, #376]
    2e50: f900c7e2     	str	x2, [sp, #392]
    2e54: f900cbe3     	str	x3, [sp, #400]
    2e58: f900d3eb     	str	x11, [sp, #416]
    2e5c: f900d7ea     	str	x10, [sp, #424]
    2e60: f900dbe8     	str	x8, [sp, #432]
    2e64: 17fff581     	b	0x468 <_mech_compact_closed_v2+0x468>
    2e68: f80703e5     	stur	x5, [sp, #112]
    2e6c: f90097ed     	str	x13, [sp, #296]
    2e70: f9009be4     	str	x4, [sp, #304]
    2e74: f9009fef     	str	x15, [sp, #312]
    2e78: f900a3ee     	str	x14, [sp, #320]
    2e7c: f900b7e7     	str	x7, [sp, #360]
    2e80: f900bbe6     	str	x6, [sp, #368]
    2e84: f900bff4     	str	x20, [sp, #376]
    2e88: f900c7e2     	str	x2, [sp, #392]
    2e8c: f900cbe3     	str	x3, [sp, #400]
    2e90: f900d3eb     	str	x11, [sp, #416]
    2e94: f900d7ea     	str	x10, [sp, #424]
    2e98: 17fff574     	b	0x468 <_mech_compact_closed_v2+0x468>
    2e9c: f90097ed     	str	x13, [sp, #296]
    2ea0: f9009be4     	str	x4, [sp, #304]
    2ea4: f9009fef     	str	x15, [sp, #312]
    2ea8: f900a3ee     	str	x14, [sp, #320]
    2eac: f900b7e7     	str	x7, [sp, #360]
    2eb0: f900bbe6     	str	x6, [sp, #368]
    2eb4: f900bff4     	str	x20, [sp, #376]
    2eb8: f900c7e2     	str	x2, [sp, #392]
    2ebc: f900cbe3     	str	x3, [sp, #400]
    2ec0: f900d3eb     	str	x11, [sp, #416]
    2ec4: f900d7ea     	str	x10, [sp, #424]
    2ec8: 17fff568     	b	0x468 <_mech_compact_closed_v2+0x468>
    2ecc: f90097ed     	str	x13, [sp, #296]
    2ed0: f9009be4     	str	x4, [sp, #304]
    2ed4: f9009fef     	str	x15, [sp, #312]
    2ed8: f900a3ee     	str	x14, [sp, #320]
    2edc: f900b7e7     	str	x7, [sp, #360]
    2ee0: f900bbe6     	str	x6, [sp, #368]
    2ee4: f900bff4     	str	x20, [sp, #376]
    2ee8: f900c7e2     	str	x2, [sp, #392]
    2eec: f900cbe3     	str	x3, [sp, #400]
    2ef0: f900d3eb     	str	x11, [sp, #416]
    2ef4: f900d7ea     	str	x10, [sp, #424]
    2ef8: 17fff55c     	b	0x468 <_mech_compact_closed_v2+0x468>
    2efc: f90097ed     	str	x13, [sp, #296]
    2f00: f9009be4     	str	x4, [sp, #304]
    2f04: f9009fef     	str	x15, [sp, #312]
    2f08: f900a3ee     	str	x14, [sp, #320]
    2f0c: f900b7e7     	str	x7, [sp, #360]
    2f10: f900bbe6     	str	x6, [sp, #368]
    2f14: f900c7e2     	str	x2, [sp, #392]
    2f18: f900cbe3     	str	x3, [sp, #400]
    2f1c: f900d3eb     	str	x11, [sp, #416]
    2f20: f900d7ea     	str	x10, [sp, #424]
    2f24: 17fff551     	b	0x468 <_mech_compact_closed_v2+0x468>
    2f28: f90097ed     	str	x13, [sp, #296]
    2f2c: f9009be4     	str	x4, [sp, #304]
    2f30: f9009fef     	str	x15, [sp, #312]
    2f34: f900a3ee     	str	x14, [sp, #320]
    2f38: f900b7e7     	str	x7, [sp, #360]
    2f3c: f900bbe6     	str	x6, [sp, #368]
    2f40: f900c7e2     	str	x2, [sp, #392]
    2f44: f900cbe3     	str	x3, [sp, #400]
    2f48: f900d3eb     	str	x11, [sp, #416]
    2f4c: f900d7ea     	str	x10, [sp, #424]
    2f50: 17fff546     	b	0x468 <_mech_compact_closed_v2+0x468>
    2f54: f90097ed     	str	x13, [sp, #296]
    2f58: f9009be4     	str	x4, [sp, #304]
    2f5c: f900a3ee     	str	x14, [sp, #320]
    2f60: f900b7e7     	str	x7, [sp, #360]
    2f64: f900bbe6     	str	x6, [sp, #368]
    2f68: f900c7e2     	str	x2, [sp, #392]
    2f6c: f900cbe3     	str	x3, [sp, #400]
    2f70: f900d3eb     	str	x11, [sp, #416]
    2f74: f900d7ea     	str	x10, [sp, #424]
    2f78: 17fff53c     	b	0x468 <_mech_compact_closed_v2+0x468>
    2f7c: f90097ed     	str	x13, [sp, #296]
    2f80: f9009be4     	str	x4, [sp, #304]
    2f84: f900b7e7     	str	x7, [sp, #360]
    2f88: f900bbe6     	str	x6, [sp, #368]
    2f8c: f900c7e2     	str	x2, [sp, #392]
    2f90: f900cbe3     	str	x3, [sp, #400]
    2f94: f900d3eb     	str	x11, [sp, #416]
    2f98: f900d7ea     	str	x10, [sp, #424]
    2f9c: 17fff533     	b	0x468 <_mech_compact_closed_v2+0x468>
    2fa0: f9009be4     	str	x4, [sp, #304]
    2fa4: f900b7e7     	str	x7, [sp, #360]
    2fa8: f900bbe6     	str	x6, [sp, #368]
    2fac: f900c7e2     	str	x2, [sp, #392]
    2fb0: f900cbe3     	str	x3, [sp, #400]
    2fb4: f900d3eb     	str	x11, [sp, #416]
    2fb8: f900d7ea     	str	x10, [sp, #424]
    2fbc: 17fff52b     	b	0x468 <_mech_compact_closed_v2+0x468>
    2fc0: f9009be4     	str	x4, [sp, #304]
    2fc4: f900b7e7     	str	x7, [sp, #360]
    2fc8: f900bbe6     	str	x6, [sp, #368]
    2fcc: f900c7e2     	str	x2, [sp, #392]
    2fd0: f900cbe3     	str	x3, [sp, #400]
    2fd4: f900d3eb     	str	x11, [sp, #416]
    2fd8: f900d7ea     	str	x10, [sp, #424]
    2fdc: 17fff523     	b	0x468 <_mech_compact_closed_v2+0x468>
    2fe0: f9009be4     	str	x4, [sp, #304]
    2fe4: f900b7e7     	str	x7, [sp, #360]
    2fe8: f900bbe6     	str	x6, [sp, #368]
    2fec: f900c7e2     	str	x2, [sp, #392]
    2ff0: f900cbe3     	str	x3, [sp, #400]
    2ff4: f900d3eb     	str	x11, [sp, #416]
    2ff8: f900d7ea     	str	x10, [sp, #424]
    2ffc: 17fff51b     	b	0x468 <_mech_compact_closed_v2+0x468>
    3000: f9009be4     	str	x4, [sp, #304]
    3004: f900b7e7     	str	x7, [sp, #360]
    3008: f900bbe6     	str	x6, [sp, #368]
    300c: f900c7e2     	str	x2, [sp, #392]
    3010: f900cbe3     	str	x3, [sp, #400]
    3014: 17fff515     	b	0x468 <_mech_compact_closed_v2+0x468>
    3018: f9009be4     	str	x4, [sp, #304]
    301c: f900b7e7     	str	x7, [sp, #360]
    3020: f900bbe6     	str	x6, [sp, #368]
    3024: f900c7e2     	str	x2, [sp, #392]
    3028: f900cbe3     	str	x3, [sp, #400]
    302c: 17fff50f     	b	0x468 <_mech_compact_closed_v2+0x468>
    3030: f9009be4     	str	x4, [sp, #304]
    3034: f900b7e7     	str	x7, [sp, #360]
    3038: f900bbe6     	str	x6, [sp, #368]
    303c: f900c7e2     	str	x2, [sp, #392]
    3040: f900cbe3     	str	x3, [sp, #400]
    3044: 17fff509     	b	0x468 <_mech_compact_closed_v2+0x468>
    3048: f9009be4     	str	x4, [sp, #304]
    304c: f900b7e7     	str	x7, [sp, #360]
    3050: f900bbe6     	str	x6, [sp, #368]
    3054: f900c7e2     	str	x2, [sp, #392]
    3058: f900cbe3     	str	x3, [sp, #400]
    305c: 17fff503     	b	0x468 <_mech_compact_closed_v2+0x468>
    3060: f9009be4     	str	x4, [sp, #304]
    3064: f900c7e2     	str	x2, [sp, #392]
    3068: f900cbe3     	str	x3, [sp, #400]
    306c: 17fff4ff     	b	0x468 <_mech_compact_closed_v2+0x468>
    3070: f9009be4     	str	x4, [sp, #304]
    3074: f900c7e2     	str	x2, [sp, #392]
    3078: f900cbe3     	str	x3, [sp, #400]
    307c: 17fff4fb     	b	0x468 <_mech_compact_closed_v2+0x468>
    3080: f9009be4     	str	x4, [sp, #304]
    3084: f900c7e2     	str	x2, [sp, #392]
    3088: f900cbe3     	str	x3, [sp, #400]
    308c: 17fff4f7     	b	0x468 <_mech_compact_closed_v2+0x468>
    3090: f9009be4     	str	x4, [sp, #304]
    3094: f900c7e2     	str	x2, [sp, #392]
    3098: f900cbe3     	str	x3, [sp, #400]
    309c: 17fff4f3     	b	0x468 <_mech_compact_closed_v2+0x468>
    30a0: f9009be4     	str	x4, [sp, #304]
    30a4: f900c7e2     	str	x2, [sp, #392]
    30a8: f900cbe3     	str	x3, [sp, #400]
    30ac: 17fff4ef     	b	0x468 <_mech_compact_closed_v2+0x468>
    30b0: f9009be4     	str	x4, [sp, #304]
    30b4: f900c7e2     	str	x2, [sp, #392]
    30b8: f900cbe3     	str	x3, [sp, #400]
    30bc: 17fff4eb     	b	0x468 <_mech_compact_closed_v2+0x468>
    30c0: f9009be4     	str	x4, [sp, #304]
    30c4: f900c7e2     	str	x2, [sp, #392]
    30c8: 17fff4e8     	b	0x468 <_mech_compact_closed_v2+0x468>
    30cc: f9009be4     	str	x4, [sp, #304]
    30d0: 17fff4e6     	b	0x468 <_mech_compact_closed_v2+0x468>
    30d4: f9009be4     	str	x4, [sp, #304]
    30d8: 17fff4e4     	b	0x468 <_mech_compact_closed_v2+0x468>
    30dc: f94087e1     	ldr	x1, [sp, #264]
    30e0: 1400004a     	b	0x3208 <_mech_compact_closed_v2+0x3208>
    30e4: f94087e1     	ldr	x1, [sp, #264]
    30e8: 14000048     	b	0x3208 <_mech_compact_closed_v2+0x3208>
    30ec: f94087e1     	ldr	x1, [sp, #264]
    30f0: 14000046     	b	0x3208 <_mech_compact_closed_v2+0x3208>
    30f4: f94087e1     	ldr	x1, [sp, #264]
    30f8: 14000044     	b	0x3208 <_mech_compact_closed_v2+0x3208>
    30fc: f94087e1     	ldr	x1, [sp, #264]
    3100: 14000042     	b	0x3208 <_mech_compact_closed_v2+0x3208>
    3104: f94087e1     	ldr	x1, [sp, #264]
    3108: 14000040     	b	0x3208 <_mech_compact_closed_v2+0x3208>
    310c: f94087e1     	ldr	x1, [sp, #264]
    3110: 1400003e     	b	0x3208 <_mech_compact_closed_v2+0x3208>
    3114: f94087e1     	ldr	x1, [sp, #264]
    3118: 1400003c     	b	0x3208 <_mech_compact_closed_v2+0x3208>
    311c: f94087e1     	ldr	x1, [sp, #264]
    3120: 1400003a     	b	0x3208 <_mech_compact_closed_v2+0x3208>
    3124: f94087e1     	ldr	x1, [sp, #264]
    3128: 14000038     	b	0x3208 <_mech_compact_closed_v2+0x3208>
    312c: f94087e1     	ldr	x1, [sp, #264]
    3130: 14000036     	b	0x3208 <_mech_compact_closed_v2+0x3208>
    3134: f94087e1     	ldr	x1, [sp, #264]
    3138: 14000034     	b	0x3208 <_mech_compact_closed_v2+0x3208>
    313c: f94087e1     	ldr	x1, [sp, #264]
    3140: 14000032     	b	0x3208 <_mech_compact_closed_v2+0x3208>
    3144: f94087e1     	ldr	x1, [sp, #264]
    3148: 14000030     	b	0x3208 <_mech_compact_closed_v2+0x3208>
    314c: d2800081     	mov	x1, #4
    3150: 910703ff     	add	sp, sp, #448
    3154: 6cc127e8     	ldp	d8, d9, [sp], #16
    3158: 6cc137ec     	ldp	d12, d13, [sp], #16
    315c: a8c153f3     	ldp	x19, x20, [sp], #16
    3160: a8c15bf5     	ldp	x21, x22, [sp], #16
    3164: a8c163f7     	ldp	x23, x24, [sp], #16
    3168: a8c16bf9     	ldp	x25, x26, [sp], #16
    316c: a8c173fb     	ldp	x27, x28, [sp], #16
    3170: a8c17bfd     	ldp	x29, x30, [sp], #16
    3174: d65f0fff     	retab
    3178: 14000019     	b	0x31dc <_mech_compact_closed_v2+0x31dc>
    317c: f84e83e1     	ldur	x1, [sp, #232]
    3180: 14000002     	b	0x3188 <_mech_compact_closed_v2+0x3188>
    3184: f84e83e1     	ldur	x1, [sp, #232]
    3188: 910703ff     	add	sp, sp, #448
    318c: 6cc127e8     	ldp	d8, d9, [sp], #16
    3190: 6cc137ec     	ldp	d12, d13, [sp], #16
    3194: a8c153f3     	ldp	x19, x20, [sp], #16
    3198: a8c15bf5     	ldp	x21, x22, [sp], #16
    319c: a8c163f7     	ldp	x23, x24, [sp], #16
    31a0: a8c16bf9     	ldp	x25, x26, [sp], #16
    31a4: a8c173fb     	ldp	x27, x28, [sp], #16
    31a8: a8c17bfd     	ldp	x29, x30, [sp], #16
    31ac: d65f0fff     	retab
    31b0: d28000c1     	mov	x1, #6
    31b4: 910703ff     	add	sp, sp, #448
    31b8: 6cc127e8     	ldp	d8, d9, [sp], #16
    31bc: 6cc137ec     	ldp	d12, d13, [sp], #16
    31c0: a8c153f3     	ldp	x19, x20, [sp], #16
    31c4: a8c15bf5     	ldp	x21, x22, [sp], #16
    31c8: a8c163f7     	ldp	x23, x24, [sp], #16
    31cc: a8c16bf9     	ldp	x25, x26, [sp], #16
    31d0: a8c173fb     	ldp	x27, x28, [sp], #16
    31d4: a8c17bfd     	ldp	x29, x30, [sp], #16
    31d8: d65f0fff     	retab
    31dc: d28000a1     	mov	x1, #5
    31e0: 910703ff     	add	sp, sp, #448
    31e4: 6cc127e8     	ldp	d8, d9, [sp], #16
    31e8: 6cc137ec     	ldp	d12, d13, [sp], #16
    31ec: a8c153f3     	ldp	x19, x20, [sp], #16
    31f0: a8c15bf5     	ldp	x21, x22, [sp], #16
    31f4: a8c163f7     	ldp	x23, x24, [sp], #16
    31f8: a8c16bf9     	ldp	x25, x26, [sp], #16
    31fc: a8c173fb     	ldp	x27, x28, [sp], #16
    3200: a8c17bfd     	ldp	x29, x30, [sp], #16
    3204: d65f0fff     	retab
    3208: f94087e1     	ldr	x1, [sp, #264]
    320c: 910703ff     	add	sp, sp, #448
    3210: 6cc127e8     	ldp	d8, d9, [sp], #16
    3214: 6cc137ec     	ldp	d12, d13, [sp], #16
    3218: a8c153f3     	ldp	x19, x20, [sp], #16
    321c: a8c15bf5     	ldp	x21, x22, [sp], #16
    3220: a8c163f7     	ldp	x23, x24, [sp], #16
    3224: a8c16bf9     	ldp	x25, x26, [sp], #16
    3228: a8c173fb     	ldp	x27, x28, [sp], #16
    322c: a8c17bfd     	ldp	x29, x30, [sp], #16
    3230: d65f0fff     	retab
    3234: d2800041     	mov	x1, #2
    3238: 910703ff     	add	sp, sp, #448
    323c: 6cc127e8     	ldp	d8, d9, [sp], #16
    3240: 6cc137ec     	ldp	d12, d13, [sp], #16
    3244: a8c153f3     	ldp	x19, x20, [sp], #16
    3248: a8c15bf5     	ldp	x21, x22, [sp], #16
    324c: a8c163f7     	ldp	x23, x24, [sp], #16
    3250: a8c16bf9     	ldp	x25, x26, [sp], #16
    3254: a8c173fb     	ldp	x27, x28, [sp], #16
    3258: a8c17bfd     	ldp	x29, x30, [sp], #16
    325c: d65f0fff     	retab
    3260: 0000c11f     	udf	#49439
    3264: 0000c11f     	udf	#49439
