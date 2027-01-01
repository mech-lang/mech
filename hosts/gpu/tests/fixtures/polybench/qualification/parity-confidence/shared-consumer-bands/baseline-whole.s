
/private/tmp/mech-polybench-unrolled-consumer-tiles/all-arm/whole/arm/2mm/original/worker:	file format mach-o arm64

Disassembly of section __TEXT,__text:

0000000100041080 <_mech_compact_borrowed_f64_packet_v1>:
100041080: d503237f    	pacibsp
100041084: a9bf7bfd    	stp	x29, x30, [sp, #-16]!
100041088: 910003fd    	mov	x29, sp
10004108c: f81f0ffb    	str	x27, [sp, #-16]!
100041090: a9bf6bf9    	stp	x25, x26, [sp, #-16]!
100041094: a9bf63f7    	stp	x23, x24, [sp, #-16]!
100041098: a9bf5bf5    	stp	x21, x22, [sp, #-16]!
10004109c: a9bf53f3    	stp	x19, x20, [sp, #-16]!
1000410a0: 6dbf33eb    	stp	d11, d12, [sp, #-16]!
1000410a4: 6dbf2be9    	stp	d9, d10, [sp, #-16]!
1000410a8: d10483ff    	sub	sp, sp, #288
1000410ac: aa0203f9    	mov	x25, x2
1000410b0: aa0003fa    	mov	x26, x0
1000410b4: f9400036    	ldr	x22, [x1]
1000410b8: f940042d    	ldr	x13, [x1, #8]
1000410bc: 3cc18030    	ldur	q16, [x1, #24]
1000410c0: f9401833    	ldr	x19, [x1, #48]
1000410c4: f9401c2e    	ldr	x14, [x1, #56]
1000410c8: 3cc48031    	ldur	q17, [x1, #72]
1000410cc: f9403034    	ldr	x20, [x1, #96]
1000410d0: f940342f    	ldr	x15, [x1, #104]
1000410d4: 3cc78032    	ldur	q18, [x1, #120]
1000410d8: f9404835    	ldr	x21, [x1, #144]
1000410dc: f9404c20    	ldr	x0, [x1, #152]
1000410e0: 3cca8033    	ldur	q19, [x1, #168]
1000410e4: f9406038    	ldr	x24, [x1, #192]
1000410e8: f9406437    	ldr	x23, [x1, #200]
1000410ec: aa0103fb    	mov	x27, x1
1000410f0: 9c004d14    	ldr	q20, 0x100041a90 <_mech_compact_borrowed_f64_packet_v1+0xa10>
1000410f4: 6e341e10    	eor.16b	v16, v16, v20
1000410f8: 9c004d54    	ldr	q20, 0x100041aa0 <_mech_compact_borrowed_f64_packet_v1+0xa20>
1000410fc: 6e341e31    	eor.16b	v17, v17, v20
100041100: 4eb11e10    	orr.16b	v16, v16, v17
100041104: 9c004d71    	ldr	q17, 0x100041ab0 <_mech_compact_borrowed_f64_packet_v1+0xa30>
100041108: 6e311e51    	eor.16b	v17, v18, v17
10004110c: 4eb11e10    	orr.16b	v16, v16, v17
100041110: 9c004d91    	ldr	q17, 0x100041ac0 <_mech_compact_borrowed_f64_packet_v1+0xa40>
100041114: 6e311e71    	eor.16b	v17, v19, v17
100041118: 4eb11e10    	orr.16b	v16, v16, v17
10004111c: d2802c01    	mov	x1, #352
100041120: ca0101ad    	eor	x13, x13, x1
100041124: d2803181    	mov	x1, #396
100041128: ca0101ce    	eor	x14, x14, x1
10004112c: aa0e01ad    	orr	x13, x13, x14
100041130: d280360e    	mov	x14, #432
100041134: ca0e01ee    	eor	x14, x15, x14
100041138: aa0e01ad    	orr	x13, x13, x14
10004113c: d279040e    	eor	x14, x0, #0x180
100041140: aa0e01ad    	orr	x13, x13, x14
100041144: 4e080db1    	dup.2d	v17, x13
100041148: 4eb11e10    	orr.16b	v16, v16, v17
10004114c: 6eb0a610    	umaxp.4s	v16, v16, v16
100041150: 4e083e0e    	mov.d	x14, v16[0]
100041154: b500492e    	cbnz	x14, 0x100041a78 <_mech_compact_borrowed_f64_packet_v1+0x9f8>
100041158: d2803001    	mov	x1, #384
10004115c: 90fffe2e    	adrp	x14, 0x100005000 <_mech_compact_generic_borrowed_product+0x376c>
100041160: 9100f1ce    	add	x14, x14, #60
100041164: aa1a03e0    	mov	x0, x26
100041168: d63f01c0    	blr	x14
10004116c: aa0103e7    	mov	x7, x1
100041170: b40047c0    	cbz	x0, 0x100041a68 <_mech_compact_borrowed_f64_packet_v1+0x9e8>
100041174: d2800102    	mov	x2, #8
100041178: 4f00e410    	movi.16b	v16, #0
10004117c: 9e670311    	fmov	d17, x24
100041180: 4e080631    	dup.2d	v17, v17[0]
100041184: 910003ef    	mov	x15, sp
100041188: 9e6702f2    	fmov	d18, x23
10004118c: 4e080652    	dup.2d	v18, v18[0]
100041190: aa0003e3    	mov	x3, x0
100041194: fd4002db    	ldr	d27, [x22]
100041198: 9102c2c1    	add	x1, x22, #176
10004119c: 4d40843b    	ld1.d	{ v27 }[1], [x1]
1000411a0: ad405673    	ldp	q19, q21, [x19]
1000411a4: 4fd39374    	fmul.2d	v20, v27, v19[0]
1000411a8: 4e74d606    	fadd.2d	v6, v16, v20
1000411ac: 4fd39b73    	fmul.2d	v19, v27, v19[1]
1000411b0: 4e73d614    	fadd.2d	v20, v16, v19
1000411b4: 4fd59373    	fmul.2d	v19, v27, v21[0]
1000411b8: 4e73d613    	fadd.2d	v19, v16, v19
1000411bc: 4fd59b75    	fmul.2d	v21, v27, v21[1]
1000411c0: 4e75d615    	fadd.2d	v21, v16, v21
1000411c4: ad416277    	ldp	q23, q24, [x19, #32]
1000411c8: 4fd79376    	fmul.2d	v22, v27, v23[0]
1000411cc: 4e76d616    	fadd.2d	v22, v16, v22
1000411d0: 4fd79b77    	fmul.2d	v23, v27, v23[1]
1000411d4: 4e77d617    	fadd.2d	v23, v16, v23
1000411d8: 4fd89379    	fmul.2d	v25, v27, v24[0]
1000411dc: 4e79d619    	fadd.2d	v25, v16, v25
1000411e0: 4fd89b78    	fmul.2d	v24, v27, v24[1]
1000411e4: 4e78d61c    	fadd.2d	v28, v16, v24
1000411e8: ad42627a    	ldp	q26, q24, [x19, #64]
1000411ec: 4fda937d    	fmul.2d	v29, v27, v26[0]
1000411f0: 4e7dd600    	fadd.2d	v0, v16, v29
1000411f4: 4fda9b7a    	fmul.2d	v26, v27, v26[1]
1000411f8: 4e7ad602    	fadd.2d	v2, v16, v26
1000411fc: 4fd8937a    	fmul.2d	v26, v27, v24[0]
100041200: 4e7ad601    	fadd.2d	v1, v16, v26
100041204: 4fd89b78    	fmul.2d	v24, v27, v24[1]
100041208: 4e78d603    	fadd.2d	v3, v16, v24
10004120c: ad43627a    	ldp	q26, q24, [x19, #96]
100041210: 4fda937d    	fmul.2d	v29, v27, v26[0]
100041214: 4e7dd604    	fadd.2d	v4, v16, v29
100041218: 4fda9b7a    	fmul.2d	v26, v27, v26[1]
10004121c: 4e7ad607    	fadd.2d	v7, v16, v26
100041220: 4fd8937a    	fmul.2d	v26, v27, v24[0]
100041224: 4e7ad605    	fadd.2d	v5, v16, v26
100041228: 4fd89b78    	fmul.2d	v24, v27, v24[1]
10004122c: 4e78d618    	fadd.2d	v24, v16, v24
100041230: 3dc0227d    	ldr	q29, [x19, #128]
100041234: 4fdd937a    	fmul.2d	v26, v27, v29[0]
100041238: 4e7ad61a    	fadd.2d	v26, v16, v26
10004123c: 4fdd9b7b    	fmul.2d	v27, v27, v29[1]
100041240: 4e7bd61b    	fadd.2d	v27, v16, v27
100041244: 910022c4    	add	x4, x22, #8
100041248: 91024265    	add	x5, x19, #144
10004124c: d28002a6    	mov	x6, #21
100041250: fd40009d    	ldr	d29, [x4]
100041254: 9102c08d    	add	x13, x4, #176
100041258: 4d4085bd    	ld1.d	{ v29 }[1], [x13]
10004125c: ad4078bf    	ldp	q31, q30, [x5]
100041260: 4fdf93ac    	fmul.2d	v12, v29, v31[0]
100041264: 4e6cd4c6    	fadd.2d	v6, v6, v12
100041268: 4fdf9bbf    	fmul.2d	v31, v29, v31[1]
10004126c: 4e7fd694    	fadd.2d	v20, v20, v31
100041270: 4fde93bf    	fmul.2d	v31, v29, v30[0]
100041274: 4e7fd673    	fadd.2d	v19, v19, v31
100041278: 4fde9bbe    	fmul.2d	v30, v29, v30[1]
10004127c: 4e7ed6b5    	fadd.2d	v21, v21, v30
100041280: ad4178bf    	ldp	q31, q30, [x5, #32]
100041284: 4fdf93ab    	fmul.2d	v11, v29, v31[0]
100041288: 4e6bd6d6    	fadd.2d	v22, v22, v11
10004128c: 4fdf9bbf    	fmul.2d	v31, v29, v31[1]
100041290: 4e7fd6f7    	fadd.2d	v23, v23, v31
100041294: 4fde93bf    	fmul.2d	v31, v29, v30[0]
100041298: 4e7fd739    	fadd.2d	v25, v25, v31
10004129c: 4fde9bbe    	fmul.2d	v30, v29, v30[1]
1000412a0: 4e7ed79c    	fadd.2d	v28, v28, v30
1000412a4: ad4278bf    	ldp	q31, q30, [x5, #64]
1000412a8: 4fdf93aa    	fmul.2d	v10, v29, v31[0]
1000412ac: 4e6ad400    	fadd.2d	v0, v0, v10
1000412b0: 4fdf9bbf    	fmul.2d	v31, v29, v31[1]
1000412b4: 4e7fd442    	fadd.2d	v2, v2, v31
1000412b8: 4fde93bf    	fmul.2d	v31, v29, v30[0]
1000412bc: 4e7fd421    	fadd.2d	v1, v1, v31
1000412c0: 4fde9bbe    	fmul.2d	v30, v29, v30[1]
1000412c4: 4e7ed463    	fadd.2d	v3, v3, v30
1000412c8: ad4378bf    	ldp	q31, q30, [x5, #96]
1000412cc: 4fdf93a9    	fmul.2d	v9, v29, v31[0]
1000412d0: 4e69d484    	fadd.2d	v4, v4, v9
1000412d4: 4fdf9bbf    	fmul.2d	v31, v29, v31[1]
1000412d8: 4e7fd4e7    	fadd.2d	v7, v7, v31
1000412dc: 4fde93bf    	fmul.2d	v31, v29, v30[0]
1000412e0: 4e7fd4a5    	fadd.2d	v5, v5, v31
1000412e4: 4fde9bbe    	fmul.2d	v30, v29, v30[1]
1000412e8: 4e7ed718    	fadd.2d	v24, v24, v30
1000412ec: 3dc020be    	ldr	q30, [x5, #128]
1000412f0: 4fde93bf    	fmul.2d	v31, v29, v30[0]
1000412f4: 4e7fd75a    	fadd.2d	v26, v26, v31
1000412f8: 4fde9bbd    	fmul.2d	v29, v29, v30[1]
1000412fc: 4e7dd77b    	fadd.2d	v27, v27, v29
100041300: d10004c6    	sub	x6, x6, #1
100041304: 91002084    	add	x4, x4, #8
100041308: 910240a5    	add	x5, x5, #144
10004130c: b5fffa26    	cbnz	x6, 0x100041250 <_mech_compact_borrowed_f64_packet_v1+0x1d0>
100041310: 6e66de3d    	fmul.2d	v29, v17, v6
100041314: 6e74de34    	fmul.2d	v20, v17, v20
100041318: ad0051fd    	stp	q29, q20, [x15]
10004131c: 6e73de33    	fmul.2d	v19, v17, v19
100041320: 6e75de34    	fmul.2d	v20, v17, v21
100041324: ad0151f3    	stp	q19, q20, [x15, #32]
100041328: 6e76de33    	fmul.2d	v19, v17, v22
10004132c: 6e77de34    	fmul.2d	v20, v17, v23
100041330: ad0251f3    	stp	q19, q20, [x15, #64]
100041334: 6e79de33    	fmul.2d	v19, v17, v25
100041338: 6e7cde34    	fmul.2d	v20, v17, v28
10004133c: ad0351f3    	stp	q19, q20, [x15, #96]
100041340: 6e60de33    	fmul.2d	v19, v17, v0
100041344: 6e62de34    	fmul.2d	v20, v17, v2
100041348: ad0451f3    	stp	q19, q20, [x15, #128]
10004134c: 6e61de33    	fmul.2d	v19, v17, v1
100041350: 6e63de34    	fmul.2d	v20, v17, v3
100041354: ad0551f3    	stp	q19, q20, [x15, #160]
100041358: 6e64de33    	fmul.2d	v19, v17, v4
10004135c: 6e67de34    	fmul.2d	v20, v17, v7
100041360: ad0651f3    	stp	q19, q20, [x15, #192]
100041364: 6e65de33    	fmul.2d	v19, v17, v5
100041368: 6e78de34    	fmul.2d	v20, v17, v24
10004136c: ad0751f3    	stp	q19, q20, [x15, #224]
100041370: 6e7ade33    	fmul.2d	v19, v17, v26
100041374: 6e7bde34    	fmul.2d	v20, v17, v27
100041378: ad0851f3    	stp	q19, q20, [x15, #256]
10004137c: d2800004    	mov	x4, #0
100041380: 3cc003f6    	ldur	q22, [sp]
100041384: d37df085    	lsl	x5, x4, #3
100041388: 8b040e86    	add	x6, x20, x4, lsl #3
10004138c: ad4064d7    	ldp	q23, q25, [x6]
100041390: 4fd792d5    	fmul.2d	v21, v22, v23[0]
100041394: 4e75d615    	fadd.2d	v21, v16, v21
100041398: 4fd79ad7    	fmul.2d	v23, v22, v23[1]
10004139c: 4e77d617    	fadd.2d	v23, v16, v23
1000413a0: 4fd992d8    	fmul.2d	v24, v22, v25[0]
1000413a4: 4e78d618    	fadd.2d	v24, v16, v24
1000413a8: 4fd99ad9    	fmul.2d	v25, v22, v25[1]
1000413ac: 4e79d619    	fadd.2d	v25, v16, v25
1000413b0: ad4170da    	ldp	q26, q28, [x6, #32]
1000413b4: 4fda92d4    	fmul.2d	v20, v22, v26[0]
1000413b8: 4e74d614    	fadd.2d	v20, v16, v20
1000413bc: 4fda9ada    	fmul.2d	v26, v22, v26[1]
1000413c0: 4e7ad61a    	fadd.2d	v26, v16, v26
1000413c4: 4fdc92db    	fmul.2d	v27, v22, v28[0]
1000413c8: 4e7bd61b    	fadd.2d	v27, v16, v27
1000413cc: 4fdc9ad6    	fmul.2d	v22, v22, v28[1]
1000413d0: 4e76d616    	fadd.2d	v22, v16, v22
1000413d4: 3cc103fc    	ldur	q28, [sp, #16]
1000413d8: ad4674de    	ldp	q30, q29, [x6, #192]
1000413dc: 4fde9393    	fmul.2d	v19, v28, v30[0]
1000413e0: 4e73d6b3    	fadd.2d	v19, v21, v19
1000413e4: 4fde9b95    	fmul.2d	v21, v28, v30[1]
1000413e8: 4e75d6f5    	fadd.2d	v21, v23, v21
1000413ec: 4fdd9397    	fmul.2d	v23, v28, v29[0]
1000413f0: 4e77d717    	fadd.2d	v23, v24, v23
1000413f4: 4fdd9b98    	fmul.2d	v24, v28, v29[1]
1000413f8: 4e78d738    	fadd.2d	v24, v25, v24
1000413fc: ad4774d9    	ldp	q25, q29, [x6, #224]
100041400: 4fd9939e    	fmul.2d	v30, v28, v25[0]
100041404: 4e7ed694    	fadd.2d	v20, v20, v30
100041408: 4fd99b99    	fmul.2d	v25, v28, v25[1]
10004140c: 4e79d759    	fadd.2d	v25, v26, v25
100041410: 4fdd939a    	fmul.2d	v26, v28, v29[0]
100041414: 4e7ad77a    	fadd.2d	v26, v27, v26
100041418: 4fdd9b9b    	fmul.2d	v27, v28, v29[1]
10004141c: 4e7bd6d6    	fadd.2d	v22, v22, v27
100041420: 3cc203fb    	ldur	q27, [sp, #32]
100041424: ad4c70dd    	ldp	q29, q28, [x6, #384]
100041428: 4fdd937e    	fmul.2d	v30, v27, v29[0]
10004142c: 4e7ed673    	fadd.2d	v19, v19, v30
100041430: 4fdd9b7d    	fmul.2d	v29, v27, v29[1]
100041434: 4e7dd6b5    	fadd.2d	v21, v21, v29
100041438: 4fdc937d    	fmul.2d	v29, v27, v28[0]
10004143c: 4e7dd6f7    	fadd.2d	v23, v23, v29
100041440: 4fdc9b7c    	fmul.2d	v28, v27, v28[1]
100041444: 4e7cd718    	fadd.2d	v24, v24, v28
100041448: ad4d70dd    	ldp	q29, q28, [x6, #416]
10004144c: 4fdd937e    	fmul.2d	v30, v27, v29[0]
100041450: 4e7ed694    	fadd.2d	v20, v20, v30
100041454: 4fdd9b7d    	fmul.2d	v29, v27, v29[1]
100041458: 4e7dd739    	fadd.2d	v25, v25, v29
10004145c: 4fdc937d    	fmul.2d	v29, v27, v28[0]
100041460: 4e7dd75a    	fadd.2d	v26, v26, v29
100041464: 4fdc9b7b    	fmul.2d	v27, v27, v28[1]
100041468: 4e7bd6d6    	fadd.2d	v22, v22, v27
10004146c: 3cc303fb    	ldur	q27, [sp, #48]
100041470: ad5270dd    	ldp	q29, q28, [x6, #576]
100041474: 4fdd937e    	fmul.2d	v30, v27, v29[0]
100041478: 4e7ed673    	fadd.2d	v19, v19, v30
10004147c: 4fdd9b7d    	fmul.2d	v29, v27, v29[1]
100041480: 4e7dd6b5    	fadd.2d	v21, v21, v29
100041484: 4fdc937d    	fmul.2d	v29, v27, v28[0]
100041488: 4e7dd6f7    	fadd.2d	v23, v23, v29
10004148c: 4fdc9b7c    	fmul.2d	v28, v27, v28[1]
100041490: 4e7cd718    	fadd.2d	v24, v24, v28
100041494: ad5370dd    	ldp	q29, q28, [x6, #608]
100041498: 4fdd937e    	fmul.2d	v30, v27, v29[0]
10004149c: 4e7ed694    	fadd.2d	v20, v20, v30
1000414a0: 4fdd9b7d    	fmul.2d	v29, v27, v29[1]
1000414a4: 4e7dd739    	fadd.2d	v25, v25, v29
1000414a8: 4fdc937d    	fmul.2d	v29, v27, v28[0]
1000414ac: 4e7dd75a    	fadd.2d	v26, v26, v29
1000414b0: 4fdc9b7b    	fmul.2d	v27, v27, v28[1]
1000414b4: 4e7bd6d6    	fadd.2d	v22, v22, v27
1000414b8: 3cc403fc    	ldur	q28, [sp, #64]
1000414bc: ad586cdd    	ldp	q29, q27, [x6, #768]
1000414c0: 4fdd939e    	fmul.2d	v30, v28, v29[0]
1000414c4: 4e7ed673    	fadd.2d	v19, v19, v30
1000414c8: 4fdd9b9d    	fmul.2d	v29, v28, v29[1]
1000414cc: 4e7dd6b5    	fadd.2d	v21, v21, v29
1000414d0: 4fdb939d    	fmul.2d	v29, v28, v27[0]
1000414d4: 4e7dd6f7    	fadd.2d	v23, v23, v29
1000414d8: 4fdb9b9b    	fmul.2d	v27, v28, v27[1]
1000414dc: 4e7bd718    	fadd.2d	v24, v24, v27
1000414e0: ad5974de    	ldp	q30, q29, [x6, #800]
1000414e4: 4fde939b    	fmul.2d	v27, v28, v30[0]
1000414e8: 4e7bd69b    	fadd.2d	v27, v20, v27
1000414ec: 4fde9b94    	fmul.2d	v20, v28, v30[1]
1000414f0: 4e74d739    	fadd.2d	v25, v25, v20
1000414f4: 4fdd9394    	fmul.2d	v20, v28, v29[0]
1000414f8: 4e74d75a    	fadd.2d	v26, v26, v20
1000414fc: 4fdd9b94    	fmul.2d	v20, v28, v29[1]
100041500: 4e74d6dc    	fadd.2d	v28, v22, v20
100041504: 3cc503fd    	ldur	q29, [sp, #80]
100041508: ad5e58d4    	ldp	q20, q22, [x6, #960]
10004150c: 4fd493be    	fmul.2d	v30, v29, v20[0]
100041510: 4e7ed673    	fadd.2d	v19, v19, v30
100041514: 4fd49bb4    	fmul.2d	v20, v29, v20[1]
100041518: 4e74d6b4    	fadd.2d	v20, v21, v20
10004151c: 4fd693b5    	fmul.2d	v21, v29, v22[0]
100041520: 4e75d6f5    	fadd.2d	v21, v23, v21
100041524: 4fd69bb6    	fmul.2d	v22, v29, v22[1]
100041528: 4e76d716    	fadd.2d	v22, v24, v22
10004152c: ad5f78d8    	ldp	q24, q30, [x6, #992]
100041530: 4fd893b7    	fmul.2d	v23, v29, v24[0]
100041534: 4e77d777    	fadd.2d	v23, v27, v23
100041538: 4fd89bb8    	fmul.2d	v24, v29, v24[1]
10004153c: 4e78d738    	fadd.2d	v24, v25, v24
100041540: 4fde93b9    	fmul.2d	v25, v29, v30[0]
100041544: 4e79d759    	fadd.2d	v25, v26, v25
100041548: 4fde9bba    	fmul.2d	v26, v29, v30[1]
10004154c: 4e7ad79a    	fadd.2d	v26, v28, v26
100041550: 3cc603fb    	ldur	q27, [sp, #96]
100041554: 911200ca    	add	x10, x6, #1152
100041558: ad40715d    	ldp	q29, q28, [x10]
10004155c: 4fdd937e    	fmul.2d	v30, v27, v29[0]
100041560: 4e7ed673    	fadd.2d	v19, v19, v30
100041564: 4fdd9b7d    	fmul.2d	v29, v27, v29[1]
100041568: 4e7dd694    	fadd.2d	v20, v20, v29
10004156c: 4fdc937d    	fmul.2d	v29, v27, v28[0]
100041570: 4e7dd6b5    	fadd.2d	v21, v21, v29
100041574: 4fdc9b7c    	fmul.2d	v28, v27, v28[1]
100041578: 4e7cd6d6    	fadd.2d	v22, v22, v28
10004157c: ad41715d    	ldp	q29, q28, [x10, #32]
100041580: 4fdd937e    	fmul.2d	v30, v27, v29[0]
100041584: 4e7ed6f7    	fadd.2d	v23, v23, v30
100041588: 4fdd9b7d    	fmul.2d	v29, v27, v29[1]
10004158c: 4e7dd718    	fadd.2d	v24, v24, v29
100041590: 4fdc937d    	fmul.2d	v29, v27, v28[0]
100041594: 4e7dd739    	fadd.2d	v25, v25, v29
100041598: 4fdc9b7b    	fmul.2d	v27, v27, v28[1]
10004159c: 4e7bd75a    	fadd.2d	v26, v26, v27
1000415a0: 3cc703fb    	ldur	q27, [sp, #112]
1000415a4: ad46715d    	ldp	q29, q28, [x10, #192]
1000415a8: 4fdd9367    	fmul.2d	v7, v27, v29[0]
1000415ac: 4e67d667    	fadd.2d	v7, v19, v7
1000415b0: 4fdd9b73    	fmul.2d	v19, v27, v29[1]
1000415b4: 4e73d693    	fadd.2d	v19, v20, v19
1000415b8: 4fdc9374    	fmul.2d	v20, v27, v28[0]
1000415bc: 4e74d6b4    	fadd.2d	v20, v21, v20
1000415c0: 4fdc9b75    	fmul.2d	v21, v27, v28[1]
1000415c4: 4e75d6d5    	fadd.2d	v21, v22, v21
1000415c8: ad477156    	ldp	q22, q28, [x10, #224]
1000415cc: 4fd69366    	fmul.2d	v6, v27, v22[0]
1000415d0: 4e66d6e6    	fadd.2d	v6, v23, v6
1000415d4: 4fd69b76    	fmul.2d	v22, v27, v22[1]
1000415d8: 4e76d716    	fadd.2d	v22, v24, v22
1000415dc: 4fdc9377    	fmul.2d	v23, v27, v28[0]
1000415e0: 4e77d737    	fadd.2d	v23, v25, v23
1000415e4: 4fdc9b78    	fmul.2d	v24, v27, v28[1]
1000415e8: 4e78d758    	fadd.2d	v24, v26, v24
1000415ec: 3cc803f9    	ldur	q25, [sp, #128]
1000415f0: ad4c695b    	ldp	q27, q26, [x10, #384]
1000415f4: 4fdb9325    	fmul.2d	v5, v25, v27[0]
1000415f8: 4e65d4e5    	fadd.2d	v5, v7, v5
1000415fc: 4fdb9b27    	fmul.2d	v7, v25, v27[1]
100041600: 4e67d667    	fadd.2d	v7, v19, v7
100041604: 4fda9333    	fmul.2d	v19, v25, v26[0]
100041608: 4e73d693    	fadd.2d	v19, v20, v19
10004160c: 4fda9b34    	fmul.2d	v20, v25, v26[1]
100041610: 4e74d6b4    	fadd.2d	v20, v21, v20
100041614: ad4d6955    	ldp	q21, q26, [x10, #416]
100041618: 4fd59324    	fmul.2d	v4, v25, v21[0]
10004161c: 4e64d4c4    	fadd.2d	v4, v6, v4
100041620: 4fd59b26    	fmul.2d	v6, v25, v21[1]
100041624: 4e66d6c6    	fadd.2d	v6, v22, v6
100041628: 4fda9335    	fmul.2d	v21, v25, v26[0]
10004162c: 4e75d6f5    	fadd.2d	v21, v23, v21
100041630: 4fda9b36    	fmul.2d	v22, v25, v26[1]
100041634: 4e76d716    	fadd.2d	v22, v24, v22
100041638: 3cc903f7    	ldur	q23, [sp, #144]
10004163c: ad526159    	ldp	q25, q24, [x10, #576]
100041640: 4fd992e3    	fmul.2d	v3, v23, v25[0]
100041644: 4e63d4a3    	fadd.2d	v3, v5, v3
100041648: 4fd99ae5    	fmul.2d	v5, v23, v25[1]
10004164c: 4e65d4e5    	fadd.2d	v5, v7, v5
100041650: 4fd892e7    	fmul.2d	v7, v23, v24[0]
100041654: 4e67d667    	fadd.2d	v7, v19, v7
100041658: 4fd89af3    	fmul.2d	v19, v23, v24[1]
10004165c: 4e73d693    	fadd.2d	v19, v20, v19
100041660: ad535158    	ldp	q24, q20, [x10, #608]
100041664: 4fd892e2    	fmul.2d	v2, v23, v24[0]
100041668: 4e62d482    	fadd.2d	v2, v4, v2
10004166c: 4fd89ae4    	fmul.2d	v4, v23, v24[1]
100041670: 4e64d4c4    	fadd.2d	v4, v6, v4
100041674: 4fd492e6    	fmul.2d	v6, v23, v20[0]
100041678: 4e66d6a6    	fadd.2d	v6, v21, v6
10004167c: 4fd49af4    	fmul.2d	v20, v23, v20[1]
100041680: 4e74d6d4    	fadd.2d	v20, v22, v20
100041684: 3cca03f6    	ldur	q22, [sp, #160]
100041688: ad585557    	ldp	q23, q21, [x10, #768]
10004168c: 4fd792c1    	fmul.2d	v1, v22, v23[0]
100041690: 4e61d461    	fadd.2d	v1, v3, v1
100041694: 4fd79ac3    	fmul.2d	v3, v22, v23[1]
100041698: 4e63d4a3    	fadd.2d	v3, v5, v3
10004169c: 4fd592c5    	fmul.2d	v5, v22, v21[0]
1000416a0: 4e65d4e5    	fadd.2d	v5, v7, v5
1000416a4: 4fd59ac7    	fmul.2d	v7, v22, v21[1]
1000416a8: 4e67d667    	fadd.2d	v7, v19, v7
1000416ac: ad595d40    	ldp	q0, q23, [x10, #800]
1000416b0: 4fc092d3    	fmul.2d	v19, v22, v0[0]
1000416b4: 4e73d453    	fadd.2d	v19, v2, v19
1000416b8: 4fc09ac0    	fmul.2d	v0, v22, v0[1]
1000416bc: 4e60d495    	fadd.2d	v21, v4, v0
1000416c0: 4fd792c0    	fmul.2d	v0, v22, v23[0]
1000416c4: 4e60d4c6    	fadd.2d	v6, v6, v0
1000416c8: 4fd79ac0    	fmul.2d	v0, v22, v23[1]
1000416cc: 4e60d694    	fadd.2d	v20, v20, v0
1000416d0: 3ccb03f6    	ldur	q22, [sp, #176]
1000416d4: ad5e1142    	ldp	q2, q4, [x10, #960]
1000416d8: 4fc292c0    	fmul.2d	v0, v22, v2[0]
1000416dc: 4e60d420    	fadd.2d	v0, v1, v0
1000416e0: 4fc29ac1    	fmul.2d	v1, v22, v2[1]
1000416e4: 4e61d461    	fadd.2d	v1, v3, v1
1000416e8: 4fc492c2    	fmul.2d	v2, v22, v4[0]
1000416ec: 4e62d4a2    	fadd.2d	v2, v5, v2
1000416f0: 4fc49ac3    	fmul.2d	v3, v22, v4[1]
1000416f4: 4e63d4e3    	fadd.2d	v3, v7, v3
1000416f8: ad5f1d45    	ldp	q5, q7, [x10, #992]
1000416fc: 4fc592c4    	fmul.2d	v4, v22, v5[0]
100041700: 4e64d664    	fadd.2d	v4, v19, v4
100041704: 4fc59ac5    	fmul.2d	v5, v22, v5[1]
100041708: 4e65d6a5    	fadd.2d	v5, v21, v5
10004170c: 4fc792d3    	fmul.2d	v19, v22, v7[0]
100041710: 4e73d4c6    	fadd.2d	v6, v6, v19
100041714: 4fc79ac7    	fmul.2d	v7, v22, v7[1]
100041718: 4e67d687    	fadd.2d	v7, v20, v7
10004171c: 3ccc03f3    	ldur	q19, [sp, #192]
100041720: 912400c6    	add	x6, x6, #2304
100041724: ad4050d5    	ldp	q21, q20, [x6]
100041728: 4fd59276    	fmul.2d	v22, v19, v21[0]
10004172c: 4e76d400    	fadd.2d	v0, v0, v22
100041730: 4fd59a75    	fmul.2d	v21, v19, v21[1]
100041734: 4e75d421    	fadd.2d	v1, v1, v21
100041738: 4fd49275    	fmul.2d	v21, v19, v20[0]
10004173c: 4e75d442    	fadd.2d	v2, v2, v21
100041740: 4fd49a74    	fmul.2d	v20, v19, v20[1]
100041744: 4e74d463    	fadd.2d	v3, v3, v20
100041748: ad4150d5    	ldp	q21, q20, [x6, #32]
10004174c: 4fd59276    	fmul.2d	v22, v19, v21[0]
100041750: 4e76d484    	fadd.2d	v4, v4, v22
100041754: 4fd59a75    	fmul.2d	v21, v19, v21[1]
100041758: 4e75d4a5    	fadd.2d	v5, v5, v21
10004175c: 4fd49275    	fmul.2d	v21, v19, v20[0]
100041760: 4e75d4c6    	fadd.2d	v6, v6, v21
100041764: 4fd49a73    	fmul.2d	v19, v19, v20[1]
100041768: 4e73d4e7    	fadd.2d	v7, v7, v19
10004176c: 3ccd03f3    	ldur	q19, [sp, #208]
100041770: ad4650d5    	ldp	q21, q20, [x6, #192]
100041774: 4fd59276    	fmul.2d	v22, v19, v21[0]
100041778: 4e76d400    	fadd.2d	v0, v0, v22
10004177c: 4fd59a75    	fmul.2d	v21, v19, v21[1]
100041780: 4e75d421    	fadd.2d	v1, v1, v21
100041784: 4fd49275    	fmul.2d	v21, v19, v20[0]
100041788: 4e75d442    	fadd.2d	v2, v2, v21
10004178c: 4fd49a74    	fmul.2d	v20, v19, v20[1]
100041790: 4e74d463    	fadd.2d	v3, v3, v20
100041794: ad4750d5    	ldp	q21, q20, [x6, #224]
100041798: 4fd59276    	fmul.2d	v22, v19, v21[0]
10004179c: 4e76d484    	fadd.2d	v4, v4, v22
1000417a0: 4fd59a75    	fmul.2d	v21, v19, v21[1]
1000417a4: 4e75d4a5    	fadd.2d	v5, v5, v21
1000417a8: 4fd49275    	fmul.2d	v21, v19, v20[0]
1000417ac: 4e75d4c6    	fadd.2d	v6, v6, v21
1000417b0: 4fd49a73    	fmul.2d	v19, v19, v20[1]
1000417b4: 4e73d4e7    	fadd.2d	v7, v7, v19
1000417b8: 3cce03f3    	ldur	q19, [sp, #224]
1000417bc: ad4c50d5    	ldp	q21, q20, [x6, #384]
1000417c0: 4fd59276    	fmul.2d	v22, v19, v21[0]
1000417c4: 4e76d400    	fadd.2d	v0, v0, v22
1000417c8: 4fd59a75    	fmul.2d	v21, v19, v21[1]
1000417cc: 4e75d421    	fadd.2d	v1, v1, v21
1000417d0: 4fd49275    	fmul.2d	v21, v19, v20[0]
1000417d4: 4e75d442    	fadd.2d	v2, v2, v21
1000417d8: 4fd49a74    	fmul.2d	v20, v19, v20[1]
1000417dc: 4e74d463    	fadd.2d	v3, v3, v20
1000417e0: ad4d50d5    	ldp	q21, q20, [x6, #416]
1000417e4: 4fd59276    	fmul.2d	v22, v19, v21[0]
1000417e8: 4e76d484    	fadd.2d	v4, v4, v22
1000417ec: 4fd59a75    	fmul.2d	v21, v19, v21[1]
1000417f0: 4e75d4a5    	fadd.2d	v5, v5, v21
1000417f4: 4fd49275    	fmul.2d	v21, v19, v20[0]
1000417f8: 4e75d4c6    	fadd.2d	v6, v6, v21
1000417fc: 4fd49a73    	fmul.2d	v19, v19, v20[1]
100041800: 4e73d4e7    	fadd.2d	v7, v7, v19
100041804: 3ccf03f3    	ldur	q19, [sp, #240]
100041808: ad5250d5    	ldp	q21, q20, [x6, #576]
10004180c: 4fd59276    	fmul.2d	v22, v19, v21[0]
100041810: 4e76d400    	fadd.2d	v0, v0, v22
100041814: 4fd59a75    	fmul.2d	v21, v19, v21[1]
100041818: 4e75d421    	fadd.2d	v1, v1, v21
10004181c: 4fd49275    	fmul.2d	v21, v19, v20[0]
100041820: 4e75d442    	fadd.2d	v2, v2, v21
100041824: 4fd49a74    	fmul.2d	v20, v19, v20[1]
100041828: 4e74d463    	fadd.2d	v3, v3, v20
10004182c: ad5350d5    	ldp	q21, q20, [x6, #608]
100041830: 4fd59276    	fmul.2d	v22, v19, v21[0]
100041834: 4e76d484    	fadd.2d	v4, v4, v22
100041838: 4fd59a75    	fmul.2d	v21, v19, v21[1]
10004183c: 4e75d4a5    	fadd.2d	v5, v5, v21
100041840: 4fd49275    	fmul.2d	v21, v19, v20[0]
100041844: 4e75d4c6    	fadd.2d	v6, v6, v21
100041848: 4fd49a73    	fmul.2d	v19, v19, v20[1]
10004184c: 4e73d4e7    	fadd.2d	v7, v7, v19
100041850: 3dc043f6    	ldr	q22, [sp, #256]
100041854: ad584cd4    	ldp	q20, q19, [x6, #768]
100041858: 4fd492d5    	fmul.2d	v21, v22, v20[0]
10004185c: 4e75d400    	fadd.2d	v0, v0, v21
100041860: 4fd49ad4    	fmul.2d	v20, v22, v20[1]
100041864: 4e74d421    	fadd.2d	v1, v1, v20
100041868: 4fd392d4    	fmul.2d	v20, v22, v19[0]
10004186c: 4e74d442    	fadd.2d	v2, v2, v20
100041870: 4fd39ad3    	fmul.2d	v19, v22, v19[1]
100041874: 4e73d463    	fadd.2d	v3, v3, v19
100041878: ad595cd4    	ldp	q20, q23, [x6, #800]
10004187c: 4fd492d3    	fmul.2d	v19, v22, v20[0]
100041880: 4e73d493    	fadd.2d	v19, v4, v19
100041884: 4fd49ac4    	fmul.2d	v4, v22, v20[1]
100041888: 4e64d4b4    	fadd.2d	v20, v5, v4
10004188c: 4fd792c4    	fmul.2d	v4, v22, v23[0]
100041890: 4e64d4d5    	fadd.2d	v21, v6, v4
100041894: 4fd79ac4    	fmul.2d	v4, v22, v23[1]
100041898: 4e64d4f6    	fadd.2d	v22, v7, v4
10004189c: 3dc047f7    	ldr	q23, [sp, #272]
1000418a0: ad5e1cc5    	ldp	q5, q7, [x6, #960]
1000418a4: 4fc592e4    	fmul.2d	v4, v23, v5[0]
1000418a8: 4e64d404    	fadd.2d	v4, v0, v4
1000418ac: 4fc59ae0    	fmul.2d	v0, v23, v5[1]
1000418b0: 4e60d426    	fadd.2d	v6, v1, v0
1000418b4: 4fc792e0    	fmul.2d	v0, v23, v7[0]
1000418b8: 4e60d445    	fadd.2d	v5, v2, v0
1000418bc: 4fc79ae0    	fmul.2d	v0, v23, v7[1]
1000418c0: 4e60d467    	fadd.2d	v7, v3, v0
1000418c4: ad5f0cc1    	ldp	q1, q3, [x6, #992]
1000418c8: 4fc192e0    	fmul.2d	v0, v23, v1[0]
1000418cc: 4e60d660    	fadd.2d	v0, v19, v0
1000418d0: 4fc19ae1    	fmul.2d	v1, v23, v1[1]
1000418d4: 4e61d682    	fadd.2d	v2, v20, v1
1000418d8: 4fc392e1    	fmul.2d	v1, v23, v3[0]
1000418dc: 4e61d6a1    	fadd.2d	v1, v21, v1
1000418e0: 4fc39ae3    	fmul.2d	v3, v23, v3[1]
1000418e4: 4e63d6c3    	fadd.2d	v3, v22, v3
1000418e8: 3ce56ab3    	ldr	q19, [x21, x5]
1000418ec: 91000881    	add	x1, x4, #2
1000418f0: d37df021    	lsl	x1, x1, #3
1000418f4: 3ce16ab4    	ldr	q20, [x21, x1]
1000418f8: 4ec61895    	uzp1.2d	v21, v4, v6
1000418fc: 6e73de53    	fmul.2d	v19, v18, v19
100041900: 4e73d6b3    	fadd.2d	v19, v21, v19
100041904: 4ec718b5    	uzp1.2d	v21, v5, v7
100041908: 6e74de54    	fmul.2d	v20, v18, v20
10004190c: 4e74d6b4    	fadd.2d	v20, v21, v20
100041910: 8b040c61    	add	x1, x3, x4, lsl #3
100041914: ad005033    	stp	q19, q20, [x1]
100041918: 91006081    	add	x1, x4, #24
10004191c: d37df025    	lsl	x5, x1, #3
100041920: 3ce56ab3    	ldr	q19, [x21, x5]
100041924: 91006885    	add	x5, x4, #26
100041928: d37df0a5    	lsl	x5, x5, #3
10004192c: 3ce56ab4    	ldr	q20, [x21, x5]
100041930: 4ec65884    	uzp2.2d	v4, v4, v6
100041934: 6e73de46    	fmul.2d	v6, v18, v19
100041938: 4e66d484    	fadd.2d	v4, v4, v6
10004193c: 4ec758a5    	uzp2.2d	v5, v5, v7
100041940: 6e74de46    	fmul.2d	v6, v18, v20
100041944: 4e66d4a5    	fadd.2d	v5, v5, v6
100041948: 8b010c61    	add	x1, x3, x1, lsl #3
10004194c: ad001424    	stp	q4, q5, [x1]
100041950: 91001081    	add	x1, x4, #4
100041954: d37df025    	lsl	x5, x1, #3
100041958: 3ce56aa4    	ldr	q4, [x21, x5]
10004195c: 91001885    	add	x5, x4, #6
100041960: d37df0a5    	lsl	x5, x5, #3
100041964: 3ce56aa5    	ldr	q5, [x21, x5]
100041968: 4ec21806    	uzp1.2d	v6, v0, v2
10004196c: 6e64de44    	fmul.2d	v4, v18, v4
100041970: 4e64d4c4    	fadd.2d	v4, v6, v4
100041974: 4ec31826    	uzp1.2d	v6, v1, v3
100041978: 6e65de45    	fmul.2d	v5, v18, v5
10004197c: 4e65d4c5    	fadd.2d	v5, v6, v5
100041980: 8b010c61    	add	x1, x3, x1, lsl #3
100041984: ad001424    	stp	q4, q5, [x1]
100041988: 91007081    	add	x1, x4, #28
10004198c: d37df025    	lsl	x5, x1, #3
100041990: 3ce56aa4    	ldr	q4, [x21, x5]
100041994: 91007885    	add	x5, x4, #30
100041998: d37df0a5    	lsl	x5, x5, #3
10004199c: 3ce56aa5    	ldr	q5, [x21, x5]
1000419a0: 4ec25800    	uzp2.2d	v0, v0, v2
1000419a4: 6e64de42    	fmul.2d	v2, v18, v4
1000419a8: 4e62d400    	fadd.2d	v0, v0, v2
1000419ac: 4ec35821    	uzp2.2d	v1, v1, v3
1000419b0: 6e65de42    	fmul.2d	v2, v18, v5
1000419b4: 4e62d421    	fadd.2d	v1, v1, v2
1000419b8: 8b010c61    	add	x1, x3, x1, lsl #3
1000419bc: ad000420    	stp	q0, q1, [x1]
1000419c0: 91002084    	add	x4, x4, #8
1000419c4: f100609f    	cmp	x4, #24
1000419c8: 54ffcdc3    	b.lo	0x100041380 <_mech_compact_borrowed_f64_packet_v1+0x300>
1000419cc: d1000442    	sub	x2, x2, #1
1000419d0: 910582d6    	add	x22, x22, #352
1000419d4: 91060063    	add	x3, x3, #384
1000419d8: 910602b5    	add	x21, x21, #384
1000419dc: b5ffbdc2    	cbnz	x2, 0x100041194 <_mech_compact_borrowed_f64_packet_v1+0x114>
1000419e0: aa1903e2    	mov	x2, x25
1000419e4: f9000040    	str	x0, [x2]
1000419e8: d2803000    	mov	x0, #384
1000419ec: f9000440    	str	x0, [x2, #8]
1000419f0: f9000840    	str	x0, [x2, #16]
1000419f4: d2800200    	mov	x0, #16
1000419f8: f9000c40    	str	x0, [x2, #24]
1000419fc: d2800300    	mov	x0, #24
100041a00: f9001040    	str	x0, [x2, #32]
100041a04: aa0703e1    	mov	x1, x7
100041a08: f9001441    	str	x1, [x2, #40]
100041a0c: d2800001    	mov	x1, #0
100041a10: aa0103e0    	mov	x0, x1
100041a14: 910483ff    	add	sp, sp, #288
100041a18: 6cc12be9    	ldp	d9, d10, [sp], #16
100041a1c: 6cc133eb    	ldp	d11, d12, [sp], #16
100041a20: a8c153f3    	ldp	x19, x20, [sp], #16
100041a24: a8c15bf5    	ldp	x21, x22, [sp], #16
100041a28: a8c163f7    	ldp	x23, x24, [sp], #16
100041a2c: a8c16bf9    	ldp	x25, x26, [sp], #16
100041a30: f84107fb    	ldr	x27, [sp], #16
100041a34: a8c17bfd    	ldp	x29, x30, [sp], #16
100041a38: d65f0fff    	retab
100041a3c: 97ffefb1    	bl	0x10003d900 <_mech_compact_generic_borrowed_product>
100041a40: 910483ff    	add	sp, sp, #288
100041a44: 6cc12be9    	ldp	d9, d10, [sp], #16
100041a48: 6cc133eb    	ldp	d11, d12, [sp], #16
100041a4c: a8c153f3    	ldp	x19, x20, [sp], #16
100041a50: a8c15bf5    	ldp	x21, x22, [sp], #16
100041a54: a8c163f7    	ldp	x23, x24, [sp], #16
100041a58: a8c16bf9    	ldp	x25, x26, [sp], #16
100041a5c: f84107fb    	ldr	x27, [sp], #16
100041a60: a8c17bfd    	ldp	x29, x30, [sp], #16
100041a64: d65f0fff    	retab
100041a68: aa1a03e0    	mov	x0, x26
100041a6c: aa1b03e1    	mov	x1, x27
100041a70: aa1903e2    	mov	x2, x25
100041a74: 17fffff2    	b	0x100041a3c <_mech_compact_borrowed_f64_packet_v1+0x9bc>
100041a78: aa1a03e0    	mov	x0, x26
100041a7c: aa1b03e1    	mov	x1, x27
100041a80: 17ffffef    	b	0x100041a3c <_mech_compact_borrowed_f64_packet_v1+0x9bc>
		...
100041a90: 00000010    	udf	#16
100041a94: 00000000    	udf	#0
100041a98: 00000016    	udf	#22
100041a9c: 00000000    	udf	#0
100041aa0: 00000016    	udf	#22
100041aa4: 00000000    	udf	#0
100041aa8: 00000012    	udf	#18
100041aac: 00000000    	udf	#0
100041ab0: 00000012    	udf	#18
100041ab4: 00000000    	udf	#0
100041ab8: 00000018    	udf	#24
100041abc: 00000000    	udf	#0
100041ac0: 00000010    	udf	#16
100041ac4: 00000000    	udf	#0
100041ac8: 00000018    	udf	#24
100041acc: 00000000    	udf	#0
