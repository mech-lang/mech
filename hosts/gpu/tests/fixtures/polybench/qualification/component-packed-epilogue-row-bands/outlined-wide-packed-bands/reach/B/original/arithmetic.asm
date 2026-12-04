
/private/tmp/mech-polybench-optimization/outlined-wide-packed-bands/qualified/entry/2mm/original/entry.o:	file format mach-o arm64

Disassembly of section __TEXT,__text:

0000000000002380 <_mech_compact_f64_products_packed_epilogue_rows>:
    2380: d503237f     	pacibsp
    2384: a9bf7bfd     	stp	x29, x30, [sp, #-16]!
    2388: 910003fd     	mov	x29, sp
    238c: a9bf73fb     	stp	x27, x28, [sp, #-16]!
    2390: a9bf6bf9     	stp	x25, x26, [sp, #-16]!
    2394: a9bf63f7     	stp	x23, x24, [sp, #-16]!
    2398: a9bf5bf5     	stp	x21, x22, [sp, #-16]!
    239c: a9bf53f3     	stp	x19, x20, [sp, #-16]!
    23a0: 6dbf27e8     	stp	d8, d9, [sp, #-16]!
    23a4: d12043ff     	sub	sp, sp, #2064
    23a8: f940000d     	ldr	x13, [x0]
    23ac: f940040e     	ldr	x14, [x0, #8]
    23b0: f940080f     	ldr	x15, [x0, #16]
    23b4: f9400c03     	ldr	x3, [x0, #24]
    23b8: f90407e3     	str	x3, [sp, #2056]
    23bc: f9401008     	ldr	x8, [x0, #32]
    23c0: f9401406     	ldr	x6, [x0, #40]
    23c4: f9401c03     	ldr	x3, [x0, #56]
    23c8: f9402004     	ldr	x4, [x0, #64]
    23cc: f9402805     	ldr	x5, [x0, #80]
    23d0: f9402c00     	ldr	x0, [x0, #88]
    23d4: f90403e0     	str	x0, [sp, #2048]
    23d8: d2800007     	mov	x7, #0
    23dc: 9e670110     	fmov	d16, x8
    23e0: 4e080610     	dup.2d	v16, v16[0]
    23e4: 927f0468     	and	x8, x3, #0x6
    23e8: 9e6700d1     	fmov	d17, x6
    23ec: 4e080631     	dup.2d	v17, v17[0]
    23f0: 8b0500a9     	add	x9, x5, x5
    23f4: 927f04aa     	and	x10, x5, #0x6
    23f8: 927ff880     	and	x0, x4, #0xfffffffffffffffe
    23fc: d2800019     	mov	x25, #0
    2400: 9b047ce6     	mul	x6, x7, x4
    2404: 8b060da6     	add	x6, x13, x6, lsl #3
    2408: 8b040ccb     	add	x11, x6, x4, lsl #3
    240c: 8b040d73     	add	x19, x11, x4, lsl #3
    2410: 8b040e74     	add	x20, x19, x4, lsl #3
    2414: 910003ec     	mov	x12, sp
    2418: b40002c0     	cbz	x0, 0x2470 <_mech_compact_f64_products_packed_epilogue_rows+0xf0>
    241c: d37df320     	lsl	x0, x25, #3
    2420: 3ce068d4     	ldr	q20, [x6, x0]
    2424: 3ce06975     	ldr	q21, [x11, x0]
    2428: 3ce06a72     	ldr	q18, [x19, x0]
    242c: 3ce06a93     	ldr	q19, [x20, x0]
    2430: 4ed51a96     	uzp1.2d	v22, v20, v21
    2434: d37beb35     	lsl	x21, x25, #5
    2438: 3cb56996     	str	q22, [x12, x21]
    243c: 4ed55a94     	uzp2.2d	v20, v20, v21
    2440: 91008180     	add	x0, x12, #32
    2444: 3cb56814     	str	q20, [x0, x21]
    2448: 4ed31a54     	uzp1.2d	v20, v18, v19
    244c: 91004180     	add	x0, x12, #16
    2450: 3cb56814     	str	q20, [x0, x21]
    2454: 4ed35a54     	uzp2.2d	v20, v18, v19
    2458: 9100c180     	add	x0, x12, #48
    245c: 3cb56814     	str	q20, [x0, x21]
    2460: 91000b39     	add	x25, x25, #2
    2464: 927ff880     	and	x0, x4, #0xfffffffffffffffe
    2468: eb00033f     	cmp	x25, x0
    246c: 54fffd83     	b.lo	0x241c <_mech_compact_f64_products_packed_epilogue_rows+0x9c>
    2470: 360001c4     	tbz	w4, #0, 0x24a8 <_mech_compact_f64_products_packed_epilogue_rows+0x128>
    2474: 927ff880     	and	x0, x4, #0xfffffffffffffffe
    2478: fc6078de     	ldr	d30, [x6, x0, lsl #3]
    247c: fc60797d     	ldr	d29, [x11, x0, lsl #3]
    2480: fc607a7c     	ldr	d28, [x19, x0, lsl #3]
    2484: fc607a9b     	ldr	d27, [x20, x0, lsl #3]
    2488: 4e0807da     	dup.2d	v26, v30[0]
    248c: 6e1807ba     	mov.d	v26[1], v29[0]
    2490: d37be800     	lsl	x0, x0, #5
    2494: 3ca0699a     	str	q26, [x12, x0]
    2498: 4e08079c     	dup.2d	v28, v28[0]
    249c: 6e18077c     	mov.d	v28[1], v27[0]
    24a0: 91004186     	add	x6, x12, #16
    24a4: 3ca068dc     	str	q28, [x6, x0]
    24a8: d2800013     	mov	x19, #0
    24ac: 4f00e400     	movi.16b	v0, #0
    24b0: 8b04158b     	add	x11, x12, x4, lsl #5
    24b4: 8b130dc6     	add	x6, x14, x19, lsl #3
    24b8: aa0c03f4     	mov	x20, x12
    24bc: aa0403f5     	mov	x21, x4
    24c0: 4ea01c01     	mov.16b	v1, v0
    24c4: 4ea01c02     	mov.16b	v2, v0
    24c8: 4ea01c03     	mov.16b	v3, v0
    24cc: 4ea01c04     	mov.16b	v4, v0
    24d0: 4ea01c05     	mov.16b	v5, v0
    24d4: 4ea01c06     	mov.16b	v6, v0
    24d8: 4ea01c16     	mov.16b	v22, v0
    24dc: 4ea01c17     	mov.16b	v23, v0
    24e0: 4ea01c18     	mov.16b	v24, v0
    24e4: 4ea01c19     	mov.16b	v25, v0
    24e8: 4ea01c1a     	mov.16b	v26, v0
    24ec: 4ea01c1b     	mov.16b	v27, v0
    24f0: 4ea01c1c     	mov.16b	v28, v0
    24f4: 4ea01c1d     	mov.16b	v29, v0
    24f8: 4ea01c1e     	mov.16b	v30, v0
    24fc: 4ea01c1f     	mov.16b	v31, v0
    2500: 3dc00292     	ldr	q18, [x20]
    2504: 3dc00687     	ldr	q7, [x20, #16]
    2508: 3dc000c8     	ldr	q8, [x6]
    250c: 3dc004d5     	ldr	q21, [x6, #16]
    2510: 3dc008d4     	ldr	q20, [x6, #32]
    2514: 3dc00cd3     	ldr	q19, [x6, #48]
    2518: d10006b5     	sub	x21, x21, #1
    251c: 91008294     	add	x20, x20, #32
    2520: 8b030cc6     	add	x6, x6, x3, lsl #3
    2524: 4fc89249     	fmul.2d	v9, v18, v8[0]
    2528: 4e69d6d6     	fadd.2d	v22, v22, v9
    252c: 4fc890e9     	fmul.2d	v9, v7, v8[0]
    2530: 4e69d6f7     	fadd.2d	v23, v23, v9
    2534: 4fc89a49     	fmul.2d	v9, v18, v8[1]
    2538: 4e69d718     	fadd.2d	v24, v24, v9
    253c: 4fc898e8     	fmul.2d	v8, v7, v8[1]
    2540: 4e68d739     	fadd.2d	v25, v25, v8
    2544: 4fd59248     	fmul.2d	v8, v18, v21[0]
    2548: 4e68d75a     	fadd.2d	v26, v26, v8
    254c: 4fd590e8     	fmul.2d	v8, v7, v21[0]
    2550: 4e68d77b     	fadd.2d	v27, v27, v8
    2554: 4fd59a48     	fmul.2d	v8, v18, v21[1]
    2558: 4e68d79c     	fadd.2d	v28, v28, v8
    255c: 4fd598f5     	fmul.2d	v21, v7, v21[1]
    2560: 4e75d7bd     	fadd.2d	v29, v29, v21
    2564: 4fd49255     	fmul.2d	v21, v18, v20[0]
    2568: 4e75d7de     	fadd.2d	v30, v30, v21
    256c: 4fd490f5     	fmul.2d	v21, v7, v20[0]
    2570: 4e75d7ff     	fadd.2d	v31, v31, v21
    2574: 4fd49a55     	fmul.2d	v21, v18, v20[1]
    2578: 4e75d4c6     	fadd.2d	v6, v6, v21
    257c: 4fd498f4     	fmul.2d	v20, v7, v20[1]
    2580: 4e74d463     	fadd.2d	v3, v3, v20
    2584: 4fd39254     	fmul.2d	v20, v18, v19[0]
    2588: 4e74d4a5     	fadd.2d	v5, v5, v20
    258c: 4fd390f4     	fmul.2d	v20, v7, v19[0]
    2590: 4e74d442     	fadd.2d	v2, v2, v20
    2594: 4fd39a52     	fmul.2d	v18, v18, v19[1]
    2598: 4e72d484     	fadd.2d	v4, v4, v18
    259c: 4fd398e7     	fmul.2d	v7, v7, v19[1]
    25a0: 4e67d421     	fadd.2d	v1, v1, v7
    25a4: b5fffaf5     	cbnz	x21, 0x2500 <_mech_compact_f64_products_packed_epilogue_rows+0x180>
    25a8: 6e76de07     	fmul.2d	v7, v16, v22
    25ac: d37bea66     	lsl	x6, x19, #5
    25b0: 3ca66967     	str	q7, [x11, x6]
    25b4: 6e78de07     	fmul.2d	v7, v16, v24
    25b8: 91008160     	add	x0, x11, #32
    25bc: 3ca66807     	str	q7, [x0, x6]
    25c0: 6e7ade07     	fmul.2d	v7, v16, v26
    25c4: 91010160     	add	x0, x11, #64
    25c8: 3ca66807     	str	q7, [x0, x6]
    25cc: 6e7cde07     	fmul.2d	v7, v16, v28
    25d0: 91018160     	add	x0, x11, #96
    25d4: 3ca66807     	str	q7, [x0, x6]
    25d8: 6e7ede07     	fmul.2d	v7, v16, v30
    25dc: 91020160     	add	x0, x11, #128
    25e0: 3ca66807     	str	q7, [x0, x6]
    25e4: 6e66de06     	fmul.2d	v6, v16, v6
    25e8: 91028160     	add	x0, x11, #160
    25ec: 3ca66806     	str	q6, [x0, x6]
    25f0: 6e65de05     	fmul.2d	v5, v16, v5
    25f4: 91030160     	add	x0, x11, #192
    25f8: 3ca66805     	str	q5, [x0, x6]
    25fc: 6e64de04     	fmul.2d	v4, v16, v4
    2600: 91038160     	add	x0, x11, #224
    2604: 3ca66804     	str	q4, [x0, x6]
    2608: 6e77de04     	fmul.2d	v4, v16, v23
    260c: 91004160     	add	x0, x11, #16
    2610: 3ca66804     	str	q4, [x0, x6]
    2614: 6e79de04     	fmul.2d	v4, v16, v25
    2618: 9100c160     	add	x0, x11, #48
    261c: 3ca66804     	str	q4, [x0, x6]
    2620: 6e7bde04     	fmul.2d	v4, v16, v27
    2624: 91014160     	add	x0, x11, #80
    2628: 3ca66804     	str	q4, [x0, x6]
    262c: 6e7dde04     	fmul.2d	v4, v16, v29
    2630: 9101c160     	add	x0, x11, #112
    2634: 3ca66804     	str	q4, [x0, x6]
    2638: 6e7fde04     	fmul.2d	v4, v16, v31
    263c: 91024160     	add	x0, x11, #144
    2640: 3ca66804     	str	q4, [x0, x6]
    2644: 6e63de03     	fmul.2d	v3, v16, v3
    2648: 9102c160     	add	x0, x11, #176
    264c: 3ca66803     	str	q3, [x0, x6]
    2650: 6e62de02     	fmul.2d	v2, v16, v2
    2654: 91034160     	add	x0, x11, #208
    2658: 3ca66802     	str	q2, [x0, x6]
    265c: 6e61de01     	fmul.2d	v1, v16, v1
    2660: 9103c160     	add	x0, x11, #240
    2664: 3ca66801     	str	q1, [x0, x6]
    2668: 91002273     	add	x19, x19, #8
    266c: 927df060     	and	x0, x3, #0xfffffffffffffff8
    2670: eb00027f     	cmp	x19, x0
    2674: 54fff203     	b.lo	0x24b4 <_mech_compact_f64_products_packed_epilogue_rows+0x134>
    2678: f100191f     	cmp	x8, #6
    267c: 54000ce0     	b.eq	0x2818 <_mech_compact_f64_products_packed_epilogue_rows+0x498>
    2680: f100111f     	cmp	x8, #4
    2684: 54000500     	b.eq	0x2724 <_mech_compact_f64_products_packed_epilogue_rows+0x3a4>
    2688: 927f0460     	and	x0, x3, #0x6
    268c: f100081f     	cmp	x0, #2
    2690: 540016e1     	b.ne	0x296c <_mech_compact_f64_products_packed_epilogue_rows+0x5ec>
    2694: 927df060     	and	x0, x3, #0xfffffffffffffff8
    2698: 8b000dc6     	add	x6, x14, x0, lsl #3
    269c: aa0403f5     	mov	x21, x4
    26a0: 4ea01c16     	mov.16b	v22, v0
    26a4: 4ea01c17     	mov.16b	v23, v0
    26a8: 4ea01c18     	mov.16b	v24, v0
    26ac: 4ea01c19     	mov.16b	v25, v0
    26b0: 3dc00182     	ldr	q2, [x12]
    26b4: 3dc00581     	ldr	q1, [x12, #16]
    26b8: 3dc000c3     	ldr	q3, [x6]
    26bc: d10006b5     	sub	x21, x21, #1
    26c0: 9100818c     	add	x12, x12, #32
    26c4: 8b030cc6     	add	x6, x6, x3, lsl #3
    26c8: 4fc39044     	fmul.2d	v4, v2, v3[0]
    26cc: 4e64d6d6     	fadd.2d	v22, v22, v4
    26d0: 4fc39024     	fmul.2d	v4, v1, v3[0]
    26d4: 4e64d6f7     	fadd.2d	v23, v23, v4
    26d8: 4fc39842     	fmul.2d	v2, v2, v3[1]
    26dc: 4e62d718     	fadd.2d	v24, v24, v2
    26e0: 4fc39821     	fmul.2d	v1, v1, v3[1]
    26e4: 4e61d739     	fadd.2d	v25, v25, v1
    26e8: b5fffe55     	cbnz	x21, 0x26b0 <_mech_compact_f64_products_packed_epilogue_rows+0x330>
    26ec: 6e76de01     	fmul.2d	v1, v16, v22
    26f0: 927df060     	and	x0, x3, #0xfffffffffffffff8
    26f4: d37be806     	lsl	x6, x0, #5
    26f8: 3ca66961     	str	q1, [x11, x6]
    26fc: 6e78de01     	fmul.2d	v1, v16, v24
    2700: 9100816c     	add	x12, x11, #32
    2704: 3ca66981     	str	q1, [x12, x6]
    2708: 6e77de02     	fmul.2d	v2, v16, v23
    270c: 9100416c     	add	x12, x11, #16
    2710: 3ca66982     	str	q2, [x12, x6]
    2714: 6e79de03     	fmul.2d	v3, v16, v25
    2718: 9100c16c     	add	x12, x11, #48
    271c: 3ca66983     	str	q3, [x12, x6]
    2720: 14000093     	b	0x296c <_mech_compact_f64_products_packed_epilogue_rows+0x5ec>
    2724: 927df066     	and	x6, x3, #0xfffffffffffffff8
    2728: 8b060dc6     	add	x6, x14, x6, lsl #3
    272c: aa0403f3     	mov	x19, x4
    2730: 4ea01c01     	mov.16b	v1, v0
    2734: 4ea01c02     	mov.16b	v2, v0
    2738: 4ea01c03     	mov.16b	v3, v0
    273c: 4ea01c04     	mov.16b	v4, v0
    2740: 4ea01c05     	mov.16b	v5, v0
    2744: 4ea01c06     	mov.16b	v6, v0
    2748: 4ea01c07     	mov.16b	v7, v0
    274c: 4ea01c12     	mov.16b	v18, v0
    2750: 3dc00194     	ldr	q20, [x12]
    2754: 3dc00593     	ldr	q19, [x12, #16]
    2758: 3dc000d6     	ldr	q22, [x6]
    275c: 3dc004d5     	ldr	q21, [x6, #16]
    2760: d1000673     	sub	x19, x19, #1
    2764: 9100818c     	add	x12, x12, #32
    2768: 8b030cc6     	add	x6, x6, x3, lsl #3
    276c: 4fd69297     	fmul.2d	v23, v20, v22[0]
    2770: 4e77d652     	fadd.2d	v18, v18, v23
    2774: 4fd69277     	fmul.2d	v23, v19, v22[0]
    2778: 4e77d421     	fadd.2d	v1, v1, v23
    277c: 4fd69a97     	fmul.2d	v23, v20, v22[1]
    2780: 4e77d4e7     	fadd.2d	v7, v7, v23
    2784: 4fd69a76     	fmul.2d	v22, v19, v22[1]
    2788: 4e76d442     	fadd.2d	v2, v2, v22
    278c: 4fd59296     	fmul.2d	v22, v20, v21[0]
    2790: 4e76d463     	fadd.2d	v3, v3, v22
    2794: 4fd59276     	fmul.2d	v22, v19, v21[0]
    2798: 4e76d484     	fadd.2d	v4, v4, v22
    279c: 4fd59a94     	fmul.2d	v20, v20, v21[1]
    27a0: 4e74d4a5     	fadd.2d	v5, v5, v20
    27a4: 4fd59a73     	fmul.2d	v19, v19, v21[1]
    27a8: 4e73d4c6     	fadd.2d	v6, v6, v19
    27ac: b5fffd33     	cbnz	x19, 0x2750 <_mech_compact_f64_products_packed_epilogue_rows+0x3d0>
    27b0: 6e72de12     	fmul.2d	v18, v16, v18
    27b4: 927df06c     	and	x12, x3, #0xfffffffffffffff8
    27b8: d37be98c     	lsl	x12, x12, #5
    27bc: 3cac6972     	str	q18, [x11, x12]
    27c0: 6e67de12     	fmul.2d	v18, v16, v7
    27c4: 91008160     	add	x0, x11, #32
    27c8: 3cac6812     	str	q18, [x0, x12]
    27cc: 6e63de12     	fmul.2d	v18, v16, v3
    27d0: 91010160     	add	x0, x11, #64
    27d4: 3cac6812     	str	q18, [x0, x12]
    27d8: 6e65de12     	fmul.2d	v18, v16, v5
    27dc: 91018160     	add	x0, x11, #96
    27e0: 3cac6812     	str	q18, [x0, x12]
    27e4: 6e61de12     	fmul.2d	v18, v16, v1
    27e8: 91004160     	add	x0, x11, #16
    27ec: 3cac6812     	str	q18, [x0, x12]
    27f0: 6e62de12     	fmul.2d	v18, v16, v2
    27f4: 9100c160     	add	x0, x11, #48
    27f8: 3cac6812     	str	q18, [x0, x12]
    27fc: 6e64de12     	fmul.2d	v18, v16, v4
    2800: 91014160     	add	x0, x11, #80
    2804: 3cac6812     	str	q18, [x0, x12]
    2808: 6e66de12     	fmul.2d	v18, v16, v6
    280c: 9101c160     	add	x0, x11, #112
    2810: 3cac6812     	str	q18, [x0, x12]
    2814: 14000056     	b	0x296c <_mech_compact_f64_products_packed_epilogue_rows+0x5ec>
    2818: 927df060     	and	x0, x3, #0xfffffffffffffff8
    281c: 8b000dc6     	add	x6, x14, x0, lsl #3
    2820: aa0403f3     	mov	x19, x4
    2824: 4ea01c01     	mov.16b	v1, v0
    2828: 4ea01c02     	mov.16b	v2, v0
    282c: 4ea01c03     	mov.16b	v3, v0
    2830: 4ea01c04     	mov.16b	v4, v0
    2834: 4ea01c05     	mov.16b	v5, v0
    2838: 4ea01c06     	mov.16b	v6, v0
    283c: 4ea01c07     	mov.16b	v7, v0
    2840: 4ea01c12     	mov.16b	v18, v0
    2844: 4ea01c13     	mov.16b	v19, v0
    2848: 4ea01c14     	mov.16b	v20, v0
    284c: 4ea01c15     	mov.16b	v21, v0
    2850: 4ea01c16     	mov.16b	v22, v0
    2854: 3dc00198     	ldr	q24, [x12]
    2858: 3dc00597     	ldr	q23, [x12, #16]
    285c: 3dc000db     	ldr	q27, [x6]
    2860: 3dc004da     	ldr	q26, [x6, #16]
    2864: 3dc008d9     	ldr	q25, [x6, #32]
    2868: d1000673     	sub	x19, x19, #1
    286c: 9100818c     	add	x12, x12, #32
    2870: 8b030cc6     	add	x6, x6, x3, lsl #3
    2874: 4fdb931c     	fmul.2d	v28, v24, v27[0]
    2878: 4e7cd421     	fadd.2d	v1, v1, v28
    287c: 4fdb92fc     	fmul.2d	v28, v23, v27[0]
    2880: 4e7cd442     	fadd.2d	v2, v2, v28
    2884: 4fdb9b1c     	fmul.2d	v28, v24, v27[1]
    2888: 4e7cd463     	fadd.2d	v3, v3, v28
    288c: 4fdb9afb     	fmul.2d	v27, v23, v27[1]
    2890: 4e7bd484     	fadd.2d	v4, v4, v27
    2894: 4fda931b     	fmul.2d	v27, v24, v26[0]
    2898: 4e7bd4a5     	fadd.2d	v5, v5, v27
    289c: 4fda92fb     	fmul.2d	v27, v23, v26[0]
    28a0: 4e7bd4c6     	fadd.2d	v6, v6, v27
    28a4: 4fda9b1b     	fmul.2d	v27, v24, v26[1]
    28a8: 4e7bd4e7     	fadd.2d	v7, v7, v27
    28ac: 4fda9afa     	fmul.2d	v26, v23, v26[1]
    28b0: 4e7ad694     	fadd.2d	v20, v20, v26
    28b4: 4fd9931a     	fmul.2d	v26, v24, v25[0]
    28b8: 4e7ad6d6     	fadd.2d	v22, v22, v26
    28bc: 4fd992fa     	fmul.2d	v26, v23, v25[0]
    28c0: 4e7ad673     	fadd.2d	v19, v19, v26
    28c4: 4fd99b18     	fmul.2d	v24, v24, v25[1]
    28c8: 4e78d6b5     	fadd.2d	v21, v21, v24
    28cc: 4fd99af7     	fmul.2d	v23, v23, v25[1]
    28d0: 4e77d652     	fadd.2d	v18, v18, v23
    28d4: b5fffc13     	cbnz	x19, 0x2854 <_mech_compact_f64_products_packed_epilogue_rows+0x4d4>
    28d8: 6e61de17     	fmul.2d	v23, v16, v1
    28dc: 927df060     	and	x0, x3, #0xfffffffffffffff8
    28e0: d37be806     	lsl	x6, x0, #5
    28e4: 3ca66977     	str	q23, [x11, x6]
    28e8: 6e63de17     	fmul.2d	v23, v16, v3
    28ec: 91008160     	add	x0, x11, #32
    28f0: 3ca66817     	str	q23, [x0, x6]
    28f4: 6e65de17     	fmul.2d	v23, v16, v5
    28f8: 91010160     	add	x0, x11, #64
    28fc: 3ca66817     	str	q23, [x0, x6]
    2900: 6e67de17     	fmul.2d	v23, v16, v7
    2904: 91018160     	add	x0, x11, #96
    2908: 3ca66817     	str	q23, [x0, x6]
    290c: 6e76de18     	fmul.2d	v24, v16, v22
    2910: 91020160     	add	x0, x11, #128
    2914: 3ca66818     	str	q24, [x0, x6]
    2918: 6e75de19     	fmul.2d	v25, v16, v21
    291c: 91028160     	add	x0, x11, #160
    2920: 3ca66819     	str	q25, [x0, x6]
    2924: 6e62de1a     	fmul.2d	v26, v16, v2
    2928: 91004160     	add	x0, x11, #16
    292c: 3ca6681a     	str	q26, [x0, x6]
    2930: 6e64de1b     	fmul.2d	v27, v16, v4
    2934: 9100c160     	add	x0, x11, #48
    2938: 3ca6681b     	str	q27, [x0, x6]
    293c: 6e66de1c     	fmul.2d	v28, v16, v6
    2940: 91014160     	add	x0, x11, #80
    2944: 3ca6681c     	str	q28, [x0, x6]
    2948: 6e74de1d     	fmul.2d	v29, v16, v20
    294c: 9101c160     	add	x0, x11, #112
    2950: 3ca6681d     	str	q29, [x0, x6]
    2954: 6e73de1e     	fmul.2d	v30, v16, v19
    2958: 91024160     	add	x0, x11, #144
    295c: 3ca6681e     	str	q30, [x0, x6]
    2960: 6e72de1f     	fmul.2d	v31, v16, v18
    2964: 9102c160     	add	x0, x11, #176
    2968: 3ca6681f     	str	q31, [x0, x6]
    296c: d2800017     	mov	x23, #0
    2970: d2800074     	mov	x20, #3
    2974: d37df0ac     	lsl	x12, x5, #3
    2978: 9b057ce6     	mul	x6, x7, x5
    297c: f94407e0     	ldr	x0, [sp, #2056]
    2980: 8b060c13     	add	x19, x0, x6, lsl #3
    2984: 8b060c36     	add	x22, x1, x6, lsl #3
    2988: 927df0b5     	and	x21, x5, #0xfffffffffffffff8
    298c: d37df2f9     	lsl	x25, x23, #3
    2990: 8b170de6     	add	x6, x15, x23, lsl #3
    2994: f94403f8     	ldr	x24, [sp, #2048]
    2998: aa0b03fa     	mov	x26, x11
    299c: 4ea01c01     	mov.16b	v1, v0
    29a0: 4ea01c02     	mov.16b	v2, v0
    29a4: 4ea01c03     	mov.16b	v3, v0
    29a8: 4ea01c04     	mov.16b	v4, v0
    29ac: 4ea01c05     	mov.16b	v5, v0
    29b0: 4ea01c06     	mov.16b	v6, v0
    29b4: 4ea01c07     	mov.16b	v7, v0
    29b8: 4ea01c12     	mov.16b	v18, v0
    29bc: 4ea01c13     	mov.16b	v19, v0
    29c0: 4ea01c14     	mov.16b	v20, v0
    29c4: 4ea01c15     	mov.16b	v21, v0
    29c8: 4ea01c16     	mov.16b	v22, v0
    29cc: 4ea01c17     	mov.16b	v23, v0
    29d0: 4ea01c18     	mov.16b	v24, v0
    29d4: 4ea01c19     	mov.16b	v25, v0
    29d8: 4ea01c1a     	mov.16b	v26, v0
    29dc: 3dc0035c     	ldr	q28, [x26]
    29e0: 3dc0075b     	ldr	q27, [x26, #16]
    29e4: 3dc000c8     	ldr	q8, [x6]
    29e8: 3dc004df     	ldr	q31, [x6, #16]
    29ec: 3dc008de     	ldr	q30, [x6, #32]
    29f0: 3dc00cdd     	ldr	q29, [x6, #48]
    29f4: d1000718     	sub	x24, x24, #1
    29f8: 9100835a     	add	x26, x26, #32
    29fc: 8b050cc6     	add	x6, x6, x5, lsl #3
    2a00: 4fc89389     	fmul.2d	v9, v28, v8[0]
    2a04: 4e69d75a     	fadd.2d	v26, v26, v9
    2a08: 4fc89369     	fmul.2d	v9, v27, v8[0]
    2a0c: 4e69d652     	fadd.2d	v18, v18, v9
    2a10: 4fc89b89     	fmul.2d	v9, v28, v8[1]
    2a14: 4e69d739     	fadd.2d	v25, v25, v9
    2a18: 4fc89b68     	fmul.2d	v8, v27, v8[1]
    2a1c: 4e68d4e7     	fadd.2d	v7, v7, v8
    2a20: 4fdf9388     	fmul.2d	v8, v28, v31[0]
    2a24: 4e68d718     	fadd.2d	v24, v24, v8
    2a28: 4fdf9368     	fmul.2d	v8, v27, v31[0]
    2a2c: 4e68d4c6     	fadd.2d	v6, v6, v8
    2a30: 4fdf9b88     	fmul.2d	v8, v28, v31[1]
    2a34: 4e68d6f7     	fadd.2d	v23, v23, v8
    2a38: 4fdf9b7f     	fmul.2d	v31, v27, v31[1]
    2a3c: 4e7fd4a5     	fadd.2d	v5, v5, v31
    2a40: 4fde939f     	fmul.2d	v31, v28, v30[0]
    2a44: 4e7fd6d6     	fadd.2d	v22, v22, v31
    2a48: 4fde937f     	fmul.2d	v31, v27, v30[0]
    2a4c: 4e7fd484     	fadd.2d	v4, v4, v31
    2a50: 4fde9b9f     	fmul.2d	v31, v28, v30[1]
    2a54: 4e7fd6b5     	fadd.2d	v21, v21, v31
    2a58: 4fde9b7e     	fmul.2d	v30, v27, v30[1]
    2a5c: 4e7ed463     	fadd.2d	v3, v3, v30
    2a60: 4fdd939e     	fmul.2d	v30, v28, v29[0]
    2a64: 4e7ed694     	fadd.2d	v20, v20, v30
    2a68: 4fdd937e     	fmul.2d	v30, v27, v29[0]
    2a6c: 4e7ed442     	fadd.2d	v2, v2, v30
    2a70: 4fdd9b9c     	fmul.2d	v28, v28, v29[1]
    2a74: 4e7cd673     	fadd.2d	v19, v19, v28
    2a78: 4fdd9b7b     	fmul.2d	v27, v27, v29[1]
    2a7c: 4e7bd421     	fadd.2d	v1, v1, v27
    2a80: b5fffaf8     	cbnz	x24, 0x29dc <_mech_compact_f64_products_packed_epilogue_rows+0x65c>
    2a84: d37df2e6     	lsl	x6, x23, #3
    2a88: 3ce66a7c     	ldr	q28, [x19, x6]
    2a8c: 8b1700a6     	add	x6, x5, x23
    2a90: d37df0c6     	lsl	x6, x6, #3
    2a94: 3ce66a7b     	ldr	q27, [x19, x6]
    2a98: 4ed91b5d     	uzp1.2d	v29, v26, v25
    2a9c: 6e7cde3c     	fmul.2d	v28, v17, v28
    2aa0: 4e7cd7bc     	fadd.2d	v28, v29, v28
    2aa4: 8b170ec6     	add	x6, x22, x23, lsl #3
    2aa8: 3cb96adc     	str	q28, [x22, x25]
    2aac: 4ed95b59     	uzp2.2d	v25, v26, v25
    2ab0: 6e7bde3a     	fmul.2d	v26, v17, v27
    2ab4: 4e7ad739     	fadd.2d	v25, v25, v26
    2ab8: 8b050cd8     	add	x24, x6, x5, lsl #3
    2abc: 3cac68d9     	str	q25, [x6, x12]
    2ac0: 91000afa     	add	x26, x23, #2
    2ac4: d37df35b     	lsl	x27, x26, #3
    2ac8: 3cfb6a7a     	ldr	q26, [x19, x27]
    2acc: 8b1a00bb     	add	x27, x5, x26
    2ad0: d37df37b     	lsl	x27, x27, #3
    2ad4: 3cfb6a79     	ldr	q25, [x19, x27]
    2ad8: 4ed71b1b     	uzp1.2d	v27, v24, v23
    2adc: 6e7ade3a     	fmul.2d	v26, v17, v26
    2ae0: 4e7ad77a     	fadd.2d	v26, v27, v26
    2ae4: 910042db     	add	x27, x22, #16
    2ae8: 3cb96b7a     	str	q26, [x27, x25]
    2aec: 4ed75b17     	uzp2.2d	v23, v24, v23
    2af0: 6e79de38     	fmul.2d	v24, v17, v25
    2af4: 4e78d6f7     	fadd.2d	v23, v23, v24
    2af8: 910040db     	add	x27, x6, #16
    2afc: 3cac6b77     	str	q23, [x27, x12]
    2b00: 910012fb     	add	x27, x23, #4
    2b04: d37df37c     	lsl	x28, x27, #3
    2b08: 3cfc6a78     	ldr	q24, [x19, x28]
    2b0c: 8b1b00bc     	add	x28, x5, x27
    2b10: d37df39c     	lsl	x28, x28, #3
    2b14: 3cfc6a77     	ldr	q23, [x19, x28]
    2b18: 4ed51ad9     	uzp1.2d	v25, v22, v21
    2b1c: 6e78de38     	fmul.2d	v24, v17, v24
    2b20: 4e78d738     	fadd.2d	v24, v25, v24
    2b24: 910082dc     	add	x28, x22, #32
    2b28: 3cb96b98     	str	q24, [x28, x25]
    2b2c: 4ed55ad5     	uzp2.2d	v21, v22, v21
    2b30: 6e77de36     	fmul.2d	v22, v17, v23
    2b34: 4e76d6b5     	fadd.2d	v21, v21, v22
    2b38: 910080dc     	add	x28, x6, #32
    2b3c: 3cac6b95     	str	q21, [x28, x12]
    2b40: 91001afc     	add	x28, x23, #6
    2b44: d37df380     	lsl	x0, x28, #3
    2b48: 3ce06a76     	ldr	q22, [x19, x0]
    2b4c: 8b1c00a0     	add	x0, x5, x28
    2b50: d37df000     	lsl	x0, x0, #3
    2b54: 3ce06a75     	ldr	q21, [x19, x0]
    2b58: 4ed31a97     	uzp1.2d	v23, v20, v19
    2b5c: 6e76de36     	fmul.2d	v22, v17, v22
    2b60: 4e76d6f6     	fadd.2d	v22, v23, v22
    2b64: 9100c2c0     	add	x0, x22, #48
    2b68: 3cb96816     	str	q22, [x0, x25]
    2b6c: 4ed35a93     	uzp2.2d	v19, v20, v19
    2b70: 6e75de34     	fmul.2d	v20, v17, v21
    2b74: 4e74d673     	fadd.2d	v19, v19, v20
    2b78: 9100c0c0     	add	x0, x6, #48
    2b7c: 3cac6813     	str	q19, [x0, x12]
    2b80: 8b170120     	add	x0, x9, x23
    2b84: d37df000     	lsl	x0, x0, #3
    2b88: 3ce06a74     	ldr	q20, [x19, x0]
    2b8c: 9b145ca0     	madd	x0, x5, x20, x23
    2b90: d37df000     	lsl	x0, x0, #3
    2b94: 3ce06a73     	ldr	q19, [x19, x0]
    2b98: 4ec71a55     	uzp1.2d	v21, v18, v7
    2b9c: 6e74de34     	fmul.2d	v20, v17, v20
    2ba0: 4e74d6b4     	fadd.2d	v20, v21, v20
    2ba4: 8b050f06     	add	x6, x24, x5, lsl #3
    2ba8: 3cac6b14     	str	q20, [x24, x12]
    2bac: 4ec75a47     	uzp2.2d	v7, v18, v7
    2bb0: 6e73de32     	fmul.2d	v18, v17, v19
    2bb4: 4e72d4e7     	fadd.2d	v7, v7, v18
    2bb8: 3cac68c7     	str	q7, [x6, x12]
    2bbc: 8b1a0120     	add	x0, x9, x26
    2bc0: d37df000     	lsl	x0, x0, #3
    2bc4: 3ce06a72     	ldr	q18, [x19, x0]
    2bc8: 9b1468a0     	madd	x0, x5, x20, x26
    2bcc: d37df000     	lsl	x0, x0, #3
    2bd0: 3ce06a67     	ldr	q7, [x19, x0]
    2bd4: 4ec518d3     	uzp1.2d	v19, v6, v5
    2bd8: 6e72de32     	fmul.2d	v18, v17, v18
    2bdc: 4e72d672     	fadd.2d	v18, v19, v18
    2be0: 91004300     	add	x0, x24, #16
    2be4: 3cac6812     	str	q18, [x0, x12]
    2be8: 4ec558c5     	uzp2.2d	v5, v6, v5
    2bec: 6e67de26     	fmul.2d	v6, v17, v7
    2bf0: 4e66d4a5     	fadd.2d	v5, v5, v6
    2bf4: 910040c0     	add	x0, x6, #16
    2bf8: 3cac6805     	str	q5, [x0, x12]
    2bfc: 8b1b0120     	add	x0, x9, x27
    2c00: d37df000     	lsl	x0, x0, #3
    2c04: 3ce06a66     	ldr	q6, [x19, x0]
    2c08: 9b146ca0     	madd	x0, x5, x20, x27
    2c0c: d37df000     	lsl	x0, x0, #3
    2c10: 3ce06a65     	ldr	q5, [x19, x0]
    2c14: 4ec31887     	uzp1.2d	v7, v4, v3
    2c18: 6e66de26     	fmul.2d	v6, v17, v6
    2c1c: 4e66d4e6     	fadd.2d	v6, v7, v6
    2c20: 91008300     	add	x0, x24, #32
    2c24: 3cac6806     	str	q6, [x0, x12]
    2c28: 4ec35883     	uzp2.2d	v3, v4, v3
    2c2c: 6e65de24     	fmul.2d	v4, v17, v5
    2c30: 4e64d463     	fadd.2d	v3, v3, v4
    2c34: 910080c0     	add	x0, x6, #32
    2c38: 3cac6803     	str	q3, [x0, x12]
    2c3c: 8b1c0120     	add	x0, x9, x28
    2c40: d37df000     	lsl	x0, x0, #3
    2c44: 3ce06a64     	ldr	q4, [x19, x0]
    2c48: 9b1470a0     	madd	x0, x5, x20, x28
    2c4c: d37df000     	lsl	x0, x0, #3
    2c50: 3ce06a63     	ldr	q3, [x19, x0]
    2c54: 4ec11845     	uzp1.2d	v5, v2, v1
    2c58: 6e64de24     	fmul.2d	v4, v17, v4
    2c5c: 4e64d4a4     	fadd.2d	v4, v5, v4
    2c60: 9100c300     	add	x0, x24, #48
    2c64: 3cac6804     	str	q4, [x0, x12]
    2c68: 4ec15841     	uzp2.2d	v1, v2, v1
    2c6c: 6e63de22     	fmul.2d	v2, v17, v3
    2c70: 4e62d421     	fadd.2d	v1, v1, v2
    2c74: 9100c0c0     	add	x0, x6, #48
    2c78: 3cac6801     	str	q1, [x0, x12]
    2c7c: 910022f7     	add	x23, x23, #8
    2c80: eb1502ff     	cmp	x23, x21
    2c84: 54ffe843     	b.lo	0x298c <_mech_compact_f64_products_packed_epilogue_rows+0x60c>
    2c88: f100195f     	cmp	x10, #6
    2c8c: 54001360     	b.eq	0x2ef8 <_mech_compact_f64_products_packed_epilogue_rows+0xb78>
    2c90: f100115f     	cmp	x10, #4
    2c94: 54000700     	b.eq	0x2d74 <_mech_compact_f64_products_packed_epilogue_rows+0x9f4>
    2c98: 927f04a0     	and	x0, x5, #0x6
    2c9c: f100081f     	cmp	x0, #2
    2ca0: 54002461     	b.ne	0x312c <_mech_compact_f64_products_packed_epilogue_rows+0xdac>
    2ca4: d37df2a6     	lsl	x6, x21, #3
    2ca8: 8b150df7     	add	x23, x15, x21, lsl #3
    2cac: f94403f8     	ldr	x24, [sp, #2048]
    2cb0: 4ea01c01     	mov.16b	v1, v0
    2cb4: 4ea01c02     	mov.16b	v2, v0
    2cb8: 4ea01c03     	mov.16b	v3, v0
    2cbc: 3dc00165     	ldr	q5, [x11]
    2cc0: 3dc00564     	ldr	q4, [x11, #16]
    2cc4: 3dc002e6     	ldr	q6, [x23]
    2cc8: d1000718     	sub	x24, x24, #1
    2ccc: 9100816b     	add	x11, x11, #32
    2cd0: 8b050ef7     	add	x23, x23, x5, lsl #3
    2cd4: 4fc690a7     	fmul.2d	v7, v5, v6[0]
    2cd8: 4e67d400     	fadd.2d	v0, v0, v7
    2cdc: 4fc69087     	fmul.2d	v7, v4, v6[0]
    2ce0: 4e67d442     	fadd.2d	v2, v2, v7
    2ce4: 4fc698a5     	fmul.2d	v5, v5, v6[1]
    2ce8: 4e65d463     	fadd.2d	v3, v3, v5
    2cec: 4fc69884     	fmul.2d	v4, v4, v6[1]
    2cf0: 4e64d421     	fadd.2d	v1, v1, v4
    2cf4: b5fffe58     	cbnz	x24, 0x2cbc <_mech_compact_f64_products_packed_epilogue_rows+0x93c>
    2cf8: d37df2ab     	lsl	x11, x21, #3
    2cfc: 3ceb6a65     	ldr	q5, [x19, x11]
    2d00: 8b1500ab     	add	x11, x5, x21
    2d04: d37df16b     	lsl	x11, x11, #3
    2d08: 3ceb6a64     	ldr	q4, [x19, x11]
    2d0c: 4ec31806     	uzp1.2d	v6, v0, v3
    2d10: 6e65de25     	fmul.2d	v5, v17, v5
    2d14: 4e65d4c5     	fadd.2d	v5, v6, v5
    2d18: 8b150ecb     	add	x11, x22, x21, lsl #3
    2d1c: 3ca66ac5     	str	q5, [x22, x6]
    2d20: 4ec35805     	uzp2.2d	v5, v0, v3
    2d24: 6e64de24     	fmul.2d	v4, v17, v4
    2d28: 4e64d4a4     	fadd.2d	v4, v5, v4
    2d2c: 8b050d66     	add	x6, x11, x5, lsl #3
    2d30: 3cac6964     	str	q4, [x11, x12]
    2d34: 8b15012b     	add	x11, x9, x21
    2d38: d37df16b     	lsl	x11, x11, #3
    2d3c: 3ceb6a66     	ldr	q6, [x19, x11]
    2d40: 9b1454ab     	madd	x11, x5, x20, x21
    2d44: d37df16b     	lsl	x11, x11, #3
    2d48: 3ceb6a65     	ldr	q5, [x19, x11]
    2d4c: 4ec11847     	uzp1.2d	v7, v2, v1
    2d50: 6e66de26     	fmul.2d	v6, v17, v6
    2d54: 4e66d4e6     	fadd.2d	v6, v7, v6
    2d58: 8b050ccb     	add	x11, x6, x5, lsl #3
    2d5c: 3cac68c6     	str	q6, [x6, x12]
    2d60: 4ec15846     	uzp2.2d	v6, v2, v1
    2d64: 6e65de27     	fmul.2d	v7, v17, v5
    2d68: 4e67d4c6     	fadd.2d	v6, v6, v7
    2d6c: 3cac6966     	str	q6, [x11, x12]
    2d70: 140000ef     	b	0x312c <_mech_compact_f64_products_packed_epilogue_rows+0xdac>
    2d74: d37df2a6     	lsl	x6, x21, #3
    2d78: 8b150df7     	add	x23, x15, x21, lsl #3
    2d7c: f94403f8     	ldr	x24, [sp, #2048]
    2d80: 4ea01c01     	mov.16b	v1, v0
    2d84: 4ea01c02     	mov.16b	v2, v0
    2d88: 4ea01c03     	mov.16b	v3, v0
    2d8c: 4ea01c04     	mov.16b	v4, v0
    2d90: 4ea01c05     	mov.16b	v5, v0
    2d94: 4ea01c06     	mov.16b	v6, v0
    2d98: 4ea01c07     	mov.16b	v7, v0
    2d9c: 3dc00173     	ldr	q19, [x11]
    2da0: 3dc00572     	ldr	q18, [x11, #16]
    2da4: 3dc002f5     	ldr	q21, [x23]
    2da8: 3dc006f4     	ldr	q20, [x23, #16]
    2dac: d1000718     	sub	x24, x24, #1
    2db0: 9100816b     	add	x11, x11, #32
    2db4: 8b050ef7     	add	x23, x23, x5, lsl #3
    2db8: 4fd59276     	fmul.2d	v22, v19, v21[0]
    2dbc: 4e76d400     	fadd.2d	v0, v0, v22
    2dc0: 4fd59256     	fmul.2d	v22, v18, v21[0]
    2dc4: 4e76d484     	fadd.2d	v4, v4, v22
    2dc8: 4fd59a76     	fmul.2d	v22, v19, v21[1]
    2dcc: 4e76d4e7     	fadd.2d	v7, v7, v22
    2dd0: 4fd59a55     	fmul.2d	v21, v18, v21[1]
    2dd4: 4e75d463     	fadd.2d	v3, v3, v21
    2dd8: 4fd49275     	fmul.2d	v21, v19, v20[0]
    2ddc: 4e75d4c6     	fadd.2d	v6, v6, v21
    2de0: 4fd49255     	fmul.2d	v21, v18, v20[0]
    2de4: 4e75d442     	fadd.2d	v2, v2, v21
    2de8: 4fd49a73     	fmul.2d	v19, v19, v20[1]
    2dec: 4e73d4a5     	fadd.2d	v5, v5, v19
    2df0: 4fd49a52     	fmul.2d	v18, v18, v20[1]
    2df4: 4e72d421     	fadd.2d	v1, v1, v18
    2df8: b5fffd38     	cbnz	x24, 0x2d9c <_mech_compact_f64_products_packed_epilogue_rows+0xa1c>
    2dfc: d37df2ab     	lsl	x11, x21, #3
    2e00: 3ceb6a73     	ldr	q19, [x19, x11]
    2e04: 8b1500ab     	add	x11, x5, x21
    2e08: d37df16b     	lsl	x11, x11, #3
    2e0c: 3ceb6a72     	ldr	q18, [x19, x11]
    2e10: 4ec71814     	uzp1.2d	v20, v0, v7
    2e14: 6e73de33     	fmul.2d	v19, v17, v19
    2e18: 4e73d693     	fadd.2d	v19, v20, v19
    2e1c: 8b150ed8     	add	x24, x22, x21, lsl #3
    2e20: 3ca66ad3     	str	q19, [x22, x6]
    2e24: 4ec75813     	uzp2.2d	v19, v0, v7
    2e28: 6e72de32     	fmul.2d	v18, v17, v18
    2e2c: 4e72d672     	fadd.2d	v18, v19, v18
    2e30: 8b050f0b     	add	x11, x24, x5, lsl #3
    2e34: 3cac6b12     	str	q18, [x24, x12]
    2e38: 91000ab7     	add	x23, x21, #2
    2e3c: d37df2e0     	lsl	x0, x23, #3
    2e40: 3ce06a73     	ldr	q19, [x19, x0]
    2e44: 8b1700a0     	add	x0, x5, x23
    2e48: d37df000     	lsl	x0, x0, #3
    2e4c: 3ce06a72     	ldr	q18, [x19, x0]
    2e50: 4ec518d4     	uzp1.2d	v20, v6, v5
    2e54: 6e73de33     	fmul.2d	v19, v17, v19
    2e58: 4e73d693     	fadd.2d	v19, v20, v19
    2e5c: 910042c0     	add	x0, x22, #16
    2e60: 3ca66813     	str	q19, [x0, x6]
    2e64: 4ec558d3     	uzp2.2d	v19, v6, v5
    2e68: 6e72de32     	fmul.2d	v18, v17, v18
    2e6c: 4e72d672     	fadd.2d	v18, v19, v18
    2e70: 91004300     	add	x0, x24, #16
    2e74: 3cac6812     	str	q18, [x0, x12]
    2e78: 8b150120     	add	x0, x9, x21
    2e7c: d37df000     	lsl	x0, x0, #3
    2e80: 3ce06a73     	ldr	q19, [x19, x0]
    2e84: 9b1454a0     	madd	x0, x5, x20, x21
    2e88: d37df000     	lsl	x0, x0, #3
    2e8c: 3ce06a72     	ldr	q18, [x19, x0]
    2e90: 4ec31894     	uzp1.2d	v20, v4, v3
    2e94: 6e73de33     	fmul.2d	v19, v17, v19
    2e98: 4e73d693     	fadd.2d	v19, v20, v19
    2e9c: 8b050d66     	add	x6, x11, x5, lsl #3
    2ea0: 3cac6973     	str	q19, [x11, x12]
    2ea4: 4ec35893     	uzp2.2d	v19, v4, v3
    2ea8: 6e72de32     	fmul.2d	v18, v17, v18
    2eac: 4e72d672     	fadd.2d	v18, v19, v18
    2eb0: 3cac68d2     	str	q18, [x6, x12]
    2eb4: 8b170120     	add	x0, x9, x23
    2eb8: d37df000     	lsl	x0, x0, #3
    2ebc: 3ce06a73     	ldr	q19, [x19, x0]
    2ec0: 9b145ca0     	madd	x0, x5, x20, x23
    2ec4: d37df000     	lsl	x0, x0, #3
    2ec8: 3ce06a72     	ldr	q18, [x19, x0]
    2ecc: 4ec11854     	uzp1.2d	v20, v2, v1
    2ed0: 6e73de33     	fmul.2d	v19, v17, v19
    2ed4: 4e73d693     	fadd.2d	v19, v20, v19
    2ed8: 91004160     	add	x0, x11, #16
    2edc: 3cac6813     	str	q19, [x0, x12]
    2ee0: 4ec15853     	uzp2.2d	v19, v2, v1
    2ee4: 6e72de32     	fmul.2d	v18, v17, v18
    2ee8: 4e72d672     	fadd.2d	v18, v19, v18
    2eec: 910040c0     	add	x0, x6, #16
    2ef0: 3cac6812     	str	q18, [x0, x12]
    2ef4: 1400008e     	b	0x312c <_mech_compact_f64_products_packed_epilogue_rows+0xdac>
    2ef8: d37df2b7     	lsl	x23, x21, #3
    2efc: 8b150de6     	add	x6, x15, x21, lsl #3
    2f00: f94403f8     	ldr	x24, [sp, #2048]
    2f04: 4ea01c01     	mov.16b	v1, v0
    2f08: 4ea01c16     	mov.16b	v22, v0
    2f0c: 4ea01c17     	mov.16b	v23, v0
    2f10: 4ea01c18     	mov.16b	v24, v0
    2f14: 4ea01c19     	mov.16b	v25, v0
    2f18: 4ea01c1a     	mov.16b	v26, v0
    2f1c: 4ea01c1b     	mov.16b	v27, v0
    2f20: 4ea01c1c     	mov.16b	v28, v0
    2f24: 4ea01c1d     	mov.16b	v29, v0
    2f28: 4ea01c1e     	mov.16b	v30, v0
    2f2c: 4ea01c1f     	mov.16b	v31, v0
    2f30: 3dc00162     	ldr	q2, [x11]
    2f34: 3dc00575     	ldr	q21, [x11, #16]
    2f38: 3dc000c5     	ldr	q5, [x6]
    2f3c: 3dc004c4     	ldr	q4, [x6, #16]
    2f40: 3dc008c3     	ldr	q3, [x6, #32]
    2f44: d1000718     	sub	x24, x24, #1
    2f48: 9100816b     	add	x11, x11, #32
    2f4c: 8b050cc6     	add	x6, x6, x5, lsl #3
    2f50: 4fc59046     	fmul.2d	v6, v2, v5[0]
    2f54: 4e66d400     	fadd.2d	v0, v0, v6
    2f58: 4fc592a6     	fmul.2d	v6, v21, v5[0]
    2f5c: 4e66d6d6     	fadd.2d	v22, v22, v6
    2f60: 4fc59846     	fmul.2d	v6, v2, v5[1]
    2f64: 4e66d6f7     	fadd.2d	v23, v23, v6
    2f68: 4fc59aa5     	fmul.2d	v5, v21, v5[1]
    2f6c: 4e65d718     	fadd.2d	v24, v24, v5
    2f70: 4fc49045     	fmul.2d	v5, v2, v4[0]
    2f74: 4e65d739     	fadd.2d	v25, v25, v5
    2f78: 4fc492a5     	fmul.2d	v5, v21, v4[0]
    2f7c: 4e65d75a     	fadd.2d	v26, v26, v5
    2f80: 4fc49845     	fmul.2d	v5, v2, v4[1]
    2f84: 4e65d77b     	fadd.2d	v27, v27, v5
    2f88: 4fc49aa4     	fmul.2d	v4, v21, v4[1]
    2f8c: 4e64d79c     	fadd.2d	v28, v28, v4
    2f90: 4fc39044     	fmul.2d	v4, v2, v3[0]
    2f94: 4e64d7bd     	fadd.2d	v29, v29, v4
    2f98: 4fc392a4     	fmul.2d	v4, v21, v3[0]
    2f9c: 4e64d7de     	fadd.2d	v30, v30, v4
    2fa0: 4fc39842     	fmul.2d	v2, v2, v3[1]
    2fa4: 4e62d7ff     	fadd.2d	v31, v31, v2
    2fa8: 4fc39ab5     	fmul.2d	v21, v21, v3[1]
    2fac: 4e75d421     	fadd.2d	v1, v1, v21
    2fb0: b5fffc18     	cbnz	x24, 0x2f30 <_mech_compact_f64_products_packed_epilogue_rows+0xbb0>
    2fb4: d37df2a0     	lsl	x0, x21, #3
    2fb8: 3ce06a63     	ldr	q3, [x19, x0]
    2fbc: 8b1500a0     	add	x0, x5, x21
    2fc0: d37df000     	lsl	x0, x0, #3
    2fc4: 3ce06a62     	ldr	q2, [x19, x0]
    2fc8: 4ed71804     	uzp1.2d	v4, v0, v23
    2fcc: 6e63de23     	fmul.2d	v3, v17, v3
    2fd0: 4e63d483     	fadd.2d	v3, v4, v3
    2fd4: 8b150ed8     	add	x24, x22, x21, lsl #3
    2fd8: 3cb76ac3     	str	q3, [x22, x23]
    2fdc: 4ed75800     	uzp2.2d	v0, v0, v23
    2fe0: 6e62de22     	fmul.2d	v2, v17, v2
    2fe4: 4e62d400     	fadd.2d	v0, v0, v2
    2fe8: 8b050f0b     	add	x11, x24, x5, lsl #3
    2fec: 3cac6b00     	str	q0, [x24, x12]
    2ff0: 91000aa6     	add	x6, x21, #2
    2ff4: d37df0c0     	lsl	x0, x6, #3
    2ff8: 3ce06a62     	ldr	q2, [x19, x0]
    2ffc: 8b0600a0     	add	x0, x5, x6
    3000: d37df000     	lsl	x0, x0, #3
    3004: 3ce06a60     	ldr	q0, [x19, x0]
    3008: 4edb1b23     	uzp1.2d	v3, v25, v27
    300c: 6e62de22     	fmul.2d	v2, v17, v2
    3010: 4e62d462     	fadd.2d	v2, v3, v2
    3014: 910042c0     	add	x0, x22, #16
    3018: 3cb76802     	str	q2, [x0, x23]
    301c: 4edb5b3b     	uzp2.2d	v27, v25, v27
    3020: 6e60de20     	fmul.2d	v0, v17, v0
    3024: 4e60d77b     	fadd.2d	v27, v27, v0
    3028: 91004300     	add	x0, x24, #16
    302c: 3cac681b     	str	q27, [x0, x12]
    3030: 910012bb     	add	x27, x21, #4
    3034: d37df360     	lsl	x0, x27, #3
    3038: 3ce06a60     	ldr	q0, [x19, x0]
    303c: 8b1b00a0     	add	x0, x5, x27
    3040: d37df000     	lsl	x0, x0, #3
    3044: 3ce06a7b     	ldr	q27, [x19, x0]
    3048: 4edf1ba2     	uzp1.2d	v2, v29, v31
    304c: 6e60de20     	fmul.2d	v0, v17, v0
    3050: 4e60d440     	fadd.2d	v0, v2, v0
    3054: 910082c0     	add	x0, x22, #32
    3058: 3cb76800     	str	q0, [x0, x23]
    305c: 4edf5bbd     	uzp2.2d	v29, v29, v31
    3060: 6e7bde3f     	fmul.2d	v31, v17, v27
    3064: 4e7fd7bd     	fadd.2d	v29, v29, v31
    3068: 91008300     	add	x0, x24, #32
    306c: 3cac681d     	str	q29, [x0, x12]
    3070: 8b150120     	add	x0, x9, x21
    3074: d37df000     	lsl	x0, x0, #3
    3078: 3ce06a7f     	ldr	q31, [x19, x0]
    307c: 9b1454a0     	madd	x0, x5, x20, x21
    3080: d37df000     	lsl	x0, x0, #3
    3084: 3ce06a7d     	ldr	q29, [x19, x0]
    3088: 4ed81ac0     	uzp1.2d	v0, v22, v24
    308c: 6e7fde3f     	fmul.2d	v31, v17, v31
    3090: 4e7fd41f     	fadd.2d	v31, v0, v31
    3094: 8b050d75     	add	x21, x11, x5, lsl #3
    3098: 3cac697f     	str	q31, [x11, x12]
    309c: 4ed85adf     	uzp2.2d	v31, v22, v24
    30a0: 6e7dde20     	fmul.2d	v0, v17, v29
    30a4: 4e60d7ff     	fadd.2d	v31, v31, v0
    30a8: 3cac6abf     	str	q31, [x21, x12]
    30ac: 8b060120     	add	x0, x9, x6
    30b0: d37df000     	lsl	x0, x0, #3
    30b4: 3ce06a60     	ldr	q0, [x19, x0]
    30b8: 9b1418a0     	madd	x0, x5, x20, x6
    30bc: d37df000     	lsl	x0, x0, #3
    30c0: 3ce06a7f     	ldr	q31, [x19, x0]
    30c4: 4edc1b42     	uzp1.2d	v2, v26, v28
    30c8: 6e60de20     	fmul.2d	v0, v17, v0
    30cc: 4e60d440     	fadd.2d	v0, v2, v0
    30d0: 91004160     	add	x0, x11, #16
    30d4: 3cac6800     	str	q0, [x0, x12]
    30d8: 4edc5b40     	uzp2.2d	v0, v26, v28
    30dc: 6e7fde22     	fmul.2d	v2, v17, v31
    30e0: 4e62d400     	fadd.2d	v0, v0, v2
    30e4: 910042a0     	add	x0, x21, #16
    30e8: 3cac6800     	str	q0, [x0, x12]
    30ec: 8b1b0120     	add	x0, x9, x27
    30f0: d37df000     	lsl	x0, x0, #3
    30f4: 3ce06a62     	ldr	q2, [x19, x0]
    30f8: 9b146ca0     	madd	x0, x5, x20, x27
    30fc: d37df000     	lsl	x0, x0, #3
    3100: 3ce06a60     	ldr	q0, [x19, x0]
    3104: 4ec11bc3     	uzp1.2d	v3, v30, v1
    3108: 6e62de22     	fmul.2d	v2, v17, v2
    310c: 4e62d462     	fadd.2d	v2, v3, v2
    3110: 91008160     	add	x0, x11, #32
    3114: 3cac6802     	str	q2, [x0, x12]
    3118: 4ec15bc1     	uzp2.2d	v1, v30, v1
    311c: 6e60de20     	fmul.2d	v0, v17, v0
    3120: 4e60d420     	fadd.2d	v0, v1, v0
    3124: 910082a0     	add	x0, x21, #32
    3128: 3cac6800     	str	q0, [x0, x12]
    312c: 910010e7     	add	x7, x7, #4
    3130: eb0200ff     	cmp	x7, x2
    3134: 54ff9623     	b.lo	0x23f8 <_mech_compact_f64_products_packed_epilogue_rows+0x78>
    3138: 912043ff     	add	sp, sp, #2064
    313c: 6cc127e8     	ldp	d8, d9, [sp], #16
    3140: a8c153f3     	ldp	x19, x20, [sp], #16
    3144: a8c15bf5     	ldp	x21, x22, [sp], #16
    3148: a8c163f7     	ldp	x23, x24, [sp], #16
    314c: a8c16bf9     	ldp	x25, x26, [sp], #16
    3150: a8c173fb     	ldp	x27, x28, [sp], #16
    3154: a8c17bfd     	ldp	x29, x30, [sp], #16
    3158: d65f0fff     	retab
		...
