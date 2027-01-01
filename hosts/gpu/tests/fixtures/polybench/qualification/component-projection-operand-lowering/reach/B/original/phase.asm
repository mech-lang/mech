
/private/tmp/mech-polybench-optimization/admitted-projection-operand-lowering/qualified/entry/gramschmidt/original/entry.o:	file format mach-o arm64

Disassembly of section __TEXT,__text:

0000000000000000 <_mech_compact_numeric_5>:
       0: d503237f     	pacibsp
       4: a9bf7bfd     	stp	x29, x30, [sp, #-16]!
       8: 910003fd     	mov	x29, sp
       c: f81f0ffa     	str	x26, [sp, #-16]!
      10: fc1f0fee     	str	d14, [sp, #-16]!
      14: 6dbf37ec     	stp	d12, d13, [sp, #-16]!
      18: 6dbf2fea     	stp	d10, d11, [sp, #-16]!
      1c: 6dbf27e8     	stp	d8, d9, [sp, #-16]!
      20: d107c3ff     	sub	sp, sp, #496
      24: f9403823     	ldr	x3, [x1, #112]
      28: f940002a     	ldr	x10, [x1]
      2c: f940042d     	ldr	x13, [x1, #8]
      30: f9400820     	ldr	x0, [x1, #16]
      34: f9400c20     	ldr	x0, [x1, #24]
      38: f9401020     	ldr	x0, [x1, #32]
      3c: f9401424     	ldr	x4, [x1, #40]
      40: f9401820     	ldr	x0, [x1, #48]
      44: f9401c20     	ldr	x0, [x1, #56]
      48: f9402020     	ldr	x0, [x1, #64]
      4c: f9402425     	ldr	x5, [x1, #72]
      50: f9402820     	ldr	x0, [x1, #80]
      54: f9402c20     	ldr	x0, [x1, #88]
      58: f9403020     	ldr	x0, [x1, #96]
      5c: f9403420     	ldr	x0, [x1, #104]
      60: f9403c26     	ldr	x6, [x1, #120]
      64: 5280001a     	mov	w26, #0
      68: f100001f     	cmp	x0, #0
      6c: 54000080     	b.eq	0x7c <_mech_compact_numeric_5+0x7c>
      70: f100041f     	cmp	x0, #1
      74: 540068e1     	b.ne	0xd90 <_mech_compact_numeric_5+0xd90>
      78: 14000003     	b	0x84 <_mech_compact_numeric_5+0x84>
      7c: eb03015f     	cmp	x10, x3
      80: 540003c9     	b.ls	0xf8 <_mech_compact_numeric_5+0xf8>
      84: f9404024     	ldr	x4, [x1, #128]
      88: f100009f     	cmp	x4, #0
      8c: 9a9f17e5     	cset	x5, eq
      90: 0a050345     	and	w5, w26, w5
      94: 53001ca5     	uxtb	w5, w5
      98: b40001a5     	cbz	x5, 0xcc <_mech_compact_numeric_5+0xcc>
      9c: d2802589     	mov	x9, #300
      a0: d2effe06     	mov	x6, #9218868437227405312
      a4: 4e080cd0     	dup.2d	v16, x6
      a8: 3dc001b1     	ldr	q17, [x13]
      ac: 4e301e31     	and.16b	v17, v17, v16
      b0: 6ef08e31     	cmeq.2d	v17, v17, v16
      b4: 6eb1a627     	umaxp.4s	v7, v17, v17
      b8: 4e083cea     	mov.d	x10, v7[0]
      bc: b500660a     	cbnz	x10, 0xd7c <_mech_compact_numeric_5+0xd7c>
      c0: d1000529     	sub	x9, x9, #1
      c4: 910041ad     	add	x13, x13, #16
      c8: b5ffff09     	cbnz	x9, 0xa8 <_mech_compact_numeric_5+0xa8>
      cc: 52926080     	mov	w0, #37636
      d0: 72a00020     	movk	w0, #1, lsl #16
      d4: d2801d21     	mov	x1, #233
      d8: 9107c3ff     	add	sp, sp, #496
      dc: 6cc127e8     	ldp	d8, d9, [sp], #16
      e0: 6cc12fea     	ldp	d10, d11, [sp], #16
      e4: 6cc137ec     	ldp	d12, d13, [sp], #16
      e8: fc4107ee     	ldr	d14, [sp], #16
      ec: f84107fa     	ldr	x26, [sp], #16
      f0: a8c17bfd     	ldp	x29, x30, [sp], #16
      f4: d65f0fff     	retab
      f8: d100054f     	sub	x15, x10, #1
      fc: f10079ff     	cmp	x15, #30
     100: 540063e2     	b.hs	0xd7c <_mech_compact_numeric_5+0xd7c>
     104: d1000547     	sub	x7, x10, #1
     108: 8b070cc8     	add	x8, x6, x7, lsl #3
     10c: fd400105     	ldr	d5, [x8]
     110: fd407904     	ldr	d4, [x8, #240]
     114: fd40f103     	ldr	d3, [x8, #480]
     118: fd416902     	ldr	d2, [x8, #720]
     11c: fd41e101     	ldr	d1, [x8, #960]
     120: fd425900     	ldr	d0, [x8, #1200]
     124: fd42d11f     	ldr	d31, [x8, #1440]
     128: fd43491e     	ldr	d30, [x8, #1680]
     12c: fd43c11d     	ldr	d29, [x8, #1920]
     130: fd44391c     	ldr	d28, [x8, #2160]
     134: fd44b11b     	ldr	d27, [x8, #2400]
     138: fd45291a     	ldr	d26, [x8, #2640]
     13c: fd45a119     	ldr	d25, [x8, #2880]
     140: fd461918     	ldr	d24, [x8, #3120]
     144: fd469117     	ldr	d23, [x8, #3360]
     148: fd470916     	ldr	d22, [x8, #3600]
     14c: fd478115     	ldr	d21, [x8, #3840]
     150: fd47f914     	ldr	d20, [x8, #4080]
     154: fd487113     	ldr	d19, [x8, #4320]
     158: fd48e912     	ldr	d18, [x8, #4560]
     15c: 0f000406     	movi.2s	v6, #0
     160: 1e6508a5     	fmul	d5, d5, d5
     164: 1e6528c5     	fadd	d5, d6, d5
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
     200: 4e083e40     	mov.d	x0, v18[0]
     204: 924c2800     	and	x0, x0, #0x7ff0000000000000
     208: d2effe09     	mov	x9, #9218868437227405312
     20c: eb09001f     	cmp	x0, x9
     210: 54005b60     	b.eq	0xd7c <_mech_compact_numeric_5+0xd7c>
     214: 8b070ca9     	add	x9, x5, x7, lsl #3
     218: f10079ff     	cmp	x15, #30
     21c: 54005b02     	b.hs	0xd7c <_mech_compact_numeric_5+0xd7c>
     220: fd40011f     	ldr	d31, [x8]
     224: fd40791e     	ldr	d30, [x8, #240]
     228: 1e6043fd     	fmov	d29, d31
     22c: 6e1807dd     	mov.d	v29[1], v30[0]
     230: 1e61c25f     	fsqrt	d31, d18
     234: 4e0807f0     	dup.2d	v16, v31[0]
     238: 6e70ffbe     	fdiv.2d	v30, v29, v16
     23c: fd00013e     	str	d30, [x9]
     240: 5e1807c0     	mov	d0, v30[1]
     244: fd007920     	str	d0, [x9, #240]
     248: fd40f101     	ldr	d1, [x8, #480]
     24c: fd416900     	ldr	d0, [x8, #720]
     250: 1e604021     	fmov	d1, d1
     254: 6e180401     	mov.d	v1[1], v0[0]
     258: 6e70fc20     	fdiv.2d	v0, v1, v16
     25c: fd00f120     	str	d0, [x9, #480]
     260: 5e180401     	mov	d1, v0[1]
     264: fd016921     	str	d1, [x9, #720]
     268: fd41e102     	ldr	d2, [x8, #960]
     26c: fd425901     	ldr	d1, [x8, #1200]
     270: 1e604042     	fmov	d2, d2
     274: 6e180422     	mov.d	v2[1], v1[0]
     278: 6e70fc41     	fdiv.2d	v1, v2, v16
     27c: fd01e121     	str	d1, [x9, #960]
     280: 5e180422     	mov	d2, v1[1]
     284: fd025922     	str	d2, [x9, #1200]
     288: fd42d103     	ldr	d3, [x8, #1440]
     28c: fd434902     	ldr	d2, [x8, #1680]
     290: 1e604063     	fmov	d3, d3
     294: 6e180443     	mov.d	v3[1], v2[0]
     298: 6e70fc62     	fdiv.2d	v2, v3, v16
     29c: fd02d122     	str	d2, [x9, #1440]
     2a0: 5e180443     	mov	d3, v2[1]
     2a4: fd034923     	str	d3, [x9, #1680]
     2a8: fd43c104     	ldr	d4, [x8, #1920]
     2ac: fd443903     	ldr	d3, [x8, #2160]
     2b0: 1e604084     	fmov	d4, d4
     2b4: 6e180464     	mov.d	v4[1], v3[0]
     2b8: 6e70fc83     	fdiv.2d	v3, v4, v16
     2bc: fd03c123     	str	d3, [x9, #1920]
     2c0: 5e180464     	mov	d4, v3[1]
     2c4: fd043924     	str	d4, [x9, #2160]
     2c8: fd44b105     	ldr	d5, [x8, #2400]
     2cc: fd452904     	ldr	d4, [x8, #2640]
     2d0: 1e6040a5     	fmov	d5, d5
     2d4: 6e180485     	mov.d	v5[1], v4[0]
     2d8: 6e70fca4     	fdiv.2d	v4, v5, v16
     2dc: fd04b124     	str	d4, [x9, #2400]
     2e0: 5e180485     	mov	d5, v4[1]
     2e4: fd052925     	str	d5, [x9, #2640]
     2e8: fd45a106     	ldr	d6, [x8, #2880]
     2ec: fd461905     	ldr	d5, [x8, #3120]
     2f0: 1e6040c6     	fmov	d6, d6
     2f4: 6e1804a6     	mov.d	v6[1], v5[0]
     2f8: 6e70fcc5     	fdiv.2d	v5, v6, v16
     2fc: fd05a125     	str	d5, [x9, #2880]
     300: 5e1804a6     	mov	d6, v5[1]
     304: fd061926     	str	d6, [x9, #3120]
     308: fd469107     	ldr	d7, [x8, #3360]
     30c: fd470906     	ldr	d6, [x8, #3600]
     310: 1e6040e7     	fmov	d7, d7
     314: 6e1804c7     	mov.d	v7[1], v6[0]
     318: 6e70fce6     	fdiv.2d	v6, v7, v16
     31c: fd069126     	str	d6, [x9, #3360]
     320: 5e1804c7     	mov	d7, v6[1]
     324: fd070927     	str	d7, [x9, #3600]
     328: fd478111     	ldr	d17, [x8, #3840]
     32c: fd47f907     	ldr	d7, [x8, #4080]
     330: 1e604231     	fmov	d17, d17
     334: 6e1804f1     	mov.d	v17[1], v7[0]
     338: 6e70fe27     	fdiv.2d	v7, v17, v16
     33c: fd078127     	str	d7, [x9, #3840]
     340: 5e1804f1     	mov	d17, v7[1]
     344: fd07f931     	str	d17, [x9, #4080]
     348: fd487112     	ldr	d18, [x8, #4320]
     34c: fd48e911     	ldr	d17, [x8, #4560]
     350: 1e604252     	fmov	d18, d18
     354: 6e180632     	mov.d	v18[1], v17[0]
     358: 6e70fe50     	fdiv.2d	v16, v18, v16
     35c: fd087130     	str	d16, [x9, #4320]
     360: 5e180611     	mov	d17, v16[1]
     364: fd08e931     	str	d17, [x9, #4560]
     368: 4f00e412     	movi.16b	v18, #0
     36c: d2effe00     	mov	x0, #9218868437227405312
     370: 4e080c11     	dup.2d	v17, x0
     374: 4e311fd3     	and.16b	v19, v30, v17
     378: 6ef18e73     	cmeq.2d	v19, v19, v17
     37c: 4eb31e52     	orr.16b	v18, v18, v19
     380: 4e311c13     	and.16b	v19, v0, v17
     384: 6ef18e73     	cmeq.2d	v19, v19, v17
     388: 4eb31e52     	orr.16b	v18, v18, v19
     38c: 4e311c33     	and.16b	v19, v1, v17
     390: 6ef18e73     	cmeq.2d	v19, v19, v17
     394: 4eb31e52     	orr.16b	v18, v18, v19
     398: 4e311c53     	and.16b	v19, v2, v17
     39c: 6ef18e73     	cmeq.2d	v19, v19, v17
     3a0: 4eb31e52     	orr.16b	v18, v18, v19
     3a4: 4e311c73     	and.16b	v19, v3, v17
     3a8: 6ef18e73     	cmeq.2d	v19, v19, v17
     3ac: 4eb31e52     	orr.16b	v18, v18, v19
     3b0: 4e311c93     	and.16b	v19, v4, v17
     3b4: 6ef18e73     	cmeq.2d	v19, v19, v17
     3b8: 4eb31e52     	orr.16b	v18, v18, v19
     3bc: 4e311cb3     	and.16b	v19, v5, v17
     3c0: 6ef18e73     	cmeq.2d	v19, v19, v17
     3c4: 4eb31e52     	orr.16b	v18, v18, v19
     3c8: 4e311cd3     	and.16b	v19, v6, v17
     3cc: 6ef18e73     	cmeq.2d	v19, v19, v17
     3d0: 4eb31e52     	orr.16b	v18, v18, v19
     3d4: 4e311cf3     	and.16b	v19, v7, v17
     3d8: 6ef18e73     	cmeq.2d	v19, v19, v17
     3dc: 4eb31e52     	orr.16b	v18, v18, v19
     3e0: 4e311e13     	and.16b	v19, v16, v17
     3e4: 6ef18e71     	cmeq.2d	v17, v19, v17
     3e8: 4eb11e51     	orr.16b	v17, v18, v17
     3ec: 6eb1a631     	umaxp.4s	v17, v17, v17
     3f0: 4e083e20     	mov.d	x0, v17[0]
     3f4: b5004c40     	cbnz	x0, 0xd7c <_mech_compact_numeric_5+0xd7c>
     3f8: 4e083fe0     	mov.d	x0, v31[0]
     3fc: 924c2800     	and	x0, x0, #0x7ff0000000000000
     400: d2effe08     	mov	x8, #9218868437227405312
     404: eb08001f     	cmp	x0, x8
     408: 54004ba0     	b.eq	0xd7c <_mech_compact_numeric_5+0xd7c>
     40c: d2801e00     	mov	x0, #240
     410: d1000548     	sub	x8, x10, #1
     414: 9b001108     	madd	x8, x8, x0, x4
     418: fc27791f     	str	d31, [x8, x7, lsl #3]
     41c: f100795f     	cmp	x10, #30
     420: 9a9f27e7     	cset	x7, lo
     424: f100795f     	cmp	x10, #30
     428: 54001302     	b.hs	0x688 <_mech_compact_numeric_5+0x688>
     42c: aa0a03e9     	mov	x9, x10
     430: f1006d3f     	cmp	x9, #27
     434: 54002623     	b.lo	0x8f8 <_mech_compact_numeric_5+0x8f8>
     438: f100753f     	cmp	x9, #29
     43c: 54001383     	b.lo	0x6ac <_mech_compact_numeric_5+0x6ac>
     440: f100793f     	cmp	x9, #30
     444: 54001222     	b.hs	0x688 <_mech_compact_numeric_5+0x688>
     448: 8b090ccb     	add	x11, x6, x9, lsl #3
     44c: 8b090da6     	add	x6, x13, x9, lsl #3
     450: fd40016d     	ldr	d13, [x11]
     454: fd40796c     	ldr	d12, [x11, #240]
     458: fd40f16b     	ldr	d11, [x11, #480]
     45c: fd41696a     	ldr	d10, [x11, #720]
     460: fd41e169     	ldr	d9, [x11, #960]
     464: fd425968     	ldr	d8, [x11, #1200]
     468: fd42d17f     	ldr	d31, [x11, #1440]
     46c: fd43497d     	ldr	d29, [x11, #1680]
     470: fd43c17c     	ldr	d28, [x11, #1920]
     474: fd44397b     	ldr	d27, [x11, #2160]
     478: fd44b17a     	ldr	d26, [x11, #2400]
     47c: fd452979     	ldr	d25, [x11, #2640]
     480: fd45a178     	ldr	d24, [x11, #2880]
     484: fd461977     	ldr	d23, [x11, #3120]
     488: fd469176     	ldr	d22, [x11, #3360]
     48c: fd470975     	ldr	d21, [x11, #3600]
     490: fd478174     	ldr	d20, [x11, #3840]
     494: fd47f973     	ldr	d19, [x11, #4080]
     498: fd487172     	ldr	d18, [x11, #4320]
     49c: fd48e971     	ldr	d17, [x11, #4560]
     4a0: 5fde91ad     	fmul.d	d13, d13, v30[0]
     4a4: 0f00040e     	movi.2s	v14, #0
     4a8: 1e6d29cd     	fadd	d13, d14, d13
     4ac: 5fde998c     	fmul.d	d12, d12, v30[1]
     4b0: 1e6c29ac     	fadd	d12, d13, d12
     4b4: 5fc0916b     	fmul.d	d11, d11, v0[0]
     4b8: 1e6b298b     	fadd	d11, d12, d11
     4bc: 5fc0994a     	fmul.d	d10, d10, v0[1]
     4c0: 1e6a296a     	fadd	d10, d11, d10
     4c4: 5fc19129     	fmul.d	d9, d9, v1[0]
     4c8: 1e692949     	fadd	d9, d10, d9
     4cc: 5fc19908     	fmul.d	d8, d8, v1[1]
     4d0: 1e682928     	fadd	d8, d9, d8
     4d4: 5fc293ff     	fmul.d	d31, d31, v2[0]
     4d8: 1e7f291f     	fadd	d31, d8, d31
     4dc: 5fc29bbd     	fmul.d	d29, d29, v2[1]
     4e0: 1e7d2bfd     	fadd	d29, d31, d29
     4e4: 5fc3939c     	fmul.d	d28, d28, v3[0]
     4e8: 1e7c2bbc     	fadd	d28, d29, d28
     4ec: 5fc39b7b     	fmul.d	d27, d27, v3[1]
     4f0: 1e7b2b9b     	fadd	d27, d28, d27
     4f4: 5fc4935a     	fmul.d	d26, d26, v4[0]
     4f8: 1e7a2b7a     	fadd	d26, d27, d26
     4fc: 5fc49b39     	fmul.d	d25, d25, v4[1]
     500: 1e792b59     	fadd	d25, d26, d25
     504: 5fc59318     	fmul.d	d24, d24, v5[0]
     508: 1e782b38     	fadd	d24, d25, d24
     50c: 5fc59af7     	fmul.d	d23, d23, v5[1]
     510: 1e772b17     	fadd	d23, d24, d23
     514: 5fc692d6     	fmul.d	d22, d22, v6[0]
     518: 1e762af6     	fadd	d22, d23, d22
     51c: 5fc69ab5     	fmul.d	d21, d21, v6[1]
     520: 1e752ad5     	fadd	d21, d22, d21
     524: 5fc79294     	fmul.d	d20, d20, v7[0]
     528: 1e742ab4     	fadd	d20, d21, d20
     52c: 5fc79a73     	fmul.d	d19, d19, v7[1]
     530: 1e732a93     	fadd	d19, d20, d19
     534: 5fd09252     	fmul.d	d18, d18, v16[0]
     538: 1e722a72     	fadd	d18, d19, d18
     53c: 5fd09a31     	fmul.d	d17, d17, v16[1]
     540: 1e712a51     	fadd	d17, d18, d17
     544: fc297911     	str	d17, [x8, x9, lsl #3]
     548: fd400172     	ldr	d18, [x11]
     54c: 5fde9233     	fmul.d	d19, d17, v30[0]
     550: 1e733a52     	fsub	d18, d18, d19
     554: fd0000d2     	str	d18, [x6]
     558: fd407972     	ldr	d18, [x11, #240]
     55c: 5fde9a33     	fmul.d	d19, d17, v30[1]
     560: 1e733a52     	fsub	d18, d18, d19
     564: fd0078d2     	str	d18, [x6, #240]
     568: fd40f172     	ldr	d18, [x11, #480]
     56c: 5fc09233     	fmul.d	d19, d17, v0[0]
     570: 1e733a52     	fsub	d18, d18, d19
     574: fd00f0d2     	str	d18, [x6, #480]
     578: fd416972     	ldr	d18, [x11, #720]
     57c: 5fc09a33     	fmul.d	d19, d17, v0[1]
     580: 1e733a52     	fsub	d18, d18, d19
     584: fd0168d2     	str	d18, [x6, #720]
     588: fd41e172     	ldr	d18, [x11, #960]
     58c: 5fc19233     	fmul.d	d19, d17, v1[0]
     590: 1e733a52     	fsub	d18, d18, d19
     594: fd01e0d2     	str	d18, [x6, #960]
     598: fd425972     	ldr	d18, [x11, #1200]
     59c: 5fc19a33     	fmul.d	d19, d17, v1[1]
     5a0: 1e733a52     	fsub	d18, d18, d19
     5a4: fd0258d2     	str	d18, [x6, #1200]
     5a8: fd42d172     	ldr	d18, [x11, #1440]
     5ac: 5fc29233     	fmul.d	d19, d17, v2[0]
     5b0: 1e733a52     	fsub	d18, d18, d19
     5b4: fd02d0d2     	str	d18, [x6, #1440]
     5b8: fd434972     	ldr	d18, [x11, #1680]
     5bc: 5fc29a33     	fmul.d	d19, d17, v2[1]
     5c0: 1e733a52     	fsub	d18, d18, d19
     5c4: fd0348d2     	str	d18, [x6, #1680]
     5c8: fd43c172     	ldr	d18, [x11, #1920]
     5cc: 5fc39233     	fmul.d	d19, d17, v3[0]
     5d0: 1e733a52     	fsub	d18, d18, d19
     5d4: fd03c0d2     	str	d18, [x6, #1920]
     5d8: fd443972     	ldr	d18, [x11, #2160]
     5dc: 5fc39a33     	fmul.d	d19, d17, v3[1]
     5e0: 1e733a52     	fsub	d18, d18, d19
     5e4: fd0438d2     	str	d18, [x6, #2160]
     5e8: fd44b172     	ldr	d18, [x11, #2400]
     5ec: 5fc49233     	fmul.d	d19, d17, v4[0]
     5f0: 1e733a52     	fsub	d18, d18, d19
     5f4: fd04b0d2     	str	d18, [x6, #2400]
     5f8: fd452972     	ldr	d18, [x11, #2640]
     5fc: 5fc49a33     	fmul.d	d19, d17, v4[1]
     600: 1e733a52     	fsub	d18, d18, d19
     604: fd0528d2     	str	d18, [x6, #2640]
     608: fd45a173     	ldr	d19, [x11, #2880]
     60c: 5fc59234     	fmul.d	d20, d17, v5[0]
     610: 1e743a73     	fsub	d19, d19, d20
     614: fd05a0d3     	str	d19, [x6, #2880]
     618: fd461974     	ldr	d20, [x11, #3120]
     61c: 5fc59a35     	fmul.d	d21, d17, v5[1]
     620: 1e753a94     	fsub	d20, d20, d21
     624: fd0618d4     	str	d20, [x6, #3120]
     628: fd469175     	ldr	d21, [x11, #3360]
     62c: 5fc69236     	fmul.d	d22, d17, v6[0]
     630: 1e763ab5     	fsub	d21, d21, d22
     634: fd0690d5     	str	d21, [x6, #3360]
     638: fd470976     	ldr	d22, [x11, #3600]
     63c: 5fc69a37     	fmul.d	d23, d17, v6[1]
     640: 1e773ad6     	fsub	d22, d22, d23
     644: fd0708d6     	str	d22, [x6, #3600]
     648: fd478177     	ldr	d23, [x11, #3840]
     64c: 5fc79238     	fmul.d	d24, d17, v7[0]
     650: 1e783af7     	fsub	d23, d23, d24
     654: fd0780d7     	str	d23, [x6, #3840]
     658: fd47f978     	ldr	d24, [x11, #4080]
     65c: 5fc79a39     	fmul.d	d25, d17, v7[1]
     660: 1e793b18     	fsub	d24, d24, d25
     664: fd07f8d8     	str	d24, [x6, #4080]
     668: fd487179     	ldr	d25, [x11, #4320]
     66c: 5fd0923a     	fmul.d	d26, d17, v16[0]
     670: 1e7a3b39     	fsub	d25, d25, d26
     674: fd0870d9     	str	d25, [x6, #4320]
     678: fd48e97a     	ldr	d26, [x11, #4560]
     67c: 5fd09a3b     	fmul.d	d27, d17, v16[1]
     680: 1e7b3b5a     	fsub	d26, d26, d27
     684: fd08e8da     	str	d26, [x6, #4560]
     688: d2800020     	mov	x0, #1
     68c: 91000546     	add	x6, x10, #1
     690: eb0a00df     	cmp	x6, x10
     694: 54003863     	b.lo	0xda0 <_mech_compact_numeric_5+0xda0>
     698: d2800000     	mov	x0, #0
     69c: 9100054a     	add	x10, x10, #1
     6a0: 2a07035a     	orr	w26, w26, w7
     6a4: aa0d03e6     	mov	x6, x13
     6a8: 17fffe70     	b	0x68 <_mech_compact_numeric_5+0x68>
     6ac: d37df12e     	lsl	x14, x9, #3
     6b0: 8b090ccc     	add	x12, x6, x9, lsl #3
     6b4: 8b090dab     	add	x11, x13, x9, lsl #3
     6b8: 3dc0018d     	ldr	q13, [x12]
     6bc: 3dc03d8c     	ldr	q12, [x12, #240]
     6c0: 3dc0798b     	ldr	q11, [x12, #480]
     6c4: 3dc0b58a     	ldr	q10, [x12, #720]
     6c8: 3dc0f189     	ldr	q9, [x12, #960]
     6cc: 3dc12d88     	ldr	q8, [x12, #1200]
     6d0: 3dc1699f     	ldr	q31, [x12, #1440]
     6d4: 3dc1a59d     	ldr	q29, [x12, #1680]
     6d8: 3dc1e19c     	ldr	q28, [x12, #1920]
     6dc: 3dc21d9b     	ldr	q27, [x12, #2160]
     6e0: 3dc2599a     	ldr	q26, [x12, #2400]
     6e4: 3dc29599     	ldr	q25, [x12, #2640]
     6e8: 3dc2d198     	ldr	q24, [x12, #2880]
     6ec: 3dc30d97     	ldr	q23, [x12, #3120]
     6f0: 3dc34996     	ldr	q22, [x12, #3360]
     6f4: 3dc38595     	ldr	q21, [x12, #3600]
     6f8: 3dc3c194     	ldr	q20, [x12, #3840]
     6fc: 3dc3fd93     	ldr	q19, [x12, #4080]
     700: 3dc43992     	ldr	q18, [x12, #4320]
     704: 3dc47591     	ldr	q17, [x12, #4560]
     708: 4f00e40e     	movi.16b	v14, #0
     70c: 4fde91ad     	fmul.2d	v13, v13, v30[0]
     710: 4e6dd5cd     	fadd.2d	v13, v14, v13
     714: 4fde998c     	fmul.2d	v12, v12, v30[1]
     718: 4e6cd5ac     	fadd.2d	v12, v13, v12
     71c: 4fc0916b     	fmul.2d	v11, v11, v0[0]
     720: 4e6bd58b     	fadd.2d	v11, v12, v11
     724: 4fc0994a     	fmul.2d	v10, v10, v0[1]
     728: 4e6ad56a     	fadd.2d	v10, v11, v10
     72c: 4fc19129     	fmul.2d	v9, v9, v1[0]
     730: 4e69d549     	fadd.2d	v9, v10, v9
     734: 4fc19908     	fmul.2d	v8, v8, v1[1]
     738: 4e68d528     	fadd.2d	v8, v9, v8
     73c: 4fc293ff     	fmul.2d	v31, v31, v2[0]
     740: 4e7fd51f     	fadd.2d	v31, v8, v31
     744: 4fc29bbd     	fmul.2d	v29, v29, v2[1]
     748: 4e7dd7fd     	fadd.2d	v29, v31, v29
     74c: 4fc3939c     	fmul.2d	v28, v28, v3[0]
     750: 4e7cd7bc     	fadd.2d	v28, v29, v28
     754: 4fc39b7b     	fmul.2d	v27, v27, v3[1]
     758: 4e7bd79b     	fadd.2d	v27, v28, v27
     75c: 4fc4935a     	fmul.2d	v26, v26, v4[0]
     760: 4e7ad77a     	fadd.2d	v26, v27, v26
     764: 4fc49b39     	fmul.2d	v25, v25, v4[1]
     768: 4e79d759     	fadd.2d	v25, v26, v25
     76c: 4fc59318     	fmul.2d	v24, v24, v5[0]
     770: 4e78d738     	fadd.2d	v24, v25, v24
     774: 4fc59af7     	fmul.2d	v23, v23, v5[1]
     778: 4e77d717     	fadd.2d	v23, v24, v23
     77c: 4fc692d6     	fmul.2d	v22, v22, v6[0]
     780: 4e76d6f6     	fadd.2d	v22, v23, v22
     784: 4fc69ab5     	fmul.2d	v21, v21, v6[1]
     788: 4e75d6d5     	fadd.2d	v21, v22, v21
     78c: 4fc79294     	fmul.2d	v20, v20, v7[0]
     790: 4e74d6b4     	fadd.2d	v20, v21, v20
     794: 4fc79a73     	fmul.2d	v19, v19, v7[1]
     798: 4e73d693     	fadd.2d	v19, v20, v19
     79c: 4fd09252     	fmul.2d	v18, v18, v16[0]
     7a0: 4e72d672     	fadd.2d	v18, v19, v18
     7a4: 4fd09a31     	fmul.2d	v17, v17, v16[1]
     7a8: 4e71d651     	fadd.2d	v17, v18, v17
     7ac: 3cae6911     	str	q17, [x8, x14]
     7b0: 3dc00192     	ldr	q18, [x12]
     7b4: 4fde9233     	fmul.2d	v19, v17, v30[0]
     7b8: 4ef3d652     	fsub.2d	v18, v18, v19
     7bc: 3d800172     	str	q18, [x11]
     7c0: 3dc03d92     	ldr	q18, [x12, #240]
     7c4: 4fde9a33     	fmul.2d	v19, v17, v30[1]
     7c8: 4ef3d652     	fsub.2d	v18, v18, v19
     7cc: 3d803d72     	str	q18, [x11, #240]
     7d0: 3dc07992     	ldr	q18, [x12, #480]
     7d4: 4fc09233     	fmul.2d	v19, v17, v0[0]
     7d8: 4ef3d652     	fsub.2d	v18, v18, v19
     7dc: 3d807972     	str	q18, [x11, #480]
     7e0: 3dc0b592     	ldr	q18, [x12, #720]
     7e4: 4fc09a33     	fmul.2d	v19, v17, v0[1]
     7e8: 4ef3d652     	fsub.2d	v18, v18, v19
     7ec: 3d80b572     	str	q18, [x11, #720]
     7f0: 3dc0f192     	ldr	q18, [x12, #960]
     7f4: 4fc19233     	fmul.2d	v19, v17, v1[0]
     7f8: 4ef3d652     	fsub.2d	v18, v18, v19
     7fc: 3d80f172     	str	q18, [x11, #960]
     800: 3dc12d92     	ldr	q18, [x12, #1200]
     804: 4fc19a33     	fmul.2d	v19, v17, v1[1]
     808: 4ef3d652     	fsub.2d	v18, v18, v19
     80c: 3d812d72     	str	q18, [x11, #1200]
     810: 3dc16992     	ldr	q18, [x12, #1440]
     814: 4fc29233     	fmul.2d	v19, v17, v2[0]
     818: 4ef3d652     	fsub.2d	v18, v18, v19
     81c: 3d816972     	str	q18, [x11, #1440]
     820: 3dc1a592     	ldr	q18, [x12, #1680]
     824: 4fc29a33     	fmul.2d	v19, v17, v2[1]
     828: 4ef3d652     	fsub.2d	v18, v18, v19
     82c: 3d81a572     	str	q18, [x11, #1680]
     830: 3dc1e192     	ldr	q18, [x12, #1920]
     834: 4fc39233     	fmul.2d	v19, v17, v3[0]
     838: 4ef3d652     	fsub.2d	v18, v18, v19
     83c: 3d81e172     	str	q18, [x11, #1920]
     840: 3dc21d92     	ldr	q18, [x12, #2160]
     844: 4fc39a33     	fmul.2d	v19, v17, v3[1]
     848: 4ef3d652     	fsub.2d	v18, v18, v19
     84c: 3d821d72     	str	q18, [x11, #2160]
     850: 3dc25992     	ldr	q18, [x12, #2400]
     854: 4fc49233     	fmul.2d	v19, v17, v4[0]
     858: 4ef3d652     	fsub.2d	v18, v18, v19
     85c: 3d825972     	str	q18, [x11, #2400]
     860: 3dc29592     	ldr	q18, [x12, #2640]
     864: 4fc49a33     	fmul.2d	v19, v17, v4[1]
     868: 4ef3d652     	fsub.2d	v18, v18, v19
     86c: 3d829572     	str	q18, [x11, #2640]
     870: 3dc2d192     	ldr	q18, [x12, #2880]
     874: 4fc59233     	fmul.2d	v19, v17, v5[0]
     878: 4ef3d652     	fsub.2d	v18, v18, v19
     87c: 3d82d172     	str	q18, [x11, #2880]
     880: 3dc30d92     	ldr	q18, [x12, #3120]
     884: 4fc59a33     	fmul.2d	v19, v17, v5[1]
     888: 4ef3d652     	fsub.2d	v18, v18, v19
     88c: 3d830d72     	str	q18, [x11, #3120]
     890: 3dc34992     	ldr	q18, [x12, #3360]
     894: 4fc69233     	fmul.2d	v19, v17, v6[0]
     898: 4ef3d652     	fsub.2d	v18, v18, v19
     89c: 3d834972     	str	q18, [x11, #3360]
     8a0: 3dc38592     	ldr	q18, [x12, #3600]
     8a4: 4fc69a33     	fmul.2d	v19, v17, v6[1]
     8a8: 4ef3d652     	fsub.2d	v18, v18, v19
     8ac: 3d838572     	str	q18, [x11, #3600]
     8b0: 3dc3c192     	ldr	q18, [x12, #3840]
     8b4: 4fc79233     	fmul.2d	v19, v17, v7[0]
     8b8: 4ef3d652     	fsub.2d	v18, v18, v19
     8bc: 3d83c172     	str	q18, [x11, #3840]
     8c0: 3dc3fd92     	ldr	q18, [x12, #4080]
     8c4: 4fc79a33     	fmul.2d	v19, v17, v7[1]
     8c8: 4ef3d652     	fsub.2d	v18, v18, v19
     8cc: 3d83fd72     	str	q18, [x11, #4080]
     8d0: 3dc43992     	ldr	q18, [x12, #4320]
     8d4: 4fd09233     	fmul.2d	v19, v17, v16[0]
     8d8: 4ef3d652     	fsub.2d	v18, v18, v19
     8dc: 3d843972     	str	q18, [x11, #4320]
     8e0: 3dc47592     	ldr	q18, [x12, #4560]
     8e4: 4fd09a31     	fmul.2d	v17, v17, v16[1]
     8e8: 4ef1d651     	fsub.2d	v17, v18, v17
     8ec: 3d847571     	str	q17, [x11, #4560]
     8f0: 91000929     	add	x9, x9, #2
     8f4: 17fffed1     	b	0x438 <_mech_compact_numeric_5+0x438>
     8f8: d37df12e     	lsl	x14, x9, #3
     8fc: 8b090ccc     	add	x12, x6, x9, lsl #3
     900: 8b090dab     	add	x11, x13, x9, lsl #3
     904: 3dc00191     	ldr	q17, [x12]
     908: 4f00e412     	movi.16b	v18, #0
     90c: 4fde9231     	fmul.2d	v17, v17, v30[0]
     910: 4e71d651     	fadd.2d	v17, v18, v17
     914: 3dc00593     	ldr	q19, [x12, #16]
     918: 4fde9273     	fmul.2d	v19, v19, v30[0]
     91c: 4e73d652     	fadd.2d	v18, v18, v19
     920: 3dc03d93     	ldr	q19, [x12, #240]
     924: 4fde9a73     	fmul.2d	v19, v19, v30[1]
     928: 4e73d631     	fadd.2d	v17, v17, v19
     92c: 3dc04193     	ldr	q19, [x12, #256]
     930: 4fde9a73     	fmul.2d	v19, v19, v30[1]
     934: 4e73d652     	fadd.2d	v18, v18, v19
     938: 3dc07993     	ldr	q19, [x12, #480]
     93c: 4fc09273     	fmul.2d	v19, v19, v0[0]
     940: 4e73d631     	fadd.2d	v17, v17, v19
     944: 3dc07d93     	ldr	q19, [x12, #496]
     948: 4fc09273     	fmul.2d	v19, v19, v0[0]
     94c: 4e73d652     	fadd.2d	v18, v18, v19
     950: 3dc0b593     	ldr	q19, [x12, #720]
     954: 4fc09a73     	fmul.2d	v19, v19, v0[1]
     958: 4e73d631     	fadd.2d	v17, v17, v19
     95c: 3dc0b993     	ldr	q19, [x12, #736]
     960: 4fc09a73     	fmul.2d	v19, v19, v0[1]
     964: 4e73d652     	fadd.2d	v18, v18, v19
     968: 3dc0f193     	ldr	q19, [x12, #960]
     96c: 4fc19273     	fmul.2d	v19, v19, v1[0]
     970: 4e73d631     	fadd.2d	v17, v17, v19
     974: 3dc0f593     	ldr	q19, [x12, #976]
     978: 4fc19273     	fmul.2d	v19, v19, v1[0]
     97c: 4e73d652     	fadd.2d	v18, v18, v19
     980: 3dc12d93     	ldr	q19, [x12, #1200]
     984: 4fc19a73     	fmul.2d	v19, v19, v1[1]
     988: 4e73d631     	fadd.2d	v17, v17, v19
     98c: 3dc13193     	ldr	q19, [x12, #1216]
     990: 4fc19a73     	fmul.2d	v19, v19, v1[1]
     994: 4e73d652     	fadd.2d	v18, v18, v19
     998: 3dc16993     	ldr	q19, [x12, #1440]
     99c: 4fc29273     	fmul.2d	v19, v19, v2[0]
     9a0: 4e73d631     	fadd.2d	v17, v17, v19
     9a4: 3dc16d93     	ldr	q19, [x12, #1456]
     9a8: 4fc29273     	fmul.2d	v19, v19, v2[0]
     9ac: 4e73d652     	fadd.2d	v18, v18, v19
     9b0: 3dc1a593     	ldr	q19, [x12, #1680]
     9b4: 4fc29a73     	fmul.2d	v19, v19, v2[1]
     9b8: 4e73d631     	fadd.2d	v17, v17, v19
     9bc: 3dc1a993     	ldr	q19, [x12, #1696]
     9c0: 4fc29a73     	fmul.2d	v19, v19, v2[1]
     9c4: 4e73d652     	fadd.2d	v18, v18, v19
     9c8: 3dc1e193     	ldr	q19, [x12, #1920]
     9cc: 4fc39273     	fmul.2d	v19, v19, v3[0]
     9d0: 4e73d631     	fadd.2d	v17, v17, v19
     9d4: 3dc1e593     	ldr	q19, [x12, #1936]
     9d8: 4fc39273     	fmul.2d	v19, v19, v3[0]
     9dc: 4e73d652     	fadd.2d	v18, v18, v19
     9e0: 3dc21d93     	ldr	q19, [x12, #2160]
     9e4: 4fc39a73     	fmul.2d	v19, v19, v3[1]
     9e8: 4e73d631     	fadd.2d	v17, v17, v19
     9ec: 3dc22193     	ldr	q19, [x12, #2176]
     9f0: 4fc39a73     	fmul.2d	v19, v19, v3[1]
     9f4: 4e73d652     	fadd.2d	v18, v18, v19
     9f8: 3dc25993     	ldr	q19, [x12, #2400]
     9fc: 4fc49273     	fmul.2d	v19, v19, v4[0]
     a00: 4e73d631     	fadd.2d	v17, v17, v19
     a04: 3dc25d93     	ldr	q19, [x12, #2416]
     a08: 4fc49273     	fmul.2d	v19, v19, v4[0]
     a0c: 4e73d652     	fadd.2d	v18, v18, v19
     a10: 3dc29593     	ldr	q19, [x12, #2640]
     a14: 4fc49a73     	fmul.2d	v19, v19, v4[1]
     a18: 4e73d631     	fadd.2d	v17, v17, v19
     a1c: 3dc29993     	ldr	q19, [x12, #2656]
     a20: 4fc49a73     	fmul.2d	v19, v19, v4[1]
     a24: 4e73d652     	fadd.2d	v18, v18, v19
     a28: 3dc2d193     	ldr	q19, [x12, #2880]
     a2c: 4fc59273     	fmul.2d	v19, v19, v5[0]
     a30: 4e73d631     	fadd.2d	v17, v17, v19
     a34: 3dc2d593     	ldr	q19, [x12, #2896]
     a38: 4fc59273     	fmul.2d	v19, v19, v5[0]
     a3c: 4e73d652     	fadd.2d	v18, v18, v19
     a40: 3dc30d93     	ldr	q19, [x12, #3120]
     a44: 4fc59a73     	fmul.2d	v19, v19, v5[1]
     a48: 4e73d631     	fadd.2d	v17, v17, v19
     a4c: 3dc31193     	ldr	q19, [x12, #3136]
     a50: 4fc59a73     	fmul.2d	v19, v19, v5[1]
     a54: 4e73d652     	fadd.2d	v18, v18, v19
     a58: 3dc34993     	ldr	q19, [x12, #3360]
     a5c: 4fc69273     	fmul.2d	v19, v19, v6[0]
     a60: 4e73d631     	fadd.2d	v17, v17, v19
     a64: 3dc34d93     	ldr	q19, [x12, #3376]
     a68: 4fc69273     	fmul.2d	v19, v19, v6[0]
     a6c: 4e73d652     	fadd.2d	v18, v18, v19
     a70: 3dc38593     	ldr	q19, [x12, #3600]
     a74: 4fc69a73     	fmul.2d	v19, v19, v6[1]
     a78: 4e73d631     	fadd.2d	v17, v17, v19
     a7c: 3dc38993     	ldr	q19, [x12, #3616]
     a80: 4fc69a73     	fmul.2d	v19, v19, v6[1]
     a84: 4e73d652     	fadd.2d	v18, v18, v19
     a88: 3dc3c193     	ldr	q19, [x12, #3840]
     a8c: 4fc79273     	fmul.2d	v19, v19, v7[0]
     a90: 4e73d631     	fadd.2d	v17, v17, v19
     a94: 3dc3c593     	ldr	q19, [x12, #3856]
     a98: 4fc79273     	fmul.2d	v19, v19, v7[0]
     a9c: 4e73d652     	fadd.2d	v18, v18, v19
     aa0: 3dc3fd93     	ldr	q19, [x12, #4080]
     aa4: 4fc79a73     	fmul.2d	v19, v19, v7[1]
     aa8: 4e73d631     	fadd.2d	v17, v17, v19
     aac: 3dc40193     	ldr	q19, [x12, #4096]
     ab0: 4fc79a73     	fmul.2d	v19, v19, v7[1]
     ab4: 4e73d652     	fadd.2d	v18, v18, v19
     ab8: 3dc43993     	ldr	q19, [x12, #4320]
     abc: 4fd09273     	fmul.2d	v19, v19, v16[0]
     ac0: 4e73d631     	fadd.2d	v17, v17, v19
     ac4: 3dc43d93     	ldr	q19, [x12, #4336]
     ac8: 4fd09273     	fmul.2d	v19, v19, v16[0]
     acc: 4e73d653     	fadd.2d	v19, v18, v19
     ad0: 3dc47592     	ldr	q18, [x12, #4560]
     ad4: 4fd09a52     	fmul.2d	v18, v18, v16[1]
     ad8: 4e72d632     	fadd.2d	v18, v17, v18
     adc: 3dc47991     	ldr	q17, [x12, #4576]
     ae0: 4fd09a31     	fmul.2d	v17, v17, v16[1]
     ae4: 4e71d671     	fadd.2d	v17, v19, v17
     ae8: 3cae6912     	str	q18, [x8, x14]
     aec: 91004100     	add	x0, x8, #16
     af0: 3cae6811     	str	q17, [x0, x14]
     af4: 3dc00193     	ldr	q19, [x12]
     af8: 4fde9254     	fmul.2d	v20, v18, v30[0]
     afc: 4ef4d673     	fsub.2d	v19, v19, v20
     b00: 3d800173     	str	q19, [x11]
     b04: 3dc00593     	ldr	q19, [x12, #16]
     b08: 4fde9234     	fmul.2d	v20, v17, v30[0]
     b0c: 4ef4d673     	fsub.2d	v19, v19, v20
     b10: 3d800573     	str	q19, [x11, #16]
     b14: 3dc03d93     	ldr	q19, [x12, #240]
     b18: 4fde9a54     	fmul.2d	v20, v18, v30[1]
     b1c: 4ef4d673     	fsub.2d	v19, v19, v20
     b20: 3d803d73     	str	q19, [x11, #240]
     b24: 3dc04193     	ldr	q19, [x12, #256]
     b28: 4fde9a34     	fmul.2d	v20, v17, v30[1]
     b2c: 4ef4d673     	fsub.2d	v19, v19, v20
     b30: 3d804173     	str	q19, [x11, #256]
     b34: 3dc07993     	ldr	q19, [x12, #480]
     b38: 4fc09254     	fmul.2d	v20, v18, v0[0]
     b3c: 4ef4d673     	fsub.2d	v19, v19, v20
     b40: 3d807973     	str	q19, [x11, #480]
     b44: 3dc07d93     	ldr	q19, [x12, #496]
     b48: 4fc09234     	fmul.2d	v20, v17, v0[0]
     b4c: 4ef4d673     	fsub.2d	v19, v19, v20
     b50: 3d807d73     	str	q19, [x11, #496]
     b54: 3dc0b593     	ldr	q19, [x12, #720]
     b58: 4fc09a54     	fmul.2d	v20, v18, v0[1]
     b5c: 4ef4d673     	fsub.2d	v19, v19, v20
     b60: 3d80b573     	str	q19, [x11, #720]
     b64: 3dc0b993     	ldr	q19, [x12, #736]
     b68: 4fc09a34     	fmul.2d	v20, v17, v0[1]
     b6c: 4ef4d673     	fsub.2d	v19, v19, v20
     b70: 3d80b973     	str	q19, [x11, #736]
     b74: 3dc0f193     	ldr	q19, [x12, #960]
     b78: 4fc19254     	fmul.2d	v20, v18, v1[0]
     b7c: 4ef4d673     	fsub.2d	v19, v19, v20
     b80: 3d80f173     	str	q19, [x11, #960]
     b84: 3dc0f593     	ldr	q19, [x12, #976]
     b88: 4fc19234     	fmul.2d	v20, v17, v1[0]
     b8c: 4ef4d673     	fsub.2d	v19, v19, v20
     b90: 3d80f573     	str	q19, [x11, #976]
     b94: 3dc12d93     	ldr	q19, [x12, #1200]
     b98: 4fc19a54     	fmul.2d	v20, v18, v1[1]
     b9c: 4ef4d673     	fsub.2d	v19, v19, v20
     ba0: 3d812d73     	str	q19, [x11, #1200]
     ba4: 3dc13193     	ldr	q19, [x12, #1216]
     ba8: 4fc19a34     	fmul.2d	v20, v17, v1[1]
     bac: 4ef4d673     	fsub.2d	v19, v19, v20
     bb0: 3d813173     	str	q19, [x11, #1216]
     bb4: 3dc16993     	ldr	q19, [x12, #1440]
     bb8: 4fc29254     	fmul.2d	v20, v18, v2[0]
     bbc: 4ef4d673     	fsub.2d	v19, v19, v20
     bc0: 3d816973     	str	q19, [x11, #1440]
     bc4: 3dc16d93     	ldr	q19, [x12, #1456]
     bc8: 4fc29234     	fmul.2d	v20, v17, v2[0]
     bcc: 4ef4d673     	fsub.2d	v19, v19, v20
     bd0: 3d816d73     	str	q19, [x11, #1456]
     bd4: 3dc1a593     	ldr	q19, [x12, #1680]
     bd8: 4fc29a54     	fmul.2d	v20, v18, v2[1]
     bdc: 4ef4d673     	fsub.2d	v19, v19, v20
     be0: 3d81a573     	str	q19, [x11, #1680]
     be4: 3dc1a993     	ldr	q19, [x12, #1696]
     be8: 4fc29a34     	fmul.2d	v20, v17, v2[1]
     bec: 4ef4d673     	fsub.2d	v19, v19, v20
     bf0: 3d81a973     	str	q19, [x11, #1696]
     bf4: 3dc1e193     	ldr	q19, [x12, #1920]
     bf8: 4fc39254     	fmul.2d	v20, v18, v3[0]
     bfc: 4ef4d673     	fsub.2d	v19, v19, v20
     c00: 3d81e173     	str	q19, [x11, #1920]
     c04: 3dc1e593     	ldr	q19, [x12, #1936]
     c08: 4fc39234     	fmul.2d	v20, v17, v3[0]
     c0c: 4ef4d673     	fsub.2d	v19, v19, v20
     c10: 3d81e573     	str	q19, [x11, #1936]
     c14: 3dc21d93     	ldr	q19, [x12, #2160]
     c18: 4fc39a54     	fmul.2d	v20, v18, v3[1]
     c1c: 4ef4d673     	fsub.2d	v19, v19, v20
     c20: 3d821d73     	str	q19, [x11, #2160]
     c24: 3dc22193     	ldr	q19, [x12, #2176]
     c28: 4fc39a34     	fmul.2d	v20, v17, v3[1]
     c2c: 4ef4d673     	fsub.2d	v19, v19, v20
     c30: 3d822173     	str	q19, [x11, #2176]
     c34: 3dc25994     	ldr	q20, [x12, #2400]
     c38: 4fc49255     	fmul.2d	v21, v18, v4[0]
     c3c: 4ef5d694     	fsub.2d	v20, v20, v21
     c40: 3d825974     	str	q20, [x11, #2400]
     c44: 3dc25d95     	ldr	q21, [x12, #2416]
     c48: 4fc49236     	fmul.2d	v22, v17, v4[0]
     c4c: 4ef6d6b5     	fsub.2d	v21, v21, v22
     c50: 3d825d75     	str	q21, [x11, #2416]
     c54: 3dc29596     	ldr	q22, [x12, #2640]
     c58: 4fc49a57     	fmul.2d	v23, v18, v4[1]
     c5c: 4ef7d6d6     	fsub.2d	v22, v22, v23
     c60: 3d829576     	str	q22, [x11, #2640]
     c64: 3dc29997     	ldr	q23, [x12, #2656]
     c68: 4fc49a38     	fmul.2d	v24, v17, v4[1]
     c6c: 4ef8d6f7     	fsub.2d	v23, v23, v24
     c70: 3d829977     	str	q23, [x11, #2656]
     c74: 3dc2d198     	ldr	q24, [x12, #2880]
     c78: 4fc59259     	fmul.2d	v25, v18, v5[0]
     c7c: 4ef9d718     	fsub.2d	v24, v24, v25
     c80: 3d82d178     	str	q24, [x11, #2880]
     c84: 3dc2d599     	ldr	q25, [x12, #2896]
     c88: 4fc5923a     	fmul.2d	v26, v17, v5[0]
     c8c: 4efad739     	fsub.2d	v25, v25, v26
     c90: 3d82d579     	str	q25, [x11, #2896]
     c94: 3dc30d9a     	ldr	q26, [x12, #3120]
     c98: 4fc59a5b     	fmul.2d	v27, v18, v5[1]
     c9c: 4efbd75a     	fsub.2d	v26, v26, v27
     ca0: 3d830d7a     	str	q26, [x11, #3120]
     ca4: 3dc3119b     	ldr	q27, [x12, #3136]
     ca8: 4fc59a3c     	fmul.2d	v28, v17, v5[1]
     cac: 4efcd77b     	fsub.2d	v27, v27, v28
     cb0: 3d83117b     	str	q27, [x11, #3136]
     cb4: 3dc3499c     	ldr	q28, [x12, #3360]
     cb8: 4fc6925d     	fmul.2d	v29, v18, v6[0]
     cbc: 4efdd79c     	fsub.2d	v28, v28, v29
     cc0: 3d83497c     	str	q28, [x11, #3360]
     cc4: 3dc34d9d     	ldr	q29, [x12, #3376]
     cc8: 4fc6923f     	fmul.2d	v31, v17, v6[0]
     ccc: 4effd7bd     	fsub.2d	v29, v29, v31
     cd0: 3d834d7d     	str	q29, [x11, #3376]
     cd4: 3dc3859f     	ldr	q31, [x12, #3600]
     cd8: 4fc69a53     	fmul.2d	v19, v18, v6[1]
     cdc: 4ef3d7ff     	fsub.2d	v31, v31, v19
     ce0: 3d83857f     	str	q31, [x11, #3600]
     ce4: 3dc3899f     	ldr	q31, [x12, #3616]
     ce8: 4fc69a33     	fmul.2d	v19, v17, v6[1]
     cec: 4ef3d7ff     	fsub.2d	v31, v31, v19
     cf0: 3d83897f     	str	q31, [x11, #3616]
     cf4: 3dc3c193     	ldr	q19, [x12, #3840]
     cf8: 4fc79254     	fmul.2d	v20, v18, v7[0]
     cfc: 4ef4d673     	fsub.2d	v19, v19, v20
     d00: 3d83c173     	str	q19, [x11, #3840]
     d04: 3dc3c593     	ldr	q19, [x12, #3856]
     d08: 4fc79234     	fmul.2d	v20, v17, v7[0]
     d0c: 4ef4d673     	fsub.2d	v19, v19, v20
     d10: 3d83c573     	str	q19, [x11, #3856]
     d14: 3dc3fd93     	ldr	q19, [x12, #4080]
     d18: 4fc79a54     	fmul.2d	v20, v18, v7[1]
     d1c: 4ef4d673     	fsub.2d	v19, v19, v20
     d20: 3d83fd73     	str	q19, [x11, #4080]
     d24: 3dc40193     	ldr	q19, [x12, #4096]
     d28: 4fc79a34     	fmul.2d	v20, v17, v7[1]
     d2c: 4ef4d673     	fsub.2d	v19, v19, v20
     d30: 3d840173     	str	q19, [x11, #4096]
     d34: 3dc43993     	ldr	q19, [x12, #4320]
     d38: 4fd09254     	fmul.2d	v20, v18, v16[0]
     d3c: 4ef4d673     	fsub.2d	v19, v19, v20
     d40: 3d843973     	str	q19, [x11, #4320]
     d44: 3dc43d93     	ldr	q19, [x12, #4336]
     d48: 4fd09234     	fmul.2d	v20, v17, v16[0]
     d4c: 4ef4d673     	fsub.2d	v19, v19, v20
     d50: 3d843d73     	str	q19, [x11, #4336]
     d54: 3dc47593     	ldr	q19, [x12, #4560]
     d58: 4fd09a52     	fmul.2d	v18, v18, v16[1]
     d5c: 4ef2d672     	fsub.2d	v18, v19, v18
     d60: 3d847572     	str	q18, [x11, #4560]
     d64: 3dc47992     	ldr	q18, [x12, #4576]
     d68: 4fd09a31     	fmul.2d	v17, v17, v16[1]
     d6c: 4ef1d651     	fsub.2d	v17, v18, v17
     d70: 3d847971     	str	q17, [x11, #4576]
     d74: 91001129     	add	x9, x9, #4
     d78: 17fffdae     	b	0x430 <_mech_compact_numeric_5+0x430>
     d7c: d28000a0     	mov	x0, #5
     d80: f9000040     	str	x0, [x2]
     d84: 52926060     	mov	w0, #37635
     d88: 72a00020     	movk	w0, #1, lsl #16
     d8c: 14000007     	b	0xda8 <_mech_compact_numeric_5+0xda8>
     d90: d2801c40     	mov	x0, #226
     d94: f9000040     	str	x0, [x2]
     d98: d2800080     	mov	x0, #4
     d9c: 14000003     	b	0xda8 <_mech_compact_numeric_5+0xda8>
     da0: d2801a21     	mov	x1, #209
     da4: f9000041     	str	x1, [x2]
     da8: f9400041     	ldr	x1, [x2]
     dac: 9107c3ff     	add	sp, sp, #496
     db0: 6cc127e8     	ldp	d8, d9, [sp], #16
     db4: 6cc12fea     	ldp	d10, d11, [sp], #16
     db8: 6cc137ec     	ldp	d12, d13, [sp], #16
     dbc: fc4107ee     	ldr	d14, [sp], #16
     dc0: f84107fa     	ldr	x26, [sp], #16
     dc4: a8c17bfd     	ldp	x29, x30, [sp], #16
     dc8: d65f0fff     	retab
		...
