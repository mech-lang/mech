
/private/tmp/mech-polybench-optimization/current-selected-2mm-profile/2mm/strict-profile:	file format mach-o arm64

Disassembly of section __TEXT,__text:

0000000100003750 <_strict_products>:
100003750: 6dbe2beb    	stp	d11, d10, [sp, #-32]!
100003754: 6d0123e9    	stp	d9, d8, [sp, #16]
100003758: d2800008    	mov	x8, #0
10000375c: 91318049    	add	x9, x2, #3168
100003760: 5280160a    	mov	w10, #176
100003764: 2f00e402    	movi	d2, #0000000000000000
100003768: 5280120b    	mov	w11, #144
10000376c: 6f00e403    	movi.2d	v3, #0000000000000000
100003770: aa0003ec    	mov	x12, x0
100003774: 14000005    	b	0x100003788 <_strict_products+0x38>
100003778: 91000508    	add	x8, x8, #1
10000377c: 9102418c    	add	x12, x12, #144
100003780: f100411f    	cmp	x8, #16
100003784: 540020c0    	b.eq	0x100003b9c <_strict_products+0x44c>
100003788: 9b0a050d    	madd	x13, x8, x10, x1
10000378c: 9102c1ae    	add	x14, x13, #176
100003790: 9b0b010f    	madd	x15, x8, x11, x0
100003794: 910241f0    	add	x16, x15, #144
100003798: eb0901ff    	cmp	x15, x9
10000379c: fa423200    	ccmp	x16, x2, #0, lo
1000037a0: 1a9f97f1    	cset	w17, hi
1000037a4: eb1001bf    	cmp	x13, x16
1000037a8: fa4e31e2    	ccmp	x15, x14, #2, lo
1000037ac: d280000e    	mov	x14, #0
1000037b0: 7a402a20    	ccmp	w17, #0, #0, hs
1000037b4: 54001160    	b.eq	0x1000039e0 <_strict_products+0x290>
1000037b8: f82e699f    	str	xzr, [x12, x14]
1000037bc: fd4001a4    	ldr	d4, [x13]
1000037c0: 1e600884    	fmul	d4, d4, d0
1000037c4: 8b0e004f    	add	x15, x2, x14
1000037c8: fd4001e5    	ldr	d5, [x15]
1000037cc: 1e650884    	fmul	d4, d4, d5
1000037d0: 1e622884    	fadd	d4, d4, d2
1000037d4: fc2e6984    	str	d4, [x12, x14]
1000037d8: fd4005a5    	ldr	d5, [x13, #8]
1000037dc: 1e6008a5    	fmul	d5, d5, d0
1000037e0: fd4049e6    	ldr	d6, [x15, #144]
1000037e4: 1e6608a5    	fmul	d5, d5, d6
1000037e8: 1e652884    	fadd	d4, d4, d5
1000037ec: fc2e6984    	str	d4, [x12, x14]
1000037f0: fd4009a5    	ldr	d5, [x13, #16]
1000037f4: 1e6008a5    	fmul	d5, d5, d0
1000037f8: fd4091e6    	ldr	d6, [x15, #288]
1000037fc: 1e6608a5    	fmul	d5, d5, d6
100003800: 1e652884    	fadd	d4, d4, d5
100003804: fc2e6984    	str	d4, [x12, x14]
100003808: fd400da5    	ldr	d5, [x13, #24]
10000380c: 1e6008a5    	fmul	d5, d5, d0
100003810: fd40d9e6    	ldr	d6, [x15, #432]
100003814: 1e6608a5    	fmul	d5, d5, d6
100003818: 1e652884    	fadd	d4, d4, d5
10000381c: fc2e6984    	str	d4, [x12, x14]
100003820: fd4011a5    	ldr	d5, [x13, #32]
100003824: 1e6008a5    	fmul	d5, d5, d0
100003828: fd4121e6    	ldr	d6, [x15, #576]
10000382c: 1e6608a5    	fmul	d5, d5, d6
100003830: 1e652884    	fadd	d4, d4, d5
100003834: fc2e6984    	str	d4, [x12, x14]
100003838: fd4015a5    	ldr	d5, [x13, #40]
10000383c: 1e6008a5    	fmul	d5, d5, d0
100003840: fd4169e6    	ldr	d6, [x15, #720]
100003844: 1e6608a5    	fmul	d5, d5, d6
100003848: 1e652884    	fadd	d4, d4, d5
10000384c: fc2e6984    	str	d4, [x12, x14]
100003850: fd4019a5    	ldr	d5, [x13, #48]
100003854: 1e6008a5    	fmul	d5, d5, d0
100003858: fd41b1e6    	ldr	d6, [x15, #864]
10000385c: 1e6608a5    	fmul	d5, d5, d6
100003860: 1e652884    	fadd	d4, d4, d5
100003864: fc2e6984    	str	d4, [x12, x14]
100003868: fd401da5    	ldr	d5, [x13, #56]
10000386c: 1e6008a5    	fmul	d5, d5, d0
100003870: fd41f9e6    	ldr	d6, [x15, #1008]
100003874: 1e6608a5    	fmul	d5, d5, d6
100003878: 1e652884    	fadd	d4, d4, d5
10000387c: fc2e6984    	str	d4, [x12, x14]
100003880: fd4021a5    	ldr	d5, [x13, #64]
100003884: 1e6008a5    	fmul	d5, d5, d0
100003888: fd4241e6    	ldr	d6, [x15, #1152]
10000388c: 1e6608a5    	fmul	d5, d5, d6
100003890: 1e652884    	fadd	d4, d4, d5
100003894: fc2e6984    	str	d4, [x12, x14]
100003898: fd4025a5    	ldr	d5, [x13, #72]
10000389c: 1e6008a5    	fmul	d5, d5, d0
1000038a0: fd4289e6    	ldr	d6, [x15, #1296]
1000038a4: 1e6608a5    	fmul	d5, d5, d6
1000038a8: 1e652884    	fadd	d4, d4, d5
1000038ac: fc2e6984    	str	d4, [x12, x14]
1000038b0: fd4029a5    	ldr	d5, [x13, #80]
1000038b4: 1e6008a5    	fmul	d5, d5, d0
1000038b8: fd42d1e6    	ldr	d6, [x15, #1440]
1000038bc: 1e6608a5    	fmul	d5, d5, d6
1000038c0: 1e652884    	fadd	d4, d4, d5
1000038c4: fc2e6984    	str	d4, [x12, x14]
1000038c8: fd402da5    	ldr	d5, [x13, #88]
1000038cc: 1e6008a5    	fmul	d5, d5, d0
1000038d0: fd4319e6    	ldr	d6, [x15, #1584]
1000038d4: 1e6608a5    	fmul	d5, d5, d6
1000038d8: 1e652884    	fadd	d4, d4, d5
1000038dc: fc2e6984    	str	d4, [x12, x14]
1000038e0: fd4031a5    	ldr	d5, [x13, #96]
1000038e4: 1e6008a5    	fmul	d5, d5, d0
1000038e8: fd4361e6    	ldr	d6, [x15, #1728]
1000038ec: 1e6608a5    	fmul	d5, d5, d6
1000038f0: 1e652884    	fadd	d4, d4, d5
1000038f4: fc2e6984    	str	d4, [x12, x14]
1000038f8: fd4035a5    	ldr	d5, [x13, #104]
1000038fc: 1e6008a5    	fmul	d5, d5, d0
100003900: fd43a9e6    	ldr	d6, [x15, #1872]
100003904: 1e6608a5    	fmul	d5, d5, d6
100003908: 1e652884    	fadd	d4, d4, d5
10000390c: fc2e6984    	str	d4, [x12, x14]
100003910: fd4039a5    	ldr	d5, [x13, #112]
100003914: 1e6008a5    	fmul	d5, d5, d0
100003918: fd43f1e6    	ldr	d6, [x15, #2016]
10000391c: 1e6608a5    	fmul	d5, d5, d6
100003920: 1e652884    	fadd	d4, d4, d5
100003924: fc2e6984    	str	d4, [x12, x14]
100003928: fd403da5    	ldr	d5, [x13, #120]
10000392c: 1e6008a5    	fmul	d5, d5, d0
100003930: fd4439e6    	ldr	d6, [x15, #2160]
100003934: 1e6608a5    	fmul	d5, d5, d6
100003938: 1e652884    	fadd	d4, d4, d5
10000393c: fc2e6984    	str	d4, [x12, x14]
100003940: fd4041a5    	ldr	d5, [x13, #128]
100003944: 1e6008a5    	fmul	d5, d5, d0
100003948: fd4481e6    	ldr	d6, [x15, #2304]
10000394c: 1e6608a5    	fmul	d5, d5, d6
100003950: 1e652884    	fadd	d4, d4, d5
100003954: fc2e6984    	str	d4, [x12, x14]
100003958: fd4045a5    	ldr	d5, [x13, #136]
10000395c: 1e6008a5    	fmul	d5, d5, d0
100003960: fd44c9e6    	ldr	d6, [x15, #2448]
100003964: 1e6608a5    	fmul	d5, d5, d6
100003968: 1e652884    	fadd	d4, d4, d5
10000396c: fc2e6984    	str	d4, [x12, x14]
100003970: fd4049a5    	ldr	d5, [x13, #144]
100003974: 1e6008a5    	fmul	d5, d5, d0
100003978: fd4511e6    	ldr	d6, [x15, #2592]
10000397c: 1e6608a5    	fmul	d5, d5, d6
100003980: 1e652884    	fadd	d4, d4, d5
100003984: fc2e6984    	str	d4, [x12, x14]
100003988: fd404da5    	ldr	d5, [x13, #152]
10000398c: 1e6008a5    	fmul	d5, d5, d0
100003990: fd4559e6    	ldr	d6, [x15, #2736]
100003994: 1e6608a5    	fmul	d5, d5, d6
100003998: 1e652884    	fadd	d4, d4, d5
10000399c: fc2e6984    	str	d4, [x12, x14]
1000039a0: fd4051a5    	ldr	d5, [x13, #160]
1000039a4: 1e6008a5    	fmul	d5, d5, d0
1000039a8: fd45a1e6    	ldr	d6, [x15, #2880]
1000039ac: 1e6608a5    	fmul	d5, d5, d6
1000039b0: 1e652884    	fadd	d4, d4, d5
1000039b4: fc2e6984    	str	d4, [x12, x14]
1000039b8: fd4055a5    	ldr	d5, [x13, #168]
1000039bc: 1e6008a5    	fmul	d5, d5, d0
1000039c0: fd45e9e6    	ldr	d6, [x15, #3024]
1000039c4: 1e6608a5    	fmul	d5, d5, d6
1000039c8: 1e652884    	fadd	d4, d4, d5
1000039cc: fc2e6984    	str	d4, [x12, x14]
1000039d0: 910021ce    	add	x14, x14, #8
1000039d4: f10241df    	cmp	x14, #144
1000039d8: 54ffef01    	b.ne	0x1000037b8 <_strict_products+0x68>
1000039dc: 17ffff67    	b	0x100003778 <_strict_products+0x28>
1000039e0: 6d4015a4    	ldp	d4, d5, [x13]
1000039e4: 6d411da6    	ldp	d6, d7, [x13, #16]
1000039e8: 6d4245b0    	ldp	d16, d17, [x13, #32]
1000039ec: 6d434db2    	ldp	d18, d19, [x13, #48]
1000039f0: 6d4455b4    	ldp	d20, d21, [x13, #64]
1000039f4: 6d455db6    	ldp	d22, d23, [x13, #80]
1000039f8: 6d4665b8    	ldp	d24, d25, [x13, #96]
1000039fc: 6d476dba    	ldp	d26, d27, [x13, #112]
100003a00: 6d4875bc    	ldp	d28, d29, [x13, #128]
100003a04: 6d497dbe    	ldp	d30, d31, [x13, #144]
100003a08: 6d4a25a8    	ldp	d8, d9, [x13, #160]
100003a0c: 1e600884    	fmul	d4, d4, d0
100003a10: 1e6008a5    	fmul	d5, d5, d0
100003a14: 1e6008c6    	fmul	d6, d6, d0
100003a18: 1e6008e7    	fmul	d7, d7, d0
100003a1c: 1e600a10    	fmul	d16, d16, d0
100003a20: 1e600a31    	fmul	d17, d17, d0
100003a24: 1e600a52    	fmul	d18, d18, d0
100003a28: 1e600a73    	fmul	d19, d19, d0
100003a2c: 1e600a94    	fmul	d20, d20, d0
100003a30: 1e600ab5    	fmul	d21, d21, d0
100003a34: 1e600ad6    	fmul	d22, d22, d0
100003a38: 1e600af7    	fmul	d23, d23, d0
100003a3c: 1e600b18    	fmul	d24, d24, d0
100003a40: 1e600b39    	fmul	d25, d25, d0
100003a44: 1e600b5a    	fmul	d26, d26, d0
100003a48: 1e600b7b    	fmul	d27, d27, d0
100003a4c: 1e600b9c    	fmul	d28, d28, d0
100003a50: 1e600bbd    	fmul	d29, d29, d0
100003a54: 1e600bde    	fmul	d30, d30, d0
100003a58: 1e600bff    	fmul	d31, d31, d0
100003a5c: 1e600908    	fmul	d8, d8, d0
100003a60: 1e600929    	fmul	d9, d9, d0
100003a64: 8b0e004d    	add	x13, x2, x14
100003a68: 3dc001aa    	ldr	q10, [x13]
100003a6c: 4fc4914a    	fmul.2d	v10, v10, v4[0]
100003a70: 4e63d54a    	fadd.2d	v10, v10, v3
100003a74: 3dc025ab    	ldr	q11, [x13, #144]
100003a78: 4fc5916b    	fmul.2d	v11, v11, v5[0]
100003a7c: 4e6bd54a    	fadd.2d	v10, v10, v11
100003a80: 3dc049ab    	ldr	q11, [x13, #288]
100003a84: 4fc6916b    	fmul.2d	v11, v11, v6[0]
100003a88: 4e6bd54a    	fadd.2d	v10, v10, v11
100003a8c: 3dc06dab    	ldr	q11, [x13, #432]
100003a90: 4fc7916b    	fmul.2d	v11, v11, v7[0]
100003a94: 4e6bd54a    	fadd.2d	v10, v10, v11
100003a98: 3dc091ab    	ldr	q11, [x13, #576]
100003a9c: 4fd0916b    	fmul.2d	v11, v11, v16[0]
100003aa0: 4e6bd54a    	fadd.2d	v10, v10, v11
100003aa4: 3dc0b5ab    	ldr	q11, [x13, #720]
100003aa8: 4fd1916b    	fmul.2d	v11, v11, v17[0]
100003aac: 4e6bd54a    	fadd.2d	v10, v10, v11
100003ab0: 3dc0d9ab    	ldr	q11, [x13, #864]
100003ab4: 4fd2916b    	fmul.2d	v11, v11, v18[0]
100003ab8: 4e6bd54a    	fadd.2d	v10, v10, v11
100003abc: 3dc0fdab    	ldr	q11, [x13, #1008]
100003ac0: 4fd3916b    	fmul.2d	v11, v11, v19[0]
100003ac4: 4e6bd54a    	fadd.2d	v10, v10, v11
100003ac8: 3dc121ab    	ldr	q11, [x13, #1152]
100003acc: 4fd4916b    	fmul.2d	v11, v11, v20[0]
100003ad0: 4e6bd54a    	fadd.2d	v10, v10, v11
100003ad4: 3dc145ab    	ldr	q11, [x13, #1296]
100003ad8: 4fd5916b    	fmul.2d	v11, v11, v21[0]
100003adc: 4e6bd54a    	fadd.2d	v10, v10, v11
100003ae0: 3dc169ab    	ldr	q11, [x13, #1440]
100003ae4: 4fd6916b    	fmul.2d	v11, v11, v22[0]
100003ae8: 4e6bd54a    	fadd.2d	v10, v10, v11
100003aec: 3dc18dab    	ldr	q11, [x13, #1584]
100003af0: 4fd7916b    	fmul.2d	v11, v11, v23[0]
100003af4: 4e6bd54a    	fadd.2d	v10, v10, v11
100003af8: 3dc1b1ab    	ldr	q11, [x13, #1728]
100003afc: 4fd8916b    	fmul.2d	v11, v11, v24[0]
100003b00: 4e6bd54a    	fadd.2d	v10, v10, v11
100003b04: 3dc1d5ab    	ldr	q11, [x13, #1872]
100003b08: 4fd9916b    	fmul.2d	v11, v11, v25[0]
100003b0c: 4e6bd54a    	fadd.2d	v10, v10, v11
100003b10: 3dc1f9ab    	ldr	q11, [x13, #2016]
100003b14: 4fda916b    	fmul.2d	v11, v11, v26[0]
100003b18: 4e6bd54a    	fadd.2d	v10, v10, v11
100003b1c: 3dc21dab    	ldr	q11, [x13, #2160]
100003b20: 4fdb916b    	fmul.2d	v11, v11, v27[0]
100003b24: 4e6bd54a    	fadd.2d	v10, v10, v11
100003b28: 3cae698a    	str	q10, [x12, x14]
100003b2c: 3dc241ab    	ldr	q11, [x13, #2304]
100003b30: 4fdc916b    	fmul.2d	v11, v11, v28[0]
100003b34: 4e6bd54a    	fadd.2d	v10, v10, v11
100003b38: 3cae698a    	str	q10, [x12, x14]
100003b3c: 3dc265ab    	ldr	q11, [x13, #2448]
100003b40: 4fdd916b    	fmul.2d	v11, v11, v29[0]
100003b44: 4e6bd54a    	fadd.2d	v10, v10, v11
100003b48: 3cae698a    	str	q10, [x12, x14]
100003b4c: 3dc289ab    	ldr	q11, [x13, #2592]
100003b50: 4fde916b    	fmul.2d	v11, v11, v30[0]
100003b54: 4e6bd54a    	fadd.2d	v10, v10, v11
100003b58: 3cae698a    	str	q10, [x12, x14]
100003b5c: 3dc2adab    	ldr	q11, [x13, #2736]
100003b60: 4fdf916b    	fmul.2d	v11, v11, v31[0]
100003b64: 4e6bd54a    	fadd.2d	v10, v10, v11
100003b68: 3cae698a    	str	q10, [x12, x14]
100003b6c: 3dc2d1ab    	ldr	q11, [x13, #2880]
100003b70: 4fc8916b    	fmul.2d	v11, v11, v8[0]
100003b74: 4e6bd54a    	fadd.2d	v10, v10, v11
100003b78: 3cae698a    	str	q10, [x12, x14]
100003b7c: 3dc2f5ab    	ldr	q11, [x13, #3024]
100003b80: 4fc9916b    	fmul.2d	v11, v11, v9[0]
100003b84: 4e6bd54a    	fadd.2d	v10, v10, v11
100003b88: 3cae698a    	str	q10, [x12, x14]
100003b8c: 910041ce    	add	x14, x14, #16
100003b90: f10241df    	cmp	x14, #144
100003b94: 54fff681    	b.ne	0x100003a64 <_strict_products+0x314>
100003b98: 17fffef8    	b	0x100003778 <_strict_products+0x28>
100003b9c: d2800008    	mov	x8, #0
100003ba0: 91360069    	add	x9, x3, #3456
100003ba4: 5280120a    	mov	w10, #144
100003ba8: 5280180b    	mov	w11, #192
100003bac: aa0403ec    	mov	x12, x4
100003bb0: 14000005    	b	0x100003bc4 <_strict_products+0x474>
100003bb4: 91000508    	add	x8, x8, #1
100003bb8: 9103018c    	add	x12, x12, #192
100003bbc: f100411f    	cmp	x8, #16
100003bc0: 54001a40    	b.eq	0x100003f08 <_strict_products+0x7b8>
100003bc4: 9b0a010d    	madd	x13, x8, x10, x0
100003bc8: 910241ae    	add	x14, x13, #144
100003bcc: 9b0b110f    	madd	x15, x8, x11, x4
100003bd0: 910301f0    	add	x16, x15, #192
100003bd4: eb0901ff    	cmp	x15, x9
100003bd8: fa433200    	ccmp	x16, x3, #0, lo
100003bdc: 1a9f97f1    	cset	w17, hi
100003be0: eb1001bf    	cmp	x13, x16
100003be4: fa4e31e2    	ccmp	x15, x14, #2, lo
100003be8: d280000e    	mov	x14, #0
100003bec: 7a402a20    	ccmp	w17, #0, #0, hs
100003bf0: 54000c60    	b.eq	0x100003d7c <_strict_products+0x62c>
100003bf4: fc6e6980    	ldr	d0, [x12, x14]
100003bf8: 1e610800    	fmul	d0, d0, d1
100003bfc: fc2e6980    	str	d0, [x12, x14]
100003c00: fd4001a2    	ldr	d2, [x13]
100003c04: 8b0e006f    	add	x15, x3, x14
100003c08: fd4001e3    	ldr	d3, [x15]
100003c0c: 1e630842    	fmul	d2, d2, d3
100003c10: 1e622800    	fadd	d0, d0, d2
100003c14: fc2e6980    	str	d0, [x12, x14]
100003c18: fd4005a2    	ldr	d2, [x13, #8]
100003c1c: fd4061e3    	ldr	d3, [x15, #192]
100003c20: 1e630842    	fmul	d2, d2, d3
100003c24: 1e622800    	fadd	d0, d0, d2
100003c28: fc2e6980    	str	d0, [x12, x14]
100003c2c: fd4009a2    	ldr	d2, [x13, #16]
100003c30: fd40c1e3    	ldr	d3, [x15, #384]
100003c34: 1e630842    	fmul	d2, d2, d3
100003c38: 1e622800    	fadd	d0, d0, d2
100003c3c: fc2e6980    	str	d0, [x12, x14]
100003c40: fd400da2    	ldr	d2, [x13, #24]
100003c44: fd4121e3    	ldr	d3, [x15, #576]
100003c48: 1e630842    	fmul	d2, d2, d3
100003c4c: 1e622800    	fadd	d0, d0, d2
100003c50: fc2e6980    	str	d0, [x12, x14]
100003c54: fd4011a2    	ldr	d2, [x13, #32]
100003c58: fd4181e3    	ldr	d3, [x15, #768]
100003c5c: 1e630842    	fmul	d2, d2, d3
100003c60: 1e622800    	fadd	d0, d0, d2
100003c64: fc2e6980    	str	d0, [x12, x14]
100003c68: fd4015a2    	ldr	d2, [x13, #40]
100003c6c: fd41e1e3    	ldr	d3, [x15, #960]
100003c70: 1e630842    	fmul	d2, d2, d3
100003c74: 1e622800    	fadd	d0, d0, d2
100003c78: fc2e6980    	str	d0, [x12, x14]
100003c7c: fd4019a2    	ldr	d2, [x13, #48]
100003c80: fd4241e3    	ldr	d3, [x15, #1152]
100003c84: 1e630842    	fmul	d2, d2, d3
100003c88: 1e622800    	fadd	d0, d0, d2
100003c8c: fc2e6980    	str	d0, [x12, x14]
100003c90: fd401da2    	ldr	d2, [x13, #56]
100003c94: fd42a1e3    	ldr	d3, [x15, #1344]
100003c98: 1e630842    	fmul	d2, d2, d3
100003c9c: 1e622800    	fadd	d0, d0, d2
100003ca0: fc2e6980    	str	d0, [x12, x14]
100003ca4: fd4021a2    	ldr	d2, [x13, #64]
100003ca8: fd4301e3    	ldr	d3, [x15, #1536]
100003cac: 1e630842    	fmul	d2, d2, d3
100003cb0: 1e622800    	fadd	d0, d0, d2
100003cb4: fc2e6980    	str	d0, [x12, x14]
100003cb8: fd4025a2    	ldr	d2, [x13, #72]
100003cbc: fd4361e3    	ldr	d3, [x15, #1728]
100003cc0: 1e630842    	fmul	d2, d2, d3
100003cc4: 1e622800    	fadd	d0, d0, d2
100003cc8: fc2e6980    	str	d0, [x12, x14]
100003ccc: fd4029a2    	ldr	d2, [x13, #80]
100003cd0: fd43c1e3    	ldr	d3, [x15, #1920]
100003cd4: 1e630842    	fmul	d2, d2, d3
100003cd8: 1e622800    	fadd	d0, d0, d2
100003cdc: fc2e6980    	str	d0, [x12, x14]
100003ce0: fd402da2    	ldr	d2, [x13, #88]
100003ce4: fd4421e3    	ldr	d3, [x15, #2112]
100003ce8: 1e630842    	fmul	d2, d2, d3
100003cec: 1e622800    	fadd	d0, d0, d2
100003cf0: fc2e6980    	str	d0, [x12, x14]
100003cf4: fd4031a2    	ldr	d2, [x13, #96]
100003cf8: fd4481e3    	ldr	d3, [x15, #2304]
100003cfc: 1e630842    	fmul	d2, d2, d3
100003d00: 1e622800    	fadd	d0, d0, d2
100003d04: fc2e6980    	str	d0, [x12, x14]
100003d08: fd4035a2    	ldr	d2, [x13, #104]
100003d0c: fd44e1e3    	ldr	d3, [x15, #2496]
100003d10: 1e630842    	fmul	d2, d2, d3
100003d14: 1e622800    	fadd	d0, d0, d2
100003d18: fc2e6980    	str	d0, [x12, x14]
100003d1c: fd4039a2    	ldr	d2, [x13, #112]
100003d20: fd4541e3    	ldr	d3, [x15, #2688]
100003d24: 1e630842    	fmul	d2, d2, d3
100003d28: 1e622800    	fadd	d0, d0, d2
100003d2c: fc2e6980    	str	d0, [x12, x14]
100003d30: fd403da2    	ldr	d2, [x13, #120]
100003d34: fd45a1e3    	ldr	d3, [x15, #2880]
100003d38: 1e630842    	fmul	d2, d2, d3
100003d3c: 1e622800    	fadd	d0, d0, d2
100003d40: fc2e6980    	str	d0, [x12, x14]
100003d44: fd4041a2    	ldr	d2, [x13, #128]
100003d48: fd4601e3    	ldr	d3, [x15, #3072]
100003d4c: 1e630842    	fmul	d2, d2, d3
100003d50: 1e622800    	fadd	d0, d0, d2
100003d54: fc2e6980    	str	d0, [x12, x14]
100003d58: fd4045a2    	ldr	d2, [x13, #136]
100003d5c: fd4661e3    	ldr	d3, [x15, #3264]
100003d60: 1e630842    	fmul	d2, d2, d3
100003d64: 1e622800    	fadd	d0, d0, d2
100003d68: fc2e6980    	str	d0, [x12, x14]
100003d6c: 910021ce    	add	x14, x14, #8
100003d70: f10301df    	cmp	x14, #192
100003d74: 54fff401    	b.ne	0x100003bf4 <_strict_products+0x4a4>
100003d78: 17ffff8f    	b	0x100003bb4 <_strict_products+0x464>
100003d7c: 910021af    	add	x15, x13, #8
100003d80: 4d40cde0    	ld1r.2d	{ v0 }, [x15]
100003d84: 910041af    	add	x15, x13, #16
100003d88: 4d40cde2    	ld1r.2d	{ v2 }, [x15]
100003d8c: 910061af    	add	x15, x13, #24
100003d90: 4d40cde3    	ld1r.2d	{ v3 }, [x15]
100003d94: 910081af    	add	x15, x13, #32
100003d98: 4d40cde4    	ld1r.2d	{ v4 }, [x15]
100003d9c: 9100a1af    	add	x15, x13, #40
100003da0: 4d40cde5    	ld1r.2d	{ v5 }, [x15]
100003da4: 9100c1af    	add	x15, x13, #48
100003da8: 4d40cde6    	ld1r.2d	{ v6 }, [x15]
100003dac: 9100e1af    	add	x15, x13, #56
100003db0: 4d40cde7    	ld1r.2d	{ v7 }, [x15]
100003db4: 910101af    	add	x15, x13, #64
100003db8: 4d40cdf0    	ld1r.2d	{ v16 }, [x15]
100003dbc: 910121af    	add	x15, x13, #72
100003dc0: 4d40cdf1    	ld1r.2d	{ v17 }, [x15]
100003dc4: 910141af    	add	x15, x13, #80
100003dc8: 4d40cdf2    	ld1r.2d	{ v18 }, [x15]
100003dcc: 910161af    	add	x15, x13, #88
100003dd0: 4d40cdf3    	ld1r.2d	{ v19 }, [x15]
100003dd4: 910181af    	add	x15, x13, #96
100003dd8: 4d40cdf4    	ld1r.2d	{ v20 }, [x15]
100003ddc: 9101a1af    	add	x15, x13, #104
100003de0: 4d40cdf5    	ld1r.2d	{ v21 }, [x15]
100003de4: 9101c1af    	add	x15, x13, #112
100003de8: 4d40cdf6    	ld1r.2d	{ v22 }, [x15]
100003dec: 9101e1af    	add	x15, x13, #120
100003df0: 4d40cdf7    	ld1r.2d	{ v23 }, [x15]
100003df4: 910201af    	add	x15, x13, #128
100003df8: 4d40cdf8    	ld1r.2d	{ v24 }, [x15]
100003dfc: 4d40cdb9    	ld1r.2d	{ v25 }, [x13]
100003e00: 910221ad    	add	x13, x13, #136
100003e04: 4d40cdba    	ld1r.2d	{ v26 }, [x13]
100003e08: 3cee699b    	ldr	q27, [x12, x14]
100003e0c: 4fc1937b    	fmul.2d	v27, v27, v1[0]
100003e10: 8b0e006d    	add	x13, x3, x14
100003e14: 3dc001bc    	ldr	q28, [x13]
100003e18: 6e7cdf3c    	fmul.2d	v28, v25, v28
100003e1c: 4e7cd77b    	fadd.2d	v27, v27, v28
100003e20: 3dc031bc    	ldr	q28, [x13, #192]
100003e24: 6e7cdc1c    	fmul.2d	v28, v0, v28
100003e28: 4e7cd77b    	fadd.2d	v27, v27, v28
100003e2c: 3dc061bc    	ldr	q28, [x13, #384]
100003e30: 6e7cdc5c    	fmul.2d	v28, v2, v28
100003e34: 4e7cd77b    	fadd.2d	v27, v27, v28
100003e38: 3dc091bc    	ldr	q28, [x13, #576]
100003e3c: 6e7cdc7c    	fmul.2d	v28, v3, v28
100003e40: 4e7cd77b    	fadd.2d	v27, v27, v28
100003e44: 3dc0c1bc    	ldr	q28, [x13, #768]
100003e48: 6e7cdc9c    	fmul.2d	v28, v4, v28
100003e4c: 4e7cd77b    	fadd.2d	v27, v27, v28
100003e50: 3dc0f1bc    	ldr	q28, [x13, #960]
100003e54: 6e7cdcbc    	fmul.2d	v28, v5, v28
100003e58: 4e7cd77b    	fadd.2d	v27, v27, v28
100003e5c: 3dc121bc    	ldr	q28, [x13, #1152]
100003e60: 6e7cdcdc    	fmul.2d	v28, v6, v28
100003e64: 4e7cd77b    	fadd.2d	v27, v27, v28
100003e68: 3dc151bc    	ldr	q28, [x13, #1344]
100003e6c: 6e7cdcfc    	fmul.2d	v28, v7, v28
100003e70: 4e7cd77b    	fadd.2d	v27, v27, v28
100003e74: 3dc181bc    	ldr	q28, [x13, #1536]
100003e78: 6e7cde1c    	fmul.2d	v28, v16, v28
100003e7c: 4e7cd77b    	fadd.2d	v27, v27, v28
100003e80: 3dc1b1bc    	ldr	q28, [x13, #1728]
100003e84: 6e7cde3c    	fmul.2d	v28, v17, v28
100003e88: 4e7cd77b    	fadd.2d	v27, v27, v28
100003e8c: 3dc1e1bc    	ldr	q28, [x13, #1920]
100003e90: 6e7cde5c    	fmul.2d	v28, v18, v28
100003e94: 4e7cd77b    	fadd.2d	v27, v27, v28
100003e98: 3dc211bc    	ldr	q28, [x13, #2112]
100003e9c: 6e7cde7c    	fmul.2d	v28, v19, v28
100003ea0: 4e7cd77b    	fadd.2d	v27, v27, v28
100003ea4: 3dc241bc    	ldr	q28, [x13, #2304]
100003ea8: 6e7cde9c    	fmul.2d	v28, v20, v28
100003eac: 4e7cd77b    	fadd.2d	v27, v27, v28
100003eb0: 3dc271bc    	ldr	q28, [x13, #2496]
100003eb4: 6e7cdebc    	fmul.2d	v28, v21, v28
100003eb8: 4e7cd77b    	fadd.2d	v27, v27, v28
100003ebc: 3dc2a1bc    	ldr	q28, [x13, #2688]
100003ec0: 6e7cdedc    	fmul.2d	v28, v22, v28
100003ec4: 4e7cd77b    	fadd.2d	v27, v27, v28
100003ec8: 3dc2d1bc    	ldr	q28, [x13, #2880]
100003ecc: 6e7cdefc    	fmul.2d	v28, v23, v28
100003ed0: 4e7cd77b    	fadd.2d	v27, v27, v28
100003ed4: 3cae699b    	str	q27, [x12, x14]
100003ed8: 3dc301bc    	ldr	q28, [x13, #3072]
100003edc: 6e7cdf1c    	fmul.2d	v28, v24, v28
100003ee0: 4e7cd77b    	fadd.2d	v27, v27, v28
100003ee4: 3cae699b    	str	q27, [x12, x14]
100003ee8: 3dc331bc    	ldr	q28, [x13, #3264]
100003eec: 6e7cdf5c    	fmul.2d	v28, v26, v28
100003ef0: 4e7cd77b    	fadd.2d	v27, v27, v28
100003ef4: 3cae699b    	str	q27, [x12, x14]
100003ef8: 910041ce    	add	x14, x14, #16
100003efc: f10301df    	cmp	x14, #192
100003f00: 54fff841    	b.ne	0x100003e08 <_strict_products+0x6b8>
100003f04: 17ffff2c    	b	0x100003bb4 <_strict_products+0x464>
100003f08: 6d4123e9    	ldp	d9, d8, [sp, #16]
100003f0c: 6cc22beb    	ldp	d11, d10, [sp], #32
100003f10: d65f03c0    	ret
