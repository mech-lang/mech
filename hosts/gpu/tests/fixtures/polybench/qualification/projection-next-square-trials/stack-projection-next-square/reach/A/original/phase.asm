
/private/tmp/mech-polybench-optimization/forwarded-reflected-prefix/full/entry/gramschmidt/original/entry.o:	file format mach-o arm64

Disassembly of section __TEXT,__text:

0000000000000000 <_mech_compact_numeric_5>:
       0: d503237f     	pacibsp
       4: a9bf7bfd     	stp	x29, x30, [sp, #-16]!
       8: 910003fd     	mov	x29, sp
       c: 6dbf3fee     	stp	d14, d15, [sp, #-16]!
      10: 6dbf37ec     	stp	d12, d13, [sp, #-16]!
      14: 6dbf2fea     	stp	d10, d11, [sp, #-16]!
      18: 6dbf27e8     	stp	d8, d9, [sp, #-16]!
      1c: d10a03ff     	sub	sp, sp, #640
      20: f9403823     	ldr	x3, [x1, #112]
      24: f940002a     	ldr	x10, [x1]
      28: f940042d     	ldr	x13, [x1, #8]
      2c: f9400820     	ldr	x0, [x1, #16]
      30: f9400c20     	ldr	x0, [x1, #24]
      34: f9401020     	ldr	x0, [x1, #32]
      38: f9401424     	ldr	x4, [x1, #40]
      3c: f9401820     	ldr	x0, [x1, #48]
      40: f9401c20     	ldr	x0, [x1, #56]
      44: f9402020     	ldr	x0, [x1, #64]
      48: f9402425     	ldr	x5, [x1, #72]
      4c: f9402820     	ldr	x0, [x1, #80]
      50: f9402c20     	ldr	x0, [x1, #88]
      54: f9403020     	ldr	x0, [x1, #96]
      58: f9403420     	ldr	x0, [x1, #104]
      5c: f9403c26     	ldr	x6, [x1, #120]
      60: 5280000c     	mov	w12, #0
      64: f100001f     	cmp	x0, #0
      68: 54000080     	b.eq	0x78 <_mech_compact_numeric_5+0x78>
      6c: f100041f     	cmp	x0, #1
      70: 540092c1     	b.ne	0x12c8 <_mech_compact_numeric_5+0x12c8>
      74: 14000003     	b	0x80 <_mech_compact_numeric_5+0x80>
      78: eb03015f     	cmp	x10, x3
      7c: 540003a9     	b.ls	0xf0 <_mech_compact_numeric_5+0xf0>
      80: f9404020     	ldr	x0, [x1, #128]
      84: f100001f     	cmp	x0, #0
      88: 9a9f17e0     	cset	x0, eq
      8c: 0a000180     	and	w0, w12, w0
      90: 53001c00     	uxtb	w0, w0
      94: b40001a0     	cbz	x0, 0xc8 <_mech_compact_numeric_5+0xc8>
      98: d2802589     	mov	x9, #300
      9c: d2effe01     	mov	x1, #9218868437227405312
      a0: 4e080c23     	dup.2d	v3, x1
      a4: 3dc001a4     	ldr	q4, [x13]
      a8: 4e231c84     	and.16b	v4, v4, v3
      ac: 6ee38c84     	cmeq.2d	v4, v4, v3
      b0: 6ea4a482     	umaxp.4s	v2, v4, v4
      b4: 4e083c44     	mov.d	x4, v2[0]
      b8: b5008fe4     	cbnz	x4, 0x12b4 <_mech_compact_numeric_5+0x12b4>
      bc: d1000529     	sub	x9, x9, #1
      c0: 910041ad     	add	x13, x13, #16
      c4: b5ffff09     	cbnz	x9, 0xa4 <_mech_compact_numeric_5+0xa4>
      c8: 52926080     	mov	w0, #37636
      cc: 72a00020     	movk	w0, #1, lsl #16
      d0: d2801d21     	mov	x1, #233
      d4: 910a03ff     	add	sp, sp, #640
      d8: 6cc127e8     	ldp	d8, d9, [sp], #16
      dc: 6cc12fea     	ldp	d10, d11, [sp], #16
      e0: 6cc137ec     	ldp	d12, d13, [sp], #16
      e4: 6cc13fee     	ldp	d14, d15, [sp], #16
      e8: a8c17bfd     	ldp	x29, x30, [sp], #16
      ec: d65f0fff     	retab
      f0: d100054b     	sub	x11, x10, #1
      f4: f100797f     	cmp	x11, #30
      f8: 54008de2     	b.hs	0x12b4 <_mech_compact_numeric_5+0x12b4>
      fc: d100054e     	sub	x14, x10, #1
     100: fc6e78d0     	ldr	d16, [x6, x14, lsl #3]
     104: 9103c0cf     	add	x15, x6, #240
     108: fc6e79f1     	ldr	d17, [x15, x14, lsl #3]
     10c: 910780cf     	add	x15, x6, #480
     110: fc6e79f2     	ldr	d18, [x15, x14, lsl #3]
     114: 910b40cf     	add	x15, x6, #720
     118: fc6e79f3     	ldr	d19, [x15, x14, lsl #3]
     11c: 910f00cf     	add	x15, x6, #960
     120: fc6e79f4     	ldr	d20, [x15, x14, lsl #3]
     124: 9112c0cf     	add	x15, x6, #1200
     128: fc6e79f5     	ldr	d21, [x15, x14, lsl #3]
     12c: 911680cf     	add	x15, x6, #1440
     130: fc6e79f6     	ldr	d22, [x15, x14, lsl #3]
     134: 911a40cf     	add	x15, x6, #1680
     138: fc6e79f7     	ldr	d23, [x15, x14, lsl #3]
     13c: 911e00cf     	add	x15, x6, #1920
     140: fc6e79f8     	ldr	d24, [x15, x14, lsl #3]
     144: 9121c0cf     	add	x15, x6, #2160
     148: fc6e79f9     	ldr	d25, [x15, x14, lsl #3]
     14c: 912580cf     	add	x15, x6, #2400
     150: fc6e79fa     	ldr	d26, [x15, x14, lsl #3]
     154: 912940cf     	add	x15, x6, #2640
     158: fc6e79fb     	ldr	d27, [x15, x14, lsl #3]
     15c: 912d00cf     	add	x15, x6, #2880
     160: fc6e79fc     	ldr	d28, [x15, x14, lsl #3]
     164: 9130c0cf     	add	x15, x6, #3120
     168: fc6e79fd     	ldr	d29, [x15, x14, lsl #3]
     16c: 913480cf     	add	x15, x6, #3360
     170: fc6e79fe     	ldr	d30, [x15, x14, lsl #3]
     174: 913840cf     	add	x15, x6, #3600
     178: fc6e79ff     	ldr	d31, [x15, x14, lsl #3]
     17c: 913c00cf     	add	x15, x6, #3840
     180: fc6e79e0     	ldr	d0, [x15, x14, lsl #3]
     184: 913fc0cf     	add	x15, x6, #4080
     188: fc6e79e1     	ldr	d1, [x15, x14, lsl #3]
     18c: d2821c0f     	mov	x15, #4320
     190: 8b0f00cf     	add	x15, x6, x15
     194: fc6e79e2     	ldr	d2, [x15, x14, lsl #3]
     198: d2823a0f     	mov	x15, #4560
     19c: 8b0f00cf     	add	x15, x6, x15
     1a0: fc6e79e3     	ldr	d3, [x15, x14, lsl #3]
     1a4: 0f000404     	movi.2s	v4, #0
     1a8: 1e700a10     	fmul	d16, d16, d16
     1ac: 1e702890     	fadd	d16, d4, d16
     1b0: 1e710a31     	fmul	d17, d17, d17
     1b4: 1e712a10     	fadd	d16, d16, d17
     1b8: 1e720a51     	fmul	d17, d18, d18
     1bc: 1e712a10     	fadd	d16, d16, d17
     1c0: 1e730a71     	fmul	d17, d19, d19
     1c4: 1e712a10     	fadd	d16, d16, d17
     1c8: 1e740a91     	fmul	d17, d20, d20
     1cc: 1e712a10     	fadd	d16, d16, d17
     1d0: 1e750ab1     	fmul	d17, d21, d21
     1d4: 1e712a10     	fadd	d16, d16, d17
     1d8: 1e760ad1     	fmul	d17, d22, d22
     1dc: 1e712a10     	fadd	d16, d16, d17
     1e0: 1e770af1     	fmul	d17, d23, d23
     1e4: 1e712a10     	fadd	d16, d16, d17
     1e8: 1e780b11     	fmul	d17, d24, d24
     1ec: 1e712a10     	fadd	d16, d16, d17
     1f0: 1e790b31     	fmul	d17, d25, d25
     1f4: 1e712a10     	fadd	d16, d16, d17
     1f8: 1e7a0b51     	fmul	d17, d26, d26
     1fc: 1e712a10     	fadd	d16, d16, d17
     200: 1e7b0b71     	fmul	d17, d27, d27
     204: 1e712a10     	fadd	d16, d16, d17
     208: 1e7c0b91     	fmul	d17, d28, d28
     20c: 1e712a10     	fadd	d16, d16, d17
     210: 1e7d0bb1     	fmul	d17, d29, d29
     214: 1e712a10     	fadd	d16, d16, d17
     218: 1e7e0bd1     	fmul	d17, d30, d30
     21c: 1e712a10     	fadd	d16, d16, d17
     220: 1e7f0bf1     	fmul	d17, d31, d31
     224: 1e712a10     	fadd	d16, d16, d17
     228: 1e600811     	fmul	d17, d0, d0
     22c: 1e712a10     	fadd	d16, d16, d17
     230: 1e610831     	fmul	d17, d1, d1
     234: 1e712a10     	fadd	d16, d16, d17
     238: 1e620851     	fmul	d17, d2, d2
     23c: 1e712a10     	fadd	d16, d16, d17
     240: 1e630871     	fmul	d17, d3, d3
     244: 1e712a10     	fadd	d16, d16, d17
     248: 4e083e0f     	mov.d	x15, v16[0]
     24c: 924c29ef     	and	x15, x15, #0x7ff0000000000000
     250: d2effe00     	mov	x0, #9218868437227405312
     254: eb0001ff     	cmp	x15, x0
     258: 540082e0     	b.eq	0x12b4 <_mech_compact_numeric_5+0x12b4>
     25c: f100797f     	cmp	x11, #30
     260: 540082a2     	b.hs	0x12b4 <_mech_compact_numeric_5+0x12b4>
     264: fc6e78d9     	ldr	d25, [x6, x14, lsl #3]
     268: 9103c0c0     	add	x0, x6, #240
     26c: fc6e781a     	ldr	d26, [x0, x14, lsl #3]
     270: 1e604338     	fmov	d24, d25
     274: 6e180758     	mov.d	v24[1], v26[0]
     278: 1e61c215     	fsqrt	d21, d16
     27c: 4e0806a6     	dup.2d	v6, v21[0]
     280: 6e66ff19     	fdiv.2d	v25, v24, v6
     284: fc2e78b9     	str	d25, [x5, x14, lsl #3]
     288: 5e18073c     	mov	d28, v25[1]
     28c: 9103c0a0     	add	x0, x5, #240
     290: fc2e781c     	str	d28, [x0, x14, lsl #3]
     294: 3d809ffc     	str	q28, [sp, #624]
     298: 910780c0     	add	x0, x6, #480
     29c: fc6e781c     	ldr	d28, [x0, x14, lsl #3]
     2a0: 910b40c0     	add	x0, x6, #720
     2a4: fc6e781d     	ldr	d29, [x0, x14, lsl #3]
     2a8: 1e60439a     	fmov	d26, d28
     2ac: 6e1807ba     	mov.d	v26[1], v29[0]
     2b0: 6e66ff5b     	fdiv.2d	v27, v26, v6
     2b4: 910780a0     	add	x0, x5, #480
     2b8: fc2e781b     	str	d27, [x0, x14, lsl #3]
     2bc: 5e18077e     	mov	d30, v27[1]
     2c0: 910b40a0     	add	x0, x5, #720
     2c4: fc2e781e     	str	d30, [x0, x14, lsl #3]
     2c8: 3d809bfe     	str	q30, [sp, #608]
     2cc: 910f00c0     	add	x0, x6, #960
     2d0: fc6e781e     	ldr	d30, [x0, x14, lsl #3]
     2d4: 9112c0c0     	add	x0, x6, #1200
     2d8: fc6e781f     	ldr	d31, [x0, x14, lsl #3]
     2dc: 1e6043dc     	fmov	d28, d30
     2e0: 6e1807fc     	mov.d	v28[1], v31[0]
     2e4: 6e66ff9d     	fdiv.2d	v29, v28, v6
     2e8: 910f00a0     	add	x0, x5, #960
     2ec: fc2e781d     	str	d29, [x0, x14, lsl #3]
     2f0: 5e1807be     	mov	d30, v29[1]
     2f4: 9112c0a0     	add	x0, x5, #1200
     2f8: fc2e781e     	str	d30, [x0, x14, lsl #3]
     2fc: 911680c0     	add	x0, x6, #1440
     300: fc6e7800     	ldr	d0, [x0, x14, lsl #3]
     304: 911a40c0     	add	x0, x6, #1680
     308: fc6e7801     	ldr	d1, [x0, x14, lsl #3]
     30c: 1e60401f     	fmov	d31, d0
     310: 6e18043f     	mov.d	v31[1], v1[0]
     314: 6e66ffff     	fdiv.2d	v31, v31, v6
     318: 911680a0     	add	x0, x5, #1440
     31c: fc2e781f     	str	d31, [x0, x14, lsl #3]
     320: 5e1807e1     	mov	d1, v31[1]
     324: 911a40a0     	add	x0, x5, #1680
     328: fc2e7801     	str	d1, [x0, x14, lsl #3]
     32c: 3d8097e1     	str	q1, [sp, #592]
     330: 911e00c0     	add	x0, x6, #1920
     334: fc6e7800     	ldr	d0, [x0, x14, lsl #3]
     338: 9121c0c0     	add	x0, x6, #2160
     33c: fc6e7801     	ldr	d1, [x0, x14, lsl #3]
     340: 1e604000     	fmov	d0, d0
     344: 6e180420     	mov.d	v0[1], v1[0]
     348: 6e66fc07     	fdiv.2d	v7, v0, v6
     34c: 911e00a0     	add	x0, x5, #1920
     350: fc2e7807     	str	d7, [x0, x14, lsl #3]
     354: 5e1804e0     	mov	d0, v7[1]
     358: 3d8093e0     	str	q0, [sp, #576]
     35c: 9121c0a0     	add	x0, x5, #2160
     360: fc2e7800     	str	d0, [x0, x14, lsl #3]
     364: 912580c0     	add	x0, x6, #2400
     368: fc6e7800     	ldr	d0, [x0, x14, lsl #3]
     36c: 912940c0     	add	x0, x6, #2640
     370: fc6e7802     	ldr	d2, [x0, x14, lsl #3]
     374: 1e604000     	fmov	d0, d0
     378: 6e180440     	mov.d	v0[1], v2[0]
     37c: 6e66fc10     	fdiv.2d	v16, v0, v6
     380: 912580a0     	add	x0, x5, #2400
     384: fc2e7810     	str	d16, [x0, x14, lsl #3]
     388: 5e180600     	mov	d0, v16[1]
     38c: 3d808fe0     	str	q0, [sp, #560]
     390: 912940a0     	add	x0, x5, #2640
     394: fc2e7800     	str	d0, [x0, x14, lsl #3]
     398: 912d00c0     	add	x0, x6, #2880
     39c: fc6e7800     	ldr	d0, [x0, x14, lsl #3]
     3a0: 9130c0c0     	add	x0, x6, #3120
     3a4: fc6e7802     	ldr	d2, [x0, x14, lsl #3]
     3a8: 1e604000     	fmov	d0, d0
     3ac: 6e180440     	mov.d	v0[1], v2[0]
     3b0: 6e66fc11     	fdiv.2d	v17, v0, v6
     3b4: 912d00a0     	add	x0, x5, #2880
     3b8: fc2e7811     	str	d17, [x0, x14, lsl #3]
     3bc: 5e180620     	mov	d0, v17[1]
     3c0: 3d808be0     	str	q0, [sp, #544]
     3c4: 9130c0a0     	add	x0, x5, #3120
     3c8: fc2e7800     	str	d0, [x0, x14, lsl #3]
     3cc: 913480c0     	add	x0, x6, #3360
     3d0: fc6e7800     	ldr	d0, [x0, x14, lsl #3]
     3d4: 913840c0     	add	x0, x6, #3600
     3d8: fc6e7802     	ldr	d2, [x0, x14, lsl #3]
     3dc: 1e604000     	fmov	d0, d0
     3e0: 6e180440     	mov.d	v0[1], v2[0]
     3e4: 6e66fc12     	fdiv.2d	v18, v0, v6
     3e8: 913480a0     	add	x0, x5, #3360
     3ec: fc2e7812     	str	d18, [x0, x14, lsl #3]
     3f0: 5e180640     	mov	d0, v18[1]
     3f4: 3d8087e0     	str	q0, [sp, #528]
     3f8: 913840a0     	add	x0, x5, #3600
     3fc: fc2e7800     	str	d0, [x0, x14, lsl #3]
     400: 913c00c0     	add	x0, x6, #3840
     404: fc6e7800     	ldr	d0, [x0, x14, lsl #3]
     408: 913fc0c0     	add	x0, x6, #4080
     40c: fc6e7802     	ldr	d2, [x0, x14, lsl #3]
     410: 1e604000     	fmov	d0, d0
     414: 6e180440     	mov.d	v0[1], v2[0]
     418: 6e66fc13     	fdiv.2d	v19, v0, v6
     41c: 913c00a0     	add	x0, x5, #3840
     420: fc2e7813     	str	d19, [x0, x14, lsl #3]
     424: 5e180660     	mov	d0, v19[1]
     428: 3d8083e0     	str	q0, [sp, #512]
     42c: 913fc0a0     	add	x0, x5, #4080
     430: fc2e7800     	str	d0, [x0, x14, lsl #3]
     434: d2821c00     	mov	x0, #4320
     438: 8b0000c0     	add	x0, x6, x0
     43c: fc6e7800     	ldr	d0, [x0, x14, lsl #3]
     440: d2823a00     	mov	x0, #4560
     444: 8b0000c0     	add	x0, x6, x0
     448: fc6e7802     	ldr	d2, [x0, x14, lsl #3]
     44c: 1e604000     	fmov	d0, d0
     450: 6e180440     	mov.d	v0[1], v2[0]
     454: 6e66fc14     	fdiv.2d	v20, v0, v6
     458: d2821c00     	mov	x0, #4320
     45c: 8b0000a0     	add	x0, x5, x0
     460: fc2e7814     	str	d20, [x0, x14, lsl #3]
     464: 5e180680     	mov	d0, v20[1]
     468: 3d807fe0     	str	q0, [sp, #496]
     46c: d2823a00     	mov	x0, #4560
     470: 8b0000a0     	add	x0, x5, x0
     474: fc2e7800     	str	d0, [x0, x14, lsl #3]
     478: 4f00e402     	movi.16b	v2, #0
     47c: d2effe00     	mov	x0, #9218868437227405312
     480: 4e080c00     	dup.2d	v0, x0
     484: 4e201f21     	and.16b	v1, v25, v0
     488: 6ee08c21     	cmeq.2d	v1, v1, v0
     48c: 4ea11c42     	orr.16b	v2, v2, v1
     490: 4e201f61     	and.16b	v1, v27, v0
     494: 6ee08c21     	cmeq.2d	v1, v1, v0
     498: 4ea11c42     	orr.16b	v2, v2, v1
     49c: 4e201fa1     	and.16b	v1, v29, v0
     4a0: 6ee08c21     	cmeq.2d	v1, v1, v0
     4a4: 4ea11c42     	orr.16b	v2, v2, v1
     4a8: 4e201fe1     	and.16b	v1, v31, v0
     4ac: 6ee08c21     	cmeq.2d	v1, v1, v0
     4b0: 4ea11c42     	orr.16b	v2, v2, v1
     4b4: 4e201ce1     	and.16b	v1, v7, v0
     4b8: 6ee08c21     	cmeq.2d	v1, v1, v0
     4bc: 4ea11c42     	orr.16b	v2, v2, v1
     4c0: 4e201e01     	and.16b	v1, v16, v0
     4c4: 6ee08c21     	cmeq.2d	v1, v1, v0
     4c8: 4ea11c42     	orr.16b	v2, v2, v1
     4cc: 4e201e21     	and.16b	v1, v17, v0
     4d0: 6ee08c21     	cmeq.2d	v1, v1, v0
     4d4: 4ea11c42     	orr.16b	v2, v2, v1
     4d8: 4e201e41     	and.16b	v1, v18, v0
     4dc: 6ee08c21     	cmeq.2d	v1, v1, v0
     4e0: 4ea11c42     	orr.16b	v2, v2, v1
     4e4: 4e201e61     	and.16b	v1, v19, v0
     4e8: 6ee08c21     	cmeq.2d	v1, v1, v0
     4ec: 4ea11c42     	orr.16b	v2, v2, v1
     4f0: 4e201e81     	and.16b	v1, v20, v0
     4f4: 6ee08c20     	cmeq.2d	v0, v1, v0
     4f8: 4ea01c40     	orr.16b	v0, v2, v0
     4fc: 6ea0a400     	umaxp.4s	v0, v0, v0
     500: 4e083c00     	mov.d	x0, v0[0]
     504: b5006d80     	cbnz	x0, 0x12b4 <_mech_compact_numeric_5+0x12b4>
     508: 4e083ea0     	mov.d	x0, v21[0]
     50c: 924c2800     	and	x0, x0, #0x7ff0000000000000
     510: d2effe07     	mov	x7, #9218868437227405312
     514: eb07001f     	cmp	x0, x7
     518: 54006ce0     	b.eq	0x12b4 <_mech_compact_numeric_5+0x12b4>
     51c: d2801e00     	mov	x0, #240
     520: d1000547     	sub	x7, x10, #1
     524: 9b0010e9     	madd	x9, x7, x0, x4
     528: fc2e7935     	str	d21, [x9, x14, lsl #3]
     52c: f100795f     	cmp	x10, #30
     530: 9a9f27e7     	cset	x7, lo
     534: f100795f     	cmp	x10, #30
     538: 54001cc2     	b.hs	0x8d0 <_mech_compact_numeric_5+0x8d0>
     53c: aa0a03e8     	mov	x8, x10
     540: f1006d1f     	cmp	x8, #27
     544: 54003783     	b.lo	0xc34 <_mech_compact_numeric_5+0xc34>
     548: f100751f     	cmp	x8, #29
     54c: 54001d43     	b.lo	0x8f4 <_mech_compact_numeric_5+0x8f4>
     550: f100791f     	cmp	x8, #30
     554: 54001be2     	b.hs	0x8d0 <_mech_compact_numeric_5+0x8d0>
     558: fc6878c0     	ldr	d0, [x6, x8, lsl #3]
     55c: 9103c0c0     	add	x0, x6, #240
     560: fc687815     	ldr	d21, [x0, x8, lsl #3]
     564: 910780c0     	add	x0, x6, #480
     568: fc687816     	ldr	d22, [x0, x8, lsl #3]
     56c: 910b40c0     	add	x0, x6, #720
     570: fc687817     	ldr	d23, [x0, x8, lsl #3]
     574: 910f00c0     	add	x0, x6, #960
     578: fc687818     	ldr	d24, [x0, x8, lsl #3]
     57c: 9112c0c0     	add	x0, x6, #1200
     580: fc687808     	ldr	d8, [x0, x8, lsl #3]
     584: 911680c0     	add	x0, x6, #1440
     588: fc687809     	ldr	d9, [x0, x8, lsl #3]
     58c: 911a40c0     	add	x0, x6, #1680
     590: fc68780a     	ldr	d10, [x0, x8, lsl #3]
     594: 911e00c0     	add	x0, x6, #1920
     598: fc68780b     	ldr	d11, [x0, x8, lsl #3]
     59c: 9121c0c0     	add	x0, x6, #2160
     5a0: fc68780c     	ldr	d12, [x0, x8, lsl #3]
     5a4: 912580c0     	add	x0, x6, #2400
     5a8: fc68780d     	ldr	d13, [x0, x8, lsl #3]
     5ac: 912940c0     	add	x0, x6, #2640
     5b0: fc68780e     	ldr	d14, [x0, x8, lsl #3]
     5b4: 912d00c0     	add	x0, x6, #2880
     5b8: fc68780f     	ldr	d15, [x0, x8, lsl #3]
     5bc: 9130c0c0     	add	x0, x6, #3120
     5c0: fc687802     	ldr	d2, [x0, x8, lsl #3]
     5c4: 913480c0     	add	x0, x6, #3360
     5c8: fc687803     	ldr	d3, [x0, x8, lsl #3]
     5cc: 913840c0     	add	x0, x6, #3600
     5d0: fc687804     	ldr	d4, [x0, x8, lsl #3]
     5d4: 913c00c0     	add	x0, x6, #3840
     5d8: fc687805     	ldr	d5, [x0, x8, lsl #3]
     5dc: 913fc0c0     	add	x0, x6, #4080
     5e0: fc687806     	ldr	d6, [x0, x8, lsl #3]
     5e4: d2821c00     	mov	x0, #4320
     5e8: 8b0000cb     	add	x11, x6, x0
     5ec: fc68797a     	ldr	d26, [x11, x8, lsl #3]
     5f0: d2823a00     	mov	x0, #4560
     5f4: 8b0000cb     	add	x11, x6, x0
     5f8: fc68797c     	ldr	d28, [x11, x8, lsl #3]
     5fc: 1e600b20     	fmul	d0, d25, d0
     600: 0f000401     	movi.2s	v1, #0
     604: 1e602820     	fadd	d0, d1, d0
     608: 3dc09fe1     	ldr	q1, [sp, #624]
     60c: 1e750835     	fmul	d21, d1, d21
     610: 1e752815     	fadd	d21, d0, d21
     614: 1e760b61     	fmul	d1, d27, d22
     618: 1e612ab5     	fadd	d21, d21, d1
     61c: 3dc09be0     	ldr	q0, [sp, #608]
     620: 1e770801     	fmul	d1, d0, d23
     624: 1e612ab5     	fadd	d21, d21, d1
     628: 1e780ba1     	fmul	d1, d29, d24
     62c: 1e612ab5     	fadd	d21, d21, d1
     630: 1e680bc1     	fmul	d1, d30, d8
     634: 1e612ab5     	fadd	d21, d21, d1
     638: 1e690be1     	fmul	d1, d31, d9
     63c: 1e612ab5     	fadd	d21, d21, d1
     640: 3dc097e1     	ldr	q1, [sp, #592]
     644: 1e6a0836     	fmul	d22, d1, d10
     648: 1e762ab5     	fadd	d21, d21, d22
     64c: 1e6b08e1     	fmul	d1, d7, d11
     650: 1e612ab5     	fadd	d21, d21, d1
     654: 3dc093e0     	ldr	q0, [sp, #576]
     658: 1e6c0801     	fmul	d1, d0, d12
     65c: 1e612ab5     	fadd	d21, d21, d1
     660: 1e6d0a01     	fmul	d1, d16, d13
     664: 1e612ab5     	fadd	d21, d21, d1
     668: 3dc08ff8     	ldr	q24, [sp, #560]
     66c: 1e6e0b01     	fmul	d1, d24, d14
     670: 1e612ab5     	fadd	d21, d21, d1
     674: 1e6f0a21     	fmul	d1, d17, d15
     678: 1e612ab5     	fadd	d21, d21, d1
     67c: 3dc08be0     	ldr	q0, [sp, #544]
     680: 1e620801     	fmul	d1, d0, d2
     684: 1e612aa2     	fadd	d2, d21, d1
     688: 1e630a41     	fmul	d1, d18, d3
     68c: 1e612842     	fadd	d2, d2, d1
     690: 3dc087e3     	ldr	q3, [sp, #528]
     694: 1e640861     	fmul	d1, d3, d4
     698: 1e612842     	fadd	d2, d2, d1
     69c: 1e650a61     	fmul	d1, d19, d5
     6a0: 1e612842     	fadd	d2, d2, d1
     6a4: 3dc083e4     	ldr	q4, [sp, #512]
     6a8: 1e660881     	fmul	d1, d4, d6
     6ac: 1e612842     	fadd	d2, d2, d1
     6b0: 1e7a0a81     	fmul	d1, d20, d26
     6b4: 1e612842     	fadd	d2, d2, d1
     6b8: 3dc07ff7     	ldr	q23, [sp, #496]
     6bc: 1e7c0ae1     	fmul	d1, d23, d28
     6c0: 1e612855     	fadd	d21, d2, d1
     6c4: fc287935     	str	d21, [x9, x8, lsl #3]
     6c8: fc6878c2     	ldr	d2, [x6, x8, lsl #3]
     6cc: 1e750b23     	fmul	d3, d25, d21
     6d0: 1e633842     	fsub	d2, d2, d3
     6d4: fc2879a2     	str	d2, [x13, x8, lsl #3]
     6d8: 9103c0c9     	add	x9, x6, #240
     6dc: fc687924     	ldr	d4, [x9, x8, lsl #3]
     6e0: 3dc09ffc     	ldr	q28, [sp, #624]
     6e4: 1e750b83     	fmul	d3, d28, d21
     6e8: 1e633883     	fsub	d3, d4, d3
     6ec: 9103c1a9     	add	x9, x13, #240
     6f0: fc287923     	str	d3, [x9, x8, lsl #3]
     6f4: 910780c9     	add	x9, x6, #480
     6f8: fc687925     	ldr	d5, [x9, x8, lsl #3]
     6fc: 1e750b64     	fmul	d4, d27, d21
     700: 1e6438a4     	fsub	d4, d5, d4
     704: 910781a9     	add	x9, x13, #480
     708: fc287924     	str	d4, [x9, x8, lsl #3]
     70c: 910b40c9     	add	x9, x6, #720
     710: fc687926     	ldr	d6, [x9, x8, lsl #3]
     714: 3dc09be0     	ldr	q0, [sp, #608]
     718: 1e750805     	fmul	d5, d0, d21
     71c: 1e6538c5     	fsub	d5, d6, d5
     720: 910b41a9     	add	x9, x13, #720
     724: fc287925     	str	d5, [x9, x8, lsl #3]
     728: 910f00c9     	add	x9, x6, #960
     72c: fc687936     	ldr	d22, [x9, x8, lsl #3]
     730: 1e750ba6     	fmul	d6, d29, d21
     734: 1e663ac6     	fsub	d6, d22, d6
     738: 910f01a9     	add	x9, x13, #960
     73c: fc287926     	str	d6, [x9, x8, lsl #3]
     740: 9112c0c9     	add	x9, x6, #1200
     744: fc687936     	ldr	d22, [x9, x8, lsl #3]
     748: 1e750bd7     	fmul	d23, d30, d21
     74c: 1e773ad6     	fsub	d22, d22, d23
     750: 9112c1a9     	add	x9, x13, #1200
     754: fc287936     	str	d22, [x9, x8, lsl #3]
     758: 911680c9     	add	x9, x6, #1440
     75c: fc687936     	ldr	d22, [x9, x8, lsl #3]
     760: 1e750bf7     	fmul	d23, d31, d21
     764: 1e773ad6     	fsub	d22, d22, d23
     768: 911681a9     	add	x9, x13, #1440
     76c: fc287936     	str	d22, [x9, x8, lsl #3]
     770: 911a40c9     	add	x9, x6, #1680
     774: fc687936     	ldr	d22, [x9, x8, lsl #3]
     778: 3dc097e1     	ldr	q1, [sp, #592]
     77c: 1e750837     	fmul	d23, d1, d21
     780: 1e773ad6     	fsub	d22, d22, d23
     784: 911a41a9     	add	x9, x13, #1680
     788: fc287936     	str	d22, [x9, x8, lsl #3]
     78c: 911e00c9     	add	x9, x6, #1920
     790: fc687936     	ldr	d22, [x9, x8, lsl #3]
     794: 1e7508f7     	fmul	d23, d7, d21
     798: 1e773ad6     	fsub	d22, d22, d23
     79c: 911e01ab     	add	x11, x13, #1920
     7a0: fc287976     	str	d22, [x11, x8, lsl #3]
     7a4: 9121c0cb     	add	x11, x6, #2160
     7a8: fc687976     	ldr	d22, [x11, x8, lsl #3]
     7ac: 3dc093fe     	ldr	q30, [sp, #576]
     7b0: 1e750bd7     	fmul	d23, d30, d21
     7b4: 1e773ad6     	fsub	d22, d22, d23
     7b8: 9121c1ab     	add	x11, x13, #2160
     7bc: fc287976     	str	d22, [x11, x8, lsl #3]
     7c0: 912580cb     	add	x11, x6, #2400
     7c4: fc687976     	ldr	d22, [x11, x8, lsl #3]
     7c8: 1e750a10     	fmul	d16, d16, d21
     7cc: 1e703ad0     	fsub	d16, d22, d16
     7d0: 912581ae     	add	x14, x13, #2400
     7d4: fc2879d0     	str	d16, [x14, x8, lsl #3]
     7d8: 912940ce     	add	x14, x6, #2640
     7dc: fc6879d0     	ldr	d16, [x14, x8, lsl #3]
     7e0: 1e750b16     	fmul	d22, d24, d21
     7e4: 1e763a10     	fsub	d16, d16, d22
     7e8: 912941ae     	add	x14, x13, #2640
     7ec: fc2879d0     	str	d16, [x14, x8, lsl #3]
     7f0: 912d00ce     	add	x14, x6, #2880
     7f4: fc6879d0     	ldr	d16, [x14, x8, lsl #3]
     7f8: 1e750a31     	fmul	d17, d17, d21
     7fc: 1e713a10     	fsub	d16, d16, d17
     800: 912d01ae     	add	x14, x13, #2880
     804: fc2879d0     	str	d16, [x14, x8, lsl #3]
     808: 9130c0ce     	add	x14, x6, #3120
     80c: fc6879d0     	ldr	d16, [x14, x8, lsl #3]
     810: 3dc08bfe     	ldr	q30, [sp, #544]
     814: 1e750bd1     	fmul	d17, d30, d21
     818: 1e713a10     	fsub	d16, d16, d17
     81c: 9130c1af     	add	x15, x13, #3120
     820: fc2879f0     	str	d16, [x15, x8, lsl #3]
     824: 913480cf     	add	x15, x6, #3360
     828: fc6879f1     	ldr	d17, [x15, x8, lsl #3]
     82c: 1e750a50     	fmul	d16, d18, d21
     830: 1e703a30     	fsub	d16, d17, d16
     834: 913481a0     	add	x0, x13, #3360
     838: fc287810     	str	d16, [x0, x8, lsl #3]
     83c: 913840c0     	add	x0, x6, #3600
     840: fc687812     	ldr	d18, [x0, x8, lsl #3]
     844: 3dc087e3     	ldr	q3, [sp, #528]
     848: 1e750871     	fmul	d17, d3, d21
     84c: 1e713a51     	fsub	d17, d18, d17
     850: 913841a0     	add	x0, x13, #3600
     854: fc287811     	str	d17, [x0, x8, lsl #3]
     858: 913c00c0     	add	x0, x6, #3840
     85c: fc687816     	ldr	d22, [x0, x8, lsl #3]
     860: 1e750a72     	fmul	d18, d19, d21
     864: 1e723ad2     	fsub	d18, d22, d18
     868: 913c01a0     	add	x0, x13, #3840
     86c: fc287812     	str	d18, [x0, x8, lsl #3]
     870: 913fc0c0     	add	x0, x6, #4080
     874: fc687816     	ldr	d22, [x0, x8, lsl #3]
     878: 3dc083e4     	ldr	q4, [sp, #512]
     87c: 1e750893     	fmul	d19, d4, d21
     880: 1e733ad3     	fsub	d19, d22, d19
     884: 913fc1a0     	add	x0, x13, #4080
     888: fc287813     	str	d19, [x0, x8, lsl #3]
     88c: d2821c00     	mov	x0, #4320
     890: 8b0000c0     	add	x0, x6, x0
     894: fc687816     	ldr	d22, [x0, x8, lsl #3]
     898: 1e750a94     	fmul	d20, d20, d21
     89c: 1e743ad4     	fsub	d20, d22, d20
     8a0: d2821c00     	mov	x0, #4320
     8a4: 8b0001a0     	add	x0, x13, x0
     8a8: fc287814     	str	d20, [x0, x8, lsl #3]
     8ac: d2823a00     	mov	x0, #4560
     8b0: 8b0000c0     	add	x0, x6, x0
     8b4: fc687817     	ldr	d23, [x0, x8, lsl #3]
     8b8: 3dc07fe0     	ldr	q0, [sp, #496]
     8bc: 1e750815     	fmul	d21, d0, d21
     8c0: 1e753af5     	fsub	d21, d23, d21
     8c4: d2823a00     	mov	x0, #4560
     8c8: 8b0001a0     	add	x0, x13, x0
     8cc: fc287815     	str	d21, [x0, x8, lsl #3]
     8d0: d2800020     	mov	x0, #1
     8d4: 91000546     	add	x6, x10, #1
     8d8: eb0a00df     	cmp	x6, x10
     8dc: 54004fe3     	b.lo	0x12d8 <_mech_compact_numeric_5+0x12d8>
     8e0: d2800000     	mov	x0, #0
     8e4: 9100054a     	add	x10, x10, #1
     8e8: 2a07018c     	orr	w12, w12, w7
     8ec: aa0d03e6     	mov	x6, x13
     8f0: 17fffddd     	b	0x64 <_mech_compact_numeric_5+0x64>
     8f4: d37df10b     	lsl	x11, x8, #3
     8f8: 3ceb68c5     	ldr	q5, [x6, x11]
     8fc: 9103c0c0     	add	x0, x6, #240
     900: 3ceb6806     	ldr	q6, [x0, x11]
     904: 910780c0     	add	x0, x6, #480
     908: 3ceb6815     	ldr	q21, [x0, x11]
     90c: 910b40c0     	add	x0, x6, #720
     910: 3ceb6816     	ldr	q22, [x0, x11]
     914: 910f00c0     	add	x0, x6, #960
     918: 3ceb6808     	ldr	q8, [x0, x11]
     91c: 9112c0c0     	add	x0, x6, #1200
     920: 3ceb6809     	ldr	q9, [x0, x11]
     924: 911680c0     	add	x0, x6, #1440
     928: 3ceb680a     	ldr	q10, [x0, x11]
     92c: 911a40c0     	add	x0, x6, #1680
     930: 3ceb680b     	ldr	q11, [x0, x11]
     934: 911e00c0     	add	x0, x6, #1920
     938: 3ceb680c     	ldr	q12, [x0, x11]
     93c: 9121c0c0     	add	x0, x6, #2160
     940: 3ceb680d     	ldr	q13, [x0, x11]
     944: 912580c0     	add	x0, x6, #2400
     948: 3ceb680e     	ldr	q14, [x0, x11]
     94c: 912940c0     	add	x0, x6, #2640
     950: 3ceb680f     	ldr	q15, [x0, x11]
     954: 912d00c0     	add	x0, x6, #2880
     958: 3ceb6802     	ldr	q2, [x0, x11]
     95c: 9130c0c0     	add	x0, x6, #3120
     960: 3ceb6803     	ldr	q3, [x0, x11]
     964: 913480c0     	add	x0, x6, #3360
     968: 3ceb6804     	ldr	q4, [x0, x11]
     96c: 913840c0     	add	x0, x6, #3600
     970: 3ceb6817     	ldr	q23, [x0, x11]
     974: 913c00c0     	add	x0, x6, #3840
     978: 3ceb6818     	ldr	q24, [x0, x11]
     97c: 913fc0c0     	add	x0, x6, #4080
     980: 3ceb6800     	ldr	q0, [x0, x11]
     984: d2821c00     	mov	x0, #4320
     988: 8b0000c0     	add	x0, x6, x0
     98c: 3ceb681a     	ldr	q26, [x0, x11]
     990: d2823a00     	mov	x0, #4560
     994: 8b0000c0     	add	x0, x6, x0
     998: 3ceb681c     	ldr	q28, [x0, x11]
     99c: 4f00e401     	movi.16b	v1, #0
     9a0: 4fd990a5     	fmul.2d	v5, v5, v25[0]
     9a4: 4e65d421     	fadd.2d	v1, v1, v5
     9a8: 4fd998c5     	fmul.2d	v5, v6, v25[1]
     9ac: 4e65d421     	fadd.2d	v1, v1, v5
     9b0: 4fdb92a5     	fmul.2d	v5, v21, v27[0]
     9b4: 4e65d421     	fadd.2d	v1, v1, v5
     9b8: 4fdb9ac5     	fmul.2d	v5, v22, v27[1]
     9bc: 4e65d421     	fadd.2d	v1, v1, v5
     9c0: 4fdd9105     	fmul.2d	v5, v8, v29[0]
     9c4: 4e65d421     	fadd.2d	v1, v1, v5
     9c8: 4fdd9925     	fmul.2d	v5, v9, v29[1]
     9cc: 4e65d421     	fadd.2d	v1, v1, v5
     9d0: 4fdf9145     	fmul.2d	v5, v10, v31[0]
     9d4: 4e65d421     	fadd.2d	v1, v1, v5
     9d8: 4fdf9965     	fmul.2d	v5, v11, v31[1]
     9dc: 4e65d421     	fadd.2d	v1, v1, v5
     9e0: 4fc79185     	fmul.2d	v5, v12, v7[0]
     9e4: 4e65d421     	fadd.2d	v1, v1, v5
     9e8: 4fc799a5     	fmul.2d	v5, v13, v7[1]
     9ec: 4e65d421     	fadd.2d	v1, v1, v5
     9f0: 4fd091c5     	fmul.2d	v5, v14, v16[0]
     9f4: 4e65d421     	fadd.2d	v1, v1, v5
     9f8: 4fd099e5     	fmul.2d	v5, v15, v16[1]
     9fc: 4e65d421     	fadd.2d	v1, v1, v5
     a00: 4fd19042     	fmul.2d	v2, v2, v17[0]
     a04: 4e62d421     	fadd.2d	v1, v1, v2
     a08: 4fd19862     	fmul.2d	v2, v3, v17[1]
     a0c: 4e62d421     	fadd.2d	v1, v1, v2
     a10: 4fd29082     	fmul.2d	v2, v4, v18[0]
     a14: 4e62d421     	fadd.2d	v1, v1, v2
     a18: 4fd29ae2     	fmul.2d	v2, v23, v18[1]
     a1c: 4e62d421     	fadd.2d	v1, v1, v2
     a20: 4fd39302     	fmul.2d	v2, v24, v19[0]
     a24: 4e62d421     	fadd.2d	v1, v1, v2
     a28: 4fd39800     	fmul.2d	v0, v0, v19[1]
     a2c: 4e60d420     	fadd.2d	v0, v1, v0
     a30: 4fd49341     	fmul.2d	v1, v26, v20[0]
     a34: 4e61d400     	fadd.2d	v0, v0, v1
     a38: 4fd49b81     	fmul.2d	v1, v28, v20[1]
     a3c: 4e61d415     	fadd.2d	v21, v0, v1
     a40: 3cab6935     	str	q21, [x9, x11]
     a44: 3ceb68c0     	ldr	q0, [x6, x11]
     a48: 4fd992a1     	fmul.2d	v1, v21, v25[0]
     a4c: 4ee1d400     	fsub.2d	v0, v0, v1
     a50: 3cab69a0     	str	q0, [x13, x11]
     a54: 9103c0c0     	add	x0, x6, #240
     a58: 3ceb6800     	ldr	q0, [x0, x11]
     a5c: 4fd99aa1     	fmul.2d	v1, v21, v25[1]
     a60: 4ee1d400     	fsub.2d	v0, v0, v1
     a64: 9103c1a0     	add	x0, x13, #240
     a68: 3cab6800     	str	q0, [x0, x11]
     a6c: 910780c0     	add	x0, x6, #480
     a70: 3ceb6800     	ldr	q0, [x0, x11]
     a74: 4fdb92a1     	fmul.2d	v1, v21, v27[0]
     a78: 4ee1d400     	fsub.2d	v0, v0, v1
     a7c: 910781a0     	add	x0, x13, #480
     a80: 3cab6800     	str	q0, [x0, x11]
     a84: 910b40c0     	add	x0, x6, #720
     a88: 3ceb6800     	ldr	q0, [x0, x11]
     a8c: 4fdb9aa1     	fmul.2d	v1, v21, v27[1]
     a90: 4ee1d400     	fsub.2d	v0, v0, v1
     a94: 910b41a0     	add	x0, x13, #720
     a98: 3cab6800     	str	q0, [x0, x11]
     a9c: 910f00c0     	add	x0, x6, #960
     aa0: 3ceb6800     	ldr	q0, [x0, x11]
     aa4: 4fdd92a1     	fmul.2d	v1, v21, v29[0]
     aa8: 4ee1d400     	fsub.2d	v0, v0, v1
     aac: 910f01a0     	add	x0, x13, #960
     ab0: 3cab6800     	str	q0, [x0, x11]
     ab4: 9112c0c0     	add	x0, x6, #1200
     ab8: 3ceb6800     	ldr	q0, [x0, x11]
     abc: 4fdd9aa1     	fmul.2d	v1, v21, v29[1]
     ac0: 4ee1d400     	fsub.2d	v0, v0, v1
     ac4: 9112c1a0     	add	x0, x13, #1200
     ac8: 3cab6800     	str	q0, [x0, x11]
     acc: 911680c0     	add	x0, x6, #1440
     ad0: 3ceb6800     	ldr	q0, [x0, x11]
     ad4: 4fdf92a1     	fmul.2d	v1, v21, v31[0]
     ad8: 4ee1d400     	fsub.2d	v0, v0, v1
     adc: 911681a0     	add	x0, x13, #1440
     ae0: 3cab6800     	str	q0, [x0, x11]
     ae4: 911a40c0     	add	x0, x6, #1680
     ae8: 3ceb6800     	ldr	q0, [x0, x11]
     aec: 4fdf9aa1     	fmul.2d	v1, v21, v31[1]
     af0: 4ee1d400     	fsub.2d	v0, v0, v1
     af4: 911a41a0     	add	x0, x13, #1680
     af8: 3cab6800     	str	q0, [x0, x11]
     afc: 911e00c0     	add	x0, x6, #1920
     b00: 3ceb6800     	ldr	q0, [x0, x11]
     b04: 4fc792a1     	fmul.2d	v1, v21, v7[0]
     b08: 4ee1d400     	fsub.2d	v0, v0, v1
     b0c: 911e01a0     	add	x0, x13, #1920
     b10: 3cab6800     	str	q0, [x0, x11]
     b14: 9121c0c0     	add	x0, x6, #2160
     b18: 3ceb6800     	ldr	q0, [x0, x11]
     b1c: 4fc79aa1     	fmul.2d	v1, v21, v7[1]
     b20: 4ee1d400     	fsub.2d	v0, v0, v1
     b24: 9121c1a0     	add	x0, x13, #2160
     b28: 3cab6800     	str	q0, [x0, x11]
     b2c: 912580c0     	add	x0, x6, #2400
     b30: 3ceb6800     	ldr	q0, [x0, x11]
     b34: 4fd092a1     	fmul.2d	v1, v21, v16[0]
     b38: 4ee1d400     	fsub.2d	v0, v0, v1
     b3c: 912581a0     	add	x0, x13, #2400
     b40: 3cab6800     	str	q0, [x0, x11]
     b44: 912940c0     	add	x0, x6, #2640
     b48: 3ceb6800     	ldr	q0, [x0, x11]
     b4c: 4fd09aa1     	fmul.2d	v1, v21, v16[1]
     b50: 4ee1d400     	fsub.2d	v0, v0, v1
     b54: 912941a0     	add	x0, x13, #2640
     b58: 3cab6800     	str	q0, [x0, x11]
     b5c: 912d00c0     	add	x0, x6, #2880
     b60: 3ceb6800     	ldr	q0, [x0, x11]
     b64: 4fd192a1     	fmul.2d	v1, v21, v17[0]
     b68: 4ee1d400     	fsub.2d	v0, v0, v1
     b6c: 912d01a0     	add	x0, x13, #2880
     b70: 3cab6800     	str	q0, [x0, x11]
     b74: 9130c0c0     	add	x0, x6, #3120
     b78: 3ceb6800     	ldr	q0, [x0, x11]
     b7c: 4fd19aa1     	fmul.2d	v1, v21, v17[1]
     b80: 4ee1d400     	fsub.2d	v0, v0, v1
     b84: 9130c1a0     	add	x0, x13, #3120
     b88: 3cab6800     	str	q0, [x0, x11]
     b8c: 913480c0     	add	x0, x6, #3360
     b90: 3ceb6800     	ldr	q0, [x0, x11]
     b94: 4fd292a1     	fmul.2d	v1, v21, v18[0]
     b98: 4ee1d400     	fsub.2d	v0, v0, v1
     b9c: 913481a0     	add	x0, x13, #3360
     ba0: 3cab6800     	str	q0, [x0, x11]
     ba4: 913840c0     	add	x0, x6, #3600
     ba8: 3ceb6800     	ldr	q0, [x0, x11]
     bac: 4fd29aa1     	fmul.2d	v1, v21, v18[1]
     bb0: 4ee1d400     	fsub.2d	v0, v0, v1
     bb4: 913841a0     	add	x0, x13, #3600
     bb8: 3cab6800     	str	q0, [x0, x11]
     bbc: 913c00c0     	add	x0, x6, #3840
     bc0: 3ceb6800     	ldr	q0, [x0, x11]
     bc4: 4fd392a1     	fmul.2d	v1, v21, v19[0]
     bc8: 4ee1d400     	fsub.2d	v0, v0, v1
     bcc: 913c01a0     	add	x0, x13, #3840
     bd0: 3cab6800     	str	q0, [x0, x11]
     bd4: 913fc0c0     	add	x0, x6, #4080
     bd8: 3ceb6800     	ldr	q0, [x0, x11]
     bdc: 4fd39aa1     	fmul.2d	v1, v21, v19[1]
     be0: 4ee1d400     	fsub.2d	v0, v0, v1
     be4: 913fc1a0     	add	x0, x13, #4080
     be8: 3cab6800     	str	q0, [x0, x11]
     bec: d2821c00     	mov	x0, #4320
     bf0: 8b0000c0     	add	x0, x6, x0
     bf4: 3ceb6800     	ldr	q0, [x0, x11]
     bf8: 4fd492a1     	fmul.2d	v1, v21, v20[0]
     bfc: 4ee1d400     	fsub.2d	v0, v0, v1
     c00: d2821c00     	mov	x0, #4320
     c04: 8b0001a0     	add	x0, x13, x0
     c08: 3cab6800     	str	q0, [x0, x11]
     c0c: d2823a00     	mov	x0, #4560
     c10: 8b0000c0     	add	x0, x6, x0
     c14: 3ceb6800     	ldr	q0, [x0, x11]
     c18: 4fd49aa1     	fmul.2d	v1, v21, v20[1]
     c1c: 4ee1d400     	fsub.2d	v0, v0, v1
     c20: d2823a00     	mov	x0, #4560
     c24: 8b0001a0     	add	x0, x13, x0
     c28: 3cab6800     	str	q0, [x0, x11]
     c2c: 91000908     	add	x8, x8, #2
     c30: 17fffe46     	b	0x548 <_mech_compact_numeric_5+0x548>
     c34: d37df10b     	lsl	x11, x8, #3
     c38: 3ceb68c0     	ldr	q0, [x6, x11]
     c3c: 4f00e402     	movi.16b	v2, #0
     c40: 4fd99000     	fmul.2d	v0, v0, v25[0]
     c44: 4e60d440     	fadd.2d	v0, v2, v0
     c48: 910040c0     	add	x0, x6, #16
     c4c: 3ceb6801     	ldr	q1, [x0, x11]
     c50: 4fd99021     	fmul.2d	v1, v1, v25[0]
     c54: 4e61d442     	fadd.2d	v2, v2, v1
     c58: 9103c0c0     	add	x0, x6, #240
     c5c: 3ceb6801     	ldr	q1, [x0, x11]
     c60: 4fd99821     	fmul.2d	v1, v1, v25[1]
     c64: 4e61d400     	fadd.2d	v0, v0, v1
     c68: 910400c0     	add	x0, x6, #256
     c6c: 3ceb6801     	ldr	q1, [x0, x11]
     c70: 4fd99821     	fmul.2d	v1, v1, v25[1]
     c74: 4e61d442     	fadd.2d	v2, v2, v1
     c78: 910780c0     	add	x0, x6, #480
     c7c: 3ceb6801     	ldr	q1, [x0, x11]
     c80: 4fdb9021     	fmul.2d	v1, v1, v27[0]
     c84: 4e61d400     	fadd.2d	v0, v0, v1
     c88: 9107c0c0     	add	x0, x6, #496
     c8c: 3ceb6801     	ldr	q1, [x0, x11]
     c90: 4fdb9021     	fmul.2d	v1, v1, v27[0]
     c94: 4e61d442     	fadd.2d	v2, v2, v1
     c98: 910b40c0     	add	x0, x6, #720
     c9c: 3ceb6801     	ldr	q1, [x0, x11]
     ca0: 4fdb9821     	fmul.2d	v1, v1, v27[1]
     ca4: 4e61d400     	fadd.2d	v0, v0, v1
     ca8: 910b80c0     	add	x0, x6, #736
     cac: 3ceb6801     	ldr	q1, [x0, x11]
     cb0: 4fdb9821     	fmul.2d	v1, v1, v27[1]
     cb4: 4e61d442     	fadd.2d	v2, v2, v1
     cb8: 910f00c0     	add	x0, x6, #960
     cbc: 3ceb6801     	ldr	q1, [x0, x11]
     cc0: 4fdd9021     	fmul.2d	v1, v1, v29[0]
     cc4: 4e61d400     	fadd.2d	v0, v0, v1
     cc8: 910f40c0     	add	x0, x6, #976
     ccc: 3ceb6801     	ldr	q1, [x0, x11]
     cd0: 4fdd9021     	fmul.2d	v1, v1, v29[0]
     cd4: 4e61d442     	fadd.2d	v2, v2, v1
     cd8: 9112c0c0     	add	x0, x6, #1200
     cdc: 3ceb6801     	ldr	q1, [x0, x11]
     ce0: 4fdd9821     	fmul.2d	v1, v1, v29[1]
     ce4: 4e61d400     	fadd.2d	v0, v0, v1
     ce8: 911300c0     	add	x0, x6, #1216
     cec: 3ceb6801     	ldr	q1, [x0, x11]
     cf0: 4fdd9821     	fmul.2d	v1, v1, v29[1]
     cf4: 4e61d442     	fadd.2d	v2, v2, v1
     cf8: 911680c0     	add	x0, x6, #1440
     cfc: 3ceb6801     	ldr	q1, [x0, x11]
     d00: 4fdf9021     	fmul.2d	v1, v1, v31[0]
     d04: 4e61d400     	fadd.2d	v0, v0, v1
     d08: 9116c0c0     	add	x0, x6, #1456
     d0c: 3ceb6801     	ldr	q1, [x0, x11]
     d10: 4fdf9021     	fmul.2d	v1, v1, v31[0]
     d14: 4e61d442     	fadd.2d	v2, v2, v1
     d18: 911a40c0     	add	x0, x6, #1680
     d1c: 3ceb6801     	ldr	q1, [x0, x11]
     d20: 4fdf9821     	fmul.2d	v1, v1, v31[1]
     d24: 4e61d400     	fadd.2d	v0, v0, v1
     d28: 911a80c0     	add	x0, x6, #1696
     d2c: 3ceb6801     	ldr	q1, [x0, x11]
     d30: 4fdf9821     	fmul.2d	v1, v1, v31[1]
     d34: 4e61d442     	fadd.2d	v2, v2, v1
     d38: 911e00c0     	add	x0, x6, #1920
     d3c: 3ceb6801     	ldr	q1, [x0, x11]
     d40: 4fc79021     	fmul.2d	v1, v1, v7[0]
     d44: 4e61d400     	fadd.2d	v0, v0, v1
     d48: 911e40c0     	add	x0, x6, #1936
     d4c: 3ceb6801     	ldr	q1, [x0, x11]
     d50: 4fc79021     	fmul.2d	v1, v1, v7[0]
     d54: 4e61d442     	fadd.2d	v2, v2, v1
     d58: 9121c0c0     	add	x0, x6, #2160
     d5c: 3ceb6801     	ldr	q1, [x0, x11]
     d60: 4fc79821     	fmul.2d	v1, v1, v7[1]
     d64: 4e61d400     	fadd.2d	v0, v0, v1
     d68: 912200c0     	add	x0, x6, #2176
     d6c: 3ceb6801     	ldr	q1, [x0, x11]
     d70: 4fc79821     	fmul.2d	v1, v1, v7[1]
     d74: 4e61d442     	fadd.2d	v2, v2, v1
     d78: 912580c0     	add	x0, x6, #2400
     d7c: 3ceb6801     	ldr	q1, [x0, x11]
     d80: 4fd09021     	fmul.2d	v1, v1, v16[0]
     d84: 4e61d400     	fadd.2d	v0, v0, v1
     d88: 9125c0c0     	add	x0, x6, #2416
     d8c: 3ceb6801     	ldr	q1, [x0, x11]
     d90: 4fd09021     	fmul.2d	v1, v1, v16[0]
     d94: 4e61d442     	fadd.2d	v2, v2, v1
     d98: 912940c0     	add	x0, x6, #2640
     d9c: 3ceb6801     	ldr	q1, [x0, x11]
     da0: 4fd09821     	fmul.2d	v1, v1, v16[1]
     da4: 4e61d400     	fadd.2d	v0, v0, v1
     da8: 912980c0     	add	x0, x6, #2656
     dac: 3ceb6801     	ldr	q1, [x0, x11]
     db0: 4fd09821     	fmul.2d	v1, v1, v16[1]
     db4: 4e61d442     	fadd.2d	v2, v2, v1
     db8: 912d00c0     	add	x0, x6, #2880
     dbc: 3ceb6801     	ldr	q1, [x0, x11]
     dc0: 4fd19021     	fmul.2d	v1, v1, v17[0]
     dc4: 4e61d400     	fadd.2d	v0, v0, v1
     dc8: 912d40c0     	add	x0, x6, #2896
     dcc: 3ceb6801     	ldr	q1, [x0, x11]
     dd0: 4fd19021     	fmul.2d	v1, v1, v17[0]
     dd4: 4e61d442     	fadd.2d	v2, v2, v1
     dd8: 9130c0c0     	add	x0, x6, #3120
     ddc: 3ceb6801     	ldr	q1, [x0, x11]
     de0: 4fd19821     	fmul.2d	v1, v1, v17[1]
     de4: 4e61d400     	fadd.2d	v0, v0, v1
     de8: 913100c0     	add	x0, x6, #3136
     dec: 3ceb6801     	ldr	q1, [x0, x11]
     df0: 4fd19821     	fmul.2d	v1, v1, v17[1]
     df4: 4e61d442     	fadd.2d	v2, v2, v1
     df8: 913480c0     	add	x0, x6, #3360
     dfc: 3ceb6801     	ldr	q1, [x0, x11]
     e00: 4fd29021     	fmul.2d	v1, v1, v18[0]
     e04: 4e61d400     	fadd.2d	v0, v0, v1
     e08: 9134c0c0     	add	x0, x6, #3376
     e0c: 3ceb6801     	ldr	q1, [x0, x11]
     e10: 4fd29021     	fmul.2d	v1, v1, v18[0]
     e14: 4e61d442     	fadd.2d	v2, v2, v1
     e18: 913840c0     	add	x0, x6, #3600
     e1c: 3ceb6801     	ldr	q1, [x0, x11]
     e20: 4fd29821     	fmul.2d	v1, v1, v18[1]
     e24: 4e61d400     	fadd.2d	v0, v0, v1
     e28: 913880c0     	add	x0, x6, #3616
     e2c: 3ceb6801     	ldr	q1, [x0, x11]
     e30: 4fd29821     	fmul.2d	v1, v1, v18[1]
     e34: 4e61d442     	fadd.2d	v2, v2, v1
     e38: 913c00c0     	add	x0, x6, #3840
     e3c: 3ceb6801     	ldr	q1, [x0, x11]
     e40: 4fd39021     	fmul.2d	v1, v1, v19[0]
     e44: 4e61d400     	fadd.2d	v0, v0, v1
     e48: 913c40c0     	add	x0, x6, #3856
     e4c: 3ceb6801     	ldr	q1, [x0, x11]
     e50: 4fd39021     	fmul.2d	v1, v1, v19[0]
     e54: 4e61d443     	fadd.2d	v3, v2, v1
     e58: 913fc0c0     	add	x0, x6, #4080
     e5c: 3ceb6801     	ldr	q1, [x0, x11]
     e60: 4fd39821     	fmul.2d	v1, v1, v19[1]
     e64: 4e61d402     	fadd.2d	v2, v0, v1
     e68: 914004c0     	add	x0, x6, #1, lsl #12     ; =4096
     e6c: 3ceb6800     	ldr	q0, [x0, x11]
     e70: 4fd39800     	fmul.2d	v0, v0, v19[1]
     e74: 4e60d460     	fadd.2d	v0, v3, v0
     e78: d2821c00     	mov	x0, #4320
     e7c: 8b0000c0     	add	x0, x6, x0
     e80: 3ceb6801     	ldr	q1, [x0, x11]
     e84: 4fd49021     	fmul.2d	v1, v1, v20[0]
     e88: 4e61d442     	fadd.2d	v2, v2, v1
     e8c: d2821e00     	mov	x0, #4336
     e90: 8b0000c0     	add	x0, x6, x0
     e94: 3ceb6801     	ldr	q1, [x0, x11]
     e98: 4fd49021     	fmul.2d	v1, v1, v20[0]
     e9c: 4e61d400     	fadd.2d	v0, v0, v1
     ea0: d2823a00     	mov	x0, #4560
     ea4: 8b0000c0     	add	x0, x6, x0
     ea8: 3ceb6801     	ldr	q1, [x0, x11]
     eac: 4fd49821     	fmul.2d	v1, v1, v20[1]
     eb0: 4e61d456     	fadd.2d	v22, v2, v1
     eb4: d2823c00     	mov	x0, #4576
     eb8: 8b0000c0     	add	x0, x6, x0
     ebc: 3ceb6801     	ldr	q1, [x0, x11]
     ec0: 4fd49821     	fmul.2d	v1, v1, v20[1]
     ec4: 4e61d415     	fadd.2d	v21, v0, v1
     ec8: 3cab6936     	str	q22, [x9, x11]
     ecc: 91004120     	add	x0, x9, #16
     ed0: 3cab6815     	str	q21, [x0, x11]
     ed4: 3ceb68c0     	ldr	q0, [x6, x11]
     ed8: 4fd992c1     	fmul.2d	v1, v22, v25[0]
     edc: 4ee1d400     	fsub.2d	v0, v0, v1
     ee0: 3cab69a0     	str	q0, [x13, x11]
     ee4: 910040c0     	add	x0, x6, #16
     ee8: 3ceb6800     	ldr	q0, [x0, x11]
     eec: 4fd992a1     	fmul.2d	v1, v21, v25[0]
     ef0: 4ee1d400     	fsub.2d	v0, v0, v1
     ef4: 910041a0     	add	x0, x13, #16
     ef8: 3cab6800     	str	q0, [x0, x11]
     efc: 9103c0c0     	add	x0, x6, #240
     f00: 3ceb6800     	ldr	q0, [x0, x11]
     f04: 4fd99ac1     	fmul.2d	v1, v22, v25[1]
     f08: 4ee1d400     	fsub.2d	v0, v0, v1
     f0c: 9103c1a0     	add	x0, x13, #240
     f10: 3cab6800     	str	q0, [x0, x11]
     f14: 910400c0     	add	x0, x6, #256
     f18: 3ceb6800     	ldr	q0, [x0, x11]
     f1c: 4fd99aa1     	fmul.2d	v1, v21, v25[1]
     f20: 4ee1d400     	fsub.2d	v0, v0, v1
     f24: 910401a0     	add	x0, x13, #256
     f28: 3cab6800     	str	q0, [x0, x11]
     f2c: 910780c0     	add	x0, x6, #480
     f30: 3ceb6800     	ldr	q0, [x0, x11]
     f34: 4fdb92c1     	fmul.2d	v1, v22, v27[0]
     f38: 4ee1d400     	fsub.2d	v0, v0, v1
     f3c: 910781a0     	add	x0, x13, #480
     f40: 3cab6800     	str	q0, [x0, x11]
     f44: 9107c0c0     	add	x0, x6, #496
     f48: 3ceb6801     	ldr	q1, [x0, x11]
     f4c: 4fdb92a0     	fmul.2d	v0, v21, v27[0]
     f50: 4ee0d420     	fsub.2d	v0, v1, v0
     f54: 9107c1a0     	add	x0, x13, #496
     f58: 3cab6800     	str	q0, [x0, x11]
     f5c: 910b40c0     	add	x0, x6, #720
     f60: 3ceb6802     	ldr	q2, [x0, x11]
     f64: 4fdb9ac1     	fmul.2d	v1, v22, v27[1]
     f68: 4ee1d441     	fsub.2d	v1, v2, v1
     f6c: 910b41ae     	add	x14, x13, #720
     f70: 3cab69c1     	str	q1, [x14, x11]
     f74: 910b80ce     	add	x14, x6, #736
     f78: 3ceb69c3     	ldr	q3, [x14, x11]
     f7c: 4fdb9aa2     	fmul.2d	v2, v21, v27[1]
     f80: 4ee2d462     	fsub.2d	v2, v3, v2
     f84: 910b81ae     	add	x14, x13, #736
     f88: 3cab69c2     	str	q2, [x14, x11]
     f8c: 910f00ce     	add	x14, x6, #960
     f90: 3ceb69c4     	ldr	q4, [x14, x11]
     f94: 4fdd92c3     	fmul.2d	v3, v22, v29[0]
     f98: 4ee3d483     	fsub.2d	v3, v4, v3
     f9c: 910f01ae     	add	x14, x13, #960
     fa0: 3cab69c3     	str	q3, [x14, x11]
     fa4: 910f40ce     	add	x14, x6, #976
     fa8: 3ceb69c5     	ldr	q5, [x14, x11]
     fac: 4fdd92a4     	fmul.2d	v4, v21, v29[0]
     fb0: 4ee4d4a4     	fsub.2d	v4, v5, v4
     fb4: 910f41ae     	add	x14, x13, #976
     fb8: 3cab69c4     	str	q4, [x14, x11]
     fbc: 9112c0ce     	add	x14, x6, #1200
     fc0: 3ceb69c6     	ldr	q6, [x14, x11]
     fc4: 4fdd9ac5     	fmul.2d	v5, v22, v29[1]
     fc8: 4ee5d4c5     	fsub.2d	v5, v6, v5
     fcc: 9112c1ae     	add	x14, x13, #1200
     fd0: 3cab69c5     	str	q5, [x14, x11]
     fd4: 911300ce     	add	x14, x6, #1216
     fd8: 3ceb69d7     	ldr	q23, [x14, x11]
     fdc: 4fdd9aa6     	fmul.2d	v6, v21, v29[1]
     fe0: 4ee6d6e6     	fsub.2d	v6, v23, v6
     fe4: 911301ae     	add	x14, x13, #1216
     fe8: 3cab69c6     	str	q6, [x14, x11]
     fec: 911680ce     	add	x14, x6, #1440
     ff0: 3ceb69d7     	ldr	q23, [x14, x11]
     ff4: 4fdf92d8     	fmul.2d	v24, v22, v31[0]
     ff8: 4ef8d6f7     	fsub.2d	v23, v23, v24
     ffc: 911681ae     	add	x14, x13, #1440
    1000: 3cab69d7     	str	q23, [x14, x11]
    1004: 9116c0ce     	add	x14, x6, #1456
    1008: 3ceb69d7     	ldr	q23, [x14, x11]
    100c: 4fdf92b8     	fmul.2d	v24, v21, v31[0]
    1010: 4ef8d6f7     	fsub.2d	v23, v23, v24
    1014: 9116c1ae     	add	x14, x13, #1456
    1018: 3cab69d7     	str	q23, [x14, x11]
    101c: 911a40ce     	add	x14, x6, #1680
    1020: 3ceb69d7     	ldr	q23, [x14, x11]
    1024: 4fdf9ad8     	fmul.2d	v24, v22, v31[1]
    1028: 4ef8d6f7     	fsub.2d	v23, v23, v24
    102c: 911a41ae     	add	x14, x13, #1680
    1030: 3cab69d7     	str	q23, [x14, x11]
    1034: 911a80ce     	add	x14, x6, #1696
    1038: 3ceb69d7     	ldr	q23, [x14, x11]
    103c: 4fdf9ab8     	fmul.2d	v24, v21, v31[1]
    1040: 4ef8d6f7     	fsub.2d	v23, v23, v24
    1044: 911a81ae     	add	x14, x13, #1696
    1048: 3cab69d7     	str	q23, [x14, x11]
    104c: 911e00ce     	add	x14, x6, #1920
    1050: 3ceb69d7     	ldr	q23, [x14, x11]
    1054: 4fc792d8     	fmul.2d	v24, v22, v7[0]
    1058: 4ef8d6f7     	fsub.2d	v23, v23, v24
    105c: 911e01ae     	add	x14, x13, #1920
    1060: 3cab69d7     	str	q23, [x14, x11]
    1064: 911e40ce     	add	x14, x6, #1936
    1068: 3ceb69d7     	ldr	q23, [x14, x11]
    106c: 4fc792b8     	fmul.2d	v24, v21, v7[0]
    1070: 4ef8d6f7     	fsub.2d	v23, v23, v24
    1074: 911e41ae     	add	x14, x13, #1936
    1078: 3cab69d7     	str	q23, [x14, x11]
    107c: 9121c0ce     	add	x14, x6, #2160
    1080: 3ceb69d7     	ldr	q23, [x14, x11]
    1084: 4fc79ad8     	fmul.2d	v24, v22, v7[1]
    1088: 4ef8d6f7     	fsub.2d	v23, v23, v24
    108c: 9121c1ae     	add	x14, x13, #2160
    1090: 3cab69d7     	str	q23, [x14, x11]
    1094: 912200ce     	add	x14, x6, #2176
    1098: 3ceb69d7     	ldr	q23, [x14, x11]
    109c: 4fc79ab8     	fmul.2d	v24, v21, v7[1]
    10a0: 4ef8d6f7     	fsub.2d	v23, v23, v24
    10a4: 912201ae     	add	x14, x13, #2176
    10a8: 3cab69d7     	str	q23, [x14, x11]
    10ac: 912580ce     	add	x14, x6, #2400
    10b0: 3ceb69d7     	ldr	q23, [x14, x11]
    10b4: 4fd092d8     	fmul.2d	v24, v22, v16[0]
    10b8: 4ef8d6f7     	fsub.2d	v23, v23, v24
    10bc: 912581af     	add	x15, x13, #2400
    10c0: 3cab69f7     	str	q23, [x15, x11]
    10c4: 9125c0cf     	add	x15, x6, #2416
    10c8: 3ceb69f7     	ldr	q23, [x15, x11]
    10cc: 4fd092b8     	fmul.2d	v24, v21, v16[0]
    10d0: 4ef8d6f7     	fsub.2d	v23, v23, v24
    10d4: 9125c1a0     	add	x0, x13, #2416
    10d8: 3cab6817     	str	q23, [x0, x11]
    10dc: 912940c0     	add	x0, x6, #2640
    10e0: 3ceb6817     	ldr	q23, [x0, x11]
    10e4: 4fd09ad8     	fmul.2d	v24, v22, v16[1]
    10e8: 4ef8d6f7     	fsub.2d	v23, v23, v24
    10ec: 912941a0     	add	x0, x13, #2640
    10f0: 3cab6817     	str	q23, [x0, x11]
    10f4: 912980c0     	add	x0, x6, #2656
    10f8: 3ceb6817     	ldr	q23, [x0, x11]
    10fc: 4fd09ab8     	fmul.2d	v24, v21, v16[1]
    1100: 4ef8d6f7     	fsub.2d	v23, v23, v24
    1104: 912981a0     	add	x0, x13, #2656
    1108: 3cab6817     	str	q23, [x0, x11]
    110c: 912d00c0     	add	x0, x6, #2880
    1110: 3ceb6817     	ldr	q23, [x0, x11]
    1114: 4fd192d8     	fmul.2d	v24, v22, v17[0]
    1118: 4ef8d6f7     	fsub.2d	v23, v23, v24
    111c: 912d01a0     	add	x0, x13, #2880
    1120: 3cab6817     	str	q23, [x0, x11]
    1124: 912d40c0     	add	x0, x6, #2896
    1128: 3ceb6817     	ldr	q23, [x0, x11]
    112c: 4fd192b8     	fmul.2d	v24, v21, v17[0]
    1130: 4ef8d6f7     	fsub.2d	v23, v23, v24
    1134: 912d41a0     	add	x0, x13, #2896
    1138: 3cab6817     	str	q23, [x0, x11]
    113c: 9130c0c0     	add	x0, x6, #3120
    1140: 3ceb6817     	ldr	q23, [x0, x11]
    1144: 4fd19ad8     	fmul.2d	v24, v22, v17[1]
    1148: 4ef8d6f7     	fsub.2d	v23, v23, v24
    114c: 9130c1a0     	add	x0, x13, #3120
    1150: 3cab6817     	str	q23, [x0, x11]
    1154: 913100c0     	add	x0, x6, #3136
    1158: 3ceb6817     	ldr	q23, [x0, x11]
    115c: 4fd19ab8     	fmul.2d	v24, v21, v17[1]
    1160: 4ef8d6f7     	fsub.2d	v23, v23, v24
    1164: 913101a0     	add	x0, x13, #3136
    1168: 3cab6817     	str	q23, [x0, x11]
    116c: 913480c0     	add	x0, x6, #3360
    1170: 3ceb6818     	ldr	q24, [x0, x11]
    1174: 4fd292d7     	fmul.2d	v23, v22, v18[0]
    1178: 4ef7d717     	fsub.2d	v23, v24, v23
    117c: 913481a0     	add	x0, x13, #3360
    1180: 3cab6817     	str	q23, [x0, x11]
    1184: 9134c0c0     	add	x0, x6, #3376
    1188: 3ceb681a     	ldr	q26, [x0, x11]
    118c: 4fd292b8     	fmul.2d	v24, v21, v18[0]
    1190: 4ef8d758     	fsub.2d	v24, v26, v24
    1194: 9134c1a0     	add	x0, x13, #3376
    1198: 3cab6818     	str	q24, [x0, x11]
    119c: 913840c0     	add	x0, x6, #3600
    11a0: 3ceb681a     	ldr	q26, [x0, x11]
    11a4: 4fd29adc     	fmul.2d	v28, v22, v18[1]
    11a8: 4efcd75a     	fsub.2d	v26, v26, v28
    11ac: 913841a0     	add	x0, x13, #3600
    11b0: 3cab681a     	str	q26, [x0, x11]
    11b4: 913880c0     	add	x0, x6, #3616
    11b8: 3ceb681c     	ldr	q28, [x0, x11]
    11bc: 4fd29aba     	fmul.2d	v26, v21, v18[1]
    11c0: 4efad79a     	fsub.2d	v26, v28, v26
    11c4: 913881a0     	add	x0, x13, #3616
    11c8: 3cab681a     	str	q26, [x0, x11]
    11cc: 913c00c0     	add	x0, x6, #3840
    11d0: 3ceb681c     	ldr	q28, [x0, x11]
    11d4: 4fd392c0     	fmul.2d	v0, v22, v19[0]
    11d8: 4ee0d79c     	fsub.2d	v28, v28, v0
    11dc: 913c01a0     	add	x0, x13, #3840
    11e0: 3cab681c     	str	q28, [x0, x11]
    11e4: 913c40c0     	add	x0, x6, #3856
    11e8: 3ceb6800     	ldr	q0, [x0, x11]
    11ec: 4fd392bc     	fmul.2d	v28, v21, v19[0]
    11f0: 4efcd41c     	fsub.2d	v28, v0, v28
    11f4: 913c41a0     	add	x0, x13, #3856
    11f8: 3cab681c     	str	q28, [x0, x11]
    11fc: 913fc0c0     	add	x0, x6, #4080
    1200: 3ceb6800     	ldr	q0, [x0, x11]
    1204: 4fd39ac1     	fmul.2d	v1, v22, v19[1]
    1208: 4ee1d400     	fsub.2d	v0, v0, v1
    120c: 913fc1a0     	add	x0, x13, #4080
    1210: 3cab6800     	str	q0, [x0, x11]
    1214: 914004c0     	add	x0, x6, #1, lsl #12     ; =4096
    1218: 3ceb6800     	ldr	q0, [x0, x11]
    121c: 4fd39aa1     	fmul.2d	v1, v21, v19[1]
    1220: 4ee1d400     	fsub.2d	v0, v0, v1
    1224: 914005a0     	add	x0, x13, #1, lsl #12    ; =4096
    1228: 3cab6800     	str	q0, [x0, x11]
    122c: d2821c00     	mov	x0, #4320
    1230: 8b0000c0     	add	x0, x6, x0
    1234: 3ceb6800     	ldr	q0, [x0, x11]
    1238: 4fd492c1     	fmul.2d	v1, v22, v20[0]
    123c: 4ee1d400     	fsub.2d	v0, v0, v1
    1240: d2821c00     	mov	x0, #4320
    1244: 8b0001a0     	add	x0, x13, x0
    1248: 3cab6800     	str	q0, [x0, x11]
    124c: d2821e00     	mov	x0, #4336
    1250: 8b0000c0     	add	x0, x6, x0
    1254: 3ceb6800     	ldr	q0, [x0, x11]
    1258: 4fd492a1     	fmul.2d	v1, v21, v20[0]
    125c: 4ee1d400     	fsub.2d	v0, v0, v1
    1260: d2821e00     	mov	x0, #4336
    1264: 8b0001a0     	add	x0, x13, x0
    1268: 3cab6800     	str	q0, [x0, x11]
    126c: d2823a00     	mov	x0, #4560
    1270: 8b0000c0     	add	x0, x6, x0
    1274: 3ceb6800     	ldr	q0, [x0, x11]
    1278: 4fd49ac1     	fmul.2d	v1, v22, v20[1]
    127c: 4ee1d400     	fsub.2d	v0, v0, v1
    1280: d2823a00     	mov	x0, #4560
    1284: 8b0001a0     	add	x0, x13, x0
    1288: 3cab6800     	str	q0, [x0, x11]
    128c: d2823c00     	mov	x0, #4576
    1290: 8b0000c0     	add	x0, x6, x0
    1294: 3ceb6800     	ldr	q0, [x0, x11]
    1298: 4fd49aa1     	fmul.2d	v1, v21, v20[1]
    129c: 4ee1d400     	fsub.2d	v0, v0, v1
    12a0: d2823c00     	mov	x0, #4576
    12a4: 8b0001a0     	add	x0, x13, x0
    12a8: 3cab6800     	str	q0, [x0, x11]
    12ac: 91001108     	add	x8, x8, #4
    12b0: 17fffca4     	b	0x540 <_mech_compact_numeric_5+0x540>
    12b4: d28000a0     	mov	x0, #5
    12b8: f9000040     	str	x0, [x2]
    12bc: 52926060     	mov	w0, #37635
    12c0: 72a00020     	movk	w0, #1, lsl #16
    12c4: 14000007     	b	0x12e0 <_mech_compact_numeric_5+0x12e0>
    12c8: d2801c40     	mov	x0, #226
    12cc: f9000040     	str	x0, [x2]
    12d0: d2800080     	mov	x0, #4
    12d4: 14000003     	b	0x12e0 <_mech_compact_numeric_5+0x12e0>
    12d8: d2801a21     	mov	x1, #209
    12dc: f9000041     	str	x1, [x2]
    12e0: f9400041     	ldr	x1, [x2]
    12e4: 910a03ff     	add	sp, sp, #640
    12e8: 6cc127e8     	ldp	d8, d9, [sp], #16
    12ec: 6cc12fea     	ldp	d10, d11, [sp], #16
    12f0: 6cc137ec     	ldp	d12, d13, [sp], #16
    12f4: 6cc13fee     	ldp	d14, d15, [sp], #16
    12f8: a8c17bfd     	ldp	x29, x30, [sp], #16
    12fc: d65f0fff     	retab
