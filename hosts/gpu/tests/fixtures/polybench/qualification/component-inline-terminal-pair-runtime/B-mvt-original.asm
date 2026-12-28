
/private/tmp/mech-polybench-optimization/inline-terminal-pair-runtime-scoped/focused/arm/whole/arm/mvt/original/worker:	file format mach-o arm64

Disassembly of section __TEXT,__text:

000000010000302c <_mech_compact_free>:
10000302c: b40002a0    	cbz	x0, 0x100003080 <_mech_compact_free+0x54>
100003030: b40004a1    	cbz	x1, 0x1000030c4 <_mech_compact_free+0x98>
100003034: f9400028    	ldr	x8, [x1]
100003038: b5000468    	cbnz	x8, 0x1000030c4 <_mech_compact_free+0x98>
10000303c: f9401428    	ldr	x8, [x1, #40]
100003040: f9400429    	ldr	x9, [x1, #8]
100003044: f100053f    	cmp	x9, #1
100003048: 54000240    	b.eq	0x100003090 <_mech_compact_free+0x64>
10000304c: b50003c9    	cbnz	x9, 0x1000030c4 <_mech_compact_free+0x98>
100003050: f1004d1f    	cmp	x8, #19
100003054: 54000381    	b.ne	0x1000030c4 <_mech_compact_free+0x98>
100003058: f9400c08    	ldr	x8, [x0, #24]
10000305c: eb01011f    	cmp	x8, x1
100003060: 54000321    	b.ne	0x1000030c4 <_mech_compact_free+0x98>
100003064: f9000c1f    	str	xzr, [x0, #24]
100003068: f9400c29    	ldr	x9, [x1, #24]
10000306c: f9402c0a    	ldr	x10, [x0, #88]
100003070: cb090d49    	sub	x9, x10, x9, lsl #3
100003074: f9002c09    	str	x9, [x0, #88]
100003078: d2800000    	mov	x0, #0
10000307c: d65f03c0    	ret
100003080: 52928068    	mov	w8, #37891
100003084: 72a00028    	movk	w8, #1, lsl #16
100003088: aa0803e0    	mov	x0, x8
10000308c: d65f03c0    	ret
100003090: f100511f    	cmp	x8, #20
100003094: 54000181    	b.ne	0x1000030c4 <_mech_compact_free+0x98>
100003098: b2400028    	orr	x8, x1, #0x1
10000309c: f9401409    	ldr	x9, [x0, #40]
1000030a0: eb08013f    	cmp	x9, x8
1000030a4: 54000101    	b.ne	0x1000030c4 <_mech_compact_free+0x98>
1000030a8: f900141f    	str	xzr, [x0, #40]
1000030ac: f9400c29    	ldr	x9, [x1, #24]
1000030b0: f9402c0a    	ldr	x10, [x0, #88]
1000030b4: cb090d49    	sub	x9, x10, x9, lsl #3
1000030b8: f9002c09    	str	x9, [x0, #88]
1000030bc: d2800000    	mov	x0, #0
1000030c0: d65f03c0    	ret
1000030c4: 1400e909    	b	0x10003d4e8 <__RNvNtCstlmcjI6hCd_4main15compact_runtime19release_final_owner>

0000000100004644 <_mech_compact_allocate_owned_inline_f64_output_pair>:
100004644: b4000700    	cbz	x0, 0x100004724 <_mech_compact_allocate_owned_inline_f64_output_pair+0xe0>
100004648: d1000428    	sub	x8, x1, #1
10000464c: f101c51f    	cmp	x8, #113
100004650: 540006e8    	b.hi	0x10000472c <_mech_compact_allocate_owned_inline_f64_output_pair+0xe8>
100004654: d1000448    	sub	x8, x2, #1
100004658: f101c51f    	cmp	x8, #113
10000465c: 54000688    	b.hi	0x10000472c <_mech_compact_allocate_owned_inline_f64_output_pair+0xe8>
100004660: d37df029    	lsl	x9, x1, #3
100004664: d37df04a    	lsl	x10, x2, #3
100004668: 11003d28    	add	w8, w9, #15
10000466c: 927c190b    	and	x11, x8, #0x7f0
100004670: 8b0b0148    	add	x8, x10, x11
100004674: 9101c108    	add	x8, x8, #112
100004678: f9400c0c    	ldr	x12, [x0, #24]
10000467c: f940140d    	ldr	x13, [x0, #40]
100004680: f110011f    	cmp	x8, #1024
100004684: fa409980    	ccmp	x12, #0, #0, ls
100004688: fa4009a0    	ccmp	x13, #0, #0, eq
10000468c: 54000501    	b.ne	0x10000472c <_mech_compact_allocate_owned_inline_f64_output_pair+0xe8>
100004690: f9401008    	ldr	x8, [x0, #32]
100004694: b40004c8    	cbz	x8, 0x10000472c <_mech_compact_allocate_owned_inline_f64_output_pair+0xe8>
100004698: 370004a8    	tbnz	w8, #0, 0x10000472c <_mech_compact_allocate_owned_inline_f64_output_pair+0xe8>
10000469c: d00001ec    	adrp	x12, 0x100042000 <__RNvNtCstlmcjI6hCd_4main9automatic3run+0x64>
1000046a0: 3dc17980    	ldr	q0, [x12, #1504]
1000046a4: 3c830d00    	str	q0, [x8, #48]!
1000046a8: 9101c10c    	add	x12, x8, #112
1000046ac: 8b0b018b    	add	x11, x12, x11
1000046b0: a901050c    	stp	x12, x1, [x8, #16]
1000046b4: b000020c    	adrp	x12, 0x100045000 <__RNvNtCstlmcjI6hCd_4main9automatic3run+0x88>
1000046b8: 3dc3cd80    	ldr	q0, [x12, #3888]
1000046bc: 5280002c    	mov	w12, #1
1000046c0: 4e080d81    	dup.2d	v1, x12
1000046c4: ad010500    	stp	q0, q1, [x8, #32]
1000046c8: a904090b    	stp	x11, x2, [x8, #64]
1000046cc: b000020b    	adrp	x11, 0x100045000 <__RNvNtCstlmcjI6hCd_4main9automatic3run+0xa0>
1000046d0: 3dc3d160    	ldr	q0, [x11, #3904]
1000046d4: 3d801500    	str	q0, [x8, #80]
1000046d8: f900311f    	str	xzr, [x8, #96]
1000046dc: 5280004b    	mov	w11, #2
1000046e0: 3901a10b    	strb	w11, [x8, #104]
1000046e4: f9000c08    	str	x8, [x0, #24]
1000046e8: 9100c50c    	add	x12, x8, #49
1000046ec: f900140c    	str	x12, [x0, #40]
1000046f0: 3cc38000    	ldur	q0, [x0, #56]
1000046f4: 4e080d61    	dup.2d	v1, x11
1000046f8: a945b00b    	ldp	x11, x12, [x0, #88]
1000046fc: 8b090149    	add	x9, x10, x9
100004700: 8b09016a    	add	x10, x11, x9
100004704: 4e181d21    	mov.d	v1[1], x9
100004708: 4ee18400    	add.2d	v0, v0, v1
10000470c: 3c838000    	stur	q0, [x0, #56]
100004710: eb0c015f    	cmp	x10, x12
100004714: 9a8c8149    	csel	x9, x10, x12, hi
100004718: a905a40a    	stp	x10, x9, [x0, #88]
10000471c: aa0803e0    	mov	x0, x8
100004720: d65f03c0    	ret
100004724: d2800000    	mov	x0, #0
100004728: d65f03c0    	ret
10000472c: 1400e41a    	b	0x10003d794 <__RNvNtNtCstlmcjI6hCd_4main15compact_runtime15f64_output_pair24allocate_owned_pair_slow>
