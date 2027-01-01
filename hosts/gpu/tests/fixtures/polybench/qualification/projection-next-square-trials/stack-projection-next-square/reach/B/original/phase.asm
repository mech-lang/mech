
/private/tmp/mech-polybench-optimization/stack-projection-next-square/qualified/entry/gramschmidt/original/entry.o:	file format mach-o arm64

Disassembly of section __TEXT,__text:

0000000000000000 <_mech_compact_numeric_5>:
       0: d503237f     	pacibsp
       4: a9bf7bfd     	stp	x29, x30, [sp, #-16]!
       8: 910003fd     	mov	x29, sp
       c: 6dbf3fee     	stp	d14, d15, [sp, #-16]!
      10: 6dbf37ec     	stp	d12, d13, [sp, #-16]!
      14: 6dbf2fea     	stp	d10, d11, [sp, #-16]!
      18: 6dbf27e8     	stp	d8, d9, [sp, #-16]!
      1c: d10ac3ff     	sub	sp, sp, #688
      20: f9403823     	ldr	x3, [x1, #112]
      24: f940002b     	ldr	x11, [x1]
      28: f940042e     	ldr	x14, [x1, #8]
      2c: f9400824     	ldr	x4, [x1, #16]
      30: f9400c24     	ldr	x4, [x1, #24]
      34: f9401024     	ldr	x4, [x1, #32]
      38: f9401424     	ldr	x4, [x1, #40]
      3c: f9401825     	ldr	x5, [x1, #48]
      40: f9401c25     	ldr	x5, [x1, #56]
      44: f9402025     	ldr	x5, [x1, #64]
      48: f9402425     	ldr	x5, [x1, #72]
      4c: f9402826     	ldr	x6, [x1, #80]
      50: f9402c26     	ldr	x6, [x1, #88]
      54: f9403026     	ldr	x6, [x1, #96]
      58: f9403420     	ldr	x0, [x1, #104]
      5c: f9403c26     	ldr	x6, [x1, #120]
      60: d2800007     	mov	x7, #0
      64: f900fbe7     	str	x7, [sp, #496]
      68: 5280000c     	mov	w12, #0
      6c: f100001f     	cmp	x0, #0
      70: 54000080     	b.eq	0x80 <_mech_compact_numeric_5+0x80>
      74: f100041f     	cmp	x0, #1
      78: 5400e5c1     	b.ne	0x1d30 <_mech_compact_numeric_5+0x1d30>
      7c: 14000003     	b	0x88 <_mech_compact_numeric_5+0x88>
      80: eb03017f     	cmp	x11, x3
      84: 540003a9     	b.ls	0xf8 <_mech_compact_numeric_5+0xf8>
      88: f9404020     	ldr	x0, [x1, #128]
      8c: f100001f     	cmp	x0, #0
      90: 9a9f17e0     	cset	x0, eq
      94: 0a000180     	and	w0, w12, w0
      98: 53001c00     	uxtb	w0, w0
      9c: b40001a0     	cbz	x0, 0xd0 <_mech_compact_numeric_5+0xd0>
      a0: d280258c     	mov	x12, #300
      a4: d2effe00     	mov	x0, #9218868437227405312
      a8: 4e080c00     	dup.2d	v0, x0
      ac: 3dc001c1     	ldr	q1, [x14]
      b0: 4e201c21     	and.16b	v1, v1, v0
      b4: 6ee08c21     	cmeq.2d	v1, v1, v0
      b8: 6ea1a421     	umaxp.4s	v1, v1, v1
      bc: 4e083c20     	mov.d	x0, v1[0]
      c0: b500e2e0     	cbnz	x0, 0x1d1c <_mech_compact_numeric_5+0x1d1c>
      c4: d100058c     	sub	x12, x12, #1
      c8: 910041ce     	add	x14, x14, #16
      cc: b5ffff0c     	cbnz	x12, 0xac <_mech_compact_numeric_5+0xac>
      d0: 52926080     	mov	w0, #37636
      d4: 72a00020     	movk	w0, #1, lsl #16
      d8: d2801d21     	mov	x1, #233
      dc: 910ac3ff     	add	sp, sp, #688
      e0: 6cc127e8     	ldp	d8, d9, [sp], #16
      e4: 6cc12fea     	ldp	d10, d11, [sp], #16
      e8: 6cc137ec     	ldp	d12, d13, [sp], #16
      ec: 6cc13fee     	ldp	d14, d15, [sp], #16
      f0: a8c17bfd     	ldp	x29, x30, [sp], #16
      f4: d65f0fff     	retab
      f8: d1000567     	sub	x7, x11, #1
      fc: f10078ff     	cmp	x7, #30
     100: 5400e0e2     	b.hs	0x1d1c <_mech_compact_numeric_5+0x1d1c>
     104: f940fbe0     	ldr	x0, [sp, #496]
     108: eb0b001f     	cmp	x0, x11
     10c: 54000aa0     	b.eq	0x260 <_mech_compact_numeric_5+0x260>
     110: d1000568     	sub	x8, x11, #1
     114: fc6878c0     	ldr	d0, [x6, x8, lsl #3]
     118: 9103c0c0     	add	x0, x6, #240
     11c: fc687801     	ldr	d1, [x0, x8, lsl #3]
     120: 910780c0     	add	x0, x6, #480
     124: fc687802     	ldr	d2, [x0, x8, lsl #3]
     128: 910b40c0     	add	x0, x6, #720
     12c: fc687803     	ldr	d3, [x0, x8, lsl #3]
     130: 910f00c0     	add	x0, x6, #960
     134: fc687804     	ldr	d4, [x0, x8, lsl #3]
     138: 9112c0c0     	add	x0, x6, #1200
     13c: fc687805     	ldr	d5, [x0, x8, lsl #3]
     140: 911680c0     	add	x0, x6, #1440
     144: fc687806     	ldr	d6, [x0, x8, lsl #3]
     148: 911a40c0     	add	x0, x6, #1680
     14c: fc687807     	ldr	d7, [x0, x8, lsl #3]
     150: 911e00c0     	add	x0, x6, #1920
     154: fc687810     	ldr	d16, [x0, x8, lsl #3]
     158: 9121c0c0     	add	x0, x6, #2160
     15c: fc687811     	ldr	d17, [x0, x8, lsl #3]
     160: 912580c0     	add	x0, x6, #2400
     164: fc687812     	ldr	d18, [x0, x8, lsl #3]
     168: 912940c0     	add	x0, x6, #2640
     16c: fc687813     	ldr	d19, [x0, x8, lsl #3]
     170: 912d00c0     	add	x0, x6, #2880
     174: fc687814     	ldr	d20, [x0, x8, lsl #3]
     178: 9130c0c0     	add	x0, x6, #3120
     17c: fc687815     	ldr	d21, [x0, x8, lsl #3]
     180: 913480c0     	add	x0, x6, #3360
     184: fc687816     	ldr	d22, [x0, x8, lsl #3]
     188: 913840c0     	add	x0, x6, #3600
     18c: fc687817     	ldr	d23, [x0, x8, lsl #3]
     190: 913c00c0     	add	x0, x6, #3840
     194: fc687818     	ldr	d24, [x0, x8, lsl #3]
     198: 913fc0c0     	add	x0, x6, #4080
     19c: fc687819     	ldr	d25, [x0, x8, lsl #3]
     1a0: d2821c00     	mov	x0, #4320
     1a4: 8b0000c0     	add	x0, x6, x0
     1a8: fc68781a     	ldr	d26, [x0, x8, lsl #3]
     1ac: d2823a00     	mov	x0, #4560
     1b0: 8b0000c0     	add	x0, x6, x0
     1b4: fc68781b     	ldr	d27, [x0, x8, lsl #3]
     1b8: 0f00041c     	movi.2s	v28, #0
     1bc: 1e600800     	fmul	d0, d0, d0
     1c0: 1e602b80     	fadd	d0, d28, d0
     1c4: 1e610821     	fmul	d1, d1, d1
     1c8: 1e612800     	fadd	d0, d0, d1
     1cc: 1e620841     	fmul	d1, d2, d2
     1d0: 1e612800     	fadd	d0, d0, d1
     1d4: 1e630861     	fmul	d1, d3, d3
     1d8: 1e612800     	fadd	d0, d0, d1
     1dc: 1e640881     	fmul	d1, d4, d4
     1e0: 1e612800     	fadd	d0, d0, d1
     1e4: 1e6508a1     	fmul	d1, d5, d5
     1e8: 1e612800     	fadd	d0, d0, d1
     1ec: 1e6608c1     	fmul	d1, d6, d6
     1f0: 1e612800     	fadd	d0, d0, d1
     1f4: 1e6708e1     	fmul	d1, d7, d7
     1f8: 1e612800     	fadd	d0, d0, d1
     1fc: 1e700a01     	fmul	d1, d16, d16
     200: 1e612800     	fadd	d0, d0, d1
     204: 1e710a21     	fmul	d1, d17, d17
     208: 1e612800     	fadd	d0, d0, d1
     20c: 1e720a41     	fmul	d1, d18, d18
     210: 1e612800     	fadd	d0, d0, d1
     214: 1e730a61     	fmul	d1, d19, d19
     218: 1e612800     	fadd	d0, d0, d1
     21c: 1e740a81     	fmul	d1, d20, d20
     220: 1e612800     	fadd	d0, d0, d1
     224: 1e750aa1     	fmul	d1, d21, d21
     228: 1e612800     	fadd	d0, d0, d1
     22c: 1e760ac1     	fmul	d1, d22, d22
     230: 1e612800     	fadd	d0, d0, d1
     234: 1e770ae1     	fmul	d1, d23, d23
     238: 1e612800     	fadd	d0, d0, d1
     23c: 1e780b01     	fmul	d1, d24, d24
     240: 1e612800     	fadd	d0, d0, d1
     244: 1e790b21     	fmul	d1, d25, d25
     248: 1e612800     	fadd	d0, d0, d1
     24c: 1e7a0b41     	fmul	d1, d26, d26
     250: 1e612800     	fadd	d0, d0, d1
     254: 1e7b0b61     	fmul	d1, d27, d27
     258: 1e612800     	fadd	d0, d0, d1
     25c: 14000002     	b	0x264 <_mech_compact_numeric_5+0x264>
     260: fd40ffe0     	ldr	d0, [sp, #504]
     264: 4e083c00     	mov.d	x0, v0[0]
     268: 924c2800     	and	x0, x0, #0x7ff0000000000000
     26c: d2effe08     	mov	x8, #9218868437227405312
     270: eb08001f     	cmp	x0, x8
     274: 5400d540     	b.eq	0x1d1c <_mech_compact_numeric_5+0x1d1c>
     278: f10078ff     	cmp	x7, #30
     27c: 5400d502     	b.hs	0x1d1c <_mech_compact_numeric_5+0x1d1c>
     280: d1000567     	sub	x7, x11, #1
     284: fc6778c4     	ldr	d4, [x6, x7, lsl #3]
     288: 9103c0c8     	add	x8, x6, #240
     28c: fc677905     	ldr	d5, [x8, x7, lsl #3]
     290: 1e604083     	fmov	d3, d4
     294: 6e1804a3     	mov.d	v3[1], v5[0]
     298: 1e61c000     	fsqrt	d0, d0
     29c: 4e080411     	dup.2d	v17, v0[0]
     2a0: 6e71fc64     	fdiv.2d	v4, v3, v17
     2a4: fc2778a4     	str	d4, [x5, x7, lsl #3]
     2a8: 5e180487     	mov	d7, v4[1]
     2ac: 9103c0a8     	add	x8, x5, #240
     2b0: fc277907     	str	d7, [x8, x7, lsl #3]
     2b4: 3d80abe7     	str	q7, [sp, #672]
     2b8: 910780c8     	add	x8, x6, #480
     2bc: fc677907     	ldr	d7, [x8, x7, lsl #3]
     2c0: 910b40c8     	add	x8, x6, #720
     2c4: fc677910     	ldr	d16, [x8, x7, lsl #3]
     2c8: 1e6040e5     	fmov	d5, d7
     2cc: 6e180605     	mov.d	v5[1], v16[0]
     2d0: 6e71fca6     	fdiv.2d	v6, v5, v17
     2d4: 910780a8     	add	x8, x5, #480
     2d8: fc277906     	str	d6, [x8, x7, lsl #3]
     2dc: 5e1804de     	mov	d30, v6[1]
     2e0: 910b40a8     	add	x8, x5, #720
     2e4: fc27791e     	str	d30, [x8, x7, lsl #3]
     2e8: 3d80a7fe     	str	q30, [sp, #656]
     2ec: 910f00c8     	add	x8, x6, #960
     2f0: fc677910     	ldr	d16, [x8, x7, lsl #3]
     2f4: 9112c0c8     	add	x8, x6, #1200
     2f8: fc677912     	ldr	d18, [x8, x7, lsl #3]
     2fc: 1e604207     	fmov	d7, d16
     300: 6e180647     	mov.d	v7[1], v18[0]
     304: 6e71fcff     	fdiv.2d	v31, v7, v17
     308: 910f00a8     	add	x8, x5, #960
     30c: fc27791f     	str	d31, [x8, x7, lsl #3]
     310: 5e1807f9     	mov	d25, v31[1]
     314: 9112c0a9     	add	x9, x5, #1200
     318: fc277939     	str	d25, [x9, x7, lsl #3]
     31c: 3d80a3f9     	str	q25, [sp, #640]
     320: 911680c9     	add	x9, x6, #1440
     324: fc677930     	ldr	d16, [x9, x7, lsl #3]
     328: 911a40c9     	add	x9, x6, #1680
     32c: fc677932     	ldr	d18, [x9, x7, lsl #3]
     330: 1e604210     	fmov	d16, d16
     334: 6e180650     	mov.d	v16[1], v18[0]
     338: 6e71fe1d     	fdiv.2d	v29, v16, v17
     33c: 911680aa     	add	x10, x5, #1440
     340: fc27795d     	str	d29, [x10, x7, lsl #3]
     344: 5e1807a5     	mov	d5, v29[1]
     348: 3d809fe5     	str	q5, [sp, #624]
     34c: 911a40ad     	add	x13, x5, #1680
     350: fc2779a5     	str	d5, [x13, x7, lsl #3]
     354: 911e00cd     	add	x13, x6, #1920
     358: fc6779b0     	ldr	d16, [x13, x7, lsl #3]
     35c: 9121c0cd     	add	x13, x6, #2160
     360: fc6779b2     	ldr	d18, [x13, x7, lsl #3]
     364: 1e604210     	fmov	d16, d16
     368: 6e180650     	mov.d	v16[1], v18[0]
     36c: 6e71fe1b     	fdiv.2d	v27, v16, v17
     370: 911e00ad     	add	x13, x5, #1920
     374: fc2779bb     	str	d27, [x13, x7, lsl #3]
     378: 5e18077c     	mov	d28, v27[1]
     37c: 3d809bfc     	str	q28, [sp, #608]
     380: 9121c0ad     	add	x13, x5, #2160
     384: fc2779bc     	str	d28, [x13, x7, lsl #3]
     388: 912580cd     	add	x13, x6, #2400
     38c: fc6779b0     	ldr	d16, [x13, x7, lsl #3]
     390: 912940cd     	add	x13, x6, #2640
     394: fc6779b2     	ldr	d18, [x13, x7, lsl #3]
     398: 1e604210     	fmov	d16, d16
     39c: 6e180650     	mov.d	v16[1], v18[0]
     3a0: 6e71fe19     	fdiv.2d	v25, v16, v17
     3a4: 912580af     	add	x15, x5, #2400
     3a8: fc2779f9     	str	d25, [x15, x7, lsl #3]
     3ac: 5e18073a     	mov	d26, v25[1]
     3b0: 3d8097fa     	str	q26, [sp, #592]
     3b4: 912940af     	add	x15, x5, #2640
     3b8: fc2779fa     	str	d26, [x15, x7, lsl #3]
     3bc: 912d00cf     	add	x15, x6, #2880
     3c0: fc6779f2     	ldr	d18, [x15, x7, lsl #3]
     3c4: 9130c0cf     	add	x15, x6, #3120
     3c8: fc6779f3     	ldr	d19, [x15, x7, lsl #3]
     3cc: 1e604250     	fmov	d16, d18
     3d0: 6e180670     	mov.d	v16[1], v19[0]
     3d4: 6e71fe10     	fdiv.2d	v16, v16, v17
     3d8: 912d00a0     	add	x0, x5, #2880
     3dc: fc277810     	str	d16, [x0, x7, lsl #3]
     3e0: 5e180613     	mov	d19, v16[1]
     3e4: 9130c0a0     	add	x0, x5, #3120
     3e8: fc277813     	str	d19, [x0, x7, lsl #3]
     3ec: 3d8093f3     	str	q19, [sp, #576]
     3f0: 913480c0     	add	x0, x6, #3360
     3f4: fc677813     	ldr	d19, [x0, x7, lsl #3]
     3f8: 913840c0     	add	x0, x6, #3600
     3fc: fc677814     	ldr	d20, [x0, x7, lsl #3]
     400: 1e604272     	fmov	d18, d19
     404: 6e180692     	mov.d	v18[1], v20[0]
     408: 6e71fe52     	fdiv.2d	v18, v18, v17
     40c: 913480a0     	add	x0, x5, #3360
     410: fc277812     	str	d18, [x0, x7, lsl #3]
     414: 5e180658     	mov	d24, v18[1]
     418: 3d808ff8     	str	q24, [sp, #560]
     41c: 913840a0     	add	x0, x5, #3600
     420: fc277818     	str	d24, [x0, x7, lsl #3]
     424: 913c00c0     	add	x0, x6, #3840
     428: fc677815     	ldr	d21, [x0, x7, lsl #3]
     42c: 913fc0c0     	add	x0, x6, #4080
     430: fc677816     	ldr	d22, [x0, x7, lsl #3]
     434: 1e6042b3     	fmov	d19, d21
     438: 6e1806d3     	mov.d	v19[1], v22[0]
     43c: 6e71fe74     	fdiv.2d	v20, v19, v17
     440: 913c00a0     	add	x0, x5, #3840
     444: fc277814     	str	d20, [x0, x7, lsl #3]
     448: 5e180697     	mov	d23, v20[1]
     44c: 913fc0a0     	add	x0, x5, #4080
     450: fc277817     	str	d23, [x0, x7, lsl #3]
     454: 3d808bf7     	str	q23, [sp, #544]
     458: d2821c00     	mov	x0, #4320
     45c: 8b0000c0     	add	x0, x6, x0
     460: fc677818     	ldr	d24, [x0, x7, lsl #3]
     464: d2823a00     	mov	x0, #4560
     468: 8b0000c0     	add	x0, x6, x0
     46c: fc67781a     	ldr	d26, [x0, x7, lsl #3]
     470: 1e604315     	fmov	d21, d24
     474: 6e180755     	mov.d	v21[1], v26[0]
     478: 6e71feb6     	fdiv.2d	v22, v21, v17
     47c: 3d8087f6     	str	q22, [sp, #528]
     480: d2821c00     	mov	x0, #4320
     484: 8b0000a0     	add	x0, x5, x0
     488: 3dc087e1     	ldr	q1, [sp, #528]
     48c: fc277801     	str	d1, [x0, x7, lsl #3]
     490: 5e180438     	mov	d24, v1[1]
     494: 3d8083f8     	str	q24, [sp, #512]
     498: d2823a00     	mov	x0, #4560
     49c: 8b0000a0     	add	x0, x5, x0
     4a0: fc277818     	str	d24, [x0, x7, lsl #3]
     4a4: 4f00e418     	movi.16b	v24, #0
     4a8: d2effe00     	mov	x0, #9218868437227405312
     4ac: 4e080c1a     	dup.2d	v26, x0
     4b0: 4e3a1c9c     	and.16b	v28, v4, v26
     4b4: 6efa8f9c     	cmeq.2d	v28, v28, v26
     4b8: 4ebc1f18     	orr.16b	v24, v24, v28
     4bc: 4e3a1cdc     	and.16b	v28, v6, v26
     4c0: 6efa8f9c     	cmeq.2d	v28, v28, v26
     4c4: 4ebc1f18     	orr.16b	v24, v24, v28
     4c8: 4e3a1ffc     	and.16b	v28, v31, v26
     4cc: 6efa8f9c     	cmeq.2d	v28, v28, v26
     4d0: 4ebc1f18     	orr.16b	v24, v24, v28
     4d4: 4e3a1fbc     	and.16b	v28, v29, v26
     4d8: 6efa8f9c     	cmeq.2d	v28, v28, v26
     4dc: 4ebc1f18     	orr.16b	v24, v24, v28
     4e0: 4e3a1f7c     	and.16b	v28, v27, v26
     4e4: 6efa8f9c     	cmeq.2d	v28, v28, v26
     4e8: 4ebc1f18     	orr.16b	v24, v24, v28
     4ec: 4e3a1f3c     	and.16b	v28, v25, v26
     4f0: 6efa8f9c     	cmeq.2d	v28, v28, v26
     4f4: 4ebc1f18     	orr.16b	v24, v24, v28
     4f8: 4e3a1e1c     	and.16b	v28, v16, v26
     4fc: 6efa8f9c     	cmeq.2d	v28, v28, v26
     500: 4ebc1f18     	orr.16b	v24, v24, v28
     504: 4e3a1e5c     	and.16b	v28, v18, v26
     508: 6efa8f9c     	cmeq.2d	v28, v28, v26
     50c: 4ebc1f18     	orr.16b	v24, v24, v28
     510: 4e3a1e9c     	and.16b	v28, v20, v26
     514: 6efa8f9c     	cmeq.2d	v28, v28, v26
     518: 4ebc1f18     	orr.16b	v24, v24, v28
     51c: 3dc087fe     	ldr	q30, [sp, #528]
     520: 4e3a1fdc     	and.16b	v28, v30, v26
     524: 6efa8f9a     	cmeq.2d	v26, v28, v26
     528: 4eba1f18     	orr.16b	v24, v24, v26
     52c: 6eb8a717     	umaxp.4s	v23, v24, v24
     530: 4e083ee0     	mov.d	x0, v23[0]
     534: b500bf40     	cbnz	x0, 0x1d1c <_mech_compact_numeric_5+0x1d1c>
     538: 4e083c00     	mov.d	x0, v0[0]
     53c: 924c2800     	and	x0, x0, #0x7ff0000000000000
     540: d2effe08     	mov	x8, #9218868437227405312
     544: eb08001f     	cmp	x0, x8
     548: 5400bea0     	b.eq	0x1d1c <_mech_compact_numeric_5+0x1d1c>
     54c: d2801e00     	mov	x0, #240
     550: d1000568     	sub	x8, x11, #1
     554: 9b001109     	madd	x9, x8, x0, x4
     558: fc277920     	str	d0, [x9, x7, lsl #3]
     55c: d2800000     	mov	x0, #0
     560: f900fbe0     	str	x0, [sp, #496]
     564: f100797f     	cmp	x11, #30
     568: 9a9f27e7     	cset	x7, lo
     56c: f100797f     	cmp	x11, #30
     570: 54003302     	b.hs	0xbd0 <_mech_compact_numeric_5+0xbd0>
     574: aa0b03e8     	mov	x8, x11
     578: f1006d1f     	cmp	x8, #27
     57c: 54006383     	b.lo	0x11ec <_mech_compact_numeric_5+0x11ec>
     580: f100751f     	cmp	x8, #29
     584: 54003383     	b.lo	0xbf4 <_mech_compact_numeric_5+0xbf4>
     588: f100791f     	cmp	x8, #30
     58c: 54003222     	b.hs	0xbd0 <_mech_compact_numeric_5+0xbd0>
     590: fc6878c0     	ldr	d0, [x6, x8, lsl #3]
     594: 9103c0c0     	add	x0, x6, #240
     598: fc687802     	ldr	d2, [x0, x8, lsl #3]
     59c: 910780c0     	add	x0, x6, #480
     5a0: fc687803     	ldr	d3, [x0, x8, lsl #3]
     5a4: 910b40c0     	add	x0, x6, #720
     5a8: fc687805     	ldr	d5, [x0, x8, lsl #3]
     5ac: 910f00c0     	add	x0, x6, #960
     5b0: fc687807     	ldr	d7, [x0, x8, lsl #3]
     5b4: 9112c0c0     	add	x0, x6, #1200
     5b8: fc687811     	ldr	d17, [x0, x8, lsl #3]
     5bc: 911680c0     	add	x0, x6, #1440
     5c0: fc687813     	ldr	d19, [x0, x8, lsl #3]
     5c4: 911a40c0     	add	x0, x6, #1680
     5c8: fc687815     	ldr	d21, [x0, x8, lsl #3]
     5cc: 911e00c0     	add	x0, x6, #1920
     5d0: fc687817     	ldr	d23, [x0, x8, lsl #3]
     5d4: 9121c0c0     	add	x0, x6, #2160
     5d8: fc687818     	ldr	d24, [x0, x8, lsl #3]
     5dc: 912580c0     	add	x0, x6, #2400
     5e0: fc68781a     	ldr	d26, [x0, x8, lsl #3]
     5e4: 912940c0     	add	x0, x6, #2640
     5e8: fc68781c     	ldr	d28, [x0, x8, lsl #3]
     5ec: 912d00c0     	add	x0, x6, #2880
     5f0: fc687808     	ldr	d8, [x0, x8, lsl #3]
     5f4: 9130c0c0     	add	x0, x6, #3120
     5f8: fc687809     	ldr	d9, [x0, x8, lsl #3]
     5fc: 913480c0     	add	x0, x6, #3360
     600: fc68780a     	ldr	d10, [x0, x8, lsl #3]
     604: 913840c0     	add	x0, x6, #3600
     608: fc68780b     	ldr	d11, [x0, x8, lsl #3]
     60c: 913c00c0     	add	x0, x6, #3840
     610: fc68780c     	ldr	d12, [x0, x8, lsl #3]
     614: 913fc0c0     	add	x0, x6, #4080
     618: fc68780d     	ldr	d13, [x0, x8, lsl #3]
     61c: d2821c00     	mov	x0, #4320
     620: 8b0000c0     	add	x0, x6, x0
     624: fc68780e     	ldr	d14, [x0, x8, lsl #3]
     628: d2823a00     	mov	x0, #4560
     62c: 8b0000c0     	add	x0, x6, x0
     630: fc68780f     	ldr	d15, [x0, x8, lsl #3]
     634: 0f000401     	movi.2s	v1, #0
     638: 1e600880     	fmul	d0, d4, d0
     63c: 1e602820     	fadd	d0, d1, d0
     640: 3dc0abfe     	ldr	q30, [sp, #672]
     644: 1e620bc2     	fmul	d2, d30, d2
     648: 1e622800     	fadd	d0, d0, d2
     64c: 1e6308c2     	fmul	d2, d6, d3
     650: 1e622800     	fadd	d0, d0, d2
     654: 3dc0a7fe     	ldr	q30, [sp, #656]
     658: 1e650bc2     	fmul	d2, d30, d5
     65c: 1e622800     	fadd	d0, d0, d2
     660: 1e670be2     	fmul	d2, d31, d7
     664: 1e622800     	fadd	d0, d0, d2
     668: 3dc0a3e2     	ldr	q2, [sp, #640]
     66c: 1e710843     	fmul	d3, d2, d17
     670: 1e632800     	fadd	d0, d0, d3
     674: 1e730ba2     	fmul	d2, d29, d19
     678: 1e622800     	fadd	d0, d0, d2
     67c: 3dc09fe5     	ldr	q5, [sp, #624]
     680: 1e7508a2     	fmul	d2, d5, d21
     684: 1e622800     	fadd	d0, d0, d2
     688: 1e770b62     	fmul	d2, d27, d23
     68c: 1e622800     	fadd	d0, d0, d2
     690: 3dc09be2     	ldr	q2, [sp, #608]
     694: 1e780842     	fmul	d2, d2, d24
     698: 1e622800     	fadd	d0, d0, d2
     69c: 1e7a0b22     	fmul	d2, d25, d26
     6a0: 1e622800     	fadd	d0, d0, d2
     6a4: 3dc097fa     	ldr	q26, [sp, #592]
     6a8: 1e7c0b42     	fmul	d2, d26, d28
     6ac: 1e622800     	fadd	d0, d0, d2
     6b0: 1e680a02     	fmul	d2, d16, d8
     6b4: 1e622800     	fadd	d0, d0, d2
     6b8: 3dc093f3     	ldr	q19, [sp, #576]
     6bc: 1e690a62     	fmul	d2, d19, d9
     6c0: 1e622800     	fadd	d0, d0, d2
     6c4: 1e6a0a42     	fmul	d2, d18, d10
     6c8: 1e622800     	fadd	d0, d0, d2
     6cc: 3dc08ff8     	ldr	q24, [sp, #560]
     6d0: 1e6b0b02     	fmul	d2, d24, d11
     6d4: 1e622800     	fadd	d0, d0, d2
     6d8: 1e6c0a82     	fmul	d2, d20, d12
     6dc: 1e622800     	fadd	d0, d0, d2
     6e0: 3dc08bf7     	ldr	q23, [sp, #544]
     6e4: 1e6d0ae2     	fmul	d2, d23, d13
     6e8: 1e622800     	fadd	d0, d0, d2
     6ec: 3dc087f1     	ldr	q17, [sp, #528]
     6f0: 1e6e0a22     	fmul	d2, d17, d14
     6f4: 1e622800     	fadd	d0, d0, d2
     6f8: 3dc083f8     	ldr	q24, [sp, #512]
     6fc: 1e6f0b02     	fmul	d2, d24, d15
     700: 1e622800     	fadd	d0, d0, d2
     704: fc287920     	str	d0, [x9, x8, lsl #3]
     708: eb0b011f     	cmp	x8, x11
     70c: 54001040     	b.eq	0x914 <_mech_compact_numeric_5+0x914>
     710: fc6878c1     	ldr	d1, [x6, x8, lsl #3]
     714: 1e600882     	fmul	d2, d4, d0
     718: 1e623821     	fsub	d1, d1, d2
     71c: fc2879c1     	str	d1, [x14, x8, lsl #3]
     720: 9103c0c0     	add	x0, x6, #240
     724: fc687801     	ldr	d1, [x0, x8, lsl #3]
     728: 3dc0abe7     	ldr	q7, [sp, #672]
     72c: 1e6008e2     	fmul	d2, d7, d0
     730: 1e623821     	fsub	d1, d1, d2
     734: 9103c1c0     	add	x0, x14, #240
     738: fc287801     	str	d1, [x0, x8, lsl #3]
     73c: 910780c0     	add	x0, x6, #480
     740: fc687801     	ldr	d1, [x0, x8, lsl #3]
     744: 1e6008c2     	fmul	d2, d6, d0
     748: 1e623821     	fsub	d1, d1, d2
     74c: 910781c0     	add	x0, x14, #480
     750: fc287801     	str	d1, [x0, x8, lsl #3]
     754: 910b40c0     	add	x0, x6, #720
     758: fc687801     	ldr	d1, [x0, x8, lsl #3]
     75c: 1e600bc2     	fmul	d2, d30, d0
     760: 1e623821     	fsub	d1, d1, d2
     764: 910b41c0     	add	x0, x14, #720
     768: fc287801     	str	d1, [x0, x8, lsl #3]
     76c: 910f00c0     	add	x0, x6, #960
     770: fc687801     	ldr	d1, [x0, x8, lsl #3]
     774: 1e600be2     	fmul	d2, d31, d0
     778: 1e623821     	fsub	d1, d1, d2
     77c: 910f01c0     	add	x0, x14, #960
     780: fc287801     	str	d1, [x0, x8, lsl #3]
     784: 9112c0c0     	add	x0, x6, #1200
     788: fc687801     	ldr	d1, [x0, x8, lsl #3]
     78c: 3dc0a3f6     	ldr	q22, [sp, #640]
     790: 1e600ac2     	fmul	d2, d22, d0
     794: 1e623821     	fsub	d1, d1, d2
     798: 9112c1c0     	add	x0, x14, #1200
     79c: fc287801     	str	d1, [x0, x8, lsl #3]
     7a0: 911680c0     	add	x0, x6, #1440
     7a4: fc687801     	ldr	d1, [x0, x8, lsl #3]
     7a8: 1e600ba2     	fmul	d2, d29, d0
     7ac: 1e623821     	fsub	d1, d1, d2
     7b0: 911681c0     	add	x0, x14, #1440
     7b4: fc287801     	str	d1, [x0, x8, lsl #3]
     7b8: 911a40c0     	add	x0, x6, #1680
     7bc: fc687801     	ldr	d1, [x0, x8, lsl #3]
     7c0: 1e6008a2     	fmul	d2, d5, d0
     7c4: 1e623821     	fsub	d1, d1, d2
     7c8: 911a41c0     	add	x0, x14, #1680
     7cc: fc287801     	str	d1, [x0, x8, lsl #3]
     7d0: 911e00c0     	add	x0, x6, #1920
     7d4: fc687801     	ldr	d1, [x0, x8, lsl #3]
     7d8: 1e600b62     	fmul	d2, d27, d0
     7dc: 1e623821     	fsub	d1, d1, d2
     7e0: 911e01c0     	add	x0, x14, #1920
     7e4: fc287801     	str	d1, [x0, x8, lsl #3]
     7e8: 9121c0c0     	add	x0, x6, #2160
     7ec: fc687801     	ldr	d1, [x0, x8, lsl #3]
     7f0: 3dc09bfc     	ldr	q28, [sp, #608]
     7f4: 1e600b82     	fmul	d2, d28, d0
     7f8: 1e623821     	fsub	d1, d1, d2
     7fc: 9121c1c0     	add	x0, x14, #2160
     800: fc287801     	str	d1, [x0, x8, lsl #3]
     804: 912580c0     	add	x0, x6, #2400
     808: fc687801     	ldr	d1, [x0, x8, lsl #3]
     80c: 1e600b22     	fmul	d2, d25, d0
     810: 1e623821     	fsub	d1, d1, d2
     814: 912581c0     	add	x0, x14, #2400
     818: fc287801     	str	d1, [x0, x8, lsl #3]
     81c: 912940c0     	add	x0, x6, #2640
     820: fc687801     	ldr	d1, [x0, x8, lsl #3]
     824: 1e600b42     	fmul	d2, d26, d0
     828: 1e623821     	fsub	d1, d1, d2
     82c: 912941c0     	add	x0, x14, #2640
     830: fc287801     	str	d1, [x0, x8, lsl #3]
     834: 912d00c0     	add	x0, x6, #2880
     838: fc687801     	ldr	d1, [x0, x8, lsl #3]
     83c: 1e600a02     	fmul	d2, d16, d0
     840: 1e623821     	fsub	d1, d1, d2
     844: 912d01c0     	add	x0, x14, #2880
     848: fc287801     	str	d1, [x0, x8, lsl #3]
     84c: 9130c0c0     	add	x0, x6, #3120
     850: fc687801     	ldr	d1, [x0, x8, lsl #3]
     854: 1e600a62     	fmul	d2, d19, d0
     858: 1e623821     	fsub	d1, d1, d2
     85c: 9130c1c0     	add	x0, x14, #3120
     860: fc287801     	str	d1, [x0, x8, lsl #3]
     864: 913480c0     	add	x0, x6, #3360
     868: fc687801     	ldr	d1, [x0, x8, lsl #3]
     86c: 1e600a42     	fmul	d2, d18, d0
     870: 1e623821     	fsub	d1, d1, d2
     874: 913481c0     	add	x0, x14, #3360
     878: fc287801     	str	d1, [x0, x8, lsl #3]
     87c: 913840c0     	add	x0, x6, #3600
     880: fc687801     	ldr	d1, [x0, x8, lsl #3]
     884: 3dc08ff8     	ldr	q24, [sp, #560]
     888: 1e600b02     	fmul	d2, d24, d0
     88c: 1e623821     	fsub	d1, d1, d2
     890: 913841c0     	add	x0, x14, #3600
     894: fc287801     	str	d1, [x0, x8, lsl #3]
     898: 913c00c0     	add	x0, x6, #3840
     89c: fc687801     	ldr	d1, [x0, x8, lsl #3]
     8a0: 1e600a82     	fmul	d2, d20, d0
     8a4: 1e623821     	fsub	d1, d1, d2
     8a8: 913c01c0     	add	x0, x14, #3840
     8ac: fc287801     	str	d1, [x0, x8, lsl #3]
     8b0: 913fc0c0     	add	x0, x6, #4080
     8b4: fc687802     	ldr	d2, [x0, x8, lsl #3]
     8b8: 1e600ae1     	fmul	d1, d23, d0
     8bc: 1e613841     	fsub	d1, d2, d1
     8c0: 913fc1c9     	add	x9, x14, #4080
     8c4: fc287921     	str	d1, [x9, x8, lsl #3]
     8c8: d2821c00     	mov	x0, #4320
     8cc: 8b0000c9     	add	x9, x6, x0
     8d0: fc687924     	ldr	d4, [x9, x8, lsl #3]
     8d4: 3dc087f4     	ldr	q20, [sp, #528]
     8d8: 1e600a82     	fmul	d2, d20, d0
     8dc: 1e623882     	fsub	d2, d4, d2
     8e0: d2821c09     	mov	x9, #4320
     8e4: 8b0901c9     	add	x9, x14, x9
     8e8: fc287922     	str	d2, [x9, x8, lsl #3]
     8ec: d2823a09     	mov	x9, #4560
     8f0: 8b0900c6     	add	x6, x6, x9
     8f4: fc6878c5     	ldr	d5, [x6, x8, lsl #3]
     8f8: 3dc083f8     	ldr	q24, [sp, #512]
     8fc: 1e600b03     	fmul	d3, d24, d0
     900: 1e6338a3     	fsub	d3, d5, d3
     904: d2823a06     	mov	x6, #4560
     908: 8b0601c6     	add	x6, x14, x6
     90c: fc2878c3     	str	d3, [x6, x8, lsl #3]
     910: 140000b0     	b	0xbd0 <_mech_compact_numeric_5+0xbd0>
     914: fc6878c5     	ldr	d5, [x6, x8, lsl #3]
     918: 1e600887     	fmul	d7, d4, d0
     91c: 1e6738b1     	fsub	d17, d5, d7
     920: fc2879d1     	str	d17, [x14, x8, lsl #3]
     924: 9103c0c9     	add	x9, x6, #240
     928: fc687927     	ldr	d7, [x9, x8, lsl #3]
     92c: 3dc0abf3     	ldr	q19, [sp, #672]
     930: 1e600a73     	fmul	d19, d19, d0
     934: 1e7338f5     	fsub	d21, d7, d19
     938: 9103c1c9     	add	x9, x14, #240
     93c: fc287935     	str	d21, [x9, x8, lsl #3]
     940: 910780c9     	add	x9, x6, #480
     944: fc687933     	ldr	d19, [x9, x8, lsl #3]
     948: 1e6008c7     	fmul	d7, d6, d0
     94c: 1e673a73     	fsub	d19, d19, d7
     950: 910781c9     	add	x9, x14, #480
     954: fc287933     	str	d19, [x9, x8, lsl #3]
     958: 910b40c9     	add	x9, x6, #720
     95c: fc687937     	ldr	d23, [x9, x8, lsl #3]
     960: 1e600bd8     	fmul	d24, d30, d0
     964: 1e783af7     	fsub	d23, d23, d24
     968: 910b41c9     	add	x9, x14, #720
     96c: fc287937     	str	d23, [x9, x8, lsl #3]
     970: 910f00c9     	add	x9, x6, #960
     974: fc687938     	ldr	d24, [x9, x8, lsl #3]
     978: 1e600bfa     	fmul	d26, d31, d0
     97c: 1e7a3b18     	fsub	d24, d24, d26
     980: 910f01c9     	add	x9, x14, #960
     984: fc287938     	str	d24, [x9, x8, lsl #3]
     988: 9112c0c9     	add	x9, x6, #1200
     98c: fc68793a     	ldr	d26, [x9, x8, lsl #3]
     990: 3dc0a3f6     	ldr	q22, [sp, #640]
     994: 1e600adc     	fmul	d28, d22, d0
     998: 1e7c3b5e     	fsub	d30, d26, d28
     99c: 9112c1ca     	add	x10, x14, #1200
     9a0: fc28795e     	str	d30, [x10, x8, lsl #3]
     9a4: 911680ca     	add	x10, x6, #1440
     9a8: fc68795a     	ldr	d26, [x10, x8, lsl #3]
     9ac: 1e600bbc     	fmul	d28, d29, d0
     9b0: 1e7c3b5d     	fsub	d29, d26, d28
     9b4: 911681cd     	add	x13, x14, #1440
     9b8: fc2879bd     	str	d29, [x13, x8, lsl #3]
     9bc: 911a40cd     	add	x13, x6, #1680
     9c0: fc6879ba     	ldr	d26, [x13, x8, lsl #3]
     9c4: 3dc09fe5     	ldr	q5, [sp, #624]
     9c8: 1e6008bc     	fmul	d28, d5, d0
     9cc: 1e7c3b5a     	fsub	d26, d26, d28
     9d0: 911a41cd     	add	x13, x14, #1680
     9d4: fc2879ba     	str	d26, [x13, x8, lsl #3]
     9d8: 911e00cd     	add	x13, x6, #1920
     9dc: fc6879bc     	ldr	d28, [x13, x8, lsl #3]
     9e0: 1e600b7b     	fmul	d27, d27, d0
     9e4: 1e7b3b9b     	fsub	d27, d28, d27
     9e8: 911e01cd     	add	x13, x14, #1920
     9ec: fc2879bb     	str	d27, [x13, x8, lsl #3]
     9f0: 9121c0cd     	add	x13, x6, #2160
     9f4: fc6879bc     	ldr	d28, [x13, x8, lsl #3]
     9f8: 3dc09be2     	ldr	q2, [sp, #608]
     9fc: 1e60085f     	fmul	d31, d2, d0
     a00: 1e7f3b9c     	fsub	d28, d28, d31
     a04: 9121c1cf     	add	x15, x14, #2160
     a08: fc2879fc     	str	d28, [x15, x8, lsl #3]
     a0c: 912580cf     	add	x15, x6, #2400
     a10: fc6879ff     	ldr	d31, [x15, x8, lsl #3]
     a14: 1e600b39     	fmul	d25, d25, d0
     a18: 1e793bf9     	fsub	d25, d31, d25
     a1c: 912581cf     	add	x15, x14, #2400
     a20: fc2879f9     	str	d25, [x15, x8, lsl #3]
     a24: 912940cf     	add	x15, x6, #2640
     a28: fc6879ff     	ldr	d31, [x15, x8, lsl #3]
     a2c: 3dc097e2     	ldr	q2, [sp, #592]
     a30: 1e600842     	fmul	d2, d2, d0
     a34: 1e623bff     	fsub	d31, d31, d2
     a38: 912941c0     	add	x0, x14, #2640
     a3c: fc28781f     	str	d31, [x0, x8, lsl #3]
     a40: 912d00c0     	add	x0, x6, #2880
     a44: fc687802     	ldr	d2, [x0, x8, lsl #3]
     a48: 1e600a03     	fmul	d3, d16, d0
     a4c: 1e633842     	fsub	d2, d2, d3
     a50: 912d01c0     	add	x0, x14, #2880
     a54: fc287802     	str	d2, [x0, x8, lsl #3]
     a58: 9130c0c0     	add	x0, x6, #3120
     a5c: fc687803     	ldr	d3, [x0, x8, lsl #3]
     a60: 3dc093e4     	ldr	q4, [sp, #576]
     a64: 1e600884     	fmul	d4, d4, d0
     a68: 1e643863     	fsub	d3, d3, d4
     a6c: 9130c1c0     	add	x0, x14, #3120
     a70: fc287803     	str	d3, [x0, x8, lsl #3]
     a74: 913480c0     	add	x0, x6, #3360
     a78: fc687804     	ldr	d4, [x0, x8, lsl #3]
     a7c: 1e600a45     	fmul	d5, d18, d0
     a80: 1e653884     	fsub	d4, d4, d5
     a84: 913481c0     	add	x0, x14, #3360
     a88: fc287804     	str	d4, [x0, x8, lsl #3]
     a8c: 913840c0     	add	x0, x6, #3600
     a90: fc687805     	ldr	d5, [x0, x8, lsl #3]
     a94: 3dc08ff0     	ldr	q16, [sp, #560]
     a98: 1e600a06     	fmul	d6, d16, d0
     a9c: 1e6638a5     	fsub	d5, d5, d6
     aa0: 913841c0     	add	x0, x14, #3600
     aa4: fc287805     	str	d5, [x0, x8, lsl #3]
     aa8: 913c00c0     	add	x0, x6, #3840
     aac: fc687806     	ldr	d6, [x0, x8, lsl #3]
     ab0: 1e600a87     	fmul	d7, d20, d0
     ab4: 1e6738c6     	fsub	d6, d6, d7
     ab8: 913c01c0     	add	x0, x14, #3840
     abc: fc287806     	str	d6, [x0, x8, lsl #3]
     ac0: 913fc0c0     	add	x0, x6, #4080
     ac4: fc687807     	ldr	d7, [x0, x8, lsl #3]
     ac8: 3dc08bf0     	ldr	q16, [sp, #544]
     acc: 1e600a10     	fmul	d16, d16, d0
     ad0: 1e7038e7     	fsub	d7, d7, d16
     ad4: 913fc1c0     	add	x0, x14, #4080
     ad8: fc287807     	str	d7, [x0, x8, lsl #3]
     adc: d2821c00     	mov	x0, #4320
     ae0: 8b0000c0     	add	x0, x6, x0
     ae4: fc687810     	ldr	d16, [x0, x8, lsl #3]
     ae8: 3dc087f4     	ldr	q20, [sp, #528]
     aec: 1e600a92     	fmul	d18, d20, d0
     af0: 1e723a10     	fsub	d16, d16, d18
     af4: d2821c00     	mov	x0, #4320
     af8: 8b0001c0     	add	x0, x14, x0
     afc: fc287810     	str	d16, [x0, x8, lsl #3]
     b00: d2823a00     	mov	x0, #4560
     b04: 8b0000c0     	add	x0, x6, x0
     b08: fc687812     	ldr	d18, [x0, x8, lsl #3]
     b0c: 3dc083f4     	ldr	q20, [sp, #512]
     b10: 1e600a80     	fmul	d0, d20, d0
     b14: 1e603a40     	fsub	d0, d18, d0
     b18: d2823a00     	mov	x0, #4560
     b1c: 8b0001c0     	add	x0, x14, x0
     b20: fc287800     	str	d0, [x0, x8, lsl #3]
     b24: 1e710a31     	fmul	d17, d17, d17
     b28: 1e712821     	fadd	d1, d1, d17
     b2c: 1e750ab1     	fmul	d17, d21, d21
     b30: 1e712821     	fadd	d1, d1, d17
     b34: 1e730a71     	fmul	d17, d19, d19
     b38: 1e712821     	fadd	d1, d1, d17
     b3c: 1e770af1     	fmul	d17, d23, d23
     b40: 1e712821     	fadd	d1, d1, d17
     b44: 1e780b11     	fmul	d17, d24, d24
     b48: 1e712821     	fadd	d1, d1, d17
     b4c: 1e7e0bde     	fmul	d30, d30, d30
     b50: 1e7e283e     	fadd	d30, d1, d30
     b54: 1e7d0bbd     	fmul	d29, d29, d29
     b58: 1e7d2bdd     	fadd	d29, d30, d29
     b5c: 1e7a0b5a     	fmul	d26, d26, d26
     b60: 1e7a2bba     	fadd	d26, d29, d26
     b64: 1e7b0b7b     	fmul	d27, d27, d27
     b68: 1e7b2b5a     	fadd	d26, d26, d27
     b6c: 1e7c0b9b     	fmul	d27, d28, d28
     b70: 1e7b2b5a     	fadd	d26, d26, d27
     b74: 1e790b39     	fmul	d25, d25, d25
     b78: 1e792b59     	fadd	d25, d26, d25
     b7c: 1e7f0bfa     	fmul	d26, d31, d31
     b80: 1e7a2b39     	fadd	d25, d25, d26
     b84: 1e62085a     	fmul	d26, d2, d2
     b88: 1e7a2b39     	fadd	d25, d25, d26
     b8c: 1e63087a     	fmul	d26, d3, d3
     b90: 1e7a2b39     	fadd	d25, d25, d26
     b94: 1e64089a     	fmul	d26, d4, d4
     b98: 1e7a2b39     	fadd	d25, d25, d26
     b9c: 1e6508ba     	fmul	d26, d5, d5
     ba0: 1e7a2b39     	fadd	d25, d25, d26
     ba4: 1e6608da     	fmul	d26, d6, d6
     ba8: 1e7a2b39     	fadd	d25, d25, d26
     bac: 1e6708fa     	fmul	d26, d7, d7
     bb0: 1e7a2b39     	fadd	d25, d25, d26
     bb4: 1e700a1a     	fmul	d26, d16, d16
     bb8: 1e7a2b39     	fadd	d25, d25, d26
     bbc: 1e60081a     	fmul	d26, d0, d0
     bc0: 1e7a2b39     	fadd	d25, d25, d26
     bc4: fd00fff9     	str	d25, [sp, #504]
     bc8: 91000560     	add	x0, x11, #1
     bcc: f900fbe0     	str	x0, [sp, #496]
     bd0: d2800020     	mov	x0, #1
     bd4: 91000566     	add	x6, x11, #1
     bd8: eb0b00df     	cmp	x6, x11
     bdc: 54008b23     	b.lo	0x1d40 <_mech_compact_numeric_5+0x1d40>
     be0: d2800000     	mov	x0, #0
     be4: 9100056b     	add	x11, x11, #1
     be8: 2a07018c     	orr	w12, w12, w7
     bec: aa0e03e6     	mov	x6, x14
     bf0: 17fffd1f     	b	0x6c <_mech_compact_numeric_5+0x6c>
     bf4: d37df10a     	lsl	x10, x8, #3
     bf8: 3cea68c0     	ldr	q0, [x6, x10]
     bfc: 9103c0c0     	add	x0, x6, #240
     c00: 3cea6801     	ldr	q1, [x0, x10]
     c04: 910780c0     	add	x0, x6, #480
     c08: 3cea6802     	ldr	q2, [x0, x10]
     c0c: 910b40c0     	add	x0, x6, #720
     c10: 3cea6803     	ldr	q3, [x0, x10]
     c14: 910f00c0     	add	x0, x6, #960
     c18: 3cea6805     	ldr	q5, [x0, x10]
     c1c: 9112c0c0     	add	x0, x6, #1200
     c20: 3cea6807     	ldr	q7, [x0, x10]
     c24: 911680c0     	add	x0, x6, #1440
     c28: 3cea6811     	ldr	q17, [x0, x10]
     c2c: 911a40c0     	add	x0, x6, #1680
     c30: 3cea6813     	ldr	q19, [x0, x10]
     c34: 911e00c0     	add	x0, x6, #1920
     c38: 3cea6815     	ldr	q21, [x0, x10]
     c3c: 9121c0c0     	add	x0, x6, #2160
     c40: 3cea6817     	ldr	q23, [x0, x10]
     c44: 912580c0     	add	x0, x6, #2400
     c48: 3cea6818     	ldr	q24, [x0, x10]
     c4c: 912940c0     	add	x0, x6, #2640
     c50: 3cea681a     	ldr	q26, [x0, x10]
     c54: 912d00c0     	add	x0, x6, #2880
     c58: 3cea681c     	ldr	q28, [x0, x10]
     c5c: 9130c0c0     	add	x0, x6, #3120
     c60: 3cea6808     	ldr	q8, [x0, x10]
     c64: 913480c0     	add	x0, x6, #3360
     c68: 3cea6809     	ldr	q9, [x0, x10]
     c6c: 913840c0     	add	x0, x6, #3600
     c70: 3cea680a     	ldr	q10, [x0, x10]
     c74: 913c00c0     	add	x0, x6, #3840
     c78: 3cea680b     	ldr	q11, [x0, x10]
     c7c: 913fc0c0     	add	x0, x6, #4080
     c80: 3cea680c     	ldr	q12, [x0, x10]
     c84: d2821c00     	mov	x0, #4320
     c88: 8b0000c0     	add	x0, x6, x0
     c8c: 3cea680d     	ldr	q13, [x0, x10]
     c90: d2823a00     	mov	x0, #4560
     c94: 8b0000c0     	add	x0, x6, x0
     c98: 3cea680e     	ldr	q14, [x0, x10]
     c9c: 4f00e41e     	movi.16b	v30, #0
     ca0: 4fc49000     	fmul.2d	v0, v0, v4[0]
     ca4: 4e60d7c0     	fadd.2d	v0, v30, v0
     ca8: 4fc49821     	fmul.2d	v1, v1, v4[1]
     cac: 4e61d400     	fadd.2d	v0, v0, v1
     cb0: 4fc69041     	fmul.2d	v1, v2, v6[0]
     cb4: 4e61d400     	fadd.2d	v0, v0, v1
     cb8: 4fc69861     	fmul.2d	v1, v3, v6[1]
     cbc: 4e61d400     	fadd.2d	v0, v0, v1
     cc0: 4fdf90a1     	fmul.2d	v1, v5, v31[0]
     cc4: 4e61d400     	fadd.2d	v0, v0, v1
     cc8: 4fdf98e1     	fmul.2d	v1, v7, v31[1]
     ccc: 4e61d400     	fadd.2d	v0, v0, v1
     cd0: 4fdd9221     	fmul.2d	v1, v17, v29[0]
     cd4: 4e61d400     	fadd.2d	v0, v0, v1
     cd8: 4fdd9a61     	fmul.2d	v1, v19, v29[1]
     cdc: 4e61d400     	fadd.2d	v0, v0, v1
     ce0: 4fdb92a1     	fmul.2d	v1, v21, v27[0]
     ce4: 4e61d400     	fadd.2d	v0, v0, v1
     ce8: 4fdb9ae1     	fmul.2d	v1, v23, v27[1]
     cec: 4e61d400     	fadd.2d	v0, v0, v1
     cf0: 4fd99301     	fmul.2d	v1, v24, v25[0]
     cf4: 4e61d400     	fadd.2d	v0, v0, v1
     cf8: 4fd99b41     	fmul.2d	v1, v26, v25[1]
     cfc: 4e61d400     	fadd.2d	v0, v0, v1
     d00: 4fd09381     	fmul.2d	v1, v28, v16[0]
     d04: 4e61d400     	fadd.2d	v0, v0, v1
     d08: 4fd09901     	fmul.2d	v1, v8, v16[1]
     d0c: 4e61d400     	fadd.2d	v0, v0, v1
     d10: 4fd29121     	fmul.2d	v1, v9, v18[0]
     d14: 4e61d400     	fadd.2d	v0, v0, v1
     d18: 4fd29941     	fmul.2d	v1, v10, v18[1]
     d1c: 4e61d400     	fadd.2d	v0, v0, v1
     d20: 4fd49161     	fmul.2d	v1, v11, v20[0]
     d24: 4e61d400     	fadd.2d	v0, v0, v1
     d28: 4fd49981     	fmul.2d	v1, v12, v20[1]
     d2c: 4e61d400     	fadd.2d	v0, v0, v1
     d30: 3dc087e1     	ldr	q1, [sp, #528]
     d34: 4fc191a1     	fmul.2d	v1, v13, v1[0]
     d38: 4e61d400     	fadd.2d	v0, v0, v1
     d3c: 3dc087e1     	ldr	q1, [sp, #528]
     d40: 4fc199c1     	fmul.2d	v1, v14, v1[1]
     d44: 4e61d400     	fadd.2d	v0, v0, v1
     d48: 3caa6920     	str	q0, [x9, x10]
     d4c: eb0b011f     	cmp	x8, x11
     d50: 54000fc0     	b.eq	0xf48 <_mech_compact_numeric_5+0xf48>
     d54: 3cea68c1     	ldr	q1, [x6, x10]
     d58: 4fc49002     	fmul.2d	v2, v0, v4[0]
     d5c: 4ee2d421     	fsub.2d	v1, v1, v2
     d60: 3caa69c1     	str	q1, [x14, x10]
     d64: 9103c0c0     	add	x0, x6, #240
     d68: 3cea6801     	ldr	q1, [x0, x10]
     d6c: 4fc49802     	fmul.2d	v2, v0, v4[1]
     d70: 4ee2d421     	fsub.2d	v1, v1, v2
     d74: 9103c1c0     	add	x0, x14, #240
     d78: 3caa6801     	str	q1, [x0, x10]
     d7c: 910780c0     	add	x0, x6, #480
     d80: 3cea6801     	ldr	q1, [x0, x10]
     d84: 4fc69002     	fmul.2d	v2, v0, v6[0]
     d88: 4ee2d421     	fsub.2d	v1, v1, v2
     d8c: 910781c0     	add	x0, x14, #480
     d90: 3caa6801     	str	q1, [x0, x10]
     d94: 910b40c0     	add	x0, x6, #720
     d98: 3cea6801     	ldr	q1, [x0, x10]
     d9c: 4fc69802     	fmul.2d	v2, v0, v6[1]
     da0: 4ee2d421     	fsub.2d	v1, v1, v2
     da4: 910b41c0     	add	x0, x14, #720
     da8: 3caa6801     	str	q1, [x0, x10]
     dac: 910f00c0     	add	x0, x6, #960
     db0: 3cea6801     	ldr	q1, [x0, x10]
     db4: 4fdf9002     	fmul.2d	v2, v0, v31[0]
     db8: 4ee2d421     	fsub.2d	v1, v1, v2
     dbc: 910f01c0     	add	x0, x14, #960
     dc0: 3caa6801     	str	q1, [x0, x10]
     dc4: 9112c0c0     	add	x0, x6, #1200
     dc8: 3cea6801     	ldr	q1, [x0, x10]
     dcc: 4fdf9802     	fmul.2d	v2, v0, v31[1]
     dd0: 4ee2d421     	fsub.2d	v1, v1, v2
     dd4: 9112c1c0     	add	x0, x14, #1200
     dd8: 3caa6801     	str	q1, [x0, x10]
     ddc: 911680c0     	add	x0, x6, #1440
     de0: 3cea6801     	ldr	q1, [x0, x10]
     de4: 4fdd9002     	fmul.2d	v2, v0, v29[0]
     de8: 4ee2d421     	fsub.2d	v1, v1, v2
     dec: 911681c0     	add	x0, x14, #1440
     df0: 3caa6801     	str	q1, [x0, x10]
     df4: 911a40c0     	add	x0, x6, #1680
     df8: 3cea6801     	ldr	q1, [x0, x10]
     dfc: 4fdd9802     	fmul.2d	v2, v0, v29[1]
     e00: 4ee2d421     	fsub.2d	v1, v1, v2
     e04: 911a41c0     	add	x0, x14, #1680
     e08: 3caa6801     	str	q1, [x0, x10]
     e0c: 911e00c0     	add	x0, x6, #1920
     e10: 3cea6801     	ldr	q1, [x0, x10]
     e14: 4fdb9002     	fmul.2d	v2, v0, v27[0]
     e18: 4ee2d421     	fsub.2d	v1, v1, v2
     e1c: 911e01c0     	add	x0, x14, #1920
     e20: 3caa6801     	str	q1, [x0, x10]
     e24: 9121c0c0     	add	x0, x6, #2160
     e28: 3cea6801     	ldr	q1, [x0, x10]
     e2c: 4fdb9802     	fmul.2d	v2, v0, v27[1]
     e30: 4ee2d421     	fsub.2d	v1, v1, v2
     e34: 9121c1c0     	add	x0, x14, #2160
     e38: 3caa6801     	str	q1, [x0, x10]
     e3c: 912580c0     	add	x0, x6, #2400
     e40: 3cea6801     	ldr	q1, [x0, x10]
     e44: 4fd99002     	fmul.2d	v2, v0, v25[0]
     e48: 4ee2d421     	fsub.2d	v1, v1, v2
     e4c: 912581c0     	add	x0, x14, #2400
     e50: 3caa6801     	str	q1, [x0, x10]
     e54: 912940c0     	add	x0, x6, #2640
     e58: 3cea6801     	ldr	q1, [x0, x10]
     e5c: 4fd99802     	fmul.2d	v2, v0, v25[1]
     e60: 4ee2d421     	fsub.2d	v1, v1, v2
     e64: 912941c0     	add	x0, x14, #2640
     e68: 3caa6801     	str	q1, [x0, x10]
     e6c: 912d00c0     	add	x0, x6, #2880
     e70: 3cea6801     	ldr	q1, [x0, x10]
     e74: 4fd09002     	fmul.2d	v2, v0, v16[0]
     e78: 4ee2d421     	fsub.2d	v1, v1, v2
     e7c: 912d01c0     	add	x0, x14, #2880
     e80: 3caa6801     	str	q1, [x0, x10]
     e84: 9130c0c0     	add	x0, x6, #3120
     e88: 3cea6801     	ldr	q1, [x0, x10]
     e8c: 4fd09802     	fmul.2d	v2, v0, v16[1]
     e90: 4ee2d421     	fsub.2d	v1, v1, v2
     e94: 9130c1c0     	add	x0, x14, #3120
     e98: 3caa6801     	str	q1, [x0, x10]
     e9c: 913480c0     	add	x0, x6, #3360
     ea0: 3cea6801     	ldr	q1, [x0, x10]
     ea4: 4fd29002     	fmul.2d	v2, v0, v18[0]
     ea8: 4ee2d421     	fsub.2d	v1, v1, v2
     eac: 913481c0     	add	x0, x14, #3360
     eb0: 3caa6801     	str	q1, [x0, x10]
     eb4: 913840c0     	add	x0, x6, #3600
     eb8: 3cea6801     	ldr	q1, [x0, x10]
     ebc: 4fd29802     	fmul.2d	v2, v0, v18[1]
     ec0: 4ee2d421     	fsub.2d	v1, v1, v2
     ec4: 913841c0     	add	x0, x14, #3600
     ec8: 3caa6801     	str	q1, [x0, x10]
     ecc: 913c00c0     	add	x0, x6, #3840
     ed0: 3cea6801     	ldr	q1, [x0, x10]
     ed4: 4fd49002     	fmul.2d	v2, v0, v20[0]
     ed8: 4ee2d421     	fsub.2d	v1, v1, v2
     edc: 913c01c0     	add	x0, x14, #3840
     ee0: 3caa6801     	str	q1, [x0, x10]
     ee4: 913fc0c0     	add	x0, x6, #4080
     ee8: 3cea6801     	ldr	q1, [x0, x10]
     eec: 4fd49802     	fmul.2d	v2, v0, v20[1]
     ef0: 4ee2d421     	fsub.2d	v1, v1, v2
     ef4: 913fc1c0     	add	x0, x14, #4080
     ef8: 3caa6801     	str	q1, [x0, x10]
     efc: d2821c00     	mov	x0, #4320
     f00: 8b0000c0     	add	x0, x6, x0
     f04: 3cea6801     	ldr	q1, [x0, x10]
     f08: 3dc087fa     	ldr	q26, [sp, #528]
     f0c: 4fda9002     	fmul.2d	v2, v0, v26[0]
     f10: 4ee2d421     	fsub.2d	v1, v1, v2
     f14: d2821c00     	mov	x0, #4320
     f18: 8b0001c0     	add	x0, x14, x0
     f1c: 3caa6801     	str	q1, [x0, x10]
     f20: d2823a00     	mov	x0, #4560
     f24: 8b0000c0     	add	x0, x6, x0
     f28: 3cea6801     	ldr	q1, [x0, x10]
     f2c: 3dc087e2     	ldr	q2, [sp, #528]
     f30: 4fc29800     	fmul.2d	v0, v0, v2[1]
     f34: 4ee0d420     	fsub.2d	v0, v1, v0
     f38: d2823a00     	mov	x0, #4560
     f3c: 8b0001c0     	add	x0, x14, x0
     f40: 3caa6800     	str	q0, [x0, x10]
     f44: 140000a8     	b	0x11e4 <_mech_compact_numeric_5+0x11e4>
     f48: 3cea68c1     	ldr	q1, [x6, x10]
     f4c: 4fc49002     	fmul.2d	v2, v0, v4[0]
     f50: 4ee2d421     	fsub.2d	v1, v1, v2
     f54: 3caa69c1     	str	q1, [x14, x10]
     f58: 9103c0cd     	add	x13, x6, #240
     f5c: 3cea69a3     	ldr	q3, [x13, x10]
     f60: 4fc49802     	fmul.2d	v2, v0, v4[1]
     f64: 4ee2d462     	fsub.2d	v2, v3, v2
     f68: 9103c1cd     	add	x13, x14, #240
     f6c: 3caa69a2     	str	q2, [x13, x10]
     f70: 910780cd     	add	x13, x6, #480
     f74: 3cea69a5     	ldr	q5, [x13, x10]
     f78: 4fc69003     	fmul.2d	v3, v0, v6[0]
     f7c: 4ee3d4a3     	fsub.2d	v3, v5, v3
     f80: 910781cd     	add	x13, x14, #480
     f84: 3caa69a3     	str	q3, [x13, x10]
     f88: 910b40cd     	add	x13, x6, #720
     f8c: 3cea69a5     	ldr	q5, [x13, x10]
     f90: 4fc69807     	fmul.2d	v7, v0, v6[1]
     f94: 4ee7d4b1     	fsub.2d	v17, v5, v7
     f98: 910b41cd     	add	x13, x14, #720
     f9c: 3caa69b1     	str	q17, [x13, x10]
     fa0: 910f00cd     	add	x13, x6, #960
     fa4: 3cea69a7     	ldr	q7, [x13, x10]
     fa8: 4fdf9005     	fmul.2d	v5, v0, v31[0]
     fac: 4ee5d4f3     	fsub.2d	v19, v7, v5
     fb0: 910f01cd     	add	x13, x14, #960
     fb4: 3caa69b3     	str	q19, [x13, x10]
     fb8: 9112c0cd     	add	x13, x6, #1200
     fbc: 3cea69a7     	ldr	q7, [x13, x10]
     fc0: 4fdf9815     	fmul.2d	v21, v0, v31[1]
     fc4: 4ef5d4f5     	fsub.2d	v21, v7, v21
     fc8: 9112c1cd     	add	x13, x14, #1200
     fcc: 3caa69b5     	str	q21, [x13, x10]
     fd0: 911680cd     	add	x13, x6, #1440
     fd4: 3cea69b7     	ldr	q23, [x13, x10]
     fd8: 4fdd9007     	fmul.2d	v7, v0, v29[0]
     fdc: 4ee7d6f7     	fsub.2d	v23, v23, v7
     fe0: 911681cd     	add	x13, x14, #1440
     fe4: 3caa69b7     	str	q23, [x13, x10]
     fe8: 911a40cd     	add	x13, x6, #1680
     fec: 3cea69b8     	ldr	q24, [x13, x10]
     ff0: 4fdd981a     	fmul.2d	v26, v0, v29[1]
     ff4: 4efad718     	fsub.2d	v24, v24, v26
     ff8: 911a41cd     	add	x13, x14, #1680
     ffc: 3caa69b8     	str	q24, [x13, x10]
    1000: 911e00cd     	add	x13, x6, #1920
    1004: 3cea69ba     	ldr	q26, [x13, x10]
    1008: 4fdb901c     	fmul.2d	v28, v0, v27[0]
    100c: 4efcd75a     	fsub.2d	v26, v26, v28
    1010: 911e01cd     	add	x13, x14, #1920
    1014: 3caa69ba     	str	q26, [x13, x10]
    1018: 9121c0cd     	add	x13, x6, #2160
    101c: 3cea69bc     	ldr	q28, [x13, x10]
    1020: 4fdb981e     	fmul.2d	v30, v0, v27[1]
    1024: 4efed78a     	fsub.2d	v10, v28, v30
    1028: 9121c1cd     	add	x13, x14, #2160
    102c: 3caa69aa     	str	q10, [x13, x10]
    1030: 912580cd     	add	x13, x6, #2400
    1034: 3cea69bc     	ldr	q28, [x13, x10]
    1038: 4fd9901e     	fmul.2d	v30, v0, v25[0]
    103c: 4efed79c     	fsub.2d	v28, v28, v30
    1040: 912581cd     	add	x13, x14, #2400
    1044: 3caa69bc     	str	q28, [x13, x10]
    1048: 912940cd     	add	x13, x6, #2640
    104c: 3cea69be     	ldr	q30, [x13, x10]
    1050: 4fd99805     	fmul.2d	v5, v0, v25[1]
    1054: 4ee5d7cc     	fsub.2d	v12, v30, v5
    1058: 912941cd     	add	x13, x14, #2640
    105c: 3caa69ac     	str	q12, [x13, x10]
    1060: 912d00cd     	add	x13, x6, #2880
    1064: 3cea69be     	ldr	q30, [x13, x10]
    1068: 4fd09005     	fmul.2d	v5, v0, v16[0]
    106c: 4ee5d7c5     	fsub.2d	v5, v30, v5
    1070: 912d01cd     	add	x13, x14, #2880
    1074: 3caa69a5     	str	q5, [x13, x10]
    1078: 9130c0cd     	add	x13, x6, #3120
    107c: 3cea69be     	ldr	q30, [x13, x10]
    1080: 4fd09807     	fmul.2d	v7, v0, v16[1]
    1084: 4ee7d7ce     	fsub.2d	v14, v30, v7
    1088: 9130c1cf     	add	x15, x14, #3120
    108c: 3caa69ee     	str	q14, [x15, x10]
    1090: 913480cf     	add	x15, x6, #3360
    1094: 3cea69fe     	ldr	q30, [x15, x10]
    1098: 4fd29007     	fmul.2d	v7, v0, v18[0]
    109c: 4ee7d7cf     	fsub.2d	v15, v30, v7
    10a0: 913481cf     	add	x15, x14, #3360
    10a4: 3caa69ef     	str	q15, [x15, x10]
    10a8: 913840cf     	add	x15, x6, #3600
    10ac: 3cea69fe     	ldr	q30, [x15, x10]
    10b0: 4fd29807     	fmul.2d	v7, v0, v18[1]
    10b4: 4ee7d7c7     	fsub.2d	v7, v30, v7
    10b8: 913841c0     	add	x0, x14, #3600
    10bc: 3caa6807     	str	q7, [x0, x10]
    10c0: 913c00c0     	add	x0, x6, #3840
    10c4: 3cea681e     	ldr	q30, [x0, x10]
    10c8: 4fd49008     	fmul.2d	v8, v0, v20[0]
    10cc: 4ee8d7c8     	fsub.2d	v8, v30, v8
    10d0: 913c01c0     	add	x0, x14, #3840
    10d4: 3caa6808     	str	q8, [x0, x10]
    10d8: 913fc0c0     	add	x0, x6, #4080
    10dc: 3cea681e     	ldr	q30, [x0, x10]
    10e0: 4fd49809     	fmul.2d	v9, v0, v20[1]
    10e4: 4ee9d7c9     	fsub.2d	v9, v30, v9
    10e8: 913fc1c0     	add	x0, x14, #4080
    10ec: 3caa6809     	str	q9, [x0, x10]
    10f0: d2821c00     	mov	x0, #4320
    10f4: 8b0000c0     	add	x0, x6, x0
    10f8: 3cea681e     	ldr	q30, [x0, x10]
    10fc: 3dc087f6     	ldr	q22, [sp, #528]
    1100: 4fd6900b     	fmul.2d	v11, v0, v22[0]
    1104: 4eebd7cb     	fsub.2d	v11, v30, v11
    1108: d2821c00     	mov	x0, #4320
    110c: 8b0001c0     	add	x0, x14, x0
    1110: 3caa680b     	str	q11, [x0, x10]
    1114: d2823a00     	mov	x0, #4560
    1118: 8b0000c0     	add	x0, x6, x0
    111c: 3cea681e     	ldr	q30, [x0, x10]
    1120: 4fd69800     	fmul.2d	v0, v0, v22[1]
    1124: 4ee0d7c0     	fsub.2d	v0, v30, v0
    1128: d2823a00     	mov	x0, #4560
    112c: 8b0001c0     	add	x0, x14, x0
    1130: 3caa6800     	str	q0, [x0, x10]
    1134: 0f00041e     	movi.2s	v30, #0
    1138: 1e610821     	fmul	d1, d1, d1
    113c: 1e612bde     	fadd	d30, d30, d1
    1140: 1e620841     	fmul	d1, d2, d2
    1144: 1e612bde     	fadd	d30, d30, d1
    1148: 1e630861     	fmul	d1, d3, d3
    114c: 1e612bde     	fadd	d30, d30, d1
    1150: 1e710a21     	fmul	d1, d17, d17
    1154: 1e612bde     	fadd	d30, d30, d1
    1158: 1e730a61     	fmul	d1, d19, d19
    115c: 1e612bde     	fadd	d30, d30, d1
    1160: 1e750ab5     	fmul	d21, d21, d21
    1164: 1e752bd5     	fadd	d21, d30, d21
    1168: 1e770af7     	fmul	d23, d23, d23
    116c: 1e772ab5     	fadd	d21, d21, d23
    1170: 1e780b17     	fmul	d23, d24, d24
    1174: 1e772ab5     	fadd	d21, d21, d23
    1178: 1e7a0b57     	fmul	d23, d26, d26
    117c: 1e772ab5     	fadd	d21, d21, d23
    1180: 1e6a0957     	fmul	d23, d10, d10
    1184: 1e772ab5     	fadd	d21, d21, d23
    1188: 1e7c0b97     	fmul	d23, d28, d28
    118c: 1e772ab5     	fadd	d21, d21, d23
    1190: 1e6c0997     	fmul	d23, d12, d12
    1194: 1e772ab5     	fadd	d21, d21, d23
    1198: 1e6508b7     	fmul	d23, d5, d5
    119c: 1e772ab5     	fadd	d21, d21, d23
    11a0: 1e6e09d7     	fmul	d23, d14, d14
    11a4: 1e772ab5     	fadd	d21, d21, d23
    11a8: 1e6f09f7     	fmul	d23, d15, d15
    11ac: 1e772ab5     	fadd	d21, d21, d23
    11b0: 1e6708f7     	fmul	d23, d7, d7
    11b4: 1e772ab5     	fadd	d21, d21, d23
    11b8: 1e680917     	fmul	d23, d8, d8
    11bc: 1e772ab5     	fadd	d21, d21, d23
    11c0: 1e690937     	fmul	d23, d9, d9
    11c4: 1e772ab5     	fadd	d21, d21, d23
    11c8: 1e6b0977     	fmul	d23, d11, d11
    11cc: 1e772ab5     	fadd	d21, d21, d23
    11d0: 1e600817     	fmul	d23, d0, d0
    11d4: 1e772ab5     	fadd	d21, d21, d23
    11d8: fd00fff5     	str	d21, [sp, #504]
    11dc: 91000560     	add	x0, x11, #1
    11e0: f900fbe0     	str	x0, [sp, #496]
    11e4: 91000908     	add	x8, x8, #2
    11e8: 17fffce6     	b	0x580 <_mech_compact_numeric_5+0x580>
    11ec: d37df10a     	lsl	x10, x8, #3
    11f0: 3cea68da     	ldr	q26, [x6, x10]
    11f4: 4f00e41c     	movi.16b	v28, #0
    11f8: 4fc4935a     	fmul.2d	v26, v26, v4[0]
    11fc: 4e7ad79a     	fadd.2d	v26, v28, v26
    1200: 910040c0     	add	x0, x6, #16
    1204: 3cea681e     	ldr	q30, [x0, x10]
    1208: 4fc493de     	fmul.2d	v30, v30, v4[0]
    120c: 4e7ed79c     	fadd.2d	v28, v28, v30
    1210: 9103c0c0     	add	x0, x6, #240
    1214: 3cea681e     	ldr	q30, [x0, x10]
    1218: 4fc49bde     	fmul.2d	v30, v30, v4[1]
    121c: 4e7ed75a     	fadd.2d	v26, v26, v30
    1220: 910400c0     	add	x0, x6, #256
    1224: 3cea681e     	ldr	q30, [x0, x10]
    1228: 4fc49bde     	fmul.2d	v30, v30, v4[1]
    122c: 4e7ed79c     	fadd.2d	v28, v28, v30
    1230: 910780c0     	add	x0, x6, #480
    1234: 3cea681e     	ldr	q30, [x0, x10]
    1238: 4fc693de     	fmul.2d	v30, v30, v6[0]
    123c: 4e7ed75a     	fadd.2d	v26, v26, v30
    1240: 9107c0c0     	add	x0, x6, #496
    1244: 3cea681e     	ldr	q30, [x0, x10]
    1248: 4fc693de     	fmul.2d	v30, v30, v6[0]
    124c: 4e7ed79c     	fadd.2d	v28, v28, v30
    1250: 910b40c0     	add	x0, x6, #720
    1254: 3cea681e     	ldr	q30, [x0, x10]
    1258: 4fc69bde     	fmul.2d	v30, v30, v6[1]
    125c: 4e7ed75a     	fadd.2d	v26, v26, v30
    1260: 910b80c0     	add	x0, x6, #736
    1264: 3cea681e     	ldr	q30, [x0, x10]
    1268: 4fc69bde     	fmul.2d	v30, v30, v6[1]
    126c: 4e7ed79c     	fadd.2d	v28, v28, v30
    1270: 910f00c0     	add	x0, x6, #960
    1274: 3cea681e     	ldr	q30, [x0, x10]
    1278: 4fdf93de     	fmul.2d	v30, v30, v31[0]
    127c: 4e7ed75a     	fadd.2d	v26, v26, v30
    1280: 910f40c0     	add	x0, x6, #976
    1284: 3cea681e     	ldr	q30, [x0, x10]
    1288: 4fdf93de     	fmul.2d	v30, v30, v31[0]
    128c: 4e7ed79c     	fadd.2d	v28, v28, v30
    1290: 9112c0c0     	add	x0, x6, #1200
    1294: 3cea681e     	ldr	q30, [x0, x10]
    1298: 4fdf9bde     	fmul.2d	v30, v30, v31[1]
    129c: 4e7ed75a     	fadd.2d	v26, v26, v30
    12a0: 911300c0     	add	x0, x6, #1216
    12a4: 3cea681e     	ldr	q30, [x0, x10]
    12a8: 4fdf9bde     	fmul.2d	v30, v30, v31[1]
    12ac: 4e7ed79c     	fadd.2d	v28, v28, v30
    12b0: 911680c0     	add	x0, x6, #1440
    12b4: 3cea681e     	ldr	q30, [x0, x10]
    12b8: 4fdd93de     	fmul.2d	v30, v30, v29[0]
    12bc: 4e7ed75a     	fadd.2d	v26, v26, v30
    12c0: 9116c0c0     	add	x0, x6, #1456
    12c4: 3cea681e     	ldr	q30, [x0, x10]
    12c8: 4fdd93de     	fmul.2d	v30, v30, v29[0]
    12cc: 4e7ed79c     	fadd.2d	v28, v28, v30
    12d0: 911a40c0     	add	x0, x6, #1680
    12d4: 3cea681e     	ldr	q30, [x0, x10]
    12d8: 4fdd9bde     	fmul.2d	v30, v30, v29[1]
    12dc: 4e7ed75a     	fadd.2d	v26, v26, v30
    12e0: 911a80c0     	add	x0, x6, #1696
    12e4: 3cea681e     	ldr	q30, [x0, x10]
    12e8: 4fdd9bde     	fmul.2d	v30, v30, v29[1]
    12ec: 4e7ed79c     	fadd.2d	v28, v28, v30
    12f0: 911e00c0     	add	x0, x6, #1920
    12f4: 3cea681e     	ldr	q30, [x0, x10]
    12f8: 4fdb93de     	fmul.2d	v30, v30, v27[0]
    12fc: 4e7ed75a     	fadd.2d	v26, v26, v30
    1300: 911e40c0     	add	x0, x6, #1936
    1304: 3cea681e     	ldr	q30, [x0, x10]
    1308: 4fdb93de     	fmul.2d	v30, v30, v27[0]
    130c: 4e7ed79c     	fadd.2d	v28, v28, v30
    1310: 9121c0c0     	add	x0, x6, #2160
    1314: 3cea681e     	ldr	q30, [x0, x10]
    1318: 4fdb9bde     	fmul.2d	v30, v30, v27[1]
    131c: 4e7ed75a     	fadd.2d	v26, v26, v30
    1320: 912200c0     	add	x0, x6, #2176
    1324: 3cea681e     	ldr	q30, [x0, x10]
    1328: 4fdb9bde     	fmul.2d	v30, v30, v27[1]
    132c: 4e7ed79c     	fadd.2d	v28, v28, v30
    1330: 912580c0     	add	x0, x6, #2400
    1334: 3cea681e     	ldr	q30, [x0, x10]
    1338: 4fd993de     	fmul.2d	v30, v30, v25[0]
    133c: 4e7ed75a     	fadd.2d	v26, v26, v30
    1340: 9125c0c0     	add	x0, x6, #2416
    1344: 3cea681e     	ldr	q30, [x0, x10]
    1348: 4fd993de     	fmul.2d	v30, v30, v25[0]
    134c: 4e7ed79c     	fadd.2d	v28, v28, v30
    1350: 912940c0     	add	x0, x6, #2640
    1354: 3cea681e     	ldr	q30, [x0, x10]
    1358: 4fd99bde     	fmul.2d	v30, v30, v25[1]
    135c: 4e7ed75a     	fadd.2d	v26, v26, v30
    1360: 912980c0     	add	x0, x6, #2656
    1364: 3cea681e     	ldr	q30, [x0, x10]
    1368: 4fd99bde     	fmul.2d	v30, v30, v25[1]
    136c: 4e7ed79c     	fadd.2d	v28, v28, v30
    1370: 912d00c0     	add	x0, x6, #2880
    1374: 3cea681e     	ldr	q30, [x0, x10]
    1378: 4fd093de     	fmul.2d	v30, v30, v16[0]
    137c: 4e7ed75a     	fadd.2d	v26, v26, v30
    1380: 912d40c0     	add	x0, x6, #2896
    1384: 3cea681e     	ldr	q30, [x0, x10]
    1388: 4fd093de     	fmul.2d	v30, v30, v16[0]
    138c: 4e7ed79c     	fadd.2d	v28, v28, v30
    1390: 9130c0c0     	add	x0, x6, #3120
    1394: 3cea681e     	ldr	q30, [x0, x10]
    1398: 4fd09bde     	fmul.2d	v30, v30, v16[1]
    139c: 4e7ed75a     	fadd.2d	v26, v26, v30
    13a0: 913100c0     	add	x0, x6, #3136
    13a4: 3cea681e     	ldr	q30, [x0, x10]
    13a8: 4fd09bde     	fmul.2d	v30, v30, v16[1]
    13ac: 4e7ed79c     	fadd.2d	v28, v28, v30
    13b0: 913480c0     	add	x0, x6, #3360
    13b4: 3cea681e     	ldr	q30, [x0, x10]
    13b8: 4fd293de     	fmul.2d	v30, v30, v18[0]
    13bc: 4e7ed75a     	fadd.2d	v26, v26, v30
    13c0: 9134c0c0     	add	x0, x6, #3376
    13c4: 3cea681e     	ldr	q30, [x0, x10]
    13c8: 4fd293de     	fmul.2d	v30, v30, v18[0]
    13cc: 4e7ed79c     	fadd.2d	v28, v28, v30
    13d0: 913840c0     	add	x0, x6, #3600
    13d4: 3cea681e     	ldr	q30, [x0, x10]
    13d8: 4fd29bde     	fmul.2d	v30, v30, v18[1]
    13dc: 4e7ed75a     	fadd.2d	v26, v26, v30
    13e0: 913880c0     	add	x0, x6, #3616
    13e4: 3cea681e     	ldr	q30, [x0, x10]
    13e8: 4fd29bde     	fmul.2d	v30, v30, v18[1]
    13ec: 4e7ed79c     	fadd.2d	v28, v28, v30
    13f0: 913c00c0     	add	x0, x6, #3840
    13f4: 3cea681e     	ldr	q30, [x0, x10]
    13f8: 4fd493de     	fmul.2d	v30, v30, v20[0]
    13fc: 4e7ed75a     	fadd.2d	v26, v26, v30
    1400: 913c40c0     	add	x0, x6, #3856
    1404: 3cea681e     	ldr	q30, [x0, x10]
    1408: 4fd493de     	fmul.2d	v30, v30, v20[0]
    140c: 4e7ed780     	fadd.2d	v0, v28, v30
    1410: 913fc0c0     	add	x0, x6, #4080
    1414: 3cea681c     	ldr	q28, [x0, x10]
    1418: 4fd49b9c     	fmul.2d	v28, v28, v20[1]
    141c: 4e7cd75c     	fadd.2d	v28, v26, v28
    1420: 914004c0     	add	x0, x6, #1, lsl #12     ; =4096
    1424: 3cea681a     	ldr	q26, [x0, x10]
    1428: 4fd49b5a     	fmul.2d	v26, v26, v20[1]
    142c: 4e7ad41a     	fadd.2d	v26, v0, v26
    1430: d2821c00     	mov	x0, #4320
    1434: 8b0000c0     	add	x0, x6, x0
    1438: 3cea681e     	ldr	q30, [x0, x10]
    143c: 3dc087e0     	ldr	q0, [sp, #528]
    1440: 4fc093de     	fmul.2d	v30, v30, v0[0]
    1444: 4e7ed79c     	fadd.2d	v28, v28, v30
    1448: d2821e00     	mov	x0, #4336
    144c: 8b0000c0     	add	x0, x6, x0
    1450: 3cea681e     	ldr	q30, [x0, x10]
    1454: 4fc093de     	fmul.2d	v30, v30, v0[0]
    1458: 4e7ed75a     	fadd.2d	v26, v26, v30
    145c: d2823a00     	mov	x0, #4560
    1460: 8b0000c0     	add	x0, x6, x0
    1464: 3cea681e     	ldr	q30, [x0, x10]
    1468: 4fc09bde     	fmul.2d	v30, v30, v0[1]
    146c: 4e7ed781     	fadd.2d	v1, v28, v30
    1470: d2823c00     	mov	x0, #4576
    1474: 8b0000c0     	add	x0, x6, x0
    1478: 3cea681c     	ldr	q28, [x0, x10]
    147c: 3dc087e2     	ldr	q2, [sp, #528]
    1480: 4fc29b9c     	fmul.2d	v28, v28, v2[1]
    1484: 4e7cd740     	fadd.2d	v0, v26, v28
    1488: 3caa6921     	str	q1, [x9, x10]
    148c: 91004120     	add	x0, x9, #16
    1490: 3caa6800     	str	q0, [x0, x10]
    1494: eb0b011f     	cmp	x8, x11
    1498: 54001f60     	b.eq	0x1884 <_mech_compact_numeric_5+0x1884>
    149c: 3cea68de     	ldr	q30, [x6, x10]
    14a0: 4fc49022     	fmul.2d	v2, v1, v4[0]
    14a4: 4ee2d7de     	fsub.2d	v30, v30, v2
    14a8: 3caa69de     	str	q30, [x14, x10]
    14ac: 910040c0     	add	x0, x6, #16
    14b0: 3cea6802     	ldr	q2, [x0, x10]
    14b4: 4fc4901e     	fmul.2d	v30, v0, v4[0]
    14b8: 4efed45e     	fsub.2d	v30, v2, v30
    14bc: 910041c0     	add	x0, x14, #16
    14c0: 3caa681e     	str	q30, [x0, x10]
    14c4: 9103c0c0     	add	x0, x6, #240
    14c8: 3cea6802     	ldr	q2, [x0, x10]
    14cc: 4fc49823     	fmul.2d	v3, v1, v4[1]
    14d0: 4ee3d442     	fsub.2d	v2, v2, v3
    14d4: 9103c1c0     	add	x0, x14, #240
    14d8: 3caa6802     	str	q2, [x0, x10]
    14dc: 910400c0     	add	x0, x6, #256
    14e0: 3cea6802     	ldr	q2, [x0, x10]
    14e4: 4fc49803     	fmul.2d	v3, v0, v4[1]
    14e8: 4ee3d442     	fsub.2d	v2, v2, v3
    14ec: 910401c0     	add	x0, x14, #256
    14f0: 3caa6802     	str	q2, [x0, x10]
    14f4: 910780c0     	add	x0, x6, #480
    14f8: 3cea6802     	ldr	q2, [x0, x10]
    14fc: 4fc69023     	fmul.2d	v3, v1, v6[0]
    1500: 4ee3d442     	fsub.2d	v2, v2, v3
    1504: 910781c0     	add	x0, x14, #480
    1508: 3caa6802     	str	q2, [x0, x10]
    150c: 9107c0c0     	add	x0, x6, #496
    1510: 3cea6802     	ldr	q2, [x0, x10]
    1514: 4fc69003     	fmul.2d	v3, v0, v6[0]
    1518: 4ee3d442     	fsub.2d	v2, v2, v3
    151c: 9107c1c0     	add	x0, x14, #496
    1520: 3caa6802     	str	q2, [x0, x10]
    1524: 910b40c0     	add	x0, x6, #720
    1528: 3cea6802     	ldr	q2, [x0, x10]
    152c: 4fc69823     	fmul.2d	v3, v1, v6[1]
    1530: 4ee3d442     	fsub.2d	v2, v2, v3
    1534: 910b41c0     	add	x0, x14, #720
    1538: 3caa6802     	str	q2, [x0, x10]
    153c: 910b80c0     	add	x0, x6, #736
    1540: 3cea6802     	ldr	q2, [x0, x10]
    1544: 4fc69803     	fmul.2d	v3, v0, v6[1]
    1548: 4ee3d442     	fsub.2d	v2, v2, v3
    154c: 910b81c0     	add	x0, x14, #736
    1550: 3caa6802     	str	q2, [x0, x10]
    1554: 910f00c0     	add	x0, x6, #960
    1558: 3cea6802     	ldr	q2, [x0, x10]
    155c: 4fdf9023     	fmul.2d	v3, v1, v31[0]
    1560: 4ee3d442     	fsub.2d	v2, v2, v3
    1564: 910f01c0     	add	x0, x14, #960
    1568: 3caa6802     	str	q2, [x0, x10]
    156c: 910f40c0     	add	x0, x6, #976
    1570: 3cea6802     	ldr	q2, [x0, x10]
    1574: 4fdf9003     	fmul.2d	v3, v0, v31[0]
    1578: 4ee3d442     	fsub.2d	v2, v2, v3
    157c: 910f41c0     	add	x0, x14, #976
    1580: 3caa6802     	str	q2, [x0, x10]
    1584: 9112c0c0     	add	x0, x6, #1200
    1588: 3cea6802     	ldr	q2, [x0, x10]
    158c: 4fdf9823     	fmul.2d	v3, v1, v31[1]
    1590: 4ee3d442     	fsub.2d	v2, v2, v3
    1594: 9112c1c0     	add	x0, x14, #1200
    1598: 3caa6802     	str	q2, [x0, x10]
    159c: 911300c0     	add	x0, x6, #1216
    15a0: 3cea6802     	ldr	q2, [x0, x10]
    15a4: 4fdf9803     	fmul.2d	v3, v0, v31[1]
    15a8: 4ee3d442     	fsub.2d	v2, v2, v3
    15ac: 911301c0     	add	x0, x14, #1216
    15b0: 3caa6802     	str	q2, [x0, x10]
    15b4: 911680c0     	add	x0, x6, #1440
    15b8: 3cea6802     	ldr	q2, [x0, x10]
    15bc: 4fdd9023     	fmul.2d	v3, v1, v29[0]
    15c0: 4ee3d442     	fsub.2d	v2, v2, v3
    15c4: 911681c0     	add	x0, x14, #1440
    15c8: 3caa6802     	str	q2, [x0, x10]
    15cc: 9116c0c0     	add	x0, x6, #1456
    15d0: 3cea6802     	ldr	q2, [x0, x10]
    15d4: 4fdd9003     	fmul.2d	v3, v0, v29[0]
    15d8: 4ee3d442     	fsub.2d	v2, v2, v3
    15dc: 9116c1c0     	add	x0, x14, #1456
    15e0: 3caa6802     	str	q2, [x0, x10]
    15e4: 911a40c0     	add	x0, x6, #1680
    15e8: 3cea6802     	ldr	q2, [x0, x10]
    15ec: 4fdd9823     	fmul.2d	v3, v1, v29[1]
    15f0: 4ee3d442     	fsub.2d	v2, v2, v3
    15f4: 911a41c0     	add	x0, x14, #1680
    15f8: 3caa6802     	str	q2, [x0, x10]
    15fc: 911a80c0     	add	x0, x6, #1696
    1600: 3cea6802     	ldr	q2, [x0, x10]
    1604: 4fdd9803     	fmul.2d	v3, v0, v29[1]
    1608: 4ee3d442     	fsub.2d	v2, v2, v3
    160c: 911a81c0     	add	x0, x14, #1696
    1610: 3caa6802     	str	q2, [x0, x10]
    1614: 911e00c0     	add	x0, x6, #1920
    1618: 3cea6802     	ldr	q2, [x0, x10]
    161c: 4fdb9023     	fmul.2d	v3, v1, v27[0]
    1620: 4ee3d442     	fsub.2d	v2, v2, v3
    1624: 911e01c0     	add	x0, x14, #1920
    1628: 3caa6802     	str	q2, [x0, x10]
    162c: 911e40c0     	add	x0, x6, #1936
    1630: 3cea6802     	ldr	q2, [x0, x10]
    1634: 4fdb9003     	fmul.2d	v3, v0, v27[0]
    1638: 4ee3d442     	fsub.2d	v2, v2, v3
    163c: 911e41c0     	add	x0, x14, #1936
    1640: 3caa6802     	str	q2, [x0, x10]
    1644: 9121c0c0     	add	x0, x6, #2160
    1648: 3cea6802     	ldr	q2, [x0, x10]
    164c: 4fdb9823     	fmul.2d	v3, v1, v27[1]
    1650: 4ee3d442     	fsub.2d	v2, v2, v3
    1654: 9121c1c0     	add	x0, x14, #2160
    1658: 3caa6802     	str	q2, [x0, x10]
    165c: 912200c0     	add	x0, x6, #2176
    1660: 3cea6802     	ldr	q2, [x0, x10]
    1664: 4fdb9803     	fmul.2d	v3, v0, v27[1]
    1668: 4ee3d442     	fsub.2d	v2, v2, v3
    166c: 912201c0     	add	x0, x14, #2176
    1670: 3caa6802     	str	q2, [x0, x10]
    1674: 912580c0     	add	x0, x6, #2400
    1678: 3cea6802     	ldr	q2, [x0, x10]
    167c: 4fd99023     	fmul.2d	v3, v1, v25[0]
    1680: 4ee3d442     	fsub.2d	v2, v2, v3
    1684: 912581c0     	add	x0, x14, #2400
    1688: 3caa6802     	str	q2, [x0, x10]
    168c: 9125c0c0     	add	x0, x6, #2416
    1690: 3cea6802     	ldr	q2, [x0, x10]
    1694: 4fd99003     	fmul.2d	v3, v0, v25[0]
    1698: 4ee3d442     	fsub.2d	v2, v2, v3
    169c: 9125c1c0     	add	x0, x14, #2416
    16a0: 3caa6802     	str	q2, [x0, x10]
    16a4: 912940c0     	add	x0, x6, #2640
    16a8: 3cea6802     	ldr	q2, [x0, x10]
    16ac: 4fd99823     	fmul.2d	v3, v1, v25[1]
    16b0: 4ee3d442     	fsub.2d	v2, v2, v3
    16b4: 912941c0     	add	x0, x14, #2640
    16b8: 3caa6802     	str	q2, [x0, x10]
    16bc: 912980c0     	add	x0, x6, #2656
    16c0: 3cea6802     	ldr	q2, [x0, x10]
    16c4: 4fd99803     	fmul.2d	v3, v0, v25[1]
    16c8: 4ee3d442     	fsub.2d	v2, v2, v3
    16cc: 912981c0     	add	x0, x14, #2656
    16d0: 3caa6802     	str	q2, [x0, x10]
    16d4: 912d00c0     	add	x0, x6, #2880
    16d8: 3cea6802     	ldr	q2, [x0, x10]
    16dc: 4fd09023     	fmul.2d	v3, v1, v16[0]
    16e0: 4ee3d442     	fsub.2d	v2, v2, v3
    16e4: 912d01c0     	add	x0, x14, #2880
    16e8: 3caa6802     	str	q2, [x0, x10]
    16ec: 912d40c0     	add	x0, x6, #2896
    16f0: 3cea6802     	ldr	q2, [x0, x10]
    16f4: 4fd09003     	fmul.2d	v3, v0, v16[0]
    16f8: 4ee3d442     	fsub.2d	v2, v2, v3
    16fc: 912d41c0     	add	x0, x14, #2896
    1700: 3caa6802     	str	q2, [x0, x10]
    1704: 9130c0c0     	add	x0, x6, #3120
    1708: 3cea6802     	ldr	q2, [x0, x10]
    170c: 4fd09823     	fmul.2d	v3, v1, v16[1]
    1710: 4ee3d442     	fsub.2d	v2, v2, v3
    1714: 9130c1c0     	add	x0, x14, #3120
    1718: 3caa6802     	str	q2, [x0, x10]
    171c: 913100c0     	add	x0, x6, #3136
    1720: 3cea6802     	ldr	q2, [x0, x10]
    1724: 4fd09803     	fmul.2d	v3, v0, v16[1]
    1728: 4ee3d442     	fsub.2d	v2, v2, v3
    172c: 913101c0     	add	x0, x14, #3136
    1730: 3caa6802     	str	q2, [x0, x10]
    1734: 913480c0     	add	x0, x6, #3360
    1738: 3cea6802     	ldr	q2, [x0, x10]
    173c: 4fd29023     	fmul.2d	v3, v1, v18[0]
    1740: 4ee3d442     	fsub.2d	v2, v2, v3
    1744: 913481c0     	add	x0, x14, #3360
    1748: 3caa6802     	str	q2, [x0, x10]
    174c: 9134c0c0     	add	x0, x6, #3376
    1750: 3cea6802     	ldr	q2, [x0, x10]
    1754: 4fd29003     	fmul.2d	v3, v0, v18[0]
    1758: 4ee3d442     	fsub.2d	v2, v2, v3
    175c: 9134c1c0     	add	x0, x14, #3376
    1760: 3caa6802     	str	q2, [x0, x10]
    1764: 913840c0     	add	x0, x6, #3600
    1768: 3cea6802     	ldr	q2, [x0, x10]
    176c: 4fd29823     	fmul.2d	v3, v1, v18[1]
    1770: 4ee3d442     	fsub.2d	v2, v2, v3
    1774: 913841c0     	add	x0, x14, #3600
    1778: 3caa6802     	str	q2, [x0, x10]
    177c: 913880c0     	add	x0, x6, #3616
    1780: 3cea6802     	ldr	q2, [x0, x10]
    1784: 4fd29803     	fmul.2d	v3, v0, v18[1]
    1788: 4ee3d442     	fsub.2d	v2, v2, v3
    178c: 913881c0     	add	x0, x14, #3616
    1790: 3caa6802     	str	q2, [x0, x10]
    1794: 913c00c0     	add	x0, x6, #3840
    1798: 3cea6802     	ldr	q2, [x0, x10]
    179c: 4fd49023     	fmul.2d	v3, v1, v20[0]
    17a0: 4ee3d442     	fsub.2d	v2, v2, v3
    17a4: 913c01c0     	add	x0, x14, #3840
    17a8: 3caa6802     	str	q2, [x0, x10]
    17ac: 913c40c0     	add	x0, x6, #3856
    17b0: 3cea6802     	ldr	q2, [x0, x10]
    17b4: 4fd49003     	fmul.2d	v3, v0, v20[0]
    17b8: 4ee3d442     	fsub.2d	v2, v2, v3
    17bc: 913c41c0     	add	x0, x14, #3856
    17c0: 3caa6802     	str	q2, [x0, x10]
    17c4: 913fc0c0     	add	x0, x6, #4080
    17c8: 3cea6802     	ldr	q2, [x0, x10]
    17cc: 4fd49823     	fmul.2d	v3, v1, v20[1]
    17d0: 4ee3d442     	fsub.2d	v2, v2, v3
    17d4: 913fc1c0     	add	x0, x14, #4080
    17d8: 3caa6802     	str	q2, [x0, x10]
    17dc: 914004c0     	add	x0, x6, #1, lsl #12     ; =4096
    17e0: 3cea6802     	ldr	q2, [x0, x10]
    17e4: 4fd49803     	fmul.2d	v3, v0, v20[1]
    17e8: 4ee3d442     	fsub.2d	v2, v2, v3
    17ec: 914005cd     	add	x13, x14, #1, lsl #12   ; =4096
    17f0: 3caa69a2     	str	q2, [x13, x10]
    17f4: d2821c00     	mov	x0, #4320
    17f8: 8b0000cd     	add	x13, x6, x0
    17fc: 3cea69a5     	ldr	q5, [x13, x10]
    1800: 3dc087e2     	ldr	q2, [sp, #528]
    1804: 4fc29022     	fmul.2d	v2, v1, v2[0]
    1808: 4ee2d4a2     	fsub.2d	v2, v5, v2
    180c: d2821c0d     	mov	x13, #4320
    1810: 8b0d01cd     	add	x13, x14, x13
    1814: 3caa69a2     	str	q2, [x13, x10]
    1818: d2821e0d     	mov	x13, #4336
    181c: 8b0d00cd     	add	x13, x6, x13
    1820: 3cea69a5     	ldr	q5, [x13, x10]
    1824: 3dc087e2     	ldr	q2, [sp, #528]
    1828: 4fc29003     	fmul.2d	v3, v0, v2[0]
    182c: 4ee3d4a3     	fsub.2d	v3, v5, v3
    1830: d2821e0d     	mov	x13, #4336
    1834: 8b0d01cd     	add	x13, x14, x13
    1838: 3caa69a3     	str	q3, [x13, x10]
    183c: d2823a0d     	mov	x13, #4560
    1840: 8b0d00cd     	add	x13, x6, x13
    1844: 3cea69a7     	ldr	q7, [x13, x10]
    1848: 4fc29825     	fmul.2d	v5, v1, v2[1]
    184c: 4ee5d4e5     	fsub.2d	v5, v7, v5
    1850: d2823a0d     	mov	x13, #4560
    1854: 8b0d01cd     	add	x13, x14, x13
    1858: 3caa69a5     	str	q5, [x13, x10]
    185c: d2823c0d     	mov	x13, #4576
    1860: 8b0d00cd     	add	x13, x6, x13
    1864: 3cea69a7     	ldr	q7, [x13, x10]
    1868: 3dc087e1     	ldr	q1, [sp, #528]
    186c: 4fc19805     	fmul.2d	v5, v0, v1[1]
    1870: 4ee5d4e5     	fsub.2d	v5, v7, v5
    1874: d2823c0d     	mov	x13, #4576
    1878: 8b0d01cd     	add	x13, x14, x13
    187c: 3caa69a5     	str	q5, [x13, x10]
    1880: 14000125     	b	0x1d14 <_mech_compact_numeric_5+0x1d14>
    1884: 3cea68c7     	ldr	q7, [x6, x10]
    1888: 4fc49031     	fmul.2d	v17, v1, v4[0]
    188c: 4ef1d4e2     	fsub.2d	v2, v7, v17
    1890: 3caa69c2     	str	q2, [x14, x10]
    1894: 910040cd     	add	x13, x6, #16
    1898: 3cea69b1     	ldr	q17, [x13, x10]
    189c: 4fc49013     	fmul.2d	v19, v0, v4[0]
    18a0: 4ef3d631     	fsub.2d	v17, v17, v19
    18a4: 910041cd     	add	x13, x14, #16
    18a8: 3caa69b1     	str	q17, [x13, x10]
    18ac: 9103c0cd     	add	x13, x6, #240
    18b0: 3cea69b1     	ldr	q17, [x13, x10]
    18b4: 4fc49833     	fmul.2d	v19, v1, v4[1]
    18b8: 4ef3d623     	fsub.2d	v3, v17, v19
    18bc: 9103c1cd     	add	x13, x14, #240
    18c0: 3caa69a3     	str	q3, [x13, x10]
    18c4: 910400cd     	add	x13, x6, #256
    18c8: 3cea69b1     	ldr	q17, [x13, x10]
    18cc: 4fc49813     	fmul.2d	v19, v0, v4[1]
    18d0: 4ef3d631     	fsub.2d	v17, v17, v19
    18d4: 910401cd     	add	x13, x14, #256
    18d8: 3caa69b1     	str	q17, [x13, x10]
    18dc: 910780cd     	add	x13, x6, #480
    18e0: 3cea69b1     	ldr	q17, [x13, x10]
    18e4: 4fc69033     	fmul.2d	v19, v1, v6[0]
    18e8: 4ef3d62b     	fsub.2d	v11, v17, v19
    18ec: 910781cd     	add	x13, x14, #480
    18f0: 3caa69ab     	str	q11, [x13, x10]
    18f4: 9107c0cd     	add	x13, x6, #496
    18f8: 3cea69b1     	ldr	q17, [x13, x10]
    18fc: 4fc69013     	fmul.2d	v19, v0, v6[0]
    1900: 4ef3d631     	fsub.2d	v17, v17, v19
    1904: 9107c1cd     	add	x13, x14, #496
    1908: 3caa69b1     	str	q17, [x13, x10]
    190c: 910b40cd     	add	x13, x6, #720
    1910: 3cea69b1     	ldr	q17, [x13, x10]
    1914: 4fc69833     	fmul.2d	v19, v1, v6[1]
    1918: 4ef3d62d     	fsub.2d	v13, v17, v19
    191c: 910b41cd     	add	x13, x14, #720
    1920: 3caa69ad     	str	q13, [x13, x10]
    1924: 910b80cd     	add	x13, x6, #736
    1928: 3cea69b1     	ldr	q17, [x13, x10]
    192c: 4fc69813     	fmul.2d	v19, v0, v6[1]
    1930: 4ef3d631     	fsub.2d	v17, v17, v19
    1934: 910b81cf     	add	x15, x14, #736
    1938: 3caa69f1     	str	q17, [x15, x10]
    193c: 910f00cf     	add	x15, x6, #960
    1940: 3cea69f1     	ldr	q17, [x15, x10]
    1944: 4fdf9033     	fmul.2d	v19, v1, v31[0]
    1948: 4ef3d62f     	fsub.2d	v15, v17, v19
    194c: 910f01cf     	add	x15, x14, #960
    1950: 3caa69ef     	str	q15, [x15, x10]
    1954: 910f40cf     	add	x15, x6, #976
    1958: 3cea69f1     	ldr	q17, [x15, x10]
    195c: 4fdf9013     	fmul.2d	v19, v0, v31[0]
    1960: 4ef3d631     	fsub.2d	v17, v17, v19
    1964: 910f41c0     	add	x0, x14, #976
    1968: 3caa6811     	str	q17, [x0, x10]
    196c: 9112c0c0     	add	x0, x6, #1200
    1970: 3cea6813     	ldr	q19, [x0, x10]
    1974: 4fdf9831     	fmul.2d	v17, v1, v31[1]
    1978: 4ef1d668     	fsub.2d	v8, v19, v17
    197c: 9112c1c0     	add	x0, x14, #1200
    1980: 3caa6808     	str	q8, [x0, x10]
    1984: 911300c0     	add	x0, x6, #1216
    1988: 3cea6813     	ldr	q19, [x0, x10]
    198c: 4fdf9815     	fmul.2d	v21, v0, v31[1]
    1990: 4ef5d673     	fsub.2d	v19, v19, v21
    1994: 911301c0     	add	x0, x14, #1216
    1998: 3caa6813     	str	q19, [x0, x10]
    199c: 911680c0     	add	x0, x6, #1440
    19a0: 3cea6815     	ldr	q21, [x0, x10]
    19a4: 4fdd9033     	fmul.2d	v19, v1, v29[0]
    19a8: 4ef3d6a9     	fsub.2d	v9, v21, v19
    19ac: 911681c0     	add	x0, x14, #1440
    19b0: 3caa6809     	str	q9, [x0, x10]
    19b4: 9116c0c0     	add	x0, x6, #1456
    19b8: 3cea6815     	ldr	q21, [x0, x10]
    19bc: 4fdd9017     	fmul.2d	v23, v0, v29[0]
    19c0: 4ef7d6b5     	fsub.2d	v21, v21, v23
    19c4: 9116c1c0     	add	x0, x14, #1456
    19c8: 3caa6815     	str	q21, [x0, x10]
    19cc: 911a40c0     	add	x0, x6, #1680
    19d0: 3cea6817     	ldr	q23, [x0, x10]
    19d4: 4fdd9835     	fmul.2d	v21, v1, v29[1]
    19d8: 4ef5d6ea     	fsub.2d	v10, v23, v21
    19dc: 911a41c0     	add	x0, x14, #1680
    19e0: 3caa680a     	str	q10, [x0, x10]
    19e4: 911a80c0     	add	x0, x6, #1696
    19e8: 3cea6817     	ldr	q23, [x0, x10]
    19ec: 4fdd9818     	fmul.2d	v24, v0, v29[1]
    19f0: 4ef8d6f7     	fsub.2d	v23, v23, v24
    19f4: 911a81c0     	add	x0, x14, #1696
    19f8: 3caa6817     	str	q23, [x0, x10]
    19fc: 911e00c0     	add	x0, x6, #1920
    1a00: 3cea6818     	ldr	q24, [x0, x10]
    1a04: 4fdb9037     	fmul.2d	v23, v1, v27[0]
    1a08: 4ef7d70c     	fsub.2d	v12, v24, v23
    1a0c: 911e01c0     	add	x0, x14, #1920
    1a10: 3caa680c     	str	q12, [x0, x10]
    1a14: 911e40c0     	add	x0, x6, #1936
    1a18: 3cea681a     	ldr	q26, [x0, x10]
    1a1c: 4fdb9018     	fmul.2d	v24, v0, v27[0]
    1a20: 4ef8d758     	fsub.2d	v24, v26, v24
    1a24: 911e41c0     	add	x0, x14, #1936
    1a28: 3caa6818     	str	q24, [x0, x10]
    1a2c: 9121c0c0     	add	x0, x6, #2160
    1a30: 3cea681a     	ldr	q26, [x0, x10]
    1a34: 4fdb983c     	fmul.2d	v28, v1, v27[1]
    1a38: 4efcd74e     	fsub.2d	v14, v26, v28
    1a3c: 9121c1c0     	add	x0, x14, #2160
    1a40: 3caa680e     	str	q14, [x0, x10]
    1a44: 912200c0     	add	x0, x6, #2176
    1a48: 3cea681c     	ldr	q28, [x0, x10]
    1a4c: 4fdb981a     	fmul.2d	v26, v0, v27[1]
    1a50: 4efad79a     	fsub.2d	v26, v28, v26
    1a54: 912201c0     	add	x0, x14, #2176
    1a58: 3caa681a     	str	q26, [x0, x10]
    1a5c: 912580c0     	add	x0, x6, #2400
    1a60: 3cea681c     	ldr	q28, [x0, x10]
    1a64: 4fd9903e     	fmul.2d	v30, v1, v25[0]
    1a68: 4efed795     	fsub.2d	v21, v28, v30
    1a6c: 912581c0     	add	x0, x14, #2400
    1a70: 3caa6815     	str	q21, [x0, x10]
    1a74: 9125c0c0     	add	x0, x6, #2416
    1a78: 3cea681e     	ldr	q30, [x0, x10]
    1a7c: 4fd9901c     	fmul.2d	v28, v0, v25[0]
    1a80: 4efcd7dc     	fsub.2d	v28, v30, v28
    1a84: 9125c1c0     	add	x0, x14, #2416
    1a88: 3caa681c     	str	q28, [x0, x10]
    1a8c: 912940c0     	add	x0, x6, #2640
    1a90: 3cea681e     	ldr	q30, [x0, x10]
    1a94: 4fd99825     	fmul.2d	v5, v1, v25[1]
    1a98: 4ee5d7d7     	fsub.2d	v23, v30, v5
    1a9c: 912941c0     	add	x0, x14, #2640
    1aa0: 3caa6817     	str	q23, [x0, x10]
    1aa4: 912980c0     	add	x0, x6, #2656
    1aa8: 3cea6805     	ldr	q5, [x0, x10]
    1aac: 4fd9981e     	fmul.2d	v30, v0, v25[1]
    1ab0: 4efed4be     	fsub.2d	v30, v5, v30
    1ab4: 912981c0     	add	x0, x14, #2656
    1ab8: 3caa681e     	str	q30, [x0, x10]
    1abc: 912d00c0     	add	x0, x6, #2880
    1ac0: 3cea6805     	ldr	q5, [x0, x10]
    1ac4: 4fd09027     	fmul.2d	v7, v1, v16[0]
    1ac8: 4ee7d4b1     	fsub.2d	v17, v5, v7
    1acc: 912d01c0     	add	x0, x14, #2880
    1ad0: 3caa6811     	str	q17, [x0, x10]
    1ad4: 912d40c0     	add	x0, x6, #2896
    1ad8: 3cea6805     	ldr	q5, [x0, x10]
    1adc: 4fd09007     	fmul.2d	v7, v0, v16[0]
    1ae0: 4ee7d4a5     	fsub.2d	v5, v5, v7
    1ae4: 912d41c0     	add	x0, x14, #2896
    1ae8: 3caa6805     	str	q5, [x0, x10]
    1aec: 9130c0c0     	add	x0, x6, #3120
    1af0: 3cea6805     	ldr	q5, [x0, x10]
    1af4: 4fd09827     	fmul.2d	v7, v1, v16[1]
    1af8: 4ee7d4b3     	fsub.2d	v19, v5, v7
    1afc: 9130c1c0     	add	x0, x14, #3120
    1b00: 3caa6813     	str	q19, [x0, x10]
    1b04: 913100c0     	add	x0, x6, #3136
    1b08: 3cea6805     	ldr	q5, [x0, x10]
    1b0c: 4fd09807     	fmul.2d	v7, v0, v16[1]
    1b10: 4ee7d4a5     	fsub.2d	v5, v5, v7
    1b14: 913101c0     	add	x0, x14, #3136
    1b18: 3caa6805     	str	q5, [x0, x10]
    1b1c: 913480c0     	add	x0, x6, #3360
    1b20: 3cea6805     	ldr	q5, [x0, x10]
    1b24: 4fd29027     	fmul.2d	v7, v1, v18[0]
    1b28: 4ee7d4b8     	fsub.2d	v24, v5, v7
    1b2c: 913481c0     	add	x0, x14, #3360
    1b30: 3caa6818     	str	q24, [x0, x10]
    1b34: 9134c0c0     	add	x0, x6, #3376
    1b38: 3cea6805     	ldr	q5, [x0, x10]
    1b3c: 4fd29007     	fmul.2d	v7, v0, v18[0]
    1b40: 4ee7d4a5     	fsub.2d	v5, v5, v7
    1b44: 9134c1c0     	add	x0, x14, #3376
    1b48: 3caa6805     	str	q5, [x0, x10]
    1b4c: 913840c0     	add	x0, x6, #3600
    1b50: 3cea6805     	ldr	q5, [x0, x10]
    1b54: 4fd29827     	fmul.2d	v7, v1, v18[1]
    1b58: 4ee7d4ba     	fsub.2d	v26, v5, v7
    1b5c: 913841c0     	add	x0, x14, #3600
    1b60: 3caa681a     	str	q26, [x0, x10]
    1b64: 913880c0     	add	x0, x6, #3616
    1b68: 3cea6805     	ldr	q5, [x0, x10]
    1b6c: 4fd29807     	fmul.2d	v7, v0, v18[1]
    1b70: 4ee7d4a5     	fsub.2d	v5, v5, v7
    1b74: 913881c0     	add	x0, x14, #3616
    1b78: 3caa6805     	str	q5, [x0, x10]
    1b7c: 913c00c0     	add	x0, x6, #3840
    1b80: 3cea6805     	ldr	q5, [x0, x10]
    1b84: 4fd49027     	fmul.2d	v7, v1, v20[0]
    1b88: 4ee7d4bc     	fsub.2d	v28, v5, v7
    1b8c: 913c01c0     	add	x0, x14, #3840
    1b90: 3caa681c     	str	q28, [x0, x10]
    1b94: 913c40c0     	add	x0, x6, #3856
    1b98: 3cea6805     	ldr	q5, [x0, x10]
    1b9c: 4fd49007     	fmul.2d	v7, v0, v20[0]
    1ba0: 4ee7d4a5     	fsub.2d	v5, v5, v7
    1ba4: 913c41c0     	add	x0, x14, #3856
    1ba8: 3caa6805     	str	q5, [x0, x10]
    1bac: 913fc0c0     	add	x0, x6, #4080
    1bb0: 3cea6805     	ldr	q5, [x0, x10]
    1bb4: 4fd49827     	fmul.2d	v7, v1, v20[1]
    1bb8: 4ee7d4a5     	fsub.2d	v5, v5, v7
    1bbc: 913fc1c0     	add	x0, x14, #4080
    1bc0: 3caa6805     	str	q5, [x0, x10]
    1bc4: 914004c0     	add	x0, x6, #1, lsl #12     ; =4096
    1bc8: 3cea6807     	ldr	q7, [x0, x10]
    1bcc: 4fd4981e     	fmul.2d	v30, v0, v20[1]
    1bd0: 4efed4e7     	fsub.2d	v7, v7, v30
    1bd4: 914005c0     	add	x0, x14, #1, lsl #12    ; =4096
    1bd8: 3caa6807     	str	q7, [x0, x10]
    1bdc: d2821c00     	mov	x0, #4320
    1be0: 8b0000c0     	add	x0, x6, x0
    1be4: 3cea6807     	ldr	q7, [x0, x10]
    1be8: 3dc087f6     	ldr	q22, [sp, #528]
    1bec: 4fd6903e     	fmul.2d	v30, v1, v22[0]
    1bf0: 4efed4e7     	fsub.2d	v7, v7, v30
    1bf4: d2821c00     	mov	x0, #4320
    1bf8: 8b0001c0     	add	x0, x14, x0
    1bfc: 3caa6807     	str	q7, [x0, x10]
    1c00: d2821e00     	mov	x0, #4336
    1c04: 8b0000c0     	add	x0, x6, x0
    1c08: 3cea681e     	ldr	q30, [x0, x10]
    1c0c: 4fd69016     	fmul.2d	v22, v0, v22[0]
    1c10: 4ef6d7de     	fsub.2d	v30, v30, v22
    1c14: d2821e00     	mov	x0, #4336
    1c18: 8b0001c0     	add	x0, x14, x0
    1c1c: 3caa681e     	str	q30, [x0, x10]
    1c20: d2823a00     	mov	x0, #4560
    1c24: 8b0000c0     	add	x0, x6, x0
    1c28: 3cea681e     	ldr	q30, [x0, x10]
    1c2c: 3dc087f6     	ldr	q22, [sp, #528]
    1c30: 4fd69821     	fmul.2d	v1, v1, v22[1]
    1c34: 4ee1d7c1     	fsub.2d	v1, v30, v1
    1c38: d2823a00     	mov	x0, #4560
    1c3c: 8b0001c0     	add	x0, x14, x0
    1c40: 3caa6801     	str	q1, [x0, x10]
    1c44: d2823c00     	mov	x0, #4576
    1c48: 8b0000c0     	add	x0, x6, x0
    1c4c: 3cea681e     	ldr	q30, [x0, x10]
    1c50: 4fd69800     	fmul.2d	v0, v0, v22[1]
    1c54: 4ee0d7c0     	fsub.2d	v0, v30, v0
    1c58: d2823c00     	mov	x0, #4576
    1c5c: 8b0001c0     	add	x0, x14, x0
    1c60: 3caa6800     	str	q0, [x0, x10]
    1c64: 0f000400     	movi.2s	v0, #0
    1c68: 1e620842     	fmul	d2, d2, d2
    1c6c: 1e622800     	fadd	d0, d0, d2
    1c70: 1e630862     	fmul	d2, d3, d3
    1c74: 1e622800     	fadd	d0, d0, d2
    1c78: 1e6b0962     	fmul	d2, d11, d11
    1c7c: 1e622800     	fadd	d0, d0, d2
    1c80: 1e6d09a2     	fmul	d2, d13, d13
    1c84: 1e622800     	fadd	d0, d0, d2
    1c88: 1e6f09e2     	fmul	d2, d15, d15
    1c8c: 1e622800     	fadd	d0, d0, d2
    1c90: 1e680902     	fmul	d2, d8, d8
    1c94: 1e622800     	fadd	d0, d0, d2
    1c98: 1e690922     	fmul	d2, d9, d9
    1c9c: 1e622800     	fadd	d0, d0, d2
    1ca0: 1e6a0942     	fmul	d2, d10, d10
    1ca4: 1e622800     	fadd	d0, d0, d2
    1ca8: 1e6c0982     	fmul	d2, d12, d12
    1cac: 1e622800     	fadd	d0, d0, d2
    1cb0: 1e6e09c2     	fmul	d2, d14, d14
    1cb4: 1e622800     	fadd	d0, d0, d2
    1cb8: 1e750aa2     	fmul	d2, d21, d21
    1cbc: 1e622800     	fadd	d0, d0, d2
    1cc0: 1e770ae2     	fmul	d2, d23, d23
    1cc4: 1e622800     	fadd	d0, d0, d2
    1cc8: 1e710a22     	fmul	d2, d17, d17
    1ccc: 1e622800     	fadd	d0, d0, d2
    1cd0: 1e730a62     	fmul	d2, d19, d19
    1cd4: 1e622800     	fadd	d0, d0, d2
    1cd8: 1e780b02     	fmul	d2, d24, d24
    1cdc: 1e622800     	fadd	d0, d0, d2
    1ce0: 1e7a0b42     	fmul	d2, d26, d26
    1ce4: 1e622800     	fadd	d0, d0, d2
    1ce8: 1e7c0b82     	fmul	d2, d28, d28
    1cec: 1e622800     	fadd	d0, d0, d2
    1cf0: 1e6508a2     	fmul	d2, d5, d5
    1cf4: 1e622800     	fadd	d0, d0, d2
    1cf8: 1e6708e2     	fmul	d2, d7, d7
    1cfc: 1e622800     	fadd	d0, d0, d2
    1d00: 1e610821     	fmul	d1, d1, d1
    1d04: 1e612800     	fadd	d0, d0, d1
    1d08: fd00ffe0     	str	d0, [sp, #504]
    1d0c: 91000560     	add	x0, x11, #1
    1d10: f900fbe0     	str	x0, [sp, #496]
    1d14: 91001108     	add	x8, x8, #4
    1d18: 17fffa18     	b	0x578 <_mech_compact_numeric_5+0x578>
    1d1c: d28000a0     	mov	x0, #5
    1d20: f9000040     	str	x0, [x2]
    1d24: 52926060     	mov	w0, #37635
    1d28: 72a00020     	movk	w0, #1, lsl #16
    1d2c: 14000007     	b	0x1d48 <_mech_compact_numeric_5+0x1d48>
    1d30: d2801c4b     	mov	x11, #226
    1d34: f900004b     	str	x11, [x2]
    1d38: d2800080     	mov	x0, #4
    1d3c: 14000003     	b	0x1d48 <_mech_compact_numeric_5+0x1d48>
    1d40: d2801a21     	mov	x1, #209
    1d44: f9000041     	str	x1, [x2]
    1d48: f9400041     	ldr	x1, [x2]
    1d4c: 910ac3ff     	add	sp, sp, #688
    1d50: 6cc127e8     	ldp	d8, d9, [sp], #16
    1d54: 6cc12fea     	ldp	d10, d11, [sp], #16
    1d58: 6cc137ec     	ldp	d12, d13, [sp], #16
    1d5c: 6cc13fee     	ldp	d14, d15, [sp], #16
    1d60: a8c17bfd     	ldp	x29, x30, [sp], #16
    1d64: d65f0fff     	retab
		...
