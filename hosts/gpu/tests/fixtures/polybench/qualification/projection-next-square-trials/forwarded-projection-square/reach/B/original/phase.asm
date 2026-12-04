
/private/tmp/mech-polybench-optimization/forwarded-projection-square/qualified/entry/gramschmidt/original/entry.o:	file format mach-o arm64

Disassembly of section __TEXT,__text:

0000000000000000 <_mech_compact_numeric_5>:
       0: d503237f     	pacibsp
       4: a9bf7bfd     	stp	x29, x30, [sp, #-16]!
       8: 910003fd     	mov	x29, sp
       c: 6dbf3fee     	stp	d14, d15, [sp, #-16]!
      10: 6dbf37ec     	stp	d12, d13, [sp, #-16]!
      14: 6dbf2fea     	stp	d10, d11, [sp, #-16]!
      18: 6dbf27e8     	stp	d8, d9, [sp, #-16]!
      1c: d10a83ff     	sub	sp, sp, #672
      20: f9403824     	ldr	x4, [x1, #112]
      24: f9400025     	ldr	x5, [x1]
      28: f940042e     	ldr	x14, [x1, #8]
      2c: f9400820     	ldr	x0, [x1, #16]
      30: f9400c20     	ldr	x0, [x1, #24]
      34: f9401020     	ldr	x0, [x1, #32]
      38: f9401426     	ldr	x6, [x1, #40]
      3c: f9401820     	ldr	x0, [x1, #48]
      40: f9401c20     	ldr	x0, [x1, #56]
      44: f9402020     	ldr	x0, [x1, #64]
      48: f9402427     	ldr	x7, [x1, #72]
      4c: f9402820     	ldr	x0, [x1, #80]
      50: f9402c20     	ldr	x0, [x1, #88]
      54: f9403020     	ldr	x0, [x1, #96]
      58: f9403420     	ldr	x0, [x1, #104]
      5c: f9403c28     	ldr	x8, [x1, #120]
      60: 52800003     	mov	w3, #0
      64: d280000c     	mov	x12, #0
      68: 0f000419     	movi.2s	v25, #0
      6c: f100001f     	cmp	x0, #0
      70: 54000080     	b.eq	0x80 <_mech_compact_numeric_5+0x80>
      74: f100041f     	cmp	x0, #1
      78: 54010e61     	b.ne	0x2244 <_mech_compact_numeric_5+0x2244>
      7c: 14000003     	b	0x88 <_mech_compact_numeric_5+0x88>
      80: eb0400bf     	cmp	x5, x4
      84: 540003a9     	b.ls	0xf8 <_mech_compact_numeric_5+0xf8>
      88: f9404020     	ldr	x0, [x1, #128]
      8c: f100001f     	cmp	x0, #0
      90: 9a9f17e0     	cset	x0, eq
      94: 0a000060     	and	w0, w3, w0
      98: 53001c00     	uxtb	w0, w0
      9c: b40001a0     	cbz	x0, 0xd0 <_mech_compact_numeric_5+0xd0>
      a0: d2802580     	mov	x0, #300
      a4: d2effe01     	mov	x1, #9218868437227405312
      a8: 4e080c23     	dup.2d	v3, x1
      ac: 3dc001c4     	ldr	q4, [x14]
      b0: 4e231c84     	and.16b	v4, v4, v3
      b4: 6ee38c84     	cmeq.2d	v4, v4, v3
      b8: 6ea4a482     	umaxp.4s	v2, v4, v4
      bc: 4e083c44     	mov.d	x4, v2[0]
      c0: b5010b84     	cbnz	x4, 0x2230 <_mech_compact_numeric_5+0x2230>
      c4: d1000400     	sub	x0, x0, #1
      c8: 910041ce     	add	x14, x14, #16
      cc: b5ffff00     	cbnz	x0, 0xac <_mech_compact_numeric_5+0xac>
      d0: 52926080     	mov	w0, #37636
      d4: 72a00020     	movk	w0, #1, lsl #16
      d8: d2801d21     	mov	x1, #233
      dc: 910a83ff     	add	sp, sp, #672
      e0: 6cc127e8     	ldp	d8, d9, [sp], #16
      e4: 6cc12fea     	ldp	d10, d11, [sp], #16
      e8: 6cc137ec     	ldp	d12, d13, [sp], #16
      ec: 6cc13fee     	ldp	d14, d15, [sp], #16
      f0: a8c17bfd     	ldp	x29, x30, [sp], #16
      f4: d65f0fff     	retab
      f8: d10004aa     	sub	x10, x5, #1
      fc: f100795f     	cmp	x10, #30
     100: 54010982     	b.hs	0x2230 <_mech_compact_numeric_5+0x2230>
     104: eb05019f     	cmp	x12, x5
     108: 54000061     	b.ne	0x114 <_mech_compact_numeric_5+0x114>
     10c: 4eb91f20     	mov.16b	v0, v25
     110: 14000054     	b	0x260 <_mech_compact_numeric_5+0x260>
     114: d10004a9     	sub	x9, x5, #1
     118: fc697910     	ldr	d16, [x8, x9, lsl #3]
     11c: 9103c10f     	add	x15, x8, #240
     120: fc6979f1     	ldr	d17, [x15, x9, lsl #3]
     124: 9107810f     	add	x15, x8, #480
     128: fc6979f2     	ldr	d18, [x15, x9, lsl #3]
     12c: 910b410f     	add	x15, x8, #720
     130: fc6979f3     	ldr	d19, [x15, x9, lsl #3]
     134: 910f010f     	add	x15, x8, #960
     138: fc6979f4     	ldr	d20, [x15, x9, lsl #3]
     13c: 9112c10f     	add	x15, x8, #1200
     140: fc6979f5     	ldr	d21, [x15, x9, lsl #3]
     144: 9116810f     	add	x15, x8, #1440
     148: fc6979f6     	ldr	d22, [x15, x9, lsl #3]
     14c: 911a410f     	add	x15, x8, #1680
     150: fc6979f7     	ldr	d23, [x15, x9, lsl #3]
     154: 911e010f     	add	x15, x8, #1920
     158: fc6979f8     	ldr	d24, [x15, x9, lsl #3]
     15c: 9121c10f     	add	x15, x8, #2160
     160: fc6979fa     	ldr	d26, [x15, x9, lsl #3]
     164: 9125810f     	add	x15, x8, #2400
     168: fc6979fb     	ldr	d27, [x15, x9, lsl #3]
     16c: 9129410f     	add	x15, x8, #2640
     170: fc6979fc     	ldr	d28, [x15, x9, lsl #3]
     174: 912d010f     	add	x15, x8, #2880
     178: fc6979fd     	ldr	d29, [x15, x9, lsl #3]
     17c: 9130c10f     	add	x15, x8, #3120
     180: fc6979fe     	ldr	d30, [x15, x9, lsl #3]
     184: 9134810f     	add	x15, x8, #3360
     188: fc6979ff     	ldr	d31, [x15, x9, lsl #3]
     18c: 9138410f     	add	x15, x8, #3600
     190: fc6979e0     	ldr	d0, [x15, x9, lsl #3]
     194: 913c010f     	add	x15, x8, #3840
     198: fc6979e1     	ldr	d1, [x15, x9, lsl #3]
     19c: 913fc10f     	add	x15, x8, #4080
     1a0: fc6979e2     	ldr	d2, [x15, x9, lsl #3]
     1a4: d2821c0f     	mov	x15, #4320
     1a8: 8b0f0100     	add	x0, x8, x15
     1ac: fc697803     	ldr	d3, [x0, x9, lsl #3]
     1b0: d2823a0f     	mov	x15, #4560
     1b4: 8b0f0100     	add	x0, x8, x15
     1b8: fc697804     	ldr	d4, [x0, x9, lsl #3]
     1bc: 1e700a10     	fmul	d16, d16, d16
     1c0: 0f000405     	movi.2s	v5, #0
     1c4: 1e7028b0     	fadd	d16, d5, d16
     1c8: 1e710a31     	fmul	d17, d17, d17
     1cc: 1e712a10     	fadd	d16, d16, d17
     1d0: 1e720a51     	fmul	d17, d18, d18
     1d4: 1e712a10     	fadd	d16, d16, d17
     1d8: 1e730a71     	fmul	d17, d19, d19
     1dc: 1e712a10     	fadd	d16, d16, d17
     1e0: 1e740a91     	fmul	d17, d20, d20
     1e4: 1e712a10     	fadd	d16, d16, d17
     1e8: 1e750ab1     	fmul	d17, d21, d21
     1ec: 1e712a10     	fadd	d16, d16, d17
     1f0: 1e760ad1     	fmul	d17, d22, d22
     1f4: 1e712a10     	fadd	d16, d16, d17
     1f8: 1e770af1     	fmul	d17, d23, d23
     1fc: 1e712a10     	fadd	d16, d16, d17
     200: 1e780b11     	fmul	d17, d24, d24
     204: 1e712a10     	fadd	d16, d16, d17
     208: 1e7a0b51     	fmul	d17, d26, d26
     20c: 1e712a10     	fadd	d16, d16, d17
     210: 1e7b0b71     	fmul	d17, d27, d27
     214: 1e712a10     	fadd	d16, d16, d17
     218: 1e7c0b91     	fmul	d17, d28, d28
     21c: 1e712a10     	fadd	d16, d16, d17
     220: 1e7d0bb1     	fmul	d17, d29, d29
     224: 1e712a10     	fadd	d16, d16, d17
     228: 1e7e0bd1     	fmul	d17, d30, d30
     22c: 1e712a10     	fadd	d16, d16, d17
     230: 1e7f0bf1     	fmul	d17, d31, d31
     234: 1e712a10     	fadd	d16, d16, d17
     238: 1e600811     	fmul	d17, d0, d0
     23c: 1e712a10     	fadd	d16, d16, d17
     240: 1e610831     	fmul	d17, d1, d1
     244: 1e712a10     	fadd	d16, d16, d17
     248: 1e620851     	fmul	d17, d2, d2
     24c: 1e712a10     	fadd	d16, d16, d17
     250: 1e630871     	fmul	d17, d3, d3
     254: 1e712a10     	fadd	d16, d16, d17
     258: 1e640891     	fmul	d17, d4, d4
     25c: 1e712a00     	fadd	d0, d16, d17
     260: 4e083c00     	mov.d	x0, v0[0]
     264: 924c2800     	and	x0, x0, #0x7ff0000000000000
     268: d2effe09     	mov	x9, #9218868437227405312
     26c: eb09001f     	cmp	x0, x9
     270: 5400fe00     	b.eq	0x2230 <_mech_compact_numeric_5+0x2230>
     274: f100795f     	cmp	x10, #30
     278: 5400fdc2     	b.hs	0x2230 <_mech_compact_numeric_5+0x2230>
     27c: d10004a9     	sub	x9, x5, #1
     280: fc69791d     	ldr	d29, [x8, x9, lsl #3]
     284: 9103c100     	add	x0, x8, #240
     288: fc69781e     	ldr	d30, [x0, x9, lsl #3]
     28c: 1e6043bc     	fmov	d28, d29
     290: 6e1807dc     	mov.d	v28[1], v30[0]
     294: 1e61c01a     	fsqrt	d26, d0
     298: 4e080743     	dup.2d	v3, v26[0]
     29c: 6e63ff9d     	fdiv.2d	v29, v28, v3
     2a0: fc2978fd     	str	d29, [x7, x9, lsl #3]
     2a4: 5e1807a0     	mov	d0, v29[1]
     2a8: 9103c0e0     	add	x0, x7, #240
     2ac: fc297800     	str	d0, [x0, x9, lsl #3]
     2b0: 3d80a7e0     	str	q0, [sp, #656]
     2b4: 91078100     	add	x0, x8, #480
     2b8: fc697800     	ldr	d0, [x0, x9, lsl #3]
     2bc: 910b4100     	add	x0, x8, #720
     2c0: fc697801     	ldr	d1, [x0, x9, lsl #3]
     2c4: 1e60401e     	fmov	d30, d0
     2c8: 6e18043e     	mov.d	v30[1], v1[0]
     2cc: 6e63ffdf     	fdiv.2d	v31, v30, v3
     2d0: 910780e0     	add	x0, x7, #480
     2d4: fc29781f     	str	d31, [x0, x9, lsl #3]
     2d8: 5e1807e1     	mov	d1, v31[1]
     2dc: 910b40e0     	add	x0, x7, #720
     2e0: fc297801     	str	d1, [x0, x9, lsl #3]
     2e4: 3d80a3e1     	str	q1, [sp, #640]
     2e8: 910f0100     	add	x0, x8, #960
     2ec: fc697800     	ldr	d0, [x0, x9, lsl #3]
     2f0: 9112c100     	add	x0, x8, #1200
     2f4: fc697801     	ldr	d1, [x0, x9, lsl #3]
     2f8: 1e604000     	fmov	d0, d0
     2fc: 6e180420     	mov.d	v0[1], v1[0]
     300: 6e63fc11     	fdiv.2d	v17, v0, v3
     304: 910f00e0     	add	x0, x7, #960
     308: fc297811     	str	d17, [x0, x9, lsl #3]
     30c: 5e180622     	mov	d2, v17[1]
     310: 9112c0e0     	add	x0, x7, #1200
     314: fc297802     	str	d2, [x0, x9, lsl #3]
     318: 3d809fe2     	str	q2, [sp, #624]
     31c: 91168100     	add	x0, x8, #1440
     320: fc697800     	ldr	d0, [x0, x9, lsl #3]
     324: 911a4100     	add	x0, x8, #1680
     328: fc697801     	ldr	d1, [x0, x9, lsl #3]
     32c: 1e604000     	fmov	d0, d0
     330: 6e180420     	mov.d	v0[1], v1[0]
     334: 6e63fc12     	fdiv.2d	v18, v0, v3
     338: 911680e0     	add	x0, x7, #1440
     33c: fc297812     	str	d18, [x0, x9, lsl #3]
     340: 5e180644     	mov	d4, v18[1]
     344: 911a40e0     	add	x0, x7, #1680
     348: fc297804     	str	d4, [x0, x9, lsl #3]
     34c: 3d809be4     	str	q4, [sp, #608]
     350: 911e0100     	add	x0, x8, #1920
     354: fc697800     	ldr	d0, [x0, x9, lsl #3]
     358: 9121c100     	add	x0, x8, #2160
     35c: fc697801     	ldr	d1, [x0, x9, lsl #3]
     360: 1e604000     	fmov	d0, d0
     364: 6e180420     	mov.d	v0[1], v1[0]
     368: 6e63fc13     	fdiv.2d	v19, v0, v3
     36c: 911e00e0     	add	x0, x7, #1920
     370: fc297813     	str	d19, [x0, x9, lsl #3]
     374: 5e180660     	mov	d0, v19[1]
     378: 3d8097e0     	str	q0, [sp, #592]
     37c: 9121c0e0     	add	x0, x7, #2160
     380: fc297800     	str	d0, [x0, x9, lsl #3]
     384: 91258100     	add	x0, x8, #2400
     388: fc697800     	ldr	d0, [x0, x9, lsl #3]
     38c: 91294100     	add	x0, x8, #2640
     390: fc697801     	ldr	d1, [x0, x9, lsl #3]
     394: 1e604000     	fmov	d0, d0
     398: 6e180420     	mov.d	v0[1], v1[0]
     39c: 6e63fc14     	fdiv.2d	v20, v0, v3
     3a0: 912580e0     	add	x0, x7, #2400
     3a4: fc297814     	str	d20, [x0, x9, lsl #3]
     3a8: 5e180686     	mov	d6, v20[1]
     3ac: 912940e0     	add	x0, x7, #2640
     3b0: fc297806     	str	d6, [x0, x9, lsl #3]
     3b4: 3d8093e6     	str	q6, [sp, #576]
     3b8: 912d0100     	add	x0, x8, #2880
     3bc: fc697800     	ldr	d0, [x0, x9, lsl #3]
     3c0: 9130c100     	add	x0, x8, #3120
     3c4: fc697801     	ldr	d1, [x0, x9, lsl #3]
     3c8: 1e604000     	fmov	d0, d0
     3cc: 6e180420     	mov.d	v0[1], v1[0]
     3d0: 6e63fc15     	fdiv.2d	v21, v0, v3
     3d4: 912d00e0     	add	x0, x7, #2880
     3d8: fc297815     	str	d21, [x0, x9, lsl #3]
     3dc: 5e1806a0     	mov	d0, v21[1]
     3e0: 3d808fe0     	str	q0, [sp, #560]
     3e4: 9130c0e0     	add	x0, x7, #3120
     3e8: fc297800     	str	d0, [x0, x9, lsl #3]
     3ec: 91348100     	add	x0, x8, #3360
     3f0: fc697800     	ldr	d0, [x0, x9, lsl #3]
     3f4: 91384100     	add	x0, x8, #3600
     3f8: fc697801     	ldr	d1, [x0, x9, lsl #3]
     3fc: 1e604000     	fmov	d0, d0
     400: 6e180420     	mov.d	v0[1], v1[0]
     404: 6e63fc16     	fdiv.2d	v22, v0, v3
     408: 913480e0     	add	x0, x7, #3360
     40c: fc297816     	str	d22, [x0, x9, lsl #3]
     410: 5e1806c0     	mov	d0, v22[1]
     414: 3d808be0     	str	q0, [sp, #544]
     418: 913840e0     	add	x0, x7, #3600
     41c: fc297800     	str	d0, [x0, x9, lsl #3]
     420: 913c0100     	add	x0, x8, #3840
     424: fc697800     	ldr	d0, [x0, x9, lsl #3]
     428: 913fc100     	add	x0, x8, #4080
     42c: fc697801     	ldr	d1, [x0, x9, lsl #3]
     430: 1e604000     	fmov	d0, d0
     434: 6e180420     	mov.d	v0[1], v1[0]
     438: 6e63fc17     	fdiv.2d	v23, v0, v3
     43c: 913c00e0     	add	x0, x7, #3840
     440: fc297817     	str	d23, [x0, x9, lsl #3]
     444: 5e1806e0     	mov	d0, v23[1]
     448: 3d8087e0     	str	q0, [sp, #528]
     44c: 913fc0e0     	add	x0, x7, #4080
     450: fc297800     	str	d0, [x0, x9, lsl #3]
     454: d2821c00     	mov	x0, #4320
     458: 8b000100     	add	x0, x8, x0
     45c: fc697800     	ldr	d0, [x0, x9, lsl #3]
     460: d2823a00     	mov	x0, #4560
     464: 8b000100     	add	x0, x8, x0
     468: fc697801     	ldr	d1, [x0, x9, lsl #3]
     46c: 1e604000     	fmov	d0, d0
     470: 6e180420     	mov.d	v0[1], v1[0]
     474: 6e63fc18     	fdiv.2d	v24, v0, v3
     478: d2821c00     	mov	x0, #4320
     47c: 8b0000e0     	add	x0, x7, x0
     480: fc297818     	str	d24, [x0, x9, lsl #3]
     484: 5e180700     	mov	d0, v24[1]
     488: 3d8083e0     	str	q0, [sp, #512]
     48c: d2823a00     	mov	x0, #4560
     490: 8b0000e0     	add	x0, x7, x0
     494: fc297800     	str	d0, [x0, x9, lsl #3]
     498: 4f00e401     	movi.16b	v1, #0
     49c: d2effe00     	mov	x0, #9218868437227405312
     4a0: 4e080c00     	dup.2d	v0, x0
     4a4: 4e201fa2     	and.16b	v2, v29, v0
     4a8: 6ee08c42     	cmeq.2d	v2, v2, v0
     4ac: 4ea21c21     	orr.16b	v1, v1, v2
     4b0: 4e201fe2     	and.16b	v2, v31, v0
     4b4: 6ee08c42     	cmeq.2d	v2, v2, v0
     4b8: 4ea21c21     	orr.16b	v1, v1, v2
     4bc: 4e201e22     	and.16b	v2, v17, v0
     4c0: 6ee08c42     	cmeq.2d	v2, v2, v0
     4c4: 4ea21c21     	orr.16b	v1, v1, v2
     4c8: 4e201e42     	and.16b	v2, v18, v0
     4cc: 6ee08c42     	cmeq.2d	v2, v2, v0
     4d0: 4ea21c21     	orr.16b	v1, v1, v2
     4d4: 4e201e62     	and.16b	v2, v19, v0
     4d8: 6ee08c42     	cmeq.2d	v2, v2, v0
     4dc: 4ea21c21     	orr.16b	v1, v1, v2
     4e0: 4e201e82     	and.16b	v2, v20, v0
     4e4: 6ee08c42     	cmeq.2d	v2, v2, v0
     4e8: 4ea21c21     	orr.16b	v1, v1, v2
     4ec: 4e201ea2     	and.16b	v2, v21, v0
     4f0: 6ee08c42     	cmeq.2d	v2, v2, v0
     4f4: 4ea21c21     	orr.16b	v1, v1, v2
     4f8: 4e201ec2     	and.16b	v2, v22, v0
     4fc: 6ee08c42     	cmeq.2d	v2, v2, v0
     500: 4ea21c21     	orr.16b	v1, v1, v2
     504: 4e201ee2     	and.16b	v2, v23, v0
     508: 6ee08c42     	cmeq.2d	v2, v2, v0
     50c: 4ea21c21     	orr.16b	v1, v1, v2
     510: 4e201f02     	and.16b	v2, v24, v0
     514: 6ee08c40     	cmeq.2d	v0, v2, v0
     518: 4ea01c20     	orr.16b	v0, v1, v0
     51c: 6ea0a400     	umaxp.4s	v0, v0, v0
     520: 4e083c00     	mov.d	x0, v0[0]
     524: b500e860     	cbnz	x0, 0x2230 <_mech_compact_numeric_5+0x2230>
     528: 4e083f40     	mov.d	x0, v26[0]
     52c: 924c2800     	and	x0, x0, #0x7ff0000000000000
     530: d2effe0a     	mov	x10, #9218868437227405312
     534: eb0a001f     	cmp	x0, x10
     538: 5400e7c0     	b.eq	0x2230 <_mech_compact_numeric_5+0x2230>
     53c: d2801e00     	mov	x0, #240
     540: d10004aa     	sub	x10, x5, #1
     544: 9b00194a     	madd	x10, x10, x0, x6
     548: fc29795a     	str	d26, [x10, x9, lsl #3]
     54c: f10078bf     	cmp	x5, #30
     550: 9a9f27e9     	cset	x9, lo
     554: d280000c     	mov	x12, #0
     558: f10078bf     	cmp	x5, #30
     55c: 54009782     	b.hs	0x184c <_mech_compact_numeric_5+0x184c>
     560: f1006cbf     	cmp	x5, #27
     564: 54004163     	b.lo	0xd90 <_mech_compact_numeric_5+0xd90>
     568: f10074bf     	cmp	x5, #29
     56c: 540021e3     	b.lo	0x9a8 <_mech_compact_numeric_5+0x9a8>
     570: fc657919     	ldr	d25, [x8, x5, lsl #3]
     574: 9103c100     	add	x0, x8, #240
     578: fc657801     	ldr	d1, [x0, x5, lsl #3]
     57c: 91078100     	add	x0, x8, #480
     580: fc657802     	ldr	d2, [x0, x5, lsl #3]
     584: 910b4100     	add	x0, x8, #720
     588: fc657803     	ldr	d3, [x0, x5, lsl #3]
     58c: 910f0100     	add	x0, x8, #960
     590: fc657804     	ldr	d4, [x0, x5, lsl #3]
     594: 9112c100     	add	x0, x8, #1200
     598: fc657805     	ldr	d5, [x0, x5, lsl #3]
     59c: 91168100     	add	x0, x8, #1440
     5a0: fc657807     	ldr	d7, [x0, x5, lsl #3]
     5a4: 911a4100     	add	x0, x8, #1680
     5a8: fc657810     	ldr	d16, [x0, x5, lsl #3]
     5ac: 911e0100     	add	x0, x8, #1920
     5b0: fc65781a     	ldr	d26, [x0, x5, lsl #3]
     5b4: 9121c100     	add	x0, x8, #2160
     5b8: fc65781b     	ldr	d27, [x0, x5, lsl #3]
     5bc: 91258100     	add	x0, x8, #2400
     5c0: fc65781c     	ldr	d28, [x0, x5, lsl #3]
     5c4: 91294100     	add	x0, x8, #2640
     5c8: fc65781e     	ldr	d30, [x0, x5, lsl #3]
     5cc: 912d0100     	add	x0, x8, #2880
     5d0: fc657800     	ldr	d0, [x0, x5, lsl #3]
     5d4: 9130c100     	add	x0, x8, #3120
     5d8: fc657808     	ldr	d8, [x0, x5, lsl #3]
     5dc: 91348100     	add	x0, x8, #3360
     5e0: fc657809     	ldr	d9, [x0, x5, lsl #3]
     5e4: 91384100     	add	x0, x8, #3600
     5e8: fc65780a     	ldr	d10, [x0, x5, lsl #3]
     5ec: 913c0100     	add	x0, x8, #3840
     5f0: fc65780b     	ldr	d11, [x0, x5, lsl #3]
     5f4: 913fc100     	add	x0, x8, #4080
     5f8: fc65780c     	ldr	d12, [x0, x5, lsl #3]
     5fc: d2821c00     	mov	x0, #4320
     600: 8b000100     	add	x0, x8, x0
     604: fc65780d     	ldr	d13, [x0, x5, lsl #3]
     608: d2823a00     	mov	x0, #4560
     60c: 8b000100     	add	x0, x8, x0
     610: fc65780e     	ldr	d14, [x0, x5, lsl #3]
     614: 1e790ba6     	fmul	d6, d29, d25
     618: 0f000419     	movi.2s	v25, #0
     61c: 1e662b26     	fadd	d6, d25, d6
     620: 3dc0a7ef     	ldr	q15, [sp, #656]
     624: 3d807ff9     	str	q25, [sp, #496]
     628: 1e6109e1     	fmul	d1, d15, d1
     62c: 1e6128c1     	fadd	d1, d6, d1
     630: 1e620be2     	fmul	d2, d31, d2
     634: 1e622821     	fadd	d1, d1, d2
     638: 3dc0a3e2     	ldr	q2, [sp, #640]
     63c: 1e630843     	fmul	d3, d2, d3
     640: 1e632821     	fadd	d1, d1, d3
     644: 1e640a22     	fmul	d2, d17, d4
     648: 1e622821     	fadd	d1, d1, d2
     64c: 3dc09fe2     	ldr	q2, [sp, #624]
     650: 1e650843     	fmul	d3, d2, d5
     654: 1e632821     	fadd	d1, d1, d3
     658: 1e670a42     	fmul	d2, d18, d7
     65c: 1e622821     	fadd	d1, d1, d2
     660: 3dc09be4     	ldr	q4, [sp, #608]
     664: 1e700882     	fmul	d2, d4, d16
     668: 1e622821     	fadd	d1, d1, d2
     66c: 1e7a0a62     	fmul	d2, d19, d26
     670: 1e622821     	fadd	d1, d1, d2
     674: 3dc097f9     	ldr	q25, [sp, #592]
     678: 1e7b0b22     	fmul	d2, d25, d27
     67c: 1e622821     	fadd	d1, d1, d2
     680: 1e7c0a82     	fmul	d2, d20, d28
     684: 1e622821     	fadd	d1, d1, d2
     688: 3dc093e6     	ldr	q6, [sp, #576]
     68c: 1e7e08c2     	fmul	d2, d6, d30
     690: 1e622821     	fadd	d1, d1, d2
     694: 1e600aa0     	fmul	d0, d21, d0
     698: 1e602820     	fadd	d0, d1, d0
     69c: 3dc08fe1     	ldr	q1, [sp, #560]
     6a0: 1e680821     	fmul	d1, d1, d8
     6a4: 1e612800     	fadd	d0, d0, d1
     6a8: 1e690ac1     	fmul	d1, d22, d9
     6ac: 1e612800     	fadd	d0, d0, d1
     6b0: 3dc08bfe     	ldr	q30, [sp, #544]
     6b4: 1e6a0bc1     	fmul	d1, d30, d10
     6b8: 1e612800     	fadd	d0, d0, d1
     6bc: 1e6b0ae1     	fmul	d1, d23, d11
     6c0: 1e612800     	fadd	d0, d0, d1
     6c4: 3dc087e1     	ldr	q1, [sp, #528]
     6c8: 1e6c0821     	fmul	d1, d1, d12
     6cc: 1e612800     	fadd	d0, d0, d1
     6d0: 1e6d0b01     	fmul	d1, d24, d13
     6d4: 1e612800     	fadd	d0, d0, d1
     6d8: 3dc083e1     	ldr	q1, [sp, #512]
     6dc: 1e6e0821     	fmul	d1, d1, d14
     6e0: 1e612805     	fadd	d5, d0, d1
     6e4: fc257945     	str	d5, [x10, x5, lsl #3]
     6e8: fc657901     	ldr	d1, [x8, x5, lsl #3]
     6ec: 1e650ba2     	fmul	d2, d29, d5
     6f0: 1e623823     	fsub	d3, d1, d2
     6f4: fc2579c3     	str	d3, [x14, x5, lsl #3]
     6f8: 9103c10b     	add	x11, x8, #240
     6fc: fc657964     	ldr	d4, [x11, x5, lsl #3]
     700: 3dc0a7e0     	ldr	q0, [sp, #656]
     704: 1e650802     	fmul	d2, d0, d5
     708: 1e623887     	fsub	d7, d4, d2
     70c: 9103c1cb     	add	x11, x14, #240
     710: fc257967     	str	d7, [x11, x5, lsl #3]
     714: 9107810b     	add	x11, x8, #480
     718: fc657964     	ldr	d4, [x11, x5, lsl #3]
     71c: 1e650be6     	fmul	d6, d31, d5
     720: 1e663890     	fsub	d16, d4, d6
     724: 910781cb     	add	x11, x14, #480
     728: fc257970     	str	d16, [x11, x5, lsl #3]
     72c: 910b410b     	add	x11, x8, #720
     730: fc657966     	ldr	d6, [x11, x5, lsl #3]
     734: 3dc0a3e1     	ldr	q1, [sp, #640]
     738: 1e650824     	fmul	d4, d1, d5
     73c: 1e6438da     	fsub	d26, d6, d4
     740: 910b41cb     	add	x11, x14, #720
     744: fc25797a     	str	d26, [x11, x5, lsl #3]
     748: 910f010b     	add	x11, x8, #960
     74c: fc657966     	ldr	d6, [x11, x5, lsl #3]
     750: 1e650a3b     	fmul	d27, d17, d5
     754: 1e7b38db     	fsub	d27, d6, d27
     758: 910f01cb     	add	x11, x14, #960
     75c: fc25797b     	str	d27, [x11, x5, lsl #3]
     760: 9112c10b     	add	x11, x8, #1200
     764: fc65797c     	ldr	d28, [x11, x5, lsl #3]
     768: 3dc09fe2     	ldr	q2, [sp, #624]
     76c: 1e650846     	fmul	d6, d2, d5
     770: 1e663b9c     	fsub	d28, d28, d6
     774: 9112c1cb     	add	x11, x14, #1200
     778: fc25797c     	str	d28, [x11, x5, lsl #3]
     77c: 9116810b     	add	x11, x8, #1440
     780: fc65797e     	ldr	d30, [x11, x5, lsl #3]
     784: 1e650a40     	fmul	d0, d18, d5
     788: 1e603bde     	fsub	d30, d30, d0
     78c: 911681cb     	add	x11, x14, #1440
     790: fc25797e     	str	d30, [x11, x5, lsl #3]
     794: 911a410b     	add	x11, x8, #1680
     798: fc657960     	ldr	d0, [x11, x5, lsl #3]
     79c: 3dc09be4     	ldr	q4, [sp, #608]
     7a0: 1e650881     	fmul	d1, d4, d5
     7a4: 1e613800     	fsub	d0, d0, d1
     7a8: 911a41cb     	add	x11, x14, #1680
     7ac: fc257960     	str	d0, [x11, x5, lsl #3]
     7b0: 911e010b     	add	x11, x8, #1920
     7b4: fc657961     	ldr	d1, [x11, x5, lsl #3]
     7b8: 1e650a62     	fmul	d2, d19, d5
     7bc: 1e623829     	fsub	d9, d1, d2
     7c0: 911e01cb     	add	x11, x14, #1920
     7c4: fc257969     	str	d9, [x11, x5, lsl #3]
     7c8: 9121c10b     	add	x11, x8, #2160
     7cc: fc657961     	ldr	d1, [x11, x5, lsl #3]
     7d0: 3dc097e2     	ldr	q2, [sp, #592]
     7d4: 1e650842     	fmul	d2, d2, d5
     7d8: 1e623821     	fsub	d1, d1, d2
     7dc: 9121c1cb     	add	x11, x14, #2160
     7e0: fc257961     	str	d1, [x11, x5, lsl #3]
     7e4: 9125810b     	add	x11, x8, #2400
     7e8: fc657962     	ldr	d2, [x11, x5, lsl #3]
     7ec: 1e650a84     	fmul	d4, d20, d5
     7f0: 1e64384b     	fsub	d11, d2, d4
     7f4: 912581cb     	add	x11, x14, #2400
     7f8: fc25796b     	str	d11, [x11, x5, lsl #3]
     7fc: 9129410b     	add	x11, x8, #2640
     800: fc657962     	ldr	d2, [x11, x5, lsl #3]
     804: 3dc093e6     	ldr	q6, [sp, #576]
     808: 1e6508c4     	fmul	d4, d6, d5
     80c: 1e64384c     	fsub	d12, d2, d4
     810: 912941cc     	add	x12, x14, #2640
     814: fc25798c     	str	d12, [x12, x5, lsl #3]
     818: 912d010c     	add	x12, x8, #2880
     81c: fc657982     	ldr	d2, [x12, x5, lsl #3]
     820: 1e650aa4     	fmul	d4, d21, d5
     824: 1e643842     	fsub	d2, d2, d4
     828: 912d01cd     	add	x13, x14, #2880
     82c: fc2579a2     	str	d2, [x13, x5, lsl #3]
     830: 9130c10d     	add	x13, x8, #3120
     834: fc6579a4     	ldr	d4, [x13, x5, lsl #3]
     838: 3dc08fe6     	ldr	q6, [sp, #560]
     83c: 1e6508c6     	fmul	d6, d6, d5
     840: 1e66388e     	fsub	d14, d4, d6
     844: 9130c1cf     	add	x15, x14, #3120
     848: fc2579ee     	str	d14, [x15, x5, lsl #3]
     84c: 9134810f     	add	x15, x8, #3360
     850: fc6579e4     	ldr	d4, [x15, x5, lsl #3]
     854: 1e650ac6     	fmul	d6, d22, d5
     858: 1e663884     	fsub	d4, d4, d6
     85c: 913481cf     	add	x15, x14, #3360
     860: fc2579e4     	str	d4, [x15, x5, lsl #3]
     864: 9138410f     	add	x15, x8, #3600
     868: fc6579e6     	ldr	d6, [x15, x5, lsl #3]
     86c: 3dc08be8     	ldr	q8, [sp, #544]
     870: 1e650908     	fmul	d8, d8, d5
     874: 1e6838c8     	fsub	d8, d6, d8
     878: 913841c0     	add	x0, x14, #3600
     87c: fc257808     	str	d8, [x0, x5, lsl #3]
     880: 913c0100     	add	x0, x8, #3840
     884: fc657806     	ldr	d6, [x0, x5, lsl #3]
     888: 1e650aea     	fmul	d10, d23, d5
     88c: 1e6a38ca     	fsub	d10, d6, d10
     890: 913c01c0     	add	x0, x14, #3840
     894: fc25780a     	str	d10, [x0, x5, lsl #3]
     898: 913fc100     	add	x0, x8, #4080
     89c: fc657806     	ldr	d6, [x0, x5, lsl #3]
     8a0: 3dc087f9     	ldr	q25, [sp, #528]
     8a4: 1e650b2d     	fmul	d13, d25, d5
     8a8: 1e6d38cd     	fsub	d13, d6, d13
     8ac: 913fc1c0     	add	x0, x14, #4080
     8b0: fc25780d     	str	d13, [x0, x5, lsl #3]
     8b4: d2821c00     	mov	x0, #4320
     8b8: 8b000100     	add	x0, x8, x0
     8bc: fc657806     	ldr	d6, [x0, x5, lsl #3]
     8c0: 1e650b0f     	fmul	d15, d24, d5
     8c4: 1e6f38cf     	fsub	d15, d6, d15
     8c8: d2821c00     	mov	x0, #4320
     8cc: 8b0001c0     	add	x0, x14, x0
     8d0: fc25780f     	str	d15, [x0, x5, lsl #3]
     8d4: d2823a00     	mov	x0, #4560
     8d8: 8b000100     	add	x0, x8, x0
     8dc: fc657806     	ldr	d6, [x0, x5, lsl #3]
     8e0: 3dc083f9     	ldr	q25, [sp, #512]
     8e4: 1e650b25     	fmul	d5, d25, d5
     8e8: 1e6538c5     	fsub	d5, d6, d5
     8ec: d2823a00     	mov	x0, #4560
     8f0: 8b0001c0     	add	x0, x14, x0
     8f4: fc257805     	str	d5, [x0, x5, lsl #3]
     8f8: 910004ab     	add	x11, x5, #1
     8fc: 1e630863     	fmul	d3, d3, d3
     900: 3dc07fe6     	ldr	q6, [sp, #496]
     904: 1e6328d9     	fadd	d25, d6, d3
     908: 1e6708e3     	fmul	d3, d7, d7
     90c: 1e632b39     	fadd	d25, d25, d3
     910: 1e700a03     	fmul	d3, d16, d16
     914: 1e632b39     	fadd	d25, d25, d3
     918: 1e7a0b5a     	fmul	d26, d26, d26
     91c: 1e7a2b39     	fadd	d25, d25, d26
     920: 1e7b0b7a     	fmul	d26, d27, d27
     924: 1e7a2b39     	fadd	d25, d25, d26
     928: 1e7c0b9a     	fmul	d26, d28, d28
     92c: 1e7a2b39     	fadd	d25, d25, d26
     930: 1e7e0bda     	fmul	d26, d30, d30
     934: 1e7a2b39     	fadd	d25, d25, d26
     938: 1e60081a     	fmul	d26, d0, d0
     93c: 1e7a2b39     	fadd	d25, d25, d26
     940: 1e69093a     	fmul	d26, d9, d9
     944: 1e7a2b39     	fadd	d25, d25, d26
     948: 1e61083a     	fmul	d26, d1, d1
     94c: 1e7a2b39     	fadd	d25, d25, d26
     950: 1e6b097a     	fmul	d26, d11, d11
     954: 1e7a2b39     	fadd	d25, d25, d26
     958: 1e6c099a     	fmul	d26, d12, d12
     95c: 1e7a2b39     	fadd	d25, d25, d26
     960: 1e62085a     	fmul	d26, d2, d2
     964: 1e7a2b39     	fadd	d25, d25, d26
     968: 1e6e09da     	fmul	d26, d14, d14
     96c: 1e7a2b39     	fadd	d25, d25, d26
     970: 1e64089a     	fmul	d26, d4, d4
     974: 1e7a2b39     	fadd	d25, d25, d26
     978: 1e68091a     	fmul	d26, d8, d8
     97c: 1e7a2b39     	fadd	d25, d25, d26
     980: 1e6a095a     	fmul	d26, d10, d10
     984: 1e7a2b39     	fadd	d25, d25, d26
     988: 1e6d09ba     	fmul	d26, d13, d13
     98c: 1e7a2b39     	fadd	d25, d25, d26
     990: 1e6f09fa     	fmul	d26, d15, d15
     994: 1e7a2b39     	fadd	d25, d25, d26
     998: 1e6508ba     	fmul	d26, d5, d5
     99c: 1e7a2b39     	fadd	d25, d25, d26
     9a0: aa0b03ec     	mov	x12, x11
     9a4: 140002c6     	b	0x14bc <_mech_compact_numeric_5+0x14bc>
     9a8: d37df0ab     	lsl	x11, x5, #3
     9ac: 3ceb6919     	ldr	q25, [x8, x11]
     9b0: 9103c100     	add	x0, x8, #240
     9b4: 3ceb681a     	ldr	q26, [x0, x11]
     9b8: 91078100     	add	x0, x8, #480
     9bc: 3ceb681b     	ldr	q27, [x0, x11]
     9c0: 910b4100     	add	x0, x8, #720
     9c4: 3ceb681c     	ldr	q28, [x0, x11]
     9c8: 910f0100     	add	x0, x8, #960
     9cc: 3ceb681e     	ldr	q30, [x0, x11]
     9d0: 9112c100     	add	x0, x8, #1200
     9d4: 3ceb6800     	ldr	q0, [x0, x11]
     9d8: 91168100     	add	x0, x8, #1440
     9dc: 3ceb6801     	ldr	q1, [x0, x11]
     9e0: 911a4100     	add	x0, x8, #1680
     9e4: 3ceb6802     	ldr	q2, [x0, x11]
     9e8: 911e0100     	add	x0, x8, #1920
     9ec: 3ceb6803     	ldr	q3, [x0, x11]
     9f0: 9121c100     	add	x0, x8, #2160
     9f4: 3ceb6804     	ldr	q4, [x0, x11]
     9f8: 91258100     	add	x0, x8, #2400
     9fc: 3ceb6805     	ldr	q5, [x0, x11]
     a00: 91294100     	add	x0, x8, #2640
     a04: 3ceb6807     	ldr	q7, [x0, x11]
     a08: 912d0100     	add	x0, x8, #2880
     a0c: 3ceb6810     	ldr	q16, [x0, x11]
     a10: 9130c100     	add	x0, x8, #3120
     a14: 3ceb6808     	ldr	q8, [x0, x11]
     a18: 91348100     	add	x0, x8, #3360
     a1c: 3ceb6809     	ldr	q9, [x0, x11]
     a20: 91384100     	add	x0, x8, #3600
     a24: 3ceb680a     	ldr	q10, [x0, x11]
     a28: 913c0100     	add	x0, x8, #3840
     a2c: 3ceb680b     	ldr	q11, [x0, x11]
     a30: 913fc100     	add	x0, x8, #4080
     a34: 3ceb680c     	ldr	q12, [x0, x11]
     a38: d2821c00     	mov	x0, #4320
     a3c: 8b000100     	add	x0, x8, x0
     a40: 3ceb680d     	ldr	q13, [x0, x11]
     a44: d2823a00     	mov	x0, #4560
     a48: 8b000100     	add	x0, x8, x0
     a4c: 3ceb680e     	ldr	q14, [x0, x11]
     a50: 4f00e406     	movi.16b	v6, #0
     a54: 4fdd9339     	fmul.2d	v25, v25, v29[0]
     a58: 4e79d4d9     	fadd.2d	v25, v6, v25
     a5c: 4fdd9b5a     	fmul.2d	v26, v26, v29[1]
     a60: 4e7ad739     	fadd.2d	v25, v25, v26
     a64: 4fdf937a     	fmul.2d	v26, v27, v31[0]
     a68: 4e7ad739     	fadd.2d	v25, v25, v26
     a6c: 4fdf9b9a     	fmul.2d	v26, v28, v31[1]
     a70: 4e7ad739     	fadd.2d	v25, v25, v26
     a74: 4fd193da     	fmul.2d	v26, v30, v17[0]
     a78: 4e7ad739     	fadd.2d	v25, v25, v26
     a7c: 4fd1981a     	fmul.2d	v26, v0, v17[1]
     a80: 4e7ad739     	fadd.2d	v25, v25, v26
     a84: 4fd2903a     	fmul.2d	v26, v1, v18[0]
     a88: 4e7ad739     	fadd.2d	v25, v25, v26
     a8c: 4fd2985a     	fmul.2d	v26, v2, v18[1]
     a90: 4e7ad739     	fadd.2d	v25, v25, v26
     a94: 4fd3907a     	fmul.2d	v26, v3, v19[0]
     a98: 4e7ad739     	fadd.2d	v25, v25, v26
     a9c: 4fd3989a     	fmul.2d	v26, v4, v19[1]
     aa0: 4e7ad739     	fadd.2d	v25, v25, v26
     aa4: 4fd490ba     	fmul.2d	v26, v5, v20[0]
     aa8: 4e7ad739     	fadd.2d	v25, v25, v26
     aac: 4fd498fa     	fmul.2d	v26, v7, v20[1]
     ab0: 4e7ad739     	fadd.2d	v25, v25, v26
     ab4: 4fd5921a     	fmul.2d	v26, v16, v21[0]
     ab8: 4e7ad739     	fadd.2d	v25, v25, v26
     abc: 4fd5991a     	fmul.2d	v26, v8, v21[1]
     ac0: 4e7ad739     	fadd.2d	v25, v25, v26
     ac4: 4fd6913a     	fmul.2d	v26, v9, v22[0]
     ac8: 4e7ad739     	fadd.2d	v25, v25, v26
     acc: 4fd6995a     	fmul.2d	v26, v10, v22[1]
     ad0: 4e7ad739     	fadd.2d	v25, v25, v26
     ad4: 4fd7917a     	fmul.2d	v26, v11, v23[0]
     ad8: 4e7ad739     	fadd.2d	v25, v25, v26
     adc: 4fd7999a     	fmul.2d	v26, v12, v23[1]
     ae0: 4e7ad739     	fadd.2d	v25, v25, v26
     ae4: 4fd891ba     	fmul.2d	v26, v13, v24[0]
     ae8: 4e7ad739     	fadd.2d	v25, v25, v26
     aec: 4fd899da     	fmul.2d	v26, v14, v24[1]
     af0: 4e7ad73b     	fadd.2d	v27, v25, v26
     af4: 3cab695b     	str	q27, [x10, x11]
     af8: 3ceb6919     	ldr	q25, [x8, x11]
     afc: 4fdd937a     	fmul.2d	v26, v27, v29[0]
     b00: 4efad739     	fsub.2d	v25, v25, v26
     b04: 3cab69d9     	str	q25, [x14, x11]
     b08: 9103c100     	add	x0, x8, #240
     b0c: 3ceb681a     	ldr	q26, [x0, x11]
     b10: 4fdd9b7c     	fmul.2d	v28, v27, v29[1]
     b14: 4efcd75a     	fsub.2d	v26, v26, v28
     b18: 9103c1c0     	add	x0, x14, #240
     b1c: 3cab681a     	str	q26, [x0, x11]
     b20: 91078100     	add	x0, x8, #480
     b24: 3ceb681c     	ldr	q28, [x0, x11]
     b28: 4fdf937e     	fmul.2d	v30, v27, v31[0]
     b2c: 4efed79c     	fsub.2d	v28, v28, v30
     b30: 910781c0     	add	x0, x14, #480
     b34: 3cab681c     	str	q28, [x0, x11]
     b38: 910b4100     	add	x0, x8, #720
     b3c: 3ceb681e     	ldr	q30, [x0, x11]
     b40: 4fdf9b60     	fmul.2d	v0, v27, v31[1]
     b44: 4ee0d7c3     	fsub.2d	v3, v30, v0
     b48: 910b41c0     	add	x0, x14, #720
     b4c: 3cab6803     	str	q3, [x0, x11]
     b50: 910f0100     	add	x0, x8, #960
     b54: 3ceb681e     	ldr	q30, [x0, x11]
     b58: 4fd19360     	fmul.2d	v0, v27, v17[0]
     b5c: 4ee0d7c5     	fsub.2d	v5, v30, v0
     b60: 910f01c0     	add	x0, x14, #960
     b64: 3cab6805     	str	q5, [x0, x11]
     b68: 9112c100     	add	x0, x8, #1200
     b6c: 3ceb681e     	ldr	q30, [x0, x11]
     b70: 4fd19b60     	fmul.2d	v0, v27, v17[1]
     b74: 4ee0d7de     	fsub.2d	v30, v30, v0
     b78: 9112c1c0     	add	x0, x14, #1200
     b7c: 3cab681e     	str	q30, [x0, x11]
     b80: 91168100     	add	x0, x8, #1440
     b84: 3ceb6800     	ldr	q0, [x0, x11]
     b88: 4fd29361     	fmul.2d	v1, v27, v18[0]
     b8c: 4ee1d407     	fsub.2d	v7, v0, v1
     b90: 911681c0     	add	x0, x14, #1440
     b94: 3cab6807     	str	q7, [x0, x11]
     b98: 911a4100     	add	x0, x8, #1680
     b9c: 3ceb6800     	ldr	q0, [x0, x11]
     ba0: 4fd29b61     	fmul.2d	v1, v27, v18[1]
     ba4: 4ee1d400     	fsub.2d	v0, v0, v1
     ba8: 911a41c0     	add	x0, x14, #1680
     bac: 3cab6800     	str	q0, [x0, x11]
     bb0: 911e0100     	add	x0, x8, #1920
     bb4: 3ceb6801     	ldr	q1, [x0, x11]
     bb8: 4fd39362     	fmul.2d	v2, v27, v19[0]
     bbc: 4ee2d430     	fsub.2d	v16, v1, v2
     bc0: 911e01c0     	add	x0, x14, #1920
     bc4: 3cab6810     	str	q16, [x0, x11]
     bc8: 9121c100     	add	x0, x8, #2160
     bcc: 3ceb6801     	ldr	q1, [x0, x11]
     bd0: 4fd39b62     	fmul.2d	v2, v27, v19[1]
     bd4: 4ee2d428     	fsub.2d	v8, v1, v2
     bd8: 9121c1c0     	add	x0, x14, #2160
     bdc: 3cab6808     	str	q8, [x0, x11]
     be0: 91258100     	add	x0, x8, #2400
     be4: 3ceb6801     	ldr	q1, [x0, x11]
     be8: 4fd49362     	fmul.2d	v2, v27, v20[0]
     bec: 4ee2d421     	fsub.2d	v1, v1, v2
     bf0: 912581c0     	add	x0, x14, #2400
     bf4: 3cab6801     	str	q1, [x0, x11]
     bf8: 91294100     	add	x0, x8, #2640
     bfc: 3ceb6802     	ldr	q2, [x0, x11]
     c00: 4fd49b64     	fmul.2d	v4, v27, v20[1]
     c04: 4ee4d449     	fsub.2d	v9, v2, v4
     c08: 912941c0     	add	x0, x14, #2640
     c0c: 3cab6809     	str	q9, [x0, x11]
     c10: 912d0100     	add	x0, x8, #2880
     c14: 3ceb6802     	ldr	q2, [x0, x11]
     c18: 4fd59364     	fmul.2d	v4, v27, v21[0]
     c1c: 4ee4d442     	fsub.2d	v2, v2, v4
     c20: 912d01c0     	add	x0, x14, #2880
     c24: 3cab6802     	str	q2, [x0, x11]
     c28: 9130c100     	add	x0, x8, #3120
     c2c: 3ceb6804     	ldr	q4, [x0, x11]
     c30: 4fd59b66     	fmul.2d	v6, v27, v21[1]
     c34: 4ee6d48a     	fsub.2d	v10, v4, v6
     c38: 9130c1c0     	add	x0, x14, #3120
     c3c: 3cab680a     	str	q10, [x0, x11]
     c40: 91348100     	add	x0, x8, #3360
     c44: 3ceb6804     	ldr	q4, [x0, x11]
     c48: 4fd69366     	fmul.2d	v6, v27, v22[0]
     c4c: 4ee6d48b     	fsub.2d	v11, v4, v6
     c50: 913481c0     	add	x0, x14, #3360
     c54: 3cab680b     	str	q11, [x0, x11]
     c58: 91384100     	add	x0, x8, #3600
     c5c: 3ceb6804     	ldr	q4, [x0, x11]
     c60: 4fd69b66     	fmul.2d	v6, v27, v22[1]
     c64: 4ee6d484     	fsub.2d	v4, v4, v6
     c68: 913841c0     	add	x0, x14, #3600
     c6c: 3cab6804     	str	q4, [x0, x11]
     c70: 913c0100     	add	x0, x8, #3840
     c74: 3ceb6806     	ldr	q6, [x0, x11]
     c78: 4fd7936c     	fmul.2d	v12, v27, v23[0]
     c7c: 4eecd4cc     	fsub.2d	v12, v6, v12
     c80: 913c01c0     	add	x0, x14, #3840
     c84: 3cab680c     	str	q12, [x0, x11]
     c88: 913fc100     	add	x0, x8, #4080
     c8c: 3ceb6806     	ldr	q6, [x0, x11]
     c90: 4fd79b6d     	fmul.2d	v13, v27, v23[1]
     c94: 4eedd4cd     	fsub.2d	v13, v6, v13
     c98: 913fc1c0     	add	x0, x14, #4080
     c9c: 3cab680d     	str	q13, [x0, x11]
     ca0: d2821c00     	mov	x0, #4320
     ca4: 8b000100     	add	x0, x8, x0
     ca8: 3ceb6806     	ldr	q6, [x0, x11]
     cac: 4fd8936e     	fmul.2d	v14, v27, v24[0]
     cb0: 4eeed4ce     	fsub.2d	v14, v6, v14
     cb4: d2821c00     	mov	x0, #4320
     cb8: 8b0001c0     	add	x0, x14, x0
     cbc: 3cab680e     	str	q14, [x0, x11]
     cc0: d2823a00     	mov	x0, #4560
     cc4: 8b000100     	add	x0, x8, x0
     cc8: 3ceb6806     	ldr	q6, [x0, x11]
     ccc: 4fd89b7b     	fmul.2d	v27, v27, v24[1]
     cd0: 4efbd4db     	fsub.2d	v27, v6, v27
     cd4: d2823a00     	mov	x0, #4560
     cd8: 8b0001c0     	add	x0, x14, x0
     cdc: 3cab681b     	str	q27, [x0, x11]
     ce0: 910008ab     	add	x11, x5, #2
     ce4: 910004ac     	add	x12, x5, #1
     ce8: 1e790b26     	fmul	d6, d25, d25
     cec: 0f000419     	movi.2s	v25, #0
     cf0: 1e662b26     	fadd	d6, d25, d6
     cf4: 1e7a0b59     	fmul	d25, d26, d26
     cf8: 1e7928c6     	fadd	d6, d6, d25
     cfc: 1e7c0b99     	fmul	d25, d28, d28
     d00: 1e7928c6     	fadd	d6, d6, d25
     d04: 1e630863     	fmul	d3, d3, d3
     d08: 1e6328c3     	fadd	d3, d6, d3
     d0c: 1e6508a5     	fmul	d5, d5, d5
     d10: 1e652863     	fadd	d3, d3, d5
     d14: 1e7e0bc5     	fmul	d5, d30, d30
     d18: 1e652863     	fadd	d3, d3, d5
     d1c: 1e6708e5     	fmul	d5, d7, d7
     d20: 1e652863     	fadd	d3, d3, d5
     d24: 1e600800     	fmul	d0, d0, d0
     d28: 1e602860     	fadd	d0, d3, d0
     d2c: 1e700a03     	fmul	d3, d16, d16
     d30: 1e632800     	fadd	d0, d0, d3
     d34: 1e680903     	fmul	d3, d8, d8
     d38: 1e632800     	fadd	d0, d0, d3
     d3c: 1e610821     	fmul	d1, d1, d1
     d40: 1e612800     	fadd	d0, d0, d1
     d44: 1e690921     	fmul	d1, d9, d9
     d48: 1e612800     	fadd	d0, d0, d1
     d4c: 1e620841     	fmul	d1, d2, d2
     d50: 1e612800     	fadd	d0, d0, d1
     d54: 1e6a0941     	fmul	d1, d10, d10
     d58: 1e612800     	fadd	d0, d0, d1
     d5c: 1e6b0961     	fmul	d1, d11, d11
     d60: 1e612800     	fadd	d0, d0, d1
     d64: 1e640881     	fmul	d1, d4, d4
     d68: 1e612800     	fadd	d0, d0, d1
     d6c: 1e6c0981     	fmul	d1, d12, d12
     d70: 1e612800     	fadd	d0, d0, d1
     d74: 1e6d09a1     	fmul	d1, d13, d13
     d78: 1e612800     	fadd	d0, d0, d1
     d7c: 1e6e09c1     	fmul	d1, d14, d14
     d80: 1e612800     	fadd	d0, d0, d1
     d84: 1e7b0b61     	fmul	d1, d27, d27
     d88: 1e612819     	fadd	d25, d0, d1
     d8c: 140001cc     	b	0x14bc <_mech_compact_numeric_5+0x14bc>
     d90: d37df0ab     	lsl	x11, x5, #3
     d94: 3ceb6900     	ldr	q0, [x8, x11]
     d98: 4f00e401     	movi.16b	v1, #0
     d9c: 4fdd9000     	fmul.2d	v0, v0, v29[0]
     da0: 4e60d420     	fadd.2d	v0, v1, v0
     da4: 91004100     	add	x0, x8, #16
     da8: 3ceb6802     	ldr	q2, [x0, x11]
     dac: 4fdd9042     	fmul.2d	v2, v2, v29[0]
     db0: 4e62d421     	fadd.2d	v1, v1, v2
     db4: 9103c100     	add	x0, x8, #240
     db8: 3ceb6802     	ldr	q2, [x0, x11]
     dbc: 4fdd9842     	fmul.2d	v2, v2, v29[1]
     dc0: 4e62d400     	fadd.2d	v0, v0, v2
     dc4: 91040100     	add	x0, x8, #256
     dc8: 3ceb6802     	ldr	q2, [x0, x11]
     dcc: 4fdd9842     	fmul.2d	v2, v2, v29[1]
     dd0: 4e62d421     	fadd.2d	v1, v1, v2
     dd4: 91078100     	add	x0, x8, #480
     dd8: 3ceb6802     	ldr	q2, [x0, x11]
     ddc: 4fdf9042     	fmul.2d	v2, v2, v31[0]
     de0: 4e62d400     	fadd.2d	v0, v0, v2
     de4: 9107c100     	add	x0, x8, #496
     de8: 3ceb6802     	ldr	q2, [x0, x11]
     dec: 4fdf9042     	fmul.2d	v2, v2, v31[0]
     df0: 4e62d421     	fadd.2d	v1, v1, v2
     df4: 910b4100     	add	x0, x8, #720
     df8: 3ceb6802     	ldr	q2, [x0, x11]
     dfc: 4fdf9842     	fmul.2d	v2, v2, v31[1]
     e00: 4e62d400     	fadd.2d	v0, v0, v2
     e04: 910b8100     	add	x0, x8, #736
     e08: 3ceb6802     	ldr	q2, [x0, x11]
     e0c: 4fdf9842     	fmul.2d	v2, v2, v31[1]
     e10: 4e62d421     	fadd.2d	v1, v1, v2
     e14: 910f0100     	add	x0, x8, #960
     e18: 3ceb6802     	ldr	q2, [x0, x11]
     e1c: 4fd19042     	fmul.2d	v2, v2, v17[0]
     e20: 4e62d400     	fadd.2d	v0, v0, v2
     e24: 910f4100     	add	x0, x8, #976
     e28: 3ceb6802     	ldr	q2, [x0, x11]
     e2c: 4fd19042     	fmul.2d	v2, v2, v17[0]
     e30: 4e62d421     	fadd.2d	v1, v1, v2
     e34: 9112c100     	add	x0, x8, #1200
     e38: 3ceb6802     	ldr	q2, [x0, x11]
     e3c: 4fd19842     	fmul.2d	v2, v2, v17[1]
     e40: 4e62d400     	fadd.2d	v0, v0, v2
     e44: 91130100     	add	x0, x8, #1216
     e48: 3ceb6802     	ldr	q2, [x0, x11]
     e4c: 4fd19842     	fmul.2d	v2, v2, v17[1]
     e50: 4e62d421     	fadd.2d	v1, v1, v2
     e54: 91168100     	add	x0, x8, #1440
     e58: 3ceb6802     	ldr	q2, [x0, x11]
     e5c: 4fd29042     	fmul.2d	v2, v2, v18[0]
     e60: 4e62d400     	fadd.2d	v0, v0, v2
     e64: 9116c100     	add	x0, x8, #1456
     e68: 3ceb6802     	ldr	q2, [x0, x11]
     e6c: 4fd29042     	fmul.2d	v2, v2, v18[0]
     e70: 4e62d421     	fadd.2d	v1, v1, v2
     e74: 911a4100     	add	x0, x8, #1680
     e78: 3ceb6802     	ldr	q2, [x0, x11]
     e7c: 4fd29842     	fmul.2d	v2, v2, v18[1]
     e80: 4e62d400     	fadd.2d	v0, v0, v2
     e84: 911a8100     	add	x0, x8, #1696
     e88: 3ceb6802     	ldr	q2, [x0, x11]
     e8c: 4fd29842     	fmul.2d	v2, v2, v18[1]
     e90: 4e62d421     	fadd.2d	v1, v1, v2
     e94: 911e0100     	add	x0, x8, #1920
     e98: 3ceb6802     	ldr	q2, [x0, x11]
     e9c: 4fd39042     	fmul.2d	v2, v2, v19[0]
     ea0: 4e62d400     	fadd.2d	v0, v0, v2
     ea4: 911e4100     	add	x0, x8, #1936
     ea8: 3ceb6802     	ldr	q2, [x0, x11]
     eac: 4fd39042     	fmul.2d	v2, v2, v19[0]
     eb0: 4e62d421     	fadd.2d	v1, v1, v2
     eb4: 9121c100     	add	x0, x8, #2160
     eb8: 3ceb6802     	ldr	q2, [x0, x11]
     ebc: 4fd39842     	fmul.2d	v2, v2, v19[1]
     ec0: 4e62d400     	fadd.2d	v0, v0, v2
     ec4: 91220100     	add	x0, x8, #2176
     ec8: 3ceb6802     	ldr	q2, [x0, x11]
     ecc: 4fd39842     	fmul.2d	v2, v2, v19[1]
     ed0: 4e62d421     	fadd.2d	v1, v1, v2
     ed4: 91258100     	add	x0, x8, #2400
     ed8: 3ceb6802     	ldr	q2, [x0, x11]
     edc: 4fd49042     	fmul.2d	v2, v2, v20[0]
     ee0: 4e62d400     	fadd.2d	v0, v0, v2
     ee4: 9125c100     	add	x0, x8, #2416
     ee8: 3ceb6802     	ldr	q2, [x0, x11]
     eec: 4fd49042     	fmul.2d	v2, v2, v20[0]
     ef0: 4e62d421     	fadd.2d	v1, v1, v2
     ef4: 91294100     	add	x0, x8, #2640
     ef8: 3ceb6802     	ldr	q2, [x0, x11]
     efc: 4fd49842     	fmul.2d	v2, v2, v20[1]
     f00: 4e62d400     	fadd.2d	v0, v0, v2
     f04: 91298100     	add	x0, x8, #2656
     f08: 3ceb6802     	ldr	q2, [x0, x11]
     f0c: 4fd49842     	fmul.2d	v2, v2, v20[1]
     f10: 4e62d421     	fadd.2d	v1, v1, v2
     f14: 912d0100     	add	x0, x8, #2880
     f18: 3ceb6802     	ldr	q2, [x0, x11]
     f1c: 4fd59042     	fmul.2d	v2, v2, v21[0]
     f20: 4e62d400     	fadd.2d	v0, v0, v2
     f24: 912d4100     	add	x0, x8, #2896
     f28: 3ceb6802     	ldr	q2, [x0, x11]
     f2c: 4fd59042     	fmul.2d	v2, v2, v21[0]
     f30: 4e62d421     	fadd.2d	v1, v1, v2
     f34: 9130c100     	add	x0, x8, #3120
     f38: 3ceb6802     	ldr	q2, [x0, x11]
     f3c: 4fd59842     	fmul.2d	v2, v2, v21[1]
     f40: 4e62d400     	fadd.2d	v0, v0, v2
     f44: 91310100     	add	x0, x8, #3136
     f48: 3ceb6802     	ldr	q2, [x0, x11]
     f4c: 4fd59842     	fmul.2d	v2, v2, v21[1]
     f50: 4e62d421     	fadd.2d	v1, v1, v2
     f54: 91348100     	add	x0, x8, #3360
     f58: 3ceb6802     	ldr	q2, [x0, x11]
     f5c: 4fd69042     	fmul.2d	v2, v2, v22[0]
     f60: 4e62d400     	fadd.2d	v0, v0, v2
     f64: 9134c100     	add	x0, x8, #3376
     f68: 3ceb6802     	ldr	q2, [x0, x11]
     f6c: 4fd69042     	fmul.2d	v2, v2, v22[0]
     f70: 4e62d421     	fadd.2d	v1, v1, v2
     f74: 91384100     	add	x0, x8, #3600
     f78: 3ceb6802     	ldr	q2, [x0, x11]
     f7c: 4fd69842     	fmul.2d	v2, v2, v22[1]
     f80: 4e62d400     	fadd.2d	v0, v0, v2
     f84: 91388100     	add	x0, x8, #3616
     f88: 3ceb6802     	ldr	q2, [x0, x11]
     f8c: 4fd69842     	fmul.2d	v2, v2, v22[1]
     f90: 4e62d421     	fadd.2d	v1, v1, v2
     f94: 913c0100     	add	x0, x8, #3840
     f98: 3ceb6802     	ldr	q2, [x0, x11]
     f9c: 4fd79042     	fmul.2d	v2, v2, v23[0]
     fa0: 4e62d400     	fadd.2d	v0, v0, v2
     fa4: 913c4100     	add	x0, x8, #3856
     fa8: 3ceb6802     	ldr	q2, [x0, x11]
     fac: 4fd79042     	fmul.2d	v2, v2, v23[0]
     fb0: 4e62d422     	fadd.2d	v2, v1, v2
     fb4: 913fc100     	add	x0, x8, #4080
     fb8: 3ceb6801     	ldr	q1, [x0, x11]
     fbc: 4fd79821     	fmul.2d	v1, v1, v23[1]
     fc0: 4e61d401     	fadd.2d	v1, v0, v1
     fc4: 91400500     	add	x0, x8, #1, lsl #12     ; =4096
     fc8: 3ceb6800     	ldr	q0, [x0, x11]
     fcc: 4fd79800     	fmul.2d	v0, v0, v23[1]
     fd0: 4e60d440     	fadd.2d	v0, v2, v0
     fd4: d2821c00     	mov	x0, #4320
     fd8: 8b000100     	add	x0, x8, x0
     fdc: 3ceb6802     	ldr	q2, [x0, x11]
     fe0: 4fd89042     	fmul.2d	v2, v2, v24[0]
     fe4: 4e62d421     	fadd.2d	v1, v1, v2
     fe8: d2821e00     	mov	x0, #4336
     fec: 8b000100     	add	x0, x8, x0
     ff0: 3ceb6802     	ldr	q2, [x0, x11]
     ff4: 4fd89042     	fmul.2d	v2, v2, v24[0]
     ff8: 4e62d400     	fadd.2d	v0, v0, v2
     ffc: d2823a00     	mov	x0, #4560
    1000: 8b000100     	add	x0, x8, x0
    1004: 3ceb6802     	ldr	q2, [x0, x11]
    1008: 4fd89842     	fmul.2d	v2, v2, v24[1]
    100c: 4e62d43b     	fadd.2d	v27, v1, v2
    1010: d2823c00     	mov	x0, #4576
    1014: 8b000100     	add	x0, x8, x0
    1018: 3ceb6801     	ldr	q1, [x0, x11]
    101c: 4fd89821     	fmul.2d	v1, v1, v24[1]
    1020: 4e61d41a     	fadd.2d	v26, v0, v1
    1024: 3cab695b     	str	q27, [x10, x11]
    1028: 91004140     	add	x0, x10, #16
    102c: 3cab681a     	str	q26, [x0, x11]
    1030: 3ceb6900     	ldr	q0, [x8, x11]
    1034: 4fdd9361     	fmul.2d	v1, v27, v29[0]
    1038: 4ee1d41c     	fsub.2d	v28, v0, v1
    103c: 3cab69dc     	str	q28, [x14, x11]
    1040: 3d807ffc     	str	q28, [sp, #496]
    1044: 91004100     	add	x0, x8, #16
    1048: 3ceb6800     	ldr	q0, [x0, x11]
    104c: 4fdd9341     	fmul.2d	v1, v26, v29[0]
    1050: 4ee1d400     	fsub.2d	v0, v0, v1
    1054: 910041c0     	add	x0, x14, #16
    1058: 3cab6800     	str	q0, [x0, x11]
    105c: 9103c100     	add	x0, x8, #240
    1060: 3ceb6800     	ldr	q0, [x0, x11]
    1064: 4fdd9b61     	fmul.2d	v1, v27, v29[1]
    1068: 4ee1d41c     	fsub.2d	v28, v0, v1
    106c: 9103c1c0     	add	x0, x14, #240
    1070: 3cab681c     	str	q28, [x0, x11]
    1074: 91040100     	add	x0, x8, #256
    1078: 3ceb6800     	ldr	q0, [x0, x11]
    107c: 4fdd9b41     	fmul.2d	v1, v26, v29[1]
    1080: 4ee1d400     	fsub.2d	v0, v0, v1
    1084: 910401c0     	add	x0, x14, #256
    1088: 3cab6800     	str	q0, [x0, x11]
    108c: 91078100     	add	x0, x8, #480
    1090: 3ceb6800     	ldr	q0, [x0, x11]
    1094: 4fdf9361     	fmul.2d	v1, v27, v31[0]
    1098: 4ee1d408     	fsub.2d	v8, v0, v1
    109c: 910781c0     	add	x0, x14, #480
    10a0: 3cab6808     	str	q8, [x0, x11]
    10a4: 9107c100     	add	x0, x8, #496
    10a8: 3ceb6800     	ldr	q0, [x0, x11]
    10ac: 4fdf9341     	fmul.2d	v1, v26, v31[0]
    10b0: 4ee1d400     	fsub.2d	v0, v0, v1
    10b4: 9107c1c0     	add	x0, x14, #496
    10b8: 3cab6800     	str	q0, [x0, x11]
    10bc: 910b4100     	add	x0, x8, #720
    10c0: 3ceb6800     	ldr	q0, [x0, x11]
    10c4: 4fdf9b61     	fmul.2d	v1, v27, v31[1]
    10c8: 4ee1d409     	fsub.2d	v9, v0, v1
    10cc: 910b41c0     	add	x0, x14, #720
    10d0: 3cab6809     	str	q9, [x0, x11]
    10d4: 910b8100     	add	x0, x8, #736
    10d8: 3ceb6800     	ldr	q0, [x0, x11]
    10dc: 4fdf9b41     	fmul.2d	v1, v26, v31[1]
    10e0: 4ee1d400     	fsub.2d	v0, v0, v1
    10e4: 910b81c0     	add	x0, x14, #736
    10e8: 3cab6800     	str	q0, [x0, x11]
    10ec: 910f0100     	add	x0, x8, #960
    10f0: 3ceb6800     	ldr	q0, [x0, x11]
    10f4: 4fd19361     	fmul.2d	v1, v27, v17[0]
    10f8: 4ee1d40a     	fsub.2d	v10, v0, v1
    10fc: 910f01c0     	add	x0, x14, #960
    1100: 3cab680a     	str	q10, [x0, x11]
    1104: 910f4100     	add	x0, x8, #976
    1108: 3ceb6800     	ldr	q0, [x0, x11]
    110c: 4fd19341     	fmul.2d	v1, v26, v17[0]
    1110: 4ee1d400     	fsub.2d	v0, v0, v1
    1114: 910f41c0     	add	x0, x14, #976
    1118: 3cab6800     	str	q0, [x0, x11]
    111c: 9112c100     	add	x0, x8, #1200
    1120: 3ceb6800     	ldr	q0, [x0, x11]
    1124: 4fd19b61     	fmul.2d	v1, v27, v17[1]
    1128: 4ee1d40b     	fsub.2d	v11, v0, v1
    112c: 9112c1c0     	add	x0, x14, #1200
    1130: 3cab680b     	str	q11, [x0, x11]
    1134: 91130100     	add	x0, x8, #1216
    1138: 3ceb6800     	ldr	q0, [x0, x11]
    113c: 4fd19b41     	fmul.2d	v1, v26, v17[1]
    1140: 4ee1d400     	fsub.2d	v0, v0, v1
    1144: 911301c0     	add	x0, x14, #1216
    1148: 3cab6800     	str	q0, [x0, x11]
    114c: 91168100     	add	x0, x8, #1440
    1150: 3ceb6800     	ldr	q0, [x0, x11]
    1154: 4fd29361     	fmul.2d	v1, v27, v18[0]
    1158: 4ee1d40c     	fsub.2d	v12, v0, v1
    115c: 911681c0     	add	x0, x14, #1440
    1160: 3cab680c     	str	q12, [x0, x11]
    1164: 9116c100     	add	x0, x8, #1456
    1168: 3ceb6800     	ldr	q0, [x0, x11]
    116c: 4fd29341     	fmul.2d	v1, v26, v18[0]
    1170: 4ee1d400     	fsub.2d	v0, v0, v1
    1174: 9116c1c0     	add	x0, x14, #1456
    1178: 3cab6800     	str	q0, [x0, x11]
    117c: 911a4100     	add	x0, x8, #1680
    1180: 3ceb6800     	ldr	q0, [x0, x11]
    1184: 4fd29b61     	fmul.2d	v1, v27, v18[1]
    1188: 4ee1d40d     	fsub.2d	v13, v0, v1
    118c: 911a41c0     	add	x0, x14, #1680
    1190: 3cab680d     	str	q13, [x0, x11]
    1194: 911a8100     	add	x0, x8, #1696
    1198: 3ceb6800     	ldr	q0, [x0, x11]
    119c: 4fd29b41     	fmul.2d	v1, v26, v18[1]
    11a0: 4ee1d400     	fsub.2d	v0, v0, v1
    11a4: 911a81c0     	add	x0, x14, #1696
    11a8: 3cab6800     	str	q0, [x0, x11]
    11ac: 911e0100     	add	x0, x8, #1920
    11b0: 3ceb6800     	ldr	q0, [x0, x11]
    11b4: 4fd39361     	fmul.2d	v1, v27, v19[0]
    11b8: 4ee1d40e     	fsub.2d	v14, v0, v1
    11bc: 911e01c0     	add	x0, x14, #1920
    11c0: 3cab680e     	str	q14, [x0, x11]
    11c4: 911e4100     	add	x0, x8, #1936
    11c8: 3ceb6801     	ldr	q1, [x0, x11]
    11cc: 4fd39340     	fmul.2d	v0, v26, v19[0]
    11d0: 4ee0d420     	fsub.2d	v0, v1, v0
    11d4: 911e41c0     	add	x0, x14, #1936
    11d8: 3cab6800     	str	q0, [x0, x11]
    11dc: 9121c100     	add	x0, x8, #2160
    11e0: 3ceb6802     	ldr	q2, [x0, x11]
    11e4: 4fd39b61     	fmul.2d	v1, v27, v19[1]
    11e8: 4ee1d44f     	fsub.2d	v15, v2, v1
    11ec: 9121c1cc     	add	x12, x14, #2160
    11f0: 3cab698f     	str	q15, [x12, x11]
    11f4: 9122010c     	add	x12, x8, #2176
    11f8: 3ceb6983     	ldr	q3, [x12, x11]
    11fc: 4fd39b42     	fmul.2d	v2, v26, v19[1]
    1200: 4ee2d462     	fsub.2d	v2, v3, v2
    1204: 912201cc     	add	x12, x14, #2176
    1208: 3cab6982     	str	q2, [x12, x11]
    120c: 9125810c     	add	x12, x8, #2400
    1210: 3ceb6984     	ldr	q4, [x12, x11]
    1214: 4fd49363     	fmul.2d	v3, v27, v20[0]
    1218: 4ee3d483     	fsub.2d	v3, v4, v3
    121c: 912581cc     	add	x12, x14, #2400
    1220: 3cab6983     	str	q3, [x12, x11]
    1224: 9125c10c     	add	x12, x8, #2416
    1228: 3ceb6985     	ldr	q5, [x12, x11]
    122c: 4fd49344     	fmul.2d	v4, v26, v20[0]
    1230: 4ee4d4a4     	fsub.2d	v4, v5, v4
    1234: 9125c1cc     	add	x12, x14, #2416
    1238: 3cab6984     	str	q4, [x12, x11]
    123c: 9129410c     	add	x12, x8, #2640
    1240: 3ceb6986     	ldr	q6, [x12, x11]
    1244: 4fd49b65     	fmul.2d	v5, v27, v20[1]
    1248: 4ee5d4c5     	fsub.2d	v5, v6, v5
    124c: 912941cc     	add	x12, x14, #2640
    1250: 3cab6985     	str	q5, [x12, x11]
    1254: 9129810c     	add	x12, x8, #2656
    1258: 3ceb6987     	ldr	q7, [x12, x11]
    125c: 4fd49b46     	fmul.2d	v6, v26, v20[1]
    1260: 4ee6d4e6     	fsub.2d	v6, v7, v6
    1264: 912981cc     	add	x12, x14, #2656
    1268: 3cab6986     	str	q6, [x12, x11]
    126c: 912d010c     	add	x12, x8, #2880
    1270: 3ceb6990     	ldr	q16, [x12, x11]
    1274: 4fd59367     	fmul.2d	v7, v27, v21[0]
    1278: 4ee7d607     	fsub.2d	v7, v16, v7
    127c: 912d01cc     	add	x12, x14, #2880
    1280: 3cab6987     	str	q7, [x12, x11]
    1284: 912d410c     	add	x12, x8, #2896
    1288: 3ceb6990     	ldr	q16, [x12, x11]
    128c: 4fd5935e     	fmul.2d	v30, v26, v21[0]
    1290: 4efed610     	fsub.2d	v16, v16, v30
    1294: 912d41cc     	add	x12, x14, #2896
    1298: 3cab6990     	str	q16, [x12, x11]
    129c: 9130c10c     	add	x12, x8, #3120
    12a0: 3ceb6990     	ldr	q16, [x12, x11]
    12a4: 4fd59b7e     	fmul.2d	v30, v27, v21[1]
    12a8: 4efed610     	fsub.2d	v16, v16, v30
    12ac: 9130c1cc     	add	x12, x14, #3120
    12b0: 3cab6990     	str	q16, [x12, x11]
    12b4: 9131010c     	add	x12, x8, #3136
    12b8: 3ceb699e     	ldr	q30, [x12, x11]
    12bc: 4fd59b40     	fmul.2d	v0, v26, v21[1]
    12c0: 4ee0d7de     	fsub.2d	v30, v30, v0
    12c4: 913101cc     	add	x12, x14, #3136
    12c8: 3cab699e     	str	q30, [x12, x11]
    12cc: 9134810c     	add	x12, x8, #3360
    12d0: 3ceb699e     	ldr	q30, [x12, x11]
    12d4: 4fd69360     	fmul.2d	v0, v27, v22[0]
    12d8: 4ee0d7de     	fsub.2d	v30, v30, v0
    12dc: 913481cc     	add	x12, x14, #3360
    12e0: 3cab699e     	str	q30, [x12, x11]
    12e4: 9134c10c     	add	x12, x8, #3376
    12e8: 3ceb6980     	ldr	q0, [x12, x11]
    12ec: 4fd69341     	fmul.2d	v1, v26, v22[0]
    12f0: 4ee1d400     	fsub.2d	v0, v0, v1
    12f4: 9134c1cc     	add	x12, x14, #3376
    12f8: 3cab6980     	str	q0, [x12, x11]
    12fc: 9138410c     	add	x12, x8, #3600
    1300: 3ceb6980     	ldr	q0, [x12, x11]
    1304: 4fd69b61     	fmul.2d	v1, v27, v22[1]
    1308: 4ee1d400     	fsub.2d	v0, v0, v1
    130c: 913841cd     	add	x13, x14, #3600
    1310: 3cab69a0     	str	q0, [x13, x11]
    1314: 9138810d     	add	x13, x8, #3616
    1318: 3ceb69a1     	ldr	q1, [x13, x11]
    131c: 4fd69b42     	fmul.2d	v2, v26, v22[1]
    1320: 4ee2d421     	fsub.2d	v1, v1, v2
    1324: 913881cf     	add	x15, x14, #3616
    1328: 3cab69e1     	str	q1, [x15, x11]
    132c: 913c010f     	add	x15, x8, #3840
    1330: 3ceb69e1     	ldr	q1, [x15, x11]
    1334: 4fd79362     	fmul.2d	v2, v27, v23[0]
    1338: 4ee2d421     	fsub.2d	v1, v1, v2
    133c: 913c01cf     	add	x15, x14, #3840
    1340: 3cab69e1     	str	q1, [x15, x11]
    1344: 913c410f     	add	x15, x8, #3856
    1348: 3ceb69e2     	ldr	q2, [x15, x11]
    134c: 4fd79344     	fmul.2d	v4, v26, v23[0]
    1350: 4ee4d442     	fsub.2d	v2, v2, v4
    1354: 913c41c0     	add	x0, x14, #3856
    1358: 3cab6802     	str	q2, [x0, x11]
    135c: 913fc100     	add	x0, x8, #4080
    1360: 3ceb6802     	ldr	q2, [x0, x11]
    1364: 4fd79b64     	fmul.2d	v4, v27, v23[1]
    1368: 4ee4d442     	fsub.2d	v2, v2, v4
    136c: 913fc1c0     	add	x0, x14, #4080
    1370: 3cab6802     	str	q2, [x0, x11]
    1374: 91400500     	add	x0, x8, #1, lsl #12     ; =4096
    1378: 3ceb6804     	ldr	q4, [x0, x11]
    137c: 4fd79b46     	fmul.2d	v6, v26, v23[1]
    1380: 4ee6d484     	fsub.2d	v4, v4, v6
    1384: 914005c0     	add	x0, x14, #1, lsl #12    ; =4096
    1388: 3cab6804     	str	q4, [x0, x11]
    138c: d2821c00     	mov	x0, #4320
    1390: 8b000100     	add	x0, x8, x0
    1394: 3ceb6804     	ldr	q4, [x0, x11]
    1398: 4fd89366     	fmul.2d	v6, v27, v24[0]
    139c: 4ee6d484     	fsub.2d	v4, v4, v6
    13a0: d2821c00     	mov	x0, #4320
    13a4: 8b0001c0     	add	x0, x14, x0
    13a8: 3cab6804     	str	q4, [x0, x11]
    13ac: d2821e00     	mov	x0, #4336
    13b0: 8b000100     	add	x0, x8, x0
    13b4: 3ceb6806     	ldr	q6, [x0, x11]
    13b8: 4fd89359     	fmul.2d	v25, v26, v24[0]
    13bc: 4ef9d4c6     	fsub.2d	v6, v6, v25
    13c0: d2821e00     	mov	x0, #4336
    13c4: 8b0001c0     	add	x0, x14, x0
    13c8: 3cab6806     	str	q6, [x0, x11]
    13cc: d2823a00     	mov	x0, #4560
    13d0: 8b000100     	add	x0, x8, x0
    13d4: 3ceb6806     	ldr	q6, [x0, x11]
    13d8: 4fd89b79     	fmul.2d	v25, v27, v24[1]
    13dc: 4ef9d4db     	fsub.2d	v27, v6, v25
    13e0: d2823a00     	mov	x0, #4560
    13e4: 8b0001c0     	add	x0, x14, x0
    13e8: 3cab681b     	str	q27, [x0, x11]
    13ec: d2823c00     	mov	x0, #4576
    13f0: 8b000100     	add	x0, x8, x0
    13f4: 3ceb6806     	ldr	q6, [x0, x11]
    13f8: 4fd89b59     	fmul.2d	v25, v26, v24[1]
    13fc: 4ef9d4da     	fsub.2d	v26, v6, v25
    1400: d2823c00     	mov	x0, #4576
    1404: 8b0001c0     	add	x0, x14, x0
    1408: 3cab681a     	str	q26, [x0, x11]
    140c: 910010ab     	add	x11, x5, #4
    1410: 910004ac     	add	x12, x5, #1
    1414: 3dc07fe6     	ldr	q6, [sp, #496]
    1418: 1e6608d9     	fmul	d25, d6, d6
    141c: 0f00041a     	movi.2s	v26, #0
    1420: 1e792b59     	fadd	d25, d26, d25
    1424: 1e7c0b9a     	fmul	d26, d28, d28
    1428: 1e7a2b39     	fadd	d25, d25, d26
    142c: 1e68091a     	fmul	d26, d8, d8
    1430: 1e7a2b39     	fadd	d25, d25, d26
    1434: 1e69093a     	fmul	d26, d9, d9
    1438: 1e7a2b39     	fadd	d25, d25, d26
    143c: 1e6a095a     	fmul	d26, d10, d10
    1440: 1e7a2b39     	fadd	d25, d25, d26
    1444: 1e6b097a     	fmul	d26, d11, d11
    1448: 1e7a2b39     	fadd	d25, d25, d26
    144c: 1e6c099a     	fmul	d26, d12, d12
    1450: 1e7a2b39     	fadd	d25, d25, d26
    1454: 1e6d09ba     	fmul	d26, d13, d13
    1458: 1e7a2b39     	fadd	d25, d25, d26
    145c: 1e6e09da     	fmul	d26, d14, d14
    1460: 1e7a2b39     	fadd	d25, d25, d26
    1464: 1e6f09fa     	fmul	d26, d15, d15
    1468: 1e7a2b39     	fadd	d25, d25, d26
    146c: 1e63087a     	fmul	d26, d3, d3
    1470: 1e7a2b39     	fadd	d25, d25, d26
    1474: 1e6508ba     	fmul	d26, d5, d5
    1478: 1e7a2b39     	fadd	d25, d25, d26
    147c: 1e6708fa     	fmul	d26, d7, d7
    1480: 1e7a2b39     	fadd	d25, d25, d26
    1484: 1e700a1a     	fmul	d26, d16, d16
    1488: 1e7a2b39     	fadd	d25, d25, d26
    148c: 1e7e0bda     	fmul	d26, d30, d30
    1490: 1e7a2b39     	fadd	d25, d25, d26
    1494: 1e60081a     	fmul	d26, d0, d0
    1498: 1e7a2b39     	fadd	d25, d25, d26
    149c: 1e61083a     	fmul	d26, d1, d1
    14a0: 1e7a2b39     	fadd	d25, d25, d26
    14a4: 1e62085a     	fmul	d26, d2, d2
    14a8: 1e7a2b39     	fadd	d25, d25, d26
    14ac: 1e64089a     	fmul	d26, d4, d4
    14b0: 1e7a2b39     	fadd	d25, d25, d26
    14b4: 1e7b0b7a     	fmul	d26, d27, d27
    14b8: 1e7a2b39     	fadd	d25, d25, d26
    14bc: f1006d7f     	cmp	x11, #27
    14c0: 54003783     	b.lo	0x1bb0 <_mech_compact_numeric_5+0x1bb0>
    14c4: f100757f     	cmp	x11, #29
    14c8: 54001d43     	b.lo	0x1870 <_mech_compact_numeric_5+0x1870>
    14cc: f100797f     	cmp	x11, #30
    14d0: 54001be2     	b.hs	0x184c <_mech_compact_numeric_5+0x184c>
    14d4: fc6b790d     	ldr	d13, [x8, x11, lsl #3]
    14d8: 9103c100     	add	x0, x8, #240
    14dc: fc6b7800     	ldr	d0, [x0, x11, lsl #3]
    14e0: 91078100     	add	x0, x8, #480
    14e4: fc6b7801     	ldr	d1, [x0, x11, lsl #3]
    14e8: 910b4100     	add	x0, x8, #720
    14ec: fc6b7802     	ldr	d2, [x0, x11, lsl #3]
    14f0: 910f0100     	add	x0, x8, #960
    14f4: fc6b7803     	ldr	d3, [x0, x11, lsl #3]
    14f8: 9112c100     	add	x0, x8, #1200
    14fc: fc6b7804     	ldr	d4, [x0, x11, lsl #3]
    1500: 91168100     	add	x0, x8, #1440
    1504: fc6b7805     	ldr	d5, [x0, x11, lsl #3]
    1508: 911a4100     	add	x0, x8, #1680
    150c: fc6b7807     	ldr	d7, [x0, x11, lsl #3]
    1510: 911e0100     	add	x0, x8, #1920
    1514: fc6b7810     	ldr	d16, [x0, x11, lsl #3]
    1518: 9121c100     	add	x0, x8, #2160
    151c: fc6b781a     	ldr	d26, [x0, x11, lsl #3]
    1520: 91258100     	add	x0, x8, #2400
    1524: fc6b781b     	ldr	d27, [x0, x11, lsl #3]
    1528: 91294100     	add	x0, x8, #2640
    152c: fc6b781c     	ldr	d28, [x0, x11, lsl #3]
    1530: 912d0100     	add	x0, x8, #2880
    1534: fc6b781e     	ldr	d30, [x0, x11, lsl #3]
    1538: 9130c100     	add	x0, x8, #3120
    153c: fc6b7808     	ldr	d8, [x0, x11, lsl #3]
    1540: 91348100     	add	x0, x8, #3360
    1544: fc6b7809     	ldr	d9, [x0, x11, lsl #3]
    1548: 91384100     	add	x0, x8, #3600
    154c: fc6b780a     	ldr	d10, [x0, x11, lsl #3]
    1550: 913c0100     	add	x0, x8, #3840
    1554: fc6b780b     	ldr	d11, [x0, x11, lsl #3]
    1558: 913fc100     	add	x0, x8, #4080
    155c: fc6b780c     	ldr	d12, [x0, x11, lsl #3]
    1560: d2821c00     	mov	x0, #4320
    1564: 8b000100     	add	x0, x8, x0
    1568: fc6b780e     	ldr	d14, [x0, x11, lsl #3]
    156c: d2823a00     	mov	x0, #4560
    1570: 8b000100     	add	x0, x8, x0
    1574: fc6b780f     	ldr	d15, [x0, x11, lsl #3]
    1578: 1e6d0ba6     	fmul	d6, d29, d13
    157c: 0f00040d     	movi.2s	v13, #0
    1580: 1e6629a6     	fadd	d6, d13, d6
    1584: 3dc0a7ed     	ldr	q13, [sp, #656]
    1588: 1e6009a0     	fmul	d0, d13, d0
    158c: 1e6028c0     	fadd	d0, d6, d0
    1590: 1e610be1     	fmul	d1, d31, d1
    1594: 1e612800     	fadd	d0, d0, d1
    1598: 3dc0a3e1     	ldr	q1, [sp, #640]
    159c: 1e620821     	fmul	d1, d1, d2
    15a0: 1e612800     	fadd	d0, d0, d1
    15a4: 1e630a21     	fmul	d1, d17, d3
    15a8: 1e612800     	fadd	d0, d0, d1
    15ac: 3dc09fe2     	ldr	q2, [sp, #624]
    15b0: 1e640841     	fmul	d1, d2, d4
    15b4: 1e612800     	fadd	d0, d0, d1
    15b8: 1e650a41     	fmul	d1, d18, d5
    15bc: 1e612800     	fadd	d0, d0, d1
    15c0: 3dc09be4     	ldr	q4, [sp, #608]
    15c4: 1e670881     	fmul	d1, d4, d7
    15c8: 1e612800     	fadd	d0, d0, d1
    15cc: 1e700a61     	fmul	d1, d19, d16
    15d0: 1e612800     	fadd	d0, d0, d1
    15d4: 3dc097e1     	ldr	q1, [sp, #592]
    15d8: 1e7a0821     	fmul	d1, d1, d26
    15dc: 1e612800     	fadd	d0, d0, d1
    15e0: 1e7b0a81     	fmul	d1, d20, d27
    15e4: 1e612800     	fadd	d0, d0, d1
    15e8: 3dc093e6     	ldr	q6, [sp, #576]
    15ec: 1e7c08c1     	fmul	d1, d6, d28
    15f0: 1e612800     	fadd	d0, d0, d1
    15f4: 1e7e0aa1     	fmul	d1, d21, d30
    15f8: 1e612800     	fadd	d0, d0, d1
    15fc: 3dc08fe1     	ldr	q1, [sp, #560]
    1600: 1e680821     	fmul	d1, d1, d8
    1604: 1e612800     	fadd	d0, d0, d1
    1608: 1e690ac1     	fmul	d1, d22, d9
    160c: 1e612800     	fadd	d0, d0, d1
    1610: 3dc08be1     	ldr	q1, [sp, #544]
    1614: 1e6a0821     	fmul	d1, d1, d10
    1618: 1e612800     	fadd	d0, d0, d1
    161c: 1e6b0ae1     	fmul	d1, d23, d11
    1620: 1e612800     	fadd	d0, d0, d1
    1624: 3dc087f0     	ldr	q16, [sp, #528]
    1628: 1e6c0a01     	fmul	d1, d16, d12
    162c: 1e612800     	fadd	d0, d0, d1
    1630: 1e6e0b01     	fmul	d1, d24, d14
    1634: 1e612800     	fadd	d0, d0, d1
    1638: 3dc083fa     	ldr	q26, [sp, #512]
    163c: 1e6f0b41     	fmul	d1, d26, d15
    1640: 1e612803     	fadd	d3, d0, d1
    1644: fc2b7943     	str	d3, [x10, x11, lsl #3]
    1648: fc6b7900     	ldr	d0, [x8, x11, lsl #3]
    164c: 1e630ba1     	fmul	d1, d29, d3
    1650: 1e613800     	fsub	d0, d0, d1
    1654: fc2b79c0     	str	d0, [x14, x11, lsl #3]
    1658: 9103c100     	add	x0, x8, #240
    165c: fc6b7800     	ldr	d0, [x0, x11, lsl #3]
    1660: 3dc0a7e1     	ldr	q1, [sp, #656]
    1664: 1e630821     	fmul	d1, d1, d3
    1668: 1e613800     	fsub	d0, d0, d1
    166c: 9103c1c0     	add	x0, x14, #240
    1670: fc2b7800     	str	d0, [x0, x11, lsl #3]
    1674: 91078100     	add	x0, x8, #480
    1678: fc6b7800     	ldr	d0, [x0, x11, lsl #3]
    167c: 1e630be1     	fmul	d1, d31, d3
    1680: 1e613800     	fsub	d0, d0, d1
    1684: 910781c0     	add	x0, x14, #480
    1688: fc2b7800     	str	d0, [x0, x11, lsl #3]
    168c: 910b4100     	add	x0, x8, #720
    1690: fc6b7800     	ldr	d0, [x0, x11, lsl #3]
    1694: 3dc0a3e1     	ldr	q1, [sp, #640]
    1698: 1e630821     	fmul	d1, d1, d3
    169c: 1e613800     	fsub	d0, d0, d1
    16a0: 910b41c0     	add	x0, x14, #720
    16a4: fc2b7800     	str	d0, [x0, x11, lsl #3]
    16a8: 910f0100     	add	x0, x8, #960
    16ac: fc6b7800     	ldr	d0, [x0, x11, lsl #3]
    16b0: 1e630a21     	fmul	d1, d17, d3
    16b4: 1e613800     	fsub	d0, d0, d1
    16b8: 910f01c0     	add	x0, x14, #960
    16bc: fc2b7800     	str	d0, [x0, x11, lsl #3]
    16c0: 9112c100     	add	x0, x8, #1200
    16c4: fc6b7800     	ldr	d0, [x0, x11, lsl #3]
    16c8: 1e630841     	fmul	d1, d2, d3
    16cc: 1e613800     	fsub	d0, d0, d1
    16d0: 9112c1c0     	add	x0, x14, #1200
    16d4: fc2b7800     	str	d0, [x0, x11, lsl #3]
    16d8: 91168100     	add	x0, x8, #1440
    16dc: fc6b7800     	ldr	d0, [x0, x11, lsl #3]
    16e0: 1e630a41     	fmul	d1, d18, d3
    16e4: 1e613800     	fsub	d0, d0, d1
    16e8: 911681c0     	add	x0, x14, #1440
    16ec: fc2b7800     	str	d0, [x0, x11, lsl #3]
    16f0: 911a4100     	add	x0, x8, #1680
    16f4: fc6b7800     	ldr	d0, [x0, x11, lsl #3]
    16f8: 1e630881     	fmul	d1, d4, d3
    16fc: 1e613800     	fsub	d0, d0, d1
    1700: 911a41c0     	add	x0, x14, #1680
    1704: fc2b7800     	str	d0, [x0, x11, lsl #3]
    1708: 911e0100     	add	x0, x8, #1920
    170c: fc6b7800     	ldr	d0, [x0, x11, lsl #3]
    1710: 1e630a61     	fmul	d1, d19, d3
    1714: 1e613800     	fsub	d0, d0, d1
    1718: 911e01c0     	add	x0, x14, #1920
    171c: fc2b7800     	str	d0, [x0, x11, lsl #3]
    1720: 9121c100     	add	x0, x8, #2160
    1724: fc6b7800     	ldr	d0, [x0, x11, lsl #3]
    1728: 3dc097e1     	ldr	q1, [sp, #592]
    172c: 1e630821     	fmul	d1, d1, d3
    1730: 1e613800     	fsub	d0, d0, d1
    1734: 9121c1c0     	add	x0, x14, #2160
    1738: fc2b7800     	str	d0, [x0, x11, lsl #3]
    173c: 91258100     	add	x0, x8, #2400
    1740: fc6b7800     	ldr	d0, [x0, x11, lsl #3]
    1744: 1e630a81     	fmul	d1, d20, d3
    1748: 1e613800     	fsub	d0, d0, d1
    174c: 912581c0     	add	x0, x14, #2400
    1750: fc2b7800     	str	d0, [x0, x11, lsl #3]
    1754: 91294100     	add	x0, x8, #2640
    1758: fc6b7800     	ldr	d0, [x0, x11, lsl #3]
    175c: 1e6308c1     	fmul	d1, d6, d3
    1760: 1e613800     	fsub	d0, d0, d1
    1764: 912941c0     	add	x0, x14, #2640
    1768: fc2b7800     	str	d0, [x0, x11, lsl #3]
    176c: 912d0100     	add	x0, x8, #2880
    1770: fc6b7800     	ldr	d0, [x0, x11, lsl #3]
    1774: 1e630aa1     	fmul	d1, d21, d3
    1778: 1e613800     	fsub	d0, d0, d1
    177c: 912d01c0     	add	x0, x14, #2880
    1780: fc2b7800     	str	d0, [x0, x11, lsl #3]
    1784: 9130c100     	add	x0, x8, #3120
    1788: fc6b7800     	ldr	d0, [x0, x11, lsl #3]
    178c: 3dc08ffa     	ldr	q26, [sp, #560]
    1790: 1e630b41     	fmul	d1, d26, d3
    1794: 1e613800     	fsub	d0, d0, d1
    1798: 9130c1c0     	add	x0, x14, #3120
    179c: fc2b7800     	str	d0, [x0, x11, lsl #3]
    17a0: 91348100     	add	x0, x8, #3360
    17a4: fc6b7800     	ldr	d0, [x0, x11, lsl #3]
    17a8: 1e630ac1     	fmul	d1, d22, d3
    17ac: 1e613800     	fsub	d0, d0, d1
    17b0: 913481c0     	add	x0, x14, #3360
    17b4: fc2b7800     	str	d0, [x0, x11, lsl #3]
    17b8: 91384100     	add	x0, x8, #3600
    17bc: fc6b7800     	ldr	d0, [x0, x11, lsl #3]
    17c0: 3dc08bf1     	ldr	q17, [sp, #544]
    17c4: 1e630a21     	fmul	d1, d17, d3
    17c8: 1e613800     	fsub	d0, d0, d1
    17cc: 913841c0     	add	x0, x14, #3600
    17d0: fc2b7800     	str	d0, [x0, x11, lsl #3]
    17d4: 913c0100     	add	x0, x8, #3840
    17d8: fc6b7800     	ldr	d0, [x0, x11, lsl #3]
    17dc: 1e630ae1     	fmul	d1, d23, d3
    17e0: 1e613800     	fsub	d0, d0, d1
    17e4: 913c01c0     	add	x0, x14, #3840
    17e8: fc2b7800     	str	d0, [x0, x11, lsl #3]
    17ec: 913fc100     	add	x0, x8, #4080
    17f0: fc6b7800     	ldr	d0, [x0, x11, lsl #3]
    17f4: 3dc087e1     	ldr	q1, [sp, #528]
    17f8: 1e630821     	fmul	d1, d1, d3
    17fc: 1e613800     	fsub	d0, d0, d1
    1800: 913fc1c0     	add	x0, x14, #4080
    1804: fc2b7800     	str	d0, [x0, x11, lsl #3]
    1808: d2821c00     	mov	x0, #4320
    180c: 8b000100     	add	x0, x8, x0
    1810: fc6b7800     	ldr	d0, [x0, x11, lsl #3]
    1814: 1e630b01     	fmul	d1, d24, d3
    1818: 1e613800     	fsub	d0, d0, d1
    181c: d2821c00     	mov	x0, #4320
    1820: 8b0001c0     	add	x0, x14, x0
    1824: fc2b7800     	str	d0, [x0, x11, lsl #3]
    1828: d2823a00     	mov	x0, #4560
    182c: 8b000100     	add	x0, x8, x0
    1830: fc6b7800     	ldr	d0, [x0, x11, lsl #3]
    1834: 3dc083f0     	ldr	q16, [sp, #512]
    1838: 1e630a01     	fmul	d1, d16, d3
    183c: 1e613800     	fsub	d0, d0, d1
    1840: d2823a00     	mov	x0, #4560
    1844: 8b0001c0     	add	x0, x14, x0
    1848: fc2b7800     	str	d0, [x0, x11, lsl #3]
    184c: d2800020     	mov	x0, #1
    1850: 910004a8     	add	x8, x5, #1
    1854: eb05011f     	cmp	x8, x5
    1858: 54004fe3     	b.lo	0x2254 <_mech_compact_numeric_5+0x2254>
    185c: d2800000     	mov	x0, #0
    1860: 910004a5     	add	x5, x5, #1
    1864: 2a090063     	orr	w3, w3, w9
    1868: aa0e03e8     	mov	x8, x14
    186c: 17fffa00     	b	0x6c <_mech_compact_numeric_5+0x6c>
    1870: d37df16d     	lsl	x13, x11, #3
    1874: 3ced6903     	ldr	q3, [x8, x13]
    1878: 9103c10f     	add	x15, x8, #240
    187c: 3ced69e4     	ldr	q4, [x15, x13]
    1880: 9107810f     	add	x15, x8, #480
    1884: 3ced69e5     	ldr	q5, [x15, x13]
    1888: 910b410f     	add	x15, x8, #720
    188c: 3ced69e7     	ldr	q7, [x15, x13]
    1890: 910f010f     	add	x15, x8, #960
    1894: 3ced69f0     	ldr	q16, [x15, x13]
    1898: 9112c10f     	add	x15, x8, #1200
    189c: 3ced69fa     	ldr	q26, [x15, x13]
    18a0: 9116810f     	add	x15, x8, #1440
    18a4: 3ced69fb     	ldr	q27, [x15, x13]
    18a8: 911a410f     	add	x15, x8, #1680
    18ac: 3ced69fc     	ldr	q28, [x15, x13]
    18b0: 911e010f     	add	x15, x8, #1920
    18b4: 3ced69fe     	ldr	q30, [x15, x13]
    18b8: 9121c10f     	add	x15, x8, #2160
    18bc: 3ced69e0     	ldr	q0, [x15, x13]
    18c0: 9125810f     	add	x15, x8, #2400
    18c4: 3ced69e1     	ldr	q1, [x15, x13]
    18c8: 9129410f     	add	x15, x8, #2640
    18cc: 3ced69e2     	ldr	q2, [x15, x13]
    18d0: 912d010f     	add	x15, x8, #2880
    18d4: 3ced69e8     	ldr	q8, [x15, x13]
    18d8: 9130c10f     	add	x15, x8, #3120
    18dc: 3ced69e9     	ldr	q9, [x15, x13]
    18e0: 9134810f     	add	x15, x8, #3360
    18e4: 3ced69ea     	ldr	q10, [x15, x13]
    18e8: 9138410f     	add	x15, x8, #3600
    18ec: 3ced69eb     	ldr	q11, [x15, x13]
    18f0: 913c010f     	add	x15, x8, #3840
    18f4: 3ced69ec     	ldr	q12, [x15, x13]
    18f8: 913fc10f     	add	x15, x8, #4080
    18fc: 3ced69ed     	ldr	q13, [x15, x13]
    1900: d2821c0f     	mov	x15, #4320
    1904: 8b0f010f     	add	x15, x8, x15
    1908: 3ced69ee     	ldr	q14, [x15, x13]
    190c: d2823a0f     	mov	x15, #4560
    1910: 8b0f010f     	add	x15, x8, x15
    1914: 3ced69ef     	ldr	q15, [x15, x13]
    1918: 4f00e406     	movi.16b	v6, #0
    191c: 4fdd9063     	fmul.2d	v3, v3, v29[0]
    1920: 4e63d4c3     	fadd.2d	v3, v6, v3
    1924: 4fdd9884     	fmul.2d	v4, v4, v29[1]
    1928: 4e64d463     	fadd.2d	v3, v3, v4
    192c: 4fdf90a4     	fmul.2d	v4, v5, v31[0]
    1930: 4e64d463     	fadd.2d	v3, v3, v4
    1934: 4fdf98e4     	fmul.2d	v4, v7, v31[1]
    1938: 4e64d463     	fadd.2d	v3, v3, v4
    193c: 4fd19204     	fmul.2d	v4, v16, v17[0]
    1940: 4e64d463     	fadd.2d	v3, v3, v4
    1944: 4fd19b44     	fmul.2d	v4, v26, v17[1]
    1948: 4e64d463     	fadd.2d	v3, v3, v4
    194c: 4fd29364     	fmul.2d	v4, v27, v18[0]
    1950: 4e64d463     	fadd.2d	v3, v3, v4
    1954: 4fd29b84     	fmul.2d	v4, v28, v18[1]
    1958: 4e64d463     	fadd.2d	v3, v3, v4
    195c: 4fd393c4     	fmul.2d	v4, v30, v19[0]
    1960: 4e64d463     	fadd.2d	v3, v3, v4
    1964: 4fd39804     	fmul.2d	v4, v0, v19[1]
    1968: 4e64d463     	fadd.2d	v3, v3, v4
    196c: 4fd49024     	fmul.2d	v4, v1, v20[0]
    1970: 4e64d463     	fadd.2d	v3, v3, v4
    1974: 4fd49844     	fmul.2d	v4, v2, v20[1]
    1978: 4e64d463     	fadd.2d	v3, v3, v4
    197c: 4fd59104     	fmul.2d	v4, v8, v21[0]
    1980: 4e64d463     	fadd.2d	v3, v3, v4
    1984: 4fd59924     	fmul.2d	v4, v9, v21[1]
    1988: 4e64d463     	fadd.2d	v3, v3, v4
    198c: 4fd69144     	fmul.2d	v4, v10, v22[0]
    1990: 4e64d463     	fadd.2d	v3, v3, v4
    1994: 4fd69964     	fmul.2d	v4, v11, v22[1]
    1998: 4e64d463     	fadd.2d	v3, v3, v4
    199c: 4fd79184     	fmul.2d	v4, v12, v23[0]
    19a0: 4e64d463     	fadd.2d	v3, v3, v4
    19a4: 4fd799a4     	fmul.2d	v4, v13, v23[1]
    19a8: 4e64d463     	fadd.2d	v3, v3, v4
    19ac: 4fd891c4     	fmul.2d	v4, v14, v24[0]
    19b0: 4e64d463     	fadd.2d	v3, v3, v4
    19b4: 4fd899e4     	fmul.2d	v4, v15, v24[1]
    19b8: 4e64d463     	fadd.2d	v3, v3, v4
    19bc: 3cad6943     	str	q3, [x10, x13]
    19c0: 3ced6904     	ldr	q4, [x8, x13]
    19c4: 4fdd9065     	fmul.2d	v5, v3, v29[0]
    19c8: 4ee5d484     	fsub.2d	v4, v4, v5
    19cc: 3cad69c4     	str	q4, [x14, x13]
    19d0: 9103c10f     	add	x15, x8, #240
    19d4: 3ced69e6     	ldr	q6, [x15, x13]
    19d8: 4fdd9865     	fmul.2d	v5, v3, v29[1]
    19dc: 4ee5d4c5     	fsub.2d	v5, v6, v5
    19e0: 9103c1cf     	add	x15, x14, #240
    19e4: 3cad69e5     	str	q5, [x15, x13]
    19e8: 9107810f     	add	x15, x8, #480
    19ec: 3ced69e7     	ldr	q7, [x15, x13]
    19f0: 4fdf9066     	fmul.2d	v6, v3, v31[0]
    19f4: 4ee6d4e6     	fsub.2d	v6, v7, v6
    19f8: 910781cf     	add	x15, x14, #480
    19fc: 3cad69e6     	str	q6, [x15, x13]
    1a00: 910b410f     	add	x15, x8, #720
    1a04: 3ced69f0     	ldr	q16, [x15, x13]
    1a08: 4fdf9867     	fmul.2d	v7, v3, v31[1]
    1a0c: 4ee7d607     	fsub.2d	v7, v16, v7
    1a10: 910b41cf     	add	x15, x14, #720
    1a14: 3cad69e7     	str	q7, [x15, x13]
    1a18: 910f010f     	add	x15, x8, #960
    1a1c: 3ced69f0     	ldr	q16, [x15, x13]
    1a20: 4fd1907a     	fmul.2d	v26, v3, v17[0]
    1a24: 4efad610     	fsub.2d	v16, v16, v26
    1a28: 910f01cf     	add	x15, x14, #960
    1a2c: 3cad69f0     	str	q16, [x15, x13]
    1a30: 9112c10f     	add	x15, x8, #1200
    1a34: 3ced69f0     	ldr	q16, [x15, x13]
    1a38: 4fd1987a     	fmul.2d	v26, v3, v17[1]
    1a3c: 4efad610     	fsub.2d	v16, v16, v26
    1a40: 9112c1cf     	add	x15, x14, #1200
    1a44: 3cad69f0     	str	q16, [x15, x13]
    1a48: 9116810f     	add	x15, x8, #1440
    1a4c: 3ced69f0     	ldr	q16, [x15, x13]
    1a50: 4fd2907a     	fmul.2d	v26, v3, v18[0]
    1a54: 4efad610     	fsub.2d	v16, v16, v26
    1a58: 911681cf     	add	x15, x14, #1440
    1a5c: 3cad69f0     	str	q16, [x15, x13]
    1a60: 911a410f     	add	x15, x8, #1680
    1a64: 3ced69f0     	ldr	q16, [x15, x13]
    1a68: 4fd2987a     	fmul.2d	v26, v3, v18[1]
    1a6c: 4efad610     	fsub.2d	v16, v16, v26
    1a70: 911a41cf     	add	x15, x14, #1680
    1a74: 3cad69f0     	str	q16, [x15, x13]
    1a78: 911e010f     	add	x15, x8, #1920
    1a7c: 3ced69f0     	ldr	q16, [x15, x13]
    1a80: 4fd3907a     	fmul.2d	v26, v3, v19[0]
    1a84: 4efad610     	fsub.2d	v16, v16, v26
    1a88: 911e01cf     	add	x15, x14, #1920
    1a8c: 3cad69f0     	str	q16, [x15, x13]
    1a90: 9121c10f     	add	x15, x8, #2160
    1a94: 3ced69f0     	ldr	q16, [x15, x13]
    1a98: 4fd3987a     	fmul.2d	v26, v3, v19[1]
    1a9c: 4efad610     	fsub.2d	v16, v16, v26
    1aa0: 9121c1cf     	add	x15, x14, #2160
    1aa4: 3cad69f0     	str	q16, [x15, x13]
    1aa8: 9125810f     	add	x15, x8, #2400
    1aac: 3ced69f0     	ldr	q16, [x15, x13]
    1ab0: 4fd4907a     	fmul.2d	v26, v3, v20[0]
    1ab4: 4efad610     	fsub.2d	v16, v16, v26
    1ab8: 912581cf     	add	x15, x14, #2400
    1abc: 3cad69f0     	str	q16, [x15, x13]
    1ac0: 9129410f     	add	x15, x8, #2640
    1ac4: 3ced69f0     	ldr	q16, [x15, x13]
    1ac8: 4fd4987a     	fmul.2d	v26, v3, v20[1]
    1acc: 4efad610     	fsub.2d	v16, v16, v26
    1ad0: 912941cf     	add	x15, x14, #2640
    1ad4: 3cad69f0     	str	q16, [x15, x13]
    1ad8: 912d010f     	add	x15, x8, #2880
    1adc: 3ced69fa     	ldr	q26, [x15, x13]
    1ae0: 4fd59070     	fmul.2d	v16, v3, v21[0]
    1ae4: 4ef0d750     	fsub.2d	v16, v26, v16
    1ae8: 912d01c0     	add	x0, x14, #2880
    1aec: 3cad6810     	str	q16, [x0, x13]
    1af0: 9130c100     	add	x0, x8, #3120
    1af4: 3ced681a     	ldr	q26, [x0, x13]
    1af8: 4fd5987b     	fmul.2d	v27, v3, v21[1]
    1afc: 4efbd75a     	fsub.2d	v26, v26, v27
    1b00: 9130c1c0     	add	x0, x14, #3120
    1b04: 3cad681a     	str	q26, [x0, x13]
    1b08: 91348100     	add	x0, x8, #3360
    1b0c: 3ced681a     	ldr	q26, [x0, x13]
    1b10: 4fd6907b     	fmul.2d	v27, v3, v22[0]
    1b14: 4efbd75a     	fsub.2d	v26, v26, v27
    1b18: 913481c0     	add	x0, x14, #3360
    1b1c: 3cad681a     	str	q26, [x0, x13]
    1b20: 91384100     	add	x0, x8, #3600
    1b24: 3ced681a     	ldr	q26, [x0, x13]
    1b28: 4fd6987b     	fmul.2d	v27, v3, v22[1]
    1b2c: 4efbd75a     	fsub.2d	v26, v26, v27
    1b30: 913841c0     	add	x0, x14, #3600
    1b34: 3cad681a     	str	q26, [x0, x13]
    1b38: 913c0100     	add	x0, x8, #3840
    1b3c: 3ced681a     	ldr	q26, [x0, x13]
    1b40: 4fd7907b     	fmul.2d	v27, v3, v23[0]
    1b44: 4efbd75a     	fsub.2d	v26, v26, v27
    1b48: 913c01c0     	add	x0, x14, #3840
    1b4c: 3cad681a     	str	q26, [x0, x13]
    1b50: 913fc100     	add	x0, x8, #4080
    1b54: 3ced681a     	ldr	q26, [x0, x13]
    1b58: 4fd7987b     	fmul.2d	v27, v3, v23[1]
    1b5c: 4efbd75a     	fsub.2d	v26, v26, v27
    1b60: 913fc1c0     	add	x0, x14, #4080
    1b64: 3cad681a     	str	q26, [x0, x13]
    1b68: d2821c00     	mov	x0, #4320
    1b6c: 8b000100     	add	x0, x8, x0
    1b70: 3ced681a     	ldr	q26, [x0, x13]
    1b74: 4fd8907b     	fmul.2d	v27, v3, v24[0]
    1b78: 4efbd75a     	fsub.2d	v26, v26, v27
    1b7c: d2821c00     	mov	x0, #4320
    1b80: 8b0001c0     	add	x0, x14, x0
    1b84: 3cad681a     	str	q26, [x0, x13]
    1b88: d2823a00     	mov	x0, #4560
    1b8c: 8b000100     	add	x0, x8, x0
    1b90: 3ced681a     	ldr	q26, [x0, x13]
    1b94: 4fd8987b     	fmul.2d	v27, v3, v24[1]
    1b98: 4efbd75a     	fsub.2d	v26, v26, v27
    1b9c: d2823a00     	mov	x0, #4560
    1ba0: 8b0001c0     	add	x0, x14, x0
    1ba4: 3cad681a     	str	q26, [x0, x13]
    1ba8: 9100096b     	add	x11, x11, #2
    1bac: 17fffe46     	b	0x14c4 <_mech_compact_numeric_5+0x14c4>
    1bb0: d37df16d     	lsl	x13, x11, #3
    1bb4: 3ced691a     	ldr	q26, [x8, x13]
    1bb8: 4f00e41b     	movi.16b	v27, #0
    1bbc: 4fdd935a     	fmul.2d	v26, v26, v29[0]
    1bc0: 4e7ad77a     	fadd.2d	v26, v27, v26
    1bc4: 91004100     	add	x0, x8, #16
    1bc8: 3ced681c     	ldr	q28, [x0, x13]
    1bcc: 4fdd939c     	fmul.2d	v28, v28, v29[0]
    1bd0: 4e7cd77b     	fadd.2d	v27, v27, v28
    1bd4: 9103c100     	add	x0, x8, #240
    1bd8: 3ced681c     	ldr	q28, [x0, x13]
    1bdc: 4fdd9b9c     	fmul.2d	v28, v28, v29[1]
    1be0: 4e7cd75a     	fadd.2d	v26, v26, v28
    1be4: 91040100     	add	x0, x8, #256
    1be8: 3ced681c     	ldr	q28, [x0, x13]
    1bec: 4fdd9b9c     	fmul.2d	v28, v28, v29[1]
    1bf0: 4e7cd77b     	fadd.2d	v27, v27, v28
    1bf4: 91078100     	add	x0, x8, #480
    1bf8: 3ced681c     	ldr	q28, [x0, x13]
    1bfc: 4fdf939c     	fmul.2d	v28, v28, v31[0]
    1c00: 4e7cd75a     	fadd.2d	v26, v26, v28
    1c04: 9107c100     	add	x0, x8, #496
    1c08: 3ced681c     	ldr	q28, [x0, x13]
    1c0c: 4fdf939c     	fmul.2d	v28, v28, v31[0]
    1c10: 4e7cd77b     	fadd.2d	v27, v27, v28
    1c14: 910b4100     	add	x0, x8, #720
    1c18: 3ced681c     	ldr	q28, [x0, x13]
    1c1c: 4fdf9b9c     	fmul.2d	v28, v28, v31[1]
    1c20: 4e7cd75a     	fadd.2d	v26, v26, v28
    1c24: 910b8100     	add	x0, x8, #736
    1c28: 3ced681c     	ldr	q28, [x0, x13]
    1c2c: 4fdf9b9c     	fmul.2d	v28, v28, v31[1]
    1c30: 4e7cd77b     	fadd.2d	v27, v27, v28
    1c34: 910f0100     	add	x0, x8, #960
    1c38: 3ced681c     	ldr	q28, [x0, x13]
    1c3c: 4fd1939c     	fmul.2d	v28, v28, v17[0]
    1c40: 4e7cd75a     	fadd.2d	v26, v26, v28
    1c44: 910f4100     	add	x0, x8, #976
    1c48: 3ced681c     	ldr	q28, [x0, x13]
    1c4c: 4fd1939c     	fmul.2d	v28, v28, v17[0]
    1c50: 4e7cd77b     	fadd.2d	v27, v27, v28
    1c54: 9112c100     	add	x0, x8, #1200
    1c58: 3ced681c     	ldr	q28, [x0, x13]
    1c5c: 4fd19b9c     	fmul.2d	v28, v28, v17[1]
    1c60: 4e7cd75a     	fadd.2d	v26, v26, v28
    1c64: 91130100     	add	x0, x8, #1216
    1c68: 3ced681c     	ldr	q28, [x0, x13]
    1c6c: 4fd19b9c     	fmul.2d	v28, v28, v17[1]
    1c70: 4e7cd77b     	fadd.2d	v27, v27, v28
    1c74: 91168100     	add	x0, x8, #1440
    1c78: 3ced681c     	ldr	q28, [x0, x13]
    1c7c: 4fd2939c     	fmul.2d	v28, v28, v18[0]
    1c80: 4e7cd75a     	fadd.2d	v26, v26, v28
    1c84: 9116c100     	add	x0, x8, #1456
    1c88: 3ced681c     	ldr	q28, [x0, x13]
    1c8c: 4fd2939c     	fmul.2d	v28, v28, v18[0]
    1c90: 4e7cd77b     	fadd.2d	v27, v27, v28
    1c94: 911a4100     	add	x0, x8, #1680
    1c98: 3ced681c     	ldr	q28, [x0, x13]
    1c9c: 4fd29b9c     	fmul.2d	v28, v28, v18[1]
    1ca0: 4e7cd75a     	fadd.2d	v26, v26, v28
    1ca4: 911a8100     	add	x0, x8, #1696
    1ca8: 3ced681c     	ldr	q28, [x0, x13]
    1cac: 4fd29b9c     	fmul.2d	v28, v28, v18[1]
    1cb0: 4e7cd77b     	fadd.2d	v27, v27, v28
    1cb4: 911e0100     	add	x0, x8, #1920
    1cb8: 3ced681c     	ldr	q28, [x0, x13]
    1cbc: 4fd3939c     	fmul.2d	v28, v28, v19[0]
    1cc0: 4e7cd75a     	fadd.2d	v26, v26, v28
    1cc4: 911e4100     	add	x0, x8, #1936
    1cc8: 3ced681c     	ldr	q28, [x0, x13]
    1ccc: 4fd3939c     	fmul.2d	v28, v28, v19[0]
    1cd0: 4e7cd77b     	fadd.2d	v27, v27, v28
    1cd4: 9121c100     	add	x0, x8, #2160
    1cd8: 3ced681c     	ldr	q28, [x0, x13]
    1cdc: 4fd39b9c     	fmul.2d	v28, v28, v19[1]
    1ce0: 4e7cd75a     	fadd.2d	v26, v26, v28
    1ce4: 91220100     	add	x0, x8, #2176
    1ce8: 3ced681c     	ldr	q28, [x0, x13]
    1cec: 4fd39b9c     	fmul.2d	v28, v28, v19[1]
    1cf0: 4e7cd77b     	fadd.2d	v27, v27, v28
    1cf4: 91258100     	add	x0, x8, #2400
    1cf8: 3ced681c     	ldr	q28, [x0, x13]
    1cfc: 4fd4939c     	fmul.2d	v28, v28, v20[0]
    1d00: 4e7cd75a     	fadd.2d	v26, v26, v28
    1d04: 9125c100     	add	x0, x8, #2416
    1d08: 3ced681c     	ldr	q28, [x0, x13]
    1d0c: 4fd4939c     	fmul.2d	v28, v28, v20[0]
    1d10: 4e7cd77b     	fadd.2d	v27, v27, v28
    1d14: 91294100     	add	x0, x8, #2640
    1d18: 3ced681c     	ldr	q28, [x0, x13]
    1d1c: 4fd49b9c     	fmul.2d	v28, v28, v20[1]
    1d20: 4e7cd75a     	fadd.2d	v26, v26, v28
    1d24: 91298100     	add	x0, x8, #2656
    1d28: 3ced681c     	ldr	q28, [x0, x13]
    1d2c: 4fd49b9c     	fmul.2d	v28, v28, v20[1]
    1d30: 4e7cd77b     	fadd.2d	v27, v27, v28
    1d34: 912d0100     	add	x0, x8, #2880
    1d38: 3ced681c     	ldr	q28, [x0, x13]
    1d3c: 4fd5939c     	fmul.2d	v28, v28, v21[0]
    1d40: 4e7cd75a     	fadd.2d	v26, v26, v28
    1d44: 912d4100     	add	x0, x8, #2896
    1d48: 3ced681c     	ldr	q28, [x0, x13]
    1d4c: 4fd5939c     	fmul.2d	v28, v28, v21[0]
    1d50: 4e7cd77b     	fadd.2d	v27, v27, v28
    1d54: 9130c100     	add	x0, x8, #3120
    1d58: 3ced681c     	ldr	q28, [x0, x13]
    1d5c: 4fd59b9c     	fmul.2d	v28, v28, v21[1]
    1d60: 4e7cd75a     	fadd.2d	v26, v26, v28
    1d64: 91310100     	add	x0, x8, #3136
    1d68: 3ced681c     	ldr	q28, [x0, x13]
    1d6c: 4fd59b9c     	fmul.2d	v28, v28, v21[1]
    1d70: 4e7cd77b     	fadd.2d	v27, v27, v28
    1d74: 91348100     	add	x0, x8, #3360
    1d78: 3ced681c     	ldr	q28, [x0, x13]
    1d7c: 4fd6939c     	fmul.2d	v28, v28, v22[0]
    1d80: 4e7cd75a     	fadd.2d	v26, v26, v28
    1d84: 9134c100     	add	x0, x8, #3376
    1d88: 3ced681c     	ldr	q28, [x0, x13]
    1d8c: 4fd6939c     	fmul.2d	v28, v28, v22[0]
    1d90: 4e7cd77b     	fadd.2d	v27, v27, v28
    1d94: 91384100     	add	x0, x8, #3600
    1d98: 3ced681c     	ldr	q28, [x0, x13]
    1d9c: 4fd69b9c     	fmul.2d	v28, v28, v22[1]
    1da0: 4e7cd75a     	fadd.2d	v26, v26, v28
    1da4: 91388100     	add	x0, x8, #3616
    1da8: 3ced681c     	ldr	q28, [x0, x13]
    1dac: 4fd69b9c     	fmul.2d	v28, v28, v22[1]
    1db0: 4e7cd77b     	fadd.2d	v27, v27, v28
    1db4: 913c0100     	add	x0, x8, #3840
    1db8: 3ced681c     	ldr	q28, [x0, x13]
    1dbc: 4fd7939c     	fmul.2d	v28, v28, v23[0]
    1dc0: 4e7cd75a     	fadd.2d	v26, v26, v28
    1dc4: 913c4100     	add	x0, x8, #3856
    1dc8: 3ced681c     	ldr	q28, [x0, x13]
    1dcc: 4fd7939c     	fmul.2d	v28, v28, v23[0]
    1dd0: 4e7cd77c     	fadd.2d	v28, v27, v28
    1dd4: 913fc100     	add	x0, x8, #4080
    1dd8: 3ced681b     	ldr	q27, [x0, x13]
    1ddc: 4fd79b7b     	fmul.2d	v27, v27, v23[1]
    1de0: 4e7bd75b     	fadd.2d	v27, v26, v27
    1de4: 91400500     	add	x0, x8, #1, lsl #12     ; =4096
    1de8: 3ced681a     	ldr	q26, [x0, x13]
    1dec: 4fd79b5a     	fmul.2d	v26, v26, v23[1]
    1df0: 4e7ad79a     	fadd.2d	v26, v28, v26
    1df4: d2821c00     	mov	x0, #4320
    1df8: 8b000100     	add	x0, x8, x0
    1dfc: 3ced681c     	ldr	q28, [x0, x13]
    1e00: 4fd8939c     	fmul.2d	v28, v28, v24[0]
    1e04: 4e7cd77b     	fadd.2d	v27, v27, v28
    1e08: d2821e00     	mov	x0, #4336
    1e0c: 8b000100     	add	x0, x8, x0
    1e10: 3ced681c     	ldr	q28, [x0, x13]
    1e14: 4fd8939c     	fmul.2d	v28, v28, v24[0]
    1e18: 4e7cd75a     	fadd.2d	v26, v26, v28
    1e1c: d2823a00     	mov	x0, #4560
    1e20: 8b000100     	add	x0, x8, x0
    1e24: 3ced681c     	ldr	q28, [x0, x13]
    1e28: 4fd89b9c     	fmul.2d	v28, v28, v24[1]
    1e2c: 4e7cd77b     	fadd.2d	v27, v27, v28
    1e30: d2823c00     	mov	x0, #4576
    1e34: 8b000100     	add	x0, x8, x0
    1e38: 3ced681c     	ldr	q28, [x0, x13]
    1e3c: 4fd89b9c     	fmul.2d	v28, v28, v24[1]
    1e40: 4e7cd75a     	fadd.2d	v26, v26, v28
    1e44: 3cad695b     	str	q27, [x10, x13]
    1e48: 91004140     	add	x0, x10, #16
    1e4c: 3cad681a     	str	q26, [x0, x13]
    1e50: 3ced691c     	ldr	q28, [x8, x13]
    1e54: 4fdd937e     	fmul.2d	v30, v27, v29[0]
    1e58: 4efed79c     	fsub.2d	v28, v28, v30
    1e5c: 3cad69dc     	str	q28, [x14, x13]
    1e60: 91004100     	add	x0, x8, #16
    1e64: 3ced681e     	ldr	q30, [x0, x13]
    1e68: 4fdd935c     	fmul.2d	v28, v26, v29[0]
    1e6c: 4efcd7dc     	fsub.2d	v28, v30, v28
    1e70: 910041c0     	add	x0, x14, #16
    1e74: 3cad681c     	str	q28, [x0, x13]
    1e78: 9103c100     	add	x0, x8, #240
    1e7c: 3ced681e     	ldr	q30, [x0, x13]
    1e80: 4fdd9b60     	fmul.2d	v0, v27, v29[1]
    1e84: 4ee0d7de     	fsub.2d	v30, v30, v0
    1e88: 9103c1c0     	add	x0, x14, #240
    1e8c: 3cad681e     	str	q30, [x0, x13]
    1e90: 91040100     	add	x0, x8, #256
    1e94: 3ced6800     	ldr	q0, [x0, x13]
    1e98: 4fdd9b5e     	fmul.2d	v30, v26, v29[1]
    1e9c: 4efed41e     	fsub.2d	v30, v0, v30
    1ea0: 910401c0     	add	x0, x14, #256
    1ea4: 3cad681e     	str	q30, [x0, x13]
    1ea8: 91078100     	add	x0, x8, #480
    1eac: 3ced6800     	ldr	q0, [x0, x13]
    1eb0: 4fdf9361     	fmul.2d	v1, v27, v31[0]
    1eb4: 4ee1d400     	fsub.2d	v0, v0, v1
    1eb8: 910781c0     	add	x0, x14, #480
    1ebc: 3cad6800     	str	q0, [x0, x13]
    1ec0: 9107c100     	add	x0, x8, #496
    1ec4: 3ced6800     	ldr	q0, [x0, x13]
    1ec8: 4fdf9341     	fmul.2d	v1, v26, v31[0]
    1ecc: 4ee1d400     	fsub.2d	v0, v0, v1
    1ed0: 9107c1c0     	add	x0, x14, #496
    1ed4: 3cad6800     	str	q0, [x0, x13]
    1ed8: 910b4100     	add	x0, x8, #720
    1edc: 3ced6800     	ldr	q0, [x0, x13]
    1ee0: 4fdf9b61     	fmul.2d	v1, v27, v31[1]
    1ee4: 4ee1d400     	fsub.2d	v0, v0, v1
    1ee8: 910b41c0     	add	x0, x14, #720
    1eec: 3cad6800     	str	q0, [x0, x13]
    1ef0: 910b8100     	add	x0, x8, #736
    1ef4: 3ced6800     	ldr	q0, [x0, x13]
    1ef8: 4fdf9b41     	fmul.2d	v1, v26, v31[1]
    1efc: 4ee1d400     	fsub.2d	v0, v0, v1
    1f00: 910b81c0     	add	x0, x14, #736
    1f04: 3cad6800     	str	q0, [x0, x13]
    1f08: 910f0100     	add	x0, x8, #960
    1f0c: 3ced6800     	ldr	q0, [x0, x13]
    1f10: 4fd19361     	fmul.2d	v1, v27, v17[0]
    1f14: 4ee1d400     	fsub.2d	v0, v0, v1
    1f18: 910f01c0     	add	x0, x14, #960
    1f1c: 3cad6800     	str	q0, [x0, x13]
    1f20: 910f4100     	add	x0, x8, #976
    1f24: 3ced6800     	ldr	q0, [x0, x13]
    1f28: 4fd19341     	fmul.2d	v1, v26, v17[0]
    1f2c: 4ee1d400     	fsub.2d	v0, v0, v1
    1f30: 910f41c0     	add	x0, x14, #976
    1f34: 3cad6800     	str	q0, [x0, x13]
    1f38: 9112c100     	add	x0, x8, #1200
    1f3c: 3ced6800     	ldr	q0, [x0, x13]
    1f40: 4fd19b61     	fmul.2d	v1, v27, v17[1]
    1f44: 4ee1d400     	fsub.2d	v0, v0, v1
    1f48: 9112c1c0     	add	x0, x14, #1200
    1f4c: 3cad6800     	str	q0, [x0, x13]
    1f50: 91130100     	add	x0, x8, #1216
    1f54: 3ced6800     	ldr	q0, [x0, x13]
    1f58: 4fd19b41     	fmul.2d	v1, v26, v17[1]
    1f5c: 4ee1d400     	fsub.2d	v0, v0, v1
    1f60: 911301c0     	add	x0, x14, #1216
    1f64: 3cad6800     	str	q0, [x0, x13]
    1f68: 91168100     	add	x0, x8, #1440
    1f6c: 3ced6800     	ldr	q0, [x0, x13]
    1f70: 4fd29361     	fmul.2d	v1, v27, v18[0]
    1f74: 4ee1d400     	fsub.2d	v0, v0, v1
    1f78: 911681c0     	add	x0, x14, #1440
    1f7c: 3cad6800     	str	q0, [x0, x13]
    1f80: 9116c100     	add	x0, x8, #1456
    1f84: 3ced6800     	ldr	q0, [x0, x13]
    1f88: 4fd29341     	fmul.2d	v1, v26, v18[0]
    1f8c: 4ee1d400     	fsub.2d	v0, v0, v1
    1f90: 9116c1c0     	add	x0, x14, #1456
    1f94: 3cad6800     	str	q0, [x0, x13]
    1f98: 911a4100     	add	x0, x8, #1680
    1f9c: 3ced6800     	ldr	q0, [x0, x13]
    1fa0: 4fd29b61     	fmul.2d	v1, v27, v18[1]
    1fa4: 4ee1d400     	fsub.2d	v0, v0, v1
    1fa8: 911a41c0     	add	x0, x14, #1680
    1fac: 3cad6800     	str	q0, [x0, x13]
    1fb0: 911a8100     	add	x0, x8, #1696
    1fb4: 3ced6800     	ldr	q0, [x0, x13]
    1fb8: 4fd29b41     	fmul.2d	v1, v26, v18[1]
    1fbc: 4ee1d400     	fsub.2d	v0, v0, v1
    1fc0: 911a81c0     	add	x0, x14, #1696
    1fc4: 3cad6800     	str	q0, [x0, x13]
    1fc8: 911e0100     	add	x0, x8, #1920
    1fcc: 3ced6800     	ldr	q0, [x0, x13]
    1fd0: 4fd39361     	fmul.2d	v1, v27, v19[0]
    1fd4: 4ee1d400     	fsub.2d	v0, v0, v1
    1fd8: 911e01c0     	add	x0, x14, #1920
    1fdc: 3cad6800     	str	q0, [x0, x13]
    1fe0: 911e4100     	add	x0, x8, #1936
    1fe4: 3ced6800     	ldr	q0, [x0, x13]
    1fe8: 4fd39341     	fmul.2d	v1, v26, v19[0]
    1fec: 4ee1d400     	fsub.2d	v0, v0, v1
    1ff0: 911e41c0     	add	x0, x14, #1936
    1ff4: 3cad6800     	str	q0, [x0, x13]
    1ff8: 9121c100     	add	x0, x8, #2160
    1ffc: 3ced6800     	ldr	q0, [x0, x13]
    2000: 4fd39b61     	fmul.2d	v1, v27, v19[1]
    2004: 4ee1d400     	fsub.2d	v0, v0, v1
    2008: 9121c1c0     	add	x0, x14, #2160
    200c: 3cad6800     	str	q0, [x0, x13]
    2010: 91220100     	add	x0, x8, #2176
    2014: 3ced6800     	ldr	q0, [x0, x13]
    2018: 4fd39b41     	fmul.2d	v1, v26, v19[1]
    201c: 4ee1d400     	fsub.2d	v0, v0, v1
    2020: 912201c0     	add	x0, x14, #2176
    2024: 3cad6800     	str	q0, [x0, x13]
    2028: 91258100     	add	x0, x8, #2400
    202c: 3ced6800     	ldr	q0, [x0, x13]
    2030: 4fd49361     	fmul.2d	v1, v27, v20[0]
    2034: 4ee1d400     	fsub.2d	v0, v0, v1
    2038: 912581c0     	add	x0, x14, #2400
    203c: 3cad6800     	str	q0, [x0, x13]
    2040: 9125c100     	add	x0, x8, #2416
    2044: 3ced6800     	ldr	q0, [x0, x13]
    2048: 4fd49341     	fmul.2d	v1, v26, v20[0]
    204c: 4ee1d400     	fsub.2d	v0, v0, v1
    2050: 9125c1c0     	add	x0, x14, #2416
    2054: 3cad6800     	str	q0, [x0, x13]
    2058: 91294100     	add	x0, x8, #2640
    205c: 3ced6800     	ldr	q0, [x0, x13]
    2060: 4fd49b61     	fmul.2d	v1, v27, v20[1]
    2064: 4ee1d400     	fsub.2d	v0, v0, v1
    2068: 912941c0     	add	x0, x14, #2640
    206c: 3cad6800     	str	q0, [x0, x13]
    2070: 91298100     	add	x0, x8, #2656
    2074: 3ced6800     	ldr	q0, [x0, x13]
    2078: 4fd49b41     	fmul.2d	v1, v26, v20[1]
    207c: 4ee1d400     	fsub.2d	v0, v0, v1
    2080: 912981c0     	add	x0, x14, #2656
    2084: 3cad6800     	str	q0, [x0, x13]
    2088: 912d0100     	add	x0, x8, #2880
    208c: 3ced6800     	ldr	q0, [x0, x13]
    2090: 4fd59361     	fmul.2d	v1, v27, v21[0]
    2094: 4ee1d400     	fsub.2d	v0, v0, v1
    2098: 912d01c0     	add	x0, x14, #2880
    209c: 3cad6800     	str	q0, [x0, x13]
    20a0: 912d4100     	add	x0, x8, #2896
    20a4: 3ced6800     	ldr	q0, [x0, x13]
    20a8: 4fd59341     	fmul.2d	v1, v26, v21[0]
    20ac: 4ee1d400     	fsub.2d	v0, v0, v1
    20b0: 912d41c0     	add	x0, x14, #2896
    20b4: 3cad6800     	str	q0, [x0, x13]
    20b8: 9130c100     	add	x0, x8, #3120
    20bc: 3ced6800     	ldr	q0, [x0, x13]
    20c0: 4fd59b61     	fmul.2d	v1, v27, v21[1]
    20c4: 4ee1d400     	fsub.2d	v0, v0, v1
    20c8: 9130c1c0     	add	x0, x14, #3120
    20cc: 3cad6800     	str	q0, [x0, x13]
    20d0: 91310100     	add	x0, x8, #3136
    20d4: 3ced6800     	ldr	q0, [x0, x13]
    20d8: 4fd59b41     	fmul.2d	v1, v26, v21[1]
    20dc: 4ee1d400     	fsub.2d	v0, v0, v1
    20e0: 913101c0     	add	x0, x14, #3136
    20e4: 3cad6800     	str	q0, [x0, x13]
    20e8: 91348100     	add	x0, x8, #3360
    20ec: 3ced6800     	ldr	q0, [x0, x13]
    20f0: 4fd69361     	fmul.2d	v1, v27, v22[0]
    20f4: 4ee1d400     	fsub.2d	v0, v0, v1
    20f8: 913481c0     	add	x0, x14, #3360
    20fc: 3cad6800     	str	q0, [x0, x13]
    2100: 9134c100     	add	x0, x8, #3376
    2104: 3ced6800     	ldr	q0, [x0, x13]
    2108: 4fd69341     	fmul.2d	v1, v26, v22[0]
    210c: 4ee1d400     	fsub.2d	v0, v0, v1
    2110: 9134c1c0     	add	x0, x14, #3376
    2114: 3cad6800     	str	q0, [x0, x13]
    2118: 91384100     	add	x0, x8, #3600
    211c: 3ced6800     	ldr	q0, [x0, x13]
    2120: 4fd69b61     	fmul.2d	v1, v27, v22[1]
    2124: 4ee1d400     	fsub.2d	v0, v0, v1
    2128: 913841c0     	add	x0, x14, #3600
    212c: 3cad6800     	str	q0, [x0, x13]
    2130: 91388100     	add	x0, x8, #3616
    2134: 3ced6800     	ldr	q0, [x0, x13]
    2138: 4fd69b41     	fmul.2d	v1, v26, v22[1]
    213c: 4ee1d400     	fsub.2d	v0, v0, v1
    2140: 913881c0     	add	x0, x14, #3616
    2144: 3cad6800     	str	q0, [x0, x13]
    2148: 913c0100     	add	x0, x8, #3840
    214c: 3ced6800     	ldr	q0, [x0, x13]
    2150: 4fd79361     	fmul.2d	v1, v27, v23[0]
    2154: 4ee1d400     	fsub.2d	v0, v0, v1
    2158: 913c01c0     	add	x0, x14, #3840
    215c: 3cad6800     	str	q0, [x0, x13]
    2160: 913c4100     	add	x0, x8, #3856
    2164: 3ced6800     	ldr	q0, [x0, x13]
    2168: 4fd79341     	fmul.2d	v1, v26, v23[0]
    216c: 4ee1d400     	fsub.2d	v0, v0, v1
    2170: 913c41c0     	add	x0, x14, #3856
    2174: 3cad6800     	str	q0, [x0, x13]
    2178: 913fc100     	add	x0, x8, #4080
    217c: 3ced6800     	ldr	q0, [x0, x13]
    2180: 4fd79b61     	fmul.2d	v1, v27, v23[1]
    2184: 4ee1d400     	fsub.2d	v0, v0, v1
    2188: 913fc1c0     	add	x0, x14, #4080
    218c: 3cad6800     	str	q0, [x0, x13]
    2190: 91400500     	add	x0, x8, #1, lsl #12     ; =4096
    2194: 3ced6800     	ldr	q0, [x0, x13]
    2198: 4fd79b41     	fmul.2d	v1, v26, v23[1]
    219c: 4ee1d400     	fsub.2d	v0, v0, v1
    21a0: 914005c0     	add	x0, x14, #1, lsl #12    ; =4096
    21a4: 3cad6800     	str	q0, [x0, x13]
    21a8: d2821c00     	mov	x0, #4320
    21ac: 8b000100     	add	x0, x8, x0
    21b0: 3ced6802     	ldr	q2, [x0, x13]
    21b4: 4fd89360     	fmul.2d	v0, v27, v24[0]
    21b8: 4ee0d440     	fsub.2d	v0, v2, v0
    21bc: d2821c00     	mov	x0, #4320
    21c0: 8b0001cf     	add	x15, x14, x0
    21c4: 3cad69e0     	str	q0, [x15, x13]
    21c8: d2821e00     	mov	x0, #4336
    21cc: 8b00010f     	add	x15, x8, x0
    21d0: 3ced69e3     	ldr	q3, [x15, x13]
    21d4: 4fd89341     	fmul.2d	v1, v26, v24[0]
    21d8: 4ee1d461     	fsub.2d	v1, v3, v1
    21dc: d2821e00     	mov	x0, #4336
    21e0: 8b0001cf     	add	x15, x14, x0
    21e4: 3cad69e1     	str	q1, [x15, x13]
    21e8: d2823a00     	mov	x0, #4560
    21ec: 8b00010f     	add	x15, x8, x0
    21f0: 3ced69e4     	ldr	q4, [x15, x13]
    21f4: 4fd89b62     	fmul.2d	v2, v27, v24[1]
    21f8: 4ee2d482     	fsub.2d	v2, v4, v2
    21fc: d2823a0f     	mov	x15, #4560
    2200: 8b0f01cf     	add	x15, x14, x15
    2204: 3cad69e2     	str	q2, [x15, x13]
    2208: d2823c0f     	mov	x15, #4576
    220c: 8b0f010f     	add	x15, x8, x15
    2210: 3ced69e5     	ldr	q5, [x15, x13]
    2214: 4fd89b43     	fmul.2d	v3, v26, v24[1]
    2218: 4ee3d4a3     	fsub.2d	v3, v5, v3
    221c: d2823c0f     	mov	x15, #4576
    2220: 8b0f01cf     	add	x15, x14, x15
    2224: 3cad69e3     	str	q3, [x15, x13]
    2228: 9100116b     	add	x11, x11, #4
    222c: 17fffca4     	b	0x14bc <_mech_compact_numeric_5+0x14bc>
    2230: d28000a5     	mov	x5, #5
    2234: f9000045     	str	x5, [x2]
    2238: 52926060     	mov	w0, #37635
    223c: 72a00020     	movk	w0, #1, lsl #16
    2240: 14000007     	b	0x225c <_mech_compact_numeric_5+0x225c>
    2244: d2801c40     	mov	x0, #226
    2248: f9000040     	str	x0, [x2]
    224c: d2800080     	mov	x0, #4
    2250: 14000003     	b	0x225c <_mech_compact_numeric_5+0x225c>
    2254: d2801a21     	mov	x1, #209
    2258: f9000041     	str	x1, [x2]
    225c: f9400041     	ldr	x1, [x2]
    2260: 910a83ff     	add	sp, sp, #672
    2264: 6cc127e8     	ldp	d8, d9, [sp], #16
    2268: 6cc12fea     	ldp	d10, d11, [sp], #16
    226c: 6cc137ec     	ldp	d12, d13, [sp], #16
    2270: 6cc13fee     	ldp	d14, d15, [sp], #16
    2274: a8c17bfd     	ldp	x29, x30, [sp], #16
    2278: d65f0fff     	retab
    227c: 00000000     	udf	#0
