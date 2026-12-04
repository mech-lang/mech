
/private/tmp/mech-polybench-optimization/shared-projection-next-square/qualified/entry/gramschmidt/original/entry.o:	file format mach-o arm64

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
      68: 0f000410     	movi.2s	v16, #0
      6c: f100001f     	cmp	x0, #0
      70: 54000080     	b.eq	0x80 <_mech_compact_numeric_5+0x80>
      74: f100041f     	cmp	x0, #1
      78: 5400e481     	b.ne	0x1d08 <_mech_compact_numeric_5+0x1d08>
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
      a8: 4e080c20     	dup.2d	v0, x1
      ac: 3dc001c1     	ldr	q1, [x14]
      b0: 4e201c21     	and.16b	v1, v1, v0
      b4: 6ee08c21     	cmeq.2d	v1, v1, v0
      b8: 6ea1a421     	umaxp.4s	v1, v1, v1
      bc: 4e083c21     	mov.d	x1, v1[0]
      c0: b500e1a1     	cbnz	x1, 0x1cf4 <_mech_compact_numeric_5+0x1cf4>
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
      f8: d10004a9     	sub	x9, x5, #1
      fc: f100793f     	cmp	x9, #30
     100: 5400dfa2     	b.hs	0x1cf4 <_mech_compact_numeric_5+0x1cf4>
     104: eb05019f     	cmp	x12, x5
     108: 54000061     	b.ne	0x114 <_mech_compact_numeric_5+0x114>
     10c: 4eb01e00     	mov.16b	v0, v16
     110: 14000054     	b	0x260 <_mech_compact_numeric_5+0x260>
     114: d10004aa     	sub	x10, x5, #1
     118: fc6a7907     	ldr	d7, [x8, x10, lsl #3]
     11c: 9103c10b     	add	x11, x8, #240
     120: fc6a7971     	ldr	d17, [x11, x10, lsl #3]
     124: 9107810b     	add	x11, x8, #480
     128: fc6a7972     	ldr	d18, [x11, x10, lsl #3]
     12c: 910b410b     	add	x11, x8, #720
     130: fc6a7973     	ldr	d19, [x11, x10, lsl #3]
     134: 910f010b     	add	x11, x8, #960
     138: fc6a7974     	ldr	d20, [x11, x10, lsl #3]
     13c: 9112c10b     	add	x11, x8, #1200
     140: fc6a7975     	ldr	d21, [x11, x10, lsl #3]
     144: 9116810b     	add	x11, x8, #1440
     148: fc6a7976     	ldr	d22, [x11, x10, lsl #3]
     14c: 911a410b     	add	x11, x8, #1680
     150: fc6a7977     	ldr	d23, [x11, x10, lsl #3]
     154: 911e010b     	add	x11, x8, #1920
     158: fc6a7978     	ldr	d24, [x11, x10, lsl #3]
     15c: 9121c10b     	add	x11, x8, #2160
     160: fc6a7979     	ldr	d25, [x11, x10, lsl #3]
     164: 9125810b     	add	x11, x8, #2400
     168: fc6a797a     	ldr	d26, [x11, x10, lsl #3]
     16c: 9129410b     	add	x11, x8, #2640
     170: fc6a797b     	ldr	d27, [x11, x10, lsl #3]
     174: 912d010b     	add	x11, x8, #2880
     178: fc6a797c     	ldr	d28, [x11, x10, lsl #3]
     17c: 9130c10b     	add	x11, x8, #3120
     180: fc6a797d     	ldr	d29, [x11, x10, lsl #3]
     184: 9134810b     	add	x11, x8, #3360
     188: fc6a797e     	ldr	d30, [x11, x10, lsl #3]
     18c: 9138410b     	add	x11, x8, #3600
     190: fc6a797f     	ldr	d31, [x11, x10, lsl #3]
     194: 913c010b     	add	x11, x8, #3840
     198: fc6a7960     	ldr	d0, [x11, x10, lsl #3]
     19c: 913fc10b     	add	x11, x8, #4080
     1a0: fc6a7961     	ldr	d1, [x11, x10, lsl #3]
     1a4: d2821c0b     	mov	x11, #4320
     1a8: 8b0b010b     	add	x11, x8, x11
     1ac: fc6a7962     	ldr	d2, [x11, x10, lsl #3]
     1b0: d2823a0b     	mov	x11, #4560
     1b4: 8b0b010b     	add	x11, x8, x11
     1b8: fc6a7963     	ldr	d3, [x11, x10, lsl #3]
     1bc: 1e6708e7     	fmul	d7, d7, d7
     1c0: 0f000404     	movi.2s	v4, #0
     1c4: 1e672887     	fadd	d7, d4, d7
     1c8: 1e710a31     	fmul	d17, d17, d17
     1cc: 1e7128e7     	fadd	d7, d7, d17
     1d0: 1e720a51     	fmul	d17, d18, d18
     1d4: 1e7128e7     	fadd	d7, d7, d17
     1d8: 1e730a71     	fmul	d17, d19, d19
     1dc: 1e7128e7     	fadd	d7, d7, d17
     1e0: 1e740a91     	fmul	d17, d20, d20
     1e4: 1e7128e7     	fadd	d7, d7, d17
     1e8: 1e750ab1     	fmul	d17, d21, d21
     1ec: 1e7128e7     	fadd	d7, d7, d17
     1f0: 1e760ad1     	fmul	d17, d22, d22
     1f4: 1e7128e7     	fadd	d7, d7, d17
     1f8: 1e770af1     	fmul	d17, d23, d23
     1fc: 1e7128e7     	fadd	d7, d7, d17
     200: 1e780b11     	fmul	d17, d24, d24
     204: 1e7128e7     	fadd	d7, d7, d17
     208: 1e790b31     	fmul	d17, d25, d25
     20c: 1e7128e7     	fadd	d7, d7, d17
     210: 1e7a0b51     	fmul	d17, d26, d26
     214: 1e7128e7     	fadd	d7, d7, d17
     218: 1e7b0b71     	fmul	d17, d27, d27
     21c: 1e7128e7     	fadd	d7, d7, d17
     220: 1e7c0b91     	fmul	d17, d28, d28
     224: 1e7128e7     	fadd	d7, d7, d17
     228: 1e7d0bb1     	fmul	d17, d29, d29
     22c: 1e7128e7     	fadd	d7, d7, d17
     230: 1e7e0bd1     	fmul	d17, d30, d30
     234: 1e7128e7     	fadd	d7, d7, d17
     238: 1e7f0bf1     	fmul	d17, d31, d31
     23c: 1e7128e7     	fadd	d7, d7, d17
     240: 1e600811     	fmul	d17, d0, d0
     244: 1e7128e7     	fadd	d7, d7, d17
     248: 1e610831     	fmul	d17, d1, d1
     24c: 1e7128e7     	fadd	d7, d7, d17
     250: 1e620851     	fmul	d17, d2, d2
     254: 1e7128e7     	fadd	d7, d7, d17
     258: 1e630871     	fmul	d17, d3, d3
     25c: 1e7128e0     	fadd	d0, d7, d17
     260: 4e083c0a     	mov.d	x10, v0[0]
     264: 924c294a     	and	x10, x10, #0x7ff0000000000000
     268: d2effe0b     	mov	x11, #9218868437227405312
     26c: eb0b015f     	cmp	x10, x11
     270: 5400d420     	b.eq	0x1cf4 <_mech_compact_numeric_5+0x1cf4>
     274: f100793f     	cmp	x9, #30
     278: 5400d3e2     	b.hs	0x1cf4 <_mech_compact_numeric_5+0x1cf4>
     27c: d10004a9     	sub	x9, x5, #1
     280: fc697914     	ldr	d20, [x8, x9, lsl #3]
     284: 9103c100     	add	x0, x8, #240
     288: fc697815     	ldr	d21, [x0, x9, lsl #3]
     28c: 1e604293     	fmov	d19, d20
     290: 6e1806b3     	mov.d	v19[1], v21[0]
     294: 1e61c011     	fsqrt	d17, d0
     298: 4e080620     	dup.2d	v0, v17[0]
     29c: 6e60fe74     	fdiv.2d	v20, v19, v0
     2a0: fc2978f4     	str	d20, [x7, x9, lsl #3]
     2a4: 5e180697     	mov	d23, v20[1]
     2a8: 9103c0e0     	add	x0, x7, #240
     2ac: fc297817     	str	d23, [x0, x9, lsl #3]
     2b0: 3d80a7f7     	str	q23, [sp, #656]
     2b4: 91078100     	add	x0, x8, #480
     2b8: fc697817     	ldr	d23, [x0, x9, lsl #3]
     2bc: 910b4100     	add	x0, x8, #720
     2c0: fc697818     	ldr	d24, [x0, x9, lsl #3]
     2c4: 1e6042f5     	fmov	d21, d23
     2c8: 6e180715     	mov.d	v21[1], v24[0]
     2cc: 6e60feb6     	fdiv.2d	v22, v21, v0
     2d0: 910780e0     	add	x0, x7, #480
     2d4: fc297816     	str	d22, [x0, x9, lsl #3]
     2d8: 5e1806d9     	mov	d25, v22[1]
     2dc: 910b40e0     	add	x0, x7, #720
     2e0: fc297819     	str	d25, [x0, x9, lsl #3]
     2e4: 3d80a3f9     	str	q25, [sp, #640]
     2e8: 910f0100     	add	x0, x8, #960
     2ec: fc697819     	ldr	d25, [x0, x9, lsl #3]
     2f0: 9112c100     	add	x0, x8, #1200
     2f4: fc69781a     	ldr	d26, [x0, x9, lsl #3]
     2f8: 1e604337     	fmov	d23, d25
     2fc: 6e180757     	mov.d	v23[1], v26[0]
     300: 6e60fef8     	fdiv.2d	v24, v23, v0
     304: 910f00e0     	add	x0, x7, #960
     308: fc297818     	str	d24, [x0, x9, lsl #3]
     30c: 5e18071b     	mov	d27, v24[1]
     310: 9112c0e0     	add	x0, x7, #1200
     314: fc29781b     	str	d27, [x0, x9, lsl #3]
     318: 3d809ffb     	str	q27, [sp, #624]
     31c: 91168100     	add	x0, x8, #1440
     320: fc69781b     	ldr	d27, [x0, x9, lsl #3]
     324: 911a4100     	add	x0, x8, #1680
     328: fc69781c     	ldr	d28, [x0, x9, lsl #3]
     32c: 1e604379     	fmov	d25, d27
     330: 6e180799     	mov.d	v25[1], v28[0]
     334: 6e60ff3a     	fdiv.2d	v26, v25, v0
     338: 911680e0     	add	x0, x7, #1440
     33c: fc29781a     	str	d26, [x0, x9, lsl #3]
     340: 5e180743     	mov	d3, v26[1]
     344: 911a40e0     	add	x0, x7, #1680
     348: fc297803     	str	d3, [x0, x9, lsl #3]
     34c: 3d809be3     	str	q3, [sp, #608]
     350: 911e0100     	add	x0, x8, #1920
     354: fc69781d     	ldr	d29, [x0, x9, lsl #3]
     358: 9121c100     	add	x0, x8, #2160
     35c: fc69781e     	ldr	d30, [x0, x9, lsl #3]
     360: 1e6043bb     	fmov	d27, d29
     364: 6e1807db     	mov.d	v27[1], v30[0]
     368: 6e60ff7c     	fdiv.2d	v28, v27, v0
     36c: 911e00e0     	add	x0, x7, #1920
     370: fc29781c     	str	d28, [x0, x9, lsl #3]
     374: 5e18079f     	mov	d31, v28[1]
     378: 9121c0e0     	add	x0, x7, #2160
     37c: fc29781f     	str	d31, [x0, x9, lsl #3]
     380: 3d8097ff     	str	q31, [sp, #592]
     384: 91258100     	add	x0, x8, #2400
     388: fc69781f     	ldr	d31, [x0, x9, lsl #3]
     38c: 91294100     	add	x0, x8, #2640
     390: fc697801     	ldr	d1, [x0, x9, lsl #3]
     394: 1e6043fd     	fmov	d29, d31
     398: 6e18043d     	mov.d	v29[1], v1[0]
     39c: 6e60ffbe     	fdiv.2d	v30, v29, v0
     3a0: 912580e0     	add	x0, x7, #2400
     3a4: fc29781e     	str	d30, [x0, x9, lsl #3]
     3a8: 5e1807db     	mov	d27, v30[1]
     3ac: 3d8093fb     	str	q27, [sp, #576]
     3b0: 912940e0     	add	x0, x7, #2640
     3b4: fc29781b     	str	d27, [x0, x9, lsl #3]
     3b8: 912d0100     	add	x0, x8, #2880
     3bc: fc697801     	ldr	d1, [x0, x9, lsl #3]
     3c0: 9130c100     	add	x0, x8, #3120
     3c4: fc697802     	ldr	d2, [x0, x9, lsl #3]
     3c8: 1e60403f     	fmov	d31, d1
     3cc: 6e18045f     	mov.d	v31[1], v2[0]
     3d0: 6e60ffe7     	fdiv.2d	v7, v31, v0
     3d4: 912d00e0     	add	x0, x7, #2880
     3d8: fc297807     	str	d7, [x0, x9, lsl #3]
     3dc: 5e1804fd     	mov	d29, v7[1]
     3e0: 3d808ffd     	str	q29, [sp, #560]
     3e4: 9130c0e0     	add	x0, x7, #3120
     3e8: fc29781d     	str	d29, [x0, x9, lsl #3]
     3ec: 91348100     	add	x0, x8, #3360
     3f0: fc697801     	ldr	d1, [x0, x9, lsl #3]
     3f4: 91384100     	add	x0, x8, #3600
     3f8: fc697802     	ldr	d2, [x0, x9, lsl #3]
     3fc: 1e604021     	fmov	d1, d1
     400: 6e180441     	mov.d	v1[1], v2[0]
     404: 6e60fc25     	fdiv.2d	v5, v1, v0
     408: 913480e0     	add	x0, x7, #3360
     40c: fc297805     	str	d5, [x0, x9, lsl #3]
     410: 5e1804a6     	mov	d6, v5[1]
     414: 3d808be6     	str	q6, [sp, #544]
     418: 913840e0     	add	x0, x7, #3600
     41c: fc297806     	str	d6, [x0, x9, lsl #3]
     420: 913c0100     	add	x0, x8, #3840
     424: fc697801     	ldr	d1, [x0, x9, lsl #3]
     428: 913fc100     	add	x0, x8, #4080
     42c: fc697802     	ldr	d2, [x0, x9, lsl #3]
     430: 1e604021     	fmov	d1, d1
     434: 6e180441     	mov.d	v1[1], v2[0]
     438: 6e60fc23     	fdiv.2d	v3, v1, v0
     43c: 913c00e0     	add	x0, x7, #3840
     440: fc297803     	str	d3, [x0, x9, lsl #3]
     444: 5e180464     	mov	d4, v3[1]
     448: 3d8087e4     	str	q4, [sp, #528]
     44c: 913fc0e0     	add	x0, x7, #4080
     450: fc297804     	str	d4, [x0, x9, lsl #3]
     454: d2821c00     	mov	x0, #4320
     458: 8b000100     	add	x0, x8, x0
     45c: fc697801     	ldr	d1, [x0, x9, lsl #3]
     460: d2823a00     	mov	x0, #4560
     464: 8b000100     	add	x0, x8, x0
     468: fc697802     	ldr	d2, [x0, x9, lsl #3]
     46c: 1e604021     	fmov	d1, d1
     470: 6e180441     	mov.d	v1[1], v2[0]
     474: 6e60fc28     	fdiv.2d	v8, v1, v0
     478: d2821c00     	mov	x0, #4320
     47c: 8b0000e0     	add	x0, x7, x0
     480: fc297808     	str	d8, [x0, x9, lsl #3]
     484: 5e180502     	mov	d2, v8[1]
     488: 3d807fe2     	str	q2, [sp, #496]
     48c: d2823a00     	mov	x0, #4560
     490: 8b0000e0     	add	x0, x7, x0
     494: fc297802     	str	d2, [x0, x9, lsl #3]
     498: 4f00e402     	movi.16b	v2, #0
     49c: d2effe00     	mov	x0, #9218868437227405312
     4a0: 4e080c00     	dup.2d	v0, x0
     4a4: 4e201e84     	and.16b	v4, v20, v0
     4a8: 6ee08c84     	cmeq.2d	v4, v4, v0
     4ac: 4ea41c42     	orr.16b	v2, v2, v4
     4b0: 4e201ec4     	and.16b	v4, v22, v0
     4b4: 6ee08c84     	cmeq.2d	v4, v4, v0
     4b8: 4ea41c42     	orr.16b	v2, v2, v4
     4bc: 4e201f04     	and.16b	v4, v24, v0
     4c0: 6ee08c84     	cmeq.2d	v4, v4, v0
     4c4: 4ea41c42     	orr.16b	v2, v2, v4
     4c8: 4e201f44     	and.16b	v4, v26, v0
     4cc: 6ee08c84     	cmeq.2d	v4, v4, v0
     4d0: 4ea41c42     	orr.16b	v2, v2, v4
     4d4: 4e201f84     	and.16b	v4, v28, v0
     4d8: 6ee08c84     	cmeq.2d	v4, v4, v0
     4dc: 4ea41c42     	orr.16b	v2, v2, v4
     4e0: 4e201fc4     	and.16b	v4, v30, v0
     4e4: 6ee08c84     	cmeq.2d	v4, v4, v0
     4e8: 4ea41c42     	orr.16b	v2, v2, v4
     4ec: 4e201ce4     	and.16b	v4, v7, v0
     4f0: 6ee08c84     	cmeq.2d	v4, v4, v0
     4f4: 4ea41c42     	orr.16b	v2, v2, v4
     4f8: 4e201ca4     	and.16b	v4, v5, v0
     4fc: 6ee08c84     	cmeq.2d	v4, v4, v0
     500: 4ea41c42     	orr.16b	v2, v2, v4
     504: 4e201c64     	and.16b	v4, v3, v0
     508: 6ee08c84     	cmeq.2d	v4, v4, v0
     50c: 4ea41c42     	orr.16b	v2, v2, v4
     510: 4e201d04     	and.16b	v4, v8, v0
     514: 3d8083e8     	str	q8, [sp, #512]
     518: 6ee08c80     	cmeq.2d	v0, v4, v0
     51c: 4ea01c40     	orr.16b	v0, v2, v0
     520: 6ea0a400     	umaxp.4s	v0, v0, v0
     524: 4e083c00     	mov.d	x0, v0[0]
     528: b500be60     	cbnz	x0, 0x1cf4 <_mech_compact_numeric_5+0x1cf4>
     52c: 4e083e20     	mov.d	x0, v17[0]
     530: 924c2800     	and	x0, x0, #0x7ff0000000000000
     534: d2effe0a     	mov	x10, #9218868437227405312
     538: eb0a001f     	cmp	x0, x10
     53c: 5400bdc0     	b.eq	0x1cf4 <_mech_compact_numeric_5+0x1cf4>
     540: d2801e00     	mov	x0, #240
     544: d10004aa     	sub	x10, x5, #1
     548: 9b00194b     	madd	x11, x10, x0, x6
     54c: fc297971     	str	d17, [x11, x9, lsl #3]
     550: f10078bf     	cmp	x5, #30
     554: 9a9f27e9     	cset	x9, lo
     558: d280000c     	mov	x12, #0
     55c: f10078bf     	cmp	x5, #30
     560: 54003382     	b.hs	0xbd0 <_mech_compact_numeric_5+0xbd0>
     564: d280000c     	mov	x12, #0
     568: aa0503ea     	mov	x10, x5
     56c: f1006d5f     	cmp	x10, #27
     570: 54006343     	b.lo	0x11d8 <_mech_compact_numeric_5+0x11d8>
     574: f100755f     	cmp	x10, #29
     578: 540033e3     	b.lo	0xbf4 <_mech_compact_numeric_5+0xbf4>
     57c: f100795f     	cmp	x10, #30
     580: 54003282     	b.hs	0xbd0 <_mech_compact_numeric_5+0xbd0>
     584: fc6a790d     	ldr	d13, [x8, x10, lsl #3]
     588: 9103c100     	add	x0, x8, #240
     58c: fc6a7800     	ldr	d0, [x0, x10, lsl #3]
     590: 91078100     	add	x0, x8, #480
     594: fc6a7802     	ldr	d2, [x0, x10, lsl #3]
     598: 910b4100     	add	x0, x8, #720
     59c: fc6a7804     	ldr	d4, [x0, x10, lsl #3]
     5a0: 910f0100     	add	x0, x8, #960
     5a4: fc6a7806     	ldr	d6, [x0, x10, lsl #3]
     5a8: 9112c100     	add	x0, x8, #1200
     5ac: fc6a7811     	ldr	d17, [x0, x10, lsl #3]
     5b0: 91168100     	add	x0, x8, #1440
     5b4: fc6a7812     	ldr	d18, [x0, x10, lsl #3]
     5b8: 911a4100     	add	x0, x8, #1680
     5bc: fc6a7813     	ldr	d19, [x0, x10, lsl #3]
     5c0: 911e0100     	add	x0, x8, #1920
     5c4: fc6a7815     	ldr	d21, [x0, x10, lsl #3]
     5c8: 9121c100     	add	x0, x8, #2160
     5cc: fc6a7817     	ldr	d23, [x0, x10, lsl #3]
     5d0: 91258100     	add	x0, x8, #2400
     5d4: fc6a7819     	ldr	d25, [x0, x10, lsl #3]
     5d8: 91294100     	add	x0, x8, #2640
     5dc: fc6a781d     	ldr	d29, [x0, x10, lsl #3]
     5e0: 912d0100     	add	x0, x8, #2880
     5e4: fc6a781f     	ldr	d31, [x0, x10, lsl #3]
     5e8: 9130c100     	add	x0, x8, #3120
     5ec: fc6a7808     	ldr	d8, [x0, x10, lsl #3]
     5f0: 91348100     	add	x0, x8, #3360
     5f4: fc6a7809     	ldr	d9, [x0, x10, lsl #3]
     5f8: 91384100     	add	x0, x8, #3600
     5fc: fc6a780a     	ldr	d10, [x0, x10, lsl #3]
     600: 913c0100     	add	x0, x8, #3840
     604: fc6a780b     	ldr	d11, [x0, x10, lsl #3]
     608: 913fc100     	add	x0, x8, #4080
     60c: fc6a780c     	ldr	d12, [x0, x10, lsl #3]
     610: d2821c00     	mov	x0, #4320
     614: 8b000100     	add	x0, x8, x0
     618: fc6a780e     	ldr	d14, [x0, x10, lsl #3]
     61c: d2823a00     	mov	x0, #4560
     620: 8b000100     	add	x0, x8, x0
     624: fc6a780f     	ldr	d15, [x0, x10, lsl #3]
     628: 1e6d0a9b     	fmul	d27, d20, d13
     62c: 0f00040d     	movi.2s	v13, #0
     630: 1e7b29bb     	fadd	d27, d13, d27
     634: 3dc0a7ed     	ldr	q13, [sp, #656]
     638: 1e6009a0     	fmul	d0, d13, d0
     63c: 1e602b60     	fadd	d0, d27, d0
     640: 1e620ac2     	fmul	d2, d22, d2
     644: 1e622800     	fadd	d0, d0, d2
     648: 3dc0a3e2     	ldr	q2, [sp, #640]
     64c: 1e640844     	fmul	d4, d2, d4
     650: 1e642800     	fadd	d0, d0, d4
     654: 1e660b02     	fmul	d2, d24, d6
     658: 1e622800     	fadd	d0, d0, d2
     65c: 3dc09ffb     	ldr	q27, [sp, #624]
     660: 1e710b62     	fmul	d2, d27, d17
     664: 1e622800     	fadd	d0, d0, d2
     668: 1e720b42     	fmul	d2, d26, d18
     66c: 1e622800     	fadd	d0, d0, d2
     670: 3dc09be2     	ldr	q2, [sp, #608]
     674: 1e730844     	fmul	d4, d2, d19
     678: 1e642800     	fadd	d0, d0, d4
     67c: 1e750b82     	fmul	d2, d28, d21
     680: 1e622800     	fadd	d0, d0, d2
     684: 3dc097e2     	ldr	q2, [sp, #592]
     688: 1e770844     	fmul	d4, d2, d23
     68c: 1e642800     	fadd	d0, d0, d4
     690: 1e790bc2     	fmul	d2, d30, d25
     694: 1e622800     	fadd	d0, d0, d2
     698: 3dc093fb     	ldr	q27, [sp, #576]
     69c: 1e7d0b62     	fmul	d2, d27, d29
     6a0: 1e622800     	fadd	d0, d0, d2
     6a4: 1e7f08e2     	fmul	d2, d7, d31
     6a8: 1e622800     	fadd	d0, d0, d2
     6ac: 3dc08ffd     	ldr	q29, [sp, #560]
     6b0: 1e680ba2     	fmul	d2, d29, d8
     6b4: 1e622800     	fadd	d0, d0, d2
     6b8: 1e6908a2     	fmul	d2, d5, d9
     6bc: 1e622800     	fadd	d0, d0, d2
     6c0: 3dc08be6     	ldr	q6, [sp, #544]
     6c4: 1e6a08c2     	fmul	d2, d6, d10
     6c8: 1e622800     	fadd	d0, d0, d2
     6cc: 1e6b0862     	fmul	d2, d3, d11
     6d0: 1e622800     	fadd	d0, d0, d2
     6d4: 3dc087e4     	ldr	q4, [sp, #528]
     6d8: 1e6c0882     	fmul	d2, d4, d12
     6dc: 1e622800     	fadd	d0, d0, d2
     6e0: 3dc083fb     	ldr	q27, [sp, #512]
     6e4: 1e6e0b62     	fmul	d2, d27, d14
     6e8: 1e622800     	fadd	d0, d0, d2
     6ec: 3dc07fe2     	ldr	q2, [sp, #496]
     6f0: 1e6f0842     	fmul	d2, d2, d15
     6f4: 1e622811     	fadd	d17, d0, d2
     6f8: fc2a7971     	str	d17, [x11, x10, lsl #3]
     6fc: eb05015f     	cmp	x10, x5
     700: 540010c0     	b.eq	0x918 <_mech_compact_numeric_5+0x918>
     704: fc6a7900     	ldr	d0, [x8, x10, lsl #3]
     708: 1e710a82     	fmul	d2, d20, d17
     70c: 1e623800     	fsub	d0, d0, d2
     710: fc2a79c0     	str	d0, [x14, x10, lsl #3]
     714: 9103c100     	add	x0, x8, #240
     718: fc6a7802     	ldr	d2, [x0, x10, lsl #3]
     71c: 3dc0a7f7     	ldr	q23, [sp, #656]
     720: 1e710ae0     	fmul	d0, d23, d17
     724: 1e603840     	fsub	d0, d2, d0
     728: 9103c1c0     	add	x0, x14, #240
     72c: fc2a7800     	str	d0, [x0, x10, lsl #3]
     730: 91078100     	add	x0, x8, #480
     734: fc6a7802     	ldr	d2, [x0, x10, lsl #3]
     738: 1e710ac4     	fmul	d4, d22, d17
     73c: 1e643842     	fsub	d2, d2, d4
     740: 910781cb     	add	x11, x14, #480
     744: fc2a7962     	str	d2, [x11, x10, lsl #3]
     748: 910b410b     	add	x11, x8, #720
     74c: fc6a7964     	ldr	d4, [x11, x10, lsl #3]
     750: 3dc0a3f9     	ldr	q25, [sp, #640]
     754: 1e710b22     	fmul	d2, d25, d17
     758: 1e623882     	fsub	d2, d4, d2
     75c: 910b41cb     	add	x11, x14, #720
     760: fc2a7962     	str	d2, [x11, x10, lsl #3]
     764: 910f010b     	add	x11, x8, #960
     768: fc6a7964     	ldr	d4, [x11, x10, lsl #3]
     76c: 1e710b06     	fmul	d6, d24, d17
     770: 1e663884     	fsub	d4, d4, d6
     774: 910f01cb     	add	x11, x14, #960
     778: fc2a7964     	str	d4, [x11, x10, lsl #3]
     77c: 9112c10b     	add	x11, x8, #1200
     780: fc6a7966     	ldr	d6, [x11, x10, lsl #3]
     784: 3dc09ffb     	ldr	q27, [sp, #624]
     788: 1e710b64     	fmul	d4, d27, d17
     78c: 1e6438c4     	fsub	d4, d6, d4
     790: 9112c1cb     	add	x11, x14, #1200
     794: fc2a7964     	str	d4, [x11, x10, lsl #3]
     798: 9116810b     	add	x11, x8, #1440
     79c: fc6a7966     	ldr	d6, [x11, x10, lsl #3]
     7a0: 1e710b52     	fmul	d18, d26, d17
     7a4: 1e7238c6     	fsub	d6, d6, d18
     7a8: 911681cb     	add	x11, x14, #1440
     7ac: fc2a7966     	str	d6, [x11, x10, lsl #3]
     7b0: 911a410b     	add	x11, x8, #1680
     7b4: fc6a7972     	ldr	d18, [x11, x10, lsl #3]
     7b8: 3dc09be1     	ldr	q1, [sp, #608]
     7bc: 1e710826     	fmul	d6, d1, d17
     7c0: 1e663a46     	fsub	d6, d18, d6
     7c4: 911a41cb     	add	x11, x14, #1680
     7c8: fc2a7966     	str	d6, [x11, x10, lsl #3]
     7cc: 911e010b     	add	x11, x8, #1920
     7d0: fc6a7972     	ldr	d18, [x11, x10, lsl #3]
     7d4: 1e710b93     	fmul	d19, d28, d17
     7d8: 1e733a52     	fsub	d18, d18, d19
     7dc: 911e01cb     	add	x11, x14, #1920
     7e0: fc2a7972     	str	d18, [x11, x10, lsl #3]
     7e4: 9121c10b     	add	x11, x8, #2160
     7e8: fc6a7972     	ldr	d18, [x11, x10, lsl #3]
     7ec: 3dc097ff     	ldr	q31, [sp, #592]
     7f0: 1e710bf3     	fmul	d19, d31, d17
     7f4: 1e733a52     	fsub	d18, d18, d19
     7f8: 9121c1cb     	add	x11, x14, #2160
     7fc: fc2a7972     	str	d18, [x11, x10, lsl #3]
     800: 9125810b     	add	x11, x8, #2400
     804: fc6a7972     	ldr	d18, [x11, x10, lsl #3]
     808: 1e710bd3     	fmul	d19, d30, d17
     80c: 1e733a52     	fsub	d18, d18, d19
     810: 912581cb     	add	x11, x14, #2400
     814: fc2a7972     	str	d18, [x11, x10, lsl #3]
     818: 9129410b     	add	x11, x8, #2640
     81c: fc6a7972     	ldr	d18, [x11, x10, lsl #3]
     820: 3dc093fb     	ldr	q27, [sp, #576]
     824: 1e710b73     	fmul	d19, d27, d17
     828: 1e733a52     	fsub	d18, d18, d19
     82c: 912941cb     	add	x11, x14, #2640
     830: fc2a7972     	str	d18, [x11, x10, lsl #3]
     834: 912d010b     	add	x11, x8, #2880
     838: fc6a7972     	ldr	d18, [x11, x10, lsl #3]
     83c: 1e7108f3     	fmul	d19, d7, d17
     840: 1e733a52     	fsub	d18, d18, d19
     844: 912d01cb     	add	x11, x14, #2880
     848: fc2a7972     	str	d18, [x11, x10, lsl #3]
     84c: 9130c10b     	add	x11, x8, #3120
     850: fc6a7972     	ldr	d18, [x11, x10, lsl #3]
     854: 1e710bb3     	fmul	d19, d29, d17
     858: 1e733a52     	fsub	d18, d18, d19
     85c: 9130c1cd     	add	x13, x14, #3120
     860: fc2a79b2     	str	d18, [x13, x10, lsl #3]
     864: 9134810d     	add	x13, x8, #3360
     868: fc6a79b2     	ldr	d18, [x13, x10, lsl #3]
     86c: 1e7108b3     	fmul	d19, d5, d17
     870: 1e733a52     	fsub	d18, d18, d19
     874: 913481cd     	add	x13, x14, #3360
     878: fc2a79b2     	str	d18, [x13, x10, lsl #3]
     87c: 9138410d     	add	x13, x8, #3600
     880: fc6a79b2     	ldr	d18, [x13, x10, lsl #3]
     884: 3dc08be6     	ldr	q6, [sp, #544]
     888: 1e7108d3     	fmul	d19, d6, d17
     88c: 1e733a52     	fsub	d18, d18, d19
     890: 913841cf     	add	x15, x14, #3600
     894: fc2a79f2     	str	d18, [x15, x10, lsl #3]
     898: 913c010f     	add	x15, x8, #3840
     89c: fc6a79f2     	ldr	d18, [x15, x10, lsl #3]
     8a0: 1e710873     	fmul	d19, d3, d17
     8a4: 1e733a52     	fsub	d18, d18, d19
     8a8: 913c01cf     	add	x15, x14, #3840
     8ac: fc2a79f2     	str	d18, [x15, x10, lsl #3]
     8b0: 913fc10f     	add	x15, x8, #4080
     8b4: fc6a79f2     	ldr	d18, [x15, x10, lsl #3]
     8b8: 3dc087e4     	ldr	q4, [sp, #528]
     8bc: 1e710893     	fmul	d19, d4, d17
     8c0: 1e733a52     	fsub	d18, d18, d19
     8c4: 913fc1c0     	add	x0, x14, #4080
     8c8: fc2a7812     	str	d18, [x0, x10, lsl #3]
     8cc: d2821c0f     	mov	x15, #4320
     8d0: 8b0f0100     	add	x0, x8, x15
     8d4: fc6a7813     	ldr	d19, [x0, x10, lsl #3]
     8d8: 3dc083e8     	ldr	q8, [sp, #512]
     8dc: 1e710912     	fmul	d18, d8, d17
     8e0: 1e723a72     	fsub	d18, d19, d18
     8e4: d2821c00     	mov	x0, #4320
     8e8: 8b0001c0     	add	x0, x14, x0
     8ec: fc2a7812     	str	d18, [x0, x10, lsl #3]
     8f0: d2823a00     	mov	x0, #4560
     8f4: 8b000100     	add	x0, x8, x0
     8f8: fc6a7814     	ldr	d20, [x0, x10, lsl #3]
     8fc: 3dc07fe2     	ldr	q2, [sp, #496]
     900: 1e710852     	fmul	d18, d2, d17
     904: 1e723a92     	fsub	d18, d20, d18
     908: d2823a00     	mov	x0, #4560
     90c: 8b0001c0     	add	x0, x14, x0
     910: fc2a7812     	str	d18, [x0, x10, lsl #3]
     914: 140000af     	b	0xbd0 <_mech_compact_numeric_5+0xbd0>
     918: fc6a7915     	ldr	d21, [x8, x10, lsl #3]
     91c: 1e710a94     	fmul	d20, d20, d17
     920: 1e743ab4     	fsub	d20, d21, d20
     924: fc2a79d4     	str	d20, [x14, x10, lsl #3]
     928: 9103c100     	add	x0, x8, #240
     92c: fc6a7817     	ldr	d23, [x0, x10, lsl #3]
     930: 3dc0a7f5     	ldr	q21, [sp, #656]
     934: 1e710ab5     	fmul	d21, d21, d17
     938: 1e753af5     	fsub	d21, d23, d21
     93c: 9103c1c0     	add	x0, x14, #240
     940: fc2a7815     	str	d21, [x0, x10, lsl #3]
     944: 91078100     	add	x0, x8, #480
     948: fc6a7817     	ldr	d23, [x0, x10, lsl #3]
     94c: 1e710ad6     	fmul	d22, d22, d17
     950: 1e763af6     	fsub	d22, d23, d22
     954: 910781c0     	add	x0, x14, #480
     958: fc2a7816     	str	d22, [x0, x10, lsl #3]
     95c: 910b4100     	add	x0, x8, #720
     960: fc6a7819     	ldr	d25, [x0, x10, lsl #3]
     964: 3dc0a3e0     	ldr	q0, [sp, #640]
     968: 1e710817     	fmul	d23, d0, d17
     96c: 1e773b37     	fsub	d23, d25, d23
     970: 910b41c0     	add	x0, x14, #720
     974: fc2a7817     	str	d23, [x0, x10, lsl #3]
     978: 910f0100     	add	x0, x8, #960
     97c: fc6a7819     	ldr	d25, [x0, x10, lsl #3]
     980: 1e710b18     	fmul	d24, d24, d17
     984: 1e783b38     	fsub	d24, d25, d24
     988: 910f01c0     	add	x0, x14, #960
     98c: fc2a7818     	str	d24, [x0, x10, lsl #3]
     990: 9112c100     	add	x0, x8, #1200
     994: fc6a781b     	ldr	d27, [x0, x10, lsl #3]
     998: 3dc09fe0     	ldr	q0, [sp, #624]
     99c: 1e710819     	fmul	d25, d0, d17
     9a0: 1e793b79     	fsub	d25, d27, d25
     9a4: 9112c1c0     	add	x0, x14, #1200
     9a8: fc2a7819     	str	d25, [x0, x10, lsl #3]
     9ac: 91168100     	add	x0, x8, #1440
     9b0: fc6a781b     	ldr	d27, [x0, x10, lsl #3]
     9b4: 1e710b5a     	fmul	d26, d26, d17
     9b8: 1e7a3b7a     	fsub	d26, d27, d26
     9bc: 911681c0     	add	x0, x14, #1440
     9c0: fc2a781a     	str	d26, [x0, x10, lsl #3]
     9c4: 911a4100     	add	x0, x8, #1680
     9c8: fc6a781d     	ldr	d29, [x0, x10, lsl #3]
     9cc: 3dc09be1     	ldr	q1, [sp, #608]
     9d0: 1e71083b     	fmul	d27, d1, d17
     9d4: 1e7b3bbb     	fsub	d27, d29, d27
     9d8: 911a41c0     	add	x0, x14, #1680
     9dc: fc2a781b     	str	d27, [x0, x10, lsl #3]
     9e0: 911e0100     	add	x0, x8, #1920
     9e4: fc6a781d     	ldr	d29, [x0, x10, lsl #3]
     9e8: 1e710b9c     	fmul	d28, d28, d17
     9ec: 1e7c3bbc     	fsub	d28, d29, d28
     9f0: 911e01c0     	add	x0, x14, #1920
     9f4: fc2a781c     	str	d28, [x0, x10, lsl #3]
     9f8: 9121c100     	add	x0, x8, #2160
     9fc: fc6a781f     	ldr	d31, [x0, x10, lsl #3]
     a00: 3dc097e0     	ldr	q0, [sp, #592]
     a04: 1e71081d     	fmul	d29, d0, d17
     a08: 1e7d3bfd     	fsub	d29, d31, d29
     a0c: 9121c1c0     	add	x0, x14, #2160
     a10: fc2a781d     	str	d29, [x0, x10, lsl #3]
     a14: 91258100     	add	x0, x8, #2400
     a18: fc6a781f     	ldr	d31, [x0, x10, lsl #3]
     a1c: 1e710bde     	fmul	d30, d30, d17
     a20: 1e7e3bfe     	fsub	d30, d31, d30
     a24: 912581c0     	add	x0, x14, #2400
     a28: fc2a781e     	str	d30, [x0, x10, lsl #3]
     a2c: 91294100     	add	x0, x8, #2640
     a30: fc6a7800     	ldr	d0, [x0, x10, lsl #3]
     a34: 3dc093f0     	ldr	q16, [sp, #576]
     a38: 1e710a1f     	fmul	d31, d16, d17
     a3c: 1e7f381f     	fsub	d31, d0, d31
     a40: 912941c0     	add	x0, x14, #2640
     a44: fc2a781f     	str	d31, [x0, x10, lsl #3]
     a48: 912d0100     	add	x0, x8, #2880
     a4c: fc6a7800     	ldr	d0, [x0, x10, lsl #3]
     a50: 1e7108e2     	fmul	d2, d7, d17
     a54: 1e623800     	fsub	d0, d0, d2
     a58: 912d01c0     	add	x0, x14, #2880
     a5c: fc2a7800     	str	d0, [x0, x10, lsl #3]
     a60: 9130c100     	add	x0, x8, #3120
     a64: fc6a7802     	ldr	d2, [x0, x10, lsl #3]
     a68: 3dc08ff0     	ldr	q16, [sp, #560]
     a6c: 1e710a04     	fmul	d4, d16, d17
     a70: 1e643842     	fsub	d2, d2, d4
     a74: 9130c1c0     	add	x0, x14, #3120
     a78: fc2a7802     	str	d2, [x0, x10, lsl #3]
     a7c: 91348100     	add	x0, x8, #3360
     a80: fc6a7804     	ldr	d4, [x0, x10, lsl #3]
     a84: 1e7108a5     	fmul	d5, d5, d17
     a88: 1e653884     	fsub	d4, d4, d5
     a8c: 913481c0     	add	x0, x14, #3360
     a90: fc2a7804     	str	d4, [x0, x10, lsl #3]
     a94: 91384100     	add	x0, x8, #3600
     a98: fc6a7805     	ldr	d5, [x0, x10, lsl #3]
     a9c: 1e7108c6     	fmul	d6, d6, d17
     aa0: 1e6638a5     	fsub	d5, d5, d6
     aa4: 913841c0     	add	x0, x14, #3600
     aa8: fc2a7805     	str	d5, [x0, x10, lsl #3]
     aac: 913c0100     	add	x0, x8, #3840
     ab0: fc6a7806     	ldr	d6, [x0, x10, lsl #3]
     ab4: 1e710863     	fmul	d3, d3, d17
     ab8: 1e6338c3     	fsub	d3, d6, d3
     abc: 913c01c0     	add	x0, x14, #3840
     ac0: fc2a7803     	str	d3, [x0, x10, lsl #3]
     ac4: 913fc100     	add	x0, x8, #4080
     ac8: fc6a7806     	ldr	d6, [x0, x10, lsl #3]
     acc: 3dc087e1     	ldr	q1, [sp, #528]
     ad0: 1e710827     	fmul	d7, d1, d17
     ad4: 1e6738c6     	fsub	d6, d6, d7
     ad8: 913fc1c0     	add	x0, x14, #4080
     adc: fc2a7806     	str	d6, [x0, x10, lsl #3]
     ae0: d2821c00     	mov	x0, #4320
     ae4: 8b000100     	add	x0, x8, x0
     ae8: fc6a7807     	ldr	d7, [x0, x10, lsl #3]
     aec: 3dc083e8     	ldr	q8, [sp, #512]
     af0: 1e710901     	fmul	d1, d8, d17
     af4: 1e6138e1     	fsub	d1, d7, d1
     af8: d2821c00     	mov	x0, #4320
     afc: 8b0001c0     	add	x0, x14, x0
     b00: fc2a7801     	str	d1, [x0, x10, lsl #3]
     b04: d2823a00     	mov	x0, #4560
     b08: 8b000100     	add	x0, x8, x0
     b0c: fc6a7807     	ldr	d7, [x0, x10, lsl #3]
     b10: 3dc07ff0     	ldr	q16, [sp, #496]
     b14: 1e710a10     	fmul	d16, d16, d17
     b18: 1e7038e7     	fsub	d7, d7, d16
     b1c: d2823a00     	mov	x0, #4560
     b20: 8b0001c0     	add	x0, x14, x0
     b24: fc2a7807     	str	d7, [x0, x10, lsl #3]
     b28: 910004ac     	add	x12, x5, #1
     b2c: 1e740a90     	fmul	d16, d20, d20
     b30: 0f000411     	movi.2s	v17, #0
     b34: 1e702a30     	fadd	d16, d17, d16
     b38: 1e750ab1     	fmul	d17, d21, d21
     b3c: 1e712a10     	fadd	d16, d16, d17
     b40: 1e760ad1     	fmul	d17, d22, d22
     b44: 1e712a10     	fadd	d16, d16, d17
     b48: 1e770af1     	fmul	d17, d23, d23
     b4c: 1e712a10     	fadd	d16, d16, d17
     b50: 1e780b11     	fmul	d17, d24, d24
     b54: 1e712a10     	fadd	d16, d16, d17
     b58: 1e790b31     	fmul	d17, d25, d25
     b5c: 1e712a10     	fadd	d16, d16, d17
     b60: 1e7a0b51     	fmul	d17, d26, d26
     b64: 1e712a10     	fadd	d16, d16, d17
     b68: 1e7b0b71     	fmul	d17, d27, d27
     b6c: 1e712a10     	fadd	d16, d16, d17
     b70: 1e7c0b91     	fmul	d17, d28, d28
     b74: 1e712a10     	fadd	d16, d16, d17
     b78: 1e7d0bb1     	fmul	d17, d29, d29
     b7c: 1e712a10     	fadd	d16, d16, d17
     b80: 1e7e0bd1     	fmul	d17, d30, d30
     b84: 1e712a10     	fadd	d16, d16, d17
     b88: 1e7f0bf1     	fmul	d17, d31, d31
     b8c: 1e712a10     	fadd	d16, d16, d17
     b90: 1e600800     	fmul	d0, d0, d0
     b94: 1e602a00     	fadd	d0, d16, d0
     b98: 1e620842     	fmul	d2, d2, d2
     b9c: 1e622800     	fadd	d0, d0, d2
     ba0: 1e640882     	fmul	d2, d4, d4
     ba4: 1e622800     	fadd	d0, d0, d2
     ba8: 1e6508a2     	fmul	d2, d5, d5
     bac: 1e622800     	fadd	d0, d0, d2
     bb0: 1e630862     	fmul	d2, d3, d3
     bb4: 1e622800     	fadd	d0, d0, d2
     bb8: 1e6608c2     	fmul	d2, d6, d6
     bbc: 1e622800     	fadd	d0, d0, d2
     bc0: 1e610821     	fmul	d1, d1, d1
     bc4: 1e612800     	fadd	d0, d0, d1
     bc8: 1e6708e1     	fmul	d1, d7, d7
     bcc: 1e612810     	fadd	d16, d0, d1
     bd0: d2800020     	mov	x0, #1
     bd4: 910004a8     	add	x8, x5, #1
     bd8: eb05011f     	cmp	x8, x5
     bdc: 540089e3     	b.lo	0x1d18 <_mech_compact_numeric_5+0x1d18>
     be0: d2800000     	mov	x0, #0
     be4: 910004a5     	add	x5, x5, #1
     be8: 2a090063     	orr	w3, w3, w9
     bec: aa0e03e8     	mov	x8, x14
     bf0: 17fffd1f     	b	0x6c <_mech_compact_numeric_5+0x6c>
     bf4: d37df14d     	lsl	x13, x10, #3
     bf8: 3ced6900     	ldr	q0, [x8, x13]
     bfc: 9103c100     	add	x0, x8, #240
     c00: 3ced6802     	ldr	q2, [x0, x13]
     c04: 91078100     	add	x0, x8, #480
     c08: 3ced6804     	ldr	q4, [x0, x13]
     c0c: 910b4100     	add	x0, x8, #720
     c10: 3ced6806     	ldr	q6, [x0, x13]
     c14: 910f0100     	add	x0, x8, #960
     c18: 3ced6811     	ldr	q17, [x0, x13]
     c1c: 9112c100     	add	x0, x8, #1200
     c20: 3ced6812     	ldr	q18, [x0, x13]
     c24: 91168100     	add	x0, x8, #1440
     c28: 3ced6813     	ldr	q19, [x0, x13]
     c2c: 911a4100     	add	x0, x8, #1680
     c30: 3ced6815     	ldr	q21, [x0, x13]
     c34: 911e0100     	add	x0, x8, #1920
     c38: 3ced6817     	ldr	q23, [x0, x13]
     c3c: 9121c100     	add	x0, x8, #2160
     c40: 3ced6819     	ldr	q25, [x0, x13]
     c44: 91258100     	add	x0, x8, #2400
     c48: 3ced681d     	ldr	q29, [x0, x13]
     c4c: 91294100     	add	x0, x8, #2640
     c50: 3ced681f     	ldr	q31, [x0, x13]
     c54: 912d0100     	add	x0, x8, #2880
     c58: 3ced6808     	ldr	q8, [x0, x13]
     c5c: 9130c100     	add	x0, x8, #3120
     c60: 3ced6809     	ldr	q9, [x0, x13]
     c64: 91348100     	add	x0, x8, #3360
     c68: 3ced680a     	ldr	q10, [x0, x13]
     c6c: 91384100     	add	x0, x8, #3600
     c70: 3ced680b     	ldr	q11, [x0, x13]
     c74: 913c0100     	add	x0, x8, #3840
     c78: 3ced680c     	ldr	q12, [x0, x13]
     c7c: 913fc100     	add	x0, x8, #4080
     c80: 3ced680d     	ldr	q13, [x0, x13]
     c84: d2821c00     	mov	x0, #4320
     c88: 8b000100     	add	x0, x8, x0
     c8c: 3ced680e     	ldr	q14, [x0, x13]
     c90: d2823a00     	mov	x0, #4560
     c94: 8b000100     	add	x0, x8, x0
     c98: 3ced680f     	ldr	q15, [x0, x13]
     c9c: 4f00e41b     	movi.16b	v27, #0
     ca0: 4fd49000     	fmul.2d	v0, v0, v20[0]
     ca4: 4e60d760     	fadd.2d	v0, v27, v0
     ca8: 4fd49842     	fmul.2d	v2, v2, v20[1]
     cac: 4e62d400     	fadd.2d	v0, v0, v2
     cb0: 4fd69082     	fmul.2d	v2, v4, v22[0]
     cb4: 4e62d400     	fadd.2d	v0, v0, v2
     cb8: 4fd698c2     	fmul.2d	v2, v6, v22[1]
     cbc: 4e62d400     	fadd.2d	v0, v0, v2
     cc0: 4fd89222     	fmul.2d	v2, v17, v24[0]
     cc4: 4e62d400     	fadd.2d	v0, v0, v2
     cc8: 4fd89a42     	fmul.2d	v2, v18, v24[1]
     ccc: 4e62d400     	fadd.2d	v0, v0, v2
     cd0: 4fda9262     	fmul.2d	v2, v19, v26[0]
     cd4: 4e62d400     	fadd.2d	v0, v0, v2
     cd8: 4fda9aa2     	fmul.2d	v2, v21, v26[1]
     cdc: 4e62d400     	fadd.2d	v0, v0, v2
     ce0: 4fdc92e2     	fmul.2d	v2, v23, v28[0]
     ce4: 4e62d400     	fadd.2d	v0, v0, v2
     ce8: 4fdc9b22     	fmul.2d	v2, v25, v28[1]
     cec: 4e62d400     	fadd.2d	v0, v0, v2
     cf0: 4fde93a2     	fmul.2d	v2, v29, v30[0]
     cf4: 4e62d400     	fadd.2d	v0, v0, v2
     cf8: 4fde9be2     	fmul.2d	v2, v31, v30[1]
     cfc: 4e62d400     	fadd.2d	v0, v0, v2
     d00: 4fc79102     	fmul.2d	v2, v8, v7[0]
     d04: 4e62d400     	fadd.2d	v0, v0, v2
     d08: 4fc79922     	fmul.2d	v2, v9, v7[1]
     d0c: 4e62d400     	fadd.2d	v0, v0, v2
     d10: 4fc59142     	fmul.2d	v2, v10, v5[0]
     d14: 4e62d400     	fadd.2d	v0, v0, v2
     d18: 4fc59962     	fmul.2d	v2, v11, v5[1]
     d1c: 4e62d400     	fadd.2d	v0, v0, v2
     d20: 4fc39182     	fmul.2d	v2, v12, v3[0]
     d24: 4e62d400     	fadd.2d	v0, v0, v2
     d28: 4fc399a2     	fmul.2d	v2, v13, v3[1]
     d2c: 4e62d400     	fadd.2d	v0, v0, v2
     d30: 3dc083e8     	ldr	q8, [sp, #512]
     d34: 4fc891c2     	fmul.2d	v2, v14, v8[0]
     d38: 4e62d400     	fadd.2d	v0, v0, v2
     d3c: 4fc899e2     	fmul.2d	v2, v15, v8[1]
     d40: 4e62d411     	fadd.2d	v17, v0, v2
     d44: 3cad6971     	str	q17, [x11, x13]
     d48: eb05015f     	cmp	x10, x5
     d4c: 54000f80     	b.eq	0xf3c <_mech_compact_numeric_5+0xf3c>
     d50: 3ced6900     	ldr	q0, [x8, x13]
     d54: 4fd49222     	fmul.2d	v2, v17, v20[0]
     d58: 4ee2d400     	fsub.2d	v0, v0, v2
     d5c: 3cad69c0     	str	q0, [x14, x13]
     d60: 9103c100     	add	x0, x8, #240
     d64: 3ced6800     	ldr	q0, [x0, x13]
     d68: 4fd49a22     	fmul.2d	v2, v17, v20[1]
     d6c: 4ee2d400     	fsub.2d	v0, v0, v2
     d70: 9103c1c0     	add	x0, x14, #240
     d74: 3cad6800     	str	q0, [x0, x13]
     d78: 91078100     	add	x0, x8, #480
     d7c: 3ced6800     	ldr	q0, [x0, x13]
     d80: 4fd69222     	fmul.2d	v2, v17, v22[0]
     d84: 4ee2d400     	fsub.2d	v0, v0, v2
     d88: 910781c0     	add	x0, x14, #480
     d8c: 3cad6800     	str	q0, [x0, x13]
     d90: 910b4100     	add	x0, x8, #720
     d94: 3ced6800     	ldr	q0, [x0, x13]
     d98: 4fd69a22     	fmul.2d	v2, v17, v22[1]
     d9c: 4ee2d400     	fsub.2d	v0, v0, v2
     da0: 910b41c0     	add	x0, x14, #720
     da4: 3cad6800     	str	q0, [x0, x13]
     da8: 910f0100     	add	x0, x8, #960
     dac: 3ced6800     	ldr	q0, [x0, x13]
     db0: 4fd89222     	fmul.2d	v2, v17, v24[0]
     db4: 4ee2d400     	fsub.2d	v0, v0, v2
     db8: 910f01c0     	add	x0, x14, #960
     dbc: 3cad6800     	str	q0, [x0, x13]
     dc0: 9112c100     	add	x0, x8, #1200
     dc4: 3ced6800     	ldr	q0, [x0, x13]
     dc8: 4fd89a22     	fmul.2d	v2, v17, v24[1]
     dcc: 4ee2d400     	fsub.2d	v0, v0, v2
     dd0: 9112c1c0     	add	x0, x14, #1200
     dd4: 3cad6800     	str	q0, [x0, x13]
     dd8: 91168100     	add	x0, x8, #1440
     ddc: 3ced6800     	ldr	q0, [x0, x13]
     de0: 4fda9222     	fmul.2d	v2, v17, v26[0]
     de4: 4ee2d400     	fsub.2d	v0, v0, v2
     de8: 911681c0     	add	x0, x14, #1440
     dec: 3cad6800     	str	q0, [x0, x13]
     df0: 911a4100     	add	x0, x8, #1680
     df4: 3ced6802     	ldr	q2, [x0, x13]
     df8: 4fda9a20     	fmul.2d	v0, v17, v26[1]
     dfc: 4ee0d440     	fsub.2d	v0, v2, v0
     e00: 911a41c0     	add	x0, x14, #1680
     e04: 3cad6800     	str	q0, [x0, x13]
     e08: 911e0100     	add	x0, x8, #1920
     e0c: 3ced6802     	ldr	q2, [x0, x13]
     e10: 4fdc9224     	fmul.2d	v4, v17, v28[0]
     e14: 4ee4d442     	fsub.2d	v2, v2, v4
     e18: 911e01cf     	add	x15, x14, #1920
     e1c: 3cad69e2     	str	q2, [x15, x13]
     e20: 9121c10f     	add	x15, x8, #2160
     e24: 3ced69e4     	ldr	q4, [x15, x13]
     e28: 4fdc9a22     	fmul.2d	v2, v17, v28[1]
     e2c: 4ee2d482     	fsub.2d	v2, v4, v2
     e30: 9121c1cf     	add	x15, x14, #2160
     e34: 3cad69e2     	str	q2, [x15, x13]
     e38: 9125810f     	add	x15, x8, #2400
     e3c: 3ced69e4     	ldr	q4, [x15, x13]
     e40: 4fde9226     	fmul.2d	v6, v17, v30[0]
     e44: 4ee6d484     	fsub.2d	v4, v4, v6
     e48: 912581cf     	add	x15, x14, #2400
     e4c: 3cad69e4     	str	q4, [x15, x13]
     e50: 9129410f     	add	x15, x8, #2640
     e54: 3ced69e6     	ldr	q6, [x15, x13]
     e58: 4fde9a24     	fmul.2d	v4, v17, v30[1]
     e5c: 4ee4d4c4     	fsub.2d	v4, v6, v4
     e60: 912941cf     	add	x15, x14, #2640
     e64: 3cad69e4     	str	q4, [x15, x13]
     e68: 912d010f     	add	x15, x8, #2880
     e6c: 3ced69e6     	ldr	q6, [x15, x13]
     e70: 4fc79232     	fmul.2d	v18, v17, v7[0]
     e74: 4ef2d4c6     	fsub.2d	v6, v6, v18
     e78: 912d01cf     	add	x15, x14, #2880
     e7c: 3cad69e6     	str	q6, [x15, x13]
     e80: 9130c10f     	add	x15, x8, #3120
     e84: 3ced69f2     	ldr	q18, [x15, x13]
     e88: 4fc79a26     	fmul.2d	v6, v17, v7[1]
     e8c: 4ee6d646     	fsub.2d	v6, v18, v6
     e90: 9130c1cf     	add	x15, x14, #3120
     e94: 3cad69e6     	str	q6, [x15, x13]
     e98: 9134810f     	add	x15, x8, #3360
     e9c: 3ced69f2     	ldr	q18, [x15, x13]
     ea0: 4fc59233     	fmul.2d	v19, v17, v5[0]
     ea4: 4ef3d652     	fsub.2d	v18, v18, v19
     ea8: 913481cf     	add	x15, x14, #3360
     eac: 3cad69f2     	str	q18, [x15, x13]
     eb0: 9138410f     	add	x15, x8, #3600
     eb4: 3ced69f2     	ldr	q18, [x15, x13]
     eb8: 4fc59a33     	fmul.2d	v19, v17, v5[1]
     ebc: 4ef3d652     	fsub.2d	v18, v18, v19
     ec0: 913841cf     	add	x15, x14, #3600
     ec4: 3cad69f2     	str	q18, [x15, x13]
     ec8: 913c010f     	add	x15, x8, #3840
     ecc: 3ced69f2     	ldr	q18, [x15, x13]
     ed0: 4fc39233     	fmul.2d	v19, v17, v3[0]
     ed4: 4ef3d652     	fsub.2d	v18, v18, v19
     ed8: 913c01cf     	add	x15, x14, #3840
     edc: 3cad69f2     	str	q18, [x15, x13]
     ee0: 913fc10f     	add	x15, x8, #4080
     ee4: 3ced69f2     	ldr	q18, [x15, x13]
     ee8: 4fc39a33     	fmul.2d	v19, v17, v3[1]
     eec: 4ef3d652     	fsub.2d	v18, v18, v19
     ef0: 913fc1cf     	add	x15, x14, #4080
     ef4: 3cad69f2     	str	q18, [x15, x13]
     ef8: d2821c0f     	mov	x15, #4320
     efc: 8b0f010f     	add	x15, x8, x15
     f00: 3ced69f2     	ldr	q18, [x15, x13]
     f04: 4fc89233     	fmul.2d	v19, v17, v8[0]
     f08: 4ef3d652     	fsub.2d	v18, v18, v19
     f0c: d2821c0f     	mov	x15, #4320
     f10: 8b0f01cf     	add	x15, x14, x15
     f14: 3cad69f2     	str	q18, [x15, x13]
     f18: d2823a0f     	mov	x15, #4560
     f1c: 8b0f010f     	add	x15, x8, x15
     f20: 3ced69f2     	ldr	q18, [x15, x13]
     f24: 4fc89a31     	fmul.2d	v17, v17, v8[1]
     f28: 4ef1d651     	fsub.2d	v17, v18, v17
     f2c: d2823a0f     	mov	x15, #4560
     f30: 8b0f01cf     	add	x15, x14, x15
     f34: 3cad69f1     	str	q17, [x15, x13]
     f38: 140000a6     	b	0x11d0 <_mech_compact_numeric_5+0x11d0>
     f3c: 3ced6910     	ldr	q16, [x8, x13]
     f40: 4fd49232     	fmul.2d	v18, v17, v20[0]
     f44: 4ef2d610     	fsub.2d	v16, v16, v18
     f48: 3cad69d0     	str	q16, [x14, x13]
     f4c: 9103c10f     	add	x15, x8, #240
     f50: 3ced69f2     	ldr	q18, [x15, x13]
     f54: 4fd49a33     	fmul.2d	v19, v17, v20[1]
     f58: 4ef3d652     	fsub.2d	v18, v18, v19
     f5c: 9103c1cf     	add	x15, x14, #240
     f60: 3cad69f2     	str	q18, [x15, x13]
     f64: 9107810f     	add	x15, x8, #480
     f68: 3ced69f3     	ldr	q19, [x15, x13]
     f6c: 4fd69235     	fmul.2d	v21, v17, v22[0]
     f70: 4ef5d673     	fsub.2d	v19, v19, v21
     f74: 910781c0     	add	x0, x14, #480
     f78: 3cad6813     	str	q19, [x0, x13]
     f7c: 910b4100     	add	x0, x8, #720
     f80: 3ced6815     	ldr	q21, [x0, x13]
     f84: 4fd69a37     	fmul.2d	v23, v17, v22[1]
     f88: 4ef7d6a0     	fsub.2d	v0, v21, v23
     f8c: 910b41c0     	add	x0, x14, #720
     f90: 3cad6800     	str	q0, [x0, x13]
     f94: 910f0100     	add	x0, x8, #960
     f98: 3ced6815     	ldr	q21, [x0, x13]
     f9c: 4fd89237     	fmul.2d	v23, v17, v24[0]
     fa0: 4ef7d6a2     	fsub.2d	v2, v21, v23
     fa4: 910f01c0     	add	x0, x14, #960
     fa8: 3cad6802     	str	q2, [x0, x13]
     fac: 9112c100     	add	x0, x8, #1200
     fb0: 3ced6815     	ldr	q21, [x0, x13]
     fb4: 4fd89a37     	fmul.2d	v23, v17, v24[1]
     fb8: 4ef7d6bd     	fsub.2d	v29, v21, v23
     fbc: 9112c1c0     	add	x0, x14, #1200
     fc0: 3cad681d     	str	q29, [x0, x13]
     fc4: 91168100     	add	x0, x8, #1440
     fc8: 3ced6815     	ldr	q21, [x0, x13]
     fcc: 4fda9237     	fmul.2d	v23, v17, v26[0]
     fd0: 4ef7d6a4     	fsub.2d	v4, v21, v23
     fd4: 911681c0     	add	x0, x14, #1440
     fd8: 3cad6804     	str	q4, [x0, x13]
     fdc: 911a4100     	add	x0, x8, #1680
     fe0: 3ced6817     	ldr	q23, [x0, x13]
     fe4: 4fda9a35     	fmul.2d	v21, v17, v26[1]
     fe8: 4ef5d6ff     	fsub.2d	v31, v23, v21
     fec: 911a41c0     	add	x0, x14, #1680
     ff0: 3cad681f     	str	q31, [x0, x13]
     ff4: 911e0100     	add	x0, x8, #1920
     ff8: 3ced6817     	ldr	q23, [x0, x13]
     ffc: 4fdc9239     	fmul.2d	v25, v17, v28[0]
    1000: 4ef9d6e6     	fsub.2d	v6, v23, v25
    1004: 911e01c0     	add	x0, x14, #1920
    1008: 3cad6806     	str	q6, [x0, x13]
    100c: 9121c100     	add	x0, x8, #2160
    1010: 3ced6819     	ldr	q25, [x0, x13]
    1014: 4fdc9a37     	fmul.2d	v23, v17, v28[1]
    1018: 4ef7d728     	fsub.2d	v8, v25, v23
    101c: 9121c1c0     	add	x0, x14, #2160
    1020: 3cad6808     	str	q8, [x0, x13]
    1024: 91258100     	add	x0, x8, #2400
    1028: 3ced6819     	ldr	q25, [x0, x13]
    102c: 4fde923b     	fmul.2d	v27, v17, v30[0]
    1030: 4efbd735     	fsub.2d	v21, v25, v27
    1034: 912581c0     	add	x0, x14, #2400
    1038: 3cad6815     	str	q21, [x0, x13]
    103c: 91294100     	add	x0, x8, #2640
    1040: 3ced681b     	ldr	q27, [x0, x13]
    1044: 4fde9a39     	fmul.2d	v25, v17, v30[1]
    1048: 4ef9d769     	fsub.2d	v9, v27, v25
    104c: 912941c0     	add	x0, x14, #2640
    1050: 3cad6809     	str	q9, [x0, x13]
    1054: 912d0100     	add	x0, x8, #2880
    1058: 3ced681b     	ldr	q27, [x0, x13]
    105c: 4fc79237     	fmul.2d	v23, v17, v7[0]
    1060: 4ef7d777     	fsub.2d	v23, v27, v23
    1064: 912d01c0     	add	x0, x14, #2880
    1068: 3cad6817     	str	q23, [x0, x13]
    106c: 9130c100     	add	x0, x8, #3120
    1070: 3ced6819     	ldr	q25, [x0, x13]
    1074: 4fc79a3b     	fmul.2d	v27, v17, v7[1]
    1078: 4efbd72a     	fsub.2d	v10, v25, v27
    107c: 9130c1c0     	add	x0, x14, #3120
    1080: 3cad680a     	str	q10, [x0, x13]
    1084: 91348100     	add	x0, x8, #3360
    1088: 3ced6819     	ldr	q25, [x0, x13]
    108c: 4fc5923b     	fmul.2d	v27, v17, v5[0]
    1090: 4efbd72b     	fsub.2d	v11, v25, v27
    1094: 913481c0     	add	x0, x14, #3360
    1098: 3cad680b     	str	q11, [x0, x13]
    109c: 91384100     	add	x0, x8, #3600
    10a0: 3ced6819     	ldr	q25, [x0, x13]
    10a4: 4fc59a3b     	fmul.2d	v27, v17, v5[1]
    10a8: 4efbd739     	fsub.2d	v25, v25, v27
    10ac: 913841c0     	add	x0, x14, #3600
    10b0: 3cad6819     	str	q25, [x0, x13]
    10b4: 913c0100     	add	x0, x8, #3840
    10b8: 3ced681b     	ldr	q27, [x0, x13]
    10bc: 4fc3922c     	fmul.2d	v12, v17, v3[0]
    10c0: 4eecd76c     	fsub.2d	v12, v27, v12
    10c4: 913c01c0     	add	x0, x14, #3840
    10c8: 3cad680c     	str	q12, [x0, x13]
    10cc: 913fc100     	add	x0, x8, #4080
    10d0: 3ced681b     	ldr	q27, [x0, x13]
    10d4: 4fc39a2d     	fmul.2d	v13, v17, v3[1]
    10d8: 4eedd76d     	fsub.2d	v13, v27, v13
    10dc: 913fc1c0     	add	x0, x14, #4080
    10e0: 3cad680d     	str	q13, [x0, x13]
    10e4: d2821c00     	mov	x0, #4320
    10e8: 8b000100     	add	x0, x8, x0
    10ec: 3ced681b     	ldr	q27, [x0, x13]
    10f0: 3dc083e1     	ldr	q1, [sp, #512]
    10f4: 4fc1922e     	fmul.2d	v14, v17, v1[0]
    10f8: 4eeed76e     	fsub.2d	v14, v27, v14
    10fc: d2821c00     	mov	x0, #4320
    1100: 8b0001c0     	add	x0, x14, x0
    1104: 3cad680e     	str	q14, [x0, x13]
    1108: d2823a00     	mov	x0, #4560
    110c: 8b000100     	add	x0, x8, x0
    1110: 3ced681b     	ldr	q27, [x0, x13]
    1114: 4fc19a31     	fmul.2d	v17, v17, v1[1]
    1118: 4ef1d771     	fsub.2d	v17, v27, v17
    111c: d2823a00     	mov	x0, #4560
    1120: 8b0001c0     	add	x0, x14, x0
    1124: 3cad6811     	str	q17, [x0, x13]
    1128: 910004ac     	add	x12, x5, #1
    112c: 1e700a10     	fmul	d16, d16, d16
    1130: 0f00041b     	movi.2s	v27, #0
    1134: 1e702b70     	fadd	d16, d27, d16
    1138: 1e720a52     	fmul	d18, d18, d18
    113c: 1e722a10     	fadd	d16, d16, d18
    1140: 1e730a72     	fmul	d18, d19, d19
    1144: 1e722a10     	fadd	d16, d16, d18
    1148: 1e600800     	fmul	d0, d0, d0
    114c: 1e602a00     	fadd	d0, d16, d0
    1150: 1e620842     	fmul	d2, d2, d2
    1154: 1e622800     	fadd	d0, d0, d2
    1158: 1e7d0ba2     	fmul	d2, d29, d29
    115c: 1e622800     	fadd	d0, d0, d2
    1160: 1e640882     	fmul	d2, d4, d4
    1164: 1e622800     	fadd	d0, d0, d2
    1168: 1e7f0be2     	fmul	d2, d31, d31
    116c: 1e622800     	fadd	d0, d0, d2
    1170: 1e6608c2     	fmul	d2, d6, d6
    1174: 1e622800     	fadd	d0, d0, d2
    1178: 1e680902     	fmul	d2, d8, d8
    117c: 1e622800     	fadd	d0, d0, d2
    1180: 1e750aa2     	fmul	d2, d21, d21
    1184: 1e622800     	fadd	d0, d0, d2
    1188: 1e690922     	fmul	d2, d9, d9
    118c: 1e622800     	fadd	d0, d0, d2
    1190: 1e770ae2     	fmul	d2, d23, d23
    1194: 1e622800     	fadd	d0, d0, d2
    1198: 1e6a0942     	fmul	d2, d10, d10
    119c: 1e622800     	fadd	d0, d0, d2
    11a0: 1e6b0962     	fmul	d2, d11, d11
    11a4: 1e622800     	fadd	d0, d0, d2
    11a8: 1e790b22     	fmul	d2, d25, d25
    11ac: 1e622800     	fadd	d0, d0, d2
    11b0: 1e6c0982     	fmul	d2, d12, d12
    11b4: 1e622800     	fadd	d0, d0, d2
    11b8: 1e6d09a2     	fmul	d2, d13, d13
    11bc: 1e622800     	fadd	d0, d0, d2
    11c0: 1e6e09c2     	fmul	d2, d14, d14
    11c4: 1e622800     	fadd	d0, d0, d2
    11c8: 1e710a22     	fmul	d2, d17, d17
    11cc: 1e622810     	fadd	d16, d0, d2
    11d0: 9100094a     	add	x10, x10, #2
    11d4: 17fffce8     	b	0x574 <_mech_compact_numeric_5+0x574>
    11d8: d37df14d     	lsl	x13, x10, #3
    11dc: 3ced6900     	ldr	q0, [x8, x13]
    11e0: 4f00e402     	movi.16b	v2, #0
    11e4: 4fd49000     	fmul.2d	v0, v0, v20[0]
    11e8: 4e60d440     	fadd.2d	v0, v2, v0
    11ec: 91004100     	add	x0, x8, #16
    11f0: 3ced6804     	ldr	q4, [x0, x13]
    11f4: 4fd49084     	fmul.2d	v4, v4, v20[0]
    11f8: 4e64d442     	fadd.2d	v2, v2, v4
    11fc: 9103c100     	add	x0, x8, #240
    1200: 3ced6804     	ldr	q4, [x0, x13]
    1204: 4fd49884     	fmul.2d	v4, v4, v20[1]
    1208: 4e64d400     	fadd.2d	v0, v0, v4
    120c: 91040100     	add	x0, x8, #256
    1210: 3ced6804     	ldr	q4, [x0, x13]
    1214: 4fd49884     	fmul.2d	v4, v4, v20[1]
    1218: 4e64d442     	fadd.2d	v2, v2, v4
    121c: 91078100     	add	x0, x8, #480
    1220: 3ced6804     	ldr	q4, [x0, x13]
    1224: 4fd69084     	fmul.2d	v4, v4, v22[0]
    1228: 4e64d400     	fadd.2d	v0, v0, v4
    122c: 9107c100     	add	x0, x8, #496
    1230: 3ced6804     	ldr	q4, [x0, x13]
    1234: 4fd69084     	fmul.2d	v4, v4, v22[0]
    1238: 4e64d442     	fadd.2d	v2, v2, v4
    123c: 910b4100     	add	x0, x8, #720
    1240: 3ced6804     	ldr	q4, [x0, x13]
    1244: 4fd69884     	fmul.2d	v4, v4, v22[1]
    1248: 4e64d400     	fadd.2d	v0, v0, v4
    124c: 910b8100     	add	x0, x8, #736
    1250: 3ced6804     	ldr	q4, [x0, x13]
    1254: 4fd69884     	fmul.2d	v4, v4, v22[1]
    1258: 4e64d442     	fadd.2d	v2, v2, v4
    125c: 910f0100     	add	x0, x8, #960
    1260: 3ced6804     	ldr	q4, [x0, x13]
    1264: 4fd89084     	fmul.2d	v4, v4, v24[0]
    1268: 4e64d400     	fadd.2d	v0, v0, v4
    126c: 910f4100     	add	x0, x8, #976
    1270: 3ced6804     	ldr	q4, [x0, x13]
    1274: 4fd89084     	fmul.2d	v4, v4, v24[0]
    1278: 4e64d442     	fadd.2d	v2, v2, v4
    127c: 9112c100     	add	x0, x8, #1200
    1280: 3ced6804     	ldr	q4, [x0, x13]
    1284: 4fd89884     	fmul.2d	v4, v4, v24[1]
    1288: 4e64d400     	fadd.2d	v0, v0, v4
    128c: 91130100     	add	x0, x8, #1216
    1290: 3ced6804     	ldr	q4, [x0, x13]
    1294: 4fd89884     	fmul.2d	v4, v4, v24[1]
    1298: 4e64d442     	fadd.2d	v2, v2, v4
    129c: 91168100     	add	x0, x8, #1440
    12a0: 3ced6804     	ldr	q4, [x0, x13]
    12a4: 4fda9084     	fmul.2d	v4, v4, v26[0]
    12a8: 4e64d400     	fadd.2d	v0, v0, v4
    12ac: 9116c100     	add	x0, x8, #1456
    12b0: 3ced6804     	ldr	q4, [x0, x13]
    12b4: 4fda9084     	fmul.2d	v4, v4, v26[0]
    12b8: 4e64d442     	fadd.2d	v2, v2, v4
    12bc: 911a4100     	add	x0, x8, #1680
    12c0: 3ced6804     	ldr	q4, [x0, x13]
    12c4: 4fda9884     	fmul.2d	v4, v4, v26[1]
    12c8: 4e64d400     	fadd.2d	v0, v0, v4
    12cc: 911a8100     	add	x0, x8, #1696
    12d0: 3ced6804     	ldr	q4, [x0, x13]
    12d4: 4fda9884     	fmul.2d	v4, v4, v26[1]
    12d8: 4e64d442     	fadd.2d	v2, v2, v4
    12dc: 911e0100     	add	x0, x8, #1920
    12e0: 3ced6804     	ldr	q4, [x0, x13]
    12e4: 4fdc9084     	fmul.2d	v4, v4, v28[0]
    12e8: 4e64d400     	fadd.2d	v0, v0, v4
    12ec: 911e4100     	add	x0, x8, #1936
    12f0: 3ced6804     	ldr	q4, [x0, x13]
    12f4: 4fdc9084     	fmul.2d	v4, v4, v28[0]
    12f8: 4e64d442     	fadd.2d	v2, v2, v4
    12fc: 9121c100     	add	x0, x8, #2160
    1300: 3ced6804     	ldr	q4, [x0, x13]
    1304: 4fdc9884     	fmul.2d	v4, v4, v28[1]
    1308: 4e64d400     	fadd.2d	v0, v0, v4
    130c: 91220100     	add	x0, x8, #2176
    1310: 3ced6804     	ldr	q4, [x0, x13]
    1314: 4fdc9884     	fmul.2d	v4, v4, v28[1]
    1318: 4e64d442     	fadd.2d	v2, v2, v4
    131c: 91258100     	add	x0, x8, #2400
    1320: 3ced6804     	ldr	q4, [x0, x13]
    1324: 4fde9084     	fmul.2d	v4, v4, v30[0]
    1328: 4e64d400     	fadd.2d	v0, v0, v4
    132c: 9125c100     	add	x0, x8, #2416
    1330: 3ced6804     	ldr	q4, [x0, x13]
    1334: 4fde9084     	fmul.2d	v4, v4, v30[0]
    1338: 4e64d442     	fadd.2d	v2, v2, v4
    133c: 91294100     	add	x0, x8, #2640
    1340: 3ced6804     	ldr	q4, [x0, x13]
    1344: 4fde9884     	fmul.2d	v4, v4, v30[1]
    1348: 4e64d400     	fadd.2d	v0, v0, v4
    134c: 91298100     	add	x0, x8, #2656
    1350: 3ced6804     	ldr	q4, [x0, x13]
    1354: 4fde9884     	fmul.2d	v4, v4, v30[1]
    1358: 4e64d442     	fadd.2d	v2, v2, v4
    135c: 912d0100     	add	x0, x8, #2880
    1360: 3ced6804     	ldr	q4, [x0, x13]
    1364: 4fc79084     	fmul.2d	v4, v4, v7[0]
    1368: 4e64d400     	fadd.2d	v0, v0, v4
    136c: 912d4100     	add	x0, x8, #2896
    1370: 3ced6804     	ldr	q4, [x0, x13]
    1374: 4fc79084     	fmul.2d	v4, v4, v7[0]
    1378: 4e64d442     	fadd.2d	v2, v2, v4
    137c: 9130c100     	add	x0, x8, #3120
    1380: 3ced6804     	ldr	q4, [x0, x13]
    1384: 4fc79884     	fmul.2d	v4, v4, v7[1]
    1388: 4e64d400     	fadd.2d	v0, v0, v4
    138c: 91310100     	add	x0, x8, #3136
    1390: 3ced6804     	ldr	q4, [x0, x13]
    1394: 4fc79884     	fmul.2d	v4, v4, v7[1]
    1398: 4e64d442     	fadd.2d	v2, v2, v4
    139c: 91348100     	add	x0, x8, #3360
    13a0: 3ced6804     	ldr	q4, [x0, x13]
    13a4: 4fc59084     	fmul.2d	v4, v4, v5[0]
    13a8: 4e64d400     	fadd.2d	v0, v0, v4
    13ac: 9134c100     	add	x0, x8, #3376
    13b0: 3ced6804     	ldr	q4, [x0, x13]
    13b4: 4fc59084     	fmul.2d	v4, v4, v5[0]
    13b8: 4e64d442     	fadd.2d	v2, v2, v4
    13bc: 91384100     	add	x0, x8, #3600
    13c0: 3ced6804     	ldr	q4, [x0, x13]
    13c4: 4fc59884     	fmul.2d	v4, v4, v5[1]
    13c8: 4e64d400     	fadd.2d	v0, v0, v4
    13cc: 91388100     	add	x0, x8, #3616
    13d0: 3ced6804     	ldr	q4, [x0, x13]
    13d4: 4fc59884     	fmul.2d	v4, v4, v5[1]
    13d8: 4e64d442     	fadd.2d	v2, v2, v4
    13dc: 913c0100     	add	x0, x8, #3840
    13e0: 3ced6804     	ldr	q4, [x0, x13]
    13e4: 4fc39084     	fmul.2d	v4, v4, v3[0]
    13e8: 4e64d400     	fadd.2d	v0, v0, v4
    13ec: 913c4100     	add	x0, x8, #3856
    13f0: 3ced6804     	ldr	q4, [x0, x13]
    13f4: 4fc39084     	fmul.2d	v4, v4, v3[0]
    13f8: 4e64d444     	fadd.2d	v4, v2, v4
    13fc: 913fc100     	add	x0, x8, #4080
    1400: 3ced6802     	ldr	q2, [x0, x13]
    1404: 4fc39842     	fmul.2d	v2, v2, v3[1]
    1408: 4e62d402     	fadd.2d	v2, v0, v2
    140c: 91400500     	add	x0, x8, #1, lsl #12     ; =4096
    1410: 3ced6800     	ldr	q0, [x0, x13]
    1414: 4fc39800     	fmul.2d	v0, v0, v3[1]
    1418: 4e60d480     	fadd.2d	v0, v4, v0
    141c: d2821c00     	mov	x0, #4320
    1420: 8b000100     	add	x0, x8, x0
    1424: 3ced6804     	ldr	q4, [x0, x13]
    1428: 3dc083e8     	ldr	q8, [sp, #512]
    142c: 4fc89084     	fmul.2d	v4, v4, v8[0]
    1430: 4e64d442     	fadd.2d	v2, v2, v4
    1434: d2821e00     	mov	x0, #4336
    1438: 8b000100     	add	x0, x8, x0
    143c: 3ced6804     	ldr	q4, [x0, x13]
    1440: 4fc89084     	fmul.2d	v4, v4, v8[0]
    1444: 4e64d400     	fadd.2d	v0, v0, v4
    1448: d2823a00     	mov	x0, #4560
    144c: 8b000100     	add	x0, x8, x0
    1450: 3ced6804     	ldr	q4, [x0, x13]
    1454: 4fc89884     	fmul.2d	v4, v4, v8[1]
    1458: 4e64d452     	fadd.2d	v18, v2, v4
    145c: d2823c00     	mov	x0, #4576
    1460: 8b000100     	add	x0, x8, x0
    1464: 3ced6802     	ldr	q2, [x0, x13]
    1468: 4fc89842     	fmul.2d	v2, v2, v8[1]
    146c: 4e62d411     	fadd.2d	v17, v0, v2
    1470: 3cad6972     	str	q18, [x11, x13]
    1474: 91004160     	add	x0, x11, #16
    1478: 3cad6811     	str	q17, [x0, x13]
    147c: eb05015f     	cmp	x10, x5
    1480: 54001f00     	b.eq	0x1860 <_mech_compact_numeric_5+0x1860>
    1484: 3ced6900     	ldr	q0, [x8, x13]
    1488: 4fd49242     	fmul.2d	v2, v18, v20[0]
    148c: 4ee2d400     	fsub.2d	v0, v0, v2
    1490: 3cad69c0     	str	q0, [x14, x13]
    1494: 91004100     	add	x0, x8, #16
    1498: 3ced6800     	ldr	q0, [x0, x13]
    149c: 4fd49222     	fmul.2d	v2, v17, v20[0]
    14a0: 4ee2d400     	fsub.2d	v0, v0, v2
    14a4: 910041c0     	add	x0, x14, #16
    14a8: 3cad6800     	str	q0, [x0, x13]
    14ac: 9103c100     	add	x0, x8, #240
    14b0: 3ced6800     	ldr	q0, [x0, x13]
    14b4: 4fd49a42     	fmul.2d	v2, v18, v20[1]
    14b8: 4ee2d400     	fsub.2d	v0, v0, v2
    14bc: 9103c1c0     	add	x0, x14, #240
    14c0: 3cad6800     	str	q0, [x0, x13]
    14c4: 91040100     	add	x0, x8, #256
    14c8: 3ced6800     	ldr	q0, [x0, x13]
    14cc: 4fd49a22     	fmul.2d	v2, v17, v20[1]
    14d0: 4ee2d400     	fsub.2d	v0, v0, v2
    14d4: 910401c0     	add	x0, x14, #256
    14d8: 3cad6800     	str	q0, [x0, x13]
    14dc: 91078100     	add	x0, x8, #480
    14e0: 3ced6800     	ldr	q0, [x0, x13]
    14e4: 4fd69242     	fmul.2d	v2, v18, v22[0]
    14e8: 4ee2d400     	fsub.2d	v0, v0, v2
    14ec: 910781c0     	add	x0, x14, #480
    14f0: 3cad6800     	str	q0, [x0, x13]
    14f4: 9107c100     	add	x0, x8, #496
    14f8: 3ced6800     	ldr	q0, [x0, x13]
    14fc: 4fd69222     	fmul.2d	v2, v17, v22[0]
    1500: 4ee2d400     	fsub.2d	v0, v0, v2
    1504: 9107c1c0     	add	x0, x14, #496
    1508: 3cad6800     	str	q0, [x0, x13]
    150c: 910b4100     	add	x0, x8, #720
    1510: 3ced6800     	ldr	q0, [x0, x13]
    1514: 4fd69a42     	fmul.2d	v2, v18, v22[1]
    1518: 4ee2d400     	fsub.2d	v0, v0, v2
    151c: 910b41c0     	add	x0, x14, #720
    1520: 3cad6800     	str	q0, [x0, x13]
    1524: 910b8100     	add	x0, x8, #736
    1528: 3ced6800     	ldr	q0, [x0, x13]
    152c: 4fd69a22     	fmul.2d	v2, v17, v22[1]
    1530: 4ee2d400     	fsub.2d	v0, v0, v2
    1534: 910b81c0     	add	x0, x14, #736
    1538: 3cad6800     	str	q0, [x0, x13]
    153c: 910f0100     	add	x0, x8, #960
    1540: 3ced6800     	ldr	q0, [x0, x13]
    1544: 4fd89242     	fmul.2d	v2, v18, v24[0]
    1548: 4ee2d400     	fsub.2d	v0, v0, v2
    154c: 910f01c0     	add	x0, x14, #960
    1550: 3cad6800     	str	q0, [x0, x13]
    1554: 910f4100     	add	x0, x8, #976
    1558: 3ced6800     	ldr	q0, [x0, x13]
    155c: 4fd89222     	fmul.2d	v2, v17, v24[0]
    1560: 4ee2d400     	fsub.2d	v0, v0, v2
    1564: 910f41c0     	add	x0, x14, #976
    1568: 3cad6800     	str	q0, [x0, x13]
    156c: 9112c100     	add	x0, x8, #1200
    1570: 3ced6800     	ldr	q0, [x0, x13]
    1574: 4fd89a42     	fmul.2d	v2, v18, v24[1]
    1578: 4ee2d400     	fsub.2d	v0, v0, v2
    157c: 9112c1c0     	add	x0, x14, #1200
    1580: 3cad6800     	str	q0, [x0, x13]
    1584: 91130100     	add	x0, x8, #1216
    1588: 3ced6800     	ldr	q0, [x0, x13]
    158c: 4fd89a22     	fmul.2d	v2, v17, v24[1]
    1590: 4ee2d400     	fsub.2d	v0, v0, v2
    1594: 911301c0     	add	x0, x14, #1216
    1598: 3cad6800     	str	q0, [x0, x13]
    159c: 91168100     	add	x0, x8, #1440
    15a0: 3ced6800     	ldr	q0, [x0, x13]
    15a4: 4fda9242     	fmul.2d	v2, v18, v26[0]
    15a8: 4ee2d400     	fsub.2d	v0, v0, v2
    15ac: 911681c0     	add	x0, x14, #1440
    15b0: 3cad6800     	str	q0, [x0, x13]
    15b4: 9116c100     	add	x0, x8, #1456
    15b8: 3ced6800     	ldr	q0, [x0, x13]
    15bc: 4fda9222     	fmul.2d	v2, v17, v26[0]
    15c0: 4ee2d400     	fsub.2d	v0, v0, v2
    15c4: 9116c1c0     	add	x0, x14, #1456
    15c8: 3cad6800     	str	q0, [x0, x13]
    15cc: 911a4100     	add	x0, x8, #1680
    15d0: 3ced6800     	ldr	q0, [x0, x13]
    15d4: 4fda9a42     	fmul.2d	v2, v18, v26[1]
    15d8: 4ee2d400     	fsub.2d	v0, v0, v2
    15dc: 911a41c0     	add	x0, x14, #1680
    15e0: 3cad6800     	str	q0, [x0, x13]
    15e4: 911a8100     	add	x0, x8, #1696
    15e8: 3ced6800     	ldr	q0, [x0, x13]
    15ec: 4fda9a22     	fmul.2d	v2, v17, v26[1]
    15f0: 4ee2d400     	fsub.2d	v0, v0, v2
    15f4: 911a81c0     	add	x0, x14, #1696
    15f8: 3cad6800     	str	q0, [x0, x13]
    15fc: 911e0100     	add	x0, x8, #1920
    1600: 3ced6800     	ldr	q0, [x0, x13]
    1604: 4fdc9242     	fmul.2d	v2, v18, v28[0]
    1608: 4ee2d400     	fsub.2d	v0, v0, v2
    160c: 911e01c0     	add	x0, x14, #1920
    1610: 3cad6800     	str	q0, [x0, x13]
    1614: 911e4100     	add	x0, x8, #1936
    1618: 3ced6800     	ldr	q0, [x0, x13]
    161c: 4fdc9222     	fmul.2d	v2, v17, v28[0]
    1620: 4ee2d400     	fsub.2d	v0, v0, v2
    1624: 911e41c0     	add	x0, x14, #1936
    1628: 3cad6800     	str	q0, [x0, x13]
    162c: 9121c100     	add	x0, x8, #2160
    1630: 3ced6800     	ldr	q0, [x0, x13]
    1634: 4fdc9a42     	fmul.2d	v2, v18, v28[1]
    1638: 4ee2d400     	fsub.2d	v0, v0, v2
    163c: 9121c1c0     	add	x0, x14, #2160
    1640: 3cad6800     	str	q0, [x0, x13]
    1644: 91220100     	add	x0, x8, #2176
    1648: 3ced6800     	ldr	q0, [x0, x13]
    164c: 4fdc9a22     	fmul.2d	v2, v17, v28[1]
    1650: 4ee2d400     	fsub.2d	v0, v0, v2
    1654: 912201c0     	add	x0, x14, #2176
    1658: 3cad6800     	str	q0, [x0, x13]
    165c: 91258100     	add	x0, x8, #2400
    1660: 3ced6800     	ldr	q0, [x0, x13]
    1664: 4fde9242     	fmul.2d	v2, v18, v30[0]
    1668: 4ee2d400     	fsub.2d	v0, v0, v2
    166c: 912581c0     	add	x0, x14, #2400
    1670: 3cad6800     	str	q0, [x0, x13]
    1674: 9125c100     	add	x0, x8, #2416
    1678: 3ced6800     	ldr	q0, [x0, x13]
    167c: 4fde9222     	fmul.2d	v2, v17, v30[0]
    1680: 4ee2d400     	fsub.2d	v0, v0, v2
    1684: 9125c1c0     	add	x0, x14, #2416
    1688: 3cad6800     	str	q0, [x0, x13]
    168c: 91294100     	add	x0, x8, #2640
    1690: 3ced6800     	ldr	q0, [x0, x13]
    1694: 4fde9a42     	fmul.2d	v2, v18, v30[1]
    1698: 4ee2d400     	fsub.2d	v0, v0, v2
    169c: 912941c0     	add	x0, x14, #2640
    16a0: 3cad6800     	str	q0, [x0, x13]
    16a4: 91298100     	add	x0, x8, #2656
    16a8: 3ced6802     	ldr	q2, [x0, x13]
    16ac: 4fde9a20     	fmul.2d	v0, v17, v30[1]
    16b0: 4ee0d440     	fsub.2d	v0, v2, v0
    16b4: 912981c0     	add	x0, x14, #2656
    16b8: 3cad6800     	str	q0, [x0, x13]
    16bc: 912d0100     	add	x0, x8, #2880
    16c0: 3ced6802     	ldr	q2, [x0, x13]
    16c4: 4fc79244     	fmul.2d	v4, v18, v7[0]
    16c8: 4ee4d442     	fsub.2d	v2, v2, v4
    16cc: 912d01cf     	add	x15, x14, #2880
    16d0: 3cad69e2     	str	q2, [x15, x13]
    16d4: 912d410f     	add	x15, x8, #2896
    16d8: 3ced69e4     	ldr	q4, [x15, x13]
    16dc: 4fc79222     	fmul.2d	v2, v17, v7[0]
    16e0: 4ee2d482     	fsub.2d	v2, v4, v2
    16e4: 912d41cf     	add	x15, x14, #2896
    16e8: 3cad69e2     	str	q2, [x15, x13]
    16ec: 9130c10f     	add	x15, x8, #3120
    16f0: 3ced69e4     	ldr	q4, [x15, x13]
    16f4: 4fc79a46     	fmul.2d	v6, v18, v7[1]
    16f8: 4ee6d484     	fsub.2d	v4, v4, v6
    16fc: 9130c1cf     	add	x15, x14, #3120
    1700: 3cad69e4     	str	q4, [x15, x13]
    1704: 9131010f     	add	x15, x8, #3136
    1708: 3ced69e6     	ldr	q6, [x15, x13]
    170c: 4fc79a24     	fmul.2d	v4, v17, v7[1]
    1710: 4ee4d4c4     	fsub.2d	v4, v6, v4
    1714: 913101cf     	add	x15, x14, #3136
    1718: 3cad69e4     	str	q4, [x15, x13]
    171c: 9134810f     	add	x15, x8, #3360
    1720: 3ced69e6     	ldr	q6, [x15, x13]
    1724: 4fc59253     	fmul.2d	v19, v18, v5[0]
    1728: 4ef3d4c6     	fsub.2d	v6, v6, v19
    172c: 913481cf     	add	x15, x14, #3360
    1730: 3cad69e6     	str	q6, [x15, x13]
    1734: 9134c10f     	add	x15, x8, #3376
    1738: 3ced69f3     	ldr	q19, [x15, x13]
    173c: 4fc59226     	fmul.2d	v6, v17, v5[0]
    1740: 4ee6d666     	fsub.2d	v6, v19, v6
    1744: 9134c1cf     	add	x15, x14, #3376
    1748: 3cad69e6     	str	q6, [x15, x13]
    174c: 9138410f     	add	x15, x8, #3600
    1750: 3ced69f3     	ldr	q19, [x15, x13]
    1754: 4fc59a55     	fmul.2d	v21, v18, v5[1]
    1758: 4ef5d673     	fsub.2d	v19, v19, v21
    175c: 913841cf     	add	x15, x14, #3600
    1760: 3cad69f3     	str	q19, [x15, x13]
    1764: 9138810f     	add	x15, x8, #3616
    1768: 3ced69f3     	ldr	q19, [x15, x13]
    176c: 4fc59a35     	fmul.2d	v21, v17, v5[1]
    1770: 4ef5d673     	fsub.2d	v19, v19, v21
    1774: 913881cf     	add	x15, x14, #3616
    1778: 3cad69f3     	str	q19, [x15, x13]
    177c: 913c010f     	add	x15, x8, #3840
    1780: 3ced69f3     	ldr	q19, [x15, x13]
    1784: 4fc39255     	fmul.2d	v21, v18, v3[0]
    1788: 4ef5d673     	fsub.2d	v19, v19, v21
    178c: 913c01cf     	add	x15, x14, #3840
    1790: 3cad69f3     	str	q19, [x15, x13]
    1794: 913c410f     	add	x15, x8, #3856
    1798: 3ced69f3     	ldr	q19, [x15, x13]
    179c: 4fc39235     	fmul.2d	v21, v17, v3[0]
    17a0: 4ef5d673     	fsub.2d	v19, v19, v21
    17a4: 913c41cf     	add	x15, x14, #3856
    17a8: 3cad69f3     	str	q19, [x15, x13]
    17ac: 913fc10f     	add	x15, x8, #4080
    17b0: 3ced69f3     	ldr	q19, [x15, x13]
    17b4: 4fc39a55     	fmul.2d	v21, v18, v3[1]
    17b8: 4ef5d673     	fsub.2d	v19, v19, v21
    17bc: 913fc1cf     	add	x15, x14, #4080
    17c0: 3cad69f3     	str	q19, [x15, x13]
    17c4: 9140050f     	add	x15, x8, #1, lsl #12    ; =4096
    17c8: 3ced69f3     	ldr	q19, [x15, x13]
    17cc: 4fc39a35     	fmul.2d	v21, v17, v3[1]
    17d0: 4ef5d673     	fsub.2d	v19, v19, v21
    17d4: 914005cf     	add	x15, x14, #1, lsl #12   ; =4096
    17d8: 3cad69f3     	str	q19, [x15, x13]
    17dc: d2821c0f     	mov	x15, #4320
    17e0: 8b0f010f     	add	x15, x8, x15
    17e4: 3ced69f3     	ldr	q19, [x15, x13]
    17e8: 4fc89255     	fmul.2d	v21, v18, v8[0]
    17ec: 4ef5d673     	fsub.2d	v19, v19, v21
    17f0: d2821c0f     	mov	x15, #4320
    17f4: 8b0f01cf     	add	x15, x14, x15
    17f8: 3cad69f3     	str	q19, [x15, x13]
    17fc: d2821e0f     	mov	x15, #4336
    1800: 8b0f010f     	add	x15, x8, x15
    1804: 3ced69f3     	ldr	q19, [x15, x13]
    1808: 4fc89235     	fmul.2d	v21, v17, v8[0]
    180c: 4ef5d673     	fsub.2d	v19, v19, v21
    1810: d2821e0f     	mov	x15, #4336
    1814: 8b0f01cf     	add	x15, x14, x15
    1818: 3cad69f3     	str	q19, [x15, x13]
    181c: d2823a0f     	mov	x15, #4560
    1820: 8b0f010f     	add	x15, x8, x15
    1824: 3ced69f3     	ldr	q19, [x15, x13]
    1828: 4fc89a52     	fmul.2d	v18, v18, v8[1]
    182c: 4ef2d672     	fsub.2d	v18, v19, v18
    1830: d2823a0f     	mov	x15, #4560
    1834: 8b0f01c0     	add	x0, x14, x15
    1838: 3cad6812     	str	q18, [x0, x13]
    183c: d2823c0f     	mov	x15, #4576
    1840: 8b0f0100     	add	x0, x8, x15
    1844: 3ced6812     	ldr	q18, [x0, x13]
    1848: 4fc89a31     	fmul.2d	v17, v17, v8[1]
    184c: 4ef1d651     	fsub.2d	v17, v18, v17
    1850: d2823c0f     	mov	x15, #4576
    1854: 8b0f01c0     	add	x0, x14, x15
    1858: 3cad6811     	str	q17, [x0, x13]
    185c: 14000124     	b	0x1cec <_mech_compact_numeric_5+0x1cec>
    1860: 3ced6913     	ldr	q19, [x8, x13]
    1864: 4fd49255     	fmul.2d	v21, v18, v20[0]
    1868: 4ef5d673     	fsub.2d	v19, v19, v21
    186c: 3cad69d3     	str	q19, [x14, x13]
    1870: 91004100     	add	x0, x8, #16
    1874: 3ced6815     	ldr	q21, [x0, x13]
    1878: 4fd49237     	fmul.2d	v23, v17, v20[0]
    187c: 4ef7d6b5     	fsub.2d	v21, v21, v23
    1880: 910041c0     	add	x0, x14, #16
    1884: 3cad6815     	str	q21, [x0, x13]
    1888: 9103c100     	add	x0, x8, #240
    188c: 3ced6815     	ldr	q21, [x0, x13]
    1890: 4fd49a57     	fmul.2d	v23, v18, v20[1]
    1894: 4ef7d6b0     	fsub.2d	v16, v21, v23
    1898: 9103c1c0     	add	x0, x14, #240
    189c: 3cad6810     	str	q16, [x0, x13]
    18a0: 91040100     	add	x0, x8, #256
    18a4: 3ced6817     	ldr	q23, [x0, x13]
    18a8: 4fd49a35     	fmul.2d	v21, v17, v20[1]
    18ac: 4ef5d6f5     	fsub.2d	v21, v23, v21
    18b0: 910401c0     	add	x0, x14, #256
    18b4: 3cad6815     	str	q21, [x0, x13]
    18b8: 91078100     	add	x0, x8, #480
    18bc: 3ced6817     	ldr	q23, [x0, x13]
    18c0: 4fd69259     	fmul.2d	v25, v18, v22[0]
    18c4: 4ef9d6e8     	fsub.2d	v8, v23, v25
    18c8: 910781c0     	add	x0, x14, #480
    18cc: 3cad6808     	str	q8, [x0, x13]
    18d0: 9107c100     	add	x0, x8, #496
    18d4: 3ced6819     	ldr	q25, [x0, x13]
    18d8: 4fd69237     	fmul.2d	v23, v17, v22[0]
    18dc: 4ef7d737     	fsub.2d	v23, v25, v23
    18e0: 9107c1c0     	add	x0, x14, #496
    18e4: 3cad6817     	str	q23, [x0, x13]
    18e8: 910b4100     	add	x0, x8, #720
    18ec: 3ced6819     	ldr	q25, [x0, x13]
    18f0: 4fd69a5b     	fmul.2d	v27, v18, v22[1]
    18f4: 4efbd729     	fsub.2d	v9, v25, v27
    18f8: 910b41c0     	add	x0, x14, #720
    18fc: 3cad6809     	str	q9, [x0, x13]
    1900: 910b8100     	add	x0, x8, #736
    1904: 3ced681b     	ldr	q27, [x0, x13]
    1908: 4fd69a39     	fmul.2d	v25, v17, v22[1]
    190c: 4ef9d779     	fsub.2d	v25, v27, v25
    1910: 910b81c0     	add	x0, x14, #736
    1914: 3cad6819     	str	q25, [x0, x13]
    1918: 910f0100     	add	x0, x8, #960
    191c: 3ced681b     	ldr	q27, [x0, x13]
    1920: 4fd8925d     	fmul.2d	v29, v18, v24[0]
    1924: 4efdd76a     	fsub.2d	v10, v27, v29
    1928: 910f01c0     	add	x0, x14, #960
    192c: 3cad680a     	str	q10, [x0, x13]
    1930: 910f4100     	add	x0, x8, #976
    1934: 3ced681d     	ldr	q29, [x0, x13]
    1938: 4fd8923b     	fmul.2d	v27, v17, v24[0]
    193c: 4efbd7bb     	fsub.2d	v27, v29, v27
    1940: 910f41c0     	add	x0, x14, #976
    1944: 3cad681b     	str	q27, [x0, x13]
    1948: 9112c100     	add	x0, x8, #1200
    194c: 3ced681d     	ldr	q29, [x0, x13]
    1950: 4fd89a5f     	fmul.2d	v31, v18, v24[1]
    1954: 4effd7ab     	fsub.2d	v11, v29, v31
    1958: 9112c1c0     	add	x0, x14, #1200
    195c: 3cad680b     	str	q11, [x0, x13]
    1960: 91130100     	add	x0, x8, #1216
    1964: 3ced681f     	ldr	q31, [x0, x13]
    1968: 4fd89a3d     	fmul.2d	v29, v17, v24[1]
    196c: 4efdd7fd     	fsub.2d	v29, v31, v29
    1970: 911301c0     	add	x0, x14, #1216
    1974: 3cad681d     	str	q29, [x0, x13]
    1978: 91168100     	add	x0, x8, #1440
    197c: 3ced681f     	ldr	q31, [x0, x13]
    1980: 4fda9240     	fmul.2d	v0, v18, v26[0]
    1984: 4ee0d7ec     	fsub.2d	v12, v31, v0
    1988: 911681c0     	add	x0, x14, #1440
    198c: 3cad680c     	str	q12, [x0, x13]
    1990: 9116c100     	add	x0, x8, #1456
    1994: 3ced6800     	ldr	q0, [x0, x13]
    1998: 4fda923f     	fmul.2d	v31, v17, v26[0]
    199c: 4effd41f     	fsub.2d	v31, v0, v31
    19a0: 9116c1c0     	add	x0, x14, #1456
    19a4: 3cad681f     	str	q31, [x0, x13]
    19a8: 911a4100     	add	x0, x8, #1680
    19ac: 3ced6800     	ldr	q0, [x0, x13]
    19b0: 4fda9a42     	fmul.2d	v2, v18, v26[1]
    19b4: 4ee2d40d     	fsub.2d	v13, v0, v2
    19b8: 911a41c0     	add	x0, x14, #1680
    19bc: 3cad680d     	str	q13, [x0, x13]
    19c0: 911a8100     	add	x0, x8, #1696
    19c4: 3ced6800     	ldr	q0, [x0, x13]
    19c8: 4fda9a22     	fmul.2d	v2, v17, v26[1]
    19cc: 4ee2d400     	fsub.2d	v0, v0, v2
    19d0: 911a81c0     	add	x0, x14, #1696
    19d4: 3cad6800     	str	q0, [x0, x13]
    19d8: 911e0100     	add	x0, x8, #1920
    19dc: 3ced6800     	ldr	q0, [x0, x13]
    19e0: 4fdc9242     	fmul.2d	v2, v18, v28[0]
    19e4: 4ee2d40e     	fsub.2d	v14, v0, v2
    19e8: 911e01c0     	add	x0, x14, #1920
    19ec: 3cad680e     	str	q14, [x0, x13]
    19f0: 911e4100     	add	x0, x8, #1936
    19f4: 3ced6800     	ldr	q0, [x0, x13]
    19f8: 4fdc9222     	fmul.2d	v2, v17, v28[0]
    19fc: 4ee2d400     	fsub.2d	v0, v0, v2
    1a00: 911e41c0     	add	x0, x14, #1936
    1a04: 3cad6800     	str	q0, [x0, x13]
    1a08: 9121c100     	add	x0, x8, #2160
    1a0c: 3ced6800     	ldr	q0, [x0, x13]
    1a10: 4fdc9a42     	fmul.2d	v2, v18, v28[1]
    1a14: 4ee2d40f     	fsub.2d	v15, v0, v2
    1a18: 9121c1c0     	add	x0, x14, #2160
    1a1c: 3cad680f     	str	q15, [x0, x13]
    1a20: 91220100     	add	x0, x8, #2176
    1a24: 3ced6800     	ldr	q0, [x0, x13]
    1a28: 4fdc9a22     	fmul.2d	v2, v17, v28[1]
    1a2c: 4ee2d400     	fsub.2d	v0, v0, v2
    1a30: 912201c0     	add	x0, x14, #2176
    1a34: 3cad6800     	str	q0, [x0, x13]
    1a38: 91258100     	add	x0, x8, #2400
    1a3c: 3ced6800     	ldr	q0, [x0, x13]
    1a40: 4fde9242     	fmul.2d	v2, v18, v30[0]
    1a44: 4ee2d400     	fsub.2d	v0, v0, v2
    1a48: 912581c0     	add	x0, x14, #2400
    1a4c: 3cad6800     	str	q0, [x0, x13]
    1a50: 9125c100     	add	x0, x8, #2416
    1a54: 3ced6802     	ldr	q2, [x0, x13]
    1a58: 4fde9224     	fmul.2d	v4, v17, v30[0]
    1a5c: 4ee4d442     	fsub.2d	v2, v2, v4
    1a60: 9125c1c0     	add	x0, x14, #2416
    1a64: 3cad6802     	str	q2, [x0, x13]
    1a68: 91294100     	add	x0, x8, #2640
    1a6c: 3ced6802     	ldr	q2, [x0, x13]
    1a70: 4fde9a44     	fmul.2d	v4, v18, v30[1]
    1a74: 4ee4d442     	fsub.2d	v2, v2, v4
    1a78: 912941c0     	add	x0, x14, #2640
    1a7c: 3cad6802     	str	q2, [x0, x13]
    1a80: 91298100     	add	x0, x8, #2656
    1a84: 3ced6804     	ldr	q4, [x0, x13]
    1a88: 4fde9a26     	fmul.2d	v6, v17, v30[1]
    1a8c: 4ee6d484     	fsub.2d	v4, v4, v6
    1a90: 912981c0     	add	x0, x14, #2656
    1a94: 3cad6804     	str	q4, [x0, x13]
    1a98: 912d0100     	add	x0, x8, #2880
    1a9c: 3ced6804     	ldr	q4, [x0, x13]
    1aa0: 4fc79246     	fmul.2d	v6, v18, v7[0]
    1aa4: 4ee6d484     	fsub.2d	v4, v4, v6
    1aa8: 912d01c0     	add	x0, x14, #2880
    1aac: 3cad6804     	str	q4, [x0, x13]
    1ab0: 912d4100     	add	x0, x8, #2896
    1ab4: 3ced6806     	ldr	q6, [x0, x13]
    1ab8: 4fc79235     	fmul.2d	v21, v17, v7[0]
    1abc: 4ef5d4c6     	fsub.2d	v6, v6, v21
    1ac0: 912d41c0     	add	x0, x14, #2896
    1ac4: 3cad6806     	str	q6, [x0, x13]
    1ac8: 9130c100     	add	x0, x8, #3120
    1acc: 3ced6806     	ldr	q6, [x0, x13]
    1ad0: 4fc79a55     	fmul.2d	v21, v18, v7[1]
    1ad4: 4ef5d4c6     	fsub.2d	v6, v6, v21
    1ad8: 9130c1c0     	add	x0, x14, #3120
    1adc: 3cad6806     	str	q6, [x0, x13]
    1ae0: 91310100     	add	x0, x8, #3136
    1ae4: 3ced6815     	ldr	q21, [x0, x13]
    1ae8: 4fc79a37     	fmul.2d	v23, v17, v7[1]
    1aec: 4ef7d6b5     	fsub.2d	v21, v21, v23
    1af0: 913101c0     	add	x0, x14, #3136
    1af4: 3cad6815     	str	q21, [x0, x13]
    1af8: 91348100     	add	x0, x8, #3360
    1afc: 3ced6815     	ldr	q21, [x0, x13]
    1b00: 4fc59257     	fmul.2d	v23, v18, v5[0]
    1b04: 4ef7d6bd     	fsub.2d	v29, v21, v23
    1b08: 913481c0     	add	x0, x14, #3360
    1b0c: 3cad681d     	str	q29, [x0, x13]
    1b10: 9134c100     	add	x0, x8, #3376
    1b14: 3ced6815     	ldr	q21, [x0, x13]
    1b18: 4fc59237     	fmul.2d	v23, v17, v5[0]
    1b1c: 4ef7d6b5     	fsub.2d	v21, v21, v23
    1b20: 9134c1c0     	add	x0, x14, #3376
    1b24: 3cad6815     	str	q21, [x0, x13]
    1b28: 91384100     	add	x0, x8, #3600
    1b2c: 3ced6815     	ldr	q21, [x0, x13]
    1b30: 4fc59a57     	fmul.2d	v23, v18, v5[1]
    1b34: 4ef7d6bf     	fsub.2d	v31, v21, v23
    1b38: 913841c0     	add	x0, x14, #3600
    1b3c: 3cad681f     	str	q31, [x0, x13]
    1b40: 91388100     	add	x0, x8, #3616
    1b44: 3ced6815     	ldr	q21, [x0, x13]
    1b48: 4fc59a37     	fmul.2d	v23, v17, v5[1]
    1b4c: 4ef7d6b5     	fsub.2d	v21, v21, v23
    1b50: 913881c0     	add	x0, x14, #3616
    1b54: 3cad6815     	str	q21, [x0, x13]
    1b58: 913c0100     	add	x0, x8, #3840
    1b5c: 3ced6815     	ldr	q21, [x0, x13]
    1b60: 4fc39257     	fmul.2d	v23, v18, v3[0]
    1b64: 4ef7d6b5     	fsub.2d	v21, v21, v23
    1b68: 913c01c0     	add	x0, x14, #3840
    1b6c: 3cad6815     	str	q21, [x0, x13]
    1b70: 913c4100     	add	x0, x8, #3856
    1b74: 3ced6817     	ldr	q23, [x0, x13]
    1b78: 4fc39239     	fmul.2d	v25, v17, v3[0]
    1b7c: 4ef9d6f7     	fsub.2d	v23, v23, v25
    1b80: 913c41c0     	add	x0, x14, #3856
    1b84: 3cad6817     	str	q23, [x0, x13]
    1b88: 913fc100     	add	x0, x8, #4080
    1b8c: 3ced6817     	ldr	q23, [x0, x13]
    1b90: 4fc39a59     	fmul.2d	v25, v18, v3[1]
    1b94: 4ef9d6f7     	fsub.2d	v23, v23, v25
    1b98: 913fc1c0     	add	x0, x14, #4080
    1b9c: 3cad6817     	str	q23, [x0, x13]
    1ba0: 91400500     	add	x0, x8, #1, lsl #12     ; =4096
    1ba4: 3ced6819     	ldr	q25, [x0, x13]
    1ba8: 4fc39a3b     	fmul.2d	v27, v17, v3[1]
    1bac: 4efbd739     	fsub.2d	v25, v25, v27
    1bb0: 914005c0     	add	x0, x14, #1, lsl #12    ; =4096
    1bb4: 3cad6819     	str	q25, [x0, x13]
    1bb8: d2821c00     	mov	x0, #4320
    1bbc: 8b000100     	add	x0, x8, x0
    1bc0: 3ced6819     	ldr	q25, [x0, x13]
    1bc4: 3dc083e1     	ldr	q1, [sp, #512]
    1bc8: 4fc1925b     	fmul.2d	v27, v18, v1[0]
    1bcc: 4efbd739     	fsub.2d	v25, v25, v27
    1bd0: d2821c00     	mov	x0, #4320
    1bd4: 8b0001c0     	add	x0, x14, x0
    1bd8: 3cad6819     	str	q25, [x0, x13]
    1bdc: d2821e00     	mov	x0, #4336
    1be0: 8b000100     	add	x0, x8, x0
    1be4: 3ced681b     	ldr	q27, [x0, x13]
    1be8: 4fc19221     	fmul.2d	v1, v17, v1[0]
    1bec: 4ee1d77b     	fsub.2d	v27, v27, v1
    1bf0: d2821e00     	mov	x0, #4336
    1bf4: 8b0001c0     	add	x0, x14, x0
    1bf8: 3cad681b     	str	q27, [x0, x13]
    1bfc: d2823a00     	mov	x0, #4560
    1c00: 8b000100     	add	x0, x8, x0
    1c04: 3ced681b     	ldr	q27, [x0, x13]
    1c08: 3dc083e1     	ldr	q1, [sp, #512]
    1c0c: 4fc19a41     	fmul.2d	v1, v18, v1[1]
    1c10: 4ee1d772     	fsub.2d	v18, v27, v1
    1c14: d2823a00     	mov	x0, #4560
    1c18: 8b0001c0     	add	x0, x14, x0
    1c1c: 3cad6812     	str	q18, [x0, x13]
    1c20: d2823c00     	mov	x0, #4576
    1c24: 8b000100     	add	x0, x8, x0
    1c28: 3ced681b     	ldr	q27, [x0, x13]
    1c2c: 3dc083e1     	ldr	q1, [sp, #512]
    1c30: 4fc19a21     	fmul.2d	v1, v17, v1[1]
    1c34: 4ee1d771     	fsub.2d	v17, v27, v1
    1c38: d2823c00     	mov	x0, #4576
    1c3c: 8b0001c0     	add	x0, x14, x0
    1c40: 3cad6811     	str	q17, [x0, x13]
    1c44: 910004ac     	add	x12, x5, #1
    1c48: 1e730a71     	fmul	d17, d19, d19
    1c4c: 0f000401     	movi.2s	v1, #0
    1c50: 1e712831     	fadd	d17, d1, d17
    1c54: 1e700a01     	fmul	d1, d16, d16
    1c58: 1e612a30     	fadd	d16, d17, d1
    1c5c: 1e680901     	fmul	d1, d8, d8
    1c60: 1e612a10     	fadd	d16, d16, d1
    1c64: 1e690921     	fmul	d1, d9, d9
    1c68: 1e612a10     	fadd	d16, d16, d1
    1c6c: 1e6a0941     	fmul	d1, d10, d10
    1c70: 1e612a10     	fadd	d16, d16, d1
    1c74: 1e6b0961     	fmul	d1, d11, d11
    1c78: 1e612a10     	fadd	d16, d16, d1
    1c7c: 1e6c0981     	fmul	d1, d12, d12
    1c80: 1e612a10     	fadd	d16, d16, d1
    1c84: 1e6d09a1     	fmul	d1, d13, d13
    1c88: 1e612a10     	fadd	d16, d16, d1
    1c8c: 1e6e09c1     	fmul	d1, d14, d14
    1c90: 1e612a10     	fadd	d16, d16, d1
    1c94: 1e6f09e1     	fmul	d1, d15, d15
    1c98: 1e612a10     	fadd	d16, d16, d1
    1c9c: 1e600800     	fmul	d0, d0, d0
    1ca0: 1e602a00     	fadd	d0, d16, d0
    1ca4: 1e620841     	fmul	d1, d2, d2
    1ca8: 1e612800     	fadd	d0, d0, d1
    1cac: 1e640881     	fmul	d1, d4, d4
    1cb0: 1e612800     	fadd	d0, d0, d1
    1cb4: 1e6608c1     	fmul	d1, d6, d6
    1cb8: 1e612800     	fadd	d0, d0, d1
    1cbc: 1e7d0ba1     	fmul	d1, d29, d29
    1cc0: 1e612800     	fadd	d0, d0, d1
    1cc4: 1e7f0be1     	fmul	d1, d31, d31
    1cc8: 1e612800     	fadd	d0, d0, d1
    1ccc: 1e750aa1     	fmul	d1, d21, d21
    1cd0: 1e612800     	fadd	d0, d0, d1
    1cd4: 1e770ae1     	fmul	d1, d23, d23
    1cd8: 1e612800     	fadd	d0, d0, d1
    1cdc: 1e790b21     	fmul	d1, d25, d25
    1ce0: 1e612800     	fadd	d0, d0, d1
    1ce4: 1e720a41     	fmul	d1, d18, d18
    1ce8: 1e612810     	fadd	d16, d0, d1
    1cec: 9100114a     	add	x10, x10, #4
    1cf0: 17fffa1f     	b	0x56c <_mech_compact_numeric_5+0x56c>
    1cf4: d28000a0     	mov	x0, #5
    1cf8: f9000040     	str	x0, [x2]
    1cfc: 52926060     	mov	w0, #37635
    1d00: 72a00020     	movk	w0, #1, lsl #16
    1d04: 14000007     	b	0x1d20 <_mech_compact_numeric_5+0x1d20>
    1d08: d2801c40     	mov	x0, #226
    1d0c: f9000040     	str	x0, [x2]
    1d10: d2800080     	mov	x0, #4
    1d14: 14000003     	b	0x1d20 <_mech_compact_numeric_5+0x1d20>
    1d18: d2801a21     	mov	x1, #209
    1d1c: f9000041     	str	x1, [x2]
    1d20: f9400041     	ldr	x1, [x2]
    1d24: 910a83ff     	add	sp, sp, #672
    1d28: 6cc127e8     	ldp	d8, d9, [sp], #16
    1d2c: 6cc12fea     	ldp	d10, d11, [sp], #16
    1d30: 6cc137ec     	ldp	d12, d13, [sp], #16
    1d34: 6cc13fee     	ldp	d14, d15, [sp], #16
    1d38: a8c17bfd     	ldp	x29, x30, [sp], #16
    1d3c: d65f0fff     	retab
		...
