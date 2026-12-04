
/private/tmp/mech-polybench-optimization/aligned-packed-epilogue-bands/qualified/entry/2mm/original/entry.o:	file format mach-o arm64

Disassembly of section __TEXT,__text:

0000000000002000 <_mech_compact_f64_products_packed_epilogue_rows>:
    2000: d503237f     	pacibsp
    2004: a9bf7bfd     	stp	x29, x30, [sp, #-16]!
    2008: 910003fd     	mov	x29, sp
    200c: a9bf73fb     	stp	x27, x28, [sp, #-16]!
    2010: a9bf6bf9     	stp	x25, x26, [sp, #-16]!
    2014: a9bf63f7     	stp	x23, x24, [sp, #-16]!
    2018: a9bf5bf5     	stp	x21, x22, [sp, #-16]!
    201c: a9bf53f3     	stp	x19, x20, [sp, #-16]!
    2020: d1400bff     	sub	sp, sp, #2, lsl #12     ; =8192
    2024: f940001b     	ldr	x27, [x0]
    2028: f9400403     	ldr	x3, [x0, #8]
    202c: f9400804     	ldr	x4, [x0, #16]
    2030: f9400c05     	ldr	x5, [x0, #24]
    2034: f940100e     	ldr	x14, [x0, #32]
    2038: f940140d     	ldr	x13, [x0, #40]
    203c: f9401c06     	ldr	x6, [x0, #56]
    2040: f9402007     	ldr	x7, [x0, #64]
    2044: f9402808     	ldr	x8, [x0, #80]
    2048: f9402c09     	ldr	x9, [x0, #88]
    204c: f100005f     	cmp	x2, #0
    2050: 9a9f07ea     	cset	x10, ne
    2054: 92400440     	and	x0, x2, #0x3
    2058: f100001f     	cmp	x0, #0
    205c: 9a9f17eb     	cset	x11, eq
    2060: 0a0b014b     	and	w11, w10, w11
    2064: d10004ec     	sub	x12, x7, #1
    2068: f100819f     	cmp	x12, #32
    206c: 9a9f27ec     	cset	x12, lo
    2070: 0a0c016b     	and	w11, w11, w12
    2074: f10030df     	cmp	x6, #12
    2078: 9a9f37ec     	cset	x12, hs
    207c: f10080df     	cmp	x6, #32
    2080: 9a9f87ef     	cset	x15, ls
    2084: 0a0f018c     	and	w12, w12, w15
    2088: f100311f     	cmp	x8, #12
    208c: 9a9f37ef     	cset	x15, hs
    2090: aa0800c0     	orr	x0, x6, x8
    2094: 92400000     	and	x0, x0, #0x1
    2098: f100001f     	cmp	x0, #0
    209c: 9a9f17e0     	cset	x0, eq
    20a0: 0a0001ef     	and	w15, w15, w0
    20a4: 0a0f018c     	and	w12, w12, w15
    20a8: 0a0c016b     	and	w11, w11, w12
    20ac: 8b0600ec     	add	x12, x7, x6
    20b0: f104019f     	cmp	x12, #256
    20b4: 9a9f87ec     	cset	x12, ls
    20b8: 0a0c016b     	and	w11, w11, w12
    20bc: 53001d6b     	uxtb	w11, w11
    20c0: b5003a2b     	cbnz	x11, 0x2804 <_mech_compact_f64_products_packed_epilogue_rows+0x804>
    20c4: f10000df     	cmp	x6, #0
    20c8: 9a9f07eb     	cset	x11, ne
    20cc: f100011f     	cmp	x8, #0
    20d0: 9a9f07ec     	cset	x12, ne
    20d4: 2a0c016b     	orr	w11, w11, w12
    20d8: 0a0b014a     	and	w10, w10, w11
    20dc: 53001d4a     	uxtb	w10, w10
    20e0: b400726a     	cbz	x10, 0x2f2c <_mech_compact_f64_products_packed_epilogue_rows+0xf2c>
    20e4: d280000a     	mov	x10, #0
    20e8: 9e6701b0     	fmov	d16, x13
    20ec: d37df10c     	lsl	x12, x8, #3
    20f0: 910003ed     	mov	x13, sp
    20f4: 4f00e411     	movi.16b	v17, #0
    20f8: 4e080612     	dup.2d	v18, v16[0]
    20fc: 9e6701d3     	fmov	d19, x14
    2100: d37df0ce     	lsl	x14, x6, #3
    2104: 4e080674     	dup.2d	v20, v19[0]
    2108: eb02015f     	cmp	x10, x2
    210c: 54007102     	b.hs	0x2f2c <_mech_compact_f64_products_packed_epilogue_rows+0xf2c>
    2110: cb0a0040     	sub	x0, x2, x10
    2114: f100101f     	cmp	x0, #4
    2118: 54001d22     	b.hs	0x24bc <_mech_compact_f64_products_packed_epilogue_rows+0x4bc>
    211c: f100081f     	cmp	x0, #2
    2120: 54000c22     	b.hs	0x22a4 <_mech_compact_f64_products_packed_epilogue_rows+0x2a4>
    2124: d280000b     	mov	x11, #0
    2128: eb06017f     	cmp	x11, x6
    212c: 540006a3     	b.lo	0x2200 <_mech_compact_f64_products_packed_epilogue_rows+0x200>
    2130: d280000b     	mov	x11, #0
    2134: eb08017f     	cmp	x11, x8
    2138: 54000063     	b.lo	0x2144 <_mech_compact_f64_products_packed_epilogue_rows+0x144>
    213c: 9100054a     	add	x10, x10, #1
    2140: 17fffff2     	b	0x2108 <_mech_compact_f64_products_packed_epilogue_rows+0x108>
    2144: cb0b0100     	sub	x0, x8, x11
    2148: f100081f     	cmp	x0, #2
    214c: 540002c2     	b.hs	0x21a4 <_mech_compact_f64_products_packed_epilogue_rows+0x1a4>
    2150: d280000f     	mov	x15, #0
    2154: 0f000400     	movi.2s	v0, #0
    2158: eb0901ff     	cmp	x15, x9
    215c: 54000143     	b.lo	0x2184 <_mech_compact_f64_products_packed_epilogue_rows+0x184>
    2160: 9b087d40     	mul	x0, x10, x8
    2164: 8b000caf     	add	x15, x5, x0, lsl #3
    2168: fc6b79e1     	ldr	d1, [x15, x11, lsl #3]
    216c: 1e610a01     	fmul	d1, d16, d1
    2170: 1e612800     	fadd	d0, d0, d1
    2174: 8b000c20     	add	x0, x1, x0, lsl #3
    2178: fc2b7800     	str	d0, [x0, x11, lsl #3]
    217c: 9100056b     	add	x11, x11, #1
    2180: 17ffffed     	b	0x2134 <_mech_compact_f64_products_packed_epilogue_rows+0x134>
    2184: 8b0b0c80     	add	x0, x4, x11, lsl #3
    2188: 9b0c7df3     	mul	x19, x15, x12
    218c: fc736801     	ldr	d1, [x0, x19]
    2190: fc6f79a2     	ldr	d2, [x13, x15, lsl #3]
    2194: 910005ef     	add	x15, x15, #1
    2198: 1e610841     	fmul	d1, d2, d1
    219c: 1e612800     	fadd	d0, d0, d1
    21a0: 17ffffee     	b	0x2158 <_mech_compact_f64_products_packed_epilogue_rows+0x158>
    21a4: d280000f     	mov	x15, #0
    21a8: 4eb11e35     	mov.16b	v21, v17
    21ac: eb0901ff     	cmp	x15, x9
    21b0: 54000163     	b.lo	0x21dc <_mech_compact_f64_products_packed_epilogue_rows+0x1dc>
    21b4: 9b087d40     	mul	x0, x10, x8
    21b8: 8b000cb3     	add	x19, x5, x0, lsl #3
    21bc: d37df16f     	lsl	x15, x11, #3
    21c0: 3cef6a60     	ldr	q0, [x19, x15]
    21c4: 6e60de40     	fmul.2d	v0, v18, v0
    21c8: 4e60d6a0     	fadd.2d	v0, v21, v0
    21cc: 8b000c20     	add	x0, x1, x0, lsl #3
    21d0: 3caf6800     	str	q0, [x0, x15]
    21d4: 9100096b     	add	x11, x11, #2
    21d8: 17ffffd7     	b	0x2134 <_mech_compact_f64_products_packed_epilogue_rows+0x134>
    21dc: 8b0b0c80     	add	x0, x4, x11, lsl #3
    21e0: 9b0c7df3     	mul	x19, x15, x12
    21e4: 3cf36800     	ldr	q0, [x0, x19]
    21e8: 8b0f0da0     	add	x0, x13, x15, lsl #3
    21ec: 910005ef     	add	x15, x15, #1
    21f0: 4d40cc01     	ld1r.2d	{ v1 }, [x0]
    21f4: 6e60dc20     	fmul.2d	v0, v1, v0
    21f8: 4e60d6b5     	fadd.2d	v21, v21, v0
    21fc: 17ffffec     	b	0x21ac <_mech_compact_f64_products_packed_epilogue_rows+0x1ac>
    2200: cb0b00c0     	sub	x0, x6, x11
    2204: f100081f     	cmp	x0, #2
    2208: 54000262     	b.hs	0x2254 <_mech_compact_f64_products_packed_epilogue_rows+0x254>
    220c: d280000f     	mov	x15, #0
    2210: 0f000400     	movi.2s	v0, #0
    2214: eb0701ff     	cmp	x15, x7
    2218: 540000a3     	b.lo	0x222c <_mech_compact_f64_products_packed_epilogue_rows+0x22c>
    221c: 1e600a60     	fmul	d0, d19, d0
    2220: fc2b79a0     	str	d0, [x13, x11, lsl #3]
    2224: 9100056b     	add	x11, x11, #1
    2228: 17ffffc0     	b	0x2128 <_mech_compact_f64_products_packed_epilogue_rows+0x128>
    222c: 8b0b0c60     	add	x0, x3, x11, lsl #3
    2230: 9b0e7df3     	mul	x19, x15, x14
    2234: fc736801     	ldr	d1, [x0, x19]
    2238: 9b077d40     	mul	x0, x10, x7
    223c: 8b000f60     	add	x0, x27, x0, lsl #3
    2240: fc6f7802     	ldr	d2, [x0, x15, lsl #3]
    2244: 910005ef     	add	x15, x15, #1
    2248: 1e610841     	fmul	d1, d2, d1
    224c: 1e612800     	fadd	d0, d0, d1
    2250: 17fffff1     	b	0x2214 <_mech_compact_f64_products_packed_epilogue_rows+0x214>
    2254: d280000f     	mov	x15, #0
    2258: 4eb11e20     	mov.16b	v0, v17
    225c: eb0701ff     	cmp	x15, x7
    2260: 540000c3     	b.lo	0x2278 <_mech_compact_f64_products_packed_epilogue_rows+0x278>
    2264: 6e60de80     	fmul.2d	v0, v20, v0
    2268: d37df160     	lsl	x0, x11, #3
    226c: 3ca069a0     	str	q0, [x13, x0]
    2270: 9100096b     	add	x11, x11, #2
    2274: 17ffffad     	b	0x2128 <_mech_compact_f64_products_packed_epilogue_rows+0x128>
    2278: 8b0b0c60     	add	x0, x3, x11, lsl #3
    227c: 9b0e7df3     	mul	x19, x15, x14
    2280: 3cf36801     	ldr	q1, [x0, x19]
    2284: 9b077d40     	mul	x0, x10, x7
    2288: 8b000f60     	add	x0, x27, x0, lsl #3
    228c: 8b0f0c00     	add	x0, x0, x15, lsl #3
    2290: 910005ef     	add	x15, x15, #1
    2294: 4d40cc02     	ld1r.2d	{ v2 }, [x0]
    2298: 6e61dc41     	fmul.2d	v1, v2, v1
    229c: 4e61d400     	fadd.2d	v0, v0, v1
    22a0: 17ffffef     	b	0x225c <_mech_compact_f64_products_packed_epilogue_rows+0x25c>
    22a4: d280000b     	mov	x11, #0
    22a8: eb06017f     	cmp	x11, x6
    22ac: 54000943     	b.lo	0x23d4 <_mech_compact_f64_products_packed_epilogue_rows+0x3d4>
    22b0: d280000b     	mov	x11, #0
    22b4: eb08017f     	cmp	x11, x8
    22b8: 54000063     	b.lo	0x22c4 <_mech_compact_f64_products_packed_epilogue_rows+0x2c4>
    22bc: 9100094a     	add	x10, x10, #2
    22c0: 17ffff92     	b	0x2108 <_mech_compact_f64_products_packed_epilogue_rows+0x108>
    22c4: cb0b0100     	sub	x0, x8, x11
    22c8: f100081f     	cmp	x0, #2
    22cc: 54000402     	b.hs	0x234c <_mech_compact_f64_products_packed_epilogue_rows+0x34c>
    22d0: d280000f     	mov	x15, #0
    22d4: 0f000418     	movi.2s	v24, #0
    22d8: 4eb81f1b     	mov.16b	v27, v24
    22dc: eb0901ff     	cmp	x15, x9
    22e0: 540001e3     	b.lo	0x231c <_mech_compact_f64_products_packed_epilogue_rows+0x31c>
    22e4: 9b087d40     	mul	x0, x10, x8
    22e8: 8b000caf     	add	x15, x5, x0, lsl #3
    22ec: fc6b79e4     	ldr	d4, [x15, x11, lsl #3]
    22f0: 1e640a04     	fmul	d4, d16, d4
    22f4: 1e642b04     	fadd	d4, d24, d4
    22f8: 8b000c20     	add	x0, x1, x0, lsl #3
    22fc: fc2b7804     	str	d4, [x0, x11, lsl #3]
    2300: 8b080173     	add	x19, x11, x8
    2304: fc7379e5     	ldr	d5, [x15, x19, lsl #3]
    2308: 1e650a05     	fmul	d5, d16, d5
    230c: 1e652b65     	fadd	d5, d27, d5
    2310: fc337805     	str	d5, [x0, x19, lsl #3]
    2314: 9100056b     	add	x11, x11, #1
    2318: 17ffffe7     	b	0x22b4 <_mech_compact_f64_products_packed_epilogue_rows+0x2b4>
    231c: 8b0b0c80     	add	x0, x4, x11, lsl #3
    2320: 9b0c7df3     	mul	x19, x15, x12
    2324: fc736807     	ldr	d7, [x0, x19]
    2328: 8b0f0da0     	add	x0, x13, x15, lsl #3
    232c: fc6f79b6     	ldr	d22, [x13, x15, lsl #3]
    2330: fc697815     	ldr	d21, [x0, x9, lsl #3]
    2334: 910005ef     	add	x15, x15, #1
    2338: 1e670ad6     	fmul	d22, d22, d7
    233c: 1e762b18     	fadd	d24, d24, d22
    2340: 1e670aa7     	fmul	d7, d21, d7
    2344: 1e672b7b     	fadd	d27, d27, d7
    2348: 17ffffe5     	b	0x22dc <_mech_compact_f64_products_packed_epilogue_rows+0x2dc>
    234c: d280000f     	mov	x15, #0
    2350: 4eb11e20     	mov.16b	v0, v17
    2354: 4eb11e21     	mov.16b	v1, v17
    2358: eb0901ff     	cmp	x15, x9
    235c: 54000223     	b.lo	0x23a0 <_mech_compact_f64_products_packed_epilogue_rows+0x3a0>
    2360: 9b087d40     	mul	x0, x10, x8
    2364: 8b000caf     	add	x15, x5, x0, lsl #3
    2368: d37df173     	lsl	x19, x11, #3
    236c: 3cf369f5     	ldr	q21, [x15, x19]
    2370: 6e75de55     	fmul.2d	v21, v18, v21
    2374: 4e75d435     	fadd.2d	v21, v1, v21
    2378: 8b000c20     	add	x0, x1, x0, lsl #3
    237c: 3cb36815     	str	q21, [x0, x19]
    2380: 8b080173     	add	x19, x11, x8
    2384: d37df273     	lsl	x19, x19, #3
    2388: 3cf369f5     	ldr	q21, [x15, x19]
    238c: 6e75de55     	fmul.2d	v21, v18, v21
    2390: 4e75d415     	fadd.2d	v21, v0, v21
    2394: 3cb36815     	str	q21, [x0, x19]
    2398: 9100096b     	add	x11, x11, #2
    239c: 17ffffc6     	b	0x22b4 <_mech_compact_f64_products_packed_epilogue_rows+0x2b4>
    23a0: 8b0b0c80     	add	x0, x4, x11, lsl #3
    23a4: 9b0c7df3     	mul	x19, x15, x12
    23a8: 3cf36815     	ldr	q21, [x0, x19]
    23ac: 8b0f0db3     	add	x19, x13, x15, lsl #3
    23b0: 8b090e60     	add	x0, x19, x9, lsl #3
    23b4: 910005ef     	add	x15, x15, #1
    23b8: 4d40ce76     	ld1r.2d	{ v22 }, [x19]
    23bc: 6e75ded6     	fmul.2d	v22, v22, v21
    23c0: 4e76d421     	fadd.2d	v1, v1, v22
    23c4: 4d40cc16     	ld1r.2d	{ v22 }, [x0]
    23c8: 6e75ded5     	fmul.2d	v21, v22, v21
    23cc: 4e75d400     	fadd.2d	v0, v0, v21
    23d0: 17ffffe2     	b	0x2358 <_mech_compact_f64_products_packed_epilogue_rows+0x358>
    23d4: cb0b00cf     	sub	x15, x6, x11
    23d8: f10009ff     	cmp	x15, #2
    23dc: 54000362     	b.hs	0x2448 <_mech_compact_f64_products_packed_epilogue_rows+0x448>
    23e0: d280000f     	mov	x15, #0
    23e4: 0f000415     	movi.2s	v21, #0
    23e8: 4eb51eb8     	mov.16b	v24, v21
    23ec: eb0701ff     	cmp	x15, x7
    23f0: 54000103     	b.lo	0x2410 <_mech_compact_f64_products_packed_epilogue_rows+0x410>
    23f4: 1e750a75     	fmul	d21, d19, d21
    23f8: fc2b79b5     	str	d21, [x13, x11, lsl #3]
    23fc: 1e780a75     	fmul	d21, d19, d24
    2400: 8b060160     	add	x0, x11, x6
    2404: fc2079b5     	str	d21, [x13, x0, lsl #3]
    2408: 9100056b     	add	x11, x11, #1
    240c: 17ffffa7     	b	0x22a8 <_mech_compact_f64_products_packed_epilogue_rows+0x2a8>
    2410: 8b0b0c60     	add	x0, x3, x11, lsl #3
    2414: 9b0e7df7     	mul	x23, x15, x14
    2418: fc776817     	ldr	d23, [x0, x23]
    241c: 9b077d40     	mul	x0, x10, x7
    2420: 8b000f60     	add	x0, x27, x0, lsl #3
    2424: 8b0f0c17     	add	x23, x0, x15, lsl #3
    2428: fc6f781a     	ldr	d26, [x0, x15, lsl #3]
    242c: fc677af9     	ldr	d25, [x23, x7, lsl #3]
    2430: 910005ef     	add	x15, x15, #1
    2434: 1e770b5a     	fmul	d26, d26, d23
    2438: 1e7a2ab5     	fadd	d21, d21, d26
    243c: 1e770b37     	fmul	d23, d25, d23
    2440: 1e772b18     	fadd	d24, d24, d23
    2444: 17ffffea     	b	0x23ec <_mech_compact_f64_products_packed_epilogue_rows+0x3ec>
    2448: d280000f     	mov	x15, #0
    244c: 4eb11e20     	mov.16b	v0, v17
    2450: 4eb11e21     	mov.16b	v1, v17
    2454: eb0701ff     	cmp	x15, x7
    2458: 54000143     	b.lo	0x2480 <_mech_compact_f64_products_packed_epilogue_rows+0x480>
    245c: 6e61de9b     	fmul.2d	v27, v20, v1
    2460: d37df160     	lsl	x0, x11, #3
    2464: 3ca069bb     	str	q27, [x13, x0]
    2468: 6e60de9c     	fmul.2d	v28, v20, v0
    246c: 8b060160     	add	x0, x11, x6
    2470: d37df000     	lsl	x0, x0, #3
    2474: 3ca069bc     	str	q28, [x13, x0]
    2478: 9100096b     	add	x11, x11, #2
    247c: 17ffff8b     	b	0x22a8 <_mech_compact_f64_products_packed_epilogue_rows+0x2a8>
    2480: 8b0b0c60     	add	x0, x3, x11, lsl #3
    2484: 9b0e7df3     	mul	x19, x15, x14
    2488: 3cf3681e     	ldr	q30, [x0, x19]
    248c: 9b077d40     	mul	x0, x10, x7
    2490: 8b000f60     	add	x0, x27, x0, lsl #3
    2494: 8b0f0c13     	add	x19, x0, x15, lsl #3
    2498: 8b070e60     	add	x0, x19, x7, lsl #3
    249c: 910005ef     	add	x15, x15, #1
    24a0: 4d40ce7f     	ld1r.2d	{ v31 }, [x19]
    24a4: 6e7edfff     	fmul.2d	v31, v31, v30
    24a8: 4e7fd421     	fadd.2d	v1, v1, v31
    24ac: 4d40cc1f     	ld1r.2d	{ v31 }, [x0]
    24b0: 6e7edffe     	fmul.2d	v30, v31, v30
    24b4: 4e7ed400     	fadd.2d	v0, v0, v30
    24b8: 17ffffe7     	b	0x2454 <_mech_compact_f64_products_packed_epilogue_rows+0x454>
    24bc: d280000b     	mov	x11, #0
    24c0: eb06017f     	cmp	x11, x6
    24c4: 54000e83     	b.lo	0x2694 <_mech_compact_f64_products_packed_epilogue_rows+0x694>
    24c8: d280000b     	mov	x11, #0
    24cc: eb08017f     	cmp	x11, x8
    24d0: 54000063     	b.lo	0x24dc <_mech_compact_f64_products_packed_epilogue_rows+0x4dc>
    24d4: 9100114a     	add	x10, x10, #4
    24d8: 17ffff0c     	b	0x2108 <_mech_compact_f64_products_packed_epilogue_rows+0x108>
    24dc: cb0b0100     	sub	x0, x8, x11
    24e0: f100081f     	cmp	x0, #2
    24e4: 54000682     	b.hs	0x25b4 <_mech_compact_f64_products_packed_epilogue_rows+0x5b4>
    24e8: d280000f     	mov	x15, #0
    24ec: 0f000418     	movi.2s	v24, #0
    24f0: 4eb81f15     	mov.16b	v21, v24
    24f4: 4eb81f16     	mov.16b	v22, v24
    24f8: 4eb81f17     	mov.16b	v23, v24
    24fc: eb0901ff     	cmp	x15, x9
    2500: 54000323     	b.lo	0x2564 <_mech_compact_f64_products_packed_epilogue_rows+0x564>
    2504: 9b087d40     	mul	x0, x10, x8
    2508: 8b000caf     	add	x15, x5, x0, lsl #3
    250c: fc6b79e0     	ldr	d0, [x15, x11, lsl #3]
    2510: 1e600a00     	fmul	d0, d16, d0
    2514: 1e602b00     	fadd	d0, d24, d0
    2518: 8b000c33     	add	x19, x1, x0, lsl #3
    251c: fc2b7a60     	str	d0, [x19, x11, lsl #3]
    2520: 8b080160     	add	x0, x11, x8
    2524: fc6079e0     	ldr	d0, [x15, x0, lsl #3]
    2528: 1e600a00     	fmul	d0, d16, d0
    252c: 1e602ae0     	fadd	d0, d23, d0
    2530: fc207a60     	str	d0, [x19, x0, lsl #3]
    2534: 8b080000     	add	x0, x0, x8
    2538: fc6079e0     	ldr	d0, [x15, x0, lsl #3]
    253c: 1e600a00     	fmul	d0, d16, d0
    2540: 1e602ac0     	fadd	d0, d22, d0
    2544: fc207a60     	str	d0, [x19, x0, lsl #3]
    2548: 8b080000     	add	x0, x0, x8
    254c: fc6079e0     	ldr	d0, [x15, x0, lsl #3]
    2550: 1e600a00     	fmul	d0, d16, d0
    2554: 1e602aa0     	fadd	d0, d21, d0
    2558: fc207a60     	str	d0, [x19, x0, lsl #3]
    255c: 9100056b     	add	x11, x11, #1
    2560: 17ffffdb     	b	0x24cc <_mech_compact_f64_products_packed_epilogue_rows+0x4cc>
    2564: 8b0b0c80     	add	x0, x4, x11, lsl #3
    2568: 9b0c7df3     	mul	x19, x15, x12
    256c: fc736800     	ldr	d0, [x0, x19]
    2570: 8b0f0da0     	add	x0, x13, x15, lsl #3
    2574: fc6f79a2     	ldr	d2, [x13, x15, lsl #3]
    2578: 8b090c13     	add	x19, x0, x9, lsl #3
    257c: fc697803     	ldr	d3, [x0, x9, lsl #3]
    2580: 8b090e60     	add	x0, x19, x9, lsl #3
    2584: fc697a64     	ldr	d4, [x19, x9, lsl #3]
    2588: fc697801     	ldr	d1, [x0, x9, lsl #3]
    258c: 910005ef     	add	x15, x15, #1
    2590: 1e600842     	fmul	d2, d2, d0
    2594: 1e622b18     	fadd	d24, d24, d2
    2598: 1e600862     	fmul	d2, d3, d0
    259c: 1e622af7     	fadd	d23, d23, d2
    25a0: 1e600882     	fmul	d2, d4, d0
    25a4: 1e622ad6     	fadd	d22, d22, d2
    25a8: 1e600820     	fmul	d0, d1, d0
    25ac: 1e602ab5     	fadd	d21, d21, d0
    25b0: 17ffffd3     	b	0x24fc <_mech_compact_f64_products_packed_epilogue_rows+0x4fc>
    25b4: d280000f     	mov	x15, #0
    25b8: 4eb11e20     	mov.16b	v0, v17
    25bc: 4eb11e21     	mov.16b	v1, v17
    25c0: 4eb11e22     	mov.16b	v2, v17
    25c4: 4eb11e23     	mov.16b	v3, v17
    25c8: eb0901ff     	cmp	x15, x9
    25cc: 540003a3     	b.lo	0x2640 <_mech_compact_f64_products_packed_epilogue_rows+0x640>
    25d0: 9b087d40     	mul	x0, x10, x8
    25d4: 8b000caf     	add	x15, x5, x0, lsl #3
    25d8: d37df174     	lsl	x20, x11, #3
    25dc: 3cf469e4     	ldr	q4, [x15, x20]
    25e0: 6e64de44     	fmul.2d	v4, v18, v4
    25e4: 4e64d463     	fadd.2d	v3, v3, v4
    25e8: 8b000c33     	add	x19, x1, x0, lsl #3
    25ec: 3cb46a63     	str	q3, [x19, x20]
    25f0: 8b080160     	add	x0, x11, x8
    25f4: d37df014     	lsl	x20, x0, #3
    25f8: 3cf469e3     	ldr	q3, [x15, x20]
    25fc: 6e63de43     	fmul.2d	v3, v18, v3
    2600: 4e63d442     	fadd.2d	v2, v2, v3
    2604: 3cb46a62     	str	q2, [x19, x20]
    2608: 8b080000     	add	x0, x0, x8
    260c: d37df014     	lsl	x20, x0, #3
    2610: 3cf469e2     	ldr	q2, [x15, x20]
    2614: 6e62de42     	fmul.2d	v2, v18, v2
    2618: 4e62d400     	fadd.2d	v0, v0, v2
    261c: 3cb46a60     	str	q0, [x19, x20]
    2620: 8b080000     	add	x0, x0, x8
    2624: d37df000     	lsl	x0, x0, #3
    2628: 3ce069e0     	ldr	q0, [x15, x0]
    262c: 6e60de40     	fmul.2d	v0, v18, v0
    2630: 4e60d420     	fadd.2d	v0, v1, v0
    2634: 3ca06a60     	str	q0, [x19, x0]
    2638: 9100096b     	add	x11, x11, #2
    263c: 17ffffa4     	b	0x24cc <_mech_compact_f64_products_packed_epilogue_rows+0x4cc>
    2640: 8b0b0c80     	add	x0, x4, x11, lsl #3
    2644: 9b0c7df3     	mul	x19, x15, x12
    2648: 3cf36804     	ldr	q4, [x0, x19]
    264c: 8b0f0db5     	add	x21, x13, x15, lsl #3
    2650: 8b090eb4     	add	x20, x21, x9, lsl #3
    2654: 8b090e80     	add	x0, x20, x9, lsl #3
    2658: 8b090c13     	add	x19, x0, x9, lsl #3
    265c: 910005ef     	add	x15, x15, #1
    2660: 4d40cea5     	ld1r.2d	{ v5 }, [x21]
    2664: 6e64dca5     	fmul.2d	v5, v5, v4
    2668: 4e65d463     	fadd.2d	v3, v3, v5
    266c: 4d40ce85     	ld1r.2d	{ v5 }, [x20]
    2670: 6e64dca5     	fmul.2d	v5, v5, v4
    2674: 4e65d442     	fadd.2d	v2, v2, v5
    2678: 4d40cc05     	ld1r.2d	{ v5 }, [x0]
    267c: 6e64dca5     	fmul.2d	v5, v5, v4
    2680: 4e65d400     	fadd.2d	v0, v0, v5
    2684: 4d40ce65     	ld1r.2d	{ v5 }, [x19]
    2688: 6e64dca4     	fmul.2d	v4, v5, v4
    268c: 4e64d421     	fadd.2d	v1, v1, v4
    2690: 17ffffce     	b	0x25c8 <_mech_compact_f64_products_packed_epilogue_rows+0x5c8>
    2694: cb0b00c0     	sub	x0, x6, x11
    2698: f100081f     	cmp	x0, #2
    269c: 54000562     	b.hs	0x2748 <_mech_compact_f64_products_packed_epilogue_rows+0x748>
    26a0: d280000f     	mov	x15, #0
    26a4: 0f000403     	movi.2s	v3, #0
    26a8: 4ea31c60     	mov.16b	v0, v3
    26ac: 4ea31c61     	mov.16b	v1, v3
    26b0: 4ea31c62     	mov.16b	v2, v3
    26b4: eb0701ff     	cmp	x15, x7
    26b8: 540001c3     	b.lo	0x26f0 <_mech_compact_f64_products_packed_epilogue_rows+0x6f0>
    26bc: 1e630a63     	fmul	d3, d19, d3
    26c0: fc2b79a3     	str	d3, [x13, x11, lsl #3]
    26c4: 1e620a62     	fmul	d2, d19, d2
    26c8: 8b06016f     	add	x15, x11, x6
    26cc: fc2f79a2     	str	d2, [x13, x15, lsl #3]
    26d0: 1e610a62     	fmul	d2, d19, d1
    26d4: 8b0601ef     	add	x15, x15, x6
    26d8: fc2f79a2     	str	d2, [x13, x15, lsl #3]
    26dc: 1e600a63     	fmul	d3, d19, d0
    26e0: 8b0601ef     	add	x15, x15, x6
    26e4: fc2f79a3     	str	d3, [x13, x15, lsl #3]
    26e8: 9100056b     	add	x11, x11, #1
    26ec: 17ffff75     	b	0x24c0 <_mech_compact_f64_products_packed_epilogue_rows+0x4c0>
    26f0: 8b0b0c60     	add	x0, x3, x11, lsl #3
    26f4: 9b0e7df3     	mul	x19, x15, x14
    26f8: fc736805     	ldr	d5, [x0, x19]
    26fc: 9b077d40     	mul	x0, x10, x7
    2700: 8b000f73     	add	x19, x27, x0, lsl #3
    2704: 8b0f0e60     	add	x0, x19, x15, lsl #3
    2708: fc6f7a67     	ldr	d7, [x19, x15, lsl #3]
    270c: 8b070c13     	add	x19, x0, x7, lsl #3
    2710: fc677815     	ldr	d21, [x0, x7, lsl #3]
    2714: 8b070e60     	add	x0, x19, x7, lsl #3
    2718: fc677a76     	ldr	d22, [x19, x7, lsl #3]
    271c: fc677806     	ldr	d6, [x0, x7, lsl #3]
    2720: 910005ef     	add	x15, x15, #1
    2724: 1e6508e7     	fmul	d7, d7, d5
    2728: 1e672863     	fadd	d3, d3, d7
    272c: 1e650aa7     	fmul	d7, d21, d5
    2730: 1e672842     	fadd	d2, d2, d7
    2734: 1e650ac7     	fmul	d7, d22, d5
    2738: 1e672821     	fadd	d1, d1, d7
    273c: 1e6508c5     	fmul	d5, d6, d5
    2740: 1e652800     	fadd	d0, d0, d5
    2744: 17ffffdc     	b	0x26b4 <_mech_compact_f64_products_packed_epilogue_rows+0x6b4>
    2748: d280000f     	mov	x15, #0
    274c: 4eb11e35     	mov.16b	v21, v17
    2750: 4eb11e36     	mov.16b	v22, v17
    2754: 4eb11e37     	mov.16b	v23, v17
    2758: 4eb11e38     	mov.16b	v24, v17
    275c: eb0701ff     	cmp	x15, x7
    2760: 54000243     	b.lo	0x27a8 <_mech_compact_f64_products_packed_epilogue_rows+0x7a8>
    2764: 6e78de98     	fmul.2d	v24, v20, v24
    2768: d37df16f     	lsl	x15, x11, #3
    276c: 3caf69b8     	str	q24, [x13, x15]
    2770: 6e75de95     	fmul.2d	v21, v20, v21
    2774: 8b06016f     	add	x15, x11, x6
    2778: d37df1e0     	lsl	x0, x15, #3
    277c: 3ca069b5     	str	q21, [x13, x0]
    2780: 6e76de95     	fmul.2d	v21, v20, v22
    2784: 8b0601ef     	add	x15, x15, x6
    2788: d37df1e0     	lsl	x0, x15, #3
    278c: 3ca069b5     	str	q21, [x13, x0]
    2790: 6e77de95     	fmul.2d	v21, v20, v23
    2794: 8b0601ef     	add	x15, x15, x6
    2798: d37df1ef     	lsl	x15, x15, #3
    279c: 3caf69b5     	str	q21, [x13, x15]
    27a0: 9100096b     	add	x11, x11, #2
    27a4: 17ffff47     	b	0x24c0 <_mech_compact_f64_products_packed_epilogue_rows+0x4c0>
    27a8: 8b0b0c60     	add	x0, x3, x11, lsl #3
    27ac: 9b0e7df3     	mul	x19, x15, x14
    27b0: 3cf36819     	ldr	q25, [x0, x19]
    27b4: 9b077d40     	mul	x0, x10, x7
    27b8: 8b000f60     	add	x0, x27, x0, lsl #3
    27bc: 8b0f0c15     	add	x21, x0, x15, lsl #3
    27c0: 8b070eb4     	add	x20, x21, x7, lsl #3
    27c4: 8b070e80     	add	x0, x20, x7, lsl #3
    27c8: 8b070c13     	add	x19, x0, x7, lsl #3
    27cc: 910005ef     	add	x15, x15, #1
    27d0: 4d40ceba     	ld1r.2d	{ v26 }, [x21]
    27d4: 6e79df5a     	fmul.2d	v26, v26, v25
    27d8: 4e7ad718     	fadd.2d	v24, v24, v26
    27dc: 4d40ce9a     	ld1r.2d	{ v26 }, [x20]
    27e0: 6e79df5a     	fmul.2d	v26, v26, v25
    27e4: 4e7ad6b5     	fadd.2d	v21, v21, v26
    27e8: 4d40cc1a     	ld1r.2d	{ v26 }, [x0]
    27ec: 6e79df5a     	fmul.2d	v26, v26, v25
    27f0: 4e7ad6d6     	fadd.2d	v22, v22, v26
    27f4: 4d40ce7a     	ld1r.2d	{ v26 }, [x19]
    27f8: 6e79df59     	fmul.2d	v25, v26, v25
    27fc: 4e79d6f7     	fadd.2d	v23, v23, v25
    2800: 17ffffd7     	b	0x275c <_mech_compact_f64_products_packed_epilogue_rows+0x75c>
    2804: d280000a     	mov	x10, #0
    2808: 927ff8ef     	and	x15, x7, #0xfffffffffffffffe
    280c: d280006b     	mov	x11, #3
    2810: 9e6701d0     	fmov	d16, x14
    2814: 4e080610     	dup.2d	v16, v16[0]
    2818: d37df10c     	lsl	x12, x8, #3
    281c: 9e6701b1     	fmov	d17, x13
    2820: 4e080631     	dup.2d	v17, v17[0]
    2824: 8b08010d     	add	x13, x8, x8
    2828: 927ff8e0     	and	x0, x7, #0xfffffffffffffffe
    282c: d2800017     	mov	x23, #0
    2830: 9b077d4e     	mul	x14, x10, x7
    2834: 8b0e0f6e     	add	x14, x27, x14, lsl #3
    2838: 8b070dd4     	add	x20, x14, x7, lsl #3
    283c: 8b070e95     	add	x21, x20, x7, lsl #3
    2840: 8b070eb6     	add	x22, x21, x7, lsl #3
    2844: 910003f3     	mov	x19, sp
    2848: b40002c0     	cbz	x0, 0x28a0 <_mech_compact_f64_products_packed_epilogue_rows+0x8a0>
    284c: d37df2e0     	lsl	x0, x23, #3
    2850: 3ce069d5     	ldr	q21, [x14, x0]
    2854: 3ce06a96     	ldr	q22, [x20, x0]
    2858: 3ce06ab3     	ldr	q19, [x21, x0]
    285c: 3ce06ad4     	ldr	q20, [x22, x0]
    2860: 4ed61ab7     	uzp1.2d	v23, v21, v22
    2864: d37beaf8     	lsl	x24, x23, #5
    2868: 3cb86a77     	str	q23, [x19, x24]
    286c: 4ed65ab5     	uzp2.2d	v21, v21, v22
    2870: 91008260     	add	x0, x19, #32
    2874: 3cb86815     	str	q21, [x0, x24]
    2878: 4ed41a75     	uzp1.2d	v21, v19, v20
    287c: 91004260     	add	x0, x19, #16
    2880: 3cb86815     	str	q21, [x0, x24]
    2884: 4ed45a76     	uzp2.2d	v22, v19, v20
    2888: 9100c260     	add	x0, x19, #48
    288c: 3cb86816     	str	q22, [x0, x24]
    2890: 91000af7     	add	x23, x23, #2
    2894: 927ff8e0     	and	x0, x7, #0xfffffffffffffffe
    2898: eb0002ff     	cmp	x23, x0
    289c: 54fffd83     	b.lo	0x284c <_mech_compact_f64_products_packed_epilogue_rows+0x84c>
    28a0: 360001c7     	tbz	w7, #0, 0x28d8 <_mech_compact_f64_products_packed_epilogue_rows+0x8d8>
    28a4: fc6f79c0     	ldr	d0, [x14, x15, lsl #3]
    28a8: fc6f7a9f     	ldr	d31, [x20, x15, lsl #3]
    28ac: fc6f7abe     	ldr	d30, [x21, x15, lsl #3]
    28b0: fc6f7add     	ldr	d29, [x22, x15, lsl #3]
    28b4: 4e08041c     	dup.2d	v28, v0[0]
    28b8: 6e1807fc     	mov.d	v28[1], v31[0]
    28bc: 927ff8e0     	and	x0, x7, #0xfffffffffffffffe
    28c0: d37be800     	lsl	x0, x0, #5
    28c4: 3ca06a7c     	str	q28, [x19, x0]
    28c8: 4e0807de     	dup.2d	v30, v30[0]
    28cc: 6e1807be     	mov.d	v30[1], v29[0]
    28d0: 9100426e     	add	x14, x19, #16
    28d4: 3ca069de     	str	q30, [x14, x0]
    28d8: d2800015     	mov	x21, #0
    28dc: 4f00e400     	movi.16b	v0, #0
    28e0: 8b07166e     	add	x14, x19, x7, lsl #5
    28e4: 927ef4c0     	and	x0, x6, #0xfffffffffffffffc
    28e8: 927f00d4     	and	x20, x6, #0x2
    28ec: cb140414     	sub	x20, x0, x20, lsl #1
    28f0: 8b150c76     	add	x22, x3, x21, lsl #3
    28f4: aa0703f7     	mov	x23, x7
    28f8: aa1303f8     	mov	x24, x19
    28fc: 4ea01c12     	mov.16b	v18, v0
    2900: 4ea01c13     	mov.16b	v19, v0
    2904: 4ea01c14     	mov.16b	v20, v0
    2908: 4ea01c15     	mov.16b	v21, v0
    290c: 4ea01c16     	mov.16b	v22, v0
    2910: 4ea01c17     	mov.16b	v23, v0
    2914: 4ea01c18     	mov.16b	v24, v0
    2918: 4ea01c19     	mov.16b	v25, v0
    291c: 3dc00302     	ldr	q2, [x24]
    2920: 3dc00701     	ldr	q1, [x24, #16]
    2924: 3dc002c4     	ldr	q4, [x22]
    2928: 3dc006c3     	ldr	q3, [x22, #16]
    292c: d10006f7     	sub	x23, x23, #1
    2930: 91008318     	add	x24, x24, #32
    2934: 8b060ed6     	add	x22, x22, x6, lsl #3
    2938: 4fc49045     	fmul.2d	v5, v2, v4[0]
    293c: 4e65d739     	fadd.2d	v25, v25, v5
    2940: 4fc49025     	fmul.2d	v5, v1, v4[0]
    2944: 4e65d673     	fadd.2d	v19, v19, v5
    2948: 4fc49845     	fmul.2d	v5, v2, v4[1]
    294c: 4e65d718     	fadd.2d	v24, v24, v5
    2950: 4fc49824     	fmul.2d	v4, v1, v4[1]
    2954: 4e64d652     	fadd.2d	v18, v18, v4
    2958: 4fc39044     	fmul.2d	v4, v2, v3[0]
    295c: 4e64d6f7     	fadd.2d	v23, v23, v4
    2960: 4fc39024     	fmul.2d	v4, v1, v3[0]
    2964: 4e64d694     	fadd.2d	v20, v20, v4
    2968: 4fc39842     	fmul.2d	v2, v2, v3[1]
    296c: 4e62d6b5     	fadd.2d	v21, v21, v2
    2970: 4fc39821     	fmul.2d	v1, v1, v3[1]
    2974: 4e61d6d6     	fadd.2d	v22, v22, v1
    2978: b5fffd37     	cbnz	x23, 0x291c <_mech_compact_f64_products_packed_epilogue_rows+0x91c>
    297c: 6e79de01     	fmul.2d	v1, v16, v25
    2980: d37beab6     	lsl	x22, x21, #5
    2984: 3cb669c1     	str	q1, [x14, x22]
    2988: 6e78de01     	fmul.2d	v1, v16, v24
    298c: 910081c0     	add	x0, x14, #32
    2990: 3cb66801     	str	q1, [x0, x22]
    2994: 6e77de01     	fmul.2d	v1, v16, v23
    2998: 910101c0     	add	x0, x14, #64
    299c: 3cb66801     	str	q1, [x0, x22]
    29a0: 6e75de01     	fmul.2d	v1, v16, v21
    29a4: 910181c0     	add	x0, x14, #96
    29a8: 3cb66801     	str	q1, [x0, x22]
    29ac: 6e73de01     	fmul.2d	v1, v16, v19
    29b0: 910041c0     	add	x0, x14, #16
    29b4: 3cb66801     	str	q1, [x0, x22]
    29b8: 6e72de01     	fmul.2d	v1, v16, v18
    29bc: 9100c1c0     	add	x0, x14, #48
    29c0: 3cb66801     	str	q1, [x0, x22]
    29c4: 6e74de01     	fmul.2d	v1, v16, v20
    29c8: 910141c0     	add	x0, x14, #80
    29cc: 3cb66801     	str	q1, [x0, x22]
    29d0: 6e76de01     	fmul.2d	v1, v16, v22
    29d4: 9101c1c0     	add	x0, x14, #112
    29d8: 3cb66801     	str	q1, [x0, x22]
    29dc: 910012b5     	add	x21, x21, #4
    29e0: eb1402bf     	cmp	x21, x20
    29e4: 54fff863     	b.lo	0x28f0 <_mech_compact_f64_products_packed_epilogue_rows+0x8f0>
    29e8: 36080a86     	tbz	w6, #1, 0x2b38 <_mech_compact_f64_products_packed_epilogue_rows+0xb38>
    29ec: 8b140c75     	add	x21, x3, x20, lsl #3
    29f0: aa0703f6     	mov	x22, x7
    29f4: 4ea01c14     	mov.16b	v20, v0
    29f8: 4ea01c15     	mov.16b	v21, v0
    29fc: 4ea01c16     	mov.16b	v22, v0
    2a00: 4ea01c17     	mov.16b	v23, v0
    2a04: 4ea01c18     	mov.16b	v24, v0
    2a08: 4ea01c19     	mov.16b	v25, v0
    2a0c: 4ea01c1a     	mov.16b	v26, v0
    2a10: 4ea01c1b     	mov.16b	v27, v0
    2a14: 4ea01c1c     	mov.16b	v28, v0
    2a18: 4ea01c1d     	mov.16b	v29, v0
    2a1c: 4ea01c1e     	mov.16b	v30, v0
    2a20: 4ea01c1f     	mov.16b	v31, v0
    2a24: 3dc00262     	ldr	q2, [x19]
    2a28: 3dc00661     	ldr	q1, [x19, #16]
    2a2c: 3dc002a5     	ldr	q5, [x21]
    2a30: 3dc006a4     	ldr	q4, [x21, #16]
    2a34: 3dc00aa3     	ldr	q3, [x21, #32]
    2a38: d10006d6     	sub	x22, x22, #1
    2a3c: 91008273     	add	x19, x19, #32
    2a40: 8b060eb5     	add	x21, x21, x6, lsl #3
    2a44: 4fc59046     	fmul.2d	v6, v2, v5[0]
    2a48: 4e66d694     	fadd.2d	v20, v20, v6
    2a4c: 4fc59026     	fmul.2d	v6, v1, v5[0]
    2a50: 4e66d6b5     	fadd.2d	v21, v21, v6
    2a54: 4fc59846     	fmul.2d	v6, v2, v5[1]
    2a58: 4e66d6d6     	fadd.2d	v22, v22, v6
    2a5c: 4fc59825     	fmul.2d	v5, v1, v5[1]
    2a60: 4e65d6f7     	fadd.2d	v23, v23, v5
    2a64: 4fc49045     	fmul.2d	v5, v2, v4[0]
    2a68: 4e65d718     	fadd.2d	v24, v24, v5
    2a6c: 4fc49025     	fmul.2d	v5, v1, v4[0]
    2a70: 4e65d739     	fadd.2d	v25, v25, v5
    2a74: 4fc49845     	fmul.2d	v5, v2, v4[1]
    2a78: 4e65d75a     	fadd.2d	v26, v26, v5
    2a7c: 4fc49824     	fmul.2d	v4, v1, v4[1]
    2a80: 4e64d77b     	fadd.2d	v27, v27, v4
    2a84: 4fc39044     	fmul.2d	v4, v2, v3[0]
    2a88: 4e64d79c     	fadd.2d	v28, v28, v4
    2a8c: 4fc39024     	fmul.2d	v4, v1, v3[0]
    2a90: 4e64d7bd     	fadd.2d	v29, v29, v4
    2a94: 4fc39842     	fmul.2d	v2, v2, v3[1]
    2a98: 4e62d7de     	fadd.2d	v30, v30, v2
    2a9c: 4fc39821     	fmul.2d	v1, v1, v3[1]
    2aa0: 4e61d7ff     	fadd.2d	v31, v31, v1
    2aa4: b5fffc16     	cbnz	x22, 0x2a24 <_mech_compact_f64_products_packed_epilogue_rows+0xa24>
    2aa8: 6e74de01     	fmul.2d	v1, v16, v20
    2aac: d37bea93     	lsl	x19, x20, #5
    2ab0: 3cb369c1     	str	q1, [x14, x19]
    2ab4: 6e76de01     	fmul.2d	v1, v16, v22
    2ab8: 910081c0     	add	x0, x14, #32
    2abc: 3cb36801     	str	q1, [x0, x19]
    2ac0: 6e78de01     	fmul.2d	v1, v16, v24
    2ac4: 910101c0     	add	x0, x14, #64
    2ac8: 3cb36801     	str	q1, [x0, x19]
    2acc: 6e7ade01     	fmul.2d	v1, v16, v26
    2ad0: 910181c0     	add	x0, x14, #96
    2ad4: 3cb36801     	str	q1, [x0, x19]
    2ad8: 6e7cde01     	fmul.2d	v1, v16, v28
    2adc: 910201c0     	add	x0, x14, #128
    2ae0: 3cb36801     	str	q1, [x0, x19]
    2ae4: 6e7ede01     	fmul.2d	v1, v16, v30
    2ae8: 910281c0     	add	x0, x14, #160
    2aec: 3cb36801     	str	q1, [x0, x19]
    2af0: 6e75de01     	fmul.2d	v1, v16, v21
    2af4: 910041c0     	add	x0, x14, #16
    2af8: 3cb36801     	str	q1, [x0, x19]
    2afc: 6e77de01     	fmul.2d	v1, v16, v23
    2b00: 9100c1c0     	add	x0, x14, #48
    2b04: 3cb36801     	str	q1, [x0, x19]
    2b08: 6e79de01     	fmul.2d	v1, v16, v25
    2b0c: 910141c0     	add	x0, x14, #80
    2b10: 3cb36801     	str	q1, [x0, x19]
    2b14: 6e7bde01     	fmul.2d	v1, v16, v27
    2b18: 9101c1c0     	add	x0, x14, #112
    2b1c: 3cb36801     	str	q1, [x0, x19]
    2b20: 6e7dde01     	fmul.2d	v1, v16, v29
    2b24: 910241c0     	add	x0, x14, #144
    2b28: 3cb36801     	str	q1, [x0, x19]
    2b2c: 6e7fde01     	fmul.2d	v1, v16, v31
    2b30: 9102c1c0     	add	x0, x14, #176
    2b34: 3cb36801     	str	q1, [x0, x19]
    2b38: d2800016     	mov	x22, #0
    2b3c: 9b087d40     	mul	x0, x10, x8
    2b40: 8b000cb3     	add	x19, x5, x0, lsl #3
    2b44: 8b000c35     	add	x21, x1, x0, lsl #3
    2b48: 927ef500     	and	x0, x8, #0xfffffffffffffffc
    2b4c: 927f0114     	and	x20, x8, #0x2
    2b50: cb140414     	sub	x20, x0, x20, lsl #1
    2b54: d37df2d7     	lsl	x23, x22, #3
    2b58: 8b160c98     	add	x24, x4, x22, lsl #3
    2b5c: aa0903f9     	mov	x25, x9
    2b60: aa0e03fa     	mov	x26, x14
    2b64: 4ea01c01     	mov.16b	v1, v0
    2b68: 4ea01c02     	mov.16b	v2, v0
    2b6c: 4ea01c03     	mov.16b	v3, v0
    2b70: 4ea01c04     	mov.16b	v4, v0
    2b74: 4ea01c05     	mov.16b	v5, v0
    2b78: 4ea01c06     	mov.16b	v6, v0
    2b7c: 4ea01c07     	mov.16b	v7, v0
    2b80: 4ea01c12     	mov.16b	v18, v0
    2b84: 3dc00354     	ldr	q20, [x26]
    2b88: 3dc00753     	ldr	q19, [x26, #16]
    2b8c: 3dc00316     	ldr	q22, [x24]
    2b90: 3dc00715     	ldr	q21, [x24, #16]
    2b94: d1000739     	sub	x25, x25, #1
    2b98: 9100835a     	add	x26, x26, #32
    2b9c: 8b080f18     	add	x24, x24, x8, lsl #3
    2ba0: 4fd69297     	fmul.2d	v23, v20, v22[0]
    2ba4: 4e77d652     	fadd.2d	v18, v18, v23
    2ba8: 4fd69277     	fmul.2d	v23, v19, v22[0]
    2bac: 4e77d484     	fadd.2d	v4, v4, v23
    2bb0: 4fd69a97     	fmul.2d	v23, v20, v22[1]
    2bb4: 4e77d4e7     	fadd.2d	v7, v7, v23
    2bb8: 4fd69a76     	fmul.2d	v22, v19, v22[1]
    2bbc: 4e76d463     	fadd.2d	v3, v3, v22
    2bc0: 4fd59296     	fmul.2d	v22, v20, v21[0]
    2bc4: 4e76d4c6     	fadd.2d	v6, v6, v22
    2bc8: 4fd59276     	fmul.2d	v22, v19, v21[0]
    2bcc: 4e76d442     	fadd.2d	v2, v2, v22
    2bd0: 4fd59a94     	fmul.2d	v20, v20, v21[1]
    2bd4: 4e74d4a5     	fadd.2d	v5, v5, v20
    2bd8: 4fd59a73     	fmul.2d	v19, v19, v21[1]
    2bdc: 4e73d421     	fadd.2d	v1, v1, v19
    2be0: b5fffd39     	cbnz	x25, 0x2b84 <_mech_compact_f64_products_packed_epilogue_rows+0xb84>
    2be4: d37df2c0     	lsl	x0, x22, #3
    2be8: 3ce06a74     	ldr	q20, [x19, x0]
    2bec: 8b160100     	add	x0, x8, x22
    2bf0: d37df000     	lsl	x0, x0, #3
    2bf4: 3ce06a73     	ldr	q19, [x19, x0]
    2bf8: 4ec71a55     	uzp1.2d	v21, v18, v7
    2bfc: 6e74de34     	fmul.2d	v20, v17, v20
    2c00: 4e74d6b4     	fadd.2d	v20, v21, v20
    2c04: 8b160eba     	add	x26, x21, x22, lsl #3
    2c08: 3cb76ab4     	str	q20, [x21, x23]
    2c0c: 4ec75a47     	uzp2.2d	v7, v18, v7
    2c10: 6e73de32     	fmul.2d	v18, v17, v19
    2c14: 4e72d4e7     	fadd.2d	v7, v7, v18
    2c18: 8b080f58     	add	x24, x26, x8, lsl #3
    2c1c: 3cac6b47     	str	q7, [x26, x12]
    2c20: 91000ad9     	add	x25, x22, #2
    2c24: d37df320     	lsl	x0, x25, #3
    2c28: 3ce06a73     	ldr	q19, [x19, x0]
    2c2c: 8b190100     	add	x0, x8, x25
    2c30: d37df000     	lsl	x0, x0, #3
    2c34: 3ce06a72     	ldr	q18, [x19, x0]
    2c38: 4ec518d4     	uzp1.2d	v20, v6, v5
    2c3c: 6e73de33     	fmul.2d	v19, v17, v19
    2c40: 4e73d693     	fadd.2d	v19, v20, v19
    2c44: 910042a0     	add	x0, x21, #16
    2c48: 3cb76813     	str	q19, [x0, x23]
    2c4c: 4ec558d3     	uzp2.2d	v19, v6, v5
    2c50: 6e72de32     	fmul.2d	v18, v17, v18
    2c54: 4e72d672     	fadd.2d	v18, v19, v18
    2c58: 91004340     	add	x0, x26, #16
    2c5c: 3cac6812     	str	q18, [x0, x12]
    2c60: 8b1601a0     	add	x0, x13, x22
    2c64: d37df000     	lsl	x0, x0, #3
    2c68: 3ce06a73     	ldr	q19, [x19, x0]
    2c6c: 9b0b5900     	madd	x0, x8, x11, x22
    2c70: d37df000     	lsl	x0, x0, #3
    2c74: 3ce06a72     	ldr	q18, [x19, x0]
    2c78: 4ec31894     	uzp1.2d	v20, v4, v3
    2c7c: 6e73de33     	fmul.2d	v19, v17, v19
    2c80: 4e73d693     	fadd.2d	v19, v20, v19
    2c84: 8b080f17     	add	x23, x24, x8, lsl #3
    2c88: 3cac6b13     	str	q19, [x24, x12]
    2c8c: 4ec35893     	uzp2.2d	v19, v4, v3
    2c90: 6e72de32     	fmul.2d	v18, v17, v18
    2c94: 4e72d672     	fadd.2d	v18, v19, v18
    2c98: 3cac6af2     	str	q18, [x23, x12]
    2c9c: 8b1901a0     	add	x0, x13, x25
    2ca0: d37df000     	lsl	x0, x0, #3
    2ca4: 3ce06a73     	ldr	q19, [x19, x0]
    2ca8: 9b0b6500     	madd	x0, x8, x11, x25
    2cac: d37df000     	lsl	x0, x0, #3
    2cb0: 3ce06a72     	ldr	q18, [x19, x0]
    2cb4: 4ec11854     	uzp1.2d	v20, v2, v1
    2cb8: 6e73de33     	fmul.2d	v19, v17, v19
    2cbc: 4e73d693     	fadd.2d	v19, v20, v19
    2cc0: 91004300     	add	x0, x24, #16
    2cc4: 3cac6813     	str	q19, [x0, x12]
    2cc8: 4ec15853     	uzp2.2d	v19, v2, v1
    2ccc: 6e72de32     	fmul.2d	v18, v17, v18
    2cd0: 4e72d672     	fadd.2d	v18, v19, v18
    2cd4: 910042e0     	add	x0, x23, #16
    2cd8: 3cac6812     	str	q18, [x0, x12]
    2cdc: 910012d6     	add	x22, x22, #4
    2ce0: eb1402df     	cmp	x22, x20
    2ce4: 54fff383     	b.lo	0x2b54 <_mech_compact_f64_products_packed_epilogue_rows+0xb54>
    2ce8: 360811c8     	tbz	w8, #1, 0x2f20 <_mech_compact_f64_products_packed_epilogue_rows+0xf20>
    2cec: d37df296     	lsl	x22, x20, #3
    2cf0: 8b140c97     	add	x23, x4, x20, lsl #3
    2cf4: aa0903f8     	mov	x24, x9
    2cf8: 4ea01c01     	mov.16b	v1, v0
    2cfc: 4ea01c02     	mov.16b	v2, v0
    2d00: 4ea01c03     	mov.16b	v3, v0
    2d04: 4ea01c04     	mov.16b	v4, v0
    2d08: 4ea01c05     	mov.16b	v5, v0
    2d0c: 4ea01c06     	mov.16b	v6, v0
    2d10: 4ea01c07     	mov.16b	v7, v0
    2d14: 4ea01c12     	mov.16b	v18, v0
    2d18: 4ea01c13     	mov.16b	v19, v0
    2d1c: 4ea01c14     	mov.16b	v20, v0
    2d20: 4ea01c15     	mov.16b	v21, v0
    2d24: 3dc001d7     	ldr	q23, [x14]
    2d28: 3dc005d6     	ldr	q22, [x14, #16]
    2d2c: 3dc002fa     	ldr	q26, [x23]
    2d30: 3dc006f9     	ldr	q25, [x23, #16]
    2d34: 3dc00af8     	ldr	q24, [x23, #32]
    2d38: d1000718     	sub	x24, x24, #1
    2d3c: 910081ce     	add	x14, x14, #32
    2d40: 8b080ef7     	add	x23, x23, x8, lsl #3
    2d44: 4fda92fb     	fmul.2d	v27, v23, v26[0]
    2d48: 4e7bd400     	fadd.2d	v0, v0, v27
    2d4c: 4fda92db     	fmul.2d	v27, v22, v26[0]
    2d50: 4e7bd4c6     	fadd.2d	v6, v6, v27
    2d54: 4fda9afb     	fmul.2d	v27, v23, v26[1]
    2d58: 4e7bd6b5     	fadd.2d	v21, v21, v27
    2d5c: 4fda9ada     	fmul.2d	v26, v22, v26[1]
    2d60: 4e7ad4a5     	fadd.2d	v5, v5, v26
    2d64: 4fd992fa     	fmul.2d	v26, v23, v25[0]
    2d68: 4e7ad694     	fadd.2d	v20, v20, v26
    2d6c: 4fd992da     	fmul.2d	v26, v22, v25[0]
    2d70: 4e7ad484     	fadd.2d	v4, v4, v26
    2d74: 4fd99afa     	fmul.2d	v26, v23, v25[1]
    2d78: 4e7ad673     	fadd.2d	v19, v19, v26
    2d7c: 4fd99ad9     	fmul.2d	v25, v22, v25[1]
    2d80: 4e79d463     	fadd.2d	v3, v3, v25
    2d84: 4fd892f9     	fmul.2d	v25, v23, v24[0]
    2d88: 4e79d652     	fadd.2d	v18, v18, v25
    2d8c: 4fd892d9     	fmul.2d	v25, v22, v24[0]
    2d90: 4e79d442     	fadd.2d	v2, v2, v25
    2d94: 4fd89af7     	fmul.2d	v23, v23, v24[1]
    2d98: 4e77d4e7     	fadd.2d	v7, v7, v23
    2d9c: 4fd89ad6     	fmul.2d	v22, v22, v24[1]
    2da0: 4e76d421     	fadd.2d	v1, v1, v22
    2da4: b5fffc18     	cbnz	x24, 0x2d24 <_mech_compact_f64_products_packed_epilogue_rows+0xd24>
    2da8: d37df280     	lsl	x0, x20, #3
    2dac: 3ce06a77     	ldr	q23, [x19, x0]
    2db0: 8b140100     	add	x0, x8, x20
    2db4: d37df000     	lsl	x0, x0, #3
    2db8: 3ce06a76     	ldr	q22, [x19, x0]
    2dbc: 4ed51818     	uzp1.2d	v24, v0, v21
    2dc0: 6e77de37     	fmul.2d	v23, v17, v23
    2dc4: 4e77d717     	fadd.2d	v23, v24, v23
    2dc8: 8b140eb7     	add	x23, x21, x20, lsl #3
    2dcc: 3cb66ab7     	str	q23, [x21, x22]
    2dd0: 4ed55817     	uzp2.2d	v23, v0, v21
    2dd4: 6e76de38     	fmul.2d	v24, v17, v22
    2dd8: 4e78d6f7     	fadd.2d	v23, v23, v24
    2ddc: 8b080eee     	add	x14, x23, x8, lsl #3
    2de0: 3cac6af7     	str	q23, [x23, x12]
    2de4: 91000a98     	add	x24, x20, #2
    2de8: d37df300     	lsl	x0, x24, #3
    2dec: 3ce06a79     	ldr	q25, [x19, x0]
    2df0: 8b180100     	add	x0, x8, x24
    2df4: d37df000     	lsl	x0, x0, #3
    2df8: 3ce06a78     	ldr	q24, [x19, x0]
    2dfc: 4ed31a9a     	uzp1.2d	v26, v20, v19
    2e00: 6e79de39     	fmul.2d	v25, v17, v25
    2e04: 4e79d759     	fadd.2d	v25, v26, v25
    2e08: 910042a0     	add	x0, x21, #16
    2e0c: 3cb66819     	str	q25, [x0, x22]
    2e10: 4ed35a99     	uzp2.2d	v25, v20, v19
    2e14: 6e78de3a     	fmul.2d	v26, v17, v24
    2e18: 4e7ad739     	fadd.2d	v25, v25, v26
    2e1c: 910042e0     	add	x0, x23, #16
    2e20: 3cac6819     	str	q25, [x0, x12]
    2e24: 9100129a     	add	x26, x20, #4
    2e28: d37df340     	lsl	x0, x26, #3
    2e2c: 3ce06a7b     	ldr	q27, [x19, x0]
    2e30: 8b1a0100     	add	x0, x8, x26
    2e34: d37df000     	lsl	x0, x0, #3
    2e38: 3ce06a7a     	ldr	q26, [x19, x0]
    2e3c: 4ec71a5c     	uzp1.2d	v28, v18, v7
    2e40: 6e7bde3b     	fmul.2d	v27, v17, v27
    2e44: 4e7bd79b     	fadd.2d	v27, v28, v27
    2e48: 910082a0     	add	x0, x21, #32
    2e4c: 3cb6681b     	str	q27, [x0, x22]
    2e50: 4ec75a5b     	uzp2.2d	v27, v18, v7
    2e54: 6e7ade3c     	fmul.2d	v28, v17, v26
    2e58: 4e7cd77b     	fadd.2d	v27, v27, v28
    2e5c: 910082e0     	add	x0, x23, #32
    2e60: 3cac681b     	str	q27, [x0, x12]
    2e64: 8b1401a0     	add	x0, x13, x20
    2e68: d37df000     	lsl	x0, x0, #3
    2e6c: 3ce06a7d     	ldr	q29, [x19, x0]
    2e70: 9b0b5100     	madd	x0, x8, x11, x20
    2e74: d37df000     	lsl	x0, x0, #3
    2e78: 3ce06a7c     	ldr	q28, [x19, x0]
    2e7c: 4ec518de     	uzp1.2d	v30, v6, v5
    2e80: 6e7dde3d     	fmul.2d	v29, v17, v29
    2e84: 4e7dd7dd     	fadd.2d	v29, v30, v29
    2e88: 8b080ddc     	add	x28, x14, x8, lsl #3
    2e8c: 3cac69dd     	str	q29, [x14, x12]
    2e90: 4ec558dd     	uzp2.2d	v29, v6, v5
    2e94: 6e7cde3e     	fmul.2d	v30, v17, v28
    2e98: 4e7ed7bd     	fadd.2d	v29, v29, v30
    2e9c: 3cac6b9d     	str	q29, [x28, x12]
    2ea0: 8b1801a0     	add	x0, x13, x24
    2ea4: d37df000     	lsl	x0, x0, #3
    2ea8: 3ce06a7f     	ldr	q31, [x19, x0]
    2eac: 9b0b6100     	madd	x0, x8, x11, x24
    2eb0: d37df000     	lsl	x0, x0, #3
    2eb4: 3ce06a7e     	ldr	q30, [x19, x0]
    2eb8: 4ec31880     	uzp1.2d	v0, v4, v3
    2ebc: 6e7fde3f     	fmul.2d	v31, v17, v31
    2ec0: 4e7fd41f     	fadd.2d	v31, v0, v31
    2ec4: 910041c0     	add	x0, x14, #16
    2ec8: 3cac681f     	str	q31, [x0, x12]
    2ecc: 4ec3589f     	uzp2.2d	v31, v4, v3
    2ed0: 6e7ede20     	fmul.2d	v0, v17, v30
    2ed4: 4e60d7ff     	fadd.2d	v31, v31, v0
    2ed8: 91004380     	add	x0, x28, #16
    2edc: 3cac681f     	str	q31, [x0, x12]
    2ee0: 8b1a01a0     	add	x0, x13, x26
    2ee4: d37df000     	lsl	x0, x0, #3
    2ee8: 3ce06a63     	ldr	q3, [x19, x0]
    2eec: 9b0b6900     	madd	x0, x8, x11, x26
    2ef0: d37df000     	lsl	x0, x0, #3
    2ef4: 3ce06a60     	ldr	q0, [x19, x0]
    2ef8: 4ec11844     	uzp1.2d	v4, v2, v1
    2efc: 6e63de23     	fmul.2d	v3, v17, v3
    2f00: 4e63d483     	fadd.2d	v3, v4, v3
    2f04: 910081c0     	add	x0, x14, #32
    2f08: 3cac6803     	str	q3, [x0, x12]
    2f0c: 4ec15841     	uzp2.2d	v1, v2, v1
    2f10: 6e60de20     	fmul.2d	v0, v17, v0
    2f14: 4e60d420     	fadd.2d	v0, v1, v0
    2f18: 91008380     	add	x0, x28, #32
    2f1c: 3cac6800     	str	q0, [x0, x12]
    2f20: 9100114a     	add	x10, x10, #4
    2f24: eb02015f     	cmp	x10, x2
    2f28: 54ffc803     	b.lo	0x2828 <_mech_compact_f64_products_packed_epilogue_rows+0x828>
    2f2c: 91400bff     	add	sp, sp, #2, lsl #12     ; =8192
    2f30: a8c153f3     	ldp	x19, x20, [sp], #16
    2f34: a8c15bf5     	ldp	x21, x22, [sp], #16
    2f38: a8c163f7     	ldp	x23, x24, [sp], #16
    2f3c: a8c16bf9     	ldp	x25, x26, [sp], #16
    2f40: a8c173fb     	ldp	x27, x28, [sp], #16
    2f44: a8c17bfd     	ldp	x29, x30, [sp], #16
    2f48: d65f0fff     	retab
		...
