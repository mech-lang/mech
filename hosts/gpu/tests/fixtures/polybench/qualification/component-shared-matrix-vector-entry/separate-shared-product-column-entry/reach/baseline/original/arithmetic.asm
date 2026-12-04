
/private/tmp/mech-polybench-optimization/projection-triangular-seed-loop/full/entry/mvt/original/entry.o:	file format mach-o arm64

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
      34: f9400423     	ldr	x3, [x1, #8]
      38: f9400824     	ldr	x4, [x1, #16]
      3c: f9400c35     	ldr	x21, [x1, #24]
      40: f9401034     	ldr	x20, [x1, #32]
      44: f9401438     	ldr	x24, [x1, #40]
      48: f9401826     	ldr	x6, [x1, #48]
      4c: f9401c2c     	ldr	x12, [x1, #56]
      50: f940202b     	ldr	x11, [x1, #64]
      54: f940242e     	ldr	x14, [x1, #72]
      58: f940282f     	ldr	x15, [x1, #80]
      5c: f9402c2d     	ldr	x13, [x1, #88]
      60: f940303c     	ldr	x28, [x1, #96]
      64: f940343b     	ldr	x27, [x1, #104]
      68: f940383a     	ldr	x26, [x1, #112]
      6c: f9403c22     	ldr	x2, [x1, #120]
      70: f9404033     	ldr	x19, [x1, #128]
      74: f9404425     	ldr	x5, [x1, #136]
      78: f9404820     	ldr	x0, [x1, #144]
      7c: f9404c27     	ldr	x7, [x1, #152]
      80: f900b3e7     	str	x7, [sp, #352]
      84: f9405027     	ldr	x7, [x1, #160]
      88: f900afe7     	str	x7, [sp, #344]
      8c: f9405427     	ldr	x7, [x1, #168]
      90: f900abe7     	str	x7, [sp, #336]
      94: f9405827     	ldr	x7, [x1, #176]
      98: f900a7e7     	str	x7, [sp, #328]
      9c: f9405c27     	ldr	x7, [x1, #184]
      a0: f900a3e7     	str	x7, [sp, #320]
      a4: f9406037     	ldr	x23, [x1, #192]
      a8: f9406428     	ldr	x8, [x1, #200]
      ac: f9406827     	ldr	x7, [x1, #208]
      b0: f9009be7     	str	x7, [sp, #304]
      b4: f9406c2a     	ldr	x10, [x1, #216]
      b8: f9407039     	ldr	x25, [x1, #224]
      bc: f9407429     	ldr	x9, [x1, #232]
      c0: 9b147ea1     	mul	x1, x21, x20
      c4: 9bd47ea7     	umulh	x7, x21, x20
      c8: f10000ff     	cmp	x7, #0
      cc: 9a9f07e7     	cset	x7, ne
      d0: 53001ce7     	uxtb	w7, w7
      d4: 710000ff     	cmp	w7, #0
      d8: 54015c41     	b.ne	0x2c60 <_mech_compact_closed_v2+0x2c60>
      dc: 92fe0007     	mov	x7, #1152921504606846975
      e0: eb03003f     	cmp	x1, x3
      e4: fa440062     	ccmp	x3, x4, #2, eq
      e8: f80803e4     	stur	x4, [sp, #128]
      ec: fa479062     	ccmp	x3, x7, #2, ls
      f0: 54015da8     	b.hi	0x2ca4 <_mech_compact_closed_v2+0x2ca4>
      f4: d37df061     	lsl	x1, x3, #3
      f8: ab0102c1     	adds	x1, x22, x1
      fc: 9a9f37e1     	cset	x1, hs
     100: f100007f     	cmp	x3, #0
     104: f900dbe3     	str	x3, [sp, #432]
     108: 9a9f17e3     	cset	x3, eq
     10c: f10002df     	cmp	x22, #0
     110: 9a9f07e4     	cset	x4, ne
     114: 2a040063     	orr	w3, w3, w4
     118: 92400ac4     	and	x4, x22, #0x7
     11c: f100009f     	cmp	x4, #0
     120: 9a9f17e4     	cset	x4, eq
     124: 0a040063     	and	w3, w3, w4
     128: 53001c21     	uxtb	w1, w1
     12c: 7100003f     	cmp	w1, #0
     130: 9a9f17e1     	cset	x1, eq
     134: 0a010061     	and	w1, w3, w1
     138: 53001c21     	uxtb	w1, w1
     13c: b4015d41     	cbz	x1, 0x2ce4 <_mech_compact_closed_v2+0x2ce4>
     140: f100031f     	cmp	x24, #0
     144: f900d7f8     	str	x24, [sp, #424]
     148: 54000200     	b.eq	0x188 <_mech_compact_closed_v2+0x188>
     14c: f940d7e1     	ldr	x1, [sp, #424]
     150: f80703e2     	stur	x2, [sp, #112]
     154: f80783fa     	stur	x26, [sp, #120]
     158: f90093e9     	str	x9, [sp, #288]
     15c: f90097ea     	str	x10, [sp, #296]
     160: f9009fe8     	str	x8, [sp, #312]
     164: f900b7e0     	str	x0, [sp, #360]
     168: f900bbe5     	str	x5, [sp, #368]
     16c: f900bfed     	str	x13, [sp, #376]
     170: f900c3ef     	str	x15, [sp, #384]
     174: f900c7ee     	str	x14, [sp, #392]
     178: f900cbeb     	str	x11, [sp, #400]
     17c: f900cfec     	str	x12, [sp, #408]
     180: f900d3e6     	str	x6, [sp, #416]
     184: 14000079     	b	0x368 <_mech_compact_closed_v2+0x368>
     188: f10002bf     	cmp	x21, #0
     18c: 54015ca0     	b.eq	0x2d20 <_mech_compact_closed_v2+0x2d20>
     190: f100029f     	cmp	x20, #0
     194: 54015e20     	b.eq	0x2d58 <_mech_compact_closed_v2+0x2d58>
     198: d2800023     	mov	x3, #1
     19c: d2800001     	mov	x1, #0
     1a0: eb14037f     	cmp	x27, x20
     1a4: fa540040     	ccmp	x2, x20, #0, eq
     1a8: f80703e2     	stur	x2, [sp, #112]
     1ac: fa430260     	ccmp	x19, x3, #0, eq
     1b0: fa540340     	ccmp	x26, x20, #0, eq
     1b4: f80783fa     	stur	x26, [sp, #120]
     1b8: fa4120a0     	ccmp	x5, x1, #0, hs
     1bc: f900bbe5     	str	x5, [sp, #368]
     1c0: 54015e81     	b.ne	0x2d90 <_mech_compact_closed_v2+0x2d90>
     1c4: d37df29a     	lsl	x26, x20, #3
     1c8: ab1a0381     	adds	x1, x28, x26
     1cc: 9a9f37e3     	cset	x3, hs
     1d0: 92400b81     	and	x1, x28, #0x7
     1d4: d2800002     	mov	x2, #0
     1d8: 52800004     	mov	w4, #0
     1dc: 53001c63     	uxtb	w3, w3
     1e0: 53001c84     	uxtb	w4, w4
     1e4: f100003f     	cmp	x1, #0
     1e8: fa420384     	ccmp	x28, x2, #4, eq
     1ec: 7a441060     	ccmp	w3, w4, #0, ne
     1f0: 54015e61     	b.ne	0x2dbc <_mech_compact_closed_v2+0x2dbc>
     1f4: d2800022     	mov	x2, #1
     1f8: d2800001     	mov	x1, #0
     1fc: eb15019f     	cmp	x12, x21
     200: f900cfec     	str	x12, [sp, #408]
     204: fa5501c0     	ccmp	x14, x21, #0, eq
     208: f900c7ee     	str	x14, [sp, #392]
     20c: fa4201e0     	ccmp	x15, x2, #0, eq
     210: f900c3ef     	str	x15, [sp, #384]
     214: fa550160     	ccmp	x11, x21, #0, eq
     218: f900cbeb     	str	x11, [sp, #400]
     21c: fa4121a0     	ccmp	x13, x1, #0, hs
     220: f900bfed     	str	x13, [sp, #376]
     224: 54015e21     	b.ne	0x2de8 <_mech_compact_closed_v2+0x2de8>
     228: d37df2a1     	lsl	x1, x21, #3
     22c: ab0100c2     	adds	x2, x6, x1
     230: 9a9f37e4     	cset	x4, hs
     234: 924008c2     	and	x2, x6, #0x7
     238: d2800003     	mov	x3, #0
     23c: 52800005     	mov	w5, #0
     240: 53001c84     	uxtb	w4, w4
     244: 53001ca5     	uxtb	w5, w5
     248: f100005f     	cmp	x2, #0
     24c: fa4300c4     	ccmp	x6, x3, #4, eq
     250: f900d3e6     	str	x6, [sp, #416]
     254: 7a451080     	ccmp	w4, w5, #0, ne
     258: 54015d41     	b.ne	0x2e00 <_mech_compact_closed_v2+0x2e00>
     25c: b2407fe2     	mov	x2, #4294967295
     260: eb0202bf     	cmp	x21, x2
     264: 54015d88     	b.hi	0x2e14 <_mech_compact_closed_v2+0x2e14>
     268: d2800023     	mov	x3, #1
     26c: d2800002     	mov	x2, #0
     270: eb15011f     	cmp	x8, x21
     274: f9009fe8     	str	x8, [sp, #312]
     278: fa550140     	ccmp	x10, x21, #0, eq
     27c: f90097ea     	str	x10, [sp, #296]
     280: fa430320     	ccmp	x25, x3, #0, eq
     284: f9409be8     	ldr	x8, [sp, #304]
     288: fa550100     	ccmp	x8, x21, #0, eq
     28c: fa422120     	ccmp	x9, x2, #0, hs
     290: f90093e9     	str	x9, [sp, #288]
     294: 54015ca1     	b.ne	0x2e28 <_mech_compact_closed_v2+0x2e28>
     298: ab0102e1     	adds	x1, x23, x1
     29c: 9a9f37e3     	cset	x3, hs
     2a0: 92400ae1     	and	x1, x23, #0x7
     2a4: d2800002     	mov	x2, #0
     2a8: 52800004     	mov	w4, #0
     2ac: 53001c63     	uxtb	w3, w3
     2b0: 53001c84     	uxtb	w4, w4
     2b4: f100003f     	cmp	x1, #0
     2b8: fa4202e4     	ccmp	x23, x2, #4, eq
     2bc: 7a441060     	ccmp	w3, w4, #0, ne
     2c0: 54015b81     	b.ne	0x2e30 <_mech_compact_closed_v2+0x2e30>
     2c4: d2800022     	mov	x2, #1
     2c8: d2800001     	mov	x1, #0
     2cc: f940b3e3     	ldr	x3, [sp, #352]
     2d0: eb14007f     	cmp	x3, x20
     2d4: f940abe5     	ldr	x5, [sp, #336]
     2d8: fa5400a0     	ccmp	x5, x20, #0, eq
     2dc: f940a7e7     	ldr	x7, [sp, #328]
     2e0: fa4200e0     	ccmp	x7, x2, #0, eq
     2e4: f940aff8     	ldr	x24, [sp, #344]
     2e8: fa540300     	ccmp	x24, x20, #0, eq
     2ec: f940a3e4     	ldr	x4, [sp, #320]
     2f0: fa412080     	ccmp	x4, x1, #0, hs
     2f4: 54015a21     	b.ne	0x2e38 <_mech_compact_closed_v2+0x2e38>
     2f8: ab1a0001     	adds	x1, x0, x26
     2fc: 9a9f37e3     	cset	x3, hs
     300: 92400801     	and	x1, x0, #0x7
     304: d2800002     	mov	x2, #0
     308: 52800004     	mov	w4, #0
     30c: 53001c63     	uxtb	w3, w3
     310: 53001c84     	uxtb	w4, w4
     314: f100003f     	cmp	x1, #0
     318: fa420004     	ccmp	x0, x2, #4, eq
     31c: f900b7e0     	str	x0, [sp, #360]
     320: 7a441060     	ccmp	w3, w4, #0, ne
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
     358: f940d7e1     	ldr	x1, [sp, #424]
     35c: b5000061     	cbnz	x1, 0x368 <_mech_compact_closed_v2+0x368>
     360: f940bfe1     	ldr	x1, [sp, #376]
     364: 14000006     	b	0x37c <_mech_compact_closed_v2+0x37c>
     368: f9400027     	ldr	x7, [x1]
     36c: 910004e7     	add	x7, x7, #1
     370: f9000027     	str	x7, [x1]
     374: f900d7e1     	str	x1, [sp, #424]
     378: f940bfe1     	ldr	x1, [sp, #376]
     37c: b5000081     	cbnz	x1, 0x38c <_mech_compact_closed_v2+0x38c>
     380: f900bfe1     	str	x1, [sp, #376]
     384: f940bbe1     	ldr	x1, [sp, #368]
     388: 14000006     	b	0x3a0 <_mech_compact_closed_v2+0x3a0>
     38c: f940002b     	ldr	x11, [x1]
     390: 9100056b     	add	x11, x11, #1
     394: f900002b     	str	x11, [x1]
     398: f900bfe1     	str	x1, [sp, #376]
     39c: f940bbe1     	ldr	x1, [sp, #368]
     3a0: b5000081     	cbnz	x1, 0x3b0 <_mech_compact_closed_v2+0x3b0>
     3a4: f900bbe1     	str	x1, [sp, #368]
     3a8: f940a3e1     	ldr	x1, [sp, #320]
     3ac: 14000006     	b	0x3c4 <_mech_compact_closed_v2+0x3c4>
     3b0: f940002f     	ldr	x15, [x1]
     3b4: 910005ef     	add	x15, x15, #1
     3b8: f900002f     	str	x15, [x1]
     3bc: f900bbe1     	str	x1, [sp, #368]
     3c0: f940a3e1     	ldr	x1, [sp, #320]
     3c4: b5000081     	cbnz	x1, 0x3d4 <_mech_compact_closed_v2+0x3d4>
     3c8: f900a3e1     	str	x1, [sp, #320]
     3cc: f94093e1     	ldr	x1, [sp, #288]
     3d0: 14000006     	b	0x3e8 <_mech_compact_closed_v2+0x3e8>
     3d4: f9400020     	ldr	x0, [x1]
     3d8: 91000400     	add	x0, x0, #1
     3dc: f9000020     	str	x0, [x1]
     3e0: f900a3e1     	str	x1, [sp, #320]
     3e4: f94093e1     	ldr	x1, [sp, #288]
     3e8: b5000061     	cbnz	x1, 0x3f4 <_mech_compact_closed_v2+0x3f4>
     3ec: f90093e1     	str	x1, [sp, #288]
     3f0: 14000005     	b	0x404 <_mech_compact_closed_v2+0x404>
     3f4: f9400020     	ldr	x0, [x1]
     3f8: 91000400     	add	x0, x0, #1
     3fc: f9000020     	str	x0, [x1]
     400: f90093e1     	str	x1, [sp, #288]
     404: 9b147ea1     	mul	x1, x21, x20
     408: 9bd47ea0     	umulh	x0, x21, x20
     40c: f100001f     	cmp	x0, #0
     410: 9a9f07e2     	cset	x2, ne
     414: 52928060     	mov	w0, #37891
     418: 72a00020     	movk	w0, #1, lsl #16
     41c: 53001c42     	uxtb	w2, w2
     420: 7100005f     	cmp	w2, #0
     424: 54015b01     	b.ne	0x2f84 <_mech_compact_closed_v2+0x2f84>
     428: f940dbe2     	ldr	x2, [sp, #432]
     42c: eb02003f     	cmp	x1, x2
     430: 9a9f17e0     	cset	x0, eq
     434: f84803e1     	ldur	x1, [sp, #128]
     438: eb01005f     	cmp	x2, x1
     43c: 9a9f87e1     	cset	x1, ls
     440: 0a010000     	and	w0, w0, w1
     444: f9008fe1     	str	x1, [sp, #280]
     448: 92fe0001     	mov	x1, #1152921504606846975
     44c: 92fe0003     	mov	x3, #1152921504606846975
     450: eb03005f     	cmp	x2, x3
     454: 9a9f87e4     	cset	x4, ls
     458: 0a040003     	and	w3, w0, w4
     45c: f90087e4     	str	x4, [sp, #264]
     460: 52928060     	mov	w0, #37891
     464: 72a00020     	movk	w0, #1, lsl #16
     468: 53001c63     	uxtb	w3, w3
     46c: b40158c3     	cbz	x3, 0x2f84 <_mech_compact_closed_v2+0x2f84>
     470: d2800060     	mov	x0, #3
     474: f90083e0     	str	x0, [sp, #256]
     478: d37df040     	lsl	x0, x2, #3
     47c: ab0002c3     	adds	x3, x22, x0
     480: f80f83e0     	stur	x0, [sp, #248]
     484: 9a9f37e0     	cset	x0, hs
     488: d2800003     	mov	x3, #0
     48c: f80f03e3     	stur	x3, [sp, #240]
     490: f100005f     	cmp	x2, #0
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
     4c4: f80e83e2     	stur	x2, [sp, #232]
     4c8: 52928060     	mov	w0, #37891
     4cc: 72a00020     	movk	w0, #1, lsl #16
     4d0: 53001c62     	uxtb	w2, w3
     4d4: b4015582     	cbz	x2, 0x2f84 <_mech_compact_closed_v2+0x2f84>
     4d8: f84703e2     	ldur	x2, [sp, #112]
     4dc: 9b137c43     	mul	x3, x2, x19
     4e0: 9bd37c40     	umulh	x0, x2, x19
     4e4: f100001f     	cmp	x0, #0
     4e8: 9a9f07e4     	cset	x4, ne
     4ec: 52928060     	mov	w0, #37891
     4f0: 72a00020     	movk	w0, #1, lsl #16
     4f4: 53001c84     	uxtb	w4, w4
     4f8: 7100009f     	cmp	w4, #0
     4fc: 54015441     	b.ne	0x2f84 <_mech_compact_closed_v2+0x2f84>
     500: 52928060     	mov	w0, #37891
     504: 72a00020     	movk	w0, #1, lsl #16
     508: eb1b007f     	cmp	x3, x27
     50c: f84783e3     	ldur	x3, [sp, #120]
     510: fa430362     	ccmp	x27, x3, #2, eq
     514: fa419362     	ccmp	x27, x1, #2, ls
     518: f9008be1     	str	x1, [sp, #272]
     51c: 54015348     	b.hi	0x2f84 <_mech_compact_closed_v2+0x2f84>
     520: d37df360     	lsl	x0, x27, #3
     524: ab000380     	adds	x0, x28, x0
     528: 9a9f37e0     	cset	x0, hs
     52c: f100037f     	cmp	x27, #0
     530: 9a9f17e1     	cset	x1, eq
     534: f100039f     	cmp	x28, #0
     538: 9a9f07e3     	cset	x3, ne
     53c: 2a030021     	orr	w1, w1, w3
     540: 92400b83     	and	x3, x28, #0x7
     544: f100007f     	cmp	x3, #0
     548: 9a9f17e3     	cset	x3, eq
     54c: 0a030021     	and	w1, w1, w3
     550: 53001c00     	uxtb	w0, w0
     554: 7100001f     	cmp	w0, #0
     558: 9a9f17e0     	cset	x0, eq
     55c: 0a000021     	and	w1, w1, w0
     560: 52928060     	mov	w0, #37891
     564: 72a00020     	movk	w0, #1, lsl #16
     568: 53001c21     	uxtb	w1, w1
     56c: b40150c1     	cbz	x1, 0x2f84 <_mech_compact_closed_v2+0x2f84>
     570: 52928060     	mov	w0, #37891
     574: 72a00020     	movk	w0, #1, lsl #16
     578: eb02029f     	cmp	x20, x2
     57c: 54015041     	b.ne	0x2f84 <_mech_compact_closed_v2+0x2f84>
     580: 9b137eba     	mul	x26, x21, x19
     584: 9bd37ea0     	umulh	x0, x21, x19
     588: f100001f     	cmp	x0, #0
     58c: 9a9f07e1     	cset	x1, ne
     590: 52928060     	mov	w0, #37891
     594: 72a00020     	movk	w0, #1, lsl #16
     598: 53001c21     	uxtb	w1, w1
     59c: 7100003f     	cmp	w1, #0
     5a0: 54014f21     	b.ne	0x2f84 <_mech_compact_closed_v2+0x2f84>
     5a4: d2800101     	mov	x1, #8
     5a8: f80e03e1     	stur	x1, [sp, #224]
     5ac: 9100c3e5     	add	x5, sp, #48
     5b0: f80d83e5     	stur	x5, [sp, #216]
     5b4: 90000006     	adrp	x6, 0x0 <_mech_compact_closed_v2+0x5b4>
     5b8: f94000c6     	ldr	x6, [x6]
     5bc: f84603e0     	ldur	x0, [sp, #96]
     5c0: aa1a03e1     	mov	x1, x26
     5c4: f84e03e2     	ldur	x2, [sp, #224]
     5c8: f84e03e3     	ldur	x3, [sp, #224]
     5cc: f84f03e4     	ldur	x4, [sp, #240]
     5d0: d63f00c0     	blr	x6
     5d4: b5014d80     	cbnz	x0, 0x2f84 <_mech_compact_closed_v2+0x2f84>
     5d8: f84303f8     	ldur	x24, [sp, #48]
     5dc: f84403e4     	ldur	x4, [sp, #64]
     5e0: f80d03e4     	stur	x4, [sp, #208]
     5e4: f84583e1     	ldur	x1, [sp, #88]
     5e8: f100035f     	cmp	x26, #0
     5ec: 54000120     	b.eq	0x610 <_mech_compact_closed_v2+0x610>
     5f0: b4014df3     	cbz	x19, 0x2fac <_mech_compact_closed_v2+0x2fac>
     5f4: 9ad30b4b     	udiv	x11, x26, x19
     5f8: 0f000410     	movi.2s	v16, #0
     5fc: d37df26c     	lsl	x12, x19, #3
     600: 4f00e411     	movi.16b	v17, #0
     604: f84f03ed     	ldur	x13, [sp, #240]
     608: eb0b01bf     	cmp	x13, x11
     60c: 5400b183     	b.lo	0x1c3c <_mech_compact_closed_v2+0x1c3c>
     610: b5000081     	cbnz	x1, 0x620 <_mech_compact_closed_v2+0x620>
     614: f80c83e1     	stur	x1, [sp, #200]
     618: f940bbe1     	ldr	x1, [sp, #368]
     61c: 14000006     	b	0x634 <_mech_compact_closed_v2+0x634>
     620: f940002e     	ldr	x14, [x1]
     624: 910005ce     	add	x14, x14, #1
     628: f900002e     	str	x14, [x1]
     62c: f80c83e1     	stur	x1, [sp, #200]
     630: f940bbe1     	ldr	x1, [sp, #368]
     634: b4000141     	cbz	x1, 0x65c <_mech_compact_closed_v2+0x65c>
     638: f9400020     	ldr	x0, [x1]
     63c: d1000400     	sub	x0, x0, #1
     640: f9000020     	str	x0, [x1]
     644: b50000c0     	cbnz	x0, 0x65c <_mech_compact_closed_v2+0x65c>
     648: 90000002     	adrp	x2, 0x0 <_mech_compact_closed_v2+0x648>
     64c: f9400042     	ldr	x2, [x2]
     650: f84603e0     	ldur	x0, [sp, #96]
     654: d63f0040     	blr	x2
     658: b5014960     	cbnz	x0, 0x2f84 <_mech_compact_closed_v2+0x2f84>
     65c: f940c7e1     	ldr	x1, [sp, #392]
     660: f940c3ef     	ldr	x15, [sp, #384]
     664: 9b0f7c22     	mul	x2, x1, x15
     668: 9bcf7c20     	umulh	x0, x1, x15
     66c: f100001f     	cmp	x0, #0
     670: 9a9f07e3     	cset	x3, ne
     674: 52928060     	mov	w0, #37891
     678: 72a00020     	movk	w0, #1, lsl #16
     67c: 53001c63     	uxtb	w3, w3
     680: 7100007f     	cmp	w3, #0
     684: 54013de1     	b.ne	0x2e40 <_mech_compact_closed_v2+0x2e40>
     688: 52928060     	mov	w0, #37891
     68c: 72a00020     	movk	w0, #1, lsl #16
     690: f940cfea     	ldr	x10, [sp, #408]
     694: eb0a005f     	cmp	x2, x10
     698: f940cbe2     	ldr	x2, [sp, #400]
     69c: fa420142     	ccmp	x10, x2, #2, eq
     6a0: f9408be2     	ldr	x2, [sp, #272]
     6a4: fa429142     	ccmp	x10, x2, #2, ls
     6a8: 54013d08     	b.hi	0x2e48 <_mech_compact_closed_v2+0x2e48>
     6ac: d37df140     	lsl	x0, x10, #3
     6b0: f940d3e3     	ldr	x3, [sp, #416]
     6b4: ab000060     	adds	x0, x3, x0
     6b8: 9a9f37e0     	cset	x0, hs
     6bc: f100015f     	cmp	x10, #0
     6c0: 9a9f17e4     	cset	x4, eq
     6c4: f100007f     	cmp	x3, #0
     6c8: 9a9f07e5     	cset	x5, ne
     6cc: 2a050084     	orr	w4, w4, w5
     6d0: 92400865     	and	x5, x3, #0x7
     6d4: f10000bf     	cmp	x5, #0
     6d8: 9a9f17e3     	cset	x3, eq
     6dc: 0a030083     	and	w3, w4, w3
     6e0: 53001c00     	uxtb	w0, w0
     6e4: 7100001f     	cmp	w0, #0
     6e8: 9a9f17e0     	cset	x0, eq
     6ec: 0a000063     	and	w3, w3, w0
     6f0: 52928060     	mov	w0, #37891
     6f4: 72a00020     	movk	w0, #1, lsl #16
     6f8: 53001c63     	uxtb	w3, w3
     6fc: b4013aa3     	cbz	x3, 0x2e50 <_mech_compact_closed_v2+0x2e50>
     700: 9b137ea3     	mul	x3, x21, x19
     704: 9bd37ea0     	umulh	x0, x21, x19
     708: f100001f     	cmp	x0, #0
     70c: 9a9f07e4     	cset	x4, ne
     710: 52928060     	mov	w0, #37891
     714: 72a00020     	movk	w0, #1, lsl #16
     718: 53001c84     	uxtb	w4, w4
     71c: 7100009f     	cmp	w4, #0
     720: 540139c1     	b.ne	0x2e58 <_mech_compact_closed_v2+0x2e58>
     724: 52928060     	mov	w0, #37891
     728: 72a00020     	movk	w0, #1, lsl #16
     72c: eb1a007f     	cmp	x3, x26
     730: f84d03e3     	ldur	x3, [sp, #208]
     734: fa430342     	ccmp	x26, x3, #2, eq
     738: fa429342     	ccmp	x26, x2, #2, ls
     73c: 54013928     	b.hi	0x2e60 <_mech_compact_closed_v2+0x2e60>
     740: d37df340     	lsl	x0, x26, #3
     744: ab000300     	adds	x0, x24, x0
     748: 9a9f37e0     	cset	x0, hs
     74c: f100035f     	cmp	x26, #0
     750: 9a9f17e2     	cset	x2, eq
     754: f100031f     	cmp	x24, #0
     758: 9a9f07e3     	cset	x3, ne
     75c: 2a030042     	orr	w2, w2, w3
     760: 92400b03     	and	x3, x24, #0x7
     764: f100007f     	cmp	x3, #0
     768: 9a9f17e3     	cset	x3, eq
     76c: 0a030042     	and	w2, w2, w3
     770: 53001c00     	uxtb	w0, w0
     774: 7100001f     	cmp	w0, #0
     778: 9a9f17e0     	cset	x0, eq
     77c: 0a000042     	and	w2, w2, w0
     780: 52928060     	mov	w0, #37891
     784: 72a00020     	movk	w0, #1, lsl #16
     788: 53001c42     	uxtb	w2, w2
     78c: b40136e2     	cbz	x2, 0x2e68 <_mech_compact_closed_v2+0x2e68>
     790: eb15003f     	cmp	x1, x21
     794: 9a9f17e0     	cset	x0, eq
     798: d2800022     	mov	x2, #1
     79c: f80c03e2     	stur	x2, [sp, #192]
     7a0: f100043f     	cmp	x1, #1
     7a4: 9a9f17e3     	cset	x3, eq
     7a8: f10006bf     	cmp	x21, #1
     7ac: 9a9f17e2     	cset	x2, eq
     7b0: 2a020064     	orr	w4, w3, w2
     7b4: f80703e2     	stur	x2, [sp, #112]
     7b8: f80783e3     	stur	x3, [sp, #120]
     7bc: 2a040002     	orr	w2, w0, w4
     7c0: 52928060     	mov	w0, #37891
     7c4: 72a00020     	movk	w0, #1, lsl #16
     7c8: 53001c42     	uxtb	w2, w2
     7cc: b4013522     	cbz	x2, 0x2e70 <_mech_compact_closed_v2+0x2e70>
     7d0: f100043f     	cmp	x1, #1
     7d4: 9a8102a2     	csel	x2, x21, x1, eq
     7d8: 52928060     	mov	w0, #37891
     7dc: 72a00020     	movk	w0, #1, lsl #16
     7e0: b2407fe1     	mov	x1, #4294967295
     7e4: eb01005f     	cmp	x2, x1
     7e8: 54013488     	b.hi	0x2e78 <_mech_compact_closed_v2+0x2e78>
     7ec: eb1301ff     	cmp	x15, x19
     7f0: 9a9f17e3     	cset	x3, eq
     7f4: f10005ff     	cmp	x15, #1
     7f8: 9a9f17fb     	cset	x27, eq
     7fc: f100067f     	cmp	x19, #1
     800: 9a9f17fa     	cset	x26, eq
     804: 2a1a0364     	orr	w4, w27, w26
     808: 2a040064     	orr	w4, w3, w4
     80c: 52928060     	mov	w0, #37891
     810: 72a00020     	movk	w0, #1, lsl #16
     814: 53001c84     	uxtb	w4, w4
     818: b4013344     	cbz	x4, 0x2e80 <_mech_compact_closed_v2+0x2e80>
     81c: f10005ff     	cmp	x15, #1
     820: 9a8f0267     	csel	x7, x19, x15, eq
     824: 52928060     	mov	w0, #37891
     828: 72a00020     	movk	w0, #1, lsl #16
     82c: b2407fe8     	mov	x8, #4294967295
     830: eb0800ff     	cmp	x7, x8
     834: 540132a8     	b.hi	0x2e88 <_mech_compact_closed_v2+0x2e88>
     838: 9b077c5c     	mul	x28, x2, x7
     83c: 9bc77c4a     	umulh	x10, x2, x7
     840: f80b03e7     	stur	x7, [sp, #176]
     844: f80b83e2     	stur	x2, [sp, #184]
     848: f100015f     	cmp	x10, #0
     84c: 9a9f07ed     	cset	x13, ne
     850: 52928060     	mov	w0, #37891
     854: 72a00020     	movk	w0, #1, lsl #16
     858: 53001dab     	uxtb	w11, w13
     85c: 7100017f     	cmp	w11, #0
     860: 54013181     	b.ne	0x2e90 <_mech_compact_closed_v2+0x2e90>
     864: 9000000e     	adrp	x14, 0x0 <_mech_compact_closed_v2+0x864>
     868: f94001ce     	ldr	x14, [x14]
     86c: f84603e0     	ldur	x0, [sp, #96]
     870: aa1c03e1     	mov	x1, x28
     874: f84e03e2     	ldur	x2, [sp, #224]
     878: f84e03e3     	ldur	x3, [sp, #224]
     87c: f84f03e4     	ldur	x4, [sp, #240]
     880: f84d83e5     	ldur	x5, [sp, #216]
     884: d63f01c0     	blr	x14
     888: f80a83fc     	stur	x28, [sp, #168]
     88c: b5013060     	cbnz	x0, 0x2e98 <_mech_compact_closed_v2+0x2e98>
     890: f84303e9     	ldur	x9, [sp, #48]
     894: f84403e0     	ldur	x0, [sp, #64]
     898: f80983e0     	stur	x0, [sp, #152]
     89c: f84583e0     	ldur	x0, [sp, #88]
     8a0: f84783e3     	ldur	x3, [sp, #120]
     8a4: 0a1b0061     	and	w1, w3, w27
     8a8: 52800008     	mov	w8, #0
     8ac: 53001c21     	uxtb	w1, w1
     8b0: b50000a1     	cbnz	x1, 0x8c4 <_mech_compact_closed_v2+0x8c4>
     8b4: f84703e2     	ldur	x2, [sp, #112]
     8b8: f940d3e5     	ldr	x5, [sp, #416]
     8bc: f84f03ea     	ldur	x10, [sp, #240]
     8c0: 14000005     	b	0x8d4 <_mech_compact_closed_v2+0x8d4>
     8c4: f940d3e5     	ldr	x5, [sp, #416]
     8c8: f94000aa     	ldr	x10, [x5]
     8cc: 52800028     	mov	w8, #1
     8d0: f84703e2     	ldur	x2, [sp, #112]
     8d4: 0a1a0041     	and	w1, w2, w26
     8d8: 52800006     	mov	w6, #0
     8dc: 53001c21     	uxtb	w1, w1
     8e0: b50000a1     	cbnz	x1, 0x8f4 <_mech_compact_closed_v2+0x8f4>
     8e4: f84f03e1     	ldur	x1, [sp, #240]
     8e8: f940c7e2     	ldr	x2, [sp, #392]
     8ec: f84b83e4     	ldur	x4, [sp, #184]
     8f0: 14000005     	b	0x904 <_mech_compact_closed_v2+0x904>
     8f4: f9400301     	ldr	x1, [x24]
     8f8: 52800026     	mov	w6, #1
     8fc: f940c7e2     	ldr	x2, [sp, #392]
     900: f84b83e4     	ldur	x4, [sp, #184]
     904: eb04005f     	cmp	x2, x4
     908: 9a9f17e2     	cset	x2, eq
     90c: f940c3e3     	ldr	x3, [sp, #384]
     910: f84b03eb     	ldur	x11, [sp, #176]
     914: eb0b007f     	cmp	x3, x11
     918: 9a9f17e3     	cset	x3, eq
     91c: 0a030047     	and	w7, w2, w3
     920: 0a1b0043     	and	w3, w2, w27
     924: d2800042     	mov	x2, #2
     928: 72001c7f     	tst	w3, #0xff
     92c: f94083e3     	ldr	x3, [sp, #256]
     930: 9a83104c     	csel	x12, x2, x3, ne
     934: 72001d1f     	tst	w8, #0xff
     938: f84f03ed     	ldur	x13, [sp, #240]
     93c: 9a8c11a8     	csel	x8, x13, x12, ne
     940: 72001cff     	tst	w7, #0xff
     944: f84c03ed     	ldur	x13, [sp, #192]
     948: 9a8811bc     	csel	x28, x13, x8, ne
     94c: f1000b9f     	cmp	x28, #2
     950: 9a9f17e7     	cset	x7, eq
     954: f100039f     	cmp	x28, #0
     958: 9a9f17e8     	cset	x8, eq
     95c: 2a0800e7     	orr	w7, w7, w8
     960: 53001ce7     	uxtb	w7, w7
     964: b5000ee7     	cbnz	x7, 0xb40 <_mech_compact_closed_v2+0xb40>
     968: eb0402bf     	cmp	x21, x4
     96c: 9a9f17e8     	cset	x8, eq
     970: eb0b027f     	cmp	x19, x11
     974: 9a9f17e7     	cset	x7, eq
     978: 0a070107     	and	w7, w8, w7
     97c: 0a1a0108     	and	w8, w8, w26
     980: 72001d1f     	tst	w8, #0xff
     984: 9a831048     	csel	x8, x2, x3, ne
     988: 72001cdf     	tst	w6, #0xff
     98c: f84f03e6     	ldur	x6, [sp, #240]
     990: 9a8810c6     	csel	x6, x6, x8, ne
     994: 72001cff     	tst	w7, #0xff
     998: 9a8611a6     	csel	x6, x13, x6, ne
     99c: f10008df     	cmp	x6, #2
     9a0: 9a9f17e7     	cset	x7, eq
     9a4: f10000df     	cmp	x6, #0
     9a8: 9a9f17e8     	cset	x8, eq
     9ac: 2a0800e7     	orr	w7, w7, w8
     9b0: 53001ce7     	uxtb	w7, w7
     9b4: b5000647     	cbnz	x7, 0xa7c <_mech_compact_closed_v2+0xa7c>
     9b8: f84f03e1     	ldur	x1, [sp, #240]
     9bc: f84a83e8     	ldur	x8, [sp, #168]
     9c0: eb08003f     	cmp	x1, x8
     9c4: 54000123     	b.lo	0x9e8 <_mech_compact_closed_v2+0x9e8>
     9c8: f80883e2     	stur	x2, [sp, #136]
     9cc: f80a03e9     	stur	x9, [sp, #160]
     9d0: f80a83e8     	stur	x8, [sp, #168]
     9d4: f80b03eb     	stur	x11, [sp, #176]
     9d8: f80b83e4     	stur	x4, [sp, #184]
     9dc: f80c03ed     	stur	x13, [sp, #192]
     9e0: f90083e3     	str	x3, [sp, #256]
     9e4: 140000a4     	b	0xc74 <_mech_compact_closed_v2+0xc74>
     9e8: f84f03e7     	ldur	x7, [sp, #240]
     9ec: cb07016a     	sub	x10, x11, x7
     9f0: f100095f     	cmp	x10, #2
     9f4: 54000242     	b.hs	0xa3c <_mech_compact_closed_v2+0xa3c>
     9f8: eb0b00ff     	cmp	x7, x11
     9fc: 540001c2     	b.hs	0xa34 <_mech_compact_closed_v2+0xa34>
     a00: f100079f     	cmp	x28, #1
     a04: f84f03ea     	ldur	x10, [sp, #240]
     a08: 9a8a002a     	csel	x10, x1, x10, eq
     a0c: 8b0a0caa     	add	x10, x5, x10, lsl #3
     a10: fc677940     	ldr	d0, [x10, x7, lsl #3]
     a14: f10004df     	cmp	x6, #1
     a18: f84f03ea     	ldur	x10, [sp, #240]
     a1c: 9a8a002a     	csel	x10, x1, x10, eq
     a20: 8b0a0f0a     	add	x10, x24, x10, lsl #3
     a24: fc677941     	ldr	d1, [x10, x7, lsl #3]
     a28: 1e612800     	fadd	d0, d0, d1
     a2c: 8b010d2a     	add	x10, x9, x1, lsl #3
     a30: fc277940     	str	d0, [x10, x7, lsl #3]
     a34: 8b0b0021     	add	x1, x1, x11
     a38: 17ffffe2     	b	0x9c0 <_mech_compact_closed_v2+0x9c0>
     a3c: f100079f     	cmp	x28, #1
     a40: f84f03ea     	ldur	x10, [sp, #240]
     a44: 9a8a002a     	csel	x10, x1, x10, eq
     a48: 8b0a0cac     	add	x12, x5, x10, lsl #3
     a4c: d37df0ea     	lsl	x10, x7, #3
     a50: 3cea6980     	ldr	q0, [x12, x10]
     a54: f10004df     	cmp	x6, #1
     a58: f84f03ec     	ldur	x12, [sp, #240]
     a5c: 9a8c002c     	csel	x12, x1, x12, eq
     a60: 8b0c0f0c     	add	x12, x24, x12, lsl #3
     a64: 3cea6981     	ldr	q1, [x12, x10]
     a68: 4e61d400     	fadd.2d	v0, v0, v1
     a6c: 8b010d2c     	add	x12, x9, x1, lsl #3
     a70: 3caa6980     	str	q0, [x12, x10]
     a74: 910008e7     	add	x7, x7, #2
     a78: 17ffffdd     	b	0x9ec <_mech_compact_closed_v2+0x9ec>
     a7c: f84a83e8     	ldur	x8, [sp, #168]
     a80: f84f03e7     	ldur	x7, [sp, #240]
     a84: f84f03ea     	ldur	x10, [sp, #240]
     a88: eb08015f     	cmp	x10, x8
     a8c: 54000123     	b.lo	0xab0 <_mech_compact_closed_v2+0xab0>
     a90: f80883e2     	stur	x2, [sp, #136]
     a94: f80a03e9     	stur	x9, [sp, #160]
     a98: f80a83e8     	stur	x8, [sp, #168]
     a9c: f80b03eb     	stur	x11, [sp, #176]
     aa0: f80b83e4     	stur	x4, [sp, #184]
     aa4: f80c03ed     	stur	x13, [sp, #192]
     aa8: f90083e3     	str	x3, [sp, #256]
     aac: 14000072     	b	0xc74 <_mech_compact_closed_v2+0xc74>
     ab0: f10008df     	cmp	x6, #2
     ab4: 54000060     	b.eq	0xac0 <_mech_compact_closed_v2+0xac0>
     ab8: aa0103ee     	mov	x14, x1
     abc: 14000002     	b	0xac4 <_mech_compact_closed_v2+0xac4>
     ac0: f8677b0e     	ldr	x14, [x24, x7, lsl #3]
     ac4: f84f03ec     	ldur	x12, [sp, #240]
     ac8: cb0c016f     	sub	x15, x11, x12
     acc: f10009ff     	cmp	x15, #2
     ad0: 540001e2     	b.hs	0xb0c <_mech_compact_closed_v2+0xb0c>
     ad4: eb0b019f     	cmp	x12, x11
     ad8: 54000142     	b.hs	0xb00 <_mech_compact_closed_v2+0xb00>
     adc: f100079f     	cmp	x28, #1
     ae0: f84f03ef     	ldur	x15, [sp, #240]
     ae4: 9a8f014f     	csel	x15, x10, x15, eq
     ae8: 8b0f0caf     	add	x15, x5, x15, lsl #3
     aec: fc6c79f0     	ldr	d16, [x15, x12, lsl #3]
     af0: 9e6701d1     	fmov	d17, x14
     af4: 1e712a10     	fadd	d16, d16, d17
     af8: 8b0a0d2e     	add	x14, x9, x10, lsl #3
     afc: fc2c79d0     	str	d16, [x14, x12, lsl #3]
     b00: 8b0b014a     	add	x10, x10, x11
     b04: 910004e7     	add	x7, x7, #1
     b08: 17ffffe0     	b	0xa88 <_mech_compact_closed_v2+0xa88>
     b0c: f100079f     	cmp	x28, #1
     b10: f84f03ef     	ldur	x15, [sp, #240]
     b14: 9a8f014f     	csel	x15, x10, x15, eq
     b18: 8b0f0cb3     	add	x19, x5, x15, lsl #3
     b1c: d37df18f     	lsl	x15, x12, #3
     b20: 3cef6a70     	ldr	q16, [x19, x15]
     b24: 9e6701d1     	fmov	d17, x14
     b28: 4e080631     	dup.2d	v17, v17[0]
     b2c: 4e71d610     	fadd.2d	v16, v16, v17
     b30: 8b0a0d33     	add	x19, x9, x10, lsl #3
     b34: 3caf6a70     	str	q16, [x19, x15]
     b38: 9100098c     	add	x12, x12, #2
     b3c: 17ffffe3     	b	0xac8 <_mech_compact_closed_v2+0xac8>
     b40: f84a83e8     	ldur	x8, [sp, #168]
     b44: eb0402bf     	cmp	x21, x4
     b48: f80b83e4     	stur	x4, [sp, #184]
     b4c: 9a9f17e7     	cset	x7, eq
     b50: eb0b027f     	cmp	x19, x11
     b54: 9a9f17e4     	cset	x4, eq
     b58: 0a0400e4     	and	w4, w7, w4
     b5c: 0a1a00e7     	and	w7, w7, w26
     b60: 72001cff     	tst	w7, #0xff
     b64: 9a831047     	csel	x7, x2, x3, ne
     b68: f80883e2     	stur	x2, [sp, #136]
     b6c: 72001cdf     	tst	w6, #0xff
     b70: f84f03ec     	ldur	x12, [sp, #240]
     b74: 9a871182     	csel	x2, x12, x7, ne
     b78: 72001c9f     	tst	w4, #0xff
     b7c: 9a8211a3     	csel	x3, x13, x2, ne
     b80: f100087f     	cmp	x3, #2
     b84: 9a9f17e2     	cset	x2, eq
     b88: f100007f     	cmp	x3, #0
     b8c: 9a9f17e4     	cset	x4, eq
     b90: 2a040042     	orr	w2, w2, w4
     b94: 53001c42     	uxtb	w2, w2
     b98: b5000622     	cbnz	x2, 0xc5c <_mech_compact_closed_v2+0xc5c>
     b9c: f84f03e1     	ldur	x1, [sp, #240]
     ba0: f84f03e2     	ldur	x2, [sp, #240]
     ba4: eb08005f     	cmp	x2, x8
     ba8: 540000a3     	b.lo	0xbbc <_mech_compact_closed_v2+0xbbc>
     bac: f80a03e9     	stur	x9, [sp, #160]
     bb0: f80a83e8     	stur	x8, [sp, #168]
     bb4: f80b03eb     	stur	x11, [sp, #176]
     bb8: 1400002f     	b	0xc74 <_mech_compact_closed_v2+0xc74>
     bbc: f1000b9f     	cmp	x28, #2
     bc0: 54000060     	b.eq	0xbcc <_mech_compact_closed_v2+0xbcc>
     bc4: aa0a03e6     	mov	x6, x10
     bc8: 14000002     	b	0xbd0 <_mech_compact_closed_v2+0xbd0>
     bcc: f86178a6     	ldr	x6, [x5, x1, lsl #3]
     bd0: f84f03e4     	ldur	x4, [sp, #240]
     bd4: cb040167     	sub	x7, x11, x4
     bd8: f10008ff     	cmp	x7, #2
     bdc: 54000202     	b.hs	0xc1c <_mech_compact_closed_v2+0xc1c>
     be0: eb0b009f     	cmp	x4, x11
     be4: 54000142     	b.hs	0xc0c <_mech_compact_closed_v2+0xc0c>
     be8: f100047f     	cmp	x3, #1
     bec: f84f03e7     	ldur	x7, [sp, #240]
     bf0: 9a870047     	csel	x7, x2, x7, eq
     bf4: 8b070f07     	add	x7, x24, x7, lsl #3
     bf8: fc6478e0     	ldr	d0, [x7, x4, lsl #3]
     bfc: 9e6700c1     	fmov	d1, x6
     c00: 1e602820     	fadd	d0, d1, d0
     c04: 8b020d26     	add	x6, x9, x2, lsl #3
     c08: fc2478c0     	str	d0, [x6, x4, lsl #3]
     c0c: 8b0b0042     	add	x2, x2, x11
     c10: f80b03eb     	stur	x11, [sp, #176]
     c14: 91000421     	add	x1, x1, #1
     c18: 17ffffe3     	b	0xba4 <_mech_compact_closed_v2+0xba4>
     c1c: f80b03eb     	stur	x11, [sp, #176]
     c20: f100047f     	cmp	x3, #1
     c24: f84f03e7     	ldur	x7, [sp, #240]
     c28: 9a870047     	csel	x7, x2, x7, eq
     c2c: 8b070f0b     	add	x11, x24, x7, lsl #3
     c30: d37df087     	lsl	x7, x4, #3
     c34: 3ce76960     	ldr	q0, [x11, x7]
     c38: 9e6700c1     	fmov	d1, x6
     c3c: 4e080421     	dup.2d	v1, v1[0]
     c40: 4e60d420     	fadd.2d	v0, v1, v0
     c44: 8b020d2b     	add	x11, x9, x2, lsl #3
     c48: f80a03e9     	stur	x9, [sp, #160]
     c4c: 3ca76960     	str	q0, [x11, x7]
     c50: 91000884     	add	x4, x4, #2
     c54: f84b03eb     	ldur	x11, [sp, #176]
     c58: 17ffffdf     	b	0xbd4 <_mech_compact_closed_v2+0xbd4>
     c5c: f80a03e9     	stur	x9, [sp, #160]
     c60: f84f03e7     	ldur	x7, [sp, #240]
     c64: f84f03e9     	ldur	x9, [sp, #240]
     c68: eb08013f     	cmp	x9, x8
     c6c: f80a83e8     	stur	x8, [sp, #168]
     c70: 540077c3     	b.lo	0x1b68 <_mech_compact_closed_v2+0x1b68>
     c74: b5000080     	cbnz	x0, 0xc84 <_mech_compact_closed_v2+0xc84>
     c78: f940bfe1     	ldr	x1, [sp, #376]
     c7c: f80903e0     	stur	x0, [sp, #144]
     c80: 14000006     	b	0xc98 <_mech_compact_closed_v2+0xc98>
     c84: f9400001     	ldr	x1, [x0]
     c88: 91000421     	add	x1, x1, #1
     c8c: f9000001     	str	x1, [x0]
     c90: f80903e0     	stur	x0, [sp, #144]
     c94: f940bfe1     	ldr	x1, [sp, #376]
     c98: b5000061     	cbnz	x1, 0xca4 <_mech_compact_closed_v2+0xca4>
     c9c: f84c83e1     	ldur	x1, [sp, #200]
     ca0: 1400000e     	b	0xcd8 <_mech_compact_closed_v2+0xcd8>
     ca4: f940bfe1     	ldr	x1, [sp, #376]
     ca8: f9400020     	ldr	x0, [x1]
     cac: d1000400     	sub	x0, x0, #1
     cb0: f9000020     	str	x0, [x1]
     cb4: b4000060     	cbz	x0, 0xcc0 <_mech_compact_closed_v2+0xcc0>
     cb8: f84c83e1     	ldur	x1, [sp, #200]
     cbc: 14000007     	b	0xcd8 <_mech_compact_closed_v2+0xcd8>
     cc0: 90000002     	adrp	x2, 0x0 <_mech_compact_closed_v2+0xcc0>
     cc4: f9400042     	ldr	x2, [x2]
     cc8: f84603e0     	ldur	x0, [sp, #96]
     ccc: d63f0040     	blr	x2
     cd0: b5010e80     	cbnz	x0, 0x2ea0 <_mech_compact_closed_v2+0x2ea0>
     cd4: f84c83e1     	ldur	x1, [sp, #200]
     cd8: b4000141     	cbz	x1, 0xd00 <_mech_compact_closed_v2+0xd00>
     cdc: f9400020     	ldr	x0, [x1]
     ce0: d1000400     	sub	x0, x0, #1
     ce4: f9000020     	str	x0, [x1]
     ce8: b50000c0     	cbnz	x0, 0xd00 <_mech_compact_closed_v2+0xd00>
     cec: 90000002     	adrp	x2, 0x0 <_mech_compact_closed_v2+0xcec>
     cf0: f9400042     	ldr	x2, [x2]
     cf4: f84603e0     	ldur	x0, [sp, #96]
     cf8: d63f0040     	blr	x2
     cfc: b5010d60     	cbnz	x0, 0x2ea8 <_mech_compact_closed_v2+0x2ea8>
     d00: 9b147ea4     	mul	x4, x21, x20
     d04: 9bd47ea6     	umulh	x6, x21, x20
     d08: f10000df     	cmp	x6, #0
     d0c: 9a9f07e9     	cset	x9, ne
     d10: 52928060     	mov	w0, #37891
     d14: 72a00020     	movk	w0, #1, lsl #16
     d18: 53001d27     	uxtb	w7, w9
     d1c: 710000ff     	cmp	w7, #0
     d20: 54010c81     	b.ne	0x2eb0 <_mech_compact_closed_v2+0x2eb0>
     d24: f940dbe0     	ldr	x0, [sp, #432]
     d28: eb00009f     	cmp	x4, x0
     d2c: 9a9f17eb     	cset	x11, eq
     d30: f9408fe0     	ldr	x0, [sp, #280]
     d34: 0a00016b     	and	w11, w11, w0
     d38: f94087e0     	ldr	x0, [sp, #264]
     d3c: 0a00016b     	and	w11, w11, w0
     d40: 52928060     	mov	w0, #37891
     d44: 72a00020     	movk	w0, #1, lsl #16
     d48: 53001d6b     	uxtb	w11, w11
     d4c: b4010b2b     	cbz	x11, 0x2eb0 <_mech_compact_closed_v2+0x2eb0>
     d50: f84f83e0     	ldur	x0, [sp, #248]
     d54: ab0002cc     	adds	x12, x22, x0
     d58: 9a9f37ee     	cset	x14, hs
     d5c: 53001dcc     	uxtb	w12, w14
     d60: 7100019f     	cmp	w12, #0
     d64: 9a9f17ef     	cset	x15, eq
     d68: f84e83e0     	ldur	x0, [sp, #232]
     d6c: 0a0f000e     	and	w14, w0, w15
     d70: 52928060     	mov	w0, #37891
     d74: 72a00020     	movk	w0, #1, lsl #16
     d78: 53001dce     	uxtb	w14, w14
     d7c: b40109ae     	cbz	x14, 0x2eb0 <_mech_compact_closed_v2+0x2eb0>
     d80: f940d7e1     	ldr	x1, [sp, #424]
     d84: b40001a1     	cbz	x1, 0xdb8 <_mech_compact_closed_v2+0xdb8>
     d88: f9400020     	ldr	x0, [x1]
     d8c: 91000401     	add	x1, x0, #1
     d90: f940d7e2     	ldr	x2, [sp, #424]
     d94: f9000041     	str	x1, [x2]
     d98: f940d7e1     	ldr	x1, [sp, #424]
     d9c: f9000020     	str	x0, [x1]
     da0: b50000c0     	cbnz	x0, 0xdb8 <_mech_compact_closed_v2+0xdb8>
     da4: 90000002     	adrp	x2, 0x0 <_mech_compact_closed_v2+0xda4>
     da8: f9400042     	ldr	x2, [x2]
     dac: f84603e0     	ldur	x0, [sp, #96]
     db0: d63f0040     	blr	x2
     db4: b50107e0     	cbnz	x0, 0x2eb0 <_mech_compact_closed_v2+0x2eb0>
     db8: 9b157e81     	mul	x1, x20, x21
     dbc: 9bd57e80     	umulh	x0, x20, x21
     dc0: f100001f     	cmp	x0, #0
     dc4: 9a9f07e2     	cset	x2, ne
     dc8: 52928060     	mov	w0, #37891
     dcc: 72a00020     	movk	w0, #1, lsl #16
     dd0: 53001c42     	uxtb	w2, w2
     dd4: 7100005f     	cmp	w2, #0
     dd8: 54010ae1     	b.ne	0x2f34 <_mech_compact_closed_v2+0x2f34>
     ddc: f940dbe0     	ldr	x0, [sp, #432]
     de0: eb00003f     	cmp	x1, x0
     de4: 9a9f17e0     	cset	x0, eq
     de8: f9408fe9     	ldr	x9, [sp, #280]
     dec: 0a090000     	and	w0, w0, w9
     df0: f94087fa     	ldr	x26, [sp, #264]
     df4: 0a1a0001     	and	w1, w0, w26
     df8: 52928060     	mov	w0, #37891
     dfc: 72a00020     	movk	w0, #1, lsl #16
     e00: 53001c21     	uxtb	w1, w1
     e04: b4010981     	cbz	x1, 0x2f34 <_mech_compact_closed_v2+0x2f34>
     e08: f84f83fa     	ldur	x26, [sp, #248]
     e0c: ab1a02c0     	adds	x0, x22, x26
     e10: 9a9f37e0     	cset	x0, hs
     e14: 53001c00     	uxtb	w0, w0
     e18: 7100001f     	cmp	w0, #0
     e1c: 9a9f17e0     	cset	x0, eq
     e20: f84e83fa     	ldur	x26, [sp, #232]
     e24: 0a000341     	and	w1, w26, w0
     e28: 52928060     	mov	w0, #37891
     e2c: 72a00020     	movk	w0, #1, lsl #16
     e30: 53001c21     	uxtb	w1, w1
     e34: b4010801     	cbz	x1, 0x2f34 <_mech_compact_closed_v2+0x2f34>
     e38: f94097ee     	ldr	x14, [sp, #296]
     e3c: 9b197dc1     	mul	x1, x14, x25
     e40: 9bd97dc0     	umulh	x0, x14, x25
     e44: f100001f     	cmp	x0, #0
     e48: 9a9f07e2     	cset	x2, ne
     e4c: 52928060     	mov	w0, #37891
     e50: 72a00020     	movk	w0, #1, lsl #16
     e54: 53001c42     	uxtb	w2, w2
     e58: 7100005f     	cmp	w2, #0
     e5c: 540106c1     	b.ne	0x2f34 <_mech_compact_closed_v2+0x2f34>
     e60: 52928060     	mov	w0, #37891
     e64: 72a00020     	movk	w0, #1, lsl #16
     e68: f9409fee     	ldr	x14, [sp, #312]
     e6c: eb0e003f     	cmp	x1, x14
     e70: f9409be6     	ldr	x6, [sp, #304]
     e74: fa4601c2     	ccmp	x14, x6, #2, eq
     e78: f9408be1     	ldr	x1, [sp, #272]
     e7c: fa4191c2     	ccmp	x14, x1, #2, ls
     e80: 540105a8     	b.hi	0x2f34 <_mech_compact_closed_v2+0x2f34>
     e84: d37df1c0     	lsl	x0, x14, #3
     e88: ab0002e0     	adds	x0, x23, x0
     e8c: 9a9f37e0     	cset	x0, hs
     e90: f10001df     	cmp	x14, #0
     e94: 9a9f17e1     	cset	x1, eq
     e98: f10002ff     	cmp	x23, #0
     e9c: 9a9f07e2     	cset	x2, ne
     ea0: 2a020021     	orr	w1, w1, w2
     ea4: 92400ae2     	and	x2, x23, #0x7
     ea8: f100005f     	cmp	x2, #0
     eac: 9a9f17e2     	cset	x2, eq
     eb0: 0a020021     	and	w1, w1, w2
     eb4: 53001c00     	uxtb	w0, w0
     eb8: 7100001f     	cmp	w0, #0
     ebc: 9a9f17e0     	cset	x0, eq
     ec0: 0a000021     	and	w1, w1, w0
     ec4: 52928060     	mov	w0, #37891
     ec8: 72a00020     	movk	w0, #1, lsl #16
     ecc: 53001c21     	uxtb	w1, w1
     ed0: b4010321     	cbz	x1, 0x2f34 <_mech_compact_closed_v2+0x2f34>
     ed4: 52928060     	mov	w0, #37891
     ed8: 72a00020     	movk	w0, #1, lsl #16
     edc: f94097e1     	ldr	x1, [sp, #296]
     ee0: eb0102bf     	cmp	x21, x1
     ee4: 54010281     	b.ne	0x2f34 <_mech_compact_closed_v2+0x2f34>
     ee8: 9b197e98     	mul	x24, x20, x25
     eec: 9bd97e80     	umulh	x0, x20, x25
     ef0: f100001f     	cmp	x0, #0
     ef4: 9a9f07e1     	cset	x1, ne
     ef8: 52928060     	mov	w0, #37891
     efc: 72a00020     	movk	w0, #1, lsl #16
     f00: 53001c21     	uxtb	w1, w1
     f04: 7100003f     	cmp	w1, #0
     f08: 54010161     	b.ne	0x2f34 <_mech_compact_closed_v2+0x2f34>
     f0c: 90000006     	adrp	x6, 0x0 <_mech_compact_closed_v2+0xf0c>
     f10: f94000c6     	ldr	x6, [x6]
     f14: f84603e0     	ldur	x0, [sp, #96]
     f18: aa1803e1     	mov	x1, x24
     f1c: f84e03e2     	ldur	x2, [sp, #224]
     f20: f84e03e3     	ldur	x3, [sp, #224]
     f24: f84f03e4     	ldur	x4, [sp, #240]
     f28: f84d83e5     	ldur	x5, [sp, #216]
     f2c: d63f00c0     	blr	x6
     f30: b5010020     	cbnz	x0, 0x2f34 <_mech_compact_closed_v2+0x2f34>
     f34: f84303f3     	ldur	x19, [sp, #48]
     f38: f84403fc     	ldur	x28, [sp, #64]
     f3c: f84583e1     	ldur	x1, [sp, #88]
     f40: f100031f     	cmp	x24, #0
     f44: 54000140     	b.eq	0xf6c <_mech_compact_closed_v2+0xf6c>
     f48: b4010359     	cbz	x25, 0x2fb0 <_mech_compact_closed_v2+0x2fb0>
     f4c: 9ad90b05     	udiv	x5, x24, x25
     f50: 0f000404     	movi.2s	v4, #0
     f54: d37df326     	lsl	x6, x25, #3
     f58: d37df0a7     	lsl	x7, x5, #3
     f5c: 4f00e405     	movi.16b	v5, #0
     f60: f84f03e3     	ldur	x3, [sp, #240]
     f64: eb05007f     	cmp	x3, x5
     f68: 54004383     	b.lo	0x17d8 <_mech_compact_closed_v2+0x17d8>
     f6c: b5000081     	cbnz	x1, 0xf7c <_mech_compact_closed_v2+0xf7c>
     f70: f80803e1     	stur	x1, [sp, #128]
     f74: f94093e1     	ldr	x1, [sp, #288]
     f78: 14000006     	b	0xf90 <_mech_compact_closed_v2+0xf90>
     f7c: f940002a     	ldr	x10, [x1]
     f80: 9100054a     	add	x10, x10, #1
     f84: f900002a     	str	x10, [x1]
     f88: f80803e1     	stur	x1, [sp, #128]
     f8c: f94093e1     	ldr	x1, [sp, #288]
     f90: b5000061     	cbnz	x1, 0xf9c <_mech_compact_closed_v2+0xf9c>
     f94: f940d7e1     	ldr	x1, [sp, #424]
     f98: 1400000e     	b	0xfd0 <_mech_compact_closed_v2+0xfd0>
     f9c: f94093e1     	ldr	x1, [sp, #288]
     fa0: f940002e     	ldr	x14, [x1]
     fa4: d10005ce     	sub	x14, x14, #1
     fa8: f900002e     	str	x14, [x1]
     fac: b400006e     	cbz	x14, 0xfb8 <_mech_compact_closed_v2+0xfb8>
     fb0: f940d7e1     	ldr	x1, [sp, #424]
     fb4: 14000007     	b	0xfd0 <_mech_compact_closed_v2+0xfd0>
     fb8: 90000002     	adrp	x2, 0x0 <_mech_compact_closed_v2+0xfb8>
     fbc: f9400042     	ldr	x2, [x2]
     fc0: f84603e0     	ldur	x0, [sp, #96]
     fc4: d63f0040     	blr	x2
     fc8: b500fb60     	cbnz	x0, 0x2f34 <_mech_compact_closed_v2+0x2f34>
     fcc: f940d7e1     	ldr	x1, [sp, #424]
     fd0: f940d7e1     	ldr	x1, [sp, #424]
     fd4: b4000141     	cbz	x1, 0xffc <_mech_compact_closed_v2+0xffc>
     fd8: f9400020     	ldr	x0, [x1]
     fdc: d1000400     	sub	x0, x0, #1
     fe0: f9000020     	str	x0, [x1]
     fe4: b50000c0     	cbnz	x0, 0xffc <_mech_compact_closed_v2+0xffc>
     fe8: 90000002     	adrp	x2, 0x0 <_mech_compact_closed_v2+0xfe8>
     fec: f9400042     	ldr	x2, [x2]
     ff0: f84603e0     	ldur	x0, [sp, #96]
     ff4: d63f0040     	blr	x2
     ff8: b500f9e0     	cbnz	x0, 0x2f34 <_mech_compact_closed_v2+0x2f34>
     ffc: f940a7e1     	ldr	x1, [sp, #328]
    1000: f940abe2     	ldr	x2, [sp, #336]
    1004: 9b017c43     	mul	x3, x2, x1
    1008: 9bc17c40     	umulh	x0, x2, x1
    100c: f100001f     	cmp	x0, #0
    1010: 9a9f07e4     	cset	x4, ne
    1014: 52928060     	mov	w0, #37891
    1018: 72a00020     	movk	w0, #1, lsl #16
    101c: 53001c84     	uxtb	w4, w4
    1020: 7100009f     	cmp	w4, #0
    1024: 5400f741     	b.ne	0x2f0c <_mech_compact_closed_v2+0x2f0c>
    1028: 52928060     	mov	w0, #37891
    102c: 72a00020     	movk	w0, #1, lsl #16
    1030: f940b3ef     	ldr	x15, [sp, #352]
    1034: eb0f007f     	cmp	x3, x15
    1038: f940afe3     	ldr	x3, [sp, #344]
    103c: fa4301e2     	ccmp	x15, x3, #2, eq
    1040: f9408be6     	ldr	x6, [sp, #272]
    1044: fa4691e2     	ccmp	x15, x6, #2, ls
    1048: 5400f628     	b.hi	0x2f0c <_mech_compact_closed_v2+0x2f0c>
    104c: d37df1e0     	lsl	x0, x15, #3
    1050: f940b7e3     	ldr	x3, [sp, #360]
    1054: ab000060     	adds	x0, x3, x0
    1058: 9a9f37e0     	cset	x0, hs
    105c: f10001ff     	cmp	x15, #0
    1060: 9a9f17e4     	cset	x4, eq
    1064: f100007f     	cmp	x3, #0
    1068: 9a9f07e5     	cset	x5, ne
    106c: 2a050084     	orr	w4, w4, w5
    1070: 92400865     	and	x5, x3, #0x7
    1074: f10000bf     	cmp	x5, #0
    1078: 9a9f17e3     	cset	x3, eq
    107c: 0a030083     	and	w3, w4, w3
    1080: 53001c00     	uxtb	w0, w0
    1084: 7100001f     	cmp	w0, #0
    1088: 9a9f17e0     	cset	x0, eq
    108c: 0a000063     	and	w3, w3, w0
    1090: 52928060     	mov	w0, #37891
    1094: 72a00020     	movk	w0, #1, lsl #16
    1098: 53001c63     	uxtb	w3, w3
    109c: b400f383     	cbz	x3, 0x2f0c <_mech_compact_closed_v2+0x2f0c>
    10a0: 9b197e83     	mul	x3, x20, x25
    10a4: 9bd97e80     	umulh	x0, x20, x25
    10a8: f100001f     	cmp	x0, #0
    10ac: 9a9f07e4     	cset	x4, ne
    10b0: 52928060     	mov	w0, #37891
    10b4: 72a00020     	movk	w0, #1, lsl #16
    10b8: 53001c84     	uxtb	w4, w4
    10bc: 7100009f     	cmp	w4, #0
    10c0: 5400f261     	b.ne	0x2f0c <_mech_compact_closed_v2+0x2f0c>
    10c4: 52928060     	mov	w0, #37891
    10c8: 72a00020     	movk	w0, #1, lsl #16
    10cc: eb18007f     	cmp	x3, x24
    10d0: fa5c0302     	ccmp	x24, x28, #2, eq
    10d4: f9408be3     	ldr	x3, [sp, #272]
    10d8: fa439302     	ccmp	x24, x3, #2, ls
    10dc: 5400f188     	b.hi	0x2f0c <_mech_compact_closed_v2+0x2f0c>
    10e0: d37df300     	lsl	x0, x24, #3
    10e4: ab000260     	adds	x0, x19, x0
    10e8: 9a9f37e0     	cset	x0, hs
    10ec: f100031f     	cmp	x24, #0
    10f0: 9a9f17e3     	cset	x3, eq
    10f4: f100027f     	cmp	x19, #0
    10f8: 9a9f07e4     	cset	x4, ne
    10fc: 2a040063     	orr	w3, w3, w4
    1100: 92400a64     	and	x4, x19, #0x7
    1104: f100009f     	cmp	x4, #0
    1108: 9a9f17e4     	cset	x4, eq
    110c: 0a040063     	and	w3, w3, w4
    1110: 53001c00     	uxtb	w0, w0
    1114: 7100001f     	cmp	w0, #0
    1118: 9a9f17e0     	cset	x0, eq
    111c: 0a000063     	and	w3, w3, w0
    1120: 52928060     	mov	w0, #37891
    1124: 72a00020     	movk	w0, #1, lsl #16
    1128: 53001c63     	uxtb	w3, w3
    112c: b400ef03     	cbz	x3, 0x2f0c <_mech_compact_closed_v2+0x2f0c>
    1130: eb14005f     	cmp	x2, x20
    1134: 9a9f17e0     	cset	x0, eq
    1138: f100045f     	cmp	x2, #1
    113c: 9a9f17f7     	cset	x23, eq
    1140: f100069f     	cmp	x20, #1
    1144: 9a9f17f5     	cset	x21, eq
    1148: 2a1502e3     	orr	w3, w23, w21
    114c: 2a030003     	orr	w3, w0, w3
    1150: 52928060     	mov	w0, #37891
    1154: 72a00020     	movk	w0, #1, lsl #16
    1158: 53001c63     	uxtb	w3, w3
    115c: b400ed83     	cbz	x3, 0x2f0c <_mech_compact_closed_v2+0x2f0c>
    1160: f100045f     	cmp	x2, #1
    1164: 9a820283     	csel	x3, x20, x2, eq
    1168: 52928060     	mov	w0, #37891
    116c: 72a00020     	movk	w0, #1, lsl #16
    1170: b2407fe2     	mov	x2, #4294967295
    1174: eb02007f     	cmp	x3, x2
    1178: 5400eca8     	b.hi	0x2f0c <_mech_compact_closed_v2+0x2f0c>
    117c: eb19003f     	cmp	x1, x25
    1180: 9a9f17e6     	cset	x6, eq
    1184: f100043f     	cmp	x1, #1
    1188: 9a9f17fb     	cset	x27, eq
    118c: f100073f     	cmp	x25, #1
    1190: 9a9f17fa     	cset	x26, eq
    1194: 2a1a0368     	orr	w8, w27, w26
    1198: 2a0800c8     	orr	w8, w6, w8
    119c: 52928060     	mov	w0, #37891
    11a0: 72a00020     	movk	w0, #1, lsl #16
    11a4: 53001d08     	uxtb	w8, w8
    11a8: b400eb28     	cbz	x8, 0x2f0c <_mech_compact_closed_v2+0x2f0c>
    11ac: f100043f     	cmp	x1, #1
    11b0: 9a810336     	csel	x22, x25, x1, eq
    11b4: 52928060     	mov	w0, #37891
    11b8: 72a00020     	movk	w0, #1, lsl #16
    11bc: b2407feb     	mov	x11, #4294967295
    11c0: eb0b02df     	cmp	x22, x11
    11c4: 5400ea48     	b.hi	0x2f0c <_mech_compact_closed_v2+0x2f0c>
    11c8: 9b167c78     	mul	x24, x3, x22
    11cc: 9bd67c6e     	umulh	x14, x3, x22
    11d0: f80783e3     	stur	x3, [sp, #120]
    11d4: f10001df     	cmp	x14, #0
    11d8: 9a9f07e1     	cset	x1, ne
    11dc: 52928060     	mov	w0, #37891
    11e0: 72a00020     	movk	w0, #1, lsl #16
    11e4: 53001c2f     	uxtb	w15, w1
    11e8: 710001ff     	cmp	w15, #0
    11ec: 5400e901     	b.ne	0x2f0c <_mech_compact_closed_v2+0x2f0c>
    11f0: 90000006     	adrp	x6, 0x1000 <_mech_compact_closed_v2+0x11f0>
    11f4: f94000c6     	ldr	x6, [x6]
    11f8: f84d83e5     	ldur	x5, [sp, #216]
    11fc: f84603e0     	ldur	x0, [sp, #96]
    1200: aa1803e1     	mov	x1, x24
    1204: f84e03e2     	ldur	x2, [sp, #224]
    1208: f84e03e3     	ldur	x3, [sp, #224]
    120c: f84f03e4     	ldur	x4, [sp, #240]
    1210: d63f00c0     	blr	x6
    1214: aa1803e6     	mov	x6, x24
    1218: b500e7a0     	cbnz	x0, 0x2f0c <_mech_compact_closed_v2+0x2f0c>
    121c: f84303fc     	ldur	x28, [sp, #48]
    1220: f84403e0     	ldur	x0, [sp, #64]
    1224: f80703e0     	stur	x0, [sp, #112]
    1228: f84583f8     	ldur	x24, [sp, #88]
    122c: 0a1b02e0     	and	w0, w23, w27
    1230: 52800005     	mov	w5, #0
    1234: 53001c00     	uxtb	w0, w0
    1238: b5000080     	cbnz	x0, 0x1248 <_mech_compact_closed_v2+0x1248>
    123c: f940b7e4     	ldr	x4, [sp, #360]
    1240: f84f03e9     	ldur	x9, [sp, #240]
    1244: 14000004     	b	0x1254 <_mech_compact_closed_v2+0x1254>
    1248: f940b7e4     	ldr	x4, [sp, #360]
    124c: f9400089     	ldr	x9, [x4]
    1250: 52800025     	mov	w5, #1
    1254: 0a1a02a0     	and	w0, w21, w26
    1258: 5280000f     	mov	w15, #0
    125c: 53001c00     	uxtb	w0, w0
    1260: b50000a0     	cbnz	x0, 0x1274 <_mech_compact_closed_v2+0x1274>
    1264: f940abe0     	ldr	x0, [sp, #336]
    1268: f84f03e3     	ldur	x3, [sp, #240]
    126c: f84783f5     	ldur	x21, [sp, #120]
    1270: 14000005     	b	0x1284 <_mech_compact_closed_v2+0x1284>
    1274: f9400263     	ldr	x3, [x19]
    1278: 5280002f     	mov	w15, #1
    127c: f940abe0     	ldr	x0, [sp, #336]
    1280: f84783f5     	ldur	x21, [sp, #120]
    1284: eb15001f     	cmp	x0, x21
    1288: 9a9f17e1     	cset	x1, eq
    128c: f940a7e2     	ldr	x2, [sp, #328]
    1290: eb16005f     	cmp	x2, x22
    1294: 9a9f17e0     	cset	x0, eq
    1298: 0a000020     	and	w0, w1, w0
    129c: 0a1b0021     	and	w1, w1, w27
    12a0: 72001c3f     	tst	w1, #0xff
    12a4: f94083e1     	ldr	x1, [sp, #256]
    12a8: f84883ed     	ldur	x13, [sp, #136]
    12ac: 9a8111a1     	csel	x1, x13, x1, ne
    12b0: 72001cbf     	tst	w5, #0xff
    12b4: f84f03e2     	ldur	x2, [sp, #240]
    12b8: 9a811041     	csel	x1, x2, x1, ne
    12bc: 72001c1f     	tst	w0, #0xff
    12c0: f84c03ec     	ldur	x12, [sp, #192]
    12c4: 9a811180     	csel	x0, x12, x1, ne
    12c8: f100081f     	cmp	x0, #2
    12cc: 9a9f17e1     	cset	x1, eq
    12d0: f100001f     	cmp	x0, #0
    12d4: 9a9f17e2     	cset	x2, eq
    12d8: 2a020021     	orr	w1, w1, w2
    12dc: 53001c21     	uxtb	w1, w1
    12e0: b5000d01     	cbnz	x1, 0x1480 <_mech_compact_closed_v2+0x1480>
    12e4: eb15029f     	cmp	x20, x21
    12e8: 9a9f17e2     	cset	x2, eq
    12ec: eb16033f     	cmp	x25, x22
    12f0: 9a9f17e1     	cset	x1, eq
    12f4: 0a010041     	and	w1, w2, w1
    12f8: 0a1a0042     	and	w2, w2, w26
    12fc: 72001c5f     	tst	w2, #0xff
    1300: f94083e2     	ldr	x2, [sp, #256]
    1304: 9a8211a2     	csel	x2, x13, x2, ne
    1308: 72001dff     	tst	w15, #0xff
    130c: f84f03e5     	ldur	x5, [sp, #240]
    1310: 9a8210a2     	csel	x2, x5, x2, ne
    1314: 72001c3f     	tst	w1, #0xff
    1318: 9a821181     	csel	x1, x12, x2, ne
    131c: f100083f     	cmp	x1, #2
    1320: 9a9f17e2     	cset	x2, eq
    1324: f100003f     	cmp	x1, #0
    1328: 9a9f17e5     	cset	x5, eq
    132c: 2a050042     	orr	w2, w2, w5
    1330: 53001c42     	uxtb	w2, w2
    1334: b5000542     	cbnz	x2, 0x13dc <_mech_compact_closed_v2+0x13dc>
    1338: f84f03ec     	ldur	x12, [sp, #240]
    133c: aa0603f7     	mov	x23, x6
    1340: eb17019f     	cmp	x12, x23
    1344: 54001222     	b.hs	0x1588 <_mech_compact_closed_v2+0x1588>
    1348: f84f03e2     	ldur	x2, [sp, #240]
    134c: cb0202c3     	sub	x3, x22, x2
    1350: f100087f     	cmp	x3, #2
    1354: 54000242     	b.hs	0x139c <_mech_compact_closed_v2+0x139c>
    1358: eb16005f     	cmp	x2, x22
    135c: 540001c2     	b.hs	0x1394 <_mech_compact_closed_v2+0x1394>
    1360: f100041f     	cmp	x0, #1
    1364: f84f03e3     	ldur	x3, [sp, #240]
    1368: 9a830183     	csel	x3, x12, x3, eq
    136c: 8b030c83     	add	x3, x4, x3, lsl #3
    1370: fc627860     	ldr	d0, [x3, x2, lsl #3]
    1374: f100043f     	cmp	x1, #1
    1378: f84f03e3     	ldur	x3, [sp, #240]
    137c: 9a830183     	csel	x3, x12, x3, eq
    1380: 8b030e63     	add	x3, x19, x3, lsl #3
    1384: fc627861     	ldr	d1, [x3, x2, lsl #3]
    1388: 1e612800     	fadd	d0, d0, d1
    138c: 8b0c0f83     	add	x3, x28, x12, lsl #3
    1390: fc227860     	str	d0, [x3, x2, lsl #3]
    1394: 8b16018c     	add	x12, x12, x22
    1398: 17ffffea     	b	0x1340 <_mech_compact_closed_v2+0x1340>
    139c: f100041f     	cmp	x0, #1
    13a0: f84f03e3     	ldur	x3, [sp, #240]
    13a4: 9a830183     	csel	x3, x12, x3, eq
    13a8: 8b030c85     	add	x5, x4, x3, lsl #3
    13ac: d37df043     	lsl	x3, x2, #3
    13b0: 3ce368a0     	ldr	q0, [x5, x3]
    13b4: f100043f     	cmp	x1, #1
    13b8: f84f03e5     	ldur	x5, [sp, #240]
    13bc: 9a850185     	csel	x5, x12, x5, eq
    13c0: 8b050e65     	add	x5, x19, x5, lsl #3
    13c4: 3ce368a1     	ldr	q1, [x5, x3]
    13c8: 4e61d400     	fadd.2d	v0, v0, v1
    13cc: 8b0c0f85     	add	x5, x28, x12, lsl #3
    13d0: 3ca368a0     	str	q0, [x5, x3]
    13d4: 91000842     	add	x2, x2, #2
    13d8: 17ffffdd     	b	0x134c <_mech_compact_closed_v2+0x134c>
    13dc: aa0603f7     	mov	x23, x6
    13e0: f84f03e2     	ldur	x2, [sp, #240]
    13e4: f84f03e5     	ldur	x5, [sp, #240]
    13e8: eb1700bf     	cmp	x5, x23
    13ec: 54000ce2     	b.hs	0x1588 <_mech_compact_closed_v2+0x1588>
    13f0: f100083f     	cmp	x1, #2
    13f4: 54000060     	b.eq	0x1400 <_mech_compact_closed_v2+0x1400>
    13f8: aa0303e7     	mov	x7, x3
    13fc: 14000002     	b	0x1404 <_mech_compact_closed_v2+0x1404>
    1400: f8627a67     	ldr	x7, [x19, x2, lsl #3]
    1404: f84f03e6     	ldur	x6, [sp, #240]
    1408: cb0602c8     	sub	x8, x22, x6
    140c: f100091f     	cmp	x8, #2
    1410: 540001e2     	b.hs	0x144c <_mech_compact_closed_v2+0x144c>
    1414: eb1600df     	cmp	x6, x22
    1418: 54000142     	b.hs	0x1440 <_mech_compact_closed_v2+0x1440>
    141c: f100041f     	cmp	x0, #1
    1420: f84f03e8     	ldur	x8, [sp, #240]
    1424: 9a8800ad     	csel	x13, x5, x8, eq
    1428: 8b0d0c8d     	add	x13, x4, x13, lsl #3
    142c: fc6679b0     	ldr	d16, [x13, x6, lsl #3]
    1430: 9e6700f1     	fmov	d17, x7
    1434: 1e712a10     	fadd	d16, d16, d17
    1438: 8b050f8d     	add	x13, x28, x5, lsl #3
    143c: fc2679b0     	str	d16, [x13, x6, lsl #3]
    1440: 8b1600a5     	add	x5, x5, x22
    1444: 91000442     	add	x2, x2, #1
    1448: 17ffffe8     	b	0x13e8 <_mech_compact_closed_v2+0x13e8>
    144c: f100041f     	cmp	x0, #1
    1450: f84f03e8     	ldur	x8, [sp, #240]
    1454: 9a8800a8     	csel	x8, x5, x8, eq
    1458: 8b080c89     	add	x9, x4, x8, lsl #3
    145c: d37df0c8     	lsl	x8, x6, #3
    1460: 3ce86931     	ldr	q17, [x9, x8]
    1464: 9e6700f2     	fmov	d18, x7
    1468: 4e080652     	dup.2d	v18, v18[0]
    146c: 4e72d631     	fadd.2d	v17, v17, v18
    1470: 8b050f89     	add	x9, x28, x5, lsl #3
    1474: 3ca86931     	str	q17, [x9, x8]
    1478: 910008c6     	add	x6, x6, #2
    147c: 17ffffe3     	b	0x1408 <_mech_compact_closed_v2+0x1408>
    1480: aa0603f7     	mov	x23, x6
    1484: eb15029f     	cmp	x20, x21
    1488: 9a9f17e2     	cset	x2, eq
    148c: eb16033f     	cmp	x25, x22
    1490: 9a9f17e1     	cset	x1, eq
    1494: 0a010041     	and	w1, w2, w1
    1498: 0a1a0042     	and	w2, w2, w26
    149c: 72001c5f     	tst	w2, #0xff
    14a0: f94083e2     	ldr	x2, [sp, #256]
    14a4: 9a8211a2     	csel	x2, x13, x2, ne
    14a8: 72001dff     	tst	w15, #0xff
    14ac: f84f03e5     	ldur	x5, [sp, #240]
    14b0: 9a8210a2     	csel	x2, x5, x2, ne
    14b4: 72001c3f     	tst	w1, #0xff
    14b8: 9a821185     	csel	x5, x12, x2, ne
    14bc: f10008bf     	cmp	x5, #2
    14c0: 9a9f17e1     	cset	x1, eq
    14c4: f10000bf     	cmp	x5, #0
    14c8: 9a9f17e2     	cset	x2, eq
    14cc: 2a020021     	orr	w1, w1, w2
    14d0: 53001c21     	uxtb	w1, w1
    14d4: b5000521     	cbnz	x1, 0x1578 <_mech_compact_closed_v2+0x1578>
    14d8: f84f03e1     	ldur	x1, [sp, #240]
    14dc: f84f03e2     	ldur	x2, [sp, #240]
    14e0: eb17005f     	cmp	x2, x23
    14e4: 54000522     	b.hs	0x1588 <_mech_compact_closed_v2+0x1588>
    14e8: f100081f     	cmp	x0, #2
    14ec: 54000060     	b.eq	0x14f8 <_mech_compact_closed_v2+0x14f8>
    14f0: aa0903e6     	mov	x6, x9
    14f4: 14000002     	b	0x14fc <_mech_compact_closed_v2+0x14fc>
    14f8: f8617886     	ldr	x6, [x4, x1, lsl #3]
    14fc: f84f03e3     	ldur	x3, [sp, #240]
    1500: cb0302c7     	sub	x7, x22, x3
    1504: f10008ff     	cmp	x7, #2
    1508: 540001e2     	b.hs	0x1544 <_mech_compact_closed_v2+0x1544>
    150c: eb16007f     	cmp	x3, x22
    1510: 54000142     	b.hs	0x1538 <_mech_compact_closed_v2+0x1538>
    1514: f10004bf     	cmp	x5, #1
    1518: f84f03e7     	ldur	x7, [sp, #240]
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
    1548: f84f03e7     	ldur	x7, [sp, #240]
    154c: 9a870047     	csel	x7, x2, x7, eq
    1550: 8b070e68     	add	x8, x19, x7, lsl #3
    1554: d37df067     	lsl	x7, x3, #3
    1558: 3ce76900     	ldr	q0, [x8, x7]
    155c: 9e6700c1     	fmov	d1, x6
    1560: 4e080421     	dup.2d	v1, v1[0]
    1564: 4e60d420     	fadd.2d	v0, v1, v0
    1568: 8b020f88     	add	x8, x28, x2, lsl #3
    156c: 3ca76900     	str	q0, [x8, x7]
    1570: 91000863     	add	x3, x3, #2
    1574: 17ffffe3     	b	0x1500 <_mech_compact_closed_v2+0x1500>
    1578: f84f03ec     	ldur	x12, [sp, #240]
    157c: f84f03ed     	ldur	x13, [sp, #240]
    1580: eb1701bf     	cmp	x13, x23
    1584: 54000d23     	b.lo	0x1728 <_mech_compact_closed_v2+0x1728>
    1588: b5000078     	cbnz	x24, 0x1594 <_mech_compact_closed_v2+0x1594>
    158c: f940a3e1     	ldr	x1, [sp, #320]
    1590: 14000005     	b	0x15a4 <_mech_compact_closed_v2+0x15a4>
    1594: f9400300     	ldr	x0, [x24]
    1598: 91000400     	add	x0, x0, #1
    159c: f9000300     	str	x0, [x24]
    15a0: f940a3e1     	ldr	x1, [sp, #320]
    15a4: b5000061     	cbnz	x1, 0x15b0 <_mech_compact_closed_v2+0x15b0>
    15a8: f84803e1     	ldur	x1, [sp, #128]
    15ac: 1400000e     	b	0x15e4 <_mech_compact_closed_v2+0x15e4>
    15b0: f940a3e1     	ldr	x1, [sp, #320]
    15b4: f9400020     	ldr	x0, [x1]
    15b8: d1000400     	sub	x0, x0, #1
    15bc: f9000020     	str	x0, [x1]
    15c0: b4000060     	cbz	x0, 0x15cc <_mech_compact_closed_v2+0x15cc>
    15c4: f84803e1     	ldur	x1, [sp, #128]
    15c8: 14000007     	b	0x15e4 <_mech_compact_closed_v2+0x15e4>
    15cc: 90000002     	adrp	x2, 0x1000 <_mech_compact_closed_v2+0x15cc>
    15d0: f9400042     	ldr	x2, [x2]
    15d4: f84603e0     	ldur	x0, [sp, #96]
    15d8: d63f0040     	blr	x2
    15dc: b500c980     	cbnz	x0, 0x2f0c <_mech_compact_closed_v2+0x2f0c>
    15e0: f84803e1     	ldur	x1, [sp, #128]
    15e4: b4000141     	cbz	x1, 0x160c <_mech_compact_closed_v2+0x160c>
    15e8: f9400023     	ldr	x3, [x1]
    15ec: d1000463     	sub	x3, x3, #1
    15f0: f9000023     	str	x3, [x1]
    15f4: b50000c3     	cbnz	x3, 0x160c <_mech_compact_closed_v2+0x160c>
    15f8: 90000006     	adrp	x6, 0x1000 <_mech_compact_closed_v2+0x15f8>
    15fc: f94000c6     	ldr	x6, [x6]
    1600: f84603e0     	ldur	x0, [sp, #96]
    1604: d63f00c0     	blr	x6
    1608: b500c820     	cbnz	x0, 0x2f0c <_mech_compact_closed_v2+0x2f0c>
    160c: f84903e0     	ldur	x0, [sp, #144]
    1610: b4000080     	cbz	x0, 0x1620 <_mech_compact_closed_v2+0x1620>
    1614: f940000f     	ldr	x15, [x0]
    1618: 910005ef     	add	x15, x15, #1
    161c: f900000f     	str	x15, [x0]
    1620: b4000098     	cbz	x24, 0x1630 <_mech_compact_closed_v2+0x1630>
    1624: f9400301     	ldr	x1, [x24]
    1628: 91000421     	add	x1, x1, #1
    162c: f9000301     	str	x1, [x24]
    1630: b5000060     	cbnz	x0, 0x163c <_mech_compact_closed_v2+0x163c>
    1634: f80903e0     	stur	x0, [sp, #144]
    1638: 1400000c     	b	0x1668 <_mech_compact_closed_v2+0x1668>
    163c: f9400001     	ldr	x1, [x0]
    1640: d1000421     	sub	x1, x1, #1
    1644: f9000001     	str	x1, [x0]
    1648: f80903e0     	stur	x0, [sp, #144]
    164c: b50000e1     	cbnz	x1, 0x1668 <_mech_compact_closed_v2+0x1668>
    1650: 90000002     	adrp	x2, 0x1000 <_mech_compact_closed_v2+0x1650>
    1654: f9400042     	ldr	x2, [x2]
    1658: f84603e0     	ldur	x0, [sp, #96]
    165c: f84903e1     	ldur	x1, [sp, #144]
    1660: d63f0040     	blr	x2
    1664: b500c3c0     	cbnz	x0, 0x2edc <_mech_compact_closed_v2+0x2edc>
    1668: b5000098     	cbnz	x24, 0x1678 <_mech_compact_closed_v2+0x1678>
    166c: f84683e2     	ldur	x2, [sp, #104]
    1670: f84a03fa     	ldur	x26, [sp, #160]
    1674: 14000010     	b	0x16b4 <_mech_compact_closed_v2+0x16b4>
    1678: f9400300     	ldr	x0, [x24]
    167c: d1000400     	sub	x0, x0, #1
    1680: f9000300     	str	x0, [x24]
    1684: b4000080     	cbz	x0, 0x1694 <_mech_compact_closed_v2+0x1694>
    1688: f84683e2     	ldur	x2, [sp, #104]
    168c: f84a03fa     	ldur	x26, [sp, #160]
    1690: 14000009     	b	0x16b4 <_mech_compact_closed_v2+0x16b4>
    1694: 90000002     	adrp	x2, 0x1000 <_mech_compact_closed_v2+0x1694>
    1698: f9400042     	ldr	x2, [x2]
    169c: f84603e0     	ldur	x0, [sp, #96]
    16a0: aa1803e1     	mov	x1, x24
    16a4: d63f0040     	blr	x2
    16a8: b500c1e0     	cbnz	x0, 0x2ee4 <_mech_compact_closed_v2+0x2ee4>
    16ac: f84683e2     	ldur	x2, [sp, #104]
    16b0: f84a03fa     	ldur	x26, [sp, #160]
    16b4: f900005a     	str	x26, [x2]
    16b8: f84a83e0     	ldur	x0, [sp, #168]
    16bc: f9000440     	str	x0, [x2, #8]
    16c0: f84983e0     	ldur	x0, [sp, #152]
    16c4: f9000840     	str	x0, [x2, #16]
    16c8: f84b83e0     	ldur	x0, [sp, #184]
    16cc: f9000c40     	str	x0, [x2, #24]
    16d0: f84b03fb     	ldur	x27, [sp, #176]
    16d4: f900105b     	str	x27, [x2, #32]
    16d8: f84903e0     	ldur	x0, [sp, #144]
    16dc: f9001440     	str	x0, [x2, #40]
    16e0: f900185c     	str	x28, [x2, #48]
    16e4: f9001c57     	str	x23, [x2, #56]
    16e8: f84703e6     	ldur	x6, [sp, #112]
    16ec: f9002046     	str	x6, [x2, #64]
    16f0: f9002455     	str	x21, [x2, #72]
    16f4: f9002856     	str	x22, [x2, #80]
    16f8: f9002c58     	str	x24, [x2, #88]
    16fc: f84f03e1     	ldur	x1, [sp, #240]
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
    1728: f84803e1     	ldur	x1, [sp, #128]
    172c: f84683e2     	ldur	x2, [sp, #104]
    1730: f84703e6     	ldur	x6, [sp, #112]
    1734: f84a03fa     	ldur	x26, [sp, #160]
    1738: f84b03fb     	ldur	x27, [sp, #176]
    173c: f100081f     	cmp	x0, #2
    1740: 54000060     	b.eq	0x174c <_mech_compact_closed_v2+0x174c>
    1744: aa0903e7     	mov	x7, x9
    1748: 14000002     	b	0x1750 <_mech_compact_closed_v2+0x1750>
    174c: f86c7887     	ldr	x7, [x4, x12, lsl #3]
    1750: f10008bf     	cmp	x5, #2
    1754: 54000060     	b.eq	0x1760 <_mech_compact_closed_v2+0x1760>
    1758: aa0303ee     	mov	x14, x3
    175c: 14000002     	b	0x1764 <_mech_compact_closed_v2+0x1764>
    1760: f86c7a6e     	ldr	x14, [x19, x12, lsl #3]
    1764: f84f03ea     	ldur	x10, [sp, #240]
    1768: cb0a02c8     	sub	x8, x22, x10
    176c: f100091f     	cmp	x8, #2
    1770: 54000202     	b.hs	0x17b0 <_mech_compact_closed_v2+0x17b0>
    1774: eb16015f     	cmp	x10, x22
    1778: 540000c2     	b.hs	0x1790 <_mech_compact_closed_v2+0x1790>
    177c: 9e6700e2     	fmov	d2, x7
    1780: 9e6701c3     	fmov	d3, x14
    1784: 1e632842     	fadd	d2, d2, d3
    1788: 8b0d0f87     	add	x7, x28, x13, lsl #3
    178c: fc2a78e2     	str	d2, [x7, x10, lsl #3]
    1790: 8b1601ad     	add	x13, x13, x22
    1794: 9100058c     	add	x12, x12, #1
    1798: f80683e2     	stur	x2, [sp, #104]
    179c: f80703e6     	stur	x6, [sp, #112]
    17a0: f80803e1     	stur	x1, [sp, #128]
    17a4: f80a03fa     	stur	x26, [sp, #160]
    17a8: f80b03fb     	stur	x27, [sp, #176]
    17ac: 17ffff75     	b	0x1580 <_mech_compact_closed_v2+0x1580>
    17b0: 9e6700e5     	fmov	d5, x7
    17b4: 4e0804a5     	dup.2d	v5, v5[0]
    17b8: 9e6701c6     	fmov	d6, x14
    17bc: 4e0804c6     	dup.2d	v6, v6[0]
    17c0: 4e66d4a5     	fadd.2d	v5, v5, v6
    17c4: 8b0d0f88     	add	x8, x28, x13, lsl #3
    17c8: d37df14b     	lsl	x11, x10, #3
    17cc: 3cab6905     	str	q5, [x8, x11]
    17d0: 9100094a     	add	x10, x10, #2
    17d4: 17ffffe5     	b	0x1768 <_mech_compact_closed_v2+0x1768>
    17d8: f84683e2     	ldur	x2, [sp, #104]
    17dc: f940b7e4     	ldr	x4, [sp, #360]
    17e0: f84c03ec     	ldur	x12, [sp, #192]
    17e4: f84883ed     	ldur	x13, [sp, #136]
    17e8: f940b3ef     	ldr	x15, [sp, #352]
    17ec: f84a03fa     	ldur	x26, [sp, #160]
    17f0: f84b03fb     	ldur	x27, [sp, #176]
    17f4: cb0300a8     	sub	x8, x5, x3
    17f8: f100111f     	cmp	x8, #4
    17fc: 54000f42     	b.hs	0x19e4 <_mech_compact_closed_v2+0x19e4>
    1800: f100091f     	cmp	x8, #2
    1804: 540006a2     	b.hs	0x18d8 <_mech_compact_closed_v2+0x18d8>
    1808: f84f03e9     	ldur	x9, [sp, #240]
    180c: eb19013f     	cmp	x9, x25
    1810: 54000143     	b.lo	0x1838 <_mech_compact_closed_v2+0x1838>
    1814: 91000463     	add	x3, x3, #1
    1818: f80683e2     	stur	x2, [sp, #104]
    181c: f80883ed     	stur	x13, [sp, #136]
    1820: f80a03fa     	stur	x26, [sp, #160]
    1824: f80b03fb     	stur	x27, [sp, #176]
    1828: f80c03ec     	stur	x12, [sp, #192]
    182c: f900b3ef     	str	x15, [sp, #352]
    1830: f900b7e4     	str	x4, [sp, #360]
    1834: 17fffdcc     	b	0xf64 <_mech_compact_closed_v2+0xf64>
    1838: cb090320     	sub	x0, x25, x9
    183c: f100081f     	cmp	x0, #2
    1840: 54000262     	b.hs	0x188c <_mech_compact_closed_v2+0x188c>
    1844: f84f03e0     	ldur	x0, [sp, #240]
    1848: 4ea41c92     	mov.16b	v18, v4
    184c: eb15001f     	cmp	x0, x21
    1850: 540000a3     	b.lo	0x1864 <_mech_compact_closed_v2+0x1864>
    1854: 9b192460     	madd	x0, x3, x25, x9
    1858: fc207a72     	str	d18, [x19, x0, lsl #3]
    185c: 91000529     	add	x9, x9, #1
    1860: 17ffffeb     	b	0x180c <_mech_compact_closed_v2+0x180c>
    1864: 8b090ee8     	add	x8, x23, x9, lsl #3
    1868: 9b067c0a     	mul	x10, x0, x6
    186c: fc6a6917     	ldr	d23, [x8, x10]
    1870: 8b030ec8     	add	x8, x22, x3, lsl #3
    1874: 9b077c0a     	mul	x10, x0, x7
    1878: fc6a6918     	ldr	d24, [x8, x10]
    187c: 91000400     	add	x0, x0, #1
    1880: 1e770b17     	fmul	d23, d24, d23
    1884: 1e772a52     	fadd	d18, d18, d23
    1888: 17fffff1     	b	0x184c <_mech_compact_closed_v2+0x184c>
    188c: f84f03e0     	ldur	x0, [sp, #240]
    1890: 4ea51ca0     	mov.16b	v0, v5
    1894: eb15001f     	cmp	x0, x21
    1898: 540000c3     	b.lo	0x18b0 <_mech_compact_closed_v2+0x18b0>
    189c: 9b192460     	madd	x0, x3, x25, x9
    18a0: d37df000     	lsl	x0, x0, #3
    18a4: 3ca06a60     	str	q0, [x19, x0]
    18a8: 91000929     	add	x9, x9, #2
    18ac: 17ffffd8     	b	0x180c <_mech_compact_closed_v2+0x180c>
    18b0: 8b090ee8     	add	x8, x23, x9, lsl #3
    18b4: 9b067c0a     	mul	x10, x0, x6
    18b8: 3cea691d     	ldr	q29, [x8, x10]
    18bc: 8b030ec8     	add	x8, x22, x3, lsl #3
    18c0: 9b072008     	madd	x8, x0, x7, x8
    18c4: 91000400     	add	x0, x0, #1
    18c8: 4d40cd1e     	ld1r.2d	{ v30 }, [x8]
    18cc: 6e7ddfdd     	fmul.2d	v29, v30, v29
    18d0: 4e7dd400     	fadd.2d	v0, v0, v29
    18d4: 17fffff0     	b	0x1894 <_mech_compact_closed_v2+0x1894>
    18d8: f84f03e0     	ldur	x0, [sp, #240]
    18dc: eb19001f     	cmp	x0, x25
    18e0: 54000143     	b.lo	0x1908 <_mech_compact_closed_v2+0x1908>
    18e4: 91000863     	add	x3, x3, #2
    18e8: f80683e2     	stur	x2, [sp, #104]
    18ec: f80883ed     	stur	x13, [sp, #136]
    18f0: f80a03fa     	stur	x26, [sp, #160]
    18f4: f80b03fb     	stur	x27, [sp, #176]
    18f8: f80c03ec     	stur	x12, [sp, #192]
    18fc: f900b3ef     	str	x15, [sp, #352]
    1900: f900b7e4     	str	x4, [sp, #360]
    1904: 17fffd98     	b	0xf64 <_mech_compact_closed_v2+0xf64>
    1908: cb000328     	sub	x8, x25, x0
    190c: f100091f     	cmp	x8, #2
    1910: 54000342     	b.hs	0x1978 <_mech_compact_closed_v2+0x1978>
    1914: f84f03e8     	ldur	x8, [sp, #240]
    1918: 4ea41c80     	mov.16b	v0, v4
    191c: 4ea41c81     	mov.16b	v1, v4
    1920: eb15011f     	cmp	x8, x21
    1924: 540000e3     	b.lo	0x1940 <_mech_compact_closed_v2+0x1940>
    1928: 9b190068     	madd	x8, x3, x25, x0
    192c: fc287a61     	str	d1, [x19, x8, lsl #3]
    1930: 8b190108     	add	x8, x8, x25
    1934: fc287a60     	str	d0, [x19, x8, lsl #3]
    1938: 91000400     	add	x0, x0, #1
    193c: 17ffffe8     	b	0x18dc <_mech_compact_closed_v2+0x18dc>
    1940: 8b000ee9     	add	x9, x23, x0, lsl #3
    1944: 9b067d0a     	mul	x10, x8, x6
    1948: fc6a6922     	ldr	d2, [x9, x10]
    194c: 8b030ec9     	add	x9, x22, x3, lsl #3
    1950: 9b077d0a     	mul	x10, x8, x7
    1954: fc6a6923     	ldr	d3, [x9, x10]
    1958: 91002129     	add	x9, x9, #8
    195c: fc6a6926     	ldr	d6, [x9, x10]
    1960: 91000508     	add	x8, x8, #1
    1964: 1e620863     	fmul	d3, d3, d2
    1968: 1e632821     	fadd	d1, d1, d3
    196c: 1e6208c2     	fmul	d2, d6, d2
    1970: 1e622800     	fadd	d0, d0, d2
    1974: 17ffffeb     	b	0x1920 <_mech_compact_closed_v2+0x1920>
    1978: f84f03ee     	ldur	x14, [sp, #240]
    197c: 4ea51cb0     	mov.16b	v16, v5
    1980: 4ea51cb1     	mov.16b	v17, v5
    1984: eb1501df     	cmp	x14, x21
    1988: 54000123     	b.lo	0x19ac <_mech_compact_closed_v2+0x19ac>
    198c: 9b190068     	madd	x8, x3, x25, x0
    1990: d37df109     	lsl	x9, x8, #3
    1994: 3ca96a71     	str	q17, [x19, x9]
    1998: 8b190108     	add	x8, x8, x25
    199c: d37df108     	lsl	x8, x8, #3
    19a0: 3ca86a70     	str	q16, [x19, x8]
    19a4: 91000800     	add	x0, x0, #2
    19a8: 17ffffcd     	b	0x18dc <_mech_compact_closed_v2+0x18dc>
    19ac: 8b000ee8     	add	x8, x23, x0, lsl #3
    19b0: 9b067dc9     	mul	x9, x14, x6
    19b4: 3ce96900     	ldr	q0, [x8, x9]
    19b8: 8b030ec8     	add	x8, x22, x3, lsl #3
    19bc: 9b0721c9     	madd	x9, x14, x7, x8
    19c0: 91002128     	add	x8, x9, #8
    19c4: 910005ce     	add	x14, x14, #1
    19c8: 4d40cd21     	ld1r.2d	{ v1 }, [x9]
    19cc: 6e60dc21     	fmul.2d	v1, v1, v0
    19d0: 4e61d631     	fadd.2d	v17, v17, v1
    19d4: 4d40cd01     	ld1r.2d	{ v1 }, [x8]
    19d8: 6e60dc20     	fmul.2d	v0, v1, v0
    19dc: 4e60d610     	fadd.2d	v16, v16, v0
    19e0: 17ffffe9     	b	0x1984 <_mech_compact_closed_v2+0x1984>
    19e4: f84f03e9     	ldur	x9, [sp, #240]
    19e8: eb19013f     	cmp	x9, x25
    19ec: 54000143     	b.lo	0x1a14 <_mech_compact_closed_v2+0x1a14>
    19f0: 91001063     	add	x3, x3, #4
    19f4: f80683e2     	stur	x2, [sp, #104]
    19f8: f80883ed     	stur	x13, [sp, #136]
    19fc: f80a03fa     	stur	x26, [sp, #160]
    1a00: f80b03fb     	stur	x27, [sp, #176]
    1a04: f80c03ec     	stur	x12, [sp, #192]
    1a08: f900b3ef     	str	x15, [sp, #352]
    1a0c: f900b7e4     	str	x4, [sp, #360]
    1a10: 17fffd55     	b	0xf64 <_mech_compact_closed_v2+0xf64>
    1a14: cb090320     	sub	x0, x25, x9
    1a18: f100081f     	cmp	x0, #2
    1a1c: 54000502     	b.hs	0x1abc <_mech_compact_closed_v2+0x1abc>
    1a20: f84f03e0     	ldur	x0, [sp, #240]
    1a24: 4ea41c80     	mov.16b	v0, v4
    1a28: 4ea41c81     	mov.16b	v1, v4
    1a2c: 4ea41c82     	mov.16b	v2, v4
    1a30: 4ea41c83     	mov.16b	v3, v4
    1a34: eb15001f     	cmp	x0, x21
    1a38: 54000163     	b.lo	0x1a64 <_mech_compact_closed_v2+0x1a64>
    1a3c: 9b192460     	madd	x0, x3, x25, x9
    1a40: fc207a63     	str	d3, [x19, x0, lsl #3]
    1a44: 8b190000     	add	x0, x0, x25
    1a48: fc207a62     	str	d2, [x19, x0, lsl #3]
    1a4c: 8b190000     	add	x0, x0, x25
    1a50: fc207a61     	str	d1, [x19, x0, lsl #3]
    1a54: 8b190000     	add	x0, x0, x25
    1a58: fc207a60     	str	d0, [x19, x0, lsl #3]
    1a5c: 91000529     	add	x9, x9, #1
    1a60: 17ffffe2     	b	0x19e8 <_mech_compact_closed_v2+0x19e8>
    1a64: 8b090ee8     	add	x8, x23, x9, lsl #3
    1a68: 9b067c0a     	mul	x10, x0, x6
    1a6c: fc6a6906     	ldr	d6, [x8, x10]
    1a70: 8b030ec8     	add	x8, x22, x3, lsl #3
    1a74: 9b077c0a     	mul	x10, x0, x7
    1a78: fc6a6907     	ldr	d7, [x8, x10]
    1a7c: 9100210b     	add	x11, x8, #8
    1a80: fc6a6970     	ldr	d16, [x11, x10]
    1a84: 9100410b     	add	x11, x8, #16
    1a88: fc6a6971     	ldr	d17, [x11, x10]
    1a8c: 91006108     	add	x8, x8, #24
    1a90: fc6a6912     	ldr	d18, [x8, x10]
    1a94: 91000400     	add	x0, x0, #1
    1a98: 1e6608e7     	fmul	d7, d7, d6
    1a9c: 1e672863     	fadd	d3, d3, d7
    1aa0: 1e660a07     	fmul	d7, d16, d6
    1aa4: 1e672842     	fadd	d2, d2, d7
    1aa8: 1e660a27     	fmul	d7, d17, d6
    1aac: 1e672821     	fadd	d1, d1, d7
    1ab0: 1e660a46     	fmul	d6, d18, d6
    1ab4: 1e662800     	fadd	d0, d0, d6
    1ab8: 17ffffdf     	b	0x1a34 <_mech_compact_closed_v2+0x1a34>
    1abc: f84f03ea     	ldur	x10, [sp, #240]
    1ac0: 4ea51ca6     	mov.16b	v6, v5
    1ac4: 4ea51ca7     	mov.16b	v7, v5
    1ac8: 4ea51cb0     	mov.16b	v16, v5
    1acc: 4ea51cb1     	mov.16b	v17, v5
    1ad0: eb15015f     	cmp	x10, x21
    1ad4: 540001e3     	b.lo	0x1b10 <_mech_compact_closed_v2+0x1b10>
    1ad8: 9b192468     	madd	x8, x3, x25, x9
    1adc: d37df10a     	lsl	x10, x8, #3
    1ae0: 3caa6a66     	str	q6, [x19, x10]
    1ae4: 8b190108     	add	x8, x8, x25
    1ae8: d37df10a     	lsl	x10, x8, #3
    1aec: 3caa6a67     	str	q7, [x19, x10]
    1af0: 8b190108     	add	x8, x8, x25
    1af4: d37df10a     	lsl	x10, x8, #3
    1af8: 3caa6a71     	str	q17, [x19, x10]
    1afc: 8b190108     	add	x8, x8, x25
    1b00: d37df108     	lsl	x8, x8, #3
    1b04: 3ca86a70     	str	q16, [x19, x8]
    1b08: 91000929     	add	x9, x9, #2
    1b0c: 17ffffb7     	b	0x19e8 <_mech_compact_closed_v2+0x19e8>
    1b10: 8b090eeb     	add	x11, x23, x9, lsl #3
    1b14: 9b067d4e     	mul	x14, x10, x6
    1b18: 3cee6972     	ldr	q18, [x11, x14]
    1b1c: 8b030ecb     	add	x11, x22, x3, lsl #3
    1b20: 9b072d4b     	madd	x11, x10, x7, x11
    1b24: 91002168     	add	x8, x11, #8
    1b28: 91004160     	add	x0, x11, #16
    1b2c: 9100616e     	add	x14, x11, #24
    1b30: 9100054a     	add	x10, x10, #1
    1b34: 4d40cd73     	ld1r.2d	{ v19 }, [x11]
    1b38: 6e72de73     	fmul.2d	v19, v19, v18
    1b3c: 4e73d4c6     	fadd.2d	v6, v6, v19
    1b40: 4d40cd13     	ld1r.2d	{ v19 }, [x8]
    1b44: 6e72de73     	fmul.2d	v19, v19, v18
    1b48: 4e73d4e7     	fadd.2d	v7, v7, v19
    1b4c: 4d40cc13     	ld1r.2d	{ v19 }, [x0]
    1b50: 6e72de73     	fmul.2d	v19, v19, v18
    1b54: 4e73d631     	fadd.2d	v17, v17, v19
    1b58: 4d40cdd3     	ld1r.2d	{ v19 }, [x14]
    1b5c: 6e72de72     	fmul.2d	v18, v19, v18
    1b60: 4e72d610     	fadd.2d	v16, v16, v18
    1b64: 17ffffdb     	b	0x1ad0 <_mech_compact_closed_v2+0x1ad0>
    1b68: f84683e2     	ldur	x2, [sp, #104]
    1b6c: f940b7e4     	ldr	x4, [sp, #360]
    1b70: f84c03ec     	ldur	x12, [sp, #192]
    1b74: f84883ed     	ldur	x13, [sp, #136]
    1b78: f9409fee     	ldr	x14, [sp, #312]
    1b7c: f940b3ef     	ldr	x15, [sp, #352]
    1b80: f84a03fa     	ldur	x26, [sp, #160]
    1b84: f84b03fb     	ldur	x27, [sp, #176]
    1b88: f80903e0     	stur	x0, [sp, #144]
    1b8c: f1000b9f     	cmp	x28, #2
    1b90: 54000060     	b.eq	0x1b9c <_mech_compact_closed_v2+0x1b9c>
    1b94: aa0a03e0     	mov	x0, x10
    1b98: 14000002     	b	0x1ba0 <_mech_compact_closed_v2+0x1ba0>
    1b9c: f86778a0     	ldr	x0, [x5, x7, lsl #3]
    1ba0: f100087f     	cmp	x3, #2
    1ba4: 54000060     	b.eq	0x1bb0 <_mech_compact_closed_v2+0x1bb0>
    1ba8: aa0103e8     	mov	x8, x1
    1bac: 14000002     	b	0x1bb4 <_mech_compact_closed_v2+0x1bb4>
    1bb0: f8677b08     	ldr	x8, [x24, x7, lsl #3]
    1bb4: f84f03f3     	ldur	x19, [sp, #240]
    1bb8: cb13036b     	sub	x11, x27, x19
    1bbc: f100097f     	cmp	x11, #2
    1bc0: 540002a2     	b.hs	0x1c14 <_mech_compact_closed_v2+0x1c14>
    1bc4: eb1b027f     	cmp	x19, x27
    1bc8: 540000c2     	b.hs	0x1be0 <_mech_compact_closed_v2+0x1be0>
    1bcc: 9e67001a     	fmov	d26, x0
    1bd0: 9e67011b     	fmov	d27, x8
    1bd4: 1e7b2b5a     	fadd	d26, d26, d27
    1bd8: 8b090f40     	add	x0, x26, x9, lsl #3
    1bdc: fc33781a     	str	d26, [x0, x19, lsl #3]
    1be0: 8b1b0129     	add	x9, x9, x27
    1be4: 910004e7     	add	x7, x7, #1
    1be8: f84903e0     	ldur	x0, [sp, #144]
    1bec: f84a83e8     	ldur	x8, [sp, #168]
    1bf0: f80683e2     	stur	x2, [sp, #104]
    1bf4: f80883ed     	stur	x13, [sp, #136]
    1bf8: f80a03fa     	stur	x26, [sp, #160]
    1bfc: f80b03fb     	stur	x27, [sp, #176]
    1c00: f80c03ec     	stur	x12, [sp, #192]
    1c04: f9009fee     	str	x14, [sp, #312]
    1c08: f900b3ef     	str	x15, [sp, #352]
    1c0c: f900b7e4     	str	x4, [sp, #360]
    1c10: 17fffc16     	b	0xc68 <_mech_compact_closed_v2+0xc68>
    1c14: 9e67001d     	fmov	d29, x0
    1c18: 4e0807bd     	dup.2d	v29, v29[0]
    1c1c: 9e67011e     	fmov	d30, x8
    1c20: 4e0807de     	dup.2d	v30, v30[0]
    1c24: 4e7ed7bd     	fadd.2d	v29, v29, v30
    1c28: 8b090f4b     	add	x11, x26, x9, lsl #3
    1c2c: d37df266     	lsl	x6, x19, #3
    1c30: 3ca6697d     	str	q29, [x11, x6]
    1c34: 91000a73     	add	x19, x19, #2
    1c38: 17ffffe0     	b	0x1bb8 <_mech_compact_closed_v2+0x1bb8>
    1c3c: f80c83e1     	stur	x1, [sp, #200]
    1c40: f940b3ef     	ldr	x15, [sp, #352]
    1c44: f9409fee     	ldr	x14, [sp, #312]
    1c48: f940cfea     	ldr	x10, [sp, #408]
    1c4c: f940d3e5     	ldr	x5, [sp, #416]
    1c50: f940b7e4     	ldr	x4, [sp, #360]
    1c54: f84683e2     	ldur	x2, [sp, #104]
    1c58: f940bbe1     	ldr	x1, [sp, #368]
    1c5c: cb0d0160     	sub	x0, x11, x13
    1c60: f100101f     	cmp	x0, #4
    1c64: 54000fc2     	b.hs	0x1e5c <_mech_compact_closed_v2+0x1e5c>
    1c68: f100081f     	cmp	x0, #2
    1c6c: 540006e2     	b.hs	0x1d48 <_mech_compact_closed_v2+0x1d48>
    1c70: f84f03e9     	ldur	x9, [sp, #240]
    1c74: eb13013f     	cmp	x9, x19
    1c78: 54000163     	b.lo	0x1ca4 <_mech_compact_closed_v2+0x1ca4>
    1c7c: 910005ad     	add	x13, x13, #1
    1c80: f900d3e5     	str	x5, [sp, #416]
    1c84: f900cfea     	str	x10, [sp, #408]
    1c88: f900bbe1     	str	x1, [sp, #368]
    1c8c: f900b7e4     	str	x4, [sp, #360]
    1c90: f900b3ef     	str	x15, [sp, #352]
    1c94: f9009fee     	str	x14, [sp, #312]
    1c98: f80683e2     	stur	x2, [sp, #104]
    1c9c: f84c83e1     	ldur	x1, [sp, #200]
    1ca0: 17fffa5a     	b	0x608 <_mech_compact_closed_v2+0x608>
    1ca4: cb090260     	sub	x0, x19, x9
    1ca8: f100081f     	cmp	x0, #2
    1cac: 54000262     	b.hs	0x1cf8 <_mech_compact_closed_v2+0x1cf8>
    1cb0: f84f03e0     	ldur	x0, [sp, #240]
    1cb4: 4eb01e12     	mov.16b	v18, v16
    1cb8: eb14001f     	cmp	x0, x20
    1cbc: 540000a3     	b.lo	0x1cd0 <_mech_compact_closed_v2+0x1cd0>
    1cc0: 9b1325a0     	madd	x0, x13, x19, x9
    1cc4: fc207b12     	str	d18, [x24, x0, lsl #3]
    1cc8: 91000529     	add	x9, x9, #1
    1ccc: 17ffffea     	b	0x1c74 <_mech_compact_closed_v2+0x1c74>
    1cd0: 8b090f83     	add	x3, x28, x9, lsl #3
    1cd4: 9b0c7c06     	mul	x6, x0, x12
    1cd8: fc666860     	ldr	d0, [x3, x6]
    1cdc: 9b147da3     	mul	x3, x13, x20
    1ce0: 8b030ec3     	add	x3, x22, x3, lsl #3
    1ce4: fc607861     	ldr	d1, [x3, x0, lsl #3]
    1ce8: 91000400     	add	x0, x0, #1
    1cec: 1e600820     	fmul	d0, d1, d0
    1cf0: 1e602a52     	fadd	d18, d18, d0
    1cf4: 17fffff1     	b	0x1cb8 <_mech_compact_closed_v2+0x1cb8>
    1cf8: f84f03e0     	ldur	x0, [sp, #240]
    1cfc: 4eb11e37     	mov.16b	v23, v17
    1d00: eb14001f     	cmp	x0, x20
    1d04: 540000c3     	b.lo	0x1d1c <_mech_compact_closed_v2+0x1d1c>
    1d08: 9b1325a0     	madd	x0, x13, x19, x9
    1d0c: d37df000     	lsl	x0, x0, #3
    1d10: 3ca06b17     	str	q23, [x24, x0]
    1d14: 91000929     	add	x9, x9, #2
    1d18: 17ffffd7     	b	0x1c74 <_mech_compact_closed_v2+0x1c74>
    1d1c: 8b090f83     	add	x3, x28, x9, lsl #3
    1d20: 9b0c7c06     	mul	x6, x0, x12
    1d24: 3ce66860     	ldr	q0, [x3, x6]
    1d28: 9b147da3     	mul	x3, x13, x20
    1d2c: 8b030ec3     	add	x3, x22, x3, lsl #3
    1d30: 8b000c63     	add	x3, x3, x0, lsl #3
    1d34: 91000400     	add	x0, x0, #1
    1d38: 4d40cc61     	ld1r.2d	{ v1 }, [x3]
    1d3c: 6e60dc20     	fmul.2d	v0, v1, v0
    1d40: 4e60d6f7     	fadd.2d	v23, v23, v0
    1d44: 17ffffef     	b	0x1d00 <_mech_compact_closed_v2+0x1d00>
    1d48: f84f03e9     	ldur	x9, [sp, #240]
    1d4c: eb13013f     	cmp	x9, x19
    1d50: 54000163     	b.lo	0x1d7c <_mech_compact_closed_v2+0x1d7c>
    1d54: 910009ad     	add	x13, x13, #2
    1d58: f900d3e5     	str	x5, [sp, #416]
    1d5c: f900cfea     	str	x10, [sp, #408]
    1d60: f900bbe1     	str	x1, [sp, #368]
    1d64: f900b7e4     	str	x4, [sp, #360]
    1d68: f900b3ef     	str	x15, [sp, #352]
    1d6c: f9009fee     	str	x14, [sp, #312]
    1d70: f80683e2     	stur	x2, [sp, #104]
    1d74: f84c83e1     	ldur	x1, [sp, #200]
    1d78: 17fffa24     	b	0x608 <_mech_compact_closed_v2+0x608>
    1d7c: cb090260     	sub	x0, x19, x9
    1d80: f100081f     	cmp	x0, #2
    1d84: 54000342     	b.hs	0x1dec <_mech_compact_closed_v2+0x1dec>
    1d88: f84f03e0     	ldur	x0, [sp, #240]
    1d8c: 4eb01e00     	mov.16b	v0, v16
    1d90: 4eb01e01     	mov.16b	v1, v16
    1d94: eb14001f     	cmp	x0, x20
    1d98: 540000e3     	b.lo	0x1db4 <_mech_compact_closed_v2+0x1db4>
    1d9c: 9b1325a0     	madd	x0, x13, x19, x9
    1da0: fc207b01     	str	d1, [x24, x0, lsl #3]
    1da4: 8b130003     	add	x3, x0, x19
    1da8: fc237b00     	str	d0, [x24, x3, lsl #3]
    1dac: 91000529     	add	x9, x9, #1
    1db0: 17ffffe7     	b	0x1d4c <_mech_compact_closed_v2+0x1d4c>
    1db4: 8b090f83     	add	x3, x28, x9, lsl #3
    1db8: 9b0c7c06     	mul	x6, x0, x12
    1dbc: fc666863     	ldr	d3, [x3, x6]
    1dc0: 9b147da3     	mul	x3, x13, x20
    1dc4: 8b030ec3     	add	x3, x22, x3, lsl #3
    1dc8: 8b000c67     	add	x7, x3, x0, lsl #3
    1dcc: fc607865     	ldr	d5, [x3, x0, lsl #3]
    1dd0: fc7478e4     	ldr	d4, [x7, x20, lsl #3]
    1dd4: 91000400     	add	x0, x0, #1
    1dd8: 1e6308a5     	fmul	d5, d5, d3
    1ddc: 1e652821     	fadd	d1, d1, d5
    1de0: 1e630883     	fmul	d3, d4, d3
    1de4: 1e632800     	fadd	d0, d0, d3
    1de8: 17ffffeb     	b	0x1d94 <_mech_compact_closed_v2+0x1d94>
    1dec: f84f03e0     	ldur	x0, [sp, #240]
    1df0: 4eb11e23     	mov.16b	v3, v17
    1df4: 4eb11e24     	mov.16b	v4, v17
    1df8: eb14001f     	cmp	x0, x20
    1dfc: 54000123     	b.lo	0x1e20 <_mech_compact_closed_v2+0x1e20>
    1e00: 9b1325a7     	madd	x7, x13, x19, x9
    1e04: d37df0e8     	lsl	x8, x7, #3
    1e08: 3ca86b03     	str	q3, [x24, x8]
    1e0c: 8b1300e8     	add	x8, x7, x19
    1e10: d37df108     	lsl	x8, x8, #3
    1e14: 3ca86b04     	str	q4, [x24, x8]
    1e18: 91000929     	add	x9, x9, #2
    1e1c: 17ffffcc     	b	0x1d4c <_mech_compact_closed_v2+0x1d4c>
    1e20: 8b090f83     	add	x3, x28, x9, lsl #3
    1e24: 9b0c7c06     	mul	x6, x0, x12
    1e28: 3ce66872     	ldr	q18, [x3, x6]
    1e2c: 9b147da3     	mul	x3, x13, x20
    1e30: 8b030ec3     	add	x3, x22, x3, lsl #3
    1e34: 8b000c67     	add	x7, x3, x0, lsl #3
    1e38: 8b140ce3     	add	x3, x7, x20, lsl #3
    1e3c: 91000400     	add	x0, x0, #1
    1e40: 4d40ccf3     	ld1r.2d	{ v19 }, [x7]
    1e44: 6e72de73     	fmul.2d	v19, v19, v18
    1e48: 4e73d463     	fadd.2d	v3, v3, v19
    1e4c: 4d40cc73     	ld1r.2d	{ v19 }, [x3]
    1e50: 6e72de72     	fmul.2d	v18, v19, v18
    1e54: 4e72d484     	fadd.2d	v4, v4, v18
    1e58: 17ffffe8     	b	0x1df8 <_mech_compact_closed_v2+0x1df8>
    1e5c: f84f03e9     	ldur	x9, [sp, #240]
    1e60: eb13013f     	cmp	x9, x19
    1e64: 54000163     	b.lo	0x1e90 <_mech_compact_closed_v2+0x1e90>
    1e68: 910011ad     	add	x13, x13, #4
    1e6c: f900d3e5     	str	x5, [sp, #416]
    1e70: f900cfea     	str	x10, [sp, #408]
    1e74: f900bbe1     	str	x1, [sp, #368]
    1e78: f900b7e4     	str	x4, [sp, #360]
    1e7c: f900b3ef     	str	x15, [sp, #352]
    1e80: f9009fee     	str	x14, [sp, #312]
    1e84: f80683e2     	stur	x2, [sp, #104]
    1e88: f84c83e1     	ldur	x1, [sp, #200]
    1e8c: 17fff9df     	b	0x608 <_mech_compact_closed_v2+0x608>
    1e90: cb090260     	sub	x0, x19, x9
    1e94: f100081f     	cmp	x0, #2
    1e98: 54000502     	b.hs	0x1f38 <_mech_compact_closed_v2+0x1f38>
    1e9c: f84f03e0     	ldur	x0, [sp, #240]
    1ea0: 4eb01e00     	mov.16b	v0, v16
    1ea4: 4eb01e01     	mov.16b	v1, v16
    1ea8: 4eb01e02     	mov.16b	v2, v16
    1eac: 4eb01e1f     	mov.16b	v31, v16
    1eb0: eb14001f     	cmp	x0, x20
    1eb4: 54000163     	b.lo	0x1ee0 <_mech_compact_closed_v2+0x1ee0>
    1eb8: 9b1325a0     	madd	x0, x13, x19, x9
    1ebc: fc207b1f     	str	d31, [x24, x0, lsl #3]
    1ec0: 8b130000     	add	x0, x0, x19
    1ec4: fc207b02     	str	d2, [x24, x0, lsl #3]
    1ec8: 8b130000     	add	x0, x0, x19
    1ecc: fc207b01     	str	d1, [x24, x0, lsl #3]
    1ed0: 8b130000     	add	x0, x0, x19
    1ed4: fc207b00     	str	d0, [x24, x0, lsl #3]
    1ed8: 91000529     	add	x9, x9, #1
    1edc: 17ffffe1     	b	0x1e60 <_mech_compact_closed_v2+0x1e60>
    1ee0: 8b090f83     	add	x3, x28, x9, lsl #3
    1ee4: 9b0c7c06     	mul	x6, x0, x12
    1ee8: fc666879     	ldr	d25, [x3, x6]
    1eec: 9b147da3     	mul	x3, x13, x20
    1ef0: 8b030ec7     	add	x7, x22, x3, lsl #3
    1ef4: 8b000ce3     	add	x3, x7, x0, lsl #3
    1ef8: fc6078fb     	ldr	d27, [x7, x0, lsl #3]
    1efc: 8b140c67     	add	x7, x3, x20, lsl #3
    1f00: fc74787c     	ldr	d28, [x3, x20, lsl #3]
    1f04: 8b140ce3     	add	x3, x7, x20, lsl #3
    1f08: fc7478fd     	ldr	d29, [x7, x20, lsl #3]
    1f0c: fc74787a     	ldr	d26, [x3, x20, lsl #3]
    1f10: 91000400     	add	x0, x0, #1
    1f14: 1e790b7b     	fmul	d27, d27, d25
    1f18: 1e7b2bff     	fadd	d31, d31, d27
    1f1c: 1e790b9b     	fmul	d27, d28, d25
    1f20: 1e7b2842     	fadd	d2, d2, d27
    1f24: 1e790bbb     	fmul	d27, d29, d25
    1f28: 1e7b2821     	fadd	d1, d1, d27
    1f2c: 1e790b59     	fmul	d25, d26, d25
    1f30: 1e792800     	fadd	d0, d0, d25
    1f34: 17ffffdf     	b	0x1eb0 <_mech_compact_closed_v2+0x1eb0>
    1f38: f84f03e0     	ldur	x0, [sp, #240]
    1f3c: 4eb11e20     	mov.16b	v0, v17
    1f40: 4eb11e21     	mov.16b	v1, v17
    1f44: 4eb11e22     	mov.16b	v2, v17
    1f48: 4eb11e23     	mov.16b	v3, v17
    1f4c: eb14001f     	cmp	x0, x20
    1f50: 540001e3     	b.lo	0x1f8c <_mech_compact_closed_v2+0x1f8c>
    1f54: 9b1325a0     	madd	x0, x13, x19, x9
    1f58: d37df003     	lsl	x3, x0, #3
    1f5c: 3ca36b03     	str	q3, [x24, x3]
    1f60: 8b130000     	add	x0, x0, x19
    1f64: d37df003     	lsl	x3, x0, #3
    1f68: 3ca36b02     	str	q2, [x24, x3]
    1f6c: 8b130000     	add	x0, x0, x19
    1f70: d37df003     	lsl	x3, x0, #3
    1f74: 3ca36b00     	str	q0, [x24, x3]
    1f78: 8b130000     	add	x0, x0, x19
    1f7c: d37df000     	lsl	x0, x0, #3
    1f80: 3ca06b01     	str	q1, [x24, x0]
    1f84: 91000929     	add	x9, x9, #2
    1f88: 17ffffb6     	b	0x1e60 <_mech_compact_closed_v2+0x1e60>
    1f8c: 8b090f83     	add	x3, x28, x9, lsl #3
    1f90: 9b0c7c06     	mul	x6, x0, x12
    1f94: 3ce66864     	ldr	q4, [x3, x6]
    1f98: 9b147da3     	mul	x3, x13, x20
    1f9c: 8b030ec3     	add	x3, x22, x3, lsl #3
    1fa0: 8b000c7b     	add	x27, x3, x0, lsl #3
    1fa4: 8b140f68     	add	x8, x27, x20, lsl #3
    1fa8: 8b140d07     	add	x7, x8, x20, lsl #3
    1fac: 8b140ce3     	add	x3, x7, x20, lsl #3
    1fb0: 91000400     	add	x0, x0, #1
    1fb4: 4d40cf65     	ld1r.2d	{ v5 }, [x27]
    1fb8: 6e64dca5     	fmul.2d	v5, v5, v4
    1fbc: 4e65d463     	fadd.2d	v3, v3, v5
    1fc0: 4d40cd05     	ld1r.2d	{ v5 }, [x8]
    1fc4: 6e64dca5     	fmul.2d	v5, v5, v4
    1fc8: 4e65d442     	fadd.2d	v2, v2, v5
    1fcc: 4d40cce5     	ld1r.2d	{ v5 }, [x7]
    1fd0: 6e64dca5     	fmul.2d	v5, v5, v4
    1fd4: 4e65d400     	fadd.2d	v0, v0, v5
    1fd8: 4d40cc65     	ld1r.2d	{ v5 }, [x3]
    1fdc: 6e64dca4     	fmul.2d	v4, v5, v4
    1fe0: 4e64d421     	fadd.2d	v1, v1, v4
    1fe4: 17ffffda     	b	0x1f4c <_mech_compact_closed_v2+0x1f4c>
    1fe8: f84683e2     	ldur	x2, [sp, #104]
    1fec: f940b7e4     	ldr	x4, [sp, #360]
    1ff0: f940d3e5     	ldr	x5, [sp, #416]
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
    20b4: fd400380     	ldr	d0, [x28]
    20b8: 0f000407     	movi.2s	v7, #0
    20bc: aa0303e6     	mov	x6, x3
    20c0: aa1703e7     	mov	x7, x23
    20c4: aa1503e8     	mov	x8, x21
    20c8: aa1603e9     	mov	x9, x22
    20cc: fd4000e1     	ldr	d1, [x7]
    20d0: fd400122     	ldr	d2, [x9]
    20d4: 1e600843     	fmul	d3, d2, d0
    20d8: 0f000404     	movi.2s	v4, #0
    20dc: 1e632883     	fadd	d3, d4, d3
    20e0: fd0000c3     	str	d3, [x6]
    20e4: d1000508     	sub	x8, x8, #1
    20e8: 8b140d29     	add	x9, x9, x20, lsl #3
    20ec: 910020c6     	add	x6, x6, #8
    20f0: 910020e7     	add	x7, x7, #8
    20f4: 1e610841     	fmul	d1, d2, d1
    20f8: 1e6128e7     	fadd	d7, d7, d1
    20fc: b5fffe88     	cbnz	x8, 0x20cc <_mech_compact_closed_v2+0x20cc>
    2100: fd000027     	str	d7, [x1]
    2104: d2800026     	mov	x6, #1
    2108: 14000097     	b	0x2364 <_mech_compact_closed_v2+0x2364>
    210c: 3dc00380     	ldr	q0, [x28]
    2110: 4f00e416     	movi.16b	v22, #0
    2114: 0f000401     	movi.2s	v1, #0
    2118: aa1503e6     	mov	x6, x21
    211c: aa1703e7     	mov	x7, x23
    2120: aa0303e8     	mov	x8, x3
    2124: aa1603e9     	mov	x9, x22
    2128: fd4000e2     	ldr	d2, [x7]
    212c: 3dc00123     	ldr	q3, [x9]
    2130: 6e60dc64     	fmul.2d	v4, v3, v0
    2134: 1e642825     	fadd	d5, d1, d4
    2138: 5e180484     	mov	d4, v4[1]
    213c: 1e6428a4     	fadd	d4, d5, d4
    2140: fd000104     	str	d4, [x8]
    2144: d10004c6     	sub	x6, x6, #1
    2148: 8b140d29     	add	x9, x9, x20, lsl #3
    214c: 91002108     	add	x8, x8, #8
    2150: 910020e7     	add	x7, x7, #8
    2154: 4e080442     	dup.2d	v2, v2[0]
    2158: 6e62dc62     	fmul.2d	v2, v3, v2
    215c: 4e62d6d6     	fadd.2d	v22, v22, v2
    2160: b5fffe46     	cbnz	x6, 0x2128 <_mech_compact_closed_v2+0x2128>
    2164: 3d800036     	str	q22, [x1]
    2168: d2800046     	mov	x6, #2
    216c: 1400007e     	b	0x2364 <_mech_compact_closed_v2+0x2364>
    2170: 3dc00384     	ldr	q4, [x28]
    2174: 3dc00783     	ldr	q3, [x28, #16]
    2178: 3dc00b82     	ldr	q2, [x28, #32]
    217c: 3dc00f81     	ldr	q1, [x28, #48]
    2180: d341fea6     	lsr	x6, x21, #1
    2184: 4f00e400     	movi.16b	v0, #0
    2188: b4000146     	cbz	x6, 0x21b0 <_mech_compact_closed_v2+0x21b0>
    218c: aa0303e8     	mov	x8, x3
    2190: aa1703e9     	mov	x9, x23
    2194: aa1603ea     	mov	x10, x22
    2198: aa0603ed     	mov	x13, x6
    219c: 4ea01c19     	mov.16b	v25, v0
    21a0: 4ea01c1a     	mov.16b	v26, v0
    21a4: 4ea01c1b     	mov.16b	v27, v0
    21a8: 4ea01c1c     	mov.16b	v28, v0
    21ac: 14000009     	b	0x21d0 <_mech_compact_closed_v2+0x21d0>
    21b0: aa0303e8     	mov	x8, x3
    21b4: aa1703e9     	mov	x9, x23
    21b8: aa1603ea     	mov	x10, x22
    21bc: 4ea01c19     	mov.16b	v25, v0
    21c0: 4ea01c1a     	mov.16b	v26, v0
    21c4: 4ea01c1b     	mov.16b	v27, v0
    21c8: 4ea01c1c     	mov.16b	v28, v0
    21cc: 1400003c     	b	0x22bc <_mech_compact_closed_v2+0x22bc>
    21d0: 3dc00125     	ldr	q5, [x9]
    21d4: 3dc00154     	ldr	q20, [x10]
    21d8: 8b140d4b     	add	x11, x10, x20, lsl #3
    21dc: 3cfa6955     	ldr	q21, [x10, x26]
    21e0: 3dc00552     	ldr	q18, [x10, #16]
    21e4: 9100414c     	add	x12, x10, #16
    21e8: 3cfa6993     	ldr	q19, [x12, x26]
    21ec: 3dc00950     	ldr	q16, [x10, #32]
    21f0: 9100814c     	add	x12, x10, #32
    21f4: 3cfa6991     	ldr	q17, [x12, x26]
    21f8: 3dc00d46     	ldr	q6, [x10, #48]
    21fc: 9100c14a     	add	x10, x10, #48
    2200: 3cfa6947     	ldr	q7, [x10, x26]
    2204: 6e64de96     	fmul.2d	v22, v20, v4
    2208: 6e64deb7     	fmul.2d	v23, v21, v4
    220c: 4ed71ad8     	uzp1.2d	v24, v22, v23
    2210: 4e78d418     	fadd.2d	v24, v0, v24
    2214: 4ed75ad6     	uzp2.2d	v22, v22, v23
    2218: 4e76d716     	fadd.2d	v22, v24, v22
    221c: 6e63de57     	fmul.2d	v23, v18, v3
    2220: 6e63de78     	fmul.2d	v24, v19, v3
    2224: 4ed81afd     	uzp1.2d	v29, v23, v24
    2228: 4e7dd6d6     	fadd.2d	v22, v22, v29
    222c: 4ed85af7     	uzp2.2d	v23, v23, v24
    2230: 4e77d6d6     	fadd.2d	v22, v22, v23
    2234: 6e62de17     	fmul.2d	v23, v16, v2
    2238: 6e62de38     	fmul.2d	v24, v17, v2
    223c: 4ed81afd     	uzp1.2d	v29, v23, v24
    2240: 4e7dd6d6     	fadd.2d	v22, v22, v29
    2244: 4ed85af7     	uzp2.2d	v23, v23, v24
    2248: 4e77d6d6     	fadd.2d	v22, v22, v23
    224c: 6e61dcd7     	fmul.2d	v23, v6, v1
    2250: 6e61dcf8     	fmul.2d	v24, v7, v1
    2254: 4ed81afd     	uzp1.2d	v29, v23, v24
    2258: 4e7dd6d6     	fadd.2d	v22, v22, v29
    225c: 4ed85af7     	uzp2.2d	v23, v23, v24
    2260: 4e77d6d6     	fadd.2d	v22, v22, v23
    2264: 3d800116     	str	q22, [x8]
    2268: d10005ad     	sub	x13, x13, #1
    226c: 8b140d6a     	add	x10, x11, x20, lsl #3
    2270: 91004108     	add	x8, x8, #16
    2274: 91004129     	add	x9, x9, #16
    2278: 4fc59294     	fmul.2d	v20, v20, v5[0]
    227c: 4e74d734     	fadd.2d	v20, v25, v20
    2280: 4fc59ab5     	fmul.2d	v21, v21, v5[1]
    2284: 4e75d699     	fadd.2d	v25, v20, v21
    2288: 4fc59252     	fmul.2d	v18, v18, v5[0]
    228c: 4e72d752     	fadd.2d	v18, v26, v18
    2290: 4fc59a73     	fmul.2d	v19, v19, v5[1]
    2294: 4e73d65a     	fadd.2d	v26, v18, v19
    2298: 4fc59210     	fmul.2d	v16, v16, v5[0]
    229c: 4e70d770     	fadd.2d	v16, v27, v16
    22a0: 4fc59a31     	fmul.2d	v17, v17, v5[1]
    22a4: 4e71d61b     	fadd.2d	v27, v16, v17
    22a8: 4fc590c6     	fmul.2d	v6, v6, v5[0]
    22ac: 4e66d786     	fadd.2d	v6, v28, v6
    22b0: 4fc598e5     	fmul.2d	v5, v7, v5[1]
    22b4: 4e65d4dc     	fadd.2d	v28, v6, v5
    22b8: b5fff8cd     	cbnz	x13, 0x21d0 <_mech_compact_closed_v2+0x21d0>
    22bc: 36000435     	tbz	w21, #0, 0x2340 <_mech_compact_closed_v2+0x2340>
    22c0: fd400131     	ldr	d17, [x9]
    22c4: 3dc00152     	ldr	q18, [x10]
    22c8: 3dc00550     	ldr	q16, [x10, #16]
    22cc: 3dc00947     	ldr	q7, [x10, #32]
    22d0: 3dc00d46     	ldr	q6, [x10, #48]
    22d4: 0f000413     	movi.2s	v19, #0
    22d8: 6e64de54     	fmul.2d	v20, v18, v4
    22dc: 1e742a73     	fadd	d19, d19, d20
    22e0: 5e180694     	mov	d20, v20[1]
    22e4: 1e742a73     	fadd	d19, d19, d20
    22e8: 6e63de14     	fmul.2d	v20, v16, v3
    22ec: 1e742a73     	fadd	d19, d19, d20
    22f0: 5e180694     	mov	d20, v20[1]
    22f4: 1e742a73     	fadd	d19, d19, d20
    22f8: 6e62dcf4     	fmul.2d	v20, v7, v2
    22fc: 1e742a73     	fadd	d19, d19, d20
    2300: 5e180694     	mov	d20, v20[1]
    2304: 1e742a73     	fadd	d19, d19, d20
    2308: 6e61dcd4     	fmul.2d	v20, v6, v1
    230c: 1e742a73     	fadd	d19, d19, d20
    2310: 5e180694     	mov	d20, v20[1]
    2314: 1e742a73     	fadd	d19, d19, d20
    2318: fd000113     	str	d19, [x8]
    231c: 4e080631     	dup.2d	v17, v17[0]
    2320: 6e71de52     	fmul.2d	v18, v18, v17
    2324: 4e72d739     	fadd.2d	v25, v25, v18
    2328: 6e71de10     	fmul.2d	v16, v16, v17
    232c: 4e70d75a     	fadd.2d	v26, v26, v16
    2330: 6e71dce7     	fmul.2d	v7, v7, v17
    2334: 4e67d77b     	fadd.2d	v27, v27, v7
    2338: 6e71dcc7     	fmul.2d	v7, v6, v17
    233c: 4e67d79c     	fadd.2d	v28, v28, v7
    2340: 3d800039     	str	q25, [x1]
    2344: 3d80043a     	str	q26, [x1, #16]
    2348: 3d80083b     	str	q27, [x1, #32]
    234c: 3d800c3c     	str	q28, [x1, #48]
    2350: d2800008     	mov	x8, #0
    2354: d10004ec     	sub	x12, x7, #1
    2358: eb0c011f     	cmp	x8, x12
    235c: 54000703     	b.lo	0x243c <_mech_compact_closed_v2+0x243c>
    2360: 927df286     	and	x6, x20, #0xfffffffffffffff8
    2364: d2800007     	mov	x7, #0
    2368: cb060288     	sub	x8, x20, x6
    236c: d341fd09     	lsr	x9, x8, #1
    2370: eb0900ff     	cmp	x7, x9
    2374: 540002e3     	b.lo	0x23d0 <_mech_compact_closed_v2+0x23d0>
    2378: 360032e8     	tbz	w8, #0, 0x29d4 <_mech_compact_closed_v2+0x29d4>
    237c: d1000686     	sub	x6, x20, #1
    2380: fc667b95     	ldr	d21, [x28, x6, lsl #3]
    2384: 8b060ec7     	add	x7, x22, x6, lsl #3
    2388: 0f000400     	movi.2s	v0, #0
    238c: aa1503e8     	mov	x8, x21
    2390: aa0303e9     	mov	x9, x3
    2394: fd4002f6     	ldr	d22, [x23]
    2398: fd400138     	ldr	d24, [x9]
    239c: fd4000f7     	ldr	d23, [x7]
    23a0: 1e750af9     	fmul	d25, d23, d21
    23a4: 1e792b18     	fadd	d24, d24, d25
    23a8: fd000138     	str	d24, [x9]
    23ac: d1000508     	sub	x8, x8, #1
    23b0: 8b140ce7     	add	x7, x7, x20, lsl #3
    23b4: 91002129     	add	x9, x9, #8
    23b8: 910022f7     	add	x23, x23, #8
    23bc: 1e760af7     	fmul	d23, d23, d22
    23c0: 1e772800     	fadd	d0, d0, d23
    23c4: b5fffe88     	cbnz	x8, 0x2394 <_mech_compact_closed_v2+0x2394>
    23c8: fc267820     	str	d0, [x1, x6, lsl #3]
    23cc: 14000182     	b	0x29d4 <_mech_compact_closed_v2+0x29d4>
    23d0: 8b0704cb     	add	x11, x6, x7, lsl #1
    23d4: d37df16a     	lsl	x10, x11, #3
    23d8: 3cea6b9c     	ldr	q28, [x28, x10]
    23dc: 8b0b0ecc     	add	x12, x22, x11, lsl #3
    23e0: 4f00e411     	movi.16b	v17, #0
    23e4: aa1503eb     	mov	x11, x21
    23e8: aa1703ed     	mov	x13, x23
    23ec: aa0303ee     	mov	x14, x3
    23f0: fd4001bd     	ldr	d29, [x13]
    23f4: fd4001df     	ldr	d31, [x14]
    23f8: 3dc0019e     	ldr	q30, [x12]
    23fc: 6e7cdfc0     	fmul.2d	v0, v30, v28
    2400: 1e602bff     	fadd	d31, d31, d0
    2404: 5e180400     	mov	d0, v0[1]
    2408: 1e602bff     	fadd	d31, d31, d0
    240c: fd0001df     	str	d31, [x14]
    2410: d100056b     	sub	x11, x11, #1
    2414: 8b140d8c     	add	x12, x12, x20, lsl #3
    2418: 910021ce     	add	x14, x14, #8
    241c: 910021ad     	add	x13, x13, #8
    2420: 4e0807bf     	dup.2d	v31, v29[0]
    2424: 6e7fdfde     	fmul.2d	v30, v30, v31
    2428: 4e7ed631     	fadd.2d	v17, v17, v30
    242c: b5fffe2b     	cbnz	x11, 0x23f0 <_mech_compact_closed_v2+0x23f0>
    2430: 3caa6831     	str	q17, [x1, x10]
    2434: 910004e7     	add	x7, x7, #1
    2438: 17ffffce     	b	0x2370 <_mech_compact_closed_v2+0x2370>
    243c: 91000508     	add	x8, x8, #1
    2440: d37ae507     	lsl	x7, x8, #6
    2444: 3ce76b90     	ldr	q16, [x28, x7]
    2448: 91004389     	add	x9, x28, #16
    244c: 3ce76927     	ldr	q7, [x9, x7]
    2450: 91008389     	add	x9, x28, #32
    2454: 3ce76926     	ldr	q6, [x9, x7]
    2458: 9100c389     	add	x9, x28, #48
    245c: 3ce76925     	ldr	q5, [x9, x7]
    2460: 8b081acd     	add	x13, x22, x8, lsl #6
    2464: b4000126     	cbz	x6, 0x2488 <_mech_compact_closed_v2+0x2488>
    2468: aa0303e9     	mov	x9, x3
    246c: aa1703ea     	mov	x10, x23
    2470: aa0603eb     	mov	x11, x6
    2474: 4ea01c01     	mov.16b	v1, v0
    2478: 4ea01c02     	mov.16b	v2, v0
    247c: 4ea01c03     	mov.16b	v3, v0
    2480: 4ea01c04     	mov.16b	v4, v0
    2484: 14000008     	b	0x24a4 <_mech_compact_closed_v2+0x24a4>
    2488: aa0303e9     	mov	x9, x3
    248c: aa1703ea     	mov	x10, x23
    2490: 4ea01c01     	mov.16b	v1, v0
    2494: 4ea01c02     	mov.16b	v2, v0
    2498: 4ea01c03     	mov.16b	v3, v0
    249c: 4ea01c04     	mov.16b	v4, v0
    24a0: 1400003d     	b	0x2594 <_mech_compact_closed_v2+0x2594>
    24a4: 3dc00151     	ldr	q17, [x10]
    24a8: 3dc0013a     	ldr	q26, [x9]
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
    24dc: 6e70df1b     	fmul.2d	v27, v24, v16
    24e0: 6e70df3c     	fmul.2d	v28, v25, v16
    24e4: 4edc1b7d     	uzp1.2d	v29, v27, v28
    24e8: 4e7dd75a     	fadd.2d	v26, v26, v29
    24ec: 4edc5b7b     	uzp2.2d	v27, v27, v28
    24f0: 4e7bd75a     	fadd.2d	v26, v26, v27
    24f4: 6e67dedb     	fmul.2d	v27, v22, v7
    24f8: 6e67defc     	fmul.2d	v28, v23, v7
    24fc: 4edc1b7d     	uzp1.2d	v29, v27, v28
    2500: 4e7dd75a     	fadd.2d	v26, v26, v29
    2504: 4edc5b7b     	uzp2.2d	v27, v27, v28
    2508: 4e7bd75a     	fadd.2d	v26, v26, v27
    250c: 6e66de9b     	fmul.2d	v27, v20, v6
    2510: 6e66debc     	fmul.2d	v28, v21, v6
    2514: 4edc1b7d     	uzp1.2d	v29, v27, v28
    2518: 4e7dd75a     	fadd.2d	v26, v26, v29
    251c: 4edc5b7b     	uzp2.2d	v27, v27, v28
    2520: 4e7bd75a     	fadd.2d	v26, v26, v27
    2524: 6e65de5b     	fmul.2d	v27, v18, v5
    2528: 6e65de7c     	fmul.2d	v28, v19, v5
    252c: 4edc1b7d     	uzp1.2d	v29, v27, v28
    2530: 4e7dd75a     	fadd.2d	v26, v26, v29
    2534: 4edc5b7b     	uzp2.2d	v27, v27, v28
    2538: 4e7bd75a     	fadd.2d	v26, v26, v27
    253c: 3d80013a     	str	q26, [x9]
    2540: d100056b     	sub	x11, x11, #1
    2544: 8b140dcd     	add	x13, x14, x20, lsl #3
    2548: 91004129     	add	x9, x9, #16
    254c: 9100414a     	add	x10, x10, #16
    2550: 4fd19318     	fmul.2d	v24, v24, v17[0]
    2554: 4e78d484     	fadd.2d	v4, v4, v24
    2558: 4fd19b38     	fmul.2d	v24, v25, v17[1]
    255c: 4e78d484     	fadd.2d	v4, v4, v24
    2560: 4fd192d6     	fmul.2d	v22, v22, v17[0]
    2564: 4e76d463     	fadd.2d	v3, v3, v22
    2568: 4fd19af6     	fmul.2d	v22, v23, v17[1]
    256c: 4e76d463     	fadd.2d	v3, v3, v22
    2570: 4fd19294     	fmul.2d	v20, v20, v17[0]
    2574: 4e74d442     	fadd.2d	v2, v2, v20
    2578: 4fd19ab4     	fmul.2d	v20, v21, v17[1]
    257c: 4e74d442     	fadd.2d	v2, v2, v20
    2580: 4fd19252     	fmul.2d	v18, v18, v17[0]
    2584: 4e72d421     	fadd.2d	v1, v1, v18
    2588: 4fd19a71     	fmul.2d	v17, v19, v17[1]
    258c: 4e71d421     	fadd.2d	v1, v1, v17
    2590: b5fff8ab     	cbnz	x11, 0x24a4 <_mech_compact_closed_v2+0x24a4>
    2594: 36000435     	tbz	w21, #0, 0x2618 <_mech_compact_closed_v2+0x2618>
    2598: fd400153     	ldr	d19, [x10]
    259c: fd400136     	ldr	d22, [x9]
    25a0: 3dc001b5     	ldr	q21, [x13]
    25a4: 3dc005b4     	ldr	q20, [x13, #16]
    25a8: 3dc009b2     	ldr	q18, [x13, #32]
    25ac: 3dc00db1     	ldr	q17, [x13, #48]
    25b0: 6e70deb0     	fmul.2d	v16, v21, v16
    25b4: 1e702ad6     	fadd	d22, d22, d16
    25b8: 5e180610     	mov	d16, v16[1]
    25bc: 1e702ad0     	fadd	d16, d22, d16
    25c0: 6e67de87     	fmul.2d	v7, v20, v7
    25c4: 1e672a10     	fadd	d16, d16, d7
    25c8: 5e1804e7     	mov	d7, v7[1]
    25cc: 1e672a07     	fadd	d7, d16, d7
    25d0: 6e66de46     	fmul.2d	v6, v18, v6
    25d4: 1e6628e7     	fadd	d7, d7, d6
    25d8: 5e1804c6     	mov	d6, v6[1]
    25dc: 1e6628e6     	fadd	d6, d7, d6
    25e0: 6e65de25     	fmul.2d	v5, v17, v5
    25e4: 1e6528c6     	fadd	d6, d6, d5
    25e8: 5e1804a5     	mov	d5, v5[1]
    25ec: 1e6528c5     	fadd	d5, d6, d5
    25f0: fd000125     	str	d5, [x9]
    25f4: 4e080665     	dup.2d	v5, v19[0]
    25f8: 6e65dea6     	fmul.2d	v6, v21, v5
    25fc: 4e66d484     	fadd.2d	v4, v4, v6
    2600: 6e65de86     	fmul.2d	v6, v20, v5
    2604: 4e66d463     	fadd.2d	v3, v3, v6
    2608: 6e65de46     	fmul.2d	v6, v18, v5
    260c: 4e66d442     	fadd.2d	v2, v2, v6
    2610: 6e65de25     	fmul.2d	v5, v17, v5
    2614: 4e65d421     	fadd.2d	v1, v1, v5
    2618: 3ca76824     	str	q4, [x1, x7]
    261c: 91004029     	add	x9, x1, #16
    2620: 3ca76923     	str	q3, [x9, x7]
    2624: 91008029     	add	x9, x1, #32
    2628: 3ca76922     	str	q2, [x9, x7]
    262c: 9100c029     	add	x9, x1, #48
    2630: 3ca76921     	str	q1, [x9, x7]
    2634: 17ffff49     	b	0x2358 <_mech_compact_closed_v2+0x2358>
    2638: 3dc002e1     	ldr	q1, [x23]
    263c: 3dc006e2     	ldr	q2, [x23, #16]
    2640: 3dc00ae3     	ldr	q3, [x23, #32]
    2644: 4f00e400     	movi.16b	v0, #0
    2648: d2800307     	mov	x7, #24
    264c: 9b077e87     	mul	x7, x20, x7
    2650: d37bea88     	lsl	x8, x20, #5
    2654: d2800509     	mov	x9, #40
    2658: 9b097e89     	mul	x9, x20, x9
    265c: aa0603eb     	mov	x11, x6
    2660: aa0103ec     	mov	x12, x1
    2664: aa1c03ed     	mov	x13, x28
    2668: aa1603ee     	mov	x14, x22
    266c: 4ea01c04     	mov.16b	v4, v0
    2670: 4ea01c05     	mov.16b	v5, v0
    2674: 4ea01c06     	mov.16b	v6, v0
    2678: 3dc001a7     	ldr	q7, [x13]
    267c: 3dc001d4     	ldr	q20, [x14]
    2680: 3cfa69d5     	ldr	q21, [x14, x26]
    2684: 3cf479d2     	ldr	q18, [x14, x20, lsl #4]
    2688: 3ce769d3     	ldr	q19, [x14, x7]
    268c: 3ce869d0     	ldr	q16, [x14, x8]
    2690: 3ce969d1     	ldr	q17, [x14, x9]
    2694: 4fc19296     	fmul.2d	v22, v20, v1[0]
    2698: 4e76d416     	fadd.2d	v22, v0, v22
    269c: 4fc19ab7     	fmul.2d	v23, v21, v1[1]
    26a0: 4e77d6d6     	fadd.2d	v22, v22, v23
    26a4: 4fc29257     	fmul.2d	v23, v18, v2[0]
    26a8: 4e77d6d6     	fadd.2d	v22, v22, v23
    26ac: 4fc29a77     	fmul.2d	v23, v19, v2[1]
    26b0: 4e77d6d6     	fadd.2d	v22, v22, v23
    26b4: 4fc39217     	fmul.2d	v23, v16, v3[0]
    26b8: 4e77d6d6     	fadd.2d	v22, v22, v23
    26bc: 4fc39a37     	fmul.2d	v23, v17, v3[1]
    26c0: 4e77d6d6     	fadd.2d	v22, v22, v23
    26c4: 3d800196     	str	q22, [x12]
    26c8: d100056b     	sub	x11, x11, #1
    26cc: 910041ce     	add	x14, x14, #16
    26d0: 910041ad     	add	x13, x13, #16
    26d4: 9100418c     	add	x12, x12, #16
    26d8: 6e67de94     	fmul.2d	v20, v20, v7
    26dc: 6e67deb5     	fmul.2d	v21, v21, v7
    26e0: 4ed51a96     	uzp1.2d	v22, v20, v21
    26e4: 4e76d4c6     	fadd.2d	v6, v6, v22
    26e8: 4ed55a94     	uzp2.2d	v20, v20, v21
    26ec: 4e74d4c6     	fadd.2d	v6, v6, v20
    26f0: 6e67de52     	fmul.2d	v18, v18, v7
    26f4: 6e67de73     	fmul.2d	v19, v19, v7
    26f8: 4ed31a54     	uzp1.2d	v20, v18, v19
    26fc: 4e74d4a5     	fadd.2d	v5, v5, v20
    2700: 4ed35a52     	uzp2.2d	v18, v18, v19
    2704: 4e72d4a5     	fadd.2d	v5, v5, v18
    2708: 6e67de10     	fmul.2d	v16, v16, v7
    270c: 6e67de27     	fmul.2d	v7, v17, v7
    2710: 4ec71a11     	uzp1.2d	v17, v16, v7
    2714: 4e71d484     	fadd.2d	v4, v4, v17
    2718: 4ec75a07     	uzp2.2d	v7, v16, v7
    271c: 4e67d484     	fadd.2d	v4, v4, v7
    2720: b5fffacb     	cbnz	x11, 0x2678 <_mech_compact_closed_v2+0x2678>
    2724: 3d800066     	str	q6, [x3]
    2728: 3d800465     	str	q5, [x3, #16]
    272c: 3d800864     	str	q4, [x3, #32]
    2730: d280000b     	mov	x11, #0
    2734: d100054a     	sub	x10, x10, #1
    2738: eb0a017f     	cmp	x11, x10
    273c: 540014c2     	b.hs	0x29d4 <_mech_compact_closed_v2+0x29d4>
    2740: 9100056b     	add	x11, x11, #1
    2744: d280060c     	mov	x12, #48
    2748: 9b0c7d6c     	mul	x12, x11, x12
    274c: 3cec6ae1     	ldr	q1, [x23, x12]
    2750: 910042ed     	add	x13, x23, #16
    2754: 3cec69a2     	ldr	q2, [x13, x12]
    2758: 910082ed     	add	x13, x23, #32
    275c: 3cec69a3     	ldr	q3, [x13, x12]
    2760: d28000cd     	mov	x13, #6
    2764: 9b0d7d6d     	mul	x13, x11, x13
    2768: 9b147dad     	mul	x13, x13, x20
    276c: 8b0d0ecd     	add	x13, x22, x13, lsl #3
    2770: aa0603ee     	mov	x14, x6
    2774: aa0103ef     	mov	x15, x1
    2778: aa1c03f3     	mov	x19, x28
    277c: 4ea01c04     	mov.16b	v4, v0
    2780: 4ea01c05     	mov.16b	v5, v0
    2784: 4ea01c06     	mov.16b	v6, v0
    2788: 3dc00267     	ldr	q7, [x19]
    278c: 3dc001f6     	ldr	q22, [x15]
    2790: 3dc001b4     	ldr	q20, [x13]
    2794: 3cfa69b5     	ldr	q21, [x13, x26]
    2798: 3cf479b2     	ldr	q18, [x13, x20, lsl #4]
    279c: 3ce769b3     	ldr	q19, [x13, x7]
    27a0: 3ce869b0     	ldr	q16, [x13, x8]
    27a4: 3ce969b1     	ldr	q17, [x13, x9]
    27a8: 4fc19297     	fmul.2d	v23, v20, v1[0]
    27ac: 4e77d6d6     	fadd.2d	v22, v22, v23
    27b0: 4fc19ab7     	fmul.2d	v23, v21, v1[1]
    27b4: 4e77d6d6     	fadd.2d	v22, v22, v23
    27b8: 4fc29257     	fmul.2d	v23, v18, v2[0]
    27bc: 4e77d6d6     	fadd.2d	v22, v22, v23
    27c0: 4fc29a77     	fmul.2d	v23, v19, v2[1]
    27c4: 4e77d6d6     	fadd.2d	v22, v22, v23
    27c8: 4fc39217     	fmul.2d	v23, v16, v3[0]
    27cc: 4e77d6d6     	fadd.2d	v22, v22, v23
    27d0: 4fc39a37     	fmul.2d	v23, v17, v3[1]
    27d4: 4e77d6d6     	fadd.2d	v22, v22, v23
    27d8: 3d8001f6     	str	q22, [x15]
    27dc: d10005ce     	sub	x14, x14, #1
    27e0: 910041ad     	add	x13, x13, #16
    27e4: 91004273     	add	x19, x19, #16
    27e8: 910041ef     	add	x15, x15, #16
    27ec: 6e67de94     	fmul.2d	v20, v20, v7
    27f0: 6e67deb5     	fmul.2d	v21, v21, v7
    27f4: 4ed51a96     	uzp1.2d	v22, v20, v21
    27f8: 4e76d4c6     	fadd.2d	v6, v6, v22
    27fc: 4ed55a94     	uzp2.2d	v20, v20, v21
    2800: 4e74d4c6     	fadd.2d	v6, v6, v20
    2804: 6e67de52     	fmul.2d	v18, v18, v7
    2808: 6e67de73     	fmul.2d	v19, v19, v7
    280c: 4ed31a54     	uzp1.2d	v20, v18, v19
    2810: 4e74d4a5     	fadd.2d	v5, v5, v20
    2814: 4ed35a52     	uzp2.2d	v18, v18, v19
    2818: 4e72d4a5     	fadd.2d	v5, v5, v18
    281c: 6e67de10     	fmul.2d	v16, v16, v7
    2820: 6e67de27     	fmul.2d	v7, v17, v7
    2824: 4ec71a11     	uzp1.2d	v17, v16, v7
    2828: 4e71d484     	fadd.2d	v4, v4, v17
    282c: 4ec75a07     	uzp2.2d	v7, v16, v7
    2830: 4e67d484     	fadd.2d	v4, v4, v7
    2834: b5fffaae     	cbnz	x14, 0x2788 <_mech_compact_closed_v2+0x2788>
    2838: 3cac6866     	str	q6, [x3, x12]
    283c: 9100406d     	add	x13, x3, #16
    2840: 3cac69a5     	str	q5, [x13, x12]
    2844: 9100806d     	add	x13, x3, #32
    2848: 3cac69a4     	str	q4, [x13, x12]
    284c: 17ffffbb     	b	0x2738 <_mech_compact_closed_v2+0x2738>
    2850: 3dc00387     	ldr	q7, [x28]
    2854: 3dc00790     	ldr	q16, [x28, #16]
    2858: 3dc00b91     	ldr	q17, [x28, #32]
    285c: 3dc00f92     	ldr	q18, [x28, #48]
    2860: 3dc01393     	ldr	q19, [x28, #64]
    2864: d341fea7     	lsr	x7, x21, #1
    2868: 4f00e406     	movi.16b	v6, #0
    286c: aa0703e8     	mov	x8, x7
    2870: aa1703e9     	mov	x9, x23
    2874: aa1603ee     	mov	x14, x22
    2878: aa0303ef     	mov	x15, x3
    287c: 4ea61cd4     	mov.16b	v20, v6
    2880: 4ea61cd5     	mov.16b	v21, v6
    2884: 4ea61cd6     	mov.16b	v22, v6
    2888: 4ea61cd7     	mov.16b	v23, v6
    288c: 4ea61cd8     	mov.16b	v24, v6
    2890: 3dc00139     	ldr	q25, [x9]
    2894: 3dc001c2     	ldr	q2, [x14]
    2898: 8b140dca     	add	x10, x14, x20, lsl #3
    289c: 3cfa69c3     	ldr	q3, [x14, x26]
    28a0: 3dc005c0     	ldr	q0, [x14, #16]
    28a4: 910041cb     	add	x11, x14, #16
    28a8: 3cfa6961     	ldr	q1, [x11, x26]
    28ac: 3dc009de     	ldr	q30, [x14, #32]
    28b0: 910081cb     	add	x11, x14, #32
    28b4: 3cfa697f     	ldr	q31, [x11, x26]
    28b8: 3dc00ddc     	ldr	q28, [x14, #48]
    28bc: 9100c1cb     	add	x11, x14, #48
    28c0: 3cfa697d     	ldr	q29, [x11, x26]
    28c4: 3dc011da     	ldr	q26, [x14, #64]
    28c8: 910101cb     	add	x11, x14, #64
    28cc: 3cfa697b     	ldr	q27, [x11, x26]
    28d0: 6e67dc44     	fmul.2d	v4, v2, v7
    28d4: 6e67dc65     	fmul.2d	v5, v3, v7
    28d8: 4ec51888     	uzp1.2d	v8, v4, v5
    28dc: 4e68d4c8     	fadd.2d	v8, v6, v8
    28e0: 4ec55884     	uzp2.2d	v4, v4, v5
    28e4: 4e64d504     	fadd.2d	v4, v8, v4
    28e8: 6e70dc05     	fmul.2d	v5, v0, v16
    28ec: 6e70dc28     	fmul.2d	v8, v1, v16
    28f0: 4ec818a9     	uzp1.2d	v9, v5, v8
    28f4: 4e69d484     	fadd.2d	v4, v4, v9
    28f8: 4ec858a5     	uzp2.2d	v5, v5, v8
    28fc: 4e65d484     	fadd.2d	v4, v4, v5
    2900: 6e71dfc5     	fmul.2d	v5, v30, v17
    2904: 6e71dfe8     	fmul.2d	v8, v31, v17
    2908: 4ec818a9     	uzp1.2d	v9, v5, v8
    290c: 4e69d484     	fadd.2d	v4, v4, v9
    2910: 4ec858a5     	uzp2.2d	v5, v5, v8
    2914: 4e65d484     	fadd.2d	v4, v4, v5
    2918: 6e72df85     	fmul.2d	v5, v28, v18
    291c: 6e72dfa8     	fmul.2d	v8, v29, v18
    2920: 4ec818a9     	uzp1.2d	v9, v5, v8
    2924: 4e69d484     	fadd.2d	v4, v4, v9
    2928: 4ec858a5     	uzp2.2d	v5, v5, v8
    292c: 4e65d484     	fadd.2d	v4, v4, v5
    2930: 6e73df45     	fmul.2d	v5, v26, v19
    2934: 6e73df68     	fmul.2d	v8, v27, v19
    2938: 4ec818a9     	uzp1.2d	v9, v5, v8
    293c: 4e69d484     	fadd.2d	v4, v4, v9
    2940: 4ec858a5     	uzp2.2d	v5, v5, v8
    2944: 4e65d484     	fadd.2d	v4, v4, v5
    2948: 3d8001e4     	str	q4, [x15]
    294c: d1000508     	sub	x8, x8, #1
    2950: 8b140d4e     	add	x14, x10, x20, lsl #3
    2954: 910041ef     	add	x15, x15, #16
    2958: 91004129     	add	x9, x9, #16
    295c: 4fd99042     	fmul.2d	v2, v2, v25[0]
    2960: 4e62d718     	fadd.2d	v24, v24, v2
    2964: 4fd99862     	fmul.2d	v2, v3, v25[1]
    2968: 4e62d718     	fadd.2d	v24, v24, v2
    296c: 4fd99000     	fmul.2d	v0, v0, v25[0]
    2970: 4e60d6f7     	fadd.2d	v23, v23, v0
    2974: 4fd99820     	fmul.2d	v0, v1, v25[1]
    2978: 4e60d6f7     	fadd.2d	v23, v23, v0
    297c: 4fd993de     	fmul.2d	v30, v30, v25[0]
    2980: 4e7ed694     	fadd.2d	v20, v20, v30
    2984: 4fd99bfe     	fmul.2d	v30, v31, v25[1]
    2988: 4e7ed694     	fadd.2d	v20, v20, v30
    298c: 4fd9939c     	fmul.2d	v28, v28, v25[0]
    2990: 4e7cd6b5     	fadd.2d	v21, v21, v28
    2994: 4fd99bbc     	fmul.2d	v28, v29, v25[1]
    2998: 4e7cd6b5     	fadd.2d	v21, v21, v28
    299c: 4fd9935a     	fmul.2d	v26, v26, v25[0]
    29a0: 4e7ad6d6     	fadd.2d	v22, v22, v26
    29a4: 4fd99b79     	fmul.2d	v25, v27, v25[1]
    29a8: 4e79d6d6     	fadd.2d	v22, v22, v25
    29ac: b5fff728     	cbnz	x8, 0x2890 <_mech_compact_closed_v2+0x2890>
    29b0: 3d800038     	str	q24, [x1]
    29b4: 3d800437     	str	q23, [x1, #16]
    29b8: 3d800834     	str	q20, [x1, #32]
    29bc: 3d800c35     	str	q21, [x1, #48]
    29c0: 3d801036     	str	q22, [x1, #64]
    29c4: d2800008     	mov	x8, #0
    29c8: d10004c9     	sub	x9, x6, #1
    29cc: eb09011f     	cmp	x8, x9
    29d0: 54000783     	b.lo	0x2ac0 <_mech_compact_closed_v2+0x2ac0>
    29d4: d2800006     	mov	x6, #0
    29d8: cb0602a7     	sub	x7, x21, x6
    29dc: f10008ff     	cmp	x7, #2
    29e0: 54000622     	b.hs	0x2aa4 <_mech_compact_closed_v2+0x2aa4>
    29e4: eb1500df     	cmp	x6, x21
    29e8: 540000a2     	b.hs	0x29fc <_mech_compact_closed_v2+0x29fc>
    29ec: fc6678b9     	ldr	d25, [x5, x6, lsl #3]
    29f0: fc66787a     	ldr	d26, [x3, x6, lsl #3]
    29f4: 1e7a2b39     	fadd	d25, d25, d26
    29f8: fc267879     	str	d25, [x3, x6, lsl #3]
    29fc: d2800005     	mov	x5, #0
    2a00: cb050286     	sub	x6, x20, x5
    2a04: f10008df     	cmp	x6, #2
    2a08: 54000402     	b.hs	0x2a88 <_mech_compact_closed_v2+0x2a88>
    2a0c: eb1400bf     	cmp	x5, x20
    2a10: 540000a2     	b.hs	0x2a24 <_mech_compact_closed_v2+0x2a24>
    2a14: fc657880     	ldr	d0, [x4, x5, lsl #3]
    2a18: fc657821     	ldr	d1, [x1, x5, lsl #3]
    2a1c: 1e612800     	fadd	d0, d0, d1
    2a20: fc257820     	str	d0, [x1, x5, lsl #3]
    2a24: f9000043     	str	x3, [x2]
    2a28: f9000455     	str	x21, [x2, #8]
    2a2c: f9000855     	str	x21, [x2, #16]
    2a30: f9000c55     	str	x21, [x2, #24]
    2a34: d2800023     	mov	x3, #1
    2a38: f9001043     	str	x3, [x2, #32]
    2a3c: f9001440     	str	x0, [x2, #40]
    2a40: f9001841     	str	x1, [x2, #48]
    2a44: f9001c54     	str	x20, [x2, #56]
    2a48: f9002054     	str	x20, [x2, #64]
    2a4c: f9002454     	str	x20, [x2, #72]
    2a50: f9002843     	str	x3, [x2, #80]
    2a54: 9100c000     	add	x0, x0, #48
    2a58: f9002c40     	str	x0, [x2, #88]
    2a5c: d2800001     	mov	x1, #0
    2a60: aa0103e0     	mov	x0, x1
    2a64: 910703ff     	add	sp, sp, #448
    2a68: 6cc127e8     	ldp	d8, d9, [sp], #16
    2a6c: a8c153f3     	ldp	x19, x20, [sp], #16
    2a70: a8c15bf5     	ldp	x21, x22, [sp], #16
    2a74: a8c163f7     	ldp	x23, x24, [sp], #16
    2a78: a8c16bf9     	ldp	x25, x26, [sp], #16
    2a7c: a8c173fb     	ldp	x27, x28, [sp], #16
    2a80: a8c17bfd     	ldp	x29, x30, [sp], #16
    2a84: d65f0fff     	retab
    2a88: d37df0a6     	lsl	x6, x5, #3
    2a8c: 3ce66880     	ldr	q0, [x4, x6]
    2a90: 3ce66821     	ldr	q1, [x1, x6]
    2a94: 4e61d400     	fadd.2d	v0, v0, v1
    2a98: 3ca66820     	str	q0, [x1, x6]
    2a9c: 910008a5     	add	x5, x5, #2
    2aa0: 17ffffd8     	b	0x2a00 <_mech_compact_closed_v2+0x2a00>
    2aa4: d37df0c7     	lsl	x7, x6, #3
    2aa8: 3ce768a0     	ldr	q0, [x5, x7]
    2aac: 3ce76861     	ldr	q1, [x3, x7]
    2ab0: 4e61d400     	fadd.2d	v0, v0, v1
    2ab4: 3ca76860     	str	q0, [x3, x7]
    2ab8: 910008c6     	add	x6, x6, #2
    2abc: 17ffffc7     	b	0x29d8 <_mech_compact_closed_v2+0x29d8>
    2ac0: 91000508     	add	x8, x8, #1
    2ac4: d2800a0a     	mov	x10, #80
    2ac8: 9b0a7d09     	mul	x9, x8, x10
    2acc: 3ce96b80     	ldr	q0, [x28, x9]
    2ad0: 9100438b     	add	x11, x28, #16
    2ad4: 3ce96961     	ldr	q1, [x11, x9]
    2ad8: 9100838b     	add	x11, x28, #32
    2adc: 3ce96962     	ldr	q2, [x11, x9]
    2ae0: 9100c38b     	add	x11, x28, #48
    2ae4: 3ce96964     	ldr	q4, [x11, x9]
    2ae8: 9101038b     	add	x11, x28, #64
    2aec: 3ce96967     	ldr	q7, [x11, x9]
    2af0: 9b0a590e     	madd	x14, x8, x10, x22
    2af4: aa0703ea     	mov	x10, x7
    2af8: aa1703eb     	mov	x11, x23
    2afc: aa0303ec     	mov	x12, x3
    2b00: 4ea61cc3     	mov.16b	v3, v6
    2b04: 4ea61cc5     	mov.16b	v5, v6
    2b08: 4ea61cd0     	mov.16b	v16, v6
    2b0c: 4ea61cd1     	mov.16b	v17, v6
    2b10: 4ea61cd2     	mov.16b	v18, v6
    2b14: 3dc00173     	ldr	q19, [x11]
    2b18: 3dc0019e     	ldr	q30, [x12]
    2b1c: 3dc001dc     	ldr	q28, [x14]
    2b20: 8b140dcd     	add	x13, x14, x20, lsl #3
    2b24: 3cfa69dd     	ldr	q29, [x14, x26]
    2b28: 3dc005da     	ldr	q26, [x14, #16]
    2b2c: 910041cf     	add	x15, x14, #16
    2b30: 3cfa69fb     	ldr	q27, [x15, x26]
    2b34: 3dc009d8     	ldr	q24, [x14, #32]
    2b38: 910081cf     	add	x15, x14, #32
    2b3c: 3cfa69f9     	ldr	q25, [x15, x26]
    2b40: 3dc00dd6     	ldr	q22, [x14, #48]
    2b44: 9100c1cf     	add	x15, x14, #48
    2b48: 3cfa69f7     	ldr	q23, [x15, x26]
    2b4c: 3dc011d4     	ldr	q20, [x14, #64]
    2b50: 910101ce     	add	x14, x14, #64
    2b54: 3cfa69d5     	ldr	q21, [x14, x26]
    2b58: 6e60df9f     	fmul.2d	v31, v28, v0
    2b5c: 6e60dfa8     	fmul.2d	v8, v29, v0
    2b60: 4ec81be9     	uzp1.2d	v9, v31, v8
    2b64: 4e69d7de     	fadd.2d	v30, v30, v9
    2b68: 4ec85bff     	uzp2.2d	v31, v31, v8
    2b6c: 4e7fd7de     	fadd.2d	v30, v30, v31
    2b70: 6e61df5f     	fmul.2d	v31, v26, v1
    2b74: 6e61df68     	fmul.2d	v8, v27, v1
    2b78: 4ec81be9     	uzp1.2d	v9, v31, v8
    2b7c: 4e69d7de     	fadd.2d	v30, v30, v9
    2b80: 4ec85bff     	uzp2.2d	v31, v31, v8
    2b84: 4e7fd7de     	fadd.2d	v30, v30, v31
    2b88: 6e62df1f     	fmul.2d	v31, v24, v2
    2b8c: 6e62df28     	fmul.2d	v8, v25, v2
    2b90: 4ec81be9     	uzp1.2d	v9, v31, v8
    2b94: 4e69d7de     	fadd.2d	v30, v30, v9
    2b98: 4ec85bff     	uzp2.2d	v31, v31, v8
    2b9c: 4e7fd7de     	fadd.2d	v30, v30, v31
    2ba0: 6e64dedf     	fmul.2d	v31, v22, v4
    2ba4: 6e64dee8     	fmul.2d	v8, v23, v4
    2ba8: 4ec81be9     	uzp1.2d	v9, v31, v8
    2bac: 4e69d7de     	fadd.2d	v30, v30, v9
    2bb0: 4ec85bff     	uzp2.2d	v31, v31, v8
    2bb4: 4e7fd7de     	fadd.2d	v30, v30, v31
    2bb8: 6e67de9f     	fmul.2d	v31, v20, v7
    2bbc: 6e67dea8     	fmul.2d	v8, v21, v7
    2bc0: 4ec81be9     	uzp1.2d	v9, v31, v8
    2bc4: 4e69d7de     	fadd.2d	v30, v30, v9
    2bc8: 4ec85bff     	uzp2.2d	v31, v31, v8
    2bcc: 4e7fd7de     	fadd.2d	v30, v30, v31
    2bd0: 3d80019e     	str	q30, [x12]
    2bd4: d100054a     	sub	x10, x10, #1
    2bd8: 8b140dae     	add	x14, x13, x20, lsl #3
    2bdc: 9100418c     	add	x12, x12, #16
    2be0: 9100416b     	add	x11, x11, #16
    2be4: 4fd3939c     	fmul.2d	v28, v28, v19[0]
    2be8: 4e7cd652     	fadd.2d	v18, v18, v28
    2bec: 4fd39bbc     	fmul.2d	v28, v29, v19[1]
    2bf0: 4e7cd652     	fadd.2d	v18, v18, v28
    2bf4: 4fd3935a     	fmul.2d	v26, v26, v19[0]
    2bf8: 4e7ad631     	fadd.2d	v17, v17, v26
    2bfc: 4fd39b7a     	fmul.2d	v26, v27, v19[1]
    2c00: 4e7ad631     	fadd.2d	v17, v17, v26
    2c04: 4fd39318     	fmul.2d	v24, v24, v19[0]
    2c08: 4e78d610     	fadd.2d	v16, v16, v24
    2c0c: 4fd39b38     	fmul.2d	v24, v25, v19[1]
    2c10: 4e78d610     	fadd.2d	v16, v16, v24
    2c14: 4fd392d6     	fmul.2d	v22, v22, v19[0]
    2c18: 4e76d4a5     	fadd.2d	v5, v5, v22
    2c1c: 4fd39af6     	fmul.2d	v22, v23, v19[1]
    2c20: 4e76d4a5     	fadd.2d	v5, v5, v22
    2c24: 4fd39294     	fmul.2d	v20, v20, v19[0]
    2c28: 4e74d463     	fadd.2d	v3, v3, v20
    2c2c: 4fd39ab3     	fmul.2d	v19, v21, v19[1]
    2c30: 4e73d463     	fadd.2d	v3, v3, v19
    2c34: b5fff70a     	cbnz	x10, 0x2b14 <_mech_compact_closed_v2+0x2b14>
    2c38: 3ca96832     	str	q18, [x1, x9]
    2c3c: 9100402a     	add	x10, x1, #16
    2c40: 3ca96951     	str	q17, [x10, x9]
    2c44: 9100802a     	add	x10, x1, #32
    2c48: 3ca96950     	str	q16, [x10, x9]
    2c4c: 9100c02a     	add	x10, x1, #48
    2c50: 3ca96945     	str	q5, [x10, x9]
    2c54: 9101002a     	add	x10, x1, #64
    2c58: 3ca96943     	str	q3, [x10, x9]
    2c5c: 17ffff5b     	b	0x29c8 <_mech_compact_closed_v2+0x29c8>
    2c60: f80703e2     	stur	x2, [sp, #112]
    2c64: f80783fa     	stur	x26, [sp, #120]
    2c68: f80803e4     	stur	x4, [sp, #128]
    2c6c: f90093e9     	str	x9, [sp, #288]
    2c70: f90097ea     	str	x10, [sp, #296]
    2c74: f9009fe8     	str	x8, [sp, #312]
    2c78: f900b7e0     	str	x0, [sp, #360]
    2c7c: f900bbe5     	str	x5, [sp, #368]
    2c80: f900bfed     	str	x13, [sp, #376]
    2c84: f900c3ef     	str	x15, [sp, #384]
    2c88: f900c7ee     	str	x14, [sp, #392]
    2c8c: f900cbeb     	str	x11, [sp, #400]
    2c90: f900cfec     	str	x12, [sp, #408]
    2c94: f900d3e6     	str	x6, [sp, #416]
    2c98: f900d7f8     	str	x24, [sp, #424]
    2c9c: f900dbe3     	str	x3, [sp, #432]
    2ca0: 17fff5ae     	b	0x358 <_mech_compact_closed_v2+0x358>
    2ca4: f80703e2     	stur	x2, [sp, #112]
    2ca8: f80783fa     	stur	x26, [sp, #120]
    2cac: f90093e9     	str	x9, [sp, #288]
    2cb0: f90097ea     	str	x10, [sp, #296]
    2cb4: f9009fe8     	str	x8, [sp, #312]
    2cb8: f900b7e0     	str	x0, [sp, #360]
    2cbc: f900bbe5     	str	x5, [sp, #368]
    2cc0: f900bfed     	str	x13, [sp, #376]
    2cc4: f900c3ef     	str	x15, [sp, #384]
    2cc8: f900c7ee     	str	x14, [sp, #392]
    2ccc: f900cbeb     	str	x11, [sp, #400]
    2cd0: f900cfec     	str	x12, [sp, #408]
    2cd4: f900d3e6     	str	x6, [sp, #416]
    2cd8: f900d7f8     	str	x24, [sp, #424]
    2cdc: f900dbe3     	str	x3, [sp, #432]
    2ce0: 17fff59e     	b	0x358 <_mech_compact_closed_v2+0x358>
    2ce4: f80703e2     	stur	x2, [sp, #112]
    2ce8: f80783fa     	stur	x26, [sp, #120]
    2cec: f90093e9     	str	x9, [sp, #288]
    2cf0: f90097ea     	str	x10, [sp, #296]
    2cf4: f9009fe8     	str	x8, [sp, #312]
    2cf8: f900b7e0     	str	x0, [sp, #360]
    2cfc: f900bbe5     	str	x5, [sp, #368]
    2d00: f900bfed     	str	x13, [sp, #376]
    2d04: f900c3ef     	str	x15, [sp, #384]
    2d08: f900c7ee     	str	x14, [sp, #392]
    2d0c: f900cbeb     	str	x11, [sp, #400]
    2d10: f900cfec     	str	x12, [sp, #408]
    2d14: f900d3e6     	str	x6, [sp, #416]
    2d18: f900d7f8     	str	x24, [sp, #424]
    2d1c: 17fff58f     	b	0x358 <_mech_compact_closed_v2+0x358>
    2d20: f80703e2     	stur	x2, [sp, #112]
    2d24: f80783fa     	stur	x26, [sp, #120]
    2d28: f90093e9     	str	x9, [sp, #288]
    2d2c: f90097ea     	str	x10, [sp, #296]
    2d30: f9009fe8     	str	x8, [sp, #312]
    2d34: f900b7e0     	str	x0, [sp, #360]
    2d38: f900bbe5     	str	x5, [sp, #368]
    2d3c: f900bfed     	str	x13, [sp, #376]
    2d40: f900c3ef     	str	x15, [sp, #384]
    2d44: f900c7ee     	str	x14, [sp, #392]
    2d48: f900cbeb     	str	x11, [sp, #400]
    2d4c: f900cfec     	str	x12, [sp, #408]
    2d50: f900d3e6     	str	x6, [sp, #416]
    2d54: 17fff581     	b	0x358 <_mech_compact_closed_v2+0x358>
    2d58: f80703e2     	stur	x2, [sp, #112]
    2d5c: f80783fa     	stur	x26, [sp, #120]
    2d60: f90093e9     	str	x9, [sp, #288]
    2d64: f90097ea     	str	x10, [sp, #296]
    2d68: f9009fe8     	str	x8, [sp, #312]
    2d6c: f900b7e0     	str	x0, [sp, #360]
    2d70: f900bbe5     	str	x5, [sp, #368]
    2d74: f900bfed     	str	x13, [sp, #376]
    2d78: f900c3ef     	str	x15, [sp, #384]
    2d7c: f900c7ee     	str	x14, [sp, #392]
    2d80: f900cbeb     	str	x11, [sp, #400]
    2d84: f900cfec     	str	x12, [sp, #408]
    2d88: f900d3e6     	str	x6, [sp, #416]
    2d8c: 17fff573     	b	0x358 <_mech_compact_closed_v2+0x358>
    2d90: f90093e9     	str	x9, [sp, #288]
    2d94: f90097ea     	str	x10, [sp, #296]
    2d98: f9009fe8     	str	x8, [sp, #312]
    2d9c: f900b7e0     	str	x0, [sp, #360]
    2da0: f900bfed     	str	x13, [sp, #376]
    2da4: f900c3ef     	str	x15, [sp, #384]
    2da8: f900c7ee     	str	x14, [sp, #392]
    2dac: f900cbeb     	str	x11, [sp, #400]
    2db0: f900cfec     	str	x12, [sp, #408]
    2db4: f900d3e6     	str	x6, [sp, #416]
    2db8: 17fff568     	b	0x358 <_mech_compact_closed_v2+0x358>
    2dbc: f90093e9     	str	x9, [sp, #288]
    2dc0: f90097ea     	str	x10, [sp, #296]
    2dc4: f9009fe8     	str	x8, [sp, #312]
    2dc8: f900b7e0     	str	x0, [sp, #360]
    2dcc: f900bfed     	str	x13, [sp, #376]
    2dd0: f900c3ef     	str	x15, [sp, #384]
    2dd4: f900c7ee     	str	x14, [sp, #392]
    2dd8: f900cbeb     	str	x11, [sp, #400]
    2ddc: f900cfec     	str	x12, [sp, #408]
    2de0: f900d3e6     	str	x6, [sp, #416]
    2de4: 17fff55d     	b	0x358 <_mech_compact_closed_v2+0x358>
    2de8: f90093e9     	str	x9, [sp, #288]
    2dec: f90097ea     	str	x10, [sp, #296]
    2df0: f9009fe8     	str	x8, [sp, #312]
    2df4: f900b7e0     	str	x0, [sp, #360]
    2df8: f900d3e6     	str	x6, [sp, #416]
    2dfc: 17fff557     	b	0x358 <_mech_compact_closed_v2+0x358>
    2e00: f90093e9     	str	x9, [sp, #288]
    2e04: f90097ea     	str	x10, [sp, #296]
    2e08: f9009fe8     	str	x8, [sp, #312]
    2e0c: f900b7e0     	str	x0, [sp, #360]
    2e10: 17fff552     	b	0x358 <_mech_compact_closed_v2+0x358>
    2e14: f90093e9     	str	x9, [sp, #288]
    2e18: f90097ea     	str	x10, [sp, #296]
    2e1c: f9009fe8     	str	x8, [sp, #312]
    2e20: f900b7e0     	str	x0, [sp, #360]
    2e24: 17fff54d     	b	0x358 <_mech_compact_closed_v2+0x358>
    2e28: f900b7e0     	str	x0, [sp, #360]
    2e2c: 17fff54b     	b	0x358 <_mech_compact_closed_v2+0x358>
    2e30: f900b7e0     	str	x0, [sp, #360]
    2e34: 17fff549     	b	0x358 <_mech_compact_closed_v2+0x358>
    2e38: f900b7e0     	str	x0, [sp, #360]
    2e3c: 17fff547     	b	0x358 <_mech_compact_closed_v2+0x358>
    2e40: f94083e1     	ldr	x1, [sp, #256]
    2e44: 14000046     	b	0x2f5c <_mech_compact_closed_v2+0x2f5c>
    2e48: f94083e1     	ldr	x1, [sp, #256]
    2e4c: 14000044     	b	0x2f5c <_mech_compact_closed_v2+0x2f5c>
    2e50: f94083e1     	ldr	x1, [sp, #256]
    2e54: 14000042     	b	0x2f5c <_mech_compact_closed_v2+0x2f5c>
    2e58: f94083e1     	ldr	x1, [sp, #256]
    2e5c: 14000040     	b	0x2f5c <_mech_compact_closed_v2+0x2f5c>
    2e60: f94083e1     	ldr	x1, [sp, #256]
    2e64: 1400003e     	b	0x2f5c <_mech_compact_closed_v2+0x2f5c>
    2e68: f94083e1     	ldr	x1, [sp, #256]
    2e6c: 1400003c     	b	0x2f5c <_mech_compact_closed_v2+0x2f5c>
    2e70: f94083e1     	ldr	x1, [sp, #256]
    2e74: 1400003a     	b	0x2f5c <_mech_compact_closed_v2+0x2f5c>
    2e78: f94083e1     	ldr	x1, [sp, #256]
    2e7c: 14000038     	b	0x2f5c <_mech_compact_closed_v2+0x2f5c>
    2e80: f94083e1     	ldr	x1, [sp, #256]
    2e84: 14000036     	b	0x2f5c <_mech_compact_closed_v2+0x2f5c>
    2e88: f94083e1     	ldr	x1, [sp, #256]
    2e8c: 14000034     	b	0x2f5c <_mech_compact_closed_v2+0x2f5c>
    2e90: f94083e1     	ldr	x1, [sp, #256]
    2e94: 14000032     	b	0x2f5c <_mech_compact_closed_v2+0x2f5c>
    2e98: f94083e1     	ldr	x1, [sp, #256]
    2e9c: 14000030     	b	0x2f5c <_mech_compact_closed_v2+0x2f5c>
    2ea0: f94083e1     	ldr	x1, [sp, #256]
    2ea4: 1400002e     	b	0x2f5c <_mech_compact_closed_v2+0x2f5c>
    2ea8: f94083e1     	ldr	x1, [sp, #256]
    2eac: 1400002c     	b	0x2f5c <_mech_compact_closed_v2+0x2f5c>
    2eb0: d2800081     	mov	x1, #4
    2eb4: 910703ff     	add	sp, sp, #448
    2eb8: 6cc127e8     	ldp	d8, d9, [sp], #16
    2ebc: a8c153f3     	ldp	x19, x20, [sp], #16
    2ec0: a8c15bf5     	ldp	x21, x22, [sp], #16
    2ec4: a8c163f7     	ldp	x23, x24, [sp], #16
    2ec8: a8c16bf9     	ldp	x25, x26, [sp], #16
    2ecc: a8c173fb     	ldp	x27, x28, [sp], #16
    2ed0: a8c17bfd     	ldp	x29, x30, [sp], #16
    2ed4: d65f0fff     	retab
    2ed8: 14000017     	b	0x2f34 <_mech_compact_closed_v2+0x2f34>
    2edc: f84e03e1     	ldur	x1, [sp, #224]
    2ee0: 14000002     	b	0x2ee8 <_mech_compact_closed_v2+0x2ee8>
    2ee4: f84e03e1     	ldur	x1, [sp, #224]
    2ee8: 910703ff     	add	sp, sp, #448
    2eec: 6cc127e8     	ldp	d8, d9, [sp], #16
    2ef0: a8c153f3     	ldp	x19, x20, [sp], #16
    2ef4: a8c15bf5     	ldp	x21, x22, [sp], #16
    2ef8: a8c163f7     	ldp	x23, x24, [sp], #16
    2efc: a8c16bf9     	ldp	x25, x26, [sp], #16
    2f00: a8c173fb     	ldp	x27, x28, [sp], #16
    2f04: a8c17bfd     	ldp	x29, x30, [sp], #16
    2f08: d65f0fff     	retab
    2f0c: d28000c1     	mov	x1, #6
    2f10: 910703ff     	add	sp, sp, #448
    2f14: 6cc127e8     	ldp	d8, d9, [sp], #16
    2f18: a8c153f3     	ldp	x19, x20, [sp], #16
    2f1c: a8c15bf5     	ldp	x21, x22, [sp], #16
    2f20: a8c163f7     	ldp	x23, x24, [sp], #16
    2f24: a8c16bf9     	ldp	x25, x26, [sp], #16
    2f28: a8c173fb     	ldp	x27, x28, [sp], #16
    2f2c: a8c17bfd     	ldp	x29, x30, [sp], #16
    2f30: d65f0fff     	retab
    2f34: d28000a1     	mov	x1, #5
    2f38: 910703ff     	add	sp, sp, #448
    2f3c: 6cc127e8     	ldp	d8, d9, [sp], #16
    2f40: a8c153f3     	ldp	x19, x20, [sp], #16
    2f44: a8c15bf5     	ldp	x21, x22, [sp], #16
    2f48: a8c163f7     	ldp	x23, x24, [sp], #16
    2f4c: a8c16bf9     	ldp	x25, x26, [sp], #16
    2f50: a8c173fb     	ldp	x27, x28, [sp], #16
    2f54: a8c17bfd     	ldp	x29, x30, [sp], #16
    2f58: d65f0fff     	retab
    2f5c: f94083e1     	ldr	x1, [sp, #256]
    2f60: 910703ff     	add	sp, sp, #448
    2f64: 6cc127e8     	ldp	d8, d9, [sp], #16
    2f68: a8c153f3     	ldp	x19, x20, [sp], #16
    2f6c: a8c15bf5     	ldp	x21, x22, [sp], #16
    2f70: a8c163f7     	ldp	x23, x24, [sp], #16
    2f74: a8c16bf9     	ldp	x25, x26, [sp], #16
    2f78: a8c173fb     	ldp	x27, x28, [sp], #16
    2f7c: a8c17bfd     	ldp	x29, x30, [sp], #16
    2f80: d65f0fff     	retab
    2f84: d2800041     	mov	x1, #2
    2f88: 910703ff     	add	sp, sp, #448
    2f8c: 6cc127e8     	ldp	d8, d9, [sp], #16
    2f90: a8c153f3     	ldp	x19, x20, [sp], #16
    2f94: a8c15bf5     	ldp	x21, x22, [sp], #16
    2f98: a8c163f7     	ldp	x23, x24, [sp], #16
    2f9c: a8c16bf9     	ldp	x25, x26, [sp], #16
    2fa0: a8c173fb     	ldp	x27, x28, [sp], #16
    2fa4: a8c17bfd     	ldp	x29, x30, [sp], #16
    2fa8: d65f0fff     	retab
    2fac: 0000c11f     	udf	#49439
    2fb0: 0000c11f     	udf	#49439
