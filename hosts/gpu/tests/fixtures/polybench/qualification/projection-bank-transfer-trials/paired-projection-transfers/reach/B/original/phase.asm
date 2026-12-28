
/private/tmp/mech-polybench-optimization/paired-projection-transfers/qualified/entry/gramschmidt/original/entry.o:	file format mach-o arm64

Disassembly of section __TEXT,__text:

0000000000000000 <_mech_compact_numeric_5>:
       0: d503237f     	pacibsp
       4: a9bf7bfd     	stp	x29, x30, [sp, #-16]!
       8: 910003fd     	mov	x29, sp
       c: f81f0ff5     	str	x21, [sp, #-16]!
      10: a9bf53f3     	stp	x19, x20, [sp, #-16]!
      14: 6dbf3fee     	stp	d14, d15, [sp, #-16]!
      18: 6dbf37ec     	stp	d12, d13, [sp, #-16]!
      1c: 6dbf2fea     	stp	d10, d11, [sp, #-16]!
      20: 6dbf27e8     	stp	d8, d9, [sp, #-16]!
      24: d107c3ff     	sub	sp, sp, #496
      28: f9403824     	ldr	x4, [x1, #112]
      2c: f9400025     	ldr	x5, [x1]
      30: f9400435     	ldr	x21, [x1, #8]
      34: f9400820     	ldr	x0, [x1, #16]
      38: f9400c20     	ldr	x0, [x1, #24]
      3c: f9401020     	ldr	x0, [x1, #32]
      40: f9401426     	ldr	x6, [x1, #40]
      44: f9401820     	ldr	x0, [x1, #48]
      48: f9401c20     	ldr	x0, [x1, #56]
      4c: f9402020     	ldr	x0, [x1, #64]
      50: f9402427     	ldr	x7, [x1, #72]
      54: f9402820     	ldr	x0, [x1, #80]
      58: f9402c20     	ldr	x0, [x1, #88]
      5c: f9403020     	ldr	x0, [x1, #96]
      60: f9403420     	ldr	x0, [x1, #104]
      64: f9403c28     	ldr	x8, [x1, #120]
      68: 52800003     	mov	w3, #0
      6c: f100001f     	cmp	x0, #0
      70: 54000080     	b.eq	0x80 <_mech_compact_numeric_5+0x80>
      74: f100041f     	cmp	x0, #1
      78: 540061c1     	b.ne	0xcb0 <_mech_compact_numeric_5+0xcb0>
      7c: 14000003     	b	0x88 <_mech_compact_numeric_5+0x88>
      80: eb0400bf     	cmp	x5, x4
      84: 540003e9     	b.ls	0x100 <_mech_compact_numeric_5+0x100>
      88: f9404027     	ldr	x7, [x1, #128]
      8c: f10000ff     	cmp	x7, #0
      90: 9a9f17e8     	cset	x8, eq
      94: 0a080068     	and	w8, w3, w8
      98: 53001d08     	uxtb	w8, w8
      9c: b40001a8     	cbz	x8, 0xd0 <_mech_compact_numeric_5+0xd0>
      a0: d2802580     	mov	x0, #300
      a4: d2effe09     	mov	x9, #9218868437227405312
      a8: 4e080d30     	dup.2d	v16, x9
      ac: 3dc002b1     	ldr	q17, [x21]
      b0: 4e301e31     	and.16b	v17, v17, v16
      b4: 6ef08e31     	cmeq.2d	v17, v17, v16
      b8: 6eb1a631     	umaxp.4s	v17, v17, v17
      bc: 4e083e2c     	mov.d	x12, v17[0]
      c0: b5005eec     	cbnz	x12, 0xc9c <_mech_compact_numeric_5+0xc9c>
      c4: d1000400     	sub	x0, x0, #1
      c8: 910042b5     	add	x21, x21, #16
      cc: b5ffff00     	cbnz	x0, 0xac <_mech_compact_numeric_5+0xac>
      d0: 52926080     	mov	w0, #37636
      d4: 72a00020     	movk	w0, #1, lsl #16
      d8: d2801d21     	mov	x1, #233
      dc: 9107c3ff     	add	sp, sp, #496
      e0: 6cc127e8     	ldp	d8, d9, [sp], #16
      e4: 6cc12fea     	ldp	d10, d11, [sp], #16
      e8: 6cc137ec     	ldp	d12, d13, [sp], #16
      ec: 6cc13fee     	ldp	d14, d15, [sp], #16
      f0: a8c153f3     	ldp	x19, x20, [sp], #16
      f4: f84107f5     	ldr	x21, [sp], #16
      f8: a8c17bfd     	ldp	x29, x30, [sp], #16
      fc: d65f0fff     	retab
     100: d10004ac     	sub	x12, x5, #1
     104: f100799f     	cmp	x12, #30
     108: 54005ca2     	b.hs	0xc9c <_mech_compact_numeric_5+0xc9c>
     10c: d10004a9     	sub	x9, x5, #1
     110: 8b090d0a     	add	x10, x8, x9, lsl #3
     114: fd400150     	ldr	d16, [x10]
     118: fd407947     	ldr	d7, [x10, #240]
     11c: fd40f146     	ldr	d6, [x10, #480]
     120: fd416945     	ldr	d5, [x10, #720]
     124: fd41e144     	ldr	d4, [x10, #960]
     128: fd425943     	ldr	d3, [x10, #1200]
     12c: fd42d142     	ldr	d2, [x10, #1440]
     130: fd434941     	ldr	d1, [x10, #1680]
     134: fd43c140     	ldr	d0, [x10, #1920]
     138: fd44395f     	ldr	d31, [x10, #2160]
     13c: fd44b15e     	ldr	d30, [x10, #2400]
     140: fd45295d     	ldr	d29, [x10, #2640]
     144: fd45a15c     	ldr	d28, [x10, #2880]
     148: fd46195b     	ldr	d27, [x10, #3120]
     14c: fd46915a     	ldr	d26, [x10, #3360]
     150: fd470959     	ldr	d25, [x10, #3600]
     154: fd478158     	ldr	d24, [x10, #3840]
     158: fd47f957     	ldr	d23, [x10, #4080]
     15c: fd487156     	ldr	d22, [x10, #4320]
     160: fd48e955     	ldr	d21, [x10, #4560]
     164: 0f000411     	movi.2s	v17, #0
     168: 1e700a10     	fmul	d16, d16, d16
     16c: 1e702a30     	fadd	d16, d17, d16
     170: 1e6708e7     	fmul	d7, d7, d7
     174: 1e672a07     	fadd	d7, d16, d7
     178: 1e6608c6     	fmul	d6, d6, d6
     17c: 1e6628e6     	fadd	d6, d7, d6
     180: 1e6508a5     	fmul	d5, d5, d5
     184: 1e6528c5     	fadd	d5, d6, d5
     188: 1e640884     	fmul	d4, d4, d4
     18c: 1e6428a4     	fadd	d4, d5, d4
     190: 1e630863     	fmul	d3, d3, d3
     194: 1e632883     	fadd	d3, d4, d3
     198: 1e620842     	fmul	d2, d2, d2
     19c: 1e622862     	fadd	d2, d3, d2
     1a0: 1e610821     	fmul	d1, d1, d1
     1a4: 1e612841     	fadd	d1, d2, d1
     1a8: 1e600800     	fmul	d0, d0, d0
     1ac: 1e602820     	fadd	d0, d1, d0
     1b0: 1e7f0bff     	fmul	d31, d31, d31
     1b4: 1e7f281f     	fadd	d31, d0, d31
     1b8: 1e7e0bde     	fmul	d30, d30, d30
     1bc: 1e7e2bfe     	fadd	d30, d31, d30
     1c0: 1e7d0bbd     	fmul	d29, d29, d29
     1c4: 1e7d2bdd     	fadd	d29, d30, d29
     1c8: 1e7c0b9c     	fmul	d28, d28, d28
     1cc: 1e7c2bbc     	fadd	d28, d29, d28
     1d0: 1e7b0b7b     	fmul	d27, d27, d27
     1d4: 1e7b2b9b     	fadd	d27, d28, d27
     1d8: 1e7a0b5a     	fmul	d26, d26, d26
     1dc: 1e7a2b7a     	fadd	d26, d27, d26
     1e0: 1e790b39     	fmul	d25, d25, d25
     1e4: 1e792b59     	fadd	d25, d26, d25
     1e8: 1e780b18     	fmul	d24, d24, d24
     1ec: 1e782b38     	fadd	d24, d25, d24
     1f0: 1e770af7     	fmul	d23, d23, d23
     1f4: 1e772b17     	fadd	d23, d24, d23
     1f8: 1e760ad6     	fmul	d22, d22, d22
     1fc: 1e762af6     	fadd	d22, d23, d22
     200: 1e750ab5     	fmul	d21, d21, d21
     204: 1e752ad5     	fadd	d21, d22, d21
     208: 4e083ea0     	mov.d	x0, v21[0]
     20c: 924c2800     	and	x0, x0, #0x7ff0000000000000
     210: d2effe0b     	mov	x11, #9218868437227405312
     214: eb0b001f     	cmp	x0, x11
     218: 54005420     	b.eq	0xc9c <_mech_compact_numeric_5+0xc9c>
     21c: 8b090ceb     	add	x11, x7, x9, lsl #3
     220: f100799f     	cmp	x12, #30
     224: 540053c2     	b.hs	0xc9c <_mech_compact_numeric_5+0xc9c>
     228: fd400140     	ldr	d0, [x10]
     22c: fd407941     	ldr	d1, [x10, #240]
     230: 1e604000     	fmov	d0, d0
     234: 6e180420     	mov.d	v0[1], v1[0]
     238: 1e61c2b2     	fsqrt	d18, d21
     23c: 4e080651     	dup.2d	v17, v18[0]
     240: 6e71fc00     	fdiv.2d	v0, v0, v17
     244: fd000160     	str	d0, [x11]
     248: 5e180401     	mov	d1, v0[1]
     24c: fd007961     	str	d1, [x11, #240]
     250: fd40f142     	ldr	d2, [x10, #480]
     254: fd416941     	ldr	d1, [x10, #720]
     258: 1e604042     	fmov	d2, d2
     25c: 6e180422     	mov.d	v2[1], v1[0]
     260: 6e71fc41     	fdiv.2d	v1, v2, v17
     264: fd00f161     	str	d1, [x11, #480]
     268: 5e180422     	mov	d2, v1[1]
     26c: fd016962     	str	d2, [x11, #720]
     270: fd41e143     	ldr	d3, [x10, #960]
     274: fd425942     	ldr	d2, [x10, #1200]
     278: 1e604063     	fmov	d3, d3
     27c: 6e180443     	mov.d	v3[1], v2[0]
     280: 6e71fc62     	fdiv.2d	v2, v3, v17
     284: fd01e162     	str	d2, [x11, #960]
     288: 5e180443     	mov	d3, v2[1]
     28c: fd025963     	str	d3, [x11, #1200]
     290: fd42d144     	ldr	d4, [x10, #1440]
     294: fd434943     	ldr	d3, [x10, #1680]
     298: 1e604084     	fmov	d4, d4
     29c: 6e180464     	mov.d	v4[1], v3[0]
     2a0: 6e71fc83     	fdiv.2d	v3, v4, v17
     2a4: fd02d163     	str	d3, [x11, #1440]
     2a8: 5e180464     	mov	d4, v3[1]
     2ac: fd034964     	str	d4, [x11, #1680]
     2b0: fd43c145     	ldr	d5, [x10, #1920]
     2b4: fd443944     	ldr	d4, [x10, #2160]
     2b8: 1e6040a5     	fmov	d5, d5
     2bc: 6e180485     	mov.d	v5[1], v4[0]
     2c0: 6e71fca4     	fdiv.2d	v4, v5, v17
     2c4: fd03c164     	str	d4, [x11, #1920]
     2c8: 5e180485     	mov	d5, v4[1]
     2cc: fd043965     	str	d5, [x11, #2160]
     2d0: fd44b146     	ldr	d6, [x10, #2400]
     2d4: fd452945     	ldr	d5, [x10, #2640]
     2d8: 1e6040c6     	fmov	d6, d6
     2dc: 6e1804a6     	mov.d	v6[1], v5[0]
     2e0: 6e71fcc5     	fdiv.2d	v5, v6, v17
     2e4: fd04b165     	str	d5, [x11, #2400]
     2e8: 5e1804a6     	mov	d6, v5[1]
     2ec: fd052966     	str	d6, [x11, #2640]
     2f0: fd45a147     	ldr	d7, [x10, #2880]
     2f4: fd461946     	ldr	d6, [x10, #3120]
     2f8: 1e6040e7     	fmov	d7, d7
     2fc: 6e1804c7     	mov.d	v7[1], v6[0]
     300: 6e71fce6     	fdiv.2d	v6, v7, v17
     304: fd05a166     	str	d6, [x11, #2880]
     308: 5e1804c7     	mov	d7, v6[1]
     30c: fd061967     	str	d7, [x11, #3120]
     310: fd469150     	ldr	d16, [x10, #3360]
     314: fd470947     	ldr	d7, [x10, #3600]
     318: 1e604210     	fmov	d16, d16
     31c: 6e1804f0     	mov.d	v16[1], v7[0]
     320: 6e71fe07     	fdiv.2d	v7, v16, v17
     324: fd069167     	str	d7, [x11, #3360]
     328: 5e1804f0     	mov	d16, v7[1]
     32c: fd070970     	str	d16, [x11, #3600]
     330: fd478153     	ldr	d19, [x10, #3840]
     334: fd47f950     	ldr	d16, [x10, #4080]
     338: 1e604273     	fmov	d19, d19
     33c: 6e180613     	mov.d	v19[1], v16[0]
     340: 6e71fe70     	fdiv.2d	v16, v19, v17
     344: fd078170     	str	d16, [x11, #3840]
     348: 5e180613     	mov	d19, v16[1]
     34c: fd07f973     	str	d19, [x11, #4080]
     350: fd487154     	ldr	d20, [x10, #4320]
     354: fd48e953     	ldr	d19, [x10, #4560]
     358: 1e604294     	fmov	d20, d20
     35c: 6e180674     	mov.d	v20[1], v19[0]
     360: 6e71fe91     	fdiv.2d	v17, v20, v17
     364: fd087171     	str	d17, [x11, #4320]
     368: 5e180633     	mov	d19, v17[1]
     36c: fd08e973     	str	d19, [x11, #4560]
     370: 4f00e414     	movi.16b	v20, #0
     374: d2effe00     	mov	x0, #9218868437227405312
     378: 4e080c13     	dup.2d	v19, x0
     37c: 4e331c15     	and.16b	v21, v0, v19
     380: 6ef38eb5     	cmeq.2d	v21, v21, v19
     384: 4eb51e94     	orr.16b	v20, v20, v21
     388: 4e331c35     	and.16b	v21, v1, v19
     38c: 6ef38eb5     	cmeq.2d	v21, v21, v19
     390: 4eb51e94     	orr.16b	v20, v20, v21
     394: 4e331c55     	and.16b	v21, v2, v19
     398: 6ef38eb5     	cmeq.2d	v21, v21, v19
     39c: 4eb51e94     	orr.16b	v20, v20, v21
     3a0: 4e331c75     	and.16b	v21, v3, v19
     3a4: 6ef38eb5     	cmeq.2d	v21, v21, v19
     3a8: 4eb51e94     	orr.16b	v20, v20, v21
     3ac: 4e331c95     	and.16b	v21, v4, v19
     3b0: 6ef38eb5     	cmeq.2d	v21, v21, v19
     3b4: 4eb51e94     	orr.16b	v20, v20, v21
     3b8: 4e331cb5     	and.16b	v21, v5, v19
     3bc: 6ef38eb5     	cmeq.2d	v21, v21, v19
     3c0: 4eb51e94     	orr.16b	v20, v20, v21
     3c4: 4e331cd5     	and.16b	v21, v6, v19
     3c8: 6ef38eb5     	cmeq.2d	v21, v21, v19
     3cc: 4eb51e94     	orr.16b	v20, v20, v21
     3d0: 4e331cf5     	and.16b	v21, v7, v19
     3d4: 6ef38eb5     	cmeq.2d	v21, v21, v19
     3d8: 4eb51e94     	orr.16b	v20, v20, v21
     3dc: 4e331e15     	and.16b	v21, v16, v19
     3e0: 6ef38eb5     	cmeq.2d	v21, v21, v19
     3e4: 4eb51e94     	orr.16b	v20, v20, v21
     3e8: 4e331e35     	and.16b	v21, v17, v19
     3ec: 6ef38eb3     	cmeq.2d	v19, v21, v19
     3f0: 4eb31e93     	orr.16b	v19, v20, v19
     3f4: 6eb3a673     	umaxp.4s	v19, v19, v19
     3f8: 4e083e60     	mov.d	x0, v19[0]
     3fc: b5004500     	cbnz	x0, 0xc9c <_mech_compact_numeric_5+0xc9c>
     400: 4e083e40     	mov.d	x0, v18[0]
     404: 924c2800     	and	x0, x0, #0x7ff0000000000000
     408: d2effe0a     	mov	x10, #9218868437227405312
     40c: eb0a001f     	cmp	x0, x10
     410: 54004460     	b.eq	0xc9c <_mech_compact_numeric_5+0xc9c>
     414: d2801e00     	mov	x0, #240
     418: d10004aa     	sub	x10, x5, #1
     41c: 9b00194a     	madd	x10, x10, x0, x6
     420: fc297952     	str	d18, [x10, x9, lsl #3]
     424: f10078bf     	cmp	x5, #30
     428: 9a9f27e9     	cset	x9, lo
     42c: f10078bf     	cmp	x5, #30
     430: 54001302     	b.hs	0x690 <_mech_compact_numeric_5+0x690>
     434: aa0503eb     	mov	x11, x5
     438: f1006d7f     	cmp	x11, #27
     43c: 54002623     	b.lo	0x900 <_mech_compact_numeric_5+0x900>
     440: f100757f     	cmp	x11, #29
     444: 54001383     	b.lo	0x6b4 <_mech_compact_numeric_5+0x6b4>
     448: f100797f     	cmp	x11, #30
     44c: 54001222     	b.hs	0x690 <_mech_compact_numeric_5+0x690>
     450: 8b0b0d0d     	add	x13, x8, x11, lsl #3
     454: 8b0b0eac     	add	x12, x21, x11, lsl #3
     458: fd4001ae     	ldr	d14, [x13]
     45c: fd4079ad     	ldr	d13, [x13, #240]
     460: fd40f1ac     	ldr	d12, [x13, #480]
     464: fd4169ab     	ldr	d11, [x13, #720]
     468: fd41e1aa     	ldr	d10, [x13, #960]
     46c: fd4259a9     	ldr	d9, [x13, #1200]
     470: fd42d1bf     	ldr	d31, [x13, #1440]
     474: fd4349be     	ldr	d30, [x13, #1680]
     478: fd43c1bd     	ldr	d29, [x13, #1920]
     47c: fd4439bc     	ldr	d28, [x13, #2160]
     480: fd44b1bb     	ldr	d27, [x13, #2400]
     484: fd4529ba     	ldr	d26, [x13, #2640]
     488: fd45a1b9     	ldr	d25, [x13, #2880]
     48c: fd4619b8     	ldr	d24, [x13, #3120]
     490: fd4691b7     	ldr	d23, [x13, #3360]
     494: fd4709b6     	ldr	d22, [x13, #3600]
     498: fd4781b5     	ldr	d21, [x13, #3840]
     49c: fd47f9b4     	ldr	d20, [x13, #4080]
     4a0: fd4871b3     	ldr	d19, [x13, #4320]
     4a4: fd48e9b2     	ldr	d18, [x13, #4560]
     4a8: 5fc091ce     	fmul.d	d14, d14, v0[0]
     4ac: 0f00040f     	movi.2s	v15, #0
     4b0: 1e6e29ee     	fadd	d14, d15, d14
     4b4: 5fc099ad     	fmul.d	d13, d13, v0[1]
     4b8: 1e6d29cd     	fadd	d13, d14, d13
     4bc: 5fc1918c     	fmul.d	d12, d12, v1[0]
     4c0: 1e6c29ac     	fadd	d12, d13, d12
     4c4: 5fc1996b     	fmul.d	d11, d11, v1[1]
     4c8: 1e6b298b     	fadd	d11, d12, d11
     4cc: 5fc2914a     	fmul.d	d10, d10, v2[0]
     4d0: 1e6a296a     	fadd	d10, d11, d10
     4d4: 5fc29929     	fmul.d	d9, d9, v2[1]
     4d8: 1e692949     	fadd	d9, d10, d9
     4dc: 5fc393ff     	fmul.d	d31, d31, v3[0]
     4e0: 1e7f293f     	fadd	d31, d9, d31
     4e4: 5fc39bde     	fmul.d	d30, d30, v3[1]
     4e8: 1e7e2bfe     	fadd	d30, d31, d30
     4ec: 5fc493bd     	fmul.d	d29, d29, v4[0]
     4f0: 1e7d2bdd     	fadd	d29, d30, d29
     4f4: 5fc49b9c     	fmul.d	d28, d28, v4[1]
     4f8: 1e7c2bbc     	fadd	d28, d29, d28
     4fc: 5fc5937b     	fmul.d	d27, d27, v5[0]
     500: 1e7b2b9b     	fadd	d27, d28, d27
     504: 5fc59b5a     	fmul.d	d26, d26, v5[1]
     508: 1e7a2b7a     	fadd	d26, d27, d26
     50c: 5fc69339     	fmul.d	d25, d25, v6[0]
     510: 1e792b59     	fadd	d25, d26, d25
     514: 5fc69b18     	fmul.d	d24, d24, v6[1]
     518: 1e782b38     	fadd	d24, d25, d24
     51c: 5fc792f7     	fmul.d	d23, d23, v7[0]
     520: 1e772b17     	fadd	d23, d24, d23
     524: 5fc79ad6     	fmul.d	d22, d22, v7[1]
     528: 1e762af6     	fadd	d22, d23, d22
     52c: 5fd092b5     	fmul.d	d21, d21, v16[0]
     530: 1e752ad5     	fadd	d21, d22, d21
     534: 5fd09a94     	fmul.d	d20, d20, v16[1]
     538: 1e742ab4     	fadd	d20, d21, d20
     53c: 5fd19273     	fmul.d	d19, d19, v17[0]
     540: 1e732a93     	fadd	d19, d20, d19
     544: 5fd19a52     	fmul.d	d18, d18, v17[1]
     548: 1e722a72     	fadd	d18, d19, d18
     54c: fc2b7952     	str	d18, [x10, x11, lsl #3]
     550: fd4001b3     	ldr	d19, [x13]
     554: 5fc09254     	fmul.d	d20, d18, v0[0]
     558: 1e743a73     	fsub	d19, d19, d20
     55c: fd000193     	str	d19, [x12]
     560: fd4079b3     	ldr	d19, [x13, #240]
     564: 5fc09a54     	fmul.d	d20, d18, v0[1]
     568: 1e743a73     	fsub	d19, d19, d20
     56c: fd007993     	str	d19, [x12, #240]
     570: fd40f1b3     	ldr	d19, [x13, #480]
     574: 5fc19254     	fmul.d	d20, d18, v1[0]
     578: 1e743a73     	fsub	d19, d19, d20
     57c: fd00f193     	str	d19, [x12, #480]
     580: fd4169b3     	ldr	d19, [x13, #720]
     584: 5fc19a54     	fmul.d	d20, d18, v1[1]
     588: 1e743a73     	fsub	d19, d19, d20
     58c: fd016993     	str	d19, [x12, #720]
     590: fd41e1b3     	ldr	d19, [x13, #960]
     594: 5fc29254     	fmul.d	d20, d18, v2[0]
     598: 1e743a73     	fsub	d19, d19, d20
     59c: fd01e193     	str	d19, [x12, #960]
     5a0: fd4259b3     	ldr	d19, [x13, #1200]
     5a4: 5fc29a54     	fmul.d	d20, d18, v2[1]
     5a8: 1e743a73     	fsub	d19, d19, d20
     5ac: fd025993     	str	d19, [x12, #1200]
     5b0: fd42d1b3     	ldr	d19, [x13, #1440]
     5b4: 5fc39254     	fmul.d	d20, d18, v3[0]
     5b8: 1e743a73     	fsub	d19, d19, d20
     5bc: fd02d193     	str	d19, [x12, #1440]
     5c0: fd4349b3     	ldr	d19, [x13, #1680]
     5c4: 5fc39a54     	fmul.d	d20, d18, v3[1]
     5c8: 1e743a73     	fsub	d19, d19, d20
     5cc: fd034993     	str	d19, [x12, #1680]
     5d0: fd43c1b3     	ldr	d19, [x13, #1920]
     5d4: 5fc49254     	fmul.d	d20, d18, v4[0]
     5d8: 1e743a73     	fsub	d19, d19, d20
     5dc: fd03c193     	str	d19, [x12, #1920]
     5e0: fd4439b3     	ldr	d19, [x13, #2160]
     5e4: 5fc49a54     	fmul.d	d20, d18, v4[1]
     5e8: 1e743a73     	fsub	d19, d19, d20
     5ec: fd043993     	str	d19, [x12, #2160]
     5f0: fd44b1b4     	ldr	d20, [x13, #2400]
     5f4: 5fc59255     	fmul.d	d21, d18, v5[0]
     5f8: 1e753a94     	fsub	d20, d20, d21
     5fc: fd04b194     	str	d20, [x12, #2400]
     600: fd4529b5     	ldr	d21, [x13, #2640]
     604: 5fc59a56     	fmul.d	d22, d18, v5[1]
     608: 1e763ab5     	fsub	d21, d21, d22
     60c: fd052995     	str	d21, [x12, #2640]
     610: fd45a1b6     	ldr	d22, [x13, #2880]
     614: 5fc69257     	fmul.d	d23, d18, v6[0]
     618: 1e773ad6     	fsub	d22, d22, d23
     61c: fd05a196     	str	d22, [x12, #2880]
     620: fd4619b7     	ldr	d23, [x13, #3120]
     624: 5fc69a58     	fmul.d	d24, d18, v6[1]
     628: 1e783af7     	fsub	d23, d23, d24
     62c: fd061997     	str	d23, [x12, #3120]
     630: fd4691b8     	ldr	d24, [x13, #3360]
     634: 5fc79259     	fmul.d	d25, d18, v7[0]
     638: 1e793b18     	fsub	d24, d24, d25
     63c: fd069198     	str	d24, [x12, #3360]
     640: fd4709b9     	ldr	d25, [x13, #3600]
     644: 5fc79a5a     	fmul.d	d26, d18, v7[1]
     648: 1e7a3b39     	fsub	d25, d25, d26
     64c: fd070999     	str	d25, [x12, #3600]
     650: fd4781ba     	ldr	d26, [x13, #3840]
     654: 5fd0925b     	fmul.d	d27, d18, v16[0]
     658: 1e7b3b5a     	fsub	d26, d26, d27
     65c: fd07819a     	str	d26, [x12, #3840]
     660: fd47f9bb     	ldr	d27, [x13, #4080]
     664: 5fd09a5c     	fmul.d	d28, d18, v16[1]
     668: 1e7c3b7b     	fsub	d27, d27, d28
     66c: fd07f99b     	str	d27, [x12, #4080]
     670: fd4871bc     	ldr	d28, [x13, #4320]
     674: 5fd1925d     	fmul.d	d29, d18, v17[0]
     678: 1e7d3b9c     	fsub	d28, d28, d29
     67c: fd08719c     	str	d28, [x12, #4320]
     680: fd48e9bd     	ldr	d29, [x13, #4560]
     684: 5fd19a5e     	fmul.d	d30, d18, v17[1]
     688: 1e7e3bbd     	fsub	d29, d29, d30
     68c: fd08e99d     	str	d29, [x12, #4560]
     690: d2800020     	mov	x0, #1
     694: 910004a8     	add	x8, x5, #1
     698: eb05011f     	cmp	x8, x5
     69c: 54003123     	b.lo	0xcc0 <_mech_compact_numeric_5+0xcc0>
     6a0: d2800000     	mov	x0, #0
     6a4: 910004a5     	add	x5, x5, #1
     6a8: 2a090063     	orr	w3, w3, w9
     6ac: aa1503e8     	mov	x8, x21
     6b0: 17fffe6f     	b	0x6c <_mech_compact_numeric_5+0x6c>
     6b4: d37df16e     	lsl	x14, x11, #3
     6b8: 8b0b0d0d     	add	x13, x8, x11, lsl #3
     6bc: 8b0b0eac     	add	x12, x21, x11, lsl #3
     6c0: 3dc001ad     	ldr	q13, [x13]
     6c4: 3dc03dac     	ldr	q12, [x13, #240]
     6c8: 3dc079ab     	ldr	q11, [x13, #480]
     6cc: 3dc0b5aa     	ldr	q10, [x13, #720]
     6d0: 3dc0f1a9     	ldr	q9, [x13, #960]
     6d4: 3dc12da8     	ldr	q8, [x13, #1200]
     6d8: 3dc169bf     	ldr	q31, [x13, #1440]
     6dc: 3dc1a5be     	ldr	q30, [x13, #1680]
     6e0: 3dc1e1bd     	ldr	q29, [x13, #1920]
     6e4: 3dc21dbc     	ldr	q28, [x13, #2160]
     6e8: 3dc259bb     	ldr	q27, [x13, #2400]
     6ec: 3dc295ba     	ldr	q26, [x13, #2640]
     6f0: 3dc2d1b9     	ldr	q25, [x13, #2880]
     6f4: 3dc30db8     	ldr	q24, [x13, #3120]
     6f8: 3dc349b7     	ldr	q23, [x13, #3360]
     6fc: 3dc385b6     	ldr	q22, [x13, #3600]
     700: 3dc3c1b5     	ldr	q21, [x13, #3840]
     704: 3dc3fdb4     	ldr	q20, [x13, #4080]
     708: 3dc439b3     	ldr	q19, [x13, #4320]
     70c: 3dc475b2     	ldr	q18, [x13, #4560]
     710: 4f00e40e     	movi.16b	v14, #0
     714: 4fc091ad     	fmul.2d	v13, v13, v0[0]
     718: 4e6dd5cd     	fadd.2d	v13, v14, v13
     71c: 4fc0998c     	fmul.2d	v12, v12, v0[1]
     720: 4e6cd5ac     	fadd.2d	v12, v13, v12
     724: 4fc1916b     	fmul.2d	v11, v11, v1[0]
     728: 4e6bd58b     	fadd.2d	v11, v12, v11
     72c: 4fc1994a     	fmul.2d	v10, v10, v1[1]
     730: 4e6ad56a     	fadd.2d	v10, v11, v10
     734: 4fc29129     	fmul.2d	v9, v9, v2[0]
     738: 4e69d549     	fadd.2d	v9, v10, v9
     73c: 4fc29908     	fmul.2d	v8, v8, v2[1]
     740: 4e68d528     	fadd.2d	v8, v9, v8
     744: 4fc393ff     	fmul.2d	v31, v31, v3[0]
     748: 4e7fd51f     	fadd.2d	v31, v8, v31
     74c: 4fc39bde     	fmul.2d	v30, v30, v3[1]
     750: 4e7ed7fe     	fadd.2d	v30, v31, v30
     754: 4fc493bd     	fmul.2d	v29, v29, v4[0]
     758: 4e7dd7dd     	fadd.2d	v29, v30, v29
     75c: 4fc49b9c     	fmul.2d	v28, v28, v4[1]
     760: 4e7cd7bc     	fadd.2d	v28, v29, v28
     764: 4fc5937b     	fmul.2d	v27, v27, v5[0]
     768: 4e7bd79b     	fadd.2d	v27, v28, v27
     76c: 4fc59b5a     	fmul.2d	v26, v26, v5[1]
     770: 4e7ad77a     	fadd.2d	v26, v27, v26
     774: 4fc69339     	fmul.2d	v25, v25, v6[0]
     778: 4e79d759     	fadd.2d	v25, v26, v25
     77c: 4fc69b18     	fmul.2d	v24, v24, v6[1]
     780: 4e78d738     	fadd.2d	v24, v25, v24
     784: 4fc792f7     	fmul.2d	v23, v23, v7[0]
     788: 4e77d717     	fadd.2d	v23, v24, v23
     78c: 4fc79ad6     	fmul.2d	v22, v22, v7[1]
     790: 4e76d6f6     	fadd.2d	v22, v23, v22
     794: 4fd092b5     	fmul.2d	v21, v21, v16[0]
     798: 4e75d6d5     	fadd.2d	v21, v22, v21
     79c: 4fd09a94     	fmul.2d	v20, v20, v16[1]
     7a0: 4e74d6b4     	fadd.2d	v20, v21, v20
     7a4: 4fd19273     	fmul.2d	v19, v19, v17[0]
     7a8: 4e73d693     	fadd.2d	v19, v20, v19
     7ac: 4fd19a52     	fmul.2d	v18, v18, v17[1]
     7b0: 4e72d672     	fadd.2d	v18, v19, v18
     7b4: 3cae6952     	str	q18, [x10, x14]
     7b8: 3dc001b3     	ldr	q19, [x13]
     7bc: 4fc09254     	fmul.2d	v20, v18, v0[0]
     7c0: 4ef4d673     	fsub.2d	v19, v19, v20
     7c4: 3d800193     	str	q19, [x12]
     7c8: 3dc03db3     	ldr	q19, [x13, #240]
     7cc: 4fc09a54     	fmul.2d	v20, v18, v0[1]
     7d0: 4ef4d673     	fsub.2d	v19, v19, v20
     7d4: 3d803d93     	str	q19, [x12, #240]
     7d8: 3dc079b3     	ldr	q19, [x13, #480]
     7dc: 4fc19254     	fmul.2d	v20, v18, v1[0]
     7e0: 4ef4d673     	fsub.2d	v19, v19, v20
     7e4: 3d807993     	str	q19, [x12, #480]
     7e8: 3dc0b5b3     	ldr	q19, [x13, #720]
     7ec: 4fc19a54     	fmul.2d	v20, v18, v1[1]
     7f0: 4ef4d673     	fsub.2d	v19, v19, v20
     7f4: 3d80b593     	str	q19, [x12, #720]
     7f8: 3dc0f1b3     	ldr	q19, [x13, #960]
     7fc: 4fc29254     	fmul.2d	v20, v18, v2[0]
     800: 4ef4d673     	fsub.2d	v19, v19, v20
     804: 3d80f193     	str	q19, [x12, #960]
     808: 3dc12db3     	ldr	q19, [x13, #1200]
     80c: 4fc29a54     	fmul.2d	v20, v18, v2[1]
     810: 4ef4d673     	fsub.2d	v19, v19, v20
     814: 3d812d93     	str	q19, [x12, #1200]
     818: 3dc169b3     	ldr	q19, [x13, #1440]
     81c: 4fc39254     	fmul.2d	v20, v18, v3[0]
     820: 4ef4d673     	fsub.2d	v19, v19, v20
     824: 3d816993     	str	q19, [x12, #1440]
     828: 3dc1a5b3     	ldr	q19, [x13, #1680]
     82c: 4fc39a54     	fmul.2d	v20, v18, v3[1]
     830: 4ef4d673     	fsub.2d	v19, v19, v20
     834: 3d81a593     	str	q19, [x12, #1680]
     838: 3dc1e1b3     	ldr	q19, [x13, #1920]
     83c: 4fc49254     	fmul.2d	v20, v18, v4[0]
     840: 4ef4d673     	fsub.2d	v19, v19, v20
     844: 3d81e193     	str	q19, [x12, #1920]
     848: 3dc21db3     	ldr	q19, [x13, #2160]
     84c: 4fc49a54     	fmul.2d	v20, v18, v4[1]
     850: 4ef4d673     	fsub.2d	v19, v19, v20
     854: 3d821d93     	str	q19, [x12, #2160]
     858: 3dc259b3     	ldr	q19, [x13, #2400]
     85c: 4fc59254     	fmul.2d	v20, v18, v5[0]
     860: 4ef4d673     	fsub.2d	v19, v19, v20
     864: 3d825993     	str	q19, [x12, #2400]
     868: 3dc295b3     	ldr	q19, [x13, #2640]
     86c: 4fc59a54     	fmul.2d	v20, v18, v5[1]
     870: 4ef4d673     	fsub.2d	v19, v19, v20
     874: 3d829593     	str	q19, [x12, #2640]
     878: 3dc2d1b3     	ldr	q19, [x13, #2880]
     87c: 4fc69254     	fmul.2d	v20, v18, v6[0]
     880: 4ef4d673     	fsub.2d	v19, v19, v20
     884: 3d82d193     	str	q19, [x12, #2880]
     888: 3dc30db3     	ldr	q19, [x13, #3120]
     88c: 4fc69a54     	fmul.2d	v20, v18, v6[1]
     890: 4ef4d673     	fsub.2d	v19, v19, v20
     894: 3d830d93     	str	q19, [x12, #3120]
     898: 3dc349b3     	ldr	q19, [x13, #3360]
     89c: 4fc79254     	fmul.2d	v20, v18, v7[0]
     8a0: 4ef4d673     	fsub.2d	v19, v19, v20
     8a4: 3d834993     	str	q19, [x12, #3360]
     8a8: 3dc385b3     	ldr	q19, [x13, #3600]
     8ac: 4fc79a54     	fmul.2d	v20, v18, v7[1]
     8b0: 4ef4d673     	fsub.2d	v19, v19, v20
     8b4: 3d838593     	str	q19, [x12, #3600]
     8b8: 3dc3c1b3     	ldr	q19, [x13, #3840]
     8bc: 4fd09254     	fmul.2d	v20, v18, v16[0]
     8c0: 4ef4d673     	fsub.2d	v19, v19, v20
     8c4: 3d83c193     	str	q19, [x12, #3840]
     8c8: 3dc3fdb3     	ldr	q19, [x13, #4080]
     8cc: 4fd09a54     	fmul.2d	v20, v18, v16[1]
     8d0: 4ef4d673     	fsub.2d	v19, v19, v20
     8d4: 3d83fd93     	str	q19, [x12, #4080]
     8d8: 3dc439b3     	ldr	q19, [x13, #4320]
     8dc: 4fd19254     	fmul.2d	v20, v18, v17[0]
     8e0: 4ef4d673     	fsub.2d	v19, v19, v20
     8e4: 3d843993     	str	q19, [x12, #4320]
     8e8: 3dc475b3     	ldr	q19, [x13, #4560]
     8ec: 4fd19a52     	fmul.2d	v18, v18, v17[1]
     8f0: 4ef2d672     	fsub.2d	v18, v19, v18
     8f4: 3d847592     	str	q18, [x12, #4560]
     8f8: 9100096b     	add	x11, x11, #2
     8fc: 17fffed1     	b	0x440 <_mech_compact_numeric_5+0x440>
     900: 8b0b0d14     	add	x20, x8, x11, lsl #3
     904: 8b0b0eb3     	add	x19, x21, x11, lsl #3
     908: 9120028f     	add	x15, x20, #2048
     90c: 9120026e     	add	x14, x19, #2048
     910: 9140068d     	add	x13, x20, #1, lsl #12   ; =4096
     914: 9140066c     	add	x12, x19, #1, lsl #12   ; =4096
     918: ad404e92     	ldp	q18, q19, [x20]
     91c: 4f00e414     	movi.16b	v20, #0
     920: 4fc09252     	fmul.2d	v18, v18, v0[0]
     924: 4e72d692     	fadd.2d	v18, v20, v18
     928: 4fc09273     	fmul.2d	v19, v19, v0[0]
     92c: 4e73d693     	fadd.2d	v19, v20, v19
     930: ad47d295     	ldp	q21, q20, [x20, #240]
     934: 4fc09ab5     	fmul.2d	v21, v21, v0[1]
     938: 4e75d652     	fadd.2d	v18, v18, v21
     93c: 4fc09a94     	fmul.2d	v20, v20, v0[1]
     940: 4e74d673     	fadd.2d	v19, v19, v20
     944: ad4f5295     	ldp	q21, q20, [x20, #480]
     948: 4fc192b5     	fmul.2d	v21, v21, v1[0]
     94c: 4e75d652     	fadd.2d	v18, v18, v21
     950: 4fc19294     	fmul.2d	v20, v20, v1[0]
     954: 4e74d673     	fadd.2d	v19, v19, v20
     958: ad56d295     	ldp	q21, q20, [x20, #720]
     95c: 4fc19ab5     	fmul.2d	v21, v21, v1[1]
     960: 4e75d652     	fadd.2d	v18, v18, v21
     964: 4fc19a94     	fmul.2d	v20, v20, v1[1]
     968: 4e74d673     	fadd.2d	v19, v19, v20
     96c: ad5e5299     	ldp	q25, q20, [x20, #960]
     970: 4fc29335     	fmul.2d	v21, v25, v2[0]
     974: 4e75d652     	fadd.2d	v18, v18, v21
     978: 4fc29294     	fmul.2d	v20, v20, v2[0]
     97c: 4e74d673     	fadd.2d	v19, v19, v20
     980: ad65d1ff     	ldp	q31, q20, [x15, #-848]
     984: 4fc29bf5     	fmul.2d	v21, v31, v2[1]
     988: 4e75d652     	fadd.2d	v18, v18, v21
     98c: 4fc29a94     	fmul.2d	v20, v20, v2[1]
     990: 4e74d673     	fadd.2d	v19, v19, v20
     994: ad6d51f5     	ldp	q21, q20, [x15, #-608]
     998: 4fc392b5     	fmul.2d	v21, v21, v3[0]
     99c: 4e75d652     	fadd.2d	v18, v18, v21
     9a0: 4fc39294     	fmul.2d	v20, v20, v3[0]
     9a4: 4e74d673     	fadd.2d	v19, v19, v20
     9a8: ad74d1f5     	ldp	q21, q20, [x15, #-368]
     9ac: 4fc39ab5     	fmul.2d	v21, v21, v3[1]
     9b0: 4e75d652     	fadd.2d	v18, v18, v21
     9b4: 4fc39a94     	fmul.2d	v20, v20, v3[1]
     9b8: 4e74d673     	fadd.2d	v19, v19, v20
     9bc: ad7c51f5     	ldp	q21, q20, [x15, #-128]
     9c0: 4fc492b5     	fmul.2d	v21, v21, v4[0]
     9c4: 4e75d652     	fadd.2d	v18, v18, v21
     9c8: 4fc49294     	fmul.2d	v20, v20, v4[0]
     9cc: 4e74d673     	fadd.2d	v19, v19, v20
     9d0: ad43d1f5     	ldp	q21, q20, [x15, #112]
     9d4: 4fc49ab5     	fmul.2d	v21, v21, v4[1]
     9d8: 4e75d652     	fadd.2d	v18, v18, v21
     9dc: 4fc49a94     	fmul.2d	v20, v20, v4[1]
     9e0: 4e74d673     	fadd.2d	v19, v19, v20
     9e4: ad4b51f5     	ldp	q21, q20, [x15, #352]
     9e8: 4fc592b5     	fmul.2d	v21, v21, v5[0]
     9ec: 4e75d652     	fadd.2d	v18, v18, v21
     9f0: 4fc59294     	fmul.2d	v20, v20, v5[0]
     9f4: 4e74d673     	fadd.2d	v19, v19, v20
     9f8: ad52d1f5     	ldp	q21, q20, [x15, #592]
     9fc: 4fc59ab5     	fmul.2d	v21, v21, v5[1]
     a00: 4e75d652     	fadd.2d	v18, v18, v21
     a04: 4fc59a94     	fmul.2d	v20, v20, v5[1]
     a08: 4e74d673     	fadd.2d	v19, v19, v20
     a0c: ad5a51f5     	ldp	q21, q20, [x15, #832]
     a10: 4fc692b5     	fmul.2d	v21, v21, v6[0]
     a14: 4e75d652     	fadd.2d	v18, v18, v21
     a18: 4fc69294     	fmul.2d	v20, v20, v6[0]
     a1c: 4e74d673     	fadd.2d	v19, v19, v20
     a20: ad61d1b5     	ldp	q21, q20, [x13, #-976]
     a24: 4fc69ab5     	fmul.2d	v21, v21, v6[1]
     a28: 4e75d652     	fadd.2d	v18, v18, v21
     a2c: 4fc69a94     	fmul.2d	v20, v20, v6[1]
     a30: 4e74d673     	fadd.2d	v19, v19, v20
     a34: ad6951b6     	ldp	q22, q20, [x13, #-736]
     a38: 4fc792d5     	fmul.2d	v21, v22, v7[0]
     a3c: 4e75d652     	fadd.2d	v18, v18, v21
     a40: 4fc79294     	fmul.2d	v20, v20, v7[0]
     a44: 4e74d673     	fadd.2d	v19, v19, v20
     a48: ad70d1bc     	ldp	q28, q20, [x13, #-496]
     a4c: 4fc79b95     	fmul.2d	v21, v28, v7[1]
     a50: 4e75d652     	fadd.2d	v18, v18, v21
     a54: 4fc79a94     	fmul.2d	v20, v20, v7[1]
     a58: 4e74d673     	fadd.2d	v19, v19, v20
     a5c: ad7851b5     	ldp	q21, q20, [x13, #-256]
     a60: 4fd092b5     	fmul.2d	v21, v21, v16[0]
     a64: 4e75d652     	fadd.2d	v18, v18, v21
     a68: 4fd09294     	fmul.2d	v20, v20, v16[0]
     a6c: 4e74d673     	fadd.2d	v19, v19, v20
     a70: ad7fd1b5     	ldp	q21, q20, [x13, #-16]
     a74: 4fd09ab5     	fmul.2d	v21, v21, v16[1]
     a78: 4e75d652     	fadd.2d	v18, v18, v21
     a7c: 4fd09a94     	fmul.2d	v20, v20, v16[1]
     a80: 4e74d673     	fadd.2d	v19, v19, v20
     a84: ad4751b5     	ldp	q21, q20, [x13, #224]
     a88: 4fd192b5     	fmul.2d	v21, v21, v17[0]
     a8c: 4e75d652     	fadd.2d	v18, v18, v21
     a90: 4fd19294     	fmul.2d	v20, v20, v17[0]
     a94: 4e74d673     	fadd.2d	v19, v19, v20
     a98: ad4ed1b5     	ldp	q21, q20, [x13, #464]
     a9c: 4fd19ab5     	fmul.2d	v21, v21, v17[1]
     aa0: 4e75d652     	fadd.2d	v18, v18, v21
     aa4: 4fd19a94     	fmul.2d	v20, v20, v17[1]
     aa8: 4e74d673     	fadd.2d	v19, v19, v20
     aac: 8b0b0d40     	add	x0, x10, x11, lsl #3
     ab0: ad004c12     	stp	q18, q19, [x0]
     ab4: ad405295     	ldp	q21, q20, [x20]
     ab8: 4fc09256     	fmul.2d	v22, v18, v0[0]
     abc: 4ef6d6b5     	fsub.2d	v21, v21, v22
     ac0: 4fc09276     	fmul.2d	v22, v19, v0[0]
     ac4: 4ef6d694     	fsub.2d	v20, v20, v22
     ac8: ad005275     	stp	q21, q20, [x19]
     acc: ad47d295     	ldp	q21, q20, [x20, #240]
     ad0: 4fc09a56     	fmul.2d	v22, v18, v0[1]
     ad4: 4ef6d6b5     	fsub.2d	v21, v21, v22
     ad8: 4fc09a76     	fmul.2d	v22, v19, v0[1]
     adc: 4ef6d694     	fsub.2d	v20, v20, v22
     ae0: ad07d275     	stp	q21, q20, [x19, #240]
     ae4: ad4f5295     	ldp	q21, q20, [x20, #480]
     ae8: 4fc19256     	fmul.2d	v22, v18, v1[0]
     aec: 4ef6d6b5     	fsub.2d	v21, v21, v22
     af0: 4fc19276     	fmul.2d	v22, v19, v1[0]
     af4: 4ef6d694     	fsub.2d	v20, v20, v22
     af8: ad0f5275     	stp	q21, q20, [x19, #480]
     afc: ad56d295     	ldp	q21, q20, [x20, #720]
     b00: 4fc19a56     	fmul.2d	v22, v18, v1[1]
     b04: 4ef6d6b5     	fsub.2d	v21, v21, v22
     b08: 4fc19a76     	fmul.2d	v22, v19, v1[1]
     b0c: 4ef6d694     	fsub.2d	v20, v20, v22
     b10: ad16d275     	stp	q21, q20, [x19, #720]
     b14: ad5e5299     	ldp	q25, q20, [x20, #960]
     b18: 4fc29255     	fmul.2d	v21, v18, v2[0]
     b1c: 4ef5d735     	fsub.2d	v21, v25, v21
     b20: 4fc29276     	fmul.2d	v22, v19, v2[0]
     b24: 4ef6d694     	fsub.2d	v20, v20, v22
     b28: ad1e5275     	stp	q21, q20, [x19, #960]
     b2c: ad65d1f5     	ldp	q21, q20, [x15, #-848]
     b30: 4fc29a56     	fmul.2d	v22, v18, v2[1]
     b34: 4ef6d6b5     	fsub.2d	v21, v21, v22
     b38: 4fc29a76     	fmul.2d	v22, v19, v2[1]
     b3c: 4ef6d694     	fsub.2d	v20, v20, v22
     b40: ad25d1d5     	stp	q21, q20, [x14, #-848]
     b44: ad6d51f5     	ldp	q21, q20, [x15, #-608]
     b48: 4fc39256     	fmul.2d	v22, v18, v3[0]
     b4c: 4ef6d6b5     	fsub.2d	v21, v21, v22
     b50: 4fc39276     	fmul.2d	v22, v19, v3[0]
     b54: 4ef6d694     	fsub.2d	v20, v20, v22
     b58: ad2d51d5     	stp	q21, q20, [x14, #-608]
     b5c: ad74d1f5     	ldp	q21, q20, [x15, #-368]
     b60: 4fc39a56     	fmul.2d	v22, v18, v3[1]
     b64: 4ef6d6b5     	fsub.2d	v21, v21, v22
     b68: 4fc39a76     	fmul.2d	v22, v19, v3[1]
     b6c: 4ef6d694     	fsub.2d	v20, v20, v22
     b70: ad34d1d5     	stp	q21, q20, [x14, #-368]
     b74: ad7c51f5     	ldp	q21, q20, [x15, #-128]
     b78: 4fc49256     	fmul.2d	v22, v18, v4[0]
     b7c: 4ef6d6b5     	fsub.2d	v21, v21, v22
     b80: 4fc49276     	fmul.2d	v22, v19, v4[0]
     b84: 4ef6d694     	fsub.2d	v20, v20, v22
     b88: ad3c51d5     	stp	q21, q20, [x14, #-128]
     b8c: ad43d1f5     	ldp	q21, q20, [x15, #112]
     b90: 4fc49a56     	fmul.2d	v22, v18, v4[1]
     b94: 4ef6d6b5     	fsub.2d	v21, v21, v22
     b98: 4fc49a76     	fmul.2d	v22, v19, v4[1]
     b9c: 4ef6d694     	fsub.2d	v20, v20, v22
     ba0: ad03d1d5     	stp	q21, q20, [x14, #112]
     ba4: ad4b51f5     	ldp	q21, q20, [x15, #352]
     ba8: 4fc59256     	fmul.2d	v22, v18, v5[0]
     bac: 4ef6d6b5     	fsub.2d	v21, v21, v22
     bb0: 4fc59276     	fmul.2d	v22, v19, v5[0]
     bb4: 4ef6d694     	fsub.2d	v20, v20, v22
     bb8: ad0b51d5     	stp	q21, q20, [x14, #352]
     bbc: ad52d1f5     	ldp	q21, q20, [x15, #592]
     bc0: 4fc59a56     	fmul.2d	v22, v18, v5[1]
     bc4: 4ef6d6b5     	fsub.2d	v21, v21, v22
     bc8: 4fc59a76     	fmul.2d	v22, v19, v5[1]
     bcc: 4ef6d694     	fsub.2d	v20, v20, v22
     bd0: ad12d1d5     	stp	q21, q20, [x14, #592]
     bd4: ad5a51f5     	ldp	q21, q20, [x15, #832]
     bd8: 4fc69256     	fmul.2d	v22, v18, v6[0]
     bdc: 4ef6d6b5     	fsub.2d	v21, v21, v22
     be0: 4fc69276     	fmul.2d	v22, v19, v6[0]
     be4: 4ef6d694     	fsub.2d	v20, v20, v22
     be8: ad1a51d5     	stp	q21, q20, [x14, #832]
     bec: ad61d1b9     	ldp	q25, q20, [x13, #-976]
     bf0: 4fc69a55     	fmul.2d	v21, v18, v6[1]
     bf4: 4ef5d735     	fsub.2d	v21, v25, v21
     bf8: 4fc69a76     	fmul.2d	v22, v19, v6[1]
     bfc: 4ef6d694     	fsub.2d	v20, v20, v22
     c00: ad21d195     	stp	q21, q20, [x12, #-976]
     c04: ad6951b5     	ldp	q21, q20, [x13, #-736]
     c08: 4fc79256     	fmul.2d	v22, v18, v7[0]
     c0c: 4ef6d6b5     	fsub.2d	v21, v21, v22
     c10: 4fc79276     	fmul.2d	v22, v19, v7[0]
     c14: 4ef6d694     	fsub.2d	v20, v20, v22
     c18: ad295195     	stp	q21, q20, [x12, #-736]
     c1c: ad70d1b5     	ldp	q21, q20, [x13, #-496]
     c20: 4fc79a56     	fmul.2d	v22, v18, v7[1]
     c24: 4ef6d6b5     	fsub.2d	v21, v21, v22
     c28: 4fc79a76     	fmul.2d	v22, v19, v7[1]
     c2c: 4ef6d694     	fsub.2d	v20, v20, v22
     c30: ad30d195     	stp	q21, q20, [x12, #-496]
     c34: ad7851b5     	ldp	q21, q20, [x13, #-256]
     c38: 4fd09256     	fmul.2d	v22, v18, v16[0]
     c3c: 4ef6d6b5     	fsub.2d	v21, v21, v22
     c40: 4fd09276     	fmul.2d	v22, v19, v16[0]
     c44: 4ef6d694     	fsub.2d	v20, v20, v22
     c48: ad385195     	stp	q21, q20, [x12, #-256]
     c4c: ad7fd1b5     	ldp	q21, q20, [x13, #-16]
     c50: 4fd09a56     	fmul.2d	v22, v18, v16[1]
     c54: 4ef6d6b5     	fsub.2d	v21, v21, v22
     c58: 4fd09a76     	fmul.2d	v22, v19, v16[1]
     c5c: 4ef6d694     	fsub.2d	v20, v20, v22
     c60: ad3fd195     	stp	q21, q20, [x12, #-16]
     c64: ad4751b5     	ldp	q21, q20, [x13, #224]
     c68: 4fd19256     	fmul.2d	v22, v18, v17[0]
     c6c: 4ef6d6b5     	fsub.2d	v21, v21, v22
     c70: 4fd19276     	fmul.2d	v22, v19, v17[0]
     c74: 4ef6d694     	fsub.2d	v20, v20, v22
     c78: ad075195     	stp	q21, q20, [x12, #224]
     c7c: ad4ed5b4     	ldp	q20, q21, [x13, #464]
     c80: 4fd19a56     	fmul.2d	v22, v18, v17[1]
     c84: 4ef6d696     	fsub.2d	v22, v20, v22
     c88: 4fd19a77     	fmul.2d	v23, v19, v17[1]
     c8c: 4ef7d6b5     	fsub.2d	v21, v21, v23
     c90: ad0ed596     	stp	q22, q21, [x12, #464]
     c94: 9100116b     	add	x11, x11, #4
     c98: 17fffde8     	b	0x438 <_mech_compact_numeric_5+0x438>
     c9c: d28000a0     	mov	x0, #5
     ca0: f9000040     	str	x0, [x2]
     ca4: 52926060     	mov	w0, #37635
     ca8: 72a00020     	movk	w0, #1, lsl #16
     cac: 14000007     	b	0xcc8 <_mech_compact_numeric_5+0xcc8>
     cb0: d2801c40     	mov	x0, #226
     cb4: f9000040     	str	x0, [x2]
     cb8: d2800080     	mov	x0, #4
     cbc: 14000003     	b	0xcc8 <_mech_compact_numeric_5+0xcc8>
     cc0: d2801a21     	mov	x1, #209
     cc4: f9000041     	str	x1, [x2]
     cc8: f9400041     	ldr	x1, [x2]
     ccc: 9107c3ff     	add	sp, sp, #496
     cd0: 6cc127e8     	ldp	d8, d9, [sp], #16
     cd4: 6cc12fea     	ldp	d10, d11, [sp], #16
     cd8: 6cc137ec     	ldp	d12, d13, [sp], #16
     cdc: 6cc13fee     	ldp	d14, d15, [sp], #16
     ce0: a8c153f3     	ldp	x19, x20, [sp], #16
     ce4: f84107f5     	ldr	x21, [sp], #16
     ce8: a8c17bfd     	ldp	x29, x30, [sp], #16
     cec: d65f0fff     	retab
		...
