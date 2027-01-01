
/private/tmp/mech-polybench-optimization/projection-column-pairs-pipeline/inspect/entry.o:	file format mach-o arm64

Disassembly of section __TEXT,__text:

0000000000000000 <_mech_compact_numeric_5>:
       0: d503237f     	pacibsp
       4: a9bf7bfd     	stp	x29, x30, [sp, #-16]!
       8: 910003fd     	mov	x29, sp
       c: 6dbf3fee     	stp	d14, d15, [sp, #-16]!
      10: 6dbf37ec     	stp	d12, d13, [sp, #-16]!
      14: 6dbf2fea     	stp	d10, d11, [sp, #-16]!
      18: 6dbf27e8     	stp	d8, d9, [sp, #-16]!
      1c: d282d810     	mov	x16, #5824
      20: cb3063ff     	sub	sp, sp, x16
      24: f9403826     	ldr	x6, [x1, #112]
      28: f9400027     	ldr	x7, [x1]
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
      68: 52800008     	mov	w8, #0
      6c: b50068c9     	cbnz	x9, 0xd84 <_mech_compact_numeric_5+0xd84>
      70: f100001f     	cmp	x0, #0
      74: 54000080     	b.eq	0x84 <_mech_compact_numeric_5+0x84>
      78: f100041f     	cmp	x0, #1
      7c: 5400e161     	b.ne	0x1ca8 <_mech_compact_numeric_5+0x1ca8>
      80: 14000003     	b	0x8c <_mech_compact_numeric_5+0x8c>
      84: eb0600ff     	cmp	x7, x6
      88: 540003c9     	b.ls	0x100 <_mech_compact_numeric_5+0x100>
      8c: f9404020     	ldr	x0, [x1, #128]
      90: f100001f     	cmp	x0, #0
      94: 9a9f17e0     	cset	x0, eq
      98: 0a000100     	and	w0, w8, w0
      9c: 53001c00     	uxtb	w0, w0
      a0: b40001a0     	cbz	x0, 0xd4 <_mech_compact_numeric_5+0xd4>
      a4: d2802580     	mov	x0, #300
      a8: d2effe01     	mov	x1, #9218868437227405312
      ac: 4e080c20     	dup.2d	v0, x1
      b0: 3dc001e1     	ldr	q1, [x15]
      b4: 4e201c21     	and.16b	v1, v1, v0
      b8: 6ee08c21     	cmeq.2d	v1, v1, v0
      bc: 6ea1a421     	umaxp.4s	v1, v1, v1
      c0: 4e083c21     	mov.d	x1, v1[0]
      c4: b500cd21     	cbnz	x1, 0x1a68 <_mech_compact_numeric_5+0x1a68>
      c8: d1000400     	sub	x0, x0, #1
      cc: 910041ef     	add	x15, x15, #16
      d0: b5ffff00     	cbnz	x0, 0xb0 <_mech_compact_numeric_5+0xb0>
      d4: 52926080     	mov	w0, #37636
      d8: 72a00020     	movk	w0, #1, lsl #16
      dc: d2801d21     	mov	x1, #233
      e0: d282d810     	mov	x16, #5824
      e4: 8b3063ff     	add	sp, sp, x16
      e8: 6cc127e8     	ldp	d8, d9, [sp], #16
      ec: 6cc12fea     	ldp	d10, d11, [sp], #16
      f0: 6cc137ec     	ldp	d12, d13, [sp], #16
      f4: 6cc13fee     	ldp	d14, d15, [sp], #16
      f8: a8c17bfd     	ldp	x29, x30, [sp], #16
      fc: d65f0fff     	retab
     100: d10004eb     	sub	x11, x7, #1
     104: f100797f     	cmp	x11, #30
     108: 5400cb02     	b.hs	0x1a68 <_mech_compact_numeric_5+0x1a68>
     10c: d10004e9     	sub	x9, x7, #1
     110: 8b090c8a     	add	x10, x4, x9, lsl #3
     114: fd40015e     	ldr	d30, [x10]
     118: fd40795d     	ldr	d29, [x10, #240]
     11c: fd40f15c     	ldr	d28, [x10, #480]
     120: fd41695b     	ldr	d27, [x10, #720]
     124: fd41e15a     	ldr	d26, [x10, #960]
     128: fd425959     	ldr	d25, [x10, #1200]
     12c: fd42d158     	ldr	d24, [x10, #1440]
     130: fd434957     	ldr	d23, [x10, #1680]
     134: fd43c156     	ldr	d22, [x10, #1920]
     138: fd443955     	ldr	d21, [x10, #2160]
     13c: fd44b154     	ldr	d20, [x10, #2400]
     140: fd452953     	ldr	d19, [x10, #2640]
     144: fd45a152     	ldr	d18, [x10, #2880]
     148: fd461951     	ldr	d17, [x10, #3120]
     14c: fd469150     	ldr	d16, [x10, #3360]
     150: fd470947     	ldr	d7, [x10, #3600]
     154: fd478146     	ldr	d6, [x10, #3840]
     158: fd47f945     	ldr	d5, [x10, #4080]
     15c: fd487144     	ldr	d4, [x10, #4320]
     160: fd48e943     	ldr	d3, [x10, #4560]
     164: 0f00041f     	movi.2s	v31, #0
     168: 1e7e0bde     	fmul	d30, d30, d30
     16c: 1e7e2bfe     	fadd	d30, d31, d30
     170: 1e7d0bbd     	fmul	d29, d29, d29
     174: 1e7d2bdd     	fadd	d29, d30, d29
     178: 1e7c0b9c     	fmul	d28, d28, d28
     17c: 1e7c2bbc     	fadd	d28, d29, d28
     180: 1e7b0b7b     	fmul	d27, d27, d27
     184: 1e7b2b9b     	fadd	d27, d28, d27
     188: 1e7a0b5a     	fmul	d26, d26, d26
     18c: 1e7a2b7a     	fadd	d26, d27, d26
     190: 1e790b39     	fmul	d25, d25, d25
     194: 1e792b59     	fadd	d25, d26, d25
     198: 1e780b18     	fmul	d24, d24, d24
     19c: 1e782b38     	fadd	d24, d25, d24
     1a0: 1e770af7     	fmul	d23, d23, d23
     1a4: 1e772b17     	fadd	d23, d24, d23
     1a8: 1e760ad6     	fmul	d22, d22, d22
     1ac: 1e762af6     	fadd	d22, d23, d22
     1b0: 1e750ab5     	fmul	d21, d21, d21
     1b4: 1e752ad5     	fadd	d21, d22, d21
     1b8: 1e740a94     	fmul	d20, d20, d20
     1bc: 1e742ab4     	fadd	d20, d21, d20
     1c0: 1e730a73     	fmul	d19, d19, d19
     1c4: 1e732a93     	fadd	d19, d20, d19
     1c8: 1e720a52     	fmul	d18, d18, d18
     1cc: 1e722a72     	fadd	d18, d19, d18
     1d0: 1e710a31     	fmul	d17, d17, d17
     1d4: 1e712a51     	fadd	d17, d18, d17
     1d8: 1e700a10     	fmul	d16, d16, d16
     1dc: 1e702a30     	fadd	d16, d17, d16
     1e0: 1e6708e7     	fmul	d7, d7, d7
     1e4: 1e672a07     	fadd	d7, d16, d7
     1e8: 1e6608c6     	fmul	d6, d6, d6
     1ec: 1e6628e6     	fadd	d6, d7, d6
     1f0: 1e6508a5     	fmul	d5, d5, d5
     1f4: 1e6528c5     	fadd	d5, d6, d5
     1f8: 1e640884     	fmul	d4, d4, d4
     1fc: 1e6428a4     	fadd	d4, d5, d4
     200: 1e630863     	fmul	d3, d3, d3
     204: 1e632883     	fadd	d3, d4, d3
     208: 4e083c6c     	mov.d	x12, v3[0]
     20c: 924c298c     	and	x12, x12, #0x7ff0000000000000
     210: d2effe0d     	mov	x13, #9218868437227405312
     214: eb0d019f     	cmp	x12, x13
     218: 5400c280     	b.eq	0x1a68 <_mech_compact_numeric_5+0x1a68>
     21c: 8b090c6c     	add	x12, x3, x9, lsl #3
     220: f100797f     	cmp	x11, #30
     224: 5400c222     	b.hs	0x1a68 <_mech_compact_numeric_5+0x1a68>
     228: fd400150     	ldr	d16, [x10]
     22c: fd407951     	ldr	d17, [x10, #240]
     230: 1e604210     	fmov	d16, d16
     234: 6e180630     	mov.d	v16[1], v17[0]
     238: 1e61c072     	fsqrt	d18, d3
     23c: 4e080654     	dup.2d	v20, v18[0]
     240: 6e74fe10     	fdiv.2d	v16, v16, v20
     244: fd000190     	str	d16, [x12]
     248: 5e180611     	mov	d17, v16[1]
     24c: fd007991     	str	d17, [x12, #240]
     250: fd40f153     	ldr	d19, [x10, #480]
     254: fd416951     	ldr	d17, [x10, #720]
     258: 1e604273     	fmov	d19, d19
     25c: 6e180633     	mov.d	v19[1], v17[0]
     260: 6e74fe71     	fdiv.2d	v17, v19, v20
     264: fd00f191     	str	d17, [x12, #480]
     268: 5e180633     	mov	d19, v17[1]
     26c: fd016993     	str	d19, [x12, #720]
     270: fd41e155     	ldr	d21, [x10, #960]
     274: fd425953     	ldr	d19, [x10, #1200]
     278: 1e6042b5     	fmov	d21, d21
     27c: 6e180675     	mov.d	v21[1], v19[0]
     280: 6e74feb3     	fdiv.2d	v19, v21, v20
     284: fd01e193     	str	d19, [x12, #960]
     288: 5e180675     	mov	d21, v19[1]
     28c: fd025995     	str	d21, [x12, #1200]
     290: fd42d156     	ldr	d22, [x10, #1440]
     294: fd434955     	ldr	d21, [x10, #1680]
     298: 1e6042d6     	fmov	d22, d22
     29c: 6e1806b6     	mov.d	v22[1], v21[0]
     2a0: 6e74fed5     	fdiv.2d	v21, v22, v20
     2a4: fd02d195     	str	d21, [x12, #1440]
     2a8: 5e1806b6     	mov	d22, v21[1]
     2ac: fd034996     	str	d22, [x12, #1680]
     2b0: fd43c158     	ldr	d24, [x10, #1920]
     2b4: fd443957     	ldr	d23, [x10, #2160]
     2b8: 1e604316     	fmov	d22, d24
     2bc: 6e1806f6     	mov.d	v22[1], v23[0]
     2c0: 6e74fed7     	fdiv.2d	v23, v22, v20
     2c4: fd03c197     	str	d23, [x12, #1920]
     2c8: 5e1806f8     	mov	d24, v23[1]
     2cc: fd043998     	str	d24, [x12, #2160]
     2d0: fd44b15a     	ldr	d26, [x10, #2400]
     2d4: fd452959     	ldr	d25, [x10, #2640]
     2d8: 1e604358     	fmov	d24, d26
     2dc: 6e180738     	mov.d	v24[1], v25[0]
     2e0: 6e74ff19     	fdiv.2d	v25, v24, v20
     2e4: fd04b199     	str	d25, [x12, #2400]
     2e8: 5e18073a     	mov	d26, v25[1]
     2ec: fd05299a     	str	d26, [x12, #2640]
     2f0: fd45a15c     	ldr	d28, [x10, #2880]
     2f4: fd46195b     	ldr	d27, [x10, #3120]
     2f8: 1e60439a     	fmov	d26, d28
     2fc: 6e18077a     	mov.d	v26[1], v27[0]
     300: 6e74ff5b     	fdiv.2d	v27, v26, v20
     304: fd05a19b     	str	d27, [x12, #2880]
     308: 5e18077c     	mov	d28, v27[1]
     30c: fd06199c     	str	d28, [x12, #3120]
     310: fd46915e     	ldr	d30, [x10, #3360]
     314: fd47095d     	ldr	d29, [x10, #3600]
     318: 1e6043dc     	fmov	d28, d30
     31c: 6e1807bc     	mov.d	v28[1], v29[0]
     320: 6e74ff9d     	fdiv.2d	v29, v28, v20
     324: fd06919d     	str	d29, [x12, #3360]
     328: 5e1807be     	mov	d30, v29[1]
     32c: fd07099e     	str	d30, [x12, #3600]
     330: fd478140     	ldr	d0, [x10, #3840]
     334: fd47f95f     	ldr	d31, [x10, #4080]
     338: 1e60401e     	fmov	d30, d0
     33c: 6e1807fe     	mov.d	v30[1], v31[0]
     340: 6e74ffdf     	fdiv.2d	v31, v30, v20
     344: fd07819f     	str	d31, [x12, #3840]
     348: 5e1807e0     	mov	d0, v31[1]
     34c: fd07f980     	str	d0, [x12, #4080]
     350: fd487141     	ldr	d1, [x10, #4320]
     354: fd48e940     	ldr	d0, [x10, #4560]
     358: 1e604021     	fmov	d1, d1
     35c: 6e180401     	mov.d	v1[1], v0[0]
     360: 6e74fc20     	fdiv.2d	v0, v1, v20
     364: fd087180     	str	d0, [x12, #4320]
     368: 5e180401     	mov	d1, v0[1]
     36c: fd08e981     	str	d1, [x12, #4560]
     370: 4f00e402     	movi.16b	v2, #0
     374: d2effe00     	mov	x0, #9218868437227405312
     378: 4e080c01     	dup.2d	v1, x0
     37c: 4e211e03     	and.16b	v3, v16, v1
     380: 6ee18c63     	cmeq.2d	v3, v3, v1
     384: 4ea31c42     	orr.16b	v2, v2, v3
     388: 4e211e23     	and.16b	v3, v17, v1
     38c: 6ee18c63     	cmeq.2d	v3, v3, v1
     390: 4ea31c42     	orr.16b	v2, v2, v3
     394: 4e211e63     	and.16b	v3, v19, v1
     398: 6ee18c63     	cmeq.2d	v3, v3, v1
     39c: 4ea31c42     	orr.16b	v2, v2, v3
     3a0: 4e211ea3     	and.16b	v3, v21, v1
     3a4: 6ee18c63     	cmeq.2d	v3, v3, v1
     3a8: 4ea31c42     	orr.16b	v2, v2, v3
     3ac: 4e211ee3     	and.16b	v3, v23, v1
     3b0: 6ee18c63     	cmeq.2d	v3, v3, v1
     3b4: 4ea31c42     	orr.16b	v2, v2, v3
     3b8: 4e211f23     	and.16b	v3, v25, v1
     3bc: 6ee18c63     	cmeq.2d	v3, v3, v1
     3c0: 4ea31c42     	orr.16b	v2, v2, v3
     3c4: 4e211f63     	and.16b	v3, v27, v1
     3c8: 6ee18c63     	cmeq.2d	v3, v3, v1
     3cc: 4ea31c42     	orr.16b	v2, v2, v3
     3d0: 4e211fa3     	and.16b	v3, v29, v1
     3d4: 6ee18c63     	cmeq.2d	v3, v3, v1
     3d8: 4ea31c42     	orr.16b	v2, v2, v3
     3dc: 4e211fe3     	and.16b	v3, v31, v1
     3e0: 6ee18c63     	cmeq.2d	v3, v3, v1
     3e4: 4ea31c42     	orr.16b	v2, v2, v3
     3e8: 4e211c03     	and.16b	v3, v0, v1
     3ec: 6ee18c61     	cmeq.2d	v1, v3, v1
     3f0: 4ea11c41     	orr.16b	v1, v2, v1
     3f4: 6ea1a421     	umaxp.4s	v1, v1, v1
     3f8: 4e083c20     	mov.d	x0, v1[0]
     3fc: b500b360     	cbnz	x0, 0x1a68 <_mech_compact_numeric_5+0x1a68>
     400: 4e083e40     	mov.d	x0, v18[0]
     404: 924c2800     	and	x0, x0, #0x7ff0000000000000
     408: d2effe0a     	mov	x10, #9218868437227405312
     40c: eb0a001f     	cmp	x0, x10
     410: 5400b2c0     	b.eq	0x1a68 <_mech_compact_numeric_5+0x1a68>
     414: d2801e00     	mov	x0, #240
     418: d10004ea     	sub	x10, x7, #1
     41c: 9b00154a     	madd	x10, x10, x0, x5
     420: fc297952     	str	d18, [x10, x9, lsl #3]
     424: f10078ff     	cmp	x7, #30
     428: 9a9f27e9     	cset	x9, lo
     42c: f10078ff     	cmp	x7, #30
     430: 54001302     	b.hs	0x690 <_mech_compact_numeric_5+0x690>
     434: aa0703eb     	mov	x11, x7
     438: f1006d7f     	cmp	x11, #27
     43c: 54002623     	b.lo	0x900 <_mech_compact_numeric_5+0x900>
     440: f100757f     	cmp	x11, #29
     444: 54001383     	b.lo	0x6b4 <_mech_compact_numeric_5+0x6b4>
     448: f100797f     	cmp	x11, #30
     44c: 54001222     	b.hs	0x690 <_mech_compact_numeric_5+0x690>
     450: 8b0b0c8c     	add	x12, x4, x11, lsl #3
     454: 8b0b0de4     	add	x4, x15, x11, lsl #3
     458: fd40018d     	ldr	d13, [x12]
     45c: fd40798c     	ldr	d12, [x12, #240]
     460: fd40f18b     	ldr	d11, [x12, #480]
     464: fd41698a     	ldr	d10, [x12, #720]
     468: fd41e189     	ldr	d9, [x12, #960]
     46c: fd425988     	ldr	d8, [x12, #1200]
     470: fd42d19e     	ldr	d30, [x12, #1440]
     474: fd43499c     	ldr	d28, [x12, #1680]
     478: fd43c19a     	ldr	d26, [x12, #1920]
     47c: fd443998     	ldr	d24, [x12, #2160]
     480: fd44b196     	ldr	d22, [x12, #2400]
     484: fd452994     	ldr	d20, [x12, #2640]
     488: fd45a192     	ldr	d18, [x12, #2880]
     48c: fd461987     	ldr	d7, [x12, #3120]
     490: fd469186     	ldr	d6, [x12, #3360]
     494: fd470985     	ldr	d5, [x12, #3600]
     498: fd478184     	ldr	d4, [x12, #3840]
     49c: fd47f983     	ldr	d3, [x12, #4080]
     4a0: fd487182     	ldr	d2, [x12, #4320]
     4a4: fd48e981     	ldr	d1, [x12, #4560]
     4a8: 5fd091ad     	fmul.d	d13, d13, v16[0]
     4ac: 0f00040e     	movi.2s	v14, #0
     4b0: 1e6d29cd     	fadd	d13, d14, d13
     4b4: 5fd0998c     	fmul.d	d12, d12, v16[1]
     4b8: 1e6c29ac     	fadd	d12, d13, d12
     4bc: 5fd1916b     	fmul.d	d11, d11, v17[0]
     4c0: 1e6b298b     	fadd	d11, d12, d11
     4c4: 5fd1994a     	fmul.d	d10, d10, v17[1]
     4c8: 1e6a296a     	fadd	d10, d11, d10
     4cc: 5fd39129     	fmul.d	d9, d9, v19[0]
     4d0: 1e692949     	fadd	d9, d10, d9
     4d4: 5fd39908     	fmul.d	d8, d8, v19[1]
     4d8: 1e682928     	fadd	d8, d9, d8
     4dc: 5fd593de     	fmul.d	d30, d30, v21[0]
     4e0: 1e7e291e     	fadd	d30, d8, d30
     4e4: 5fd59b9c     	fmul.d	d28, d28, v21[1]
     4e8: 1e7c2bdc     	fadd	d28, d30, d28
     4ec: 5fd7935a     	fmul.d	d26, d26, v23[0]
     4f0: 1e7a2b9a     	fadd	d26, d28, d26
     4f4: 5fd79b18     	fmul.d	d24, d24, v23[1]
     4f8: 1e782b58     	fadd	d24, d26, d24
     4fc: 5fd992d6     	fmul.d	d22, d22, v25[0]
     500: 1e762b16     	fadd	d22, d24, d22
     504: 5fd99a94     	fmul.d	d20, d20, v25[1]
     508: 1e742ad4     	fadd	d20, d22, d20
     50c: 5fdb9252     	fmul.d	d18, d18, v27[0]
     510: 1e722a92     	fadd	d18, d20, d18
     514: 5fdb98e7     	fmul.d	d7, d7, v27[1]
     518: 1e672a47     	fadd	d7, d18, d7
     51c: 5fdd90c6     	fmul.d	d6, d6, v29[0]
     520: 1e6628e6     	fadd	d6, d7, d6
     524: 5fdd98a5     	fmul.d	d5, d5, v29[1]
     528: 1e6528c5     	fadd	d5, d6, d5
     52c: 5fdf9084     	fmul.d	d4, d4, v31[0]
     530: 1e6428a4     	fadd	d4, d5, d4
     534: 5fdf9863     	fmul.d	d3, d3, v31[1]
     538: 1e632883     	fadd	d3, d4, d3
     53c: 5fc09042     	fmul.d	d2, d2, v0[0]
     540: 1e622862     	fadd	d2, d3, d2
     544: 5fc09821     	fmul.d	d1, d1, v0[1]
     548: 1e612841     	fadd	d1, d2, d1
     54c: fc2b7941     	str	d1, [x10, x11, lsl #3]
     550: fd400182     	ldr	d2, [x12]
     554: 5fd09023     	fmul.d	d3, d1, v16[0]
     558: 1e633842     	fsub	d2, d2, d3
     55c: fd000082     	str	d2, [x4]
     560: fd407982     	ldr	d2, [x12, #240]
     564: 5fd09823     	fmul.d	d3, d1, v16[1]
     568: 1e633842     	fsub	d2, d2, d3
     56c: fd007882     	str	d2, [x4, #240]
     570: fd40f182     	ldr	d2, [x12, #480]
     574: 5fd19023     	fmul.d	d3, d1, v17[0]
     578: 1e633842     	fsub	d2, d2, d3
     57c: fd00f082     	str	d2, [x4, #480]
     580: fd416982     	ldr	d2, [x12, #720]
     584: 5fd19823     	fmul.d	d3, d1, v17[1]
     588: 1e633842     	fsub	d2, d2, d3
     58c: fd016882     	str	d2, [x4, #720]
     590: fd41e182     	ldr	d2, [x12, #960]
     594: 5fd39023     	fmul.d	d3, d1, v19[0]
     598: 1e633842     	fsub	d2, d2, d3
     59c: fd01e082     	str	d2, [x4, #960]
     5a0: fd425982     	ldr	d2, [x12, #1200]
     5a4: 5fd39823     	fmul.d	d3, d1, v19[1]
     5a8: 1e633842     	fsub	d2, d2, d3
     5ac: fd025882     	str	d2, [x4, #1200]
     5b0: fd42d182     	ldr	d2, [x12, #1440]
     5b4: 5fd59023     	fmul.d	d3, d1, v21[0]
     5b8: 1e633842     	fsub	d2, d2, d3
     5bc: fd02d082     	str	d2, [x4, #1440]
     5c0: fd434982     	ldr	d2, [x12, #1680]
     5c4: 5fd59823     	fmul.d	d3, d1, v21[1]
     5c8: 1e633842     	fsub	d2, d2, d3
     5cc: fd034882     	str	d2, [x4, #1680]
     5d0: fd43c182     	ldr	d2, [x12, #1920]
     5d4: 5fd79023     	fmul.d	d3, d1, v23[0]
     5d8: 1e633842     	fsub	d2, d2, d3
     5dc: fd03c082     	str	d2, [x4, #1920]
     5e0: fd443982     	ldr	d2, [x12, #2160]
     5e4: 5fd79823     	fmul.d	d3, d1, v23[1]
     5e8: 1e633842     	fsub	d2, d2, d3
     5ec: fd043882     	str	d2, [x4, #2160]
     5f0: fd44b182     	ldr	d2, [x12, #2400]
     5f4: 5fd99023     	fmul.d	d3, d1, v25[0]
     5f8: 1e633842     	fsub	d2, d2, d3
     5fc: fd04b082     	str	d2, [x4, #2400]
     600: fd452983     	ldr	d3, [x12, #2640]
     604: 5fd99824     	fmul.d	d4, d1, v25[1]
     608: 1e643863     	fsub	d3, d3, d4
     60c: fd052883     	str	d3, [x4, #2640]
     610: fd45a184     	ldr	d4, [x12, #2880]
     614: 5fdb9025     	fmul.d	d5, d1, v27[0]
     618: 1e653884     	fsub	d4, d4, d5
     61c: fd05a084     	str	d4, [x4, #2880]
     620: fd461985     	ldr	d5, [x12, #3120]
     624: 5fdb9826     	fmul.d	d6, d1, v27[1]
     628: 1e6638a5     	fsub	d5, d5, d6
     62c: fd061885     	str	d5, [x4, #3120]
     630: fd469186     	ldr	d6, [x12, #3360]
     634: 5fdd9027     	fmul.d	d7, d1, v29[0]
     638: 1e6738c6     	fsub	d6, d6, d7
     63c: fd069086     	str	d6, [x4, #3360]
     640: fd470987     	ldr	d7, [x12, #3600]
     644: 5fdd9830     	fmul.d	d16, d1, v29[1]
     648: 1e7038e7     	fsub	d7, d7, d16
     64c: fd070887     	str	d7, [x4, #3600]
     650: fd478190     	ldr	d16, [x12, #3840]
     654: 5fdf9031     	fmul.d	d17, d1, v31[0]
     658: 1e713a10     	fsub	d16, d16, d17
     65c: fd078090     	str	d16, [x4, #3840]
     660: fd47f990     	ldr	d16, [x12, #4080]
     664: 5fdf9831     	fmul.d	d17, d1, v31[1]
     668: 1e713a10     	fsub	d16, d16, d17
     66c: fd07f890     	str	d16, [x4, #4080]
     670: fd487190     	ldr	d16, [x12, #4320]
     674: 5fc09031     	fmul.d	d17, d1, v0[0]
     678: 1e713a10     	fsub	d16, d16, d17
     67c: fd087090     	str	d16, [x4, #4320]
     680: fd48e990     	ldr	d16, [x12, #4560]
     684: 5fc09831     	fmul.d	d17, d1, v0[1]
     688: 1e713a10     	fsub	d16, d16, d17
     68c: fd08e890     	str	d16, [x4, #4560]
     690: d2800020     	mov	x0, #1
     694: 910004ee     	add	x14, x7, #1
     698: eb0701df     	cmp	x14, x7
     69c: 5400b0e3     	b.lo	0x1cb8 <_mech_compact_numeric_5+0x1cb8>
     6a0: d2800000     	mov	x0, #0
     6a4: 910004e7     	add	x7, x7, #1
     6a8: 2a090108     	orr	w8, w8, w9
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
     6d8: 3dc169b6     	ldr	q22, [x13, #1440]
     6dc: 3dc1a5b4     	ldr	q20, [x13, #1680]
     6e0: 3dc1e1b2     	ldr	q18, [x13, #1920]
     6e4: 3dc21da7     	ldr	q7, [x13, #2160]
     6e8: 3dc259a6     	ldr	q6, [x13, #2400]
     6ec: 3dc295a5     	ldr	q5, [x13, #2640]
     6f0: 3dc2d1a4     	ldr	q4, [x13, #2880]
     6f4: 3dc30da3     	ldr	q3, [x13, #3120]
     6f8: 3dc349a2     	ldr	q2, [x13, #3360]
     6fc: 3dc385a1     	ldr	q1, [x13, #3600]
     700: 3dc3c1be     	ldr	q30, [x13, #3840]
     704: 3dc3fdbc     	ldr	q28, [x13, #4080]
     708: 3dc439ba     	ldr	q26, [x13, #4320]
     70c: 3dc475b8     	ldr	q24, [x13, #4560]
     710: 4f00e40e     	movi.16b	v14, #0
     714: 4fd091ad     	fmul.2d	v13, v13, v16[0]
     718: 4e6dd5cd     	fadd.2d	v13, v14, v13
     71c: 4fd0998c     	fmul.2d	v12, v12, v16[1]
     720: 4e6cd5ac     	fadd.2d	v12, v13, v12
     724: 4fd1916b     	fmul.2d	v11, v11, v17[0]
     728: 4e6bd58b     	fadd.2d	v11, v12, v11
     72c: 4fd1994a     	fmul.2d	v10, v10, v17[1]
     730: 4e6ad56a     	fadd.2d	v10, v11, v10
     734: 4fd39129     	fmul.2d	v9, v9, v19[0]
     738: 4e69d549     	fadd.2d	v9, v10, v9
     73c: 4fd39908     	fmul.2d	v8, v8, v19[1]
     740: 4e68d528     	fadd.2d	v8, v9, v8
     744: 4fd592d6     	fmul.2d	v22, v22, v21[0]
     748: 4e76d516     	fadd.2d	v22, v8, v22
     74c: 4fd59a94     	fmul.2d	v20, v20, v21[1]
     750: 4e74d6d4     	fadd.2d	v20, v22, v20
     754: 4fd79252     	fmul.2d	v18, v18, v23[0]
     758: 4e72d692     	fadd.2d	v18, v20, v18
     75c: 4fd798e7     	fmul.2d	v7, v7, v23[1]
     760: 4e67d647     	fadd.2d	v7, v18, v7
     764: 4fd990c6     	fmul.2d	v6, v6, v25[0]
     768: 4e66d4e6     	fadd.2d	v6, v7, v6
     76c: 4fd998a5     	fmul.2d	v5, v5, v25[1]
     770: 4e65d4c5     	fadd.2d	v5, v6, v5
     774: 4fdb9084     	fmul.2d	v4, v4, v27[0]
     778: 4e64d4a4     	fadd.2d	v4, v5, v4
     77c: 4fdb9863     	fmul.2d	v3, v3, v27[1]
     780: 4e63d483     	fadd.2d	v3, v4, v3
     784: 4fdd9042     	fmul.2d	v2, v2, v29[0]
     788: 4e62d462     	fadd.2d	v2, v3, v2
     78c: 4fdd9821     	fmul.2d	v1, v1, v29[1]
     790: 4e61d441     	fadd.2d	v1, v2, v1
     794: 4fdf93de     	fmul.2d	v30, v30, v31[0]
     798: 4e7ed43e     	fadd.2d	v30, v1, v30
     79c: 4fdf9b9c     	fmul.2d	v28, v28, v31[1]
     7a0: 4e7cd7dc     	fadd.2d	v28, v30, v28
     7a4: 4fc0935a     	fmul.2d	v26, v26, v0[0]
     7a8: 4e7ad79a     	fadd.2d	v26, v28, v26
     7ac: 4fc09b18     	fmul.2d	v24, v24, v0[1]
     7b0: 4e78d758     	fadd.2d	v24, v26, v24
     7b4: 3cae6958     	str	q24, [x10, x14]
     7b8: 3dc001ba     	ldr	q26, [x13]
     7bc: 4fd0931c     	fmul.2d	v28, v24, v16[0]
     7c0: 4efcd75a     	fsub.2d	v26, v26, v28
     7c4: 3d80019a     	str	q26, [x12]
     7c8: 3dc03dba     	ldr	q26, [x13, #240]
     7cc: 4fd09b1c     	fmul.2d	v28, v24, v16[1]
     7d0: 4efcd75a     	fsub.2d	v26, v26, v28
     7d4: 3d803d9a     	str	q26, [x12, #240]
     7d8: 3dc079bc     	ldr	q28, [x13, #480]
     7dc: 4fd1931e     	fmul.2d	v30, v24, v17[0]
     7e0: 4efed79c     	fsub.2d	v28, v28, v30
     7e4: 3d80799c     	str	q28, [x12, #480]
     7e8: 3dc0b5bc     	ldr	q28, [x13, #720]
     7ec: 4fd19b1e     	fmul.2d	v30, v24, v17[1]
     7f0: 4efed79c     	fsub.2d	v28, v28, v30
     7f4: 3d80b59c     	str	q28, [x12, #720]
     7f8: 3dc0f1be     	ldr	q30, [x13, #960]
     7fc: 4fd39301     	fmul.2d	v1, v24, v19[0]
     800: 4ee1d7de     	fsub.2d	v30, v30, v1
     804: 3d80f19e     	str	q30, [x12, #960]
     808: 3dc12dbe     	ldr	q30, [x13, #1200]
     80c: 4fd39b01     	fmul.2d	v1, v24, v19[1]
     810: 4ee1d7de     	fsub.2d	v30, v30, v1
     814: 3d812d9e     	str	q30, [x12, #1200]
     818: 3dc169a1     	ldr	q1, [x13, #1440]
     81c: 4fd59302     	fmul.2d	v2, v24, v21[0]
     820: 4ee2d421     	fsub.2d	v1, v1, v2
     824: 3d816981     	str	q1, [x12, #1440]
     828: 3dc1a5a1     	ldr	q1, [x13, #1680]
     82c: 4fd59b02     	fmul.2d	v2, v24, v21[1]
     830: 4ee2d421     	fsub.2d	v1, v1, v2
     834: 3d81a581     	str	q1, [x12, #1680]
     838: 3dc1e1a1     	ldr	q1, [x13, #1920]
     83c: 4fd79302     	fmul.2d	v2, v24, v23[0]
     840: 4ee2d421     	fsub.2d	v1, v1, v2
     844: 3d81e181     	str	q1, [x12, #1920]
     848: 3dc21da1     	ldr	q1, [x13, #2160]
     84c: 4fd79b02     	fmul.2d	v2, v24, v23[1]
     850: 4ee2d421     	fsub.2d	v1, v1, v2
     854: 3d821d81     	str	q1, [x12, #2160]
     858: 3dc259a1     	ldr	q1, [x13, #2400]
     85c: 4fd99302     	fmul.2d	v2, v24, v25[0]
     860: 4ee2d421     	fsub.2d	v1, v1, v2
     864: 3d825981     	str	q1, [x12, #2400]
     868: 3dc295a1     	ldr	q1, [x13, #2640]
     86c: 4fd99b02     	fmul.2d	v2, v24, v25[1]
     870: 4ee2d421     	fsub.2d	v1, v1, v2
     874: 3d829581     	str	q1, [x12, #2640]
     878: 3dc2d1a1     	ldr	q1, [x13, #2880]
     87c: 4fdb9302     	fmul.2d	v2, v24, v27[0]
     880: 4ee2d421     	fsub.2d	v1, v1, v2
     884: 3d82d181     	str	q1, [x12, #2880]
     888: 3dc30da1     	ldr	q1, [x13, #3120]
     88c: 4fdb9b02     	fmul.2d	v2, v24, v27[1]
     890: 4ee2d421     	fsub.2d	v1, v1, v2
     894: 3d830d81     	str	q1, [x12, #3120]
     898: 3dc349a1     	ldr	q1, [x13, #3360]
     89c: 4fdd9302     	fmul.2d	v2, v24, v29[0]
     8a0: 4ee2d421     	fsub.2d	v1, v1, v2
     8a4: 3d834981     	str	q1, [x12, #3360]
     8a8: 3dc385a1     	ldr	q1, [x13, #3600]
     8ac: 4fdd9b02     	fmul.2d	v2, v24, v29[1]
     8b0: 4ee2d421     	fsub.2d	v1, v1, v2
     8b4: 3d838581     	str	q1, [x12, #3600]
     8b8: 3dc3c1a1     	ldr	q1, [x13, #3840]
     8bc: 4fdf9302     	fmul.2d	v2, v24, v31[0]
     8c0: 4ee2d421     	fsub.2d	v1, v1, v2
     8c4: 3d83c181     	str	q1, [x12, #3840]
     8c8: 3dc3fda1     	ldr	q1, [x13, #4080]
     8cc: 4fdf9b02     	fmul.2d	v2, v24, v31[1]
     8d0: 4ee2d421     	fsub.2d	v1, v1, v2
     8d4: 3d83fd81     	str	q1, [x12, #4080]
     8d8: 3dc439a1     	ldr	q1, [x13, #4320]
     8dc: 4fc09302     	fmul.2d	v2, v24, v0[0]
     8e0: 4ee2d421     	fsub.2d	v1, v1, v2
     8e4: 3d843981     	str	q1, [x12, #4320]
     8e8: 3dc475a1     	ldr	q1, [x13, #4560]
     8ec: 4fc09b02     	fmul.2d	v2, v24, v0[1]
     8f0: 4ee2d421     	fsub.2d	v1, v1, v2
     8f4: 3d847581     	str	q1, [x12, #4560]
     8f8: 9100096b     	add	x11, x11, #2
     8fc: 17fffed1     	b	0x440 <_mech_compact_numeric_5+0x440>
     900: d37df16e     	lsl	x14, x11, #3
     904: 8b0b0c8d     	add	x13, x4, x11, lsl #3
     908: 8b0b0dec     	add	x12, x15, x11, lsl #3
     90c: 3dc001a1     	ldr	q1, [x13]
     910: 4f00e402     	movi.16b	v2, #0
     914: 4fd09021     	fmul.2d	v1, v1, v16[0]
     918: 4e61d441     	fadd.2d	v1, v2, v1
     91c: 3dc005a3     	ldr	q3, [x13, #16]
     920: 4fd09063     	fmul.2d	v3, v3, v16[0]
     924: 4e63d442     	fadd.2d	v2, v2, v3
     928: 3dc03da3     	ldr	q3, [x13, #240]
     92c: 4fd09863     	fmul.2d	v3, v3, v16[1]
     930: 4e63d421     	fadd.2d	v1, v1, v3
     934: 3dc041a3     	ldr	q3, [x13, #256]
     938: 4fd09863     	fmul.2d	v3, v3, v16[1]
     93c: 4e63d442     	fadd.2d	v2, v2, v3
     940: 3dc079a3     	ldr	q3, [x13, #480]
     944: 4fd19063     	fmul.2d	v3, v3, v17[0]
     948: 4e63d421     	fadd.2d	v1, v1, v3
     94c: 3dc07da3     	ldr	q3, [x13, #496]
     950: 4fd19063     	fmul.2d	v3, v3, v17[0]
     954: 4e63d442     	fadd.2d	v2, v2, v3
     958: 3dc0b5a3     	ldr	q3, [x13, #720]
     95c: 4fd19863     	fmul.2d	v3, v3, v17[1]
     960: 4e63d421     	fadd.2d	v1, v1, v3
     964: 3dc0b9a3     	ldr	q3, [x13, #736]
     968: 4fd19863     	fmul.2d	v3, v3, v17[1]
     96c: 4e63d442     	fadd.2d	v2, v2, v3
     970: 3dc0f1a3     	ldr	q3, [x13, #960]
     974: 4fd39063     	fmul.2d	v3, v3, v19[0]
     978: 4e63d421     	fadd.2d	v1, v1, v3
     97c: 3dc0f5a3     	ldr	q3, [x13, #976]
     980: 4fd39063     	fmul.2d	v3, v3, v19[0]
     984: 4e63d442     	fadd.2d	v2, v2, v3
     988: 3dc12da3     	ldr	q3, [x13, #1200]
     98c: 4fd39863     	fmul.2d	v3, v3, v19[1]
     990: 4e63d421     	fadd.2d	v1, v1, v3
     994: 3dc131a3     	ldr	q3, [x13, #1216]
     998: 4fd39863     	fmul.2d	v3, v3, v19[1]
     99c: 4e63d442     	fadd.2d	v2, v2, v3
     9a0: 3dc169a3     	ldr	q3, [x13, #1440]
     9a4: 4fd59063     	fmul.2d	v3, v3, v21[0]
     9a8: 4e63d421     	fadd.2d	v1, v1, v3
     9ac: 3dc16da3     	ldr	q3, [x13, #1456]
     9b0: 4fd59063     	fmul.2d	v3, v3, v21[0]
     9b4: 4e63d442     	fadd.2d	v2, v2, v3
     9b8: 3dc1a5a3     	ldr	q3, [x13, #1680]
     9bc: 4fd59863     	fmul.2d	v3, v3, v21[1]
     9c0: 4e63d421     	fadd.2d	v1, v1, v3
     9c4: 3dc1a9a3     	ldr	q3, [x13, #1696]
     9c8: 4fd59863     	fmul.2d	v3, v3, v21[1]
     9cc: 4e63d442     	fadd.2d	v2, v2, v3
     9d0: 3dc1e1a3     	ldr	q3, [x13, #1920]
     9d4: 4fd79063     	fmul.2d	v3, v3, v23[0]
     9d8: 4e63d421     	fadd.2d	v1, v1, v3
     9dc: 3dc1e5a3     	ldr	q3, [x13, #1936]
     9e0: 4fd79063     	fmul.2d	v3, v3, v23[0]
     9e4: 4e63d442     	fadd.2d	v2, v2, v3
     9e8: 3dc21da3     	ldr	q3, [x13, #2160]
     9ec: 4fd79863     	fmul.2d	v3, v3, v23[1]
     9f0: 4e63d421     	fadd.2d	v1, v1, v3
     9f4: 3dc221a3     	ldr	q3, [x13, #2176]
     9f8: 4fd79863     	fmul.2d	v3, v3, v23[1]
     9fc: 4e63d442     	fadd.2d	v2, v2, v3
     a00: 3dc259a3     	ldr	q3, [x13, #2400]
     a04: 4fd99063     	fmul.2d	v3, v3, v25[0]
     a08: 4e63d421     	fadd.2d	v1, v1, v3
     a0c: 3dc25da3     	ldr	q3, [x13, #2416]
     a10: 4fd99063     	fmul.2d	v3, v3, v25[0]
     a14: 4e63d442     	fadd.2d	v2, v2, v3
     a18: 3dc295a3     	ldr	q3, [x13, #2640]
     a1c: 4fd99863     	fmul.2d	v3, v3, v25[1]
     a20: 4e63d421     	fadd.2d	v1, v1, v3
     a24: 3dc299a3     	ldr	q3, [x13, #2656]
     a28: 4fd99863     	fmul.2d	v3, v3, v25[1]
     a2c: 4e63d442     	fadd.2d	v2, v2, v3
     a30: 3dc2d1a3     	ldr	q3, [x13, #2880]
     a34: 4fdb9063     	fmul.2d	v3, v3, v27[0]
     a38: 4e63d421     	fadd.2d	v1, v1, v3
     a3c: 3dc2d5a3     	ldr	q3, [x13, #2896]
     a40: 4fdb9063     	fmul.2d	v3, v3, v27[0]
     a44: 4e63d442     	fadd.2d	v2, v2, v3
     a48: 3dc30da3     	ldr	q3, [x13, #3120]
     a4c: 4fdb9863     	fmul.2d	v3, v3, v27[1]
     a50: 4e63d421     	fadd.2d	v1, v1, v3
     a54: 3dc311a3     	ldr	q3, [x13, #3136]
     a58: 4fdb9863     	fmul.2d	v3, v3, v27[1]
     a5c: 4e63d442     	fadd.2d	v2, v2, v3
     a60: 3dc349a3     	ldr	q3, [x13, #3360]
     a64: 4fdd9063     	fmul.2d	v3, v3, v29[0]
     a68: 4e63d421     	fadd.2d	v1, v1, v3
     a6c: 3dc34da3     	ldr	q3, [x13, #3376]
     a70: 4fdd9063     	fmul.2d	v3, v3, v29[0]
     a74: 4e63d442     	fadd.2d	v2, v2, v3
     a78: 3dc385a3     	ldr	q3, [x13, #3600]
     a7c: 4fdd9863     	fmul.2d	v3, v3, v29[1]
     a80: 4e63d421     	fadd.2d	v1, v1, v3
     a84: 3dc389a3     	ldr	q3, [x13, #3616]
     a88: 4fdd9863     	fmul.2d	v3, v3, v29[1]
     a8c: 4e63d442     	fadd.2d	v2, v2, v3
     a90: 3dc3c1a3     	ldr	q3, [x13, #3840]
     a94: 4fdf9063     	fmul.2d	v3, v3, v31[0]
     a98: 4e63d421     	fadd.2d	v1, v1, v3
     a9c: 3dc3c5a3     	ldr	q3, [x13, #3856]
     aa0: 4fdf9063     	fmul.2d	v3, v3, v31[0]
     aa4: 4e63d442     	fadd.2d	v2, v2, v3
     aa8: 3dc3fda3     	ldr	q3, [x13, #4080]
     aac: 4fdf9863     	fmul.2d	v3, v3, v31[1]
     ab0: 4e63d421     	fadd.2d	v1, v1, v3
     ab4: 3dc401a3     	ldr	q3, [x13, #4096]
     ab8: 4fdf9863     	fmul.2d	v3, v3, v31[1]
     abc: 4e63d442     	fadd.2d	v2, v2, v3
     ac0: 3dc439a3     	ldr	q3, [x13, #4320]
     ac4: 4fc09063     	fmul.2d	v3, v3, v0[0]
     ac8: 4e63d421     	fadd.2d	v1, v1, v3
     acc: 3dc43da3     	ldr	q3, [x13, #4336]
     ad0: 4fc09063     	fmul.2d	v3, v3, v0[0]
     ad4: 4e63d443     	fadd.2d	v3, v2, v3
     ad8: 3dc475a2     	ldr	q2, [x13, #4560]
     adc: 4fc09842     	fmul.2d	v2, v2, v0[1]
     ae0: 4e62d422     	fadd.2d	v2, v1, v2
     ae4: 3dc479a1     	ldr	q1, [x13, #4576]
     ae8: 4fc09821     	fmul.2d	v1, v1, v0[1]
     aec: 4e61d461     	fadd.2d	v1, v3, v1
     af0: 3cae6942     	str	q2, [x10, x14]
     af4: 91004140     	add	x0, x10, #16
     af8: 3cae6801     	str	q1, [x0, x14]
     afc: 3dc001a3     	ldr	q3, [x13]
     b00: 4fd09044     	fmul.2d	v4, v2, v16[0]
     b04: 4ee4d463     	fsub.2d	v3, v3, v4
     b08: 3d800183     	str	q3, [x12]
     b0c: 3dc005a3     	ldr	q3, [x13, #16]
     b10: 4fd09024     	fmul.2d	v4, v1, v16[0]
     b14: 4ee4d463     	fsub.2d	v3, v3, v4
     b18: 3d800583     	str	q3, [x12, #16]
     b1c: 3dc03da3     	ldr	q3, [x13, #240]
     b20: 4fd09844     	fmul.2d	v4, v2, v16[1]
     b24: 4ee4d463     	fsub.2d	v3, v3, v4
     b28: 3d803d83     	str	q3, [x12, #240]
     b2c: 3dc041a3     	ldr	q3, [x13, #256]
     b30: 4fd09824     	fmul.2d	v4, v1, v16[1]
     b34: 4ee4d463     	fsub.2d	v3, v3, v4
     b38: 3d804183     	str	q3, [x12, #256]
     b3c: 3dc079a3     	ldr	q3, [x13, #480]
     b40: 4fd19044     	fmul.2d	v4, v2, v17[0]
     b44: 4ee4d463     	fsub.2d	v3, v3, v4
     b48: 3d807983     	str	q3, [x12, #480]
     b4c: 3dc07da3     	ldr	q3, [x13, #496]
     b50: 4fd19024     	fmul.2d	v4, v1, v17[0]
     b54: 4ee4d463     	fsub.2d	v3, v3, v4
     b58: 3d807d83     	str	q3, [x12, #496]
     b5c: 3dc0b5a3     	ldr	q3, [x13, #720]
     b60: 4fd19844     	fmul.2d	v4, v2, v17[1]
     b64: 4ee4d463     	fsub.2d	v3, v3, v4
     b68: 3d80b583     	str	q3, [x12, #720]
     b6c: 3dc0b9a3     	ldr	q3, [x13, #736]
     b70: 4fd19824     	fmul.2d	v4, v1, v17[1]
     b74: 4ee4d463     	fsub.2d	v3, v3, v4
     b78: 3d80b983     	str	q3, [x12, #736]
     b7c: 3dc0f1a3     	ldr	q3, [x13, #960]
     b80: 4fd39044     	fmul.2d	v4, v2, v19[0]
     b84: 4ee4d463     	fsub.2d	v3, v3, v4
     b88: 3d80f183     	str	q3, [x12, #960]
     b8c: 3dc0f5a3     	ldr	q3, [x13, #976]
     b90: 4fd39024     	fmul.2d	v4, v1, v19[0]
     b94: 4ee4d463     	fsub.2d	v3, v3, v4
     b98: 3d80f583     	str	q3, [x12, #976]
     b9c: 3dc12da3     	ldr	q3, [x13, #1200]
     ba0: 4fd39844     	fmul.2d	v4, v2, v19[1]
     ba4: 4ee4d463     	fsub.2d	v3, v3, v4
     ba8: 3d812d83     	str	q3, [x12, #1200]
     bac: 3dc131a3     	ldr	q3, [x13, #1216]
     bb0: 4fd39824     	fmul.2d	v4, v1, v19[1]
     bb4: 4ee4d463     	fsub.2d	v3, v3, v4
     bb8: 3d813183     	str	q3, [x12, #1216]
     bbc: 3dc169a3     	ldr	q3, [x13, #1440]
     bc0: 4fd59044     	fmul.2d	v4, v2, v21[0]
     bc4: 4ee4d463     	fsub.2d	v3, v3, v4
     bc8: 3d816983     	str	q3, [x12, #1440]
     bcc: 3dc16da3     	ldr	q3, [x13, #1456]
     bd0: 4fd59024     	fmul.2d	v4, v1, v21[0]
     bd4: 4ee4d463     	fsub.2d	v3, v3, v4
     bd8: 3d816d83     	str	q3, [x12, #1456]
     bdc: 3dc1a5a3     	ldr	q3, [x13, #1680]
     be0: 4fd59844     	fmul.2d	v4, v2, v21[1]
     be4: 4ee4d463     	fsub.2d	v3, v3, v4
     be8: 3d81a583     	str	q3, [x12, #1680]
     bec: 3dc1a9a3     	ldr	q3, [x13, #1696]
     bf0: 4fd59824     	fmul.2d	v4, v1, v21[1]
     bf4: 4ee4d463     	fsub.2d	v3, v3, v4
     bf8: 3d81a983     	str	q3, [x12, #1696]
     bfc: 3dc1e1a3     	ldr	q3, [x13, #1920]
     c00: 4fd79044     	fmul.2d	v4, v2, v23[0]
     c04: 4ee4d463     	fsub.2d	v3, v3, v4
     c08: 3d81e183     	str	q3, [x12, #1920]
     c0c: 3dc1e5a3     	ldr	q3, [x13, #1936]
     c10: 4fd79024     	fmul.2d	v4, v1, v23[0]
     c14: 4ee4d463     	fsub.2d	v3, v3, v4
     c18: 3d81e583     	str	q3, [x12, #1936]
     c1c: 3dc21da3     	ldr	q3, [x13, #2160]
     c20: 4fd79844     	fmul.2d	v4, v2, v23[1]
     c24: 4ee4d463     	fsub.2d	v3, v3, v4
     c28: 3d821d83     	str	q3, [x12, #2160]
     c2c: 3dc221a4     	ldr	q4, [x13, #2176]
     c30: 4fd79825     	fmul.2d	v5, v1, v23[1]
     c34: 4ee5d484     	fsub.2d	v4, v4, v5
     c38: 3d822184     	str	q4, [x12, #2176]
     c3c: 3dc259a5     	ldr	q5, [x13, #2400]
     c40: 4fd99046     	fmul.2d	v6, v2, v25[0]
     c44: 4ee6d4a5     	fsub.2d	v5, v5, v6
     c48: 3d825985     	str	q5, [x12, #2400]
     c4c: 3dc25da6     	ldr	q6, [x13, #2416]
     c50: 4fd99027     	fmul.2d	v7, v1, v25[0]
     c54: 4ee7d4c6     	fsub.2d	v6, v6, v7
     c58: 3d825d86     	str	q6, [x12, #2416]
     c5c: 3dc295a7     	ldr	q7, [x13, #2640]
     c60: 4fd99852     	fmul.2d	v18, v2, v25[1]
     c64: 4ef2d4e7     	fsub.2d	v7, v7, v18
     c68: 3d829587     	str	q7, [x12, #2640]
     c6c: 3dc299b2     	ldr	q18, [x13, #2656]
     c70: 4fd99834     	fmul.2d	v20, v1, v25[1]
     c74: 4ef4d652     	fsub.2d	v18, v18, v20
     c78: 3d829992     	str	q18, [x12, #2656]
     c7c: 3dc2d1b2     	ldr	q18, [x13, #2880]
     c80: 4fdb9054     	fmul.2d	v20, v2, v27[0]
     c84: 4ef4d652     	fsub.2d	v18, v18, v20
     c88: 3d82d192     	str	q18, [x12, #2880]
     c8c: 3dc2d5b2     	ldr	q18, [x13, #2896]
     c90: 4fdb9034     	fmul.2d	v20, v1, v27[0]
     c94: 4ef4d652     	fsub.2d	v18, v18, v20
     c98: 3d82d592     	str	q18, [x12, #2896]
     c9c: 3dc30db2     	ldr	q18, [x13, #3120]
     ca0: 4fdb9854     	fmul.2d	v20, v2, v27[1]
     ca4: 4ef4d652     	fsub.2d	v18, v18, v20
     ca8: 3d830d92     	str	q18, [x12, #3120]
     cac: 3dc311b2     	ldr	q18, [x13, #3136]
     cb0: 4fdb9834     	fmul.2d	v20, v1, v27[1]
     cb4: 4ef4d652     	fsub.2d	v18, v18, v20
     cb8: 3d831192     	str	q18, [x12, #3136]
     cbc: 3dc349b2     	ldr	q18, [x13, #3360]
     cc0: 4fdd9054     	fmul.2d	v20, v2, v29[0]
     cc4: 4ef4d652     	fsub.2d	v18, v18, v20
     cc8: 3d834992     	str	q18, [x12, #3360]
     ccc: 3dc34db2     	ldr	q18, [x13, #3376]
     cd0: 4fdd9034     	fmul.2d	v20, v1, v29[0]
     cd4: 4ef4d652     	fsub.2d	v18, v18, v20
     cd8: 3d834d92     	str	q18, [x12, #3376]
     cdc: 3dc385b2     	ldr	q18, [x13, #3600]
     ce0: 4fdd9854     	fmul.2d	v20, v2, v29[1]
     ce4: 4ef4d652     	fsub.2d	v18, v18, v20
     ce8: 3d838592     	str	q18, [x12, #3600]
     cec: 3dc389b2     	ldr	q18, [x13, #3616]
     cf0: 4fdd9834     	fmul.2d	v20, v1, v29[1]
     cf4: 4ef4d652     	fsub.2d	v18, v18, v20
     cf8: 3d838992     	str	q18, [x12, #3616]
     cfc: 3dc3c1b2     	ldr	q18, [x13, #3840]
     d00: 4fdf9054     	fmul.2d	v20, v2, v31[0]
     d04: 4ef4d652     	fsub.2d	v18, v18, v20
     d08: 3d83c192     	str	q18, [x12, #3840]
     d0c: 3dc3c5b2     	ldr	q18, [x13, #3856]
     d10: 4fdf9034     	fmul.2d	v20, v1, v31[0]
     d14: 4ef4d652     	fsub.2d	v18, v18, v20
     d18: 3d83c592     	str	q18, [x12, #3856]
     d1c: 3dc3fdb4     	ldr	q20, [x13, #4080]
     d20: 4fdf9856     	fmul.2d	v22, v2, v31[1]
     d24: 4ef6d694     	fsub.2d	v20, v20, v22
     d28: 3d83fd94     	str	q20, [x12, #4080]
     d2c: 3dc401b4     	ldr	q20, [x13, #4096]
     d30: 4fdf9836     	fmul.2d	v22, v1, v31[1]
     d34: 4ef6d694     	fsub.2d	v20, v20, v22
     d38: 3d840194     	str	q20, [x12, #4096]
     d3c: 3dc439b6     	ldr	q22, [x13, #4320]
     d40: 4fc09058     	fmul.2d	v24, v2, v0[0]
     d44: 4ef8d6d6     	fsub.2d	v22, v22, v24
     d48: 3d843996     	str	q22, [x12, #4320]
     d4c: 3dc43db6     	ldr	q22, [x13, #4336]
     d50: 4fc09038     	fmul.2d	v24, v1, v0[0]
     d54: 4ef8d6d6     	fsub.2d	v22, v22, v24
     d58: 3d843d96     	str	q22, [x12, #4336]
     d5c: 3dc475b8     	ldr	q24, [x13, #4560]
     d60: 4fc0985a     	fmul.2d	v26, v2, v0[1]
     d64: 4efad718     	fsub.2d	v24, v24, v26
     d68: 3d847598     	str	q24, [x12, #4560]
     d6c: 3dc479b8     	ldr	q24, [x13, #4576]
     d70: 4fc0983a     	fmul.2d	v26, v1, v0[1]
     d74: 4efad718     	fsub.2d	v24, v24, v26
     d78: 3d847998     	str	q24, [x12, #4576]
     d7c: 9100116b     	add	x11, x11, #4
     d80: 17fffdae     	b	0x438 <_mech_compact_numeric_5+0x438>
     d84: d2800001     	mov	x1, #0
     d88: 9107c3e6     	add	x6, sp, #496
     d8c: 4f00e41b     	movi.16b	v27, #0
     d90: 3d85affb     	str	q27, [sp, #5808]
     d94: 0f000408     	movi.2s	v8, #0
     d98: 3d85abe8     	str	q8, [sp, #5792]
     d9c: d2800287     	mov	x7, #20
     da0: 8b010088     	add	x8, x4, x1
     da4: 3dc00119     	ldr	q25, [x8]
     da8: 3dc03d1d     	ldr	q29, [x8, #240]
     dac: 4ebd1fb8     	mov.16b	v24, v29
     db0: 3dc0791c     	ldr	q28, [x8, #480]
     db4: 4ebc1f8b     	mov.16b	v11, v28
     db8: 3dc0b500     	ldr	q0, [x8, #720]
     dbc: 4ea01c1c     	mov.16b	v28, v0
     dc0: 3dc0f103     	ldr	q3, [x8, #960]
     dc4: 3dc12d00     	ldr	q0, [x8, #1200]
     dc8: 3dc16902     	ldr	q2, [x8, #1440]
     dcc: 3dc1a504     	ldr	q4, [x8, #1680]
     dd0: 3dc1e111     	ldr	q17, [x8, #1920]
     dd4: 3dc21d07     	ldr	q7, [x8, #2160]
     dd8: 3d852fe7     	str	q7, [sp, #5296]
     ddc: 3dc25905     	ldr	q5, [x8, #2400]
     de0: 3d8533e5     	str	q5, [sp, #5312]
     de4: 3dc29501     	ldr	q1, [x8, #2640]
     de8: 3d8537e1     	str	q1, [sp, #5328]
     dec: 3dc2d101     	ldr	q1, [x8, #2880]
     df0: 3d853be1     	str	q1, [sp, #5344]
     df4: 3dc30d05     	ldr	q5, [x8, #3120]
     df8: 3d853fe5     	str	q5, [sp, #5360]
     dfc: 3dc34905     	ldr	q5, [x8, #3360]
     e00: 3d8543e5     	str	q5, [sp, #5376]
     e04: 3dc38506     	ldr	q6, [x8, #3600]
     e08: 3d8547e6     	str	q6, [sp, #5392]
     e0c: 3dc3c106     	ldr	q6, [x8, #3840]
     e10: 3d854be6     	str	q6, [sp, #5408]
     e14: 3dc3fd13     	ldr	q19, [x8, #4080]
     e18: 3d854ff3     	str	q19, [sp, #5424]
     e1c: 3dc43912     	ldr	q18, [x8, #4320]
     e20: 3d8553f2     	str	q18, [sp, #5440]
     e24: 3dc47510     	ldr	q16, [x8, #4560]
     e28: 3d8557f0     	str	q16, [sp, #5456]
     e2c: b5000061     	cbnz	x1, 0xe38 <_mech_compact_numeric_5+0xe38>
     e30: 4eab1d7d     	mov.16b	v29, v11
     e34: 1400009d     	b	0x10a8 <_mech_compact_numeric_5+0x10a8>
     e38: 3dc07ff4     	ldr	q20, [sp, #496]
     e3c: 3dc083f3     	ldr	q19, [sp, #512]
     e40: 3dc087f0     	ldr	q16, [sp, #528]
     e44: 3dc08be7     	ldr	q7, [sp, #544]
     e48: 3dc08fe6     	ldr	q6, [sp, #560]
     e4c: 3dc093e5     	ldr	q5, [sp, #576]
     e50: 3dc097e1     	ldr	q1, [sp, #592]
     e54: 3dc09bff     	ldr	q31, [sp, #608]
     e58: 3dc09ffe     	ldr	q30, [sp, #624]
     e5c: 3dc0a3fd     	ldr	q29, [sp, #640]
     e60: 8b0100a8     	add	x8, x5, x1
     e64: 4fd49332     	fmul.2d	v18, v25, v20[0]
     e68: 3dc5affb     	ldr	q27, [sp, #5808]
     e6c: 4e72d775     	fadd.2d	v21, v27, v18
     e70: 4eb81f12     	mov.16b	v18, v24
     e74: 4fd49a54     	fmul.2d	v20, v18, v20[1]
     e78: 4e74d6b4     	fadd.2d	v20, v21, v20
     e7c: 4eab1d75     	mov.16b	v21, v11
     e80: 4fd392b6     	fmul.2d	v22, v21, v19[0]
     e84: 4e76d694     	fadd.2d	v20, v20, v22
     e88: 4fd39b93     	fmul.2d	v19, v28, v19[1]
     e8c: 4e73d693     	fadd.2d	v19, v20, v19
     e90: 4fd09074     	fmul.2d	v20, v3, v16[0]
     e94: 4ea31c6a     	mov.16b	v10, v3
     e98: 4e74d663     	fadd.2d	v3, v19, v20
     e9c: 4fd09810     	fmul.2d	v16, v0, v16[1]
     ea0: 4ea01c09     	mov.16b	v9, v0
     ea4: 4e70d460     	fadd.2d	v0, v3, v16
     ea8: 4fc79043     	fmul.2d	v3, v2, v7[0]
     eac: 4ea21c48     	mov.16b	v8, v2
     eb0: 4e63d400     	fadd.2d	v0, v0, v3
     eb4: 4fc79882     	fmul.2d	v2, v4, v7[1]
     eb8: 4ea41c9b     	mov.16b	v27, v4
     ebc: 4e62d400     	fadd.2d	v0, v0, v2
     ec0: 4fc69222     	fmul.2d	v2, v17, v6[0]
     ec4: 4eb11e3a     	mov.16b	v26, v17
     ec8: 4e62d400     	fadd.2d	v0, v0, v2
     ecc: 3dc52ff8     	ldr	q24, [sp, #5296]
     ed0: 4fc69b02     	fmul.2d	v2, v24, v6[1]
     ed4: 4e62d400     	fadd.2d	v0, v0, v2
     ed8: 3dc533e7     	ldr	q7, [sp, #5312]
     edc: 4fc590e2     	fmul.2d	v2, v7, v5[0]
     ee0: 4e62d400     	fadd.2d	v0, v0, v2
     ee4: 3dc537e2     	ldr	q2, [sp, #5328]
     ee8: 4fc59843     	fmul.2d	v3, v2, v5[1]
     eec: 4e63d400     	fadd.2d	v0, v0, v3
     ef0: 3dc53bf7     	ldr	q23, [sp, #5344]
     ef4: 4fc192e2     	fmul.2d	v2, v23, v1[0]
     ef8: 4e62d400     	fadd.2d	v0, v0, v2
     efc: 3dc53fe2     	ldr	q2, [sp, #5360]
     f00: 4fc19841     	fmul.2d	v1, v2, v1[1]
     f04: 4e61d400     	fadd.2d	v0, v0, v1
     f08: 3dc543f6     	ldr	q22, [sp, #5376]
     f0c: 4fdf92c1     	fmul.2d	v1, v22, v31[0]
     f10: 4e61d400     	fadd.2d	v0, v0, v1
     f14: 3dc547e6     	ldr	q6, [sp, #5392]
     f18: 4fdf98df     	fmul.2d	v31, v6, v31[1]
     f1c: 4e7fd41f     	fadd.2d	v31, v0, v31
     f20: 3dc54bf5     	ldr	q21, [sp, #5408]
     f24: 4fde92a0     	fmul.2d	v0, v21, v30[0]
     f28: 4e60d7ff     	fadd.2d	v31, v31, v0
     f2c: 3dc54ff4     	ldr	q20, [sp, #5424]
     f30: 4fde9a9e     	fmul.2d	v30, v20, v30[1]
     f34: 4e7ed7fe     	fadd.2d	v30, v31, v30
     f38: 3dc553f3     	ldr	q19, [sp, #5440]
     f3c: 4fdd927f     	fmul.2d	v31, v19, v29[0]
     f40: 4e7fd7de     	fadd.2d	v30, v30, v31
     f44: 3dc557e0     	ldr	q0, [sp, #5456]
     f48: 4fdd981d     	fmul.2d	v29, v0, v29[1]
     f4c: 4e7dd7de     	fadd.2d	v30, v30, v29
     f50: d2800280     	mov	x0, #20
     f54: 9b001829     	madd	x9, x1, x0, x6
     f58: aa0603eb     	mov	x11, x6
     f5c: 3d80011e     	str	q30, [x8]
     f60: 9102816a     	add	x10, x11, #160
     f64: eb09015f     	cmp	x10, x9
     f68: 540058a1     	b.ne	0x1a7c <_mech_compact_numeric_5+0x1a7c>
     f6c: 3dc00163     	ldr	q3, [x11]
     f70: 3dc00562     	ldr	q2, [x11, #16]
     f74: 3dc00960     	ldr	q0, [x11, #32]
     f78: 3dc00d64     	ldr	q4, [x11, #48]
     f7c: 3dc01167     	ldr	q7, [x11, #64]
     f80: 3dc01565     	ldr	q5, [x11, #80]
     f84: 3dc01961     	ldr	q1, [x11, #96]
     f88: 3dc01d73     	ldr	q19, [x11, #112]
     f8c: 3dc02166     	ldr	q6, [x11, #128]
     f90: 3dc02570     	ldr	q16, [x11, #144]
     f94: 4fc393d1     	fmul.2d	v17, v30, v3[0]
     f98: 4ef1d739     	fsub.2d	v25, v25, v17
     f9c: 4fc39bc3     	fmul.2d	v3, v30, v3[1]
     fa0: 4ee3d652     	fsub.2d	v18, v18, v3
     fa4: 4eb21e58     	mov.16b	v24, v18
     fa8: 4fc293c3     	fmul.2d	v3, v30, v2[0]
     fac: 4eab1d7d     	mov.16b	v29, v11
     fb0: 4ee3d7bd     	fsub.2d	v29, v29, v3
     fb4: 4fc29bc2     	fmul.2d	v2, v30, v2[1]
     fb8: 4ee2d79c     	fsub.2d	v28, v28, v2
     fbc: 4fc093c2     	fmul.2d	v2, v30, v0[0]
     fc0: 4eaa1d43     	mov.16b	v3, v10
     fc4: 4ee2d463     	fsub.2d	v3, v3, v2
     fc8: 4fc09bc2     	fmul.2d	v2, v30, v0[1]
     fcc: 4ea91d20     	mov.16b	v0, v9
     fd0: 4ee2d400     	fsub.2d	v0, v0, v2
     fd4: 4fc493d1     	fmul.2d	v17, v30, v4[0]
     fd8: 4ea81d02     	mov.16b	v2, v8
     fdc: 4ef1d442     	fsub.2d	v2, v2, v17
     fe0: 4fc49bd1     	fmul.2d	v17, v30, v4[1]
     fe4: 4ebb1f64     	mov.16b	v4, v27
     fe8: 4ef1d484     	fsub.2d	v4, v4, v17
     fec: 4fc793d2     	fmul.2d	v18, v30, v7[0]
     ff0: 4eba1f51     	mov.16b	v17, v26
     ff4: 4ef2d631     	fsub.2d	v17, v17, v18
     ff8: 4fc79bc7     	fmul.2d	v7, v30, v7[1]
     ffc: 3dc52ff2     	ldr	q18, [sp, #5296]
    1000: 4ee7d647     	fsub.2d	v7, v18, v7
    1004: 3d852fe7     	str	q7, [sp, #5296]
    1008: 4fc593c7     	fmul.2d	v7, v30, v5[0]
    100c: 3dc533f2     	ldr	q18, [sp, #5312]
    1010: 4ee7d647     	fsub.2d	v7, v18, v7
    1014: 3d8533e7     	str	q7, [sp, #5312]
    1018: 4fc59bc5     	fmul.2d	v5, v30, v5[1]
    101c: 3dc537e7     	ldr	q7, [sp, #5328]
    1020: 4ee5d4e7     	fsub.2d	v7, v7, v5
    1024: 3d8537e7     	str	q7, [sp, #5328]
    1028: 4fc193c5     	fmul.2d	v5, v30, v1[0]
    102c: 3dc53be7     	ldr	q7, [sp, #5344]
    1030: 4ee5d4e5     	fsub.2d	v5, v7, v5
    1034: 3d853be5     	str	q5, [sp, #5344]
    1038: 4fc19bc1     	fmul.2d	v1, v30, v1[1]
    103c: 3dc53ff7     	ldr	q23, [sp, #5360]
    1040: 4ee1d6f7     	fsub.2d	v23, v23, v1
    1044: 3d853ff7     	str	q23, [sp, #5360]
    1048: 4fd393c1     	fmul.2d	v1, v30, v19[0]
    104c: 3dc543f2     	ldr	q18, [sp, #5376]
    1050: 4ee1d641     	fsub.2d	v1, v18, v1
    1054: 3d8543e1     	str	q1, [sp, #5376]
    1058: 4fd39bc1     	fmul.2d	v1, v30, v19[1]
    105c: 3dc547f5     	ldr	q21, [sp, #5392]
    1060: 4ee1d6b5     	fsub.2d	v21, v21, v1
    1064: 3d8547f5     	str	q21, [sp, #5392]
    1068: 4fc693c1     	fmul.2d	v1, v30, v6[0]
    106c: 3dc54bf6     	ldr	q22, [sp, #5408]
    1070: 4ee1d6d6     	fsub.2d	v22, v22, v1
    1074: 3d854bf6     	str	q22, [sp, #5408]
    1078: 4fc69bc1     	fmul.2d	v1, v30, v6[1]
    107c: 3dc54fe6     	ldr	q6, [sp, #5424]
    1080: 4ee1d4c6     	fsub.2d	v6, v6, v1
    1084: 3d854fe6     	str	q6, [sp, #5424]
    1088: 4fd093c1     	fmul.2d	v1, v30, v16[0]
    108c: 3dc553f4     	ldr	q20, [sp, #5440]
    1090: 4ee1d694     	fsub.2d	v20, v20, v1
    1094: 3d8553f4     	str	q20, [sp, #5440]
    1098: 4fd09bc1     	fmul.2d	v1, v30, v16[1]
    109c: 3dc557f3     	ldr	q19, [sp, #5456]
    10a0: 4ee1d673     	fsub.2d	v19, v19, v1
    10a4: 3d8557f3     	str	q19, [sp, #5456]
    10a8: 5fd99321     	fmul.d	d1, d25, v25[0]
    10ac: 3dc5abe8     	ldr	q8, [sp, #5792]
    10b0: 1e612901     	fadd	d1, d8, d1
    10b4: 4eb81f12     	mov.16b	v18, v24
    10b8: 5fd29245     	fmul.d	d5, d18, v18[0]
    10bc: 1e652821     	fadd	d1, d1, d5
    10c0: 5fdd93a5     	fmul.d	d5, d29, v29[0]
    10c4: 1e652821     	fadd	d1, d1, d5
    10c8: 5fdc9385     	fmul.d	d5, d28, v28[0]
    10cc: 1e652821     	fadd	d1, d1, d5
    10d0: 5fc39065     	fmul.d	d5, d3, v3[0]
    10d4: 1e652821     	fadd	d1, d1, d5
    10d8: 5fc09005     	fmul.d	d5, d0, v0[0]
    10dc: 1e652821     	fadd	d1, d1, d5
    10e0: 5fc29045     	fmul.d	d5, d2, v2[0]
    10e4: 1e652821     	fadd	d1, d1, d5
    10e8: 5fc49085     	fmul.d	d5, d4, v4[0]
    10ec: 1e652821     	fadd	d1, d1, d5
    10f0: 5fd19225     	fmul.d	d5, d17, v17[0]
    10f4: 1e652821     	fadd	d1, d1, d5
    10f8: 3dc52fe5     	ldr	q5, [sp, #5296]
    10fc: 3dc52fe6     	ldr	q6, [sp, #5296]
    1100: 5fc690a5     	fmul.d	d5, d5, v6[0]
    1104: 1e652821     	fadd	d1, d1, d5
    1108: 3dc533fe     	ldr	q30, [sp, #5312]
    110c: 3dc533ff     	ldr	q31, [sp, #5312]
    1110: 5fde93e5     	fmul.d	d5, d31, v30[0]
    1114: 1e652821     	fadd	d1, d1, d5
    1118: 3dc537e7     	ldr	q7, [sp, #5328]
    111c: 3dc537f5     	ldr	q21, [sp, #5328]
    1120: 5fd590e5     	fmul.d	d5, d7, v21[0]
    1124: 1e652821     	fadd	d1, d1, d5
    1128: 3dc53be5     	ldr	q5, [sp, #5344]
    112c: 3dc53bf0     	ldr	q16, [sp, #5344]
    1130: 5fd090a5     	fmul.d	d5, d5, v16[0]
    1134: 1e652821     	fadd	d1, d1, d5
    1138: 3dc53fe5     	ldr	q5, [sp, #5360]
    113c: 3dc53ff7     	ldr	q23, [sp, #5360]
    1140: 5fc592e5     	fmul.d	d5, d23, v5[0]
    1144: 1e652821     	fadd	d1, d1, d5
    1148: 3dc543e5     	ldr	q5, [sp, #5376]
    114c: 3dc543e6     	ldr	q6, [sp, #5376]
    1150: 5fc690a5     	fmul.d	d5, d5, v6[0]
    1154: 1e652821     	fadd	d1, d1, d5
    1158: 3dc547e5     	ldr	q5, [sp, #5392]
    115c: 3dc547f5     	ldr	q21, [sp, #5392]
    1160: 5fc592a5     	fmul.d	d5, d21, v5[0]
    1164: 1e652821     	fadd	d1, d1, d5
    1168: 3dc54be5     	ldr	q5, [sp, #5408]
    116c: 3dc54bf6     	ldr	q22, [sp, #5408]
    1170: 5fc592c5     	fmul.d	d5, d22, v5[0]
    1174: 1e652821     	fadd	d1, d1, d5
    1178: 3dc54fe6     	ldr	q6, [sp, #5424]
    117c: 3dc54ffe     	ldr	q30, [sp, #5424]
    1180: 5fde90c5     	fmul.d	d5, d6, v30[0]
    1184: 1e652821     	fadd	d1, d1, d5
    1188: 3dc553f4     	ldr	q20, [sp, #5440]
    118c: 3dc553f5     	ldr	q21, [sp, #5440]
    1190: 5fd59285     	fmul.d	d5, d20, v21[0]
    1194: 1e652821     	fadd	d1, d1, d5
    1198: 3dc557e5     	ldr	q5, [sp, #5456]
    119c: 3dc557f3     	ldr	q19, [sp, #5456]
    11a0: 5fc59265     	fmul.d	d5, d19, v5[0]
    11a4: 1e652821     	fadd	d1, d1, d5
    11a8: 4e083c20     	mov.d	x0, v1[0]
    11ac: 924c2800     	and	x0, x0, #0x7ff0000000000000
    11b0: d2effe08     	mov	x8, #9218868437227405312
    11b4: eb08001f     	cmp	x0, x8
    11b8: 54004580     	b.eq	0x1a68 <_mech_compact_numeric_5+0x1a68>
    11bc: 1e682020     	fcmp	d1, d8
    11c0: 5400454d     	b.le	0x1a68 <_mech_compact_numeric_5+0x1a68>
    11c4: 1e61c03f     	fsqrt	d31, d1
    11c8: d28003e0     	mov	x0, #31
    11cc: 9b007c29     	mul	x9, x1, x0
    11d0: fc2968bf     	str	d31, [x5, x9]
    11d4: fc2169f9     	str	d25, [x15, x1]
    11d8: 1e7f1b28     	fdiv	d8, d25, d31
    11dc: fc216868     	str	d8, [x3, x1]
    11e0: 9b077c28     	mul	x8, x1, x7
    11e4: fc2868c8     	str	d8, [x6, x8]
    11e8: 4ea81d18     	mov.16b	v24, v8
    11ec: 9103c1e0     	add	x0, x15, #240
    11f0: fc216812     	str	d18, [x0, x1]
    11f4: 1e7f1a49     	fdiv	d9, d18, d31
    11f8: 9103c060     	add	x0, x3, #240
    11fc: fc216809     	str	d9, [x0, x1]
    1200: 910020c0     	add	x0, x6, #8
    1204: fc286809     	str	d9, [x0, x8]
    1208: 3d85a7e9     	str	q9, [sp, #5776]
    120c: 910781e0     	add	x0, x15, #480
    1210: fc21681d     	str	d29, [x0, x1]
    1214: 1e7f1baa     	fdiv	d10, d29, d31
    1218: 91078060     	add	x0, x3, #480
    121c: fc21680a     	str	d10, [x0, x1]
    1220: 910040c0     	add	x0, x6, #16
    1224: fc28680a     	str	d10, [x0, x8]
    1228: 3d85a3ea     	str	q10, [sp, #5760]
    122c: 910b41e0     	add	x0, x15, #720
    1230: fc21681c     	str	d28, [x0, x1]
    1234: 1e7f1b8b     	fdiv	d11, d28, d31
    1238: 910b4060     	add	x0, x3, #720
    123c: fc21680b     	str	d11, [x0, x1]
    1240: 910060c0     	add	x0, x6, #24
    1244: fc28680b     	str	d11, [x0, x8]
    1248: 3d859feb     	str	q11, [sp, #5744]
    124c: 910f01e0     	add	x0, x15, #960
    1250: fc216803     	str	d3, [x0, x1]
    1254: 1e7f186c     	fdiv	d12, d3, d31
    1258: 910f0060     	add	x0, x3, #960
    125c: fc21680c     	str	d12, [x0, x1]
    1260: 910080c0     	add	x0, x6, #32
    1264: fc28680c     	str	d12, [x0, x8]
    1268: 3d859bec     	str	q12, [sp, #5728]
    126c: 9112c1e0     	add	x0, x15, #1200
    1270: fc216800     	str	d0, [x0, x1]
    1274: 1e7f180d     	fdiv	d13, d0, d31
    1278: 9112c060     	add	x0, x3, #1200
    127c: fc21680d     	str	d13, [x0, x1]
    1280: 9100a0c0     	add	x0, x6, #40
    1284: fc28680d     	str	d13, [x0, x8]
    1288: 3d8597ed     	str	q13, [sp, #5712]
    128c: 911681e0     	add	x0, x15, #1440
    1290: fc216802     	str	d2, [x0, x1]
    1294: 1e7f184e     	fdiv	d14, d2, d31
    1298: 91168060     	add	x0, x3, #1440
    129c: fc21680e     	str	d14, [x0, x1]
    12a0: 9100c0c0     	add	x0, x6, #48
    12a4: fc28680e     	str	d14, [x0, x8]
    12a8: 3d8593ee     	str	q14, [sp, #5696]
    12ac: 911a41e0     	add	x0, x15, #1680
    12b0: fc216804     	str	d4, [x0, x1]
    12b4: 1e7f188f     	fdiv	d15, d4, d31
    12b8: 911a4060     	add	x0, x3, #1680
    12bc: fc21680f     	str	d15, [x0, x1]
    12c0: 9100e0ca     	add	x10, x6, #56
    12c4: fc28694f     	str	d15, [x10, x8]
    12c8: 3d858fef     	str	q15, [sp, #5680]
    12cc: 911e01ea     	add	x10, x15, #1920
    12d0: fc216951     	str	d17, [x10, x1]
    12d4: 1e7f1a2f     	fdiv	d15, d17, d31
    12d8: 911e006a     	add	x10, x3, #1920
    12dc: fc21694f     	str	d15, [x10, x1]
    12e0: 910100ca     	add	x10, x6, #64
    12e4: fc28694f     	str	d15, [x10, x8]
    12e8: 9121c1ea     	add	x10, x15, #2160
    12ec: 3dc52ff0     	ldr	q16, [sp, #5296]
    12f0: fc216950     	str	d16, [x10, x1]
    12f4: 1e7f1a1a     	fdiv	d26, d16, d31
    12f8: 9121c06a     	add	x10, x3, #2160
    12fc: fc21695a     	str	d26, [x10, x1]
    1300: 910120ca     	add	x10, x6, #72
    1304: fc28695a     	str	d26, [x10, x8]
    1308: 912581ea     	add	x10, x15, #2400
    130c: 3dc533f0     	ldr	q16, [sp, #5312]
    1310: fc216950     	str	d16, [x10, x1]
    1314: 1e7f1a1b     	fdiv	d27, d16, d31
    1318: 9125806a     	add	x10, x3, #2400
    131c: fc21695b     	str	d27, [x10, x1]
    1320: 910140ca     	add	x10, x6, #80
    1324: fc28695b     	str	d27, [x10, x8]
    1328: 912941eb     	add	x11, x15, #2640
    132c: fc216967     	str	d7, [x11, x1]
    1330: 1e7f18fe     	fdiv	d30, d7, d31
    1334: 9129406c     	add	x12, x3, #2640
    1338: fc21699e     	str	d30, [x12, x1]
    133c: 910160cd     	add	x13, x6, #88
    1340: fc2869be     	str	d30, [x13, x8]
    1344: 912d01ee     	add	x14, x15, #2880
    1348: 3dc53be5     	ldr	q5, [sp, #5344]
    134c: fc2169c5     	str	d5, [x14, x1]
    1350: 1e7f18a8     	fdiv	d8, d5, d31
    1354: 912d0060     	add	x0, x3, #2880
    1358: fc216808     	str	d8, [x0, x1]
    135c: 910180c0     	add	x0, x6, #96
    1360: fc286808     	str	d8, [x0, x8]
    1364: 9130c1e0     	add	x0, x15, #3120
    1368: fc216817     	str	d23, [x0, x1]
    136c: 1e7f1ae9     	fdiv	d9, d23, d31
    1370: 9130c060     	add	x0, x3, #3120
    1374: fc216809     	str	d9, [x0, x1]
    1378: 9101a0c0     	add	x0, x6, #104
    137c: fc286809     	str	d9, [x0, x8]
    1380: 913481e0     	add	x0, x15, #3360
    1384: 3dc543e1     	ldr	q1, [sp, #5376]
    1388: fc216801     	str	d1, [x0, x1]
    138c: 1e7f182a     	fdiv	d10, d1, d31
    1390: 91348060     	add	x0, x3, #3360
    1394: fc21680a     	str	d10, [x0, x1]
    1398: 9101c0c0     	add	x0, x6, #112
    139c: fc28680a     	str	d10, [x0, x8]
    13a0: 913841e0     	add	x0, x15, #3600
    13a4: 3dc547f5     	ldr	q21, [sp, #5392]
    13a8: fc216815     	str	d21, [x0, x1]
    13ac: 1e7f1aab     	fdiv	d11, d21, d31
    13b0: 91384060     	add	x0, x3, #3600
    13b4: fc21680b     	str	d11, [x0, x1]
    13b8: 9101e0c0     	add	x0, x6, #120
    13bc: fc28680b     	str	d11, [x0, x8]
    13c0: 913c01e0     	add	x0, x15, #3840
    13c4: fc216816     	str	d22, [x0, x1]
    13c8: 1e7f1acc     	fdiv	d12, d22, d31
    13cc: 913c0060     	add	x0, x3, #3840
    13d0: fc21680c     	str	d12, [x0, x1]
    13d4: 910200c0     	add	x0, x6, #128
    13d8: fc28680c     	str	d12, [x0, x8]
    13dc: 913fc1e0     	add	x0, x15, #4080
    13e0: fc216806     	str	d6, [x0, x1]
    13e4: 1e7f18cd     	fdiv	d13, d6, d31
    13e8: 913fc060     	add	x0, x3, #4080
    13ec: fc21680d     	str	d13, [x0, x1]
    13f0: 910220c0     	add	x0, x6, #136
    13f4: fc28680d     	str	d13, [x0, x8]
    13f8: d2821c00     	mov	x0, #4320
    13fc: 8b0001e0     	add	x0, x15, x0
    1400: fc216814     	str	d20, [x0, x1]
    1404: 1e7f1a8e     	fdiv	d14, d20, d31
    1408: d2821c00     	mov	x0, #4320
    140c: 8b000060     	add	x0, x3, x0
    1410: fc21680e     	str	d14, [x0, x1]
    1414: 910240c0     	add	x0, x6, #144
    1418: fc28680e     	str	d14, [x0, x8]
    141c: d2823a00     	mov	x0, #4560
    1420: 8b0001e0     	add	x0, x15, x0
    1424: fc216813     	str	d19, [x0, x1]
    1428: 1e7f1a7f     	fdiv	d31, d19, d31
    142c: d2823a00     	mov	x0, #4560
    1430: 8b000060     	add	x0, x3, x0
    1434: fc21681f     	str	d31, [x0, x1]
    1438: 910260c0     	add	x0, x6, #152
    143c: fc28681f     	str	d31, [x0, x8]
    1440: 5e180721     	mov	d1, v25[1]
    1444: 4eb81f10     	mov.16b	v16, v24
    1448: 3d858be1     	str	q1, [sp, #5664]
    144c: 5fd99a01     	fmul.d	d1, d16, v25[1]
    1450: 3dc5abe6     	ldr	q6, [sp, #5792]
    1454: 1e6128c1     	fadd	d1, d6, d1
    1458: 5e180659     	mov	d25, v18[1]
    145c: 3dc5a7f0     	ldr	q16, [sp, #5776]
    1460: 5fd29a05     	fmul.d	d5, d16, v18[1]
    1464: 1e652821     	fadd	d1, d1, d5
    1468: 5e1807a5     	mov	d5, v29[1]
    146c: 3dc5a3f2     	ldr	q18, [sp, #5760]
    1470: 3d8587e5     	str	q5, [sp, #5648]
    1474: 5fdd9a45     	fmul.d	d5, d18, v29[1]
    1478: 1e652821     	fadd	d1, d1, d5
    147c: 5e18079d     	mov	d29, v28[1]
    1480: 3dc59ff7     	ldr	q23, [sp, #5744]
    1484: 5fdc9ae5     	fmul.d	d5, d23, v28[1]
    1488: 1e652821     	fadd	d1, d1, d5
    148c: 5e18047c     	mov	d28, v3[1]
    1490: 3dc59be5     	ldr	q5, [sp, #5728]
    1494: 5fc398a3     	fmul.d	d3, d5, v3[1]
    1498: 1e632821     	fadd	d1, d1, d3
    149c: 5e180403     	mov	d3, v0[1]
    14a0: 3dc597e5     	ldr	q5, [sp, #5712]
    14a4: 5fc098a0     	fmul.d	d0, d5, v0[1]
    14a8: 1e602820     	fadd	d0, d1, d0
    14ac: 5e180441     	mov	d1, v2[1]
    14b0: 3d8583e1     	str	q1, [sp, #5632]
    14b4: 3dc593e1     	ldr	q1, [sp, #5696]
    14b8: 5fc29821     	fmul.d	d1, d1, v2[1]
    14bc: 1e612800     	fadd	d0, d0, d1
    14c0: 5e180481     	mov	d1, v4[1]
    14c4: 3d857fe1     	str	q1, [sp, #5616]
    14c8: 3dc58fe1     	ldr	q1, [sp, #5680]
    14cc: 5fc49821     	fmul.d	d1, d1, v4[1]
    14d0: 1e612800     	fadd	d0, d0, d1
    14d4: 5e180621     	mov	d1, v17[1]
    14d8: 3d857be1     	str	q1, [sp, #5600]
    14dc: 5fd199e1     	fmul.d	d1, d15, v17[1]
    14e0: 1e612800     	fadd	d0, d0, d1
    14e4: 3dc52ff1     	ldr	q17, [sp, #5296]
    14e8: 5e18062f     	mov	d15, v17[1]
    14ec: 5fd19b41     	fmul.d	d1, d26, v17[1]
    14f0: 1e612800     	fadd	d0, d0, d1
    14f4: 3dc533f8     	ldr	q24, [sp, #5312]
    14f8: 5e180718     	mov	d24, v24[1]
    14fc: 3dc533e1     	ldr	q1, [sp, #5312]
    1500: 5fc19b61     	fmul.d	d1, d27, v1[1]
    1504: 1e612800     	fadd	d0, d0, d1
    1508: 5e1804e7     	mov	d7, v7[1]
    150c: 3dc537e1     	ldr	q1, [sp, #5328]
    1510: 5fc19bc1     	fmul.d	d1, d30, v1[1]
    1514: 1e612800     	fadd	d0, d0, d1
    1518: 3dc53be5     	ldr	q5, [sp, #5344]
    151c: 5e1804a1     	mov	d1, v5[1]
    1520: 3d8577e1     	str	q1, [sp, #5584]
    1524: 5fc59901     	fmul.d	d1, d8, v5[1]
    1528: 1e612800     	fadd	d0, d0, d1
    152c: 3dc53ff7     	ldr	q23, [sp, #5360]
    1530: 5e1806e1     	mov	d1, v23[1]
    1534: 3d8573e1     	str	q1, [sp, #5568]
    1538: 5fd79921     	fmul.d	d1, d9, v23[1]
    153c: 1e612800     	fadd	d0, d0, d1
    1540: 3dc543e1     	ldr	q1, [sp, #5376]
    1544: 5e180425     	mov	d5, v1[1]
    1548: 3d856fe5     	str	q5, [sp, #5552]
    154c: 5fc19941     	fmul.d	d1, d10, v1[1]
    1550: 1e612800     	fadd	d0, d0, d1
    1554: 5e1806a2     	mov	d2, v21[1]
    1558: 3d856be2     	str	q2, [sp, #5536]
    155c: 5fd59961     	fmul.d	d1, d11, v21[1]
    1560: 1e612800     	fadd	d0, d0, d1
    1564: 5e1806c4     	mov	d4, v22[1]
    1568: 3d8567e4     	str	q4, [sp, #5520]
    156c: 5fd69981     	fmul.d	d1, d12, v22[1]
    1570: 1e612800     	fadd	d0, d0, d1
    1574: 3dc54fe6     	ldr	q6, [sp, #5424]
    1578: 5e1804c9     	mov	d9, v6[1]
    157c: 3d8563e9     	str	q9, [sp, #5504]
    1580: 5fc699a1     	fmul.d	d1, d13, v6[1]
    1584: 1e612800     	fadd	d0, d0, d1
    1588: 5e18068b     	mov	d11, v20[1]
    158c: 3d855feb     	str	q11, [sp, #5488]
    1590: 5fd499c1     	fmul.d	d1, d14, v20[1]
    1594: 1e612800     	fadd	d0, d0, d1
    1598: 5e18066b     	mov	d11, v19[1]
    159c: 3d855beb     	str	q11, [sp, #5472]
    15a0: 5fd39be1     	fmul.d	d1, d31, v19[1]
    15a4: 1e612813     	fadd	d19, d0, d1
    15a8: 910020a0     	add	x0, x5, #8
    15ac: fc296813     	str	d19, [x0, x9]
    15b0: fc6868d7     	ldr	d23, [x6, x8]
    15b4: 910020c0     	add	x0, x6, #8
    15b8: fc686816     	ldr	d22, [x0, x8]
    15bc: 910040c0     	add	x0, x6, #16
    15c0: fc686815     	ldr	d21, [x0, x8]
    15c4: 910060c0     	add	x0, x6, #24
    15c8: fc686814     	ldr	d20, [x0, x8]
    15cc: 910080c0     	add	x0, x6, #32
    15d0: fc686801     	ldr	d1, [x0, x8]
    15d4: 9100a0c0     	add	x0, x6, #40
    15d8: fc68681a     	ldr	d26, [x0, x8]
    15dc: 9100c0c0     	add	x0, x6, #48
    15e0: fc686805     	ldr	d5, [x0, x8]
    15e4: 9100e0c0     	add	x0, x6, #56
    15e8: fc686802     	ldr	d2, [x0, x8]
    15ec: 910100c0     	add	x0, x6, #64
    15f0: fc686804     	ldr	d4, [x0, x8]
    15f4: 910120c0     	add	x0, x6, #72
    15f8: fc686809     	ldr	d9, [x0, x8]
    15fc: 910140c0     	add	x0, x6, #80
    1600: fc686812     	ldr	d18, [x0, x8]
    1604: 910160c0     	add	x0, x6, #88
    1608: fc686811     	ldr	d17, [x0, x8]
    160c: 910180c0     	add	x0, x6, #96
    1610: fc686810     	ldr	d16, [x0, x8]
    1614: 9101a0c0     	add	x0, x6, #104
    1618: fc68680b     	ldr	d11, [x0, x8]
    161c: 9101c0c0     	add	x0, x6, #112
    1620: fc686806     	ldr	d6, [x0, x8]
    1624: 9101e0c0     	add	x0, x6, #120
    1628: fc68680e     	ldr	d14, [x0, x8]
    162c: 910200c0     	add	x0, x6, #128
    1630: fc686800     	ldr	d0, [x0, x8]
    1634: 910220c0     	add	x0, x6, #136
    1638: fc68680d     	ldr	d13, [x0, x8]
    163c: 910240c0     	add	x0, x6, #144
    1640: fc68680c     	ldr	d12, [x0, x8]
    1644: 910260c0     	add	x0, x6, #152
    1648: fc68680a     	ldr	d10, [x0, x8]
    164c: 1e730af7     	fmul	d23, d23, d19
    1650: 3dc58bfb     	ldr	q27, [sp, #5664]
    1654: 1e773b68     	fsub	d8, d27, d23
    1658: 1e680917     	fmul	d23, d8, d8
    165c: 3dc5abff     	ldr	q31, [sp, #5792]
    1660: 1e772bf7     	fadd	d23, d31, d23
    1664: 1e730ad6     	fmul	d22, d22, d19
    1668: 1e763b3f     	fsub	d31, d25, d22
    166c: 1e7f0bf6     	fmul	d22, d31, d31
    1670: 1e762af6     	fadd	d22, d23, d22
    1674: 1e730ab5     	fmul	d21, d21, d19
    1678: 3dc587f9     	ldr	q25, [sp, #5648]
    167c: 1e753b3e     	fsub	d30, d25, d21
    1680: 1e7e0bd5     	fmul	d21, d30, d30
    1684: 1e752ad5     	fadd	d21, d22, d21
    1688: 1e730a94     	fmul	d20, d20, d19
    168c: 1e743bbd     	fsub	d29, d29, d20
    1690: 1e7d0bb4     	fmul	d20, d29, d29
    1694: 1e742ab4     	fadd	d20, d21, d20
    1698: 1e730821     	fmul	d1, d1, d19
    169c: 1e613b9b     	fsub	d27, d28, d1
    16a0: 1e7b0b61     	fmul	d1, d27, d27
    16a4: 1e612a81     	fadd	d1, d20, d1
    16a8: 1e730b54     	fmul	d20, d26, d19
    16ac: 1e74387a     	fsub	d26, d3, d20
    16b0: 1e7a0b43     	fmul	d3, d26, d26
    16b4: 1e632821     	fadd	d1, d1, d3
    16b8: 1e7308a3     	fmul	d3, d5, d19
    16bc: 3dc583e5     	ldr	q5, [sp, #5632]
    16c0: 1e6338bc     	fsub	d28, d5, d3
    16c4: 1e7c0b83     	fmul	d3, d28, d28
    16c8: 1e632821     	fadd	d1, d1, d3
    16cc: 1e730842     	fmul	d2, d2, d19
    16d0: 3dc57fe3     	ldr	q3, [sp, #5616]
    16d4: 1e623879     	fsub	d25, d3, d2
    16d8: 1e790b22     	fmul	d2, d25, d25
    16dc: 1e622821     	fadd	d1, d1, d2
    16e0: 1e730882     	fmul	d2, d4, d19
    16e4: 3dc57be3     	ldr	q3, [sp, #5600]
    16e8: 1e623875     	fsub	d21, d3, d2
    16ec: 1e750aa2     	fmul	d2, d21, d21
    16f0: 1e622821     	fadd	d1, d1, d2
    16f4: 1e730922     	fmul	d2, d9, d19
    16f8: 1e6239f4     	fsub	d20, d15, d2
    16fc: 1e740a82     	fmul	d2, d20, d20
    1700: 1e622821     	fadd	d1, d1, d2
    1704: 1e730a42     	fmul	d2, d18, d19
    1708: 1e623b12     	fsub	d18, d24, d2
    170c: 1e720a42     	fmul	d2, d18, d18
    1710: 1e622821     	fadd	d1, d1, d2
    1714: 1e730a22     	fmul	d2, d17, d19
    1718: 1e6238f1     	fsub	d17, d7, d2
    171c: 1e710a22     	fmul	d2, d17, d17
    1720: 1e622821     	fadd	d1, d1, d2
    1724: 1e730a02     	fmul	d2, d16, d19
    1728: 3dc577e7     	ldr	q7, [sp, #5584]
    172c: 1e6238f0     	fsub	d16, d7, d2
    1730: 1e700a02     	fmul	d2, d16, d16
    1734: 1e622821     	fadd	d1, d1, d2
    1738: 1e730962     	fmul	d2, d11, d19
    173c: 3dc573e3     	ldr	q3, [sp, #5568]
    1740: 1e623867     	fsub	d7, d3, d2
    1744: 1e6708e2     	fmul	d2, d7, d7
    1748: 1e622821     	fadd	d1, d1, d2
    174c: 1e7308c2     	fmul	d2, d6, d19
    1750: 3dc56fe5     	ldr	q5, [sp, #5552]
    1754: 1e6238a6     	fsub	d6, d5, d2
    1758: 1e6608c2     	fmul	d2, d6, d6
    175c: 1e622821     	fadd	d1, d1, d2
    1760: 1e7309c2     	fmul	d2, d14, d19
    1764: 3dc56bf6     	ldr	q22, [sp, #5536]
    1768: 1e623ac5     	fsub	d5, d22, d2
    176c: 1e6508a2     	fmul	d2, d5, d5
    1770: 1e622821     	fadd	d1, d1, d2
    1774: 1e730800     	fmul	d0, d0, d19
    1778: 3dc567e4     	ldr	q4, [sp, #5520]
    177c: 1e603884     	fsub	d4, d4, d0
    1780: 1e640880     	fmul	d0, d4, d4
    1784: 1e602820     	fadd	d0, d1, d0
    1788: 1e7309a1     	fmul	d1, d13, d19
    178c: 3dc563e9     	ldr	q9, [sp, #5504]
    1790: 1e613922     	fsub	d2, d9, d1
    1794: 1e620841     	fmul	d1, d2, d2
    1798: 1e612800     	fadd	d0, d0, d1
    179c: 1e730981     	fmul	d1, d12, d19
    17a0: 3dc55feb     	ldr	q11, [sp, #5488]
    17a4: 1e613961     	fsub	d1, d11, d1
    17a8: 1e610823     	fmul	d3, d1, d1
    17ac: 1e632803     	fadd	d3, d0, d3
    17b0: 1e730940     	fmul	d0, d10, d19
    17b4: 3dc55beb     	ldr	q11, [sp, #5472]
    17b8: 1e603960     	fsub	d0, d11, d0
    17bc: 1e600813     	fmul	d19, d0, d0
    17c0: 1e732863     	fadd	d3, d3, d19
    17c4: 4e083c60     	mov.d	x0, v3[0]
    17c8: 924c2800     	and	x0, x0, #0x7ff0000000000000
    17cc: d2effe0a     	mov	x10, #9218868437227405312
    17d0: eb0a001f     	cmp	x0, x10
    17d4: 540014a0     	b.eq	0x1a68 <_mech_compact_numeric_5+0x1a68>
    17d8: 3dc5abf3     	ldr	q19, [sp, #5792]
    17dc: 1e732060     	fcmp	d3, d19
    17e0: 5400144d     	b.le	0x1a68 <_mech_compact_numeric_5+0x1a68>
    17e4: 1e61c063     	fsqrt	d3, d3
    17e8: 9103e0a0     	add	x0, x5, #248
    17ec: fc296803     	str	d3, [x0, x9]
    17f0: 910021e0     	add	x0, x15, #8
    17f4: fc216808     	str	d8, [x0, x1]
    17f8: 1e631913     	fdiv	d19, d8, d3
    17fc: 91002060     	add	x0, x3, #8
    1800: fc216813     	str	d19, [x0, x1]
    1804: 910280c0     	add	x0, x6, #160
    1808: fc286813     	str	d19, [x0, x8]
    180c: 9103e1e0     	add	x0, x15, #248
    1810: fc21681f     	str	d31, [x0, x1]
    1814: 1e631bf3     	fdiv	d19, d31, d3
    1818: 9103e060     	add	x0, x3, #248
    181c: fc216813     	str	d19, [x0, x1]
    1820: 9102a0c0     	add	x0, x6, #168
    1824: fc286813     	str	d19, [x0, x8]
    1828: 9107a1e0     	add	x0, x15, #488
    182c: fc21681e     	str	d30, [x0, x1]
    1830: 1e631bd3     	fdiv	d19, d30, d3
    1834: 9107a060     	add	x0, x3, #488
    1838: fc216813     	str	d19, [x0, x1]
    183c: 9102c0c0     	add	x0, x6, #176
    1840: fc286813     	str	d19, [x0, x8]
    1844: 910b61e0     	add	x0, x15, #728
    1848: fc21681d     	str	d29, [x0, x1]
    184c: 1e631bb3     	fdiv	d19, d29, d3
    1850: 910b6060     	add	x0, x3, #728
    1854: fc216813     	str	d19, [x0, x1]
    1858: 9102e0c0     	add	x0, x6, #184
    185c: fc286813     	str	d19, [x0, x8]
    1860: 910f21e0     	add	x0, x15, #968
    1864: fc21681b     	str	d27, [x0, x1]
    1868: 1e631b73     	fdiv	d19, d27, d3
    186c: 910f2060     	add	x0, x3, #968
    1870: fc216813     	str	d19, [x0, x1]
    1874: 910300c0     	add	x0, x6, #192
    1878: fc286813     	str	d19, [x0, x8]
    187c: 9112e1e0     	add	x0, x15, #1208
    1880: fc21681a     	str	d26, [x0, x1]
    1884: 1e631b53     	fdiv	d19, d26, d3
    1888: 9112e060     	add	x0, x3, #1208
    188c: fc216813     	str	d19, [x0, x1]
    1890: 910320c0     	add	x0, x6, #200
    1894: fc286813     	str	d19, [x0, x8]
    1898: 9116a1e9     	add	x9, x15, #1448
    189c: fc21693c     	str	d28, [x9, x1]
    18a0: 1e631b93     	fdiv	d19, d28, d3
    18a4: 9116a069     	add	x9, x3, #1448
    18a8: fc216933     	str	d19, [x9, x1]
    18ac: 910340c9     	add	x9, x6, #208
    18b0: fc286933     	str	d19, [x9, x8]
    18b4: 911a61e9     	add	x9, x15, #1688
    18b8: fc216939     	str	d25, [x9, x1]
    18bc: 1e631b33     	fdiv	d19, d25, d3
    18c0: 911a6069     	add	x9, x3, #1688
    18c4: fc216933     	str	d19, [x9, x1]
    18c8: 910360c9     	add	x9, x6, #216
    18cc: fc286933     	str	d19, [x9, x8]
    18d0: 911e21e9     	add	x9, x15, #1928
    18d4: fc216935     	str	d21, [x9, x1]
    18d8: 1e631ab3     	fdiv	d19, d21, d3
    18dc: 911e2069     	add	x9, x3, #1928
    18e0: fc216933     	str	d19, [x9, x1]
    18e4: 910380c9     	add	x9, x6, #224
    18e8: fc286933     	str	d19, [x9, x8]
    18ec: 9121e1ea     	add	x10, x15, #2168
    18f0: fc216954     	str	d20, [x10, x1]
    18f4: 1e631a93     	fdiv	d19, d20, d3
    18f8: 9121e06b     	add	x11, x3, #2168
    18fc: fc216973     	str	d19, [x11, x1]
    1900: 9103a0cc     	add	x12, x6, #232
    1904: fc286993     	str	d19, [x12, x8]
    1908: 9125a1ed     	add	x13, x15, #2408
    190c: fc2169b2     	str	d18, [x13, x1]
    1910: 1e631a52     	fdiv	d18, d18, d3
    1914: 9125a06e     	add	x14, x3, #2408
    1918: fc2169d2     	str	d18, [x14, x1]
    191c: 9103c0c0     	add	x0, x6, #240
    1920: fc286812     	str	d18, [x0, x8]
    1924: 912961e0     	add	x0, x15, #2648
    1928: fc216811     	str	d17, [x0, x1]
    192c: 1e631a31     	fdiv	d17, d17, d3
    1930: 91296060     	add	x0, x3, #2648
    1934: fc216811     	str	d17, [x0, x1]
    1938: 9103e0c0     	add	x0, x6, #248
    193c: fc286811     	str	d17, [x0, x8]
    1940: 912d21e0     	add	x0, x15, #2888
    1944: fc216810     	str	d16, [x0, x1]
    1948: 1e631a14     	fdiv	d20, d16, d3
    194c: 912d2060     	add	x0, x3, #2888
    1950: fc216814     	str	d20, [x0, x1]
    1954: 910400c0     	add	x0, x6, #256
    1958: fc286814     	str	d20, [x0, x8]
    195c: 9130e1e0     	add	x0, x15, #3128
    1960: fc216807     	str	d7, [x0, x1]
    1964: 1e6318f7     	fdiv	d23, d7, d3
    1968: 9130e060     	add	x0, x3, #3128
    196c: fc216817     	str	d23, [x0, x1]
    1970: 910420c0     	add	x0, x6, #264
    1974: fc286817     	str	d23, [x0, x8]
    1978: 9134a1e0     	add	x0, x15, #3368
    197c: fc216806     	str	d6, [x0, x1]
    1980: 1e6318da     	fdiv	d26, d6, d3
    1984: 9134a060     	add	x0, x3, #3368
    1988: fc21681a     	str	d26, [x0, x1]
    198c: 910440c0     	add	x0, x6, #272
    1990: fc28681a     	str	d26, [x0, x8]
    1994: 913861e0     	add	x0, x15, #3608
    1998: fc216805     	str	d5, [x0, x1]
    199c: 1e6318bd     	fdiv	d29, d5, d3
    19a0: 91386060     	add	x0, x3, #3608
    19a4: fc21681d     	str	d29, [x0, x1]
    19a8: 910460c0     	add	x0, x6, #280
    19ac: fc28681d     	str	d29, [x0, x8]
    19b0: 913c21e0     	add	x0, x15, #3848
    19b4: fc216804     	str	d4, [x0, x1]
    19b8: 1e631884     	fdiv	d4, d4, d3
    19bc: 913c2060     	add	x0, x3, #3848
    19c0: fc216804     	str	d4, [x0, x1]
    19c4: 910480c0     	add	x0, x6, #288
    19c8: fc286804     	str	d4, [x0, x8]
    19cc: 913fe1e0     	add	x0, x15, #4088
    19d0: fc216802     	str	d2, [x0, x1]
    19d4: 1e631842     	fdiv	d2, d2, d3
    19d8: 913fe060     	add	x0, x3, #4088
    19dc: fc216802     	str	d2, [x0, x1]
    19e0: 9104a0c0     	add	x0, x6, #296
    19e4: fc286802     	str	d2, [x0, x8]
    19e8: d2821d00     	mov	x0, #4328
    19ec: 8b0001e0     	add	x0, x15, x0
    19f0: fc216801     	str	d1, [x0, x1]
    19f4: 1e631821     	fdiv	d1, d1, d3
    19f8: d2821d00     	mov	x0, #4328
    19fc: 8b000060     	add	x0, x3, x0
    1a00: fc216801     	str	d1, [x0, x1]
    1a04: 9104c0c0     	add	x0, x6, #304
    1a08: fc286801     	str	d1, [x0, x8]
    1a0c: d2823b00     	mov	x0, #4568
    1a10: 8b0001e0     	add	x0, x15, x0
    1a14: fc216800     	str	d0, [x0, x1]
    1a18: 1e631800     	fdiv	d0, d0, d3
    1a1c: d2823b00     	mov	x0, #4568
    1a20: 8b000060     	add	x0, x3, x0
    1a24: fc216800     	str	d0, [x0, x1]
    1a28: 9104e0c0     	add	x0, x6, #312
    1a2c: fc286800     	str	d0, [x0, x8]
    1a30: 91004021     	add	x1, x1, #16
    1a34: f103c03f     	cmp	x1, #240
    1a38: 54ff9b43     	b.lo	0xda0 <_mech_compact_numeric_5+0xda0>
    1a3c: 52926080     	mov	w0, #37636
    1a40: 72a00020     	movk	w0, #1, lsl #16
    1a44: d2801d21     	mov	x1, #233
    1a48: d282d810     	mov	x16, #5824
    1a4c: 8b3063ff     	add	sp, sp, x16
    1a50: 6cc127e8     	ldp	d8, d9, [sp], #16
    1a54: 6cc12fea     	ldp	d10, d11, [sp], #16
    1a58: 6cc137ec     	ldp	d12, d13, [sp], #16
    1a5c: 6cc13fee     	ldp	d14, d15, [sp], #16
    1a60: a8c17bfd     	ldp	x29, x30, [sp], #16
    1a64: d65f0fff     	retab
    1a68: d28000a0     	mov	x0, #5
    1a6c: f9000040     	str	x0, [x2]
    1a70: 52926060     	mov	w0, #37635
    1a74: 72a00020     	movk	w0, #1, lsl #16
    1a78: 14000092     	b	0x1cc0 <_mech_compact_numeric_5+0x1cc0>
    1a7c: 4ea91d20     	mov.16b	v0, v9
    1a80: 4ea81d02     	mov.16b	v2, v8
    1a84: 4eaa1d43     	mov.16b	v3, v10
    1a88: 4ebb1f64     	mov.16b	v4, v27
    1a8c: 4eba1f51     	mov.16b	v17, v26
    1a90: 4eab1d7d     	mov.16b	v29, v11
    1a94: 3dc00165     	ldr	q5, [x11]
    1a98: 3dc02977     	ldr	q23, [x11, #160]
    1a9c: 3dc00561     	ldr	q1, [x11, #16]
    1aa0: 3dc02d76     	ldr	q22, [x11, #176]
    1aa4: 3dc00975     	ldr	q21, [x11, #32]
    1aa8: 3dc03166     	ldr	q6, [x11, #192]
    1aac: 3dc00d74     	ldr	q20, [x11, #48]
    1ab0: 3dc03573     	ldr	q19, [x11, #208]
    1ab4: 3dc01170     	ldr	q16, [x11, #64]
    1ab8: 3dc0397f     	ldr	q31, [x11, #224]
    1abc: 3dc0156f     	ldr	q15, [x11, #80]
    1ac0: 3dc03d6e     	ldr	q14, [x11, #240]
    1ac4: 3dc0196d     	ldr	q13, [x11, #96]
    1ac8: 3dc0416c     	ldr	q12, [x11, #256]
    1acc: 3dc01d6b     	ldr	q11, [x11, #112]
    1ad0: 3dc0456a     	ldr	q10, [x11, #272]
    1ad4: 3dc02169     	ldr	q9, [x11, #128]
    1ad8: 3dc04968     	ldr	q8, [x11, #288]
    1adc: 3dc0257b     	ldr	q27, [x11, #144]
    1ae0: 3dc04d7a     	ldr	q26, [x11, #304]
    1ae4: 9103c108     	add	x8, x8, #240
    1ae8: 4fc593c7     	fmul.2d	v7, v30, v5[0]
    1aec: 4ee7d739     	fsub.2d	v25, v25, v7
    1af0: 4fd79327     	fmul.2d	v7, v25, v23[0]
    1af4: 3dc5aff8     	ldr	q24, [sp, #5808]
    1af8: 4e67d707     	fadd.2d	v7, v24, v7
    1afc: 4fc59bc5     	fmul.2d	v5, v30, v5[1]
    1b00: 4ee5d652     	fsub.2d	v18, v18, v5
    1b04: 4fd79a45     	fmul.2d	v5, v18, v23[1]
    1b08: 4e65d4e5     	fadd.2d	v5, v7, v5
    1b0c: 4fc193c7     	fmul.2d	v7, v30, v1[0]
    1b10: 4ee7d7bd     	fsub.2d	v29, v29, v7
    1b14: 4fd693a7     	fmul.2d	v7, v29, v22[0]
    1b18: 4e67d4a5     	fadd.2d	v5, v5, v7
    1b1c: 4fc19bc1     	fmul.2d	v1, v30, v1[1]
    1b20: 4ee1d79c     	fsub.2d	v28, v28, v1
    1b24: 4fd69b81     	fmul.2d	v1, v28, v22[1]
    1b28: 4e61d4a1     	fadd.2d	v1, v5, v1
    1b2c: 4fd593c5     	fmul.2d	v5, v30, v21[0]
    1b30: 4ee5d463     	fsub.2d	v3, v3, v5
    1b34: 4fc69065     	fmul.2d	v5, v3, v6[0]
    1b38: 4e65d421     	fadd.2d	v1, v1, v5
    1b3c: 4fd59bc5     	fmul.2d	v5, v30, v21[1]
    1b40: 4ee5d400     	fsub.2d	v0, v0, v5
    1b44: 4fc69805     	fmul.2d	v5, v0, v6[1]
    1b48: 4e65d421     	fadd.2d	v1, v1, v5
    1b4c: 4fd493c5     	fmul.2d	v5, v30, v20[0]
    1b50: 4ee5d442     	fsub.2d	v2, v2, v5
    1b54: 4fd39045     	fmul.2d	v5, v2, v19[0]
    1b58: 4e65d421     	fadd.2d	v1, v1, v5
    1b5c: 4fd49bc5     	fmul.2d	v5, v30, v20[1]
    1b60: 4ee5d484     	fsub.2d	v4, v4, v5
    1b64: 4fd39885     	fmul.2d	v5, v4, v19[1]
    1b68: 4e65d421     	fadd.2d	v1, v1, v5
    1b6c: 4fd093c5     	fmul.2d	v5, v30, v16[0]
    1b70: 4ee5d631     	fsub.2d	v17, v17, v5
    1b74: 4fdf9225     	fmul.2d	v5, v17, v31[0]
    1b78: 4e65d421     	fadd.2d	v1, v1, v5
    1b7c: 4fd09bc5     	fmul.2d	v5, v30, v16[1]
    1b80: 3dc52fe6     	ldr	q6, [sp, #5296]
    1b84: 4ee5d4c5     	fsub.2d	v5, v6, v5
    1b88: 3d852fe5     	str	q5, [sp, #5296]
    1b8c: 4fdf98a5     	fmul.2d	v5, v5, v31[1]
    1b90: 4e65d421     	fadd.2d	v1, v1, v5
    1b94: 4fcf93c5     	fmul.2d	v5, v30, v15[0]
    1b98: 3dc533e6     	ldr	q6, [sp, #5312]
    1b9c: 4ee5d4c5     	fsub.2d	v5, v6, v5
    1ba0: 3d8533e5     	str	q5, [sp, #5312]
    1ba4: 4fce90a5     	fmul.2d	v5, v5, v14[0]
    1ba8: 4e65d421     	fadd.2d	v1, v1, v5
    1bac: 4fcf9bc5     	fmul.2d	v5, v30, v15[1]
    1bb0: 3dc537e7     	ldr	q7, [sp, #5328]
    1bb4: 4ee5d4e7     	fsub.2d	v7, v7, v5
    1bb8: 3d8537e7     	str	q7, [sp, #5328]
    1bbc: 4fce98e5     	fmul.2d	v5, v7, v14[1]
    1bc0: 4e65d421     	fadd.2d	v1, v1, v5
    1bc4: 4fcd93c5     	fmul.2d	v5, v30, v13[0]
    1bc8: 3dc53be6     	ldr	q6, [sp, #5344]
    1bcc: 4ee5d4c5     	fsub.2d	v5, v6, v5
    1bd0: 3d853be5     	str	q5, [sp, #5344]
    1bd4: 4fcc90a5     	fmul.2d	v5, v5, v12[0]
    1bd8: 4e65d421     	fadd.2d	v1, v1, v5
    1bdc: 4fcd9bc5     	fmul.2d	v5, v30, v13[1]
    1be0: 3dc53ff7     	ldr	q23, [sp, #5360]
    1be4: 4ee5d6f7     	fsub.2d	v23, v23, v5
    1be8: 3d853ff7     	str	q23, [sp, #5360]
    1bec: 4fcc9ae5     	fmul.2d	v5, v23, v12[1]
    1bf0: 4e65d421     	fadd.2d	v1, v1, v5
    1bf4: 4fcb93c5     	fmul.2d	v5, v30, v11[0]
    1bf8: 3dc543ff     	ldr	q31, [sp, #5376]
    1bfc: 4ee5d7ff     	fsub.2d	v31, v31, v5
    1c00: 4ebf1fe5     	mov.16b	v5, v31
    1c04: 3d8543ff     	str	q31, [sp, #5376]
    1c08: 4fca90a5     	fmul.2d	v5, v5, v10[0]
    1c0c: 4e65d421     	fadd.2d	v1, v1, v5
    1c10: 4fcb9bc5     	fmul.2d	v5, v30, v11[1]
    1c14: 3dc547f5     	ldr	q21, [sp, #5392]
    1c18: 4ee5d6b5     	fsub.2d	v21, v21, v5
    1c1c: 3d8547f5     	str	q21, [sp, #5392]
    1c20: 4fca9aa5     	fmul.2d	v5, v21, v10[1]
    1c24: 4e65d421     	fadd.2d	v1, v1, v5
    1c28: 4fc993c5     	fmul.2d	v5, v30, v9[0]
    1c2c: 3dc54bf6     	ldr	q22, [sp, #5408]
    1c30: 4ee5d6d6     	fsub.2d	v22, v22, v5
    1c34: 3d854bf6     	str	q22, [sp, #5408]
    1c38: 4fc892c5     	fmul.2d	v5, v22, v8[0]
    1c3c: 4e65d421     	fadd.2d	v1, v1, v5
    1c40: 4fc99bc5     	fmul.2d	v5, v30, v9[1]
    1c44: 3dc54fe6     	ldr	q6, [sp, #5424]
    1c48: 4ee5d4c6     	fsub.2d	v6, v6, v5
    1c4c: 3d854fe6     	str	q6, [sp, #5424]
    1c50: 4fc898c5     	fmul.2d	v5, v6, v8[1]
    1c54: 4e65d421     	fadd.2d	v1, v1, v5
    1c58: 4fdb93c5     	fmul.2d	v5, v30, v27[0]
    1c5c: 3dc553f4     	ldr	q20, [sp, #5440]
    1c60: 4ee5d694     	fsub.2d	v20, v20, v5
    1c64: 3d8553f4     	str	q20, [sp, #5440]
    1c68: 4fda9285     	fmul.2d	v5, v20, v26[0]
    1c6c: 4e65d421     	fadd.2d	v1, v1, v5
    1c70: 4fdb9bc5     	fmul.2d	v5, v30, v27[1]
    1c74: 3dc557f3     	ldr	q19, [sp, #5456]
    1c78: 4ee5d673     	fsub.2d	v19, v19, v5
    1c7c: 3d8557f3     	str	q19, [sp, #5456]
    1c80: 4fda9a65     	fmul.2d	v5, v19, v26[1]
    1c84: 4e65d43e     	fadd.2d	v30, v1, v5
    1c88: aa0a03eb     	mov	x11, x10
    1c8c: 4ea21c48     	mov.16b	v8, v2
    1c90: 4ea01c09     	mov.16b	v9, v0
    1c94: 4ea31c6a     	mov.16b	v10, v3
    1c98: 4ebd1fab     	mov.16b	v11, v29
    1c9c: 4eb11e3a     	mov.16b	v26, v17
    1ca0: 4ea41c9b     	mov.16b	v27, v4
    1ca4: 17fffcae     	b	0xf5c <_mech_compact_numeric_5+0xf5c>
    1ca8: d2801c40     	mov	x0, #226
    1cac: f9000040     	str	x0, [x2]
    1cb0: d2800080     	mov	x0, #4
    1cb4: 14000003     	b	0x1cc0 <_mech_compact_numeric_5+0x1cc0>
    1cb8: d2801a21     	mov	x1, #209
    1cbc: f9000041     	str	x1, [x2]
    1cc0: f9400041     	ldr	x1, [x2]
    1cc4: d282d810     	mov	x16, #5824
    1cc8: 8b3063ff     	add	sp, sp, x16
    1ccc: 6cc127e8     	ldp	d8, d9, [sp], #16
    1cd0: 6cc12fea     	ldp	d10, d11, [sp], #16
    1cd4: 6cc137ec     	ldp	d12, d13, [sp], #16
    1cd8: 6cc13fee     	ldp	d14, d15, [sp], #16
    1cdc: a8c17bfd     	ldp	x29, x30, [sp], #16
    1ce0: d65f0fff     	retab
		...
