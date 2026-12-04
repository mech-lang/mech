
/private/tmp/mech-polybench-optimization/admitted-projection-operand-lowering/full/entry/2mm/original/entry.o:	file format mach-o arm64

Disassembly of section __TEXT,__text:

0000000000001b80 <_mech_compact_f64_products>:
    1b80: d503237f     	pacibsp
    1b84: a9bf7bfd     	stp	x29, x30, [sp, #-16]!
    1b88: 910003fd     	mov	x29, sp
    1b8c: f81f0ff7     	str	x23, [sp, #-16]!
    1b90: a9bf5bf5     	stp	x21, x22, [sp, #-16]!
    1b94: a9bf53f3     	stp	x19, x20, [sp, #-16]!
    1b98: d1400bff     	sub	sp, sp, #2, lsl #12     ; =8192
    1b9c: f940000d     	ldr	x13, [x0]
    1ba0: f940040e     	ldr	x14, [x0, #8]
    1ba4: f940080f     	ldr	x15, [x0, #16]
    1ba8: f9400c14     	ldr	x20, [x0, #24]
    1bac: f940100a     	ldr	x10, [x0, #32]
    1bb0: f9401408     	ldr	x8, [x0, #40]
    1bb4: f9401c03     	ldr	x3, [x0, #56]
    1bb8: f9402004     	ldr	x4, [x0, #64]
    1bbc: f9402805     	ldr	x5, [x0, #80]
    1bc0: f9402c06     	ldr	x6, [x0, #88]
    1bc4: f100005f     	cmp	x2, #0
    1bc8: 9a9f07e0     	cset	x0, ne
    1bcc: f100007f     	cmp	x3, #0
    1bd0: 9a9f07e7     	cset	x7, ne
    1bd4: f10000bf     	cmp	x5, #0
    1bd8: 9a9f07e9     	cset	x9, ne
    1bdc: 2a0900e7     	orr	w7, w7, w9
    1be0: 0a070000     	and	w0, w0, w7
    1be4: 53001c00     	uxtb	w0, w0
    1be8: b4000180     	cbz	x0, 0x1c18 <_mech_compact_f64_products+0x98>
    1bec: d2800007     	mov	x7, #0
    1bf0: 9e670112     	fmov	d18, x8
    1bf4: d37df0a8     	lsl	x8, x5, #3
    1bf8: 910003e9     	mov	x9, sp
    1bfc: 4f00e413     	movi.16b	v19, #0
    1c00: 4e080654     	dup.2d	v20, v18[0]
    1c04: 9e670155     	fmov	d21, x10
    1c08: d37df06a     	lsl	x10, x3, #3
    1c0c: 4e0806b6     	dup.2d	v22, v21[0]
    1c10: eb0200ff     	cmp	x7, x2
    1c14: 540000e3     	b.lo	0x1c30 <_mech_compact_f64_products+0xb0>
    1c18: 91400bff     	add	sp, sp, #2, lsl #12     ; =8192
    1c1c: a8c153f3     	ldp	x19, x20, [sp], #16
    1c20: a8c15bf5     	ldp	x21, x22, [sp], #16
    1c24: f84107f7     	ldr	x23, [sp], #16
    1c28: a8c17bfd     	ldp	x29, x30, [sp], #16
    1c2c: d65f0fff     	retab
    1c30: cb070040     	sub	x0, x2, x7
    1c34: f100101f     	cmp	x0, #4
    1c38: 54001d22     	b.hs	0x1fdc <_mech_compact_f64_products+0x45c>
    1c3c: f100081f     	cmp	x0, #2
    1c40: 54000c22     	b.hs	0x1dc4 <_mech_compact_f64_products+0x244>
    1c44: d280000b     	mov	x11, #0
    1c48: eb03017f     	cmp	x11, x3
    1c4c: 540006a3     	b.lo	0x1d20 <_mech_compact_f64_products+0x1a0>
    1c50: d280000b     	mov	x11, #0
    1c54: eb05017f     	cmp	x11, x5
    1c58: 54000063     	b.lo	0x1c64 <_mech_compact_f64_products+0xe4>
    1c5c: 910004e7     	add	x7, x7, #1
    1c60: 17ffffec     	b	0x1c10 <_mech_compact_f64_products+0x90>
    1c64: cb0b00a0     	sub	x0, x5, x11
    1c68: f100081f     	cmp	x0, #2
    1c6c: 540002c2     	b.hs	0x1cc4 <_mech_compact_f64_products+0x144>
    1c70: d280000c     	mov	x12, #0
    1c74: 0f000400     	movi.2s	v0, #0
    1c78: eb06019f     	cmp	x12, x6
    1c7c: 54000143     	b.lo	0x1ca4 <_mech_compact_f64_products+0x124>
    1c80: 9b057ce0     	mul	x0, x7, x5
    1c84: 8b000e8c     	add	x12, x20, x0, lsl #3
    1c88: fc6b7981     	ldr	d1, [x12, x11, lsl #3]
    1c8c: 1e610a41     	fmul	d1, d18, d1
    1c90: 1e612800     	fadd	d0, d0, d1
    1c94: 8b000c20     	add	x0, x1, x0, lsl #3
    1c98: fc2b7800     	str	d0, [x0, x11, lsl #3]
    1c9c: 9100056b     	add	x11, x11, #1
    1ca0: 17ffffed     	b	0x1c54 <_mech_compact_f64_products+0xd4>
    1ca4: 8b0b0de0     	add	x0, x15, x11, lsl #3
    1ca8: 9b087d93     	mul	x19, x12, x8
    1cac: fc736801     	ldr	d1, [x0, x19]
    1cb0: fc6c7922     	ldr	d2, [x9, x12, lsl #3]
    1cb4: 9100058c     	add	x12, x12, #1
    1cb8: 1e610841     	fmul	d1, d2, d1
    1cbc: 1e612800     	fadd	d0, d0, d1
    1cc0: 17ffffee     	b	0x1c78 <_mech_compact_f64_products+0xf8>
    1cc4: d280000c     	mov	x12, #0
    1cc8: 4eb31e60     	mov.16b	v0, v19
    1ccc: eb06019f     	cmp	x12, x6
    1cd0: 54000163     	b.lo	0x1cfc <_mech_compact_f64_products+0x17c>
    1cd4: 9b057ce0     	mul	x0, x7, x5
    1cd8: 8b000e93     	add	x19, x20, x0, lsl #3
    1cdc: d37df16c     	lsl	x12, x11, #3
    1ce0: 3cec6a61     	ldr	q1, [x19, x12]
    1ce4: 6e61de81     	fmul.2d	v1, v20, v1
    1ce8: 4e61d400     	fadd.2d	v0, v0, v1
    1cec: 8b000c20     	add	x0, x1, x0, lsl #3
    1cf0: 3cac6800     	str	q0, [x0, x12]
    1cf4: 9100096b     	add	x11, x11, #2
    1cf8: 17ffffd7     	b	0x1c54 <_mech_compact_f64_products+0xd4>
    1cfc: 8b0b0de0     	add	x0, x15, x11, lsl #3
    1d00: 9b087d93     	mul	x19, x12, x8
    1d04: 3cf36801     	ldr	q1, [x0, x19]
    1d08: 8b0c0d20     	add	x0, x9, x12, lsl #3
    1d0c: 9100058c     	add	x12, x12, #1
    1d10: 4d40cc02     	ld1r.2d	{ v2 }, [x0]
    1d14: 6e61dc41     	fmul.2d	v1, v2, v1
    1d18: 4e61d400     	fadd.2d	v0, v0, v1
    1d1c: 17ffffec     	b	0x1ccc <_mech_compact_f64_products+0x14c>
    1d20: cb0b0060     	sub	x0, x3, x11
    1d24: f100081f     	cmp	x0, #2
    1d28: 54000262     	b.hs	0x1d74 <_mech_compact_f64_products+0x1f4>
    1d2c: d280000c     	mov	x12, #0
    1d30: 0f000417     	movi.2s	v23, #0
    1d34: eb04019f     	cmp	x12, x4
    1d38: 540000a3     	b.lo	0x1d4c <_mech_compact_f64_products+0x1cc>
    1d3c: 1e770aa0     	fmul	d0, d21, d23
    1d40: fc2b7920     	str	d0, [x9, x11, lsl #3]
    1d44: 9100056b     	add	x11, x11, #1
    1d48: 17ffffc0     	b	0x1c48 <_mech_compact_f64_products+0xc8>
    1d4c: 8b0b0dc0     	add	x0, x14, x11, lsl #3
    1d50: 9b0a7d93     	mul	x19, x12, x10
    1d54: fc736800     	ldr	d0, [x0, x19]
    1d58: 9b047ce0     	mul	x0, x7, x4
    1d5c: 8b000da0     	add	x0, x13, x0, lsl #3
    1d60: fc6c7801     	ldr	d1, [x0, x12, lsl #3]
    1d64: 9100058c     	add	x12, x12, #1
    1d68: 1e600820     	fmul	d0, d1, d0
    1d6c: 1e602af7     	fadd	d23, d23, d0
    1d70: 17fffff1     	b	0x1d34 <_mech_compact_f64_products+0x1b4>
    1d74: d280000c     	mov	x12, #0
    1d78: 4eb31e60     	mov.16b	v0, v19
    1d7c: eb04019f     	cmp	x12, x4
    1d80: 540000c3     	b.lo	0x1d98 <_mech_compact_f64_products+0x218>
    1d84: 6e60dec0     	fmul.2d	v0, v22, v0
    1d88: d37df160     	lsl	x0, x11, #3
    1d8c: 3ca06920     	str	q0, [x9, x0]
    1d90: 9100096b     	add	x11, x11, #2
    1d94: 17ffffad     	b	0x1c48 <_mech_compact_f64_products+0xc8>
    1d98: 8b0b0dc0     	add	x0, x14, x11, lsl #3
    1d9c: 9b0a7d93     	mul	x19, x12, x10
    1da0: 3cf36801     	ldr	q1, [x0, x19]
    1da4: 9b047ce0     	mul	x0, x7, x4
    1da8: 8b000da0     	add	x0, x13, x0, lsl #3
    1dac: 8b0c0c00     	add	x0, x0, x12, lsl #3
    1db0: 9100058c     	add	x12, x12, #1
    1db4: 4d40cc02     	ld1r.2d	{ v2 }, [x0]
    1db8: 6e61dc41     	fmul.2d	v1, v2, v1
    1dbc: 4e61d400     	fadd.2d	v0, v0, v1
    1dc0: 17ffffef     	b	0x1d7c <_mech_compact_f64_products+0x1fc>
    1dc4: d280000b     	mov	x11, #0
    1dc8: eb03017f     	cmp	x11, x3
    1dcc: 54000943     	b.lo	0x1ef4 <_mech_compact_f64_products+0x374>
    1dd0: d280000b     	mov	x11, #0
    1dd4: eb05017f     	cmp	x11, x5
    1dd8: 54000063     	b.lo	0x1de4 <_mech_compact_f64_products+0x264>
    1ddc: 910008e7     	add	x7, x7, #2
    1de0: 17ffff8c     	b	0x1c10 <_mech_compact_f64_products+0x90>
    1de4: cb0b00ac     	sub	x12, x5, x11
    1de8: f100099f     	cmp	x12, #2
    1dec: 54000402     	b.hs	0x1e6c <_mech_compact_f64_products+0x2ec>
    1df0: d280000c     	mov	x12, #0
    1df4: 0f000404     	movi.2s	v4, #0
    1df8: 4ea41c87     	mov.16b	v7, v4
    1dfc: eb06019f     	cmp	x12, x6
    1e00: 540001e3     	b.lo	0x1e3c <_mech_compact_f64_products+0x2bc>
    1e04: 9b057ce0     	mul	x0, x7, x5
    1e08: 8b000e8c     	add	x12, x20, x0, lsl #3
    1e0c: fc6b7990     	ldr	d16, [x12, x11, lsl #3]
    1e10: 1e700a50     	fmul	d16, d18, d16
    1e14: 1e702890     	fadd	d16, d4, d16
    1e18: 8b000c20     	add	x0, x1, x0, lsl #3
    1e1c: fc2b7810     	str	d16, [x0, x11, lsl #3]
    1e20: 8b050173     	add	x19, x11, x5
    1e24: fc737990     	ldr	d16, [x12, x19, lsl #3]
    1e28: 1e700a50     	fmul	d16, d18, d16
    1e2c: 1e7028f0     	fadd	d16, d7, d16
    1e30: fc337810     	str	d16, [x0, x19, lsl #3]
    1e34: 9100056b     	add	x11, x11, #1
    1e38: 17ffffe7     	b	0x1dd4 <_mech_compact_f64_products+0x254>
    1e3c: 8b0b0de0     	add	x0, x15, x11, lsl #3
    1e40: 9b087d93     	mul	x19, x12, x8
    1e44: fc736810     	ldr	d16, [x0, x19]
    1e48: 8b0c0d20     	add	x0, x9, x12, lsl #3
    1e4c: fc6c7937     	ldr	d23, [x9, x12, lsl #3]
    1e50: fc667811     	ldr	d17, [x0, x6, lsl #3]
    1e54: 9100058c     	add	x12, x12, #1
    1e58: 1e700af7     	fmul	d23, d23, d16
    1e5c: 1e772884     	fadd	d4, d4, d23
    1e60: 1e700a30     	fmul	d16, d17, d16
    1e64: 1e7028e7     	fadd	d7, d7, d16
    1e68: 17ffffe5     	b	0x1dfc <_mech_compact_f64_products+0x27c>
    1e6c: d280000c     	mov	x12, #0
    1e70: 4eb31e60     	mov.16b	v0, v19
    1e74: 4eb31e61     	mov.16b	v1, v19
    1e78: eb06019f     	cmp	x12, x6
    1e7c: 54000223     	b.lo	0x1ec0 <_mech_compact_f64_products+0x340>
    1e80: 9b057cec     	mul	x12, x7, x5
    1e84: 8b0c0e80     	add	x0, x20, x12, lsl #3
    1e88: d37df173     	lsl	x19, x11, #3
    1e8c: 3cf36817     	ldr	q23, [x0, x19]
    1e90: 6e77de97     	fmul.2d	v23, v20, v23
    1e94: 4e77d437     	fadd.2d	v23, v1, v23
    1e98: 8b0c0c2c     	add	x12, x1, x12, lsl #3
    1e9c: 3cb36997     	str	q23, [x12, x19]
    1ea0: 8b050173     	add	x19, x11, x5
    1ea4: d37df273     	lsl	x19, x19, #3
    1ea8: 3cf36817     	ldr	q23, [x0, x19]
    1eac: 6e77de97     	fmul.2d	v23, v20, v23
    1eb0: 4e77d417     	fadd.2d	v23, v0, v23
    1eb4: 3cb36997     	str	q23, [x12, x19]
    1eb8: 9100096b     	add	x11, x11, #2
    1ebc: 17ffffc6     	b	0x1dd4 <_mech_compact_f64_products+0x254>
    1ec0: 8b0b0de0     	add	x0, x15, x11, lsl #3
    1ec4: 9b087d95     	mul	x21, x12, x8
    1ec8: 3cf56817     	ldr	q23, [x0, x21]
    1ecc: 8b0c0d35     	add	x21, x9, x12, lsl #3
    1ed0: 8b060ea0     	add	x0, x21, x6, lsl #3
    1ed4: 9100058c     	add	x12, x12, #1
    1ed8: 4d40ceb8     	ld1r.2d	{ v24 }, [x21]
    1edc: 6e77df18     	fmul.2d	v24, v24, v23
    1ee0: 4e78d421     	fadd.2d	v1, v1, v24
    1ee4: 4d40cc18     	ld1r.2d	{ v24 }, [x0]
    1ee8: 6e77df17     	fmul.2d	v23, v24, v23
    1eec: 4e77d400     	fadd.2d	v0, v0, v23
    1ef0: 17ffffe2     	b	0x1e78 <_mech_compact_f64_products+0x2f8>
    1ef4: cb0b0060     	sub	x0, x3, x11
    1ef8: f100081f     	cmp	x0, #2
    1efc: 54000362     	b.hs	0x1f68 <_mech_compact_f64_products+0x3e8>
    1f00: d280000c     	mov	x12, #0
    1f04: 0f000401     	movi.2s	v1, #0
    1f08: 4ea11c24     	mov.16b	v4, v1
    1f0c: eb04019f     	cmp	x12, x4
    1f10: 54000103     	b.lo	0x1f30 <_mech_compact_f64_products+0x3b0>
    1f14: 1e610abb     	fmul	d27, d21, d1
    1f18: fc2b793b     	str	d27, [x9, x11, lsl #3]
    1f1c: 1e640abc     	fmul	d28, d21, d4
    1f20: 8b030160     	add	x0, x11, x3
    1f24: fc20793c     	str	d28, [x9, x0, lsl #3]
    1f28: 9100056b     	add	x11, x11, #1
    1f2c: 17ffffa7     	b	0x1dc8 <_mech_compact_f64_products+0x248>
    1f30: 8b0b0dc0     	add	x0, x14, x11, lsl #3
    1f34: 9b0a7d93     	mul	x19, x12, x10
    1f38: fc73681e     	ldr	d30, [x0, x19]
    1f3c: 9b047ce0     	mul	x0, x7, x4
    1f40: 8b000da0     	add	x0, x13, x0, lsl #3
    1f44: 8b0c0c13     	add	x19, x0, x12, lsl #3
    1f48: fc6c7800     	ldr	d0, [x0, x12, lsl #3]
    1f4c: fc647a7f     	ldr	d31, [x19, x4, lsl #3]
    1f50: 9100058c     	add	x12, x12, #1
    1f54: 1e7e0800     	fmul	d0, d0, d30
    1f58: 1e602821     	fadd	d1, d1, d0
    1f5c: 1e7e0bfe     	fmul	d30, d31, d30
    1f60: 1e7e2884     	fadd	d4, d4, d30
    1f64: 17ffffea     	b	0x1f0c <_mech_compact_f64_products+0x38c>
    1f68: d280000c     	mov	x12, #0
    1f6c: 4eb31e79     	mov.16b	v25, v19
    1f70: 4eb31e7a     	mov.16b	v26, v19
    1f74: eb04019f     	cmp	x12, x4
    1f78: 54000143     	b.lo	0x1fa0 <_mech_compact_f64_products+0x420>
    1f7c: 6e79dec0     	fmul.2d	v0, v22, v25
    1f80: d37df160     	lsl	x0, x11, #3
    1f84: 3ca06920     	str	q0, [x9, x0]
    1f88: 6e7adec0     	fmul.2d	v0, v22, v26
    1f8c: 8b030160     	add	x0, x11, x3
    1f90: d37df000     	lsl	x0, x0, #3
    1f94: 3ca06920     	str	q0, [x9, x0]
    1f98: 9100096b     	add	x11, x11, #2
    1f9c: 17ffff8b     	b	0x1dc8 <_mech_compact_f64_products+0x248>
    1fa0: 8b0b0dc0     	add	x0, x14, x11, lsl #3
    1fa4: 9b0a7d93     	mul	x19, x12, x10
    1fa8: 3cf36800     	ldr	q0, [x0, x19]
    1fac: 9b047ce0     	mul	x0, x7, x4
    1fb0: 8b000da0     	add	x0, x13, x0, lsl #3
    1fb4: 8b0c0c13     	add	x19, x0, x12, lsl #3
    1fb8: 8b040e60     	add	x0, x19, x4, lsl #3
    1fbc: 9100058c     	add	x12, x12, #1
    1fc0: 4d40ce61     	ld1r.2d	{ v1 }, [x19]
    1fc4: 6e60dc21     	fmul.2d	v1, v1, v0
    1fc8: 4e61d739     	fadd.2d	v25, v25, v1
    1fcc: 4d40cc01     	ld1r.2d	{ v1 }, [x0]
    1fd0: 6e60dc20     	fmul.2d	v0, v1, v0
    1fd4: 4e60d75a     	fadd.2d	v26, v26, v0
    1fd8: 17ffffe7     	b	0x1f74 <_mech_compact_f64_products+0x3f4>
    1fdc: d280000b     	mov	x11, #0
    1fe0: eb03017f     	cmp	x11, x3
    1fe4: 54000e83     	b.lo	0x21b4 <_mech_compact_f64_products+0x634>
    1fe8: d280000b     	mov	x11, #0
    1fec: eb05017f     	cmp	x11, x5
    1ff0: 54000063     	b.lo	0x1ffc <_mech_compact_f64_products+0x47c>
    1ff4: 910010e7     	add	x7, x7, #4
    1ff8: 17ffff06     	b	0x1c10 <_mech_compact_f64_products+0x90>
    1ffc: cb0b00a0     	sub	x0, x5, x11
    2000: f100081f     	cmp	x0, #2
    2004: 54000682     	b.hs	0x20d4 <_mech_compact_f64_products+0x554>
    2008: d280000c     	mov	x12, #0
    200c: 0f000403     	movi.2s	v3, #0
    2010: 4ea31c60     	mov.16b	v0, v3
    2014: 4ea31c61     	mov.16b	v1, v3
    2018: 4ea31c62     	mov.16b	v2, v3
    201c: eb06019f     	cmp	x12, x6
    2020: 54000323     	b.lo	0x2084 <_mech_compact_f64_products+0x504>
    2024: 9b057ce0     	mul	x0, x7, x5
    2028: 8b000e8c     	add	x12, x20, x0, lsl #3
    202c: fc6b7984     	ldr	d4, [x12, x11, lsl #3]
    2030: 1e640a44     	fmul	d4, d18, d4
    2034: 1e642863     	fadd	d3, d3, d4
    2038: 8b000c33     	add	x19, x1, x0, lsl #3
    203c: fc2b7a63     	str	d3, [x19, x11, lsl #3]
    2040: 8b050160     	add	x0, x11, x5
    2044: fc607983     	ldr	d3, [x12, x0, lsl #3]
    2048: 1e630a43     	fmul	d3, d18, d3
    204c: 1e632842     	fadd	d2, d2, d3
    2050: fc207a62     	str	d2, [x19, x0, lsl #3]
    2054: 8b050000     	add	x0, x0, x5
    2058: fc607982     	ldr	d2, [x12, x0, lsl #3]
    205c: 1e620a42     	fmul	d2, d18, d2
    2060: 1e622800     	fadd	d0, d0, d2
    2064: fc207a60     	str	d0, [x19, x0, lsl #3]
    2068: 8b050000     	add	x0, x0, x5
    206c: fc607980     	ldr	d0, [x12, x0, lsl #3]
    2070: 1e600a40     	fmul	d0, d18, d0
    2074: 1e602820     	fadd	d0, d1, d0
    2078: fc207a60     	str	d0, [x19, x0, lsl #3]
    207c: 9100056b     	add	x11, x11, #1
    2080: 17ffffdb     	b	0x1fec <_mech_compact_f64_products+0x46c>
    2084: 8b0b0de0     	add	x0, x15, x11, lsl #3
    2088: 9b087d93     	mul	x19, x12, x8
    208c: fc736804     	ldr	d4, [x0, x19]
    2090: 8b0c0d20     	add	x0, x9, x12, lsl #3
    2094: fc6c7926     	ldr	d6, [x9, x12, lsl #3]
    2098: 8b060c13     	add	x19, x0, x6, lsl #3
    209c: fc667807     	ldr	d7, [x0, x6, lsl #3]
    20a0: 8b060e60     	add	x0, x19, x6, lsl #3
    20a4: fc667a70     	ldr	d16, [x19, x6, lsl #3]
    20a8: fc667805     	ldr	d5, [x0, x6, lsl #3]
    20ac: 9100058c     	add	x12, x12, #1
    20b0: 1e6408c6     	fmul	d6, d6, d4
    20b4: 1e662863     	fadd	d3, d3, d6
    20b8: 1e6408e6     	fmul	d6, d7, d4
    20bc: 1e662842     	fadd	d2, d2, d6
    20c0: 1e640a06     	fmul	d6, d16, d4
    20c4: 1e662800     	fadd	d0, d0, d6
    20c8: 1e6408a4     	fmul	d4, d5, d4
    20cc: 1e642821     	fadd	d1, d1, d4
    20d0: 17ffffd3     	b	0x201c <_mech_compact_f64_products+0x49c>
    20d4: d280000c     	mov	x12, #0
    20d8: 4eb31e60     	mov.16b	v0, v19
    20dc: 4eb31e61     	mov.16b	v1, v19
    20e0: 4eb31e62     	mov.16b	v2, v19
    20e4: 4eb31e63     	mov.16b	v3, v19
    20e8: eb06019f     	cmp	x12, x6
    20ec: 540003a3     	b.lo	0x2160 <_mech_compact_f64_products+0x5e0>
    20f0: 9b057ce0     	mul	x0, x7, x5
    20f4: 8b000e8c     	add	x12, x20, x0, lsl #3
    20f8: d37df175     	lsl	x21, x11, #3
    20fc: 3cf56984     	ldr	q4, [x12, x21]
    2100: 6e64de84     	fmul.2d	v4, v20, v4
    2104: 4e64d463     	fadd.2d	v3, v3, v4
    2108: 8b000c33     	add	x19, x1, x0, lsl #3
    210c: 3cb56a63     	str	q3, [x19, x21]
    2110: 8b050160     	add	x0, x11, x5
    2114: d37df015     	lsl	x21, x0, #3
    2118: 3cf56983     	ldr	q3, [x12, x21]
    211c: 6e63de83     	fmul.2d	v3, v20, v3
    2120: 4e63d442     	fadd.2d	v2, v2, v3
    2124: 3cb56a62     	str	q2, [x19, x21]
    2128: 8b050000     	add	x0, x0, x5
    212c: d37df015     	lsl	x21, x0, #3
    2130: 3cf56982     	ldr	q2, [x12, x21]
    2134: 6e62de82     	fmul.2d	v2, v20, v2
    2138: 4e62d421     	fadd.2d	v1, v1, v2
    213c: 3cb56a61     	str	q1, [x19, x21]
    2140: 8b050000     	add	x0, x0, x5
    2144: d37df000     	lsl	x0, x0, #3
    2148: 3ce06981     	ldr	q1, [x12, x0]
    214c: 6e61de81     	fmul.2d	v1, v20, v1
    2150: 4e61d400     	fadd.2d	v0, v0, v1
    2154: 3ca06a60     	str	q0, [x19, x0]
    2158: 9100096b     	add	x11, x11, #2
    215c: 17ffffa4     	b	0x1fec <_mech_compact_f64_products+0x46c>
    2160: 8b0b0de0     	add	x0, x15, x11, lsl #3
    2164: 9b087d93     	mul	x19, x12, x8
    2168: 3cf36804     	ldr	q4, [x0, x19]
    216c: 8b0c0d36     	add	x22, x9, x12, lsl #3
    2170: 8b060ed5     	add	x21, x22, x6, lsl #3
    2174: 8b060ea0     	add	x0, x21, x6, lsl #3
    2178: 8b060c13     	add	x19, x0, x6, lsl #3
    217c: 9100058c     	add	x12, x12, #1
    2180: 4d40cec5     	ld1r.2d	{ v5 }, [x22]
    2184: 6e64dca5     	fmul.2d	v5, v5, v4
    2188: 4e65d463     	fadd.2d	v3, v3, v5
    218c: 4d40cea5     	ld1r.2d	{ v5 }, [x21]
    2190: 6e64dca5     	fmul.2d	v5, v5, v4
    2194: 4e65d442     	fadd.2d	v2, v2, v5
    2198: 4d40cc05     	ld1r.2d	{ v5 }, [x0]
    219c: 6e64dca5     	fmul.2d	v5, v5, v4
    21a0: 4e65d421     	fadd.2d	v1, v1, v5
    21a4: 4d40ce65     	ld1r.2d	{ v5 }, [x19]
    21a8: 6e64dca4     	fmul.2d	v4, v5, v4
    21ac: 4e64d400     	fadd.2d	v0, v0, v4
    21b0: 17ffffce     	b	0x20e8 <_mech_compact_f64_products+0x568>
    21b4: cb0b006c     	sub	x12, x3, x11
    21b8: f100099f     	cmp	x12, #2
    21bc: 54000562     	b.hs	0x2268 <_mech_compact_f64_products+0x6e8>
    21c0: d280000c     	mov	x12, #0
    21c4: 0f00041b     	movi.2s	v27, #0
    21c8: 4ebb1f60     	mov.16b	v0, v27
    21cc: 4ebb1f7e     	mov.16b	v30, v27
    21d0: 4ebb1f7f     	mov.16b	v31, v27
    21d4: eb04019f     	cmp	x12, x4
    21d8: 540001c3     	b.lo	0x2210 <_mech_compact_f64_products+0x690>
    21dc: 1e7b0aa7     	fmul	d7, d21, d27
    21e0: fc2b7927     	str	d7, [x9, x11, lsl #3]
    21e4: 1e7e0ab0     	fmul	d16, d21, d30
    21e8: 8b03016c     	add	x12, x11, x3
    21ec: fc2c7930     	str	d16, [x9, x12, lsl #3]
    21f0: 1e7f0ab0     	fmul	d16, d21, d31
    21f4: 8b03018c     	add	x12, x12, x3
    21f8: fc2c7930     	str	d16, [x9, x12, lsl #3]
    21fc: 1e600ab0     	fmul	d16, d21, d0
    2200: 8b03018c     	add	x12, x12, x3
    2204: fc2c7930     	str	d16, [x9, x12, lsl #3]
    2208: 9100056b     	add	x11, x11, #1
    220c: 17ffff75     	b	0x1fe0 <_mech_compact_f64_products+0x460>
    2210: 8b0b0dc0     	add	x0, x14, x11, lsl #3
    2214: 9b0a7d93     	mul	x19, x12, x10
    2218: fc736810     	ldr	d16, [x0, x19]
    221c: 9b047ce0     	mul	x0, x7, x4
    2220: 8b000db3     	add	x19, x13, x0, lsl #3
    2224: 8b0c0e60     	add	x0, x19, x12, lsl #3
    2228: fc6c7a77     	ldr	d23, [x19, x12, lsl #3]
    222c: 8b040c13     	add	x19, x0, x4, lsl #3
    2230: fc647818     	ldr	d24, [x0, x4, lsl #3]
    2234: 8b040e60     	add	x0, x19, x4, lsl #3
    2238: fc647a79     	ldr	d25, [x19, x4, lsl #3]
    223c: fc647811     	ldr	d17, [x0, x4, lsl #3]
    2240: 9100058c     	add	x12, x12, #1
    2244: 1e700af7     	fmul	d23, d23, d16
    2248: 1e772b7b     	fadd	d27, d27, d23
    224c: 1e700b17     	fmul	d23, d24, d16
    2250: 1e772bde     	fadd	d30, d30, d23
    2254: 1e700b37     	fmul	d23, d25, d16
    2258: 1e772bff     	fadd	d31, d31, d23
    225c: 1e700a30     	fmul	d16, d17, d16
    2260: 1e702800     	fadd	d0, d0, d16
    2264: 17ffffdc     	b	0x21d4 <_mech_compact_f64_products+0x654>
    2268: d280000c     	mov	x12, #0
    226c: 4eb31e60     	mov.16b	v0, v19
    2270: 4eb31e61     	mov.16b	v1, v19
    2274: 4eb31e62     	mov.16b	v2, v19
    2278: 4eb31e63     	mov.16b	v3, v19
    227c: eb04019f     	cmp	x12, x4
    2280: 54000243     	b.lo	0x22c8 <_mech_compact_f64_products+0x748>
    2284: 6e60ded0     	fmul.2d	v16, v22, v0
    2288: d37df160     	lsl	x0, x11, #3
    228c: 3ca06930     	str	q16, [x9, x0]
    2290: 6e61ded1     	fmul.2d	v17, v22, v1
    2294: 8b030160     	add	x0, x11, x3
    2298: d37df00c     	lsl	x12, x0, #3
    229c: 3cac6931     	str	q17, [x9, x12]
    22a0: 6e62ded7     	fmul.2d	v23, v22, v2
    22a4: 8b030000     	add	x0, x0, x3
    22a8: d37df00c     	lsl	x12, x0, #3
    22ac: 3cac6937     	str	q23, [x9, x12]
    22b0: 6e63ded7     	fmul.2d	v23, v22, v3
    22b4: 8b030000     	add	x0, x0, x3
    22b8: d37df000     	lsl	x0, x0, #3
    22bc: 3ca06937     	str	q23, [x9, x0]
    22c0: 9100096b     	add	x11, x11, #2
    22c4: 17ffff47     	b	0x1fe0 <_mech_compact_f64_products+0x460>
    22c8: 8b0b0dc0     	add	x0, x14, x11, lsl #3
    22cc: 9b0a7d95     	mul	x21, x12, x10
    22d0: 3cf56817     	ldr	q23, [x0, x21]
    22d4: 9b047ce0     	mul	x0, x7, x4
    22d8: 8b000da0     	add	x0, x13, x0, lsl #3
    22dc: 8b0c0c17     	add	x23, x0, x12, lsl #3
    22e0: 8b040ef6     	add	x22, x23, x4, lsl #3
    22e4: 8b040ec0     	add	x0, x22, x4, lsl #3
    22e8: 8b040c15     	add	x21, x0, x4, lsl #3
    22ec: 9100058c     	add	x12, x12, #1
    22f0: 4d40cef8     	ld1r.2d	{ v24 }, [x23]
    22f4: 6e77df18     	fmul.2d	v24, v24, v23
    22f8: 4e78d400     	fadd.2d	v0, v0, v24
    22fc: 4d40ced8     	ld1r.2d	{ v24 }, [x22]
    2300: 6e77df18     	fmul.2d	v24, v24, v23
    2304: 4e78d421     	fadd.2d	v1, v1, v24
    2308: 4d40cc18     	ld1r.2d	{ v24 }, [x0]
    230c: 6e77df18     	fmul.2d	v24, v24, v23
    2310: 4e78d442     	fadd.2d	v2, v2, v24
    2314: 4d40ceb8     	ld1r.2d	{ v24 }, [x21]
    2318: 6e77df17     	fmul.2d	v23, v24, v23
    231c: 4e77d463     	fadd.2d	v3, v3, v23
    2320: 17ffffd7     	b	0x227c <_mech_compact_f64_products+0x6fc>
		...
