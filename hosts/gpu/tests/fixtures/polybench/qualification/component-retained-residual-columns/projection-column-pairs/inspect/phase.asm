
/private/tmp/mech-polybench-optimization/projection-column-pairs/inspect/entry.o:	file format mach-o arm64

Disassembly of section __TEXT,__text:

0000000000000000 <_mech_compact_numeric_5>:
       0: d503237f     	pacibsp
       4: a9bf7bfd     	stp	x29, x30, [sp, #-16]!
       8: 910003fd     	mov	x29, sp
       c: 6dbf3fee     	stp	d14, d15, [sp, #-16]!
      10: 6dbf37ec     	stp	d12, d13, [sp, #-16]!
      14: 6dbf2fea     	stp	d10, d11, [sp, #-16]!
      18: 6dbf27e8     	stp	d8, d9, [sp, #-16]!
      1c: d282ae10     	mov	x16, #5488
      20: cb3063ff     	sub	sp, sp, x16
      24: f9403826     	ldr	x6, [x1, #112]
      28: f9400028     	ldr	x8, [x1]
      2c: f940042f     	ldr	x15, [x1, #8]
      30: f9400820     	ldr	x0, [x1, #16]
      34: f9400c20     	ldr	x0, [x1, #24]
      38: f9401020     	ldr	x0, [x1, #32]
      3c: f9401425     	ldr	x5, [x1, #40]
      40: f9401820     	ldr	x0, [x1, #48]
      44: f9401c20     	ldr	x0, [x1, #56]
      48: f9402020     	ldr	x0, [x1, #64]
      4c: f9402423     	ldr	x3, [x1, #72]
      50: f9402820     	ldr	x0, [x1, #80]
      54: f9402c20     	ldr	x0, [x1, #88]
      58: f9403020     	ldr	x0, [x1, #96]
      5c: f9403420     	ldr	x0, [x1, #104]
      60: f9403c24     	ldr	x4, [x1, #120]
      64: f9404029     	ldr	x9, [x1, #128]
      68: 52800007     	mov	w7, #0
      6c: b50068c9     	cbnz	x9, 0xd84 <_mech_compact_numeric_5+0xd84>
      70: f100001f     	cmp	x0, #0
      74: 54000080     	b.eq	0x84 <_mech_compact_numeric_5+0x84>
      78: f100041f     	cmp	x0, #1
      7c: 5400c241     	b.ne	0x18c4 <_mech_compact_numeric_5+0x18c4>
      80: 14000003     	b	0x8c <_mech_compact_numeric_5+0x8c>
      84: eb06011f     	cmp	x8, x6
      88: 540003c9     	b.ls	0x100 <_mech_compact_numeric_5+0x100>
      8c: f9404023     	ldr	x3, [x1, #128]
      90: f100007f     	cmp	x3, #0
      94: 9a9f17e4     	cset	x4, eq
      98: 0a0400e4     	and	w4, w7, w4
      9c: 53001c84     	uxtb	w4, w4
      a0: b40001a4     	cbz	x4, 0xd4 <_mech_compact_numeric_5+0xd4>
      a4: d2802580     	mov	x0, #300
      a8: d2effe05     	mov	x5, #9218868437227405312
      ac: 4e080ca7     	dup.2d	v7, x5
      b0: 3dc001f0     	ldr	q16, [x15]
      b4: 4e271e10     	and.16b	v16, v16, v7
      b8: 6ee78e10     	cmeq.2d	v16, v16, v7
      bc: 6eb0a606     	umaxp.4s	v6, v16, v16
      c0: 4e083cc8     	mov.d	x8, v6[0]
      c4: b500bf68     	cbnz	x8, 0x18b0 <_mech_compact_numeric_5+0x18b0>
      c8: d1000400     	sub	x0, x0, #1
      cc: 910041ef     	add	x15, x15, #16
      d0: b5ffff00     	cbnz	x0, 0xb0 <_mech_compact_numeric_5+0xb0>
      d4: 52926080     	mov	w0, #37636
      d8: 72a00020     	movk	w0, #1, lsl #16
      dc: d2801d21     	mov	x1, #233
      e0: d282ae10     	mov	x16, #5488
      e4: 8b3063ff     	add	sp, sp, x16
      e8: 6cc127e8     	ldp	d8, d9, [sp], #16
      ec: 6cc12fea     	ldp	d10, d11, [sp], #16
      f0: 6cc137ec     	ldp	d12, d13, [sp], #16
      f4: 6cc13fee     	ldp	d14, d15, [sp], #16
      f8: a8c17bfd     	ldp	x29, x30, [sp], #16
      fc: d65f0fff     	retab
     100: d100050e     	sub	x14, x8, #1
     104: f10079df     	cmp	x14, #30
     108: 5400bd42     	b.hs	0x18b0 <_mech_compact_numeric_5+0x18b0>
     10c: d1000509     	sub	x9, x8, #1
     110: 8b090c8a     	add	x10, x4, x9, lsl #3
     114: fd400144     	ldr	d4, [x10]
     118: fd407943     	ldr	d3, [x10, #240]
     11c: fd40f142     	ldr	d2, [x10, #480]
     120: fd416941     	ldr	d1, [x10, #720]
     124: fd41e140     	ldr	d0, [x10, #960]
     128: fd42595f     	ldr	d31, [x10, #1200]
     12c: fd42d15e     	ldr	d30, [x10, #1440]
     130: fd43495d     	ldr	d29, [x10, #1680]
     134: fd43c15c     	ldr	d28, [x10, #1920]
     138: fd44395b     	ldr	d27, [x10, #2160]
     13c: fd44b15a     	ldr	d26, [x10, #2400]
     140: fd452959     	ldr	d25, [x10, #2640]
     144: fd45a158     	ldr	d24, [x10, #2880]
     148: fd461957     	ldr	d23, [x10, #3120]
     14c: fd469156     	ldr	d22, [x10, #3360]
     150: fd470955     	ldr	d21, [x10, #3600]
     154: fd478154     	ldr	d20, [x10, #3840]
     158: fd47f953     	ldr	d19, [x10, #4080]
     15c: fd487152     	ldr	d18, [x10, #4320]
     160: fd48e951     	ldr	d17, [x10, #4560]
     164: 0f000405     	movi.2s	v5, #0
     168: 1e640884     	fmul	d4, d4, d4
     16c: 1e6428a4     	fadd	d4, d5, d4
     170: 1e630863     	fmul	d3, d3, d3
     174: 1e632883     	fadd	d3, d4, d3
     178: 1e620842     	fmul	d2, d2, d2
     17c: 1e622862     	fadd	d2, d3, d2
     180: 1e610821     	fmul	d1, d1, d1
     184: 1e612841     	fadd	d1, d2, d1
     188: 1e600800     	fmul	d0, d0, d0
     18c: 1e602820     	fadd	d0, d1, d0
     190: 1e7f0bff     	fmul	d31, d31, d31
     194: 1e7f281f     	fadd	d31, d0, d31
     198: 1e7e0bde     	fmul	d30, d30, d30
     19c: 1e7e2bfe     	fadd	d30, d31, d30
     1a0: 1e7d0bbd     	fmul	d29, d29, d29
     1a4: 1e7d2bdd     	fadd	d29, d30, d29
     1a8: 1e7c0b9c     	fmul	d28, d28, d28
     1ac: 1e7c2bbc     	fadd	d28, d29, d28
     1b0: 1e7b0b7b     	fmul	d27, d27, d27
     1b4: 1e7b2b9b     	fadd	d27, d28, d27
     1b8: 1e7a0b5a     	fmul	d26, d26, d26
     1bc: 1e7a2b7a     	fadd	d26, d27, d26
     1c0: 1e790b39     	fmul	d25, d25, d25
     1c4: 1e792b59     	fadd	d25, d26, d25
     1c8: 1e780b18     	fmul	d24, d24, d24
     1cc: 1e782b38     	fadd	d24, d25, d24
     1d0: 1e770af7     	fmul	d23, d23, d23
     1d4: 1e772b17     	fadd	d23, d24, d23
     1d8: 1e760ad6     	fmul	d22, d22, d22
     1dc: 1e762af6     	fadd	d22, d23, d22
     1e0: 1e750ab5     	fmul	d21, d21, d21
     1e4: 1e752ad5     	fadd	d21, d22, d21
     1e8: 1e740a94     	fmul	d20, d20, d20
     1ec: 1e742ab4     	fadd	d20, d21, d20
     1f0: 1e730a73     	fmul	d19, d19, d19
     1f4: 1e732a93     	fadd	d19, d20, d19
     1f8: 1e720a52     	fmul	d18, d18, d18
     1fc: 1e722a72     	fadd	d18, d19, d18
     200: 1e710a31     	fmul	d17, d17, d17
     204: 1e712a51     	fadd	d17, d18, d17
     208: 4e083e20     	mov.d	x0, v17[0]
     20c: 924c2800     	and	x0, x0, #0x7ff0000000000000
     210: d2effe0b     	mov	x11, #9218868437227405312
     214: eb0b001f     	cmp	x0, x11
     218: 5400b4c0     	b.eq	0x18b0 <_mech_compact_numeric_5+0x18b0>
     21c: 8b090c6b     	add	x11, x3, x9, lsl #3
     220: f10079df     	cmp	x14, #30
     224: 5400b462     	b.hs	0x18b0 <_mech_compact_numeric_5+0x18b0>
     228: fd40015e     	ldr	d30, [x10]
     22c: fd40795d     	ldr	d29, [x10, #240]
     230: 1e6043dc     	fmov	d28, d30
     234: 6e1807bc     	mov.d	v28[1], v29[0]
     238: 1e61c23e     	fsqrt	d30, d17
     23c: 4e0807c7     	dup.2d	v7, v30[0]
     240: 6e67ff9d     	fdiv.2d	v29, v28, v7
     244: fd00017d     	str	d29, [x11]
     248: 5e1807bf     	mov	d31, v29[1]
     24c: fd00797f     	str	d31, [x11, #240]
     250: fd40f140     	ldr	d0, [x10, #480]
     254: fd41695f     	ldr	d31, [x10, #720]
     258: 1e604000     	fmov	d0, d0
     25c: 6e1807e0     	mov.d	v0[1], v31[0]
     260: 6e67fc1f     	fdiv.2d	v31, v0, v7
     264: fd00f17f     	str	d31, [x11, #480]
     268: 5e1807e0     	mov	d0, v31[1]
     26c: fd016960     	str	d0, [x11, #720]
     270: fd41e141     	ldr	d1, [x10, #960]
     274: fd425940     	ldr	d0, [x10, #1200]
     278: 1e604021     	fmov	d1, d1
     27c: 6e180401     	mov.d	v1[1], v0[0]
     280: 6e67fc20     	fdiv.2d	v0, v1, v7
     284: fd01e160     	str	d0, [x11, #960]
     288: 5e180401     	mov	d1, v0[1]
     28c: fd025961     	str	d1, [x11, #1200]
     290: fd42d142     	ldr	d2, [x10, #1440]
     294: fd434941     	ldr	d1, [x10, #1680]
     298: 1e604042     	fmov	d2, d2
     29c: 6e180422     	mov.d	v2[1], v1[0]
     2a0: 6e67fc41     	fdiv.2d	v1, v2, v7
     2a4: fd02d161     	str	d1, [x11, #1440]
     2a8: 5e180422     	mov	d2, v1[1]
     2ac: fd034962     	str	d2, [x11, #1680]
     2b0: fd43c143     	ldr	d3, [x10, #1920]
     2b4: fd443942     	ldr	d2, [x10, #2160]
     2b8: 1e604063     	fmov	d3, d3
     2bc: 6e180443     	mov.d	v3[1], v2[0]
     2c0: 6e67fc62     	fdiv.2d	v2, v3, v7
     2c4: fd03c162     	str	d2, [x11, #1920]
     2c8: 5e180443     	mov	d3, v2[1]
     2cc: fd043963     	str	d3, [x11, #2160]
     2d0: fd44b144     	ldr	d4, [x10, #2400]
     2d4: fd452943     	ldr	d3, [x10, #2640]
     2d8: 1e604084     	fmov	d4, d4
     2dc: 6e180464     	mov.d	v4[1], v3[0]
     2e0: 6e67fc83     	fdiv.2d	v3, v4, v7
     2e4: fd04b163     	str	d3, [x11, #2400]
     2e8: 5e180464     	mov	d4, v3[1]
     2ec: fd052964     	str	d4, [x11, #2640]
     2f0: fd45a145     	ldr	d5, [x10, #2880]
     2f4: fd461944     	ldr	d4, [x10, #3120]
     2f8: 1e6040a5     	fmov	d5, d5
     2fc: 6e180485     	mov.d	v5[1], v4[0]
     300: 6e67fca4     	fdiv.2d	v4, v5, v7
     304: fd05a164     	str	d4, [x11, #2880]
     308: 5e180485     	mov	d5, v4[1]
     30c: fd061965     	str	d5, [x11, #3120]
     310: fd469146     	ldr	d6, [x10, #3360]
     314: fd470945     	ldr	d5, [x10, #3600]
     318: 1e6040c6     	fmov	d6, d6
     31c: 6e1804a6     	mov.d	v6[1], v5[0]
     320: 6e67fcc5     	fdiv.2d	v5, v6, v7
     324: fd069165     	str	d5, [x11, #3360]
     328: 5e1804a6     	mov	d6, v5[1]
     32c: fd070966     	str	d6, [x11, #3600]
     330: fd478150     	ldr	d16, [x10, #3840]
     334: fd47f946     	ldr	d6, [x10, #4080]
     338: 1e604210     	fmov	d16, d16
     33c: 6e1804d0     	mov.d	v16[1], v6[0]
     340: 6e67fe06     	fdiv.2d	v6, v16, v7
     344: fd078166     	str	d6, [x11, #3840]
     348: 5e1804d0     	mov	d16, v6[1]
     34c: fd07f970     	str	d16, [x11, #4080]
     350: fd487151     	ldr	d17, [x10, #4320]
     354: fd48e950     	ldr	d16, [x10, #4560]
     358: 1e604231     	fmov	d17, d17
     35c: 6e180611     	mov.d	v17[1], v16[0]
     360: 6e67fe27     	fdiv.2d	v7, v17, v7
     364: fd087167     	str	d7, [x11, #4320]
     368: 5e1804f0     	mov	d16, v7[1]
     36c: fd08e970     	str	d16, [x11, #4560]
     370: 4f00e411     	movi.16b	v17, #0
     374: d2effe00     	mov	x0, #9218868437227405312
     378: 4e080c10     	dup.2d	v16, x0
     37c: 4e301fb2     	and.16b	v18, v29, v16
     380: 6ef08e52     	cmeq.2d	v18, v18, v16
     384: 4eb21e31     	orr.16b	v17, v17, v18
     388: 4e301ff2     	and.16b	v18, v31, v16
     38c: 6ef08e52     	cmeq.2d	v18, v18, v16
     390: 4eb21e31     	orr.16b	v17, v17, v18
     394: 4e301c12     	and.16b	v18, v0, v16
     398: 6ef08e52     	cmeq.2d	v18, v18, v16
     39c: 4eb21e31     	orr.16b	v17, v17, v18
     3a0: 4e301c32     	and.16b	v18, v1, v16
     3a4: 6ef08e52     	cmeq.2d	v18, v18, v16
     3a8: 4eb21e31     	orr.16b	v17, v17, v18
     3ac: 4e301c52     	and.16b	v18, v2, v16
     3b0: 6ef08e52     	cmeq.2d	v18, v18, v16
     3b4: 4eb21e31     	orr.16b	v17, v17, v18
     3b8: 4e301c72     	and.16b	v18, v3, v16
     3bc: 6ef08e52     	cmeq.2d	v18, v18, v16
     3c0: 4eb21e31     	orr.16b	v17, v17, v18
     3c4: 4e301c92     	and.16b	v18, v4, v16
     3c8: 6ef08e52     	cmeq.2d	v18, v18, v16
     3cc: 4eb21e31     	orr.16b	v17, v17, v18
     3d0: 4e301cb2     	and.16b	v18, v5, v16
     3d4: 6ef08e52     	cmeq.2d	v18, v18, v16
     3d8: 4eb21e31     	orr.16b	v17, v17, v18
     3dc: 4e301cd2     	and.16b	v18, v6, v16
     3e0: 6ef08e52     	cmeq.2d	v18, v18, v16
     3e4: 4eb21e31     	orr.16b	v17, v17, v18
     3e8: 4e301cf2     	and.16b	v18, v7, v16
     3ec: 6ef08e50     	cmeq.2d	v16, v18, v16
     3f0: 4eb01e30     	orr.16b	v16, v17, v16
     3f4: 6eb0a610     	umaxp.4s	v16, v16, v16
     3f8: 4e083e00     	mov.d	x0, v16[0]
     3fc: b500a5a0     	cbnz	x0, 0x18b0 <_mech_compact_numeric_5+0x18b0>
     400: 4e083fc0     	mov.d	x0, v30[0]
     404: 924c2800     	and	x0, x0, #0x7ff0000000000000
     408: d2effe0a     	mov	x10, #9218868437227405312
     40c: eb0a001f     	cmp	x0, x10
     410: 5400a500     	b.eq	0x18b0 <_mech_compact_numeric_5+0x18b0>
     414: d2801e00     	mov	x0, #240
     418: d100050a     	sub	x10, x8, #1
     41c: 9b00154a     	madd	x10, x10, x0, x5
     420: fc29795e     	str	d30, [x10, x9, lsl #3]
     424: f100791f     	cmp	x8, #30
     428: 9a9f27e9     	cset	x9, lo
     42c: f100791f     	cmp	x8, #30
     430: 54001302     	b.hs	0x690 <_mech_compact_numeric_5+0x690>
     434: aa0803eb     	mov	x11, x8
     438: f1006d7f     	cmp	x11, #27
     43c: 54002623     	b.lo	0x900 <_mech_compact_numeric_5+0x900>
     440: f100757f     	cmp	x11, #29
     444: 54001383     	b.lo	0x6b4 <_mech_compact_numeric_5+0x6b4>
     448: f100797f     	cmp	x11, #30
     44c: 54001222     	b.hs	0x690 <_mech_compact_numeric_5+0x690>
     450: 8b0b0c8d     	add	x13, x4, x11, lsl #3
     454: 8b0b0dec     	add	x12, x15, x11, lsl #3
     458: fd4001ad     	ldr	d13, [x13]
     45c: fd4079ac     	ldr	d12, [x13, #240]
     460: fd40f1ab     	ldr	d11, [x13, #480]
     464: fd4169aa     	ldr	d10, [x13, #720]
     468: fd41e1a9     	ldr	d9, [x13, #960]
     46c: fd4259a8     	ldr	d8, [x13, #1200]
     470: fd42d1be     	ldr	d30, [x13, #1440]
     474: fd4349bc     	ldr	d28, [x13, #1680]
     478: fd43c1bb     	ldr	d27, [x13, #1920]
     47c: fd4439ba     	ldr	d26, [x13, #2160]
     480: fd44b1b9     	ldr	d25, [x13, #2400]
     484: fd4529b8     	ldr	d24, [x13, #2640]
     488: fd45a1b7     	ldr	d23, [x13, #2880]
     48c: fd4619b6     	ldr	d22, [x13, #3120]
     490: fd4691b5     	ldr	d21, [x13, #3360]
     494: fd4709b4     	ldr	d20, [x13, #3600]
     498: fd4781b3     	ldr	d19, [x13, #3840]
     49c: fd47f9b2     	ldr	d18, [x13, #4080]
     4a0: fd4871b1     	ldr	d17, [x13, #4320]
     4a4: fd48e9b0     	ldr	d16, [x13, #4560]
     4a8: 5fdd91ad     	fmul.d	d13, d13, v29[0]
     4ac: 0f00040e     	movi.2s	v14, #0
     4b0: 1e6d29cd     	fadd	d13, d14, d13
     4b4: 5fdd998c     	fmul.d	d12, d12, v29[1]
     4b8: 1e6c29ac     	fadd	d12, d13, d12
     4bc: 5fdf916b     	fmul.d	d11, d11, v31[0]
     4c0: 1e6b298b     	fadd	d11, d12, d11
     4c4: 5fdf994a     	fmul.d	d10, d10, v31[1]
     4c8: 1e6a296a     	fadd	d10, d11, d10
     4cc: 5fc09129     	fmul.d	d9, d9, v0[0]
     4d0: 1e692949     	fadd	d9, d10, d9
     4d4: 5fc09908     	fmul.d	d8, d8, v0[1]
     4d8: 1e682928     	fadd	d8, d9, d8
     4dc: 5fc193de     	fmul.d	d30, d30, v1[0]
     4e0: 1e7e291e     	fadd	d30, d8, d30
     4e4: 5fc19b9c     	fmul.d	d28, d28, v1[1]
     4e8: 1e7c2bdc     	fadd	d28, d30, d28
     4ec: 5fc2937b     	fmul.d	d27, d27, v2[0]
     4f0: 1e7b2b9b     	fadd	d27, d28, d27
     4f4: 5fc29b5a     	fmul.d	d26, d26, v2[1]
     4f8: 1e7a2b7a     	fadd	d26, d27, d26
     4fc: 5fc39339     	fmul.d	d25, d25, v3[0]
     500: 1e792b59     	fadd	d25, d26, d25
     504: 5fc39b18     	fmul.d	d24, d24, v3[1]
     508: 1e782b38     	fadd	d24, d25, d24
     50c: 5fc492f7     	fmul.d	d23, d23, v4[0]
     510: 1e772b17     	fadd	d23, d24, d23
     514: 5fc49ad6     	fmul.d	d22, d22, v4[1]
     518: 1e762af6     	fadd	d22, d23, d22
     51c: 5fc592b5     	fmul.d	d21, d21, v5[0]
     520: 1e752ad5     	fadd	d21, d22, d21
     524: 5fc59a94     	fmul.d	d20, d20, v5[1]
     528: 1e742ab4     	fadd	d20, d21, d20
     52c: 5fc69273     	fmul.d	d19, d19, v6[0]
     530: 1e732a93     	fadd	d19, d20, d19
     534: 5fc69a52     	fmul.d	d18, d18, v6[1]
     538: 1e722a72     	fadd	d18, d19, d18
     53c: 5fc79231     	fmul.d	d17, d17, v7[0]
     540: 1e712a51     	fadd	d17, d18, d17
     544: 5fc79a10     	fmul.d	d16, d16, v7[1]
     548: 1e702a30     	fadd	d16, d17, d16
     54c: fc2b7950     	str	d16, [x10, x11, lsl #3]
     550: fd4001b1     	ldr	d17, [x13]
     554: 5fdd9212     	fmul.d	d18, d16, v29[0]
     558: 1e723a31     	fsub	d17, d17, d18
     55c: fd000191     	str	d17, [x12]
     560: fd4079b1     	ldr	d17, [x13, #240]
     564: 5fdd9a12     	fmul.d	d18, d16, v29[1]
     568: 1e723a31     	fsub	d17, d17, d18
     56c: fd007991     	str	d17, [x12, #240]
     570: fd40f1b1     	ldr	d17, [x13, #480]
     574: 5fdf9212     	fmul.d	d18, d16, v31[0]
     578: 1e723a31     	fsub	d17, d17, d18
     57c: fd00f191     	str	d17, [x12, #480]
     580: fd4169b1     	ldr	d17, [x13, #720]
     584: 5fdf9a12     	fmul.d	d18, d16, v31[1]
     588: 1e723a31     	fsub	d17, d17, d18
     58c: fd016991     	str	d17, [x12, #720]
     590: fd41e1b1     	ldr	d17, [x13, #960]
     594: 5fc09212     	fmul.d	d18, d16, v0[0]
     598: 1e723a31     	fsub	d17, d17, d18
     59c: fd01e191     	str	d17, [x12, #960]
     5a0: fd4259b1     	ldr	d17, [x13, #1200]
     5a4: 5fc09a12     	fmul.d	d18, d16, v0[1]
     5a8: 1e723a31     	fsub	d17, d17, d18
     5ac: fd025991     	str	d17, [x12, #1200]
     5b0: fd42d1b1     	ldr	d17, [x13, #1440]
     5b4: 5fc19212     	fmul.d	d18, d16, v1[0]
     5b8: 1e723a31     	fsub	d17, d17, d18
     5bc: fd02d191     	str	d17, [x12, #1440]
     5c0: fd4349b1     	ldr	d17, [x13, #1680]
     5c4: 5fc19a12     	fmul.d	d18, d16, v1[1]
     5c8: 1e723a31     	fsub	d17, d17, d18
     5cc: fd034991     	str	d17, [x12, #1680]
     5d0: fd43c1b1     	ldr	d17, [x13, #1920]
     5d4: 5fc29212     	fmul.d	d18, d16, v2[0]
     5d8: 1e723a31     	fsub	d17, d17, d18
     5dc: fd03c191     	str	d17, [x12, #1920]
     5e0: fd4439b1     	ldr	d17, [x13, #2160]
     5e4: 5fc29a12     	fmul.d	d18, d16, v2[1]
     5e8: 1e723a31     	fsub	d17, d17, d18
     5ec: fd043991     	str	d17, [x12, #2160]
     5f0: fd44b1b1     	ldr	d17, [x13, #2400]
     5f4: 5fc39212     	fmul.d	d18, d16, v3[0]
     5f8: 1e723a31     	fsub	d17, d17, d18
     5fc: fd04b191     	str	d17, [x12, #2400]
     600: fd4529b1     	ldr	d17, [x13, #2640]
     604: 5fc39a12     	fmul.d	d18, d16, v3[1]
     608: 1e723a31     	fsub	d17, d17, d18
     60c: fd052991     	str	d17, [x12, #2640]
     610: fd45a1b2     	ldr	d18, [x13, #2880]
     614: 5fc49213     	fmul.d	d19, d16, v4[0]
     618: 1e733a52     	fsub	d18, d18, d19
     61c: fd05a192     	str	d18, [x12, #2880]
     620: fd4619b3     	ldr	d19, [x13, #3120]
     624: 5fc49a14     	fmul.d	d20, d16, v4[1]
     628: 1e743a73     	fsub	d19, d19, d20
     62c: fd061993     	str	d19, [x12, #3120]
     630: fd4691b4     	ldr	d20, [x13, #3360]
     634: 5fc59215     	fmul.d	d21, d16, v5[0]
     638: 1e753a94     	fsub	d20, d20, d21
     63c: fd069194     	str	d20, [x12, #3360]
     640: fd4709b5     	ldr	d21, [x13, #3600]
     644: 5fc59a16     	fmul.d	d22, d16, v5[1]
     648: 1e763ab5     	fsub	d21, d21, d22
     64c: fd070995     	str	d21, [x12, #3600]
     650: fd4781b6     	ldr	d22, [x13, #3840]
     654: 5fc69217     	fmul.d	d23, d16, v6[0]
     658: 1e773ad6     	fsub	d22, d22, d23
     65c: fd078196     	str	d22, [x12, #3840]
     660: fd47f9b7     	ldr	d23, [x13, #4080]
     664: 5fc69a18     	fmul.d	d24, d16, v6[1]
     668: 1e783af7     	fsub	d23, d23, d24
     66c: fd07f997     	str	d23, [x12, #4080]
     670: fd4871b8     	ldr	d24, [x13, #4320]
     674: 5fc79219     	fmul.d	d25, d16, v7[0]
     678: 1e793b18     	fsub	d24, d24, d25
     67c: fd087198     	str	d24, [x12, #4320]
     680: fd48e9b9     	ldr	d25, [x13, #4560]
     684: 5fc79a1a     	fmul.d	d26, d16, v7[1]
     688: 1e7a3b39     	fsub	d25, d25, d26
     68c: fd08e999     	str	d25, [x12, #4560]
     690: d2800020     	mov	x0, #1
     694: 91000504     	add	x4, x8, #1
     698: eb08009f     	cmp	x4, x8
     69c: 540091c3     	b.lo	0x18d4 <_mech_compact_numeric_5+0x18d4>
     6a0: d2800000     	mov	x0, #0
     6a4: 91000508     	add	x8, x8, #1
     6a8: 2a0900e7     	orr	w7, w7, w9
     6ac: aa0f03e4     	mov	x4, x15
     6b0: 17fffe70     	b	0x70 <_mech_compact_numeric_5+0x70>
     6b4: d37df16e     	lsl	x14, x11, #3
     6b8: 8b0b0c8d     	add	x13, x4, x11, lsl #3
     6bc: 8b0b0dec     	add	x12, x15, x11, lsl #3
     6c0: 3dc001ad     	ldr	q13, [x13]
     6c4: 3dc03dac     	ldr	q12, [x13, #240]
     6c8: 3dc079ab     	ldr	q11, [x13, #480]
     6cc: 3dc0b5aa     	ldr	q10, [x13, #720]
     6d0: 3dc0f1a9     	ldr	q9, [x13, #960]
     6d4: 3dc12da8     	ldr	q8, [x13, #1200]
     6d8: 3dc169be     	ldr	q30, [x13, #1440]
     6dc: 3dc1a5bc     	ldr	q28, [x13, #1680]
     6e0: 3dc1e1bb     	ldr	q27, [x13, #1920]
     6e4: 3dc21dba     	ldr	q26, [x13, #2160]
     6e8: 3dc259b9     	ldr	q25, [x13, #2400]
     6ec: 3dc295b8     	ldr	q24, [x13, #2640]
     6f0: 3dc2d1b7     	ldr	q23, [x13, #2880]
     6f4: 3dc30db6     	ldr	q22, [x13, #3120]
     6f8: 3dc349b5     	ldr	q21, [x13, #3360]
     6fc: 3dc385b4     	ldr	q20, [x13, #3600]
     700: 3dc3c1b3     	ldr	q19, [x13, #3840]
     704: 3dc3fdb2     	ldr	q18, [x13, #4080]
     708: 3dc439b1     	ldr	q17, [x13, #4320]
     70c: 3dc475b0     	ldr	q16, [x13, #4560]
     710: 4f00e40e     	movi.16b	v14, #0
     714: 4fdd91ad     	fmul.2d	v13, v13, v29[0]
     718: 4e6dd5cd     	fadd.2d	v13, v14, v13
     71c: 4fdd998c     	fmul.2d	v12, v12, v29[1]
     720: 4e6cd5ac     	fadd.2d	v12, v13, v12
     724: 4fdf916b     	fmul.2d	v11, v11, v31[0]
     728: 4e6bd58b     	fadd.2d	v11, v12, v11
     72c: 4fdf994a     	fmul.2d	v10, v10, v31[1]
     730: 4e6ad56a     	fadd.2d	v10, v11, v10
     734: 4fc09129     	fmul.2d	v9, v9, v0[0]
     738: 4e69d549     	fadd.2d	v9, v10, v9
     73c: 4fc09908     	fmul.2d	v8, v8, v0[1]
     740: 4e68d528     	fadd.2d	v8, v9, v8
     744: 4fc193de     	fmul.2d	v30, v30, v1[0]
     748: 4e7ed51e     	fadd.2d	v30, v8, v30
     74c: 4fc19b9c     	fmul.2d	v28, v28, v1[1]
     750: 4e7cd7dc     	fadd.2d	v28, v30, v28
     754: 4fc2937b     	fmul.2d	v27, v27, v2[0]
     758: 4e7bd79b     	fadd.2d	v27, v28, v27
     75c: 4fc29b5a     	fmul.2d	v26, v26, v2[1]
     760: 4e7ad77a     	fadd.2d	v26, v27, v26
     764: 4fc39339     	fmul.2d	v25, v25, v3[0]
     768: 4e79d759     	fadd.2d	v25, v26, v25
     76c: 4fc39b18     	fmul.2d	v24, v24, v3[1]
     770: 4e78d738     	fadd.2d	v24, v25, v24
     774: 4fc492f7     	fmul.2d	v23, v23, v4[0]
     778: 4e77d717     	fadd.2d	v23, v24, v23
     77c: 4fc49ad6     	fmul.2d	v22, v22, v4[1]
     780: 4e76d6f6     	fadd.2d	v22, v23, v22
     784: 4fc592b5     	fmul.2d	v21, v21, v5[0]
     788: 4e75d6d5     	fadd.2d	v21, v22, v21
     78c: 4fc59a94     	fmul.2d	v20, v20, v5[1]
     790: 4e74d6b4     	fadd.2d	v20, v21, v20
     794: 4fc69273     	fmul.2d	v19, v19, v6[0]
     798: 4e73d693     	fadd.2d	v19, v20, v19
     79c: 4fc69a52     	fmul.2d	v18, v18, v6[1]
     7a0: 4e72d672     	fadd.2d	v18, v19, v18
     7a4: 4fc79231     	fmul.2d	v17, v17, v7[0]
     7a8: 4e71d651     	fadd.2d	v17, v18, v17
     7ac: 4fc79a10     	fmul.2d	v16, v16, v7[1]
     7b0: 4e70d630     	fadd.2d	v16, v17, v16
     7b4: 3cae6950     	str	q16, [x10, x14]
     7b8: 3dc001b1     	ldr	q17, [x13]
     7bc: 4fdd9212     	fmul.2d	v18, v16, v29[0]
     7c0: 4ef2d631     	fsub.2d	v17, v17, v18
     7c4: 3d800191     	str	q17, [x12]
     7c8: 3dc03db1     	ldr	q17, [x13, #240]
     7cc: 4fdd9a12     	fmul.2d	v18, v16, v29[1]
     7d0: 4ef2d631     	fsub.2d	v17, v17, v18
     7d4: 3d803d91     	str	q17, [x12, #240]
     7d8: 3dc079b1     	ldr	q17, [x13, #480]
     7dc: 4fdf9212     	fmul.2d	v18, v16, v31[0]
     7e0: 4ef2d631     	fsub.2d	v17, v17, v18
     7e4: 3d807991     	str	q17, [x12, #480]
     7e8: 3dc0b5b1     	ldr	q17, [x13, #720]
     7ec: 4fdf9a12     	fmul.2d	v18, v16, v31[1]
     7f0: 4ef2d631     	fsub.2d	v17, v17, v18
     7f4: 3d80b591     	str	q17, [x12, #720]
     7f8: 3dc0f1b1     	ldr	q17, [x13, #960]
     7fc: 4fc09212     	fmul.2d	v18, v16, v0[0]
     800: 4ef2d631     	fsub.2d	v17, v17, v18
     804: 3d80f191     	str	q17, [x12, #960]
     808: 3dc12db1     	ldr	q17, [x13, #1200]
     80c: 4fc09a12     	fmul.2d	v18, v16, v0[1]
     810: 4ef2d631     	fsub.2d	v17, v17, v18
     814: 3d812d91     	str	q17, [x12, #1200]
     818: 3dc169b1     	ldr	q17, [x13, #1440]
     81c: 4fc19212     	fmul.2d	v18, v16, v1[0]
     820: 4ef2d631     	fsub.2d	v17, v17, v18
     824: 3d816991     	str	q17, [x12, #1440]
     828: 3dc1a5b1     	ldr	q17, [x13, #1680]
     82c: 4fc19a12     	fmul.2d	v18, v16, v1[1]
     830: 4ef2d631     	fsub.2d	v17, v17, v18
     834: 3d81a591     	str	q17, [x12, #1680]
     838: 3dc1e1b1     	ldr	q17, [x13, #1920]
     83c: 4fc29212     	fmul.2d	v18, v16, v2[0]
     840: 4ef2d631     	fsub.2d	v17, v17, v18
     844: 3d81e191     	str	q17, [x12, #1920]
     848: 3dc21db1     	ldr	q17, [x13, #2160]
     84c: 4fc29a12     	fmul.2d	v18, v16, v2[1]
     850: 4ef2d631     	fsub.2d	v17, v17, v18
     854: 3d821d91     	str	q17, [x12, #2160]
     858: 3dc259b1     	ldr	q17, [x13, #2400]
     85c: 4fc39212     	fmul.2d	v18, v16, v3[0]
     860: 4ef2d631     	fsub.2d	v17, v17, v18
     864: 3d825991     	str	q17, [x12, #2400]
     868: 3dc295b1     	ldr	q17, [x13, #2640]
     86c: 4fc39a12     	fmul.2d	v18, v16, v3[1]
     870: 4ef2d631     	fsub.2d	v17, v17, v18
     874: 3d829591     	str	q17, [x12, #2640]
     878: 3dc2d1b1     	ldr	q17, [x13, #2880]
     87c: 4fc49212     	fmul.2d	v18, v16, v4[0]
     880: 4ef2d631     	fsub.2d	v17, v17, v18
     884: 3d82d191     	str	q17, [x12, #2880]
     888: 3dc30db1     	ldr	q17, [x13, #3120]
     88c: 4fc49a12     	fmul.2d	v18, v16, v4[1]
     890: 4ef2d631     	fsub.2d	v17, v17, v18
     894: 3d830d91     	str	q17, [x12, #3120]
     898: 3dc349b1     	ldr	q17, [x13, #3360]
     89c: 4fc59212     	fmul.2d	v18, v16, v5[0]
     8a0: 4ef2d631     	fsub.2d	v17, v17, v18
     8a4: 3d834991     	str	q17, [x12, #3360]
     8a8: 3dc385b1     	ldr	q17, [x13, #3600]
     8ac: 4fc59a12     	fmul.2d	v18, v16, v5[1]
     8b0: 4ef2d631     	fsub.2d	v17, v17, v18
     8b4: 3d838591     	str	q17, [x12, #3600]
     8b8: 3dc3c1b1     	ldr	q17, [x13, #3840]
     8bc: 4fc69212     	fmul.2d	v18, v16, v6[0]
     8c0: 4ef2d631     	fsub.2d	v17, v17, v18
     8c4: 3d83c191     	str	q17, [x12, #3840]
     8c8: 3dc3fdb1     	ldr	q17, [x13, #4080]
     8cc: 4fc69a12     	fmul.2d	v18, v16, v6[1]
     8d0: 4ef2d631     	fsub.2d	v17, v17, v18
     8d4: 3d83fd91     	str	q17, [x12, #4080]
     8d8: 3dc439b1     	ldr	q17, [x13, #4320]
     8dc: 4fc79212     	fmul.2d	v18, v16, v7[0]
     8e0: 4ef2d631     	fsub.2d	v17, v17, v18
     8e4: 3d843991     	str	q17, [x12, #4320]
     8e8: 3dc475b1     	ldr	q17, [x13, #4560]
     8ec: 4fc79a10     	fmul.2d	v16, v16, v7[1]
     8f0: 4ef0d630     	fsub.2d	v16, v17, v16
     8f4: 3d847590     	str	q16, [x12, #4560]
     8f8: 9100096b     	add	x11, x11, #2
     8fc: 17fffed1     	b	0x440 <_mech_compact_numeric_5+0x440>
     900: d37df16e     	lsl	x14, x11, #3
     904: 8b0b0c8d     	add	x13, x4, x11, lsl #3
     908: 8b0b0dec     	add	x12, x15, x11, lsl #3
     90c: 3dc001b0     	ldr	q16, [x13]
     910: 4f00e411     	movi.16b	v17, #0
     914: 4fdd9210     	fmul.2d	v16, v16, v29[0]
     918: 4e70d630     	fadd.2d	v16, v17, v16
     91c: 3dc005b2     	ldr	q18, [x13, #16]
     920: 4fdd9252     	fmul.2d	v18, v18, v29[0]
     924: 4e72d631     	fadd.2d	v17, v17, v18
     928: 3dc03db2     	ldr	q18, [x13, #240]
     92c: 4fdd9a52     	fmul.2d	v18, v18, v29[1]
     930: 4e72d610     	fadd.2d	v16, v16, v18
     934: 3dc041b2     	ldr	q18, [x13, #256]
     938: 4fdd9a52     	fmul.2d	v18, v18, v29[1]
     93c: 4e72d631     	fadd.2d	v17, v17, v18
     940: 3dc079b2     	ldr	q18, [x13, #480]
     944: 4fdf9252     	fmul.2d	v18, v18, v31[0]
     948: 4e72d610     	fadd.2d	v16, v16, v18
     94c: 3dc07db2     	ldr	q18, [x13, #496]
     950: 4fdf9252     	fmul.2d	v18, v18, v31[0]
     954: 4e72d631     	fadd.2d	v17, v17, v18
     958: 3dc0b5b2     	ldr	q18, [x13, #720]
     95c: 4fdf9a52     	fmul.2d	v18, v18, v31[1]
     960: 4e72d610     	fadd.2d	v16, v16, v18
     964: 3dc0b9b2     	ldr	q18, [x13, #736]
     968: 4fdf9a52     	fmul.2d	v18, v18, v31[1]
     96c: 4e72d631     	fadd.2d	v17, v17, v18
     970: 3dc0f1b2     	ldr	q18, [x13, #960]
     974: 4fc09252     	fmul.2d	v18, v18, v0[0]
     978: 4e72d610     	fadd.2d	v16, v16, v18
     97c: 3dc0f5b2     	ldr	q18, [x13, #976]
     980: 4fc09252     	fmul.2d	v18, v18, v0[0]
     984: 4e72d631     	fadd.2d	v17, v17, v18
     988: 3dc12db2     	ldr	q18, [x13, #1200]
     98c: 4fc09a52     	fmul.2d	v18, v18, v0[1]
     990: 4e72d610     	fadd.2d	v16, v16, v18
     994: 3dc131b2     	ldr	q18, [x13, #1216]
     998: 4fc09a52     	fmul.2d	v18, v18, v0[1]
     99c: 4e72d631     	fadd.2d	v17, v17, v18
     9a0: 3dc169b2     	ldr	q18, [x13, #1440]
     9a4: 4fc19252     	fmul.2d	v18, v18, v1[0]
     9a8: 4e72d610     	fadd.2d	v16, v16, v18
     9ac: 3dc16db2     	ldr	q18, [x13, #1456]
     9b0: 4fc19252     	fmul.2d	v18, v18, v1[0]
     9b4: 4e72d631     	fadd.2d	v17, v17, v18
     9b8: 3dc1a5b2     	ldr	q18, [x13, #1680]
     9bc: 4fc19a52     	fmul.2d	v18, v18, v1[1]
     9c0: 4e72d610     	fadd.2d	v16, v16, v18
     9c4: 3dc1a9b2     	ldr	q18, [x13, #1696]
     9c8: 4fc19a52     	fmul.2d	v18, v18, v1[1]
     9cc: 4e72d631     	fadd.2d	v17, v17, v18
     9d0: 3dc1e1b2     	ldr	q18, [x13, #1920]
     9d4: 4fc29252     	fmul.2d	v18, v18, v2[0]
     9d8: 4e72d610     	fadd.2d	v16, v16, v18
     9dc: 3dc1e5b2     	ldr	q18, [x13, #1936]
     9e0: 4fc29252     	fmul.2d	v18, v18, v2[0]
     9e4: 4e72d631     	fadd.2d	v17, v17, v18
     9e8: 3dc21db2     	ldr	q18, [x13, #2160]
     9ec: 4fc29a52     	fmul.2d	v18, v18, v2[1]
     9f0: 4e72d610     	fadd.2d	v16, v16, v18
     9f4: 3dc221b2     	ldr	q18, [x13, #2176]
     9f8: 4fc29a52     	fmul.2d	v18, v18, v2[1]
     9fc: 4e72d631     	fadd.2d	v17, v17, v18
     a00: 3dc259b2     	ldr	q18, [x13, #2400]
     a04: 4fc39252     	fmul.2d	v18, v18, v3[0]
     a08: 4e72d610     	fadd.2d	v16, v16, v18
     a0c: 3dc25db2     	ldr	q18, [x13, #2416]
     a10: 4fc39252     	fmul.2d	v18, v18, v3[0]
     a14: 4e72d631     	fadd.2d	v17, v17, v18
     a18: 3dc295b2     	ldr	q18, [x13, #2640]
     a1c: 4fc39a52     	fmul.2d	v18, v18, v3[1]
     a20: 4e72d610     	fadd.2d	v16, v16, v18
     a24: 3dc299b2     	ldr	q18, [x13, #2656]
     a28: 4fc39a52     	fmul.2d	v18, v18, v3[1]
     a2c: 4e72d631     	fadd.2d	v17, v17, v18
     a30: 3dc2d1b2     	ldr	q18, [x13, #2880]
     a34: 4fc49252     	fmul.2d	v18, v18, v4[0]
     a38: 4e72d610     	fadd.2d	v16, v16, v18
     a3c: 3dc2d5b2     	ldr	q18, [x13, #2896]
     a40: 4fc49252     	fmul.2d	v18, v18, v4[0]
     a44: 4e72d631     	fadd.2d	v17, v17, v18
     a48: 3dc30db2     	ldr	q18, [x13, #3120]
     a4c: 4fc49a52     	fmul.2d	v18, v18, v4[1]
     a50: 4e72d610     	fadd.2d	v16, v16, v18
     a54: 3dc311b2     	ldr	q18, [x13, #3136]
     a58: 4fc49a52     	fmul.2d	v18, v18, v4[1]
     a5c: 4e72d631     	fadd.2d	v17, v17, v18
     a60: 3dc349b2     	ldr	q18, [x13, #3360]
     a64: 4fc59252     	fmul.2d	v18, v18, v5[0]
     a68: 4e72d610     	fadd.2d	v16, v16, v18
     a6c: 3dc34db2     	ldr	q18, [x13, #3376]
     a70: 4fc59252     	fmul.2d	v18, v18, v5[0]
     a74: 4e72d631     	fadd.2d	v17, v17, v18
     a78: 3dc385b2     	ldr	q18, [x13, #3600]
     a7c: 4fc59a52     	fmul.2d	v18, v18, v5[1]
     a80: 4e72d610     	fadd.2d	v16, v16, v18
     a84: 3dc389b2     	ldr	q18, [x13, #3616]
     a88: 4fc59a52     	fmul.2d	v18, v18, v5[1]
     a8c: 4e72d631     	fadd.2d	v17, v17, v18
     a90: 3dc3c1b2     	ldr	q18, [x13, #3840]
     a94: 4fc69252     	fmul.2d	v18, v18, v6[0]
     a98: 4e72d610     	fadd.2d	v16, v16, v18
     a9c: 3dc3c5b2     	ldr	q18, [x13, #3856]
     aa0: 4fc69252     	fmul.2d	v18, v18, v6[0]
     aa4: 4e72d631     	fadd.2d	v17, v17, v18
     aa8: 3dc3fdb2     	ldr	q18, [x13, #4080]
     aac: 4fc69a52     	fmul.2d	v18, v18, v6[1]
     ab0: 4e72d610     	fadd.2d	v16, v16, v18
     ab4: 3dc401b2     	ldr	q18, [x13, #4096]
     ab8: 4fc69a52     	fmul.2d	v18, v18, v6[1]
     abc: 4e72d631     	fadd.2d	v17, v17, v18
     ac0: 3dc439b2     	ldr	q18, [x13, #4320]
     ac4: 4fc79252     	fmul.2d	v18, v18, v7[0]
     ac8: 4e72d610     	fadd.2d	v16, v16, v18
     acc: 3dc43db2     	ldr	q18, [x13, #4336]
     ad0: 4fc79252     	fmul.2d	v18, v18, v7[0]
     ad4: 4e72d632     	fadd.2d	v18, v17, v18
     ad8: 3dc475b1     	ldr	q17, [x13, #4560]
     adc: 4fc79a31     	fmul.2d	v17, v17, v7[1]
     ae0: 4e71d611     	fadd.2d	v17, v16, v17
     ae4: 3dc479b0     	ldr	q16, [x13, #4576]
     ae8: 4fc79a10     	fmul.2d	v16, v16, v7[1]
     aec: 4e70d650     	fadd.2d	v16, v18, v16
     af0: 3cae6951     	str	q17, [x10, x14]
     af4: 91004140     	add	x0, x10, #16
     af8: 3cae6810     	str	q16, [x0, x14]
     afc: 3dc001b2     	ldr	q18, [x13]
     b00: 4fdd9233     	fmul.2d	v19, v17, v29[0]
     b04: 4ef3d652     	fsub.2d	v18, v18, v19
     b08: 3d800192     	str	q18, [x12]
     b0c: 3dc005b2     	ldr	q18, [x13, #16]
     b10: 4fdd9213     	fmul.2d	v19, v16, v29[0]
     b14: 4ef3d652     	fsub.2d	v18, v18, v19
     b18: 3d800592     	str	q18, [x12, #16]
     b1c: 3dc03db2     	ldr	q18, [x13, #240]
     b20: 4fdd9a33     	fmul.2d	v19, v17, v29[1]
     b24: 4ef3d652     	fsub.2d	v18, v18, v19
     b28: 3d803d92     	str	q18, [x12, #240]
     b2c: 3dc041b2     	ldr	q18, [x13, #256]
     b30: 4fdd9a13     	fmul.2d	v19, v16, v29[1]
     b34: 4ef3d652     	fsub.2d	v18, v18, v19
     b38: 3d804192     	str	q18, [x12, #256]
     b3c: 3dc079b2     	ldr	q18, [x13, #480]
     b40: 4fdf9233     	fmul.2d	v19, v17, v31[0]
     b44: 4ef3d652     	fsub.2d	v18, v18, v19
     b48: 3d807992     	str	q18, [x12, #480]
     b4c: 3dc07db2     	ldr	q18, [x13, #496]
     b50: 4fdf9213     	fmul.2d	v19, v16, v31[0]
     b54: 4ef3d652     	fsub.2d	v18, v18, v19
     b58: 3d807d92     	str	q18, [x12, #496]
     b5c: 3dc0b5b2     	ldr	q18, [x13, #720]
     b60: 4fdf9a33     	fmul.2d	v19, v17, v31[1]
     b64: 4ef3d652     	fsub.2d	v18, v18, v19
     b68: 3d80b592     	str	q18, [x12, #720]
     b6c: 3dc0b9b2     	ldr	q18, [x13, #736]
     b70: 4fdf9a13     	fmul.2d	v19, v16, v31[1]
     b74: 4ef3d652     	fsub.2d	v18, v18, v19
     b78: 3d80b992     	str	q18, [x12, #736]
     b7c: 3dc0f1b2     	ldr	q18, [x13, #960]
     b80: 4fc09233     	fmul.2d	v19, v17, v0[0]
     b84: 4ef3d652     	fsub.2d	v18, v18, v19
     b88: 3d80f192     	str	q18, [x12, #960]
     b8c: 3dc0f5b2     	ldr	q18, [x13, #976]
     b90: 4fc09213     	fmul.2d	v19, v16, v0[0]
     b94: 4ef3d652     	fsub.2d	v18, v18, v19
     b98: 3d80f592     	str	q18, [x12, #976]
     b9c: 3dc12db2     	ldr	q18, [x13, #1200]
     ba0: 4fc09a33     	fmul.2d	v19, v17, v0[1]
     ba4: 4ef3d652     	fsub.2d	v18, v18, v19
     ba8: 3d812d92     	str	q18, [x12, #1200]
     bac: 3dc131b2     	ldr	q18, [x13, #1216]
     bb0: 4fc09a13     	fmul.2d	v19, v16, v0[1]
     bb4: 4ef3d652     	fsub.2d	v18, v18, v19
     bb8: 3d813192     	str	q18, [x12, #1216]
     bbc: 3dc169b2     	ldr	q18, [x13, #1440]
     bc0: 4fc19233     	fmul.2d	v19, v17, v1[0]
     bc4: 4ef3d652     	fsub.2d	v18, v18, v19
     bc8: 3d816992     	str	q18, [x12, #1440]
     bcc: 3dc16db2     	ldr	q18, [x13, #1456]
     bd0: 4fc19213     	fmul.2d	v19, v16, v1[0]
     bd4: 4ef3d652     	fsub.2d	v18, v18, v19
     bd8: 3d816d92     	str	q18, [x12, #1456]
     bdc: 3dc1a5b2     	ldr	q18, [x13, #1680]
     be0: 4fc19a33     	fmul.2d	v19, v17, v1[1]
     be4: 4ef3d652     	fsub.2d	v18, v18, v19
     be8: 3d81a592     	str	q18, [x12, #1680]
     bec: 3dc1a9b2     	ldr	q18, [x13, #1696]
     bf0: 4fc19a13     	fmul.2d	v19, v16, v1[1]
     bf4: 4ef3d652     	fsub.2d	v18, v18, v19
     bf8: 3d81a992     	str	q18, [x12, #1696]
     bfc: 3dc1e1b2     	ldr	q18, [x13, #1920]
     c00: 4fc29233     	fmul.2d	v19, v17, v2[0]
     c04: 4ef3d652     	fsub.2d	v18, v18, v19
     c08: 3d81e192     	str	q18, [x12, #1920]
     c0c: 3dc1e5b2     	ldr	q18, [x13, #1936]
     c10: 4fc29213     	fmul.2d	v19, v16, v2[0]
     c14: 4ef3d652     	fsub.2d	v18, v18, v19
     c18: 3d81e592     	str	q18, [x12, #1936]
     c1c: 3dc21db2     	ldr	q18, [x13, #2160]
     c20: 4fc29a33     	fmul.2d	v19, v17, v2[1]
     c24: 4ef3d652     	fsub.2d	v18, v18, v19
     c28: 3d821d92     	str	q18, [x12, #2160]
     c2c: 3dc221b2     	ldr	q18, [x13, #2176]
     c30: 4fc29a13     	fmul.2d	v19, v16, v2[1]
     c34: 4ef3d652     	fsub.2d	v18, v18, v19
     c38: 3d822192     	str	q18, [x12, #2176]
     c3c: 3dc259b3     	ldr	q19, [x13, #2400]
     c40: 4fc39234     	fmul.2d	v20, v17, v3[0]
     c44: 4ef4d673     	fsub.2d	v19, v19, v20
     c48: 3d825993     	str	q19, [x12, #2400]
     c4c: 3dc25db4     	ldr	q20, [x13, #2416]
     c50: 4fc39215     	fmul.2d	v21, v16, v3[0]
     c54: 4ef5d694     	fsub.2d	v20, v20, v21
     c58: 3d825d94     	str	q20, [x12, #2416]
     c5c: 3dc295b5     	ldr	q21, [x13, #2640]
     c60: 4fc39a36     	fmul.2d	v22, v17, v3[1]
     c64: 4ef6d6b5     	fsub.2d	v21, v21, v22
     c68: 3d829595     	str	q21, [x12, #2640]
     c6c: 3dc299b6     	ldr	q22, [x13, #2656]
     c70: 4fc39a17     	fmul.2d	v23, v16, v3[1]
     c74: 4ef7d6d6     	fsub.2d	v22, v22, v23
     c78: 3d829996     	str	q22, [x12, #2656]
     c7c: 3dc2d1b7     	ldr	q23, [x13, #2880]
     c80: 4fc49238     	fmul.2d	v24, v17, v4[0]
     c84: 4ef8d6f7     	fsub.2d	v23, v23, v24
     c88: 3d82d197     	str	q23, [x12, #2880]
     c8c: 3dc2d5b8     	ldr	q24, [x13, #2896]
     c90: 4fc49219     	fmul.2d	v25, v16, v4[0]
     c94: 4ef9d718     	fsub.2d	v24, v24, v25
     c98: 3d82d598     	str	q24, [x12, #2896]
     c9c: 3dc30db9     	ldr	q25, [x13, #3120]
     ca0: 4fc49a3a     	fmul.2d	v26, v17, v4[1]
     ca4: 4efad739     	fsub.2d	v25, v25, v26
     ca8: 3d830d99     	str	q25, [x12, #3120]
     cac: 3dc311ba     	ldr	q26, [x13, #3136]
     cb0: 4fc49a1b     	fmul.2d	v27, v16, v4[1]
     cb4: 4efbd75a     	fsub.2d	v26, v26, v27
     cb8: 3d83119a     	str	q26, [x12, #3136]
     cbc: 3dc349bb     	ldr	q27, [x13, #3360]
     cc0: 4fc5923c     	fmul.2d	v28, v17, v5[0]
     cc4: 4efcd77b     	fsub.2d	v27, v27, v28
     cc8: 3d83499b     	str	q27, [x12, #3360]
     ccc: 3dc34dbc     	ldr	q28, [x13, #3376]
     cd0: 4fc5921e     	fmul.2d	v30, v16, v5[0]
     cd4: 4efed79c     	fsub.2d	v28, v28, v30
     cd8: 3d834d9c     	str	q28, [x12, #3376]
     cdc: 3dc385be     	ldr	q30, [x13, #3600]
     ce0: 4fc59a32     	fmul.2d	v18, v17, v5[1]
     ce4: 4ef2d7de     	fsub.2d	v30, v30, v18
     ce8: 3d83859e     	str	q30, [x12, #3600]
     cec: 3dc389be     	ldr	q30, [x13, #3616]
     cf0: 4fc59a12     	fmul.2d	v18, v16, v5[1]
     cf4: 4ef2d7de     	fsub.2d	v30, v30, v18
     cf8: 3d83899e     	str	q30, [x12, #3616]
     cfc: 3dc3c1b2     	ldr	q18, [x13, #3840]
     d00: 4fc69233     	fmul.2d	v19, v17, v6[0]
     d04: 4ef3d652     	fsub.2d	v18, v18, v19
     d08: 3d83c192     	str	q18, [x12, #3840]
     d0c: 3dc3c5b2     	ldr	q18, [x13, #3856]
     d10: 4fc69213     	fmul.2d	v19, v16, v6[0]
     d14: 4ef3d652     	fsub.2d	v18, v18, v19
     d18: 3d83c592     	str	q18, [x12, #3856]
     d1c: 3dc3fdb2     	ldr	q18, [x13, #4080]
     d20: 4fc69a33     	fmul.2d	v19, v17, v6[1]
     d24: 4ef3d652     	fsub.2d	v18, v18, v19
     d28: 3d83fd92     	str	q18, [x12, #4080]
     d2c: 3dc401b2     	ldr	q18, [x13, #4096]
     d30: 4fc69a13     	fmul.2d	v19, v16, v6[1]
     d34: 4ef3d652     	fsub.2d	v18, v18, v19
     d38: 3d840192     	str	q18, [x12, #4096]
     d3c: 3dc439b2     	ldr	q18, [x13, #4320]
     d40: 4fc79233     	fmul.2d	v19, v17, v7[0]
     d44: 4ef3d652     	fsub.2d	v18, v18, v19
     d48: 3d843992     	str	q18, [x12, #4320]
     d4c: 3dc43db2     	ldr	q18, [x13, #4336]
     d50: 4fc79213     	fmul.2d	v19, v16, v7[0]
     d54: 4ef3d652     	fsub.2d	v18, v18, v19
     d58: 3d843d92     	str	q18, [x12, #4336]
     d5c: 3dc475b2     	ldr	q18, [x13, #4560]
     d60: 4fc79a31     	fmul.2d	v17, v17, v7[1]
     d64: 4ef1d651     	fsub.2d	v17, v18, v17
     d68: 3d847591     	str	q17, [x12, #4560]
     d6c: 3dc479b1     	ldr	q17, [x13, #4576]
     d70: 4fc79a10     	fmul.2d	v16, v16, v7[1]
     d74: 4ef0d630     	fsub.2d	v16, v17, v16
     d78: 3d847990     	str	q16, [x12, #4576]
     d7c: 9100116b     	add	x11, x11, #4
     d80: 17fffdae     	b	0x438 <_mech_compact_numeric_5+0x438>
     d84: d2800001     	mov	x1, #0
     d88: 9107c3e6     	add	x6, sp, #496
     d8c: 0f000400     	movi.2s	v0, #0
     d90: 3d855be0     	str	q0, [sp, #5472]
     d94: 8b010087     	add	x7, x4, x1
     d98: 3dc000f8     	ldr	q24, [x7]
     d9c: 3dc03ce6     	ldr	q6, [x7, #240]
     da0: 3dc078e4     	ldr	q4, [x7, #480]
     da4: 3dc0b4e2     	ldr	q2, [x7, #720]
     da8: 3dc0f0e1     	ldr	q1, [x7, #960]
     dac: 3dc12ce3     	ldr	q3, [x7, #1200]
     db0: 3dc168e5     	ldr	q5, [x7, #1440]
     db4: 3dc1a4e7     	ldr	q7, [x7, #1680]
     db8: 3dc1e0f6     	ldr	q22, [x7, #1920]
     dbc: 3dc21cf4     	ldr	q20, [x7, #2160]
     dc0: 3dc258f2     	ldr	q18, [x7, #2400]
     dc4: 3dc294f0     	ldr	q16, [x7, #2640]
     dc8: 3dc2d0f1     	ldr	q17, [x7, #2880]
     dcc: 3dc30cf3     	ldr	q19, [x7, #3120]
     dd0: 3dc348f5     	ldr	q21, [x7, #3360]
     dd4: 3dc384f7     	ldr	q23, [x7, #3600]
     dd8: 3dc3c0f9     	ldr	q25, [x7, #3840]
     ddc: 3dc3fcfb     	ldr	q27, [x7, #4080]
     de0: 3dc438fd     	ldr	q29, [x7, #4320]
     de4: 3dc474ff     	ldr	q31, [x7, #4560]
     de8: 8b0100a8     	add	x8, x5, x1
     dec: 4f00e400     	movi.16b	v0, #0
     df0: 3d854fe0     	str	q0, [sp, #5424]
     df4: d2800280     	mov	x0, #20
     df8: 9b007c27     	mul	x7, x1, x0
     dfc: 9b001829     	madd	x9, x1, x0, x6
     e00: b4000c41     	cbz	x1, 0xf88 <_mech_compact_numeric_5+0xf88>
     e04: aa0603ea     	mov	x10, x6
     e08: 3dc0014e     	ldr	q14, [x10]
     e0c: 3dc0054d     	ldr	q13, [x10, #16]
     e10: 3dc0094c     	ldr	q12, [x10, #32]
     e14: 3dc00d4b     	ldr	q11, [x10, #48]
     e18: 3dc0114a     	ldr	q10, [x10, #64]
     e1c: 3dc01549     	ldr	q9, [x10, #80]
     e20: 3dc01948     	ldr	q8, [x10, #96]
     e24: 3dc01d5e     	ldr	q30, [x10, #112]
     e28: 3dc0215c     	ldr	q28, [x10, #128]
     e2c: 3dc0255a     	ldr	q26, [x10, #144]
     e30: 4fce930f     	fmul.2d	v15, v24, v14[0]
     e34: 3dc54fe0     	ldr	q0, [sp, #5424]
     e38: 4e6fd40f     	fadd.2d	v15, v0, v15
     e3c: 4fce98c0     	fmul.2d	v0, v6, v14[1]
     e40: 4e60d5ef     	fadd.2d	v15, v15, v0
     e44: 4fcd9080     	fmul.2d	v0, v4, v13[0]
     e48: 4e60d5ef     	fadd.2d	v15, v15, v0
     e4c: 4fcd9840     	fmul.2d	v0, v2, v13[1]
     e50: 4e60d5ef     	fadd.2d	v15, v15, v0
     e54: 4fcc9020     	fmul.2d	v0, v1, v12[0]
     e58: 4e60d5ef     	fadd.2d	v15, v15, v0
     e5c: 4fcc9860     	fmul.2d	v0, v3, v12[1]
     e60: 4e60d5ef     	fadd.2d	v15, v15, v0
     e64: 4fcb90a0     	fmul.2d	v0, v5, v11[0]
     e68: 4e60d5ef     	fadd.2d	v15, v15, v0
     e6c: 4fcb98e0     	fmul.2d	v0, v7, v11[1]
     e70: 4e60d5ef     	fadd.2d	v15, v15, v0
     e74: 4fca92c0     	fmul.2d	v0, v22, v10[0]
     e78: 4e60d5ef     	fadd.2d	v15, v15, v0
     e7c: 4fca9a80     	fmul.2d	v0, v20, v10[1]
     e80: 4e60d5ef     	fadd.2d	v15, v15, v0
     e84: 4fc99240     	fmul.2d	v0, v18, v9[0]
     e88: 4e60d5ef     	fadd.2d	v15, v15, v0
     e8c: 4fc99a00     	fmul.2d	v0, v16, v9[1]
     e90: 4e60d5ef     	fadd.2d	v15, v15, v0
     e94: 4fc89220     	fmul.2d	v0, v17, v8[0]
     e98: 4e60d5ef     	fadd.2d	v15, v15, v0
     e9c: 4fc89a60     	fmul.2d	v0, v19, v8[1]
     ea0: 4e60d5ef     	fadd.2d	v15, v15, v0
     ea4: 4fde92a0     	fmul.2d	v0, v21, v30[0]
     ea8: 4e60d5ef     	fadd.2d	v15, v15, v0
     eac: 4fde9ae0     	fmul.2d	v0, v23, v30[1]
     eb0: 4e60d5ef     	fadd.2d	v15, v15, v0
     eb4: 4fdc9320     	fmul.2d	v0, v25, v28[0]
     eb8: 4e60d5ef     	fadd.2d	v15, v15, v0
     ebc: 4fdc9b60     	fmul.2d	v0, v27, v28[1]
     ec0: 4e60d5ef     	fadd.2d	v15, v15, v0
     ec4: 4fda93a0     	fmul.2d	v0, v29, v26[0]
     ec8: 4e60d5ef     	fadd.2d	v15, v15, v0
     ecc: 4fda9be0     	fmul.2d	v0, v31, v26[1]
     ed0: 4e60d5ef     	fadd.2d	v15, v15, v0
     ed4: 3d80010f     	str	q15, [x8]
     ed8: 9102814a     	add	x10, x10, #160
     edc: 9103c108     	add	x8, x8, #240
     ee0: 4fce91e0     	fmul.2d	v0, v15, v14[0]
     ee4: 4ee0d718     	fsub.2d	v24, v24, v0
     ee8: 4fce99e0     	fmul.2d	v0, v15, v14[1]
     eec: 4ee0d4c6     	fsub.2d	v6, v6, v0
     ef0: 4fcd91e0     	fmul.2d	v0, v15, v13[0]
     ef4: 4ee0d484     	fsub.2d	v4, v4, v0
     ef8: 4fcd99e0     	fmul.2d	v0, v15, v13[1]
     efc: 4ee0d442     	fsub.2d	v2, v2, v0
     f00: 4fcc91e0     	fmul.2d	v0, v15, v12[0]
     f04: 4ee0d421     	fsub.2d	v1, v1, v0
     f08: 4fcc99e0     	fmul.2d	v0, v15, v12[1]
     f0c: 4ee0d463     	fsub.2d	v3, v3, v0
     f10: 4fcb91e0     	fmul.2d	v0, v15, v11[0]
     f14: 4ee0d4a5     	fsub.2d	v5, v5, v0
     f18: 4fcb99e0     	fmul.2d	v0, v15, v11[1]
     f1c: 4ee0d4e7     	fsub.2d	v7, v7, v0
     f20: 4fca91e0     	fmul.2d	v0, v15, v10[0]
     f24: 4ee0d6d6     	fsub.2d	v22, v22, v0
     f28: 4fca99e0     	fmul.2d	v0, v15, v10[1]
     f2c: 4ee0d694     	fsub.2d	v20, v20, v0
     f30: 4fc991e0     	fmul.2d	v0, v15, v9[0]
     f34: 4ee0d652     	fsub.2d	v18, v18, v0
     f38: 4fc999e0     	fmul.2d	v0, v15, v9[1]
     f3c: 4ee0d610     	fsub.2d	v16, v16, v0
     f40: 4fc891e0     	fmul.2d	v0, v15, v8[0]
     f44: 4ee0d631     	fsub.2d	v17, v17, v0
     f48: 4fc899e0     	fmul.2d	v0, v15, v8[1]
     f4c: 4ee0d673     	fsub.2d	v19, v19, v0
     f50: 4fde91e0     	fmul.2d	v0, v15, v30[0]
     f54: 4ee0d6b5     	fsub.2d	v21, v21, v0
     f58: 4fde99e0     	fmul.2d	v0, v15, v30[1]
     f5c: 4ee0d6f7     	fsub.2d	v23, v23, v0
     f60: 4fdc91e0     	fmul.2d	v0, v15, v28[0]
     f64: 4ee0d739     	fsub.2d	v25, v25, v0
     f68: 4fdc99e0     	fmul.2d	v0, v15, v28[1]
     f6c: 4ee0d77b     	fsub.2d	v27, v27, v0
     f70: 4fda91e0     	fmul.2d	v0, v15, v26[0]
     f74: 4ee0d7bd     	fsub.2d	v29, v29, v0
     f78: 4fda99e0     	fmul.2d	v0, v15, v26[1]
     f7c: 4ee0d7ff     	fsub.2d	v31, v31, v0
     f80: eb09015f     	cmp	x10, x9
     f84: 54fff421     	b.ne	0xe08 <_mech_compact_numeric_5+0xe08>
     f88: 5fd89300     	fmul.d	d0, d24, v24[0]
     f8c: 3dc55bfa     	ldr	q26, [sp, #5472]
     f90: 1e602b40     	fadd	d0, d26, d0
     f94: 5fc690da     	fmul.d	d26, d6, v6[0]
     f98: 1e7a2800     	fadd	d0, d0, d26
     f9c: 5fc4909a     	fmul.d	d26, d4, v4[0]
     fa0: 1e7a2800     	fadd	d0, d0, d26
     fa4: 5fc2905a     	fmul.d	d26, d2, v2[0]
     fa8: 1e7a2800     	fadd	d0, d0, d26
     fac: 5fc1903a     	fmul.d	d26, d1, v1[0]
     fb0: 1e7a2800     	fadd	d0, d0, d26
     fb4: 5fc3907a     	fmul.d	d26, d3, v3[0]
     fb8: 1e7a2800     	fadd	d0, d0, d26
     fbc: 5fc590ba     	fmul.d	d26, d5, v5[0]
     fc0: 1e7a2800     	fadd	d0, d0, d26
     fc4: 5fc790fa     	fmul.d	d26, d7, v7[0]
     fc8: 1e7a2800     	fadd	d0, d0, d26
     fcc: 5fd692da     	fmul.d	d26, d22, v22[0]
     fd0: 1e7a2800     	fadd	d0, d0, d26
     fd4: 5fd4929a     	fmul.d	d26, d20, v20[0]
     fd8: 1e7a2800     	fadd	d0, d0, d26
     fdc: 5fd2925a     	fmul.d	d26, d18, v18[0]
     fe0: 1e7a2800     	fadd	d0, d0, d26
     fe4: 5fd0921a     	fmul.d	d26, d16, v16[0]
     fe8: 1e7a2800     	fadd	d0, d0, d26
     fec: 5fd1923a     	fmul.d	d26, d17, v17[0]
     ff0: 1e7a2800     	fadd	d0, d0, d26
     ff4: 5fd3927a     	fmul.d	d26, d19, v19[0]
     ff8: 1e7a2800     	fadd	d0, d0, d26
     ffc: 5fd592ba     	fmul.d	d26, d21, v21[0]
    1000: 1e7a2800     	fadd	d0, d0, d26
    1004: 5fd792fa     	fmul.d	d26, d23, v23[0]
    1008: 1e7a2800     	fadd	d0, d0, d26
    100c: 5fd9933a     	fmul.d	d26, d25, v25[0]
    1010: 1e7a2800     	fadd	d0, d0, d26
    1014: 5fdb937a     	fmul.d	d26, d27, v27[0]
    1018: 1e7a2800     	fadd	d0, d0, d26
    101c: 5fdd93ba     	fmul.d	d26, d29, v29[0]
    1020: 1e7a2800     	fadd	d0, d0, d26
    1024: 5fdf93fa     	fmul.d	d26, d31, v31[0]
    1028: 1e7a2800     	fadd	d0, d0, d26
    102c: 4e083c00     	mov.d	x0, v0[0]
    1030: 924c2800     	and	x0, x0, #0x7ff0000000000000
    1034: d2effe08     	mov	x8, #9218868437227405312
    1038: eb08001f     	cmp	x0, x8
    103c: 540043a0     	b.eq	0x18b0 <_mech_compact_numeric_5+0x18b0>
    1040: 3dc55bfa     	ldr	q26, [sp, #5472]
    1044: 1e7a2000     	fcmp	d0, d26
    1048: 5400434d     	b.le	0x18b0 <_mech_compact_numeric_5+0x18b0>
    104c: 1e61c01c     	fsqrt	d28, d0
    1050: d28003e0     	mov	x0, #31
    1054: 9b007c28     	mul	x8, x1, x0
    1058: fc2868bc     	str	d28, [x5, x8]
    105c: fc2169f8     	str	d24, [x15, x1]
    1060: 1e7c1b1e     	fdiv	d30, d24, d28
    1064: fc21687e     	str	d30, [x3, x1]
    1068: fc2768de     	str	d30, [x6, x7]
    106c: 3d854ffe     	str	q30, [sp, #5424]
    1070: 9103c1e0     	add	x0, x15, #240
    1074: fc216806     	str	d6, [x0, x1]
    1078: 1e7c18c8     	fdiv	d8, d6, d28
    107c: 9103c060     	add	x0, x3, #240
    1080: fc216808     	str	d8, [x0, x1]
    1084: 910020c0     	add	x0, x6, #8
    1088: fc276808     	str	d8, [x0, x7]
    108c: 3d854be8     	str	q8, [sp, #5408]
    1090: 910781e0     	add	x0, x15, #480
    1094: fc216804     	str	d4, [x0, x1]
    1098: 1e7c1889     	fdiv	d9, d4, d28
    109c: 91078060     	add	x0, x3, #480
    10a0: fc216809     	str	d9, [x0, x1]
    10a4: 910040c9     	add	x9, x6, #16
    10a8: fc276929     	str	d9, [x9, x7]
    10ac: 3d8547e9     	str	q9, [sp, #5392]
    10b0: 910b41e9     	add	x9, x15, #720
    10b4: fc216922     	str	d2, [x9, x1]
    10b8: 1e7c184a     	fdiv	d10, d2, d28
    10bc: 910b4069     	add	x9, x3, #720
    10c0: fc21692a     	str	d10, [x9, x1]
    10c4: 910060c9     	add	x9, x6, #24
    10c8: fc27692a     	str	d10, [x9, x7]
    10cc: 3d8543ea     	str	q10, [sp, #5376]
    10d0: 910f01e9     	add	x9, x15, #960
    10d4: fc216921     	str	d1, [x9, x1]
    10d8: 1e7c182b     	fdiv	d11, d1, d28
    10dc: 910f0069     	add	x9, x3, #960
    10e0: fc21692b     	str	d11, [x9, x1]
    10e4: 910080c9     	add	x9, x6, #32
    10e8: fc27692b     	str	d11, [x9, x7]
    10ec: 3d853feb     	str	q11, [sp, #5360]
    10f0: 9112c1e9     	add	x9, x15, #1200
    10f4: fc216923     	str	d3, [x9, x1]
    10f8: 1e7c186c     	fdiv	d12, d3, d28
    10fc: 9112c069     	add	x9, x3, #1200
    1100: fc21692c     	str	d12, [x9, x1]
    1104: 9100a0ca     	add	x10, x6, #40
    1108: fc27694c     	str	d12, [x10, x7]
    110c: 3d853bec     	str	q12, [sp, #5344]
    1110: 911681eb     	add	x11, x15, #1440
    1114: fc216965     	str	d5, [x11, x1]
    1118: 1e7c18af     	fdiv	d15, d5, d28
    111c: 9116806c     	add	x12, x3, #1440
    1120: fc21698f     	str	d15, [x12, x1]
    1124: 9100c0cd     	add	x13, x6, #48
    1128: fc2769af     	str	d15, [x13, x7]
    112c: 3d8537ef     	str	q15, [sp, #5328]
    1130: 911a41ee     	add	x14, x15, #1680
    1134: fc2169c7     	str	d7, [x14, x1]
    1138: 1e7c18ed     	fdiv	d13, d7, d28
    113c: 911a4060     	add	x0, x3, #1680
    1140: fc21680d     	str	d13, [x0, x1]
    1144: 9100e0c0     	add	x0, x6, #56
    1148: fc27680d     	str	d13, [x0, x7]
    114c: 3d8533ed     	str	q13, [sp, #5312]
    1150: 911e01e0     	add	x0, x15, #1920
    1154: fc216816     	str	d22, [x0, x1]
    1158: 1e7c1ace     	fdiv	d14, d22, d28
    115c: 911e0060     	add	x0, x3, #1920
    1160: fc21680e     	str	d14, [x0, x1]
    1164: 910100c0     	add	x0, x6, #64
    1168: fc27680e     	str	d14, [x0, x7]
    116c: 3d852fee     	str	q14, [sp, #5296]
    1170: 9121c1e0     	add	x0, x15, #2160
    1174: fc216814     	str	d20, [x0, x1]
    1178: 1e7c1a8e     	fdiv	d14, d20, d28
    117c: 9121c060     	add	x0, x3, #2160
    1180: fc21680e     	str	d14, [x0, x1]
    1184: 910120c0     	add	x0, x6, #72
    1188: fc27680e     	str	d14, [x0, x7]
    118c: 912581e0     	add	x0, x15, #2400
    1190: fc216812     	str	d18, [x0, x1]
    1194: 1e7c1a40     	fdiv	d0, d18, d28
    1198: 91258060     	add	x0, x3, #2400
    119c: fc216800     	str	d0, [x0, x1]
    11a0: 910140c0     	add	x0, x6, #80
    11a4: fc276800     	str	d0, [x0, x7]
    11a8: 912941e0     	add	x0, x15, #2640
    11ac: fc216810     	str	d16, [x0, x1]
    11b0: 1e7c1a1a     	fdiv	d26, d16, d28
    11b4: 91294060     	add	x0, x3, #2640
    11b8: fc21681a     	str	d26, [x0, x1]
    11bc: 910160c0     	add	x0, x6, #88
    11c0: fc27681a     	str	d26, [x0, x7]
    11c4: 912d01e0     	add	x0, x15, #2880
    11c8: fc216811     	str	d17, [x0, x1]
    11cc: 1e7c1a3e     	fdiv	d30, d17, d28
    11d0: 912d0060     	add	x0, x3, #2880
    11d4: fc21681e     	str	d30, [x0, x1]
    11d8: 910180c0     	add	x0, x6, #96
    11dc: fc27681e     	str	d30, [x0, x7]
    11e0: 9130c1e0     	add	x0, x15, #3120
    11e4: fc216813     	str	d19, [x0, x1]
    11e8: 1e7c1a68     	fdiv	d8, d19, d28
    11ec: 9130c060     	add	x0, x3, #3120
    11f0: fc216808     	str	d8, [x0, x1]
    11f4: 9101a0c0     	add	x0, x6, #104
    11f8: fc276808     	str	d8, [x0, x7]
    11fc: 913481e0     	add	x0, x15, #3360
    1200: fc216815     	str	d21, [x0, x1]
    1204: 1e7c1aa9     	fdiv	d9, d21, d28
    1208: 91348060     	add	x0, x3, #3360
    120c: fc216809     	str	d9, [x0, x1]
    1210: 9101c0c0     	add	x0, x6, #112
    1214: fc276809     	str	d9, [x0, x7]
    1218: 913841e0     	add	x0, x15, #3600
    121c: fc216817     	str	d23, [x0, x1]
    1220: 1e7c1aea     	fdiv	d10, d23, d28
    1224: 91384060     	add	x0, x3, #3600
    1228: fc21680a     	str	d10, [x0, x1]
    122c: 9101e0c0     	add	x0, x6, #120
    1230: fc27680a     	str	d10, [x0, x7]
    1234: 913c01e0     	add	x0, x15, #3840
    1238: fc216819     	str	d25, [x0, x1]
    123c: 1e7c1b2b     	fdiv	d11, d25, d28
    1240: 913c0060     	add	x0, x3, #3840
    1244: fc21680b     	str	d11, [x0, x1]
    1248: 910200c0     	add	x0, x6, #128
    124c: fc27680b     	str	d11, [x0, x7]
    1250: 913fc1e0     	add	x0, x15, #4080
    1254: fc21681b     	str	d27, [x0, x1]
    1258: 1e7c1b6c     	fdiv	d12, d27, d28
    125c: 913fc060     	add	x0, x3, #4080
    1260: fc21680c     	str	d12, [x0, x1]
    1264: 910220c0     	add	x0, x6, #136
    1268: fc27680c     	str	d12, [x0, x7]
    126c: d2821c00     	mov	x0, #4320
    1270: 8b0001e0     	add	x0, x15, x0
    1274: fc21681d     	str	d29, [x0, x1]
    1278: 1e7c1baf     	fdiv	d15, d29, d28
    127c: d2821c00     	mov	x0, #4320
    1280: 8b000060     	add	x0, x3, x0
    1284: fc21680f     	str	d15, [x0, x1]
    1288: 910240c0     	add	x0, x6, #144
    128c: fc27680f     	str	d15, [x0, x7]
    1290: d2823a00     	mov	x0, #4560
    1294: 8b0001e0     	add	x0, x15, x0
    1298: fc21681f     	str	d31, [x0, x1]
    129c: 1e7c1bfc     	fdiv	d28, d31, d28
    12a0: d2823a00     	mov	x0, #4560
    12a4: 8b000060     	add	x0, x3, x0
    12a8: fc21681c     	str	d28, [x0, x1]
    12ac: 910260c0     	add	x0, x6, #152
    12b0: fc27681c     	str	d28, [x0, x7]
    12b4: 5e18070d     	mov	d13, v24[1]
    12b8: 3d8557ed     	str	q13, [sp, #5456]
    12bc: 3dc54fed     	ldr	q13, [sp, #5424]
    12c0: 5fd899b8     	fmul.d	d24, d13, v24[1]
    12c4: 3dc55bed     	ldr	q13, [sp, #5472]
    12c8: 1e7829b8     	fadd	d24, d13, d24
    12cc: 5e1804cd     	mov	d13, v6[1]
    12d0: 3d8553ed     	str	q13, [sp, #5440]
    12d4: 3dc54bed     	ldr	q13, [sp, #5408]
    12d8: 5fc699a6     	fmul.d	d6, d13, v6[1]
    12dc: 1e662b18     	fadd	d24, d24, d6
    12e0: 5e180486     	mov	d6, v4[1]
    12e4: 3dc547ed     	ldr	q13, [sp, #5392]
    12e8: 5fc499a4     	fmul.d	d4, d13, v4[1]
    12ec: 1e642b18     	fadd	d24, d24, d4
    12f0: 5e180444     	mov	d4, v2[1]
    12f4: 3dc543ed     	ldr	q13, [sp, #5376]
    12f8: 5fc299a2     	fmul.d	d2, d13, v2[1]
    12fc: 1e622b18     	fadd	d24, d24, d2
    1300: 5e180422     	mov	d2, v1[1]
    1304: 3dc53fed     	ldr	q13, [sp, #5360]
    1308: 5fc199a1     	fmul.d	d1, d13, v1[1]
    130c: 1e612b18     	fadd	d24, d24, d1
    1310: 5e180461     	mov	d1, v3[1]
    1314: 3dc53bed     	ldr	q13, [sp, #5344]
    1318: 5fc399a3     	fmul.d	d3, d13, v3[1]
    131c: 1e632b18     	fadd	d24, d24, d3
    1320: 5e1804a3     	mov	d3, v5[1]
    1324: 3dc537ed     	ldr	q13, [sp, #5328]
    1328: 5fc599a5     	fmul.d	d5, d13, v5[1]
    132c: 1e652b18     	fadd	d24, d24, d5
    1330: 5e1804e5     	mov	d5, v7[1]
    1334: 3dc533ed     	ldr	q13, [sp, #5312]
    1338: 5fc799a7     	fmul.d	d7, d13, v7[1]
    133c: 1e672b18     	fadd	d24, d24, d7
    1340: 5e1806c7     	mov	d7, v22[1]
    1344: 3dc52fed     	ldr	q13, [sp, #5296]
    1348: 5fd699b6     	fmul.d	d22, d13, v22[1]
    134c: 1e762b16     	fadd	d22, d24, d22
    1350: 5e18068d     	mov	d13, v20[1]
    1354: 5fd499d4     	fmul.d	d20, d14, v20[1]
    1358: 1e742ad4     	fadd	d20, d22, d20
    135c: 5e180656     	mov	d22, v18[1]
    1360: 3d854ff6     	str	q22, [sp, #5424]
    1364: 5fd29800     	fmul.d	d0, d0, v18[1]
    1368: 1e602a80     	fadd	d0, d20, d0
    136c: 5e180612     	mov	d18, v16[1]
    1370: 5fd09b50     	fmul.d	d16, d26, v16[1]
    1374: 1e702800     	fadd	d0, d0, d16
    1378: 5e180630     	mov	d16, v17[1]
    137c: 3d854bf0     	str	q16, [sp, #5408]
    1380: 5fd19bd0     	fmul.d	d16, d30, v17[1]
    1384: 1e702800     	fadd	d0, d0, d16
    1388: 5e180670     	mov	d16, v19[1]
    138c: 3d8547f0     	str	q16, [sp, #5392]
    1390: 5fd39910     	fmul.d	d16, d8, v19[1]
    1394: 1e702800     	fadd	d0, d0, d16
    1398: 5e1806ba     	mov	d26, v21[1]
    139c: 3d8543fa     	str	q26, [sp, #5376]
    13a0: 5fd59930     	fmul.d	d16, d9, v21[1]
    13a4: 1e702800     	fadd	d0, d0, d16
    13a8: 5e1806fe     	mov	d30, v23[1]
    13ac: 3d853ffe     	str	q30, [sp, #5360]
    13b0: 5fd79950     	fmul.d	d16, d10, v23[1]
    13b4: 1e702800     	fadd	d0, d0, d16
    13b8: 5e180728     	mov	d8, v25[1]
    13bc: 3d853be8     	str	q8, [sp, #5344]
    13c0: 5fd99970     	fmul.d	d16, d11, v25[1]
    13c4: 1e702800     	fadd	d0, d0, d16
    13c8: 5e180769     	mov	d9, v27[1]
    13cc: 3d8537e9     	str	q9, [sp, #5328]
    13d0: 5fdb9990     	fmul.d	d16, d12, v27[1]
    13d4: 1e702800     	fadd	d0, d0, d16
    13d8: 5e1807aa     	mov	d10, v29[1]
    13dc: 3d8533ea     	str	q10, [sp, #5312]
    13e0: 5fdd99f0     	fmul.d	d16, d15, v29[1]
    13e4: 1e702800     	fadd	d0, d0, d16
    13e8: 5e1807eb     	mov	d11, v31[1]
    13ec: 3d852feb     	str	q11, [sp, #5296]
    13f0: 5fdf9b90     	fmul.d	d16, d28, v31[1]
    13f4: 1e702814     	fadd	d20, d0, d16
    13f8: 910020a0     	add	x0, x5, #8
    13fc: fc286814     	str	d20, [x0, x8]
    1400: fc6768ce     	ldr	d14, [x6, x7]
    1404: 910020c0     	add	x0, x6, #8
    1408: fc67681f     	ldr	d31, [x0, x7]
    140c: 910040c0     	add	x0, x6, #16
    1410: fc67681d     	ldr	d29, [x0, x7]
    1414: 910060c0     	add	x0, x6, #24
    1418: fc67681c     	ldr	d28, [x0, x7]
    141c: 910080c0     	add	x0, x6, #32
    1420: fc67681a     	ldr	d26, [x0, x7]
    1424: 9100a0c0     	add	x0, x6, #40
    1428: fc676800     	ldr	d0, [x0, x7]
    142c: 9100c0c0     	add	x0, x6, #48
    1430: fc676819     	ldr	d25, [x0, x7]
    1434: 9100e0c0     	add	x0, x6, #56
    1438: fc676817     	ldr	d23, [x0, x7]
    143c: 910100c0     	add	x0, x6, #64
    1440: fc676816     	ldr	d22, [x0, x7]
    1444: 910120c0     	add	x0, x6, #72
    1448: fc676815     	ldr	d21, [x0, x7]
    144c: 910140c0     	add	x0, x6, #80
    1450: fc676813     	ldr	d19, [x0, x7]
    1454: 910160c0     	add	x0, x6, #88
    1458: fc67681e     	ldr	d30, [x0, x7]
    145c: 910180c0     	add	x0, x6, #96
    1460: fc676811     	ldr	d17, [x0, x7]
    1464: 9101a0c0     	add	x0, x6, #104
    1468: fc676808     	ldr	d8, [x0, x7]
    146c: 9101c0c0     	add	x0, x6, #112
    1470: fc676809     	ldr	d9, [x0, x7]
    1474: 9101e0c0     	add	x0, x6, #120
    1478: fc67680f     	ldr	d15, [x0, x7]
    147c: 910200c0     	add	x0, x6, #128
    1480: fc67680a     	ldr	d10, [x0, x7]
    1484: 910220c0     	add	x0, x6, #136
    1488: fc67680b     	ldr	d11, [x0, x7]
    148c: 910240c0     	add	x0, x6, #144
    1490: fc67680c     	ldr	d12, [x0, x7]
    1494: 910260c0     	add	x0, x6, #152
    1498: fc67681b     	ldr	d27, [x0, x7]
    149c: 1e7409d0     	fmul	d16, d14, d20
    14a0: 3dc557f8     	ldr	q24, [sp, #5456]
    14a4: 1e703b0e     	fsub	d14, d24, d16
    14a8: 1e6e09d0     	fmul	d16, d14, d14
    14ac: 3dc55bf8     	ldr	q24, [sp, #5472]
    14b0: 1e702b10     	fadd	d16, d24, d16
    14b4: 1e740bf8     	fmul	d24, d31, d20
    14b8: 3dc553ff     	ldr	q31, [sp, #5440]
    14bc: 1e783bff     	fsub	d31, d31, d24
    14c0: 1e7f0bf8     	fmul	d24, d31, d31
    14c4: 1e782a10     	fadd	d16, d16, d24
    14c8: 1e740bb8     	fmul	d24, d29, d20
    14cc: 1e7838dd     	fsub	d29, d6, d24
    14d0: 1e7d0ba6     	fmul	d6, d29, d29
    14d4: 1e662a06     	fadd	d6, d16, d6
    14d8: 1e740b90     	fmul	d16, d28, d20
    14dc: 1e70389c     	fsub	d28, d4, d16
    14e0: 1e7c0b84     	fmul	d4, d28, d28
    14e4: 1e6428c4     	fadd	d4, d6, d4
    14e8: 1e740b46     	fmul	d6, d26, d20
    14ec: 1e663858     	fsub	d24, d2, d6
    14f0: 1e780b02     	fmul	d2, d24, d24
    14f4: 1e622882     	fadd	d2, d4, d2
    14f8: 1e740800     	fmul	d0, d0, d20
    14fc: 1e603820     	fsub	d0, d1, d0
    1500: 1e600801     	fmul	d1, d0, d0
    1504: 1e612841     	fadd	d1, d2, d1
    1508: 1e740b22     	fmul	d2, d25, d20
    150c: 1e623879     	fsub	d25, d3, d2
    1510: 1e790b22     	fmul	d2, d25, d25
    1514: 1e622821     	fadd	d1, d1, d2
    1518: 1e740ae2     	fmul	d2, d23, d20
    151c: 1e6238b7     	fsub	d23, d5, d2
    1520: 1e770ae2     	fmul	d2, d23, d23
    1524: 1e622821     	fadd	d1, d1, d2
    1528: 1e740ac2     	fmul	d2, d22, d20
    152c: 1e6238f6     	fsub	d22, d7, d2
    1530: 1e760ac2     	fmul	d2, d22, d22
    1534: 1e622821     	fadd	d1, d1, d2
    1538: 1e740aa2     	fmul	d2, d21, d20
    153c: 1e6239b5     	fsub	d21, d13, d2
    1540: 1e750aa2     	fmul	d2, d21, d21
    1544: 1e622821     	fadd	d1, d1, d2
    1548: 1e740a62     	fmul	d2, d19, d20
    154c: 3dc54fed     	ldr	q13, [sp, #5424]
    1550: 1e6239b3     	fsub	d19, d13, d2
    1554: 1e730a62     	fmul	d2, d19, d19
    1558: 1e622821     	fadd	d1, d1, d2
    155c: 1e740bc2     	fmul	d2, d30, d20
    1560: 1e623a52     	fsub	d18, d18, d2
    1564: 1e720a42     	fmul	d2, d18, d18
    1568: 1e622821     	fadd	d1, d1, d2
    156c: 1e740a22     	fmul	d2, d17, d20
    1570: 3dc54bed     	ldr	q13, [sp, #5408]
    1574: 1e6239b1     	fsub	d17, d13, d2
    1578: 1e710a22     	fmul	d2, d17, d17
    157c: 1e622821     	fadd	d1, d1, d2
    1580: 1e740902     	fmul	d2, d8, d20
    1584: 3dc547f0     	ldr	q16, [sp, #5392]
    1588: 1e623a10     	fsub	d16, d16, d2
    158c: 1e700a02     	fmul	d2, d16, d16
    1590: 1e622821     	fadd	d1, d1, d2
    1594: 1e740922     	fmul	d2, d9, d20
    1598: 3dc543fa     	ldr	q26, [sp, #5376]
    159c: 1e623b47     	fsub	d7, d26, d2
    15a0: 1e6708e2     	fmul	d2, d7, d7
    15a4: 1e622821     	fadd	d1, d1, d2
    15a8: 1e7409e2     	fmul	d2, d15, d20
    15ac: 3dc53ffe     	ldr	q30, [sp, #5360]
    15b0: 1e623bc6     	fsub	d6, d30, d2
    15b4: 1e6608c2     	fmul	d2, d6, d6
    15b8: 1e622821     	fadd	d1, d1, d2
    15bc: 1e740942     	fmul	d2, d10, d20
    15c0: 3dc53be8     	ldr	q8, [sp, #5344]
    15c4: 1e623905     	fsub	d5, d8, d2
    15c8: 1e6508a2     	fmul	d2, d5, d5
    15cc: 1e622821     	fadd	d1, d1, d2
    15d0: 1e740962     	fmul	d2, d11, d20
    15d4: 3dc537e9     	ldr	q9, [sp, #5328]
    15d8: 1e623923     	fsub	d3, d9, d2
    15dc: 1e630862     	fmul	d2, d3, d3
    15e0: 1e622821     	fadd	d1, d1, d2
    15e4: 1e740982     	fmul	d2, d12, d20
    15e8: 3dc533ea     	ldr	q10, [sp, #5312]
    15ec: 1e623942     	fsub	d2, d10, d2
    15f0: 1e620844     	fmul	d4, d2, d2
    15f4: 1e642824     	fadd	d4, d1, d4
    15f8: 1e740b61     	fmul	d1, d27, d20
    15fc: 3dc52feb     	ldr	q11, [sp, #5296]
    1600: 1e613961     	fsub	d1, d11, d1
    1604: 1e610834     	fmul	d20, d1, d1
    1608: 1e742884     	fadd	d4, d4, d20
    160c: 4e083c80     	mov.d	x0, v4[0]
    1610: 924c2800     	and	x0, x0, #0x7ff0000000000000
    1614: d2effe09     	mov	x9, #9218868437227405312
    1618: eb09001f     	cmp	x0, x9
    161c: 540014a0     	b.eq	0x18b0 <_mech_compact_numeric_5+0x18b0>
    1620: 3dc55bea     	ldr	q10, [sp, #5472]
    1624: 1e6a2080     	fcmp	d4, d10
    1628: 5400144d     	b.le	0x18b0 <_mech_compact_numeric_5+0x18b0>
    162c: 1e61c084     	fsqrt	d4, d4
    1630: 9103e0a0     	add	x0, x5, #248
    1634: fc286804     	str	d4, [x0, x8]
    1638: 910021e0     	add	x0, x15, #8
    163c: fc21680e     	str	d14, [x0, x1]
    1640: 1e6419d4     	fdiv	d20, d14, d4
    1644: 91002060     	add	x0, x3, #8
    1648: fc216814     	str	d20, [x0, x1]
    164c: 910280c0     	add	x0, x6, #160
    1650: fc276814     	str	d20, [x0, x7]
    1654: 9103e1e8     	add	x8, x15, #248
    1658: fc21691f     	str	d31, [x8, x1]
    165c: 1e641bf4     	fdiv	d20, d31, d4
    1660: 9103e068     	add	x8, x3, #248
    1664: fc216914     	str	d20, [x8, x1]
    1668: 9102a0c8     	add	x8, x6, #168
    166c: fc276914     	str	d20, [x8, x7]
    1670: 9107a1e8     	add	x8, x15, #488
    1674: fc21691d     	str	d29, [x8, x1]
    1678: 1e641bb4     	fdiv	d20, d29, d4
    167c: 9107a068     	add	x8, x3, #488
    1680: fc216914     	str	d20, [x8, x1]
    1684: 9102c0c8     	add	x8, x6, #176
    1688: fc276914     	str	d20, [x8, x7]
    168c: 910b61e8     	add	x8, x15, #728
    1690: fc21691c     	str	d28, [x8, x1]
    1694: 1e641b94     	fdiv	d20, d28, d4
    1698: 910b6068     	add	x8, x3, #728
    169c: fc216914     	str	d20, [x8, x1]
    16a0: 9102e0c9     	add	x9, x6, #184
    16a4: fc276934     	str	d20, [x9, x7]
    16a8: 910f21ea     	add	x10, x15, #968
    16ac: fc216958     	str	d24, [x10, x1]
    16b0: 1e641b14     	fdiv	d20, d24, d4
    16b4: 910f206b     	add	x11, x3, #968
    16b8: fc216974     	str	d20, [x11, x1]
    16bc: 910300cc     	add	x12, x6, #192
    16c0: fc276994     	str	d20, [x12, x7]
    16c4: 9112e1ed     	add	x13, x15, #1208
    16c8: fc2169a0     	str	d0, [x13, x1]
    16cc: 1e641814     	fdiv	d20, d0, d4
    16d0: 9112e06e     	add	x14, x3, #1208
    16d4: fc2169d4     	str	d20, [x14, x1]
    16d8: 910320c0     	add	x0, x6, #200
    16dc: fc276814     	str	d20, [x0, x7]
    16e0: 9116a1e0     	add	x0, x15, #1448
    16e4: fc216819     	str	d25, [x0, x1]
    16e8: 1e641b34     	fdiv	d20, d25, d4
    16ec: 9116a060     	add	x0, x3, #1448
    16f0: fc216814     	str	d20, [x0, x1]
    16f4: 910340c0     	add	x0, x6, #208
    16f8: fc276814     	str	d20, [x0, x7]
    16fc: 911a61e0     	add	x0, x15, #1688
    1700: fc216817     	str	d23, [x0, x1]
    1704: 1e641af4     	fdiv	d20, d23, d4
    1708: 911a6060     	add	x0, x3, #1688
    170c: fc216814     	str	d20, [x0, x1]
    1710: 910360c0     	add	x0, x6, #216
    1714: fc276814     	str	d20, [x0, x7]
    1718: 911e21e0     	add	x0, x15, #1928
    171c: fc216816     	str	d22, [x0, x1]
    1720: 1e641ad7     	fdiv	d23, d22, d4
    1724: 911e2060     	add	x0, x3, #1928
    1728: fc216817     	str	d23, [x0, x1]
    172c: 910380c0     	add	x0, x6, #224
    1730: fc276817     	str	d23, [x0, x7]
    1734: 9121e1e0     	add	x0, x15, #2168
    1738: fc216815     	str	d21, [x0, x1]
    173c: 1e641aba     	fdiv	d26, d21, d4
    1740: 9121e060     	add	x0, x3, #2168
    1744: fc21681a     	str	d26, [x0, x1]
    1748: 9103a0c0     	add	x0, x6, #232
    174c: fc27681a     	str	d26, [x0, x7]
    1750: 9125a1e0     	add	x0, x15, #2408
    1754: fc216813     	str	d19, [x0, x1]
    1758: 1e641a7d     	fdiv	d29, d19, d4
    175c: 9125a060     	add	x0, x3, #2408
    1760: fc21681d     	str	d29, [x0, x1]
    1764: 9103c0c0     	add	x0, x6, #240
    1768: fc27681d     	str	d29, [x0, x7]
    176c: 912961e0     	add	x0, x15, #2648
    1770: fc216812     	str	d18, [x0, x1]
    1774: 1e641a40     	fdiv	d0, d18, d4
    1778: 91296060     	add	x0, x3, #2648
    177c: fc216800     	str	d0, [x0, x1]
    1780: 9103e0c0     	add	x0, x6, #248
    1784: fc276800     	str	d0, [x0, x7]
    1788: 912d21e0     	add	x0, x15, #2888
    178c: fc216811     	str	d17, [x0, x1]
    1790: 1e641a20     	fdiv	d0, d17, d4
    1794: 912d2060     	add	x0, x3, #2888
    1798: fc216800     	str	d0, [x0, x1]
    179c: 910400c0     	add	x0, x6, #256
    17a0: fc276800     	str	d0, [x0, x7]
    17a4: 9130e1e0     	add	x0, x15, #3128
    17a8: fc216810     	str	d16, [x0, x1]
    17ac: 1e641a00     	fdiv	d0, d16, d4
    17b0: 9130e060     	add	x0, x3, #3128
    17b4: fc216800     	str	d0, [x0, x1]
    17b8: 910420c0     	add	x0, x6, #264
    17bc: fc276800     	str	d0, [x0, x7]
    17c0: 9134a1e0     	add	x0, x15, #3368
    17c4: fc216807     	str	d7, [x0, x1]
    17c8: 1e6418e0     	fdiv	d0, d7, d4
    17cc: 9134a060     	add	x0, x3, #3368
    17d0: fc216800     	str	d0, [x0, x1]
    17d4: 910440c0     	add	x0, x6, #272
    17d8: fc276800     	str	d0, [x0, x7]
    17dc: 913861e0     	add	x0, x15, #3608
    17e0: fc216806     	str	d6, [x0, x1]
    17e4: 1e6418c0     	fdiv	d0, d6, d4
    17e8: 91386060     	add	x0, x3, #3608
    17ec: fc216800     	str	d0, [x0, x1]
    17f0: 910460c0     	add	x0, x6, #280
    17f4: fc276800     	str	d0, [x0, x7]
    17f8: 913c21e0     	add	x0, x15, #3848
    17fc: fc216805     	str	d5, [x0, x1]
    1800: 1e6418a0     	fdiv	d0, d5, d4
    1804: 913c2060     	add	x0, x3, #3848
    1808: fc216800     	str	d0, [x0, x1]
    180c: 910480c0     	add	x0, x6, #288
    1810: fc276800     	str	d0, [x0, x7]
    1814: 913fe1e0     	add	x0, x15, #4088
    1818: fc216803     	str	d3, [x0, x1]
    181c: 1e641860     	fdiv	d0, d3, d4
    1820: 913fe060     	add	x0, x3, #4088
    1824: fc216800     	str	d0, [x0, x1]
    1828: 9104a0c0     	add	x0, x6, #296
    182c: fc276800     	str	d0, [x0, x7]
    1830: d2821d00     	mov	x0, #4328
    1834: 8b0001e0     	add	x0, x15, x0
    1838: fc216802     	str	d2, [x0, x1]
    183c: 1e641840     	fdiv	d0, d2, d4
    1840: d2821d00     	mov	x0, #4328
    1844: 8b000060     	add	x0, x3, x0
    1848: fc216800     	str	d0, [x0, x1]
    184c: 9104c0c0     	add	x0, x6, #304
    1850: fc276800     	str	d0, [x0, x7]
    1854: d2823b00     	mov	x0, #4568
    1858: 8b0001e0     	add	x0, x15, x0
    185c: fc216801     	str	d1, [x0, x1]
    1860: 1e641820     	fdiv	d0, d1, d4
    1864: d2823b00     	mov	x0, #4568
    1868: 8b000060     	add	x0, x3, x0
    186c: fc216800     	str	d0, [x0, x1]
    1870: 9104e0c0     	add	x0, x6, #312
    1874: fc276800     	str	d0, [x0, x7]
    1878: 91004021     	add	x1, x1, #16
    187c: f103c03f     	cmp	x1, #240
    1880: 54ffa8a3     	b.lo	0xd94 <_mech_compact_numeric_5+0xd94>
    1884: 52926080     	mov	w0, #37636
    1888: 72a00020     	movk	w0, #1, lsl #16
    188c: d2801d21     	mov	x1, #233
    1890: d282ae10     	mov	x16, #5488
    1894: 8b3063ff     	add	sp, sp, x16
    1898: 6cc127e8     	ldp	d8, d9, [sp], #16
    189c: 6cc12fea     	ldp	d10, d11, [sp], #16
    18a0: 6cc137ec     	ldp	d12, d13, [sp], #16
    18a4: 6cc13fee     	ldp	d14, d15, [sp], #16
    18a8: a8c17bfd     	ldp	x29, x30, [sp], #16
    18ac: d65f0fff     	retab
    18b0: d28000a0     	mov	x0, #5
    18b4: f9000040     	str	x0, [x2]
    18b8: 52926060     	mov	w0, #37635
    18bc: 72a00020     	movk	w0, #1, lsl #16
    18c0: 14000007     	b	0x18dc <_mech_compact_numeric_5+0x18dc>
    18c4: d2801c40     	mov	x0, #226
    18c8: f9000040     	str	x0, [x2]
    18cc: d2800080     	mov	x0, #4
    18d0: 14000003     	b	0x18dc <_mech_compact_numeric_5+0x18dc>
    18d4: d2801a21     	mov	x1, #209
    18d8: f9000041     	str	x1, [x2]
    18dc: f9400041     	ldr	x1, [x2]
    18e0: d282ae10     	mov	x16, #5488
    18e4: 8b3063ff     	add	sp, sp, x16
    18e8: 6cc127e8     	ldp	d8, d9, [sp], #16
    18ec: 6cc12fea     	ldp	d10, d11, [sp], #16
    18f0: 6cc137ec     	ldp	d12, d13, [sp], #16
    18f4: 6cc13fee     	ldp	d14, d15, [sp], #16
    18f8: a8c17bfd     	ldp	x29, x30, [sp], #16
    18fc: d65f0fff     	retab
