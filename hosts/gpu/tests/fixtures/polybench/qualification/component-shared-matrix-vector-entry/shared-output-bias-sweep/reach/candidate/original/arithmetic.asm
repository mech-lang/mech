
/private/tmp/mech-polybench-optimization/shared-output-bias-sweep/qualified/entry/mvt/original/entry.o:	file format mach-o arm64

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
      30: f9400036     	ldr	x22, [x1]
      34: f9400428     	ldr	x8, [x1, #8]
      38: f9400827     	ldr	x7, [x1, #16]
      3c: f9400c35     	ldr	x21, [x1, #24]
      40: f9401034     	ldr	x20, [x1, #32]
      44: f9401438     	ldr	x24, [x1, #40]
      48: f9401829     	ldr	x9, [x1, #48]
      4c: f9401c2f     	ldr	x15, [x1, #56]
      50: f940202e     	ldr	x14, [x1, #64]
      54: f9402422     	ldr	x2, [x1, #72]
      58: f9402823     	ldr	x3, [x1, #80]
      5c: f9402c20     	ldr	x0, [x1, #88]
      60: f940303c     	ldr	x28, [x1, #96]
      64: f940343b     	ldr	x27, [x1, #104]
      68: f940383a     	ldr	x26, [x1, #112]
      6c: f9403c26     	ldr	x6, [x1, #120]
      70: f9404033     	ldr	x19, [x1, #128]
      74: f9404425     	ldr	x5, [x1, #136]
      78: f9404824     	ldr	x4, [x1, #144]
      7c: f9404c2a     	ldr	x10, [x1, #152]
      80: f900b7ea     	str	x10, [sp, #360]
      84: f940502a     	ldr	x10, [x1, #160]
      88: f900b3ea     	str	x10, [sp, #352]
      8c: f940542a     	ldr	x10, [x1, #168]
      90: f900afea     	str	x10, [sp, #344]
      94: f940582a     	ldr	x10, [x1, #176]
      98: f900abea     	str	x10, [sp, #336]
      9c: f9405c2a     	ldr	x10, [x1, #184]
      a0: f900a7ea     	str	x10, [sp, #328]
      a4: f9406037     	ldr	x23, [x1, #192]
      a8: f940642b     	ldr	x11, [x1, #200]
      ac: f940682a     	ldr	x10, [x1, #208]
      b0: f9009fea     	str	x10, [sp, #312]
      b4: f9406c2d     	ldr	x13, [x1, #216]
      b8: f9407039     	ldr	x25, [x1, #224]
      bc: f940742c     	ldr	x12, [x1, #232]
      c0: 9b147ea1     	mul	x1, x21, x20
      c4: 9bd47eaa     	umulh	x10, x21, x20
      c8: f100015f     	cmp	x10, #0
      cc: 9a9f07ea     	cset	x10, ne
      d0: 53001d4a     	uxtb	w10, w10
      d4: 7100015f     	cmp	w10, #0
      d8: 54015fe1     	b.ne	0x2cd4 <_mech_compact_closed_v2+0x2cd4>
      dc: 92fe000a     	mov	x10, #1152921504606846975
      e0: eb08003f     	cmp	x1, x8
      e4: fa470102     	ccmp	x8, x7, #2, eq
      e8: f80803e7     	stur	x7, [sp, #128]
      ec: fa4a9102     	ccmp	x8, x10, #2, ls
      f0: 54016148     	b.hi	0x2d18 <_mech_compact_closed_v2+0x2d18>
      f4: d37df101     	lsl	x1, x8, #3
      f8: ab0102c1     	adds	x1, x22, x1
      fc: 9a9f37e1     	cset	x1, hs
     100: f100011f     	cmp	x8, #0
     104: f900dfe8     	str	x8, [sp, #440]
     108: 9a9f17e7     	cset	x7, eq
     10c: f10002df     	cmp	x22, #0
     110: 9a9f07e8     	cset	x8, ne
     114: 2a0800e7     	orr	w7, w7, w8
     118: 92400ac8     	and	x8, x22, #0x7
     11c: f100011f     	cmp	x8, #0
     120: 9a9f17e8     	cset	x8, eq
     124: 0a0800e7     	and	w7, w7, w8
     128: 53001c21     	uxtb	w1, w1
     12c: 7100003f     	cmp	w1, #0
     130: 9a9f17e1     	cset	x1, eq
     134: 0a0100e1     	and	w1, w7, w1
     138: 53001c21     	uxtb	w1, w1
     13c: b40160e1     	cbz	x1, 0x2d58 <_mech_compact_closed_v2+0x2d58>
     140: f100031f     	cmp	x24, #0
     144: f900dbf8     	str	x24, [sp, #432]
     148: 54000200     	b.eq	0x188 <_mech_compact_closed_v2+0x188>
     14c: f940dbe1     	ldr	x1, [sp, #432]
     150: f80703e6     	stur	x6, [sp, #112]
     154: f80783fa     	stur	x26, [sp, #120]
     158: f90097ec     	str	x12, [sp, #296]
     15c: f9009bed     	str	x13, [sp, #304]
     160: f900a3eb     	str	x11, [sp, #320]
     164: f900bbe4     	str	x4, [sp, #368]
     168: f900bfe5     	str	x5, [sp, #376]
     16c: f900c3e0     	str	x0, [sp, #384]
     170: f900c7e3     	str	x3, [sp, #392]
     174: f900cbe2     	str	x2, [sp, #400]
     178: f900cfee     	str	x14, [sp, #408]
     17c: f900d3ef     	str	x15, [sp, #416]
     180: f900d7e9     	str	x9, [sp, #424]
     184: 14000079     	b	0x368 <_mech_compact_closed_v2+0x368>
     188: f10002bf     	cmp	x21, #0
     18c: 54016040     	b.eq	0x2d94 <_mech_compact_closed_v2+0x2d94>
     190: f100029f     	cmp	x20, #0
     194: 540161c0     	b.eq	0x2dcc <_mech_compact_closed_v2+0x2dcc>
     198: d2800027     	mov	x7, #1
     19c: d2800001     	mov	x1, #0
     1a0: eb14037f     	cmp	x27, x20
     1a4: fa5400c0     	ccmp	x6, x20, #0, eq
     1a8: f80703e6     	stur	x6, [sp, #112]
     1ac: fa470260     	ccmp	x19, x7, #0, eq
     1b0: fa540340     	ccmp	x26, x20, #0, eq
     1b4: f80783fa     	stur	x26, [sp, #120]
     1b8: fa4120a0     	ccmp	x5, x1, #0, hs
     1bc: f900bfe5     	str	x5, [sp, #376]
     1c0: 54016221     	b.ne	0x2e04 <_mech_compact_closed_v2+0x2e04>
     1c4: d37df29a     	lsl	x26, x20, #3
     1c8: ab1a0381     	adds	x1, x28, x26
     1cc: 9a9f37e6     	cset	x6, hs
     1d0: 92400b81     	and	x1, x28, #0x7
     1d4: d2800005     	mov	x5, #0
     1d8: 52800007     	mov	w7, #0
     1dc: 53001cc6     	uxtb	w6, w6
     1e0: 53001ce7     	uxtb	w7, w7
     1e4: f100003f     	cmp	x1, #0
     1e8: fa450384     	ccmp	x28, x5, #4, eq
     1ec: 7a4710c0     	ccmp	w6, w7, #0, ne
     1f0: 54016201     	b.ne	0x2e30 <_mech_compact_closed_v2+0x2e30>
     1f4: d2800025     	mov	x5, #1
     1f8: d2800001     	mov	x1, #0
     1fc: eb1501ff     	cmp	x15, x21
     200: f900d3ef     	str	x15, [sp, #416]
     204: fa550040     	ccmp	x2, x21, #0, eq
     208: f900cbe2     	str	x2, [sp, #400]
     20c: fa450060     	ccmp	x3, x5, #0, eq
     210: f900c7e3     	str	x3, [sp, #392]
     214: fa5501c0     	ccmp	x14, x21, #0, eq
     218: f900cfee     	str	x14, [sp, #408]
     21c: fa412000     	ccmp	x0, x1, #0, hs
     220: f900c3e0     	str	x0, [sp, #384]
     224: 540161c1     	b.ne	0x2e5c <_mech_compact_closed_v2+0x2e5c>
     228: d37df2a0     	lsl	x0, x21, #3
     22c: ab000121     	adds	x1, x9, x0
     230: 9a9f37e3     	cset	x3, hs
     234: 92400921     	and	x1, x9, #0x7
     238: d2800002     	mov	x2, #0
     23c: 52800005     	mov	w5, #0
     240: 53001c63     	uxtb	w3, w3
     244: 53001ca5     	uxtb	w5, w5
     248: f100003f     	cmp	x1, #0
     24c: fa420124     	ccmp	x9, x2, #4, eq
     250: f900d7e9     	str	x9, [sp, #424]
     254: 7a451060     	ccmp	w3, w5, #0, ne
     258: 540160e1     	b.ne	0x2e74 <_mech_compact_closed_v2+0x2e74>
     25c: b2407fe1     	mov	x1, #4294967295
     260: eb0102bf     	cmp	x21, x1
     264: 54016128     	b.hi	0x2e88 <_mech_compact_closed_v2+0x2e88>
     268: d2800022     	mov	x2, #1
     26c: d2800001     	mov	x1, #0
     270: eb15017f     	cmp	x11, x21
     274: f900a3eb     	str	x11, [sp, #320]
     278: fa5501a0     	ccmp	x13, x21, #0, eq
     27c: f9009bed     	str	x13, [sp, #304]
     280: fa420320     	ccmp	x25, x2, #0, eq
     284: f9409feb     	ldr	x11, [sp, #312]
     288: fa550160     	ccmp	x11, x21, #0, eq
     28c: fa412180     	ccmp	x12, x1, #0, hs
     290: f90097ec     	str	x12, [sp, #296]
     294: 54016041     	b.ne	0x2e9c <_mech_compact_closed_v2+0x2e9c>
     298: ab0002e0     	adds	x0, x23, x0
     29c: 9a9f37e2     	cset	x2, hs
     2a0: 92400ae0     	and	x0, x23, #0x7
     2a4: d2800001     	mov	x1, #0
     2a8: 52800003     	mov	w3, #0
     2ac: 53001c42     	uxtb	w2, w2
     2b0: 53001c63     	uxtb	w3, w3
     2b4: f100001f     	cmp	x0, #0
     2b8: fa4102e4     	ccmp	x23, x1, #4, eq
     2bc: 7a431040     	ccmp	w2, w3, #0, ne
     2c0: 54015f21     	b.ne	0x2ea4 <_mech_compact_closed_v2+0x2ea4>
     2c4: d2800026     	mov	x6, #1
     2c8: d2800005     	mov	x5, #0
     2cc: f940b7e1     	ldr	x1, [sp, #360]
     2d0: eb14003f     	cmp	x1, x20
     2d4: f940afe8     	ldr	x8, [sp, #344]
     2d8: fa540100     	ccmp	x8, x20, #0, eq
     2dc: f940abea     	ldr	x10, [sp, #336]
     2e0: fa460140     	ccmp	x10, x6, #0, eq
     2e4: f940b3f8     	ldr	x24, [sp, #352]
     2e8: fa540300     	ccmp	x24, x20, #0, eq
     2ec: f940a7e7     	ldr	x7, [sp, #328]
     2f0: fa4520e0     	ccmp	x7, x5, #0, hs
     2f4: 54015dc1     	b.ne	0x2eac <_mech_compact_closed_v2+0x2eac>
     2f8: ab1a008a     	adds	x10, x4, x26
     2fc: 9a9f37ed     	cset	x13, hs
     300: 9240088b     	and	x11, x4, #0x7
     304: d280000c     	mov	x12, #0
     308: 5280000e     	mov	w14, #0
     30c: 53001daa     	uxtb	w10, w13
     310: 53001dcd     	uxtb	w13, w14
     314: f100017f     	cmp	x11, #0
     318: fa4c0084     	ccmp	x4, x12, #4, eq
     31c: f900bbe4     	str	x4, [sp, #368]
     320: 7a4d1140     	ccmp	w10, w13, #0, ne
     324: 540001a1     	b.ne	0x358 <_mech_compact_closed_v2+0x358>
     328: b2407fe0     	mov	x0, #4294967295
     32c: eb00029f     	cmp	x20, x0
     330: 54000148     	b.hi	0x358 <_mech_compact_closed_v2+0x358>
     334: 90000003     	adrp	x3, 0x0 <_mech_compact_closed_v2+0x334>
     338: f9400063     	ldr	x3, [x3]
     33c: f84603e0     	ldur	x0, [sp, #96]
     340: aa1503e1     	mov	x1, x21
     344: aa1403e2     	mov	x2, x20
     348: d63f0060     	blr	x3
     34c: f100001f     	cmp	x0, #0
     350: 5400e4c1     	b.ne	0x1fe8 <_mech_compact_closed_v2+0x1fe8>
     354: 14000001     	b	0x358 <_mech_compact_closed_v2+0x358>
     358: f940dbe1     	ldr	x1, [sp, #432]
     35c: b5000061     	cbnz	x1, 0x368 <_mech_compact_closed_v2+0x368>
     360: f940c3e1     	ldr	x1, [sp, #384]
     364: 14000006     	b	0x37c <_mech_compact_closed_v2+0x37c>
     368: f9400020     	ldr	x0, [x1]
     36c: 91000400     	add	x0, x0, #1
     370: f9000020     	str	x0, [x1]
     374: f900dbe1     	str	x1, [sp, #432]
     378: f940c3e1     	ldr	x1, [sp, #384]
     37c: b5000081     	cbnz	x1, 0x38c <_mech_compact_closed_v2+0x38c>
     380: f900c3e1     	str	x1, [sp, #384]
     384: f940bfe1     	ldr	x1, [sp, #376]
     388: 14000006     	b	0x3a0 <_mech_compact_closed_v2+0x3a0>
     38c: f9400020     	ldr	x0, [x1]
     390: 91000400     	add	x0, x0, #1
     394: f9000020     	str	x0, [x1]
     398: f900c3e1     	str	x1, [sp, #384]
     39c: f940bfe1     	ldr	x1, [sp, #376]
     3a0: b5000081     	cbnz	x1, 0x3b0 <_mech_compact_closed_v2+0x3b0>
     3a4: f900bfe1     	str	x1, [sp, #376]
     3a8: f940a7e1     	ldr	x1, [sp, #328]
     3ac: 14000006     	b	0x3c4 <_mech_compact_closed_v2+0x3c4>
     3b0: f9400020     	ldr	x0, [x1]
     3b4: 91000400     	add	x0, x0, #1
     3b8: f9000020     	str	x0, [x1]
     3bc: f900bfe1     	str	x1, [sp, #376]
     3c0: f940a7e1     	ldr	x1, [sp, #328]
     3c4: b5000081     	cbnz	x1, 0x3d4 <_mech_compact_closed_v2+0x3d4>
     3c8: f900a7e1     	str	x1, [sp, #328]
     3cc: f94097e1     	ldr	x1, [sp, #296]
     3d0: 14000006     	b	0x3e8 <_mech_compact_closed_v2+0x3e8>
     3d4: f9400020     	ldr	x0, [x1]
     3d8: 91000400     	add	x0, x0, #1
     3dc: f9000020     	str	x0, [x1]
     3e0: f900a7e1     	str	x1, [sp, #328]
     3e4: f94097e1     	ldr	x1, [sp, #296]
     3e8: b5000061     	cbnz	x1, 0x3f4 <_mech_compact_closed_v2+0x3f4>
     3ec: f90097e1     	str	x1, [sp, #296]
     3f0: 14000005     	b	0x404 <_mech_compact_closed_v2+0x404>
     3f4: f9400020     	ldr	x0, [x1]
     3f8: 91000400     	add	x0, x0, #1
     3fc: f9000020     	str	x0, [x1]
     400: f90097e1     	str	x1, [sp, #296]
     404: 9b147ea1     	mul	x1, x21, x20
     408: 9bd47ea0     	umulh	x0, x21, x20
     40c: f100001f     	cmp	x0, #0
     410: 9a9f07e2     	cset	x2, ne
     414: 52928060     	mov	w0, #37891
     418: 72a00020     	movk	w0, #1, lsl #16
     41c: 53001c42     	uxtb	w2, w2
     420: 7100005f     	cmp	w2, #0
     424: 54015ea1     	b.ne	0x2ff8 <_mech_compact_closed_v2+0x2ff8>
     428: f940dfe4     	ldr	x4, [sp, #440]
     42c: eb04003f     	cmp	x1, x4
     430: 9a9f17e0     	cset	x0, eq
     434: f84803e1     	ldur	x1, [sp, #128]
     438: eb01009f     	cmp	x4, x1
     43c: 9a9f87e1     	cset	x1, ls
     440: 0a010000     	and	w0, w0, w1
     444: f90093e1     	str	x1, [sp, #288]
     448: 92fe0001     	mov	x1, #1152921504606846975
     44c: 92fe0002     	mov	x2, #1152921504606846975
     450: eb02009f     	cmp	x4, x2
     454: 9a9f87e3     	cset	x3, ls
     458: 0a030002     	and	w2, w0, w3
     45c: f9008be3     	str	x3, [sp, #272]
     460: 52928060     	mov	w0, #37891
     464: 72a00020     	movk	w0, #1, lsl #16
     468: 53001c42     	uxtb	w2, w2
     46c: b4015c62     	cbz	x2, 0x2ff8 <_mech_compact_closed_v2+0x2ff8>
     470: d2800060     	mov	x0, #3
     474: f90087e0     	str	x0, [sp, #264]
     478: d37df080     	lsl	x0, x4, #3
     47c: ab0002c2     	adds	x2, x22, x0
     480: f90083e0     	str	x0, [sp, #256]
     484: 9a9f37e0     	cset	x0, hs
     488: d2800002     	mov	x2, #0
     48c: f80f83e2     	stur	x2, [sp, #248]
     490: f100009f     	cmp	x4, #0
     494: 9a9f17e2     	cset	x2, eq
     498: f10002df     	cmp	x22, #0
     49c: 9a9f07e3     	cset	x3, ne
     4a0: 2a030042     	orr	w2, w2, w3
     4a4: 92400ac3     	and	x3, x22, #0x7
     4a8: f100007f     	cmp	x3, #0
     4ac: 9a9f17e3     	cset	x3, eq
     4b0: 0a030042     	and	w2, w2, w3
     4b4: 53001c00     	uxtb	w0, w0
     4b8: 7100001f     	cmp	w0, #0
     4bc: 9a9f17e0     	cset	x0, eq
     4c0: 0a000043     	and	w3, w2, w0
     4c4: f80f03e2     	stur	x2, [sp, #240]
     4c8: 52928060     	mov	w0, #37891
     4cc: 72a00020     	movk	w0, #1, lsl #16
     4d0: 53001c62     	uxtb	w2, w3
     4d4: b4015922     	cbz	x2, 0x2ff8 <_mech_compact_closed_v2+0x2ff8>
     4d8: f84703e6     	ldur	x6, [sp, #112]
     4dc: 9b137cc2     	mul	x2, x6, x19
     4e0: 9bd37cc0     	umulh	x0, x6, x19
     4e4: f100001f     	cmp	x0, #0
     4e8: 9a9f07e3     	cset	x3, ne
     4ec: 52928060     	mov	w0, #37891
     4f0: 72a00020     	movk	w0, #1, lsl #16
     4f4: 53001c63     	uxtb	w3, w3
     4f8: 7100007f     	cmp	w3, #0
     4fc: 540157e1     	b.ne	0x2ff8 <_mech_compact_closed_v2+0x2ff8>
     500: 52928060     	mov	w0, #37891
     504: 72a00020     	movk	w0, #1, lsl #16
     508: eb1b005f     	cmp	x2, x27
     50c: f84783e4     	ldur	x4, [sp, #120]
     510: fa440362     	ccmp	x27, x4, #2, eq
     514: fa419362     	ccmp	x27, x1, #2, ls
     518: f9008fe1     	str	x1, [sp, #280]
     51c: 540156e8     	b.hi	0x2ff8 <_mech_compact_closed_v2+0x2ff8>
     520: d37df368     	lsl	x8, x27, #3
     524: ab080387     	adds	x7, x28, x8
     528: 9a9f37e9     	cset	x9, hs
     52c: f100037f     	cmp	x27, #0
     530: 9a9f17ea     	cset	x10, eq
     534: f100039f     	cmp	x28, #0
     538: 9a9f07eb     	cset	x11, ne
     53c: 2a0b014a     	orr	w10, w10, w11
     540: 92400b8b     	and	x11, x28, #0x7
     544: f100017f     	cmp	x11, #0
     548: 9a9f17eb     	cset	x11, eq
     54c: 0a0b014b     	and	w11, w10, w11
     550: 53001d2a     	uxtb	w10, w9
     554: 7100015f     	cmp	w10, #0
     558: 9a9f17ed     	cset	x13, eq
     55c: 0a0d016c     	and	w12, w11, w13
     560: 52928060     	mov	w0, #37891
     564: 72a00020     	movk	w0, #1, lsl #16
     568: 53001d8c     	uxtb	w12, w12
     56c: b401546c     	cbz	x12, 0x2ff8 <_mech_compact_closed_v2+0x2ff8>
     570: 52928060     	mov	w0, #37891
     574: 72a00020     	movk	w0, #1, lsl #16
     578: eb06029f     	cmp	x20, x6
     57c: 540153e1     	b.ne	0x2ff8 <_mech_compact_closed_v2+0x2ff8>
     580: 9b137eba     	mul	x26, x21, x19
     584: 9bd37ea0     	umulh	x0, x21, x19
     588: f100001f     	cmp	x0, #0
     58c: 9a9f07e1     	cset	x1, ne
     590: 52928060     	mov	w0, #37891
     594: 72a00020     	movk	w0, #1, lsl #16
     598: 53001c21     	uxtb	w1, w1
     59c: 7100003f     	cmp	w1, #0
     5a0: 540152c1     	b.ne	0x2ff8 <_mech_compact_closed_v2+0x2ff8>
     5a4: d2800101     	mov	x1, #8
     5a8: f80e83e1     	stur	x1, [sp, #232]
     5ac: 9100c3e5     	add	x5, sp, #48
     5b0: f80e03e5     	stur	x5, [sp, #224]
     5b4: 90000006     	adrp	x6, 0x0 <_mech_compact_closed_v2+0x5b4>
     5b8: f94000c6     	ldr	x6, [x6]
     5bc: f84603e0     	ldur	x0, [sp, #96]
     5c0: aa1a03e1     	mov	x1, x26
     5c4: f84e83e2     	ldur	x2, [sp, #232]
     5c8: f84e83e3     	ldur	x3, [sp, #232]
     5cc: f84f83e4     	ldur	x4, [sp, #248]
     5d0: d63f00c0     	blr	x6
     5d4: b5015120     	cbnz	x0, 0x2ff8 <_mech_compact_closed_v2+0x2ff8>
     5d8: f84303f8     	ldur	x24, [sp, #48]
     5dc: f84403e0     	ldur	x0, [sp, #64]
     5e0: f80d83e0     	stur	x0, [sp, #216]
     5e4: f84583e1     	ldur	x1, [sp, #88]
     5e8: f100035f     	cmp	x26, #0
     5ec: 54000120     	b.eq	0x610 <_mech_compact_closed_v2+0x610>
     5f0: b4015193     	cbz	x19, 0x3020 <_mech_compact_closed_v2+0x3020>
     5f4: 9ad30b49     	udiv	x9, x26, x19
     5f8: 0f00041b     	movi.2s	v27, #0
     5fc: d37df26b     	lsl	x11, x19, #3
     600: 4f00e41c     	movi.16b	v28, #0
     604: f84f83ee     	ldur	x14, [sp, #248]
     608: eb0901df     	cmp	x14, x9
     60c: 5400b183     	b.lo	0x1c3c <_mech_compact_closed_v2+0x1c3c>
     610: b5000081     	cbnz	x1, 0x620 <_mech_compact_closed_v2+0x620>
     614: f80d03e1     	stur	x1, [sp, #208]
     618: f940bfe1     	ldr	x1, [sp, #376]
     61c: 14000006     	b	0x634 <_mech_compact_closed_v2+0x634>
     620: f9400020     	ldr	x0, [x1]
     624: 91000400     	add	x0, x0, #1
     628: f9000020     	str	x0, [x1]
     62c: f80d03e1     	stur	x1, [sp, #208]
     630: f940bfe1     	ldr	x1, [sp, #376]
     634: b4000141     	cbz	x1, 0x65c <_mech_compact_closed_v2+0x65c>
     638: f9400020     	ldr	x0, [x1]
     63c: d1000400     	sub	x0, x0, #1
     640: f9000020     	str	x0, [x1]
     644: b50000c0     	cbnz	x0, 0x65c <_mech_compact_closed_v2+0x65c>
     648: 90000002     	adrp	x2, 0x0 <_mech_compact_closed_v2+0x648>
     64c: f9400042     	ldr	x2, [x2]
     650: f84603e0     	ldur	x0, [sp, #96]
     654: d63f0040     	blr	x2
     658: b5014d00     	cbnz	x0, 0x2ff8 <_mech_compact_closed_v2+0x2ff8>
     65c: f940cbe1     	ldr	x1, [sp, #400]
     660: f940c7e4     	ldr	x4, [sp, #392]
     664: 9b047c22     	mul	x2, x1, x4
     668: 9bc47c20     	umulh	x0, x1, x4
     66c: f100001f     	cmp	x0, #0
     670: 9a9f07e3     	cset	x3, ne
     674: 52928060     	mov	w0, #37891
     678: 72a00020     	movk	w0, #1, lsl #16
     67c: 53001c63     	uxtb	w3, w3
     680: 7100007f     	cmp	w3, #0
     684: 54014181     	b.ne	0x2eb4 <_mech_compact_closed_v2+0x2eb4>
     688: 52928060     	mov	w0, #37891
     68c: 72a00020     	movk	w0, #1, lsl #16
     690: f940d3e8     	ldr	x8, [sp, #416]
     694: eb08005f     	cmp	x2, x8
     698: f940cfe2     	ldr	x2, [sp, #408]
     69c: fa420102     	ccmp	x8, x2, #2, eq
     6a0: f9408fe2     	ldr	x2, [sp, #280]
     6a4: fa429102     	ccmp	x8, x2, #2, ls
     6a8: 540140a8     	b.hi	0x2ebc <_mech_compact_closed_v2+0x2ebc>
     6ac: d37df100     	lsl	x0, x8, #3
     6b0: f940d7e3     	ldr	x3, [sp, #424]
     6b4: ab000060     	adds	x0, x3, x0
     6b8: 9a9f37e0     	cset	x0, hs
     6bc: f100011f     	cmp	x8, #0
     6c0: 9a9f17e5     	cset	x5, eq
     6c4: f100007f     	cmp	x3, #0
     6c8: 9a9f07e6     	cset	x6, ne
     6cc: 2a0600a5     	orr	w5, w5, w6
     6d0: 92400866     	and	x6, x3, #0x7
     6d4: f10000df     	cmp	x6, #0
     6d8: 9a9f17e3     	cset	x3, eq
     6dc: 0a0300a3     	and	w3, w5, w3
     6e0: 53001c00     	uxtb	w0, w0
     6e4: 7100001f     	cmp	w0, #0
     6e8: 9a9f17e0     	cset	x0, eq
     6ec: 0a000063     	and	w3, w3, w0
     6f0: 52928060     	mov	w0, #37891
     6f4: 72a00020     	movk	w0, #1, lsl #16
     6f8: 53001c63     	uxtb	w3, w3
     6fc: b4013e43     	cbz	x3, 0x2ec4 <_mech_compact_closed_v2+0x2ec4>
     700: 9b137ea3     	mul	x3, x21, x19
     704: 9bd37ea0     	umulh	x0, x21, x19
     708: f100001f     	cmp	x0, #0
     70c: 9a9f07e5     	cset	x5, ne
     710: 52928060     	mov	w0, #37891
     714: 72a00020     	movk	w0, #1, lsl #16
     718: 53001ca5     	uxtb	w5, w5
     71c: 710000bf     	cmp	w5, #0
     720: 54013d61     	b.ne	0x2ecc <_mech_compact_closed_v2+0x2ecc>
     724: 52928060     	mov	w0, #37891
     728: 72a00020     	movk	w0, #1, lsl #16
     72c: eb1a007f     	cmp	x3, x26
     730: f84d83e3     	ldur	x3, [sp, #216]
     734: fa430342     	ccmp	x26, x3, #2, eq
     738: fa429342     	ccmp	x26, x2, #2, ls
     73c: 54013cc8     	b.hi	0x2ed4 <_mech_compact_closed_v2+0x2ed4>
     740: d37df345     	lsl	x5, x26, #3
     744: ab050305     	adds	x5, x24, x5
     748: 9a9f37e6     	cset	x6, hs
     74c: f100035f     	cmp	x26, #0
     750: 9a9f17e7     	cset	x7, eq
     754: f100031f     	cmp	x24, #0
     758: 9a9f07e8     	cset	x8, ne
     75c: 2a0800e7     	orr	w7, w7, w8
     760: 92400b08     	and	x8, x24, #0x7
     764: f100011f     	cmp	x8, #0
     768: 9a9f17e8     	cset	x8, eq
     76c: 0a0800e8     	and	w8, w7, w8
     770: 53001cc7     	uxtb	w7, w6
     774: 710000ff     	cmp	w7, #0
     778: 9a9f17ea     	cset	x10, eq
     77c: 0a0a0109     	and	w9, w8, w10
     780: 52928060     	mov	w0, #37891
     784: 72a00020     	movk	w0, #1, lsl #16
     788: 53001d29     	uxtb	w9, w9
     78c: b4013a89     	cbz	x9, 0x2edc <_mech_compact_closed_v2+0x2edc>
     790: eb15003f     	cmp	x1, x21
     794: 9a9f17ec     	cset	x12, eq
     798: d280002d     	mov	x13, #1
     79c: f80c83ed     	stur	x13, [sp, #200]
     7a0: f100043f     	cmp	x1, #1
     7a4: 9a9f17fc     	cset	x28, eq
     7a8: f10006bf     	cmp	x21, #1
     7ac: 9a9f17ee     	cset	x14, eq
     7b0: 2a0e038f     	orr	w15, w28, w14
     7b4: f80703ee     	stur	x14, [sp, #112]
     7b8: 2a0f018e     	orr	w14, w12, w15
     7bc: 52928060     	mov	w0, #37891
     7c0: 72a00020     	movk	w0, #1, lsl #16
     7c4: 53001dce     	uxtb	w14, w14
     7c8: b40138ee     	cbz	x14, 0x2ee4 <_mech_compact_closed_v2+0x2ee4>
     7cc: f100043f     	cmp	x1, #1
     7d0: 9a8102a2     	csel	x2, x21, x1, eq
     7d4: 52928060     	mov	w0, #37891
     7d8: 72a00020     	movk	w0, #1, lsl #16
     7dc: b2407fe1     	mov	x1, #4294967295
     7e0: eb01005f     	cmp	x2, x1
     7e4: 54013848     	b.hi	0x2eec <_mech_compact_closed_v2+0x2eec>
     7e8: eb13009f     	cmp	x4, x19
     7ec: 9a9f17e0     	cset	x0, eq
     7f0: f100049f     	cmp	x4, #1
     7f4: 9a9f17fb     	cset	x27, eq
     7f8: f100067f     	cmp	x19, #1
     7fc: 9a9f17fa     	cset	x26, eq
     800: 2a1a0361     	orr	w1, w27, w26
     804: 2a010001     	orr	w1, w0, w1
     808: 52928060     	mov	w0, #37891
     80c: 72a00020     	movk	w0, #1, lsl #16
     810: 53001c21     	uxtb	w1, w1
     814: b4013701     	cbz	x1, 0x2ef4 <_mech_compact_closed_v2+0x2ef4>
     818: f100049f     	cmp	x4, #1
     81c: 9a840261     	csel	x1, x19, x4, eq
     820: 52928060     	mov	w0, #37891
     824: 72a00020     	movk	w0, #1, lsl #16
     828: b2407fe3     	mov	x3, #4294967295
     82c: eb03003f     	cmp	x1, x3
     830: 54013668     	b.hi	0x2efc <_mech_compact_closed_v2+0x2efc>
     834: 9b017c40     	mul	x0, x2, x1
     838: f80b03e0     	stur	x0, [sp, #176]
     83c: 9bc17c40     	umulh	x0, x2, x1
     840: f80b83e1     	stur	x1, [sp, #184]
     844: f80c03e2     	stur	x2, [sp, #192]
     848: f100001f     	cmp	x0, #0
     84c: 9a9f07e1     	cset	x1, ne
     850: 52928060     	mov	w0, #37891
     854: 72a00020     	movk	w0, #1, lsl #16
     858: 53001c21     	uxtb	w1, w1
     85c: 7100003f     	cmp	w1, #0
     860: 54013521     	b.ne	0x2f04 <_mech_compact_closed_v2+0x2f04>
     864: 90000006     	adrp	x6, 0x0 <_mech_compact_closed_v2+0x864>
     868: f94000c6     	ldr	x6, [x6]
     86c: f84603e0     	ldur	x0, [sp, #96]
     870: f84b03e1     	ldur	x1, [sp, #176]
     874: f84e83e2     	ldur	x2, [sp, #232]
     878: f84e83e3     	ldur	x3, [sp, #232]
     87c: f84f83e4     	ldur	x4, [sp, #248]
     880: f84e03e5     	ldur	x5, [sp, #224]
     884: d63f00c0     	blr	x6
     888: b5013420     	cbnz	x0, 0x2f0c <_mech_compact_closed_v2+0x2f0c>
     88c: f84303e7     	ldur	x7, [sp, #48]
     890: f84403e0     	ldur	x0, [sp, #64]
     894: f80a03e0     	stur	x0, [sp, #160]
     898: f84583e0     	ldur	x0, [sp, #88]
     89c: 0a1b0381     	and	w1, w28, w27
     8a0: 5280000b     	mov	w11, #0
     8a4: 53001c21     	uxtb	w1, w1
     8a8: b50000a1     	cbnz	x1, 0x8bc <_mech_compact_closed_v2+0x8bc>
     8ac: f940d7e5     	ldr	x5, [sp, #424]
     8b0: f84f83e8     	ldur	x8, [sp, #248]
     8b4: f84703ee     	ldur	x14, [sp, #112]
     8b8: 14000005     	b	0x8cc <_mech_compact_closed_v2+0x8cc>
     8bc: f940d7e5     	ldr	x5, [sp, #424]
     8c0: f94000a8     	ldr	x8, [x5]
     8c4: 5280002b     	mov	w11, #1
     8c8: f84703ee     	ldur	x14, [sp, #112]
     8cc: 0a1a01c1     	and	w1, w14, w26
     8d0: 5280000a     	mov	w10, #0
     8d4: 53001c21     	uxtb	w1, w1
     8d8: b50000a1     	cbnz	x1, 0x8ec <_mech_compact_closed_v2+0x8ec>
     8dc: f84f83e1     	ldur	x1, [sp, #248]
     8e0: f84c03e4     	ldur	x4, [sp, #192]
     8e4: f940cbef     	ldr	x15, [sp, #400]
     8e8: 14000005     	b	0x8fc <_mech_compact_closed_v2+0x8fc>
     8ec: f9400301     	ldr	x1, [x24]
     8f0: 5280002a     	mov	w10, #1
     8f4: f84c03e4     	ldur	x4, [sp, #192]
     8f8: f940cbef     	ldr	x15, [sp, #400]
     8fc: eb0401ff     	cmp	x15, x4
     900: 9a9f17e2     	cset	x2, eq
     904: f940c7e3     	ldr	x3, [sp, #392]
     908: f84b83e9     	ldur	x9, [sp, #184]
     90c: eb09007f     	cmp	x3, x9
     910: 9a9f17e3     	cset	x3, eq
     914: 0a030046     	and	w6, w2, w3
     918: 0a1b0043     	and	w3, w2, w27
     91c: d2800042     	mov	x2, #2
     920: 72001c7f     	tst	w3, #0xff
     924: f94087e3     	ldr	x3, [sp, #264]
     928: 9a83104c     	csel	x12, x2, x3, ne
     92c: 72001d7f     	tst	w11, #0xff
     930: f84f83eb     	ldur	x11, [sp, #248]
     934: 9a8c116b     	csel	x11, x11, x12, ne
     938: 72001cdf     	tst	w6, #0xff
     93c: f84c83ec     	ldur	x12, [sp, #200]
     940: 9a8b119c     	csel	x28, x12, x11, ne
     944: f1000b9f     	cmp	x28, #2
     948: 9a9f17e6     	cset	x6, eq
     94c: f100039f     	cmp	x28, #0
     950: 9a9f17eb     	cset	x11, eq
     954: 2a0b00c6     	orr	w6, w6, w11
     958: 53001cc6     	uxtb	w6, w6
     95c: b5000f06     	cbnz	x6, 0xb3c <_mech_compact_closed_v2+0xb3c>
     960: eb0402bf     	cmp	x21, x4
     964: 9a9f17e8     	cset	x8, eq
     968: eb09027f     	cmp	x19, x9
     96c: 9a9f17e6     	cset	x6, eq
     970: 0a060106     	and	w6, w8, w6
     974: 0a1a0108     	and	w8, w8, w26
     978: 72001d1f     	tst	w8, #0xff
     97c: 9a831048     	csel	x8, x2, x3, ne
     980: 72001d5f     	tst	w10, #0xff
     984: f84f83ea     	ldur	x10, [sp, #248]
     988: 9a881148     	csel	x8, x10, x8, ne
     98c: 72001cdf     	tst	w6, #0xff
     990: 9a881186     	csel	x6, x12, x8, ne
     994: f10008df     	cmp	x6, #2
     998: 9a9f17e8     	cset	x8, eq
     99c: f10000df     	cmp	x6, #0
     9a0: 9a9f17ea     	cset	x10, eq
     9a4: 2a0a0108     	orr	w8, w8, w10
     9a8: 53001d08     	uxtb	w8, w8
     9ac: b5000648     	cbnz	x8, 0xa74 <_mech_compact_closed_v2+0xa74>
     9b0: f84f83e1     	ldur	x1, [sp, #248]
     9b4: f84b03e8     	ldur	x8, [sp, #176]
     9b8: eb08003f     	cmp	x1, x8
     9bc: 54000103     	b.lo	0x9dc <_mech_compact_closed_v2+0x9dc>
     9c0: f80903e2     	stur	x2, [sp, #144]
     9c4: f80a83e7     	stur	x7, [sp, #168]
     9c8: f80b83e9     	stur	x9, [sp, #184]
     9cc: f80c03e4     	stur	x4, [sp, #192]
     9d0: f80c83ec     	stur	x12, [sp, #200]
     9d4: f90087e3     	str	x3, [sp, #264]
     9d8: 140000a8     	b	0xc78 <_mech_compact_closed_v2+0xc78>
     9dc: f84f83e8     	ldur	x8, [sp, #248]
     9e0: cb08012a     	sub	x10, x9, x8
     9e4: f100095f     	cmp	x10, #2
     9e8: 54000262     	b.hs	0xa34 <_mech_compact_closed_v2+0xa34>
     9ec: eb09011f     	cmp	x8, x9
     9f0: 540001c2     	b.hs	0xa28 <_mech_compact_closed_v2+0xa28>
     9f4: f100079f     	cmp	x28, #1
     9f8: f84f83ea     	ldur	x10, [sp, #248]
     9fc: 9a8a002a     	csel	x10, x1, x10, eq
     a00: 8b0a0caa     	add	x10, x5, x10, lsl #3
     a04: fc687945     	ldr	d5, [x10, x8, lsl #3]
     a08: f10004df     	cmp	x6, #1
     a0c: f84f83ee     	ldur	x14, [sp, #248]
     a10: 9a8e002a     	csel	x10, x1, x14, eq
     a14: 8b0a0f0a     	add	x10, x24, x10, lsl #3
     a18: fc687946     	ldr	d6, [x10, x8, lsl #3]
     a1c: 1e6628a6     	fadd	d6, d5, d6
     a20: 8b010cea     	add	x10, x7, x1, lsl #3
     a24: fc287946     	str	d6, [x10, x8, lsl #3]
     a28: 8b090021     	add	x1, x1, x9
     a2c: f84b03e8     	ldur	x8, [sp, #176]
     a30: 17ffffe2     	b	0x9b8 <_mech_compact_closed_v2+0x9b8>
     a34: f100079f     	cmp	x28, #1
     a38: f84f83ea     	ldur	x10, [sp, #248]
     a3c: 9a8a002a     	csel	x10, x1, x10, eq
     a40: 8b0a0cab     	add	x11, x5, x10, lsl #3
     a44: d37df10a     	lsl	x10, x8, #3
     a48: 3cea6970     	ldr	q16, [x11, x10]
     a4c: f10004df     	cmp	x6, #1
     a50: f84f83eb     	ldur	x11, [sp, #248]
     a54: 9a8b002b     	csel	x11, x1, x11, eq
     a58: 8b0b0f0b     	add	x11, x24, x11, lsl #3
     a5c: 3cea6971     	ldr	q17, [x11, x10]
     a60: 4e71d610     	fadd.2d	v16, v16, v17
     a64: 8b010ceb     	add	x11, x7, x1, lsl #3
     a68: 3caa6970     	str	q16, [x11, x10]
     a6c: 91000908     	add	x8, x8, #2
     a70: 17ffffdc     	b	0x9e0 <_mech_compact_closed_v2+0x9e0>
     a74: f84f83e8     	ldur	x8, [sp, #248]
     a78: f84f83ea     	ldur	x10, [sp, #248]
     a7c: f84b03eb     	ldur	x11, [sp, #176]
     a80: f84b03eb     	ldur	x11, [sp, #176]
     a84: eb0b015f     	cmp	x10, x11
     a88: 54000103     	b.lo	0xaa8 <_mech_compact_closed_v2+0xaa8>
     a8c: f80903e2     	stur	x2, [sp, #144]
     a90: f80a83e7     	stur	x7, [sp, #168]
     a94: f80b83e9     	stur	x9, [sp, #184]
     a98: f80c03e4     	stur	x4, [sp, #192]
     a9c: f80c83ec     	stur	x12, [sp, #200]
     aa0: f90087e3     	str	x3, [sp, #264]
     aa4: 14000075     	b	0xc78 <_mech_compact_closed_v2+0xc78>
     aa8: f10008df     	cmp	x6, #2
     aac: 54000060     	b.eq	0xab8 <_mech_compact_closed_v2+0xab8>
     ab0: aa0103ed     	mov	x13, x1
     ab4: 14000002     	b	0xabc <_mech_compact_closed_v2+0xabc>
     ab8: f8687b0d     	ldr	x13, [x24, x8, lsl #3]
     abc: f84f83eb     	ldur	x11, [sp, #248]
     ac0: cb0b012e     	sub	x14, x9, x11
     ac4: f10009df     	cmp	x14, #2
     ac8: 54000202     	b.hs	0xb08 <_mech_compact_closed_v2+0xb08>
     acc: eb09017f     	cmp	x11, x9
     ad0: 54000142     	b.hs	0xaf8 <_mech_compact_closed_v2+0xaf8>
     ad4: f100079f     	cmp	x28, #1
     ad8: f84f83ee     	ldur	x14, [sp, #248]
     adc: 9a8e014e     	csel	x14, x10, x14, eq
     ae0: 8b0e0cae     	add	x14, x5, x14, lsl #3
     ae4: fc6b79dc     	ldr	d28, [x14, x11, lsl #3]
     ae8: 9e6701bd     	fmov	d29, x13
     aec: 1e7d2b9c     	fadd	d28, d28, d29
     af0: 8b0a0ced     	add	x13, x7, x10, lsl #3
     af4: fc2b79bc     	str	d28, [x13, x11, lsl #3]
     af8: 8b09014a     	add	x10, x10, x9
     afc: 91000508     	add	x8, x8, #1
     b00: f84b03eb     	ldur	x11, [sp, #176]
     b04: 17ffffdf     	b	0xa80 <_mech_compact_closed_v2+0xa80>
     b08: f100079f     	cmp	x28, #1
     b0c: f84f83ee     	ldur	x14, [sp, #248]
     b10: 9a8e014e     	csel	x14, x10, x14, eq
     b14: 8b0e0caf     	add	x15, x5, x14, lsl #3
     b18: d37df16e     	lsl	x14, x11, #3
     b1c: 3cee69e0     	ldr	q0, [x15, x14]
     b20: 9e6701a1     	fmov	d1, x13
     b24: 4e080421     	dup.2d	v1, v1[0]
     b28: 4e61d400     	fadd.2d	v0, v0, v1
     b2c: 8b0a0cef     	add	x15, x7, x10, lsl #3
     b30: 3cae69e0     	str	q0, [x15, x14]
     b34: 9100096b     	add	x11, x11, #2
     b38: 17ffffe2     	b	0xac0 <_mech_compact_closed_v2+0xac0>
     b3c: eb0402bf     	cmp	x21, x4
     b40: f80c03e4     	stur	x4, [sp, #192]
     b44: 9a9f17e6     	cset	x6, eq
     b48: eb09027f     	cmp	x19, x9
     b4c: 9a9f17e4     	cset	x4, eq
     b50: 0a0400c4     	and	w4, w6, w4
     b54: 0a1a00c6     	and	w6, w6, w26
     b58: 72001cdf     	tst	w6, #0xff
     b5c: 9a831046     	csel	x6, x2, x3, ne
     b60: f80903e2     	stur	x2, [sp, #144]
     b64: 72001d5f     	tst	w10, #0xff
     b68: f84f83e2     	ldur	x2, [sp, #248]
     b6c: 9a861042     	csel	x2, x2, x6, ne
     b70: 72001c9f     	tst	w4, #0xff
     b74: 9a821183     	csel	x3, x12, x2, ne
     b78: f100087f     	cmp	x3, #2
     b7c: 9a9f17e2     	cset	x2, eq
     b80: f100007f     	cmp	x3, #0
     b84: 9a9f17e4     	cset	x4, eq
     b88: 2a040042     	orr	w2, w2, w4
     b8c: 53001c42     	uxtb	w2, w2
     b90: b5000662     	cbnz	x2, 0xc5c <_mech_compact_closed_v2+0xc5c>
     b94: f84f83e1     	ldur	x1, [sp, #248]
     b98: f84f83e2     	ldur	x2, [sp, #248]
     b9c: f84b03e4     	ldur	x4, [sp, #176]
     ba0: f84b03e4     	ldur	x4, [sp, #176]
     ba4: eb04005f     	cmp	x2, x4
     ba8: 54000083     	b.lo	0xbb8 <_mech_compact_closed_v2+0xbb8>
     bac: f80a83e7     	stur	x7, [sp, #168]
     bb0: f80b83e9     	stur	x9, [sp, #184]
     bb4: 14000031     	b	0xc78 <_mech_compact_closed_v2+0xc78>
     bb8: f1000b9f     	cmp	x28, #2
     bbc: 54000060     	b.eq	0xbc8 <_mech_compact_closed_v2+0xbc8>
     bc0: aa0803e6     	mov	x6, x8
     bc4: 14000002     	b	0xbcc <_mech_compact_closed_v2+0xbcc>
     bc8: f86178a6     	ldr	x6, [x5, x1, lsl #3]
     bcc: f84f83e4     	ldur	x4, [sp, #248]
     bd0: cb04012a     	sub	x10, x9, x4
     bd4: f100095f     	cmp	x10, #2
     bd8: 54000222     	b.hs	0xc1c <_mech_compact_closed_v2+0xc1c>
     bdc: eb09009f     	cmp	x4, x9
     be0: 54000142     	b.hs	0xc08 <_mech_compact_closed_v2+0xc08>
     be4: f100047f     	cmp	x3, #1
     be8: f84f83ea     	ldur	x10, [sp, #248]
     bec: 9a8a004a     	csel	x10, x2, x10, eq
     bf0: 8b0a0f0a     	add	x10, x24, x10, lsl #3
     bf4: fc647940     	ldr	d0, [x10, x4, lsl #3]
     bf8: 9e6700c1     	fmov	d1, x6
     bfc: 1e602820     	fadd	d0, d1, d0
     c00: 8b020ce6     	add	x6, x7, x2, lsl #3
     c04: fc2478c0     	str	d0, [x6, x4, lsl #3]
     c08: 8b090042     	add	x2, x2, x9
     c0c: f80b83e9     	stur	x9, [sp, #184]
     c10: 91000421     	add	x1, x1, #1
     c14: f84b03e4     	ldur	x4, [sp, #176]
     c18: 17ffffe2     	b	0xba0 <_mech_compact_closed_v2+0xba0>
     c1c: f80b83e9     	stur	x9, [sp, #184]
     c20: f100047f     	cmp	x3, #1
     c24: f84f83e9     	ldur	x9, [sp, #248]
     c28: 9a890049     	csel	x9, x2, x9, eq
     c2c: 8b090f0a     	add	x10, x24, x9, lsl #3
     c30: d37df089     	lsl	x9, x4, #3
     c34: 3ce96940     	ldr	q0, [x10, x9]
     c38: 9e6700c1     	fmov	d1, x6
     c3c: 4e080421     	dup.2d	v1, v1[0]
     c40: 4e60d420     	fadd.2d	v0, v1, v0
     c44: 8b020cea     	add	x10, x7, x2, lsl #3
     c48: f80a83e7     	stur	x7, [sp, #168]
     c4c: 3ca96940     	str	q0, [x10, x9]
     c50: 91000884     	add	x4, x4, #2
     c54: f84b83e9     	ldur	x9, [sp, #184]
     c58: 17ffffde     	b	0xbd0 <_mech_compact_closed_v2+0xbd0>
     c5c: f80a83e7     	stur	x7, [sp, #168]
     c60: f84b03e2     	ldur	x2, [sp, #176]
     c64: f84f83e6     	ldur	x6, [sp, #248]
     c68: f84f83f3     	ldur	x19, [sp, #248]
     c6c: f84b03e2     	ldur	x2, [sp, #176]
     c70: eb02027f     	cmp	x19, x2
     c74: 540077a3     	b.lo	0x1b68 <_mech_compact_closed_v2+0x1b68>
     c78: b5000080     	cbnz	x0, 0xc88 <_mech_compact_closed_v2+0xc88>
     c7c: f940c3e1     	ldr	x1, [sp, #384]
     c80: f80983e0     	stur	x0, [sp, #152]
     c84: 14000006     	b	0xc9c <_mech_compact_closed_v2+0xc9c>
     c88: f9400006     	ldr	x6, [x0]
     c8c: 910004c6     	add	x6, x6, #1
     c90: f9000006     	str	x6, [x0]
     c94: f80983e0     	stur	x0, [sp, #152]
     c98: f940c3e1     	ldr	x1, [sp, #384]
     c9c: b5000061     	cbnz	x1, 0xca8 <_mech_compact_closed_v2+0xca8>
     ca0: f84d03e1     	ldur	x1, [sp, #208]
     ca4: 1400000e     	b	0xcdc <_mech_compact_closed_v2+0xcdc>
     ca8: f940c3e1     	ldr	x1, [sp, #384]
     cac: f940002a     	ldr	x10, [x1]
     cb0: d100054a     	sub	x10, x10, #1
     cb4: f900002a     	str	x10, [x1]
     cb8: b400006a     	cbz	x10, 0xcc4 <_mech_compact_closed_v2+0xcc4>
     cbc: f84d03e1     	ldur	x1, [sp, #208]
     cc0: 14000007     	b	0xcdc <_mech_compact_closed_v2+0xcdc>
     cc4: 9000000d     	adrp	x13, 0x0 <_mech_compact_closed_v2+0xcc4>
     cc8: f94001ad     	ldr	x13, [x13]
     ccc: f84603e0     	ldur	x0, [sp, #96]
     cd0: d63f01a0     	blr	x13
     cd4: b5011200     	cbnz	x0, 0x2f14 <_mech_compact_closed_v2+0x2f14>
     cd8: f84d03e1     	ldur	x1, [sp, #208]
     cdc: b4000141     	cbz	x1, 0xd04 <_mech_compact_closed_v2+0xd04>
     ce0: f9400020     	ldr	x0, [x1]
     ce4: d1000400     	sub	x0, x0, #1
     ce8: f9000020     	str	x0, [x1]
     cec: b50000c0     	cbnz	x0, 0xd04 <_mech_compact_closed_v2+0xd04>
     cf0: 90000002     	adrp	x2, 0x0 <_mech_compact_closed_v2+0xcf0>
     cf4: f9400042     	ldr	x2, [x2]
     cf8: f84603e0     	ldur	x0, [sp, #96]
     cfc: d63f0040     	blr	x2
     d00: b50110e0     	cbnz	x0, 0x2f1c <_mech_compact_closed_v2+0x2f1c>
     d04: 9b147ea1     	mul	x1, x21, x20
     d08: 9bd47ea0     	umulh	x0, x21, x20
     d0c: f100001f     	cmp	x0, #0
     d10: 9a9f07e2     	cset	x2, ne
     d14: 52928060     	mov	w0, #37891
     d18: 72a00020     	movk	w0, #1, lsl #16
     d1c: 53001c42     	uxtb	w2, w2
     d20: 7100005f     	cmp	w2, #0
     d24: 54011001     	b.ne	0x2f24 <_mech_compact_closed_v2+0x2f24>
     d28: f940dfe4     	ldr	x4, [sp, #440]
     d2c: eb04003f     	cmp	x1, x4
     d30: 9a9f17e1     	cset	x1, eq
     d34: f94093e0     	ldr	x0, [sp, #288]
     d38: 0a000021     	and	w1, w1, w0
     d3c: f9408be0     	ldr	x0, [sp, #272]
     d40: 0a000021     	and	w1, w1, w0
     d44: 52928060     	mov	w0, #37891
     d48: 72a00020     	movk	w0, #1, lsl #16
     d4c: 53001c21     	uxtb	w1, w1
     d50: b4010ea1     	cbz	x1, 0x2f24 <_mech_compact_closed_v2+0x2f24>
     d54: f94083e0     	ldr	x0, [sp, #256]
     d58: ab0002c1     	adds	x1, x22, x0
     d5c: 9a9f37e0     	cset	x0, hs
     d60: 53001c00     	uxtb	w0, w0
     d64: 7100001f     	cmp	w0, #0
     d68: 9a9f17e1     	cset	x1, eq
     d6c: f84f03e0     	ldur	x0, [sp, #240]
     d70: 0a010001     	and	w1, w0, w1
     d74: 52928060     	mov	w0, #37891
     d78: 72a00020     	movk	w0, #1, lsl #16
     d7c: 53001c21     	uxtb	w1, w1
     d80: b4010d21     	cbz	x1, 0x2f24 <_mech_compact_closed_v2+0x2f24>
     d84: f940dbe1     	ldr	x1, [sp, #432]
     d88: b40001a1     	cbz	x1, 0xdbc <_mech_compact_closed_v2+0xdbc>
     d8c: f9400020     	ldr	x0, [x1]
     d90: 91000401     	add	x1, x0, #1
     d94: f940dbe2     	ldr	x2, [sp, #432]
     d98: f9000041     	str	x1, [x2]
     d9c: f940dbe1     	ldr	x1, [sp, #432]
     da0: f9000020     	str	x0, [x1]
     da4: b50000c0     	cbnz	x0, 0xdbc <_mech_compact_closed_v2+0xdbc>
     da8: 90000002     	adrp	x2, 0x0 <_mech_compact_closed_v2+0xda8>
     dac: f9400042     	ldr	x2, [x2]
     db0: f84603e0     	ldur	x0, [sp, #96]
     db4: d63f0040     	blr	x2
     db8: b5010b60     	cbnz	x0, 0x2f24 <_mech_compact_closed_v2+0x2f24>
     dbc: 9b157e81     	mul	x1, x20, x21
     dc0: 9bd57e80     	umulh	x0, x20, x21
     dc4: f100001f     	cmp	x0, #0
     dc8: 9a9f07e2     	cset	x2, ne
     dcc: 52928060     	mov	w0, #37891
     dd0: 72a00020     	movk	w0, #1, lsl #16
     dd4: 53001c42     	uxtb	w2, w2
     dd8: 7100005f     	cmp	w2, #0
     ddc: 54010e61     	b.ne	0x2fa8 <_mech_compact_closed_v2+0x2fa8>
     de0: f940dfe4     	ldr	x4, [sp, #440]
     de4: eb04003f     	cmp	x1, x4
     de8: 9a9f17e0     	cset	x0, eq
     dec: f94093fa     	ldr	x26, [sp, #288]
     df0: 0a1a0000     	and	w0, w0, w26
     df4: f9408be1     	ldr	x1, [sp, #272]
     df8: 0a010001     	and	w1, w0, w1
     dfc: 52928060     	mov	w0, #37891
     e00: 72a00020     	movk	w0, #1, lsl #16
     e04: 53001c21     	uxtb	w1, w1
     e08: b4010d01     	cbz	x1, 0x2fa8 <_mech_compact_closed_v2+0x2fa8>
     e0c: f94083fa     	ldr	x26, [sp, #256]
     e10: ab1a02c0     	adds	x0, x22, x26
     e14: 9a9f37e0     	cset	x0, hs
     e18: 53001c00     	uxtb	w0, w0
     e1c: 7100001f     	cmp	w0, #0
     e20: 9a9f17e0     	cset	x0, eq
     e24: f84f03fa     	ldur	x26, [sp, #240]
     e28: 0a000341     	and	w1, w26, w0
     e2c: 52928060     	mov	w0, #37891
     e30: 72a00020     	movk	w0, #1, lsl #16
     e34: 53001c21     	uxtb	w1, w1
     e38: b4010b81     	cbz	x1, 0x2fa8 <_mech_compact_closed_v2+0x2fa8>
     e3c: f9409bea     	ldr	x10, [sp, #304]
     e40: 9b197d41     	mul	x1, x10, x25
     e44: 9bd97d40     	umulh	x0, x10, x25
     e48: f100001f     	cmp	x0, #0
     e4c: 9a9f07e2     	cset	x2, ne
     e50: 52928060     	mov	w0, #37891
     e54: 72a00020     	movk	w0, #1, lsl #16
     e58: 53001c42     	uxtb	w2, w2
     e5c: 7100005f     	cmp	w2, #0
     e60: 54010a41     	b.ne	0x2fa8 <_mech_compact_closed_v2+0x2fa8>
     e64: 52928060     	mov	w0, #37891
     e68: 72a00020     	movk	w0, #1, lsl #16
     e6c: f940a3ea     	ldr	x10, [sp, #320]
     e70: eb0a003f     	cmp	x1, x10
     e74: f9409fe7     	ldr	x7, [sp, #312]
     e78: fa470142     	ccmp	x10, x7, #2, eq
     e7c: f9408fe1     	ldr	x1, [sp, #280]
     e80: fa419142     	ccmp	x10, x1, #2, ls
     e84: 54010928     	b.hi	0x2fa8 <_mech_compact_closed_v2+0x2fa8>
     e88: d37df144     	lsl	x4, x10, #3
     e8c: ab0402e3     	adds	x3, x23, x4
     e90: 9a9f37e5     	cset	x5, hs
     e94: f100015f     	cmp	x10, #0
     e98: 9a9f17e6     	cset	x6, eq
     e9c: f10002ff     	cmp	x23, #0
     ea0: 9a9f07e8     	cset	x8, ne
     ea4: 2a0800c6     	orr	w6, w6, w8
     ea8: 92400ae8     	and	x8, x23, #0x7
     eac: f100011f     	cmp	x8, #0
     eb0: 9a9f17e8     	cset	x8, eq
     eb4: 0a0800c8     	and	w8, w6, w8
     eb8: 53001ca6     	uxtb	w6, w5
     ebc: 710000df     	cmp	w6, #0
     ec0: 9a9f17e9     	cset	x9, eq
     ec4: 0a090108     	and	w8, w8, w9
     ec8: 52928060     	mov	w0, #37891
     ecc: 72a00020     	movk	w0, #1, lsl #16
     ed0: 53001d08     	uxtb	w8, w8
     ed4: b40106a8     	cbz	x8, 0x2fa8 <_mech_compact_closed_v2+0x2fa8>
     ed8: 52928060     	mov	w0, #37891
     edc: 72a00020     	movk	w0, #1, lsl #16
     ee0: f9409be1     	ldr	x1, [sp, #304]
     ee4: eb0102bf     	cmp	x21, x1
     ee8: 54010601     	b.ne	0x2fa8 <_mech_compact_closed_v2+0x2fa8>
     eec: 9b197e98     	mul	x24, x20, x25
     ef0: 9bd97e8d     	umulh	x13, x20, x25
     ef4: f10001bf     	cmp	x13, #0
     ef8: 9a9f07e1     	cset	x1, ne
     efc: 52928060     	mov	w0, #37891
     f00: 72a00020     	movk	w0, #1, lsl #16
     f04: 53001c2e     	uxtb	w14, w1
     f08: 710001df     	cmp	w14, #0
     f0c: 540104e1     	b.ne	0x2fa8 <_mech_compact_closed_v2+0x2fa8>
     f10: 90000006     	adrp	x6, 0x0 <_mech_compact_closed_v2+0xf10>
     f14: f94000c6     	ldr	x6, [x6]
     f18: f84603e0     	ldur	x0, [sp, #96]
     f1c: aa1803e1     	mov	x1, x24
     f20: f84e83e2     	ldur	x2, [sp, #232]
     f24: f84e83e3     	ldur	x3, [sp, #232]
     f28: f84f83e4     	ldur	x4, [sp, #248]
     f2c: f84e03e5     	ldur	x5, [sp, #224]
     f30: d63f00c0     	blr	x6
     f34: b50103a0     	cbnz	x0, 0x2fa8 <_mech_compact_closed_v2+0x2fa8>
     f38: f84303f3     	ldur	x19, [sp, #48]
     f3c: f84403fc     	ldur	x28, [sp, #64]
     f40: f84583e1     	ldur	x1, [sp, #88]
     f44: f100031f     	cmp	x24, #0
     f48: 54000140     	b.eq	0xf70 <_mech_compact_closed_v2+0xf70>
     f4c: b40106d9     	cbz	x25, 0x3024 <_mech_compact_closed_v2+0x3024>
     f50: 9ad90b00     	udiv	x0, x24, x25
     f54: 0f000417     	movi.2s	v23, #0
     f58: d37df323     	lsl	x3, x25, #3
     f5c: d37df005     	lsl	x5, x0, #3
     f60: 4f00e418     	movi.16b	v24, #0
     f64: f84f83e6     	ldur	x6, [sp, #248]
     f68: eb0000df     	cmp	x6, x0
     f6c: 54004363     	b.lo	0x17d8 <_mech_compact_closed_v2+0x17d8>
     f70: b5000081     	cbnz	x1, 0xf80 <_mech_compact_closed_v2+0xf80>
     f74: f80883e1     	stur	x1, [sp, #136]
     f78: f94097e1     	ldr	x1, [sp, #296]
     f7c: 14000006     	b	0xf94 <_mech_compact_closed_v2+0xf94>
     f80: f9400020     	ldr	x0, [x1]
     f84: 91000400     	add	x0, x0, #1
     f88: f9000020     	str	x0, [x1]
     f8c: f80883e1     	stur	x1, [sp, #136]
     f90: f94097e1     	ldr	x1, [sp, #296]
     f94: b5000061     	cbnz	x1, 0xfa0 <_mech_compact_closed_v2+0xfa0>
     f98: f940dbe1     	ldr	x1, [sp, #432]
     f9c: 1400000e     	b	0xfd4 <_mech_compact_closed_v2+0xfd4>
     fa0: f94097e1     	ldr	x1, [sp, #296]
     fa4: f9400020     	ldr	x0, [x1]
     fa8: d1000400     	sub	x0, x0, #1
     fac: f9000020     	str	x0, [x1]
     fb0: b4000060     	cbz	x0, 0xfbc <_mech_compact_closed_v2+0xfbc>
     fb4: f940dbe1     	ldr	x1, [sp, #432]
     fb8: 14000007     	b	0xfd4 <_mech_compact_closed_v2+0xfd4>
     fbc: 90000002     	adrp	x2, 0x0 <_mech_compact_closed_v2+0xfbc>
     fc0: f9400042     	ldr	x2, [x2]
     fc4: f84603e0     	ldur	x0, [sp, #96]
     fc8: d63f0040     	blr	x2
     fcc: b500fee0     	cbnz	x0, 0x2fa8 <_mech_compact_closed_v2+0x2fa8>
     fd0: f940dbe1     	ldr	x1, [sp, #432]
     fd4: f940dbe1     	ldr	x1, [sp, #432]
     fd8: b4000141     	cbz	x1, 0x1000 <_mech_compact_closed_v2+0x1000>
     fdc: f9400020     	ldr	x0, [x1]
     fe0: d1000400     	sub	x0, x0, #1
     fe4: f9000020     	str	x0, [x1]
     fe8: b50000c0     	cbnz	x0, 0x1000 <_mech_compact_closed_v2+0x1000>
     fec: 90000002     	adrp	x2, 0x0 <_mech_compact_closed_v2+0xfec>
     ff0: f9400042     	ldr	x2, [x2]
     ff4: f84603e0     	ldur	x0, [sp, #96]
     ff8: d63f0040     	blr	x2
     ffc: b500fd60     	cbnz	x0, 0x2fa8 <_mech_compact_closed_v2+0x2fa8>
    1000: f940abe4     	ldr	x4, [sp, #336]
    1004: f940afe8     	ldr	x8, [sp, #344]
    1008: 9b047d01     	mul	x1, x8, x4
    100c: 9bc47d00     	umulh	x0, x8, x4
    1010: f100001f     	cmp	x0, #0
    1014: 9a9f07e2     	cset	x2, ne
    1018: 52928060     	mov	w0, #37891
    101c: 72a00020     	movk	w0, #1, lsl #16
    1020: 53001c42     	uxtb	w2, w2
    1024: 7100005f     	cmp	w2, #0
    1028: 5400fac1     	b.ne	0x2f80 <_mech_compact_closed_v2+0x2f80>
    102c: 52928060     	mov	w0, #37891
    1030: 72a00020     	movk	w0, #1, lsl #16
    1034: f940b7ec     	ldr	x12, [sp, #360]
    1038: eb0c003f     	cmp	x1, x12
    103c: f940b3e1     	ldr	x1, [sp, #352]
    1040: fa410182     	ccmp	x12, x1, #2, eq
    1044: f9408fe1     	ldr	x1, [sp, #280]
    1048: fa419182     	ccmp	x12, x1, #2, ls
    104c: 5400f9a8     	b.hi	0x2f80 <_mech_compact_closed_v2+0x2f80>
    1050: d37df180     	lsl	x0, x12, #3
    1054: f940bbe9     	ldr	x9, [sp, #368]
    1058: ab000120     	adds	x0, x9, x0
    105c: 9a9f37e0     	cset	x0, hs
    1060: f100019f     	cmp	x12, #0
    1064: 9a9f17e1     	cset	x1, eq
    1068: f100013f     	cmp	x9, #0
    106c: 9a9f07e2     	cset	x2, ne
    1070: 2a020021     	orr	w1, w1, w2
    1074: 92400922     	and	x2, x9, #0x7
    1078: f100005f     	cmp	x2, #0
    107c: 9a9f17e2     	cset	x2, eq
    1080: 0a020021     	and	w1, w1, w2
    1084: 53001c00     	uxtb	w0, w0
    1088: 7100001f     	cmp	w0, #0
    108c: 9a9f17e0     	cset	x0, eq
    1090: 0a000021     	and	w1, w1, w0
    1094: 52928060     	mov	w0, #37891
    1098: 72a00020     	movk	w0, #1, lsl #16
    109c: 53001c21     	uxtb	w1, w1
    10a0: b400f701     	cbz	x1, 0x2f80 <_mech_compact_closed_v2+0x2f80>
    10a4: 9b197e81     	mul	x1, x20, x25
    10a8: 9bd97e80     	umulh	x0, x20, x25
    10ac: f100001f     	cmp	x0, #0
    10b0: 9a9f07e3     	cset	x3, ne
    10b4: 52928060     	mov	w0, #37891
    10b8: 72a00020     	movk	w0, #1, lsl #16
    10bc: 53001c62     	uxtb	w2, w3
    10c0: 7100005f     	cmp	w2, #0
    10c4: 5400f5e1     	b.ne	0x2f80 <_mech_compact_closed_v2+0x2f80>
    10c8: 52928060     	mov	w0, #37891
    10cc: 72a00020     	movk	w0, #1, lsl #16
    10d0: eb18003f     	cmp	x1, x24
    10d4: fa5c0302     	ccmp	x24, x28, #2, eq
    10d8: f9408fe6     	ldr	x6, [sp, #280]
    10dc: fa469302     	ccmp	x24, x6, #2, ls
    10e0: 5400f508     	b.hi	0x2f80 <_mech_compact_closed_v2+0x2f80>
    10e4: d37df309     	lsl	x9, x24, #3
    10e8: ab090269     	adds	x9, x19, x9
    10ec: 9a9f37ea     	cset	x10, hs
    10f0: f100031f     	cmp	x24, #0
    10f4: 9a9f17eb     	cset	x11, eq
    10f8: f100027f     	cmp	x19, #0
    10fc: 9a9f07ec     	cset	x12, ne
    1100: 2a0c016b     	orr	w11, w11, w12
    1104: 92400a6c     	and	x12, x19, #0x7
    1108: f100019f     	cmp	x12, #0
    110c: 9a9f17ec     	cset	x12, eq
    1110: 0a0c016c     	and	w12, w11, w12
    1114: 53001d4b     	uxtb	w11, w10
    1118: 7100017f     	cmp	w11, #0
    111c: 9a9f17ee     	cset	x14, eq
    1120: 0a0e018d     	and	w13, w12, w14
    1124: 52928060     	mov	w0, #37891
    1128: 72a00020     	movk	w0, #1, lsl #16
    112c: 53001dad     	uxtb	w13, w13
    1130: b400f28d     	cbz	x13, 0x2f80 <_mech_compact_closed_v2+0x2f80>
    1134: eb14011f     	cmp	x8, x20
    1138: 9a9f17e0     	cset	x0, eq
    113c: f100051f     	cmp	x8, #1
    1140: 9a9f17f7     	cset	x23, eq
    1144: f100069f     	cmp	x20, #1
    1148: 9a9f17f5     	cset	x21, eq
    114c: 2a1502e1     	orr	w1, w23, w21
    1150: 2a010001     	orr	w1, w0, w1
    1154: 52928060     	mov	w0, #37891
    1158: 72a00020     	movk	w0, #1, lsl #16
    115c: 53001c21     	uxtb	w1, w1
    1160: b400f101     	cbz	x1, 0x2f80 <_mech_compact_closed_v2+0x2f80>
    1164: f100051f     	cmp	x8, #1
    1168: 9a880281     	csel	x1, x20, x8, eq
    116c: 52928060     	mov	w0, #37891
    1170: 72a00020     	movk	w0, #1, lsl #16
    1174: b2407fe2     	mov	x2, #4294967295
    1178: eb02003f     	cmp	x1, x2
    117c: 5400f028     	b.hi	0x2f80 <_mech_compact_closed_v2+0x2f80>
    1180: eb19009f     	cmp	x4, x25
    1184: 9a9f17e0     	cset	x0, eq
    1188: f100049f     	cmp	x4, #1
    118c: 9a9f17fb     	cset	x27, eq
    1190: f100073f     	cmp	x25, #1
    1194: 9a9f17fa     	cset	x26, eq
    1198: 2a1a0362     	orr	w2, w27, w26
    119c: 2a020002     	orr	w2, w0, w2
    11a0: 52928060     	mov	w0, #37891
    11a4: 72a00020     	movk	w0, #1, lsl #16
    11a8: 53001c42     	uxtb	w2, w2
    11ac: b400eea2     	cbz	x2, 0x2f80 <_mech_compact_closed_v2+0x2f80>
    11b0: f100049f     	cmp	x4, #1
    11b4: 9a840336     	csel	x22, x25, x4, eq
    11b8: 52928060     	mov	w0, #37891
    11bc: 72a00020     	movk	w0, #1, lsl #16
    11c0: b2407fe2     	mov	x2, #4294967295
    11c4: eb0202df     	cmp	x22, x2
    11c8: 5400edc8     	b.hi	0x2f80 <_mech_compact_closed_v2+0x2f80>
    11cc: 9b167c20     	mul	x0, x1, x22
    11d0: f80783e0     	stur	x0, [sp, #120]
    11d4: 9bd67c20     	umulh	x0, x1, x22
    11d8: f80803e1     	stur	x1, [sp, #128]
    11dc: f100001f     	cmp	x0, #0
    11e0: 9a9f07e1     	cset	x1, ne
    11e4: 52928060     	mov	w0, #37891
    11e8: 72a00020     	movk	w0, #1, lsl #16
    11ec: 53001c21     	uxtb	w1, w1
    11f0: 7100003f     	cmp	w1, #0
    11f4: 5400ec61     	b.ne	0x2f80 <_mech_compact_closed_v2+0x2f80>
    11f8: 90000006     	adrp	x6, 0x1000 <_mech_compact_closed_v2+0x11f8>
    11fc: f94000c6     	ldr	x6, [x6]
    1200: f84e03e5     	ldur	x5, [sp, #224]
    1204: f84603e0     	ldur	x0, [sp, #96]
    1208: f84783e1     	ldur	x1, [sp, #120]
    120c: f84e83e2     	ldur	x2, [sp, #232]
    1210: f84e83e3     	ldur	x3, [sp, #232]
    1214: f84f83e4     	ldur	x4, [sp, #248]
    1218: d63f00c0     	blr	x6
    121c: b500eb20     	cbnz	x0, 0x2f80 <_mech_compact_closed_v2+0x2f80>
    1220: f84303fc     	ldur	x28, [sp, #48]
    1224: f84403e1     	ldur	x1, [sp, #64]
    1228: f80703e1     	stur	x1, [sp, #112]
    122c: f84583f8     	ldur	x24, [sp, #88]
    1230: 0a1b02e0     	and	w0, w23, w27
    1234: 52800006     	mov	w6, #0
    1238: 53001c00     	uxtb	w0, w0
    123c: b5000080     	cbnz	x0, 0x124c <_mech_compact_closed_v2+0x124c>
    1240: f940bbe4     	ldr	x4, [sp, #368]
    1244: f84f83ea     	ldur	x10, [sp, #248]
    1248: 14000004     	b	0x1258 <_mech_compact_closed_v2+0x1258>
    124c: f940bbe4     	ldr	x4, [sp, #368]
    1250: f940008a     	ldr	x10, [x4]
    1254: 52800026     	mov	w6, #1
    1258: 0a1a02a0     	and	w0, w21, w26
    125c: 52800001     	mov	w1, #0
    1260: 53001c00     	uxtb	w0, w0
    1264: b50000a0     	cbnz	x0, 0x1278 <_mech_compact_closed_v2+0x1278>
    1268: f940afe0     	ldr	x0, [sp, #344]
    126c: f84f83e3     	ldur	x3, [sp, #248]
    1270: f84803f5     	ldur	x21, [sp, #128]
    1274: 14000005     	b	0x1288 <_mech_compact_closed_v2+0x1288>
    1278: f9400263     	ldr	x3, [x19]
    127c: 52800021     	mov	w1, #1
    1280: f940afe0     	ldr	x0, [sp, #344]
    1284: f84803f5     	ldur	x21, [sp, #128]
    1288: eb15001f     	cmp	x0, x21
    128c: 9a9f17e2     	cset	x2, eq
    1290: f940abe0     	ldr	x0, [sp, #336]
    1294: eb16001f     	cmp	x0, x22
    1298: 9a9f17e0     	cset	x0, eq
    129c: 0a000040     	and	w0, w2, w0
    12a0: 0a1b0042     	and	w2, w2, w27
    12a4: 72001c5f     	tst	w2, #0xff
    12a8: f94087e2     	ldr	x2, [sp, #264]
    12ac: f84903eb     	ldur	x11, [sp, #144]
    12b0: 9a821162     	csel	x2, x11, x2, ne
    12b4: 72001cdf     	tst	w6, #0xff
    12b8: f84f83e5     	ldur	x5, [sp, #248]
    12bc: 9a8210a2     	csel	x2, x5, x2, ne
    12c0: 72001c1f     	tst	w0, #0xff
    12c4: f84c83ee     	ldur	x14, [sp, #200]
    12c8: 9a8211c0     	csel	x0, x14, x2, ne
    12cc: f100081f     	cmp	x0, #2
    12d0: 9a9f17e2     	cset	x2, eq
    12d4: f100001f     	cmp	x0, #0
    12d8: 9a9f17e5     	cset	x5, eq
    12dc: 2a050042     	orr	w2, w2, w5
    12e0: 53001c42     	uxtb	w2, w2
    12e4: b5000ce2     	cbnz	x2, 0x1480 <_mech_compact_closed_v2+0x1480>
    12e8: eb15029f     	cmp	x20, x21
    12ec: 9a9f17e5     	cset	x5, eq
    12f0: eb16033f     	cmp	x25, x22
    12f4: 9a9f17e2     	cset	x2, eq
    12f8: 0a0200a2     	and	w2, w5, w2
    12fc: 0a1a00a5     	and	w5, w5, w26
    1300: 72001cbf     	tst	w5, #0xff
    1304: f94087ef     	ldr	x15, [sp, #264]
    1308: 9a8f1165     	csel	x5, x11, x15, ne
    130c: 72001c3f     	tst	w1, #0xff
    1310: f84f83e1     	ldur	x1, [sp, #248]
    1314: 9a851021     	csel	x1, x1, x5, ne
    1318: 72001c5f     	tst	w2, #0xff
    131c: 9a8111c1     	csel	x1, x14, x1, ne
    1320: f100083f     	cmp	x1, #2
    1324: 9a9f17e2     	cset	x2, eq
    1328: f100003f     	cmp	x1, #0
    132c: 9a9f17e5     	cset	x5, eq
    1330: 2a050042     	orr	w2, w2, w5
    1334: 53001c42     	uxtb	w2, w2
    1338: b5000522     	cbnz	x2, 0x13dc <_mech_compact_closed_v2+0x13dc>
    133c: f84f83ed     	ldur	x13, [sp, #248]
    1340: f84783fb     	ldur	x27, [sp, #120]
    1344: eb1b01bf     	cmp	x13, x27
    1348: 54001202     	b.hs	0x1588 <_mech_compact_closed_v2+0x1588>
    134c: f84f83e2     	ldur	x2, [sp, #248]
    1350: cb0202c3     	sub	x3, x22, x2
    1354: f100087f     	cmp	x3, #2
    1358: 54000222     	b.hs	0x139c <_mech_compact_closed_v2+0x139c>
    135c: eb16005f     	cmp	x2, x22
    1360: 540001a2     	b.hs	0x1394 <_mech_compact_closed_v2+0x1394>
    1364: f100041f     	cmp	x0, #1
    1368: f84f83e3     	ldur	x3, [sp, #248]
    136c: 9a8301a9     	csel	x9, x13, x3, eq
    1370: 8b090c89     	add	x9, x4, x9, lsl #3
    1374: fc627930     	ldr	d16, [x9, x2, lsl #3]
    1378: f100043f     	cmp	x1, #1
    137c: 9a8301aa     	csel	x10, x13, x3, eq
    1380: 8b0a0e6a     	add	x10, x19, x10, lsl #3
    1384: fc627951     	ldr	d17, [x10, x2, lsl #3]
    1388: 1e712a10     	fadd	d16, d16, d17
    138c: 8b0d0f8a     	add	x10, x28, x13, lsl #3
    1390: fc227950     	str	d16, [x10, x2, lsl #3]
    1394: 8b1601ad     	add	x13, x13, x22
    1398: 17ffffeb     	b	0x1344 <_mech_compact_closed_v2+0x1344>
    139c: f100041f     	cmp	x0, #1
    13a0: f84f83ee     	ldur	x14, [sp, #248]
    13a4: 9a8e01ae     	csel	x14, x13, x14, eq
    13a8: 8b0e0c8f     	add	x15, x4, x14, lsl #3
    13ac: d37df04e     	lsl	x14, x2, #3
    13b0: 3cee69f0     	ldr	q16, [x15, x14]
    13b4: f100043f     	cmp	x1, #1
    13b8: f84f83e3     	ldur	x3, [sp, #248]
    13bc: 9a8301af     	csel	x15, x13, x3, eq
    13c0: 8b0f0e6f     	add	x15, x19, x15, lsl #3
    13c4: 3cee69f1     	ldr	q17, [x15, x14]
    13c8: 4e71d610     	fadd.2d	v16, v16, v17
    13cc: 8b0d0f8f     	add	x15, x28, x13, lsl #3
    13d0: 3cae69f0     	str	q16, [x15, x14]
    13d4: 91000842     	add	x2, x2, #2
    13d8: 17ffffde     	b	0x1350 <_mech_compact_closed_v2+0x1350>
    13dc: f84783fb     	ldur	x27, [sp, #120]
    13e0: f84f83e2     	ldur	x2, [sp, #248]
    13e4: f84f83e5     	ldur	x5, [sp, #248]
    13e8: eb1b00bf     	cmp	x5, x27
    13ec: 54000ce2     	b.hs	0x1588 <_mech_compact_closed_v2+0x1588>
    13f0: f100083f     	cmp	x1, #2
    13f4: 54000060     	b.eq	0x1400 <_mech_compact_closed_v2+0x1400>
    13f8: aa0303e7     	mov	x7, x3
    13fc: 14000002     	b	0x1404 <_mech_compact_closed_v2+0x1404>
    1400: f8627a67     	ldr	x7, [x19, x2, lsl #3]
    1404: f84f83e6     	ldur	x6, [sp, #248]
    1408: cb0602c8     	sub	x8, x22, x6
    140c: f100091f     	cmp	x8, #2
    1410: 540001e2     	b.hs	0x144c <_mech_compact_closed_v2+0x144c>
    1414: eb1600df     	cmp	x6, x22
    1418: 54000142     	b.hs	0x1440 <_mech_compact_closed_v2+0x1440>
    141c: f100041f     	cmp	x0, #1
    1420: f84f83e8     	ldur	x8, [sp, #248]
    1424: 9a8800a8     	csel	x8, x5, x8, eq
    1428: 8b080c88     	add	x8, x4, x8, lsl #3
    142c: fc667900     	ldr	d0, [x8, x6, lsl #3]
    1430: 9e6700e1     	fmov	d1, x7
    1434: 1e612800     	fadd	d0, d0, d1
    1438: 8b050f87     	add	x7, x28, x5, lsl #3
    143c: fc2678e0     	str	d0, [x7, x6, lsl #3]
    1440: 8b1600a5     	add	x5, x5, x22
    1444: 91000442     	add	x2, x2, #1
    1448: 17ffffe8     	b	0x13e8 <_mech_compact_closed_v2+0x13e8>
    144c: f100041f     	cmp	x0, #1
    1450: f84f83e8     	ldur	x8, [sp, #248]
    1454: 9a8800a8     	csel	x8, x5, x8, eq
    1458: 8b080c89     	add	x9, x4, x8, lsl #3
    145c: d37df0c8     	lsl	x8, x6, #3
    1460: 3ce86920     	ldr	q0, [x9, x8]
    1464: 9e6700e1     	fmov	d1, x7
    1468: 4e080421     	dup.2d	v1, v1[0]
    146c: 4e61d400     	fadd.2d	v0, v0, v1
    1470: 8b050f89     	add	x9, x28, x5, lsl #3
    1474: 3ca86920     	str	q0, [x9, x8]
    1478: 910008c6     	add	x6, x6, #2
    147c: 17ffffe3     	b	0x1408 <_mech_compact_closed_v2+0x1408>
    1480: f84783fb     	ldur	x27, [sp, #120]
    1484: eb15029f     	cmp	x20, x21
    1488: 9a9f17e5     	cset	x5, eq
    148c: eb16033f     	cmp	x25, x22
    1490: 9a9f17e2     	cset	x2, eq
    1494: 0a0200a2     	and	w2, w5, w2
    1498: 0a1a00a5     	and	w5, w5, w26
    149c: 72001cbf     	tst	w5, #0xff
    14a0: f94087e5     	ldr	x5, [sp, #264]
    14a4: 9a851165     	csel	x5, x11, x5, ne
    14a8: 72001c3f     	tst	w1, #0xff
    14ac: f84f83e1     	ldur	x1, [sp, #248]
    14b0: 9a851021     	csel	x1, x1, x5, ne
    14b4: 72001c5f     	tst	w2, #0xff
    14b8: 9a8111c5     	csel	x5, x14, x1, ne
    14bc: f10008bf     	cmp	x5, #2
    14c0: 9a9f17e1     	cset	x1, eq
    14c4: f10000bf     	cmp	x5, #0
    14c8: 9a9f17e2     	cset	x2, eq
    14cc: 2a020021     	orr	w1, w1, w2
    14d0: 53001c21     	uxtb	w1, w1
    14d4: b5000521     	cbnz	x1, 0x1578 <_mech_compact_closed_v2+0x1578>
    14d8: f84f83e1     	ldur	x1, [sp, #248]
    14dc: f84f83e2     	ldur	x2, [sp, #248]
    14e0: eb1b005f     	cmp	x2, x27
    14e4: 54000522     	b.hs	0x1588 <_mech_compact_closed_v2+0x1588>
    14e8: f100081f     	cmp	x0, #2
    14ec: 54000060     	b.eq	0x14f8 <_mech_compact_closed_v2+0x14f8>
    14f0: aa0a03e6     	mov	x6, x10
    14f4: 14000002     	b	0x14fc <_mech_compact_closed_v2+0x14fc>
    14f8: f8617886     	ldr	x6, [x4, x1, lsl #3]
    14fc: f84f83e3     	ldur	x3, [sp, #248]
    1500: cb0302c7     	sub	x7, x22, x3
    1504: f10008ff     	cmp	x7, #2
    1508: 540001e2     	b.hs	0x1544 <_mech_compact_closed_v2+0x1544>
    150c: eb16007f     	cmp	x3, x22
    1510: 54000142     	b.hs	0x1538 <_mech_compact_closed_v2+0x1538>
    1514: f10004bf     	cmp	x5, #1
    1518: f84f83e7     	ldur	x7, [sp, #248]
    151c: 9a870047     	csel	x7, x2, x7, eq
    1520: 8b070e67     	add	x7, x19, x7, lsl #3
    1524: fc6378e0     	ldr	d0, [x7, x3, lsl #3]
    1528: 9e6700c1     	fmov	d1, x6
    152c: 1e602820     	fadd	d0, d1, d0
    1530: 8b020f86     	add	x6, x28, x2, lsl #3
    1534: fc2378c0     	str	d0, [x6, x3, lsl #3]
    1538: 8b160042     	add	x2, x2, x22
    153c: 91000421     	add	x1, x1, #1
    1540: 17ffffe8     	b	0x14e0 <_mech_compact_closed_v2+0x14e0>
    1544: f10004bf     	cmp	x5, #1
    1548: f84f83e7     	ldur	x7, [sp, #248]
    154c: 9a870047     	csel	x7, x2, x7, eq
    1550: 8b070e68     	add	x8, x19, x7, lsl #3
    1554: d37df067     	lsl	x7, x3, #3
    1558: 3ce76902     	ldr	q2, [x8, x7]
    155c: 9e6700c3     	fmov	d3, x6
    1560: 4e080463     	dup.2d	v3, v3[0]
    1564: 4e62d462     	fadd.2d	v2, v3, v2
    1568: 8b020f88     	add	x8, x28, x2, lsl #3
    156c: 3ca76902     	str	q2, [x8, x7]
    1570: 91000863     	add	x3, x3, #2
    1574: 17ffffe3     	b	0x1500 <_mech_compact_closed_v2+0x1500>
    1578: f84f83ec     	ldur	x12, [sp, #248]
    157c: f84f83ee     	ldur	x14, [sp, #248]
    1580: eb1b019f     	cmp	x12, x27
    1584: 54000d23     	b.lo	0x1728 <_mech_compact_closed_v2+0x1728>
    1588: b5000078     	cbnz	x24, 0x1594 <_mech_compact_closed_v2+0x1594>
    158c: f940a7e1     	ldr	x1, [sp, #328]
    1590: 14000005     	b	0x15a4 <_mech_compact_closed_v2+0x15a4>
    1594: f940030a     	ldr	x10, [x24]
    1598: 9100054a     	add	x10, x10, #1
    159c: f900030a     	str	x10, [x24]
    15a0: f940a7e1     	ldr	x1, [sp, #328]
    15a4: b5000061     	cbnz	x1, 0x15b0 <_mech_compact_closed_v2+0x15b0>
    15a8: f84883e1     	ldur	x1, [sp, #136]
    15ac: 1400000e     	b	0x15e4 <_mech_compact_closed_v2+0x15e4>
    15b0: f940a7e1     	ldr	x1, [sp, #328]
    15b4: f940002e     	ldr	x14, [x1]
    15b8: d10005ce     	sub	x14, x14, #1
    15bc: f900002e     	str	x14, [x1]
    15c0: b400006e     	cbz	x14, 0x15cc <_mech_compact_closed_v2+0x15cc>
    15c4: f84883e1     	ldur	x1, [sp, #136]
    15c8: 14000007     	b	0x15e4 <_mech_compact_closed_v2+0x15e4>
    15cc: 90000002     	adrp	x2, 0x1000 <_mech_compact_closed_v2+0x15cc>
    15d0: f9400042     	ldr	x2, [x2]
    15d4: f84603e0     	ldur	x0, [sp, #96]
    15d8: d63f0040     	blr	x2
    15dc: b500cd20     	cbnz	x0, 0x2f80 <_mech_compact_closed_v2+0x2f80>
    15e0: f84883e1     	ldur	x1, [sp, #136]
    15e4: b4000141     	cbz	x1, 0x160c <_mech_compact_closed_v2+0x160c>
    15e8: f9400020     	ldr	x0, [x1]
    15ec: d1000400     	sub	x0, x0, #1
    15f0: f9000020     	str	x0, [x1]
    15f4: b50000c0     	cbnz	x0, 0x160c <_mech_compact_closed_v2+0x160c>
    15f8: 90000002     	adrp	x2, 0x1000 <_mech_compact_closed_v2+0x15f8>
    15fc: f9400042     	ldr	x2, [x2]
    1600: f84603e0     	ldur	x0, [sp, #96]
    1604: d63f0040     	blr	x2
    1608: b500cbc0     	cbnz	x0, 0x2f80 <_mech_compact_closed_v2+0x2f80>
    160c: f84983e0     	ldur	x0, [sp, #152]
    1610: b4000080     	cbz	x0, 0x1620 <_mech_compact_closed_v2+0x1620>
    1614: f9400001     	ldr	x1, [x0]
    1618: 91000421     	add	x1, x1, #1
    161c: f9000001     	str	x1, [x0]
    1620: b4000098     	cbz	x24, 0x1630 <_mech_compact_closed_v2+0x1630>
    1624: f9400301     	ldr	x1, [x24]
    1628: 91000421     	add	x1, x1, #1
    162c: f9000301     	str	x1, [x24]
    1630: b5000060     	cbnz	x0, 0x163c <_mech_compact_closed_v2+0x163c>
    1634: f80983e0     	stur	x0, [sp, #152]
    1638: 1400000c     	b	0x1668 <_mech_compact_closed_v2+0x1668>
    163c: f9400001     	ldr	x1, [x0]
    1640: d1000421     	sub	x1, x1, #1
    1644: f9000001     	str	x1, [x0]
    1648: f80983e0     	stur	x0, [sp, #152]
    164c: b50000e1     	cbnz	x1, 0x1668 <_mech_compact_closed_v2+0x1668>
    1650: 90000002     	adrp	x2, 0x1000 <_mech_compact_closed_v2+0x1650>
    1654: f9400042     	ldr	x2, [x2]
    1658: f84603e0     	ldur	x0, [sp, #96]
    165c: f84983e1     	ldur	x1, [sp, #152]
    1660: d63f0040     	blr	x2
    1664: b500c760     	cbnz	x0, 0x2f50 <_mech_compact_closed_v2+0x2f50>
    1668: b5000098     	cbnz	x24, 0x1678 <_mech_compact_closed_v2+0x1678>
    166c: f84683e2     	ldur	x2, [sp, #104]
    1670: f84a83ed     	ldur	x13, [sp, #168]
    1674: 14000010     	b	0x16b4 <_mech_compact_closed_v2+0x16b4>
    1678: f9400300     	ldr	x0, [x24]
    167c: d1000400     	sub	x0, x0, #1
    1680: f9000300     	str	x0, [x24]
    1684: b4000080     	cbz	x0, 0x1694 <_mech_compact_closed_v2+0x1694>
    1688: f84683e2     	ldur	x2, [sp, #104]
    168c: f84a83ed     	ldur	x13, [sp, #168]
    1690: 14000009     	b	0x16b4 <_mech_compact_closed_v2+0x16b4>
    1694: 90000002     	adrp	x2, 0x1000 <_mech_compact_closed_v2+0x1694>
    1698: f9400042     	ldr	x2, [x2]
    169c: f84603e0     	ldur	x0, [sp, #96]
    16a0: aa1803e1     	mov	x1, x24
    16a4: d63f0040     	blr	x2
    16a8: b500c580     	cbnz	x0, 0x2f58 <_mech_compact_closed_v2+0x2f58>
    16ac: f84683e2     	ldur	x2, [sp, #104]
    16b0: f84a83ed     	ldur	x13, [sp, #168]
    16b4: f900004d     	str	x13, [x2]
    16b8: f84b03e0     	ldur	x0, [sp, #176]
    16bc: f9000440     	str	x0, [x2, #8]
    16c0: f84a03e0     	ldur	x0, [sp, #160]
    16c4: f9000840     	str	x0, [x2, #16]
    16c8: f84c03e0     	ldur	x0, [sp, #192]
    16cc: f9000c40     	str	x0, [x2, #24]
    16d0: f84b83ef     	ldur	x15, [sp, #184]
    16d4: f900104f     	str	x15, [x2, #32]
    16d8: f84983e0     	ldur	x0, [sp, #152]
    16dc: f9001440     	str	x0, [x2, #40]
    16e0: f900185c     	str	x28, [x2, #48]
    16e4: f9001c5b     	str	x27, [x2, #56]
    16e8: f84703e6     	ldur	x6, [sp, #112]
    16ec: f9002046     	str	x6, [x2, #64]
    16f0: f9002455     	str	x21, [x2, #72]
    16f4: f9002856     	str	x22, [x2, #80]
    16f8: f9002c58     	str	x24, [x2, #88]
    16fc: f84f83e1     	ldur	x1, [sp, #248]
    1700: aa0103e0     	mov	x0, x1
    1704: 910703ff     	add	sp, sp, #448
    1708: 6cc127e8     	ldp	d8, d9, [sp], #16
    170c: a8c153f3     	ldp	x19, x20, [sp], #16
    1710: a8c15bf5     	ldp	x21, x22, [sp], #16
    1714: a8c163f7     	ldp	x23, x24, [sp], #16
    1718: a8c16bf9     	ldp	x25, x26, [sp], #16
    171c: a8c173fb     	ldp	x27, x28, [sp], #16
    1720: a8c17bfd     	ldp	x29, x30, [sp], #16
    1724: d65f0fff     	retab
    1728: f84883e1     	ldur	x1, [sp, #136]
    172c: f84683e2     	ldur	x2, [sp, #104]
    1730: f84703e6     	ldur	x6, [sp, #112]
    1734: f84a83ed     	ldur	x13, [sp, #168]
    1738: f84b83ef     	ldur	x15, [sp, #184]
    173c: f100081f     	cmp	x0, #2
    1740: 54000060     	b.eq	0x174c <_mech_compact_closed_v2+0x174c>
    1744: aa0a03e7     	mov	x7, x10
    1748: 14000002     	b	0x1750 <_mech_compact_closed_v2+0x1750>
    174c: f86e7887     	ldr	x7, [x4, x14, lsl #3]
    1750: f10008bf     	cmp	x5, #2
    1754: 54000060     	b.eq	0x1760 <_mech_compact_closed_v2+0x1760>
    1758: aa0303eb     	mov	x11, x3
    175c: 14000002     	b	0x1764 <_mech_compact_closed_v2+0x1764>
    1760: f86e7a6b     	ldr	x11, [x19, x14, lsl #3]
    1764: f84f83e8     	ldur	x8, [sp, #248]
    1768: cb0802c9     	sub	x9, x22, x8
    176c: f100093f     	cmp	x9, #2
    1770: 54000202     	b.hs	0x17b0 <_mech_compact_closed_v2+0x17b0>
    1774: eb16011f     	cmp	x8, x22
    1778: 540000c2     	b.hs	0x1790 <_mech_compact_closed_v2+0x1790>
    177c: 9e6700f5     	fmov	d21, x7
    1780: 9e670176     	fmov	d22, x11
    1784: 1e762ab5     	fadd	d21, d21, d22
    1788: 8b0c0f87     	add	x7, x28, x12, lsl #3
    178c: fc2878f5     	str	d21, [x7, x8, lsl #3]
    1790: 8b16018c     	add	x12, x12, x22
    1794: 910005ce     	add	x14, x14, #1
    1798: f80683e2     	stur	x2, [sp, #104]
    179c: f80703e6     	stur	x6, [sp, #112]
    17a0: f80883e1     	stur	x1, [sp, #136]
    17a4: f80a83ed     	stur	x13, [sp, #168]
    17a8: f80b83ef     	stur	x15, [sp, #184]
    17ac: 17ffff75     	b	0x1580 <_mech_compact_closed_v2+0x1580>
    17b0: 9e6700f8     	fmov	d24, x7
    17b4: 4e080718     	dup.2d	v24, v24[0]
    17b8: 9e670179     	fmov	d25, x11
    17bc: 4e080739     	dup.2d	v25, v25[0]
    17c0: 4e79d718     	fadd.2d	v24, v24, v25
    17c4: 8b0c0f89     	add	x9, x28, x12, lsl #3
    17c8: d37df119     	lsl	x25, x8, #3
    17cc: 3cb96938     	str	q24, [x9, x25]
    17d0: 91000908     	add	x8, x8, #2
    17d4: 17ffffe5     	b	0x1768 <_mech_compact_closed_v2+0x1768>
    17d8: f84683e2     	ldur	x2, [sp, #104]
    17dc: f940bbe4     	ldr	x4, [sp, #368]
    17e0: f84903eb     	ldur	x11, [sp, #144]
    17e4: f940b7ec     	ldr	x12, [sp, #360]
    17e8: f84a83ed     	ldur	x13, [sp, #168]
    17ec: f84c83ee     	ldur	x14, [sp, #200]
    17f0: f84b83ef     	ldur	x15, [sp, #184]
    17f4: cb060007     	sub	x7, x0, x6
    17f8: f10010ff     	cmp	x7, #4
    17fc: 54000f42     	b.hs	0x19e4 <_mech_compact_closed_v2+0x19e4>
    1800: f10008ff     	cmp	x7, #2
    1804: 540006a2     	b.hs	0x18d8 <_mech_compact_closed_v2+0x18d8>
    1808: f84f83e7     	ldur	x7, [sp, #248]
    180c: eb1900ff     	cmp	x7, x25
    1810: 54000143     	b.lo	0x1838 <_mech_compact_closed_v2+0x1838>
    1814: 910004c6     	add	x6, x6, #1
    1818: f80683e2     	stur	x2, [sp, #104]
    181c: f80903eb     	stur	x11, [sp, #144]
    1820: f80a83ed     	stur	x13, [sp, #168]
    1824: f80b83ef     	stur	x15, [sp, #184]
    1828: f80c83ee     	stur	x14, [sp, #200]
    182c: f900b7ec     	str	x12, [sp, #360]
    1830: f900bbe4     	str	x4, [sp, #368]
    1834: 17fffdcd     	b	0xf68 <_mech_compact_closed_v2+0xf68>
    1838: cb070328     	sub	x8, x25, x7
    183c: f100091f     	cmp	x8, #2
    1840: 54000262     	b.hs	0x188c <_mech_compact_closed_v2+0x188c>
    1844: f84f83e8     	ldur	x8, [sp, #248]
    1848: 4eb71ef3     	mov.16b	v19, v23
    184c: eb15011f     	cmp	x8, x21
    1850: 540000a3     	b.lo	0x1864 <_mech_compact_closed_v2+0x1864>
    1854: 9b191cc8     	madd	x8, x6, x25, x7
    1858: fc287a73     	str	d19, [x19, x8, lsl #3]
    185c: 910004e7     	add	x7, x7, #1
    1860: 17ffffeb     	b	0x180c <_mech_compact_closed_v2+0x180c>
    1864: 8b070ee9     	add	x9, x23, x7, lsl #3
    1868: 9b037d0a     	mul	x10, x8, x3
    186c: fc6a6920     	ldr	d0, [x9, x10]
    1870: 8b060ec9     	add	x9, x22, x6, lsl #3
    1874: 9b057d0a     	mul	x10, x8, x5
    1878: fc6a6921     	ldr	d1, [x9, x10]
    187c: 91000508     	add	x8, x8, #1
    1880: 1e600820     	fmul	d0, d1, d0
    1884: 1e602a73     	fadd	d19, d19, d0
    1888: 17fffff1     	b	0x184c <_mech_compact_closed_v2+0x184c>
    188c: f84f83e8     	ldur	x8, [sp, #248]
    1890: 4eb81f00     	mov.16b	v0, v24
    1894: eb15011f     	cmp	x8, x21
    1898: 540000c3     	b.lo	0x18b0 <_mech_compact_closed_v2+0x18b0>
    189c: 9b191cc8     	madd	x8, x6, x25, x7
    18a0: d37df108     	lsl	x8, x8, #3
    18a4: 3ca86a60     	str	q0, [x19, x8]
    18a8: 910008e7     	add	x7, x7, #2
    18ac: 17ffffd8     	b	0x180c <_mech_compact_closed_v2+0x180c>
    18b0: 8b070ee9     	add	x9, x23, x7, lsl #3
    18b4: 9b037d0a     	mul	x10, x8, x3
    18b8: 3cea6921     	ldr	q1, [x9, x10]
    18bc: 8b060ec9     	add	x9, x22, x6, lsl #3
    18c0: 9b052509     	madd	x9, x8, x5, x9
    18c4: 91000508     	add	x8, x8, #1
    18c8: 4d40cd22     	ld1r.2d	{ v2 }, [x9]
    18cc: 6e61dc41     	fmul.2d	v1, v2, v1
    18d0: 4e61d400     	fadd.2d	v0, v0, v1
    18d4: 17fffff0     	b	0x1894 <_mech_compact_closed_v2+0x1894>
    18d8: f84f83e7     	ldur	x7, [sp, #248]
    18dc: eb1900ff     	cmp	x7, x25
    18e0: 54000143     	b.lo	0x1908 <_mech_compact_closed_v2+0x1908>
    18e4: 910008c6     	add	x6, x6, #2
    18e8: f80683e2     	stur	x2, [sp, #104]
    18ec: f80903eb     	stur	x11, [sp, #144]
    18f0: f80a83ed     	stur	x13, [sp, #168]
    18f4: f80b83ef     	stur	x15, [sp, #184]
    18f8: f80c83ee     	stur	x14, [sp, #200]
    18fc: f900b7ec     	str	x12, [sp, #360]
    1900: f900bbe4     	str	x4, [sp, #368]
    1904: 17fffd99     	b	0xf68 <_mech_compact_closed_v2+0xf68>
    1908: cb070328     	sub	x8, x25, x7
    190c: f100091f     	cmp	x8, #2
    1910: 54000342     	b.hs	0x1978 <_mech_compact_closed_v2+0x1978>
    1914: f84f83e8     	ldur	x8, [sp, #248]
    1918: 4eb71ee0     	mov.16b	v0, v23
    191c: 4eb71ee1     	mov.16b	v1, v23
    1920: eb15011f     	cmp	x8, x21
    1924: 540000e3     	b.lo	0x1940 <_mech_compact_closed_v2+0x1940>
    1928: 9b191cc8     	madd	x8, x6, x25, x7
    192c: fc287a61     	str	d1, [x19, x8, lsl #3]
    1930: 8b190108     	add	x8, x8, x25
    1934: fc287a60     	str	d0, [x19, x8, lsl #3]
    1938: 910004e7     	add	x7, x7, #1
    193c: 17ffffe8     	b	0x18dc <_mech_compact_closed_v2+0x18dc>
    1940: 8b070ee9     	add	x9, x23, x7, lsl #3
    1944: 9b037d0a     	mul	x10, x8, x3
    1948: fc6a6922     	ldr	d2, [x9, x10]
    194c: 8b060ec9     	add	x9, x22, x6, lsl #3
    1950: 9b057d0a     	mul	x10, x8, x5
    1954: fc6a6923     	ldr	d3, [x9, x10]
    1958: 91002129     	add	x9, x9, #8
    195c: fc6a6924     	ldr	d4, [x9, x10]
    1960: 91000508     	add	x8, x8, #1
    1964: 1e620863     	fmul	d3, d3, d2
    1968: 1e632821     	fadd	d1, d1, d3
    196c: 1e620882     	fmul	d2, d4, d2
    1970: 1e622800     	fadd	d0, d0, d2
    1974: 17ffffeb     	b	0x1920 <_mech_compact_closed_v2+0x1920>
    1978: f84f83e8     	ldur	x8, [sp, #248]
    197c: 4eb81f10     	mov.16b	v16, v24
    1980: 4eb81f11     	mov.16b	v17, v24
    1984: eb15011f     	cmp	x8, x21
    1988: 54000123     	b.lo	0x19ac <_mech_compact_closed_v2+0x19ac>
    198c: 9b191cc8     	madd	x8, x6, x25, x7
    1990: d37df109     	lsl	x9, x8, #3
    1994: 3ca96a71     	str	q17, [x19, x9]
    1998: 8b190108     	add	x8, x8, x25
    199c: d37df108     	lsl	x8, x8, #3
    19a0: 3ca86a70     	str	q16, [x19, x8]
    19a4: 910008e7     	add	x7, x7, #2
    19a8: 17ffffcd     	b	0x18dc <_mech_compact_closed_v2+0x18dc>
    19ac: 8b070ee9     	add	x9, x23, x7, lsl #3
    19b0: 9b037d0a     	mul	x10, x8, x3
    19b4: 3cea6925     	ldr	q5, [x9, x10]
    19b8: 8b060ec9     	add	x9, x22, x6, lsl #3
    19bc: 9b052509     	madd	x9, x8, x5, x9
    19c0: 9100212a     	add	x10, x9, #8
    19c4: 91000508     	add	x8, x8, #1
    19c8: 4d40cd26     	ld1r.2d	{ v6 }, [x9]
    19cc: 6e65dcc6     	fmul.2d	v6, v6, v5
    19d0: 4e66d631     	fadd.2d	v17, v17, v6
    19d4: 4d40cd46     	ld1r.2d	{ v6 }, [x10]
    19d8: 6e65dcc5     	fmul.2d	v5, v6, v5
    19dc: 4e65d610     	fadd.2d	v16, v16, v5
    19e0: 17ffffe9     	b	0x1984 <_mech_compact_closed_v2+0x1984>
    19e4: f84f83e7     	ldur	x7, [sp, #248]
    19e8: eb1900ff     	cmp	x7, x25
    19ec: 54000143     	b.lo	0x1a14 <_mech_compact_closed_v2+0x1a14>
    19f0: 910010c6     	add	x6, x6, #4
    19f4: f80683e2     	stur	x2, [sp, #104]
    19f8: f80903eb     	stur	x11, [sp, #144]
    19fc: f80a83ed     	stur	x13, [sp, #168]
    1a00: f80b83ef     	stur	x15, [sp, #184]
    1a04: f80c83ee     	stur	x14, [sp, #200]
    1a08: f900b7ec     	str	x12, [sp, #360]
    1a0c: f900bbe4     	str	x4, [sp, #368]
    1a10: 17fffd56     	b	0xf68 <_mech_compact_closed_v2+0xf68>
    1a14: cb07032a     	sub	x10, x25, x7
    1a18: f100095f     	cmp	x10, #2
    1a1c: 54000502     	b.hs	0x1abc <_mech_compact_closed_v2+0x1abc>
    1a20: f84f83e8     	ldur	x8, [sp, #248]
    1a24: 4eb71ee0     	mov.16b	v0, v23
    1a28: 4eb71ee1     	mov.16b	v1, v23
    1a2c: 4eb71ee2     	mov.16b	v2, v23
    1a30: 4eb71ee3     	mov.16b	v3, v23
    1a34: eb15011f     	cmp	x8, x21
    1a38: 54000163     	b.lo	0x1a64 <_mech_compact_closed_v2+0x1a64>
    1a3c: 9b191cc8     	madd	x8, x6, x25, x7
    1a40: fc287a63     	str	d3, [x19, x8, lsl #3]
    1a44: 8b190108     	add	x8, x8, x25
    1a48: fc287a62     	str	d2, [x19, x8, lsl #3]
    1a4c: 8b190108     	add	x8, x8, x25
    1a50: fc287a61     	str	d1, [x19, x8, lsl #3]
    1a54: 8b190108     	add	x8, x8, x25
    1a58: fc287a60     	str	d0, [x19, x8, lsl #3]
    1a5c: 910004e7     	add	x7, x7, #1
    1a60: 17ffffe2     	b	0x19e8 <_mech_compact_closed_v2+0x19e8>
    1a64: 8b070ee9     	add	x9, x23, x7, lsl #3
    1a68: 9b037d0a     	mul	x10, x8, x3
    1a6c: fc6a6934     	ldr	d20, [x9, x10]
    1a70: 8b060eca     	add	x10, x22, x6, lsl #3
    1a74: 9b057d1a     	mul	x26, x8, x5
    1a78: fc7a6955     	ldr	d21, [x10, x26]
    1a7c: 91002149     	add	x9, x10, #8
    1a80: fc7a6936     	ldr	d22, [x9, x26]
    1a84: 91004149     	add	x9, x10, #16
    1a88: fc7a6939     	ldr	d25, [x9, x26]
    1a8c: 91006149     	add	x9, x10, #24
    1a90: fc7a693a     	ldr	d26, [x9, x26]
    1a94: 91000508     	add	x8, x8, #1
    1a98: 1e740ab5     	fmul	d21, d21, d20
    1a9c: 1e752863     	fadd	d3, d3, d21
    1aa0: 1e740ad5     	fmul	d21, d22, d20
    1aa4: 1e752842     	fadd	d2, d2, d21
    1aa8: 1e740b35     	fmul	d21, d25, d20
    1aac: 1e752821     	fadd	d1, d1, d21
    1ab0: 1e740b54     	fmul	d20, d26, d20
    1ab4: 1e742800     	fadd	d0, d0, d20
    1ab8: 17ffffdf     	b	0x1a34 <_mech_compact_closed_v2+0x1a34>
    1abc: f84f83e8     	ldur	x8, [sp, #248]
    1ac0: 4eb81f07     	mov.16b	v7, v24
    1ac4: 4eb81f10     	mov.16b	v16, v24
    1ac8: 4eb81f11     	mov.16b	v17, v24
    1acc: 4eb81f12     	mov.16b	v18, v24
    1ad0: eb15011f     	cmp	x8, x21
    1ad4: 540001e3     	b.lo	0x1b10 <_mech_compact_closed_v2+0x1b10>
    1ad8: 9b191cc8     	madd	x8, x6, x25, x7
    1adc: d37df109     	lsl	x9, x8, #3
    1ae0: 3ca96a67     	str	q7, [x19, x9]
    1ae4: 8b190108     	add	x8, x8, x25
    1ae8: d37df109     	lsl	x9, x8, #3
    1aec: 3ca96a72     	str	q18, [x19, x9]
    1af0: 8b190108     	add	x8, x8, x25
    1af4: d37df109     	lsl	x9, x8, #3
    1af8: 3ca96a71     	str	q17, [x19, x9]
    1afc: 8b190108     	add	x8, x8, x25
    1b00: d37df108     	lsl	x8, x8, #3
    1b04: 3ca86a70     	str	q16, [x19, x8]
    1b08: 910008e7     	add	x7, x7, #2
    1b0c: 17ffffb7     	b	0x19e8 <_mech_compact_closed_v2+0x19e8>
    1b10: 8b070ee9     	add	x9, x23, x7, lsl #3
    1b14: 9b037d0a     	mul	x10, x8, x3
    1b18: 3cea693d     	ldr	q29, [x9, x10]
    1b1c: 8b060ec9     	add	x9, x22, x6, lsl #3
    1b20: 9b052509     	madd	x9, x8, x5, x9
    1b24: 9100213b     	add	x27, x9, #8
    1b28: 9100413a     	add	x26, x9, #16
    1b2c: 9100612a     	add	x10, x9, #24
    1b30: 91000508     	add	x8, x8, #1
    1b34: 4d40cd3e     	ld1r.2d	{ v30 }, [x9]
    1b38: 6e7ddfde     	fmul.2d	v30, v30, v29
    1b3c: 4e7ed4e7     	fadd.2d	v7, v7, v30
    1b40: 4d40cf7e     	ld1r.2d	{ v30 }, [x27]
    1b44: 6e7ddfde     	fmul.2d	v30, v30, v29
    1b48: 4e7ed652     	fadd.2d	v18, v18, v30
    1b4c: 4d40cf5e     	ld1r.2d	{ v30 }, [x26]
    1b50: 6e7ddfde     	fmul.2d	v30, v30, v29
    1b54: 4e7ed631     	fadd.2d	v17, v17, v30
    1b58: 4d40cd5e     	ld1r.2d	{ v30 }, [x10]
    1b5c: 6e7ddfdd     	fmul.2d	v29, v30, v29
    1b60: 4e7dd610     	fadd.2d	v16, v16, v29
    1b64: 17ffffdb     	b	0x1ad0 <_mech_compact_closed_v2+0x1ad0>
    1b68: f84683e2     	ldur	x2, [sp, #104]
    1b6c: f940bbe4     	ldr	x4, [sp, #368]
    1b70: f940a3ea     	ldr	x10, [sp, #320]
    1b74: f84903eb     	ldur	x11, [sp, #144]
    1b78: f940b7ec     	ldr	x12, [sp, #360]
    1b7c: f84a83ed     	ldur	x13, [sp, #168]
    1b80: f84c83ee     	ldur	x14, [sp, #200]
    1b84: f84b83ef     	ldur	x15, [sp, #184]
    1b88: f80983e0     	stur	x0, [sp, #152]
    1b8c: f1000b9f     	cmp	x28, #2
    1b90: 54000060     	b.eq	0x1b9c <_mech_compact_closed_v2+0x1b9c>
    1b94: aa0803e0     	mov	x0, x8
    1b98: 14000002     	b	0x1ba0 <_mech_compact_closed_v2+0x1ba0>
    1b9c: f86678a0     	ldr	x0, [x5, x6, lsl #3]
    1ba0: f100087f     	cmp	x3, #2
    1ba4: 54000060     	b.eq	0x1bb0 <_mech_compact_closed_v2+0x1bb0>
    1ba8: aa0103fb     	mov	x27, x1
    1bac: 14000002     	b	0x1bb4 <_mech_compact_closed_v2+0x1bb4>
    1bb0: f8667b1b     	ldr	x27, [x24, x6, lsl #3]
    1bb4: f84f83fa     	ldur	x26, [sp, #248]
    1bb8: cb1a01e9     	sub	x9, x15, x26
    1bbc: f100093f     	cmp	x9, #2
    1bc0: 540002a2     	b.hs	0x1c14 <_mech_compact_closed_v2+0x1c14>
    1bc4: eb0f035f     	cmp	x26, x15
    1bc8: 540000c2     	b.hs	0x1be0 <_mech_compact_closed_v2+0x1be0>
    1bcc: 9e670000     	fmov	d0, x0
    1bd0: 9e670361     	fmov	d1, x27
    1bd4: 1e612800     	fadd	d0, d0, d1
    1bd8: 8b130da0     	add	x0, x13, x19, lsl #3
    1bdc: fc3a7800     	str	d0, [x0, x26, lsl #3]
    1be0: 8b0f0273     	add	x19, x19, x15
    1be4: 910004c6     	add	x6, x6, #1
    1be8: f900bbe4     	str	x4, [sp, #368]
    1bec: f900b7ec     	str	x12, [sp, #360]
    1bf0: f900a3ea     	str	x10, [sp, #320]
    1bf4: f80c83ee     	stur	x14, [sp, #200]
    1bf8: f80b83ef     	stur	x15, [sp, #184]
    1bfc: f80a83ed     	stur	x13, [sp, #168]
    1c00: f80903eb     	stur	x11, [sp, #144]
    1c04: f80683e2     	stur	x2, [sp, #104]
    1c08: f84b03e2     	ldur	x2, [sp, #176]
    1c0c: f84983e0     	ldur	x0, [sp, #152]
    1c10: 17fffc17     	b	0xc6c <_mech_compact_closed_v2+0xc6c>
    1c14: 9e670000     	fmov	d0, x0
    1c18: 4e080400     	dup.2d	v0, v0[0]
    1c1c: 9e670361     	fmov	d1, x27
    1c20: 4e080421     	dup.2d	v1, v1[0]
    1c24: 4e61d400     	fadd.2d	v0, v0, v1
    1c28: 8b130da9     	add	x9, x13, x19, lsl #3
    1c2c: d37df347     	lsl	x7, x26, #3
    1c30: 3ca76920     	str	q0, [x9, x7]
    1c34: 91000b5a     	add	x26, x26, #2
    1c38: 17ffffe0     	b	0x1bb8 <_mech_compact_closed_v2+0x1bb8>
    1c3c: f80d03e1     	stur	x1, [sp, #208]
    1c40: f940b7ec     	ldr	x12, [sp, #360]
    1c44: f940a3ea     	ldr	x10, [sp, #320]
    1c48: f940d3e8     	ldr	x8, [sp, #416]
    1c4c: f940d7e5     	ldr	x5, [sp, #424]
    1c50: f940bbe4     	ldr	x4, [sp, #368]
    1c54: f84683e2     	ldur	x2, [sp, #104]
    1c58: f940bfe1     	ldr	x1, [sp, #376]
    1c5c: cb0e0120     	sub	x0, x9, x14
    1c60: f100101f     	cmp	x0, #4
    1c64: 54000fc2     	b.hs	0x1e5c <_mech_compact_closed_v2+0x1e5c>
    1c68: f100081f     	cmp	x0, #2
    1c6c: 540006e2     	b.hs	0x1d48 <_mech_compact_closed_v2+0x1d48>
    1c70: f84f83ed     	ldur	x13, [sp, #248]
    1c74: eb1301bf     	cmp	x13, x19
    1c78: 54000163     	b.lo	0x1ca4 <_mech_compact_closed_v2+0x1ca4>
    1c7c: 910005ce     	add	x14, x14, #1
    1c80: f900d7e5     	str	x5, [sp, #424]
    1c84: f900d3e8     	str	x8, [sp, #416]
    1c88: f900bfe1     	str	x1, [sp, #376]
    1c8c: f900bbe4     	str	x4, [sp, #368]
    1c90: f900b7ec     	str	x12, [sp, #360]
    1c94: f900a3ea     	str	x10, [sp, #320]
    1c98: f80683e2     	stur	x2, [sp, #104]
    1c9c: f84d03e1     	ldur	x1, [sp, #208]
    1ca0: 17fffa5a     	b	0x608 <_mech_compact_closed_v2+0x608>
    1ca4: cb0d0260     	sub	x0, x19, x13
    1ca8: f100081f     	cmp	x0, #2
    1cac: 54000262     	b.hs	0x1cf8 <_mech_compact_closed_v2+0x1cf8>
    1cb0: f84f83e0     	ldur	x0, [sp, #248]
    1cb4: 4ebb1f70     	mov.16b	v16, v27
    1cb8: eb14001f     	cmp	x0, x20
    1cbc: 540000a3     	b.lo	0x1cd0 <_mech_compact_closed_v2+0x1cd0>
    1cc0: 9b1335c3     	madd	x3, x14, x19, x13
    1cc4: fc237b10     	str	d16, [x24, x3, lsl #3]
    1cc8: 910005ad     	add	x13, x13, #1
    1ccc: 17ffffea     	b	0x1c74 <_mech_compact_closed_v2+0x1c74>
    1cd0: 8b0d0f83     	add	x3, x28, x13, lsl #3
    1cd4: 9b0b7c06     	mul	x6, x0, x11
    1cd8: fc666863     	ldr	d3, [x3, x6]
    1cdc: 9b147dc3     	mul	x3, x14, x20
    1ce0: 8b030ec3     	add	x3, x22, x3, lsl #3
    1ce4: fc607864     	ldr	d4, [x3, x0, lsl #3]
    1ce8: 91000400     	add	x0, x0, #1
    1cec: 1e630883     	fmul	d3, d4, d3
    1cf0: 1e632a10     	fadd	d16, d16, d3
    1cf4: 17fffff1     	b	0x1cb8 <_mech_compact_closed_v2+0x1cb8>
    1cf8: f84f83e0     	ldur	x0, [sp, #248]
    1cfc: 4ebc1f98     	mov.16b	v24, v28
    1d00: eb14001f     	cmp	x0, x20
    1d04: 540000c3     	b.lo	0x1d1c <_mech_compact_closed_v2+0x1d1c>
    1d08: 9b1335c7     	madd	x7, x14, x19, x13
    1d0c: d37df0e7     	lsl	x7, x7, #3
    1d10: 3ca76b18     	str	q24, [x24, x7]
    1d14: 910009ad     	add	x13, x13, #2
    1d18: 17ffffd7     	b	0x1c74 <_mech_compact_closed_v2+0x1c74>
    1d1c: 8b0d0f8f     	add	x15, x28, x13, lsl #3
    1d20: 9b0b7c03     	mul	x3, x0, x11
    1d24: 3ce369f0     	ldr	q16, [x15, x3]
    1d28: 9b147dcf     	mul	x15, x14, x20
    1d2c: 8b0f0ecf     	add	x15, x22, x15, lsl #3
    1d30: 8b000def     	add	x15, x15, x0, lsl #3
    1d34: 91000400     	add	x0, x0, #1
    1d38: 4d40cdf1     	ld1r.2d	{ v17 }, [x15]
    1d3c: 6e70de30     	fmul.2d	v16, v17, v16
    1d40: 4e70d718     	fadd.2d	v24, v24, v16
    1d44: 17ffffef     	b	0x1d00 <_mech_compact_closed_v2+0x1d00>
    1d48: f84f83ed     	ldur	x13, [sp, #248]
    1d4c: eb1301bf     	cmp	x13, x19
    1d50: 54000163     	b.lo	0x1d7c <_mech_compact_closed_v2+0x1d7c>
    1d54: 910009ce     	add	x14, x14, #2
    1d58: f900d7e5     	str	x5, [sp, #424]
    1d5c: f900d3e8     	str	x8, [sp, #416]
    1d60: f900bfe1     	str	x1, [sp, #376]
    1d64: f900bbe4     	str	x4, [sp, #368]
    1d68: f900b7ec     	str	x12, [sp, #360]
    1d6c: f900a3ea     	str	x10, [sp, #320]
    1d70: f80683e2     	stur	x2, [sp, #104]
    1d74: f84d03e1     	ldur	x1, [sp, #208]
    1d78: 17fffa24     	b	0x608 <_mech_compact_closed_v2+0x608>
    1d7c: cb0d026f     	sub	x15, x19, x13
    1d80: f10009ff     	cmp	x15, #2
    1d84: 54000342     	b.hs	0x1dec <_mech_compact_closed_v2+0x1dec>
    1d88: f84f83e0     	ldur	x0, [sp, #248]
    1d8c: 4ebb1f60     	mov.16b	v0, v27
    1d90: 4ebb1f61     	mov.16b	v1, v27
    1d94: eb14001f     	cmp	x0, x20
    1d98: 540000e3     	b.lo	0x1db4 <_mech_compact_closed_v2+0x1db4>
    1d9c: 9b1335c0     	madd	x0, x14, x19, x13
    1da0: fc207b01     	str	d1, [x24, x0, lsl #3]
    1da4: 8b130000     	add	x0, x0, x19
    1da8: fc207b00     	str	d0, [x24, x0, lsl #3]
    1dac: 910005ad     	add	x13, x13, #1
    1db0: 17ffffe7     	b	0x1d4c <_mech_compact_closed_v2+0x1d4c>
    1db4: 8b0d0f83     	add	x3, x28, x13, lsl #3
    1db8: 9b0b7c06     	mul	x6, x0, x11
    1dbc: fc666876     	ldr	d22, [x3, x6]
    1dc0: 9b147dc3     	mul	x3, x14, x20
    1dc4: 8b030ec3     	add	x3, x22, x3, lsl #3
    1dc8: 8b000c66     	add	x6, x3, x0, lsl #3
    1dcc: fc607878     	ldr	d24, [x3, x0, lsl #3]
    1dd0: fc7478d7     	ldr	d23, [x6, x20, lsl #3]
    1dd4: 91000400     	add	x0, x0, #1
    1dd8: 1e760b18     	fmul	d24, d24, d22
    1ddc: 1e782821     	fadd	d1, d1, d24
    1de0: 1e760af6     	fmul	d22, d23, d22
    1de4: 1e762800     	fadd	d0, d0, d22
    1de8: 17ffffeb     	b	0x1d94 <_mech_compact_closed_v2+0x1d94>
    1dec: f84f83e0     	ldur	x0, [sp, #248]
    1df0: 4ebc1f84     	mov.16b	v4, v28
    1df4: 4ebc1f85     	mov.16b	v5, v28
    1df8: eb14001f     	cmp	x0, x20
    1dfc: 54000123     	b.lo	0x1e20 <_mech_compact_closed_v2+0x1e20>
    1e00: 9b1335c0     	madd	x0, x14, x19, x13
    1e04: d37df003     	lsl	x3, x0, #3
    1e08: 3ca36b04     	str	q4, [x24, x3]
    1e0c: 8b130000     	add	x0, x0, x19
    1e10: d37df000     	lsl	x0, x0, #3
    1e14: 3ca06b05     	str	q5, [x24, x0]
    1e18: 910009ad     	add	x13, x13, #2
    1e1c: 17ffffcc     	b	0x1d4c <_mech_compact_closed_v2+0x1d4c>
    1e20: 8b0d0f83     	add	x3, x28, x13, lsl #3
    1e24: 9b0b7c06     	mul	x6, x0, x11
    1e28: 3ce6687d     	ldr	q29, [x3, x6]
    1e2c: 9b147dc3     	mul	x3, x14, x20
    1e30: 8b030ec3     	add	x3, x22, x3, lsl #3
    1e34: 8b000c66     	add	x6, x3, x0, lsl #3
    1e38: 8b140cc3     	add	x3, x6, x20, lsl #3
    1e3c: 91000400     	add	x0, x0, #1
    1e40: 4d40ccde     	ld1r.2d	{ v30 }, [x6]
    1e44: 6e7ddfde     	fmul.2d	v30, v30, v29
    1e48: 4e7ed484     	fadd.2d	v4, v4, v30
    1e4c: 4d40cc7e     	ld1r.2d	{ v30 }, [x3]
    1e50: 6e7ddfdd     	fmul.2d	v29, v30, v29
    1e54: 4e7dd4a5     	fadd.2d	v5, v5, v29
    1e58: 17ffffe8     	b	0x1df8 <_mech_compact_closed_v2+0x1df8>
    1e5c: f84f83ed     	ldur	x13, [sp, #248]
    1e60: eb1301bf     	cmp	x13, x19
    1e64: 54000163     	b.lo	0x1e90 <_mech_compact_closed_v2+0x1e90>
    1e68: 910011ce     	add	x14, x14, #4
    1e6c: f900d7e5     	str	x5, [sp, #424]
    1e70: f900d3e8     	str	x8, [sp, #416]
    1e74: f900bfe1     	str	x1, [sp, #376]
    1e78: f900bbe4     	str	x4, [sp, #368]
    1e7c: f900b7ec     	str	x12, [sp, #360]
    1e80: f900a3ea     	str	x10, [sp, #320]
    1e84: f80683e2     	stur	x2, [sp, #104]
    1e88: f84d03e1     	ldur	x1, [sp, #208]
    1e8c: 17fff9df     	b	0x608 <_mech_compact_closed_v2+0x608>
    1e90: cb0d0260     	sub	x0, x19, x13
    1e94: f100081f     	cmp	x0, #2
    1e98: 54000502     	b.hs	0x1f38 <_mech_compact_closed_v2+0x1f38>
    1e9c: f84f83e0     	ldur	x0, [sp, #248]
    1ea0: 4ebb1f60     	mov.16b	v0, v27
    1ea4: 4ebb1f61     	mov.16b	v1, v27
    1ea8: 4ebb1f62     	mov.16b	v2, v27
    1eac: 4ebb1f63     	mov.16b	v3, v27
    1eb0: eb14001f     	cmp	x0, x20
    1eb4: 54000163     	b.lo	0x1ee0 <_mech_compact_closed_v2+0x1ee0>
    1eb8: 9b1335c0     	madd	x0, x14, x19, x13
    1ebc: fc207b03     	str	d3, [x24, x0, lsl #3]
    1ec0: 8b130000     	add	x0, x0, x19
    1ec4: fc207b02     	str	d2, [x24, x0, lsl #3]
    1ec8: 8b130000     	add	x0, x0, x19
    1ecc: fc207b01     	str	d1, [x24, x0, lsl #3]
    1ed0: 8b130000     	add	x0, x0, x19
    1ed4: fc207b00     	str	d0, [x24, x0, lsl #3]
    1ed8: 910005ad     	add	x13, x13, #1
    1edc: 17ffffe1     	b	0x1e60 <_mech_compact_closed_v2+0x1e60>
    1ee0: 8b0d0f83     	add	x3, x28, x13, lsl #3
    1ee4: 9b0b7c06     	mul	x6, x0, x11
    1ee8: fc666864     	ldr	d4, [x3, x6]
    1eec: 9b147dc3     	mul	x3, x14, x20
    1ef0: 8b030ec6     	add	x6, x22, x3, lsl #3
    1ef4: 8b000cc3     	add	x3, x6, x0, lsl #3
    1ef8: fc6078c6     	ldr	d6, [x6, x0, lsl #3]
    1efc: 8b140c66     	add	x6, x3, x20, lsl #3
    1f00: fc747867     	ldr	d7, [x3, x20, lsl #3]
    1f04: 8b140cc3     	add	x3, x6, x20, lsl #3
    1f08: fc7478d0     	ldr	d16, [x6, x20, lsl #3]
    1f0c: fc747865     	ldr	d5, [x3, x20, lsl #3]
    1f10: 91000400     	add	x0, x0, #1
    1f14: 1e6408c6     	fmul	d6, d6, d4
    1f18: 1e662863     	fadd	d3, d3, d6
    1f1c: 1e6408e6     	fmul	d6, d7, d4
    1f20: 1e662842     	fadd	d2, d2, d6
    1f24: 1e640a06     	fmul	d6, d16, d4
    1f28: 1e662821     	fadd	d1, d1, d6
    1f2c: 1e6408a4     	fmul	d4, d5, d4
    1f30: 1e642800     	fadd	d0, d0, d4
    1f34: 17ffffdf     	b	0x1eb0 <_mech_compact_closed_v2+0x1eb0>
    1f38: f84f83e0     	ldur	x0, [sp, #248]
    1f3c: 4ebc1f80     	mov.16b	v0, v28
    1f40: 4ebc1f81     	mov.16b	v1, v28
    1f44: 4ebc1f82     	mov.16b	v2, v28
    1f48: 4ebc1f83     	mov.16b	v3, v28
    1f4c: eb14001f     	cmp	x0, x20
    1f50: 540001e3     	b.lo	0x1f8c <_mech_compact_closed_v2+0x1f8c>
    1f54: 9b1335c0     	madd	x0, x14, x19, x13
    1f58: d37df003     	lsl	x3, x0, #3
    1f5c: 3ca36b03     	str	q3, [x24, x3]
    1f60: 8b130000     	add	x0, x0, x19
    1f64: d37df003     	lsl	x3, x0, #3
    1f68: 3ca36b00     	str	q0, [x24, x3]
    1f6c: 8b130000     	add	x0, x0, x19
    1f70: d37df003     	lsl	x3, x0, #3
    1f74: 3ca36b01     	str	q1, [x24, x3]
    1f78: 8b130000     	add	x0, x0, x19
    1f7c: d37df000     	lsl	x0, x0, #3
    1f80: 3ca06b02     	str	q2, [x24, x0]
    1f84: 910009ad     	add	x13, x13, #2
    1f88: 17ffffb6     	b	0x1e60 <_mech_compact_closed_v2+0x1e60>
    1f8c: 8b0d0f83     	add	x3, x28, x13, lsl #3
    1f90: 9b0b7c06     	mul	x6, x0, x11
    1f94: 3ce66864     	ldr	q4, [x3, x6]
    1f98: 9b147dc3     	mul	x3, x14, x20
    1f9c: 8b030ec3     	add	x3, x22, x3, lsl #3
    1fa0: 8b000c7b     	add	x27, x3, x0, lsl #3
    1fa4: 8b140f6f     	add	x15, x27, x20, lsl #3
    1fa8: 8b140de6     	add	x6, x15, x20, lsl #3
    1fac: 8b140cc3     	add	x3, x6, x20, lsl #3
    1fb0: 91000400     	add	x0, x0, #1
    1fb4: 4d40cf65     	ld1r.2d	{ v5 }, [x27]
    1fb8: 6e64dca5     	fmul.2d	v5, v5, v4
    1fbc: 4e65d463     	fadd.2d	v3, v3, v5
    1fc0: 4d40cde5     	ld1r.2d	{ v5 }, [x15]
    1fc4: 6e64dca5     	fmul.2d	v5, v5, v4
    1fc8: 4e65d400     	fadd.2d	v0, v0, v5
    1fcc: 4d40ccc5     	ld1r.2d	{ v5 }, [x6]
    1fd0: 6e64dca5     	fmul.2d	v5, v5, v4
    1fd4: 4e65d421     	fadd.2d	v1, v1, v5
    1fd8: 4d40cc65     	ld1r.2d	{ v5 }, [x3]
    1fdc: 6e64dca4     	fmul.2d	v4, v5, v4
    1fe0: 4e64d442     	fadd.2d	v2, v2, v4
    1fe4: 17ffffda     	b	0x1f4c <_mech_compact_closed_v2+0x1f4c>
    1fe8: f84683e2     	ldur	x2, [sp, #104]
    1fec: f940bbe4     	ldr	x4, [sp, #368]
    1ff0: f940d7e5     	ldr	x5, [sp, #424]
    1ff4: f9400803     	ldr	x3, [x0, #16]
    1ff8: f9402001     	ldr	x1, [x0, #64]
    1ffc: d29999a6     	mov	x6, #52429
    2000: f2b99986     	movk	x6, #52428, lsl #16
    2004: f2d99986     	movk	x6, #52428, lsl #32
    2008: f2f99986     	movk	x6, #52428, lsl #48
    200c: 9bc67e86     	umulh	x6, x20, x6
    2010: d343fcc6     	lsr	x6, x6, #3
    2014: d2800147     	mov	x7, #10
    2018: 9b077cc7     	mul	x7, x6, x7
    201c: d2800048     	mov	x8, #2
    2020: 924002a9     	and	x9, x21, #0x1
    2024: d280000a     	mov	x10, #0
    2028: eb1400ff     	cmp	x7, x20
    202c: fa4800c0     	ccmp	x6, x8, #0, eq
    2030: fa4a2120     	ccmp	x9, x10, #0, hs
    2034: 540040e0     	b.eq	0x2850 <_mech_compact_closed_v2+0x2850>
    2038: d2955566     	mov	x6, #43691
    203c: f2b55546     	movk	x6, #43690, lsl #16
    2040: f2d55546     	movk	x6, #43690, lsl #32
    2044: f2f55546     	movk	x6, #43690, lsl #48
    2048: 9bc67ea6     	umulh	x6, x21, x6
    204c: d2800048     	mov	x8, #2
    2050: d342fcca     	lsr	x10, x6, #2
    2054: d28000c6     	mov	x6, #6
    2058: 9b067d49     	mul	x9, x10, x6
    205c: 9240028b     	and	x11, x20, #0x1
    2060: d280000c     	mov	x12, #0
    2064: d280006e     	mov	x14, #3
    2068: 9280000f     	mov	x15, #-1
    206c: 9b0e3d46     	madd	x6, x10, x14, x15
    2070: 8b1502a7     	add	x7, x21, x21
    2074: 9b061e8d     	madd	x13, x20, x6, x7
    2078: d343fe87     	lsr	x7, x20, #3
    207c: d341fe86     	lsr	x6, x20, #1
    2080: 924004d3     	and	x19, x6, #0x3
    2084: 8b1300f3     	add	x19, x7, x19
    2088: 9b0e3e6e     	madd	x14, x19, x14, x15
    208c: 8b14028f     	add	x15, x20, x20
    2090: 9b0e3eae     	madd	x14, x21, x14, x15
    2094: eb15013f     	cmp	x9, x21
    2098: fa4c0160     	ccmp	x11, x12, #0, eq
    209c: fa480140     	ccmp	x10, x8, #0, eq
    20a0: fa4e21a2     	ccmp	x13, x14, #2, hs
    20a4: 54002ca3     	b.lo	0x2638 <_mech_compact_closed_v2+0x2638>
    20a8: b5000647     	cbnz	x7, 0x2170 <_mech_compact_closed_v2+0x2170>
    20ac: f1000a9f     	cmp	x20, #2
    20b0: 540002e2     	b.hs	0x210c <_mech_compact_closed_v2+0x210c>
    20b4: fd400384     	ldr	d4, [x28]
    20b8: 0f000407     	movi.2s	v7, #0
    20bc: aa0303e6     	mov	x6, x3
    20c0: aa1703e7     	mov	x7, x23
    20c4: aa1503e8     	mov	x8, x21
    20c8: aa1603e9     	mov	x9, x22
    20cc: fd4000e5     	ldr	d5, [x7]
    20d0: fd400126     	ldr	d6, [x9]
    20d4: 1e6408d0     	fmul	d16, d6, d4
    20d8: 0f000411     	movi.2s	v17, #0
    20dc: 1e702a30     	fadd	d16, d17, d16
    20e0: fd0000d0     	str	d16, [x6]
    20e4: d1000508     	sub	x8, x8, #1
    20e8: 8b140d29     	add	x9, x9, x20, lsl #3
    20ec: 910020c6     	add	x6, x6, #8
    20f0: 910020e7     	add	x7, x7, #8
    20f4: 1e6508c6     	fmul	d6, d6, d5
    20f8: 1e6628e7     	fadd	d7, d7, d6
    20fc: b5fffe88     	cbnz	x8, 0x20cc <_mech_compact_closed_v2+0x20cc>
    2100: fd000027     	str	d7, [x1]
    2104: d2800026     	mov	x6, #1
    2108: 14000097     	b	0x2364 <_mech_compact_closed_v2+0x2364>
    210c: 3dc00390     	ldr	q16, [x28]
    2110: 4f00e416     	movi.16b	v22, #0
    2114: 0f000411     	movi.2s	v17, #0
    2118: aa1503e6     	mov	x6, x21
    211c: aa1703e7     	mov	x7, x23
    2120: aa0303e8     	mov	x8, x3
    2124: aa1603e9     	mov	x9, x22
    2128: fd4000f2     	ldr	d18, [x7]
    212c: 3dc00133     	ldr	q19, [x9]
    2130: 6e70de74     	fmul.2d	v20, v19, v16
    2134: 1e742a35     	fadd	d21, d17, d20
    2138: 5e180694     	mov	d20, v20[1]
    213c: 1e742ab4     	fadd	d20, d21, d20
    2140: fd000114     	str	d20, [x8]
    2144: d10004c6     	sub	x6, x6, #1
    2148: 8b140d29     	add	x9, x9, x20, lsl #3
    214c: 91002108     	add	x8, x8, #8
    2150: 910020e7     	add	x7, x7, #8
    2154: 4e080652     	dup.2d	v18, v18[0]
    2158: 6e72de72     	fmul.2d	v18, v19, v18
    215c: 4e72d6d6     	fadd.2d	v22, v22, v18
    2160: b5fffe46     	cbnz	x6, 0x2128 <_mech_compact_closed_v2+0x2128>
    2164: 3d800036     	str	q22, [x1]
    2168: d2800046     	mov	x6, #2
    216c: 1400007e     	b	0x2364 <_mech_compact_closed_v2+0x2364>
    2170: 3dc00394     	ldr	q20, [x28]
    2174: 3dc00793     	ldr	q19, [x28, #16]
    2178: 3dc00b92     	ldr	q18, [x28, #32]
    217c: 3dc00f91     	ldr	q17, [x28, #48]
    2180: d341fea6     	lsr	x6, x21, #1
    2184: 4f00e410     	movi.16b	v16, #0
    2188: b4000146     	cbz	x6, 0x21b0 <_mech_compact_closed_v2+0x21b0>
    218c: aa0303e8     	mov	x8, x3
    2190: aa1703e9     	mov	x9, x23
    2194: aa1603ea     	mov	x10, x22
    2198: aa0603ed     	mov	x13, x6
    219c: 4eb01e19     	mov.16b	v25, v16
    21a0: 4eb01e1a     	mov.16b	v26, v16
    21a4: 4eb01e1b     	mov.16b	v27, v16
    21a8: 4eb01e1c     	mov.16b	v28, v16
    21ac: 14000009     	b	0x21d0 <_mech_compact_closed_v2+0x21d0>
    21b0: aa0303e8     	mov	x8, x3
    21b4: aa1703e9     	mov	x9, x23
    21b8: aa1603ea     	mov	x10, x22
    21bc: 4eb01e19     	mov.16b	v25, v16
    21c0: 4eb01e1a     	mov.16b	v26, v16
    21c4: 4eb01e1b     	mov.16b	v27, v16
    21c8: 4eb01e1c     	mov.16b	v28, v16
    21cc: 1400003c     	b	0x22bc <_mech_compact_closed_v2+0x22bc>
    21d0: 3dc00135     	ldr	q21, [x9]
    21d4: 3dc00140     	ldr	q0, [x10]
    21d8: 8b140d4b     	add	x11, x10, x20, lsl #3
    21dc: 3cfa6941     	ldr	q1, [x10, x26]
    21e0: 3dc0055e     	ldr	q30, [x10, #16]
    21e4: 9100414c     	add	x12, x10, #16
    21e8: 3cfa699f     	ldr	q31, [x12, x26]
    21ec: 3dc00958     	ldr	q24, [x10, #32]
    21f0: 9100814c     	add	x12, x10, #32
    21f4: 3cfa699d     	ldr	q29, [x12, x26]
    21f8: 3dc00d56     	ldr	q22, [x10, #48]
    21fc: 9100c14a     	add	x10, x10, #48
    2200: 3cfa6957     	ldr	q23, [x10, x26]
    2204: 6e74dc02     	fmul.2d	v2, v0, v20
    2208: 6e74dc23     	fmul.2d	v3, v1, v20
    220c: 4ec31844     	uzp1.2d	v4, v2, v3
    2210: 4e64d604     	fadd.2d	v4, v16, v4
    2214: 4ec35842     	uzp2.2d	v2, v2, v3
    2218: 4e62d482     	fadd.2d	v2, v4, v2
    221c: 6e73dfc3     	fmul.2d	v3, v30, v19
    2220: 6e73dfe4     	fmul.2d	v4, v31, v19
    2224: 4ec41865     	uzp1.2d	v5, v3, v4
    2228: 4e65d442     	fadd.2d	v2, v2, v5
    222c: 4ec45863     	uzp2.2d	v3, v3, v4
    2230: 4e63d442     	fadd.2d	v2, v2, v3
    2234: 6e72df03     	fmul.2d	v3, v24, v18
    2238: 6e72dfa4     	fmul.2d	v4, v29, v18
    223c: 4ec41865     	uzp1.2d	v5, v3, v4
    2240: 4e65d442     	fadd.2d	v2, v2, v5
    2244: 4ec45863     	uzp2.2d	v3, v3, v4
    2248: 4e63d442     	fadd.2d	v2, v2, v3
    224c: 6e71dec3     	fmul.2d	v3, v22, v17
    2250: 6e71dee4     	fmul.2d	v4, v23, v17
    2254: 4ec41865     	uzp1.2d	v5, v3, v4
    2258: 4e65d442     	fadd.2d	v2, v2, v5
    225c: 4ec45863     	uzp2.2d	v3, v3, v4
    2260: 4e63d442     	fadd.2d	v2, v2, v3
    2264: 3d800102     	str	q2, [x8]
    2268: d10005ad     	sub	x13, x13, #1
    226c: 8b140d6a     	add	x10, x11, x20, lsl #3
    2270: 91004108     	add	x8, x8, #16
    2274: 91004129     	add	x9, x9, #16
    2278: 4fd59000     	fmul.2d	v0, v0, v21[0]
    227c: 4e60d739     	fadd.2d	v25, v25, v0
    2280: 4fd59820     	fmul.2d	v0, v1, v21[1]
    2284: 4e60d739     	fadd.2d	v25, v25, v0
    2288: 4fd593de     	fmul.2d	v30, v30, v21[0]
    228c: 4e7ed75a     	fadd.2d	v26, v26, v30
    2290: 4fd59bfe     	fmul.2d	v30, v31, v21[1]
    2294: 4e7ed75a     	fadd.2d	v26, v26, v30
    2298: 4fd59318     	fmul.2d	v24, v24, v21[0]
    229c: 4e78d778     	fadd.2d	v24, v27, v24
    22a0: 4fd59bbb     	fmul.2d	v27, v29, v21[1]
    22a4: 4e7bd71b     	fadd.2d	v27, v24, v27
    22a8: 4fd592d6     	fmul.2d	v22, v22, v21[0]
    22ac: 4e76d796     	fadd.2d	v22, v28, v22
    22b0: 4fd59af5     	fmul.2d	v21, v23, v21[1]
    22b4: 4e75d6dc     	fadd.2d	v28, v22, v21
    22b8: b5fff8cd     	cbnz	x13, 0x21d0 <_mech_compact_closed_v2+0x21d0>
    22bc: 36000435     	tbz	w21, #0, 0x2340 <_mech_compact_closed_v2+0x2340>
    22c0: fd400120     	ldr	d0, [x9]
    22c4: 3dc00141     	ldr	q1, [x10]
    22c8: 3dc0055f     	ldr	q31, [x10, #16]
    22cc: 3dc0095e     	ldr	q30, [x10, #32]
    22d0: 3dc00d5d     	ldr	q29, [x10, #48]
    22d4: 0f000402     	movi.2s	v2, #0
    22d8: 6e74dc23     	fmul.2d	v3, v1, v20
    22dc: 1e632842     	fadd	d2, d2, d3
    22e0: 5e180463     	mov	d3, v3[1]
    22e4: 1e632842     	fadd	d2, d2, d3
    22e8: 6e73dfe3     	fmul.2d	v3, v31, v19
    22ec: 1e632842     	fadd	d2, d2, d3
    22f0: 5e180463     	mov	d3, v3[1]
    22f4: 1e632842     	fadd	d2, d2, d3
    22f8: 6e72dfc3     	fmul.2d	v3, v30, v18
    22fc: 1e632842     	fadd	d2, d2, d3
    2300: 5e180463     	mov	d3, v3[1]
    2304: 1e632842     	fadd	d2, d2, d3
    2308: 6e71dfa3     	fmul.2d	v3, v29, v17
    230c: 1e632842     	fadd	d2, d2, d3
    2310: 5e180463     	mov	d3, v3[1]
    2314: 1e632842     	fadd	d2, d2, d3
    2318: fd000102     	str	d2, [x8]
    231c: 4e080400     	dup.2d	v0, v0[0]
    2320: 6e60dc21     	fmul.2d	v1, v1, v0
    2324: 4e61d739     	fadd.2d	v25, v25, v1
    2328: 6e60dfff     	fmul.2d	v31, v31, v0
    232c: 4e7fd75a     	fadd.2d	v26, v26, v31
    2330: 6e60dfde     	fmul.2d	v30, v30, v0
    2334: 4e7ed77b     	fadd.2d	v27, v27, v30
    2338: 6e60dfbd     	fmul.2d	v29, v29, v0
    233c: 4e7dd79c     	fadd.2d	v28, v28, v29
    2340: 3d800039     	str	q25, [x1]
    2344: 3d80043a     	str	q26, [x1, #16]
    2348: 3d80083b     	str	q27, [x1, #32]
    234c: 3d800c3c     	str	q28, [x1, #48]
    2350: d2800008     	mov	x8, #0
    2354: d10004e7     	sub	x7, x7, #1
    2358: eb07011f     	cmp	x8, x7
    235c: 54000703     	b.lo	0x243c <_mech_compact_closed_v2+0x243c>
    2360: 927df286     	and	x6, x20, #0xfffffffffffffff8
    2364: d2800007     	mov	x7, #0
    2368: cb060288     	sub	x8, x20, x6
    236c: d341fd09     	lsr	x9, x8, #1
    2370: eb0900ff     	cmp	x7, x9
    2374: 540002e3     	b.lo	0x23d0 <_mech_compact_closed_v2+0x23d0>
    2378: 360032e8     	tbz	w8, #0, 0x29d4 <_mech_compact_closed_v2+0x29d4>
    237c: d1000686     	sub	x6, x20, #1
    2380: fc667b80     	ldr	d0, [x28, x6, lsl #3]
    2384: 8b060ec7     	add	x7, x22, x6, lsl #3
    2388: 0f000401     	movi.2s	v1, #0
    238c: aa1503e8     	mov	x8, x21
    2390: aa0303e9     	mov	x9, x3
    2394: fd4002e2     	ldr	d2, [x23]
    2398: fd400124     	ldr	d4, [x9]
    239c: fd4000e3     	ldr	d3, [x7]
    23a0: 1e600865     	fmul	d5, d3, d0
    23a4: 1e652884     	fadd	d4, d4, d5
    23a8: fd000124     	str	d4, [x9]
    23ac: d1000508     	sub	x8, x8, #1
    23b0: 8b140ce7     	add	x7, x7, x20, lsl #3
    23b4: 91002129     	add	x9, x9, #8
    23b8: 910022f7     	add	x23, x23, #8
    23bc: 1e620862     	fmul	d2, d3, d2
    23c0: 1e622821     	fadd	d1, d1, d2
    23c4: b5fffe88     	cbnz	x8, 0x2394 <_mech_compact_closed_v2+0x2394>
    23c8: fc267821     	str	d1, [x1, x6, lsl #3]
    23cc: 14000182     	b	0x29d4 <_mech_compact_closed_v2+0x29d4>
    23d0: 8b0704cb     	add	x11, x6, x7, lsl #1
    23d4: d37df16a     	lsl	x10, x11, #3
    23d8: 3cea6b80     	ldr	q0, [x28, x10]
    23dc: 8b0b0ecc     	add	x12, x22, x11, lsl #3
    23e0: 4f00e411     	movi.16b	v17, #0
    23e4: aa1503eb     	mov	x11, x21
    23e8: aa1703ed     	mov	x13, x23
    23ec: aa0303ee     	mov	x14, x3
    23f0: fd4001a1     	ldr	d1, [x13]
    23f4: fd4001c3     	ldr	d3, [x14]
    23f8: 3dc00182     	ldr	q2, [x12]
    23fc: 6e60dc44     	fmul.2d	v4, v2, v0
    2400: 1e642863     	fadd	d3, d3, d4
    2404: 5e180484     	mov	d4, v4[1]
    2408: 1e642863     	fadd	d3, d3, d4
    240c: fd0001c3     	str	d3, [x14]
    2410: d100056b     	sub	x11, x11, #1
    2414: 8b140d8c     	add	x12, x12, x20, lsl #3
    2418: 910021ce     	add	x14, x14, #8
    241c: 910021ad     	add	x13, x13, #8
    2420: 4e080421     	dup.2d	v1, v1[0]
    2424: 6e61dc41     	fmul.2d	v1, v2, v1
    2428: 4e61d631     	fadd.2d	v17, v17, v1
    242c: b5fffe2b     	cbnz	x11, 0x23f0 <_mech_compact_closed_v2+0x23f0>
    2430: 3caa6831     	str	q17, [x1, x10]
    2434: 910004e7     	add	x7, x7, #1
    2438: 17ffffce     	b	0x2370 <_mech_compact_closed_v2+0x2370>
    243c: 91000508     	add	x8, x8, #1
    2440: d37ae509     	lsl	x9, x8, #6
    2444: 3ce96b87     	ldr	q7, [x28, x9]
    2448: 9100438a     	add	x10, x28, #16
    244c: 3ce96946     	ldr	q6, [x10, x9]
    2450: 9100838a     	add	x10, x28, #32
    2454: 3ce96945     	ldr	q5, [x10, x9]
    2458: 9100c38a     	add	x10, x28, #48
    245c: 3ce96944     	ldr	q4, [x10, x9]
    2460: 8b081acd     	add	x13, x22, x8, lsl #6
    2464: b4000126     	cbz	x6, 0x2488 <_mech_compact_closed_v2+0x2488>
    2468: aa0303ea     	mov	x10, x3
    246c: aa1703eb     	mov	x11, x23
    2470: aa0603ec     	mov	x12, x6
    2474: 4eb01e00     	mov.16b	v0, v16
    2478: 4eb01e01     	mov.16b	v1, v16
    247c: 4eb01e02     	mov.16b	v2, v16
    2480: 4eb01e03     	mov.16b	v3, v16
    2484: 14000008     	b	0x24a4 <_mech_compact_closed_v2+0x24a4>
    2488: aa0303ea     	mov	x10, x3
    248c: aa1703eb     	mov	x11, x23
    2490: 4eb01e00     	mov.16b	v0, v16
    2494: 4eb01e01     	mov.16b	v1, v16
    2498: 4eb01e02     	mov.16b	v2, v16
    249c: 4eb01e03     	mov.16b	v3, v16
    24a0: 1400003d     	b	0x2594 <_mech_compact_closed_v2+0x2594>
    24a4: 3dc00171     	ldr	q17, [x11]
    24a8: 3dc0015a     	ldr	q26, [x10]
    24ac: 3dc001b8     	ldr	q24, [x13]
    24b0: 8b140dae     	add	x14, x13, x20, lsl #3
    24b4: 3cfa69b9     	ldr	q25, [x13, x26]
    24b8: 3dc005b6     	ldr	q22, [x13, #16]
    24bc: 910041af     	add	x15, x13, #16
    24c0: 3cfa69f7     	ldr	q23, [x15, x26]
    24c4: 3dc009b4     	ldr	q20, [x13, #32]
    24c8: 910081af     	add	x15, x13, #32
    24cc: 3cfa69f5     	ldr	q21, [x15, x26]
    24d0: 3dc00db2     	ldr	q18, [x13, #48]
    24d4: 9100c1ad     	add	x13, x13, #48
    24d8: 3cfa69b3     	ldr	q19, [x13, x26]
    24dc: 6e67df1b     	fmul.2d	v27, v24, v7
    24e0: 6e67df3c     	fmul.2d	v28, v25, v7
    24e4: 4edc1b7d     	uzp1.2d	v29, v27, v28
    24e8: 4e7dd75a     	fadd.2d	v26, v26, v29
    24ec: 4edc5b7b     	uzp2.2d	v27, v27, v28
    24f0: 4e7bd75a     	fadd.2d	v26, v26, v27
    24f4: 6e66dedb     	fmul.2d	v27, v22, v6
    24f8: 6e66defc     	fmul.2d	v28, v23, v6
    24fc: 4edc1b7d     	uzp1.2d	v29, v27, v28
    2500: 4e7dd75a     	fadd.2d	v26, v26, v29
    2504: 4edc5b7b     	uzp2.2d	v27, v27, v28
    2508: 4e7bd75a     	fadd.2d	v26, v26, v27
    250c: 6e65de9b     	fmul.2d	v27, v20, v5
    2510: 6e65debc     	fmul.2d	v28, v21, v5
    2514: 4edc1b7d     	uzp1.2d	v29, v27, v28
    2518: 4e7dd75a     	fadd.2d	v26, v26, v29
    251c: 4edc5b7b     	uzp2.2d	v27, v27, v28
    2520: 4e7bd75a     	fadd.2d	v26, v26, v27
    2524: 6e64de5b     	fmul.2d	v27, v18, v4
    2528: 6e64de7c     	fmul.2d	v28, v19, v4
    252c: 4edc1b7d     	uzp1.2d	v29, v27, v28
    2530: 4e7dd75a     	fadd.2d	v26, v26, v29
    2534: 4edc5b7b     	uzp2.2d	v27, v27, v28
    2538: 4e7bd75a     	fadd.2d	v26, v26, v27
    253c: 3d80015a     	str	q26, [x10]
    2540: d100058c     	sub	x12, x12, #1
    2544: 8b140dcd     	add	x13, x14, x20, lsl #3
    2548: 9100414a     	add	x10, x10, #16
    254c: 9100416b     	add	x11, x11, #16
    2550: 4fd19318     	fmul.2d	v24, v24, v17[0]
    2554: 4e78d463     	fadd.2d	v3, v3, v24
    2558: 4fd19b38     	fmul.2d	v24, v25, v17[1]
    255c: 4e78d463     	fadd.2d	v3, v3, v24
    2560: 4fd192d6     	fmul.2d	v22, v22, v17[0]
    2564: 4e76d442     	fadd.2d	v2, v2, v22
    2568: 4fd19af6     	fmul.2d	v22, v23, v17[1]
    256c: 4e76d442     	fadd.2d	v2, v2, v22
    2570: 4fd19294     	fmul.2d	v20, v20, v17[0]
    2574: 4e74d421     	fadd.2d	v1, v1, v20
    2578: 4fd19ab4     	fmul.2d	v20, v21, v17[1]
    257c: 4e74d421     	fadd.2d	v1, v1, v20
    2580: 4fd19252     	fmul.2d	v18, v18, v17[0]
    2584: 4e72d400     	fadd.2d	v0, v0, v18
    2588: 4fd19a71     	fmul.2d	v17, v19, v17[1]
    258c: 4e71d400     	fadd.2d	v0, v0, v17
    2590: b5fff8ac     	cbnz	x12, 0x24a4 <_mech_compact_closed_v2+0x24a4>
    2594: 36000435     	tbz	w21, #0, 0x2618 <_mech_compact_closed_v2+0x2618>
    2598: fd400173     	ldr	d19, [x11]
    259c: fd400156     	ldr	d22, [x10]
    25a0: 3dc001b5     	ldr	q21, [x13]
    25a4: 3dc005b4     	ldr	q20, [x13, #16]
    25a8: 3dc009b2     	ldr	q18, [x13, #32]
    25ac: 3dc00db1     	ldr	q17, [x13, #48]
    25b0: 6e67dea7     	fmul.2d	v7, v21, v7
    25b4: 1e672ad6     	fadd	d22, d22, d7
    25b8: 5e1804e7     	mov	d7, v7[1]
    25bc: 1e672ac7     	fadd	d7, d22, d7
    25c0: 6e66de86     	fmul.2d	v6, v20, v6
    25c4: 1e6628e7     	fadd	d7, d7, d6
    25c8: 5e1804c6     	mov	d6, v6[1]
    25cc: 1e6628e6     	fadd	d6, d7, d6
    25d0: 6e65de45     	fmul.2d	v5, v18, v5
    25d4: 1e6528c6     	fadd	d6, d6, d5
    25d8: 5e1804a5     	mov	d5, v5[1]
    25dc: 1e6528c5     	fadd	d5, d6, d5
    25e0: 6e64de24     	fmul.2d	v4, v17, v4
    25e4: 1e6428a5     	fadd	d5, d5, d4
    25e8: 5e180484     	mov	d4, v4[1]
    25ec: 1e6428a4     	fadd	d4, d5, d4
    25f0: fd000144     	str	d4, [x10]
    25f4: 4e080664     	dup.2d	v4, v19[0]
    25f8: 6e64dea5     	fmul.2d	v5, v21, v4
    25fc: 4e65d463     	fadd.2d	v3, v3, v5
    2600: 6e64de85     	fmul.2d	v5, v20, v4
    2604: 4e65d442     	fadd.2d	v2, v2, v5
    2608: 6e64de45     	fmul.2d	v5, v18, v4
    260c: 4e65d421     	fadd.2d	v1, v1, v5
    2610: 6e64de24     	fmul.2d	v4, v17, v4
    2614: 4e64d400     	fadd.2d	v0, v0, v4
    2618: 3ca96823     	str	q3, [x1, x9]
    261c: 9100402a     	add	x10, x1, #16
    2620: 3ca96942     	str	q2, [x10, x9]
    2624: 9100802a     	add	x10, x1, #32
    2628: 3ca96941     	str	q1, [x10, x9]
    262c: 9100c02a     	add	x10, x1, #48
    2630: 3ca96940     	str	q0, [x10, x9]
    2634: 17ffff49     	b	0x2358 <_mech_compact_closed_v2+0x2358>
    2638: 3dc002e7     	ldr	q7, [x23]
    263c: 3dc006f0     	ldr	q16, [x23, #16]
    2640: 3dc00af1     	ldr	q17, [x23, #32]
    2644: 4f00e406     	movi.16b	v6, #0
    2648: d2800307     	mov	x7, #24
    264c: 9b077e87     	mul	x7, x20, x7
    2650: d37bea88     	lsl	x8, x20, #5
    2654: d2800509     	mov	x9, #40
    2658: 9b097e89     	mul	x9, x20, x9
    265c: aa0603eb     	mov	x11, x6
    2660: aa0103ec     	mov	x12, x1
    2664: aa1c03ed     	mov	x13, x28
    2668: aa1603ee     	mov	x14, x22
    266c: 4ea61cc0     	mov.16b	v0, v6
    2670: 4ea61cc1     	mov.16b	v1, v6
    2674: 4ea61cc2     	mov.16b	v2, v6
    2678: 3dc001b2     	ldr	q18, [x13]
    267c: 3dc001d7     	ldr	q23, [x14]
    2680: 3cfa69d8     	ldr	q24, [x14, x26]
    2684: 3cf479d5     	ldr	q21, [x14, x20, lsl #4]
    2688: 3ce769d6     	ldr	q22, [x14, x7]
    268c: 3ce869d3     	ldr	q19, [x14, x8]
    2690: 3ce969d4     	ldr	q20, [x14, x9]
    2694: 4fc792f9     	fmul.2d	v25, v23, v7[0]
    2698: 4e79d4d9     	fadd.2d	v25, v6, v25
    269c: 4fc79b1a     	fmul.2d	v26, v24, v7[1]
    26a0: 4e7ad739     	fadd.2d	v25, v25, v26
    26a4: 4fd092ba     	fmul.2d	v26, v21, v16[0]
    26a8: 4e7ad739     	fadd.2d	v25, v25, v26
    26ac: 4fd09ada     	fmul.2d	v26, v22, v16[1]
    26b0: 4e7ad739     	fadd.2d	v25, v25, v26
    26b4: 4fd1927a     	fmul.2d	v26, v19, v17[0]
    26b8: 4e7ad739     	fadd.2d	v25, v25, v26
    26bc: 4fd19a9a     	fmul.2d	v26, v20, v17[1]
    26c0: 4e7ad739     	fadd.2d	v25, v25, v26
    26c4: 3d800199     	str	q25, [x12]
    26c8: d100056b     	sub	x11, x11, #1
    26cc: 910041ce     	add	x14, x14, #16
    26d0: 910041ad     	add	x13, x13, #16
    26d4: 9100418c     	add	x12, x12, #16
    26d8: 6e72def7     	fmul.2d	v23, v23, v18
    26dc: 6e72df18     	fmul.2d	v24, v24, v18
    26e0: 4ed81af9     	uzp1.2d	v25, v23, v24
    26e4: 4e79d459     	fadd.2d	v25, v2, v25
    26e8: 4ed85af7     	uzp2.2d	v23, v23, v24
    26ec: 4e77d722     	fadd.2d	v2, v25, v23
    26f0: 6e72deb5     	fmul.2d	v21, v21, v18
    26f4: 6e72ded6     	fmul.2d	v22, v22, v18
    26f8: 4ed61ab7     	uzp1.2d	v23, v21, v22
    26fc: 4e77d437     	fadd.2d	v23, v1, v23
    2700: 4ed65ab5     	uzp2.2d	v21, v21, v22
    2704: 4e75d6e1     	fadd.2d	v1, v23, v21
    2708: 6e72de73     	fmul.2d	v19, v19, v18
    270c: 6e72de92     	fmul.2d	v18, v20, v18
    2710: 4ed21a74     	uzp1.2d	v20, v19, v18
    2714: 4e74d414     	fadd.2d	v20, v0, v20
    2718: 4ed25a72     	uzp2.2d	v18, v19, v18
    271c: 4e72d680     	fadd.2d	v0, v20, v18
    2720: b5fffacb     	cbnz	x11, 0x2678 <_mech_compact_closed_v2+0x2678>
    2724: 3d800062     	str	q2, [x3]
    2728: 3d800461     	str	q1, [x3, #16]
    272c: 3d800860     	str	q0, [x3, #32]
    2730: d280000b     	mov	x11, #0
    2734: d100054d     	sub	x13, x10, #1
    2738: eb0d017f     	cmp	x11, x13
    273c: 540014c2     	b.hs	0x29d4 <_mech_compact_closed_v2+0x29d4>
    2740: 9100056b     	add	x11, x11, #1
    2744: d280060a     	mov	x10, #48
    2748: 9b0a7d6a     	mul	x10, x11, x10
    274c: 3cea6af1     	ldr	q17, [x23, x10]
    2750: 910042ec     	add	x12, x23, #16
    2754: 3cea6992     	ldr	q18, [x12, x10]
    2758: 910082ec     	add	x12, x23, #32
    275c: 3cea6993     	ldr	q19, [x12, x10]
    2760: d28000cc     	mov	x12, #6
    2764: 9b0c7d6c     	mul	x12, x11, x12
    2768: 9b147d8c     	mul	x12, x12, x20
    276c: 8b0c0ecc     	add	x12, x22, x12, lsl #3
    2770: aa0603ee     	mov	x14, x6
    2774: aa0103ef     	mov	x15, x1
    2778: aa1c03f3     	mov	x19, x28
    277c: 4ea61cc0     	mov.16b	v0, v6
    2780: 4ea61cc1     	mov.16b	v1, v6
    2784: 4ea61cc2     	mov.16b	v2, v6
    2788: 3dc00274     	ldr	q20, [x19]
    278c: 3dc001fb     	ldr	q27, [x15]
    2790: 3dc00199     	ldr	q25, [x12]
    2794: 3cfa699a     	ldr	q26, [x12, x26]
    2798: 3cf47997     	ldr	q23, [x12, x20, lsl #4]
    279c: 3ce76998     	ldr	q24, [x12, x7]
    27a0: 3ce86995     	ldr	q21, [x12, x8]
    27a4: 3ce96996     	ldr	q22, [x12, x9]
    27a8: 4fd1933c     	fmul.2d	v28, v25, v17[0]
    27ac: 4e7cd77b     	fadd.2d	v27, v27, v28
    27b0: 4fd19b5c     	fmul.2d	v28, v26, v17[1]
    27b4: 4e7cd77b     	fadd.2d	v27, v27, v28
    27b8: 4fd292fc     	fmul.2d	v28, v23, v18[0]
    27bc: 4e7cd77b     	fadd.2d	v27, v27, v28
    27c0: 4fd29b1c     	fmul.2d	v28, v24, v18[1]
    27c4: 4e7cd77b     	fadd.2d	v27, v27, v28
    27c8: 4fd392bc     	fmul.2d	v28, v21, v19[0]
    27cc: 4e7cd77b     	fadd.2d	v27, v27, v28
    27d0: 4fd39adc     	fmul.2d	v28, v22, v19[1]
    27d4: 4e7cd77b     	fadd.2d	v27, v27, v28
    27d8: 3d8001fb     	str	q27, [x15]
    27dc: d10005ce     	sub	x14, x14, #1
    27e0: 9100418c     	add	x12, x12, #16
    27e4: 91004273     	add	x19, x19, #16
    27e8: 910041ef     	add	x15, x15, #16
    27ec: 6e74df39     	fmul.2d	v25, v25, v20
    27f0: 6e74df5a     	fmul.2d	v26, v26, v20
    27f4: 4eda1b3b     	uzp1.2d	v27, v25, v26
    27f8: 4e7bd45b     	fadd.2d	v27, v2, v27
    27fc: 4eda5b39     	uzp2.2d	v25, v25, v26
    2800: 4e79d762     	fadd.2d	v2, v27, v25
    2804: 6e74def7     	fmul.2d	v23, v23, v20
    2808: 6e74df18     	fmul.2d	v24, v24, v20
    280c: 4ed81af9     	uzp1.2d	v25, v23, v24
    2810: 4e79d439     	fadd.2d	v25, v1, v25
    2814: 4ed85af7     	uzp2.2d	v23, v23, v24
    2818: 4e77d721     	fadd.2d	v1, v25, v23
    281c: 6e74deb5     	fmul.2d	v21, v21, v20
    2820: 6e74ded4     	fmul.2d	v20, v22, v20
    2824: 4ed41ab6     	uzp1.2d	v22, v21, v20
    2828: 4e76d416     	fadd.2d	v22, v0, v22
    282c: 4ed45ab4     	uzp2.2d	v20, v21, v20
    2830: 4e74d6c0     	fadd.2d	v0, v22, v20
    2834: b5fffaae     	cbnz	x14, 0x2788 <_mech_compact_closed_v2+0x2788>
    2838: 3caa6862     	str	q2, [x3, x10]
    283c: 9100406c     	add	x12, x3, #16
    2840: 3caa6981     	str	q1, [x12, x10]
    2844: 9100806c     	add	x12, x3, #32
    2848: 3caa6980     	str	q0, [x12, x10]
    284c: 17ffffbb     	b	0x2738 <_mech_compact_closed_v2+0x2738>
    2850: 3dc0039a     	ldr	q26, [x28]
    2854: 3dc0079b     	ldr	q27, [x28, #16]
    2858: 3dc00b9c     	ldr	q28, [x28, #32]
    285c: 3dc00f9d     	ldr	q29, [x28, #48]
    2860: 3dc0139e     	ldr	q30, [x28, #64]
    2864: d341fea7     	lsr	x7, x21, #1
    2868: 4f00e419     	movi.16b	v25, #0
    286c: aa0703e8     	mov	x8, x7
    2870: aa1703e9     	mov	x9, x23
    2874: aa1603ee     	mov	x14, x22
    2878: aa0303ef     	mov	x15, x3
    287c: 4eb91f32     	mov.16b	v18, v25
    2880: 4eb91f33     	mov.16b	v19, v25
    2884: 4eb91f34     	mov.16b	v20, v25
    2888: 4eb91f35     	mov.16b	v21, v25
    288c: 4eb91f36     	mov.16b	v22, v25
    2890: 3dc0013f     	ldr	q31, [x9]
    2894: 3dc001d0     	ldr	q16, [x14]
    2898: 8b140dca     	add	x10, x14, x20, lsl #3
    289c: 3cfa69d1     	ldr	q17, [x14, x26]
    28a0: 3dc005c6     	ldr	q6, [x14, #16]
    28a4: 910041cb     	add	x11, x14, #16
    28a8: 3cfa6967     	ldr	q7, [x11, x26]
    28ac: 3dc009c4     	ldr	q4, [x14, #32]
    28b0: 910081cb     	add	x11, x14, #32
    28b4: 3cfa6965     	ldr	q5, [x11, x26]
    28b8: 3dc00dc2     	ldr	q2, [x14, #48]
    28bc: 9100c1cb     	add	x11, x14, #48
    28c0: 3cfa6963     	ldr	q3, [x11, x26]
    28c4: 3dc011c0     	ldr	q0, [x14, #64]
    28c8: 910101cb     	add	x11, x14, #64
    28cc: 3cfa6961     	ldr	q1, [x11, x26]
    28d0: 6e7ade17     	fmul.2d	v23, v16, v26
    28d4: 6e7ade38     	fmul.2d	v24, v17, v26
    28d8: 4ed81ae8     	uzp1.2d	v8, v23, v24
    28dc: 4e68d728     	fadd.2d	v8, v25, v8
    28e0: 4ed85af7     	uzp2.2d	v23, v23, v24
    28e4: 4e77d517     	fadd.2d	v23, v8, v23
    28e8: 6e7bdcd8     	fmul.2d	v24, v6, v27
    28ec: 6e7bdce8     	fmul.2d	v8, v7, v27
    28f0: 4ec81b09     	uzp1.2d	v9, v24, v8
    28f4: 4e69d6f7     	fadd.2d	v23, v23, v9
    28f8: 4ec85b18     	uzp2.2d	v24, v24, v8
    28fc: 4e78d6f7     	fadd.2d	v23, v23, v24
    2900: 6e7cdc98     	fmul.2d	v24, v4, v28
    2904: 6e7cdca8     	fmul.2d	v8, v5, v28
    2908: 4ec81b09     	uzp1.2d	v9, v24, v8
    290c: 4e69d6f7     	fadd.2d	v23, v23, v9
    2910: 4ec85b18     	uzp2.2d	v24, v24, v8
    2914: 4e78d6f7     	fadd.2d	v23, v23, v24
    2918: 6e7ddc58     	fmul.2d	v24, v2, v29
    291c: 6e7ddc68     	fmul.2d	v8, v3, v29
    2920: 4ec81b09     	uzp1.2d	v9, v24, v8
    2924: 4e69d6f7     	fadd.2d	v23, v23, v9
    2928: 4ec85b18     	uzp2.2d	v24, v24, v8
    292c: 4e78d6f7     	fadd.2d	v23, v23, v24
    2930: 6e7edc18     	fmul.2d	v24, v0, v30
    2934: 6e7edc28     	fmul.2d	v8, v1, v30
    2938: 4ec81b09     	uzp1.2d	v9, v24, v8
    293c: 4e69d6f7     	fadd.2d	v23, v23, v9
    2940: 4ec85b18     	uzp2.2d	v24, v24, v8
    2944: 4e78d6f7     	fadd.2d	v23, v23, v24
    2948: 3d8001f7     	str	q23, [x15]
    294c: d1000508     	sub	x8, x8, #1
    2950: 8b140d4e     	add	x14, x10, x20, lsl #3
    2954: 910041ef     	add	x15, x15, #16
    2958: 91004129     	add	x9, x9, #16
    295c: 4fdf9210     	fmul.2d	v16, v16, v31[0]
    2960: 4e70d650     	fadd.2d	v16, v18, v16
    2964: 4fdf9a31     	fmul.2d	v17, v17, v31[1]
    2968: 4e71d612     	fadd.2d	v18, v16, v17
    296c: 4fdf90c6     	fmul.2d	v6, v6, v31[0]
    2970: 4e66d666     	fadd.2d	v6, v19, v6
    2974: 4fdf98e7     	fmul.2d	v7, v7, v31[1]
    2978: 4e67d4d3     	fadd.2d	v19, v6, v7
    297c: 4fdf9084     	fmul.2d	v4, v4, v31[0]
    2980: 4e64d684     	fadd.2d	v4, v20, v4
    2984: 4fdf98a5     	fmul.2d	v5, v5, v31[1]
    2988: 4e65d494     	fadd.2d	v20, v4, v5
    298c: 4fdf9042     	fmul.2d	v2, v2, v31[0]
    2990: 4e62d6a2     	fadd.2d	v2, v21, v2
    2994: 4fdf9863     	fmul.2d	v3, v3, v31[1]
    2998: 4e63d455     	fadd.2d	v21, v2, v3
    299c: 4fdf9000     	fmul.2d	v0, v0, v31[0]
    29a0: 4e60d6c0     	fadd.2d	v0, v22, v0
    29a4: 4fdf983f     	fmul.2d	v31, v1, v31[1]
    29a8: 4e7fd416     	fadd.2d	v22, v0, v31
    29ac: b5fff728     	cbnz	x8, 0x2890 <_mech_compact_closed_v2+0x2890>
    29b0: 3d800032     	str	q18, [x1]
    29b4: 3d800433     	str	q19, [x1, #16]
    29b8: 3d800834     	str	q20, [x1, #32]
    29bc: 3d800c35     	str	q21, [x1, #48]
    29c0: 3d801036     	str	q22, [x1, #64]
    29c4: d2800008     	mov	x8, #0
    29c8: d10004c9     	sub	x9, x6, #1
    29cc: eb09011f     	cmp	x8, x9
    29d0: 54000b23     	b.lo	0x2b34 <_mech_compact_closed_v2+0x2b34>
    29d4: eb1402bf     	cmp	x21, x20
    29d8: 54000480     	b.eq	0x2a68 <_mech_compact_closed_v2+0x2a68>
    29dc: d2800007     	mov	x7, #0
    29e0: cb0702a6     	sub	x6, x21, x7
    29e4: f10008df     	cmp	x6, #2
    29e8: 54000322     	b.hs	0x2a4c <_mech_compact_closed_v2+0x2a4c>
    29ec: eb1500ff     	cmp	x7, x21
    29f0: 540000a2     	b.hs	0x2a04 <_mech_compact_closed_v2+0x2a04>
    29f4: fc6778a0     	ldr	d0, [x5, x7, lsl #3]
    29f8: fc677861     	ldr	d1, [x3, x7, lsl #3]
    29fc: 1e612800     	fadd	d0, d0, d1
    2a00: fc277860     	str	d0, [x3, x7, lsl #3]
    2a04: d2800005     	mov	x5, #0
    2a08: cb050286     	sub	x6, x20, x5
    2a0c: f10008df     	cmp	x6, #2
    2a10: 54000102     	b.hs	0x2a30 <_mech_compact_closed_v2+0x2a30>
    2a14: eb1400bf     	cmp	x5, x20
    2a18: 540005c2     	b.hs	0x2ad0 <_mech_compact_closed_v2+0x2ad0>
    2a1c: fc657880     	ldr	d0, [x4, x5, lsl #3]
    2a20: fc657821     	ldr	d1, [x1, x5, lsl #3]
    2a24: 1e612800     	fadd	d0, d0, d1
    2a28: fc257820     	str	d0, [x1, x5, lsl #3]
    2a2c: 14000029     	b	0x2ad0 <_mech_compact_closed_v2+0x2ad0>
    2a30: d37df0a6     	lsl	x6, x5, #3
    2a34: 3ce66880     	ldr	q0, [x4, x6]
    2a38: 3ce66821     	ldr	q1, [x1, x6]
    2a3c: 4e61d400     	fadd.2d	v0, v0, v1
    2a40: 3ca66820     	str	q0, [x1, x6]
    2a44: 910008a5     	add	x5, x5, #2
    2a48: 17fffff0     	b	0x2a08 <_mech_compact_closed_v2+0x2a08>
    2a4c: d37df0e6     	lsl	x6, x7, #3
    2a50: 3ce668a0     	ldr	q0, [x5, x6]
    2a54: 3ce66861     	ldr	q1, [x3, x6]
    2a58: 4e61d400     	fadd.2d	v0, v0, v1
    2a5c: 3ca66860     	str	q0, [x3, x6]
    2a60: 910008e7     	add	x7, x7, #2
    2a64: 17ffffdf     	b	0x29e0 <_mech_compact_closed_v2+0x29e0>
    2a68: 927ffaa7     	and	x7, x21, #0xfffffffffffffffe
    2a6c: d2800006     	mov	x6, #0
    2a70: b40001c7     	cbz	x7, 0x2aa8 <_mech_compact_closed_v2+0x2aa8>
    2a74: d37df0c7     	lsl	x7, x6, #3
    2a78: 3ce768a1     	ldr	q1, [x5, x7]
    2a7c: 3ce76862     	ldr	q2, [x3, x7]
    2a80: 4e62d421     	fadd.2d	v1, v1, v2
    2a84: 3ca76861     	str	q1, [x3, x7]
    2a88: 3ce76882     	ldr	q2, [x4, x7]
    2a8c: 3ce76823     	ldr	q3, [x1, x7]
    2a90: 4e63d442     	fadd.2d	v2, v2, v3
    2a94: 3ca76822     	str	q2, [x1, x7]
    2a98: 910008c6     	add	x6, x6, #2
    2a9c: 927ffaa7     	and	x7, x21, #0xfffffffffffffffe
    2aa0: eb0700df     	cmp	x6, x7
    2aa4: 54fffe83     	b.lo	0x2a74 <_mech_compact_closed_v2+0x2a74>
    2aa8: 36000155     	tbz	w21, #0, 0x2ad0 <_mech_compact_closed_v2+0x2ad0>
    2aac: 927ffaa9     	and	x9, x21, #0xfffffffffffffffe
    2ab0: fc6978b0     	ldr	d16, [x5, x9, lsl #3]
    2ab4: fc697871     	ldr	d17, [x3, x9, lsl #3]
    2ab8: 1e712a10     	fadd	d16, d16, d17
    2abc: fc297870     	str	d16, [x3, x9, lsl #3]
    2ac0: fc697890     	ldr	d16, [x4, x9, lsl #3]
    2ac4: fc697831     	ldr	d17, [x1, x9, lsl #3]
    2ac8: 1e712a10     	fadd	d16, d16, d17
    2acc: fc297830     	str	d16, [x1, x9, lsl #3]
    2ad0: f9000043     	str	x3, [x2]
    2ad4: f9000455     	str	x21, [x2, #8]
    2ad8: f9000855     	str	x21, [x2, #16]
    2adc: f9000c55     	str	x21, [x2, #24]
    2ae0: d2800023     	mov	x3, #1
    2ae4: f9001043     	str	x3, [x2, #32]
    2ae8: f9001440     	str	x0, [x2, #40]
    2aec: f9001841     	str	x1, [x2, #48]
    2af0: f9001c54     	str	x20, [x2, #56]
    2af4: f9002054     	str	x20, [x2, #64]
    2af8: f9002454     	str	x20, [x2, #72]
    2afc: f9002843     	str	x3, [x2, #80]
    2b00: 9100c000     	add	x0, x0, #48
    2b04: f9002c40     	str	x0, [x2, #88]
    2b08: d2800001     	mov	x1, #0
    2b0c: aa0103e0     	mov	x0, x1
    2b10: 910703ff     	add	sp, sp, #448
    2b14: 6cc127e8     	ldp	d8, d9, [sp], #16
    2b18: a8c153f3     	ldp	x19, x20, [sp], #16
    2b1c: a8c15bf5     	ldp	x21, x22, [sp], #16
    2b20: a8c163f7     	ldp	x23, x24, [sp], #16
    2b24: a8c16bf9     	ldp	x25, x26, [sp], #16
    2b28: a8c173fb     	ldp	x27, x28, [sp], #16
    2b2c: a8c17bfd     	ldp	x29, x30, [sp], #16
    2b30: d65f0fff     	retab
    2b34: 91000508     	add	x8, x8, #1
    2b38: d2800a0a     	mov	x10, #80
    2b3c: 9b0a7d09     	mul	x9, x8, x10
    2b40: 3ce96b9a     	ldr	q26, [x28, x9]
    2b44: 9100438b     	add	x11, x28, #16
    2b48: 3ce9697b     	ldr	q27, [x11, x9]
    2b4c: 9100838b     	add	x11, x28, #32
    2b50: 3ce9697c     	ldr	q28, [x11, x9]
    2b54: 9100c38b     	add	x11, x28, #48
    2b58: 3ce9697d     	ldr	q29, [x11, x9]
    2b5c: 9101038b     	add	x11, x28, #64
    2b60: 3ce9697e     	ldr	q30, [x11, x9]
    2b64: 9b0a590e     	madd	x14, x8, x10, x22
    2b68: aa0703ea     	mov	x10, x7
    2b6c: aa1703eb     	mov	x11, x23
    2b70: aa0303ec     	mov	x12, x3
    2b74: 4eb91f20     	mov.16b	v0, v25
    2b78: 4eb91f21     	mov.16b	v1, v25
    2b7c: 4eb91f22     	mov.16b	v2, v25
    2b80: 4eb91f23     	mov.16b	v3, v25
    2b84: 4eb91f3f     	mov.16b	v31, v25
    2b88: 3dc00164     	ldr	q4, [x11]
    2b8c: 3dc00197     	ldr	q23, [x12]
    2b90: 3dc001d5     	ldr	q21, [x14]
    2b94: 8b140dcd     	add	x13, x14, x20, lsl #3
    2b98: 3cfa69d6     	ldr	q22, [x14, x26]
    2b9c: 3dc005d3     	ldr	q19, [x14, #16]
    2ba0: 910041cf     	add	x15, x14, #16
    2ba4: 3cfa69f4     	ldr	q20, [x15, x26]
    2ba8: 3dc009d1     	ldr	q17, [x14, #32]
    2bac: 910081cf     	add	x15, x14, #32
    2bb0: 3cfa69f2     	ldr	q18, [x15, x26]
    2bb4: 3dc00dc7     	ldr	q7, [x14, #48]
    2bb8: 9100c1cf     	add	x15, x14, #48
    2bbc: 3cfa69f0     	ldr	q16, [x15, x26]
    2bc0: 3dc011c5     	ldr	q5, [x14, #64]
    2bc4: 910101ce     	add	x14, x14, #64
    2bc8: 3cfa69c6     	ldr	q6, [x14, x26]
    2bcc: 6e7adeb8     	fmul.2d	v24, v21, v26
    2bd0: 6e7adec8     	fmul.2d	v8, v22, v26
    2bd4: 4ec81b09     	uzp1.2d	v9, v24, v8
    2bd8: 4e69d6f7     	fadd.2d	v23, v23, v9
    2bdc: 4ec85b18     	uzp2.2d	v24, v24, v8
    2be0: 4e78d6f7     	fadd.2d	v23, v23, v24
    2be4: 6e7bde78     	fmul.2d	v24, v19, v27
    2be8: 6e7bde88     	fmul.2d	v8, v20, v27
    2bec: 4ec81b09     	uzp1.2d	v9, v24, v8
    2bf0: 4e69d6f7     	fadd.2d	v23, v23, v9
    2bf4: 4ec85b18     	uzp2.2d	v24, v24, v8
    2bf8: 4e78d6f7     	fadd.2d	v23, v23, v24
    2bfc: 6e7cde38     	fmul.2d	v24, v17, v28
    2c00: 6e7cde48     	fmul.2d	v8, v18, v28
    2c04: 4ec81b09     	uzp1.2d	v9, v24, v8
    2c08: 4e69d6f7     	fadd.2d	v23, v23, v9
    2c0c: 4ec85b18     	uzp2.2d	v24, v24, v8
    2c10: 4e78d6f7     	fadd.2d	v23, v23, v24
    2c14: 6e7ddcf8     	fmul.2d	v24, v7, v29
    2c18: 6e7dde08     	fmul.2d	v8, v16, v29
    2c1c: 4ec81b09     	uzp1.2d	v9, v24, v8
    2c20: 4e69d6f7     	fadd.2d	v23, v23, v9
    2c24: 4ec85b18     	uzp2.2d	v24, v24, v8
    2c28: 4e78d6f7     	fadd.2d	v23, v23, v24
    2c2c: 6e7edcb8     	fmul.2d	v24, v5, v30
    2c30: 6e7edcc8     	fmul.2d	v8, v6, v30
    2c34: 4ec81b09     	uzp1.2d	v9, v24, v8
    2c38: 4e69d6f7     	fadd.2d	v23, v23, v9
    2c3c: 4ec85b18     	uzp2.2d	v24, v24, v8
    2c40: 4e78d6f7     	fadd.2d	v23, v23, v24
    2c44: 3d800197     	str	q23, [x12]
    2c48: d100054a     	sub	x10, x10, #1
    2c4c: 8b140dae     	add	x14, x13, x20, lsl #3
    2c50: 9100418c     	add	x12, x12, #16
    2c54: 9100416b     	add	x11, x11, #16
    2c58: 4fc492b5     	fmul.2d	v21, v21, v4[0]
    2c5c: 4e75d463     	fadd.2d	v3, v3, v21
    2c60: 4fc49ad5     	fmul.2d	v21, v22, v4[1]
    2c64: 4e75d463     	fadd.2d	v3, v3, v21
    2c68: 4fc49273     	fmul.2d	v19, v19, v4[0]
    2c6c: 4e73d442     	fadd.2d	v2, v2, v19
    2c70: 4fc49a93     	fmul.2d	v19, v20, v4[1]
    2c74: 4e73d442     	fadd.2d	v2, v2, v19
    2c78: 4fc49231     	fmul.2d	v17, v17, v4[0]
    2c7c: 4e71d7ff     	fadd.2d	v31, v31, v17
    2c80: 4fc49a51     	fmul.2d	v17, v18, v4[1]
    2c84: 4e71d7ff     	fadd.2d	v31, v31, v17
    2c88: 4fc490e7     	fmul.2d	v7, v7, v4[0]
    2c8c: 4e67d421     	fadd.2d	v1, v1, v7
    2c90: 4fc49a07     	fmul.2d	v7, v16, v4[1]
    2c94: 4e67d421     	fadd.2d	v1, v1, v7
    2c98: 4fc490a5     	fmul.2d	v5, v5, v4[0]
    2c9c: 4e65d400     	fadd.2d	v0, v0, v5
    2ca0: 4fc498c4     	fmul.2d	v4, v6, v4[1]
    2ca4: 4e64d400     	fadd.2d	v0, v0, v4
    2ca8: b5fff70a     	cbnz	x10, 0x2b88 <_mech_compact_closed_v2+0x2b88>
    2cac: 3ca96823     	str	q3, [x1, x9]
    2cb0: 9100402a     	add	x10, x1, #16
    2cb4: 3ca96942     	str	q2, [x10, x9]
    2cb8: 9100802a     	add	x10, x1, #32
    2cbc: 3ca9695f     	str	q31, [x10, x9]
    2cc0: 9100c02a     	add	x10, x1, #48
    2cc4: 3ca96941     	str	q1, [x10, x9]
    2cc8: 9101002a     	add	x10, x1, #64
    2ccc: 3ca96940     	str	q0, [x10, x9]
    2cd0: 17ffff3e     	b	0x29c8 <_mech_compact_closed_v2+0x29c8>
    2cd4: f80703e6     	stur	x6, [sp, #112]
    2cd8: f80783fa     	stur	x26, [sp, #120]
    2cdc: f80803e7     	stur	x7, [sp, #128]
    2ce0: f90097ec     	str	x12, [sp, #296]
    2ce4: f9009bed     	str	x13, [sp, #304]
    2ce8: f900a3eb     	str	x11, [sp, #320]
    2cec: f900bbe4     	str	x4, [sp, #368]
    2cf0: f900bfe5     	str	x5, [sp, #376]
    2cf4: f900c3e0     	str	x0, [sp, #384]
    2cf8: f900c7e3     	str	x3, [sp, #392]
    2cfc: f900cbe2     	str	x2, [sp, #400]
    2d00: f900cfee     	str	x14, [sp, #408]
    2d04: f900d3ef     	str	x15, [sp, #416]
    2d08: f900d7e9     	str	x9, [sp, #424]
    2d0c: f900dbf8     	str	x24, [sp, #432]
    2d10: f900dfe8     	str	x8, [sp, #440]
    2d14: 17fff591     	b	0x358 <_mech_compact_closed_v2+0x358>
    2d18: f80703e6     	stur	x6, [sp, #112]
    2d1c: f80783fa     	stur	x26, [sp, #120]
    2d20: f90097ec     	str	x12, [sp, #296]
    2d24: f9009bed     	str	x13, [sp, #304]
    2d28: f900a3eb     	str	x11, [sp, #320]
    2d2c: f900bbe4     	str	x4, [sp, #368]
    2d30: f900bfe5     	str	x5, [sp, #376]
    2d34: f900c3e0     	str	x0, [sp, #384]
    2d38: f900c7e3     	str	x3, [sp, #392]
    2d3c: f900cbe2     	str	x2, [sp, #400]
    2d40: f900cfee     	str	x14, [sp, #408]
    2d44: f900d3ef     	str	x15, [sp, #416]
    2d48: f900d7e9     	str	x9, [sp, #424]
    2d4c: f900dbf8     	str	x24, [sp, #432]
    2d50: f900dfe8     	str	x8, [sp, #440]
    2d54: 17fff581     	b	0x358 <_mech_compact_closed_v2+0x358>
    2d58: f80703e6     	stur	x6, [sp, #112]
    2d5c: f80783fa     	stur	x26, [sp, #120]
    2d60: f90097ec     	str	x12, [sp, #296]
    2d64: f9009bed     	str	x13, [sp, #304]
    2d68: f900a3eb     	str	x11, [sp, #320]
    2d6c: f900bbe4     	str	x4, [sp, #368]
    2d70: f900bfe5     	str	x5, [sp, #376]
    2d74: f900c3e0     	str	x0, [sp, #384]
    2d78: f900c7e3     	str	x3, [sp, #392]
    2d7c: f900cbe2     	str	x2, [sp, #400]
    2d80: f900cfee     	str	x14, [sp, #408]
    2d84: f900d3ef     	str	x15, [sp, #416]
    2d88: f900d7e9     	str	x9, [sp, #424]
    2d8c: f900dbf8     	str	x24, [sp, #432]
    2d90: 17fff572     	b	0x358 <_mech_compact_closed_v2+0x358>
    2d94: f80703e6     	stur	x6, [sp, #112]
    2d98: f80783fa     	stur	x26, [sp, #120]
    2d9c: f90097ec     	str	x12, [sp, #296]
    2da0: f9009bed     	str	x13, [sp, #304]
    2da4: f900a3eb     	str	x11, [sp, #320]
    2da8: f900bbe4     	str	x4, [sp, #368]
    2dac: f900bfe5     	str	x5, [sp, #376]
    2db0: f900c3e0     	str	x0, [sp, #384]
    2db4: f900c7e3     	str	x3, [sp, #392]
    2db8: f900cbe2     	str	x2, [sp, #400]
    2dbc: f900cfee     	str	x14, [sp, #408]
    2dc0: f900d3ef     	str	x15, [sp, #416]
    2dc4: f900d7e9     	str	x9, [sp, #424]
    2dc8: 17fff564     	b	0x358 <_mech_compact_closed_v2+0x358>
    2dcc: f80703e6     	stur	x6, [sp, #112]
    2dd0: f80783fa     	stur	x26, [sp, #120]
    2dd4: f90097ec     	str	x12, [sp, #296]
    2dd8: f9009bed     	str	x13, [sp, #304]
    2ddc: f900a3eb     	str	x11, [sp, #320]
    2de0: f900bbe4     	str	x4, [sp, #368]
    2de4: f900bfe5     	str	x5, [sp, #376]
    2de8: f900c3e0     	str	x0, [sp, #384]
    2dec: f900c7e3     	str	x3, [sp, #392]
    2df0: f900cbe2     	str	x2, [sp, #400]
    2df4: f900cfee     	str	x14, [sp, #408]
    2df8: f900d3ef     	str	x15, [sp, #416]
    2dfc: f900d7e9     	str	x9, [sp, #424]
    2e00: 17fff556     	b	0x358 <_mech_compact_closed_v2+0x358>
    2e04: f90097ec     	str	x12, [sp, #296]
    2e08: f9009bed     	str	x13, [sp, #304]
    2e0c: f900a3eb     	str	x11, [sp, #320]
    2e10: f900bbe4     	str	x4, [sp, #368]
    2e14: f900c3e0     	str	x0, [sp, #384]
    2e18: f900c7e3     	str	x3, [sp, #392]
    2e1c: f900cbe2     	str	x2, [sp, #400]
    2e20: f900cfee     	str	x14, [sp, #408]
    2e24: f900d3ef     	str	x15, [sp, #416]
    2e28: f900d7e9     	str	x9, [sp, #424]
    2e2c: 17fff54b     	b	0x358 <_mech_compact_closed_v2+0x358>
    2e30: f90097ec     	str	x12, [sp, #296]
    2e34: f9009bed     	str	x13, [sp, #304]
    2e38: f900a3eb     	str	x11, [sp, #320]
    2e3c: f900bbe4     	str	x4, [sp, #368]
    2e40: f900c3e0     	str	x0, [sp, #384]
    2e44: f900c7e3     	str	x3, [sp, #392]
    2e48: f900cbe2     	str	x2, [sp, #400]
    2e4c: f900cfee     	str	x14, [sp, #408]
    2e50: f900d3ef     	str	x15, [sp, #416]
    2e54: f900d7e9     	str	x9, [sp, #424]
    2e58: 17fff540     	b	0x358 <_mech_compact_closed_v2+0x358>
    2e5c: f90097ec     	str	x12, [sp, #296]
    2e60: f9009bed     	str	x13, [sp, #304]
    2e64: f900a3eb     	str	x11, [sp, #320]
    2e68: f900bbe4     	str	x4, [sp, #368]
    2e6c: f900d7e9     	str	x9, [sp, #424]
    2e70: 17fff53a     	b	0x358 <_mech_compact_closed_v2+0x358>
    2e74: f90097ec     	str	x12, [sp, #296]
    2e78: f9009bed     	str	x13, [sp, #304]
    2e7c: f900a3eb     	str	x11, [sp, #320]
    2e80: f900bbe4     	str	x4, [sp, #368]
    2e84: 17fff535     	b	0x358 <_mech_compact_closed_v2+0x358>
    2e88: f90097ec     	str	x12, [sp, #296]
    2e8c: f9009bed     	str	x13, [sp, #304]
    2e90: f900a3eb     	str	x11, [sp, #320]
    2e94: f900bbe4     	str	x4, [sp, #368]
    2e98: 17fff530     	b	0x358 <_mech_compact_closed_v2+0x358>
    2e9c: f900bbe4     	str	x4, [sp, #368]
    2ea0: 17fff52e     	b	0x358 <_mech_compact_closed_v2+0x358>
    2ea4: f900bbe4     	str	x4, [sp, #368]
    2ea8: 17fff52c     	b	0x358 <_mech_compact_closed_v2+0x358>
    2eac: f900bbe4     	str	x4, [sp, #368]
    2eb0: 17fff52a     	b	0x358 <_mech_compact_closed_v2+0x358>
    2eb4: f94087e1     	ldr	x1, [sp, #264]
    2eb8: 14000046     	b	0x2fd0 <_mech_compact_closed_v2+0x2fd0>
    2ebc: f94087e1     	ldr	x1, [sp, #264]
    2ec0: 14000044     	b	0x2fd0 <_mech_compact_closed_v2+0x2fd0>
    2ec4: f94087e1     	ldr	x1, [sp, #264]
    2ec8: 14000042     	b	0x2fd0 <_mech_compact_closed_v2+0x2fd0>
    2ecc: f94087e1     	ldr	x1, [sp, #264]
    2ed0: 14000040     	b	0x2fd0 <_mech_compact_closed_v2+0x2fd0>
    2ed4: f94087e1     	ldr	x1, [sp, #264]
    2ed8: 1400003e     	b	0x2fd0 <_mech_compact_closed_v2+0x2fd0>
    2edc: f94087e1     	ldr	x1, [sp, #264]
    2ee0: 1400003c     	b	0x2fd0 <_mech_compact_closed_v2+0x2fd0>
    2ee4: f94087e1     	ldr	x1, [sp, #264]
    2ee8: 1400003a     	b	0x2fd0 <_mech_compact_closed_v2+0x2fd0>
    2eec: f94087e1     	ldr	x1, [sp, #264]
    2ef0: 14000038     	b	0x2fd0 <_mech_compact_closed_v2+0x2fd0>
    2ef4: f94087e1     	ldr	x1, [sp, #264]
    2ef8: 14000036     	b	0x2fd0 <_mech_compact_closed_v2+0x2fd0>
    2efc: f94087e1     	ldr	x1, [sp, #264]
    2f00: 14000034     	b	0x2fd0 <_mech_compact_closed_v2+0x2fd0>
    2f04: f94087e1     	ldr	x1, [sp, #264]
    2f08: 14000032     	b	0x2fd0 <_mech_compact_closed_v2+0x2fd0>
    2f0c: f94087e1     	ldr	x1, [sp, #264]
    2f10: 14000030     	b	0x2fd0 <_mech_compact_closed_v2+0x2fd0>
    2f14: f94087e1     	ldr	x1, [sp, #264]
    2f18: 1400002e     	b	0x2fd0 <_mech_compact_closed_v2+0x2fd0>
    2f1c: f94087e1     	ldr	x1, [sp, #264]
    2f20: 1400002c     	b	0x2fd0 <_mech_compact_closed_v2+0x2fd0>
    2f24: d2800081     	mov	x1, #4
    2f28: 910703ff     	add	sp, sp, #448
    2f2c: 6cc127e8     	ldp	d8, d9, [sp], #16
    2f30: a8c153f3     	ldp	x19, x20, [sp], #16
    2f34: a8c15bf5     	ldp	x21, x22, [sp], #16
    2f38: a8c163f7     	ldp	x23, x24, [sp], #16
    2f3c: a8c16bf9     	ldp	x25, x26, [sp], #16
    2f40: a8c173fb     	ldp	x27, x28, [sp], #16
    2f44: a8c17bfd     	ldp	x29, x30, [sp], #16
    2f48: d65f0fff     	retab
    2f4c: 14000017     	b	0x2fa8 <_mech_compact_closed_v2+0x2fa8>
    2f50: f84e83e1     	ldur	x1, [sp, #232]
    2f54: 14000002     	b	0x2f5c <_mech_compact_closed_v2+0x2f5c>
    2f58: f84e83e1     	ldur	x1, [sp, #232]
    2f5c: 910703ff     	add	sp, sp, #448
    2f60: 6cc127e8     	ldp	d8, d9, [sp], #16
    2f64: a8c153f3     	ldp	x19, x20, [sp], #16
    2f68: a8c15bf5     	ldp	x21, x22, [sp], #16
    2f6c: a8c163f7     	ldp	x23, x24, [sp], #16
    2f70: a8c16bf9     	ldp	x25, x26, [sp], #16
    2f74: a8c173fb     	ldp	x27, x28, [sp], #16
    2f78: a8c17bfd     	ldp	x29, x30, [sp], #16
    2f7c: d65f0fff     	retab
    2f80: d28000c1     	mov	x1, #6
    2f84: 910703ff     	add	sp, sp, #448
    2f88: 6cc127e8     	ldp	d8, d9, [sp], #16
    2f8c: a8c153f3     	ldp	x19, x20, [sp], #16
    2f90: a8c15bf5     	ldp	x21, x22, [sp], #16
    2f94: a8c163f7     	ldp	x23, x24, [sp], #16
    2f98: a8c16bf9     	ldp	x25, x26, [sp], #16
    2f9c: a8c173fb     	ldp	x27, x28, [sp], #16
    2fa0: a8c17bfd     	ldp	x29, x30, [sp], #16
    2fa4: d65f0fff     	retab
    2fa8: d28000a1     	mov	x1, #5
    2fac: 910703ff     	add	sp, sp, #448
    2fb0: 6cc127e8     	ldp	d8, d9, [sp], #16
    2fb4: a8c153f3     	ldp	x19, x20, [sp], #16
    2fb8: a8c15bf5     	ldp	x21, x22, [sp], #16
    2fbc: a8c163f7     	ldp	x23, x24, [sp], #16
    2fc0: a8c16bf9     	ldp	x25, x26, [sp], #16
    2fc4: a8c173fb     	ldp	x27, x28, [sp], #16
    2fc8: a8c17bfd     	ldp	x29, x30, [sp], #16
    2fcc: d65f0fff     	retab
    2fd0: f94087e1     	ldr	x1, [sp, #264]
    2fd4: 910703ff     	add	sp, sp, #448
    2fd8: 6cc127e8     	ldp	d8, d9, [sp], #16
    2fdc: a8c153f3     	ldp	x19, x20, [sp], #16
    2fe0: a8c15bf5     	ldp	x21, x22, [sp], #16
    2fe4: a8c163f7     	ldp	x23, x24, [sp], #16
    2fe8: a8c16bf9     	ldp	x25, x26, [sp], #16
    2fec: a8c173fb     	ldp	x27, x28, [sp], #16
    2ff0: a8c17bfd     	ldp	x29, x30, [sp], #16
    2ff4: d65f0fff     	retab
    2ff8: d2800041     	mov	x1, #2
    2ffc: 910703ff     	add	sp, sp, #448
    3000: 6cc127e8     	ldp	d8, d9, [sp], #16
    3004: a8c153f3     	ldp	x19, x20, [sp], #16
    3008: a8c15bf5     	ldp	x21, x22, [sp], #16
    300c: a8c163f7     	ldp	x23, x24, [sp], #16
    3010: a8c16bf9     	ldp	x25, x26, [sp], #16
    3014: a8c173fb     	ldp	x27, x28, [sp], #16
    3018: a8c17bfd     	ldp	x29, x30, [sp], #16
    301c: d65f0fff     	retab
    3020: 0000c11f     	udf	#49439
    3024: 0000c11f     	udf	#49439
