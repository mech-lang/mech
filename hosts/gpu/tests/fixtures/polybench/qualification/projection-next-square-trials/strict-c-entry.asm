
/private/tmp/mech-polybench-optimization/rebuilt-c/gramschmidt:	file format mach-o arm64

Disassembly of section __TEXT,__text:

00000001000025f4 <_kernel_gramschmidt>:
1000025f4: d102c3ff    	sub	sp, sp, #176
1000025f8: 6d0423e9    	stp	d9, d8, [sp, #64]
1000025fc: a9056ffc    	stp	x28, x27, [sp, #80]
100002600: a90667fa    	stp	x26, x25, [sp, #96]
100002604: a9075ff8    	stp	x24, x23, [sp, #112]
100002608: a90857f6    	stp	x22, x21, [sp, #128]
10000260c: a9094ff4    	stp	x20, x19, [sp, #144]
100002610: a90a7bfd    	stp	x29, x30, [sp, #160]
100002614: d2800008    	mov	x8, #0
100002618: 52825809    	mov	w9, #4800
10000261c: 8b090010    	add	x16, x0, x9
100002620: 9100202a    	add	x10, x1, #8
100002624: 5280002b    	mov	w11, #1
100002628: 528003b1    	mov	w17, #29
10000262c: 52801f16    	mov	w22, #248
100002630: 52801e17    	mov	w23, #240
100002634: 52823b18    	mov	w24, #4568
100002638: 2f00e400    	movi	d0, #0000000000000000
10000263c: 6f00e401    	movi.2d	v1, #0000000000000000
100002640: aa0103e3    	mov	x3, x1
100002644: aa0003e4    	mov	x4, x0
100002648: 528003a5    	mov	w5, #29
10000264c: a90087f0    	stp	x16, x1, [sp, #8]
100002650: 14000009    	b	0x100002674 <_kernel_gramschmidt+0x80>
100002654: 91000508    	add	x8, x8, #1
100002658: 9100056b    	add	x11, x11, #1
10000265c: d10004a5    	sub	x5, x5, #1
100002660: 91002084    	add	x4, x4, #8
100002664: 9103e14a    	add	x10, x10, #248
100002668: 9103c063    	add	x3, x3, #240
10000266c: f100791f    	cmp	x8, #30
100002670: 54004e40    	b.eq	0x100003038 <_kernel_gramschmidt+0xa44>
100002674: 9b170514    	madd	x20, x8, x23, x1
100002678: d37df106    	lsl	x6, x8, #3
10000267c: 8b060015    	add	x21, x0, x6
100002680: 8b060047    	add	x7, x2, x6
100002684: fd4002a2    	ldr	d2, [x21]
100002688: 1e620842    	fmul	d2, d2, d2
10000268c: 1e602842    	fadd	d2, d2, d0
100002690: fd407aa3    	ldr	d3, [x21, #240]
100002694: 1e630863    	fmul	d3, d3, d3
100002698: 1e632842    	fadd	d2, d2, d3
10000269c: fd40f2a3    	ldr	d3, [x21, #480]
1000026a0: 1e630863    	fmul	d3, d3, d3
1000026a4: 1e632842    	fadd	d2, d2, d3
1000026a8: fd416aa3    	ldr	d3, [x21, #720]
1000026ac: 1e630863    	fmul	d3, d3, d3
1000026b0: 1e632842    	fadd	d2, d2, d3
1000026b4: fd41e2a3    	ldr	d3, [x21, #960]
1000026b8: 1e630863    	fmul	d3, d3, d3
1000026bc: 1e632842    	fadd	d2, d2, d3
1000026c0: fd425aa3    	ldr	d3, [x21, #1200]
1000026c4: 1e630863    	fmul	d3, d3, d3
1000026c8: 1e632842    	fadd	d2, d2, d3
1000026cc: fd42d2a3    	ldr	d3, [x21, #1440]
1000026d0: 1e630863    	fmul	d3, d3, d3
1000026d4: 1e632842    	fadd	d2, d2, d3
1000026d8: fd434aa3    	ldr	d3, [x21, #1680]
1000026dc: 1e630863    	fmul	d3, d3, d3
1000026e0: 1e632842    	fadd	d2, d2, d3
1000026e4: fd43c2a3    	ldr	d3, [x21, #1920]
1000026e8: 1e630863    	fmul	d3, d3, d3
1000026ec: 1e632842    	fadd	d2, d2, d3
1000026f0: fd443aa3    	ldr	d3, [x21, #2160]
1000026f4: 1e630863    	fmul	d3, d3, d3
1000026f8: 1e632842    	fadd	d2, d2, d3
1000026fc: fd44b2a3    	ldr	d3, [x21, #2400]
100002700: 1e630863    	fmul	d3, d3, d3
100002704: 1e632842    	fadd	d2, d2, d3
100002708: fd452aa3    	ldr	d3, [x21, #2640]
10000270c: 1e630863    	fmul	d3, d3, d3
100002710: 1e632842    	fadd	d2, d2, d3
100002714: fd45a2a3    	ldr	d3, [x21, #2880]
100002718: 1e630863    	fmul	d3, d3, d3
10000271c: 1e632842    	fadd	d2, d2, d3
100002720: fd461aa3    	ldr	d3, [x21, #3120]
100002724: 1e630863    	fmul	d3, d3, d3
100002728: 1e632842    	fadd	d2, d2, d3
10000272c: fd4692a3    	ldr	d3, [x21, #3360]
100002730: 1e630863    	fmul	d3, d3, d3
100002734: 1e632842    	fadd	d2, d2, d3
100002738: fd470aa3    	ldr	d3, [x21, #3600]
10000273c: 1e630863    	fmul	d3, d3, d3
100002740: 1e632842    	fadd	d2, d2, d3
100002744: fd4782a3    	ldr	d3, [x21, #3840]
100002748: 1e630863    	fmul	d3, d3, d3
10000274c: 1e632842    	fadd	d2, d2, d3
100002750: fd47faa3    	ldr	d3, [x21, #4080]
100002754: 1e630863    	fmul	d3, d3, d3
100002758: 1e632842    	fadd	d2, d2, d3
10000275c: fd4872a3    	ldr	d3, [x21, #4320]
100002760: 1e630863    	fmul	d3, d3, d3
100002764: 1e632842    	fadd	d2, d2, d3
100002768: fd48eaa3    	ldr	d3, [x21, #4560]
10000276c: 1e630863    	fmul	d3, d3, d3
100002770: 1e632842    	fadd	d2, d2, d3
100002774: 1e61c042    	fsqrt	d2, d2
100002778: fc266a82    	str	d2, [x20, x6]
10000277c: fd4002a3    	ldr	d3, [x21]
100002780: 1e621862    	fdiv	d2, d3, d2
100002784: fd0000e2    	str	d2, [x7]
100002788: fd407aa2    	ldr	d2, [x21, #240]
10000278c: fc666a83    	ldr	d3, [x20, x6]
100002790: 1e631842    	fdiv	d2, d2, d3
100002794: fd0078e2    	str	d2, [x7, #240]
100002798: fd40f2a2    	ldr	d2, [x21, #480]
10000279c: fc666a83    	ldr	d3, [x20, x6]
1000027a0: 1e631842    	fdiv	d2, d2, d3
1000027a4: fd00f0e2    	str	d2, [x7, #480]
1000027a8: fc666a82    	ldr	d2, [x20, x6]
1000027ac: fd416aa3    	ldr	d3, [x21, #720]
1000027b0: 1e621862    	fdiv	d2, d3, d2
1000027b4: fd0168e2    	str	d2, [x7, #720]
1000027b8: fd41e2a2    	ldr	d2, [x21, #960]
1000027bc: fc666a83    	ldr	d3, [x20, x6]
1000027c0: 1e631842    	fdiv	d2, d2, d3
1000027c4: fd01e0e2    	str	d2, [x7, #960]
1000027c8: fd425aa2    	ldr	d2, [x21, #1200]
1000027cc: fc666a83    	ldr	d3, [x20, x6]
1000027d0: 1e631842    	fdiv	d2, d2, d3
1000027d4: fd0258e2    	str	d2, [x7, #1200]
1000027d8: fd42d2a2    	ldr	d2, [x21, #1440]
1000027dc: fc666a83    	ldr	d3, [x20, x6]
1000027e0: 1e631842    	fdiv	d2, d2, d3
1000027e4: fd02d0e2    	str	d2, [x7, #1440]
1000027e8: fd434aa2    	ldr	d2, [x21, #1680]
1000027ec: fc666a83    	ldr	d3, [x20, x6]
1000027f0: 1e631842    	fdiv	d2, d2, d3
1000027f4: fd0348e2    	str	d2, [x7, #1680]
1000027f8: fd43c2a2    	ldr	d2, [x21, #1920]
1000027fc: fc666a83    	ldr	d3, [x20, x6]
100002800: 1e631842    	fdiv	d2, d2, d3
100002804: fd03c0e2    	str	d2, [x7, #1920]
100002808: fc666a82    	ldr	d2, [x20, x6]
10000280c: fd443aa3    	ldr	d3, [x21, #2160]
100002810: 1e621862    	fdiv	d2, d3, d2
100002814: fd0438e2    	str	d2, [x7, #2160]
100002818: fd44b2a2    	ldr	d2, [x21, #2400]
10000281c: fc666a83    	ldr	d3, [x20, x6]
100002820: 1e631842    	fdiv	d2, d2, d3
100002824: fd04b0e2    	str	d2, [x7, #2400]
100002828: fd452aa2    	ldr	d2, [x21, #2640]
10000282c: fc666a83    	ldr	d3, [x20, x6]
100002830: 1e631842    	fdiv	d2, d2, d3
100002834: fd0528e2    	str	d2, [x7, #2640]
100002838: fd45a2a2    	ldr	d2, [x21, #2880]
10000283c: fc666a83    	ldr	d3, [x20, x6]
100002840: 1e631842    	fdiv	d2, d2, d3
100002844: fd05a0e2    	str	d2, [x7, #2880]
100002848: fd461aa2    	ldr	d2, [x21, #3120]
10000284c: fc666a83    	ldr	d3, [x20, x6]
100002850: 1e631842    	fdiv	d2, d2, d3
100002854: fd0618e2    	str	d2, [x7, #3120]
100002858: fd4692a2    	ldr	d2, [x21, #3360]
10000285c: fc666a83    	ldr	d3, [x20, x6]
100002860: 1e631842    	fdiv	d2, d2, d3
100002864: fd0690e2    	str	d2, [x7, #3360]
100002868: fc666a82    	ldr	d2, [x20, x6]
10000286c: fd470aa3    	ldr	d3, [x21, #3600]
100002870: 1e621862    	fdiv	d2, d3, d2
100002874: fd0708e2    	str	d2, [x7, #3600]
100002878: fd4782a2    	ldr	d2, [x21, #3840]
10000287c: fc666a83    	ldr	d3, [x20, x6]
100002880: 1e631842    	fdiv	d2, d2, d3
100002884: fd0780e2    	str	d2, [x7, #3840]
100002888: fd47faa2    	ldr	d2, [x21, #4080]
10000288c: fc666a83    	ldr	d3, [x20, x6]
100002890: 1e631842    	fdiv	d2, d2, d3
100002894: fd07f8e2    	str	d2, [x7, #4080]
100002898: fd4872a2    	ldr	d2, [x21, #4320]
10000289c: fc666a83    	ldr	d3, [x20, x6]
1000028a0: 1e631842    	fdiv	d2, d2, d3
1000028a4: fd0870e2    	str	d2, [x7, #4320]
1000028a8: fd48eaa2    	ldr	d2, [x21, #4560]
1000028ac: fc666a83    	ldr	d3, [x20, x6]
1000028b0: 1e631842    	fdiv	d2, d2, d3
1000028b4: fd08e8e2    	str	d2, [x7, #4560]
1000028b8: f100711f    	cmp	x8, #28
1000028bc: 54ffecc8    	b.hi	0x100002654 <_kernel_gramschmidt+0x60>
1000028c0: cb080233    	sub	x19, x17, x8
1000028c4: aa0b03ed    	mov	x13, x11
1000028c8: f1000a7f    	cmp	x19, #2
1000028cc: 54001f23    	b.lo	0x100002cb0 <_kernel_gramschmidt+0x6bc>
1000028d0: 9b160509    	madd	x9, x8, x22, x1
1000028d4: 9100212d    	add	x13, x9, #8
1000028d8: 9103c28e    	add	x14, x20, #240
1000028dc: 910022af    	add	x15, x21, #8
1000028e0: 8b1800e9    	add	x9, x7, x24
1000028e4: eb0901bf    	cmp	x13, x9
1000028e8: fa4e30e2    	ccmp	x7, x14, #2, lo
1000028ec: 1a9f27ec    	cset	w12, lo
1000028f0: eb0901ff    	cmp	x15, x9
1000028f4: fa5030e2    	ccmp	x7, x16, #2, lo
1000028f8: 1a9f27e9    	cset	w9, lo
1000028fc: eb0e01ff    	cmp	x15, x14
100002900: fa5031a2    	ccmp	x13, x16, #2, lo
100002904: aa0b03ed    	mov	x13, x11
100002908: 54001d43    	b.lo	0x100002cb0 <_kernel_gramschmidt+0x6bc>
10000290c: aa0b03ed    	mov	x13, x11
100002910: 37001d0c    	tbnz	w12, #0, 0x100002cb0 <_kernel_gramschmidt+0x6bc>
100002914: aa0b03ed    	mov	x13, x11
100002918: 37001cc9    	tbnz	w9, #0, 0x100002cb0 <_kernel_gramschmidt+0x6bc>
10000291c: d2800014    	mov	x20, #0
100002920: a90297f3    	stp	x19, x5, [sp, #40]
100002924: 927ff8b5    	and	x21, x5, #0xfffffffffffffffe
100002928: 927ffa6c    	and	x12, x19, #0xfffffffffffffffe
10000292c: 8b080c49    	add	x9, x2, x8, lsl #3
100002930: 4d40cd23    	ld1r.2d	{ v3 }, [x9]
100002934: 9103c0e9    	add	x9, x7, #240
100002938: 4d40cd24    	ld1r.2d	{ v4 }, [x9]
10000293c: 910780e9    	add	x9, x7, #480
100002940: 4d40cd25    	ld1r.2d	{ v5 }, [x9]
100002944: 910b40e9    	add	x9, x7, #720
100002948: 4d40cd26    	ld1r.2d	{ v6 }, [x9]
10000294c: 910f00e9    	add	x9, x7, #960
100002950: 4d40cd27    	ld1r.2d	{ v7 }, [x9]
100002954: 9112c0e9    	add	x9, x7, #1200
100002958: 4d40cd30    	ld1r.2d	{ v16 }, [x9]
10000295c: 911680e9    	add	x9, x7, #1440
100002960: 4d40cd31    	ld1r.2d	{ v17 }, [x9]
100002964: 911a40e9    	add	x9, x7, #1680
100002968: 4d40cd32    	ld1r.2d	{ v18 }, [x9]
10000296c: 911e00e9    	add	x9, x7, #1920
100002970: 4d40cd33    	ld1r.2d	{ v19 }, [x9]
100002974: 9121c0e9    	add	x9, x7, #2160
100002978: 4d40cd34    	ld1r.2d	{ v20 }, [x9]
10000297c: 912580e9    	add	x9, x7, #2400
100002980: 4d40cd35    	ld1r.2d	{ v21 }, [x9]
100002984: 912940e9    	add	x9, x7, #2640
100002988: 4d40cd36    	ld1r.2d	{ v22 }, [x9]
10000298c: 912d00e9    	add	x9, x7, #2880
100002990: 4d40cd37    	ld1r.2d	{ v23 }, [x9]
100002994: 9130c0e9    	add	x9, x7, #3120
100002998: 4d40cd38    	ld1r.2d	{ v24 }, [x9]
10000299c: 913480e9    	add	x9, x7, #3360
1000029a0: 4d40cd39    	ld1r.2d	{ v25 }, [x9]
1000029a4: 913840e9    	add	x9, x7, #3600
1000029a8: 4d40cd3a    	ld1r.2d	{ v26 }, [x9]
1000029ac: 913c00e9    	add	x9, x7, #3840
1000029b0: 4d40cd3b    	ld1r.2d	{ v27 }, [x9]
1000029b4: 913fc0e9    	add	x9, x7, #4080
1000029b8: 4d40cd3c    	ld1r.2d	{ v28 }, [x9]
1000029bc: 52821c09    	mov	w9, #4320
1000029c0: 8b0900e9    	add	x9, x7, x9
1000029c4: 4d40cd3d    	ld1r.2d	{ v29 }, [x9]
1000029c8: f9001feb    	str	x11, [sp, #56]
1000029cc: 8b0c0169    	add	x9, x11, x12
1000029d0: a901b3e9    	stp	x9, x12, [sp, #24]
1000029d4: 52821d0b    	mov	w11, #4328
1000029d8: 52823b05    	mov	w5, #4568
1000029dc: 8b140098    	add	x24, x4, x20
1000029e0: 3cc0831e    	ldur	q30, [x24, #8]
1000029e4: 6e7edc7e    	fmul.2d	v30, v3, v30
1000029e8: 4e61d7de    	fadd.2d	v30, v30, v1
1000029ec: 3ccf831f    	ldur	q31, [x24, #248]
1000029f0: 6e7fdc9f    	fmul.2d	v31, v4, v31
1000029f4: 4e7fd7de    	fadd.2d	v30, v30, v31
1000029f8: 9107a309    	add	x9, x24, #488
1000029fc: 3dc0013f    	ldr	q31, [x9]
100002a00: 6e7fdcbf    	fmul.2d	v31, v5, v31
100002a04: 910b6301    	add	x1, x24, #728
100002a08: 3dc00028    	ldr	q8, [x1]
100002a0c: 4e7fd7de    	fadd.2d	v30, v30, v31
100002a10: 6e68dcdf    	fmul.2d	v31, v6, v8
100002a14: 4e7fd7de    	fadd.2d	v30, v30, v31
100002a18: 910f2317    	add	x23, x24, #968
100002a1c: 3dc002ff    	ldr	q31, [x23]
100002a20: 6e7fdcff    	fmul.2d	v31, v7, v31
100002a24: 4e7fd7de    	fadd.2d	v30, v30, v31
100002a28: 9112e316    	add	x22, x24, #1208
100002a2c: 3dc002df    	ldr	q31, [x22]
100002a30: 6e7fde1f    	fmul.2d	v31, v16, v31
100002a34: 9116a311    	add	x17, x24, #1448
100002a38: 3dc00228    	ldr	q8, [x17]
100002a3c: 4e7fd7de    	fadd.2d	v30, v30, v31
100002a40: 6e68de3f    	fmul.2d	v31, v17, v8
100002a44: 4e7fd7de    	fadd.2d	v30, v30, v31
100002a48: 911a630f    	add	x15, x24, #1688
100002a4c: 3dc001ff    	ldr	q31, [x15]
100002a50: 6e7fde5f    	fmul.2d	v31, v18, v31
100002a54: 4e7fd7de    	fadd.2d	v30, v30, v31
100002a58: 911e2313    	add	x19, x24, #1928
100002a5c: 3dc0027f    	ldr	q31, [x19]
100002a60: 6e7fde7f    	fmul.2d	v31, v19, v31
100002a64: 9121e30d    	add	x13, x24, #2168
100002a68: 3dc001a8    	ldr	q8, [x13]
100002a6c: 4e7fd7de    	fadd.2d	v30, v30, v31
100002a70: 6e68de9f    	fmul.2d	v31, v20, v8
100002a74: 4e7fd7de    	fadd.2d	v30, v30, v31
100002a78: 9125a31e    	add	x30, x24, #2408
100002a7c: 3dc003df    	ldr	q31, [x30]
100002a80: 6e7fdebf    	fmul.2d	v31, v21, v31
100002a84: 4e7fd7de    	fadd.2d	v30, v30, v31
100002a88: 9129631b    	add	x27, x24, #2648
100002a8c: 3dc0037f    	ldr	q31, [x27]
100002a90: 6e7fdedf    	fmul.2d	v31, v22, v31
100002a94: 912d230c    	add	x12, x24, #2888
100002a98: 3dc00188    	ldr	q8, [x12]
100002a9c: 4e7fd7de    	fadd.2d	v30, v30, v31
100002aa0: 6e68deff    	fmul.2d	v31, v23, v8
100002aa4: 4e7fd7de    	fadd.2d	v30, v30, v31
100002aa8: 9130e30e    	add	x14, x24, #3128
100002aac: 3dc001df    	ldr	q31, [x14]
100002ab0: 6e7fdf1f    	fmul.2d	v31, v24, v31
100002ab4: 4e7fd7de    	fadd.2d	v30, v30, v31
100002ab8: 9134a310    	add	x16, x24, #3368
100002abc: 3dc0021f    	ldr	q31, [x16]
100002ac0: 6e7fdf3f    	fmul.2d	v31, v25, v31
100002ac4: 9138631a    	add	x26, x24, #3608
100002ac8: 3dc00348    	ldr	q8, [x26]
100002acc: 4e7fd7de    	fadd.2d	v30, v30, v31
100002ad0: 6e68df5f    	fmul.2d	v31, v26, v8
100002ad4: 4e7fd7de    	fadd.2d	v30, v30, v31
100002ad8: 913c2319    	add	x25, x24, #3848
100002adc: 3dc0033f    	ldr	q31, [x25]
100002ae0: 3cb4695e    	str	q30, [x10, x20]
100002ae4: 6e7fdf7f    	fmul.2d	v31, v27, v31
100002ae8: 4e7fd7de    	fadd.2d	v30, v30, v31
100002aec: 913fe31c    	add	x28, x24, #4088
100002af0: 3dc0039f    	ldr	q31, [x28]
100002af4: 3cb4695e    	str	q30, [x10, x20]
100002af8: 6e7fdf9f    	fmul.2d	v31, v28, v31
100002afc: 4e7fd7de    	fadd.2d	v30, v30, v31
100002b00: 3ceb6b1f    	ldr	q31, [x24, x11]
100002b04: 3cb4695e    	str	q30, [x10, x20]
100002b08: 6e7fdfbf    	fmul.2d	v31, v29, v31
100002b0c: 4e7fd7de    	fadd.2d	v30, v30, v31
100002b10: 3ce56b1f    	ldr	q31, [x24, x5]
100002b14: 3cb4695e    	str	q30, [x10, x20]
100002b18: 4fc293ff    	fmul.2d	v31, v31, v2[0]
100002b1c: 4e7fd7de    	fadd.2d	v30, v30, v31
100002b20: 3cb4695e    	str	q30, [x10, x20]
100002b24: 3cc0831f    	ldur	q31, [x24, #8]
100002b28: 6e7edc68    	fmul.2d	v8, v3, v30
100002b2c: 4ee8d7ff    	fsub.2d	v31, v31, v8
100002b30: 3c80831f    	stur	q31, [x24, #8]
100002b34: 3ccf831f    	ldur	q31, [x24, #248]
100002b38: 6e7edc88    	fmul.2d	v8, v4, v30
100002b3c: 4ee8d7ff    	fsub.2d	v31, v31, v8
100002b40: 3c8f831f    	stur	q31, [x24, #248]
100002b44: 3dc0013f    	ldr	q31, [x9]
100002b48: 3dc00028    	ldr	q8, [x1]
100002b4c: 6e7edca9    	fmul.2d	v9, v5, v30
100002b50: 4ee9d7ff    	fsub.2d	v31, v31, v9
100002b54: 6e7edcc9    	fmul.2d	v9, v6, v30
100002b58: 3d80013f    	str	q31, [x9]
100002b5c: 4ee9d51f    	fsub.2d	v31, v8, v9
100002b60: 3d80003f    	str	q31, [x1]
100002b64: 3dc002ff    	ldr	q31, [x23]
100002b68: 6e7edce8    	fmul.2d	v8, v7, v30
100002b6c: 4ee8d7ff    	fsub.2d	v31, v31, v8
100002b70: 3d8002ff    	str	q31, [x23]
100002b74: 3dc002df    	ldr	q31, [x22]
100002b78: 3dc00228    	ldr	q8, [x17]
100002b7c: 6e7ede09    	fmul.2d	v9, v16, v30
100002b80: 4ee9d7ff    	fsub.2d	v31, v31, v9
100002b84: 6e7ede29    	fmul.2d	v9, v17, v30
100002b88: 3d8002df    	str	q31, [x22]
100002b8c: 4ee9d51f    	fsub.2d	v31, v8, v9
100002b90: 3d80023f    	str	q31, [x17]
100002b94: 3dc001ff    	ldr	q31, [x15]
100002b98: 6e7ede5e    	fmul.2d	v30, v18, v30
100002b9c: 4efed7fe    	fsub.2d	v30, v31, v30
100002ba0: 3d8001fe    	str	q30, [x15]
100002ba4: 3dc0027e    	ldr	q30, [x19]
100002ba8: 3cf4695f    	ldr	q31, [x10, x20]
100002bac: 6e7fde68    	fmul.2d	v8, v19, v31
100002bb0: 4ee8d7de    	fsub.2d	v30, v30, v8
100002bb4: 3d80027e    	str	q30, [x19]
100002bb8: 3dc001be    	ldr	q30, [x13]
100002bbc: 6e7fde9f    	fmul.2d	v31, v20, v31
100002bc0: 4effd7de    	fsub.2d	v30, v30, v31
100002bc4: 3cf4695f    	ldr	q31, [x10, x20]
100002bc8: 3d8001be    	str	q30, [x13]
100002bcc: 3dc003de    	ldr	q30, [x30]
100002bd0: 6e7fdea8    	fmul.2d	v8, v21, v31
100002bd4: 4ee8d7de    	fsub.2d	v30, v30, v8
100002bd8: 3dc00368    	ldr	q8, [x27]
100002bdc: 6e7fdedf    	fmul.2d	v31, v22, v31
100002be0: 3d8003de    	str	q30, [x30]
100002be4: 4effd51e    	fsub.2d	v30, v8, v31
100002be8: 3dc0019f    	ldr	q31, [x12]
100002bec: 3cf46948    	ldr	q8, [x10, x20]
100002bf0: 6e68dee9    	fmul.2d	v9, v23, v8
100002bf4: 3d80037e    	str	q30, [x27]
100002bf8: 4ee9d7fe    	fsub.2d	v30, v31, v9
100002bfc: 3d80019e    	str	q30, [x12]
100002c00: 3dc001de    	ldr	q30, [x14]
100002c04: 6e68df1f    	fmul.2d	v31, v24, v8
100002c08: 4effd7de    	fsub.2d	v30, v30, v31
100002c0c: 3d8001de    	str	q30, [x14]
100002c10: 3dc0021e    	ldr	q30, [x16]
100002c14: 3cf4695f    	ldr	q31, [x10, x20]
100002c18: 6e7fdf28    	fmul.2d	v8, v25, v31
100002c1c: 4ee8d7de    	fsub.2d	v30, v30, v8
100002c20: 3d80021e    	str	q30, [x16]
100002c24: 3dc0035e    	ldr	q30, [x26]
100002c28: 6e7fdf5f    	fmul.2d	v31, v26, v31
100002c2c: 4effd7de    	fsub.2d	v30, v30, v31
100002c30: 3cf4695f    	ldr	q31, [x10, x20]
100002c34: 3d80035e    	str	q30, [x26]
100002c38: 3dc0033e    	ldr	q30, [x25]
100002c3c: 6e7fdf68    	fmul.2d	v8, v27, v31
100002c40: 4ee8d7de    	fsub.2d	v30, v30, v8
100002c44: 3dc00388    	ldr	q8, [x28]
100002c48: 6e7fdf9f    	fmul.2d	v31, v28, v31
100002c4c: 3d80033e    	str	q30, [x25]
100002c50: 4effd51e    	fsub.2d	v30, v8, v31
100002c54: 3ceb6b1f    	ldr	q31, [x24, x11]
100002c58: 3cf46948    	ldr	q8, [x10, x20]
100002c5c: 3d80039e    	str	q30, [x28]
100002c60: 6e68dfbe    	fmul.2d	v30, v29, v8
100002c64: 4efed7fe    	fsub.2d	v30, v31, v30
100002c68: 3ce56b1f    	ldr	q31, [x24, x5]
100002c6c: 3cab6b1e    	str	q30, [x24, x11]
100002c70: 4fc2911e    	fmul.2d	v30, v8, v2[0]
100002c74: 4efed7fe    	fsub.2d	v30, v31, v30
100002c78: 3ca56b1e    	str	q30, [x24, x5]
100002c7c: 52823b18    	mov	w24, #4568
100002c80: 91004294    	add	x20, x20, #16
100002c84: f1000ab5    	subs	x21, x21, #2
100002c88: 54ffea81    	b.ne	0x1000029d8 <_kernel_gramschmidt+0x3e4>
100002c8c: a94227eb    	ldp	x11, x9, [sp, #32]
100002c90: eb0b013f    	cmp	x9, x11
100002c94: a94087f0    	ldp	x16, x1, [sp, #8]
100002c98: 528003b1    	mov	w17, #29
100002c9c: 52801f16    	mov	w22, #248
100002ca0: 52801e17    	mov	w23, #240
100002ca4: a9432fe5    	ldp	x5, x11, [sp, #48]
100002ca8: f9400fed    	ldr	x13, [sp, #24]
100002cac: 54ffcd40    	b.eq	0x100002654 <_kernel_gramschmidt+0x60>
100002cb0: d37df1b3    	lsl	x19, x13, #3
100002cb4: f833687f    	str	xzr, [x3, x19]
100002cb8: fc666842    	ldr	d2, [x2, x6]
100002cbc: 8b130014    	add	x20, x0, x19
100002cc0: fd400283    	ldr	d3, [x20]
100002cc4: 1e630842    	fmul	d2, d2, d3
100002cc8: 1e602842    	fadd	d2, d2, d0
100002ccc: fc336862    	str	d2, [x3, x19]
100002cd0: fd4078e3    	ldr	d3, [x7, #240]
100002cd4: fd407a84    	ldr	d4, [x20, #240]
100002cd8: 1e640863    	fmul	d3, d3, d4
100002cdc: 1e632842    	fadd	d2, d2, d3
100002ce0: fc336862    	str	d2, [x3, x19]
100002ce4: fd40f0e3    	ldr	d3, [x7, #480]
100002ce8: fd40f284    	ldr	d4, [x20, #480]
100002cec: 1e640863    	fmul	d3, d3, d4
100002cf0: 1e632842    	fadd	d2, d2, d3
100002cf4: fc336862    	str	d2, [x3, x19]
100002cf8: fd4168e3    	ldr	d3, [x7, #720]
100002cfc: fd416a84    	ldr	d4, [x20, #720]
100002d00: 1e640863    	fmul	d3, d3, d4
100002d04: 1e632842    	fadd	d2, d2, d3
100002d08: fc336862    	str	d2, [x3, x19]
100002d0c: fd41e0e3    	ldr	d3, [x7, #960]
100002d10: fd41e284    	ldr	d4, [x20, #960]
100002d14: 1e640863    	fmul	d3, d3, d4
100002d18: 1e632842    	fadd	d2, d2, d3
100002d1c: fc336862    	str	d2, [x3, x19]
100002d20: fd4258e3    	ldr	d3, [x7, #1200]
100002d24: fd425a84    	ldr	d4, [x20, #1200]
100002d28: 1e640863    	fmul	d3, d3, d4
100002d2c: 1e632842    	fadd	d2, d2, d3
100002d30: fc336862    	str	d2, [x3, x19]
100002d34: fd42d0e3    	ldr	d3, [x7, #1440]
100002d38: fd42d284    	ldr	d4, [x20, #1440]
100002d3c: 1e640863    	fmul	d3, d3, d4
100002d40: 1e632842    	fadd	d2, d2, d3
100002d44: fc336862    	str	d2, [x3, x19]
100002d48: fd4348e3    	ldr	d3, [x7, #1680]
100002d4c: fd434a84    	ldr	d4, [x20, #1680]
100002d50: 1e640863    	fmul	d3, d3, d4
100002d54: 1e632842    	fadd	d2, d2, d3
100002d58: fc336862    	str	d2, [x3, x19]
100002d5c: fd43c0e3    	ldr	d3, [x7, #1920]
100002d60: fd43c284    	ldr	d4, [x20, #1920]
100002d64: 1e640863    	fmul	d3, d3, d4
100002d68: 1e632842    	fadd	d2, d2, d3
100002d6c: fc336862    	str	d2, [x3, x19]
100002d70: fd4438e3    	ldr	d3, [x7, #2160]
100002d74: fd443a84    	ldr	d4, [x20, #2160]
100002d78: 1e640863    	fmul	d3, d3, d4
100002d7c: 1e632842    	fadd	d2, d2, d3
100002d80: fc336862    	str	d2, [x3, x19]
100002d84: fd44b0e3    	ldr	d3, [x7, #2400]
100002d88: fd44b284    	ldr	d4, [x20, #2400]
100002d8c: 1e640863    	fmul	d3, d3, d4
100002d90: 1e632842    	fadd	d2, d2, d3
100002d94: fc336862    	str	d2, [x3, x19]
100002d98: fd4528e3    	ldr	d3, [x7, #2640]
100002d9c: fd452a84    	ldr	d4, [x20, #2640]
100002da0: 1e640863    	fmul	d3, d3, d4
100002da4: 1e632842    	fadd	d2, d2, d3
100002da8: fc336862    	str	d2, [x3, x19]
100002dac: fd45a0e3    	ldr	d3, [x7, #2880]
100002db0: fd45a284    	ldr	d4, [x20, #2880]
100002db4: 1e640863    	fmul	d3, d3, d4
100002db8: 1e632842    	fadd	d2, d2, d3
100002dbc: fc336862    	str	d2, [x3, x19]
100002dc0: fd4618e3    	ldr	d3, [x7, #3120]
100002dc4: fd461a84    	ldr	d4, [x20, #3120]
100002dc8: 1e640863    	fmul	d3, d3, d4
100002dcc: 1e632842    	fadd	d2, d2, d3
100002dd0: fc336862    	str	d2, [x3, x19]
100002dd4: fd4690e3    	ldr	d3, [x7, #3360]
100002dd8: fd469284    	ldr	d4, [x20, #3360]
100002ddc: 1e640863    	fmul	d3, d3, d4
100002de0: 1e632842    	fadd	d2, d2, d3
100002de4: fc336862    	str	d2, [x3, x19]
100002de8: fd4708e3    	ldr	d3, [x7, #3600]
100002dec: fd470a84    	ldr	d4, [x20, #3600]
100002df0: 1e640863    	fmul	d3, d3, d4
100002df4: 1e632842    	fadd	d2, d2, d3
100002df8: fc336862    	str	d2, [x3, x19]
100002dfc: fd4780e3    	ldr	d3, [x7, #3840]
100002e00: fd478284    	ldr	d4, [x20, #3840]
100002e04: 1e640863    	fmul	d3, d3, d4
100002e08: 1e632842    	fadd	d2, d2, d3
100002e0c: fc336862    	str	d2, [x3, x19]
100002e10: fd47f8e3    	ldr	d3, [x7, #4080]
100002e14: fd47fa84    	ldr	d4, [x20, #4080]
100002e18: 1e640863    	fmul	d3, d3, d4
100002e1c: 1e632842    	fadd	d2, d2, d3
100002e20: fc336862    	str	d2, [x3, x19]
100002e24: fd4870e3    	ldr	d3, [x7, #4320]
100002e28: fd487284    	ldr	d4, [x20, #4320]
100002e2c: 1e640863    	fmul	d3, d3, d4
100002e30: 1e632842    	fadd	d2, d2, d3
100002e34: fc336862    	str	d2, [x3, x19]
100002e38: fd48e8e3    	ldr	d3, [x7, #4560]
100002e3c: fd48ea84    	ldr	d4, [x20, #4560]
100002e40: 1e640863    	fmul	d3, d3, d4
100002e44: 1e632842    	fadd	d2, d2, d3
100002e48: fc336862    	str	d2, [x3, x19]
100002e4c: fc666843    	ldr	d3, [x2, x6]
100002e50: fd400284    	ldr	d4, [x20]
100002e54: 1e620862    	fmul	d2, d3, d2
100002e58: 1e623882    	fsub	d2, d4, d2
100002e5c: fd000282    	str	d2, [x20]
100002e60: fc736862    	ldr	d2, [x3, x19]
100002e64: fd407a83    	ldr	d3, [x20, #240]
100002e68: fd4078e4    	ldr	d4, [x7, #240]
100002e6c: 1e620882    	fmul	d2, d4, d2
100002e70: 1e623862    	fsub	d2, d3, d2
100002e74: fd007a82    	str	d2, [x20, #240]
100002e78: fd40f282    	ldr	d2, [x20, #480]
100002e7c: fd40f0e3    	ldr	d3, [x7, #480]
100002e80: fc736864    	ldr	d4, [x3, x19]
100002e84: 1e640863    	fmul	d3, d3, d4
100002e88: 1e633842    	fsub	d2, d2, d3
100002e8c: fd00f282    	str	d2, [x20, #480]
100002e90: fd416a82    	ldr	d2, [x20, #720]
100002e94: fd4168e3    	ldr	d3, [x7, #720]
100002e98: fc736864    	ldr	d4, [x3, x19]
100002e9c: 1e640863    	fmul	d3, d3, d4
100002ea0: 1e633842    	fsub	d2, d2, d3
100002ea4: fd016a82    	str	d2, [x20, #720]
100002ea8: fd41e282    	ldr	d2, [x20, #960]
100002eac: fd41e0e3    	ldr	d3, [x7, #960]
100002eb0: fc736864    	ldr	d4, [x3, x19]
100002eb4: 1e640863    	fmul	d3, d3, d4
100002eb8: 1e633842    	fsub	d2, d2, d3
100002ebc: fd01e282    	str	d2, [x20, #960]
100002ec0: fd4258e2    	ldr	d2, [x7, #1200]
100002ec4: fc736863    	ldr	d3, [x3, x19]
100002ec8: 1e630842    	fmul	d2, d2, d3
100002ecc: fd425a83    	ldr	d3, [x20, #1200]
100002ed0: 1e623862    	fsub	d2, d3, d2
100002ed4: fd025a82    	str	d2, [x20, #1200]
100002ed8: fd42d0e2    	ldr	d2, [x7, #1440]
100002edc: fc736863    	ldr	d3, [x3, x19]
100002ee0: fd42d284    	ldr	d4, [x20, #1440]
100002ee4: 1e630842    	fmul	d2, d2, d3
100002ee8: 1e623882    	fsub	d2, d4, d2
100002eec: fd02d282    	str	d2, [x20, #1440]
100002ef0: fc736862    	ldr	d2, [x3, x19]
100002ef4: fd434a83    	ldr	d3, [x20, #1680]
100002ef8: fd4348e4    	ldr	d4, [x7, #1680]
100002efc: 1e620882    	fmul	d2, d4, d2
100002f00: 1e623862    	fsub	d2, d3, d2
100002f04: fd034a82    	str	d2, [x20, #1680]
100002f08: fd43c282    	ldr	d2, [x20, #1920]
100002f0c: fd43c0e3    	ldr	d3, [x7, #1920]
100002f10: fc736864    	ldr	d4, [x3, x19]
100002f14: 1e640863    	fmul	d3, d3, d4
100002f18: 1e633842    	fsub	d2, d2, d3
100002f1c: fd03c282    	str	d2, [x20, #1920]
100002f20: fd443a82    	ldr	d2, [x20, #2160]
100002f24: fd4438e3    	ldr	d3, [x7, #2160]
100002f28: fc736864    	ldr	d4, [x3, x19]
100002f2c: 1e640863    	fmul	d3, d3, d4
100002f30: 1e633842    	fsub	d2, d2, d3
100002f34: fd043a82    	str	d2, [x20, #2160]
100002f38: fd44b282    	ldr	d2, [x20, #2400]
100002f3c: fd44b0e3    	ldr	d3, [x7, #2400]
100002f40: fc736864    	ldr	d4, [x3, x19]
100002f44: 1e640863    	fmul	d3, d3, d4
100002f48: 1e633842    	fsub	d2, d2, d3
100002f4c: fd04b282    	str	d2, [x20, #2400]
100002f50: fd4528e2    	ldr	d2, [x7, #2640]
100002f54: fc736863    	ldr	d3, [x3, x19]
100002f58: 1e630842    	fmul	d2, d2, d3
100002f5c: fd452a83    	ldr	d3, [x20, #2640]
100002f60: 1e623862    	fsub	d2, d3, d2
100002f64: fd052a82    	str	d2, [x20, #2640]
100002f68: fd45a0e2    	ldr	d2, [x7, #2880]
100002f6c: fc736863    	ldr	d3, [x3, x19]
100002f70: fd45a284    	ldr	d4, [x20, #2880]
100002f74: 1e630842    	fmul	d2, d2, d3
100002f78: 1e623882    	fsub	d2, d4, d2
100002f7c: fd05a282    	str	d2, [x20, #2880]
100002f80: fc736862    	ldr	d2, [x3, x19]
100002f84: fd461a83    	ldr	d3, [x20, #3120]
100002f88: fd4618e4    	ldr	d4, [x7, #3120]
100002f8c: 1e620882    	fmul	d2, d4, d2
100002f90: 1e623862    	fsub	d2, d3, d2
100002f94: fd061a82    	str	d2, [x20, #3120]
100002f98: fd469282    	ldr	d2, [x20, #3360]
100002f9c: fd4690e3    	ldr	d3, [x7, #3360]
100002fa0: fc736864    	ldr	d4, [x3, x19]
100002fa4: 1e640863    	fmul	d3, d3, d4
100002fa8: 1e633842    	fsub	d2, d2, d3
100002fac: fd069282    	str	d2, [x20, #3360]
100002fb0: fd470a82    	ldr	d2, [x20, #3600]
100002fb4: fd4708e3    	ldr	d3, [x7, #3600]
100002fb8: fc736864    	ldr	d4, [x3, x19]
100002fbc: 1e640863    	fmul	d3, d3, d4
100002fc0: 1e633842    	fsub	d2, d2, d3
100002fc4: fd070a82    	str	d2, [x20, #3600]
100002fc8: fd478282    	ldr	d2, [x20, #3840]
100002fcc: fd4780e3    	ldr	d3, [x7, #3840]
100002fd0: fc736864    	ldr	d4, [x3, x19]
100002fd4: 1e640863    	fmul	d3, d3, d4
100002fd8: 1e633842    	fsub	d2, d2, d3
100002fdc: fd078282    	str	d2, [x20, #3840]
100002fe0: fd47f8e2    	ldr	d2, [x7, #4080]
100002fe4: fc736863    	ldr	d3, [x3, x19]
100002fe8: 1e630842    	fmul	d2, d2, d3
100002fec: fd47fa83    	ldr	d3, [x20, #4080]
100002ff0: 1e623862    	fsub	d2, d3, d2
100002ff4: fd07fa82    	str	d2, [x20, #4080]
100002ff8: fd4870e2    	ldr	d2, [x7, #4320]
100002ffc: fc736863    	ldr	d3, [x3, x19]
100003000: fd487284    	ldr	d4, [x20, #4320]
100003004: 1e630842    	fmul	d2, d2, d3
100003008: 1e623882    	fsub	d2, d4, d2
10000300c: fd087282    	str	d2, [x20, #4320]
100003010: fc736862    	ldr	d2, [x3, x19]
100003014: fd48ea83    	ldr	d3, [x20, #4560]
100003018: fd48e8e4    	ldr	d4, [x7, #4560]
10000301c: 1e620882    	fmul	d2, d4, d2
100003020: 1e623862    	fsub	d2, d3, d2
100003024: fd08ea82    	str	d2, [x20, #4560]
100003028: 91002273    	add	x19, x19, #8
10000302c: f103c27f    	cmp	x19, #240
100003030: 54ffe421    	b.ne	0x100002cb4 <_kernel_gramschmidt+0x6c0>
100003034: 17fffd88    	b	0x100002654 <_kernel_gramschmidt+0x60>
100003038: a94a7bfd    	ldp	x29, x30, [sp, #160]
10000303c: a9494ff4    	ldp	x20, x19, [sp, #144]
100003040: a94857f6    	ldp	x22, x21, [sp, #128]
100003044: a9475ff8    	ldp	x24, x23, [sp, #112]
100003048: a94667fa    	ldp	x26, x25, [sp, #96]
10000304c: a9456ffc    	ldp	x28, x27, [sp, #80]
100003050: 6d4423e9    	ldp	d9, d8, [sp, #64]
100003054: 9102c3ff    	add	sp, sp, #176
100003058: d65f03c0    	ret
