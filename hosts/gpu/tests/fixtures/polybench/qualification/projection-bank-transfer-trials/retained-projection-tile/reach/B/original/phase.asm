
/private/tmp/mech-polybench-optimization/retained-projection-tile/qualified/entry/gramschmidt/original/entry.o:	file format mach-o arm64

Disassembly of section __TEXT,__text:

0000000000000000 <_mech_compact_numeric_5>:
       0: d503237f     	pacibsp
       4: a9bf7bfd     	stp	x29, x30, [sp, #-16]!
       8: 910003fd     	mov	x29, sp
       c: f81f0ff5     	str	x21, [sp, #-16]!
      10: a9bf53f3     	stp	x19, x20, [sp, #-16]!
      14: fc1f0fee     	str	d14, [sp, #-16]!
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
      78: 540060c1     	b.ne	0xc90 <_mech_compact_numeric_5+0xc90>
      7c: 14000003     	b	0x88 <_mech_compact_numeric_5+0x88>
      80: eb0400bf     	cmp	x5, x4
      84: 540003e9     	b.ls	0x100 <_mech_compact_numeric_5+0x100>
      88: f9404020     	ldr	x0, [x1, #128]
      8c: f100001f     	cmp	x0, #0
      90: 9a9f17e0     	cset	x0, eq
      94: 0a000060     	and	w0, w3, w0
      98: 53001c00     	uxtb	w0, w0
      9c: b40001a0     	cbz	x0, 0xd0 <_mech_compact_numeric_5+0xd0>
      a0: d2802580     	mov	x0, #300
      a4: d2effe01     	mov	x1, #9218868437227405312
      a8: 4e080c20     	dup.2d	v0, x1
      ac: 3dc002a1     	ldr	q1, [x21]
      b0: 4e201c21     	and.16b	v1, v1, v0
      b4: 6ee08c21     	cmeq.2d	v1, v1, v0
      b8: 6ea1a421     	umaxp.4s	v1, v1, v1
      bc: 4e083c21     	mov.d	x1, v1[0]
      c0: b5005de1     	cbnz	x1, 0xc7c <_mech_compact_numeric_5+0xc7c>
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
      ec: fc4107ee     	ldr	d14, [sp], #16
      f0: a8c153f3     	ldp	x19, x20, [sp], #16
      f4: f84107f5     	ldr	x21, [sp], #16
      f8: a8c17bfd     	ldp	x29, x30, [sp], #16
      fc: d65f0fff     	retab
     100: d10004ab     	sub	x11, x5, #1
     104: f100797f     	cmp	x11, #30
     108: 54005ba2     	b.hs	0xc7c <_mech_compact_numeric_5+0xc7c>
     10c: d10004a9     	sub	x9, x5, #1
     110: 8b090d0a     	add	x10, x8, x9, lsl #3
     114: fd400140     	ldr	d0, [x10]
     118: fd40795f     	ldr	d31, [x10, #240]
     11c: fd40f15e     	ldr	d30, [x10, #480]
     120: fd41695d     	ldr	d29, [x10, #720]
     124: fd41e15c     	ldr	d28, [x10, #960]
     128: fd42595b     	ldr	d27, [x10, #1200]
     12c: fd42d15a     	ldr	d26, [x10, #1440]
     130: fd434959     	ldr	d25, [x10, #1680]
     134: fd43c158     	ldr	d24, [x10, #1920]
     138: fd443957     	ldr	d23, [x10, #2160]
     13c: fd44b156     	ldr	d22, [x10, #2400]
     140: fd452955     	ldr	d21, [x10, #2640]
     144: fd45a154     	ldr	d20, [x10, #2880]
     148: fd461953     	ldr	d19, [x10, #3120]
     14c: fd469152     	ldr	d18, [x10, #3360]
     150: fd470951     	ldr	d17, [x10, #3600]
     154: fd478150     	ldr	d16, [x10, #3840]
     158: fd47f947     	ldr	d7, [x10, #4080]
     15c: fd487146     	ldr	d6, [x10, #4320]
     160: fd48e945     	ldr	d5, [x10, #4560]
     164: 0f000401     	movi.2s	v1, #0
     168: 1e600800     	fmul	d0, d0, d0
     16c: 1e602820     	fadd	d0, d1, d0
     170: 1e7f0bff     	fmul	d31, d31, d31
     174: 1e7f281f     	fadd	d31, d0, d31
     178: 1e7e0bde     	fmul	d30, d30, d30
     17c: 1e7e2bfe     	fadd	d30, d31, d30
     180: 1e7d0bbd     	fmul	d29, d29, d29
     184: 1e7d2bdd     	fadd	d29, d30, d29
     188: 1e7c0b9c     	fmul	d28, d28, d28
     18c: 1e7c2bbc     	fadd	d28, d29, d28
     190: 1e7b0b7b     	fmul	d27, d27, d27
     194: 1e7b2b9b     	fadd	d27, d28, d27
     198: 1e7a0b5a     	fmul	d26, d26, d26
     19c: 1e7a2b7a     	fadd	d26, d27, d26
     1a0: 1e790b39     	fmul	d25, d25, d25
     1a4: 1e792b59     	fadd	d25, d26, d25
     1a8: 1e780b18     	fmul	d24, d24, d24
     1ac: 1e782b38     	fadd	d24, d25, d24
     1b0: 1e770af7     	fmul	d23, d23, d23
     1b4: 1e772b17     	fadd	d23, d24, d23
     1b8: 1e760ad6     	fmul	d22, d22, d22
     1bc: 1e762af6     	fadd	d22, d23, d22
     1c0: 1e750ab5     	fmul	d21, d21, d21
     1c4: 1e752ad5     	fadd	d21, d22, d21
     1c8: 1e740a94     	fmul	d20, d20, d20
     1cc: 1e742ab4     	fadd	d20, d21, d20
     1d0: 1e730a73     	fmul	d19, d19, d19
     1d4: 1e732a93     	fadd	d19, d20, d19
     1d8: 1e720a52     	fmul	d18, d18, d18
     1dc: 1e722a72     	fadd	d18, d19, d18
     1e0: 1e710a31     	fmul	d17, d17, d17
     1e4: 1e712a51     	fadd	d17, d18, d17
     1e8: 1e700a10     	fmul	d16, d16, d16
     1ec: 1e702a30     	fadd	d16, d17, d16
     1f0: 1e6708e7     	fmul	d7, d7, d7
     1f4: 1e672a07     	fadd	d7, d16, d7
     1f8: 1e6608c6     	fmul	d6, d6, d6
     1fc: 1e6628e6     	fadd	d6, d7, d6
     200: 1e6508a5     	fmul	d5, d5, d5
     204: 1e6528c5     	fadd	d5, d6, d5
     208: 4e083cac     	mov.d	x12, v5[0]
     20c: 924c298c     	and	x12, x12, #0x7ff0000000000000
     210: d2effe0d     	mov	x13, #9218868437227405312
     214: eb0d019f     	cmp	x12, x13
     218: 54005320     	b.eq	0xc7c <_mech_compact_numeric_5+0xc7c>
     21c: 8b090cee     	add	x14, x7, x9, lsl #3
     220: f100797f     	cmp	x11, #30
     224: 540052c2     	b.hs	0xc7c <_mech_compact_numeric_5+0xc7c>
     228: fd400152     	ldr	d18, [x10]
     22c: fd407951     	ldr	d17, [x10, #240]
     230: 1e604250     	fmov	d16, d18
     234: 6e180630     	mov.d	v16[1], v17[0]
     238: 1e61c0b2     	fsqrt	d18, d5
     23c: 4e080654     	dup.2d	v20, v18[0]
     240: 6e74fe11     	fdiv.2d	v17, v16, v20
     244: fd0001d1     	str	d17, [x14]
     248: 5e180633     	mov	d19, v17[1]
     24c: fd0079d3     	str	d19, [x14, #240]
     250: fd40f155     	ldr	d21, [x10, #480]
     254: fd416953     	ldr	d19, [x10, #720]
     258: 1e6042b5     	fmov	d21, d21
     25c: 6e180675     	mov.d	v21[1], v19[0]
     260: 6e74feb3     	fdiv.2d	v19, v21, v20
     264: fd00f1d3     	str	d19, [x14, #480]
     268: 5e180675     	mov	d21, v19[1]
     26c: fd0169d5     	str	d21, [x14, #720]
     270: fd41e156     	ldr	d22, [x10, #960]
     274: fd425955     	ldr	d21, [x10, #1200]
     278: 1e6042d6     	fmov	d22, d22
     27c: 6e1806b6     	mov.d	v22[1], v21[0]
     280: 6e74fed5     	fdiv.2d	v21, v22, v20
     284: fd01e1d5     	str	d21, [x14, #960]
     288: 5e1806b6     	mov	d22, v21[1]
     28c: fd0259d6     	str	d22, [x14, #1200]
     290: fd42d158     	ldr	d24, [x10, #1440]
     294: fd434957     	ldr	d23, [x10, #1680]
     298: 1e604316     	fmov	d22, d24
     29c: 6e1806f6     	mov.d	v22[1], v23[0]
     2a0: 6e74fed7     	fdiv.2d	v23, v22, v20
     2a4: fd02d1d7     	str	d23, [x14, #1440]
     2a8: 5e1806f8     	mov	d24, v23[1]
     2ac: fd0349d8     	str	d24, [x14, #1680]
     2b0: fd43c15a     	ldr	d26, [x10, #1920]
     2b4: fd443959     	ldr	d25, [x10, #2160]
     2b8: 1e604358     	fmov	d24, d26
     2bc: 6e180738     	mov.d	v24[1], v25[0]
     2c0: 6e74ff19     	fdiv.2d	v25, v24, v20
     2c4: fd03c1d9     	str	d25, [x14, #1920]
     2c8: 5e18073a     	mov	d26, v25[1]
     2cc: fd0439da     	str	d26, [x14, #2160]
     2d0: fd44b15c     	ldr	d28, [x10, #2400]
     2d4: fd45295b     	ldr	d27, [x10, #2640]
     2d8: 1e60439a     	fmov	d26, d28
     2dc: 6e18077a     	mov.d	v26[1], v27[0]
     2e0: 6e74ff5b     	fdiv.2d	v27, v26, v20
     2e4: fd04b1db     	str	d27, [x14, #2400]
     2e8: 5e18077c     	mov	d28, v27[1]
     2ec: fd0529dc     	str	d28, [x14, #2640]
     2f0: fd45a15e     	ldr	d30, [x10, #2880]
     2f4: fd46195d     	ldr	d29, [x10, #3120]
     2f8: 1e6043dc     	fmov	d28, d30
     2fc: 6e1807bc     	mov.d	v28[1], v29[0]
     300: 6e74ff9d     	fdiv.2d	v29, v28, v20
     304: fd05a1dd     	str	d29, [x14, #2880]
     308: 5e1807be     	mov	d30, v29[1]
     30c: fd0619de     	str	d30, [x14, #3120]
     310: fd469140     	ldr	d0, [x10, #3360]
     314: fd47095f     	ldr	d31, [x10, #3600]
     318: 1e60401e     	fmov	d30, d0
     31c: 6e1807fe     	mov.d	v30[1], v31[0]
     320: 6e74ffdf     	fdiv.2d	v31, v30, v20
     324: fd0691df     	str	d31, [x14, #3360]
     328: 5e1807e0     	mov	d0, v31[1]
     32c: fd0709c0     	str	d0, [x14, #3600]
     330: fd478141     	ldr	d1, [x10, #3840]
     334: fd47f940     	ldr	d0, [x10, #4080]
     338: 1e604021     	fmov	d1, d1
     33c: 6e180401     	mov.d	v1[1], v0[0]
     340: 6e74fc20     	fdiv.2d	v0, v1, v20
     344: fd0781c0     	str	d0, [x14, #3840]
     348: 5e180401     	mov	d1, v0[1]
     34c: fd07f9c1     	str	d1, [x14, #4080]
     350: fd487142     	ldr	d2, [x10, #4320]
     354: fd48e941     	ldr	d1, [x10, #4560]
     358: 1e604042     	fmov	d2, d2
     35c: 6e180422     	mov.d	v2[1], v1[0]
     360: 6e74fc41     	fdiv.2d	v1, v2, v20
     364: fd0871c1     	str	d1, [x14, #4320]
     368: 5e180422     	mov	d2, v1[1]
     36c: fd08e9c2     	str	d2, [x14, #4560]
     370: 4f00e403     	movi.16b	v3, #0
     374: d2effe00     	mov	x0, #9218868437227405312
     378: 4e080c02     	dup.2d	v2, x0
     37c: 4e221e24     	and.16b	v4, v17, v2
     380: 6ee28c84     	cmeq.2d	v4, v4, v2
     384: 4ea41c63     	orr.16b	v3, v3, v4
     388: 4e221e64     	and.16b	v4, v19, v2
     38c: 6ee28c84     	cmeq.2d	v4, v4, v2
     390: 4ea41c63     	orr.16b	v3, v3, v4
     394: 4e221ea4     	and.16b	v4, v21, v2
     398: 6ee28c84     	cmeq.2d	v4, v4, v2
     39c: 4ea41c63     	orr.16b	v3, v3, v4
     3a0: 4e221ee4     	and.16b	v4, v23, v2
     3a4: 6ee28c84     	cmeq.2d	v4, v4, v2
     3a8: 4ea41c63     	orr.16b	v3, v3, v4
     3ac: 4e221f24     	and.16b	v4, v25, v2
     3b0: 6ee28c84     	cmeq.2d	v4, v4, v2
     3b4: 4ea41c63     	orr.16b	v3, v3, v4
     3b8: 4e221f64     	and.16b	v4, v27, v2
     3bc: 6ee28c84     	cmeq.2d	v4, v4, v2
     3c0: 4ea41c63     	orr.16b	v3, v3, v4
     3c4: 4e221fa4     	and.16b	v4, v29, v2
     3c8: 6ee28c84     	cmeq.2d	v4, v4, v2
     3cc: 4ea41c63     	orr.16b	v3, v3, v4
     3d0: 4e221fe4     	and.16b	v4, v31, v2
     3d4: 6ee28c84     	cmeq.2d	v4, v4, v2
     3d8: 4ea41c63     	orr.16b	v3, v3, v4
     3dc: 4e221c04     	and.16b	v4, v0, v2
     3e0: 6ee28c84     	cmeq.2d	v4, v4, v2
     3e4: 4ea41c63     	orr.16b	v3, v3, v4
     3e8: 4e221c24     	and.16b	v4, v1, v2
     3ec: 6ee28c82     	cmeq.2d	v2, v4, v2
     3f0: 4ea21c62     	orr.16b	v2, v3, v2
     3f4: 6ea2a442     	umaxp.4s	v2, v2, v2
     3f8: 4e083c40     	mov.d	x0, v2[0]
     3fc: b5004400     	cbnz	x0, 0xc7c <_mech_compact_numeric_5+0xc7c>
     400: 4e083e40     	mov.d	x0, v18[0]
     404: 924c2800     	and	x0, x0, #0x7ff0000000000000
     408: d2effe0a     	mov	x10, #9218868437227405312
     40c: eb0a001f     	cmp	x0, x10
     410: 54004360     	b.eq	0xc7c <_mech_compact_numeric_5+0xc7c>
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
     450: 8b0b0d0c     	add	x12, x8, x11, lsl #3
     454: 8b0b0ea8     	add	x8, x21, x11, lsl #3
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
     48c: fd461990     	ldr	d16, [x12, #3120]
     490: fd469187     	ldr	d7, [x12, #3360]
     494: fd470986     	ldr	d6, [x12, #3600]
     498: fd478185     	ldr	d5, [x12, #3840]
     49c: fd47f984     	ldr	d4, [x12, #4080]
     4a0: fd487183     	ldr	d3, [x12, #4320]
     4a4: fd48e982     	ldr	d2, [x12, #4560]
     4a8: 5fd191ad     	fmul.d	d13, d13, v17[0]
     4ac: 0f00040e     	movi.2s	v14, #0
     4b0: 1e6d29cd     	fadd	d13, d14, d13
     4b4: 5fd1998c     	fmul.d	d12, d12, v17[1]
     4b8: 1e6c29ac     	fadd	d12, d13, d12
     4bc: 5fd3916b     	fmul.d	d11, d11, v19[0]
     4c0: 1e6b298b     	fadd	d11, d12, d11
     4c4: 5fd3994a     	fmul.d	d10, d10, v19[1]
     4c8: 1e6a296a     	fadd	d10, d11, d10
     4cc: 5fd59129     	fmul.d	d9, d9, v21[0]
     4d0: 1e692949     	fadd	d9, d10, d9
     4d4: 5fd59908     	fmul.d	d8, d8, v21[1]
     4d8: 1e682928     	fadd	d8, d9, d8
     4dc: 5fd793de     	fmul.d	d30, d30, v23[0]
     4e0: 1e7e291e     	fadd	d30, d8, d30
     4e4: 5fd79b9c     	fmul.d	d28, d28, v23[1]
     4e8: 1e7c2bdc     	fadd	d28, d30, d28
     4ec: 5fd9935a     	fmul.d	d26, d26, v25[0]
     4f0: 1e7a2b9a     	fadd	d26, d28, d26
     4f4: 5fd99b18     	fmul.d	d24, d24, v25[1]
     4f8: 1e782b58     	fadd	d24, d26, d24
     4fc: 5fdb92d6     	fmul.d	d22, d22, v27[0]
     500: 1e762b16     	fadd	d22, d24, d22
     504: 5fdb9a94     	fmul.d	d20, d20, v27[1]
     508: 1e742ad4     	fadd	d20, d22, d20
     50c: 5fdd9252     	fmul.d	d18, d18, v29[0]
     510: 1e722a92     	fadd	d18, d20, d18
     514: 5fdd9a10     	fmul.d	d16, d16, v29[1]
     518: 1e702a50     	fadd	d16, d18, d16
     51c: 5fdf90e7     	fmul.d	d7, d7, v31[0]
     520: 1e672a07     	fadd	d7, d16, d7
     524: 5fdf98c6     	fmul.d	d6, d6, v31[1]
     528: 1e6628e6     	fadd	d6, d7, d6
     52c: 5fc090a5     	fmul.d	d5, d5, v0[0]
     530: 1e6528c5     	fadd	d5, d6, d5
     534: 5fc09884     	fmul.d	d4, d4, v0[1]
     538: 1e6428a4     	fadd	d4, d5, d4
     53c: 5fc19063     	fmul.d	d3, d3, v1[0]
     540: 1e632883     	fadd	d3, d4, d3
     544: 5fc19842     	fmul.d	d2, d2, v1[1]
     548: 1e622862     	fadd	d2, d3, d2
     54c: fc2b7942     	str	d2, [x10, x11, lsl #3]
     550: fd400183     	ldr	d3, [x12]
     554: 5fd19044     	fmul.d	d4, d2, v17[0]
     558: 1e643863     	fsub	d3, d3, d4
     55c: fd000103     	str	d3, [x8]
     560: fd407983     	ldr	d3, [x12, #240]
     564: 5fd19844     	fmul.d	d4, d2, v17[1]
     568: 1e643863     	fsub	d3, d3, d4
     56c: fd007903     	str	d3, [x8, #240]
     570: fd40f183     	ldr	d3, [x12, #480]
     574: 5fd39044     	fmul.d	d4, d2, v19[0]
     578: 1e643863     	fsub	d3, d3, d4
     57c: fd00f103     	str	d3, [x8, #480]
     580: fd416983     	ldr	d3, [x12, #720]
     584: 5fd39844     	fmul.d	d4, d2, v19[1]
     588: 1e643863     	fsub	d3, d3, d4
     58c: fd016903     	str	d3, [x8, #720]
     590: fd41e183     	ldr	d3, [x12, #960]
     594: 5fd59044     	fmul.d	d4, d2, v21[0]
     598: 1e643863     	fsub	d3, d3, d4
     59c: fd01e103     	str	d3, [x8, #960]
     5a0: fd425983     	ldr	d3, [x12, #1200]
     5a4: 5fd59844     	fmul.d	d4, d2, v21[1]
     5a8: 1e643863     	fsub	d3, d3, d4
     5ac: fd025903     	str	d3, [x8, #1200]
     5b0: fd42d183     	ldr	d3, [x12, #1440]
     5b4: 5fd79044     	fmul.d	d4, d2, v23[0]
     5b8: 1e643863     	fsub	d3, d3, d4
     5bc: fd02d103     	str	d3, [x8, #1440]
     5c0: fd434983     	ldr	d3, [x12, #1680]
     5c4: 5fd79844     	fmul.d	d4, d2, v23[1]
     5c8: 1e643863     	fsub	d3, d3, d4
     5cc: fd034903     	str	d3, [x8, #1680]
     5d0: fd43c183     	ldr	d3, [x12, #1920]
     5d4: 5fd99044     	fmul.d	d4, d2, v25[0]
     5d8: 1e643863     	fsub	d3, d3, d4
     5dc: fd03c103     	str	d3, [x8, #1920]
     5e0: fd443983     	ldr	d3, [x12, #2160]
     5e4: 5fd99844     	fmul.d	d4, d2, v25[1]
     5e8: 1e643863     	fsub	d3, d3, d4
     5ec: fd043903     	str	d3, [x8, #2160]
     5f0: fd44b184     	ldr	d4, [x12, #2400]
     5f4: 5fdb9045     	fmul.d	d5, d2, v27[0]
     5f8: 1e653884     	fsub	d4, d4, d5
     5fc: fd04b104     	str	d4, [x8, #2400]
     600: fd452985     	ldr	d5, [x12, #2640]
     604: 5fdb9846     	fmul.d	d6, d2, v27[1]
     608: 1e6638a5     	fsub	d5, d5, d6
     60c: fd052905     	str	d5, [x8, #2640]
     610: fd45a186     	ldr	d6, [x12, #2880]
     614: 5fdd9047     	fmul.d	d7, d2, v29[0]
     618: 1e6738c6     	fsub	d6, d6, d7
     61c: fd05a106     	str	d6, [x8, #2880]
     620: fd461987     	ldr	d7, [x12, #3120]
     624: 5fdd9850     	fmul.d	d16, d2, v29[1]
     628: 1e7038e7     	fsub	d7, d7, d16
     62c: fd061907     	str	d7, [x8, #3120]
     630: fd469190     	ldr	d16, [x12, #3360]
     634: 5fdf9051     	fmul.d	d17, d2, v31[0]
     638: 1e713a10     	fsub	d16, d16, d17
     63c: fd069110     	str	d16, [x8, #3360]
     640: fd470990     	ldr	d16, [x12, #3600]
     644: 5fdf9851     	fmul.d	d17, d2, v31[1]
     648: 1e713a10     	fsub	d16, d16, d17
     64c: fd070910     	str	d16, [x8, #3600]
     650: fd478190     	ldr	d16, [x12, #3840]
     654: 5fc09051     	fmul.d	d17, d2, v0[0]
     658: 1e713a10     	fsub	d16, d16, d17
     65c: fd078110     	str	d16, [x8, #3840]
     660: fd47f990     	ldr	d16, [x12, #4080]
     664: 5fc09851     	fmul.d	d17, d2, v0[1]
     668: 1e713a10     	fsub	d16, d16, d17
     66c: fd07f910     	str	d16, [x8, #4080]
     670: fd487190     	ldr	d16, [x12, #4320]
     674: 5fc19051     	fmul.d	d17, d2, v1[0]
     678: 1e713a10     	fsub	d16, d16, d17
     67c: fd087110     	str	d16, [x8, #4320]
     680: fd48e990     	ldr	d16, [x12, #4560]
     684: 5fc19851     	fmul.d	d17, d2, v1[1]
     688: 1e713a10     	fsub	d16, d16, d17
     68c: fd08e910     	str	d16, [x8, #4560]
     690: d2800020     	mov	x0, #1
     694: 910004a8     	add	x8, x5, #1
     698: eb05011f     	cmp	x8, x5
     69c: 54003023     	b.lo	0xca0 <_mech_compact_numeric_5+0xca0>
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
     6d8: 3dc169b8     	ldr	q24, [x13, #1440]
     6dc: 3dc1a5b6     	ldr	q22, [x13, #1680]
     6e0: 3dc1e1b4     	ldr	q20, [x13, #1920]
     6e4: 3dc21db2     	ldr	q18, [x13, #2160]
     6e8: 3dc259b0     	ldr	q16, [x13, #2400]
     6ec: 3dc295a7     	ldr	q7, [x13, #2640]
     6f0: 3dc2d1a6     	ldr	q6, [x13, #2880]
     6f4: 3dc30da5     	ldr	q5, [x13, #3120]
     6f8: 3dc349a4     	ldr	q4, [x13, #3360]
     6fc: 3dc385a3     	ldr	q3, [x13, #3600]
     700: 3dc3c1a2     	ldr	q2, [x13, #3840]
     704: 3dc3fdbe     	ldr	q30, [x13, #4080]
     708: 3dc439bc     	ldr	q28, [x13, #4320]
     70c: 3dc475ba     	ldr	q26, [x13, #4560]
     710: 4f00e40e     	movi.16b	v14, #0
     714: 4fd191ad     	fmul.2d	v13, v13, v17[0]
     718: 4e6dd5cd     	fadd.2d	v13, v14, v13
     71c: 4fd1998c     	fmul.2d	v12, v12, v17[1]
     720: 4e6cd5ac     	fadd.2d	v12, v13, v12
     724: 4fd3916b     	fmul.2d	v11, v11, v19[0]
     728: 4e6bd58b     	fadd.2d	v11, v12, v11
     72c: 4fd3994a     	fmul.2d	v10, v10, v19[1]
     730: 4e6ad56a     	fadd.2d	v10, v11, v10
     734: 4fd59129     	fmul.2d	v9, v9, v21[0]
     738: 4e69d549     	fadd.2d	v9, v10, v9
     73c: 4fd59908     	fmul.2d	v8, v8, v21[1]
     740: 4e68d528     	fadd.2d	v8, v9, v8
     744: 4fd79318     	fmul.2d	v24, v24, v23[0]
     748: 4e78d518     	fadd.2d	v24, v8, v24
     74c: 4fd79ad6     	fmul.2d	v22, v22, v23[1]
     750: 4e76d716     	fadd.2d	v22, v24, v22
     754: 4fd99294     	fmul.2d	v20, v20, v25[0]
     758: 4e74d6d4     	fadd.2d	v20, v22, v20
     75c: 4fd99a52     	fmul.2d	v18, v18, v25[1]
     760: 4e72d692     	fadd.2d	v18, v20, v18
     764: 4fdb9210     	fmul.2d	v16, v16, v27[0]
     768: 4e70d650     	fadd.2d	v16, v18, v16
     76c: 4fdb98e7     	fmul.2d	v7, v7, v27[1]
     770: 4e67d607     	fadd.2d	v7, v16, v7
     774: 4fdd90c6     	fmul.2d	v6, v6, v29[0]
     778: 4e66d4e6     	fadd.2d	v6, v7, v6
     77c: 4fdd98a5     	fmul.2d	v5, v5, v29[1]
     780: 4e65d4c5     	fadd.2d	v5, v6, v5
     784: 4fdf9084     	fmul.2d	v4, v4, v31[0]
     788: 4e64d4a4     	fadd.2d	v4, v5, v4
     78c: 4fdf9863     	fmul.2d	v3, v3, v31[1]
     790: 4e63d483     	fadd.2d	v3, v4, v3
     794: 4fc09042     	fmul.2d	v2, v2, v0[0]
     798: 4e62d462     	fadd.2d	v2, v3, v2
     79c: 4fc09bde     	fmul.2d	v30, v30, v0[1]
     7a0: 4e7ed45e     	fadd.2d	v30, v2, v30
     7a4: 4fc1939c     	fmul.2d	v28, v28, v1[0]
     7a8: 4e7cd7dc     	fadd.2d	v28, v30, v28
     7ac: 4fc19b5a     	fmul.2d	v26, v26, v1[1]
     7b0: 4e7ad79a     	fadd.2d	v26, v28, v26
     7b4: 3cae695a     	str	q26, [x10, x14]
     7b8: 3dc001bc     	ldr	q28, [x13]
     7bc: 4fd1935e     	fmul.2d	v30, v26, v17[0]
     7c0: 4efed79c     	fsub.2d	v28, v28, v30
     7c4: 3d80019c     	str	q28, [x12]
     7c8: 3dc03dbc     	ldr	q28, [x13, #240]
     7cc: 4fd19b5e     	fmul.2d	v30, v26, v17[1]
     7d0: 4efed79c     	fsub.2d	v28, v28, v30
     7d4: 3d803d9c     	str	q28, [x12, #240]
     7d8: 3dc079be     	ldr	q30, [x13, #480]
     7dc: 4fd39342     	fmul.2d	v2, v26, v19[0]
     7e0: 4ee2d7de     	fsub.2d	v30, v30, v2
     7e4: 3d80799e     	str	q30, [x12, #480]
     7e8: 3dc0b5be     	ldr	q30, [x13, #720]
     7ec: 4fd39b42     	fmul.2d	v2, v26, v19[1]
     7f0: 4ee2d7de     	fsub.2d	v30, v30, v2
     7f4: 3d80b59e     	str	q30, [x12, #720]
     7f8: 3dc0f1a2     	ldr	q2, [x13, #960]
     7fc: 4fd59343     	fmul.2d	v3, v26, v21[0]
     800: 4ee3d442     	fsub.2d	v2, v2, v3
     804: 3d80f182     	str	q2, [x12, #960]
     808: 3dc12da2     	ldr	q2, [x13, #1200]
     80c: 4fd59b43     	fmul.2d	v3, v26, v21[1]
     810: 4ee3d442     	fsub.2d	v2, v2, v3
     814: 3d812d82     	str	q2, [x12, #1200]
     818: 3dc169a2     	ldr	q2, [x13, #1440]
     81c: 4fd79343     	fmul.2d	v3, v26, v23[0]
     820: 4ee3d442     	fsub.2d	v2, v2, v3
     824: 3d816982     	str	q2, [x12, #1440]
     828: 3dc1a5a2     	ldr	q2, [x13, #1680]
     82c: 4fd79b43     	fmul.2d	v3, v26, v23[1]
     830: 4ee3d442     	fsub.2d	v2, v2, v3
     834: 3d81a582     	str	q2, [x12, #1680]
     838: 3dc1e1a2     	ldr	q2, [x13, #1920]
     83c: 4fd99343     	fmul.2d	v3, v26, v25[0]
     840: 4ee3d442     	fsub.2d	v2, v2, v3
     844: 3d81e182     	str	q2, [x12, #1920]
     848: 3dc21da2     	ldr	q2, [x13, #2160]
     84c: 4fd99b43     	fmul.2d	v3, v26, v25[1]
     850: 4ee3d442     	fsub.2d	v2, v2, v3
     854: 3d821d82     	str	q2, [x12, #2160]
     858: 3dc259a2     	ldr	q2, [x13, #2400]
     85c: 4fdb9343     	fmul.2d	v3, v26, v27[0]
     860: 4ee3d442     	fsub.2d	v2, v2, v3
     864: 3d825982     	str	q2, [x12, #2400]
     868: 3dc295a2     	ldr	q2, [x13, #2640]
     86c: 4fdb9b43     	fmul.2d	v3, v26, v27[1]
     870: 4ee3d442     	fsub.2d	v2, v2, v3
     874: 3d829582     	str	q2, [x12, #2640]
     878: 3dc2d1a2     	ldr	q2, [x13, #2880]
     87c: 4fdd9343     	fmul.2d	v3, v26, v29[0]
     880: 4ee3d442     	fsub.2d	v2, v2, v3
     884: 3d82d182     	str	q2, [x12, #2880]
     888: 3dc30da2     	ldr	q2, [x13, #3120]
     88c: 4fdd9b43     	fmul.2d	v3, v26, v29[1]
     890: 4ee3d442     	fsub.2d	v2, v2, v3
     894: 3d830d82     	str	q2, [x12, #3120]
     898: 3dc349a2     	ldr	q2, [x13, #3360]
     89c: 4fdf9343     	fmul.2d	v3, v26, v31[0]
     8a0: 4ee3d442     	fsub.2d	v2, v2, v3
     8a4: 3d834982     	str	q2, [x12, #3360]
     8a8: 3dc385a2     	ldr	q2, [x13, #3600]
     8ac: 4fdf9b43     	fmul.2d	v3, v26, v31[1]
     8b0: 4ee3d442     	fsub.2d	v2, v2, v3
     8b4: 3d838582     	str	q2, [x12, #3600]
     8b8: 3dc3c1a2     	ldr	q2, [x13, #3840]
     8bc: 4fc09343     	fmul.2d	v3, v26, v0[0]
     8c0: 4ee3d442     	fsub.2d	v2, v2, v3
     8c4: 3d83c182     	str	q2, [x12, #3840]
     8c8: 3dc3fda2     	ldr	q2, [x13, #4080]
     8cc: 4fc09b43     	fmul.2d	v3, v26, v0[1]
     8d0: 4ee3d442     	fsub.2d	v2, v2, v3
     8d4: 3d83fd82     	str	q2, [x12, #4080]
     8d8: 3dc439a2     	ldr	q2, [x13, #4320]
     8dc: 4fc19343     	fmul.2d	v3, v26, v1[0]
     8e0: 4ee3d442     	fsub.2d	v2, v2, v3
     8e4: 3d843982     	str	q2, [x12, #4320]
     8e8: 3dc475a2     	ldr	q2, [x13, #4560]
     8ec: 4fc19b43     	fmul.2d	v3, v26, v1[1]
     8f0: 4ee3d442     	fsub.2d	v2, v2, v3
     8f4: 3d847582     	str	q2, [x12, #4560]
     8f8: 9100096b     	add	x11, x11, #2
     8fc: 17fffed1     	b	0x440 <_mech_compact_numeric_5+0x440>
     900: 8b0b0d0f     	add	x15, x8, x11, lsl #3
     904: 8b0b0eae     	add	x14, x21, x11, lsl #3
     908: 912001ed     	add	x13, x15, #2048
     90c: 912001cc     	add	x12, x14, #2048
     910: 914005f4     	add	x20, x15, #1, lsl #12   ; =4096
     914: 914005d3     	add	x19, x14, #1, lsl #12   ; =4096
     918: ad400de2     	ldp	q2, q3, [x15]
     91c: 4f00e404     	movi.16b	v4, #0
     920: 4fd19042     	fmul.2d	v2, v2, v17[0]
     924: 4e62d482     	fadd.2d	v2, v4, v2
     928: 4fd19063     	fmul.2d	v3, v3, v17[0]
     92c: 4e63d483     	fadd.2d	v3, v4, v3
     930: ad4791e7     	ldp	q7, q4, [x15, #240]
     934: 4fd198e5     	fmul.2d	v5, v7, v17[1]
     938: 4e65d442     	fadd.2d	v2, v2, v5
     93c: 4fd19884     	fmul.2d	v4, v4, v17[1]
     940: 4e64d463     	fadd.2d	v3, v3, v4
     944: ad4f11f0     	ldp	q16, q4, [x15, #480]
     948: 4fd39205     	fmul.2d	v5, v16, v19[0]
     94c: 4e65d442     	fadd.2d	v2, v2, v5
     950: 4fd39084     	fmul.2d	v4, v4, v19[0]
     954: 4e64d463     	fadd.2d	v3, v3, v4
     958: ad5691f4     	ldp	q20, q4, [x15, #720]
     95c: 4fd39a85     	fmul.2d	v5, v20, v19[1]
     960: 4e65d442     	fadd.2d	v2, v2, v5
     964: 4fd39884     	fmul.2d	v4, v4, v19[1]
     968: 4e64d463     	fadd.2d	v3, v3, v4
     96c: ad5e11fa     	ldp	q26, q4, [x15, #960]
     970: 4fd59345     	fmul.2d	v5, v26, v21[0]
     974: 4e65d442     	fadd.2d	v2, v2, v5
     978: 4fd59084     	fmul.2d	v4, v4, v21[0]
     97c: 4e64d463     	fadd.2d	v3, v3, v4
     980: ad6591a5     	ldp	q5, q4, [x13, #-848]
     984: 4fd598a5     	fmul.2d	v5, v5, v21[1]
     988: 4e65d442     	fadd.2d	v2, v2, v5
     98c: 4fd59884     	fmul.2d	v4, v4, v21[1]
     990: 4e64d463     	fadd.2d	v3, v3, v4
     994: ad6d11a5     	ldp	q5, q4, [x13, #-608]
     998: 4fd790a5     	fmul.2d	v5, v5, v23[0]
     99c: 4e65d442     	fadd.2d	v2, v2, v5
     9a0: 4fd79084     	fmul.2d	v4, v4, v23[0]
     9a4: 4e64d463     	fadd.2d	v3, v3, v4
     9a8: ad7491a5     	ldp	q5, q4, [x13, #-368]
     9ac: 4fd798a5     	fmul.2d	v5, v5, v23[1]
     9b0: 4e65d442     	fadd.2d	v2, v2, v5
     9b4: 4fd79884     	fmul.2d	v4, v4, v23[1]
     9b8: 4e64d463     	fadd.2d	v3, v3, v4
     9bc: ad7c11a5     	ldp	q5, q4, [x13, #-128]
     9c0: 4fd990a5     	fmul.2d	v5, v5, v25[0]
     9c4: 4e65d442     	fadd.2d	v2, v2, v5
     9c8: 4fd99084     	fmul.2d	v4, v4, v25[0]
     9cc: 4e64d463     	fadd.2d	v3, v3, v4
     9d0: ad4391a5     	ldp	q5, q4, [x13, #112]
     9d4: 4fd998a5     	fmul.2d	v5, v5, v25[1]
     9d8: 4e65d442     	fadd.2d	v2, v2, v5
     9dc: 4fd99884     	fmul.2d	v4, v4, v25[1]
     9e0: 4e64d463     	fadd.2d	v3, v3, v4
     9e4: ad4b11a5     	ldp	q5, q4, [x13, #352]
     9e8: 4fdb90a5     	fmul.2d	v5, v5, v27[0]
     9ec: 4e65d442     	fadd.2d	v2, v2, v5
     9f0: 4fdb9084     	fmul.2d	v4, v4, v27[0]
     9f4: 4e64d463     	fadd.2d	v3, v3, v4
     9f8: ad5291a5     	ldp	q5, q4, [x13, #592]
     9fc: 4fdb98a5     	fmul.2d	v5, v5, v27[1]
     a00: 4e65d442     	fadd.2d	v2, v2, v5
     a04: 4fdb9884     	fmul.2d	v4, v4, v27[1]
     a08: 4e64d463     	fadd.2d	v3, v3, v4
     a0c: ad5a11ab     	ldp	q11, q4, [x13, #832]
     a10: 4fdd9165     	fmul.2d	v5, v11, v29[0]
     a14: 4e65d442     	fadd.2d	v2, v2, v5
     a18: 4fdd9085     	fmul.2d	v5, v4, v29[0]
     a1c: 4e65d463     	fadd.2d	v3, v3, v5
     a20: ad61968a     	ldp	q10, q5, [x20, #-976]
     a24: 4fdd9946     	fmul.2d	v6, v10, v29[1]
     a28: 4e66d442     	fadd.2d	v2, v2, v6
     a2c: 4fdd98a6     	fmul.2d	v6, v5, v29[1]
     a30: 4e66d463     	fadd.2d	v3, v3, v6
     a34: ad691a89     	ldp	q9, q6, [x20, #-736]
     a38: 4fdf9127     	fmul.2d	v7, v9, v31[0]
     a3c: 4e67d442     	fadd.2d	v2, v2, v7
     a40: 4fdf90c7     	fmul.2d	v7, v6, v31[0]
     a44: 4e67d463     	fadd.2d	v3, v3, v7
     a48: ad709e88     	ldp	q8, q7, [x20, #-496]
     a4c: 4fdf9910     	fmul.2d	v16, v8, v31[1]
     a50: 4e70d442     	fadd.2d	v2, v2, v16
     a54: 4fdf98f0     	fmul.2d	v16, v7, v31[1]
     a58: 4e70d463     	fadd.2d	v3, v3, v16
     a5c: ad78429e     	ldp	q30, q16, [x20, #-256]
     a60: 4fc093d2     	fmul.2d	v18, v30, v0[0]
     a64: 4e72d442     	fadd.2d	v2, v2, v18
     a68: 4fc09212     	fmul.2d	v18, v16, v0[0]
     a6c: 4e72d463     	fadd.2d	v3, v3, v18
     a70: ad7fca9c     	ldp	q28, q18, [x20, #-16]
     a74: 4fc09b94     	fmul.2d	v20, v28, v0[1]
     a78: 4e74d442     	fadd.2d	v2, v2, v20
     a7c: 4fc09a54     	fmul.2d	v20, v18, v0[1]
     a80: 4e74d463     	fadd.2d	v3, v3, v20
     a84: ad47529a     	ldp	q26, q20, [x20, #224]
     a88: 4fc19356     	fmul.2d	v22, v26, v1[0]
     a8c: 4e76d442     	fadd.2d	v2, v2, v22
     a90: 4fc19296     	fmul.2d	v22, v20, v1[0]
     a94: 4e76d463     	fadd.2d	v3, v3, v22
     a98: ad4eda98     	ldp	q24, q22, [x20, #464]
     a9c: 4fc19b0c     	fmul.2d	v12, v24, v1[1]
     aa0: 4e6cd442     	fadd.2d	v2, v2, v12
     aa4: 4fc19acc     	fmul.2d	v12, v22, v1[1]
     aa8: 4e6cd463     	fadd.2d	v3, v3, v12
     aac: 8b0b0d40     	add	x0, x10, x11, lsl #3
     ab0: ad000c02     	stp	q2, q3, [x0]
     ab4: 4fdd904c     	fmul.2d	v12, v2, v29[0]
     ab8: 4eecd56b     	fsub.2d	v11, v11, v12
     abc: 4fdd906c     	fmul.2d	v12, v3, v29[0]
     ac0: 4eecd484     	fsub.2d	v4, v4, v12
     ac4: ad1a118b     	stp	q11, q4, [x12, #832]
     ac8: 4fdd9844     	fmul.2d	v4, v2, v29[1]
     acc: 4ee4d544     	fsub.2d	v4, v10, v4
     ad0: 4fdd986a     	fmul.2d	v10, v3, v29[1]
     ad4: 4eead4a5     	fsub.2d	v5, v5, v10
     ad8: ad219664     	stp	q4, q5, [x19, #-976]
     adc: 4fdf9044     	fmul.2d	v4, v2, v31[0]
     ae0: 4ee4d524     	fsub.2d	v4, v9, v4
     ae4: 4fdf9065     	fmul.2d	v5, v3, v31[0]
     ae8: 4ee5d4c5     	fsub.2d	v5, v6, v5
     aec: ad291664     	stp	q4, q5, [x19, #-736]
     af0: 4fdf9844     	fmul.2d	v4, v2, v31[1]
     af4: 4ee4d504     	fsub.2d	v4, v8, v4
     af8: 4fdf9865     	fmul.2d	v5, v3, v31[1]
     afc: 4ee5d4e5     	fsub.2d	v5, v7, v5
     b00: ad309664     	stp	q4, q5, [x19, #-496]
     b04: 4fc09044     	fmul.2d	v4, v2, v0[0]
     b08: 4ee4d7c4     	fsub.2d	v4, v30, v4
     b0c: 4fc09065     	fmul.2d	v5, v3, v0[0]
     b10: 4ee5d605     	fsub.2d	v5, v16, v5
     b14: ad381664     	stp	q4, q5, [x19, #-256]
     b18: 4fc09844     	fmul.2d	v4, v2, v0[1]
     b1c: 4ee4d784     	fsub.2d	v4, v28, v4
     b20: 4fc09865     	fmul.2d	v5, v3, v0[1]
     b24: 4ee5d645     	fsub.2d	v5, v18, v5
     b28: ad3f9664     	stp	q4, q5, [x19, #-16]
     b2c: 4fc19044     	fmul.2d	v4, v2, v1[0]
     b30: 4ee4d744     	fsub.2d	v4, v26, v4
     b34: 4fc19065     	fmul.2d	v5, v3, v1[0]
     b38: 4ee5d685     	fsub.2d	v5, v20, v5
     b3c: ad071664     	stp	q4, q5, [x19, #224]
     b40: 4fc19844     	fmul.2d	v4, v2, v1[1]
     b44: 4ee4d704     	fsub.2d	v4, v24, v4
     b48: 4fc19865     	fmul.2d	v5, v3, v1[1]
     b4c: 4ee5d6c5     	fsub.2d	v5, v22, v5
     b50: ad0e9664     	stp	q4, q5, [x19, #464]
     b54: ad4011e5     	ldp	q5, q4, [x15]
     b58: 4fd19046     	fmul.2d	v6, v2, v17[0]
     b5c: 4ee6d4a5     	fsub.2d	v5, v5, v6
     b60: 4fd19066     	fmul.2d	v6, v3, v17[0]
     b64: 4ee6d484     	fsub.2d	v4, v4, v6
     b68: ad0011c5     	stp	q5, q4, [x14]
     b6c: ad4791e5     	ldp	q5, q4, [x15, #240]
     b70: 4fd19846     	fmul.2d	v6, v2, v17[1]
     b74: 4ee6d4a5     	fsub.2d	v5, v5, v6
     b78: 4fd19866     	fmul.2d	v6, v3, v17[1]
     b7c: 4ee6d484     	fsub.2d	v4, v4, v6
     b80: ad0791c5     	stp	q5, q4, [x14, #240]
     b84: ad4f11e5     	ldp	q5, q4, [x15, #480]
     b88: 4fd39046     	fmul.2d	v6, v2, v19[0]
     b8c: 4ee6d4a5     	fsub.2d	v5, v5, v6
     b90: 4fd39066     	fmul.2d	v6, v3, v19[0]
     b94: 4ee6d484     	fsub.2d	v4, v4, v6
     b98: ad0f11c5     	stp	q5, q4, [x14, #480]
     b9c: ad5691e5     	ldp	q5, q4, [x15, #720]
     ba0: 4fd39846     	fmul.2d	v6, v2, v19[1]
     ba4: 4ee6d4a5     	fsub.2d	v5, v5, v6
     ba8: 4fd39866     	fmul.2d	v6, v3, v19[1]
     bac: 4ee6d484     	fsub.2d	v4, v4, v6
     bb0: ad1691c5     	stp	q5, q4, [x14, #720]
     bb4: ad5e11e5     	ldp	q5, q4, [x15, #960]
     bb8: 4fd59046     	fmul.2d	v6, v2, v21[0]
     bbc: 4ee6d4a5     	fsub.2d	v5, v5, v6
     bc0: 4fd59066     	fmul.2d	v6, v3, v21[0]
     bc4: 4ee6d484     	fsub.2d	v4, v4, v6
     bc8: ad1e11c5     	stp	q5, q4, [x14, #960]
     bcc: ad6591b0     	ldp	q16, q4, [x13, #-848]
     bd0: 4fd59845     	fmul.2d	v5, v2, v21[1]
     bd4: 4ee5d605     	fsub.2d	v5, v16, v5
     bd8: 4fd59866     	fmul.2d	v6, v3, v21[1]
     bdc: 4ee6d484     	fsub.2d	v4, v4, v6
     be0: ad259185     	stp	q5, q4, [x12, #-848]
     be4: ad6d11b0     	ldp	q16, q4, [x13, #-608]
     be8: 4fd79045     	fmul.2d	v5, v2, v23[0]
     bec: 4ee5d605     	fsub.2d	v5, v16, v5
     bf0: 4fd79066     	fmul.2d	v6, v3, v23[0]
     bf4: 4ee6d484     	fsub.2d	v4, v4, v6
     bf8: ad2d1185     	stp	q5, q4, [x12, #-608]
     bfc: ad7491b8     	ldp	q24, q4, [x13, #-368]
     c00: 4fd79845     	fmul.2d	v5, v2, v23[1]
     c04: 4ee5d705     	fsub.2d	v5, v24, v5
     c08: 4fd79866     	fmul.2d	v6, v3, v23[1]
     c0c: 4ee6d484     	fsub.2d	v4, v4, v6
     c10: ad349185     	stp	q5, q4, [x12, #-368]
     c14: ad7c11be     	ldp	q30, q4, [x13, #-128]
     c18: 4fd99045     	fmul.2d	v5, v2, v25[0]
     c1c: 4ee5d7c5     	fsub.2d	v5, v30, v5
     c20: 4fd99066     	fmul.2d	v6, v3, v25[0]
     c24: 4ee6d484     	fsub.2d	v4, v4, v6
     c28: ad3c1185     	stp	q5, q4, [x12, #-128]
     c2c: ad4391a5     	ldp	q5, q4, [x13, #112]
     c30: 4fd99846     	fmul.2d	v6, v2, v25[1]
     c34: 4ee6d4a5     	fsub.2d	v5, v5, v6
     c38: 4fd99866     	fmul.2d	v6, v3, v25[1]
     c3c: 4ee6d484     	fsub.2d	v4, v4, v6
     c40: ad039185     	stp	q5, q4, [x12, #112]
     c44: ad4b11a5     	ldp	q5, q4, [x13, #352]
     c48: 4fdb9046     	fmul.2d	v6, v2, v27[0]
     c4c: 4ee6d4a5     	fsub.2d	v5, v5, v6
     c50: 4fdb9066     	fmul.2d	v6, v3, v27[0]
     c54: 4ee6d484     	fsub.2d	v4, v4, v6
     c58: ad0b1185     	stp	q5, q4, [x12, #352]
     c5c: ad5295a4     	ldp	q4, q5, [x13, #592]
     c60: 4fdb9846     	fmul.2d	v6, v2, v27[1]
     c64: 4ee6d486     	fsub.2d	v6, v4, v6
     c68: 4fdb9867     	fmul.2d	v7, v3, v27[1]
     c6c: 4ee7d4a5     	fsub.2d	v5, v5, v7
     c70: ad129586     	stp	q6, q5, [x12, #592]
     c74: 9100116b     	add	x11, x11, #4
     c78: 17fffdf0     	b	0x438 <_mech_compact_numeric_5+0x438>
     c7c: d28000a7     	mov	x7, #5
     c80: f9000047     	str	x7, [x2]
     c84: 52926060     	mov	w0, #37635
     c88: 72a00020     	movk	w0, #1, lsl #16
     c8c: 14000007     	b	0xca8 <_mech_compact_numeric_5+0xca8>
     c90: d2801c40     	mov	x0, #226
     c94: f9000040     	str	x0, [x2]
     c98: d2800080     	mov	x0, #4
     c9c: 14000003     	b	0xca8 <_mech_compact_numeric_5+0xca8>
     ca0: d2801a21     	mov	x1, #209
     ca4: f9000041     	str	x1, [x2]
     ca8: f9400041     	ldr	x1, [x2]
     cac: 9107c3ff     	add	sp, sp, #496
     cb0: 6cc127e8     	ldp	d8, d9, [sp], #16
     cb4: 6cc12fea     	ldp	d10, d11, [sp], #16
     cb8: 6cc137ec     	ldp	d12, d13, [sp], #16
     cbc: fc4107ee     	ldr	d14, [sp], #16
     cc0: a8c153f3     	ldp	x19, x20, [sp], #16
     cc4: f84107f5     	ldr	x21, [sp], #16
     cc8: a8c17bfd     	ldp	x29, x30, [sp], #16
     ccc: d65f0fff     	retab
		...
