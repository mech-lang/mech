
/private/tmp/mech-polybench-optimization/projection-residual-validation-coverage/qualified/arm/whole/arm/bicg/original/worker:	file format mach-o arm64

Disassembly of section __TEXT,__text:

0000000100004f80 <_mech_compact_free>:
100004f80: b4000100    	cbz	x0, 0x100004fa0 <_mech_compact_free+0x20>
100004f84: a9bf7bfd    	stp	x29, x30, [sp, #-16]!
100004f88: 910003fd    	mov	x29, sp
100004f8c: 97fffd4f    	bl	0x1000044c8 <__RNvMs0_NtCstlmcjI6hCd_4main15compact_runtimeNtB5_4Heap7release>
100004f90: 7200001f    	tst	w0, #0x1
100004f94: 9a9f1020    	csel	x0, x1, xzr, ne
100004f98: a8c17bfd    	ldp	x29, x30, [sp], #16
100004f9c: d65f03c0    	ret
100004fa0: 52928060    	mov	w0, #37891
100004fa4: 72a00020    	movk	w0, #1, lsl #16
100004fa8: d65f03c0    	ret

0000000100007578 <_mech_compact_allocate_owned_inline_f64_output_pair>:
100007578: a9bb67fa    	stp	x26, x25, [sp, #-80]!
10000757c: a9015ff8    	stp	x24, x23, [sp, #16]
100007580: a90257f6    	stp	x22, x21, [sp, #32]
100007584: a9034ff4    	stp	x20, x19, [sp, #48]
100007588: a9047bfd    	stp	x29, x30, [sp, #64]
10000758c: 910103fd    	add	x29, sp, #64
100007590: b40004e0    	cbz	x0, 0x10000762c <_mech_compact_allocate_owned_inline_f64_output_pair+0xb4>
100007594: f9401008    	ldr	x8, [x0, #32]
100007598: 37000468    	tbnz	w8, #0, 0x100007624 <_mech_compact_allocate_owned_inline_f64_output_pair+0xac>
10000759c: d2800013    	mov	x19, #0
1000075a0: b4000481    	cbz	x1, 0x100007630 <_mech_compact_allocate_owned_inline_f64_output_pair+0xb8>
1000075a4: b4000462    	cbz	x2, 0x100007630 <_mech_compact_allocate_owned_inline_f64_output_pair+0xb8>
1000075a8: aa010049    	orr	x9, x2, x1
1000075ac: d37dfd29    	lsr	x9, x9, #61
1000075b0: b50003e9    	cbnz	x9, 0x10000762c <_mech_compact_allocate_owned_inline_f64_output_pair+0xb4>
1000075b4: d37df036    	lsl	x22, x1, #3
1000075b8: aa1603f5    	mov	x21, x22
1000075bc: 360000a1    	tbz	w1, #0, 0x1000075d0 <_mech_compact_allocate_owned_inline_f64_output_pair+0x58>
1000075c0: 927ceec9    	and	x9, x22, #0xfffffffffffffff0
1000075c4: 91004135    	add	x21, x9, #16
1000075c8: eb1602bf    	cmp	x21, x22
1000075cc: 54000303    	b.lo	0x10000762c <_mech_compact_allocate_owned_inline_f64_output_pair+0xb4>
1000075d0: b101c6bf    	cmn	x21, #113
1000075d4: 540002c8    	b.hi	0x10000762c <_mech_compact_allocate_owned_inline_f64_output_pair+0xb4>
1000075d8: d2800013    	mov	x19, #0
1000075dc: d37df057    	lsl	x23, x2, #3
1000075e0: 9101c2a9    	add	x9, x21, #112
1000075e4: 8b170134    	add	x20, x9, x23
1000075e8: eb09029f    	cmp	x20, x9
1000075ec: 54000223    	b.lo	0x100007630 <_mech_compact_allocate_owned_inline_f64_output_pair+0xb8>
1000075f0: b27cebe9    	mov	x9, #9223372036854775792
1000075f4: eb09029f    	cmp	x20, x9
1000075f8: 540001c8    	b.hi	0x100007630 <_mech_compact_allocate_owned_inline_f64_output_pair+0xb8>
1000075fc: b4000288    	cbz	x8, 0x10000764c <_mech_compact_allocate_owned_inline_f64_output_pair+0xd4>
100007600: f110029f    	cmp	x20, #1024
100007604: 54000248    	b.hi	0x10000764c <_mech_compact_allocate_owned_inline_f64_output_pair+0xd4>
100007608: f9400c09    	ldr	x9, [x0, #24]
10000760c: b5000209    	cbnz	x9, 0x10000764c <_mech_compact_allocate_owned_inline_f64_output_pair+0xd4>
100007610: f9401409    	ldr	x9, [x0, #40]
100007614: b50001c9    	cbnz	x9, 0x10000764c <_mech_compact_allocate_owned_inline_f64_output_pair+0xd4>
100007618: d2800014    	mov	x20, #0
10000761c: 9100c113    	add	x19, x8, #48
100007620: 14000017    	b	0x10000767c <_mech_compact_allocate_owned_inline_f64_output_pair+0x104>
100007624: f100051f    	cmp	x8, #1
100007628: 540008c9    	b.ls	0x100007740 <_mech_compact_allocate_owned_inline_f64_output_pair+0x1c8>
10000762c: d2800013    	mov	x19, #0
100007630: aa1303e0    	mov	x0, x19
100007634: a9447bfd    	ldp	x29, x30, [sp, #64]
100007638: a9434ff4    	ldp	x20, x19, [sp, #48]
10000763c: a94257f6    	ldp	x22, x21, [sp, #32]
100007640: a9415ff8    	ldp	x24, x23, [sp, #16]
100007644: a8c567fa    	ldp	x26, x25, [sp], #80
100007648: d65f03c0    	ret
10000764c: aa0003f8    	mov	x24, x0
100007650: aa0203f3    	mov	x19, x2
100007654: aa0103f9    	mov	x25, x1
100007658: 94000041    	bl	0x10000775c <__RNvCsfBzVIH1HIC6_7___rustc35___rust_no_alloc_shim_is_unstable_v2>
10000765c: aa1403e0    	mov	x0, x20
100007660: 52800201    	mov	w1, #16
100007664: 9400003a    	bl	0x10000774c <__RNvCsfBzVIH1HIC6_7___rustc12___rust_alloc>
100007668: aa1903e1    	mov	x1, x25
10000766c: aa1303e2    	mov	x2, x19
100007670: aa0003f3    	mov	x19, x0
100007674: aa1803e0    	mov	x0, x24
100007678: b4fffdd3    	cbz	x19, 0x100007630 <_mech_compact_allocate_owned_inline_f64_output_pair+0xb8>
10000767c: 9101c268    	add	x8, x19, #112
100007680: 8b150109    	add	x9, x8, x21
100007684: f00001ca    	adrp	x10, 0x100042000 <__RINvMs0_NtNtCs9RxLyoazt6C_6object4read7archiveNtB6_13ArchiveMember5parseRShECsgirOGyZpP7g_3std+0x4>
100007688: 3dc2d940    	ldr	q0, [x10, #2912]
10000768c: 3d800260    	str	q0, [x19]
100007690: a9010668    	stp	x8, x1, [x19, #16]
100007694: d0000208    	adrp	x8, 0x100049000 <__RINvMs0_NtNtCs9RxLyoazt6C_6object4read7archiveNtB6_13ArchiveMember5parseRShECsgirOGyZpP7g_3std+0x30>
100007698: 3dc2f101    	ldr	q1, [x8, #3008]
10000769c: 3d800a61    	str	q1, [x19, #32]
1000076a0: aa1303f5    	mov	x21, x19
1000076a4: 3c830ea0    	str	q0, [x21, #48]!
1000076a8: a9040a69    	stp	x9, x2, [x19, #64]
1000076ac: d0000208    	adrp	x8, 0x100049000 <__RINvMs0_NtNtCs9RxLyoazt6C_6object4read7archiveNtB6_13ArchiveMember5parseRShECsgirOGyZpP7g_3std+0x48>
1000076b0: 3dc2f500    	ldr	q0, [x8, #3024]
1000076b4: 3d801660    	str	q0, [x19, #80]
1000076b8: f9003274    	str	x20, [x19, #96]
1000076bc: 52800048    	mov	w8, #2
1000076c0: 3901a268    	strb	w8, [x19, #104]
1000076c4: f9400c08    	ldr	x8, [x0, #24]
1000076c8: b5000068    	cbnz	x8, 0x1000076d4 <_mech_compact_allocate_owned_inline_f64_output_pair+0x15c>
1000076cc: f9401408    	ldr	x8, [x0, #40]
1000076d0: b40002c8    	cbz	x8, 0x100007728 <_mech_compact_allocate_owned_inline_f64_output_pair+0x1b0>
1000076d4: aa0003f4    	mov	x20, x0
1000076d8: aa1303e1    	mov	x1, x19
1000076dc: 97fff567    	bl	0x100004c78 <__RNvMs0_NtCstlmcjI6hCd_4main15compact_runtimeNtB5_4Heap8register>
1000076e0: aa1403e0    	mov	x0, x20
1000076e4: aa1503e1    	mov	x1, x21
1000076e8: 97fff564    	bl	0x100004c78 <__RNvMs0_NtCstlmcjI6hCd_4main15compact_runtimeNtB5_4Heap8register>
1000076ec: aa1403e0    	mov	x0, x20
1000076f0: a943a408    	ldp	x8, x9, [x0, #56]
1000076f4: a945ac0a    	ldp	x10, x11, [x0, #88]
1000076f8: 8b16014a    	add	x10, x10, x22
1000076fc: eb0b015f    	cmp	x10, x11
100007700: 9a8b814b    	csel	x11, x10, x11, hi
100007704: 91000908    	add	x8, x8, #2
100007708: 8b1702cc    	add	x12, x22, x23
10000770c: 8b0c0129    	add	x9, x9, x12
100007710: a903a408    	stp	x8, x9, [x0, #56]
100007714: 8b170148    	add	x8, x10, x23
100007718: eb0b011f    	cmp	x8, x11
10000771c: 9a8b8109    	csel	x9, x8, x11, hi
100007720: a905a408    	stp	x8, x9, [x0, #88]
100007724: 17ffffc3    	b	0x100007630 <_mech_compact_allocate_owned_inline_f64_output_pair+0xb8>
100007728: f9000c13    	str	x19, [x0, #24]
10000772c: 52800028    	mov	w8, #1
100007730: f9001e68    	str	x8, [x19, #56]
100007734: 9100c668    	add	x8, x19, #49
100007738: f9001408    	str	x8, [x0, #40]
10000773c: 17ffffed    	b	0x1000076f0 <_mech_compact_allocate_owned_inline_f64_output_pair+0x178>
100007740: b0000280    	adrp	x0, 0x100058000 <__RINvMs0_NtNtCs9RxLyoazt6C_6object4read7archiveNtB6_13ArchiveMember5parseRShECsgirOGyZpP7g_3std+0x118>
100007744: 91004000    	add	x0, x0, #16
100007748: 9400ea74    	bl	0x100042118 <__RNvNtCsgDHHaSskbIF_4core6option13unwrap_failed>
