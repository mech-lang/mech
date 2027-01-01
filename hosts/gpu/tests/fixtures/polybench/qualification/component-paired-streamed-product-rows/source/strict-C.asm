
/private/tmp/mech-polybench-optimization/rebuilt-c/atax:	file format mach-o arm64

Disassembly of section __TEXT,__text:

0000000100001808 <_polybench_original_main>:
100001808: d10203ff    	sub	sp, sp, #128
10000180c: a9026ffc    	stp	x28, x27, [sp, #32]
100001810: a90367fa    	stp	x26, x25, [sp, #48]
100001814: a9045ff8    	stp	x24, x23, [sp, #64]
100001818: a90557f6    	stp	x22, x21, [sp, #80]
10000181c: a9064ff4    	stp	x20, x19, [sp, #96]
100001820: a9077bfd    	stp	x29, x30, [sp, #112]
100001824: 9101c3fd    	add	x29, sp, #112
100001828: aa0103f7    	mov	x23, x1
10000182c: aa0003f8    	mov	x24, x0
100001830: f9000bff    	str	xzr, [sp, #16]
100001834: 910043e0    	add	x0, sp, #16
100001838: 52820001    	mov	w1, #4096
10000183c: 52863c02    	mov	w2, #12768
100001840: 940008f5    	bl	0x100003c14 <_strcmp+0x100003c14>
100001844: f9400bf3    	ldr	x19, [sp, #16]
100001848: f100027f    	cmp	x19, #0
10000184c: 7a401800    	ccmp	w0, #0, #0, ne
100001850: 540047e1    	b.ne	0x10000214c <_polybench_original_main+0x944>
100001854: f9000bff    	str	xzr, [sp, #16]
100001858: 910043e0    	add	x0, sp, #16
10000185c: 52820001    	mov	w1, #4096
100001860: 52802a02    	mov	w2, #336
100001864: 940008ec    	bl	0x100003c14 <_strcmp+0x100003c14>
100001868: f9400bf4    	ldr	x20, [sp, #16]
10000186c: f100029f    	cmp	x20, #0
100001870: 7a401800    	ccmp	w0, #0, #0, ne
100001874: 540046c1    	b.ne	0x10000214c <_polybench_original_main+0x944>
100001878: f9000bff    	str	xzr, [sp, #16]
10000187c: 910043e0    	add	x0, sp, #16
100001880: 52820001    	mov	w1, #4096
100001884: 52802a02    	mov	w2, #336
100001888: 940008e3    	bl	0x100003c14 <_strcmp+0x100003c14>
10000188c: f9400bf5    	ldr	x21, [sp, #16]
100001890: b40045f5    	cbz	x21, 0x10000214c <_polybench_original_main+0x944>
100001894: 350045c0    	cbnz	w0, 0x10000214c <_polybench_original_main+0x944>
100001898: f9000bff    	str	xzr, [sp, #16]
10000189c: 910043e0    	add	x0, sp, #16
1000018a0: 52820001    	mov	w1, #4096
1000018a4: 52802602    	mov	w2, #304
1000018a8: 940008db    	bl	0x100003c14 <_strcmp+0x100003c14>
1000018ac: f9400bf6    	ldr	x22, [sp, #16]
1000018b0: b40044f6    	cbz	x22, 0x10000214c <_polybench_original_main+0x944>
1000018b4: 350044c0    	cbnz	w0, 0x10000214c <_polybench_original_main+0x944>
1000018b8: d2800008    	mov	x8, #0
1000018bc: d0000009    	adrp	x9, 0x100003000 <_polybench_original_main+0xbc>
1000018c0: 3dc31520    	ldr	q0, [x9, #3152]
1000018c4: d0000009    	adrp	x9, 0x100003000 <_polybench_original_main+0xc4>
1000018c8: 3dc31921    	ldr	q1, [x9, #3168]
1000018cc: ad000680    	stp	q0, q1, [x20]
1000018d0: d0000009    	adrp	x9, 0x100003000 <_polybench_original_main+0xd0>
1000018d4: 3dc31d20    	ldr	q0, [x9, #3184]
1000018d8: d0000009    	adrp	x9, 0x100003000 <_polybench_original_main+0xd8>
1000018dc: 3dc32121    	ldr	q1, [x9, #3200]
1000018e0: ad010680    	stp	q0, q1, [x20, #32]
1000018e4: d0000009    	adrp	x9, 0x100003000 <_polybench_original_main+0xe4>
1000018e8: 3dc32520    	ldr	q0, [x9, #3216]
1000018ec: d0000009    	adrp	x9, 0x100003000 <_polybench_original_main+0xec>
1000018f0: 3dc32921    	ldr	q1, [x9, #3232]
1000018f4: ad020680    	stp	q0, q1, [x20, #64]
1000018f8: d0000009    	adrp	x9, 0x100003000 <_polybench_original_main+0xf8>
1000018fc: 3dc32d20    	ldr	q0, [x9, #3248]
100001900: d0000009    	adrp	x9, 0x100003000 <_polybench_original_main+0x100>
100001904: 3dc33121    	ldr	q1, [x9, #3264]
100001908: ad030680    	stp	q0, q1, [x20, #96]
10000190c: d0000009    	adrp	x9, 0x100003000 <_polybench_original_main+0x10c>
100001910: 3dc33520    	ldr	q0, [x9, #3280]
100001914: d0000009    	adrp	x9, 0x100003000 <_polybench_original_main+0x114>
100001918: 3dc33921    	ldr	q1, [x9, #3296]
10000191c: ad040680    	stp	q0, q1, [x20, #128]
100001920: d0000009    	adrp	x9, 0x100003000 <_polybench_original_main+0x120>
100001924: 3dc33d20    	ldr	q0, [x9, #3312]
100001928: d0000009    	adrp	x9, 0x100003000 <_polybench_original_main+0x128>
10000192c: 3dc34121    	ldr	q1, [x9, #3328]
100001930: ad050680    	stp	q0, q1, [x20, #160]
100001934: d0000009    	adrp	x9, 0x100003000 <_polybench_original_main+0x134>
100001938: 3dc34520    	ldr	q0, [x9, #3344]
10000193c: d0000009    	adrp	x9, 0x100003000 <_polybench_original_main+0x13c>
100001940: 3dc34921    	ldr	q1, [x9, #3360]
100001944: ad060680    	stp	q0, q1, [x20, #192]
100001948: d0000009    	adrp	x9, 0x100003000 <_polybench_original_main+0x148>
10000194c: 3dc34d20    	ldr	q0, [x9, #3376]
100001950: d0000009    	adrp	x9, 0x100003000 <_polybench_original_main+0x150>
100001954: 3dc35121    	ldr	q1, [x9, #3392]
100001958: ad070680    	stp	q0, q1, [x20, #224]
10000195c: d0000009    	adrp	x9, 0x100003000 <_polybench_original_main+0x15c>
100001960: 3dc35520    	ldr	q0, [x9, #3408]
100001964: d0000009    	adrp	x9, 0x100003000 <_polybench_original_main+0x164>
100001968: 3dc35921    	ldr	q1, [x9, #3424]
10000196c: ad080680    	stp	q0, q1, [x20, #256]
100001970: d0000009    	adrp	x9, 0x100003000 <_polybench_original_main+0x170>
100001974: 3dc35d20    	ldr	q0, [x9, #3440]
100001978: d0000009    	adrp	x9, 0x100003000 <_polybench_original_main+0x178>
10000197c: 3dc36121    	ldr	q1, [x9, #3456]
100001980: ad090680    	stp	q0, q1, [x20, #288]
100001984: d0000009    	adrp	x9, 0x100003000 <_polybench_original_main+0x184>
100001988: 3dc36520    	ldr	q0, [x9, #3472]
10000198c: 3d805280    	str	q0, [x20, #320]
100001990: d0000009    	adrp	x9, 0x100003000 <_polybench_original_main+0x190>
100001994: 3dc36920    	ldr	q0, [x9, #3488]
100001998: 52818629    	mov	w9, #3121
10000199c: 72a61869    	movk	w9, #12483, lsl #16
1000019a0: 5280054a    	mov	w10, #42
1000019a4: d2d8000b    	mov	x11, #211106232532992
1000019a8: f2e80ceb    	movk	x11, #16487, lsl #48
1000019ac: 4e080d61    	dup.2d	v1, x11
1000019b0: 5280004b    	mov	w11, #2
1000019b4: 4e080d62    	dup.2d	v2, x11
1000019b8: aa1303eb    	mov	x11, x19
1000019bc: d280000c    	mov	x12, #0
1000019c0: 4e080d03    	dup.2d	v3, x8
1000019c4: 4ea01c04    	mov.16b	v4, v0
1000019c8: 4ee38485    	add.2d	v5, v4, v3
1000019cc: 0ea128a5    	xtn.2s	v5, v5
1000019d0: 0e0c3cad    	mov.s	w13, v5[1]
1000019d4: 53017dae    	lsr	w14, w13, #1
1000019d8: 9ba97dce    	umull	x14, w14, w9
1000019dc: d362fdce    	lsr	x14, x14, #34
1000019e0: 1e2600af    	fmov	w15, s5
1000019e4: 53017df0    	lsr	w16, w15, #1
1000019e8: 9ba97e10    	umull	x16, w16, w9
1000019ec: d362fe10    	lsr	x16, x16, #34
1000019f0: 1b0ab5cd    	msub	w13, w14, w10, w13
1000019f4: 1b0abe0e    	msub	w14, w16, w10, w15
1000019f8: 1e2701c5    	fmov	s5, w14
1000019fc: 4e0c1da5    	mov.s	v5[1], w13
100001a00: 2f20a4a5    	ushll.2d	v5, v5, #0
100001a04: 4e61d8a5    	scvtf.2d	v5, v5
100001a08: 6e61fca5    	fdiv.2d	v5, v5, v1
100001a0c: 3cac6965    	str	q5, [x11, x12]
100001a10: 4ee28484    	add.2d	v4, v4, v2
100001a14: 9100418c    	add	x12, x12, #16
100001a18: f105419f    	cmp	x12, #336
100001a1c: 54fffd61    	b.ne	0x1000019c8 <_polybench_original_main+0x1c0>
100001a20: 91000508    	add	x8, x8, #1
100001a24: 9105416b    	add	x11, x11, #336
100001a28: f100991f    	cmp	x8, #38
100001a2c: 54fffc81    	b.ne	0x1000019bc <_polybench_original_main+0x1b4>
100001a30: 94000220    	bl	0x1000022b0 <_polybench_timer_start>
100001a34: d2800008    	mov	x8, #0
100001a38: 6f00e400    	movi.2d	v0, #0000000000000000
100001a3c: ad0982a0    	stp	q0, q0, [x21, #304]
100001a40: ad0882a0    	stp	q0, q0, [x21, #272]
100001a44: ad0782a0    	stp	q0, q0, [x21, #240]
100001a48: ad0682a0    	stp	q0, q0, [x21, #208]
100001a4c: ad0582a0    	stp	q0, q0, [x21, #176]
100001a50: ad0482a0    	stp	q0, q0, [x21, #144]
100001a54: ad0382a0    	stp	q0, q0, [x21, #112]
100001a58: ad0282a0    	stp	q0, q0, [x21, #80]
100001a5c: ad0182a0    	stp	q0, q0, [x21, #48]
100001a60: ad0082a0    	stp	q0, q0, [x21, #16]
100001a64: 910542a9    	add	x9, x21, #336
100001a68: 52802a0a    	mov	w10, #336
100001a6c: 3d8002a0    	str	q0, [x21]
100001a70: 2f00e400    	movi	d0, #0000000000000000
100001a74: aa1303eb    	mov	x11, x19
100001a78: 14000064    	b	0x100001c08 <_polybench_original_main+0x400>
100001a7c: 3dc00182    	ldr	q2, [x12]
100001a80: 4fc19042    	fmul.2d	v2, v2, v1[0]
100001a84: ad4012a3    	ldp	q3, q4, [x21]
100001a88: 4e62d462    	fadd.2d	v2, v3, v2
100001a8c: 3d8002a2    	str	q2, [x21]
100001a90: 3dc00582    	ldr	q2, [x12, #16]
100001a94: 4fc19042    	fmul.2d	v2, v2, v1[0]
100001a98: 4e62d482    	fadd.2d	v2, v4, v2
100001a9c: 3d8006a2    	str	q2, [x21, #16]
100001aa0: 3dc00982    	ldr	q2, [x12, #32]
100001aa4: 4fc19042    	fmul.2d	v2, v2, v1[0]
100001aa8: ad4112a3    	ldp	q3, q4, [x21, #32]
100001aac: 4e62d462    	fadd.2d	v2, v3, v2
100001ab0: 3d800aa2    	str	q2, [x21, #32]
100001ab4: 3dc00d82    	ldr	q2, [x12, #48]
100001ab8: 4fc19042    	fmul.2d	v2, v2, v1[0]
100001abc: 4e62d482    	fadd.2d	v2, v4, v2
100001ac0: 3d800ea2    	str	q2, [x21, #48]
100001ac4: 3dc01182    	ldr	q2, [x12, #64]
100001ac8: 4fc19042    	fmul.2d	v2, v2, v1[0]
100001acc: ad4212a3    	ldp	q3, q4, [x21, #64]
100001ad0: 4e62d462    	fadd.2d	v2, v3, v2
100001ad4: 3d8012a2    	str	q2, [x21, #64]
100001ad8: 3dc01582    	ldr	q2, [x12, #80]
100001adc: 4fc19042    	fmul.2d	v2, v2, v1[0]
100001ae0: 4e62d482    	fadd.2d	v2, v4, v2
100001ae4: 3d8016a2    	str	q2, [x21, #80]
100001ae8: 3dc01982    	ldr	q2, [x12, #96]
100001aec: 4fc19042    	fmul.2d	v2, v2, v1[0]
100001af0: ad4312a3    	ldp	q3, q4, [x21, #96]
100001af4: 4e62d462    	fadd.2d	v2, v3, v2
100001af8: 3d801aa2    	str	q2, [x21, #96]
100001afc: 3dc01d82    	ldr	q2, [x12, #112]
100001b00: 4fc19042    	fmul.2d	v2, v2, v1[0]
100001b04: 4e62d482    	fadd.2d	v2, v4, v2
100001b08: 3d801ea2    	str	q2, [x21, #112]
100001b0c: 3dc02182    	ldr	q2, [x12, #128]
100001b10: 4fc19042    	fmul.2d	v2, v2, v1[0]
100001b14: ad4412a3    	ldp	q3, q4, [x21, #128]
100001b18: 4e62d462    	fadd.2d	v2, v3, v2
100001b1c: 3d8022a2    	str	q2, [x21, #128]
100001b20: 3dc02582    	ldr	q2, [x12, #144]
100001b24: 4fc19042    	fmul.2d	v2, v2, v1[0]
100001b28: 4e62d482    	fadd.2d	v2, v4, v2
100001b2c: 3d8026a2    	str	q2, [x21, #144]
100001b30: 3dc02982    	ldr	q2, [x12, #160]
100001b34: 4fc19042    	fmul.2d	v2, v2, v1[0]
100001b38: ad4512a3    	ldp	q3, q4, [x21, #160]
100001b3c: 4e62d462    	fadd.2d	v2, v3, v2
100001b40: 3d802aa2    	str	q2, [x21, #160]
100001b44: 3dc02d82    	ldr	q2, [x12, #176]
100001b48: 4fc19042    	fmul.2d	v2, v2, v1[0]
100001b4c: 4e62d482    	fadd.2d	v2, v4, v2
100001b50: 3d802ea2    	str	q2, [x21, #176]
100001b54: 3dc03182    	ldr	q2, [x12, #192]
100001b58: 4fc19042    	fmul.2d	v2, v2, v1[0]
100001b5c: ad4612a3    	ldp	q3, q4, [x21, #192]
100001b60: 4e62d462    	fadd.2d	v2, v3, v2
100001b64: 3d8032a2    	str	q2, [x21, #192]
100001b68: 3dc03582    	ldr	q2, [x12, #208]
100001b6c: 4fc19042    	fmul.2d	v2, v2, v1[0]
100001b70: 4e62d482    	fadd.2d	v2, v4, v2
100001b74: 3d8036a2    	str	q2, [x21, #208]
100001b78: 3dc03982    	ldr	q2, [x12, #224]
100001b7c: 4fc19042    	fmul.2d	v2, v2, v1[0]
100001b80: ad4712a3    	ldp	q3, q4, [x21, #224]
100001b84: 4e62d462    	fadd.2d	v2, v3, v2
100001b88: 3d803aa2    	str	q2, [x21, #224]
100001b8c: 3dc03d82    	ldr	q2, [x12, #240]
100001b90: 4fc19042    	fmul.2d	v2, v2, v1[0]
100001b94: 4e62d482    	fadd.2d	v2, v4, v2
100001b98: 3d803ea2    	str	q2, [x21, #240]
100001b9c: 3dc04182    	ldr	q2, [x12, #256]
100001ba0: 4fc19042    	fmul.2d	v2, v2, v1[0]
100001ba4: ad4812a3    	ldp	q3, q4, [x21, #256]
100001ba8: 4e62d462    	fadd.2d	v2, v3, v2
100001bac: 3d8042a2    	str	q2, [x21, #256]
100001bb0: 3dc04582    	ldr	q2, [x12, #272]
100001bb4: 4fc19042    	fmul.2d	v2, v2, v1[0]
100001bb8: 4e62d482    	fadd.2d	v2, v4, v2
100001bbc: 3d8046a2    	str	q2, [x21, #272]
100001bc0: 3dc04982    	ldr	q2, [x12, #288]
100001bc4: 4fc19042    	fmul.2d	v2, v2, v1[0]
100001bc8: ad4912a3    	ldp	q3, q4, [x21, #288]
100001bcc: 4e62d462    	fadd.2d	v2, v3, v2
100001bd0: 3d804aa2    	str	q2, [x21, #288]
100001bd4: 3dc04d82    	ldr	q2, [x12, #304]
100001bd8: 4fc19042    	fmul.2d	v2, v2, v1[0]
100001bdc: 4e62d482    	fadd.2d	v2, v4, v2
100001be0: 3d804ea2    	str	q2, [x21, #304]
100001be4: 3dc052a2    	ldr	q2, [x21, #320]
100001be8: 3dc05183    	ldr	q3, [x12, #320]
100001bec: 4fc19061    	fmul.2d	v1, v3, v1[0]
100001bf0: 4e61d441    	fadd.2d	v1, v2, v1
100001bf4: 3d8052a1    	str	q1, [x21, #320]
100001bf8: 91000508    	add	x8, x8, #1
100001bfc: 9105416b    	add	x11, x11, #336
100001c00: f100991f    	cmp	x8, #38
100001c04: 54001d40    	b.eq	0x100001fac <_polybench_original_main+0x7a4>
100001c08: 8b080ecd    	add	x13, x22, x8, lsl #3
100001c0c: f90001bf    	str	xzr, [x13]
100001c10: 9b0a4d0c    	madd	x12, x8, x10, x19
100001c14: fd400181    	ldr	d1, [x12]
100001c18: fd400282    	ldr	d2, [x20]
100001c1c: 1e620821    	fmul	d1, d1, d2
100001c20: 1e602821    	fadd	d1, d1, d0
100001c24: fd0001a1    	str	d1, [x13]
100001c28: fd400582    	ldr	d2, [x12, #8]
100001c2c: fd400683    	ldr	d3, [x20, #8]
100001c30: 1e630842    	fmul	d2, d2, d3
100001c34: 1e622821    	fadd	d1, d1, d2
100001c38: fd0001a1    	str	d1, [x13]
100001c3c: fd400982    	ldr	d2, [x12, #16]
100001c40: fd400a83    	ldr	d3, [x20, #16]
100001c44: 1e630842    	fmul	d2, d2, d3
100001c48: 1e622821    	fadd	d1, d1, d2
100001c4c: fd0001a1    	str	d1, [x13]
100001c50: fd400d82    	ldr	d2, [x12, #24]
100001c54: fd400e83    	ldr	d3, [x20, #24]
100001c58: 1e630842    	fmul	d2, d2, d3
100001c5c: 1e622821    	fadd	d1, d1, d2
100001c60: fd0001a1    	str	d1, [x13]
100001c64: fd401182    	ldr	d2, [x12, #32]
100001c68: fd401283    	ldr	d3, [x20, #32]
100001c6c: 1e630842    	fmul	d2, d2, d3
100001c70: 1e622821    	fadd	d1, d1, d2
100001c74: fd0001a1    	str	d1, [x13]
100001c78: fd401582    	ldr	d2, [x12, #40]
100001c7c: fd401683    	ldr	d3, [x20, #40]
100001c80: 1e630842    	fmul	d2, d2, d3
100001c84: 1e622821    	fadd	d1, d1, d2
100001c88: fd0001a1    	str	d1, [x13]
100001c8c: fd401982    	ldr	d2, [x12, #48]
100001c90: fd401a83    	ldr	d3, [x20, #48]
100001c94: 1e630842    	fmul	d2, d2, d3
100001c98: 1e622821    	fadd	d1, d1, d2
100001c9c: fd0001a1    	str	d1, [x13]
100001ca0: fd401d82    	ldr	d2, [x12, #56]
100001ca4: fd401e83    	ldr	d3, [x20, #56]
100001ca8: 1e630842    	fmul	d2, d2, d3
100001cac: 1e622821    	fadd	d1, d1, d2
100001cb0: fd0001a1    	str	d1, [x13]
100001cb4: fd402182    	ldr	d2, [x12, #64]
100001cb8: fd402283    	ldr	d3, [x20, #64]
100001cbc: 1e630842    	fmul	d2, d2, d3
100001cc0: 1e622821    	fadd	d1, d1, d2
100001cc4: fd0001a1    	str	d1, [x13]
100001cc8: fd402582    	ldr	d2, [x12, #72]
100001ccc: fd402683    	ldr	d3, [x20, #72]
100001cd0: 1e630842    	fmul	d2, d2, d3
100001cd4: 1e622821    	fadd	d1, d1, d2
100001cd8: fd0001a1    	str	d1, [x13]
100001cdc: fd402982    	ldr	d2, [x12, #80]
100001ce0: fd402a83    	ldr	d3, [x20, #80]
100001ce4: 1e630842    	fmul	d2, d2, d3
100001ce8: 1e622821    	fadd	d1, d1, d2
100001cec: fd0001a1    	str	d1, [x13]
100001cf0: fd402d82    	ldr	d2, [x12, #88]
100001cf4: fd402e83    	ldr	d3, [x20, #88]
100001cf8: 1e630842    	fmul	d2, d2, d3
100001cfc: 1e622821    	fadd	d1, d1, d2
100001d00: fd0001a1    	str	d1, [x13]
100001d04: fd403182    	ldr	d2, [x12, #96]
100001d08: fd403283    	ldr	d3, [x20, #96]
100001d0c: 1e630842    	fmul	d2, d2, d3
100001d10: 1e622821    	fadd	d1, d1, d2
100001d14: fd0001a1    	str	d1, [x13]
100001d18: fd403582    	ldr	d2, [x12, #104]
100001d1c: fd403683    	ldr	d3, [x20, #104]
100001d20: 1e630842    	fmul	d2, d2, d3
100001d24: 1e622821    	fadd	d1, d1, d2
100001d28: fd0001a1    	str	d1, [x13]
100001d2c: fd403982    	ldr	d2, [x12, #112]
100001d30: fd403a83    	ldr	d3, [x20, #112]
100001d34: 1e630842    	fmul	d2, d2, d3
100001d38: 1e622821    	fadd	d1, d1, d2
100001d3c: fd0001a1    	str	d1, [x13]
100001d40: fd403d82    	ldr	d2, [x12, #120]
100001d44: fd403e83    	ldr	d3, [x20, #120]
100001d48: 1e630842    	fmul	d2, d2, d3
100001d4c: 1e622821    	fadd	d1, d1, d2
100001d50: fd0001a1    	str	d1, [x13]
100001d54: fd404182    	ldr	d2, [x12, #128]
100001d58: fd404283    	ldr	d3, [x20, #128]
100001d5c: 1e630842    	fmul	d2, d2, d3
100001d60: 1e622821    	fadd	d1, d1, d2
100001d64: fd0001a1    	str	d1, [x13]
100001d68: fd404582    	ldr	d2, [x12, #136]
100001d6c: fd404683    	ldr	d3, [x20, #136]
100001d70: 1e630842    	fmul	d2, d2, d3
100001d74: 1e622821    	fadd	d1, d1, d2
100001d78: fd0001a1    	str	d1, [x13]
100001d7c: fd404982    	ldr	d2, [x12, #144]
100001d80: fd404a83    	ldr	d3, [x20, #144]
100001d84: 1e630842    	fmul	d2, d2, d3
100001d88: 1e622821    	fadd	d1, d1, d2
100001d8c: fd0001a1    	str	d1, [x13]
100001d90: fd404d82    	ldr	d2, [x12, #152]
100001d94: fd404e83    	ldr	d3, [x20, #152]
100001d98: 1e630842    	fmul	d2, d2, d3
100001d9c: 1e622821    	fadd	d1, d1, d2
100001da0: fd0001a1    	str	d1, [x13]
100001da4: fd405182    	ldr	d2, [x12, #160]
100001da8: fd405283    	ldr	d3, [x20, #160]
100001dac: 1e630842    	fmul	d2, d2, d3
100001db0: 1e622821    	fadd	d1, d1, d2
100001db4: fd0001a1    	str	d1, [x13]
100001db8: fd405582    	ldr	d2, [x12, #168]
100001dbc: fd405683    	ldr	d3, [x20, #168]
100001dc0: 1e630842    	fmul	d2, d2, d3
100001dc4: 1e622821    	fadd	d1, d1, d2
100001dc8: fd0001a1    	str	d1, [x13]
100001dcc: fd405982    	ldr	d2, [x12, #176]
100001dd0: fd405a83    	ldr	d3, [x20, #176]
100001dd4: 1e630842    	fmul	d2, d2, d3
100001dd8: 1e622821    	fadd	d1, d1, d2
100001ddc: fd0001a1    	str	d1, [x13]
100001de0: fd405d82    	ldr	d2, [x12, #184]
100001de4: fd405e83    	ldr	d3, [x20, #184]
100001de8: 1e630842    	fmul	d2, d2, d3
100001dec: 1e622821    	fadd	d1, d1, d2
100001df0: fd0001a1    	str	d1, [x13]
100001df4: fd406182    	ldr	d2, [x12, #192]
100001df8: fd406283    	ldr	d3, [x20, #192]
100001dfc: 1e630842    	fmul	d2, d2, d3
100001e00: 1e622821    	fadd	d1, d1, d2
100001e04: fd0001a1    	str	d1, [x13]
100001e08: fd406582    	ldr	d2, [x12, #200]
100001e0c: fd406683    	ldr	d3, [x20, #200]
100001e10: 1e630842    	fmul	d2, d2, d3
100001e14: 1e622821    	fadd	d1, d1, d2
100001e18: fd0001a1    	str	d1, [x13]
100001e1c: fd406982    	ldr	d2, [x12, #208]
100001e20: fd406a83    	ldr	d3, [x20, #208]
100001e24: 1e630842    	fmul	d2, d2, d3
100001e28: 1e622821    	fadd	d1, d1, d2
100001e2c: fd0001a1    	str	d1, [x13]
100001e30: fd406d82    	ldr	d2, [x12, #216]
100001e34: fd406e83    	ldr	d3, [x20, #216]
100001e38: 1e630842    	fmul	d2, d2, d3
100001e3c: 1e622821    	fadd	d1, d1, d2
100001e40: fd0001a1    	str	d1, [x13]
100001e44: fd407182    	ldr	d2, [x12, #224]
100001e48: fd407283    	ldr	d3, [x20, #224]
100001e4c: 1e630842    	fmul	d2, d2, d3
100001e50: 1e622821    	fadd	d1, d1, d2
100001e54: fd0001a1    	str	d1, [x13]
100001e58: fd407582    	ldr	d2, [x12, #232]
100001e5c: fd407683    	ldr	d3, [x20, #232]
100001e60: 1e630842    	fmul	d2, d2, d3
100001e64: 1e622821    	fadd	d1, d1, d2
100001e68: fd0001a1    	str	d1, [x13]
100001e6c: fd407982    	ldr	d2, [x12, #240]
100001e70: fd407a83    	ldr	d3, [x20, #240]
100001e74: 1e630842    	fmul	d2, d2, d3
100001e78: 1e622821    	fadd	d1, d1, d2
100001e7c: fd0001a1    	str	d1, [x13]
100001e80: fd407d82    	ldr	d2, [x12, #248]
100001e84: fd407e83    	ldr	d3, [x20, #248]
100001e88: 1e630842    	fmul	d2, d2, d3
100001e8c: 1e622821    	fadd	d1, d1, d2
100001e90: fd0001a1    	str	d1, [x13]
100001e94: fd408182    	ldr	d2, [x12, #256]
100001e98: fd408283    	ldr	d3, [x20, #256]
100001e9c: 1e630842    	fmul	d2, d2, d3
100001ea0: 1e622821    	fadd	d1, d1, d2
100001ea4: fd0001a1    	str	d1, [x13]
100001ea8: fd408582    	ldr	d2, [x12, #264]
100001eac: fd408683    	ldr	d3, [x20, #264]
100001eb0: 1e630842    	fmul	d2, d2, d3
100001eb4: 1e622821    	fadd	d1, d1, d2
100001eb8: fd0001a1    	str	d1, [x13]
100001ebc: fd408982    	ldr	d2, [x12, #272]
100001ec0: fd408a83    	ldr	d3, [x20, #272]
100001ec4: 1e630842    	fmul	d2, d2, d3
100001ec8: 1e622821    	fadd	d1, d1, d2
100001ecc: fd0001a1    	str	d1, [x13]
100001ed0: fd408d82    	ldr	d2, [x12, #280]
100001ed4: fd408e83    	ldr	d3, [x20, #280]
100001ed8: 1e630842    	fmul	d2, d2, d3
100001edc: 1e622821    	fadd	d1, d1, d2
100001ee0: fd0001a1    	str	d1, [x13]
100001ee4: fd409182    	ldr	d2, [x12, #288]
100001ee8: fd409283    	ldr	d3, [x20, #288]
100001eec: 1e630842    	fmul	d2, d2, d3
100001ef0: 1e622821    	fadd	d1, d1, d2
100001ef4: fd0001a1    	str	d1, [x13]
100001ef8: fd409582    	ldr	d2, [x12, #296]
100001efc: fd409683    	ldr	d3, [x20, #296]
100001f00: 1e630842    	fmul	d2, d2, d3
100001f04: 1e622821    	fadd	d1, d1, d2
100001f08: fd0001a1    	str	d1, [x13]
100001f0c: fd409982    	ldr	d2, [x12, #304]
100001f10: fd409a83    	ldr	d3, [x20, #304]
100001f14: 1e630842    	fmul	d2, d2, d3
100001f18: 1e622821    	fadd	d1, d1, d2
100001f1c: fd0001a1    	str	d1, [x13]
100001f20: fd409d82    	ldr	d2, [x12, #312]
100001f24: fd409e83    	ldr	d3, [x20, #312]
100001f28: 1e630842    	fmul	d2, d2, d3
100001f2c: 1e622821    	fadd	d1, d1, d2
100001f30: fd0001a1    	str	d1, [x13]
100001f34: fd40a182    	ldr	d2, [x12, #320]
100001f38: fd40a283    	ldr	d3, [x20, #320]
100001f3c: 1e630842    	fmul	d2, d2, d3
100001f40: 1e622821    	fadd	d1, d1, d2
100001f44: fd0001a1    	str	d1, [x13]
100001f48: fd40a582    	ldr	d2, [x12, #328]
100001f4c: fd40a683    	ldr	d3, [x20, #328]
100001f50: 1e630842    	fmul	d2, d2, d3
100001f54: 1e622821    	fadd	d1, d1, d2
100001f58: aa0d03ee    	mov	x14, x13
100001f5c: fc0085c1    	str	d1, [x14], #8
100001f60: 9105418f    	add	x15, x12, #336
100001f64: eb0e02bf    	cmp	x21, x14
100001f68: fa4931a2    	ccmp	x13, x9, #2, lo
100001f6c: 1a9f27ee    	cset	w14, lo
100001f70: eb09019f    	cmp	x12, x9
100001f74: fa4f32a2    	ccmp	x21, x15, #2, lo
100001f78: 54000043    	b.lo	0x100001f80 <_polybench_original_main+0x778>
100001f7c: 34ffd80e    	cbz	w14, 0x100001a7c <_polybench_original_main+0x274>
100001f80: d280000c    	mov	x12, #0
100001f84: fc6c6aa1    	ldr	d1, [x21, x12]
100001f88: fc6c6962    	ldr	d2, [x11, x12]
100001f8c: fd4001a3    	ldr	d3, [x13]
100001f90: 1e630842    	fmul	d2, d2, d3
100001f94: 1e622821    	fadd	d1, d1, d2
100001f98: fc2c6aa1    	str	d1, [x21, x12]
100001f9c: 9100218c    	add	x12, x12, #8
100001fa0: f105419f    	cmp	x12, #336
100001fa4: 54ffff01    	b.ne	0x100001f84 <_polybench_original_main+0x77c>
100001fa8: 17ffff14    	b	0x100001bf8 <_polybench_original_main+0x3f0>
100001fac: 910043e0    	add	x0, sp, #16
100001fb0: d2800001    	mov	x1, #0
100001fb4: 9400070f    	bl	0x100003bf0 <_strcmp+0x100003bf0>
100001fb8: 340000a0    	cbz	w0, 0x100001fcc <_polybench_original_main+0x7c4>
100001fbc: f90003e0    	str	x0, [sp]
100001fc0: d0000000    	adrp	x0, 0x100003000 <_polybench_original_main+0x7c0>
100001fc4: 913c5c00    	add	x0, x0, #3863
100001fc8: 94000716    	bl	0x100003c20 <_strcmp+0x100003c20>
100001fcc: fd400be0    	ldr	d0, [sp, #16]
100001fd0: 5e61d800    	scvtf	d0, d0
100001fd4: bd401be1    	ldr	s1, [sp, #24]
100001fd8: 0f20a421    	sshll.2d	v1, v1, #0
100001fdc: 5e61d821    	scvtf	d1, d1
100001fe0: d29db1a8    	mov	x8, #60813
100001fe4: f2b416a8    	movk	x8, #41141, lsl #16
100001fe8: f2d8dee8    	movk	x8, #50935, lsl #32
100001fec: f2e7d608    	movk	x8, #16048, lsl #48
100001ff0: 9e670102    	fmov	d2, x8
100001ff4: 1e620821    	fmul	d1, d1, d2
100001ff8: f0000028    	adrp	x8, 0x100008000 <_polybench_original_main+0x80c>
100001ffc: 91008108    	add	x8, x8, #32
100002000: 1e602820    	fadd	d0, d1, d0
100002004: fd000100    	str	d0, [x8]
100002008: d0000028    	adrp	x8, 0x100008000 <_polybench_original_main+0x818>
10000200c: 9100a108    	add	x8, x8, #40
100002010: fd400101    	ldr	d1, [x8]
100002014: 1e613800    	fsub	d0, d0, d1
100002018: fd0003e0    	str	d0, [sp]
10000201c: b0000000    	adrp	x0, 0x100003000 <_polybench_original_main+0x818>
100002020: 91377c00    	add	x0, x0, #3551
100002024: 940006ff    	bl	0x100003c20 <_strcmp+0x100003c20>
100002028: 7100af1f    	cmp	w24, #43
10000202c: 540006eb    	b.lt	0x100002108 <_polybench_original_main+0x900>
100002030: f94002e8    	ldr	x8, [x23]
100002034: 39400108    	ldrb	w8, [x8]
100002038: 35000688    	cbnz	w8, 0x100002108 <_polybench_original_main+0x900>
10000203c: d0000018    	adrp	x24, 0x100004000 <_polybench_original_main+0x83c>
100002040: f9400718    	ldr	x24, [x24, #8]
100002044: f9400303    	ldr	x3, [x24]
100002048: b0000000    	adrp	x0, 0x100003000 <_polybench_original_main+0x844>
10000204c: 913afc00    	add	x0, x0, #3775
100002050: 528002c1    	mov	w1, #22
100002054: 52800022    	mov	w2, #1
100002058: 940006e3    	bl	0x100003be4 <_strcmp+0x100003be4>
10000205c: f9400300    	ldr	x0, [x24]
100002060: b0000019    	adrp	x25, 0x100003000 <_polybench_original_main+0x85c>
100002064: 913b9739    	add	x25, x25, #3813
100002068: f90003f9    	str	x25, [sp]
10000206c: b0000001    	adrp	x1, 0x100003000 <_polybench_original_main+0x868>
100002070: 913b5821    	add	x1, x1, #3798
100002074: 940006d3    	bl	0x100003bc0 <_strcmp+0x100003bc0>
100002078: d280001a    	mov	x26, #0
10000207c: 529999bb    	mov	w27, #52429
100002080: 72b9999b    	movk	w27, #52428, lsl #16
100002084: 5299999c    	mov	w28, #52428
100002088: 72a1999c    	movk	w28, #3276, lsl #16
10000208c: b0000017    	adrp	x23, 0x100003000 <_polybench_original_main+0x888>
100002090: 913b9ef7    	add	x23, x23, #3815
100002094: 14000009    	b	0x1000020b8 <_polybench_original_main+0x8b0>
100002098: f9400300    	ldr	x0, [x24]
10000209c: fc7a7aa0    	ldr	d0, [x21, x26, lsl #3]
1000020a0: fd0003e0    	str	d0, [sp]
1000020a4: aa1703e1    	mov	x1, x23
1000020a8: 940006c6    	bl	0x100003bc0 <_strcmp+0x100003bc0>
1000020ac: 9100075a    	add	x26, x26, #1
1000020b0: f100ab5f    	cmp	x26, #42
1000020b4: 54000140    	b.eq	0x1000020dc <_polybench_original_main+0x8d4>
1000020b8: 12001f48    	and	w8, w26, #0xff
1000020bc: 1b1b7d08    	mul	w8, w8, w27
1000020c0: 13880908    	ror	w8, w8, #2
1000020c4: 6b1c011f    	cmp	w8, w28
1000020c8: 54fffe88    	b.hi	0x100002098 <_polybench_original_main+0x890>
1000020cc: f9400301    	ldr	x1, [x24]
1000020d0: 52800140    	mov	w0, #10
1000020d4: 940006be    	bl	0x100003bcc <_strcmp+0x100003bcc>
1000020d8: 17fffff0    	b	0x100002098 <_polybench_original_main+0x890>
1000020dc: f9400300    	ldr	x0, [x24]
1000020e0: f90003f9    	str	x25, [sp]
1000020e4: b0000001    	adrp	x1, 0x100003000 <_polybench_original_main+0x8e0>
1000020e8: 913bbc21    	add	x1, x1, #3823
1000020ec: 940006b5    	bl	0x100003bc0 <_strcmp+0x100003bc0>
1000020f0: f9400303    	ldr	x3, [x24]
1000020f4: b0000000    	adrp	x0, 0x100003000 <_polybench_original_main+0x8f0>
1000020f8: 913c0000    	add	x0, x0, #3840
1000020fc: 528002c1    	mov	w1, #22
100002100: 52800022    	mov	w2, #1
100002104: 940006b8    	bl	0x100003be4 <_strcmp+0x100003be4>
100002108: aa1303e0    	mov	x0, x19
10000210c: 940006b3    	bl	0x100003bd8 <_strcmp+0x100003bd8>
100002110: aa1403e0    	mov	x0, x20
100002114: 940006b1    	bl	0x100003bd8 <_strcmp+0x100003bd8>
100002118: aa1503e0    	mov	x0, x21
10000211c: 940006af    	bl	0x100003bd8 <_strcmp+0x100003bd8>
100002120: aa1603e0    	mov	x0, x22
100002124: 940006ad    	bl	0x100003bd8 <_strcmp+0x100003bd8>
100002128: 52800000    	mov	w0, #0
10000212c: a9477bfd    	ldp	x29, x30, [sp, #112]
100002130: a9464ff4    	ldp	x20, x19, [sp, #96]
100002134: a94557f6    	ldp	x22, x21, [sp, #80]
100002138: a9445ff8    	ldp	x24, x23, [sp, #64]
10000213c: a94367fa    	ldp	x26, x25, [sp, #48]
100002140: a9426ffc    	ldp	x28, x27, [sp, #32]
100002144: 910203ff    	add	sp, sp, #128
100002148: d65f03c0    	ret
10000214c: d0000008    	adrp	x8, 0x100004000 <_polybench_original_main+0x94c>
100002150: f9400508    	ldr	x8, [x8, #8]
100002154: f9400103    	ldr	x3, [x8]
100002158: b0000000    	adrp	x0, 0x100003000 <_polybench_original_main+0x954>
10000215c: 913ce800    	add	x0, x0, #3898
100002160: 52800641    	mov	w1, #50
100002164: 52800022    	mov	w2, #1
100002168: 9400069f    	bl	0x100003be4 <_strcmp+0x100003be4>
10000216c: 52800020    	mov	w0, #1
100002170: 94000691    	bl	0x100003bb4 <_strcmp+0x100003bb4>

0000000100002174 <_polybench_alloc_data>:
100002174: d10083ff    	sub	sp, sp, #32
100002178: a9017bfd    	stp	x29, x30, [sp, #16]
10000217c: 910043fd    	add	x29, sp, #16
100002180: 93407c28    	sxtw	x8, w1
100002184: 9b007d02    	mul	x2, x8, x0
100002188: f90007ff    	str	xzr, [sp, #8]
10000218c: 910023e0    	add	x0, sp, #8
100002190: 52820001    	mov	w1, #4096
100002194: 940006a0    	bl	0x100003c14 <_strcmp+0x100003c14>
100002198: aa0003e8    	mov	x8, x0
10000219c: f94007e0    	ldr	x0, [sp, #8]
1000021a0: f100001f    	cmp	x0, #0
1000021a4: 7a401900    	ccmp	w8, #0, #0, ne
1000021a8: 54000081    	b.ne	0x1000021b8 <_polybench_alloc_data+0x44>
1000021ac: a9417bfd    	ldp	x29, x30, [sp, #16]
1000021b0: 910083ff    	add	sp, sp, #32
1000021b4: d65f03c0    	ret
1000021b8: d0000008    	adrp	x8, 0x100004000 <_polybench_alloc_data+0x4c>
1000021bc: f9400508    	ldr	x8, [x8, #8]
1000021c0: f9400103    	ldr	x3, [x8]
1000021c4: b0000000    	adrp	x0, 0x100003000 <_polybench_alloc_data+0x54>
1000021c8: 913ce800    	add	x0, x0, #3898
1000021cc: 52800641    	mov	w1, #50
1000021d0: 52800022    	mov	w2, #1
1000021d4: 94000684    	bl	0x100003be4 <_strcmp+0x100003be4>
1000021d8: 52800020    	mov	w0, #1
1000021dc: 94000676    	bl	0x100003bb4 <_strcmp+0x100003bb4>

00000001000021e0 <_polybench_flush_cache>:
1000021e0: a9bf7bfd    	stp	x29, x30, [sp, #-16]!
1000021e4: 910003fd    	mov	x29, sp
1000021e8: 52802000    	mov	w0, #256
1000021ec: 72a00800    	movk	w0, #64, lsl #16
1000021f0: 52800101    	mov	w1, #8
1000021f4: 9400066a    	bl	0x100003b9c <_strcmp+0x100003b9c>
1000021f8: d2800008    	mov	x8, #0
1000021fc: 2f00e400    	movi	d0, #0000000000000000
100002200: 52810009    	mov	w9, #2048
100002204: 72a04009    	movk	w9, #512, lsl #16
100002208: 8b08000a    	add	x10, x0, x8
10000220c: 6d400941    	ldp	d1, d2, [x10]
100002210: 6d411143    	ldp	d3, d4, [x10, #16]
100002214: 1e612800    	fadd	d0, d0, d1
100002218: 1e622800    	fadd	d0, d0, d2
10000221c: 1e632800    	fadd	d0, d0, d3
100002220: 1e642800    	fadd	d0, d0, d4
100002224: 91008108    	add	x8, x8, #32
100002228: eb09011f    	cmp	x8, x9
10000222c: 54fffee1    	b.ne	0x100002208 <_polybench_flush_cache+0x28>
100002230: 1e649001    	fmov	d1, #10.00000000
100002234: 1e612000    	fcmp	d0, d1
100002238: 54000068    	b.hi	0x100002244 <_polybench_flush_cache+0x64>
10000223c: a8c17bfd    	ldp	x29, x30, [sp], #16
100002240: 14000666    	b	0x100003bd8 <_strcmp+0x100003bd8>
100002244: 94000629    	bl	0x100003ae8 <_polybench_flush_cache.cold.1>

0000000100002248 <_polybench_prepare_instruments>:
100002248: a9bf7bfd    	stp	x29, x30, [sp, #-16]!
10000224c: 910003fd    	mov	x29, sp
100002250: 52802000    	mov	w0, #256
100002254: 72a00800    	movk	w0, #64, lsl #16
100002258: 52800101    	mov	w1, #8
10000225c: 94000650    	bl	0x100003b9c <_strcmp+0x100003b9c>
100002260: d2800008    	mov	x8, #0
100002264: 2f00e400    	movi	d0, #0000000000000000
100002268: 52810009    	mov	w9, #2048
10000226c: 72a04009    	movk	w9, #512, lsl #16
100002270: 8b08000a    	add	x10, x0, x8
100002274: 6d400941    	ldp	d1, d2, [x10]
100002278: 6d411143    	ldp	d3, d4, [x10, #16]
10000227c: 1e612800    	fadd	d0, d0, d1
100002280: 1e622800    	fadd	d0, d0, d2
100002284: 1e632800    	fadd	d0, d0, d3
100002288: 1e642800    	fadd	d0, d0, d4
10000228c: 91008108    	add	x8, x8, #32
100002290: eb09011f    	cmp	x8, x9
100002294: 54fffee1    	b.ne	0x100002270 <_polybench_prepare_instruments+0x28>
100002298: 1e649001    	fmov	d1, #10.00000000
10000229c: 1e612000    	fcmp	d0, d1
1000022a0: 54000068    	b.hi	0x1000022ac <_polybench_prepare_instruments+0x64>
1000022a4: a8c17bfd    	ldp	x29, x30, [sp], #16
1000022a8: 1400064c    	b	0x100003bd8 <_strcmp+0x100003bd8>
1000022ac: 94000618    	bl	0x100003b0c <_polybench_prepare_instruments.cold.1>

00000001000022b0 <_polybench_timer_start>:
1000022b0: d100c3ff    	sub	sp, sp, #48
1000022b4: a9027bfd    	stp	x29, x30, [sp, #32]
1000022b8: 910083fd    	add	x29, sp, #32
1000022bc: 52802000    	mov	w0, #256
1000022c0: 72a00800    	movk	w0, #64, lsl #16
1000022c4: 52800101    	mov	w1, #8
1000022c8: 94000635    	bl	0x100003b9c <_strcmp+0x100003b9c>
1000022cc: d2800008    	mov	x8, #0
1000022d0: 2f00e400    	movi	d0, #0000000000000000
1000022d4: 52810009    	mov	w9, #2048
1000022d8: 72a04009    	movk	w9, #512, lsl #16
1000022dc: 8b08000a    	add	x10, x0, x8
1000022e0: 6d400941    	ldp	d1, d2, [x10]
1000022e4: 6d411143    	ldp	d3, d4, [x10, #16]
1000022e8: 1e612800    	fadd	d0, d0, d1
1000022ec: 1e622800    	fadd	d0, d0, d2
1000022f0: 1e632800    	fadd	d0, d0, d3
1000022f4: 1e642800    	fadd	d0, d0, d4
1000022f8: 91008108    	add	x8, x8, #32
1000022fc: eb09011f    	cmp	x8, x9
100002300: 54fffee1    	b.ne	0x1000022dc <_polybench_timer_start+0x2c>
100002304: 1e649001    	fmov	d1, #10.00000000
100002308: 1e612000    	fcmp	d0, d1
10000230c: 54000388    	b.hi	0x10000237c <_polybench_timer_start+0xcc>
100002310: 94000632    	bl	0x100003bd8 <_strcmp+0x100003bd8>
100002314: 910043e0    	add	x0, sp, #16
100002318: d2800001    	mov	x1, #0
10000231c: 94000635    	bl	0x100003bf0 <_strcmp+0x100003bf0>
100002320: 340000a0    	cbz	w0, 0x100002334 <_polybench_timer_start+0x84>
100002324: f90003e0    	str	x0, [sp]
100002328: b0000000    	adrp	x0, 0x100003000 <_polybench_timer_start+0x7c>
10000232c: 913c5c00    	add	x0, x0, #3863
100002330: 9400063c    	bl	0x100003c20 <_strcmp+0x100003c20>
100002334: fd400be0    	ldr	d0, [sp, #16]
100002338: 5e61d800    	scvtf	d0, d0
10000233c: bd401be1    	ldr	s1, [sp, #24]
100002340: 0f20a421    	sshll.2d	v1, v1, #0
100002344: 5e61d821    	scvtf	d1, d1
100002348: d29db1a8    	mov	x8, #60813
10000234c: f2b416a8    	movk	x8, #41141, lsl #16
100002350: f2d8dee8    	movk	x8, #50935, lsl #32
100002354: f2e7d608    	movk	x8, #16048, lsl #48
100002358: 9e670102    	fmov	d2, x8
10000235c: 1e620821    	fmul	d1, d1, d2
100002360: 1e602820    	fadd	d0, d1, d0
100002364: d0000028    	adrp	x8, 0x100008000 <_polybench_timer_start+0xcc>
100002368: 9100a108    	add	x8, x8, #40
10000236c: fd000100    	str	d0, [x8]
100002370: a9427bfd    	ldp	x29, x30, [sp, #32]
100002374: 9100c3ff    	add	sp, sp, #48
100002378: d65f03c0    	ret
10000237c: 940005ed    	bl	0x100003b30 <_polybench_timer_start.cold.1>

0000000100002380 <_polybench_timer_stop>:
100002380: d100c3ff    	sub	sp, sp, #48
100002384: a9027bfd    	stp	x29, x30, [sp, #32]
100002388: 910083fd    	add	x29, sp, #32
10000238c: 910043e0    	add	x0, sp, #16
100002390: d2800001    	mov	x1, #0
100002394: 94000617    	bl	0x100003bf0 <_strcmp+0x100003bf0>
100002398: 340000a0    	cbz	w0, 0x1000023ac <_polybench_timer_stop+0x2c>
10000239c: f90003e0    	str	x0, [sp]
1000023a0: b0000000    	adrp	x0, 0x100003000 <_polybench_timer_stop+0x24>
1000023a4: 913c5c00    	add	x0, x0, #3863
1000023a8: 9400061e    	bl	0x100003c20 <_strcmp+0x100003c20>
1000023ac: fd400be0    	ldr	d0, [sp, #16]
1000023b0: 5e61d800    	scvtf	d0, d0
1000023b4: bd401be1    	ldr	s1, [sp, #24]
1000023b8: 0f20a421    	sshll.2d	v1, v1, #0
1000023bc: 5e61d821    	scvtf	d1, d1
1000023c0: d29db1a8    	mov	x8, #60813
1000023c4: f2b416a8    	movk	x8, #41141, lsl #16
1000023c8: f2d8dee8    	movk	x8, #50935, lsl #32
1000023cc: f2e7d608    	movk	x8, #16048, lsl #48
1000023d0: 9e670102    	fmov	d2, x8
1000023d4: 1e620821    	fmul	d1, d1, d2
1000023d8: 1e602820    	fadd	d0, d1, d0
1000023dc: d0000028    	adrp	x8, 0x100008000 <_polybench_timer_print>
1000023e0: 91008108    	add	x8, x8, #32
1000023e4: fd000100    	str	d0, [x8]
1000023e8: a9427bfd    	ldp	x29, x30, [sp, #32]
1000023ec: 9100c3ff    	add	sp, sp, #48
1000023f0: d65f03c0    	ret

00000001000023f4 <_polybench_timer_print>:
1000023f4: d10083ff    	sub	sp, sp, #32
1000023f8: a9017bfd    	stp	x29, x30, [sp, #16]
1000023fc: 910043fd    	add	x29, sp, #16
100002400: d0000028    	adrp	x8, 0x100008000 <_polybench_timer_print+0x24>
100002404: 91008108    	add	x8, x8, #32
100002408: fd400100    	ldr	d0, [x8]
10000240c: d0000028    	adrp	x8, 0x100008000 <_polybench_timer_print+0x30>
100002410: 9100a108    	add	x8, x8, #40
100002414: fd400101    	ldr	d1, [x8]
100002418: 1e613800    	fsub	d0, d0, d1
10000241c: fd0003e0    	str	d0, [sp]
100002420: b0000000    	adrp	x0, 0x100003000 <_polybench_timer_print+0x30>
100002424: 91377c00    	add	x0, x0, #3551
100002428: 940005fe    	bl	0x100003c20 <_strcmp+0x100003c20>
10000242c: a9417bfd    	ldp	x29, x30, [sp, #16]
100002430: 910083ff    	add	sp, sp, #32
100002434: d65f03c0    	ret

0000000100002438 <_polybench_free_data>:
100002438: 140005e8    	b	0x100003bd8 <_strcmp+0x100003bd8>

000000010000243c <_main>:
10000243c: d10343ff    	sub	sp, sp, #208
100002440: 6d052beb    	stp	d11, d10, [sp, #80]
100002444: 6d0623e9    	stp	d9, d8, [sp, #96]
100002448: a9076ffc    	stp	x28, x27, [sp, #112]
10000244c: a90867fa    	stp	x26, x25, [sp, #128]
100002450: a9095ff8    	stp	x24, x23, [sp, #144]
100002454: a90a57f6    	stp	x22, x21, [sp, #160]
100002458: a90b4ff4    	stp	x20, x19, [sp, #176]
10000245c: a90c7bfd    	stp	x29, x30, [sp, #192]
100002460: 910303fd    	add	x29, sp, #192
100002464: aa0103f8    	mov	x24, x1
100002468: aa0003fc    	mov	x28, x0
10000246c: f90023ff    	str	xzr, [sp, #64]
100002470: 910103e0    	add	x0, sp, #64
100002474: 52820001    	mov	w1, #4096
100002478: 52863c02    	mov	w2, #12768
10000247c: 940005e6    	bl	0x100003c14 <_strcmp+0x100003c14>
100002480: f94023f6    	ldr	x22, [sp, #64]
100002484: f10002df    	cmp	x22, #0
100002488: 7a401800    	ccmp	w0, #0, #0, ne
10000248c: 5400afe1    	b.ne	0x100003a88 <_main+0x164c>
100002490: f90023ff    	str	xzr, [sp, #64]
100002494: 910103e0    	add	x0, sp, #64
100002498: 52820001    	mov	w1, #4096
10000249c: 52802a02    	mov	w2, #336
1000024a0: 940005dd    	bl	0x100003c14 <_strcmp+0x100003c14>
1000024a4: f94023f5    	ldr	x21, [sp, #64]
1000024a8: f10002bf    	cmp	x21, #0
1000024ac: 7a401800    	ccmp	w0, #0, #0, ne
1000024b0: 5400aec1    	b.ne	0x100003a88 <_main+0x164c>
1000024b4: f90023ff    	str	xzr, [sp, #64]
1000024b8: 910103e0    	add	x0, sp, #64
1000024bc: 52820001    	mov	w1, #4096
1000024c0: 52802a02    	mov	w2, #336
1000024c4: 940005d4    	bl	0x100003c14 <_strcmp+0x100003c14>
1000024c8: f94023f3    	ldr	x19, [sp, #64]
1000024cc: b400adf3    	cbz	x19, 0x100003a88 <_main+0x164c>
1000024d0: 3500adc0    	cbnz	w0, 0x100003a88 <_main+0x164c>
1000024d4: f90023ff    	str	xzr, [sp, #64]
1000024d8: 910103e0    	add	x0, sp, #64
1000024dc: 52820001    	mov	w1, #4096
1000024e0: 52802602    	mov	w2, #304
1000024e4: 940005cc    	bl	0x100003c14 <_strcmp+0x100003c14>
1000024e8: f94023f4    	ldr	x20, [sp, #64]
1000024ec: b400acf4    	cbz	x20, 0x100003a88 <_main+0x164c>
1000024f0: 3500acc0    	cbnz	w0, 0x100003a88 <_main+0x164c>
1000024f4: aa1603e0    	mov	x0, x22
1000024f8: 52863c01    	mov	w1, #12768
1000024fc: 940005a5    	bl	0x100003b90 <_strcmp+0x100003b90>
100002500: d2800008    	mov	x8, #0
100002504: 6f00e400    	movi.2d	v0, #0000000000000000
100002508: ad0982a0    	stp	q0, q0, [x21, #304]
10000250c: ad0882a0    	stp	q0, q0, [x21, #272]
100002510: ad0782a0    	stp	q0, q0, [x21, #240]
100002514: ad0682a0    	stp	q0, q0, [x21, #208]
100002518: ad0582a0    	stp	q0, q0, [x21, #176]
10000251c: ad0482a0    	stp	q0, q0, [x21, #144]
100002520: ad0382a0    	stp	q0, q0, [x21, #112]
100002524: ad0282a0    	stp	q0, q0, [x21, #80]
100002528: ad0182a0    	stp	q0, q0, [x21, #48]
10000252c: ad0082a0    	stp	q0, q0, [x21, #16]
100002530: 3d8002a0    	str	q0, [x21]
100002534: ad098260    	stp	q0, q0, [x19, #304]
100002538: ad088260    	stp	q0, q0, [x19, #272]
10000253c: ad078260    	stp	q0, q0, [x19, #240]
100002540: ad068260    	stp	q0, q0, [x19, #208]
100002544: ad058260    	stp	q0, q0, [x19, #176]
100002548: ad048260    	stp	q0, q0, [x19, #144]
10000254c: ad038260    	stp	q0, q0, [x19, #112]
100002550: ad028260    	stp	q0, q0, [x19, #80]
100002554: ad018260    	stp	q0, q0, [x19, #48]
100002558: ad008260    	stp	q0, q0, [x19, #16]
10000255c: 3d800260    	str	q0, [x19]
100002560: ad088280    	stp	q0, q0, [x20, #272]
100002564: ad078280    	stp	q0, q0, [x20, #240]
100002568: ad068280    	stp	q0, q0, [x20, #208]
10000256c: ad058280    	stp	q0, q0, [x20, #176]
100002570: ad048280    	stp	q0, q0, [x20, #144]
100002574: ad038280    	stp	q0, q0, [x20, #112]
100002578: ad028280    	stp	q0, q0, [x20, #80]
10000257c: ad018280    	stp	q0, q0, [x20, #48]
100002580: ad008280    	stp	q0, q0, [x20, #16]
100002584: 3d800280    	str	q0, [x20]
100002588: b0000009    	adrp	x9, 0x100003000 <_main+0x150>
10000258c: 3dc31520    	ldr	q0, [x9, #3152]
100002590: b0000009    	adrp	x9, 0x100003000 <_main+0x158>
100002594: 3dc31921    	ldr	q1, [x9, #3168]
100002598: ad0006a0    	stp	q0, q1, [x21]
10000259c: b0000009    	adrp	x9, 0x100003000 <_main+0x164>
1000025a0: 3dc31d20    	ldr	q0, [x9, #3184]
1000025a4: b0000009    	adrp	x9, 0x100003000 <_main+0x16c>
1000025a8: 3dc32121    	ldr	q1, [x9, #3200]
1000025ac: ad0106a0    	stp	q0, q1, [x21, #32]
1000025b0: b0000009    	adrp	x9, 0x100003000 <_main+0x178>
1000025b4: 3dc32520    	ldr	q0, [x9, #3216]
1000025b8: b0000009    	adrp	x9, 0x100003000 <_main+0x180>
1000025bc: 3dc32921    	ldr	q1, [x9, #3232]
1000025c0: ad0206a0    	stp	q0, q1, [x21, #64]
1000025c4: b0000009    	adrp	x9, 0x100003000 <_main+0x18c>
1000025c8: 3dc32d20    	ldr	q0, [x9, #3248]
1000025cc: b0000009    	adrp	x9, 0x100003000 <_main+0x194>
1000025d0: 3dc33121    	ldr	q1, [x9, #3264]
1000025d4: ad0306a0    	stp	q0, q1, [x21, #96]
1000025d8: b0000009    	adrp	x9, 0x100003000 <_main+0x1a0>
1000025dc: 3dc33520    	ldr	q0, [x9, #3280]
1000025e0: b0000009    	adrp	x9, 0x100003000 <_main+0x1a8>
1000025e4: 3dc33921    	ldr	q1, [x9, #3296]
1000025e8: ad0406a0    	stp	q0, q1, [x21, #128]
1000025ec: b0000009    	adrp	x9, 0x100003000 <_main+0x1b4>
1000025f0: 3dc33d20    	ldr	q0, [x9, #3312]
1000025f4: b0000009    	adrp	x9, 0x100003000 <_main+0x1bc>
1000025f8: 3dc34121    	ldr	q1, [x9, #3328]
1000025fc: ad0506a0    	stp	q0, q1, [x21, #160]
100002600: b0000009    	adrp	x9, 0x100003000 <_main+0x1c8>
100002604: 3dc34520    	ldr	q0, [x9, #3344]
100002608: b0000009    	adrp	x9, 0x100003000 <_main+0x1d0>
10000260c: 3dc34921    	ldr	q1, [x9, #3360]
100002610: ad0606a0    	stp	q0, q1, [x21, #192]
100002614: b0000009    	adrp	x9, 0x100003000 <_main+0x1dc>
100002618: 3dc34d20    	ldr	q0, [x9, #3376]
10000261c: b0000009    	adrp	x9, 0x100003000 <_main+0x1e4>
100002620: 3dc35121    	ldr	q1, [x9, #3392]
100002624: ad0706a0    	stp	q0, q1, [x21, #224]
100002628: b0000009    	adrp	x9, 0x100003000 <_main+0x1f0>
10000262c: 3dc35520    	ldr	q0, [x9, #3408]
100002630: b0000009    	adrp	x9, 0x100003000 <_main+0x1f8>
100002634: 3dc35921    	ldr	q1, [x9, #3424]
100002638: ad0806a0    	stp	q0, q1, [x21, #256]
10000263c: b0000009    	adrp	x9, 0x100003000 <_main+0x204>
100002640: 3dc35d20    	ldr	q0, [x9, #3440]
100002644: b0000009    	adrp	x9, 0x100003000 <_main+0x20c>
100002648: 3dc36121    	ldr	q1, [x9, #3456]
10000264c: ad0906a0    	stp	q0, q1, [x21, #288]
100002650: b0000009    	adrp	x9, 0x100003000 <_main+0x218>
100002654: 3dc36520    	ldr	q0, [x9, #3472]
100002658: 3d8052a0    	str	q0, [x21, #320]
10000265c: b0000009    	adrp	x9, 0x100003000 <_main+0x224>
100002660: 3dc36920    	ldr	q0, [x9, #3488]
100002664: 52818629    	mov	w9, #3121
100002668: 72a61869    	movk	w9, #12483, lsl #16
10000266c: 5280054a    	mov	w10, #42
100002670: d2d8000b    	mov	x11, #211106232532992
100002674: f2e80ceb    	movk	x11, #16487, lsl #48
100002678: 4e080d61    	dup.2d	v1, x11
10000267c: 5280004b    	mov	w11, #2
100002680: 4e080d62    	dup.2d	v2, x11
100002684: aa1603eb    	mov	x11, x22
100002688: d280000c    	mov	x12, #0
10000268c: 4e080d03    	dup.2d	v3, x8
100002690: 4ea01c04    	mov.16b	v4, v0
100002694: 4ee38485    	add.2d	v5, v4, v3
100002698: 0ea128a5    	xtn.2s	v5, v5
10000269c: 0e0c3cad    	mov.s	w13, v5[1]
1000026a0: 53017dae    	lsr	w14, w13, #1
1000026a4: 9ba97dce    	umull	x14, w14, w9
1000026a8: d362fdce    	lsr	x14, x14, #34
1000026ac: 1e2600af    	fmov	w15, s5
1000026b0: 53017df0    	lsr	w16, w15, #1
1000026b4: 9ba97e10    	umull	x16, w16, w9
1000026b8: d362fe10    	lsr	x16, x16, #34
1000026bc: 1b0ab5cd    	msub	w13, w14, w10, w13
1000026c0: 1b0abe0e    	msub	w14, w16, w10, w15
1000026c4: 1e2701c5    	fmov	s5, w14
1000026c8: 4e0c1da5    	mov.s	v5[1], w13
1000026cc: 2f20a4a5    	ushll.2d	v5, v5, #0
1000026d0: 4e61d8a5    	scvtf.2d	v5, v5
1000026d4: 6e61fca5    	fdiv.2d	v5, v5, v1
1000026d8: 3cac6965    	str	q5, [x11, x12]
1000026dc: 4ee28484    	add.2d	v4, v4, v2
1000026e0: 9100418c    	add	x12, x12, #16
1000026e4: f105419f    	cmp	x12, #336
1000026e8: 54fffd61    	b.ne	0x100002694 <_main+0x258>
1000026ec: 91000508    	add	x8, x8, #1
1000026f0: 9105416b    	add	x11, x11, #336
1000026f4: f100991f    	cmp	x8, #38
1000026f8: 54fffc81    	b.ne	0x100002688 <_main+0x24c>
1000026fc: 71000b9f    	cmp	w28, #2
100002700: 540000cb    	b.lt	0x100002718 <_main+0x2dc>
100002704: f9400700    	ldr	x0, [x24, #8]
100002708: b0000001    	adrp	x1, 0x100003000 <_main+0x2d0>
10000270c: 91379821    	add	x1, x1, #3558
100002710: 9400054d    	bl	0x100003c44 <_strcmp+0x100003c44>
100002714: 340077c0    	cbz	w0, 0x10000360c <_main+0x11d0>
100002718: 52863c00    	mov	w0, #12768
10000271c: 94000538    	bl	0x100003bfc <_strcmp+0x100003bfc>
100002720: f9001fe0    	str	x0, [sp, #56]
100002724: aa1603e1    	mov	x1, x22
100002728: 52863c02    	mov	w2, #12768
10000272c: 94000537    	bl	0x100003c08 <_strcmp+0x100003c08>
100002730: 52802a17    	mov	w23, #336
100002734: 52802a00    	mov	w0, #336
100002738: 94000531    	bl	0x100003bfc <_strcmp+0x100003bfc>
10000273c: f9001be0    	str	x0, [sp, #48]
100002740: aa1503e1    	mov	x1, x21
100002744: 52802a02    	mov	w2, #336
100002748: 94000530    	bl	0x100003c08 <_strcmp+0x100003c08>
10000274c: 52802a00    	mov	w0, #336
100002750: 9400052b    	bl	0x100003bfc <_strcmp+0x100003bfc>
100002754: f90017e0    	str	x0, [sp, #40]
100002758: aa1303e1    	mov	x1, x19
10000275c: 52802a02    	mov	w2, #336
100002760: 9400052a    	bl	0x100003c08 <_strcmp+0x100003c08>
100002764: 52802600    	mov	w0, #304
100002768: 94000525    	bl	0x100003bfc <_strcmp+0x100003bfc>
10000276c: aa0003fa    	mov	x26, x0
100002770: aa1403e1    	mov	x1, x20
100002774: 52802602    	mov	w2, #304
100002778: 94000524    	bl	0x100003c08 <_strcmp+0x100003c08>
10000277c: d2800008    	mov	x8, #0
100002780: 6f00e400    	movi.2d	v0, #0000000000000000
100002784: ad000260    	stp	q0, q0, [x19]
100002788: ad010260    	stp	q0, q0, [x19, #32]
10000278c: ad020260    	stp	q0, q0, [x19, #64]
100002790: ad030260    	stp	q0, q0, [x19, #96]
100002794: ad040260    	stp	q0, q0, [x19, #128]
100002798: ad050260    	stp	q0, q0, [x19, #160]
10000279c: ad060260    	stp	q0, q0, [x19, #192]
1000027a0: ad070260    	stp	q0, q0, [x19, #224]
1000027a4: ad080260    	stp	q0, q0, [x19, #256]
1000027a8: ad090260    	stp	q0, q0, [x19, #288]
1000027ac: 91054269    	add	x9, x19, #336
1000027b0: 3d805260    	str	q0, [x19, #320]
1000027b4: 2f00e400    	movi	d0, #0000000000000000
1000027b8: aa1603ea    	mov	x10, x22
1000027bc: 14000064    	b	0x10000294c <_main+0x510>
1000027c0: 3dc00162    	ldr	q2, [x11]
1000027c4: 4fc19042    	fmul.2d	v2, v2, v1[0]
1000027c8: ad401263    	ldp	q3, q4, [x19]
1000027cc: 4e62d462    	fadd.2d	v2, v3, v2
1000027d0: 3d800262    	str	q2, [x19]
1000027d4: 3dc00562    	ldr	q2, [x11, #16]
1000027d8: 4fc19042    	fmul.2d	v2, v2, v1[0]
1000027dc: 4e62d482    	fadd.2d	v2, v4, v2
1000027e0: 3d800662    	str	q2, [x19, #16]
1000027e4: 3dc00962    	ldr	q2, [x11, #32]
1000027e8: 4fc19042    	fmul.2d	v2, v2, v1[0]
1000027ec: ad411263    	ldp	q3, q4, [x19, #32]
1000027f0: 4e62d462    	fadd.2d	v2, v3, v2
1000027f4: 3d800a62    	str	q2, [x19, #32]
1000027f8: 3dc00d62    	ldr	q2, [x11, #48]
1000027fc: 4fc19042    	fmul.2d	v2, v2, v1[0]
100002800: 4e62d482    	fadd.2d	v2, v4, v2
100002804: 3d800e62    	str	q2, [x19, #48]
100002808: 3dc01162    	ldr	q2, [x11, #64]
10000280c: 4fc19042    	fmul.2d	v2, v2, v1[0]
100002810: ad421263    	ldp	q3, q4, [x19, #64]
100002814: 4e62d462    	fadd.2d	v2, v3, v2
100002818: 3d801262    	str	q2, [x19, #64]
10000281c: 3dc01562    	ldr	q2, [x11, #80]
100002820: 4fc19042    	fmul.2d	v2, v2, v1[0]
100002824: 4e62d482    	fadd.2d	v2, v4, v2
100002828: 3d801662    	str	q2, [x19, #80]
10000282c: 3dc01962    	ldr	q2, [x11, #96]
100002830: 4fc19042    	fmul.2d	v2, v2, v1[0]
100002834: ad431263    	ldp	q3, q4, [x19, #96]
100002838: 4e62d462    	fadd.2d	v2, v3, v2
10000283c: 3d801a62    	str	q2, [x19, #96]
100002840: 3dc01d62    	ldr	q2, [x11, #112]
100002844: 4fc19042    	fmul.2d	v2, v2, v1[0]
100002848: 4e62d482    	fadd.2d	v2, v4, v2
10000284c: 3d801e62    	str	q2, [x19, #112]
100002850: 3dc02162    	ldr	q2, [x11, #128]
100002854: 4fc19042    	fmul.2d	v2, v2, v1[0]
100002858: ad441263    	ldp	q3, q4, [x19, #128]
10000285c: 4e62d462    	fadd.2d	v2, v3, v2
100002860: 3d802262    	str	q2, [x19, #128]
100002864: 3dc02562    	ldr	q2, [x11, #144]
100002868: 4fc19042    	fmul.2d	v2, v2, v1[0]
10000286c: 4e62d482    	fadd.2d	v2, v4, v2
100002870: 3d802662    	str	q2, [x19, #144]
100002874: 3dc02962    	ldr	q2, [x11, #160]
100002878: 4fc19042    	fmul.2d	v2, v2, v1[0]
10000287c: ad451263    	ldp	q3, q4, [x19, #160]
100002880: 4e62d462    	fadd.2d	v2, v3, v2
100002884: 3d802a62    	str	q2, [x19, #160]
100002888: 3dc02d62    	ldr	q2, [x11, #176]
10000288c: 4fc19042    	fmul.2d	v2, v2, v1[0]
100002890: 4e62d482    	fadd.2d	v2, v4, v2
100002894: 3d802e62    	str	q2, [x19, #176]
100002898: 3dc03162    	ldr	q2, [x11, #192]
10000289c: 4fc19042    	fmul.2d	v2, v2, v1[0]
1000028a0: ad461263    	ldp	q3, q4, [x19, #192]
1000028a4: 4e62d462    	fadd.2d	v2, v3, v2
1000028a8: 3d803262    	str	q2, [x19, #192]
1000028ac: 3dc03562    	ldr	q2, [x11, #208]
1000028b0: 4fc19042    	fmul.2d	v2, v2, v1[0]
1000028b4: 4e62d482    	fadd.2d	v2, v4, v2
1000028b8: 3d803662    	str	q2, [x19, #208]
1000028bc: 3dc03962    	ldr	q2, [x11, #224]
1000028c0: 4fc19042    	fmul.2d	v2, v2, v1[0]
1000028c4: ad471263    	ldp	q3, q4, [x19, #224]
1000028c8: 4e62d462    	fadd.2d	v2, v3, v2
1000028cc: 3d803a62    	str	q2, [x19, #224]
1000028d0: 3dc03d62    	ldr	q2, [x11, #240]
1000028d4: 4fc19042    	fmul.2d	v2, v2, v1[0]
1000028d8: 4e62d482    	fadd.2d	v2, v4, v2
1000028dc: 3d803e62    	str	q2, [x19, #240]
1000028e0: 3dc04162    	ldr	q2, [x11, #256]
1000028e4: 4fc19042    	fmul.2d	v2, v2, v1[0]
1000028e8: ad481263    	ldp	q3, q4, [x19, #256]
1000028ec: 4e62d462    	fadd.2d	v2, v3, v2
1000028f0: 3d804262    	str	q2, [x19, #256]
1000028f4: 3dc04562    	ldr	q2, [x11, #272]
1000028f8: 4fc19042    	fmul.2d	v2, v2, v1[0]
1000028fc: 4e62d482    	fadd.2d	v2, v4, v2
100002900: 3d804662    	str	q2, [x19, #272]
100002904: 3dc04962    	ldr	q2, [x11, #288]
100002908: 4fc19042    	fmul.2d	v2, v2, v1[0]
10000290c: ad491263    	ldp	q3, q4, [x19, #288]
100002910: 4e62d462    	fadd.2d	v2, v3, v2
100002914: 3d804a62    	str	q2, [x19, #288]
100002918: 3dc04d62    	ldr	q2, [x11, #304]
10000291c: 4fc19042    	fmul.2d	v2, v2, v1[0]
100002920: 4e62d482    	fadd.2d	v2, v4, v2
100002924: 3d804e62    	str	q2, [x19, #304]
100002928: 3dc05262    	ldr	q2, [x19, #320]
10000292c: 3dc05163    	ldr	q3, [x11, #320]
100002930: 4fc19061    	fmul.2d	v1, v3, v1[0]
100002934: 4e61d441    	fadd.2d	v1, v2, v1
100002938: 3d805261    	str	q1, [x19, #320]
10000293c: 91000508    	add	x8, x8, #1
100002940: 9105414a    	add	x10, x10, #336
100002944: f100991f    	cmp	x8, #38
100002948: 54001d40    	b.eq	0x100002cf0 <_main+0x8b4>
10000294c: 8b080e8c    	add	x12, x20, x8, lsl #3
100002950: f900019f    	str	xzr, [x12]
100002954: 9b17590b    	madd	x11, x8, x23, x22
100002958: fd400161    	ldr	d1, [x11]
10000295c: fd4002a2    	ldr	d2, [x21]
100002960: 1e620821    	fmul	d1, d1, d2
100002964: 1e602821    	fadd	d1, d1, d0
100002968: fd000181    	str	d1, [x12]
10000296c: fd400562    	ldr	d2, [x11, #8]
100002970: fd4006a3    	ldr	d3, [x21, #8]
100002974: 1e630842    	fmul	d2, d2, d3
100002978: 1e622821    	fadd	d1, d1, d2
10000297c: fd000181    	str	d1, [x12]
100002980: fd400962    	ldr	d2, [x11, #16]
100002984: fd400aa3    	ldr	d3, [x21, #16]
100002988: 1e630842    	fmul	d2, d2, d3
10000298c: 1e622821    	fadd	d1, d1, d2
100002990: fd000181    	str	d1, [x12]
100002994: fd400d62    	ldr	d2, [x11, #24]
100002998: fd400ea3    	ldr	d3, [x21, #24]
10000299c: 1e630842    	fmul	d2, d2, d3
1000029a0: 1e622821    	fadd	d1, d1, d2
1000029a4: fd000181    	str	d1, [x12]
1000029a8: fd401162    	ldr	d2, [x11, #32]
1000029ac: fd4012a3    	ldr	d3, [x21, #32]
1000029b0: 1e630842    	fmul	d2, d2, d3
1000029b4: 1e622821    	fadd	d1, d1, d2
1000029b8: fd000181    	str	d1, [x12]
1000029bc: fd401562    	ldr	d2, [x11, #40]
1000029c0: fd4016a3    	ldr	d3, [x21, #40]
1000029c4: 1e630842    	fmul	d2, d2, d3
1000029c8: 1e622821    	fadd	d1, d1, d2
1000029cc: fd000181    	str	d1, [x12]
1000029d0: fd401962    	ldr	d2, [x11, #48]
1000029d4: fd401aa3    	ldr	d3, [x21, #48]
1000029d8: 1e630842    	fmul	d2, d2, d3
1000029dc: 1e622821    	fadd	d1, d1, d2
1000029e0: fd000181    	str	d1, [x12]
1000029e4: fd401d62    	ldr	d2, [x11, #56]
1000029e8: fd401ea3    	ldr	d3, [x21, #56]
1000029ec: 1e630842    	fmul	d2, d2, d3
1000029f0: 1e622821    	fadd	d1, d1, d2
1000029f4: fd000181    	str	d1, [x12]
1000029f8: fd402162    	ldr	d2, [x11, #64]
1000029fc: fd4022a3    	ldr	d3, [x21, #64]
100002a00: 1e630842    	fmul	d2, d2, d3
100002a04: 1e622821    	fadd	d1, d1, d2
100002a08: fd000181    	str	d1, [x12]
100002a0c: fd402562    	ldr	d2, [x11, #72]
100002a10: fd4026a3    	ldr	d3, [x21, #72]
100002a14: 1e630842    	fmul	d2, d2, d3
100002a18: 1e622821    	fadd	d1, d1, d2
100002a1c: fd000181    	str	d1, [x12]
100002a20: fd402962    	ldr	d2, [x11, #80]
100002a24: fd402aa3    	ldr	d3, [x21, #80]
100002a28: 1e630842    	fmul	d2, d2, d3
100002a2c: 1e622821    	fadd	d1, d1, d2
100002a30: fd000181    	str	d1, [x12]
100002a34: fd402d62    	ldr	d2, [x11, #88]
100002a38: fd402ea3    	ldr	d3, [x21, #88]
100002a3c: 1e630842    	fmul	d2, d2, d3
100002a40: 1e622821    	fadd	d1, d1, d2
100002a44: fd000181    	str	d1, [x12]
100002a48: fd403162    	ldr	d2, [x11, #96]
100002a4c: fd4032a3    	ldr	d3, [x21, #96]
100002a50: 1e630842    	fmul	d2, d2, d3
100002a54: 1e622821    	fadd	d1, d1, d2
100002a58: fd000181    	str	d1, [x12]
100002a5c: fd403562    	ldr	d2, [x11, #104]
100002a60: fd4036a3    	ldr	d3, [x21, #104]
100002a64: 1e630842    	fmul	d2, d2, d3
100002a68: 1e622821    	fadd	d1, d1, d2
100002a6c: fd000181    	str	d1, [x12]
100002a70: fd403962    	ldr	d2, [x11, #112]
100002a74: fd403aa3    	ldr	d3, [x21, #112]
100002a78: 1e630842    	fmul	d2, d2, d3
100002a7c: 1e622821    	fadd	d1, d1, d2
100002a80: fd000181    	str	d1, [x12]
100002a84: fd403d62    	ldr	d2, [x11, #120]
100002a88: fd403ea3    	ldr	d3, [x21, #120]
100002a8c: 1e630842    	fmul	d2, d2, d3
100002a90: 1e622821    	fadd	d1, d1, d2
100002a94: fd000181    	str	d1, [x12]
100002a98: fd404162    	ldr	d2, [x11, #128]
100002a9c: fd4042a3    	ldr	d3, [x21, #128]
100002aa0: 1e630842    	fmul	d2, d2, d3
100002aa4: 1e622821    	fadd	d1, d1, d2
100002aa8: fd000181    	str	d1, [x12]
100002aac: fd404562    	ldr	d2, [x11, #136]
100002ab0: fd4046a3    	ldr	d3, [x21, #136]
100002ab4: 1e630842    	fmul	d2, d2, d3
100002ab8: 1e622821    	fadd	d1, d1, d2
100002abc: fd000181    	str	d1, [x12]
100002ac0: fd404962    	ldr	d2, [x11, #144]
100002ac4: fd404aa3    	ldr	d3, [x21, #144]
100002ac8: 1e630842    	fmul	d2, d2, d3
100002acc: 1e622821    	fadd	d1, d1, d2
100002ad0: fd000181    	str	d1, [x12]
100002ad4: fd404d62    	ldr	d2, [x11, #152]
100002ad8: fd404ea3    	ldr	d3, [x21, #152]
100002adc: 1e630842    	fmul	d2, d2, d3
100002ae0: 1e622821    	fadd	d1, d1, d2
100002ae4: fd000181    	str	d1, [x12]
100002ae8: fd405162    	ldr	d2, [x11, #160]
100002aec: fd4052a3    	ldr	d3, [x21, #160]
100002af0: 1e630842    	fmul	d2, d2, d3
100002af4: 1e622821    	fadd	d1, d1, d2
100002af8: fd000181    	str	d1, [x12]
100002afc: fd405562    	ldr	d2, [x11, #168]
100002b00: fd4056a3    	ldr	d3, [x21, #168]
100002b04: 1e630842    	fmul	d2, d2, d3
100002b08: 1e622821    	fadd	d1, d1, d2
100002b0c: fd000181    	str	d1, [x12]
100002b10: fd405962    	ldr	d2, [x11, #176]
100002b14: fd405aa3    	ldr	d3, [x21, #176]
100002b18: 1e630842    	fmul	d2, d2, d3
100002b1c: 1e622821    	fadd	d1, d1, d2
100002b20: fd000181    	str	d1, [x12]
100002b24: fd405d62    	ldr	d2, [x11, #184]
100002b28: fd405ea3    	ldr	d3, [x21, #184]
100002b2c: 1e630842    	fmul	d2, d2, d3
100002b30: 1e622821    	fadd	d1, d1, d2
100002b34: fd000181    	str	d1, [x12]
100002b38: fd406162    	ldr	d2, [x11, #192]
100002b3c: fd4062a3    	ldr	d3, [x21, #192]
100002b40: 1e630842    	fmul	d2, d2, d3
100002b44: 1e622821    	fadd	d1, d1, d2
100002b48: fd000181    	str	d1, [x12]
100002b4c: fd406562    	ldr	d2, [x11, #200]
100002b50: fd4066a3    	ldr	d3, [x21, #200]
100002b54: 1e630842    	fmul	d2, d2, d3
100002b58: 1e622821    	fadd	d1, d1, d2
100002b5c: fd000181    	str	d1, [x12]
100002b60: fd406962    	ldr	d2, [x11, #208]
100002b64: fd406aa3    	ldr	d3, [x21, #208]
100002b68: 1e630842    	fmul	d2, d2, d3
100002b6c: 1e622821    	fadd	d1, d1, d2
100002b70: fd000181    	str	d1, [x12]
100002b74: fd406d62    	ldr	d2, [x11, #216]
100002b78: fd406ea3    	ldr	d3, [x21, #216]
100002b7c: 1e630842    	fmul	d2, d2, d3
100002b80: 1e622821    	fadd	d1, d1, d2
100002b84: fd000181    	str	d1, [x12]
100002b88: fd407162    	ldr	d2, [x11, #224]
100002b8c: fd4072a3    	ldr	d3, [x21, #224]
100002b90: 1e630842    	fmul	d2, d2, d3
100002b94: 1e622821    	fadd	d1, d1, d2
100002b98: fd000181    	str	d1, [x12]
100002b9c: fd407562    	ldr	d2, [x11, #232]
100002ba0: fd4076a3    	ldr	d3, [x21, #232]
100002ba4: 1e630842    	fmul	d2, d2, d3
100002ba8: 1e622821    	fadd	d1, d1, d2
100002bac: fd000181    	str	d1, [x12]
100002bb0: fd407962    	ldr	d2, [x11, #240]
100002bb4: fd407aa3    	ldr	d3, [x21, #240]
100002bb8: 1e630842    	fmul	d2, d2, d3
100002bbc: 1e622821    	fadd	d1, d1, d2
100002bc0: fd000181    	str	d1, [x12]
100002bc4: fd407d62    	ldr	d2, [x11, #248]
100002bc8: fd407ea3    	ldr	d3, [x21, #248]
100002bcc: 1e630842    	fmul	d2, d2, d3
100002bd0: 1e622821    	fadd	d1, d1, d2
100002bd4: fd000181    	str	d1, [x12]
100002bd8: fd408162    	ldr	d2, [x11, #256]
100002bdc: fd4082a3    	ldr	d3, [x21, #256]
100002be0: 1e630842    	fmul	d2, d2, d3
100002be4: 1e622821    	fadd	d1, d1, d2
100002be8: fd000181    	str	d1, [x12]
100002bec: fd408562    	ldr	d2, [x11, #264]
100002bf0: fd4086a3    	ldr	d3, [x21, #264]
100002bf4: 1e630842    	fmul	d2, d2, d3
100002bf8: 1e622821    	fadd	d1, d1, d2
100002bfc: fd000181    	str	d1, [x12]
100002c00: fd408962    	ldr	d2, [x11, #272]
100002c04: fd408aa3    	ldr	d3, [x21, #272]
100002c08: 1e630842    	fmul	d2, d2, d3
100002c0c: 1e622821    	fadd	d1, d1, d2
100002c10: fd000181    	str	d1, [x12]
100002c14: fd408d62    	ldr	d2, [x11, #280]
100002c18: fd408ea3    	ldr	d3, [x21, #280]
100002c1c: 1e630842    	fmul	d2, d2, d3
100002c20: 1e622821    	fadd	d1, d1, d2
100002c24: fd000181    	str	d1, [x12]
100002c28: fd409162    	ldr	d2, [x11, #288]
100002c2c: fd4092a3    	ldr	d3, [x21, #288]
100002c30: 1e630842    	fmul	d2, d2, d3
100002c34: 1e622821    	fadd	d1, d1, d2
100002c38: fd000181    	str	d1, [x12]
100002c3c: fd409562    	ldr	d2, [x11, #296]
100002c40: fd4096a3    	ldr	d3, [x21, #296]
100002c44: 1e630842    	fmul	d2, d2, d3
100002c48: 1e622821    	fadd	d1, d1, d2
100002c4c: fd000181    	str	d1, [x12]
100002c50: fd409962    	ldr	d2, [x11, #304]
100002c54: fd409aa3    	ldr	d3, [x21, #304]
100002c58: 1e630842    	fmul	d2, d2, d3
100002c5c: 1e622821    	fadd	d1, d1, d2
100002c60: fd000181    	str	d1, [x12]
100002c64: fd409d62    	ldr	d2, [x11, #312]
100002c68: fd409ea3    	ldr	d3, [x21, #312]
100002c6c: 1e630842    	fmul	d2, d2, d3
100002c70: 1e622821    	fadd	d1, d1, d2
100002c74: fd000181    	str	d1, [x12]
100002c78: fd40a162    	ldr	d2, [x11, #320]
100002c7c: fd40a2a3    	ldr	d3, [x21, #320]
100002c80: 1e630842    	fmul	d2, d2, d3
100002c84: 1e622821    	fadd	d1, d1, d2
100002c88: fd000181    	str	d1, [x12]
100002c8c: fd40a562    	ldr	d2, [x11, #328]
100002c90: fd40a6a3    	ldr	d3, [x21, #328]
100002c94: 1e630842    	fmul	d2, d2, d3
100002c98: 1e622821    	fadd	d1, d1, d2
100002c9c: aa0c03ed    	mov	x13, x12
100002ca0: fc0085a1    	str	d1, [x13], #8
100002ca4: 9105416e    	add	x14, x11, #336
100002ca8: eb0d027f    	cmp	x19, x13
100002cac: fa493182    	ccmp	x12, x9, #2, lo
100002cb0: 1a9f27ed    	cset	w13, lo
100002cb4: eb09017f    	cmp	x11, x9
100002cb8: fa4e3262    	ccmp	x19, x14, #2, lo
100002cbc: 54000043    	b.lo	0x100002cc4 <_main+0x888>
100002cc0: 34ffd80d    	cbz	w13, 0x1000027c0 <_main+0x384>
100002cc4: d280000b    	mov	x11, #0
100002cc8: fc6b6a61    	ldr	d1, [x19, x11]
100002ccc: fc6b6942    	ldr	d2, [x10, x11]
100002cd0: fd400183    	ldr	d3, [x12]
100002cd4: 1e630842    	fmul	d2, d2, d3
100002cd8: 1e622821    	fadd	d1, d1, d2
100002cdc: fc2b6a61    	str	d1, [x19, x11]
100002ce0: 9100216b    	add	x11, x11, #8
100002ce4: f105417f    	cmp	x11, #336
100002ce8: 54ffff01    	b.ne	0x100002cc8 <_main+0x88c>
100002cec: 17ffff14    	b	0x10000293c <_main+0x500>
100002cf0: 71000b9f    	cmp	w28, #2
100002cf4: 5400010d    	b.le	0x100002d14 <_main+0x8d8>
100002cf8: f9400b00    	ldr	x0, [x24, #16]
100002cfc: b0000001    	adrp	x1, 0x100003000 <_main+0x8c4>
100002d00: 913a4421    	add	x1, x1, #3729
100002d04: 940003d0    	bl	0x100003c44 <_strcmp+0x100003c44>
100002d08: 7100001f    	cmp	w0, #0
100002d0c: 1a9f17f7    	cset	w23, eq
100002d10: 14000006    	b	0x100002d28 <_main+0x8ec>
100002d14: 52800017    	mov	w23, #0
100002d18: 5280001b    	mov	w27, #0
100002d1c: 52800000    	mov	w0, #0
100002d20: 71000b9f    	cmp	w28, #2
100002d24: 5400008b    	b.lt	0x100002d34 <_main+0x8f8>
100002d28: f9400700    	ldr	x0, [x24, #8]
100002d2c: 94000396    	bl	0x100003b84 <_strcmp+0x100003b84>
100002d30: aa1703fb    	mov	x27, x23
100002d34: 7100041f    	cmp	w0, #1
100002d38: b90017e0    	str	w0, [sp, #20]
100002d3c: 1a9fc408    	csinc	w8, w0, wzr, gt
100002d40: f9000fe8    	str	x8, [sp, #24]
100002d44: d37d7d00    	ubfiz	x0, x8, #3, #32
100002d48: 940003ad    	bl	0x100003bfc <_strcmp+0x100003bfc>
100002d4c: f90013e0    	str	x0, [sp, #32]
100002d50: d2800017    	mov	x23, #0
100002d54: 52802a1c    	mov	w28, #336
100002d58: 52810018    	mov	w24, #2048
100002d5c: 72a04018    	movk	w24, #512, lsl #16
100002d60: 1e649008    	fmov	d8, #10.00000000
100002d64: d29ad2b9    	mov	x25, #54933
100002d68: f2bd04d9    	movk	x25, #59430, lsl #16
100002d6c: f2c5c179    	movk	x25, #11787, lsl #32
100002d70: f2e7c239    	movk	x25, #15889, lsl #48
100002d74: 2f00e409    	movi	d9, #0000000000000000
100002d78: 14000011    	b	0x100002dbc <_main+0x980>
100002d7c: 910103e1    	add	x1, sp, #64
100002d80: 52800100    	mov	w0, #8
100002d84: 94000389    	bl	0x100003ba8 <_strcmp+0x100003ba8>
100002d88: 6d4407e0    	ldp	d0, d1, [sp, #64]
100002d8c: 5e61d800    	scvtf	d0, d0
100002d90: 5e61d821    	scvtf	d1, d1
100002d94: 9e670322    	fmov	d2, x25
100002d98: 1e620821    	fmul	d1, d1, d2
100002d9c: 1e602820    	fadd	d0, d1, d0
100002da0: 1e6a3800    	fsub	d0, d0, d10
100002da4: f94013e8    	ldr	x8, [sp, #32]
100002da8: fc377900    	str	d0, [x8, x23, lsl #3]
100002dac: 910006f7    	add	x23, x23, #1
100002db0: f9400fe8    	ldr	x8, [sp, #24]
100002db4: eb0802ff    	cmp	x23, x8
100002db8: 540037c0    	b.eq	0x1000034b0 <_main+0x1074>
100002dbc: aa1603e0    	mov	x0, x22
100002dc0: f9401fe1    	ldr	x1, [sp, #56]
100002dc4: 52863c02    	mov	w2, #12768
100002dc8: 94000390    	bl	0x100003c08 <_strcmp+0x100003c08>
100002dcc: aa1503e0    	mov	x0, x21
100002dd0: f9401be1    	ldr	x1, [sp, #48]
100002dd4: 52802a02    	mov	w2, #336
100002dd8: 9400038c    	bl	0x100003c08 <_strcmp+0x100003c08>
100002ddc: aa1303e0    	mov	x0, x19
100002de0: f94017e1    	ldr	x1, [sp, #40]
100002de4: 52802a02    	mov	w2, #336
100002de8: 94000388    	bl	0x100003c08 <_strcmp+0x100003c08>
100002dec: aa1403e0    	mov	x0, x20
100002df0: aa1a03e1    	mov	x1, x26
100002df4: 52802602    	mov	w2, #304
100002df8: 94000384    	bl	0x100003c08 <_strcmp+0x100003c08>
100002dfc: 3400013b    	cbz	w27, 0x100002e20 <_main+0x9e4>
100002e00: aa1603e0    	mov	x0, x22
100002e04: 94000375    	bl	0x100003bd8 <_strcmp+0x100003bd8>
100002e08: aa1503e0    	mov	x0, x21
100002e0c: 94000373    	bl	0x100003bd8 <_strcmp+0x100003bd8>
100002e10: aa1303e0    	mov	x0, x19
100002e14: 94000371    	bl	0x100003bd8 <_strcmp+0x100003bd8>
100002e18: aa1403e0    	mov	x0, x20
100002e1c: 9400036f    	bl	0x100003bd8 <_strcmp+0x100003bd8>
100002e20: 52802000    	mov	w0, #256
100002e24: 72a00800    	movk	w0, #64, lsl #16
100002e28: 52800101    	mov	w1, #8
100002e2c: 9400035c    	bl	0x100003b9c <_strcmp+0x100003b9c>
100002e30: d2800008    	mov	x8, #0
100002e34: 2f00e400    	movi	d0, #0000000000000000
100002e38: fc686801    	ldr	d1, [x0, x8]
100002e3c: 1e612800    	fadd	d0, d0, d1
100002e40: 91002108    	add	x8, x8, #8
100002e44: eb18011f    	cmp	x8, x24
100002e48: 54ffff81    	b.ne	0x100002e38 <_main+0x9fc>
100002e4c: 1e682000    	fcmp	d0, d8
100002e50: 540061a8    	b.hi	0x100003a84 <_main+0x1648>
100002e54: 94000361    	bl	0x100003bd8 <_strcmp+0x100003bd8>
100002e58: 910103e1    	add	x1, sp, #64
100002e5c: 52800100    	mov	w0, #8
100002e60: 94000352    	bl	0x100003ba8 <_strcmp+0x100003ba8>
100002e64: 6d442fea    	ldp	d10, d11, [sp, #64]
100002e68: 3400063b    	cbz	w27, 0x100002f2c <_main+0xaf0>
100002e6c: f90023ff    	str	xzr, [sp, #64]
100002e70: 910103e0    	add	x0, sp, #64
100002e74: 52820001    	mov	w1, #4096
100002e78: 52863c02    	mov	w2, #12768
100002e7c: 94000366    	bl	0x100003c14 <_strcmp+0x100003c14>
100002e80: f94023f6    	ldr	x22, [sp, #64]
100002e84: b4006036    	cbz	x22, 0x100003a88 <_main+0x164c>
100002e88: 35006000    	cbnz	w0, 0x100003a88 <_main+0x164c>
100002e8c: aa1603e0    	mov	x0, x22
100002e90: f9401fe1    	ldr	x1, [sp, #56]
100002e94: 52863c02    	mov	w2, #12768
100002e98: 9400035c    	bl	0x100003c08 <_strcmp+0x100003c08>
100002e9c: f90023ff    	str	xzr, [sp, #64]
100002ea0: 910103e0    	add	x0, sp, #64
100002ea4: 52820001    	mov	w1, #4096
100002ea8: 52802a02    	mov	w2, #336
100002eac: 9400035a    	bl	0x100003c14 <_strcmp+0x100003c14>
100002eb0: f94023f5    	ldr	x21, [sp, #64]
100002eb4: b4005eb5    	cbz	x21, 0x100003a88 <_main+0x164c>
100002eb8: 35005e80    	cbnz	w0, 0x100003a88 <_main+0x164c>
100002ebc: aa1503e0    	mov	x0, x21
100002ec0: f9401be1    	ldr	x1, [sp, #48]
100002ec4: 52802a02    	mov	w2, #336
100002ec8: 94000350    	bl	0x100003c08 <_strcmp+0x100003c08>
100002ecc: f90023ff    	str	xzr, [sp, #64]
100002ed0: 910103e0    	add	x0, sp, #64
100002ed4: 52820001    	mov	w1, #4096
100002ed8: 52802a02    	mov	w2, #336
100002edc: 9400034e    	bl	0x100003c14 <_strcmp+0x100003c14>
100002ee0: f94023f3    	ldr	x19, [sp, #64]
100002ee4: b4005d33    	cbz	x19, 0x100003a88 <_main+0x164c>
100002ee8: 35005d00    	cbnz	w0, 0x100003a88 <_main+0x164c>
100002eec: aa1303e0    	mov	x0, x19
100002ef0: f94017e1    	ldr	x1, [sp, #40]
100002ef4: 52802a02    	mov	w2, #336
100002ef8: 94000344    	bl	0x100003c08 <_strcmp+0x100003c08>
100002efc: f90023ff    	str	xzr, [sp, #64]
100002f00: 910103e0    	add	x0, sp, #64
100002f04: 52820001    	mov	w1, #4096
100002f08: 52802602    	mov	w2, #304
100002f0c: 94000342    	bl	0x100003c14 <_strcmp+0x100003c14>
100002f10: f94023f4    	ldr	x20, [sp, #64]
100002f14: b4005bb4    	cbz	x20, 0x100003a88 <_main+0x164c>
100002f18: 35005b80    	cbnz	w0, 0x100003a88 <_main+0x164c>
100002f1c: aa1403e0    	mov	x0, x20
100002f20: aa1a03e1    	mov	x1, x26
100002f24: 52802602    	mov	w2, #304
100002f28: 94000338    	bl	0x100003c08 <_strcmp+0x100003c08>
100002f2c: d2800008    	mov	x8, #0
100002f30: 5e61d940    	scvtf	d0, d10
100002f34: 5e61d961    	scvtf	d1, d11
100002f38: 6f00e403    	movi.2d	v3, #0000000000000000
100002f3c: ad098e63    	stp	q3, q3, [x19, #304]
100002f40: 9e670322    	fmov	d2, x25
100002f44: 1e620821    	fmul	d1, d1, d2
100002f48: ad088e63    	stp	q3, q3, [x19, #272]
100002f4c: 1e60282a    	fadd	d10, d1, d0
100002f50: ad078e63    	stp	q3, q3, [x19, #240]
100002f54: ad068e63    	stp	q3, q3, [x19, #208]
100002f58: ad058e63    	stp	q3, q3, [x19, #176]
100002f5c: ad048e63    	stp	q3, q3, [x19, #144]
100002f60: ad038e63    	stp	q3, q3, [x19, #112]
100002f64: ad028e63    	stp	q3, q3, [x19, #80]
100002f68: ad018e63    	stp	q3, q3, [x19, #48]
100002f6c: ad008e63    	stp	q3, q3, [x19, #16]
100002f70: 91054269    	add	x9, x19, #336
100002f74: aa1603ea    	mov	x10, x22
100002f78: 3d800263    	str	q3, [x19]
100002f7c: 14000064    	b	0x10000310c <_main+0xcd0>
100002f80: 3dc00161    	ldr	q1, [x11]
100002f84: 4fc09021    	fmul.2d	v1, v1, v0[0]
100002f88: ad400e62    	ldp	q2, q3, [x19]
100002f8c: 4e61d441    	fadd.2d	v1, v2, v1
100002f90: 3d800261    	str	q1, [x19]
100002f94: 3dc00561    	ldr	q1, [x11, #16]
100002f98: 4fc09021    	fmul.2d	v1, v1, v0[0]
100002f9c: 4e61d461    	fadd.2d	v1, v3, v1
100002fa0: 3d800661    	str	q1, [x19, #16]
100002fa4: 3dc00961    	ldr	q1, [x11, #32]
100002fa8: 4fc09021    	fmul.2d	v1, v1, v0[0]
100002fac: ad410e62    	ldp	q2, q3, [x19, #32]
100002fb0: 4e61d441    	fadd.2d	v1, v2, v1
100002fb4: 3d800a61    	str	q1, [x19, #32]
100002fb8: 3dc00d61    	ldr	q1, [x11, #48]
100002fbc: 4fc09021    	fmul.2d	v1, v1, v0[0]
100002fc0: 4e61d461    	fadd.2d	v1, v3, v1
100002fc4: 3d800e61    	str	q1, [x19, #48]
100002fc8: 3dc01161    	ldr	q1, [x11, #64]
100002fcc: 4fc09021    	fmul.2d	v1, v1, v0[0]
100002fd0: ad420e62    	ldp	q2, q3, [x19, #64]
100002fd4: 4e61d441    	fadd.2d	v1, v2, v1
100002fd8: 3d801261    	str	q1, [x19, #64]
100002fdc: 3dc01561    	ldr	q1, [x11, #80]
100002fe0: 4fc09021    	fmul.2d	v1, v1, v0[0]
100002fe4: 4e61d461    	fadd.2d	v1, v3, v1
100002fe8: 3d801661    	str	q1, [x19, #80]
100002fec: 3dc01961    	ldr	q1, [x11, #96]
100002ff0: 4fc09021    	fmul.2d	v1, v1, v0[0]
100002ff4: ad430e62    	ldp	q2, q3, [x19, #96]
100002ff8: 4e61d441    	fadd.2d	v1, v2, v1
100002ffc: 3d801a61    	str	q1, [x19, #96]
100003000: 3dc01d61    	ldr	q1, [x11, #112]
100003004: 4fc09021    	fmul.2d	v1, v1, v0[0]
100003008: 4e61d461    	fadd.2d	v1, v3, v1
10000300c: 3d801e61    	str	q1, [x19, #112]
100003010: 3dc02161    	ldr	q1, [x11, #128]
100003014: 4fc09021    	fmul.2d	v1, v1, v0[0]
100003018: ad440e62    	ldp	q2, q3, [x19, #128]
10000301c: 4e61d441    	fadd.2d	v1, v2, v1
100003020: 3d802261    	str	q1, [x19, #128]
100003024: 3dc02561    	ldr	q1, [x11, #144]
100003028: 4fc09021    	fmul.2d	v1, v1, v0[0]
10000302c: 4e61d461    	fadd.2d	v1, v3, v1
100003030: 3d802661    	str	q1, [x19, #144]
100003034: 3dc02961    	ldr	q1, [x11, #160]
100003038: 4fc09021    	fmul.2d	v1, v1, v0[0]
10000303c: ad450e62    	ldp	q2, q3, [x19, #160]
100003040: 4e61d441    	fadd.2d	v1, v2, v1
100003044: 3d802a61    	str	q1, [x19, #160]
100003048: 3dc02d61    	ldr	q1, [x11, #176]
10000304c: 4fc09021    	fmul.2d	v1, v1, v0[0]
100003050: 4e61d461    	fadd.2d	v1, v3, v1
100003054: 3d802e61    	str	q1, [x19, #176]
100003058: 3dc03161    	ldr	q1, [x11, #192]
10000305c: 4fc09021    	fmul.2d	v1, v1, v0[0]
100003060: ad460e62    	ldp	q2, q3, [x19, #192]
100003064: 4e61d441    	fadd.2d	v1, v2, v1
100003068: 3d803261    	str	q1, [x19, #192]
10000306c: 3dc03561    	ldr	q1, [x11, #208]
100003070: 4fc09021    	fmul.2d	v1, v1, v0[0]
100003074: 4e61d461    	fadd.2d	v1, v3, v1
100003078: 3d803661    	str	q1, [x19, #208]
10000307c: 3dc03961    	ldr	q1, [x11, #224]
100003080: 4fc09021    	fmul.2d	v1, v1, v0[0]
100003084: ad470e62    	ldp	q2, q3, [x19, #224]
100003088: 4e61d441    	fadd.2d	v1, v2, v1
10000308c: 3d803a61    	str	q1, [x19, #224]
100003090: 3dc03d61    	ldr	q1, [x11, #240]
100003094: 4fc09021    	fmul.2d	v1, v1, v0[0]
100003098: 4e61d461    	fadd.2d	v1, v3, v1
10000309c: 3d803e61    	str	q1, [x19, #240]
1000030a0: 3dc04161    	ldr	q1, [x11, #256]
1000030a4: 4fc09021    	fmul.2d	v1, v1, v0[0]
1000030a8: ad480e62    	ldp	q2, q3, [x19, #256]
1000030ac: 4e61d441    	fadd.2d	v1, v2, v1
1000030b0: 3d804261    	str	q1, [x19, #256]
1000030b4: 3dc04561    	ldr	q1, [x11, #272]
1000030b8: 4fc09021    	fmul.2d	v1, v1, v0[0]
1000030bc: 4e61d461    	fadd.2d	v1, v3, v1
1000030c0: 3d804661    	str	q1, [x19, #272]
1000030c4: 3dc04961    	ldr	q1, [x11, #288]
1000030c8: 4fc09021    	fmul.2d	v1, v1, v0[0]
1000030cc: ad490e62    	ldp	q2, q3, [x19, #288]
1000030d0: 4e61d441    	fadd.2d	v1, v2, v1
1000030d4: 3d804a61    	str	q1, [x19, #288]
1000030d8: 3dc04d61    	ldr	q1, [x11, #304]
1000030dc: 4fc09021    	fmul.2d	v1, v1, v0[0]
1000030e0: 4e61d461    	fadd.2d	v1, v3, v1
1000030e4: 3d804e61    	str	q1, [x19, #304]
1000030e8: 3dc05261    	ldr	q1, [x19, #320]
1000030ec: 3dc05162    	ldr	q2, [x11, #320]
1000030f0: 4fc09040    	fmul.2d	v0, v2, v0[0]
1000030f4: 4e60d420    	fadd.2d	v0, v1, v0
1000030f8: 3d805260    	str	q0, [x19, #320]
1000030fc: 91000508    	add	x8, x8, #1
100003100: 9105414a    	add	x10, x10, #336
100003104: f100991f    	cmp	x8, #38
100003108: 54ffe3a0    	b.eq	0x100002d7c <_main+0x940>
10000310c: 8b080e8c    	add	x12, x20, x8, lsl #3
100003110: f900019f    	str	xzr, [x12]
100003114: 9b1c590b    	madd	x11, x8, x28, x22
100003118: fd400160    	ldr	d0, [x11]
10000311c: fd4002a1    	ldr	d1, [x21]
100003120: 1e610800    	fmul	d0, d0, d1
100003124: 1e692800    	fadd	d0, d0, d9
100003128: fd000180    	str	d0, [x12]
10000312c: fd400561    	ldr	d1, [x11, #8]
100003130: fd4006a2    	ldr	d2, [x21, #8]
100003134: 1e620821    	fmul	d1, d1, d2
100003138: 1e612800    	fadd	d0, d0, d1
10000313c: fd000180    	str	d0, [x12]
100003140: fd400961    	ldr	d1, [x11, #16]
100003144: fd400aa2    	ldr	d2, [x21, #16]
100003148: 1e620821    	fmul	d1, d1, d2
10000314c: 1e612800    	fadd	d0, d0, d1
100003150: fd000180    	str	d0, [x12]
100003154: fd400d61    	ldr	d1, [x11, #24]
100003158: fd400ea2    	ldr	d2, [x21, #24]
10000315c: 1e620821    	fmul	d1, d1, d2
100003160: 1e612800    	fadd	d0, d0, d1
100003164: fd000180    	str	d0, [x12]
100003168: fd401161    	ldr	d1, [x11, #32]
10000316c: fd4012a2    	ldr	d2, [x21, #32]
100003170: 1e620821    	fmul	d1, d1, d2
100003174: 1e612800    	fadd	d0, d0, d1
100003178: fd000180    	str	d0, [x12]
10000317c: fd401561    	ldr	d1, [x11, #40]
100003180: fd4016a2    	ldr	d2, [x21, #40]
100003184: 1e620821    	fmul	d1, d1, d2
100003188: 1e612800    	fadd	d0, d0, d1
10000318c: fd000180    	str	d0, [x12]
100003190: fd401961    	ldr	d1, [x11, #48]
100003194: fd401aa2    	ldr	d2, [x21, #48]
100003198: 1e620821    	fmul	d1, d1, d2
10000319c: 1e612800    	fadd	d0, d0, d1
1000031a0: fd000180    	str	d0, [x12]
1000031a4: fd401d61    	ldr	d1, [x11, #56]
1000031a8: fd401ea2    	ldr	d2, [x21, #56]
1000031ac: 1e620821    	fmul	d1, d1, d2
1000031b0: 1e612800    	fadd	d0, d0, d1
1000031b4: fd000180    	str	d0, [x12]
1000031b8: fd402161    	ldr	d1, [x11, #64]
1000031bc: fd4022a2    	ldr	d2, [x21, #64]
1000031c0: 1e620821    	fmul	d1, d1, d2
1000031c4: 1e612800    	fadd	d0, d0, d1
1000031c8: fd000180    	str	d0, [x12]
1000031cc: fd402561    	ldr	d1, [x11, #72]
1000031d0: fd4026a2    	ldr	d2, [x21, #72]
1000031d4: 1e620821    	fmul	d1, d1, d2
1000031d8: 1e612800    	fadd	d0, d0, d1
1000031dc: fd000180    	str	d0, [x12]
1000031e0: fd402961    	ldr	d1, [x11, #80]
1000031e4: fd402aa2    	ldr	d2, [x21, #80]
1000031e8: 1e620821    	fmul	d1, d1, d2
1000031ec: 1e612800    	fadd	d0, d0, d1
1000031f0: fd000180    	str	d0, [x12]
1000031f4: fd402d61    	ldr	d1, [x11, #88]
1000031f8: fd402ea2    	ldr	d2, [x21, #88]
1000031fc: 1e620821    	fmul	d1, d1, d2
100003200: 1e612800    	fadd	d0, d0, d1
100003204: fd000180    	str	d0, [x12]
100003208: fd403161    	ldr	d1, [x11, #96]
10000320c: fd4032a2    	ldr	d2, [x21, #96]
100003210: 1e620821    	fmul	d1, d1, d2
100003214: 1e612800    	fadd	d0, d0, d1
100003218: fd000180    	str	d0, [x12]
10000321c: fd403561    	ldr	d1, [x11, #104]
100003220: fd4036a2    	ldr	d2, [x21, #104]
100003224: 1e620821    	fmul	d1, d1, d2
100003228: 1e612800    	fadd	d0, d0, d1
10000322c: fd000180    	str	d0, [x12]
100003230: fd403961    	ldr	d1, [x11, #112]
100003234: fd403aa2    	ldr	d2, [x21, #112]
100003238: 1e620821    	fmul	d1, d1, d2
10000323c: 1e612800    	fadd	d0, d0, d1
100003240: fd000180    	str	d0, [x12]
100003244: fd403d61    	ldr	d1, [x11, #120]
100003248: fd403ea2    	ldr	d2, [x21, #120]
10000324c: 1e620821    	fmul	d1, d1, d2
100003250: 1e612800    	fadd	d0, d0, d1
100003254: fd000180    	str	d0, [x12]
100003258: fd404161    	ldr	d1, [x11, #128]
10000325c: fd4042a2    	ldr	d2, [x21, #128]
100003260: 1e620821    	fmul	d1, d1, d2
100003264: 1e612800    	fadd	d0, d0, d1
100003268: fd000180    	str	d0, [x12]
10000326c: fd404561    	ldr	d1, [x11, #136]
100003270: fd4046a2    	ldr	d2, [x21, #136]
100003274: 1e620821    	fmul	d1, d1, d2
100003278: 1e612800    	fadd	d0, d0, d1
10000327c: fd000180    	str	d0, [x12]
100003280: fd404961    	ldr	d1, [x11, #144]
100003284: fd404aa2    	ldr	d2, [x21, #144]
100003288: 1e620821    	fmul	d1, d1, d2
10000328c: 1e612800    	fadd	d0, d0, d1
100003290: fd000180    	str	d0, [x12]
100003294: fd404d61    	ldr	d1, [x11, #152]
100003298: fd404ea2    	ldr	d2, [x21, #152]
10000329c: 1e620821    	fmul	d1, d1, d2
1000032a0: 1e612800    	fadd	d0, d0, d1
1000032a4: fd000180    	str	d0, [x12]
1000032a8: fd405161    	ldr	d1, [x11, #160]
1000032ac: fd4052a2    	ldr	d2, [x21, #160]
1000032b0: 1e620821    	fmul	d1, d1, d2
1000032b4: 1e612800    	fadd	d0, d0, d1
1000032b8: fd000180    	str	d0, [x12]
1000032bc: fd405561    	ldr	d1, [x11, #168]
1000032c0: fd4056a2    	ldr	d2, [x21, #168]
1000032c4: 1e620821    	fmul	d1, d1, d2
1000032c8: 1e612800    	fadd	d0, d0, d1
1000032cc: fd000180    	str	d0, [x12]
1000032d0: fd405961    	ldr	d1, [x11, #176]
1000032d4: fd405aa2    	ldr	d2, [x21, #176]
1000032d8: 1e620821    	fmul	d1, d1, d2
1000032dc: 1e612800    	fadd	d0, d0, d1
1000032e0: fd000180    	str	d0, [x12]
1000032e4: fd405d61    	ldr	d1, [x11, #184]
1000032e8: fd405ea2    	ldr	d2, [x21, #184]
1000032ec: 1e620821    	fmul	d1, d1, d2
1000032f0: 1e612800    	fadd	d0, d0, d1
1000032f4: fd000180    	str	d0, [x12]
1000032f8: fd406161    	ldr	d1, [x11, #192]
1000032fc: fd4062a2    	ldr	d2, [x21, #192]
100003300: 1e620821    	fmul	d1, d1, d2
100003304: 1e612800    	fadd	d0, d0, d1
100003308: fd000180    	str	d0, [x12]
10000330c: fd406561    	ldr	d1, [x11, #200]
100003310: fd4066a2    	ldr	d2, [x21, #200]
100003314: 1e620821    	fmul	d1, d1, d2
100003318: 1e612800    	fadd	d0, d0, d1
10000331c: fd000180    	str	d0, [x12]
100003320: fd406961    	ldr	d1, [x11, #208]
100003324: fd406aa2    	ldr	d2, [x21, #208]
100003328: 1e620821    	fmul	d1, d1, d2
10000332c: 1e612800    	fadd	d0, d0, d1
100003330: fd000180    	str	d0, [x12]
100003334: fd406d61    	ldr	d1, [x11, #216]
100003338: fd406ea2    	ldr	d2, [x21, #216]
10000333c: 1e620821    	fmul	d1, d1, d2
100003340: 1e612800    	fadd	d0, d0, d1
100003344: fd000180    	str	d0, [x12]
100003348: fd407161    	ldr	d1, [x11, #224]
10000334c: fd4072a2    	ldr	d2, [x21, #224]
100003350: 1e620821    	fmul	d1, d1, d2
100003354: 1e612800    	fadd	d0, d0, d1
100003358: fd000180    	str	d0, [x12]
10000335c: fd407561    	ldr	d1, [x11, #232]
100003360: fd4076a2    	ldr	d2, [x21, #232]
100003364: 1e620821    	fmul	d1, d1, d2
100003368: 1e612800    	fadd	d0, d0, d1
10000336c: fd000180    	str	d0, [x12]
100003370: fd407961    	ldr	d1, [x11, #240]
100003374: fd407aa2    	ldr	d2, [x21, #240]
100003378: 1e620821    	fmul	d1, d1, d2
10000337c: 1e612800    	fadd	d0, d0, d1
100003380: fd000180    	str	d0, [x12]
100003384: fd407d61    	ldr	d1, [x11, #248]
100003388: fd407ea2    	ldr	d2, [x21, #248]
10000338c: 1e620821    	fmul	d1, d1, d2
100003390: 1e612800    	fadd	d0, d0, d1
100003394: fd000180    	str	d0, [x12]
100003398: fd408161    	ldr	d1, [x11, #256]
10000339c: fd4082a2    	ldr	d2, [x21, #256]
1000033a0: 1e620821    	fmul	d1, d1, d2
1000033a4: 1e612800    	fadd	d0, d0, d1
1000033a8: fd000180    	str	d0, [x12]
1000033ac: fd408561    	ldr	d1, [x11, #264]
1000033b0: fd4086a2    	ldr	d2, [x21, #264]
1000033b4: 1e620821    	fmul	d1, d1, d2
1000033b8: 1e612800    	fadd	d0, d0, d1
1000033bc: fd000180    	str	d0, [x12]
1000033c0: fd408961    	ldr	d1, [x11, #272]
1000033c4: fd408aa2    	ldr	d2, [x21, #272]
1000033c8: 1e620821    	fmul	d1, d1, d2
1000033cc: 1e612800    	fadd	d0, d0, d1
1000033d0: fd000180    	str	d0, [x12]
1000033d4: fd408d61    	ldr	d1, [x11, #280]
1000033d8: fd408ea2    	ldr	d2, [x21, #280]
1000033dc: 1e620821    	fmul	d1, d1, d2
1000033e0: 1e612800    	fadd	d0, d0, d1
1000033e4: fd000180    	str	d0, [x12]
1000033e8: fd409161    	ldr	d1, [x11, #288]
1000033ec: fd4092a2    	ldr	d2, [x21, #288]
1000033f0: 1e620821    	fmul	d1, d1, d2
1000033f4: 1e612800    	fadd	d0, d0, d1
1000033f8: fd000180    	str	d0, [x12]
1000033fc: fd409561    	ldr	d1, [x11, #296]
100003400: fd4096a2    	ldr	d2, [x21, #296]
100003404: 1e620821    	fmul	d1, d1, d2
100003408: 1e612800    	fadd	d0, d0, d1
10000340c: fd000180    	str	d0, [x12]
100003410: fd409961    	ldr	d1, [x11, #304]
100003414: fd409aa2    	ldr	d2, [x21, #304]
100003418: 1e620821    	fmul	d1, d1, d2
10000341c: 1e612800    	fadd	d0, d0, d1
100003420: fd000180    	str	d0, [x12]
100003424: fd409d61    	ldr	d1, [x11, #312]
100003428: fd409ea2    	ldr	d2, [x21, #312]
10000342c: 1e620821    	fmul	d1, d1, d2
100003430: 1e612800    	fadd	d0, d0, d1
100003434: fd000180    	str	d0, [x12]
100003438: fd40a161    	ldr	d1, [x11, #320]
10000343c: fd40a2a2    	ldr	d2, [x21, #320]
100003440: 1e620821    	fmul	d1, d1, d2
100003444: 1e612800    	fadd	d0, d0, d1
100003448: fd000180    	str	d0, [x12]
10000344c: fd40a561    	ldr	d1, [x11, #328]
100003450: fd40a6a2    	ldr	d2, [x21, #328]
100003454: 1e620821    	fmul	d1, d1, d2
100003458: 1e612800    	fadd	d0, d0, d1
10000345c: aa0c03ed    	mov	x13, x12
100003460: fc0085a0    	str	d0, [x13], #8
100003464: 9105416e    	add	x14, x11, #336
100003468: eb0d027f    	cmp	x19, x13
10000346c: fa493182    	ccmp	x12, x9, #2, lo
100003470: 1a9f27ed    	cset	w13, lo
100003474: eb09017f    	cmp	x11, x9
100003478: fa4e3262    	ccmp	x19, x14, #2, lo
10000347c: 54000043    	b.lo	0x100003484 <_main+0x1048>
100003480: 34ffd80d    	cbz	w13, 0x100002f80 <_main+0xb44>
100003484: d280000b    	mov	x11, #0
100003488: fc6b6a60    	ldr	d0, [x19, x11]
10000348c: fc6b6941    	ldr	d1, [x10, x11]
100003490: fd400182    	ldr	d2, [x12]
100003494: 1e620821    	fmul	d1, d1, d2
100003498: 1e612800    	fadd	d0, d0, d1
10000349c: fc2b6a60    	str	d0, [x19, x11]
1000034a0: 9100216b    	add	x11, x11, #8
1000034a4: f105417f    	cmp	x11, #336
1000034a8: 54ffff01    	b.ne	0x100003488 <_main+0x104c>
1000034ac: 17ffff14    	b	0x1000030fc <_main+0xcc0>
1000034b0: 90000000    	adrp	x0, 0x100003000 <_main+0x1074>
1000034b4: 913a5c00    	add	x0, x0, #3735
1000034b8: 940001da    	bl	0x100003c20 <_strcmp+0x100003c20>
1000034bc: fd400260    	ldr	d0, [x19]
1000034c0: 1e602000    	fcmp	d0, d0
1000034c4: 90000017    	adrp	x23, 0x100003000 <_main+0x1088>
1000034c8: 9136c2f7    	add	x23, x23, #3504
1000034cc: 90000018    	adrp	x24, 0x100003000 <_main+0x1090>
1000034d0: 913e0318    	add	x24, x24, #3968
1000034d4: 54002ee6    	b.vs	0x100003ab0 <_main+0x1674>
1000034d8: 1e60c001    	fabs	d1, d0
1000034dc: d2effe08    	mov	x8, #9218868437227405312
1000034e0: 9e670102    	fmov	d2, x8
1000034e4: 1e622020    	fcmp	d1, d2
1000034e8: 540000a0    	b.eq	0x1000034fc <_main+0x10c0>
1000034ec: fd0003e0    	str	d0, [sp]
1000034f0: 90000000    	adrp	x0, 0x100003000 <_main+0x10b4>
1000034f4: 913ae400    	add	x0, x0, #3769
1000034f8: 14000006    	b	0x100003510 <_main+0x10d4>
1000034fc: 1e602008    	fcmp	d0, #0.0
100003500: 9a974308    	csel	x8, x24, x23, mi
100003504: f90003e8    	str	x8, [sp]
100003508: 90000000    	adrp	x0, 0x100003000 <_main+0x10cc>
10000350c: 913dcc00    	add	x0, x0, #3955
100003510: 940001c4    	bl	0x100003c20 <_strcmp+0x100003c20>
100003514: 52800119    	mov	w25, #8
100003518: d2effe1a    	mov	x26, #9218868437227405312
10000351c: 90000014    	adrp	x20, 0x100003000 <_main+0x10e0>
100003520: 913ae694    	add	x20, x20, #3769
100003524: 90000015    	adrp	x21, 0x100003000 <_main+0x10e8>
100003528: 913dceb5    	add	x21, x21, #3955
10000352c: 90000016    	adrp	x22, 0x100003000 <_main+0x10f0>
100003530: 913db6d6    	add	x22, x22, #3949
100003534: 14000007    	b	0x100003550 <_main+0x1114>
100003538: fd0003e0    	str	d0, [sp]
10000353c: aa1403e0    	mov	x0, x20
100003540: 940001b8    	bl	0x100003c20 <_strcmp+0x100003c20>
100003544: 91002339    	add	x25, x25, #8
100003548: f105433f    	cmp	x25, #336
10000354c: 54000220    	b.eq	0x100003590 <_main+0x1154>
100003550: 52800580    	mov	w0, #44
100003554: 940001b6    	bl	0x100003c2c <_strcmp+0x100003c2c>
100003558: fc796a60    	ldr	d0, [x19, x25]
10000355c: 1e602000    	fcmp	d0, d0
100003560: 54000146    	b.vs	0x100003588 <_main+0x114c>
100003564: 1e60c001    	fabs	d1, d0
100003568: 9e670342    	fmov	d2, x26
10000356c: 1e622020    	fcmp	d1, d2
100003570: 54fffe41    	b.ne	0x100003538 <_main+0x10fc>
100003574: 1e602008    	fcmp	d0, #0.0
100003578: 9a974308    	csel	x8, x24, x23, mi
10000357c: f90003e8    	str	x8, [sp]
100003580: aa1503e0    	mov	x0, x21
100003584: 17ffffef    	b	0x100003540 <_main+0x1104>
100003588: aa1603e0    	mov	x0, x22
10000358c: 17ffffed    	b	0x100003540 <_main+0x1104>
100003590: 90000000    	adrp	x0, 0x100003000 <_main+0x1154>
100003594: 913a8c00    	add	x0, x0, #3747
100003598: 940001a2    	bl	0x100003c20 <_strcmp+0x100003c20>
10000359c: f94013f3    	ldr	x19, [sp, #32]
1000035a0: fd400260    	ldr	d0, [x19]
1000035a4: fd0003e0    	str	d0, [sp]
1000035a8: 90000000    	adrp	x0, 0x100003000 <_main+0x116c>
1000035ac: 913ae400    	add	x0, x0, #3769
1000035b0: 9400019c    	bl	0x100003c20 <_strcmp+0x100003c20>
1000035b4: b94017e8    	ldr	w8, [sp, #20]
1000035b8: 7100091f    	cmp	w8, #2
1000035bc: 5400008a    	b.ge	0x1000035cc <_main+0x1190>
1000035c0: 90000013    	adrp	x19, 0x100003000 <_main+0x1184>
1000035c4: 913e0a73    	add	x19, x19, #3970
1000035c8: 14000122    	b	0x100003a50 <_main+0x1614>
1000035cc: 91002275    	add	x21, x19, #8
1000035d0: f9400fe8    	ldr	x8, [sp, #24]
1000035d4: d1000516    	sub	x22, x8, #1
1000035d8: 90000014    	adrp	x20, 0x100003000 <_main+0x119c>
1000035dc: 913ae694    	add	x20, x20, #3769
1000035e0: 90000013    	adrp	x19, 0x100003000 <_main+0x11a4>
1000035e4: 913e0a73    	add	x19, x19, #3970
1000035e8: 52800580    	mov	w0, #44
1000035ec: 94000190    	bl	0x100003c2c <_strcmp+0x100003c2c>
1000035f0: fc4086a0    	ldr	d0, [x21], #8
1000035f4: fd0003e0    	str	d0, [sp]
1000035f8: aa1403e0    	mov	x0, x20
1000035fc: 94000189    	bl	0x100003c20 <_strcmp+0x100003c20>
100003600: f10006d6    	subs	x22, x22, #1
100003604: 54ffff21    	b.ne	0x1000035e8 <_main+0x11ac>
100003608: 14000112    	b	0x100003a50 <_main+0x1614>
10000360c: 52800f60    	mov	w0, #123
100003610: 94000187    	bl	0x100003c2c <_strcmp+0x100003c2c>
100003614: 528004d7    	mov	w23, #38
100003618: f90003f7    	str	x23, [sp]
10000361c: 90000000    	adrp	x0, 0x100003000 <_main+0x11e0>
100003620: 9137b400    	add	x0, x0, #3565
100003624: 9400017f    	bl	0x100003c20 <_strcmp+0x100003c20>
100003628: 52800580    	mov	w0, #44
10000362c: 94000180    	bl	0x100003c2c <_strcmp+0x100003c2c>
100003630: 52800558    	mov	w24, #42
100003634: f90003f8    	str	x24, [sp]
100003638: 90000000    	adrp	x0, 0x100003000 <_main+0x11fc>
10000363c: 9137f800    	add	x0, x0, #3582
100003640: 94000178    	bl	0x100003c20 <_strcmp+0x100003c20>
100003644: 52800580    	mov	w0, #44
100003648: 94000179    	bl	0x100003c2c <_strcmp+0x100003c2c>
10000364c: a90063f7    	stp	x23, x24, [sp]
100003650: 90000000    	adrp	x0, 0x100003000 <_main+0x1214>
100003654: 91383c00    	add	x0, x0, #3599
100003658: 94000172    	bl	0x100003c20 <_strcmp+0x100003c20>
10000365c: d280001c    	mov	x28, #0
100003660: d2800019    	mov	x25, #0
100003664: d2effe1a    	mov	x26, #9218868437227405312
100003668: 90000017    	adrp	x23, 0x100003000 <_main+0x122c>
10000366c: 913ae6f7    	add	x23, x23, #3769
100003670: 90000018    	adrp	x24, 0x100003000 <_main+0x1234>
100003674: 913dcf18    	add	x24, x24, #3955
100003678: 14000006    	b	0x100003690 <_main+0x1254>
10000367c: 91000739    	add	x25, x25, #1
100003680: 910542d6    	add	x22, x22, #336
100003684: d105439c    	sub	x28, x28, #336
100003688: f1009b3f    	cmp	x25, #38
10000368c: 54000400    	b.eq	0x10000370c <_main+0x12d0>
100003690: d280001b    	mov	x27, #0
100003694: 14000007    	b	0x1000036b0 <_main+0x1274>
100003698: fd0003e0    	str	d0, [sp]
10000369c: aa1703e0    	mov	x0, x23
1000036a0: 94000160    	bl	0x100003c20 <_strcmp+0x100003c20>
1000036a4: 9100237b    	add	x27, x27, #8
1000036a8: f105437f    	cmp	x27, #336
1000036ac: 54fffe80    	b.eq	0x10000367c <_main+0x1240>
1000036b0: 6b1b039f    	cmp	w28, w27
1000036b4: 54000060    	b.eq	0x1000036c0 <_main+0x1284>
1000036b8: 52800580    	mov	w0, #44
1000036bc: 9400015c    	bl	0x100003c2c <_strcmp+0x100003c2c>
1000036c0: fc7b6ac0    	ldr	d0, [x22, x27]
1000036c4: 1e602000    	fcmp	d0, d0
1000036c8: 540001c6    	b.vs	0x100003700 <_main+0x12c4>
1000036cc: 1e60c001    	fabs	d1, d0
1000036d0: 9e670342    	fmov	d2, x26
1000036d4: 1e622020    	fcmp	d1, d2
1000036d8: 54fffe01    	b.ne	0x100003698 <_main+0x125c>
1000036dc: 1e602008    	fcmp	d0, #0.0
1000036e0: 90000008    	adrp	x8, 0x100003000 <_main+0x12a4>
1000036e4: 9136c108    	add	x8, x8, #3504
1000036e8: 90000009    	adrp	x9, 0x100003000 <_main+0x12ac>
1000036ec: 913e0129    	add	x9, x9, #3968
1000036f0: 9a884128    	csel	x8, x9, x8, mi
1000036f4: f90003e8    	str	x8, [sp]
1000036f8: aa1803e0    	mov	x0, x24
1000036fc: 17ffffe9    	b	0x1000036a0 <_main+0x1264>
100003700: 90000000    	adrp	x0, 0x100003000 <_main+0x12c4>
100003704: 913db400    	add	x0, x0, #3949
100003708: 17ffffe6    	b	0x1000036a0 <_main+0x1264>
10000370c: 90000000    	adrp	x0, 0x100003000 <_main+0x12d0>
100003710: 913e0800    	add	x0, x0, #3970
100003714: 94000143    	bl	0x100003c20 <_strcmp+0x100003c20>
100003718: 52800580    	mov	w0, #44
10000371c: 94000144    	bl	0x100003c2c <_strcmp+0x100003c2c>
100003720: 52800028    	mov	w8, #1
100003724: 52800549    	mov	w9, #42
100003728: a90023e9    	stp	x9, x8, [sp]
10000372c: 90000000    	adrp	x0, 0x100003000 <_main+0x12f0>
100003730: 9138bc00    	add	x0, x0, #3631
100003734: 9400013b    	bl	0x100003c20 <_strcmp+0x100003c20>
100003738: fd4002a0    	ldr	d0, [x21]
10000373c: 1e602000    	fcmp	d0, d0
100003740: 54001be6    	b.vs	0x100003abc <_main+0x1680>
100003744: 1e60c001    	fabs	d1, d0
100003748: d2effe08    	mov	x8, #9218868437227405312
10000374c: 9e670102    	fmov	d2, x8
100003750: 1e622020    	fcmp	d1, d2
100003754: 540000a0    	b.eq	0x100003768 <_main+0x132c>
100003758: fd0003e0    	str	d0, [sp]
10000375c: 90000000    	adrp	x0, 0x100003000 <_main+0x1320>
100003760: 913ae400    	add	x0, x0, #3769
100003764: 1400000a    	b	0x10000378c <_main+0x1350>
100003768: 1e602008    	fcmp	d0, #0.0
10000376c: 90000008    	adrp	x8, 0x100003000 <_main+0x1330>
100003770: 9136c108    	add	x8, x8, #3504
100003774: 90000009    	adrp	x9, 0x100003000 <_main+0x1338>
100003778: 913e0129    	add	x9, x9, #3968
10000377c: 9a884128    	csel	x8, x9, x8, mi
100003780: f90003e8    	str	x8, [sp]
100003784: 90000000    	adrp	x0, 0x100003000 <_main+0x1348>
100003788: 913dcc00    	add	x0, x0, #3955
10000378c: 94000125    	bl	0x100003c20 <_strcmp+0x100003c20>
100003790: 52800119    	mov	w25, #8
100003794: d2effe1a    	mov	x26, #9218868437227405312
100003798: 90000016    	adrp	x22, 0x100003000 <_main+0x135c>
10000379c: 913ae6d6    	add	x22, x22, #3769
1000037a0: 90000017    	adrp	x23, 0x100003000 <_main+0x1364>
1000037a4: 913dcef7    	add	x23, x23, #3955
1000037a8: 90000018    	adrp	x24, 0x100003000 <_main+0x136c>
1000037ac: 913db718    	add	x24, x24, #3949
1000037b0: 14000007    	b	0x1000037cc <_main+0x1390>
1000037b4: fd0003e0    	str	d0, [sp]
1000037b8: aa1603e0    	mov	x0, x22
1000037bc: 94000119    	bl	0x100003c20 <_strcmp+0x100003c20>
1000037c0: 91002339    	add	x25, x25, #8
1000037c4: f105433f    	cmp	x25, #336
1000037c8: 540002a0    	b.eq	0x10000381c <_main+0x13e0>
1000037cc: 52800580    	mov	w0, #44
1000037d0: 94000117    	bl	0x100003c2c <_strcmp+0x100003c2c>
1000037d4: fc796aa0    	ldr	d0, [x21, x25]
1000037d8: 1e602000    	fcmp	d0, d0
1000037dc: 540001c6    	b.vs	0x100003814 <_main+0x13d8>
1000037e0: 1e60c001    	fabs	d1, d0
1000037e4: 9e670342    	fmov	d2, x26
1000037e8: 1e622020    	fcmp	d1, d2
1000037ec: 54fffe41    	b.ne	0x1000037b4 <_main+0x1378>
1000037f0: 1e602008    	fcmp	d0, #0.0
1000037f4: 90000008    	adrp	x8, 0x100003000 <_main+0x13b8>
1000037f8: 9136c108    	add	x8, x8, #3504
1000037fc: 90000009    	adrp	x9, 0x100003000 <_main+0x13c0>
100003800: 913e0129    	add	x9, x9, #3968
100003804: 9a884128    	csel	x8, x9, x8, mi
100003808: f90003e8    	str	x8, [sp]
10000380c: aa1703e0    	mov	x0, x23
100003810: 17ffffeb    	b	0x1000037bc <_main+0x1380>
100003814: aa1803e0    	mov	x0, x24
100003818: 17ffffe9    	b	0x1000037bc <_main+0x1380>
10000381c: 90000000    	adrp	x0, 0x100003000 <_main+0x13e0>
100003820: 913e0800    	add	x0, x0, #3970
100003824: 940000ff    	bl	0x100003c20 <_strcmp+0x100003c20>
100003828: 52800580    	mov	w0, #44
10000382c: 94000100    	bl	0x100003c2c <_strcmp+0x100003c2c>
100003830: 52800028    	mov	w8, #1
100003834: 52800549    	mov	w9, #42
100003838: a90023e9    	stp	x9, x8, [sp]
10000383c: 90000000    	adrp	x0, 0x100003000 <_main+0x1400>
100003840: 91393c00    	add	x0, x0, #3663
100003844: 940000f7    	bl	0x100003c20 <_strcmp+0x100003c20>
100003848: fd400260    	ldr	d0, [x19]
10000384c: 1e602000    	fcmp	d0, d0
100003850: 540013c6    	b.vs	0x100003ac8 <_main+0x168c>
100003854: 1e60c001    	fabs	d1, d0
100003858: d2effe08    	mov	x8, #9218868437227405312
10000385c: 9e670102    	fmov	d2, x8
100003860: 1e622020    	fcmp	d1, d2
100003864: 540000a0    	b.eq	0x100003878 <_main+0x143c>
100003868: fd0003e0    	str	d0, [sp]
10000386c: 90000000    	adrp	x0, 0x100003000 <_main+0x1430>
100003870: 913ae400    	add	x0, x0, #3769
100003874: 1400000a    	b	0x10000389c <_main+0x1460>
100003878: 1e602008    	fcmp	d0, #0.0
10000387c: 90000008    	adrp	x8, 0x100003000 <_main+0x1440>
100003880: 9136c108    	add	x8, x8, #3504
100003884: 90000009    	adrp	x9, 0x100003000 <_main+0x1448>
100003888: 913e0129    	add	x9, x9, #3968
10000388c: 9a884128    	csel	x8, x9, x8, mi
100003890: f90003e8    	str	x8, [sp]
100003894: 90000000    	adrp	x0, 0x100003000 <_main+0x1458>
100003898: 913dcc00    	add	x0, x0, #3955
10000389c: 940000e1    	bl	0x100003c20 <_strcmp+0x100003c20>
1000038a0: 52800118    	mov	w24, #8
1000038a4: d2effe19    	mov	x25, #9218868437227405312
1000038a8: 90000015    	adrp	x21, 0x100003000 <_main+0x146c>
1000038ac: 913ae6b5    	add	x21, x21, #3769
1000038b0: 90000016    	adrp	x22, 0x100003000 <_main+0x1474>
1000038b4: 913dced6    	add	x22, x22, #3955
1000038b8: 90000017    	adrp	x23, 0x100003000 <_main+0x147c>
1000038bc: 913db6f7    	add	x23, x23, #3949
1000038c0: 14000007    	b	0x1000038dc <_main+0x14a0>
1000038c4: fd0003e0    	str	d0, [sp]
1000038c8: aa1503e0    	mov	x0, x21
1000038cc: 940000d5    	bl	0x100003c20 <_strcmp+0x100003c20>
1000038d0: 91002318    	add	x24, x24, #8
1000038d4: f105431f    	cmp	x24, #336
1000038d8: 540002a0    	b.eq	0x10000392c <_main+0x14f0>
1000038dc: 52800580    	mov	w0, #44
1000038e0: 940000d3    	bl	0x100003c2c <_strcmp+0x100003c2c>
1000038e4: fc786a60    	ldr	d0, [x19, x24]
1000038e8: 1e602000    	fcmp	d0, d0
1000038ec: 540001c6    	b.vs	0x100003924 <_main+0x14e8>
1000038f0: 1e60c001    	fabs	d1, d0
1000038f4: 9e670322    	fmov	d2, x25
1000038f8: 1e622020    	fcmp	d1, d2
1000038fc: 54fffe41    	b.ne	0x1000038c4 <_main+0x1488>
100003900: 1e602008    	fcmp	d0, #0.0
100003904: 90000008    	adrp	x8, 0x100003000 <_main+0x14c8>
100003908: 9136c108    	add	x8, x8, #3504
10000390c: 90000009    	adrp	x9, 0x100003000 <_main+0x14d0>
100003910: 913e0129    	add	x9, x9, #3968
100003914: 9a884128    	csel	x8, x9, x8, mi
100003918: f90003e8    	str	x8, [sp]
10000391c: aa1603e0    	mov	x0, x22
100003920: 17ffffeb    	b	0x1000038cc <_main+0x1490>
100003924: aa1703e0    	mov	x0, x23
100003928: 17ffffe9    	b	0x1000038cc <_main+0x1490>
10000392c: 90000000    	adrp	x0, 0x100003000 <_main+0x14f0>
100003930: 913e0800    	add	x0, x0, #3970
100003934: 940000bb    	bl	0x100003c20 <_strcmp+0x100003c20>
100003938: 52800580    	mov	w0, #44
10000393c: 940000bc    	bl	0x100003c2c <_strcmp+0x100003c2c>
100003940: 52800028    	mov	w8, #1
100003944: 528004c9    	mov	w9, #38
100003948: a90023e9    	stp	x9, x8, [sp]
10000394c: 90000000    	adrp	x0, 0x100003000 <_main+0x1510>
100003950: 9139bc00    	add	x0, x0, #3695
100003954: 940000b3    	bl	0x100003c20 <_strcmp+0x100003c20>
100003958: fd400280    	ldr	d0, [x20]
10000395c: 1e602000    	fcmp	d0, d0
100003960: 54000ba6    	b.vs	0x100003ad4 <_main+0x1698>
100003964: 1e60c001    	fabs	d1, d0
100003968: d2effe08    	mov	x8, #9218868437227405312
10000396c: 9e670102    	fmov	d2, x8
100003970: 1e622020    	fcmp	d1, d2
100003974: 540000a0    	b.eq	0x100003988 <_main+0x154c>
100003978: fd0003e0    	str	d0, [sp]
10000397c: 90000000    	adrp	x0, 0x100003000 <_main+0x1540>
100003980: 913ae400    	add	x0, x0, #3769
100003984: 1400000a    	b	0x1000039ac <_main+0x1570>
100003988: 1e602008    	fcmp	d0, #0.0
10000398c: 90000008    	adrp	x8, 0x100003000 <_main+0x1550>
100003990: 9136c108    	add	x8, x8, #3504
100003994: 90000009    	adrp	x9, 0x100003000 <_main+0x1558>
100003998: 913e0129    	add	x9, x9, #3968
10000399c: 9a884128    	csel	x8, x9, x8, mi
1000039a0: f90003e8    	str	x8, [sp]
1000039a4: 90000000    	adrp	x0, 0x100003000 <_main+0x1568>
1000039a8: 913dcc00    	add	x0, x0, #3955
1000039ac: 9400009d    	bl	0x100003c20 <_strcmp+0x100003c20>
1000039b0: 52800117    	mov	w23, #8
1000039b4: d2effe18    	mov	x24, #9218868437227405312
1000039b8: 90000013    	adrp	x19, 0x100003000 <_main+0x157c>
1000039bc: 913ae673    	add	x19, x19, #3769
1000039c0: 90000015    	adrp	x21, 0x100003000 <_main+0x1584>
1000039c4: 913dceb5    	add	x21, x21, #3955
1000039c8: 90000016    	adrp	x22, 0x100003000 <_main+0x158c>
1000039cc: 913db6d6    	add	x22, x22, #3949
1000039d0: 14000007    	b	0x1000039ec <_main+0x15b0>
1000039d4: fd0003e0    	str	d0, [sp]
1000039d8: aa1303e0    	mov	x0, x19
1000039dc: 94000091    	bl	0x100003c20 <_strcmp+0x100003c20>
1000039e0: 910022f7    	add	x23, x23, #8
1000039e4: f104c2ff    	cmp	x23, #304
1000039e8: 540002a0    	b.eq	0x100003a3c <_main+0x1600>
1000039ec: 52800580    	mov	w0, #44
1000039f0: 9400008f    	bl	0x100003c2c <_strcmp+0x100003c2c>
1000039f4: fc776a80    	ldr	d0, [x20, x23]
1000039f8: 1e602000    	fcmp	d0, d0
1000039fc: 540001c6    	b.vs	0x100003a34 <_main+0x15f8>
100003a00: 1e60c001    	fabs	d1, d0
100003a04: 9e670302    	fmov	d2, x24
100003a08: 1e622020    	fcmp	d1, d2
100003a0c: 54fffe41    	b.ne	0x1000039d4 <_main+0x1598>
100003a10: 1e602008    	fcmp	d0, #0.0
100003a14: 90000008    	adrp	x8, 0x100003000 <_main+0x15d8>
100003a18: 9136c108    	add	x8, x8, #3504
100003a1c: 90000009    	adrp	x9, 0x100003000 <_main+0x15e0>
100003a20: 913e0129    	add	x9, x9, #3968
100003a24: 9a884128    	csel	x8, x9, x8, mi
100003a28: f90003e8    	str	x8, [sp]
100003a2c: aa1503e0    	mov	x0, x21
100003a30: 17ffffeb    	b	0x1000039dc <_main+0x15a0>
100003a34: aa1603e0    	mov	x0, x22
100003a38: 17ffffe9    	b	0x1000039dc <_main+0x15a0>
100003a3c: 90000000    	adrp	x0, 0x100003000 <_main+0x1600>
100003a40: 913e0800    	add	x0, x0, #3970
100003a44: 94000077    	bl	0x100003c20 <_strcmp+0x100003c20>
100003a48: 90000013    	adrp	x19, 0x100003000 <_main+0x160c>
100003a4c: 913e1673    	add	x19, x19, #3973
100003a50: aa1303e0    	mov	x0, x19
100003a54: 94000079    	bl	0x100003c38 <_strcmp+0x100003c38>
100003a58: 52800000    	mov	w0, #0
100003a5c: a94c7bfd    	ldp	x29, x30, [sp, #192]
100003a60: a94b4ff4    	ldp	x20, x19, [sp, #176]
100003a64: a94a57f6    	ldp	x22, x21, [sp, #160]
100003a68: a9495ff8    	ldp	x24, x23, [sp, #144]
100003a6c: a94867fa    	ldp	x26, x25, [sp, #128]
100003a70: a9476ffc    	ldp	x28, x27, [sp, #112]
100003a74: 6d4623e9    	ldp	d9, d8, [sp, #96]
100003a78: 6d452beb    	ldp	d11, d10, [sp, #80]
100003a7c: 910343ff    	add	sp, sp, #208
100003a80: d65f03c0    	ret
100003a84: 94000034    	bl	0x100003b54 <_main.cold.1>
100003a88: b0000008    	adrp	x8, 0x100004000 <_main+0x1650>
100003a8c: f9400508    	ldr	x8, [x8, #8]
100003a90: f9400103    	ldr	x3, [x8]
100003a94: 90000000    	adrp	x0, 0x100003000 <_main+0x1658>
100003a98: 913ce800    	add	x0, x0, #3898
100003a9c: 52800641    	mov	w1, #50
100003aa0: 52800022    	mov	w2, #1
100003aa4: 94000050    	bl	0x100003be4 <_strcmp+0x100003be4>
100003aa8: 52800020    	mov	w0, #1
100003aac: 94000042    	bl	0x100003bb4 <_strcmp+0x100003bb4>
100003ab0: 90000000    	adrp	x0, 0x100003000 <_main+0x1674>
100003ab4: 913db400    	add	x0, x0, #3949
100003ab8: 17fffe96    	b	0x100003510 <_main+0x10d4>
100003abc: 90000000    	adrp	x0, 0x100003000 <_main+0x1680>
100003ac0: 913db400    	add	x0, x0, #3949
100003ac4: 17ffff32    	b	0x10000378c <_main+0x1350>
100003ac8: 90000000    	adrp	x0, 0x100003000 <_main+0x168c>
100003acc: 913db400    	add	x0, x0, #3949
100003ad0: 17ffff73    	b	0x10000389c <_main+0x1460>
100003ad4: 90000000    	adrp	x0, 0x100003000 <_main+0x1698>
100003ad8: 913db400    	add	x0, x0, #3949
100003adc: 17ffffb4    	b	0x1000039ac <_main+0x1570>

0000000100003ae0 <_OUTLINED_FUNCTION_0>:
100003ae0: 52800f62    	mov	w2, #123
100003ae4: 14000025    	b	0x100003b78 <_strcmp+0x100003b78>

0000000100003ae8 <_polybench_flush_cache.cold.1>:
100003ae8: a9bf7bfd    	stp	x29, x30, [sp, #-16]!
100003aec: 910003fd    	mov	x29, sp
100003af0: 90000000    	adrp	x0, 0x100003000 <_polybench_flush_cache.cold.1+0x8>
100003af4: 9136c400    	add	x0, x0, #3505
100003af8: 90000001    	adrp	x1, 0x100003000 <_polybench_flush_cache.cold.1+0x10>
100003afc: 91371c21    	add	x1, x1, #3527
100003b00: 90000003    	adrp	x3, 0x100003000 <_polybench_flush_cache.cold.1+0x18>
100003b04: 91374c63    	add	x3, x3, #3539
100003b08: 97fffff6    	bl	0x100003ae0 <_OUTLINED_FUNCTION_0>

0000000100003b0c <_polybench_prepare_instruments.cold.1>:
100003b0c: a9bf7bfd    	stp	x29, x30, [sp, #-16]!
100003b10: 910003fd    	mov	x29, sp
100003b14: 90000000    	adrp	x0, 0x100003000 <_polybench_prepare_instruments.cold.1+0x8>
100003b18: 9136c400    	add	x0, x0, #3505
100003b1c: 90000001    	adrp	x1, 0x100003000 <_polybench_prepare_instruments.cold.1+0x10>
100003b20: 91371c21    	add	x1, x1, #3527
100003b24: 90000003    	adrp	x3, 0x100003000 <_polybench_prepare_instruments.cold.1+0x18>
100003b28: 91374c63    	add	x3, x3, #3539
100003b2c: 97ffffed    	bl	0x100003ae0 <_OUTLINED_FUNCTION_0>

0000000100003b30 <_polybench_timer_start.cold.1>:
100003b30: a9bf7bfd    	stp	x29, x30, [sp, #-16]!
100003b34: 910003fd    	mov	x29, sp
100003b38: 90000000    	adrp	x0, 0x100003000 <_polybench_timer_start.cold.1+0x8>
100003b3c: 9136c400    	add	x0, x0, #3505
100003b40: 90000001    	adrp	x1, 0x100003000 <_polybench_timer_start.cold.1+0x10>
100003b44: 91371c21    	add	x1, x1, #3527
100003b48: 90000003    	adrp	x3, 0x100003000 <_polybench_timer_start.cold.1+0x18>
100003b4c: 91374c63    	add	x3, x3, #3539
100003b50: 97ffffe4    	bl	0x100003ae0 <_OUTLINED_FUNCTION_0>

0000000100003b54 <_main.cold.1>:
100003b54: a9bf7bfd    	stp	x29, x30, [sp, #-16]!
100003b58: 910003fd    	mov	x29, sp
100003b5c: 90000000    	adrp	x0, 0x100003000 <_main.cold.1+0x8>
100003b60: 9136c400    	add	x0, x0, #3505
100003b64: 90000001    	adrp	x1, 0x100003000 <_main.cold.1+0x10>
100003b68: 91371c21    	add	x1, x1, #3527
100003b6c: 90000003    	adrp	x3, 0x100003000 <_main.cold.1+0x18>
100003b70: 91374c63    	add	x3, x3, #3539
100003b74: 97ffffdb    	bl	0x100003ae0 <_OUTLINED_FUNCTION_0>

Disassembly of section __TEXT,__stubs:

0000000100003b78 <__stubs>:
100003b78: b0000010    	adrp	x16, 0x100004000 <__stubs+0x4>
100003b7c: f9400210    	ldr	x16, [x16]
100003b80: d61f0200    	br	x16
100003b84: b0000010    	adrp	x16, 0x100004000 <__stubs+0x10>
100003b88: f9400a10    	ldr	x16, [x16, #16]
100003b8c: d61f0200    	br	x16
100003b90: b0000010    	adrp	x16, 0x100004000 <__stubs+0x1c>
100003b94: f9400e10    	ldr	x16, [x16, #24]
100003b98: d61f0200    	br	x16
100003b9c: b0000010    	adrp	x16, 0x100004000 <__stubs+0x28>
100003ba0: f9401210    	ldr	x16, [x16, #32]
100003ba4: d61f0200    	br	x16
100003ba8: b0000010    	adrp	x16, 0x100004000 <__stubs+0x34>
100003bac: f9401610    	ldr	x16, [x16, #40]
100003bb0: d61f0200    	br	x16
100003bb4: b0000010    	adrp	x16, 0x100004000 <__stubs+0x40>
100003bb8: f9401a10    	ldr	x16, [x16, #48]
100003bbc: d61f0200    	br	x16
100003bc0: b0000010    	adrp	x16, 0x100004000 <__stubs+0x4c>
100003bc4: f9401e10    	ldr	x16, [x16, #56]
100003bc8: d61f0200    	br	x16
100003bcc: b0000010    	adrp	x16, 0x100004000 <__stubs+0x58>
100003bd0: f9402210    	ldr	x16, [x16, #64]
100003bd4: d61f0200    	br	x16
100003bd8: b0000010    	adrp	x16, 0x100004000 <__stubs+0x64>
100003bdc: f9402610    	ldr	x16, [x16, #72]
100003be0: d61f0200    	br	x16
100003be4: b0000010    	adrp	x16, 0x100004000 <__stubs+0x70>
100003be8: f9402a10    	ldr	x16, [x16, #80]
100003bec: d61f0200    	br	x16
100003bf0: b0000010    	adrp	x16, 0x100004000 <__stubs+0x7c>
100003bf4: f9402e10    	ldr	x16, [x16, #88]
100003bf8: d61f0200    	br	x16
100003bfc: b0000010    	adrp	x16, 0x100004000 <__stubs+0x88>
100003c00: f9403210    	ldr	x16, [x16, #96]
100003c04: d61f0200    	br	x16
100003c08: b0000010    	adrp	x16, 0x100004000 <__stubs+0x94>
100003c0c: f9403610    	ldr	x16, [x16, #104]
100003c10: d61f0200    	br	x16
100003c14: b0000010    	adrp	x16, 0x100004000 <__stubs+0xa0>
100003c18: f9403a10    	ldr	x16, [x16, #112]
100003c1c: d61f0200    	br	x16
100003c20: b0000010    	adrp	x16, 0x100004000 <__stubs+0xac>
100003c24: f9403e10    	ldr	x16, [x16, #120]
100003c28: d61f0200    	br	x16
100003c2c: b0000010    	adrp	x16, 0x100004000 <__stubs+0xb8>
100003c30: f9404210    	ldr	x16, [x16, #128]
100003c34: d61f0200    	br	x16
100003c38: b0000010    	adrp	x16, 0x100004000 <__stubs+0xc4>
100003c3c: f9404610    	ldr	x16, [x16, #136]
100003c40: d61f0200    	br	x16
100003c44: b0000010    	adrp	x16, 0x100004000 <__stubs+0xd0>
100003c48: f9404a10    	ldr	x16, [x16, #144]
100003c4c: d61f0200    	br	x16
