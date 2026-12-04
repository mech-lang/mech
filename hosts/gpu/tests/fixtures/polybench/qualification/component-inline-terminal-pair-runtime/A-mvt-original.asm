
/private/tmp/mech-polybench-optimization/projection-residual-validation-coverage/qualified/arm/whole/arm/mvt/original/worker:	file format mach-o arm64

Disassembly of section __TEXT,__text:

0000000100003280 <_mech_compact_free>:
100003280: b4000100    	cbz	x0, 0x1000032a0 <_mech_compact_free+0x20>
100003284: a9bf7bfd    	stp	x29, x30, [sp, #-16]!
100003288: 910003fd    	mov	x29, sp
10000328c: 97fffd4f    	bl	0x1000027c8 <__RNvMs0_NtCstlmcjI6hCd_4main15compact_runtimeNtB5_4Heap7release>
100003290: 7200001f    	tst	w0, #0x1
100003294: 9a9f1020    	csel	x0, x1, xzr, ne
100003298: a8c17bfd    	ldp	x29, x30, [sp], #16
10000329c: d65f03c0    	ret
1000032a0: 52928060    	mov	w0, #37891
1000032a4: 72a00020    	movk	w0, #1, lsl #16
1000032a8: d65f03c0    	ret

0000000100005c50 <_mech_compact_allocate_owned_inline_f64_output_pair>:
100005c50: a9bb67fa    	stp	x26, x25, [sp, #-80]!
100005c54: a9015ff8    	stp	x24, x23, [sp, #16]
100005c58: a90257f6    	stp	x22, x21, [sp, #32]
100005c5c: a9034ff4    	stp	x20, x19, [sp, #48]
100005c60: a9047bfd    	stp	x29, x30, [sp, #64]
100005c64: 910103fd    	add	x29, sp, #64
100005c68: b40004e0    	cbz	x0, 0x100005d04 <_mech_compact_allocate_owned_inline_f64_output_pair+0xb4>
100005c6c: f9401008    	ldr	x8, [x0, #32]
100005c70: 37000468    	tbnz	w8, #0, 0x100005cfc <_mech_compact_allocate_owned_inline_f64_output_pair+0xac>
100005c74: d2800013    	mov	x19, #0
100005c78: b4000481    	cbz	x1, 0x100005d08 <_mech_compact_allocate_owned_inline_f64_output_pair+0xb8>
100005c7c: b4000462    	cbz	x2, 0x100005d08 <_mech_compact_allocate_owned_inline_f64_output_pair+0xb8>
100005c80: aa010049    	orr	x9, x2, x1
100005c84: d37dfd29    	lsr	x9, x9, #61
100005c88: b50003e9    	cbnz	x9, 0x100005d04 <_mech_compact_allocate_owned_inline_f64_output_pair+0xb4>
100005c8c: d37df036    	lsl	x22, x1, #3
100005c90: aa1603f5    	mov	x21, x22
100005c94: 360000a1    	tbz	w1, #0, 0x100005ca8 <_mech_compact_allocate_owned_inline_f64_output_pair+0x58>
100005c98: 927ceec9    	and	x9, x22, #0xfffffffffffffff0
100005c9c: 91004135    	add	x21, x9, #16
100005ca0: eb1602bf    	cmp	x21, x22
100005ca4: 54000303    	b.lo	0x100005d04 <_mech_compact_allocate_owned_inline_f64_output_pair+0xb4>
100005ca8: b101c6bf    	cmn	x21, #113
100005cac: 540002c8    	b.hi	0x100005d04 <_mech_compact_allocate_owned_inline_f64_output_pair+0xb4>
100005cb0: d2800013    	mov	x19, #0
100005cb4: d37df057    	lsl	x23, x2, #3
100005cb8: 9101c2a9    	add	x9, x21, #112
100005cbc: 8b170134    	add	x20, x9, x23
100005cc0: eb09029f    	cmp	x20, x9
100005cc4: 54000223    	b.lo	0x100005d08 <_mech_compact_allocate_owned_inline_f64_output_pair+0xb8>
100005cc8: b27cebe9    	mov	x9, #9223372036854775792
100005ccc: eb09029f    	cmp	x20, x9
100005cd0: 540001c8    	b.hi	0x100005d08 <_mech_compact_allocate_owned_inline_f64_output_pair+0xb8>
100005cd4: b4000288    	cbz	x8, 0x100005d24 <_mech_compact_allocate_owned_inline_f64_output_pair+0xd4>
100005cd8: f110029f    	cmp	x20, #1024
100005cdc: 54000248    	b.hi	0x100005d24 <_mech_compact_allocate_owned_inline_f64_output_pair+0xd4>
100005ce0: f9400c09    	ldr	x9, [x0, #24]
100005ce4: b5000209    	cbnz	x9, 0x100005d24 <_mech_compact_allocate_owned_inline_f64_output_pair+0xd4>
100005ce8: f9401409    	ldr	x9, [x0, #40]
100005cec: b50001c9    	cbnz	x9, 0x100005d24 <_mech_compact_allocate_owned_inline_f64_output_pair+0xd4>
100005cf0: d2800014    	mov	x20, #0
100005cf4: 9100c113    	add	x19, x8, #48
100005cf8: 14000017    	b	0x100005d54 <_mech_compact_allocate_owned_inline_f64_output_pair+0x104>
100005cfc: f100051f    	cmp	x8, #1
100005d00: 540008c9    	b.ls	0x100005e18 <_mech_compact_allocate_owned_inline_f64_output_pair+0x1c8>
100005d04: d2800013    	mov	x19, #0
100005d08: aa1303e0    	mov	x0, x19
100005d0c: a9447bfd    	ldp	x29, x30, [sp, #64]
100005d10: a9434ff4    	ldp	x20, x19, [sp, #48]
100005d14: a94257f6    	ldp	x22, x21, [sp, #32]
100005d18: a9415ff8    	ldp	x24, x23, [sp, #16]
100005d1c: a8c567fa    	ldp	x26, x25, [sp], #80
100005d20: d65f03c0    	ret
100005d24: aa0003f8    	mov	x24, x0
100005d28: aa0203f3    	mov	x19, x2
100005d2c: aa0103f9    	mov	x25, x1
100005d30: 94000041    	bl	0x100005e34 <__RNvCsfBzVIH1HIC6_7___rustc35___rust_no_alloc_shim_is_unstable_v2>
100005d34: aa1403e0    	mov	x0, x20
100005d38: 52800201    	mov	w1, #16
100005d3c: 9400003a    	bl	0x100005e24 <__RNvCsfBzVIH1HIC6_7___rustc12___rust_alloc>
100005d40: aa1903e1    	mov	x1, x25
100005d44: aa1303e2    	mov	x2, x19
100005d48: aa0003f3    	mov	x19, x0
100005d4c: aa1803e0    	mov	x0, x24
100005d50: b4fffdd3    	cbz	x19, 0x100005d08 <_mech_compact_allocate_owned_inline_f64_output_pair+0xb8>
100005d54: 9101c268    	add	x8, x19, #112
100005d58: 8b150109    	add	x9, x8, x21
100005d5c: b00001ea    	adrp	x10, 0x100042000 <__RINvMs0_NtNtCs9RxLyoazt6C_6object4read7archiveNtB6_13ArchiveMember5parseRShECsgirOGyZpP7g_3std+0xc>
100005d60: 3dc19140    	ldr	q0, [x10, #1600]
100005d64: 3d800260    	str	q0, [x19]
100005d68: a9010668    	stp	x8, x1, [x19, #16]
100005d6c: 90000228    	adrp	x8, 0x100049000 <__RINvMs0_NtNtCs9RxLyoazt6C_6object4read7archiveNtB6_13ArchiveMember5parseRShECsgirOGyZpP7g_3std+0x38>
100005d70: 3dc2f101    	ldr	q1, [x8, #3008]
100005d74: 3d800a61    	str	q1, [x19, #32]
100005d78: aa1303f5    	mov	x21, x19
100005d7c: 3c830ea0    	str	q0, [x21, #48]!
100005d80: a9040a69    	stp	x9, x2, [x19, #64]
100005d84: 90000228    	adrp	x8, 0x100049000 <__RINvMs0_NtNtCs9RxLyoazt6C_6object4read7archiveNtB6_13ArchiveMember5parseRShECsgirOGyZpP7g_3std+0x50>
100005d88: 3dc2f500    	ldr	q0, [x8, #3024]
100005d8c: 3d801660    	str	q0, [x19, #80]
100005d90: f9003274    	str	x20, [x19, #96]
100005d94: 52800048    	mov	w8, #2
100005d98: 3901a268    	strb	w8, [x19, #104]
100005d9c: f9400c08    	ldr	x8, [x0, #24]
100005da0: b5000068    	cbnz	x8, 0x100005dac <_mech_compact_allocate_owned_inline_f64_output_pair+0x15c>
100005da4: f9401408    	ldr	x8, [x0, #40]
100005da8: b40002c8    	cbz	x8, 0x100005e00 <_mech_compact_allocate_owned_inline_f64_output_pair+0x1b0>
100005dac: aa0003f4    	mov	x20, x0
100005db0: aa1303e1    	mov	x1, x19
100005db4: 97fff471    	bl	0x100002f78 <__RNvMs0_NtCstlmcjI6hCd_4main15compact_runtimeNtB5_4Heap8register>
100005db8: aa1403e0    	mov	x0, x20
100005dbc: aa1503e1    	mov	x1, x21
100005dc0: 97fff46e    	bl	0x100002f78 <__RNvMs0_NtCstlmcjI6hCd_4main15compact_runtimeNtB5_4Heap8register>
100005dc4: aa1403e0    	mov	x0, x20
100005dc8: a943a408    	ldp	x8, x9, [x0, #56]
100005dcc: a945ac0a    	ldp	x10, x11, [x0, #88]
100005dd0: 8b16014a    	add	x10, x10, x22
100005dd4: eb0b015f    	cmp	x10, x11
100005dd8: 9a8b814b    	csel	x11, x10, x11, hi
100005ddc: 91000908    	add	x8, x8, #2
100005de0: 8b1702cc    	add	x12, x22, x23
100005de4: 8b0c0129    	add	x9, x9, x12
100005de8: a903a408    	stp	x8, x9, [x0, #56]
100005dec: 8b170148    	add	x8, x10, x23
100005df0: eb0b011f    	cmp	x8, x11
100005df4: 9a8b8109    	csel	x9, x8, x11, hi
100005df8: a905a408    	stp	x8, x9, [x0, #88]
100005dfc: 17ffffc3    	b	0x100005d08 <_mech_compact_allocate_owned_inline_f64_output_pair+0xb8>
100005e00: f9000c13    	str	x19, [x0, #24]
100005e04: 52800028    	mov	w8, #1
100005e08: f9001e68    	str	x8, [x19, #56]
100005e0c: 9100c668    	add	x8, x19, #49
100005e10: f9001408    	str	x8, [x0, #40]
100005e14: 17ffffed    	b	0x100005dc8 <_mech_compact_allocate_owned_inline_f64_output_pair+0x178>
100005e18: f0000280    	adrp	x0, 0x100058000 <__RINvMs0_NtNtCs9RxLyoazt6C_6object4read7archiveNtB6_13ArchiveMember5parseRShECsgirOGyZpP7g_3std+0x120>
100005e1c: 91004000    	add	x0, x0, #16
100005e20: 9400ef74    	bl	0x100041bf0 <__RNvNtCsgDHHaSskbIF_4core6option13unwrap_failed>
