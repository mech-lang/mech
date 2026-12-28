
/private/tmp/mech-polybench-optimization/dense-ordered-packed-suffix/qualified/entry/2mm/original/entry.o:	file format mach-o arm64

Disassembly of section __TEXT,__text:

0000000000001b80 <_mech_compact_f64_products>:
    1b80: d503237f     	pacibsp
    1b84: a9bf7bfd     	stp	x29, x30, [sp, #-16]!
    1b88: 910003fd     	mov	x29, sp
    1b8c: a9bf73fb     	stp	x27, x28, [sp, #-16]!
    1b90: a9bf6bf9     	stp	x25, x26, [sp, #-16]!
    1b94: a9bf63f7     	stp	x23, x24, [sp, #-16]!
    1b98: a9bf5bf5     	stp	x21, x22, [sp, #-16]!
    1b9c: a9bf53f3     	stp	x19, x20, [sp, #-16]!
    1ba0: fc1f0feb     	str	d11, [sp, #-16]!
    1ba4: 6dbf27e8     	stp	d8, d9, [sp, #-16]!
    1ba8: d1400bff     	sub	sp, sp, #2, lsl #12     ; =8192
    1bac: f940001c     	ldr	x28, [x0]
    1bb0: f9400403     	ldr	x3, [x0, #8]
    1bb4: f9400804     	ldr	x4, [x0, #16]
    1bb8: f9400c05     	ldr	x5, [x0, #24]
    1bbc: f940100e     	ldr	x14, [x0, #32]
    1bc0: f940140f     	ldr	x15, [x0, #40]
    1bc4: f9401c06     	ldr	x6, [x0, #56]
    1bc8: f9402007     	ldr	x7, [x0, #64]
    1bcc: f9402808     	ldr	x8, [x0, #80]
    1bd0: f9402c0d     	ldr	x13, [x0, #88]
    1bd4: f100005f     	cmp	x2, #0
    1bd8: 9a9f07e9     	cset	x9, ne
    1bdc: 92400440     	and	x0, x2, #0x3
    1be0: f100001f     	cmp	x0, #0
    1be4: 9a9f17e0     	cset	x0, eq
    1be8: 0a000120     	and	w0, w9, w0
    1bec: d10004ea     	sub	x10, x7, #1
    1bf0: f100815f     	cmp	x10, #32
    1bf4: 9a9f27ea     	cset	x10, lo
    1bf8: 0a0a000a     	and	w10, w0, w10
    1bfc: f10030df     	cmp	x6, #12
    1c00: 9a9f37e0     	cset	x0, hs
    1c04: f10080df     	cmp	x6, #32
    1c08: 9a9f87eb     	cset	x11, ls
    1c0c: 0a0b0000     	and	w0, w0, w11
    1c10: f100311f     	cmp	x8, #12
    1c14: 9a9f37eb     	cset	x11, hs
    1c18: aa0800cc     	orr	x12, x6, x8
    1c1c: 9240018c     	and	x12, x12, #0x1
    1c20: f100019f     	cmp	x12, #0
    1c24: 9a9f17ec     	cset	x12, eq
    1c28: 0a0c016b     	and	w11, w11, w12
    1c2c: 0a0b0000     	and	w0, w0, w11
    1c30: 0a000140     	and	w0, w10, w0
    1c34: 8b0600ea     	add	x10, x7, x6
    1c38: f104015f     	cmp	x10, #256
    1c3c: 9a9f87ea     	cset	x10, ls
    1c40: 0a0a0000     	and	w0, w0, w10
    1c44: 53001c00     	uxtb	w0, w0
    1c48: b5003a20     	cbnz	x0, 0x238c <_mech_compact_f64_products+0x80c>
    1c4c: f10000df     	cmp	x6, #0
    1c50: 9a9f07ea     	cset	x10, ne
    1c54: f100011f     	cmp	x8, #0
    1c58: 9a9f07eb     	cset	x11, ne
    1c5c: 2a0b014a     	orr	w10, w10, w11
    1c60: 0a0a0129     	and	w9, w9, w10
    1c64: 53001d29     	uxtb	w9, w9
    1c68: b402be69     	cbz	x9, 0x7434 <_mech_compact_f64_products+0x58b4>
    1c6c: d280000c     	mov	x12, #0
    1c70: 9e6701e5     	fmov	d5, x15
    1c74: d37df109     	lsl	x9, x8, #3
    1c78: 910003ea     	mov	x10, sp
    1c7c: 4f00e406     	movi.16b	v6, #0
    1c80: 4e0804a7     	dup.2d	v7, v5[0]
    1c84: 9e6701d0     	fmov	d16, x14
    1c88: d37df0cb     	lsl	x11, x6, #3
    1c8c: 4e080611     	dup.2d	v17, v16[0]
    1c90: eb02019f     	cmp	x12, x2
    1c94: 5402bd02     	b.hs	0x7434 <_mech_compact_f64_products+0x58b4>
    1c98: cb0c004e     	sub	x14, x2, x12
    1c9c: f10011df     	cmp	x14, #4
    1ca0: 54001d22     	b.hs	0x2044 <_mech_compact_f64_products+0x4c4>
    1ca4: f10009df     	cmp	x14, #2
    1ca8: 54000c22     	b.hs	0x1e2c <_mech_compact_f64_products+0x2ac>
    1cac: d280000e     	mov	x14, #0
    1cb0: eb0601df     	cmp	x14, x6
    1cb4: 540006a3     	b.lo	0x1d88 <_mech_compact_f64_products+0x208>
    1cb8: d280000e     	mov	x14, #0
    1cbc: eb0801df     	cmp	x14, x8
    1cc0: 54000063     	b.lo	0x1ccc <_mech_compact_f64_products+0x14c>
    1cc4: 9100058c     	add	x12, x12, #1
    1cc8: 17fffff2     	b	0x1c90 <_mech_compact_f64_products+0x110>
    1ccc: cb0e0100     	sub	x0, x8, x14
    1cd0: f100081f     	cmp	x0, #2
    1cd4: 540002c2     	b.hs	0x1d2c <_mech_compact_f64_products+0x1ac>
    1cd8: d280000f     	mov	x15, #0
    1cdc: 0f00041b     	movi.2s	v27, #0
    1ce0: eb0d01ff     	cmp	x15, x13
    1ce4: 54000143     	b.lo	0x1d0c <_mech_compact_f64_products+0x18c>
    1ce8: 9b087d80     	mul	x0, x12, x8
    1cec: 8b000caf     	add	x15, x5, x0, lsl #3
    1cf0: fc6e79f9     	ldr	d25, [x15, x14, lsl #3]
    1cf4: 1e7908b9     	fmul	d25, d5, d25
    1cf8: 1e792b79     	fadd	d25, d27, d25
    1cfc: 8b000c20     	add	x0, x1, x0, lsl #3
    1d00: fc2e7819     	str	d25, [x0, x14, lsl #3]
    1d04: 910005ce     	add	x14, x14, #1
    1d08: 17ffffed     	b	0x1cbc <_mech_compact_f64_products+0x13c>
    1d0c: 8b0e0c80     	add	x0, x4, x14, lsl #3
    1d10: 9b097dfb     	mul	x27, x15, x9
    1d14: fc7b681c     	ldr	d28, [x0, x27]
    1d18: fc6f795d     	ldr	d29, [x10, x15, lsl #3]
    1d1c: 910005ef     	add	x15, x15, #1
    1d20: 1e7c0bbc     	fmul	d28, d29, d28
    1d24: 1e7c2b7b     	fadd	d27, d27, d28
    1d28: 17ffffee     	b	0x1ce0 <_mech_compact_f64_products+0x160>
    1d2c: d280000f     	mov	x15, #0
    1d30: 4ea61cc0     	mov.16b	v0, v6
    1d34: eb0d01ff     	cmp	x15, x13
    1d38: 54000163     	b.lo	0x1d64 <_mech_compact_f64_products+0x1e4>
    1d3c: 9b087d80     	mul	x0, x12, x8
    1d40: 8b000cb3     	add	x19, x5, x0, lsl #3
    1d44: d37df1cf     	lsl	x15, x14, #3
    1d48: 3cef6a7f     	ldr	q31, [x19, x15]
    1d4c: 6e7fdcff     	fmul.2d	v31, v7, v31
    1d50: 4e7fd41f     	fadd.2d	v31, v0, v31
    1d54: 8b000c20     	add	x0, x1, x0, lsl #3
    1d58: 3caf681f     	str	q31, [x0, x15]
    1d5c: 910009ce     	add	x14, x14, #2
    1d60: 17ffffd7     	b	0x1cbc <_mech_compact_f64_products+0x13c>
    1d64: 8b0e0c80     	add	x0, x4, x14, lsl #3
    1d68: 9b097df3     	mul	x19, x15, x9
    1d6c: 3cf36801     	ldr	q1, [x0, x19]
    1d70: 8b0f0d40     	add	x0, x10, x15, lsl #3
    1d74: 910005ef     	add	x15, x15, #1
    1d78: 4d40cc02     	ld1r.2d	{ v2 }, [x0]
    1d7c: 6e61dc41     	fmul.2d	v1, v2, v1
    1d80: 4e61d400     	fadd.2d	v0, v0, v1
    1d84: 17ffffec     	b	0x1d34 <_mech_compact_f64_products+0x1b4>
    1d88: cb0e00c0     	sub	x0, x6, x14
    1d8c: f100081f     	cmp	x0, #2
    1d90: 54000262     	b.hs	0x1ddc <_mech_compact_f64_products+0x25c>
    1d94: d280000f     	mov	x15, #0
    1d98: 0f000412     	movi.2s	v18, #0
    1d9c: eb0701ff     	cmp	x15, x7
    1da0: 540000a3     	b.lo	0x1db4 <_mech_compact_f64_products+0x234>
    1da4: 1e720a00     	fmul	d0, d16, d18
    1da8: fc2e7940     	str	d0, [x10, x14, lsl #3]
    1dac: 910005ce     	add	x14, x14, #1
    1db0: 17ffffc0     	b	0x1cb0 <_mech_compact_f64_products+0x130>
    1db4: 8b0e0c60     	add	x0, x3, x14, lsl #3
    1db8: 9b0b7df3     	mul	x19, x15, x11
    1dbc: fc736800     	ldr	d0, [x0, x19]
    1dc0: 9b077d80     	mul	x0, x12, x7
    1dc4: 8b000f80     	add	x0, x28, x0, lsl #3
    1dc8: fc6f7801     	ldr	d1, [x0, x15, lsl #3]
    1dcc: 910005ef     	add	x15, x15, #1
    1dd0: 1e600820     	fmul	d0, d1, d0
    1dd4: 1e602a52     	fadd	d18, d18, d0
    1dd8: 17fffff1     	b	0x1d9c <_mech_compact_f64_products+0x21c>
    1ddc: d280000f     	mov	x15, #0
    1de0: 4ea61cd9     	mov.16b	v25, v6
    1de4: eb0701ff     	cmp	x15, x7
    1de8: 540000c3     	b.lo	0x1e00 <_mech_compact_f64_products+0x280>
    1dec: 6e79de20     	fmul.2d	v0, v17, v25
    1df0: d37df1c0     	lsl	x0, x14, #3
    1df4: 3ca06940     	str	q0, [x10, x0]
    1df8: 910009ce     	add	x14, x14, #2
    1dfc: 17ffffad     	b	0x1cb0 <_mech_compact_f64_products+0x130>
    1e00: 8b0e0c60     	add	x0, x3, x14, lsl #3
    1e04: 9b0b7df3     	mul	x19, x15, x11
    1e08: 3cf36800     	ldr	q0, [x0, x19]
    1e0c: 9b077d80     	mul	x0, x12, x7
    1e10: 8b000f80     	add	x0, x28, x0, lsl #3
    1e14: 8b0f0c00     	add	x0, x0, x15, lsl #3
    1e18: 910005ef     	add	x15, x15, #1
    1e1c: 4d40cc01     	ld1r.2d	{ v1 }, [x0]
    1e20: 6e60dc20     	fmul.2d	v0, v1, v0
    1e24: 4e60d739     	fadd.2d	v25, v25, v0
    1e28: 17ffffef     	b	0x1de4 <_mech_compact_f64_products+0x264>
    1e2c: d280000e     	mov	x14, #0
    1e30: eb0601df     	cmp	x14, x6
    1e34: 54000943     	b.lo	0x1f5c <_mech_compact_f64_products+0x3dc>
    1e38: d280000e     	mov	x14, #0
    1e3c: eb0801df     	cmp	x14, x8
    1e40: 54000063     	b.lo	0x1e4c <_mech_compact_f64_products+0x2cc>
    1e44: 9100098c     	add	x12, x12, #2
    1e48: 17ffff92     	b	0x1c90 <_mech_compact_f64_products+0x110>
    1e4c: cb0e0100     	sub	x0, x8, x14
    1e50: f100081f     	cmp	x0, #2
    1e54: 54000402     	b.hs	0x1ed4 <_mech_compact_f64_products+0x354>
    1e58: d280000f     	mov	x15, #0
    1e5c: 0f000401     	movi.2s	v1, #0
    1e60: 4ea11c20     	mov.16b	v0, v1
    1e64: eb0d01ff     	cmp	x15, x13
    1e68: 540001e3     	b.lo	0x1ea4 <_mech_compact_f64_products+0x324>
    1e6c: 9b087d8f     	mul	x15, x12, x8
    1e70: 8b0f0ca0     	add	x0, x5, x15, lsl #3
    1e74: fc6e7802     	ldr	d2, [x0, x14, lsl #3]
    1e78: 1e6208a2     	fmul	d2, d5, d2
    1e7c: 1e622821     	fadd	d1, d1, d2
    1e80: 8b0f0c2f     	add	x15, x1, x15, lsl #3
    1e84: fc2e79e1     	str	d1, [x15, x14, lsl #3]
    1e88: 8b0801d3     	add	x19, x14, x8
    1e8c: fc737801     	ldr	d1, [x0, x19, lsl #3]
    1e90: 1e6108a1     	fmul	d1, d5, d1
    1e94: 1e612800     	fadd	d0, d0, d1
    1e98: fc3379e0     	str	d0, [x15, x19, lsl #3]
    1e9c: 910005ce     	add	x14, x14, #1
    1ea0: 17ffffe7     	b	0x1e3c <_mech_compact_f64_products+0x2bc>
    1ea4: 8b0e0c80     	add	x0, x4, x14, lsl #3
    1ea8: 9b097df3     	mul	x19, x15, x9
    1eac: fc736802     	ldr	d2, [x0, x19]
    1eb0: 8b0f0d40     	add	x0, x10, x15, lsl #3
    1eb4: fc6f7944     	ldr	d4, [x10, x15, lsl #3]
    1eb8: fc6d7803     	ldr	d3, [x0, x13, lsl #3]
    1ebc: 910005ef     	add	x15, x15, #1
    1ec0: 1e620884     	fmul	d4, d4, d2
    1ec4: 1e642821     	fadd	d1, d1, d4
    1ec8: 1e620862     	fmul	d2, d3, d2
    1ecc: 1e622800     	fadd	d0, d0, d2
    1ed0: 17ffffe5     	b	0x1e64 <_mech_compact_f64_products+0x2e4>
    1ed4: d280000f     	mov	x15, #0
    1ed8: 4ea61cd3     	mov.16b	v19, v6
    1edc: 4ea61cd4     	mov.16b	v20, v6
    1ee0: eb0d01ff     	cmp	x15, x13
    1ee4: 54000223     	b.lo	0x1f28 <_mech_compact_f64_products+0x3a8>
    1ee8: 9b087d80     	mul	x0, x12, x8
    1eec: 8b000caf     	add	x15, x5, x0, lsl #3
    1ef0: d37df1d3     	lsl	x19, x14, #3
    1ef4: 3cf369e4     	ldr	q4, [x15, x19]
    1ef8: 6e64dce4     	fmul.2d	v4, v7, v4
    1efc: 4e64d664     	fadd.2d	v4, v19, v4
    1f00: 8b000c20     	add	x0, x1, x0, lsl #3
    1f04: 3cb36804     	str	q4, [x0, x19]
    1f08: 8b0801d3     	add	x19, x14, x8
    1f0c: d37df273     	lsl	x19, x19, #3
    1f10: 3cf369f2     	ldr	q18, [x15, x19]
    1f14: 6e72dcf2     	fmul.2d	v18, v7, v18
    1f18: 4e72d692     	fadd.2d	v18, v20, v18
    1f1c: 3cb36812     	str	q18, [x0, x19]
    1f20: 910009ce     	add	x14, x14, #2
    1f24: 17ffffc6     	b	0x1e3c <_mech_compact_f64_products+0x2bc>
    1f28: 8b0e0c80     	add	x0, x4, x14, lsl #3
    1f2c: 9b097df3     	mul	x19, x15, x9
    1f30: 3cf36812     	ldr	q18, [x0, x19]
    1f34: 8b0f0d53     	add	x19, x10, x15, lsl #3
    1f38: 8b0d0e60     	add	x0, x19, x13, lsl #3
    1f3c: 910005ef     	add	x15, x15, #1
    1f40: 4d40ce75     	ld1r.2d	{ v21 }, [x19]
    1f44: 6e72deb5     	fmul.2d	v21, v21, v18
    1f48: 4e75d673     	fadd.2d	v19, v19, v21
    1f4c: 4d40cc15     	ld1r.2d	{ v21 }, [x0]
    1f50: 6e72deb2     	fmul.2d	v18, v21, v18
    1f54: 4e72d694     	fadd.2d	v20, v20, v18
    1f58: 17ffffe2     	b	0x1ee0 <_mech_compact_f64_products+0x360>
    1f5c: cb0e00cf     	sub	x15, x6, x14
    1f60: f10009ff     	cmp	x15, #2
    1f64: 54000362     	b.hs	0x1fd0 <_mech_compact_f64_products+0x450>
    1f68: d280000f     	mov	x15, #0
    1f6c: 0f000401     	movi.2s	v1, #0
    1f70: 4ea11c20     	mov.16b	v0, v1
    1f74: eb0701ff     	cmp	x15, x7
    1f78: 54000103     	b.lo	0x1f98 <_mech_compact_f64_products+0x418>
    1f7c: 1e610a12     	fmul	d18, d16, d1
    1f80: fc2e7952     	str	d18, [x10, x14, lsl #3]
    1f84: 1e600a12     	fmul	d18, d16, d0
    1f88: 8b0601cf     	add	x15, x14, x6
    1f8c: fc2f7952     	str	d18, [x10, x15, lsl #3]
    1f90: 910005ce     	add	x14, x14, #1
    1f94: 17ffffa7     	b	0x1e30 <_mech_compact_f64_products+0x2b0>
    1f98: 8b0e0c60     	add	x0, x3, x14, lsl #3
    1f9c: 9b0b7df3     	mul	x19, x15, x11
    1fa0: fc736812     	ldr	d18, [x0, x19]
    1fa4: 9b077d80     	mul	x0, x12, x7
    1fa8: 8b000f80     	add	x0, x28, x0, lsl #3
    1fac: 8b0f0c13     	add	x19, x0, x15, lsl #3
    1fb0: fc6f7814     	ldr	d20, [x0, x15, lsl #3]
    1fb4: fc677a73     	ldr	d19, [x19, x7, lsl #3]
    1fb8: 910005ef     	add	x15, x15, #1
    1fbc: 1e720a94     	fmul	d20, d20, d18
    1fc0: 1e742821     	fadd	d1, d1, d20
    1fc4: 1e720a72     	fmul	d18, d19, d18
    1fc8: 1e722800     	fadd	d0, d0, d18
    1fcc: 17ffffea     	b	0x1f74 <_mech_compact_f64_products+0x3f4>
    1fd0: d280000f     	mov	x15, #0
    1fd4: 4ea61cd2     	mov.16b	v18, v6
    1fd8: 4ea61cd3     	mov.16b	v19, v6
    1fdc: eb0701ff     	cmp	x15, x7
    1fe0: 54000143     	b.lo	0x2008 <_mech_compact_f64_products+0x488>
    1fe4: 6e73de34     	fmul.2d	v20, v17, v19
    1fe8: d37df1c0     	lsl	x0, x14, #3
    1fec: 3ca06954     	str	q20, [x10, x0]
    1ff0: 6e72de35     	fmul.2d	v21, v17, v18
    1ff4: 8b0601c0     	add	x0, x14, x6
    1ff8: d37df000     	lsl	x0, x0, #3
    1ffc: 3ca06955     	str	q21, [x10, x0]
    2000: 910009ce     	add	x14, x14, #2
    2004: 17ffff8b     	b	0x1e30 <_mech_compact_f64_products+0x2b0>
    2008: 8b0e0c60     	add	x0, x3, x14, lsl #3
    200c: 9b0b7df7     	mul	x23, x15, x11
    2010: 3cf76817     	ldr	q23, [x0, x23]
    2014: 9b077d80     	mul	x0, x12, x7
    2018: 8b000f80     	add	x0, x28, x0, lsl #3
    201c: 8b0f0c17     	add	x23, x0, x15, lsl #3
    2020: 8b070ee0     	add	x0, x23, x7, lsl #3
    2024: 910005ef     	add	x15, x15, #1
    2028: 4d40cef8     	ld1r.2d	{ v24 }, [x23]
    202c: 6e77df18     	fmul.2d	v24, v24, v23
    2030: 4e78d673     	fadd.2d	v19, v19, v24
    2034: 4d40cc18     	ld1r.2d	{ v24 }, [x0]
    2038: 6e77df17     	fmul.2d	v23, v24, v23
    203c: 4e77d652     	fadd.2d	v18, v18, v23
    2040: 17ffffe7     	b	0x1fdc <_mech_compact_f64_products+0x45c>
    2044: d280000e     	mov	x14, #0
    2048: eb0601df     	cmp	x14, x6
    204c: 54000e83     	b.lo	0x221c <_mech_compact_f64_products+0x69c>
    2050: d280000e     	mov	x14, #0
    2054: eb0801df     	cmp	x14, x8
    2058: 54000063     	b.lo	0x2064 <_mech_compact_f64_products+0x4e4>
    205c: 9100118c     	add	x12, x12, #4
    2060: 17ffff0c     	b	0x1c90 <_mech_compact_f64_products+0x110>
    2064: cb0e0100     	sub	x0, x8, x14
    2068: f100081f     	cmp	x0, #2
    206c: 54000682     	b.hs	0x213c <_mech_compact_f64_products+0x5bc>
    2070: d280000f     	mov	x15, #0
    2074: 0f000403     	movi.2s	v3, #0
    2078: 4ea31c60     	mov.16b	v0, v3
    207c: 4ea31c61     	mov.16b	v1, v3
    2080: 4ea31c62     	mov.16b	v2, v3
    2084: eb0d01ff     	cmp	x15, x13
    2088: 54000323     	b.lo	0x20ec <_mech_compact_f64_products+0x56c>
    208c: 9b087d80     	mul	x0, x12, x8
    2090: 8b000caf     	add	x15, x5, x0, lsl #3
    2094: fc6e79e4     	ldr	d4, [x15, x14, lsl #3]
    2098: 1e6408a4     	fmul	d4, d5, d4
    209c: 1e642863     	fadd	d3, d3, d4
    20a0: 8b000c33     	add	x19, x1, x0, lsl #3
    20a4: fc2e7a63     	str	d3, [x19, x14, lsl #3]
    20a8: 8b0801c0     	add	x0, x14, x8
    20ac: fc6079e3     	ldr	d3, [x15, x0, lsl #3]
    20b0: 1e6308a3     	fmul	d3, d5, d3
    20b4: 1e632842     	fadd	d2, d2, d3
    20b8: fc207a62     	str	d2, [x19, x0, lsl #3]
    20bc: 8b080000     	add	x0, x0, x8
    20c0: fc6079e2     	ldr	d2, [x15, x0, lsl #3]
    20c4: 1e6208a2     	fmul	d2, d5, d2
    20c8: 1e622821     	fadd	d1, d1, d2
    20cc: fc207a61     	str	d1, [x19, x0, lsl #3]
    20d0: 8b080000     	add	x0, x0, x8
    20d4: fc6079e1     	ldr	d1, [x15, x0, lsl #3]
    20d8: 1e6108a1     	fmul	d1, d5, d1
    20dc: 1e612800     	fadd	d0, d0, d1
    20e0: fc207a60     	str	d0, [x19, x0, lsl #3]
    20e4: 910005ce     	add	x14, x14, #1
    20e8: 17ffffdb     	b	0x2054 <_mech_compact_f64_products+0x4d4>
    20ec: 8b0e0c80     	add	x0, x4, x14, lsl #3
    20f0: 9b097df3     	mul	x19, x15, x9
    20f4: fc736804     	ldr	d4, [x0, x19]
    20f8: 8b0f0d40     	add	x0, x10, x15, lsl #3
    20fc: fc6f7953     	ldr	d19, [x10, x15, lsl #3]
    2100: 8b0d0c13     	add	x19, x0, x13, lsl #3
    2104: fc6d7814     	ldr	d20, [x0, x13, lsl #3]
    2108: 8b0d0e60     	add	x0, x19, x13, lsl #3
    210c: fc6d7a75     	ldr	d21, [x19, x13, lsl #3]
    2110: fc6d7812     	ldr	d18, [x0, x13, lsl #3]
    2114: 910005ef     	add	x15, x15, #1
    2118: 1e640a73     	fmul	d19, d19, d4
    211c: 1e732863     	fadd	d3, d3, d19
    2120: 1e640a93     	fmul	d19, d20, d4
    2124: 1e732842     	fadd	d2, d2, d19
    2128: 1e640ab3     	fmul	d19, d21, d4
    212c: 1e732821     	fadd	d1, d1, d19
    2130: 1e640a44     	fmul	d4, d18, d4
    2134: 1e642800     	fadd	d0, d0, d4
    2138: 17ffffd3     	b	0x2084 <_mech_compact_f64_products+0x504>
    213c: d280000f     	mov	x15, #0
    2140: 4ea61cdb     	mov.16b	v27, v6
    2144: 4ea61cdc     	mov.16b	v28, v6
    2148: 4ea61cdd     	mov.16b	v29, v6
    214c: 4ea61cde     	mov.16b	v30, v6
    2150: eb0d01ff     	cmp	x15, x13
    2154: 540003a3     	b.lo	0x21c8 <_mech_compact_f64_products+0x648>
    2158: 9b087d80     	mul	x0, x12, x8
    215c: 8b000caf     	add	x15, x5, x0, lsl #3
    2160: d37df1d4     	lsl	x20, x14, #3
    2164: 3cf469e0     	ldr	q0, [x15, x20]
    2168: 6e60dce0     	fmul.2d	v0, v7, v0
    216c: 4e60d760     	fadd.2d	v0, v27, v0
    2170: 8b000c33     	add	x19, x1, x0, lsl #3
    2174: 3cb46a60     	str	q0, [x19, x20]
    2178: 8b0801c0     	add	x0, x14, x8
    217c: d37df014     	lsl	x20, x0, #3
    2180: 3cf469e0     	ldr	q0, [x15, x20]
    2184: 6e60dce0     	fmul.2d	v0, v7, v0
    2188: 4e60d780     	fadd.2d	v0, v28, v0
    218c: 3cb46a60     	str	q0, [x19, x20]
    2190: 8b080000     	add	x0, x0, x8
    2194: d37df014     	lsl	x20, x0, #3
    2198: 3cf469e0     	ldr	q0, [x15, x20]
    219c: 6e60dce0     	fmul.2d	v0, v7, v0
    21a0: 4e60d7a0     	fadd.2d	v0, v29, v0
    21a4: 3cb46a60     	str	q0, [x19, x20]
    21a8: 8b080000     	add	x0, x0, x8
    21ac: d37df000     	lsl	x0, x0, #3
    21b0: 3ce069e0     	ldr	q0, [x15, x0]
    21b4: 6e60dce0     	fmul.2d	v0, v7, v0
    21b8: 4e60d7c0     	fadd.2d	v0, v30, v0
    21bc: 3ca06a60     	str	q0, [x19, x0]
    21c0: 910009ce     	add	x14, x14, #2
    21c4: 17ffffa4     	b	0x2054 <_mech_compact_f64_products+0x4d4>
    21c8: 8b0e0c80     	add	x0, x4, x14, lsl #3
    21cc: 9b097df3     	mul	x19, x15, x9
    21d0: 3cf36800     	ldr	q0, [x0, x19]
    21d4: 8b0f0d55     	add	x21, x10, x15, lsl #3
    21d8: 8b0d0eb4     	add	x20, x21, x13, lsl #3
    21dc: 8b0d0e80     	add	x0, x20, x13, lsl #3
    21e0: 8b0d0c13     	add	x19, x0, x13, lsl #3
    21e4: 910005ef     	add	x15, x15, #1
    21e8: 4d40cea1     	ld1r.2d	{ v1 }, [x21]
    21ec: 6e60dc21     	fmul.2d	v1, v1, v0
    21f0: 4e61d77b     	fadd.2d	v27, v27, v1
    21f4: 4d40ce81     	ld1r.2d	{ v1 }, [x20]
    21f8: 6e60dc21     	fmul.2d	v1, v1, v0
    21fc: 4e61d79c     	fadd.2d	v28, v28, v1
    2200: 4d40cc01     	ld1r.2d	{ v1 }, [x0]
    2204: 6e60dc21     	fmul.2d	v1, v1, v0
    2208: 4e61d7bd     	fadd.2d	v29, v29, v1
    220c: 4d40ce61     	ld1r.2d	{ v1 }, [x19]
    2210: 6e60dc20     	fmul.2d	v0, v1, v0
    2214: 4e60d7de     	fadd.2d	v30, v30, v0
    2218: 17ffffce     	b	0x2150 <_mech_compact_f64_products+0x5d0>
    221c: cb0e00c0     	sub	x0, x6, x14
    2220: f100081f     	cmp	x0, #2
    2224: 54000562     	b.hs	0x22d0 <_mech_compact_f64_products+0x750>
    2228: d280000f     	mov	x15, #0
    222c: 0f000415     	movi.2s	v21, #0
    2230: 4eb51eb2     	mov.16b	v18, v21
    2234: 4eb51eb3     	mov.16b	v19, v21
    2238: 4eb51eb4     	mov.16b	v20, v21
    223c: eb0701ff     	cmp	x15, x7
    2240: 540001c3     	b.lo	0x2278 <_mech_compact_f64_products+0x6f8>
    2244: 1e750a00     	fmul	d0, d16, d21
    2248: fc2e7940     	str	d0, [x10, x14, lsl #3]
    224c: 1e740a00     	fmul	d0, d16, d20
    2250: 8b0601c0     	add	x0, x14, x6
    2254: fc207940     	str	d0, [x10, x0, lsl #3]
    2258: 1e730a00     	fmul	d0, d16, d19
    225c: 8b060000     	add	x0, x0, x6
    2260: fc207940     	str	d0, [x10, x0, lsl #3]
    2264: 1e720a00     	fmul	d0, d16, d18
    2268: 8b060000     	add	x0, x0, x6
    226c: fc207940     	str	d0, [x10, x0, lsl #3]
    2270: 910005ce     	add	x14, x14, #1
    2274: 17ffff75     	b	0x2048 <_mech_compact_f64_products+0x4c8>
    2278: 8b0e0c60     	add	x0, x3, x14, lsl #3
    227c: 9b0b7df3     	mul	x19, x15, x11
    2280: fc736800     	ldr	d0, [x0, x19]
    2284: 9b077d80     	mul	x0, x12, x7
    2288: 8b000f93     	add	x19, x28, x0, lsl #3
    228c: 8b0f0e60     	add	x0, x19, x15, lsl #3
    2290: fc6f7a62     	ldr	d2, [x19, x15, lsl #3]
    2294: 8b070c13     	add	x19, x0, x7, lsl #3
    2298: fc677803     	ldr	d3, [x0, x7, lsl #3]
    229c: 8b070e60     	add	x0, x19, x7, lsl #3
    22a0: fc677a64     	ldr	d4, [x19, x7, lsl #3]
    22a4: fc677801     	ldr	d1, [x0, x7, lsl #3]
    22a8: 910005ef     	add	x15, x15, #1
    22ac: 1e600842     	fmul	d2, d2, d0
    22b0: 1e622ab5     	fadd	d21, d21, d2
    22b4: 1e600862     	fmul	d2, d3, d0
    22b8: 1e622a94     	fadd	d20, d20, d2
    22bc: 1e600882     	fmul	d2, d4, d0
    22c0: 1e622a73     	fadd	d19, d19, d2
    22c4: 1e600820     	fmul	d0, d1, d0
    22c8: 1e602a52     	fadd	d18, d18, d0
    22cc: 17ffffdc     	b	0x223c <_mech_compact_f64_products+0x6bc>
    22d0: d280000f     	mov	x15, #0
    22d4: 4ea61cc0     	mov.16b	v0, v6
    22d8: 4ea61cc1     	mov.16b	v1, v6
    22dc: 4ea61cc2     	mov.16b	v2, v6
    22e0: 4ea61cc3     	mov.16b	v3, v6
    22e4: eb0701ff     	cmp	x15, x7
    22e8: 54000243     	b.lo	0x2330 <_mech_compact_f64_products+0x7b0>
    22ec: 6e63de23     	fmul.2d	v3, v17, v3
    22f0: d37df1cf     	lsl	x15, x14, #3
    22f4: 3caf6943     	str	q3, [x10, x15]
    22f8: 6e62de23     	fmul.2d	v3, v17, v2
    22fc: 8b0601cf     	add	x15, x14, x6
    2300: d37df1e0     	lsl	x0, x15, #3
    2304: 3ca06943     	str	q3, [x10, x0]
    2308: 6e61de24     	fmul.2d	v4, v17, v1
    230c: 8b0601ef     	add	x15, x15, x6
    2310: d37df1e0     	lsl	x0, x15, #3
    2314: 3ca06944     	str	q4, [x10, x0]
    2318: 6e60de32     	fmul.2d	v18, v17, v0
    231c: 8b0601ef     	add	x15, x15, x6
    2320: d37df1ef     	lsl	x15, x15, #3
    2324: 3caf6952     	str	q18, [x10, x15]
    2328: 910009ce     	add	x14, x14, #2
    232c: 17ffff47     	b	0x2048 <_mech_compact_f64_products+0x4c8>
    2330: 8b0e0c60     	add	x0, x3, x14, lsl #3
    2334: 9b0b7df3     	mul	x19, x15, x11
    2338: 3cf36812     	ldr	q18, [x0, x19]
    233c: 9b077d80     	mul	x0, x12, x7
    2340: 8b000f80     	add	x0, x28, x0, lsl #3
    2344: 8b0f0c15     	add	x21, x0, x15, lsl #3
    2348: 8b070eb4     	add	x20, x21, x7, lsl #3
    234c: 8b070e80     	add	x0, x20, x7, lsl #3
    2350: 8b070c13     	add	x19, x0, x7, lsl #3
    2354: 910005ef     	add	x15, x15, #1
    2358: 4d40ceb3     	ld1r.2d	{ v19 }, [x21]
    235c: 6e72de73     	fmul.2d	v19, v19, v18
    2360: 4e73d463     	fadd.2d	v3, v3, v19
    2364: 4d40ce93     	ld1r.2d	{ v19 }, [x20]
    2368: 6e72de73     	fmul.2d	v19, v19, v18
    236c: 4e73d442     	fadd.2d	v2, v2, v19
    2370: 4d40cc13     	ld1r.2d	{ v19 }, [x0]
    2374: 6e72de73     	fmul.2d	v19, v19, v18
    2378: 4e73d421     	fadd.2d	v1, v1, v19
    237c: 4d40ce73     	ld1r.2d	{ v19 }, [x19]
    2380: 6e72de72     	fmul.2d	v18, v19, v18
    2384: 4e72d400     	fadd.2d	v0, v0, v18
    2388: 17ffffd7     	b	0x22e4 <_mech_compact_f64_products+0x764>
    238c: d2800009     	mov	x9, #0
    2390: 927ff8ea     	and	x10, x7, #0xfffffffffffffffe
    2394: d280006b     	mov	x11, #3
    2398: d2800400     	mov	x0, #32
    239c: cb07000c     	sub	x12, x0, x7
    23a0: 9e6701d0     	fmov	d16, x14
    23a4: 4e080610     	dup.2d	v16, v16[0]
    23a8: cb0d000d     	sub	x13, x0, x13
    23ac: d37df10e     	lsl	x14, x8, #3
    23b0: 9e6701f1     	fmov	d17, x15
    23b4: 4e080631     	dup.2d	v17, v17[0]
    23b8: 8b08010f     	add	x15, x8, x8
    23bc: 927ff8e0     	and	x0, x7, #0xfffffffffffffffe
    23c0: d2800018     	mov	x24, #0
    23c4: 9b077d33     	mul	x19, x9, x7
    23c8: 8b130f93     	add	x19, x28, x19, lsl #3
    23cc: 8b070e75     	add	x21, x19, x7, lsl #3
    23d0: 8b070eb6     	add	x22, x21, x7, lsl #3
    23d4: 8b070ed7     	add	x23, x22, x7, lsl #3
    23d8: 910003f4     	mov	x20, sp
    23dc: b40002c0     	cbz	x0, 0x2434 <_mech_compact_f64_products+0x8b4>
    23e0: d37df300     	lsl	x0, x24, #3
    23e4: 3ce06a74     	ldr	q20, [x19, x0]
    23e8: 3ce06ab5     	ldr	q21, [x21, x0]
    23ec: 3ce06ad2     	ldr	q18, [x22, x0]
    23f0: 3ce06af3     	ldr	q19, [x23, x0]
    23f4: 4ed51a96     	uzp1.2d	v22, v20, v21
    23f8: d37beb19     	lsl	x25, x24, #5
    23fc: 3cb96a96     	str	q22, [x20, x25]
    2400: 4ed55a94     	uzp2.2d	v20, v20, v21
    2404: 91008280     	add	x0, x20, #32
    2408: 3cb96814     	str	q20, [x0, x25]
    240c: 4ed31a54     	uzp1.2d	v20, v18, v19
    2410: 91004280     	add	x0, x20, #16
    2414: 3cb96814     	str	q20, [x0, x25]
    2418: 4ed35a52     	uzp2.2d	v18, v18, v19
    241c: 9100c280     	add	x0, x20, #48
    2420: 3cb96812     	str	q18, [x0, x25]
    2424: 91000b18     	add	x24, x24, #2
    2428: 927ff8e0     	and	x0, x7, #0xfffffffffffffffe
    242c: eb00031f     	cmp	x24, x0
    2430: 54fffd83     	b.lo	0x23e0 <_mech_compact_f64_products+0x860>
    2434: 360001c7     	tbz	w7, #0, 0x246c <_mech_compact_f64_products+0x8ec>
    2438: fc6a7a79     	ldr	d25, [x19, x10, lsl #3]
    243c: fc6a7ab8     	ldr	d24, [x21, x10, lsl #3]
    2440: fc6a7ad7     	ldr	d23, [x22, x10, lsl #3]
    2444: fc6a7af6     	ldr	d22, [x23, x10, lsl #3]
    2448: 4e080735     	dup.2d	v21, v25[0]
    244c: 6e180715     	mov.d	v21[1], v24[0]
    2450: 927ff8e0     	and	x0, x7, #0xfffffffffffffffe
    2454: d37be800     	lsl	x0, x0, #5
    2458: 3ca06a95     	str	q21, [x20, x0]
    245c: 4e0806f7     	dup.2d	v23, v23[0]
    2460: 6e1806d7     	mov.d	v23[1], v22[0]
    2464: 91004297     	add	x23, x20, #16
    2468: 3ca06af7     	str	q23, [x23, x0]
    246c: d2800013     	mov	x19, #0
    2470: 4f00e400     	movi.16b	v0, #0
    2474: cb0c169b     	sub	x27, x20, x12, lsl #5
    2478: 8b071699     	add	x25, x20, x7, lsl #5
    247c: 927ef4c0     	and	x0, x6, #0xfffffffffffffffc
    2480: 927f00da     	and	x26, x6, #0x2
    2484: cb1a041a     	sub	x26, x0, x26, lsl #1
    2488: b2407fe0     	mov	x0, #4294967295
    248c: eb00019f     	cmp	x12, x0
    2490: 54000149     	b.ls	0x24b8 <_mech_compact_f64_products+0x938>
    2494: 4ea01c01     	mov.16b	v1, v0
    2498: 4ea01c02     	mov.16b	v2, v0
    249c: 4ea01c12     	mov.16b	v18, v0
    24a0: 4ea01c14     	mov.16b	v20, v0
    24a4: 4ea01c15     	mov.16b	v21, v0
    24a8: 4ea01c17     	mov.16b	v23, v0
    24ac: 4ea01c1a     	mov.16b	v26, v0
    24b0: 4ea01c1d     	mov.16b	v29, v0
    24b4: 140003ea     	b	0x345c <_mech_compact_f64_products+0x18dc>
    24b8: d37df260     	lsl	x0, x19, #3
    24bc: 8b130c74     	add	x20, x3, x19, lsl #3
    24c0: 7100819f     	cmp	w12, #32
    24c4: 540004c2     	b.hs	0x255c <_mech_compact_f64_products+0x9dc>
    24c8: 9a8c23f5     	csel	x21, xzr, x12, hs
    24cc: 10000096     	adr	x22, #16
    24d0: b8b55ad5     	ldrsw	x21, [x22, w21, uxtw #2]
    24d4: 8b1502d6     	add	x22, x22, x21
    24d8: d61f02c0     	br	x22
    24dc: 00000500     	udf	#1280
    24e0: 000000a4     	udf	#164
    24e4: 000000c8     	udf	#200
    24e8: 000000ec     	udf	#236
    24ec: 00000110     	udf	#272
    24f0: 00000134     	udf	#308
    24f4: 00000158     	udf	#344
    24f8: 0000017c     	udf	#380
    24fc: 000001a0     	udf	#416
    2500: 000001c4     	udf	#452
    2504: 000001e8     	udf	#488
    2508: 0000020c     	udf	#524
    250c: 00000230     	udf	#560
    2510: 00000254     	udf	#596
    2514: 00000278     	udf	#632
    2518: 0000029c     	udf	#668
    251c: 000002c0     	udf	#704
    2520: 000002e4     	udf	#740
    2524: 00000308     	udf	#776
    2528: 0000032c     	udf	#812
    252c: 00000350     	udf	#848
    2530: 00000374     	udf	#884
    2534: 00000398     	udf	#920
    2538: 000003bc     	udf	#956
    253c: 000003e0     	udf	#992
    2540: 00000404     	udf	#1028
    2544: 00000428     	udf	#1064
    2548: 0000044c     	udf	#1100
    254c: 00000470     	udf	#1136
    2550: 00000494     	udf	#1172
    2554: 000004b8     	udf	#1208
    2558: 000004dc     	udf	#1244
    255c: 4ea01c01     	mov.16b	v1, v0
    2560: 4ea01c02     	mov.16b	v2, v0
    2564: 4ea01c12     	mov.16b	v18, v0
    2568: 4ea01c14     	mov.16b	v20, v0
    256c: 4ea01c15     	mov.16b	v21, v0
    2570: 4ea01c17     	mov.16b	v23, v0
    2574: 4ea01c1a     	mov.16b	v26, v0
    2578: 4ea01c1d     	mov.16b	v29, v0
    257c: 140003b8     	b	0x345c <_mech_compact_f64_products+0x18dc>
    2580: 4ea01c01     	mov.16b	v1, v0
    2584: 4ea01c03     	mov.16b	v3, v0
    2588: 4ea01c06     	mov.16b	v6, v0
    258c: 4ea01c12     	mov.16b	v18, v0
    2590: 4ea01c13     	mov.16b	v19, v0
    2594: 4ea01c14     	mov.16b	v20, v0
    2598: 4ea01c15     	mov.16b	v21, v0
    259c: 4ea01c16     	mov.16b	v22, v0
    25a0: 14000125     	b	0x2a34 <_mech_compact_f64_products+0xeb4>
    25a4: 4ea01c02     	mov.16b	v2, v0
    25a8: 4ea01c03     	mov.16b	v3, v0
    25ac: 4ea01c04     	mov.16b	v4, v0
    25b0: 4ea01c05     	mov.16b	v5, v0
    25b4: 4ea01c06     	mov.16b	v6, v0
    25b8: 4ea01c07     	mov.16b	v7, v0
    25bc: 4ea01c12     	mov.16b	v18, v0
    25c0: 4ea01c1f     	mov.16b	v31, v0
    25c4: 14000131     	b	0x2a88 <_mech_compact_f64_products+0xf08>
    25c8: 4ea01c01     	mov.16b	v1, v0
    25cc: 4ea01c02     	mov.16b	v2, v0
    25d0: 4ea01c05     	mov.16b	v5, v0
    25d4: 4ea01c12     	mov.16b	v18, v0
    25d8: 4ea01c13     	mov.16b	v19, v0
    25dc: 4ea01c14     	mov.16b	v20, v0
    25e0: 4ea01c15     	mov.16b	v21, v0
    25e4: 4ea01c16     	mov.16b	v22, v0
    25e8: 1400013d     	b	0x2adc <_mech_compact_f64_products+0xf5c>
    25ec: 4ea01c01     	mov.16b	v1, v0
    25f0: 4ea01c03     	mov.16b	v3, v0
    25f4: 4ea01c04     	mov.16b	v4, v0
    25f8: 4ea01c05     	mov.16b	v5, v0
    25fc: 4ea01c06     	mov.16b	v6, v0
    2600: 4ea01c07     	mov.16b	v7, v0
    2604: 4ea01c12     	mov.16b	v18, v0
    2608: 4ea01c1e     	mov.16b	v30, v0
    260c: 14000149     	b	0x2b30 <_mech_compact_f64_products+0xfb0>
    2610: 4ea01c01     	mov.16b	v1, v0
    2614: 4ea01c02     	mov.16b	v2, v0
    2618: 4ea01c04     	mov.16b	v4, v0
    261c: 4ea01c07     	mov.16b	v7, v0
    2620: 4ea01c12     	mov.16b	v18, v0
    2624: 4ea01c13     	mov.16b	v19, v0
    2628: 4ea01c14     	mov.16b	v20, v0
    262c: 4ea01c15     	mov.16b	v21, v0
    2630: 14000155     	b	0x2b84 <_mech_compact_f64_products+0x1004>
    2634: 4ea01c01     	mov.16b	v1, v0
    2638: 4ea01c03     	mov.16b	v3, v0
    263c: 4ea01c04     	mov.16b	v4, v0
    2640: 4ea01c05     	mov.16b	v5, v0
    2644: 4ea01c06     	mov.16b	v6, v0
    2648: 4ea01c07     	mov.16b	v7, v0
    264c: 4ea01c12     	mov.16b	v18, v0
    2650: 4ea01c1d     	mov.16b	v29, v0
    2654: 14000161     	b	0x2bd8 <_mech_compact_f64_products+0x1058>
    2658: 4ea01c01     	mov.16b	v1, v0
    265c: 4ea01c02     	mov.16b	v2, v0
    2660: 4ea01c03     	mov.16b	v3, v0
    2664: 4ea01c06     	mov.16b	v6, v0
    2668: 4ea01c12     	mov.16b	v18, v0
    266c: 4ea01c13     	mov.16b	v19, v0
    2670: 4ea01c14     	mov.16b	v20, v0
    2674: 4ea01c15     	mov.16b	v21, v0
    2678: 1400016d     	b	0x2c2c <_mech_compact_f64_products+0x10ac>
    267c: 4ea01c02     	mov.16b	v2, v0
    2680: 4ea01c04     	mov.16b	v4, v0
    2684: 4ea01c05     	mov.16b	v5, v0
    2688: 4ea01c06     	mov.16b	v6, v0
    268c: 4ea01c07     	mov.16b	v7, v0
    2690: 4ea01c12     	mov.16b	v18, v0
    2694: 4ea01c1c     	mov.16b	v28, v0
    2698: 4ea01c1f     	mov.16b	v31, v0
    269c: 14000179     	b	0x2c80 <_mech_compact_f64_products+0x1100>
    26a0: 4ea01c01     	mov.16b	v1, v0
    26a4: 4ea01c02     	mov.16b	v2, v0
    26a8: 4ea01c03     	mov.16b	v3, v0
    26ac: 4ea01c05     	mov.16b	v5, v0
    26b0: 4ea01c12     	mov.16b	v18, v0
    26b4: 4ea01c13     	mov.16b	v19, v0
    26b8: 4ea01c14     	mov.16b	v20, v0
    26bc: 4ea01c15     	mov.16b	v21, v0
    26c0: 14000185     	b	0x2cd4 <_mech_compact_f64_products+0x1154>
    26c4: 4ea01c01     	mov.16b	v1, v0
    26c8: 4ea01c04     	mov.16b	v4, v0
    26cc: 4ea01c05     	mov.16b	v5, v0
    26d0: 4ea01c06     	mov.16b	v6, v0
    26d4: 4ea01c07     	mov.16b	v7, v0
    26d8: 4ea01c12     	mov.16b	v18, v0
    26dc: 4ea01c1b     	mov.16b	v27, v0
    26e0: 4ea01c1e     	mov.16b	v30, v0
    26e4: 14000191     	b	0x2d28 <_mech_compact_f64_products+0x11a8>
    26e8: 4ea01c01     	mov.16b	v1, v0
    26ec: 4ea01c02     	mov.16b	v2, v0
    26f0: 4ea01c03     	mov.16b	v3, v0
    26f4: 4ea01c04     	mov.16b	v4, v0
    26f8: 4ea01c07     	mov.16b	v7, v0
    26fc: 4ea01c12     	mov.16b	v18, v0
    2700: 4ea01c13     	mov.16b	v19, v0
    2704: 4ea01c14     	mov.16b	v20, v0
    2708: 1400019d     	b	0x2d7c <_mech_compact_f64_products+0x11fc>
    270c: 4ea01c01     	mov.16b	v1, v0
    2710: 4ea01c03     	mov.16b	v3, v0
    2714: 4ea01c05     	mov.16b	v5, v0
    2718: 4ea01c06     	mov.16b	v6, v0
    271c: 4ea01c07     	mov.16b	v7, v0
    2720: 4ea01c12     	mov.16b	v18, v0
    2724: 4ea01c1a     	mov.16b	v26, v0
    2728: 4ea01c1d     	mov.16b	v29, v0
    272c: 140001a9     	b	0x2dd0 <_mech_compact_f64_products+0x1250>
    2730: 4ea01c01     	mov.16b	v1, v0
    2734: 4ea01c02     	mov.16b	v2, v0
    2738: 4ea01c03     	mov.16b	v3, v0
    273c: 4ea01c04     	mov.16b	v4, v0
    2740: 4ea01c06     	mov.16b	v6, v0
    2744: 4ea01c12     	mov.16b	v18, v0
    2748: 4ea01c13     	mov.16b	v19, v0
    274c: 4ea01c14     	mov.16b	v20, v0
    2750: 140001b5     	b	0x2e24 <_mech_compact_f64_products+0x12a4>
    2754: 4ea01c02     	mov.16b	v2, v0
    2758: 4ea01c05     	mov.16b	v5, v0
    275c: 4ea01c06     	mov.16b	v6, v0
    2760: 4ea01c07     	mov.16b	v7, v0
    2764: 4ea01c12     	mov.16b	v18, v0
    2768: 4ea01c19     	mov.16b	v25, v0
    276c: 4ea01c1c     	mov.16b	v28, v0
    2770: 4ea01c1f     	mov.16b	v31, v0
    2774: 140001c1     	b	0x2e78 <_mech_compact_f64_products+0x12f8>
    2778: 4ea01c01     	mov.16b	v1, v0
    277c: 4ea01c02     	mov.16b	v2, v0
    2780: 4ea01c03     	mov.16b	v3, v0
    2784: 4ea01c04     	mov.16b	v4, v0
    2788: 4ea01c05     	mov.16b	v5, v0
    278c: 4ea01c12     	mov.16b	v18, v0
    2790: 4ea01c13     	mov.16b	v19, v0
    2794: 4ea01c14     	mov.16b	v20, v0
    2798: 140001cd     	b	0x2ecc <_mech_compact_f64_products+0x134c>
    279c: 4ea01c01     	mov.16b	v1, v0
    27a0: 4ea01c04     	mov.16b	v4, v0
    27a4: 4ea01c06     	mov.16b	v6, v0
    27a8: 4ea01c07     	mov.16b	v7, v0
    27ac: 4ea01c12     	mov.16b	v18, v0
    27b0: 4ea01c18     	mov.16b	v24, v0
    27b4: 4ea01c1b     	mov.16b	v27, v0
    27b8: 4ea01c1e     	mov.16b	v30, v0
    27bc: 140001d9     	b	0x2f20 <_mech_compact_f64_products+0x13a0>
    27c0: 4ea01c01     	mov.16b	v1, v0
    27c4: 4ea01c02     	mov.16b	v2, v0
    27c8: 4ea01c03     	mov.16b	v3, v0
    27cc: 4ea01c04     	mov.16b	v4, v0
    27d0: 4ea01c05     	mov.16b	v5, v0
    27d4: 4ea01c07     	mov.16b	v7, v0
    27d8: 4ea01c12     	mov.16b	v18, v0
    27dc: 4ea01c13     	mov.16b	v19, v0
    27e0: 140001e5     	b	0x2f74 <_mech_compact_f64_products+0x13f4>
    27e4: 4ea01c01     	mov.16b	v1, v0
    27e8: 4ea01c03     	mov.16b	v3, v0
    27ec: 4ea01c06     	mov.16b	v6, v0
    27f0: 4ea01c07     	mov.16b	v7, v0
    27f4: 4ea01c12     	mov.16b	v18, v0
    27f8: 4ea01c17     	mov.16b	v23, v0
    27fc: 4ea01c1a     	mov.16b	v26, v0
    2800: 4ea01c1d     	mov.16b	v29, v0
    2804: 140001f1     	b	0x2fc8 <_mech_compact_f64_products+0x1448>
    2808: 4ea01c01     	mov.16b	v1, v0
    280c: 4ea01c02     	mov.16b	v2, v0
    2810: 4ea01c03     	mov.16b	v3, v0
    2814: 4ea01c04     	mov.16b	v4, v0
    2818: 4ea01c05     	mov.16b	v5, v0
    281c: 4ea01c06     	mov.16b	v6, v0
    2820: 4ea01c12     	mov.16b	v18, v0
    2824: 4ea01c13     	mov.16b	v19, v0
    2828: 140001fd     	b	0x301c <_mech_compact_f64_products+0x149c>
    282c: 4ea01c02     	mov.16b	v2, v0
    2830: 4ea01c05     	mov.16b	v5, v0
    2834: 4ea01c07     	mov.16b	v7, v0
    2838: 4ea01c12     	mov.16b	v18, v0
    283c: 4ea01c16     	mov.16b	v22, v0
    2840: 4ea01c19     	mov.16b	v25, v0
    2844: 4ea01c1c     	mov.16b	v28, v0
    2848: 4ea01c1f     	mov.16b	v31, v0
    284c: 14000209     	b	0x3070 <_mech_compact_f64_products+0x14f0>
    2850: 4ea01c01     	mov.16b	v1, v0
    2854: 4ea01c02     	mov.16b	v2, v0
    2858: 4ea01c03     	mov.16b	v3, v0
    285c: 4ea01c04     	mov.16b	v4, v0
    2860: 4ea01c05     	mov.16b	v5, v0
    2864: 4ea01c06     	mov.16b	v6, v0
    2868: 4ea01c12     	mov.16b	v18, v0
    286c: 4ea01c13     	mov.16b	v19, v0
    2870: 14000215     	b	0x30c4 <_mech_compact_f64_products+0x1544>
    2874: 4ea01c01     	mov.16b	v1, v0
    2878: 4ea01c04     	mov.16b	v4, v0
    287c: 4ea01c07     	mov.16b	v7, v0
    2880: 4ea01c12     	mov.16b	v18, v0
    2884: 4ea01c15     	mov.16b	v21, v0
    2888: 4ea01c18     	mov.16b	v24, v0
    288c: 4ea01c1b     	mov.16b	v27, v0
    2890: 4ea01c1e     	mov.16b	v30, v0
    2894: 14000221     	b	0x3118 <_mech_compact_f64_products+0x1598>
    2898: 4ea01c01     	mov.16b	v1, v0
    289c: 4ea01c02     	mov.16b	v2, v0
    28a0: 4ea01c03     	mov.16b	v3, v0
    28a4: 4ea01c04     	mov.16b	v4, v0
    28a8: 4ea01c05     	mov.16b	v5, v0
    28ac: 4ea01c06     	mov.16b	v6, v0
    28b0: 4ea01c07     	mov.16b	v7, v0
    28b4: 4ea01c12     	mov.16b	v18, v0
    28b8: 1400022d     	b	0x316c <_mech_compact_f64_products+0x15ec>
    28bc: 4ea01c01     	mov.16b	v1, v0
    28c0: 4ea01c03     	mov.16b	v3, v0
    28c4: 4ea01c06     	mov.16b	v6, v0
    28c8: 4ea01c12     	mov.16b	v18, v0
    28cc: 4ea01c14     	mov.16b	v20, v0
    28d0: 4ea01c17     	mov.16b	v23, v0
    28d4: 4ea01c1a     	mov.16b	v26, v0
    28d8: 4ea01c1d     	mov.16b	v29, v0
    28dc: 14000239     	b	0x31c0 <_mech_compact_f64_products+0x1640>
    28e0: 4ea01c01     	mov.16b	v1, v0
    28e4: 4ea01c02     	mov.16b	v2, v0
    28e8: 4ea01c03     	mov.16b	v3, v0
    28ec: 4ea01c04     	mov.16b	v4, v0
    28f0: 4ea01c05     	mov.16b	v5, v0
    28f4: 4ea01c06     	mov.16b	v6, v0
    28f8: 4ea01c07     	mov.16b	v7, v0
    28fc: 4ea01c12     	mov.16b	v18, v0
    2900: 14000245     	b	0x3214 <_mech_compact_f64_products+0x1694>
    2904: 4ea01c02     	mov.16b	v2, v0
    2908: 4ea01c05     	mov.16b	v5, v0
    290c: 4ea01c12     	mov.16b	v18, v0
    2910: 4ea01c13     	mov.16b	v19, v0
    2914: 4ea01c16     	mov.16b	v22, v0
    2918: 4ea01c19     	mov.16b	v25, v0
    291c: 4ea01c1c     	mov.16b	v28, v0
    2920: 4ea01c1f     	mov.16b	v31, v0
    2924: 14000251     	b	0x3268 <_mech_compact_f64_products+0x16e8>
    2928: 4ea01c01     	mov.16b	v1, v0
    292c: 4ea01c02     	mov.16b	v2, v0
    2930: 4ea01c03     	mov.16b	v3, v0
    2934: 4ea01c04     	mov.16b	v4, v0
    2938: 4ea01c05     	mov.16b	v5, v0
    293c: 4ea01c06     	mov.16b	v6, v0
    2940: 4ea01c07     	mov.16b	v7, v0
    2944: 4ea01c13     	mov.16b	v19, v0
    2948: 1400025d     	b	0x32bc <_mech_compact_f64_products+0x173c>
    294c: 4ea01c01     	mov.16b	v1, v0
    2950: 4ea01c04     	mov.16b	v4, v0
    2954: 4ea01c07     	mov.16b	v7, v0
    2958: 4ea01c12     	mov.16b	v18, v0
    295c: 4ea01c15     	mov.16b	v21, v0
    2960: 4ea01c18     	mov.16b	v24, v0
    2964: 4ea01c1b     	mov.16b	v27, v0
    2968: 4ea01c1e     	mov.16b	v30, v0
    296c: 14000269     	b	0x3310 <_mech_compact_f64_products+0x1790>
    2970: 4ea01c01     	mov.16b	v1, v0
    2974: 4ea01c02     	mov.16b	v2, v0
    2978: 4ea01c03     	mov.16b	v3, v0
    297c: 4ea01c04     	mov.16b	v4, v0
    2980: 4ea01c05     	mov.16b	v5, v0
    2984: 4ea01c06     	mov.16b	v6, v0
    2988: 4ea01c07     	mov.16b	v7, v0
    298c: 4ea01c12     	mov.16b	v18, v0
    2990: 14000275     	b	0x3364 <_mech_compact_f64_products+0x17e4>
    2994: 4ea01c03     	mov.16b	v3, v0
    2998: 4ea01c04     	mov.16b	v4, v0
    299c: 4ea01c05     	mov.16b	v5, v0
    29a0: 4ea01c12     	mov.16b	v18, v0
    29a4: 4ea01c14     	mov.16b	v20, v0
    29a8: 4ea01c17     	mov.16b	v23, v0
    29ac: 4ea01c1a     	mov.16b	v26, v0
    29b0: 4ea01c1d     	mov.16b	v29, v0
    29b4: 14000281     	b	0x33b8 <_mech_compact_f64_products+0x1838>
    29b8: 4ea01c01     	mov.16b	v1, v0
    29bc: 4ea01c02     	mov.16b	v2, v0
    29c0: 4ea01c03     	mov.16b	v3, v0
    29c4: 4ea01c05     	mov.16b	v5, v0
    29c8: 4ea01c06     	mov.16b	v6, v0
    29cc: 4ea01c07     	mov.16b	v7, v0
    29d0: 4ea01c12     	mov.16b	v18, v0
    29d4: 4ea01c13     	mov.16b	v19, v0
    29d8: 1400028d     	b	0x340c <_mech_compact_f64_products+0x188c>
    29dc: 3dc00364     	ldr	q4, [x27]
    29e0: 3dc00762     	ldr	q2, [x27, #16]
    29e4: 3ce06867     	ldr	q7, [x3, x0]
    29e8: 91004075     	add	x21, x3, #16
    29ec: 3ce06aa5     	ldr	q5, [x21, x0]
    29f0: 8b060e94     	add	x20, x20, x6, lsl #3
    29f4: 4fc79081     	fmul.2d	v1, v4, v7[0]
    29f8: 4e61d401     	fadd.2d	v1, v0, v1
    29fc: 4fc79043     	fmul.2d	v3, v2, v7[0]
    2a00: 4e63d403     	fadd.2d	v3, v0, v3
    2a04: 4fc79886     	fmul.2d	v6, v4, v7[1]
    2a08: 4e66d406     	fadd.2d	v6, v0, v6
    2a0c: 4fc79847     	fmul.2d	v7, v2, v7[1]
    2a10: 4e67d412     	fadd.2d	v18, v0, v7
    2a14: 4fc59087     	fmul.2d	v7, v4, v5[0]
    2a18: 4e67d416     	fadd.2d	v22, v0, v7
    2a1c: 4fc59047     	fmul.2d	v7, v2, v5[0]
    2a20: 4e67d414     	fadd.2d	v20, v0, v7
    2a24: 4fc59884     	fmul.2d	v4, v4, v5[1]
    2a28: 4e64d413     	fadd.2d	v19, v0, v4
    2a2c: 4fc59842     	fmul.2d	v2, v2, v5[1]
    2a30: 4e62d415     	fadd.2d	v21, v0, v2
    2a34: 3dc00b64     	ldr	q4, [x27, #32]
    2a38: 3dc00f77     	ldr	q23, [x27, #48]
    2a3c: 3dc00287     	ldr	q7, [x20]
    2a40: 3dc00698     	ldr	q24, [x20, #16]
    2a44: 8b060e94     	add	x20, x20, x6, lsl #3
    2a48: 4fc79082     	fmul.2d	v2, v4, v7[0]
    2a4c: 4e62d43f     	fadd.2d	v31, v1, v2
    2a50: 4fc792e1     	fmul.2d	v1, v23, v7[0]
    2a54: 4e61d462     	fadd.2d	v2, v3, v1
    2a58: 4fc79881     	fmul.2d	v1, v4, v7[1]
    2a5c: 4e61d4c5     	fadd.2d	v5, v6, v1
    2a60: 4fc79ae1     	fmul.2d	v1, v23, v7[1]
    2a64: 4e61d652     	fadd.2d	v18, v18, v1
    2a68: 4fd89081     	fmul.2d	v1, v4, v24[0]
    2a6c: 4e61d6c7     	fadd.2d	v7, v22, v1
    2a70: 4fd892e1     	fmul.2d	v1, v23, v24[0]
    2a74: 4e61d686     	fadd.2d	v6, v20, v1
    2a78: 4fd89881     	fmul.2d	v1, v4, v24[1]
    2a7c: 4e61d664     	fadd.2d	v4, v19, v1
    2a80: 4fd89ae1     	fmul.2d	v1, v23, v24[1]
    2a84: 4e61d6a3     	fadd.2d	v3, v21, v1
    2a88: 3dc01373     	ldr	q19, [x27, #64]
    2a8c: 3dc01774     	ldr	q20, [x27, #80]
    2a90: 3dc00295     	ldr	q21, [x20]
    2a94: 3dc00697     	ldr	q23, [x20, #16]
    2a98: 8b060e94     	add	x20, x20, x6, lsl #3
    2a9c: 4fd59261     	fmul.2d	v1, v19, v21[0]
    2aa0: 4e61d7e1     	fadd.2d	v1, v31, v1
    2aa4: 4fd59296     	fmul.2d	v22, v20, v21[0]
    2aa8: 4e76d442     	fadd.2d	v2, v2, v22
    2aac: 4fd59a76     	fmul.2d	v22, v19, v21[1]
    2ab0: 4e76d4a5     	fadd.2d	v5, v5, v22
    2ab4: 4fd59a95     	fmul.2d	v21, v20, v21[1]
    2ab8: 4e75d656     	fadd.2d	v22, v18, v21
    2abc: 4fd79272     	fmul.2d	v18, v19, v23[0]
    2ac0: 4e72d4f2     	fadd.2d	v18, v7, v18
    2ac4: 4fd79287     	fmul.2d	v7, v20, v23[0]
    2ac8: 4e67d4d5     	fadd.2d	v21, v6, v7
    2acc: 4fd79a66     	fmul.2d	v6, v19, v23[1]
    2ad0: 4e66d493     	fadd.2d	v19, v4, v6
    2ad4: 4fd79a84     	fmul.2d	v4, v20, v23[1]
    2ad8: 4e64d474     	fadd.2d	v20, v3, v4
    2adc: 3dc01b77     	ldr	q23, [x27, #96]
    2ae0: 3dc01f63     	ldr	q3, [x27, #112]
    2ae4: 3dc00286     	ldr	q6, [x20]
    2ae8: 3dc00698     	ldr	q24, [x20, #16]
    2aec: 8b060e94     	add	x20, x20, x6, lsl #3
    2af0: 4fc692e4     	fmul.2d	v4, v23, v6[0]
    2af4: 4e64d43e     	fadd.2d	v30, v1, v4
    2af8: 4fc69064     	fmul.2d	v4, v3, v6[0]
    2afc: 4e64d441     	fadd.2d	v1, v2, v4
    2b00: 4fc69ae2     	fmul.2d	v2, v23, v6[1]
    2b04: 4e62d4a4     	fadd.2d	v4, v5, v2
    2b08: 4fc69862     	fmul.2d	v2, v3, v6[1]
    2b0c: 4e62d6c7     	fadd.2d	v7, v22, v2
    2b10: 4fd892e2     	fmul.2d	v2, v23, v24[0]
    2b14: 4e62d652     	fadd.2d	v18, v18, v2
    2b18: 4fd89062     	fmul.2d	v2, v3, v24[0]
    2b1c: 4e62d6a6     	fadd.2d	v6, v21, v2
    2b20: 4fd89ae2     	fmul.2d	v2, v23, v24[1]
    2b24: 4e62d665     	fadd.2d	v5, v19, v2
    2b28: 4fd89862     	fmul.2d	v2, v3, v24[1]
    2b2c: 4e62d683     	fadd.2d	v3, v20, v2
    2b30: 3dc02374     	ldr	q20, [x27, #128]
    2b34: 3dc02773     	ldr	q19, [x27, #144]
    2b38: 3dc00295     	ldr	q21, [x20]
    2b3c: 3dc00696     	ldr	q22, [x20, #16]
    2b40: 8b060e94     	add	x20, x20, x6, lsl #3
    2b44: 4fd59297     	fmul.2d	v23, v20, v21[0]
    2b48: 4e77d7c2     	fadd.2d	v2, v30, v23
    2b4c: 4fd59277     	fmul.2d	v23, v19, v21[0]
    2b50: 4e77d421     	fadd.2d	v1, v1, v23
    2b54: 4fd59a97     	fmul.2d	v23, v20, v21[1]
    2b58: 4e77d484     	fadd.2d	v4, v4, v23
    2b5c: 4fd59a75     	fmul.2d	v21, v19, v21[1]
    2b60: 4e75d4e7     	fadd.2d	v7, v7, v21
    2b64: 4fd69295     	fmul.2d	v21, v20, v22[0]
    2b68: 4e75d652     	fadd.2d	v18, v18, v21
    2b6c: 4fd69275     	fmul.2d	v21, v19, v22[0]
    2b70: 4e75d4d5     	fadd.2d	v21, v6, v21
    2b74: 4fd69a86     	fmul.2d	v6, v20, v22[1]
    2b78: 4e66d4b4     	fadd.2d	v20, v5, v6
    2b7c: 4fd69a65     	fmul.2d	v5, v19, v22[1]
    2b80: 4e65d473     	fadd.2d	v19, v3, v5
    2b84: 3dc02b65     	ldr	q5, [x27, #160]
    2b88: 3dc02f76     	ldr	q22, [x27, #176]
    2b8c: 3dc00286     	ldr	q6, [x20]
    2b90: 3dc00697     	ldr	q23, [x20, #16]
    2b94: 8b060e94     	add	x20, x20, x6, lsl #3
    2b98: 4fc690b8     	fmul.2d	v24, v5, v6[0]
    2b9c: 4e78d45d     	fadd.2d	v29, v2, v24
    2ba0: 4fc692d8     	fmul.2d	v24, v22, v6[0]
    2ba4: 4e78d421     	fadd.2d	v1, v1, v24
    2ba8: 4fc698b8     	fmul.2d	v24, v5, v6[1]
    2bac: 4e78d483     	fadd.2d	v3, v4, v24
    2bb0: 4fc69ac4     	fmul.2d	v4, v22, v6[1]
    2bb4: 4e64d4e6     	fadd.2d	v6, v7, v4
    2bb8: 4fd790a4     	fmul.2d	v4, v5, v23[0]
    2bbc: 4e64d652     	fadd.2d	v18, v18, v4
    2bc0: 4fd792c4     	fmul.2d	v4, v22, v23[0]
    2bc4: 4e64d6a7     	fadd.2d	v7, v21, v4
    2bc8: 4fd798a4     	fmul.2d	v4, v5, v23[1]
    2bcc: 4e64d685     	fadd.2d	v5, v20, v4
    2bd0: 4fd79ac4     	fmul.2d	v4, v22, v23[1]
    2bd4: 4e64d664     	fadd.2d	v4, v19, v4
    2bd8: 3dc03374     	ldr	q20, [x27, #192]
    2bdc: 3dc03773     	ldr	q19, [x27, #208]
    2be0: 3dc00295     	ldr	q21, [x20]
    2be4: 3dc00696     	ldr	q22, [x20, #16]
    2be8: 8b060e94     	add	x20, x20, x6, lsl #3
    2bec: 4fd59297     	fmul.2d	v23, v20, v21[0]
    2bf0: 4e77d7a2     	fadd.2d	v2, v29, v23
    2bf4: 4fd59277     	fmul.2d	v23, v19, v21[0]
    2bf8: 4e77d421     	fadd.2d	v1, v1, v23
    2bfc: 4fd59a97     	fmul.2d	v23, v20, v21[1]
    2c00: 4e77d463     	fadd.2d	v3, v3, v23
    2c04: 4fd59a75     	fmul.2d	v21, v19, v21[1]
    2c08: 4e75d4c6     	fadd.2d	v6, v6, v21
    2c0c: 4fd69295     	fmul.2d	v21, v20, v22[0]
    2c10: 4e75d652     	fadd.2d	v18, v18, v21
    2c14: 4fd69275     	fmul.2d	v21, v19, v22[0]
    2c18: 4e75d4f5     	fadd.2d	v21, v7, v21
    2c1c: 4fd69a87     	fmul.2d	v7, v20, v22[1]
    2c20: 4e67d4b4     	fadd.2d	v20, v5, v7
    2c24: 4fd69a65     	fmul.2d	v5, v19, v22[1]
    2c28: 4e65d493     	fadd.2d	v19, v4, v5
    2c2c: 3dc03b77     	ldr	q23, [x27, #224]
    2c30: 3dc03f76     	ldr	q22, [x27, #240]
    2c34: 3dc00287     	ldr	q7, [x20]
    2c38: 3dc00698     	ldr	q24, [x20, #16]
    2c3c: 8b060e94     	add	x20, x20, x6, lsl #3
    2c40: 4fc792f9     	fmul.2d	v25, v23, v7[0]
    2c44: 4e79d45c     	fadd.2d	v28, v2, v25
    2c48: 4fc792d9     	fmul.2d	v25, v22, v7[0]
    2c4c: 4e79d43f     	fadd.2d	v31, v1, v25
    2c50: 4fc79af9     	fmul.2d	v25, v23, v7[1]
    2c54: 4e79d462     	fadd.2d	v2, v3, v25
    2c58: 4fc79ac7     	fmul.2d	v7, v22, v7[1]
    2c5c: 4e67d4c5     	fadd.2d	v5, v6, v7
    2c60: 4fd892e6     	fmul.2d	v6, v23, v24[0]
    2c64: 4e66d652     	fadd.2d	v18, v18, v6
    2c68: 4fd892c6     	fmul.2d	v6, v22, v24[0]
    2c6c: 4e66d6a7     	fadd.2d	v7, v21, v6
    2c70: 4fd89ae6     	fmul.2d	v6, v23, v24[1]
    2c74: 4e66d686     	fadd.2d	v6, v20, v6
    2c78: 4fd89ad4     	fmul.2d	v20, v22, v24[1]
    2c7c: 4e74d664     	fadd.2d	v4, v19, v20
    2c80: 3dc04374     	ldr	q20, [x27, #256]
    2c84: 3dc04773     	ldr	q19, [x27, #272]
    2c88: 3dc00295     	ldr	q21, [x20]
    2c8c: 3dc00696     	ldr	q22, [x20, #16]
    2c90: 8b060e94     	add	x20, x20, x6, lsl #3
    2c94: 4fd59297     	fmul.2d	v23, v20, v21[0]
    2c98: 4e77d783     	fadd.2d	v3, v28, v23
    2c9c: 4fd59277     	fmul.2d	v23, v19, v21[0]
    2ca0: 4e77d7e1     	fadd.2d	v1, v31, v23
    2ca4: 4fd59a97     	fmul.2d	v23, v20, v21[1]
    2ca8: 4e77d442     	fadd.2d	v2, v2, v23
    2cac: 4fd59a75     	fmul.2d	v21, v19, v21[1]
    2cb0: 4e75d4a5     	fadd.2d	v5, v5, v21
    2cb4: 4fd69295     	fmul.2d	v21, v20, v22[0]
    2cb8: 4e75d655     	fadd.2d	v21, v18, v21
    2cbc: 4fd69272     	fmul.2d	v18, v19, v22[0]
    2cc0: 4e72d4f2     	fadd.2d	v18, v7, v18
    2cc4: 4fd69a87     	fmul.2d	v7, v20, v22[1]
    2cc8: 4e67d4d4     	fadd.2d	v20, v6, v7
    2ccc: 4fd69a67     	fmul.2d	v7, v19, v22[1]
    2cd0: 4e67d493     	fadd.2d	v19, v4, v7
    2cd4: 3dc04b77     	ldr	q23, [x27, #288]
    2cd8: 3dc04f76     	ldr	q22, [x27, #304]
    2cdc: 3dc00299     	ldr	q25, [x20]
    2ce0: 3dc00698     	ldr	q24, [x20, #16]
    2ce4: 8b060e94     	add	x20, x20, x6, lsl #3
    2ce8: 4fd992fa     	fmul.2d	v26, v23, v25[0]
    2cec: 4e7ad47b     	fadd.2d	v27, v3, v26
    2cf0: 4fd992da     	fmul.2d	v26, v22, v25[0]
    2cf4: 4e7ad43e     	fadd.2d	v30, v1, v26
    2cf8: 4fd99afa     	fmul.2d	v26, v23, v25[1]
    2cfc: 4e7ad441     	fadd.2d	v1, v2, v26
    2d00: 4fd99ad9     	fmul.2d	v25, v22, v25[1]
    2d04: 4e79d4a4     	fadd.2d	v4, v5, v25
    2d08: 4fd892f9     	fmul.2d	v25, v23, v24[0]
    2d0c: 4e79d6a7     	fadd.2d	v7, v21, v25
    2d10: 4fd892d5     	fmul.2d	v21, v22, v24[0]
    2d14: 4e75d652     	fadd.2d	v18, v18, v21
    2d18: 4fd89af5     	fmul.2d	v21, v23, v24[1]
    2d1c: 4e75d686     	fadd.2d	v6, v20, v21
    2d20: 4fd89ad4     	fmul.2d	v20, v22, v24[1]
    2d24: 4e74d665     	fadd.2d	v5, v19, v20
    2d28: 3dc05374     	ldr	q20, [x27, #320]
    2d2c: 3dc05773     	ldr	q19, [x27, #336]
    2d30: 3dc00296     	ldr	q22, [x20]
    2d34: 3dc00695     	ldr	q21, [x20, #16]
    2d38: 8b060e94     	add	x20, x20, x6, lsl #3
    2d3c: 4fd69297     	fmul.2d	v23, v20, v22[0]
    2d40: 4e77d763     	fadd.2d	v3, v27, v23
    2d44: 4fd69277     	fmul.2d	v23, v19, v22[0]
    2d48: 4e77d7c2     	fadd.2d	v2, v30, v23
    2d4c: 4fd69a97     	fmul.2d	v23, v20, v22[1]
    2d50: 4e77d421     	fadd.2d	v1, v1, v23
    2d54: 4fd69a76     	fmul.2d	v22, v19, v22[1]
    2d58: 4e76d484     	fadd.2d	v4, v4, v22
    2d5c: 4fd59296     	fmul.2d	v22, v20, v21[0]
    2d60: 4e76d4e7     	fadd.2d	v7, v7, v22
    2d64: 4fd59276     	fmul.2d	v22, v19, v21[0]
    2d68: 4e76d652     	fadd.2d	v18, v18, v22
    2d6c: 4fd59a94     	fmul.2d	v20, v20, v21[1]
    2d70: 4e74d4d4     	fadd.2d	v20, v6, v20
    2d74: 4fd59a73     	fmul.2d	v19, v19, v21[1]
    2d78: 4e73d4b3     	fadd.2d	v19, v5, v19
    2d7c: 3dc05b76     	ldr	q22, [x27, #352]
    2d80: 3dc05f75     	ldr	q21, [x27, #368]
    2d84: 3dc00298     	ldr	q24, [x20]
    2d88: 3dc00697     	ldr	q23, [x20, #16]
    2d8c: 8b060e94     	add	x20, x20, x6, lsl #3
    2d90: 4fd892d9     	fmul.2d	v25, v22, v24[0]
    2d94: 4e79d47a     	fadd.2d	v26, v3, v25
    2d98: 4fd892b9     	fmul.2d	v25, v21, v24[0]
    2d9c: 4e79d45d     	fadd.2d	v29, v2, v25
    2da0: 4fd89ad9     	fmul.2d	v25, v22, v24[1]
    2da4: 4e79d421     	fadd.2d	v1, v1, v25
    2da8: 4fd89ab8     	fmul.2d	v24, v21, v24[1]
    2dac: 4e78d483     	fadd.2d	v3, v4, v24
    2db0: 4fd792d8     	fmul.2d	v24, v22, v23[0]
    2db4: 4e78d4e6     	fadd.2d	v6, v7, v24
    2db8: 4fd792b8     	fmul.2d	v24, v21, v23[0]
    2dbc: 4e78d652     	fadd.2d	v18, v18, v24
    2dc0: 4fd79ad6     	fmul.2d	v22, v22, v23[1]
    2dc4: 4e76d687     	fadd.2d	v7, v20, v22
    2dc8: 4fd79ab4     	fmul.2d	v20, v21, v23[1]
    2dcc: 4e74d665     	fadd.2d	v5, v19, v20
    2dd0: 3dc06374     	ldr	q20, [x27, #384]
    2dd4: 3dc06773     	ldr	q19, [x27, #400]
    2dd8: 3dc00296     	ldr	q22, [x20]
    2ddc: 3dc00695     	ldr	q21, [x20, #16]
    2de0: 8b060e94     	add	x20, x20, x6, lsl #3
    2de4: 4fd69297     	fmul.2d	v23, v20, v22[0]
    2de8: 4e77d744     	fadd.2d	v4, v26, v23
    2dec: 4fd69277     	fmul.2d	v23, v19, v22[0]
    2df0: 4e77d7a2     	fadd.2d	v2, v29, v23
    2df4: 4fd69a97     	fmul.2d	v23, v20, v22[1]
    2df8: 4e77d421     	fadd.2d	v1, v1, v23
    2dfc: 4fd69a76     	fmul.2d	v22, v19, v22[1]
    2e00: 4e76d463     	fadd.2d	v3, v3, v22
    2e04: 4fd59296     	fmul.2d	v22, v20, v21[0]
    2e08: 4e76d4c6     	fadd.2d	v6, v6, v22
    2e0c: 4fd59276     	fmul.2d	v22, v19, v21[0]
    2e10: 4e76d652     	fadd.2d	v18, v18, v22
    2e14: 4fd59a94     	fmul.2d	v20, v20, v21[1]
    2e18: 4e74d4f4     	fadd.2d	v20, v7, v20
    2e1c: 4fd59a73     	fmul.2d	v19, v19, v21[1]
    2e20: 4e73d4b3     	fadd.2d	v19, v5, v19
    2e24: 3dc06b76     	ldr	q22, [x27, #416]
    2e28: 3dc06f75     	ldr	q21, [x27, #432]
    2e2c: 3dc00298     	ldr	q24, [x20]
    2e30: 3dc00697     	ldr	q23, [x20, #16]
    2e34: 8b060e94     	add	x20, x20, x6, lsl #3
    2e38: 4fd892d9     	fmul.2d	v25, v22, v24[0]
    2e3c: 4e79d499     	fadd.2d	v25, v4, v25
    2e40: 4fd892ba     	fmul.2d	v26, v21, v24[0]
    2e44: 4e7ad45c     	fadd.2d	v28, v2, v26
    2e48: 4fd89ada     	fmul.2d	v26, v22, v24[1]
    2e4c: 4e7ad43f     	fadd.2d	v31, v1, v26
    2e50: 4fd89ab8     	fmul.2d	v24, v21, v24[1]
    2e54: 4e78d462     	fadd.2d	v2, v3, v24
    2e58: 4fd792d8     	fmul.2d	v24, v22, v23[0]
    2e5c: 4e78d4c5     	fadd.2d	v5, v6, v24
    2e60: 4fd792b8     	fmul.2d	v24, v21, v23[0]
    2e64: 4e78d652     	fadd.2d	v18, v18, v24
    2e68: 4fd79ad6     	fmul.2d	v22, v22, v23[1]
    2e6c: 4e76d687     	fadd.2d	v7, v20, v22
    2e70: 4fd79ab4     	fmul.2d	v20, v21, v23[1]
    2e74: 4e74d666     	fadd.2d	v6, v19, v20
    2e78: 3dc07375     	ldr	q21, [x27, #448]
    2e7c: 3dc07773     	ldr	q19, [x27, #464]
    2e80: 3dc00294     	ldr	q20, [x20]
    2e84: 3dc00696     	ldr	q22, [x20, #16]
    2e88: 8b060e94     	add	x20, x20, x6, lsl #3
    2e8c: 4fd492b7     	fmul.2d	v23, v21, v20[0]
    2e90: 4e77d724     	fadd.2d	v4, v25, v23
    2e94: 4fd49277     	fmul.2d	v23, v19, v20[0]
    2e98: 4e77d783     	fadd.2d	v3, v28, v23
    2e9c: 4fd49ab7     	fmul.2d	v23, v21, v20[1]
    2ea0: 4e77d7e1     	fadd.2d	v1, v31, v23
    2ea4: 4fd49a74     	fmul.2d	v20, v19, v20[1]
    2ea8: 4e74d442     	fadd.2d	v2, v2, v20
    2eac: 4fd692b4     	fmul.2d	v20, v21, v22[0]
    2eb0: 4e74d4a5     	fadd.2d	v5, v5, v20
    2eb4: 4fd69274     	fmul.2d	v20, v19, v22[0]
    2eb8: 4e74d654     	fadd.2d	v20, v18, v20
    2ebc: 4fd69ab2     	fmul.2d	v18, v21, v22[1]
    2ec0: 4e72d4f2     	fadd.2d	v18, v7, v18
    2ec4: 4fd69a73     	fmul.2d	v19, v19, v22[1]
    2ec8: 4e73d4d3     	fadd.2d	v19, v6, v19
    2ecc: 3dc07b76     	ldr	q22, [x27, #480]
    2ed0: 3dc07f75     	ldr	q21, [x27, #496]
    2ed4: 3dc00299     	ldr	q25, [x20]
    2ed8: 3dc00697     	ldr	q23, [x20, #16]
    2edc: 8b060e94     	add	x20, x20, x6, lsl #3
    2ee0: 4fd992d8     	fmul.2d	v24, v22, v25[0]
    2ee4: 4e78d498     	fadd.2d	v24, v4, v24
    2ee8: 4fd992ba     	fmul.2d	v26, v21, v25[0]
    2eec: 4e7ad47b     	fadd.2d	v27, v3, v26
    2ef0: 4fd99ada     	fmul.2d	v26, v22, v25[1]
    2ef4: 4e7ad43e     	fadd.2d	v30, v1, v26
    2ef8: 4fd99ab9     	fmul.2d	v25, v21, v25[1]
    2efc: 4e79d441     	fadd.2d	v1, v2, v25
    2f00: 4fd792d9     	fmul.2d	v25, v22, v23[0]
    2f04: 4e79d4a4     	fadd.2d	v4, v5, v25
    2f08: 4fd792b9     	fmul.2d	v25, v21, v23[0]
    2f0c: 4e79d687     	fadd.2d	v7, v20, v25
    2f10: 4fd79ad4     	fmul.2d	v20, v22, v23[1]
    2f14: 4e74d652     	fadd.2d	v18, v18, v20
    2f18: 4fd79ab4     	fmul.2d	v20, v21, v23[1]
    2f1c: 4e74d666     	fadd.2d	v6, v19, v20
    2f20: 3dc08374     	ldr	q20, [x27, #512]
    2f24: 3dc08773     	ldr	q19, [x27, #528]
    2f28: 3dc00296     	ldr	q22, [x20]
    2f2c: 3dc00695     	ldr	q21, [x20, #16]
    2f30: 8b060e94     	add	x20, x20, x6, lsl #3
    2f34: 4fd69297     	fmul.2d	v23, v20, v22[0]
    2f38: 4e77d705     	fadd.2d	v5, v24, v23
    2f3c: 4fd69277     	fmul.2d	v23, v19, v22[0]
    2f40: 4e77d763     	fadd.2d	v3, v27, v23
    2f44: 4fd69a97     	fmul.2d	v23, v20, v22[1]
    2f48: 4e77d7c2     	fadd.2d	v2, v30, v23
    2f4c: 4fd69a76     	fmul.2d	v22, v19, v22[1]
    2f50: 4e76d421     	fadd.2d	v1, v1, v22
    2f54: 4fd59296     	fmul.2d	v22, v20, v21[0]
    2f58: 4e76d484     	fadd.2d	v4, v4, v22
    2f5c: 4fd59276     	fmul.2d	v22, v19, v21[0]
    2f60: 4e76d4e7     	fadd.2d	v7, v7, v22
    2f64: 4fd59a94     	fmul.2d	v20, v20, v21[1]
    2f68: 4e74d652     	fadd.2d	v18, v18, v20
    2f6c: 4fd59a73     	fmul.2d	v19, v19, v21[1]
    2f70: 4e73d4d3     	fadd.2d	v19, v6, v19
    2f74: 3dc08b75     	ldr	q21, [x27, #544]
    2f78: 3dc08f74     	ldr	q20, [x27, #560]
    2f7c: 3dc00298     	ldr	q24, [x20]
    2f80: 3dc00696     	ldr	q22, [x20, #16]
    2f84: 8b060e94     	add	x20, x20, x6, lsl #3
    2f88: 4fd892b7     	fmul.2d	v23, v21, v24[0]
    2f8c: 4e77d4b7     	fadd.2d	v23, v5, v23
    2f90: 4fd89299     	fmul.2d	v25, v20, v24[0]
    2f94: 4e79d47a     	fadd.2d	v26, v3, v25
    2f98: 4fd89ab9     	fmul.2d	v25, v21, v24[1]
    2f9c: 4e79d45d     	fadd.2d	v29, v2, v25
    2fa0: 4fd89a98     	fmul.2d	v24, v20, v24[1]
    2fa4: 4e78d421     	fadd.2d	v1, v1, v24
    2fa8: 4fd692b8     	fmul.2d	v24, v21, v22[0]
    2fac: 4e78d483     	fadd.2d	v3, v4, v24
    2fb0: 4fd69298     	fmul.2d	v24, v20, v22[0]
    2fb4: 4e78d4e6     	fadd.2d	v6, v7, v24
    2fb8: 4fd69ab5     	fmul.2d	v21, v21, v22[1]
    2fbc: 4e75d652     	fadd.2d	v18, v18, v21
    2fc0: 4fd69a94     	fmul.2d	v20, v20, v22[1]
    2fc4: 4e74d667     	fadd.2d	v7, v19, v20
    2fc8: 3dc09374     	ldr	q20, [x27, #576]
    2fcc: 3dc09773     	ldr	q19, [x27, #592]
    2fd0: 3dc00296     	ldr	q22, [x20]
    2fd4: 3dc00695     	ldr	q21, [x20, #16]
    2fd8: 8b060e94     	add	x20, x20, x6, lsl #3
    2fdc: 4fd69298     	fmul.2d	v24, v20, v22[0]
    2fe0: 4e78d6e5     	fadd.2d	v5, v23, v24
    2fe4: 4fd69277     	fmul.2d	v23, v19, v22[0]
    2fe8: 4e77d744     	fadd.2d	v4, v26, v23
    2fec: 4fd69a97     	fmul.2d	v23, v20, v22[1]
    2ff0: 4e77d7a2     	fadd.2d	v2, v29, v23
    2ff4: 4fd69a76     	fmul.2d	v22, v19, v22[1]
    2ff8: 4e76d421     	fadd.2d	v1, v1, v22
    2ffc: 4fd59296     	fmul.2d	v22, v20, v21[0]
    3000: 4e76d463     	fadd.2d	v3, v3, v22
    3004: 4fd59276     	fmul.2d	v22, v19, v21[0]
    3008: 4e76d4c6     	fadd.2d	v6, v6, v22
    300c: 4fd59a94     	fmul.2d	v20, v20, v21[1]
    3010: 4e74d652     	fadd.2d	v18, v18, v20
    3014: 4fd59a73     	fmul.2d	v19, v19, v21[1]
    3018: 4e73d4f3     	fadd.2d	v19, v7, v19
    301c: 3dc09b75     	ldr	q21, [x27, #608]
    3020: 3dc09f74     	ldr	q20, [x27, #624]
    3024: 3dc00298     	ldr	q24, [x20]
    3028: 3dc00697     	ldr	q23, [x20, #16]
    302c: 8b060e94     	add	x20, x20, x6, lsl #3
    3030: 4fd892b6     	fmul.2d	v22, v21, v24[0]
    3034: 4e76d4b6     	fadd.2d	v22, v5, v22
    3038: 4fd89299     	fmul.2d	v25, v20, v24[0]
    303c: 4e79d499     	fadd.2d	v25, v4, v25
    3040: 4fd89aba     	fmul.2d	v26, v21, v24[1]
    3044: 4e7ad45c     	fadd.2d	v28, v2, v26
    3048: 4fd89a98     	fmul.2d	v24, v20, v24[1]
    304c: 4e78d43f     	fadd.2d	v31, v1, v24
    3050: 4fd792b8     	fmul.2d	v24, v21, v23[0]
    3054: 4e78d462     	fadd.2d	v2, v3, v24
    3058: 4fd79298     	fmul.2d	v24, v20, v23[0]
    305c: 4e78d4c5     	fadd.2d	v5, v6, v24
    3060: 4fd79ab5     	fmul.2d	v21, v21, v23[1]
    3064: 4e75d652     	fadd.2d	v18, v18, v21
    3068: 4fd79a94     	fmul.2d	v20, v20, v23[1]
    306c: 4e74d667     	fadd.2d	v7, v19, v20
    3070: 3dc0a373     	ldr	q19, [x27, #640]
    3074: 3dc0a774     	ldr	q20, [x27, #656]
    3078: 3dc00297     	ldr	q23, [x20]
    307c: 3dc00695     	ldr	q21, [x20, #16]
    3080: 8b060e94     	add	x20, x20, x6, lsl #3
    3084: 4fd79278     	fmul.2d	v24, v19, v23[0]
    3088: 4e78d6c6     	fadd.2d	v6, v22, v24
    308c: 4fd79296     	fmul.2d	v22, v20, v23[0]
    3090: 4e76d724     	fadd.2d	v4, v25, v22
    3094: 4fd79a76     	fmul.2d	v22, v19, v23[1]
    3098: 4e76d783     	fadd.2d	v3, v28, v22
    309c: 4fd79a96     	fmul.2d	v22, v20, v23[1]
    30a0: 4e76d7e1     	fadd.2d	v1, v31, v22
    30a4: 4fd59276     	fmul.2d	v22, v19, v21[0]
    30a8: 4e76d442     	fadd.2d	v2, v2, v22
    30ac: 4fd59296     	fmul.2d	v22, v20, v21[0]
    30b0: 4e76d4a5     	fadd.2d	v5, v5, v22
    30b4: 4fd59a73     	fmul.2d	v19, v19, v21[1]
    30b8: 4e73d653     	fadd.2d	v19, v18, v19
    30bc: 4fd59a94     	fmul.2d	v20, v20, v21[1]
    30c0: 4e74d4f2     	fadd.2d	v18, v7, v20
    30c4: 3dc0ab76     	ldr	q22, [x27, #672]
    30c8: 3dc0af74     	ldr	q20, [x27, #688]
    30cc: 3dc00299     	ldr	q25, [x20]
    30d0: 3dc00697     	ldr	q23, [x20, #16]
    30d4: 8b060e94     	add	x20, x20, x6, lsl #3
    30d8: 4fd992d5     	fmul.2d	v21, v22, v25[0]
    30dc: 4e75d4d5     	fadd.2d	v21, v6, v21
    30e0: 4fd99298     	fmul.2d	v24, v20, v25[0]
    30e4: 4e78d498     	fadd.2d	v24, v4, v24
    30e8: 4fd99ada     	fmul.2d	v26, v22, v25[1]
    30ec: 4e7ad47b     	fadd.2d	v27, v3, v26
    30f0: 4fd99a99     	fmul.2d	v25, v20, v25[1]
    30f4: 4e79d43e     	fadd.2d	v30, v1, v25
    30f8: 4fd792d9     	fmul.2d	v25, v22, v23[0]
    30fc: 4e79d441     	fadd.2d	v1, v2, v25
    3100: 4fd79299     	fmul.2d	v25, v20, v23[0]
    3104: 4e79d4a4     	fadd.2d	v4, v5, v25
    3108: 4fd79ad6     	fmul.2d	v22, v22, v23[1]
    310c: 4e76d667     	fadd.2d	v7, v19, v22
    3110: 4fd79a94     	fmul.2d	v20, v20, v23[1]
    3114: 4e74d652     	fadd.2d	v18, v18, v20
    3118: 3dc0b377     	ldr	q23, [x27, #704]
    311c: 3dc0b776     	ldr	q22, [x27, #720]
    3120: 3dc0029a     	ldr	q26, [x20]
    3124: 3dc00699     	ldr	q25, [x20, #16]
    3128: 8b060e94     	add	x20, x20, x6, lsl #3
    312c: 4fda92fc     	fmul.2d	v28, v23, v26[0]
    3130: 4e7cd6a6     	fadd.2d	v6, v21, v28
    3134: 4fda92d5     	fmul.2d	v21, v22, v26[0]
    3138: 4e75d705     	fadd.2d	v5, v24, v21
    313c: 4fda9af5     	fmul.2d	v21, v23, v26[1]
    3140: 4e75d763     	fadd.2d	v3, v27, v21
    3144: 4fda9ad5     	fmul.2d	v21, v22, v26[1]
    3148: 4e75d7c2     	fadd.2d	v2, v30, v21
    314c: 4fd992f5     	fmul.2d	v21, v23, v25[0]
    3150: 4e75d421     	fadd.2d	v1, v1, v21
    3154: 4fd992d5     	fmul.2d	v21, v22, v25[0]
    3158: 4e75d484     	fadd.2d	v4, v4, v21
    315c: 4fd99af5     	fmul.2d	v21, v23, v25[1]
    3160: 4e75d4e7     	fadd.2d	v7, v7, v21
    3164: 4fd99ad5     	fmul.2d	v21, v22, v25[1]
    3168: 4e75d652     	fadd.2d	v18, v18, v21
    316c: 3dc0bb78     	ldr	q24, [x27, #736]
    3170: 3dc0bf76     	ldr	q22, [x27, #752]
    3174: 3dc0029b     	ldr	q27, [x20]
    3178: 3dc00699     	ldr	q25, [x20, #16]
    317c: 8b060e94     	add	x20, x20, x6, lsl #3
    3180: 4fdb9317     	fmul.2d	v23, v24, v27[0]
    3184: 4e77d4d4     	fadd.2d	v20, v6, v23
    3188: 4fdb92d7     	fmul.2d	v23, v22, v27[0]
    318c: 4e77d4b7     	fadd.2d	v23, v5, v23
    3190: 4fdb9b1a     	fmul.2d	v26, v24, v27[1]
    3194: 4e7ad47a     	fadd.2d	v26, v3, v26
    3198: 4fdb9adb     	fmul.2d	v27, v22, v27[1]
    319c: 4e7bd45d     	fadd.2d	v29, v2, v27
    31a0: 4fd9931b     	fmul.2d	v27, v24, v25[0]
    31a4: 4e7bd421     	fadd.2d	v1, v1, v27
    31a8: 4fd992db     	fmul.2d	v27, v22, v25[0]
    31ac: 4e7bd483     	fadd.2d	v3, v4, v27
    31b0: 4fd99b18     	fmul.2d	v24, v24, v25[1]
    31b4: 4e78d4e6     	fadd.2d	v6, v7, v24
    31b8: 4fd99ad6     	fmul.2d	v22, v22, v25[1]
    31bc: 4e76d652     	fadd.2d	v18, v18, v22
    31c0: 3dc0c379     	ldr	q25, [x27, #768]
    31c4: 3dc0c778     	ldr	q24, [x27, #784]
    31c8: 3dc0029c     	ldr	q28, [x20]
    31cc: 3dc0069b     	ldr	q27, [x20, #16]
    31d0: 8b060e94     	add	x20, x20, x6, lsl #3
    31d4: 4fdc933e     	fmul.2d	v30, v25, v28[0]
    31d8: 4e7ed687     	fadd.2d	v7, v20, v30
    31dc: 4fdc931e     	fmul.2d	v30, v24, v28[0]
    31e0: 4e7ed6e5     	fadd.2d	v5, v23, v30
    31e4: 4fdc9b37     	fmul.2d	v23, v25, v28[1]
    31e8: 4e77d744     	fadd.2d	v4, v26, v23
    31ec: 4fdc9b17     	fmul.2d	v23, v24, v28[1]
    31f0: 4e77d7a2     	fadd.2d	v2, v29, v23
    31f4: 4fdb9337     	fmul.2d	v23, v25, v27[0]
    31f8: 4e77d421     	fadd.2d	v1, v1, v23
    31fc: 4fdb9317     	fmul.2d	v23, v24, v27[0]
    3200: 4e77d463     	fadd.2d	v3, v3, v23
    3204: 4fdb9b37     	fmul.2d	v23, v25, v27[1]
    3208: 4e77d4c6     	fadd.2d	v6, v6, v23
    320c: 4fdb9b17     	fmul.2d	v23, v24, v27[1]
    3210: 4e77d652     	fadd.2d	v18, v18, v23
    3214: 3dc0cb7a     	ldr	q26, [x27, #800]
    3218: 3dc0cf78     	ldr	q24, [x27, #816]
    321c: 3dc0029c     	ldr	q28, [x20]
    3220: 3dc0069b     	ldr	q27, [x20, #16]
    3224: 8b060e94     	add	x20, x20, x6, lsl #3
    3228: 4fdc9359     	fmul.2d	v25, v26, v28[0]
    322c: 4e79d4f3     	fadd.2d	v19, v7, v25
    3230: 4fdc9319     	fmul.2d	v25, v24, v28[0]
    3234: 4e79d4b6     	fadd.2d	v22, v5, v25
    3238: 4fdc9b59     	fmul.2d	v25, v26, v28[1]
    323c: 4e79d499     	fadd.2d	v25, v4, v25
    3240: 4fdc9b1c     	fmul.2d	v28, v24, v28[1]
    3244: 4e7cd45c     	fadd.2d	v28, v2, v28
    3248: 4fdb935d     	fmul.2d	v29, v26, v27[0]
    324c: 4e7dd43f     	fadd.2d	v31, v1, v29
    3250: 4fdb931d     	fmul.2d	v29, v24, v27[0]
    3254: 4e7dd462     	fadd.2d	v2, v3, v29
    3258: 4fdb9b5a     	fmul.2d	v26, v26, v27[1]
    325c: 4e7ad4c5     	fadd.2d	v5, v6, v26
    3260: 4fdb9b18     	fmul.2d	v24, v24, v27[1]
    3264: 4e78d652     	fadd.2d	v18, v18, v24
    3268: 3dc0d37b     	ldr	q27, [x27, #832]
    326c: 3dc0d77a     	ldr	q26, [x27, #848]
    3270: 3dc0029e     	ldr	q30, [x20]
    3274: 3dc0069d     	ldr	q29, [x20, #16]
    3278: 8b060e94     	add	x20, x20, x6, lsl #3
    327c: 4fde9361     	fmul.2d	v1, v27, v30[0]
    3280: 4e61d667     	fadd.2d	v7, v19, v1
    3284: 4fde9341     	fmul.2d	v1, v26, v30[0]
    3288: 4e61d6c6     	fadd.2d	v6, v22, v1
    328c: 4fde9b61     	fmul.2d	v1, v27, v30[1]
    3290: 4e61d724     	fadd.2d	v4, v25, v1
    3294: 4fde9b59     	fmul.2d	v25, v26, v30[1]
    3298: 4e79d783     	fadd.2d	v3, v28, v25
    329c: 4fdd9379     	fmul.2d	v25, v27, v29[0]
    32a0: 4e79d7e1     	fadd.2d	v1, v31, v25
    32a4: 4fdd9359     	fmul.2d	v25, v26, v29[0]
    32a8: 4e79d442     	fadd.2d	v2, v2, v25
    32ac: 4fdd9b79     	fmul.2d	v25, v27, v29[1]
    32b0: 4e79d4a5     	fadd.2d	v5, v5, v25
    32b4: 4fdd9b59     	fmul.2d	v25, v26, v29[1]
    32b8: 4e79d653     	fadd.2d	v19, v18, v25
    32bc: 3dc0db7c     	ldr	q28, [x27, #864]
    32c0: 3dc0df7a     	ldr	q26, [x27, #880]
    32c4: 3dc0029b     	ldr	q27, [x20]
    32c8: 3dc0069d     	ldr	q29, [x20, #16]
    32cc: 8b060e94     	add	x20, x20, x6, lsl #3
    32d0: 4fdb939e     	fmul.2d	v30, v28, v27[0]
    32d4: 4e7ed4f2     	fadd.2d	v18, v7, v30
    32d8: 4fdb935e     	fmul.2d	v30, v26, v27[0]
    32dc: 4e7ed4d5     	fadd.2d	v21, v6, v30
    32e0: 4fdb9b9e     	fmul.2d	v30, v28, v27[1]
    32e4: 4e7ed498     	fadd.2d	v24, v4, v30
    32e8: 4fdb9b5b     	fmul.2d	v27, v26, v27[1]
    32ec: 4e7bd47b     	fadd.2d	v27, v3, v27
    32f0: 4fdd939e     	fmul.2d	v30, v28, v29[0]
    32f4: 4e7ed43e     	fadd.2d	v30, v1, v30
    32f8: 4fdd935f     	fmul.2d	v31, v26, v29[0]
    32fc: 4e7fd441     	fadd.2d	v1, v2, v31
    3300: 4fdd9b9c     	fmul.2d	v28, v28, v29[1]
    3304: 4e7cd4a4     	fadd.2d	v4, v5, v28
    3308: 4fdd9b5a     	fmul.2d	v26, v26, v29[1]
    330c: 4e7ad667     	fadd.2d	v7, v19, v26
    3310: 3dc0e37d     	ldr	q29, [x27, #896]
    3314: 3dc0e77c     	ldr	q28, [x27, #912]
    3318: 3dc00282     	ldr	q2, [x20]
    331c: 3dc0069f     	ldr	q31, [x20, #16]
    3320: 8b060e94     	add	x20, x20, x6, lsl #3
    3324: 4fc293a3     	fmul.2d	v3, v29, v2[0]
    3328: 4e63d652     	fadd.2d	v18, v18, v3
    332c: 4fc29383     	fmul.2d	v3, v28, v2[0]
    3330: 4e63d6a6     	fadd.2d	v6, v21, v3
    3334: 4fc29ba3     	fmul.2d	v3, v29, v2[1]
    3338: 4e63d705     	fadd.2d	v5, v24, v3
    333c: 4fc29b82     	fmul.2d	v2, v28, v2[1]
    3340: 4e62d763     	fadd.2d	v3, v27, v2
    3344: 4fdf93bb     	fmul.2d	v27, v29, v31[0]
    3348: 4e7bd7c2     	fadd.2d	v2, v30, v27
    334c: 4fdf939b     	fmul.2d	v27, v28, v31[0]
    3350: 4e7bd421     	fadd.2d	v1, v1, v27
    3354: 4fdf9bbb     	fmul.2d	v27, v29, v31[1]
    3358: 4e7bd484     	fadd.2d	v4, v4, v27
    335c: 4fdf9b9b     	fmul.2d	v27, v28, v31[1]
    3360: 4e7bd4e7     	fadd.2d	v7, v7, v27
    3364: 3dc0eb7e     	ldr	q30, [x27, #928]
    3368: 3dc0ef7c     	ldr	q28, [x27, #944]
    336c: 3dc0029d     	ldr	q29, [x20]
    3370: 3dc0069f     	ldr	q31, [x20, #16]
    3374: 8b060e94     	add	x20, x20, x6, lsl #3
    3378: 4fdd93d3     	fmul.2d	v19, v30, v29[0]
    337c: 4e73d652     	fadd.2d	v18, v18, v19
    3380: 4fdd9393     	fmul.2d	v19, v28, v29[0]
    3384: 4e73d4d4     	fadd.2d	v20, v6, v19
    3388: 4fdd9bc6     	fmul.2d	v6, v30, v29[1]
    338c: 4e66d4b7     	fadd.2d	v23, v5, v6
    3390: 4fdd9b9d     	fmul.2d	v29, v28, v29[1]
    3394: 4e7dd47a     	fadd.2d	v26, v3, v29
    3398: 4fdf93dd     	fmul.2d	v29, v30, v31[0]
    339c: 4e7dd45d     	fadd.2d	v29, v2, v29
    33a0: 4fdf9382     	fmul.2d	v2, v28, v31[0]
    33a4: 4e62d423     	fadd.2d	v3, v1, v2
    33a8: 4fdf9bde     	fmul.2d	v30, v30, v31[1]
    33ac: 4e7ed485     	fadd.2d	v5, v4, v30
    33b0: 4fdf9b9c     	fmul.2d	v28, v28, v31[1]
    33b4: 4e7cd4e4     	fadd.2d	v4, v7, v28
    33b8: 3dc0f37f     	ldr	q31, [x27, #960]
    33bc: 3dc0f77e     	ldr	q30, [x27, #976]
    33c0: 3dc00282     	ldr	q2, [x20]
    33c4: 3dc00686     	ldr	q6, [x20, #16]
    33c8: 8b060e94     	add	x20, x20, x6, lsl #3
    33cc: 4fc293e1     	fmul.2d	v1, v31, v2[0]
    33d0: 4e61d647     	fadd.2d	v7, v18, v1
    33d4: 4fc293c1     	fmul.2d	v1, v30, v2[0]
    33d8: 4e61d681     	fadd.2d	v1, v20, v1
    33dc: 4fc29bf2     	fmul.2d	v18, v31, v2[1]
    33e0: 4e72d6f2     	fadd.2d	v18, v23, v18
    33e4: 4fc29bc2     	fmul.2d	v2, v30, v2[1]
    33e8: 4e62d742     	fadd.2d	v2, v26, v2
    33ec: 4fc693f3     	fmul.2d	v19, v31, v6[0]
    33f0: 4e73d7b3     	fadd.2d	v19, v29, v19
    33f4: 4fc693dd     	fmul.2d	v29, v30, v6[0]
    33f8: 4e7dd463     	fadd.2d	v3, v3, v29
    33fc: 4fc69bfd     	fmul.2d	v29, v31, v6[1]
    3400: 4e7dd4a5     	fadd.2d	v5, v5, v29
    3404: 4fc69bdd     	fmul.2d	v29, v30, v6[1]
    3408: 4e7dd486     	fadd.2d	v6, v4, v29
    340c: 3dc0fb76     	ldr	q22, [x27, #992]
    3410: 3dc0ff7e     	ldr	q30, [x27, #1008]
    3414: 3dc00284     	ldr	q4, [x20]
    3418: 3dc0069f     	ldr	q31, [x20, #16]
    341c: 4fc492d4     	fmul.2d	v20, v22, v4[0]
    3420: 4e74d4f5     	fadd.2d	v21, v7, v20
    3424: 4fc49ac7     	fmul.2d	v7, v22, v4[1]
    3428: 4e67d652     	fadd.2d	v18, v18, v7
    342c: 4fdf92c7     	fmul.2d	v7, v22, v31[0]
    3430: 4e67d674     	fadd.2d	v20, v19, v7
    3434: 4fdf9ac7     	fmul.2d	v7, v22, v31[1]
    3438: 4e67d4b7     	fadd.2d	v23, v5, v7
    343c: 4fc493c5     	fmul.2d	v5, v30, v4[0]
    3440: 4e65d43a     	fadd.2d	v26, v1, v5
    3444: 4fc49bc1     	fmul.2d	v1, v30, v4[1]
    3448: 4e61d45d     	fadd.2d	v29, v2, v1
    344c: 4fdf93c1     	fmul.2d	v1, v30, v31[0]
    3450: 4e61d462     	fadd.2d	v2, v3, v1
    3454: 4fdf9bde     	fmul.2d	v30, v30, v31[1]
    3458: 4e7ed4c1     	fadd.2d	v1, v6, v30
    345c: 6e75de1f     	fmul.2d	v31, v16, v21
    3460: d37bea74     	lsl	x20, x19, #5
    3464: 3cb46b3f     	str	q31, [x25, x20]
    3468: 6e72de03     	fmul.2d	v3, v16, v18
    346c: 91008320     	add	x0, x25, #32
    3470: 3cb46803     	str	q3, [x0, x20]
    3474: 6e74de03     	fmul.2d	v3, v16, v20
    3478: 91010320     	add	x0, x25, #64
    347c: 3cb46803     	str	q3, [x0, x20]
    3480: 6e77de03     	fmul.2d	v3, v16, v23
    3484: 91018320     	add	x0, x25, #96
    3488: 3cb46803     	str	q3, [x0, x20]
    348c: 6e7ade03     	fmul.2d	v3, v16, v26
    3490: 91004320     	add	x0, x25, #16
    3494: 3cb46803     	str	q3, [x0, x20]
    3498: 6e7dde03     	fmul.2d	v3, v16, v29
    349c: 9100c320     	add	x0, x25, #48
    34a0: 3cb46803     	str	q3, [x0, x20]
    34a4: 6e62de02     	fmul.2d	v2, v16, v2
    34a8: 91014320     	add	x0, x25, #80
    34ac: 3cb46802     	str	q2, [x0, x20]
    34b0: 6e61de01     	fmul.2d	v1, v16, v1
    34b4: 9101c320     	add	x0, x25, #112
    34b8: 3cb46801     	str	q1, [x0, x20]
    34bc: 91001273     	add	x19, x19, #4
    34c0: eb1a027f     	cmp	x19, x26
    34c4: 54ff7e23     	b.lo	0x2488 <_mech_compact_f64_products+0x908>
    34c8: 3608b7e6     	tbz	w6, #1, 0x4bc4 <_mech_compact_f64_products+0x3044>
    34cc: b2407fe0     	mov	x0, #4294967295
    34d0: eb00019f     	cmp	x12, x0
    34d4: 540001c9     	b.ls	0x350c <_mech_compact_f64_products+0x198c>
    34d8: 4ea01c01     	mov.16b	v1, v0
    34dc: 4ea01c02     	mov.16b	v2, v0
    34e0: 4ea01c03     	mov.16b	v3, v0
    34e4: 4ea01c04     	mov.16b	v4, v0
    34e8: 4ea01c06     	mov.16b	v6, v0
    34ec: 4ea01c07     	mov.16b	v7, v0
    34f0: 4ea01c14     	mov.16b	v20, v0
    34f4: 4ea01c15     	mov.16b	v21, v0
    34f8: 4ea01c16     	mov.16b	v22, v0
    34fc: 4ea01c19     	mov.16b	v25, v0
    3500: 4ea01c1a     	mov.16b	v26, v0
    3504: 4ea01c1b     	mov.16b	v27, v0
    3508: 1400058b     	b	0x4b34 <_mech_compact_f64_products+0x2fb4>
    350c: d37df353     	lsl	x19, x26, #3
    3510: 8b1a0c76     	add	x22, x3, x26, lsl #3
    3514: 7100819f     	cmp	w12, #32
    3518: 540004c2     	b.hs	0x35b0 <_mech_compact_f64_products+0x1a30>
    351c: 9a8c23e0     	csel	x0, xzr, x12, hs
    3520: 10000094     	adr	x20, #16
    3524: b8a05a80     	ldrsw	x0, [x20, w0, uxtw #2]
    3528: 8b000294     	add	x20, x20, x0
    352c: d61f0280     	br	x20
    3530: 00000700     	udf	#1792
    3534: 000000b4     	udf	#180
    3538: 000000e8     	udf	#232
    353c: 0000011c     	udf	#284
    3540: 00000150     	udf	#336
    3544: 00000184     	udf	#388
    3548: 000001b8     	udf	#440
    354c: 000001ec     	udf	#492
    3550: 00000220     	udf	#544
    3554: 00000254     	udf	#596
    3558: 00000288     	udf	#648
    355c: 000002bc     	udf	#700
    3560: 000002f0     	udf	#752
    3564: 00000324     	udf	#804
    3568: 00000358     	udf	#856
    356c: 0000038c     	udf	#908
    3570: 000003c0     	udf	#960
    3574: 000003f4     	udf	#1012
    3578: 00000428     	udf	#1064
    357c: 0000045c     	udf	#1116
    3580: 00000490     	udf	#1168
    3584: 000004c4     	udf	#1220
    3588: 000004f8     	udf	#1272
    358c: 0000052c     	udf	#1324
    3590: 00000560     	udf	#1376
    3594: 00000594     	udf	#1428
    3598: 000005c8     	udf	#1480
    359c: 000005fc     	udf	#1532
    35a0: 00000630     	udf	#1584
    35a4: 00000664     	udf	#1636
    35a8: 00000698     	udf	#1688
    35ac: 000006cc     	udf	#1740
    35b0: 4ea01c01     	mov.16b	v1, v0
    35b4: 4ea01c02     	mov.16b	v2, v0
    35b8: 4ea01c03     	mov.16b	v3, v0
    35bc: 4ea01c04     	mov.16b	v4, v0
    35c0: 4ea01c06     	mov.16b	v6, v0
    35c4: 4ea01c07     	mov.16b	v7, v0
    35c8: 4ea01c14     	mov.16b	v20, v0
    35cc: 4ea01c15     	mov.16b	v21, v0
    35d0: 4ea01c16     	mov.16b	v22, v0
    35d4: 4ea01c19     	mov.16b	v25, v0
    35d8: 4ea01c1a     	mov.16b	v26, v0
    35dc: 4ea01c1b     	mov.16b	v27, v0
    35e0: 14000555     	b	0x4b34 <_mech_compact_f64_products+0x2fb4>
    35e4: 4ea01c01     	mov.16b	v1, v0
    35e8: 4ea01c02     	mov.16b	v2, v0
    35ec: 4ea01c03     	mov.16b	v3, v0
    35f0: 4ea01c04     	mov.16b	v4, v0
    35f4: 4ea01c05     	mov.16b	v5, v0
    35f8: 4ea01c16     	mov.16b	v22, v0
    35fc: 4ea01c17     	mov.16b	v23, v0
    3600: 4ea01c18     	mov.16b	v24, v0
    3604: 4ea01c19     	mov.16b	v25, v0
    3608: 4ea01c1a     	mov.16b	v26, v0
    360c: 4ea01c1b     	mov.16b	v27, v0
    3610: 4ea01c1c     	mov.16b	v28, v0
    3614: 140001a7     	b	0x3cb0 <_mech_compact_f64_products+0x2130>
    3618: 4ea01c01     	mov.16b	v1, v0
    361c: 4ea01c02     	mov.16b	v2, v0
    3620: 4ea01c03     	mov.16b	v3, v0
    3624: 4ea01c04     	mov.16b	v4, v0
    3628: 4ea01c05     	mov.16b	v5, v0
    362c: 4ea01c06     	mov.16b	v6, v0
    3630: 4ea01c07     	mov.16b	v7, v0
    3634: 4ea01c12     	mov.16b	v18, v0
    3638: 4ea01c13     	mov.16b	v19, v0
    363c: 4ea01c14     	mov.16b	v20, v0
    3640: 4ea01c15     	mov.16b	v21, v0
    3644: 4ea01c17     	mov.16b	v23, v0
    3648: 140001b8     	b	0x3d28 <_mech_compact_f64_products+0x21a8>
    364c: 4ea01c03     	mov.16b	v3, v0
    3650: 4ea01c04     	mov.16b	v4, v0
    3654: 4ea01c06     	mov.16b	v6, v0
    3658: 4ea01c07     	mov.16b	v7, v0
    365c: 4ea01c12     	mov.16b	v18, v0
    3660: 4ea01c13     	mov.16b	v19, v0
    3664: 4ea01c14     	mov.16b	v20, v0
    3668: 4ea01c15     	mov.16b	v21, v0
    366c: 4ea01c16     	mov.16b	v22, v0
    3670: 4ea01c18     	mov.16b	v24, v0
    3674: 4ea01c1b     	mov.16b	v27, v0
    3678: 4ea01c1e     	mov.16b	v30, v0
    367c: 140001c9     	b	0x3da0 <_mech_compact_f64_products+0x2220>
    3680: 4ea01c01     	mov.16b	v1, v0
    3684: 4ea01c02     	mov.16b	v2, v0
    3688: 4ea01c05     	mov.16b	v5, v0
    368c: 4ea01c14     	mov.16b	v20, v0
    3690: 4ea01c15     	mov.16b	v21, v0
    3694: 4ea01c16     	mov.16b	v22, v0
    3698: 4ea01c17     	mov.16b	v23, v0
    369c: 4ea01c18     	mov.16b	v24, v0
    36a0: 4ea01c19     	mov.16b	v25, v0
    36a4: 4ea01c1a     	mov.16b	v26, v0
    36a8: 4ea01c1b     	mov.16b	v27, v0
    36ac: 4ea01c1d     	mov.16b	v29, v0
    36b0: 140001da     	b	0x3e18 <_mech_compact_f64_products+0x2298>
    36b4: 4ea01c01     	mov.16b	v1, v0
    36b8: 4ea01c02     	mov.16b	v2, v0
    36bc: 4ea01c03     	mov.16b	v3, v0
    36c0: 4ea01c04     	mov.16b	v4, v0
    36c4: 4ea01c05     	mov.16b	v5, v0
    36c8: 4ea01c06     	mov.16b	v6, v0
    36cc: 4ea01c07     	mov.16b	v7, v0
    36d0: 4ea01c12     	mov.16b	v18, v0
    36d4: 4ea01c13     	mov.16b	v19, v0
    36d8: 4ea01c15     	mov.16b	v21, v0
    36dc: 4ea01c16     	mov.16b	v22, v0
    36e0: 4ea01c17     	mov.16b	v23, v0
    36e4: 140001eb     	b	0x3e90 <_mech_compact_f64_products+0x2310>
    36e8: 4ea01c01     	mov.16b	v1, v0
    36ec: 4ea01c02     	mov.16b	v2, v0
    36f0: 4ea01c03     	mov.16b	v3, v0
    36f4: 4ea01c04     	mov.16b	v4, v0
    36f8: 4ea01c06     	mov.16b	v6, v0
    36fc: 4ea01c07     	mov.16b	v7, v0
    3700: 4ea01c12     	mov.16b	v18, v0
    3704: 4ea01c13     	mov.16b	v19, v0
    3708: 4ea01c14     	mov.16b	v20, v0
    370c: 4ea01c18     	mov.16b	v24, v0
    3710: 4ea01c1b     	mov.16b	v27, v0
    3714: 4ea01c1e     	mov.16b	v30, v0
    3718: 140001fc     	b	0x3f08 <_mech_compact_f64_products+0x2388>
    371c: 4ea01c05     	mov.16b	v5, v0
    3720: 4ea01c12     	mov.16b	v18, v0
    3724: 4ea01c13     	mov.16b	v19, v0
    3728: 4ea01c14     	mov.16b	v20, v0
    372c: 4ea01c15     	mov.16b	v21, v0
    3730: 4ea01c16     	mov.16b	v22, v0
    3734: 4ea01c17     	mov.16b	v23, v0
    3738: 4ea01c18     	mov.16b	v24, v0
    373c: 4ea01c19     	mov.16b	v25, v0
    3740: 4ea01c1a     	mov.16b	v26, v0
    3744: 4ea01c1b     	mov.16b	v27, v0
    3748: 4ea01c1d     	mov.16b	v29, v0
    374c: 1400020d     	b	0x3f80 <_mech_compact_f64_products+0x2400>
    3750: 4ea01c01     	mov.16b	v1, v0
    3754: 4ea01c02     	mov.16b	v2, v0
    3758: 4ea01c03     	mov.16b	v3, v0
    375c: 4ea01c04     	mov.16b	v4, v0
    3760: 4ea01c05     	mov.16b	v5, v0
    3764: 4ea01c06     	mov.16b	v6, v0
    3768: 4ea01c07     	mov.16b	v7, v0
    376c: 4ea01c16     	mov.16b	v22, v0
    3770: 4ea01c17     	mov.16b	v23, v0
    3774: 4ea01c18     	mov.16b	v24, v0
    3778: 4ea01c19     	mov.16b	v25, v0
    377c: 4ea01c1a     	mov.16b	v26, v0
    3780: 1400021e     	b	0x3ff8 <_mech_compact_f64_products+0x2478>
    3784: 4ea01c01     	mov.16b	v1, v0
    3788: 4ea01c02     	mov.16b	v2, v0
    378c: 4ea01c03     	mov.16b	v3, v0
    3790: 4ea01c04     	mov.16b	v4, v0
    3794: 4ea01c05     	mov.16b	v5, v0
    3798: 4ea01c06     	mov.16b	v6, v0
    379c: 4ea01c07     	mov.16b	v7, v0
    37a0: 4ea01c12     	mov.16b	v18, v0
    37a4: 4ea01c13     	mov.16b	v19, v0
    37a8: 4ea01c14     	mov.16b	v20, v0
    37ac: 4ea01c15     	mov.16b	v21, v0
    37b0: 4ea01c1e     	mov.16b	v30, v0
    37b4: 1400022f     	b	0x4070 <_mech_compact_f64_products+0x24f0>
    37b8: 4ea01c06     	mov.16b	v6, v0
    37bc: 4ea01c07     	mov.16b	v7, v0
    37c0: 4ea01c12     	mov.16b	v18, v0
    37c4: 4ea01c13     	mov.16b	v19, v0
    37c8: 4ea01c14     	mov.16b	v20, v0
    37cc: 4ea01c15     	mov.16b	v21, v0
    37d0: 4ea01c16     	mov.16b	v22, v0
    37d4: 4ea01c17     	mov.16b	v23, v0
    37d8: 4ea01c18     	mov.16b	v24, v0
    37dc: 4ea01c19     	mov.16b	v25, v0
    37e0: 4ea01c1a     	mov.16b	v26, v0
    37e4: 4ea01c1d     	mov.16b	v29, v0
    37e8: 14000240     	b	0x40e8 <_mech_compact_f64_products+0x2568>
    37ec: 4ea01c01     	mov.16b	v1, v0
    37f0: 4ea01c02     	mov.16b	v2, v0
    37f4: 4ea01c03     	mov.16b	v3, v0
    37f8: 4ea01c04     	mov.16b	v4, v0
    37fc: 4ea01c05     	mov.16b	v5, v0
    3800: 4ea01c16     	mov.16b	v22, v0
    3804: 4ea01c17     	mov.16b	v23, v0
    3808: 4ea01c18     	mov.16b	v24, v0
    380c: 4ea01c19     	mov.16b	v25, v0
    3810: 4ea01c1a     	mov.16b	v26, v0
    3814: 4ea01c1b     	mov.16b	v27, v0
    3818: 4ea01c1c     	mov.16b	v28, v0
    381c: 14000251     	b	0x4160 <_mech_compact_f64_products+0x25e0>
    3820: 4ea01c01     	mov.16b	v1, v0
    3824: 4ea01c02     	mov.16b	v2, v0
    3828: 4ea01c03     	mov.16b	v3, v0
    382c: 4ea01c04     	mov.16b	v4, v0
    3830: 4ea01c05     	mov.16b	v5, v0
    3834: 4ea01c06     	mov.16b	v6, v0
    3838: 4ea01c07     	mov.16b	v7, v0
    383c: 4ea01c12     	mov.16b	v18, v0
    3840: 4ea01c13     	mov.16b	v19, v0
    3844: 4ea01c14     	mov.16b	v20, v0
    3848: 4ea01c15     	mov.16b	v21, v0
    384c: 4ea01c18     	mov.16b	v24, v0
    3850: 14000262     	b	0x41d8 <_mech_compact_f64_products+0x2658>
    3854: 4ea01c03     	mov.16b	v3, v0
    3858: 4ea01c05     	mov.16b	v5, v0
    385c: 4ea01c06     	mov.16b	v6, v0
    3860: 4ea01c07     	mov.16b	v7, v0
    3864: 4ea01c12     	mov.16b	v18, v0
    3868: 4ea01c13     	mov.16b	v19, v0
    386c: 4ea01c14     	mov.16b	v20, v0
    3870: 4ea01c15     	mov.16b	v21, v0
    3874: 4ea01c16     	mov.16b	v22, v0
    3878: 4ea01c17     	mov.16b	v23, v0
    387c: 4ea01c1a     	mov.16b	v26, v0
    3880: 4ea01c1d     	mov.16b	v29, v0
    3884: 14000273     	b	0x4250 <_mech_compact_f64_products+0x26d0>
    3888: 4ea01c01     	mov.16b	v1, v0
    388c: 4ea01c02     	mov.16b	v2, v0
    3890: 4ea01c04     	mov.16b	v4, v0
    3894: 4ea01c14     	mov.16b	v20, v0
    3898: 4ea01c15     	mov.16b	v21, v0
    389c: 4ea01c16     	mov.16b	v22, v0
    38a0: 4ea01c17     	mov.16b	v23, v0
    38a4: 4ea01c18     	mov.16b	v24, v0
    38a8: 4ea01c19     	mov.16b	v25, v0
    38ac: 4ea01c1a     	mov.16b	v26, v0
    38b0: 4ea01c1c     	mov.16b	v28, v0
    38b4: 4ea01c1f     	mov.16b	v31, v0
    38b8: 14000284     	b	0x42c8 <_mech_compact_f64_products+0x2748>
    38bc: 4ea01c01     	mov.16b	v1, v0
    38c0: 4ea01c02     	mov.16b	v2, v0
    38c4: 4ea01c03     	mov.16b	v3, v0
    38c8: 4ea01c04     	mov.16b	v4, v0
    38cc: 4ea01c05     	mov.16b	v5, v0
    38d0: 4ea01c06     	mov.16b	v6, v0
    38d4: 4ea01c07     	mov.16b	v7, v0
    38d8: 4ea01c12     	mov.16b	v18, v0
    38dc: 4ea01c13     	mov.16b	v19, v0
    38e0: 4ea01c15     	mov.16b	v21, v0
    38e4: 4ea01c16     	mov.16b	v22, v0
    38e8: 4ea01c18     	mov.16b	v24, v0
    38ec: 14000295     	b	0x4340 <_mech_compact_f64_products+0x27c0>
    38f0: 4ea01c01     	mov.16b	v1, v0
    38f4: 4ea01c02     	mov.16b	v2, v0
    38f8: 4ea01c03     	mov.16b	v3, v0
    38fc: 4ea01c05     	mov.16b	v5, v0
    3900: 4ea01c06     	mov.16b	v6, v0
    3904: 4ea01c07     	mov.16b	v7, v0
    3908: 4ea01c12     	mov.16b	v18, v0
    390c: 4ea01c13     	mov.16b	v19, v0
    3910: 4ea01c14     	mov.16b	v20, v0
    3914: 4ea01c17     	mov.16b	v23, v0
    3918: 4ea01c1a     	mov.16b	v26, v0
    391c: 4ea01c1d     	mov.16b	v29, v0
    3920: 140002a6     	b	0x43b8 <_mech_compact_f64_products+0x2838>
    3924: 4ea01c04     	mov.16b	v4, v0
    3928: 4ea01c12     	mov.16b	v18, v0
    392c: 4ea01c13     	mov.16b	v19, v0
    3930: 4ea01c14     	mov.16b	v20, v0
    3934: 4ea01c15     	mov.16b	v21, v0
    3938: 4ea01c16     	mov.16b	v22, v0
    393c: 4ea01c17     	mov.16b	v23, v0
    3940: 4ea01c18     	mov.16b	v24, v0
    3944: 4ea01c19     	mov.16b	v25, v0
    3948: 4ea01c1a     	mov.16b	v26, v0
    394c: 4ea01c1c     	mov.16b	v28, v0
    3950: 4ea01c1f     	mov.16b	v31, v0
    3954: 140002b7     	b	0x4430 <_mech_compact_f64_products+0x28b0>
    3958: 4ea01c01     	mov.16b	v1, v0
    395c: 4ea01c02     	mov.16b	v2, v0
    3960: 4ea01c03     	mov.16b	v3, v0
    3964: 4ea01c04     	mov.16b	v4, v0
    3968: 4ea01c05     	mov.16b	v5, v0
    396c: 4ea01c06     	mov.16b	v6, v0
    3970: 4ea01c07     	mov.16b	v7, v0
    3974: 4ea01c16     	mov.16b	v22, v0
    3978: 4ea01c17     	mov.16b	v23, v0
    397c: 4ea01c18     	mov.16b	v24, v0
    3980: 4ea01c19     	mov.16b	v25, v0
    3984: 4ea01c1a     	mov.16b	v26, v0
    3988: 140002c8     	b	0x44a8 <_mech_compact_f64_products+0x2928>
    398c: 4ea01c01     	mov.16b	v1, v0
    3990: 4ea01c02     	mov.16b	v2, v0
    3994: 4ea01c03     	mov.16b	v3, v0
    3998: 4ea01c04     	mov.16b	v4, v0
    399c: 4ea01c05     	mov.16b	v5, v0
    39a0: 4ea01c06     	mov.16b	v6, v0
    39a4: 4ea01c07     	mov.16b	v7, v0
    39a8: 4ea01c12     	mov.16b	v18, v0
    39ac: 4ea01c13     	mov.16b	v19, v0
    39b0: 4ea01c14     	mov.16b	v20, v0
    39b4: 4ea01c15     	mov.16b	v21, v0
    39b8: 4ea01c1d     	mov.16b	v29, v0
    39bc: 140002d9     	b	0x4520 <_mech_compact_f64_products+0x29a0>
    39c0: 4ea01c07     	mov.16b	v7, v0
    39c4: 4ea01c12     	mov.16b	v18, v0
    39c8: 4ea01c13     	mov.16b	v19, v0
    39cc: 4ea01c14     	mov.16b	v20, v0
    39d0: 4ea01c15     	mov.16b	v21, v0
    39d4: 4ea01c16     	mov.16b	v22, v0
    39d8: 4ea01c17     	mov.16b	v23, v0
    39dc: 4ea01c18     	mov.16b	v24, v0
    39e0: 4ea01c19     	mov.16b	v25, v0
    39e4: 4ea01c1a     	mov.16b	v26, v0
    39e8: 4ea01c1c     	mov.16b	v28, v0
    39ec: 4ea01c1f     	mov.16b	v31, v0
    39f0: 140002ea     	b	0x4598 <_mech_compact_f64_products+0x2a18>
    39f4: 4ea01c01     	mov.16b	v1, v0
    39f8: 4ea01c02     	mov.16b	v2, v0
    39fc: 4ea01c03     	mov.16b	v3, v0
    3a00: 4ea01c04     	mov.16b	v4, v0
    3a04: 4ea01c05     	mov.16b	v5, v0
    3a08: 4ea01c06     	mov.16b	v6, v0
    3a0c: 4ea01c17     	mov.16b	v23, v0
    3a10: 4ea01c18     	mov.16b	v24, v0
    3a14: 4ea01c19     	mov.16b	v25, v0
    3a18: 4ea01c1a     	mov.16b	v26, v0
    3a1c: 4ea01c1b     	mov.16b	v27, v0
    3a20: 4ea01c1c     	mov.16b	v28, v0
    3a24: 140002fb     	b	0x4610 <_mech_compact_f64_products+0x2a90>
    3a28: 4ea01c01     	mov.16b	v1, v0
    3a2c: 4ea01c02     	mov.16b	v2, v0
    3a30: 4ea01c03     	mov.16b	v3, v0
    3a34: 4ea01c04     	mov.16b	v4, v0
    3a38: 4ea01c05     	mov.16b	v5, v0
    3a3c: 4ea01c06     	mov.16b	v6, v0
    3a40: 4ea01c07     	mov.16b	v7, v0
    3a44: 4ea01c12     	mov.16b	v18, v0
    3a48: 4ea01c13     	mov.16b	v19, v0
    3a4c: 4ea01c14     	mov.16b	v20, v0
    3a50: 4ea01c15     	mov.16b	v21, v0
    3a54: 4ea01c16     	mov.16b	v22, v0
    3a58: 1400030c     	b	0x4688 <_mech_compact_f64_products+0x2b08>
    3a5c: 4ea01c04     	mov.16b	v4, v0
    3a60: 4ea01c05     	mov.16b	v5, v0
    3a64: 4ea01c07     	mov.16b	v7, v0
    3a68: 4ea01c12     	mov.16b	v18, v0
    3a6c: 4ea01c13     	mov.16b	v19, v0
    3a70: 4ea01c14     	mov.16b	v20, v0
    3a74: 4ea01c15     	mov.16b	v21, v0
    3a78: 4ea01c16     	mov.16b	v22, v0
    3a7c: 4ea01c17     	mov.16b	v23, v0
    3a80: 4ea01c19     	mov.16b	v25, v0
    3a84: 4ea01c1c     	mov.16b	v28, v0
    3a88: 4ea01c1f     	mov.16b	v31, v0
    3a8c: 1400031d     	b	0x4700 <_mech_compact_f64_products+0x2b80>
    3a90: 4ea01c01     	mov.16b	v1, v0
    3a94: 4ea01c02     	mov.16b	v2, v0
    3a98: 4ea01c03     	mov.16b	v3, v0
    3a9c: 4ea01c06     	mov.16b	v6, v0
    3aa0: 4ea01c15     	mov.16b	v21, v0
    3aa4: 4ea01c16     	mov.16b	v22, v0
    3aa8: 4ea01c17     	mov.16b	v23, v0
    3aac: 4ea01c18     	mov.16b	v24, v0
    3ab0: 4ea01c19     	mov.16b	v25, v0
    3ab4: 4ea01c1a     	mov.16b	v26, v0
    3ab8: 4ea01c1b     	mov.16b	v27, v0
    3abc: 4ea01c1e     	mov.16b	v30, v0
    3ac0: 1400032e     	b	0x4778 <_mech_compact_f64_products+0x2bf8>
    3ac4: 4ea01c01     	mov.16b	v1, v0
    3ac8: 4ea01c02     	mov.16b	v2, v0
    3acc: 4ea01c03     	mov.16b	v3, v0
    3ad0: 4ea01c04     	mov.16b	v4, v0
    3ad4: 4ea01c05     	mov.16b	v5, v0
    3ad8: 4ea01c06     	mov.16b	v6, v0
    3adc: 4ea01c07     	mov.16b	v7, v0
    3ae0: 4ea01c12     	mov.16b	v18, v0
    3ae4: 4ea01c13     	mov.16b	v19, v0
    3ae8: 4ea01c14     	mov.16b	v20, v0
    3aec: 4ea01c15     	mov.16b	v21, v0
    3af0: 4ea01c17     	mov.16b	v23, v0
    3af4: 1400033f     	b	0x47f0 <_mech_compact_f64_products+0x2c70>
    3af8: 4ea01c01     	mov.16b	v1, v0
    3afc: 4ea01c02     	mov.16b	v2, v0
    3b00: 4ea01c04     	mov.16b	v4, v0
    3b04: 4ea01c05     	mov.16b	v5, v0
    3b08: 4ea01c07     	mov.16b	v7, v0
    3b0c: 4ea01c12     	mov.16b	v18, v0
    3b10: 4ea01c13     	mov.16b	v19, v0
    3b14: 4ea01c14     	mov.16b	v20, v0
    3b18: 4ea01c16     	mov.16b	v22, v0
    3b1c: 4ea01c19     	mov.16b	v25, v0
    3b20: 4ea01c1c     	mov.16b	v28, v0
    3b24: 4ea01c1f     	mov.16b	v31, v0
    3b28: 14000350     	b	0x4868 <_mech_compact_f64_products+0x2ce8>
    3b2c: 4ea01c03     	mov.16b	v3, v0
    3b30: 4ea01c06     	mov.16b	v6, v0
    3b34: 4ea01c13     	mov.16b	v19, v0
    3b38: 4ea01c14     	mov.16b	v20, v0
    3b3c: 4ea01c15     	mov.16b	v21, v0
    3b40: 4ea01c16     	mov.16b	v22, v0
    3b44: 4ea01c17     	mov.16b	v23, v0
    3b48: 4ea01c18     	mov.16b	v24, v0
    3b4c: 4ea01c19     	mov.16b	v25, v0
    3b50: 4ea01c1a     	mov.16b	v26, v0
    3b54: 4ea01c1b     	mov.16b	v27, v0
    3b58: 4ea01c1e     	mov.16b	v30, v0
    3b5c: 14000361     	b	0x48e0 <_mech_compact_f64_products+0x2d60>
    3b60: 4ea01c01     	mov.16b	v1, v0
    3b64: 4ea01c02     	mov.16b	v2, v0
    3b68: 4ea01c03     	mov.16b	v3, v0
    3b6c: 4ea01c04     	mov.16b	v4, v0
    3b70: 4ea01c05     	mov.16b	v5, v0
    3b74: 4ea01c06     	mov.16b	v6, v0
    3b78: 4ea01c07     	mov.16b	v7, v0
    3b7c: 4ea01c12     	mov.16b	v18, v0
    3b80: 4ea01c14     	mov.16b	v20, v0
    3b84: 4ea01c16     	mov.16b	v22, v0
    3b88: 4ea01c17     	mov.16b	v23, v0
    3b8c: 4ea01c18     	mov.16b	v24, v0
    3b90: 14000372     	b	0x4958 <_mech_compact_f64_products+0x2dd8>
    3b94: 4ea01c01     	mov.16b	v1, v0
    3b98: 4ea01c02     	mov.16b	v2, v0
    3b9c: 4ea01c03     	mov.16b	v3, v0
    3ba0: 4ea01c04     	mov.16b	v4, v0
    3ba4: 4ea01c05     	mov.16b	v5, v0
    3ba8: 4ea01c06     	mov.16b	v6, v0
    3bac: 4ea01c07     	mov.16b	v7, v0
    3bb0: 4ea01c12     	mov.16b	v18, v0
    3bb4: 4ea01c13     	mov.16b	v19, v0
    3bb8: 4ea01c15     	mov.16b	v21, v0
    3bbc: 4ea01c1c     	mov.16b	v28, v0
    3bc0: 4ea01c1f     	mov.16b	v31, v0
    3bc4: 14000383     	b	0x49d0 <_mech_compact_f64_products+0x2e50>
    3bc8: 4ea01c03     	mov.16b	v3, v0
    3bcc: 4ea01c04     	mov.16b	v4, v0
    3bd0: 4ea01c06     	mov.16b	v6, v0
    3bd4: 4ea01c07     	mov.16b	v7, v0
    3bd8: 4ea01c12     	mov.16b	v18, v0
    3bdc: 4ea01c13     	mov.16b	v19, v0
    3be0: 4ea01c14     	mov.16b	v20, v0
    3be4: 4ea01c15     	mov.16b	v21, v0
    3be8: 4ea01c16     	mov.16b	v22, v0
    3bec: 4ea01c18     	mov.16b	v24, v0
    3bf0: 4ea01c1b     	mov.16b	v27, v0
    3bf4: 4ea01c1e     	mov.16b	v30, v0
    3bf8: 14000394     	b	0x4a48 <_mech_compact_f64_products+0x2ec8>
    3bfc: 4ea01c01     	mov.16b	v1, v0
    3c00: 4ea01c02     	mov.16b	v2, v0
    3c04: 4ea01c05     	mov.16b	v5, v0
    3c08: 4ea01c12     	mov.16b	v18, v0
    3c0c: 4ea01c13     	mov.16b	v19, v0
    3c10: 4ea01c14     	mov.16b	v20, v0
    3c14: 4ea01c15     	mov.16b	v21, v0
    3c18: 4ea01c16     	mov.16b	v22, v0
    3c1c: 4ea01c17     	mov.16b	v23, v0
    3c20: 4ea01c1c     	mov.16b	v28, v0
    3c24: 4ea01c1e     	mov.16b	v30, v0
    3c28: 4ea01c1f     	mov.16b	v31, v0
    3c2c: 140003a5     	b	0x4ac0 <_mech_compact_f64_products+0x2f40>
    3c30: 3dc00373     	ldr	q19, [x27]
    3c34: 3dc00772     	ldr	q18, [x27, #16]
    3c38: 3cf36876     	ldr	q22, [x3, x19]
    3c3c: 91004060     	add	x0, x3, #16
    3c40: 3cf36815     	ldr	q21, [x0, x19]
    3c44: 91008060     	add	x0, x3, #32
    3c48: 3cf36814     	ldr	q20, [x0, x19]
    3c4c: 8b060ed6     	add	x22, x22, x6, lsl #3
    3c50: 4fd69277     	fmul.2d	v23, v19, v22[0]
    3c54: 4e77d404     	fadd.2d	v4, v0, v23
    3c58: 4fd69257     	fmul.2d	v23, v18, v22[0]
    3c5c: 4e77d403     	fadd.2d	v3, v0, v23
    3c60: 4fd69a77     	fmul.2d	v23, v19, v22[1]
    3c64: 4e77d401     	fadd.2d	v1, v0, v23
    3c68: 4fd69a56     	fmul.2d	v22, v18, v22[1]
    3c6c: 4e76d402     	fadd.2d	v2, v0, v22
    3c70: 4fd59276     	fmul.2d	v22, v19, v21[0]
    3c74: 4e76d405     	fadd.2d	v5, v0, v22
    3c78: 4fd59256     	fmul.2d	v22, v18, v21[0]
    3c7c: 4e76d41c     	fadd.2d	v28, v0, v22
    3c80: 4fd59a76     	fmul.2d	v22, v19, v21[1]
    3c84: 4e76d41b     	fadd.2d	v27, v0, v22
    3c88: 4fd59a55     	fmul.2d	v21, v18, v21[1]
    3c8c: 4e75d419     	fadd.2d	v25, v0, v21
    3c90: 4fd49275     	fmul.2d	v21, v19, v20[0]
    3c94: 4e75d418     	fadd.2d	v24, v0, v21
    3c98: 4fd49255     	fmul.2d	v21, v18, v20[0]
    3c9c: 4e75d416     	fadd.2d	v22, v0, v21
    3ca0: 4fd49a73     	fmul.2d	v19, v19, v20[1]
    3ca4: 4e73d417     	fadd.2d	v23, v0, v19
    3ca8: 4fd49a52     	fmul.2d	v18, v18, v20[1]
    3cac: 4e72d41a     	fadd.2d	v26, v0, v18
    3cb0: 3dc00b7e     	ldr	q30, [x27, #32]
    3cb4: 3dc00f7d     	ldr	q29, [x27, #48]
    3cb8: 3dc002d2     	ldr	q18, [x22]
    3cbc: 3dc006c8     	ldr	q8, [x22, #16]
    3cc0: 3dc00adf     	ldr	q31, [x22, #32]
    3cc4: 8b060ed6     	add	x22, x22, x6, lsl #3
    3cc8: 4fd293d3     	fmul.2d	v19, v30, v18[0]
    3ccc: 4e73d495     	fadd.2d	v21, v4, v19
    3cd0: 4fd293b3     	fmul.2d	v19, v29, v18[0]
    3cd4: 4e73d474     	fadd.2d	v20, v3, v19
    3cd8: 4fd29bd3     	fmul.2d	v19, v30, v18[1]
    3cdc: 4e73d433     	fadd.2d	v19, v1, v19
    3ce0: 4fd29bb2     	fmul.2d	v18, v29, v18[1]
    3ce4: 4e72d452     	fadd.2d	v18, v2, v18
    3ce8: 4fc893c1     	fmul.2d	v1, v30, v8[0]
    3cec: 4e61d4a7     	fadd.2d	v7, v5, v1
    3cf0: 4fc893a1     	fmul.2d	v1, v29, v8[0]
    3cf4: 4e61d786     	fadd.2d	v6, v28, v1
    3cf8: 4fc89bdc     	fmul.2d	v28, v30, v8[1]
    3cfc: 4e7cd765     	fadd.2d	v5, v27, v28
    3d00: 4fc89bbb     	fmul.2d	v27, v29, v8[1]
    3d04: 4e7bd723     	fadd.2d	v3, v25, v27
    3d08: 4fdf93d9     	fmul.2d	v25, v30, v31[0]
    3d0c: 4e79d702     	fadd.2d	v2, v24, v25
    3d10: 4fdf93b8     	fmul.2d	v24, v29, v31[0]
    3d14: 4e78d6c1     	fadd.2d	v1, v22, v24
    3d18: 4fdf9bd6     	fmul.2d	v22, v30, v31[1]
    3d1c: 4e76d6e4     	fadd.2d	v4, v23, v22
    3d20: 4fdf9bb6     	fmul.2d	v22, v29, v31[1]
    3d24: 4e76d757     	fadd.2d	v23, v26, v22
    3d28: 3dc0137a     	ldr	q26, [x27, #64]
    3d2c: 3dc01779     	ldr	q25, [x27, #80]
    3d30: 3dc002db     	ldr	q27, [x22]
    3d34: 3dc006dd     	ldr	q29, [x22, #16]
    3d38: 3dc00adc     	ldr	q28, [x22, #32]
    3d3c: 8b060ed6     	add	x22, x22, x6, lsl #3
    3d40: 4fdb9356     	fmul.2d	v22, v26, v27[0]
    3d44: 4e76d6b6     	fadd.2d	v22, v21, v22
    3d48: 4fdb9335     	fmul.2d	v21, v25, v27[0]
    3d4c: 4e75d695     	fadd.2d	v21, v20, v21
    3d50: 4fdb9b54     	fmul.2d	v20, v26, v27[1]
    3d54: 4e74d678     	fadd.2d	v24, v19, v20
    3d58: 4fdb9b33     	fmul.2d	v19, v25, v27[1]
    3d5c: 4e73d65b     	fadd.2d	v27, v18, v19
    3d60: 4fdd9353     	fmul.2d	v19, v26, v29[0]
    3d64: 4e73d4fe     	fadd.2d	v30, v7, v19
    3d68: 4fdd9333     	fmul.2d	v19, v25, v29[0]
    3d6c: 4e73d4d4     	fadd.2d	v20, v6, v19
    3d70: 4fdd9b53     	fmul.2d	v19, v26, v29[1]
    3d74: 4e73d4b3     	fadd.2d	v19, v5, v19
    3d78: 4fdd9b3d     	fmul.2d	v29, v25, v29[1]
    3d7c: 4e7dd472     	fadd.2d	v18, v3, v29
    3d80: 4fdc935d     	fmul.2d	v29, v26, v28[0]
    3d84: 4e7dd447     	fadd.2d	v7, v2, v29
    3d88: 4fdc933d     	fmul.2d	v29, v25, v28[0]
    3d8c: 4e7dd426     	fadd.2d	v6, v1, v29
    3d90: 4fdc9b5a     	fmul.2d	v26, v26, v28[1]
    3d94: 4e7ad484     	fadd.2d	v4, v4, v26
    3d98: 4fdc9b39     	fmul.2d	v25, v25, v28[1]
    3d9c: 4e79d6e3     	fadd.2d	v3, v23, v25
    3da0: 3dc01b7d     	ldr	q29, [x27, #96]
    3da4: 3dc01f7c     	ldr	q28, [x27, #112]
    3da8: 3dc002d9     	ldr	q25, [x22]
    3dac: 3dc006d7     	ldr	q23, [x22, #16]
    3db0: 3dc00adf     	ldr	q31, [x22, #32]
    3db4: 8b060ed6     	add	x22, x22, x6, lsl #3
    3db8: 4fd993ba     	fmul.2d	v26, v29, v25[0]
    3dbc: 4e7ad6c1     	fadd.2d	v1, v22, v26
    3dc0: 4fd99396     	fmul.2d	v22, v28, v25[0]
    3dc4: 4e76d6a2     	fadd.2d	v2, v21, v22
    3dc8: 4fd99bb5     	fmul.2d	v21, v29, v25[1]
    3dcc: 4e75d705     	fadd.2d	v5, v24, v21
    3dd0: 4fd99b95     	fmul.2d	v21, v28, v25[1]
    3dd4: 4e75d77b     	fadd.2d	v27, v27, v21
    3dd8: 4fd793b5     	fmul.2d	v21, v29, v23[0]
    3ddc: 4e75d7d9     	fadd.2d	v25, v30, v21
    3de0: 4fd79395     	fmul.2d	v21, v28, v23[0]
    3de4: 4e75d698     	fadd.2d	v24, v20, v21
    3de8: 4fd79bb4     	fmul.2d	v20, v29, v23[1]
    3dec: 4e74d676     	fadd.2d	v22, v19, v20
    3df0: 4fd79b94     	fmul.2d	v20, v28, v23[1]
    3df4: 4e74d655     	fadd.2d	v21, v18, v20
    3df8: 4fdf93b4     	fmul.2d	v20, v29, v31[0]
    3dfc: 4e74d4f7     	fadd.2d	v23, v7, v20
    3e00: 4fdf9394     	fmul.2d	v20, v28, v31[0]
    3e04: 4e74d4da     	fadd.2d	v26, v6, v20
    3e08: 4fdf9bb4     	fmul.2d	v20, v29, v31[1]
    3e0c: 4e74d49d     	fadd.2d	v29, v4, v20
    3e10: 4fdf9b94     	fmul.2d	v20, v28, v31[1]
    3e14: 4e74d474     	fadd.2d	v20, v3, v20
    3e18: 3dc0237e     	ldr	q30, [x27, #128]
    3e1c: 3dc0277c     	ldr	q28, [x27, #144]
    3e20: 3dc002c3     	ldr	q3, [x22]
    3e24: 3dc006c4     	ldr	q4, [x22, #16]
    3e28: 3dc00adf     	ldr	q31, [x22, #32]
    3e2c: 8b060ed6     	add	x22, x22, x6, lsl #3
    3e30: 4fc393c6     	fmul.2d	v6, v30, v3[0]
    3e34: 4e66d433     	fadd.2d	v19, v1, v6
    3e38: 4fc39381     	fmul.2d	v1, v28, v3[0]
    3e3c: 4e61d452     	fadd.2d	v18, v2, v1
    3e40: 4fc39bc1     	fmul.2d	v1, v30, v3[1]
    3e44: 4e61d4a7     	fadd.2d	v7, v5, v1
    3e48: 4fc39b81     	fmul.2d	v1, v28, v3[1]
    3e4c: 4e61d766     	fadd.2d	v6, v27, v1
    3e50: 4fc493db     	fmul.2d	v27, v30, v4[0]
    3e54: 4e7bd725     	fadd.2d	v5, v25, v27
    3e58: 4fc49399     	fmul.2d	v25, v28, v4[0]
    3e5c: 4e79d703     	fadd.2d	v3, v24, v25
    3e60: 4fc49bd8     	fmul.2d	v24, v30, v4[1]
    3e64: 4e78d6c2     	fadd.2d	v2, v22, v24
    3e68: 4fc49b96     	fmul.2d	v22, v28, v4[1]
    3e6c: 4e76d6a1     	fadd.2d	v1, v21, v22
    3e70: 4fdf93d5     	fmul.2d	v21, v30, v31[0]
    3e74: 4e75d6e4     	fadd.2d	v4, v23, v21
    3e78: 4fdf9395     	fmul.2d	v21, v28, v31[0]
    3e7c: 4e75d757     	fadd.2d	v23, v26, v21
    3e80: 4fdf9bd5     	fmul.2d	v21, v30, v31[1]
    3e84: 4e75d7b6     	fadd.2d	v22, v29, v21
    3e88: 4fdf9b95     	fmul.2d	v21, v28, v31[1]
    3e8c: 4e75d695     	fadd.2d	v21, v20, v21
    3e90: 3dc02b7a     	ldr	q26, [x27, #160]
    3e94: 3dc02f79     	ldr	q25, [x27, #176]
    3e98: 3dc002df     	ldr	q31, [x22]
    3e9c: 3dc006dd     	ldr	q29, [x22, #16]
    3ea0: 3dc00adc     	ldr	q28, [x22, #32]
    3ea4: 8b060ed6     	add	x22, x22, x6, lsl #3
    3ea8: 4fdf9358     	fmul.2d	v24, v26, v31[0]
    3eac: 4e78d678     	fadd.2d	v24, v19, v24
    3eb0: 4fdf933b     	fmul.2d	v27, v25, v31[0]
    3eb4: 4e7bd65b     	fadd.2d	v27, v18, v27
    3eb8: 4fdf9b5e     	fmul.2d	v30, v26, v31[1]
    3ebc: 4e7ed4fe     	fadd.2d	v30, v7, v30
    3ec0: 4fdf9b3f     	fmul.2d	v31, v25, v31[1]
    3ec4: 4e7fd4d4     	fadd.2d	v20, v6, v31
    3ec8: 4fdd935f     	fmul.2d	v31, v26, v29[0]
    3ecc: 4e7fd4b3     	fadd.2d	v19, v5, v31
    3ed0: 4fdd933f     	fmul.2d	v31, v25, v29[0]
    3ed4: 4e7fd472     	fadd.2d	v18, v3, v31
    3ed8: 4fdd9b5f     	fmul.2d	v31, v26, v29[1]
    3edc: 4e7fd447     	fadd.2d	v7, v2, v31
    3ee0: 4fdd9b3d     	fmul.2d	v29, v25, v29[1]
    3ee4: 4e7dd426     	fadd.2d	v6, v1, v29
    3ee8: 4fdc935d     	fmul.2d	v29, v26, v28[0]
    3eec: 4e7dd484     	fadd.2d	v4, v4, v29
    3ef0: 4fdc933d     	fmul.2d	v29, v25, v28[0]
    3ef4: 4e7dd6e3     	fadd.2d	v3, v23, v29
    3ef8: 4fdc9b57     	fmul.2d	v23, v26, v28[1]
    3efc: 4e77d6c2     	fadd.2d	v2, v22, v23
    3f00: 4fdc9b36     	fmul.2d	v22, v25, v28[1]
    3f04: 4e76d6a1     	fadd.2d	v1, v21, v22
    3f08: 3dc0337f     	ldr	q31, [x27, #192]
    3f0c: 3dc0377c     	ldr	q28, [x27, #208]
    3f10: 3dc002d7     	ldr	q23, [x22]
    3f14: 3dc006da     	ldr	q26, [x22, #16]
    3f18: 3dc00ac8     	ldr	q8, [x22, #32]
    3f1c: 8b060ed6     	add	x22, x22, x6, lsl #3
    3f20: 4fd793f9     	fmul.2d	v25, v31, v23[0]
    3f24: 4e79d705     	fadd.2d	v5, v24, v25
    3f28: 4fd79398     	fmul.2d	v24, v28, v23[0]
    3f2c: 4e78d77b     	fadd.2d	v27, v27, v24
    3f30: 4fd79bf8     	fmul.2d	v24, v31, v23[1]
    3f34: 4e78d7d9     	fadd.2d	v25, v30, v24
    3f38: 4fd79b97     	fmul.2d	v23, v28, v23[1]
    3f3c: 4e77d698     	fadd.2d	v24, v20, v23
    3f40: 4fda93f7     	fmul.2d	v23, v31, v26[0]
    3f44: 4e77d676     	fadd.2d	v22, v19, v23
    3f48: 4fda9397     	fmul.2d	v23, v28, v26[0]
    3f4c: 4e77d655     	fadd.2d	v21, v18, v23
    3f50: 4fda9bf7     	fmul.2d	v23, v31, v26[1]
    3f54: 4e77d4f7     	fadd.2d	v23, v7, v23
    3f58: 4fda9b9a     	fmul.2d	v26, v28, v26[1]
    3f5c: 4e7ad4da     	fadd.2d	v26, v6, v26
    3f60: 4fc893fd     	fmul.2d	v29, v31, v8[0]
    3f64: 4e7dd49d     	fadd.2d	v29, v4, v29
    3f68: 4fc8939e     	fmul.2d	v30, v28, v8[0]
    3f6c: 4e7ed474     	fadd.2d	v20, v3, v30
    3f70: 4fc89bfe     	fmul.2d	v30, v31, v8[1]
    3f74: 4e7ed453     	fadd.2d	v19, v2, v30
    3f78: 4fc89b9c     	fmul.2d	v28, v28, v8[1]
    3f7c: 4e7cd432     	fadd.2d	v18, v1, v28
    3f80: 3dc03b7e     	ldr	q30, [x27, #224]
    3f84: 3dc03f7c     	ldr	q28, [x27, #240]
    3f88: 3dc002c1     	ldr	q1, [x22]
    3f8c: 3dc006c8     	ldr	q8, [x22, #16]
    3f90: 3dc00adf     	ldr	q31, [x22, #32]
    3f94: 8b060ed6     	add	x22, x22, x6, lsl #3
    3f98: 4fc193c2     	fmul.2d	v2, v30, v1[0]
    3f9c: 4e62d4a7     	fadd.2d	v7, v5, v2
    3fa0: 4fc19382     	fmul.2d	v2, v28, v1[0]
    3fa4: 4e62d766     	fadd.2d	v6, v27, v2
    3fa8: 4fc19bdb     	fmul.2d	v27, v30, v1[1]
    3fac: 4e7bd725     	fadd.2d	v5, v25, v27
    3fb0: 4fc19b99     	fmul.2d	v25, v28, v1[1]
    3fb4: 4e79d703     	fadd.2d	v3, v24, v25
    3fb8: 4fc893d8     	fmul.2d	v24, v30, v8[0]
    3fbc: 4e78d6c2     	fadd.2d	v2, v22, v24
    3fc0: 4fc89398     	fmul.2d	v24, v28, v8[0]
    3fc4: 4e78d6a1     	fadd.2d	v1, v21, v24
    3fc8: 4fc89bd8     	fmul.2d	v24, v30, v8[1]
    3fcc: 4e78d6e4     	fadd.2d	v4, v23, v24
    3fd0: 4fc89b98     	fmul.2d	v24, v28, v8[1]
    3fd4: 4e78d75a     	fadd.2d	v26, v26, v24
    3fd8: 4fdf93d8     	fmul.2d	v24, v30, v31[0]
    3fdc: 4e78d7b9     	fadd.2d	v25, v29, v24
    3fe0: 4fdf9398     	fmul.2d	v24, v28, v31[0]
    3fe4: 4e78d698     	fadd.2d	v24, v20, v24
    3fe8: 4fdf9bdb     	fmul.2d	v27, v30, v31[1]
    3fec: 4e7bd677     	fadd.2d	v23, v19, v27
    3ff0: 4fdf9b9b     	fmul.2d	v27, v28, v31[1]
    3ff4: 4e7bd656     	fadd.2d	v22, v18, v27
    3ff8: 3dc0437c     	ldr	q28, [x27, #256]
    3ffc: 3dc0477b     	ldr	q27, [x27, #272]
    4000: 3dc002d2     	ldr	q18, [x22]
    4004: 3dc006df     	ldr	q31, [x22, #16]
    4008: 3dc00add     	ldr	q29, [x22, #32]
    400c: 8b060ed6     	add	x22, x22, x6, lsl #3
    4010: 4fd2939e     	fmul.2d	v30, v28, v18[0]
    4014: 4e7ed4fe     	fadd.2d	v30, v7, v30
    4018: 4fd29367     	fmul.2d	v7, v27, v18[0]
    401c: 4e67d4d5     	fadd.2d	v21, v6, v7
    4020: 4fd29b86     	fmul.2d	v6, v28, v18[1]
    4024: 4e66d4b4     	fadd.2d	v20, v5, v6
    4028: 4fd29b65     	fmul.2d	v5, v27, v18[1]
    402c: 4e65d473     	fadd.2d	v19, v3, v5
    4030: 4fdf9383     	fmul.2d	v3, v28, v31[0]
    4034: 4e63d452     	fadd.2d	v18, v2, v3
    4038: 4fdf9362     	fmul.2d	v2, v27, v31[0]
    403c: 4e62d427     	fadd.2d	v7, v1, v2
    4040: 4fdf9b81     	fmul.2d	v1, v28, v31[1]
    4044: 4e61d486     	fadd.2d	v6, v4, v1
    4048: 4fdf9b7f     	fmul.2d	v31, v27, v31[1]
    404c: 4e7fd745     	fadd.2d	v5, v26, v31
    4050: 4fdd939a     	fmul.2d	v26, v28, v29[0]
    4054: 4e7ad724     	fadd.2d	v4, v25, v26
    4058: 4fdd9379     	fmul.2d	v25, v27, v29[0]
    405c: 4e79d703     	fadd.2d	v3, v24, v25
    4060: 4fdd9b99     	fmul.2d	v25, v28, v29[1]
    4064: 4e79d6e2     	fadd.2d	v2, v23, v25
    4068: 4fdd9b79     	fmul.2d	v25, v27, v29[1]
    406c: 4e79d6c1     	fadd.2d	v1, v22, v25
    4070: 3dc04b7c     	ldr	q28, [x27, #288]
    4074: 3dc04f7b     	ldr	q27, [x27, #304]
    4078: 3dc002da     	ldr	q26, [x22]
    407c: 3dc006c8     	ldr	q8, [x22, #16]
    4080: 3dc00adf     	ldr	q31, [x22, #32]
    4084: 8b060ed6     	add	x22, x22, x6, lsl #3
    4088: 4fda939d     	fmul.2d	v29, v28, v26[0]
    408c: 4e7dd7d9     	fadd.2d	v25, v30, v29
    4090: 4fda937d     	fmul.2d	v29, v27, v26[0]
    4094: 4e7dd6b8     	fadd.2d	v24, v21, v29
    4098: 4fda9b9d     	fmul.2d	v29, v28, v26[1]
    409c: 4e7dd696     	fadd.2d	v22, v20, v29
    40a0: 4fda9b7a     	fmul.2d	v26, v27, v26[1]
    40a4: 4e7ad675     	fadd.2d	v21, v19, v26
    40a8: 4fc8939a     	fmul.2d	v26, v28, v8[0]
    40ac: 4e7ad657     	fadd.2d	v23, v18, v26
    40b0: 4fc8937a     	fmul.2d	v26, v27, v8[0]
    40b4: 4e7ad4fa     	fadd.2d	v26, v7, v26
    40b8: 4fc89b9d     	fmul.2d	v29, v28, v8[1]
    40bc: 4e7dd4dd     	fadd.2d	v29, v6, v29
    40c0: 4fc89b7e     	fmul.2d	v30, v27, v8[1]
    40c4: 4e7ed4b4     	fadd.2d	v20, v5, v30
    40c8: 4fdf939e     	fmul.2d	v30, v28, v31[0]
    40cc: 4e7ed493     	fadd.2d	v19, v4, v30
    40d0: 4fdf937e     	fmul.2d	v30, v27, v31[0]
    40d4: 4e7ed472     	fadd.2d	v18, v3, v30
    40d8: 4fdf9b9c     	fmul.2d	v28, v28, v31[1]
    40dc: 4e7cd447     	fadd.2d	v7, v2, v28
    40e0: 4fdf9b7b     	fmul.2d	v27, v27, v31[1]
    40e4: 4e7bd426     	fadd.2d	v6, v1, v27
    40e8: 3dc0537f     	ldr	q31, [x27, #320]
    40ec: 3dc0577e     	ldr	q30, [x27, #336]
    40f0: 3dc002db     	ldr	q27, [x22]
    40f4: 3dc006c9     	ldr	q9, [x22, #16]
    40f8: 3dc00ac8     	ldr	q8, [x22, #32]
    40fc: 8b060ed6     	add	x22, x22, x6, lsl #3
    4100: 4fdb93fc     	fmul.2d	v28, v31, v27[0]
    4104: 4e7cd725     	fadd.2d	v5, v25, v28
    4108: 4fdb93dc     	fmul.2d	v28, v30, v27[0]
    410c: 4e7cd703     	fadd.2d	v3, v24, v28
    4110: 4fdb9bfc     	fmul.2d	v28, v31, v27[1]
    4114: 4e7cd6c2     	fadd.2d	v2, v22, v28
    4118: 4fdb9bdb     	fmul.2d	v27, v30, v27[1]
    411c: 4e7bd6a1     	fadd.2d	v1, v21, v27
    4120: 4fc993fb     	fmul.2d	v27, v31, v9[0]
    4124: 4e7bd6e4     	fadd.2d	v4, v23, v27
    4128: 4fc993db     	fmul.2d	v27, v30, v9[0]
    412c: 4e7bd75c     	fadd.2d	v28, v26, v27
    4130: 4fc99bfb     	fmul.2d	v27, v31, v9[1]
    4134: 4e7bd7bb     	fadd.2d	v27, v29, v27
    4138: 4fc99bdd     	fmul.2d	v29, v30, v9[1]
    413c: 4e7dd69a     	fadd.2d	v26, v20, v29
    4140: 4fc893fd     	fmul.2d	v29, v31, v8[0]
    4144: 4e7dd678     	fadd.2d	v24, v19, v29
    4148: 4fc893dd     	fmul.2d	v29, v30, v8[0]
    414c: 4e7dd657     	fadd.2d	v23, v18, v29
    4150: 4fc89bfd     	fmul.2d	v29, v31, v8[1]
    4154: 4e7dd4f6     	fadd.2d	v22, v7, v29
    4158: 4fc89bdd     	fmul.2d	v29, v30, v8[1]
    415c: 4e7dd4d9     	fadd.2d	v25, v6, v29
    4160: 3dc05b7e     	ldr	q30, [x27, #352]
    4164: 3dc05f7d     	ldr	q29, [x27, #368]
    4168: 3dc002c6     	ldr	q6, [x22]
    416c: 3dc006c8     	ldr	q8, [x22, #16]
    4170: 3dc00adf     	ldr	q31, [x22, #32]
    4174: 8b060ed6     	add	x22, x22, x6, lsl #3
    4178: 4fc693c7     	fmul.2d	v7, v30, v6[0]
    417c: 4e67d4b5     	fadd.2d	v21, v5, v7
    4180: 4fc693a5     	fmul.2d	v5, v29, v6[0]
    4184: 4e65d474     	fadd.2d	v20, v3, v5
    4188: 4fc69bc3     	fmul.2d	v3, v30, v6[1]
    418c: 4e63d453     	fadd.2d	v19, v2, v3
    4190: 4fc69ba2     	fmul.2d	v2, v29, v6[1]
    4194: 4e62d432     	fadd.2d	v18, v1, v2
    4198: 4fc893c1     	fmul.2d	v1, v30, v8[0]
    419c: 4e61d487     	fadd.2d	v7, v4, v1
    41a0: 4fc893a1     	fmul.2d	v1, v29, v8[0]
    41a4: 4e61d786     	fadd.2d	v6, v28, v1
    41a8: 4fc89bdc     	fmul.2d	v28, v30, v8[1]
    41ac: 4e7cd765     	fadd.2d	v5, v27, v28
    41b0: 4fc89bbc     	fmul.2d	v28, v29, v8[1]
    41b4: 4e7cd744     	fadd.2d	v4, v26, v28
    41b8: 4fdf93dc     	fmul.2d	v28, v30, v31[0]
    41bc: 4e7cd702     	fadd.2d	v2, v24, v28
    41c0: 4fdf93bc     	fmul.2d	v28, v29, v31[0]
    41c4: 4e7cd6e1     	fadd.2d	v1, v23, v28
    41c8: 4fdf9bdc     	fmul.2d	v28, v30, v31[1]
    41cc: 4e7cd6c3     	fadd.2d	v3, v22, v28
    41d0: 4fdf9bbc     	fmul.2d	v28, v29, v31[1]
    41d4: 4e7cd738     	fadd.2d	v24, v25, v28
    41d8: 3dc0637f     	ldr	q31, [x27, #384]
    41dc: 3dc0677e     	ldr	q30, [x27, #400]
    41e0: 3dc002dd     	ldr	q29, [x22]
    41e4: 3dc006db     	ldr	q27, [x22, #16]
    41e8: 3dc00ad9     	ldr	q25, [x22, #32]
    41ec: 8b060ed6     	add	x22, x22, x6, lsl #3
    41f0: 4fdd93f6     	fmul.2d	v22, v31, v29[0]
    41f4: 4e76d6b6     	fadd.2d	v22, v21, v22
    41f8: 4fdd93d5     	fmul.2d	v21, v30, v29[0]
    41fc: 4e75d695     	fadd.2d	v21, v20, v21
    4200: 4fdd9bf4     	fmul.2d	v20, v31, v29[1]
    4204: 4e74d677     	fadd.2d	v23, v19, v20
    4208: 4fdd9bdd     	fmul.2d	v29, v30, v29[1]
    420c: 4e7dd65a     	fadd.2d	v26, v18, v29
    4210: 4fdb93fd     	fmul.2d	v29, v31, v27[0]
    4214: 4e7dd4fd     	fadd.2d	v29, v7, v29
    4218: 4fdb93c7     	fmul.2d	v7, v30, v27[0]
    421c: 4e67d4d4     	fadd.2d	v20, v6, v7
    4220: 4fdb9be6     	fmul.2d	v6, v31, v27[1]
    4224: 4e66d4b3     	fadd.2d	v19, v5, v6
    4228: 4fdb9bc5     	fmul.2d	v5, v30, v27[1]
    422c: 4e65d492     	fadd.2d	v18, v4, v5
    4230: 4fd993e4     	fmul.2d	v4, v31, v25[0]
    4234: 4e64d447     	fadd.2d	v7, v2, v4
    4238: 4fd993c2     	fmul.2d	v2, v30, v25[0]
    423c: 4e62d426     	fadd.2d	v6, v1, v2
    4240: 4fd99bff     	fmul.2d	v31, v31, v25[1]
    4244: 4e7fd465     	fadd.2d	v5, v3, v31
    4248: 4fd99bde     	fmul.2d	v30, v30, v25[1]
    424c: 4e7ed703     	fadd.2d	v3, v24, v30
    4250: 3dc06b7f     	ldr	q31, [x27, #416]
    4254: 3dc06f7e     	ldr	q30, [x27, #432]
    4258: 3dc002d8     	ldr	q24, [x22]
    425c: 3dc006d9     	ldr	q25, [x22, #16]
    4260: 3dc00adb     	ldr	q27, [x22, #32]
    4264: 8b060ed6     	add	x22, x22, x6, lsl #3
    4268: 4fd893e1     	fmul.2d	v1, v31, v24[0]
    426c: 4e61d6c2     	fadd.2d	v2, v22, v1
    4270: 4fd893c1     	fmul.2d	v1, v30, v24[0]
    4274: 4e61d6a1     	fadd.2d	v1, v21, v1
    4278: 4fd89be4     	fmul.2d	v4, v31, v24[1]
    427c: 4e64d6e4     	fadd.2d	v4, v23, v4
    4280: 4fd89bd5     	fmul.2d	v21, v30, v24[1]
    4284: 4e75d75a     	fadd.2d	v26, v26, v21
    4288: 4fd993f5     	fmul.2d	v21, v31, v25[0]
    428c: 4e75d7b8     	fadd.2d	v24, v29, v21
    4290: 4fd993d5     	fmul.2d	v21, v30, v25[0]
    4294: 4e75d697     	fadd.2d	v23, v20, v21
    4298: 4fd99bf4     	fmul.2d	v20, v31, v25[1]
    429c: 4e74d675     	fadd.2d	v21, v19, v20
    42a0: 4fd99bd3     	fmul.2d	v19, v30, v25[1]
    42a4: 4e73d654     	fadd.2d	v20, v18, v19
    42a8: 4fdb93f2     	fmul.2d	v18, v31, v27[0]
    42ac: 4e72d4f6     	fadd.2d	v22, v7, v18
    42b0: 4fdb93c7     	fmul.2d	v7, v30, v27[0]
    42b4: 4e67d4d9     	fadd.2d	v25, v6, v7
    42b8: 4fdb9bff     	fmul.2d	v31, v31, v27[1]
    42bc: 4e7fd4bc     	fadd.2d	v28, v5, v31
    42c0: 4fdb9bde     	fmul.2d	v30, v30, v27[1]
    42c4: 4e7ed47f     	fadd.2d	v31, v3, v30
    42c8: 3dc0737d     	ldr	q29, [x27, #448]
    42cc: 3dc0777b     	ldr	q27, [x27, #464]
    42d0: 3dc002c5     	ldr	q5, [x22]
    42d4: 3dc006c3     	ldr	q3, [x22, #16]
    42d8: 3dc00ade     	ldr	q30, [x22, #32]
    42dc: 8b060ed6     	add	x22, x22, x6, lsl #3
    42e0: 4fc593a6     	fmul.2d	v6, v29, v5[0]
    42e4: 4e66d453     	fadd.2d	v19, v2, v6
    42e8: 4fc59362     	fmul.2d	v2, v27, v5[0]
    42ec: 4e62d432     	fadd.2d	v18, v1, v2
    42f0: 4fc59ba1     	fmul.2d	v1, v29, v5[1]
    42f4: 4e61d487     	fadd.2d	v7, v4, v1
    42f8: 4fc59b61     	fmul.2d	v1, v27, v5[1]
    42fc: 4e61d746     	fadd.2d	v6, v26, v1
    4300: 4fc393a1     	fmul.2d	v1, v29, v3[0]
    4304: 4e61d705     	fadd.2d	v5, v24, v1
    4308: 4fc39361     	fmul.2d	v1, v27, v3[0]
    430c: 4e61d6e4     	fadd.2d	v4, v23, v1
    4310: 4fc39ba1     	fmul.2d	v1, v29, v3[1]
    4314: 4e61d6a2     	fadd.2d	v2, v21, v1
    4318: 4fc39b61     	fmul.2d	v1, v27, v3[1]
    431c: 4e61d681     	fadd.2d	v1, v20, v1
    4320: 4fde93a3     	fmul.2d	v3, v29, v30[0]
    4324: 4e63d6c3     	fadd.2d	v3, v22, v3
    4328: 4fde9374     	fmul.2d	v20, v27, v30[0]
    432c: 4e74d738     	fadd.2d	v24, v25, v20
    4330: 4fde9bb4     	fmul.2d	v20, v29, v30[1]
    4334: 4e74d796     	fadd.2d	v22, v28, v20
    4338: 4fde9b74     	fmul.2d	v20, v27, v30[1]
    433c: 4e74d7f5     	fadd.2d	v21, v31, v20
    4340: 3dc07b7b     	ldr	q27, [x27, #480]
    4344: 3dc07f79     	ldr	q25, [x27, #496]
    4348: 3dc002d4     	ldr	q20, [x22]
    434c: 3dc006de     	ldr	q30, [x22, #16]
    4350: 3dc00adc     	ldr	q28, [x22, #32]
    4354: 8b060ed6     	add	x22, x22, x6, lsl #3
    4358: 4fd49377     	fmul.2d	v23, v27, v20[0]
    435c: 4e77d677     	fadd.2d	v23, v19, v23
    4360: 4fd49333     	fmul.2d	v19, v25, v20[0]
    4364: 4e73d65a     	fadd.2d	v26, v18, v19
    4368: 4fd49b72     	fmul.2d	v18, v27, v20[1]
    436c: 4e72d4fd     	fadd.2d	v29, v7, v18
    4370: 4fd49b27     	fmul.2d	v7, v25, v20[1]
    4374: 4e67d4d4     	fadd.2d	v20, v6, v7
    4378: 4fde9366     	fmul.2d	v6, v27, v30[0]
    437c: 4e66d4b3     	fadd.2d	v19, v5, v6
    4380: 4fde9325     	fmul.2d	v5, v25, v30[0]
    4384: 4e65d492     	fadd.2d	v18, v4, v5
    4388: 4fde9b64     	fmul.2d	v4, v27, v30[1]
    438c: 4e64d447     	fadd.2d	v7, v2, v4
    4390: 4fde9b22     	fmul.2d	v2, v25, v30[1]
    4394: 4e62d426     	fadd.2d	v6, v1, v2
    4398: 4fdc9361     	fmul.2d	v1, v27, v28[0]
    439c: 4e61d465     	fadd.2d	v5, v3, v1
    43a0: 4fdc9321     	fmul.2d	v1, v25, v28[0]
    43a4: 4e61d703     	fadd.2d	v3, v24, v1
    43a8: 4fdc9b61     	fmul.2d	v1, v27, v28[1]
    43ac: 4e61d6c2     	fadd.2d	v2, v22, v1
    43b0: 4fdc9b21     	fmul.2d	v1, v25, v28[1]
    43b4: 4e61d6a1     	fadd.2d	v1, v21, v1
    43b8: 3dc0837e     	ldr	q30, [x27, #512]
    43bc: 3dc0877b     	ldr	q27, [x27, #528]
    43c0: 3dc002d5     	ldr	q21, [x22]
    43c4: 3dc006d9     	ldr	q25, [x22, #16]
    43c8: 3dc00ac8     	ldr	q8, [x22, #32]
    43cc: 8b060ed6     	add	x22, x22, x6, lsl #3
    43d0: 4fd593c4     	fmul.2d	v4, v30, v21[0]
    43d4: 4e64d6e4     	fadd.2d	v4, v23, v4
    43d8: 4fd59376     	fmul.2d	v22, v27, v21[0]
    43dc: 4e76d75a     	fadd.2d	v26, v26, v22
    43e0: 4fd59bd6     	fmul.2d	v22, v30, v21[1]
    43e4: 4e76d7b8     	fadd.2d	v24, v29, v22
    43e8: 4fd59b75     	fmul.2d	v21, v27, v21[1]
    43ec: 4e75d697     	fadd.2d	v23, v20, v21
    43f0: 4fd993d4     	fmul.2d	v20, v30, v25[0]
    43f4: 4e74d675     	fadd.2d	v21, v19, v20
    43f8: 4fd99373     	fmul.2d	v19, v27, v25[0]
    43fc: 4e73d654     	fadd.2d	v20, v18, v19
    4400: 4fd99bd2     	fmul.2d	v18, v30, v25[1]
    4404: 4e72d4f6     	fadd.2d	v22, v7, v18
    4408: 4fd99b67     	fmul.2d	v7, v27, v25[1]
    440c: 4e67d4d9     	fadd.2d	v25, v6, v7
    4410: 4fc893c6     	fmul.2d	v6, v30, v8[0]
    4414: 4e66d4bc     	fadd.2d	v28, v5, v6
    4418: 4fc89365     	fmul.2d	v5, v27, v8[0]
    441c: 4e65d47f     	fadd.2d	v31, v3, v5
    4420: 4fc89bc3     	fmul.2d	v3, v30, v8[1]
    4424: 4e63d453     	fadd.2d	v19, v2, v3
    4428: 4fc89b62     	fmul.2d	v2, v27, v8[1]
    442c: 4e62d432     	fadd.2d	v18, v1, v2
    4430: 3dc08b7d     	ldr	q29, [x27, #544]
    4434: 3dc08f7b     	ldr	q27, [x27, #560]
    4438: 3dc002c1     	ldr	q1, [x22]
    443c: 3dc006c8     	ldr	q8, [x22, #16]
    4440: 3dc00ade     	ldr	q30, [x22, #32]
    4444: 8b060ed6     	add	x22, x22, x6, lsl #3
    4448: 4fc193a2     	fmul.2d	v2, v29, v1[0]
    444c: 4e62d487     	fadd.2d	v7, v4, v2
    4450: 4fc19362     	fmul.2d	v2, v27, v1[0]
    4454: 4e62d746     	fadd.2d	v6, v26, v2
    4458: 4fc19ba2     	fmul.2d	v2, v29, v1[1]
    445c: 4e62d705     	fadd.2d	v5, v24, v2
    4460: 4fc19b61     	fmul.2d	v1, v27, v1[1]
    4464: 4e61d6e4     	fadd.2d	v4, v23, v1
    4468: 4fc893a1     	fmul.2d	v1, v29, v8[0]
    446c: 4e61d6a2     	fadd.2d	v2, v21, v1
    4470: 4fc89361     	fmul.2d	v1, v27, v8[0]
    4474: 4e61d681     	fadd.2d	v1, v20, v1
    4478: 4fc89ba3     	fmul.2d	v3, v29, v8[1]
    447c: 4e63d6c3     	fadd.2d	v3, v22, v3
    4480: 4fc89b74     	fmul.2d	v20, v27, v8[1]
    4484: 4e74d73a     	fadd.2d	v26, v25, v20
    4488: 4fde93b4     	fmul.2d	v20, v29, v30[0]
    448c: 4e74d799     	fadd.2d	v25, v28, v20
    4490: 4fde9374     	fmul.2d	v20, v27, v30[0]
    4494: 4e74d7f8     	fadd.2d	v24, v31, v20
    4498: 4fde9bb4     	fmul.2d	v20, v29, v30[1]
    449c: 4e74d677     	fadd.2d	v23, v19, v20
    44a0: 4fde9b73     	fmul.2d	v19, v27, v30[1]
    44a4: 4e73d656     	fadd.2d	v22, v18, v19
    44a8: 3dc0937c     	ldr	q28, [x27, #576]
    44ac: 3dc0977b     	ldr	q27, [x27, #592]
    44b0: 3dc002d2     	ldr	q18, [x22]
    44b4: 3dc006df     	ldr	q31, [x22, #16]
    44b8: 3dc00ade     	ldr	q30, [x22, #32]
    44bc: 8b060ed6     	add	x22, x22, x6, lsl #3
    44c0: 4fd29393     	fmul.2d	v19, v28, v18[0]
    44c4: 4e73d4fd     	fadd.2d	v29, v7, v19
    44c8: 4fd29367     	fmul.2d	v7, v27, v18[0]
    44cc: 4e67d4d5     	fadd.2d	v21, v6, v7
    44d0: 4fd29b86     	fmul.2d	v6, v28, v18[1]
    44d4: 4e66d4b4     	fadd.2d	v20, v5, v6
    44d8: 4fd29b65     	fmul.2d	v5, v27, v18[1]
    44dc: 4e65d493     	fadd.2d	v19, v4, v5
    44e0: 4fdf9384     	fmul.2d	v4, v28, v31[0]
    44e4: 4e64d452     	fadd.2d	v18, v2, v4
    44e8: 4fdf9362     	fmul.2d	v2, v27, v31[0]
    44ec: 4e62d427     	fadd.2d	v7, v1, v2
    44f0: 4fdf9b81     	fmul.2d	v1, v28, v31[1]
    44f4: 4e61d466     	fadd.2d	v6, v3, v1
    44f8: 4fdf9b61     	fmul.2d	v1, v27, v31[1]
    44fc: 4e61d745     	fadd.2d	v5, v26, v1
    4500: 4fde9381     	fmul.2d	v1, v28, v30[0]
    4504: 4e61d724     	fadd.2d	v4, v25, v1
    4508: 4fde9361     	fmul.2d	v1, v27, v30[0]
    450c: 4e61d703     	fadd.2d	v3, v24, v1
    4510: 4fde9b81     	fmul.2d	v1, v28, v30[1]
    4514: 4e61d6e2     	fadd.2d	v2, v23, v1
    4518: 4fde9b61     	fmul.2d	v1, v27, v30[1]
    451c: 4e61d6c1     	fadd.2d	v1, v22, v1
    4520: 3dc09b7e     	ldr	q30, [x27, #608]
    4524: 3dc09f7b     	ldr	q27, [x27, #624]
    4528: 3dc002d6     	ldr	q22, [x22]
    452c: 3dc006df     	ldr	q31, [x22, #16]
    4530: 3dc00ac8     	ldr	q8, [x22, #32]
    4534: 8b060ed6     	add	x22, x22, x6, lsl #3
    4538: 4fd693d7     	fmul.2d	v23, v30, v22[0]
    453c: 4e77d7ba     	fadd.2d	v26, v29, v23
    4540: 4fd69377     	fmul.2d	v23, v27, v22[0]
    4544: 4e77d6b8     	fadd.2d	v24, v21, v23
    4548: 4fd69bd5     	fmul.2d	v21, v30, v22[1]
    454c: 4e75d697     	fadd.2d	v23, v20, v21
    4550: 4fd69b74     	fmul.2d	v20, v27, v22[1]
    4554: 4e74d675     	fadd.2d	v21, v19, v20
    4558: 4fdf93d3     	fmul.2d	v19, v30, v31[0]
    455c: 4e73d656     	fadd.2d	v22, v18, v19
    4560: 4fdf9372     	fmul.2d	v18, v27, v31[0]
    4564: 4e72d4f9     	fadd.2d	v25, v7, v18
    4568: 4fdf9bc7     	fmul.2d	v7, v30, v31[1]
    456c: 4e67d4dc     	fadd.2d	v28, v6, v7
    4570: 4fdf9b66     	fmul.2d	v6, v27, v31[1]
    4574: 4e66d4bf     	fadd.2d	v31, v5, v6
    4578: 4fc893c5     	fmul.2d	v5, v30, v8[0]
    457c: 4e65d494     	fadd.2d	v20, v4, v5
    4580: 4fc89364     	fmul.2d	v4, v27, v8[0]
    4584: 4e64d473     	fadd.2d	v19, v3, v4
    4588: 4fc89bc3     	fmul.2d	v3, v30, v8[1]
    458c: 4e63d452     	fadd.2d	v18, v2, v3
    4590: 4fc89b62     	fmul.2d	v2, v27, v8[1]
    4594: 4e62d427     	fadd.2d	v7, v1, v2
    4598: 3dc0a37e     	ldr	q30, [x27, #640]
    459c: 3dc0a77d     	ldr	q29, [x27, #656]
    45a0: 3dc002c1     	ldr	q1, [x22]
    45a4: 3dc006db     	ldr	q27, [x22, #16]
    45a8: 3dc00ac8     	ldr	q8, [x22, #32]
    45ac: 8b060ed6     	add	x22, x22, x6, lsl #3
    45b0: 4fc193c2     	fmul.2d	v2, v30, v1[0]
    45b4: 4e62d745     	fadd.2d	v5, v26, v2
    45b8: 4fc193a2     	fmul.2d	v2, v29, v1[0]
    45bc: 4e62d704     	fadd.2d	v4, v24, v2
    45c0: 4fc19bc2     	fmul.2d	v2, v30, v1[1]
    45c4: 4e62d6e2     	fadd.2d	v2, v23, v2
    45c8: 4fc19ba1     	fmul.2d	v1, v29, v1[1]
    45cc: 4e61d6a1     	fadd.2d	v1, v21, v1
    45d0: 4fdb93c3     	fmul.2d	v3, v30, v27[0]
    45d4: 4e63d6c3     	fadd.2d	v3, v22, v3
    45d8: 4fdb93a6     	fmul.2d	v6, v29, v27[0]
    45dc: 4e66d726     	fadd.2d	v6, v25, v6
    45e0: 4fdb9bd5     	fmul.2d	v21, v30, v27[1]
    45e4: 4e75d79c     	fadd.2d	v28, v28, v21
    45e8: 4fdb9bb5     	fmul.2d	v21, v29, v27[1]
    45ec: 4e75d7fb     	fadd.2d	v27, v31, v21
    45f0: 4fc893d5     	fmul.2d	v21, v30, v8[0]
    45f4: 4e75d69a     	fadd.2d	v26, v20, v21
    45f8: 4fc893b4     	fmul.2d	v20, v29, v8[0]
    45fc: 4e74d679     	fadd.2d	v25, v19, v20
    4600: 4fc89bd3     	fmul.2d	v19, v30, v8[1]
    4604: 4e73d657     	fadd.2d	v23, v18, v19
    4608: 4fc89bb2     	fmul.2d	v18, v29, v8[1]
    460c: 4e72d4f8     	fadd.2d	v24, v7, v18
    4610: 3dc0ab7e     	ldr	q30, [x27, #672]
    4614: 3dc0af7d     	ldr	q29, [x27, #688]
    4618: 3dc002c7     	ldr	q7, [x22]
    461c: 3dc006c8     	ldr	q8, [x22, #16]
    4620: 3dc00adf     	ldr	q31, [x22, #32]
    4624: 8b060ed6     	add	x22, x22, x6, lsl #3
    4628: 4fc793d2     	fmul.2d	v18, v30, v7[0]
    462c: 4e72d4b6     	fadd.2d	v22, v5, v18
    4630: 4fc793a5     	fmul.2d	v5, v29, v7[0]
    4634: 4e65d495     	fadd.2d	v21, v4, v5
    4638: 4fc79bc4     	fmul.2d	v4, v30, v7[1]
    463c: 4e64d454     	fadd.2d	v20, v2, v4
    4640: 4fc79ba2     	fmul.2d	v2, v29, v7[1]
    4644: 4e62d433     	fadd.2d	v19, v1, v2
    4648: 4fc893c1     	fmul.2d	v1, v30, v8[0]
    464c: 4e61d472     	fadd.2d	v18, v3, v1
    4650: 4fc893a1     	fmul.2d	v1, v29, v8[0]
    4654: 4e61d4c7     	fadd.2d	v7, v6, v1
    4658: 4fc89bc1     	fmul.2d	v1, v30, v8[1]
    465c: 4e61d785     	fadd.2d	v5, v28, v1
    4660: 4fc89ba1     	fmul.2d	v1, v29, v8[1]
    4664: 4e61d764     	fadd.2d	v4, v27, v1
    4668: 4fdf93c1     	fmul.2d	v1, v30, v31[0]
    466c: 4e61d743     	fadd.2d	v3, v26, v1
    4670: 4fdf93a1     	fmul.2d	v1, v29, v31[0]
    4674: 4e61d721     	fadd.2d	v1, v25, v1
    4678: 4fdf9bc2     	fmul.2d	v2, v30, v31[1]
    467c: 4e62d6e2     	fadd.2d	v2, v23, v2
    4680: 4fdf9ba6     	fmul.2d	v6, v29, v31[1]
    4684: 4e66d706     	fadd.2d	v6, v24, v6
    4688: 3dc0b37a     	ldr	q26, [x27, #704]
    468c: 3dc0b778     	ldr	q24, [x27, #720]
    4690: 3dc002d9     	ldr	q25, [x22]
    4694: 3dc006dd     	ldr	q29, [x22, #16]
    4698: 3dc00adb     	ldr	q27, [x22, #32]
    469c: 8b060ed6     	add	x22, x22, x6, lsl #3
    46a0: 4fd99357     	fmul.2d	v23, v26, v25[0]
    46a4: 4e77d6d7     	fadd.2d	v23, v22, v23
    46a8: 4fd99316     	fmul.2d	v22, v24, v25[0]
    46ac: 4e76d6b5     	fadd.2d	v21, v21, v22
    46b0: 4fd99b56     	fmul.2d	v22, v26, v25[1]
    46b4: 4e76d696     	fadd.2d	v22, v20, v22
    46b8: 4fd99b14     	fmul.2d	v20, v24, v25[1]
    46bc: 4e74d679     	fadd.2d	v25, v19, v20
    46c0: 4fdd9353     	fmul.2d	v19, v26, v29[0]
    46c4: 4e73d65c     	fadd.2d	v28, v18, v19
    46c8: 4fdd9312     	fmul.2d	v18, v24, v29[0]
    46cc: 4e72d4ff     	fadd.2d	v31, v7, v18
    46d0: 4fdd9b47     	fmul.2d	v7, v26, v29[1]
    46d4: 4e67d4b4     	fadd.2d	v20, v5, v7
    46d8: 4fdd9b05     	fmul.2d	v5, v24, v29[1]
    46dc: 4e65d493     	fadd.2d	v19, v4, v5
    46e0: 4fdb9344     	fmul.2d	v4, v26, v27[0]
    46e4: 4e64d472     	fadd.2d	v18, v3, v4
    46e8: 4fdb9303     	fmul.2d	v3, v24, v27[0]
    46ec: 4e63d427     	fadd.2d	v7, v1, v3
    46f0: 4fdb9b41     	fmul.2d	v1, v26, v27[1]
    46f4: 4e61d445     	fadd.2d	v5, v2, v1
    46f8: 4fdb9b01     	fmul.2d	v1, v24, v27[1]
    46fc: 4e61d4c4     	fadd.2d	v4, v6, v1
    4700: 3dc0bb7b     	ldr	q27, [x27, #736]
    4704: 3dc0bf7d     	ldr	q29, [x27, #752]
    4708: 3dc002c6     	ldr	q6, [x22]
    470c: 3dc006d8     	ldr	q24, [x22, #16]
    4710: 3dc00ade     	ldr	q30, [x22, #32]
    4714: 8b060ed6     	add	x22, x22, x6, lsl #3
    4718: 4fc69361     	fmul.2d	v1, v27, v6[0]
    471c: 4e61d6e2     	fadd.2d	v2, v23, v1
    4720: 4fc693a1     	fmul.2d	v1, v29, v6[0]
    4724: 4e61d6a1     	fadd.2d	v1, v21, v1
    4728: 4fc69b63     	fmul.2d	v3, v27, v6[1]
    472c: 4e63d6c3     	fadd.2d	v3, v22, v3
    4730: 4fc69ba6     	fmul.2d	v6, v29, v6[1]
    4734: 4e66d726     	fadd.2d	v6, v25, v6
    4738: 4fd89375     	fmul.2d	v21, v27, v24[0]
    473c: 4e75d79a     	fadd.2d	v26, v28, v21
    4740: 4fd893b5     	fmul.2d	v21, v29, v24[0]
    4744: 4e75d7f9     	fadd.2d	v25, v31, v21
    4748: 4fd89b75     	fmul.2d	v21, v27, v24[1]
    474c: 4e75d697     	fadd.2d	v23, v20, v21
    4750: 4fd89bb4     	fmul.2d	v20, v29, v24[1]
    4754: 4e74d676     	fadd.2d	v22, v19, v20
    4758: 4fde9373     	fmul.2d	v19, v27, v30[0]
    475c: 4e73d655     	fadd.2d	v21, v18, v19
    4760: 4fde93b2     	fmul.2d	v18, v29, v30[0]
    4764: 4e72d4f8     	fadd.2d	v24, v7, v18
    4768: 4fde9b67     	fmul.2d	v7, v27, v30[1]
    476c: 4e67d4bb     	fadd.2d	v27, v5, v7
    4770: 4fde9ba5     	fmul.2d	v5, v29, v30[1]
    4774: 4e65d49e     	fadd.2d	v30, v4, v5
    4778: 3dc0c37d     	ldr	q29, [x27, #768]
    477c: 3dc0c77c     	ldr	q28, [x27, #784]
    4780: 3dc002c4     	ldr	q4, [x22]
    4784: 3dc006c8     	ldr	q8, [x22, #16]
    4788: 3dc00adf     	ldr	q31, [x22, #32]
    478c: 8b060ed6     	add	x22, x22, x6, lsl #3
    4790: 4fc493a5     	fmul.2d	v5, v29, v4[0]
    4794: 4e65d454     	fadd.2d	v20, v2, v5
    4798: 4fc49382     	fmul.2d	v2, v28, v4[0]
    479c: 4e62d433     	fadd.2d	v19, v1, v2
    47a0: 4fc49ba1     	fmul.2d	v1, v29, v4[1]
    47a4: 4e61d472     	fadd.2d	v18, v3, v1
    47a8: 4fc49b81     	fmul.2d	v1, v28, v4[1]
    47ac: 4e61d4c7     	fadd.2d	v7, v6, v1
    47b0: 4fc893a1     	fmul.2d	v1, v29, v8[0]
    47b4: 4e61d745     	fadd.2d	v5, v26, v1
    47b8: 4fc89381     	fmul.2d	v1, v28, v8[0]
    47bc: 4e61d724     	fadd.2d	v4, v25, v1
    47c0: 4fc89ba1     	fmul.2d	v1, v29, v8[1]
    47c4: 4e61d6e3     	fadd.2d	v3, v23, v1
    47c8: 4fc89b81     	fmul.2d	v1, v28, v8[1]
    47cc: 4e61d6c1     	fadd.2d	v1, v22, v1
    47d0: 4fdf93a2     	fmul.2d	v2, v29, v31[0]
    47d4: 4e62d6a2     	fadd.2d	v2, v21, v2
    47d8: 4fdf9386     	fmul.2d	v6, v28, v31[0]
    47dc: 4e66d706     	fadd.2d	v6, v24, v6
    47e0: 4fdf9bb5     	fmul.2d	v21, v29, v31[1]
    47e4: 4e75d777     	fadd.2d	v23, v27, v21
    47e8: 4fdf9b95     	fmul.2d	v21, v28, v31[1]
    47ec: 4e75d7d5     	fadd.2d	v21, v30, v21
    47f0: 3dc0cb7a     	ldr	q26, [x27, #800]
    47f4: 3dc0cf78     	ldr	q24, [x27, #816]
    47f8: 3dc002de     	ldr	q30, [x22]
    47fc: 3dc006dd     	ldr	q29, [x22, #16]
    4800: 3dc00adb     	ldr	q27, [x22, #32]
    4804: 8b060ed6     	add	x22, x22, x6, lsl #3
    4808: 4fde9356     	fmul.2d	v22, v26, v30[0]
    480c: 4e76d696     	fadd.2d	v22, v20, v22
    4810: 4fde9314     	fmul.2d	v20, v24, v30[0]
    4814: 4e74d679     	fadd.2d	v25, v19, v20
    4818: 4fde9b53     	fmul.2d	v19, v26, v30[1]
    481c: 4e73d65c     	fadd.2d	v28, v18, v19
    4820: 4fde9b12     	fmul.2d	v18, v24, v30[1]
    4824: 4e72d4ff     	fadd.2d	v31, v7, v18
    4828: 4fdd9347     	fmul.2d	v7, v26, v29[0]
    482c: 4e67d4b4     	fadd.2d	v20, v5, v7
    4830: 4fdd9305     	fmul.2d	v5, v24, v29[0]
    4834: 4e65d493     	fadd.2d	v19, v4, v5
    4838: 4fdd9b44     	fmul.2d	v4, v26, v29[1]
    483c: 4e64d472     	fadd.2d	v18, v3, v4
    4840: 4fdd9b03     	fmul.2d	v3, v24, v29[1]
    4844: 4e63d427     	fadd.2d	v7, v1, v3
    4848: 4fdb9341     	fmul.2d	v1, v26, v27[0]
    484c: 4e61d445     	fadd.2d	v5, v2, v1
    4850: 4fdb9301     	fmul.2d	v1, v24, v27[0]
    4854: 4e61d4c4     	fadd.2d	v4, v6, v1
    4858: 4fdb9b41     	fmul.2d	v1, v26, v27[1]
    485c: 4e61d6e2     	fadd.2d	v2, v23, v1
    4860: 4fdb9b01     	fmul.2d	v1, v24, v27[1]
    4864: 4e61d6a1     	fadd.2d	v1, v21, v1
    4868: 3dc0d368     	ldr	q8, [x27, #832]
    486c: 3dc0d77d     	ldr	q29, [x27, #848]
    4870: 3dc002d5     	ldr	q21, [x22]
    4874: 3dc006d8     	ldr	q24, [x22, #16]
    4878: 3dc00ac9     	ldr	q9, [x22, #32]
    487c: 8b060ed6     	add	x22, x22, x6, lsl #3
    4880: 4fd59103     	fmul.2d	v3, v8, v21[0]
    4884: 4e63d6c3     	fadd.2d	v3, v22, v3
    4888: 4fd593a6     	fmul.2d	v6, v29, v21[0]
    488c: 4e66d726     	fadd.2d	v6, v25, v6
    4890: 4fd59916     	fmul.2d	v22, v8, v21[1]
    4894: 4e76d79a     	fadd.2d	v26, v28, v22
    4898: 4fd59bb5     	fmul.2d	v21, v29, v21[1]
    489c: 4e75d7f9     	fadd.2d	v25, v31, v21
    48a0: 4fd89115     	fmul.2d	v21, v8, v24[0]
    48a4: 4e75d697     	fadd.2d	v23, v20, v21
    48a8: 4fd893b4     	fmul.2d	v20, v29, v24[0]
    48ac: 4e74d676     	fadd.2d	v22, v19, v20
    48b0: 4fd89913     	fmul.2d	v19, v8, v24[1]
    48b4: 4e73d655     	fadd.2d	v21, v18, v19
    48b8: 4fd89bb2     	fmul.2d	v18, v29, v24[1]
    48bc: 4e72d4f8     	fadd.2d	v24, v7, v18
    48c0: 4fc99107     	fmul.2d	v7, v8, v9[0]
    48c4: 4e67d4bb     	fadd.2d	v27, v5, v7
    48c8: 4fc993a5     	fmul.2d	v5, v29, v9[0]
    48cc: 4e65d49e     	fadd.2d	v30, v4, v5
    48d0: 4fc99904     	fmul.2d	v4, v8, v9[1]
    48d4: 4e64d454     	fadd.2d	v20, v2, v4
    48d8: 4fc99ba2     	fmul.2d	v2, v29, v9[1]
    48dc: 4e62d433     	fadd.2d	v19, v1, v2
    48e0: 3dc0db7d     	ldr	q29, [x27, #864]
    48e4: 3dc0df7c     	ldr	q28, [x27, #880]
    48e8: 3dc002c1     	ldr	q1, [x22]
    48ec: 3dc006c5     	ldr	q5, [x22, #16]
    48f0: 3dc00adf     	ldr	q31, [x22, #32]
    48f4: 8b060ed6     	add	x22, x22, x6, lsl #3
    48f8: 4fc193a2     	fmul.2d	v2, v29, v1[0]
    48fc: 4e62d472     	fadd.2d	v18, v3, v2
    4900: 4fc19382     	fmul.2d	v2, v28, v1[0]
    4904: 4e62d4c7     	fadd.2d	v7, v6, v2
    4908: 4fc19ba2     	fmul.2d	v2, v29, v1[1]
    490c: 4e62d746     	fadd.2d	v6, v26, v2
    4910: 4fc19b81     	fmul.2d	v1, v28, v1[1]
    4914: 4e61d724     	fadd.2d	v4, v25, v1
    4918: 4fc593a1     	fmul.2d	v1, v29, v5[0]
    491c: 4e61d6e3     	fadd.2d	v3, v23, v1
    4920: 4fc59381     	fmul.2d	v1, v28, v5[0]
    4924: 4e61d6c1     	fadd.2d	v1, v22, v1
    4928: 4fc59ba2     	fmul.2d	v2, v29, v5[1]
    492c: 4e62d6a2     	fadd.2d	v2, v21, v2
    4930: 4fc59b85     	fmul.2d	v5, v28, v5[1]
    4934: 4e65d705     	fadd.2d	v5, v24, v5
    4938: 4fdf93b5     	fmul.2d	v21, v29, v31[0]
    493c: 4e75d778     	fadd.2d	v24, v27, v21
    4940: 4fdf9395     	fmul.2d	v21, v28, v31[0]
    4944: 4e75d7d7     	fadd.2d	v23, v30, v21
    4948: 4fdf9bb5     	fmul.2d	v21, v29, v31[1]
    494c: 4e75d696     	fadd.2d	v22, v20, v21
    4950: 4fdf9b94     	fmul.2d	v20, v28, v31[1]
    4954: 4e74d674     	fadd.2d	v20, v19, v20
    4958: 3dc0e37a     	ldr	q26, [x27, #896]
    495c: 3dc0e779     	ldr	q25, [x27, #912]
    4960: 3dc002d5     	ldr	q21, [x22]
    4964: 3dc006dd     	ldr	q29, [x22, #16]
    4968: 3dc00adb     	ldr	q27, [x22, #32]
    496c: 8b060ed6     	add	x22, x22, x6, lsl #3
    4970: 4fd59353     	fmul.2d	v19, v26, v21[0]
    4974: 4e73d65c     	fadd.2d	v28, v18, v19
    4978: 4fd59332     	fmul.2d	v18, v25, v21[0]
    497c: 4e72d4ff     	fadd.2d	v31, v7, v18
    4980: 4fd59b47     	fmul.2d	v7, v26, v21[1]
    4984: 4e67d4d3     	fadd.2d	v19, v6, v7
    4988: 4fd59b26     	fmul.2d	v6, v25, v21[1]
    498c: 4e66d492     	fadd.2d	v18, v4, v6
    4990: 4fdd9344     	fmul.2d	v4, v26, v29[0]
    4994: 4e64d475     	fadd.2d	v21, v3, v4
    4998: 4fdd9323     	fmul.2d	v3, v25, v29[0]
    499c: 4e63d427     	fadd.2d	v7, v1, v3
    49a0: 4fdd9b41     	fmul.2d	v1, v26, v29[1]
    49a4: 4e61d446     	fadd.2d	v6, v2, v1
    49a8: 4fdd9b21     	fmul.2d	v1, v25, v29[1]
    49ac: 4e61d4a5     	fadd.2d	v5, v5, v1
    49b0: 4fdb9341     	fmul.2d	v1, v26, v27[0]
    49b4: 4e61d704     	fadd.2d	v4, v24, v1
    49b8: 4fdb9321     	fmul.2d	v1, v25, v27[0]
    49bc: 4e61d6e3     	fadd.2d	v3, v23, v1
    49c0: 4fdb9b41     	fmul.2d	v1, v26, v27[1]
    49c4: 4e61d6c2     	fadd.2d	v2, v22, v1
    49c8: 4fdb9b21     	fmul.2d	v1, v25, v27[1]
    49cc: 4e61d681     	fadd.2d	v1, v20, v1
    49d0: 3dc0eb79     	ldr	q25, [x27, #928]
    49d4: 3dc0ef77     	ldr	q23, [x27, #944]
    49d8: 3dc002d8     	ldr	q24, [x22]
    49dc: 3dc006dd     	ldr	q29, [x22, #16]
    49e0: 3dc00ada     	ldr	q26, [x22, #32]
    49e4: 8b060ed6     	add	x22, x22, x6, lsl #3
    49e8: 4fd89334     	fmul.2d	v20, v25, v24[0]
    49ec: 4e74d796     	fadd.2d	v22, v28, v20
    49f0: 4fd892f4     	fmul.2d	v20, v23, v24[0]
    49f4: 4e74d7f4     	fadd.2d	v20, v31, v20
    49f8: 4fd89b3b     	fmul.2d	v27, v25, v24[1]
    49fc: 4e7bd673     	fadd.2d	v19, v19, v27
    4a00: 4fd89af8     	fmul.2d	v24, v23, v24[1]
    4a04: 4e78d652     	fadd.2d	v18, v18, v24
    4a08: 4fdd9338     	fmul.2d	v24, v25, v29[0]
    4a0c: 4e78d6b5     	fadd.2d	v21, v21, v24
    4a10: 4fdd92f8     	fmul.2d	v24, v23, v29[0]
    4a14: 4e78d4f8     	fadd.2d	v24, v7, v24
    4a18: 4fdd9b27     	fmul.2d	v7, v25, v29[1]
    4a1c: 4e67d4db     	fadd.2d	v27, v6, v7
    4a20: 4fdd9ae6     	fmul.2d	v6, v23, v29[1]
    4a24: 4e66d4be     	fadd.2d	v30, v5, v6
    4a28: 4fda9325     	fmul.2d	v5, v25, v26[0]
    4a2c: 4e65d487     	fadd.2d	v7, v4, v5
    4a30: 4fda92e4     	fmul.2d	v4, v23, v26[0]
    4a34: 4e64d466     	fadd.2d	v6, v3, v4
    4a38: 4fda9b23     	fmul.2d	v3, v25, v26[1]
    4a3c: 4e63d444     	fadd.2d	v4, v2, v3
    4a40: 4fda9ae2     	fmul.2d	v2, v23, v26[1]
    4a44: 4e62d423     	fadd.2d	v3, v1, v2
    4a48: 3dc0f379     	ldr	q25, [x27, #960]
    4a4c: 3dc0f777     	ldr	q23, [x27, #976]
    4a50: 3dc002c2     	ldr	q2, [x22]
    4a54: 3dc006dd     	ldr	q29, [x22, #16]
    4a58: 3dc00ada     	ldr	q26, [x22, #32]
    4a5c: 8b060ed6     	add	x22, x22, x6, lsl #3
    4a60: 4fc29321     	fmul.2d	v1, v25, v2[0]
    4a64: 4e61d6d6     	fadd.2d	v22, v22, v1
    4a68: 4fc292e1     	fmul.2d	v1, v23, v2[0]
    4a6c: 4e61d681     	fadd.2d	v1, v20, v1
    4a70: 4fc29b25     	fmul.2d	v5, v25, v2[1]
    4a74: 4e65d674     	fadd.2d	v20, v19, v5
    4a78: 4fc29ae2     	fmul.2d	v2, v23, v2[1]
    4a7c: 4e62d642     	fadd.2d	v2, v18, v2
    4a80: 4fdd9325     	fmul.2d	v5, v25, v29[0]
    4a84: 4e65d6b5     	fadd.2d	v21, v21, v5
    4a88: 4fdd92e5     	fmul.2d	v5, v23, v29[0]
    4a8c: 4e65d705     	fadd.2d	v5, v24, v5
    4a90: 4fdd9b32     	fmul.2d	v18, v25, v29[1]
    4a94: 4e72d77c     	fadd.2d	v28, v27, v18
    4a98: 4fdd9af2     	fmul.2d	v18, v23, v29[1]
    4a9c: 4e72d7d2     	fadd.2d	v18, v30, v18
    4aa0: 4fda9333     	fmul.2d	v19, v25, v26[0]
    4aa4: 4e73d4fe     	fadd.2d	v30, v7, v19
    4aa8: 4fda92e7     	fmul.2d	v7, v23, v26[0]
    4aac: 4e67d4d3     	fadd.2d	v19, v6, v7
    4ab0: 4fda9b26     	fmul.2d	v6, v25, v26[1]
    4ab4: 4e66d49f     	fadd.2d	v31, v4, v6
    4ab8: 4fda9ae4     	fmul.2d	v4, v23, v26[1]
    4abc: 4e64d477     	fadd.2d	v23, v3, v4
    4ac0: 3dc0fb66     	ldr	q6, [x27, #992]
    4ac4: 3dc0ff78     	ldr	q24, [x27, #1008]
    4ac8: 3dc002c4     	ldr	q4, [x22]
    4acc: 3dc006c3     	ldr	q3, [x22, #16]
    4ad0: 3dc00add     	ldr	q29, [x22, #32]
    4ad4: 4fc490c7     	fmul.2d	v7, v6, v4[0]
    4ad8: 4e67d6db     	fadd.2d	v27, v22, v7
    4adc: 4fc498c7     	fmul.2d	v7, v6, v4[1]
    4ae0: 4e67d69a     	fadd.2d	v26, v20, v7
    4ae4: 4fc390c7     	fmul.2d	v7, v6, v3[0]
    4ae8: 4e67d6b9     	fadd.2d	v25, v21, v7
    4aec: 4fc398c7     	fmul.2d	v7, v6, v3[1]
    4af0: 4e67d796     	fadd.2d	v22, v28, v7
    4af4: 4fdd90c7     	fmul.2d	v7, v6, v29[0]
    4af8: 4e67d7d5     	fadd.2d	v21, v30, v7
    4afc: 4fdd98c6     	fmul.2d	v6, v6, v29[1]
    4b00: 4e66d7f4     	fadd.2d	v20, v31, v6
    4b04: 4fc49306     	fmul.2d	v6, v24, v4[0]
    4b08: 4e66d427     	fadd.2d	v7, v1, v6
    4b0c: 4fc49b01     	fmul.2d	v1, v24, v4[1]
    4b10: 4e61d446     	fadd.2d	v6, v2, v1
    4b14: 4fc39301     	fmul.2d	v1, v24, v3[0]
    4b18: 4e61d4a4     	fadd.2d	v4, v5, v1
    4b1c: 4fc39b01     	fmul.2d	v1, v24, v3[1]
    4b20: 4e61d643     	fadd.2d	v3, v18, v1
    4b24: 4fdd9301     	fmul.2d	v1, v24, v29[0]
    4b28: 4e61d661     	fadd.2d	v1, v19, v1
    4b2c: 4fdd9b02     	fmul.2d	v2, v24, v29[1]
    4b30: 4e62d6e2     	fadd.2d	v2, v23, v2
    4b34: 6e7bde05     	fmul.2d	v5, v16, v27
    4b38: d37beb53     	lsl	x19, x26, #5
    4b3c: 3cb36b25     	str	q5, [x25, x19]
    4b40: 6e7ade05     	fmul.2d	v5, v16, v26
    4b44: 91008320     	add	x0, x25, #32
    4b48: 3cb36805     	str	q5, [x0, x19]
    4b4c: 6e79de05     	fmul.2d	v5, v16, v25
    4b50: 91010320     	add	x0, x25, #64
    4b54: 3cb36805     	str	q5, [x0, x19]
    4b58: 6e76de05     	fmul.2d	v5, v16, v22
    4b5c: 91018320     	add	x0, x25, #96
    4b60: 3cb36805     	str	q5, [x0, x19]
    4b64: 6e75de05     	fmul.2d	v5, v16, v21
    4b68: 91020320     	add	x0, x25, #128
    4b6c: 3cb36805     	str	q5, [x0, x19]
    4b70: 6e74de05     	fmul.2d	v5, v16, v20
    4b74: 91028320     	add	x0, x25, #160
    4b78: 3cb36805     	str	q5, [x0, x19]
    4b7c: 6e67de05     	fmul.2d	v5, v16, v7
    4b80: 91004320     	add	x0, x25, #16
    4b84: 3cb36805     	str	q5, [x0, x19]
    4b88: 6e66de05     	fmul.2d	v5, v16, v6
    4b8c: 9100c320     	add	x0, x25, #48
    4b90: 3cb36805     	str	q5, [x0, x19]
    4b94: 6e64de04     	fmul.2d	v4, v16, v4
    4b98: 91014320     	add	x0, x25, #80
    4b9c: 3cb36804     	str	q4, [x0, x19]
    4ba0: 6e63de03     	fmul.2d	v3, v16, v3
    4ba4: 9101c320     	add	x0, x25, #112
    4ba8: 3cb36803     	str	q3, [x0, x19]
    4bac: 6e61de01     	fmul.2d	v1, v16, v1
    4bb0: 91024320     	add	x0, x25, #144
    4bb4: 3cb36801     	str	q1, [x0, x19]
    4bb8: 6e62de01     	fmul.2d	v1, v16, v2
    4bbc: 9102c320     	add	x0, x25, #176
    4bc0: 3cb36801     	str	q1, [x0, x19]
    4bc4: d2800017     	mov	x23, #0
    4bc8: cb0d1736     	sub	x22, x25, x13, lsl #5
    4bcc: 9b087d20     	mul	x0, x9, x8
    4bd0: 8b000cb3     	add	x19, x5, x0, lsl #3
    4bd4: 8b000c35     	add	x21, x1, x0, lsl #3
    4bd8: 927ef500     	and	x0, x8, #0xfffffffffffffffc
    4bdc: 927f0114     	and	x20, x8, #0x2
    4be0: cb140414     	sub	x20, x0, x20, lsl #1
    4be4: b2407fe0     	mov	x0, #4294967295
    4be8: eb0001bf     	cmp	x13, x0
    4bec: 54000149     	b.ls	0x4c14 <_mech_compact_f64_products+0x3094>
    4bf0: 4ea01c01     	mov.16b	v1, v0
    4bf4: 4ea01c02     	mov.16b	v2, v0
    4bf8: 4ea01c03     	mov.16b	v3, v0
    4bfc: 4ea01c04     	mov.16b	v4, v0
    4c00: 4ea01c05     	mov.16b	v5, v0
    4c04: 4ea01c06     	mov.16b	v6, v0
    4c08: 4ea01c07     	mov.16b	v7, v0
    4c0c: 4ea01c12     	mov.16b	v18, v0
    4c10: 140003ea     	b	0x5bb8 <_mech_compact_f64_products+0x4038>
    4c14: d37df2e0     	lsl	x0, x23, #3
    4c18: 8b170c98     	add	x24, x4, x23, lsl #3
    4c1c: 710081bf     	cmp	w13, #32
    4c20: 540004c2     	b.hs	0x4cb8 <_mech_compact_f64_products+0x3138>
    4c24: 9a8d23f9     	csel	x25, xzr, x13, hs
    4c28: 1000009a     	adr	x26, #16
    4c2c: b8b95b59     	ldrsw	x25, [x26, w25, uxtw #2]
    4c30: 8b19035a     	add	x26, x26, x25
    4c34: d61f0340     	br	x26
    4c38: 00000500     	udf	#1280
    4c3c: 000000a4     	udf	#164
    4c40: 000000c8     	udf	#200
    4c44: 000000ec     	udf	#236
    4c48: 00000110     	udf	#272
    4c4c: 00000134     	udf	#308
    4c50: 00000158     	udf	#344
    4c54: 0000017c     	udf	#380
    4c58: 000001a0     	udf	#416
    4c5c: 000001c4     	udf	#452
    4c60: 000001e8     	udf	#488
    4c64: 0000020c     	udf	#524
    4c68: 00000230     	udf	#560
    4c6c: 00000254     	udf	#596
    4c70: 00000278     	udf	#632
    4c74: 0000029c     	udf	#668
    4c78: 000002c0     	udf	#704
    4c7c: 000002e4     	udf	#740
    4c80: 00000308     	udf	#776
    4c84: 0000032c     	udf	#812
    4c88: 00000350     	udf	#848
    4c8c: 00000374     	udf	#884
    4c90: 00000398     	udf	#920
    4c94: 000003bc     	udf	#956
    4c98: 000003e0     	udf	#992
    4c9c: 00000404     	udf	#1028
    4ca0: 00000428     	udf	#1064
    4ca4: 0000044c     	udf	#1100
    4ca8: 00000470     	udf	#1136
    4cac: 00000494     	udf	#1172
    4cb0: 000004b8     	udf	#1208
    4cb4: 000004dc     	udf	#1244
    4cb8: 4ea01c01     	mov.16b	v1, v0
    4cbc: 4ea01c02     	mov.16b	v2, v0
    4cc0: 4ea01c03     	mov.16b	v3, v0
    4cc4: 4ea01c04     	mov.16b	v4, v0
    4cc8: 4ea01c05     	mov.16b	v5, v0
    4ccc: 4ea01c06     	mov.16b	v6, v0
    4cd0: 4ea01c07     	mov.16b	v7, v0
    4cd4: 4ea01c12     	mov.16b	v18, v0
    4cd8: 140003b8     	b	0x5bb8 <_mech_compact_f64_products+0x4038>
    4cdc: 4ea01c01     	mov.16b	v1, v0
    4ce0: 4ea01c02     	mov.16b	v2, v0
    4ce4: 4ea01c03     	mov.16b	v3, v0
    4ce8: 4ea01c04     	mov.16b	v4, v0
    4cec: 4ea01c05     	mov.16b	v5, v0
    4cf0: 4ea01c06     	mov.16b	v6, v0
    4cf4: 4ea01c07     	mov.16b	v7, v0
    4cf8: 4ea01c12     	mov.16b	v18, v0
    4cfc: 14000125     	b	0x5190 <_mech_compact_f64_products+0x3610>
    4d00: 4ea01c06     	mov.16b	v6, v0
    4d04: 4ea01c12     	mov.16b	v18, v0
    4d08: 4ea01c13     	mov.16b	v19, v0
    4d0c: 4ea01c14     	mov.16b	v20, v0
    4d10: 4ea01c15     	mov.16b	v21, v0
    4d14: 4ea01c16     	mov.16b	v22, v0
    4d18: 4ea01c18     	mov.16b	v24, v0
    4d1c: 4ea01c1b     	mov.16b	v27, v0
    4d20: 14000131     	b	0x51e4 <_mech_compact_f64_products+0x3664>
    4d24: 4ea01c01     	mov.16b	v1, v0
    4d28: 4ea01c02     	mov.16b	v2, v0
    4d2c: 4ea01c03     	mov.16b	v3, v0
    4d30: 4ea01c04     	mov.16b	v4, v0
    4d34: 4ea01c05     	mov.16b	v5, v0
    4d38: 4ea01c06     	mov.16b	v6, v0
    4d3c: 4ea01c07     	mov.16b	v7, v0
    4d40: 4ea01c12     	mov.16b	v18, v0
    4d44: 1400013d     	b	0x5238 <_mech_compact_f64_products+0x36b8>
    4d48: 4ea01c05     	mov.16b	v5, v0
    4d4c: 4ea01c12     	mov.16b	v18, v0
    4d50: 4ea01c13     	mov.16b	v19, v0
    4d54: 4ea01c14     	mov.16b	v20, v0
    4d58: 4ea01c15     	mov.16b	v21, v0
    4d5c: 4ea01c16     	mov.16b	v22, v0
    4d60: 4ea01c17     	mov.16b	v23, v0
    4d64: 4ea01c1a     	mov.16b	v26, v0
    4d68: 14000149     	b	0x528c <_mech_compact_f64_products+0x370c>
    4d6c: 4ea01c01     	mov.16b	v1, v0
    4d70: 4ea01c02     	mov.16b	v2, v0
    4d74: 4ea01c03     	mov.16b	v3, v0
    4d78: 4ea01c04     	mov.16b	v4, v0
    4d7c: 4ea01c05     	mov.16b	v5, v0
    4d80: 4ea01c06     	mov.16b	v6, v0
    4d84: 4ea01c07     	mov.16b	v7, v0
    4d88: 4ea01c12     	mov.16b	v18, v0
    4d8c: 14000155     	b	0x52e0 <_mech_compact_f64_products+0x3760>
    4d90: 4ea01c04     	mov.16b	v4, v0
    4d94: 4ea01c07     	mov.16b	v7, v0
    4d98: 4ea01c12     	mov.16b	v18, v0
    4d9c: 4ea01c13     	mov.16b	v19, v0
    4da0: 4ea01c14     	mov.16b	v20, v0
    4da4: 4ea01c15     	mov.16b	v21, v0
    4da8: 4ea01c16     	mov.16b	v22, v0
    4dac: 4ea01c19     	mov.16b	v25, v0
    4db0: 14000161     	b	0x5334 <_mech_compact_f64_products+0x37b4>
    4db4: 4ea01c01     	mov.16b	v1, v0
    4db8: 4ea01c02     	mov.16b	v2, v0
    4dbc: 4ea01c03     	mov.16b	v3, v0
    4dc0: 4ea01c04     	mov.16b	v4, v0
    4dc4: 4ea01c05     	mov.16b	v5, v0
    4dc8: 4ea01c06     	mov.16b	v6, v0
    4dcc: 4ea01c07     	mov.16b	v7, v0
    4dd0: 4ea01c12     	mov.16b	v18, v0
    4dd4: 1400016d     	b	0x5388 <_mech_compact_f64_products+0x3808>
    4dd8: 4ea01c03     	mov.16b	v3, v0
    4ddc: 4ea01c06     	mov.16b	v6, v0
    4de0: 4ea01c12     	mov.16b	v18, v0
    4de4: 4ea01c13     	mov.16b	v19, v0
    4de8: 4ea01c14     	mov.16b	v20, v0
    4dec: 4ea01c15     	mov.16b	v21, v0
    4df0: 4ea01c16     	mov.16b	v22, v0
    4df4: 4ea01c18     	mov.16b	v24, v0
    4df8: 14000179     	b	0x53dc <_mech_compact_f64_products+0x385c>
    4dfc: 4ea01c01     	mov.16b	v1, v0
    4e00: 4ea01c02     	mov.16b	v2, v0
    4e04: 4ea01c03     	mov.16b	v3, v0
    4e08: 4ea01c04     	mov.16b	v4, v0
    4e0c: 4ea01c05     	mov.16b	v5, v0
    4e10: 4ea01c06     	mov.16b	v6, v0
    4e14: 4ea01c07     	mov.16b	v7, v0
    4e18: 4ea01c12     	mov.16b	v18, v0
    4e1c: 14000185     	b	0x5430 <_mech_compact_f64_products+0x38b0>
    4e20: 4ea01c02     	mov.16b	v2, v0
    4e24: 4ea01c05     	mov.16b	v5, v0
    4e28: 4ea01c12     	mov.16b	v18, v0
    4e2c: 4ea01c13     	mov.16b	v19, v0
    4e30: 4ea01c14     	mov.16b	v20, v0
    4e34: 4ea01c15     	mov.16b	v21, v0
    4e38: 4ea01c16     	mov.16b	v22, v0
    4e3c: 4ea01c17     	mov.16b	v23, v0
    4e40: 14000191     	b	0x5484 <_mech_compact_f64_products+0x3904>
    4e44: 4ea01c01     	mov.16b	v1, v0
    4e48: 4ea01c02     	mov.16b	v2, v0
    4e4c: 4ea01c03     	mov.16b	v3, v0
    4e50: 4ea01c04     	mov.16b	v4, v0
    4e54: 4ea01c05     	mov.16b	v5, v0
    4e58: 4ea01c06     	mov.16b	v6, v0
    4e5c: 4ea01c07     	mov.16b	v7, v0
    4e60: 4ea01c12     	mov.16b	v18, v0
    4e64: 1400019d     	b	0x54d8 <_mech_compact_f64_products+0x3958>
    4e68: 4ea01c01     	mov.16b	v1, v0
    4e6c: 4ea01c04     	mov.16b	v4, v0
    4e70: 4ea01c07     	mov.16b	v7, v0
    4e74: 4ea01c12     	mov.16b	v18, v0
    4e78: 4ea01c13     	mov.16b	v19, v0
    4e7c: 4ea01c14     	mov.16b	v20, v0
    4e80: 4ea01c15     	mov.16b	v21, v0
    4e84: 4ea01c16     	mov.16b	v22, v0
    4e88: 140001a9     	b	0x552c <_mech_compact_f64_products+0x39ac>
    4e8c: 4ea01c01     	mov.16b	v1, v0
    4e90: 4ea01c02     	mov.16b	v2, v0
    4e94: 4ea01c03     	mov.16b	v3, v0
    4e98: 4ea01c04     	mov.16b	v4, v0
    4e9c: 4ea01c05     	mov.16b	v5, v0
    4ea0: 4ea01c06     	mov.16b	v6, v0
    4ea4: 4ea01c07     	mov.16b	v7, v0
    4ea8: 4ea01c12     	mov.16b	v18, v0
    4eac: 140001b5     	b	0x5580 <_mech_compact_f64_products+0x3a00>
    4eb0: 4ea01c01     	mov.16b	v1, v0
    4eb4: 4ea01c03     	mov.16b	v3, v0
    4eb8: 4ea01c06     	mov.16b	v6, v0
    4ebc: 4ea01c12     	mov.16b	v18, v0
    4ec0: 4ea01c13     	mov.16b	v19, v0
    4ec4: 4ea01c14     	mov.16b	v20, v0
    4ec8: 4ea01c15     	mov.16b	v21, v0
    4ecc: 4ea01c16     	mov.16b	v22, v0
    4ed0: 140001c1     	b	0x55d4 <_mech_compact_f64_products+0x3a54>
    4ed4: 4ea01c02     	mov.16b	v2, v0
    4ed8: 4ea01c03     	mov.16b	v3, v0
    4edc: 4ea01c04     	mov.16b	v4, v0
    4ee0: 4ea01c05     	mov.16b	v5, v0
    4ee4: 4ea01c06     	mov.16b	v6, v0
    4ee8: 4ea01c07     	mov.16b	v7, v0
    4eec: 4ea01c12     	mov.16b	v18, v0
    4ef0: 4ea01c1f     	mov.16b	v31, v0
    4ef4: 140001cd     	b	0x5628 <_mech_compact_f64_products+0x3aa8>
    4ef8: 4ea01c01     	mov.16b	v1, v0
    4efc: 4ea01c02     	mov.16b	v2, v0
    4f00: 4ea01c05     	mov.16b	v5, v0
    4f04: 4ea01c12     	mov.16b	v18, v0
    4f08: 4ea01c13     	mov.16b	v19, v0
    4f0c: 4ea01c14     	mov.16b	v20, v0
    4f10: 4ea01c15     	mov.16b	v21, v0
    4f14: 4ea01c16     	mov.16b	v22, v0
    4f18: 140001d9     	b	0x567c <_mech_compact_f64_products+0x3afc>
    4f1c: 4ea01c01     	mov.16b	v1, v0
    4f20: 4ea01c03     	mov.16b	v3, v0
    4f24: 4ea01c04     	mov.16b	v4, v0
    4f28: 4ea01c05     	mov.16b	v5, v0
    4f2c: 4ea01c06     	mov.16b	v6, v0
    4f30: 4ea01c07     	mov.16b	v7, v0
    4f34: 4ea01c12     	mov.16b	v18, v0
    4f38: 4ea01c1e     	mov.16b	v30, v0
    4f3c: 140001e5     	b	0x56d0 <_mech_compact_f64_products+0x3b50>
    4f40: 4ea01c01     	mov.16b	v1, v0
    4f44: 4ea01c02     	mov.16b	v2, v0
    4f48: 4ea01c04     	mov.16b	v4, v0
    4f4c: 4ea01c07     	mov.16b	v7, v0
    4f50: 4ea01c12     	mov.16b	v18, v0
    4f54: 4ea01c13     	mov.16b	v19, v0
    4f58: 4ea01c14     	mov.16b	v20, v0
    4f5c: 4ea01c15     	mov.16b	v21, v0
    4f60: 140001f1     	b	0x5724 <_mech_compact_f64_products+0x3ba4>
    4f64: 4ea01c01     	mov.16b	v1, v0
    4f68: 4ea01c03     	mov.16b	v3, v0
    4f6c: 4ea01c04     	mov.16b	v4, v0
    4f70: 4ea01c05     	mov.16b	v5, v0
    4f74: 4ea01c06     	mov.16b	v6, v0
    4f78: 4ea01c07     	mov.16b	v7, v0
    4f7c: 4ea01c12     	mov.16b	v18, v0
    4f80: 4ea01c1d     	mov.16b	v29, v0
    4f84: 140001fd     	b	0x5778 <_mech_compact_f64_products+0x3bf8>
    4f88: 4ea01c01     	mov.16b	v1, v0
    4f8c: 4ea01c02     	mov.16b	v2, v0
    4f90: 4ea01c03     	mov.16b	v3, v0
    4f94: 4ea01c06     	mov.16b	v6, v0
    4f98: 4ea01c12     	mov.16b	v18, v0
    4f9c: 4ea01c13     	mov.16b	v19, v0
    4fa0: 4ea01c14     	mov.16b	v20, v0
    4fa4: 4ea01c15     	mov.16b	v21, v0
    4fa8: 14000209     	b	0x57cc <_mech_compact_f64_products+0x3c4c>
    4fac: 4ea01c02     	mov.16b	v2, v0
    4fb0: 4ea01c04     	mov.16b	v4, v0
    4fb4: 4ea01c05     	mov.16b	v5, v0
    4fb8: 4ea01c06     	mov.16b	v6, v0
    4fbc: 4ea01c07     	mov.16b	v7, v0
    4fc0: 4ea01c12     	mov.16b	v18, v0
    4fc4: 4ea01c1c     	mov.16b	v28, v0
    4fc8: 4ea01c1f     	mov.16b	v31, v0
    4fcc: 14000215     	b	0x5820 <_mech_compact_f64_products+0x3ca0>
    4fd0: 4ea01c01     	mov.16b	v1, v0
    4fd4: 4ea01c02     	mov.16b	v2, v0
    4fd8: 4ea01c03     	mov.16b	v3, v0
    4fdc: 4ea01c05     	mov.16b	v5, v0
    4fe0: 4ea01c12     	mov.16b	v18, v0
    4fe4: 4ea01c13     	mov.16b	v19, v0
    4fe8: 4ea01c14     	mov.16b	v20, v0
    4fec: 4ea01c15     	mov.16b	v21, v0
    4ff0: 14000221     	b	0x5874 <_mech_compact_f64_products+0x3cf4>
    4ff4: 4ea01c01     	mov.16b	v1, v0
    4ff8: 4ea01c04     	mov.16b	v4, v0
    4ffc: 4ea01c05     	mov.16b	v5, v0
    5000: 4ea01c06     	mov.16b	v6, v0
    5004: 4ea01c07     	mov.16b	v7, v0
    5008: 4ea01c12     	mov.16b	v18, v0
    500c: 4ea01c1b     	mov.16b	v27, v0
    5010: 4ea01c1e     	mov.16b	v30, v0
    5014: 1400022d     	b	0x58c8 <_mech_compact_f64_products+0x3d48>
    5018: 4ea01c01     	mov.16b	v1, v0
    501c: 4ea01c02     	mov.16b	v2, v0
    5020: 4ea01c03     	mov.16b	v3, v0
    5024: 4ea01c04     	mov.16b	v4, v0
    5028: 4ea01c07     	mov.16b	v7, v0
    502c: 4ea01c12     	mov.16b	v18, v0
    5030: 4ea01c13     	mov.16b	v19, v0
    5034: 4ea01c14     	mov.16b	v20, v0
    5038: 14000239     	b	0x591c <_mech_compact_f64_products+0x3d9c>
    503c: 4ea01c01     	mov.16b	v1, v0
    5040: 4ea01c03     	mov.16b	v3, v0
    5044: 4ea01c05     	mov.16b	v5, v0
    5048: 4ea01c06     	mov.16b	v6, v0
    504c: 4ea01c07     	mov.16b	v7, v0
    5050: 4ea01c12     	mov.16b	v18, v0
    5054: 4ea01c1a     	mov.16b	v26, v0
    5058: 4ea01c1d     	mov.16b	v29, v0
    505c: 14000245     	b	0x5970 <_mech_compact_f64_products+0x3df0>
    5060: 4ea01c01     	mov.16b	v1, v0
    5064: 4ea01c02     	mov.16b	v2, v0
    5068: 4ea01c03     	mov.16b	v3, v0
    506c: 4ea01c04     	mov.16b	v4, v0
    5070: 4ea01c06     	mov.16b	v6, v0
    5074: 4ea01c12     	mov.16b	v18, v0
    5078: 4ea01c13     	mov.16b	v19, v0
    507c: 4ea01c14     	mov.16b	v20, v0
    5080: 14000251     	b	0x59c4 <_mech_compact_f64_products+0x3e44>
    5084: 4ea01c02     	mov.16b	v2, v0
    5088: 4ea01c05     	mov.16b	v5, v0
    508c: 4ea01c06     	mov.16b	v6, v0
    5090: 4ea01c07     	mov.16b	v7, v0
    5094: 4ea01c12     	mov.16b	v18, v0
    5098: 4ea01c19     	mov.16b	v25, v0
    509c: 4ea01c1c     	mov.16b	v28, v0
    50a0: 4ea01c1f     	mov.16b	v31, v0
    50a4: 1400025d     	b	0x5a18 <_mech_compact_f64_products+0x3e98>
    50a8: 4ea01c01     	mov.16b	v1, v0
    50ac: 4ea01c02     	mov.16b	v2, v0
    50b0: 4ea01c03     	mov.16b	v3, v0
    50b4: 4ea01c04     	mov.16b	v4, v0
    50b8: 4ea01c05     	mov.16b	v5, v0
    50bc: 4ea01c12     	mov.16b	v18, v0
    50c0: 4ea01c13     	mov.16b	v19, v0
    50c4: 4ea01c14     	mov.16b	v20, v0
    50c8: 14000269     	b	0x5a6c <_mech_compact_f64_products+0x3eec>
    50cc: 4ea01c01     	mov.16b	v1, v0
    50d0: 4ea01c05     	mov.16b	v5, v0
    50d4: 4ea01c06     	mov.16b	v6, v0
    50d8: 4ea01c07     	mov.16b	v7, v0
    50dc: 4ea01c12     	mov.16b	v18, v0
    50e0: 4ea01c18     	mov.16b	v24, v0
    50e4: 4ea01c1b     	mov.16b	v27, v0
    50e8: 4ea01c1e     	mov.16b	v30, v0
    50ec: 14000275     	b	0x5ac0 <_mech_compact_f64_products+0x3f40>
    50f0: 4ea01c01     	mov.16b	v1, v0
    50f4: 4ea01c02     	mov.16b	v2, v0
    50f8: 4ea01c03     	mov.16b	v3, v0
    50fc: 4ea01c04     	mov.16b	v4, v0
    5100: 4ea01c05     	mov.16b	v5, v0
    5104: 4ea01c07     	mov.16b	v7, v0
    5108: 4ea01c12     	mov.16b	v18, v0
    510c: 4ea01c13     	mov.16b	v19, v0
    5110: 14000281     	b	0x5b14 <_mech_compact_f64_products+0x3f94>
    5114: 4ea01c01     	mov.16b	v1, v0
    5118: 4ea01c03     	mov.16b	v3, v0
    511c: 4ea01c04     	mov.16b	v4, v0
    5120: 4ea01c07     	mov.16b	v7, v0
    5124: 4ea01c12     	mov.16b	v18, v0
    5128: 4ea01c17     	mov.16b	v23, v0
    512c: 4ea01c1a     	mov.16b	v26, v0
    5130: 4ea01c1d     	mov.16b	v29, v0
    5134: 1400028d     	b	0x5b68 <_mech_compact_f64_products+0x3fe8>
    5138: 3dc002c2     	ldr	q2, [x22]
    513c: 3dc006c1     	ldr	q1, [x22, #16]
    5140: 3ce06883     	ldr	q3, [x4, x0]
    5144: 91004099     	add	x25, x4, #16
    5148: 3ce06b33     	ldr	q19, [x25, x0]
    514c: 8b080f18     	add	x24, x24, x8, lsl #3
    5150: 4fc39044     	fmul.2d	v4, v2, v3[0]
    5154: 4e64d406     	fadd.2d	v6, v0, v4
    5158: 4fc39024     	fmul.2d	v4, v1, v3[0]
    515c: 4e64d412     	fadd.2d	v18, v0, v4
    5160: 4fc39844     	fmul.2d	v4, v2, v3[1]
    5164: 4e64d407     	fadd.2d	v7, v0, v4
    5168: 4fc39823     	fmul.2d	v3, v1, v3[1]
    516c: 4e63d405     	fadd.2d	v5, v0, v3
    5170: 4fd39043     	fmul.2d	v3, v2, v19[0]
    5174: 4e63d404     	fadd.2d	v4, v0, v3
    5178: 4fd39023     	fmul.2d	v3, v1, v19[0]
    517c: 4e63d403     	fadd.2d	v3, v0, v3
    5180: 4fd39842     	fmul.2d	v2, v2, v19[1]
    5184: 4e62d402     	fadd.2d	v2, v0, v2
    5188: 4fd39821     	fmul.2d	v1, v1, v19[1]
    518c: 4e61d401     	fadd.2d	v1, v0, v1
    5190: 3dc00ad8     	ldr	q24, [x22, #32]
    5194: 3dc00ed7     	ldr	q23, [x22, #48]
    5198: 3dc00313     	ldr	q19, [x24]
    519c: 3dc00719     	ldr	q25, [x24, #16]
    51a0: 8b080f18     	add	x24, x24, x8, lsl #3
    51a4: 4fd39314     	fmul.2d	v20, v24, v19[0]
    51a8: 4e74d4c6     	fadd.2d	v6, v6, v20
    51ac: 4fd392f4     	fmul.2d	v20, v23, v19[0]
    51b0: 4e74d652     	fadd.2d	v18, v18, v20
    51b4: 4fd39b14     	fmul.2d	v20, v24, v19[1]
    51b8: 4e74d4f6     	fadd.2d	v22, v7, v20
    51bc: 4fd39ae7     	fmul.2d	v7, v23, v19[1]
    51c0: 4e67d4b4     	fadd.2d	v20, v5, v7
    51c4: 4fd99305     	fmul.2d	v5, v24, v25[0]
    51c8: 4e65d493     	fadd.2d	v19, v4, v5
    51cc: 4fd992e4     	fmul.2d	v4, v23, v25[0]
    51d0: 4e64d475     	fadd.2d	v21, v3, v4
    51d4: 4fd99b03     	fmul.2d	v3, v24, v25[1]
    51d8: 4e63d458     	fadd.2d	v24, v2, v3
    51dc: 4fd99ae2     	fmul.2d	v2, v23, v25[1]
    51e0: 4e62d43b     	fadd.2d	v27, v1, v2
    51e4: 3dc012c2     	ldr	q2, [x22, #64]
    51e8: 3dc016c1     	ldr	q1, [x22, #80]
    51ec: 3dc00303     	ldr	q3, [x24]
    51f0: 3dc00717     	ldr	q23, [x24, #16]
    51f4: 8b080f18     	add	x24, x24, x8, lsl #3
    51f8: 4fc39044     	fmul.2d	v4, v2, v3[0]
    51fc: 4e64d4c5     	fadd.2d	v5, v6, v4
    5200: 4fc39024     	fmul.2d	v4, v1, v3[0]
    5204: 4e64d652     	fadd.2d	v18, v18, v4
    5208: 4fc39844     	fmul.2d	v4, v2, v3[1]
    520c: 4e64d6c7     	fadd.2d	v7, v22, v4
    5210: 4fc39823     	fmul.2d	v3, v1, v3[1]
    5214: 4e63d686     	fadd.2d	v6, v20, v3
    5218: 4fd79043     	fmul.2d	v3, v2, v23[0]
    521c: 4e63d664     	fadd.2d	v4, v19, v3
    5220: 4fd79023     	fmul.2d	v3, v1, v23[0]
    5224: 4e63d6a3     	fadd.2d	v3, v21, v3
    5228: 4fd79842     	fmul.2d	v2, v2, v23[1]
    522c: 4e62d702     	fadd.2d	v2, v24, v2
    5230: 4fd79821     	fmul.2d	v1, v1, v23[1]
    5234: 4e61d761     	fadd.2d	v1, v27, v1
    5238: 3dc01ad7     	ldr	q23, [x22, #96]
    523c: 3dc01ed8     	ldr	q24, [x22, #112]
    5240: 3dc00313     	ldr	q19, [x24]
    5244: 3dc00719     	ldr	q25, [x24, #16]
    5248: 8b080f18     	add	x24, x24, x8, lsl #3
    524c: 4fd392f4     	fmul.2d	v20, v23, v19[0]
    5250: 4e74d4a5     	fadd.2d	v5, v5, v20
    5254: 4fd39314     	fmul.2d	v20, v24, v19[0]
    5258: 4e74d656     	fadd.2d	v22, v18, v20
    525c: 4fd39af2     	fmul.2d	v18, v23, v19[1]
    5260: 4e72d4f2     	fadd.2d	v18, v7, v18
    5264: 4fd39b07     	fmul.2d	v7, v24, v19[1]
    5268: 4e67d4d5     	fadd.2d	v21, v6, v7
    526c: 4fd992e6     	fmul.2d	v6, v23, v25[0]
    5270: 4e66d493     	fadd.2d	v19, v4, v6
    5274: 4fd99304     	fmul.2d	v4, v24, v25[0]
    5278: 4e64d474     	fadd.2d	v20, v3, v4
    527c: 4fd99ae3     	fmul.2d	v3, v23, v25[1]
    5280: 4e63d457     	fadd.2d	v23, v2, v3
    5284: 4fd99b02     	fmul.2d	v2, v24, v25[1]
    5288: 4e62d43a     	fadd.2d	v26, v1, v2
    528c: 3dc022c2     	ldr	q2, [x22, #128]
    5290: 3dc026c1     	ldr	q1, [x22, #144]
    5294: 3dc00303     	ldr	q3, [x24]
    5298: 3dc00718     	ldr	q24, [x24, #16]
    529c: 8b080f18     	add	x24, x24, x8, lsl #3
    52a0: 4fc39044     	fmul.2d	v4, v2, v3[0]
    52a4: 4e64d4a4     	fadd.2d	v4, v5, v4
    52a8: 4fc39025     	fmul.2d	v5, v1, v3[0]
    52ac: 4e65d6c7     	fadd.2d	v7, v22, v5
    52b0: 4fc39845     	fmul.2d	v5, v2, v3[1]
    52b4: 4e65d652     	fadd.2d	v18, v18, v5
    52b8: 4fc39823     	fmul.2d	v3, v1, v3[1]
    52bc: 4e63d6a6     	fadd.2d	v6, v21, v3
    52c0: 4fd89043     	fmul.2d	v3, v2, v24[0]
    52c4: 4e63d665     	fadd.2d	v5, v19, v3
    52c8: 4fd89023     	fmul.2d	v3, v1, v24[0]
    52cc: 4e63d683     	fadd.2d	v3, v20, v3
    52d0: 4fd89842     	fmul.2d	v2, v2, v24[1]
    52d4: 4e62d6e2     	fadd.2d	v2, v23, v2
    52d8: 4fd89821     	fmul.2d	v1, v1, v24[1]
    52dc: 4e61d741     	fadd.2d	v1, v26, v1
    52e0: 3dc02ad6     	ldr	q22, [x22, #160]
    52e4: 3dc02ed7     	ldr	q23, [x22, #176]
    52e8: 3dc00313     	ldr	q19, [x24]
    52ec: 3dc00718     	ldr	q24, [x24, #16]
    52f0: 8b080f18     	add	x24, x24, x8, lsl #3
    52f4: 4fd392d4     	fmul.2d	v20, v22, v19[0]
    52f8: 4e74d484     	fadd.2d	v4, v4, v20
    52fc: 4fd392f4     	fmul.2d	v20, v23, v19[0]
    5300: 4e74d4e7     	fadd.2d	v7, v7, v20
    5304: 4fd39ad4     	fmul.2d	v20, v22, v19[1]
    5308: 4e74d652     	fadd.2d	v18, v18, v20
    530c: 4fd39af3     	fmul.2d	v19, v23, v19[1]
    5310: 4e73d4d5     	fadd.2d	v21, v6, v19
    5314: 4fd892c6     	fmul.2d	v6, v22, v24[0]
    5318: 4e66d4b4     	fadd.2d	v20, v5, v6
    531c: 4fd892e5     	fmul.2d	v5, v23, v24[0]
    5320: 4e65d473     	fadd.2d	v19, v3, v5
    5324: 4fd89ac3     	fmul.2d	v3, v22, v24[1]
    5328: 4e63d456     	fadd.2d	v22, v2, v3
    532c: 4fd89ae2     	fmul.2d	v2, v23, v24[1]
    5330: 4e62d439     	fadd.2d	v25, v1, v2
    5334: 3dc032c2     	ldr	q2, [x22, #192]
    5338: 3dc036c1     	ldr	q1, [x22, #208]
    533c: 3dc00305     	ldr	q5, [x24]
    5340: 3dc00717     	ldr	q23, [x24, #16]
    5344: 8b080f18     	add	x24, x24, x8, lsl #3
    5348: 4fc59043     	fmul.2d	v3, v2, v5[0]
    534c: 4e63d483     	fadd.2d	v3, v4, v3
    5350: 4fc59024     	fmul.2d	v4, v1, v5[0]
    5354: 4e64d4e6     	fadd.2d	v6, v7, v4
    5358: 4fc59844     	fmul.2d	v4, v2, v5[1]
    535c: 4e64d652     	fadd.2d	v18, v18, v4
    5360: 4fc59824     	fmul.2d	v4, v1, v5[1]
    5364: 4e64d6a7     	fadd.2d	v7, v21, v4
    5368: 4fd79044     	fmul.2d	v4, v2, v23[0]
    536c: 4e64d685     	fadd.2d	v5, v20, v4
    5370: 4fd79024     	fmul.2d	v4, v1, v23[0]
    5374: 4e64d664     	fadd.2d	v4, v19, v4
    5378: 4fd79842     	fmul.2d	v2, v2, v23[1]
    537c: 4e62d6c2     	fadd.2d	v2, v22, v2
    5380: 4fd79821     	fmul.2d	v1, v1, v23[1]
    5384: 4e61d721     	fadd.2d	v1, v25, v1
    5388: 3dc03ad5     	ldr	q21, [x22, #224]
    538c: 3dc03ed7     	ldr	q23, [x22, #240]
    5390: 3dc00313     	ldr	q19, [x24]
    5394: 3dc00718     	ldr	q24, [x24, #16]
    5398: 8b080f18     	add	x24, x24, x8, lsl #3
    539c: 4fd392b4     	fmul.2d	v20, v21, v19[0]
    53a0: 4e74d463     	fadd.2d	v3, v3, v20
    53a4: 4fd392f4     	fmul.2d	v20, v23, v19[0]
    53a8: 4e74d4c6     	fadd.2d	v6, v6, v20
    53ac: 4fd39ab4     	fmul.2d	v20, v21, v19[1]
    53b0: 4e74d652     	fadd.2d	v18, v18, v20
    53b4: 4fd39af3     	fmul.2d	v19, v23, v19[1]
    53b8: 4e73d4f6     	fadd.2d	v22, v7, v19
    53bc: 4fd892a7     	fmul.2d	v7, v21, v24[0]
    53c0: 4e67d4b4     	fadd.2d	v20, v5, v7
    53c4: 4fd892e5     	fmul.2d	v5, v23, v24[0]
    53c8: 4e65d493     	fadd.2d	v19, v4, v5
    53cc: 4fd89aa4     	fmul.2d	v4, v21, v24[1]
    53d0: 4e64d455     	fadd.2d	v21, v2, v4
    53d4: 4fd89ae2     	fmul.2d	v2, v23, v24[1]
    53d8: 4e62d438     	fadd.2d	v24, v1, v2
    53dc: 3dc042d7     	ldr	q23, [x22, #256]
    53e0: 3dc046c1     	ldr	q1, [x22, #272]
    53e4: 3dc00304     	ldr	q4, [x24]
    53e8: 3dc00719     	ldr	q25, [x24, #16]
    53ec: 8b080f18     	add	x24, x24, x8, lsl #3
    53f0: 4fc492e2     	fmul.2d	v2, v23, v4[0]
    53f4: 4e62d462     	fadd.2d	v2, v3, v2
    53f8: 4fc49023     	fmul.2d	v3, v1, v4[0]
    53fc: 4e63d4c5     	fadd.2d	v5, v6, v3
    5400: 4fc49ae3     	fmul.2d	v3, v23, v4[1]
    5404: 4e63d652     	fadd.2d	v18, v18, v3
    5408: 4fc49823     	fmul.2d	v3, v1, v4[1]
    540c: 4e63d6c7     	fadd.2d	v7, v22, v3
    5410: 4fd992e3     	fmul.2d	v3, v23, v25[0]
    5414: 4e63d686     	fadd.2d	v6, v20, v3
    5418: 4fd99023     	fmul.2d	v3, v1, v25[0]
    541c: 4e63d664     	fadd.2d	v4, v19, v3
    5420: 4fd99ae3     	fmul.2d	v3, v23, v25[1]
    5424: 4e63d6a3     	fadd.2d	v3, v21, v3
    5428: 4fd99821     	fmul.2d	v1, v1, v25[1]
    542c: 4e61d701     	fadd.2d	v1, v24, v1
    5430: 3dc04ad4     	ldr	q20, [x22, #288]
    5434: 3dc04ed7     	ldr	q23, [x22, #304]
    5438: 3dc00313     	ldr	q19, [x24]
    543c: 3dc00718     	ldr	q24, [x24, #16]
    5440: 8b080f18     	add	x24, x24, x8, lsl #3
    5444: 4fd39295     	fmul.2d	v21, v20, v19[0]
    5448: 4e75d442     	fadd.2d	v2, v2, v21
    544c: 4fd392f5     	fmul.2d	v21, v23, v19[0]
    5450: 4e75d4a5     	fadd.2d	v5, v5, v21
    5454: 4fd39a95     	fmul.2d	v21, v20, v19[1]
    5458: 4e75d656     	fadd.2d	v22, v18, v21
    545c: 4fd39af2     	fmul.2d	v18, v23, v19[1]
    5460: 4e72d4f2     	fadd.2d	v18, v7, v18
    5464: 4fd89287     	fmul.2d	v7, v20, v24[0]
    5468: 4e67d4d5     	fadd.2d	v21, v6, v7
    546c: 4fd892e6     	fmul.2d	v6, v23, v24[0]
    5470: 4e66d493     	fadd.2d	v19, v4, v6
    5474: 4fd89a84     	fmul.2d	v4, v20, v24[1]
    5478: 4e64d474     	fadd.2d	v20, v3, v4
    547c: 4fd89ae3     	fmul.2d	v3, v23, v24[1]
    5480: 4e63d437     	fadd.2d	v23, v1, v3
    5484: 3dc052c3     	ldr	q3, [x22, #320]
    5488: 3dc056d8     	ldr	q24, [x22, #336]
    548c: 3dc00306     	ldr	q6, [x24]
    5490: 3dc00719     	ldr	q25, [x24, #16]
    5494: 8b080f18     	add	x24, x24, x8, lsl #3
    5498: 4fc69061     	fmul.2d	v1, v3, v6[0]
    549c: 4e61d441     	fadd.2d	v1, v2, v1
    54a0: 4fc69302     	fmul.2d	v2, v24, v6[0]
    54a4: 4e62d4a4     	fadd.2d	v4, v5, v2
    54a8: 4fc69862     	fmul.2d	v2, v3, v6[1]
    54ac: 4e62d6c7     	fadd.2d	v7, v22, v2
    54b0: 4fc69b02     	fmul.2d	v2, v24, v6[1]
    54b4: 4e62d652     	fadd.2d	v18, v18, v2
    54b8: 4fd99062     	fmul.2d	v2, v3, v25[0]
    54bc: 4e62d6a6     	fadd.2d	v6, v21, v2
    54c0: 4fd99302     	fmul.2d	v2, v24, v25[0]
    54c4: 4e62d665     	fadd.2d	v5, v19, v2
    54c8: 4fd99862     	fmul.2d	v2, v3, v25[1]
    54cc: 4e62d683     	fadd.2d	v3, v20, v2
    54d0: 4fd99b02     	fmul.2d	v2, v24, v25[1]
    54d4: 4e62d6e2     	fadd.2d	v2, v23, v2
    54d8: 3dc05ad3     	ldr	q19, [x22, #352]
    54dc: 3dc05ed6     	ldr	q22, [x22, #368]
    54e0: 3dc00314     	ldr	q20, [x24]
    54e4: 3dc00717     	ldr	q23, [x24, #16]
    54e8: 8b080f18     	add	x24, x24, x8, lsl #3
    54ec: 4fd49275     	fmul.2d	v21, v19, v20[0]
    54f0: 4e75d421     	fadd.2d	v1, v1, v21
    54f4: 4fd492d5     	fmul.2d	v21, v22, v20[0]
    54f8: 4e75d484     	fadd.2d	v4, v4, v21
    54fc: 4fd49a75     	fmul.2d	v21, v19, v20[1]
    5500: 4e75d4e7     	fadd.2d	v7, v7, v21
    5504: 4fd49ad4     	fmul.2d	v20, v22, v20[1]
    5508: 4e74d652     	fadd.2d	v18, v18, v20
    550c: 4fd79274     	fmul.2d	v20, v19, v23[0]
    5510: 4e74d4d5     	fadd.2d	v21, v6, v20
    5514: 4fd792c6     	fmul.2d	v6, v22, v23[0]
    5518: 4e66d4b4     	fadd.2d	v20, v5, v6
    551c: 4fd79a65     	fmul.2d	v5, v19, v23[1]
    5520: 4e65d473     	fadd.2d	v19, v3, v5
    5524: 4fd79ac3     	fmul.2d	v3, v22, v23[1]
    5528: 4e63d456     	fadd.2d	v22, v2, v3
    552c: 3dc062d7     	ldr	q23, [x22, #384]
    5530: 3dc066c2     	ldr	q2, [x22, #400]
    5534: 3dc00305     	ldr	q5, [x24]
    5538: 3dc00718     	ldr	q24, [x24, #16]
    553c: 8b080f18     	add	x24, x24, x8, lsl #3
    5540: 4fc592e3     	fmul.2d	v3, v23, v5[0]
    5544: 4e63d421     	fadd.2d	v1, v1, v3
    5548: 4fc59043     	fmul.2d	v3, v2, v5[0]
    554c: 4e63d483     	fadd.2d	v3, v4, v3
    5550: 4fc59ae4     	fmul.2d	v4, v23, v5[1]
    5554: 4e64d4e6     	fadd.2d	v6, v7, v4
    5558: 4fc59844     	fmul.2d	v4, v2, v5[1]
    555c: 4e64d652     	fadd.2d	v18, v18, v4
    5560: 4fd892e4     	fmul.2d	v4, v23, v24[0]
    5564: 4e64d6a7     	fadd.2d	v7, v21, v4
    5568: 4fd89044     	fmul.2d	v4, v2, v24[0]
    556c: 4e64d685     	fadd.2d	v5, v20, v4
    5570: 4fd89ae4     	fmul.2d	v4, v23, v24[1]
    5574: 4e64d664     	fadd.2d	v4, v19, v4
    5578: 4fd89842     	fmul.2d	v2, v2, v24[1]
    557c: 4e62d6c2     	fadd.2d	v2, v22, v2
    5580: 3dc06ad3     	ldr	q19, [x22, #416]
    5584: 3dc06ed5     	ldr	q21, [x22, #432]
    5588: 3dc00314     	ldr	q20, [x24]
    558c: 3dc00717     	ldr	q23, [x24, #16]
    5590: 8b080f18     	add	x24, x24, x8, lsl #3
    5594: 4fd49276     	fmul.2d	v22, v19, v20[0]
    5598: 4e76d421     	fadd.2d	v1, v1, v22
    559c: 4fd492b6     	fmul.2d	v22, v21, v20[0]
    55a0: 4e76d463     	fadd.2d	v3, v3, v22
    55a4: 4fd49a76     	fmul.2d	v22, v19, v20[1]
    55a8: 4e76d4c6     	fadd.2d	v6, v6, v22
    55ac: 4fd49ab4     	fmul.2d	v20, v21, v20[1]
    55b0: 4e74d652     	fadd.2d	v18, v18, v20
    55b4: 4fd79274     	fmul.2d	v20, v19, v23[0]
    55b8: 4e74d4f6     	fadd.2d	v22, v7, v20
    55bc: 4fd792a7     	fmul.2d	v7, v21, v23[0]
    55c0: 4e67d4b4     	fadd.2d	v20, v5, v7
    55c4: 4fd79a65     	fmul.2d	v5, v19, v23[1]
    55c8: 4e65d493     	fadd.2d	v19, v4, v5
    55cc: 4fd79aa4     	fmul.2d	v4, v21, v23[1]
    55d0: 4e64d455     	fadd.2d	v21, v2, v4
    55d4: 3dc072c4     	ldr	q4, [x22, #448]
    55d8: 3dc076d7     	ldr	q23, [x22, #464]
    55dc: 3dc00307     	ldr	q7, [x24]
    55e0: 3dc00718     	ldr	q24, [x24, #16]
    55e4: 8b080f18     	add	x24, x24, x8, lsl #3
    55e8: 4fc79082     	fmul.2d	v2, v4, v7[0]
    55ec: 4e62d43f     	fadd.2d	v31, v1, v2
    55f0: 4fc792e1     	fmul.2d	v1, v23, v7[0]
    55f4: 4e61d462     	fadd.2d	v2, v3, v1
    55f8: 4fc79881     	fmul.2d	v1, v4, v7[1]
    55fc: 4e61d4c5     	fadd.2d	v5, v6, v1
    5600: 4fc79ae1     	fmul.2d	v1, v23, v7[1]
    5604: 4e61d652     	fadd.2d	v18, v18, v1
    5608: 4fd89081     	fmul.2d	v1, v4, v24[0]
    560c: 4e61d6c7     	fadd.2d	v7, v22, v1
    5610: 4fd892e1     	fmul.2d	v1, v23, v24[0]
    5614: 4e61d686     	fadd.2d	v6, v20, v1
    5618: 4fd89881     	fmul.2d	v1, v4, v24[1]
    561c: 4e61d664     	fadd.2d	v4, v19, v1
    5620: 4fd89ae1     	fmul.2d	v1, v23, v24[1]
    5624: 4e61d6a3     	fadd.2d	v3, v21, v1
    5628: 3dc07ad3     	ldr	q19, [x22, #480]
    562c: 3dc07ed4     	ldr	q20, [x22, #496]
    5630: 3dc00315     	ldr	q21, [x24]
    5634: 3dc00717     	ldr	q23, [x24, #16]
    5638: 8b080f18     	add	x24, x24, x8, lsl #3
    563c: 4fd59261     	fmul.2d	v1, v19, v21[0]
    5640: 4e61d7e1     	fadd.2d	v1, v31, v1
    5644: 4fd59296     	fmul.2d	v22, v20, v21[0]
    5648: 4e76d442     	fadd.2d	v2, v2, v22
    564c: 4fd59a76     	fmul.2d	v22, v19, v21[1]
    5650: 4e76d4a5     	fadd.2d	v5, v5, v22
    5654: 4fd59a95     	fmul.2d	v21, v20, v21[1]
    5658: 4e75d656     	fadd.2d	v22, v18, v21
    565c: 4fd79272     	fmul.2d	v18, v19, v23[0]
    5660: 4e72d4f2     	fadd.2d	v18, v7, v18
    5664: 4fd79287     	fmul.2d	v7, v20, v23[0]
    5668: 4e67d4d5     	fadd.2d	v21, v6, v7
    566c: 4fd79a66     	fmul.2d	v6, v19, v23[1]
    5670: 4e66d493     	fadd.2d	v19, v4, v6
    5674: 4fd79a84     	fmul.2d	v4, v20, v23[1]
    5678: 4e64d474     	fadd.2d	v20, v3, v4
    567c: 3dc082d7     	ldr	q23, [x22, #512]
    5680: 3dc086c3     	ldr	q3, [x22, #528]
    5684: 3dc00306     	ldr	q6, [x24]
    5688: 3dc00718     	ldr	q24, [x24, #16]
    568c: 8b080f18     	add	x24, x24, x8, lsl #3
    5690: 4fc692e4     	fmul.2d	v4, v23, v6[0]
    5694: 4e64d43e     	fadd.2d	v30, v1, v4
    5698: 4fc69061     	fmul.2d	v1, v3, v6[0]
    569c: 4e61d441     	fadd.2d	v1, v2, v1
    56a0: 4fc69ae2     	fmul.2d	v2, v23, v6[1]
    56a4: 4e62d4a4     	fadd.2d	v4, v5, v2
    56a8: 4fc69862     	fmul.2d	v2, v3, v6[1]
    56ac: 4e62d6c7     	fadd.2d	v7, v22, v2
    56b0: 4fd892e2     	fmul.2d	v2, v23, v24[0]
    56b4: 4e62d652     	fadd.2d	v18, v18, v2
    56b8: 4fd89062     	fmul.2d	v2, v3, v24[0]
    56bc: 4e62d6a6     	fadd.2d	v6, v21, v2
    56c0: 4fd89ae2     	fmul.2d	v2, v23, v24[1]
    56c4: 4e62d665     	fadd.2d	v5, v19, v2
    56c8: 4fd89862     	fmul.2d	v2, v3, v24[1]
    56cc: 4e62d683     	fadd.2d	v3, v20, v2
    56d0: 3dc08ad4     	ldr	q20, [x22, #544]
    56d4: 3dc08ed3     	ldr	q19, [x22, #560]
    56d8: 3dc00315     	ldr	q21, [x24]
    56dc: 3dc00716     	ldr	q22, [x24, #16]
    56e0: 8b080f18     	add	x24, x24, x8, lsl #3
    56e4: 4fd59282     	fmul.2d	v2, v20, v21[0]
    56e8: 4e62d7c2     	fadd.2d	v2, v30, v2
    56ec: 4fd59277     	fmul.2d	v23, v19, v21[0]
    56f0: 4e77d421     	fadd.2d	v1, v1, v23
    56f4: 4fd59a97     	fmul.2d	v23, v20, v21[1]
    56f8: 4e77d484     	fadd.2d	v4, v4, v23
    56fc: 4fd59a75     	fmul.2d	v21, v19, v21[1]
    5700: 4e75d4e7     	fadd.2d	v7, v7, v21
    5704: 4fd69295     	fmul.2d	v21, v20, v22[0]
    5708: 4e75d652     	fadd.2d	v18, v18, v21
    570c: 4fd69275     	fmul.2d	v21, v19, v22[0]
    5710: 4e75d4d5     	fadd.2d	v21, v6, v21
    5714: 4fd69a86     	fmul.2d	v6, v20, v22[1]
    5718: 4e66d4b4     	fadd.2d	v20, v5, v6
    571c: 4fd69a65     	fmul.2d	v5, v19, v22[1]
    5720: 4e65d473     	fadd.2d	v19, v3, v5
    5724: 3dc092c5     	ldr	q5, [x22, #576]
    5728: 3dc096d6     	ldr	q22, [x22, #592]
    572c: 3dc00306     	ldr	q6, [x24]
    5730: 3dc00717     	ldr	q23, [x24, #16]
    5734: 8b080f18     	add	x24, x24, x8, lsl #3
    5738: 4fc690a3     	fmul.2d	v3, v5, v6[0]
    573c: 4e63d45d     	fadd.2d	v29, v2, v3
    5740: 4fc692c2     	fmul.2d	v2, v22, v6[0]
    5744: 4e62d421     	fadd.2d	v1, v1, v2
    5748: 4fc698a2     	fmul.2d	v2, v5, v6[1]
    574c: 4e62d483     	fadd.2d	v3, v4, v2
    5750: 4fc69ac2     	fmul.2d	v2, v22, v6[1]
    5754: 4e62d4e6     	fadd.2d	v6, v7, v2
    5758: 4fd790a2     	fmul.2d	v2, v5, v23[0]
    575c: 4e62d652     	fadd.2d	v18, v18, v2
    5760: 4fd792c2     	fmul.2d	v2, v22, v23[0]
    5764: 4e62d6a7     	fadd.2d	v7, v21, v2
    5768: 4fd798a2     	fmul.2d	v2, v5, v23[1]
    576c: 4e62d685     	fadd.2d	v5, v20, v2
    5770: 4fd79ac2     	fmul.2d	v2, v22, v23[1]
    5774: 4e62d664     	fadd.2d	v4, v19, v2
    5778: 3dc09ad4     	ldr	q20, [x22, #608]
    577c: 3dc09ed3     	ldr	q19, [x22, #624]
    5780: 3dc00315     	ldr	q21, [x24]
    5784: 3dc00716     	ldr	q22, [x24, #16]
    5788: 8b080f18     	add	x24, x24, x8, lsl #3
    578c: 4fd59282     	fmul.2d	v2, v20, v21[0]
    5790: 4e62d7a2     	fadd.2d	v2, v29, v2
    5794: 4fd59277     	fmul.2d	v23, v19, v21[0]
    5798: 4e77d421     	fadd.2d	v1, v1, v23
    579c: 4fd59a97     	fmul.2d	v23, v20, v21[1]
    57a0: 4e77d463     	fadd.2d	v3, v3, v23
    57a4: 4fd59a75     	fmul.2d	v21, v19, v21[1]
    57a8: 4e75d4c6     	fadd.2d	v6, v6, v21
    57ac: 4fd69295     	fmul.2d	v21, v20, v22[0]
    57b0: 4e75d652     	fadd.2d	v18, v18, v21
    57b4: 4fd69275     	fmul.2d	v21, v19, v22[0]
    57b8: 4e75d4f5     	fadd.2d	v21, v7, v21
    57bc: 4fd69a87     	fmul.2d	v7, v20, v22[1]
    57c0: 4e67d4b4     	fadd.2d	v20, v5, v7
    57c4: 4fd69a65     	fmul.2d	v5, v19, v22[1]
    57c8: 4e65d493     	fadd.2d	v19, v4, v5
    57cc: 3dc0a2d6     	ldr	q22, [x22, #640]
    57d0: 3dc0a6c4     	ldr	q4, [x22, #656]
    57d4: 3dc00305     	ldr	q5, [x24]
    57d8: 3dc00717     	ldr	q23, [x24, #16]
    57dc: 8b080f18     	add	x24, x24, x8, lsl #3
    57e0: 4fc592c7     	fmul.2d	v7, v22, v5[0]
    57e4: 4e67d45c     	fadd.2d	v28, v2, v7
    57e8: 4fc59082     	fmul.2d	v2, v4, v5[0]
    57ec: 4e62d43f     	fadd.2d	v31, v1, v2
    57f0: 4fc59ac1     	fmul.2d	v1, v22, v5[1]
    57f4: 4e61d462     	fadd.2d	v2, v3, v1
    57f8: 4fc59881     	fmul.2d	v1, v4, v5[1]
    57fc: 4e61d4c5     	fadd.2d	v5, v6, v1
    5800: 4fd792c1     	fmul.2d	v1, v22, v23[0]
    5804: 4e61d652     	fadd.2d	v18, v18, v1
    5808: 4fd79081     	fmul.2d	v1, v4, v23[0]
    580c: 4e61d6a7     	fadd.2d	v7, v21, v1
    5810: 4fd79ac1     	fmul.2d	v1, v22, v23[1]
    5814: 4e61d686     	fadd.2d	v6, v20, v1
    5818: 4fd79881     	fmul.2d	v1, v4, v23[1]
    581c: 4e61d664     	fadd.2d	v4, v19, v1
    5820: 3dc0aad4     	ldr	q20, [x22, #672]
    5824: 3dc0aed3     	ldr	q19, [x22, #688]
    5828: 3dc00315     	ldr	q21, [x24]
    582c: 3dc00716     	ldr	q22, [x24, #16]
    5830: 8b080f18     	add	x24, x24, x8, lsl #3
    5834: 4fd59281     	fmul.2d	v1, v20, v21[0]
    5838: 4e61d783     	fadd.2d	v3, v28, v1
    583c: 4fd59261     	fmul.2d	v1, v19, v21[0]
    5840: 4e61d7e1     	fadd.2d	v1, v31, v1
    5844: 4fd59a97     	fmul.2d	v23, v20, v21[1]
    5848: 4e77d442     	fadd.2d	v2, v2, v23
    584c: 4fd59a75     	fmul.2d	v21, v19, v21[1]
    5850: 4e75d4a5     	fadd.2d	v5, v5, v21
    5854: 4fd69295     	fmul.2d	v21, v20, v22[0]
    5858: 4e75d655     	fadd.2d	v21, v18, v21
    585c: 4fd69272     	fmul.2d	v18, v19, v22[0]
    5860: 4e72d4f2     	fadd.2d	v18, v7, v18
    5864: 4fd69a87     	fmul.2d	v7, v20, v22[1]
    5868: 4e67d4d4     	fadd.2d	v20, v6, v7
    586c: 4fd69a66     	fmul.2d	v6, v19, v22[1]
    5870: 4e66d493     	fadd.2d	v19, v4, v6
    5874: 3dc0b2c6     	ldr	q6, [x22, #704]
    5878: 3dc0b6d6     	ldr	q22, [x22, #720]
    587c: 3dc00304     	ldr	q4, [x24]
    5880: 3dc00717     	ldr	q23, [x24, #16]
    5884: 8b080f18     	add	x24, x24, x8, lsl #3
    5888: 4fc490c7     	fmul.2d	v7, v6, v4[0]
    588c: 4e67d47b     	fadd.2d	v27, v3, v7
    5890: 4fc492c3     	fmul.2d	v3, v22, v4[0]
    5894: 4e63d43e     	fadd.2d	v30, v1, v3
    5898: 4fc498c1     	fmul.2d	v1, v6, v4[1]
    589c: 4e61d441     	fadd.2d	v1, v2, v1
    58a0: 4fc49ac2     	fmul.2d	v2, v22, v4[1]
    58a4: 4e62d4a4     	fadd.2d	v4, v5, v2
    58a8: 4fd790c2     	fmul.2d	v2, v6, v23[0]
    58ac: 4e62d6a7     	fadd.2d	v7, v21, v2
    58b0: 4fd792c2     	fmul.2d	v2, v22, v23[0]
    58b4: 4e62d652     	fadd.2d	v18, v18, v2
    58b8: 4fd798c2     	fmul.2d	v2, v6, v23[1]
    58bc: 4e62d686     	fadd.2d	v6, v20, v2
    58c0: 4fd79ac2     	fmul.2d	v2, v22, v23[1]
    58c4: 4e62d665     	fadd.2d	v5, v19, v2
    58c8: 3dc0bad4     	ldr	q20, [x22, #736]
    58cc: 3dc0bed3     	ldr	q19, [x22, #752]
    58d0: 3dc00316     	ldr	q22, [x24]
    58d4: 3dc00715     	ldr	q21, [x24, #16]
    58d8: 8b080f18     	add	x24, x24, x8, lsl #3
    58dc: 4fd69282     	fmul.2d	v2, v20, v22[0]
    58e0: 4e62d763     	fadd.2d	v3, v27, v2
    58e4: 4fd69262     	fmul.2d	v2, v19, v22[0]
    58e8: 4e62d7c2     	fadd.2d	v2, v30, v2
    58ec: 4fd69a97     	fmul.2d	v23, v20, v22[1]
    58f0: 4e77d421     	fadd.2d	v1, v1, v23
    58f4: 4fd69a76     	fmul.2d	v22, v19, v22[1]
    58f8: 4e76d484     	fadd.2d	v4, v4, v22
    58fc: 4fd59296     	fmul.2d	v22, v20, v21[0]
    5900: 4e76d4e7     	fadd.2d	v7, v7, v22
    5904: 4fd59276     	fmul.2d	v22, v19, v21[0]
    5908: 4e76d652     	fadd.2d	v18, v18, v22
    590c: 4fd59a94     	fmul.2d	v20, v20, v21[1]
    5910: 4e74d4d4     	fadd.2d	v20, v6, v20
    5914: 4fd59a66     	fmul.2d	v6, v19, v21[1]
    5918: 4e66d4b3     	fadd.2d	v19, v5, v6
    591c: 3dc0c2d5     	ldr	q21, [x22, #768]
    5920: 3dc0c6c5     	ldr	q5, [x22, #784]
    5924: 3dc00306     	ldr	q6, [x24]
    5928: 3dc00716     	ldr	q22, [x24, #16]
    592c: 8b080f18     	add	x24, x24, x8, lsl #3
    5930: 4fc692b7     	fmul.2d	v23, v21, v6[0]
    5934: 4e77d47a     	fadd.2d	v26, v3, v23
    5938: 4fc690a3     	fmul.2d	v3, v5, v6[0]
    593c: 4e63d45d     	fadd.2d	v29, v2, v3
    5940: 4fc69aa2     	fmul.2d	v2, v21, v6[1]
    5944: 4e62d421     	fadd.2d	v1, v1, v2
    5948: 4fc698a2     	fmul.2d	v2, v5, v6[1]
    594c: 4e62d483     	fadd.2d	v3, v4, v2
    5950: 4fd692a2     	fmul.2d	v2, v21, v22[0]
    5954: 4e62d4e6     	fadd.2d	v6, v7, v2
    5958: 4fd690a2     	fmul.2d	v2, v5, v22[0]
    595c: 4e62d652     	fadd.2d	v18, v18, v2
    5960: 4fd69aa2     	fmul.2d	v2, v21, v22[1]
    5964: 4e62d687     	fadd.2d	v7, v20, v2
    5968: 4fd698a2     	fmul.2d	v2, v5, v22[1]
    596c: 4e62d665     	fadd.2d	v5, v19, v2
    5970: 3dc0cad4     	ldr	q20, [x22, #800]
    5974: 3dc0ced3     	ldr	q19, [x22, #816]
    5978: 3dc00316     	ldr	q22, [x24]
    597c: 3dc00715     	ldr	q21, [x24, #16]
    5980: 8b080f18     	add	x24, x24, x8, lsl #3
    5984: 4fd69282     	fmul.2d	v2, v20, v22[0]
    5988: 4e62d744     	fadd.2d	v4, v26, v2
    598c: 4fd69262     	fmul.2d	v2, v19, v22[0]
    5990: 4e62d7a2     	fadd.2d	v2, v29, v2
    5994: 4fd69a97     	fmul.2d	v23, v20, v22[1]
    5998: 4e77d421     	fadd.2d	v1, v1, v23
    599c: 4fd69a76     	fmul.2d	v22, v19, v22[1]
    59a0: 4e76d463     	fadd.2d	v3, v3, v22
    59a4: 4fd59296     	fmul.2d	v22, v20, v21[0]
    59a8: 4e76d4c6     	fadd.2d	v6, v6, v22
    59ac: 4fd59276     	fmul.2d	v22, v19, v21[0]
    59b0: 4e76d652     	fadd.2d	v18, v18, v22
    59b4: 4fd59a94     	fmul.2d	v20, v20, v21[1]
    59b8: 4e74d4f4     	fadd.2d	v20, v7, v20
    59bc: 4fd59a67     	fmul.2d	v7, v19, v21[1]
    59c0: 4e67d4b3     	fadd.2d	v19, v5, v7
    59c4: 3dc0d2c7     	ldr	q7, [x22, #832]
    59c8: 3dc0d6d5     	ldr	q21, [x22, #848]
    59cc: 3dc00305     	ldr	q5, [x24]
    59d0: 3dc00716     	ldr	q22, [x24, #16]
    59d4: 8b080f18     	add	x24, x24, x8, lsl #3
    59d8: 4fc590f7     	fmul.2d	v23, v7, v5[0]
    59dc: 4e77d499     	fadd.2d	v25, v4, v23
    59e0: 4fc592a4     	fmul.2d	v4, v21, v5[0]
    59e4: 4e64d45c     	fadd.2d	v28, v2, v4
    59e8: 4fc598e2     	fmul.2d	v2, v7, v5[1]
    59ec: 4e62d43f     	fadd.2d	v31, v1, v2
    59f0: 4fc59aa1     	fmul.2d	v1, v21, v5[1]
    59f4: 4e61d462     	fadd.2d	v2, v3, v1
    59f8: 4fd690e1     	fmul.2d	v1, v7, v22[0]
    59fc: 4e61d4c5     	fadd.2d	v5, v6, v1
    5a00: 4fd692a1     	fmul.2d	v1, v21, v22[0]
    5a04: 4e61d652     	fadd.2d	v18, v18, v1
    5a08: 4fd698e1     	fmul.2d	v1, v7, v22[1]
    5a0c: 4e61d687     	fadd.2d	v7, v20, v1
    5a10: 4fd69aa1     	fmul.2d	v1, v21, v22[1]
    5a14: 4e61d666     	fadd.2d	v6, v19, v1
    5a18: 3dc0dad5     	ldr	q21, [x22, #864]
    5a1c: 3dc0ded3     	ldr	q19, [x22, #880]
    5a20: 3dc00314     	ldr	q20, [x24]
    5a24: 3dc00716     	ldr	q22, [x24, #16]
    5a28: 8b080f18     	add	x24, x24, x8, lsl #3
    5a2c: 4fd492a1     	fmul.2d	v1, v21, v20[0]
    5a30: 4e61d724     	fadd.2d	v4, v25, v1
    5a34: 4fd49261     	fmul.2d	v1, v19, v20[0]
    5a38: 4e61d783     	fadd.2d	v3, v28, v1
    5a3c: 4fd49aa1     	fmul.2d	v1, v21, v20[1]
    5a40: 4e61d7e1     	fadd.2d	v1, v31, v1
    5a44: 4fd49a74     	fmul.2d	v20, v19, v20[1]
    5a48: 4e74d442     	fadd.2d	v2, v2, v20
    5a4c: 4fd692b4     	fmul.2d	v20, v21, v22[0]
    5a50: 4e74d4a5     	fadd.2d	v5, v5, v20
    5a54: 4fd69274     	fmul.2d	v20, v19, v22[0]
    5a58: 4e74d654     	fadd.2d	v20, v18, v20
    5a5c: 4fd69ab2     	fmul.2d	v18, v21, v22[1]
    5a60: 4e72d4f2     	fadd.2d	v18, v7, v18
    5a64: 4fd69a67     	fmul.2d	v7, v19, v22[1]
    5a68: 4e67d4d3     	fadd.2d	v19, v6, v7
    5a6c: 3dc0e2d5     	ldr	q21, [x22, #896]
    5a70: 3dc0e6c6     	ldr	q6, [x22, #912]
    5a74: 3dc00307     	ldr	q7, [x24]
    5a78: 3dc00716     	ldr	q22, [x24, #16]
    5a7c: 8b080f18     	add	x24, x24, x8, lsl #3
    5a80: 4fc792b7     	fmul.2d	v23, v21, v7[0]
    5a84: 4e77d498     	fadd.2d	v24, v4, v23
    5a88: 4fc790c4     	fmul.2d	v4, v6, v7[0]
    5a8c: 4e64d47b     	fadd.2d	v27, v3, v4
    5a90: 4fc79aa3     	fmul.2d	v3, v21, v7[1]
    5a94: 4e63d43e     	fadd.2d	v30, v1, v3
    5a98: 4fc798c1     	fmul.2d	v1, v6, v7[1]
    5a9c: 4e61d441     	fadd.2d	v1, v2, v1
    5aa0: 4fd692a2     	fmul.2d	v2, v21, v22[0]
    5aa4: 4e62d4a5     	fadd.2d	v5, v5, v2
    5aa8: 4fd690c2     	fmul.2d	v2, v6, v22[0]
    5aac: 4e62d687     	fadd.2d	v7, v20, v2
    5ab0: 4fd69aa2     	fmul.2d	v2, v21, v22[1]
    5ab4: 4e62d652     	fadd.2d	v18, v18, v2
    5ab8: 4fd698c2     	fmul.2d	v2, v6, v22[1]
    5abc: 4e62d666     	fadd.2d	v6, v19, v2
    5ac0: 3dc0ead3     	ldr	q19, [x22, #928]
    5ac4: 3dc0eed4     	ldr	q20, [x22, #944]
    5ac8: 3dc00316     	ldr	q22, [x24]
    5acc: 3dc00715     	ldr	q21, [x24, #16]
    5ad0: 8b080f18     	add	x24, x24, x8, lsl #3
    5ad4: 4fd69262     	fmul.2d	v2, v19, v22[0]
    5ad8: 4e62d704     	fadd.2d	v4, v24, v2
    5adc: 4fd69282     	fmul.2d	v2, v20, v22[0]
    5ae0: 4e62d763     	fadd.2d	v3, v27, v2
    5ae4: 4fd69a62     	fmul.2d	v2, v19, v22[1]
    5ae8: 4e62d7c2     	fadd.2d	v2, v30, v2
    5aec: 4fd69a96     	fmul.2d	v22, v20, v22[1]
    5af0: 4e76d421     	fadd.2d	v1, v1, v22
    5af4: 4fd59276     	fmul.2d	v22, v19, v21[0]
    5af8: 4e76d4a5     	fadd.2d	v5, v5, v22
    5afc: 4fd59296     	fmul.2d	v22, v20, v21[0]
    5b00: 4e76d4e7     	fadd.2d	v7, v7, v22
    5b04: 4fd59a73     	fmul.2d	v19, v19, v21[1]
    5b08: 4e73d653     	fadd.2d	v19, v18, v19
    5b0c: 4fd59a92     	fmul.2d	v18, v20, v21[1]
    5b10: 4e72d4d2     	fadd.2d	v18, v6, v18
    5b14: 3dc0f2d4     	ldr	q20, [x22, #960]
    5b18: 3dc0f6c6     	ldr	q6, [x22, #976]
    5b1c: 3dc00316     	ldr	q22, [x24]
    5b20: 3dc00715     	ldr	q21, [x24, #16]
    5b24: 8b080f18     	add	x24, x24, x8, lsl #3
    5b28: 4fd69297     	fmul.2d	v23, v20, v22[0]
    5b2c: 4e77d497     	fadd.2d	v23, v4, v23
    5b30: 4fd690c4     	fmul.2d	v4, v6, v22[0]
    5b34: 4e64d47a     	fadd.2d	v26, v3, v4
    5b38: 4fd69a83     	fmul.2d	v3, v20, v22[1]
    5b3c: 4e63d45d     	fadd.2d	v29, v2, v3
    5b40: 4fd698c3     	fmul.2d	v3, v6, v22[1]
    5b44: 4e63d424     	fadd.2d	v4, v1, v3
    5b48: 4fd59283     	fmul.2d	v3, v20, v21[0]
    5b4c: 4e63d4a1     	fadd.2d	v1, v5, v3
    5b50: 4fd590c3     	fmul.2d	v3, v6, v21[0]
    5b54: 4e63d4e7     	fadd.2d	v7, v7, v3
    5b58: 4fd59a83     	fmul.2d	v3, v20, v21[1]
    5b5c: 4e63d663     	fadd.2d	v3, v19, v3
    5b60: 4fd598c5     	fmul.2d	v5, v6, v21[1]
    5b64: 4e65d652     	fadd.2d	v18, v18, v5
    5b68: 3dc0fad6     	ldr	q22, [x22, #992]
    5b6c: 3dc0fed3     	ldr	q19, [x22, #1008]
    5b70: 3dc00315     	ldr	q21, [x24]
    5b74: 3dc00714     	ldr	q20, [x24, #16]
    5b78: 4fd592c5     	fmul.2d	v5, v22, v21[0]
    5b7c: 4e65d6e5     	fadd.2d	v5, v23, v5
    5b80: 4fd59ac6     	fmul.2d	v6, v22, v21[1]
    5b84: 4e66d7a6     	fadd.2d	v6, v29, v6
    5b88: 4fd492d7     	fmul.2d	v23, v22, v20[0]
    5b8c: 4e77d422     	fadd.2d	v2, v1, v23
    5b90: 4fd49ad6     	fmul.2d	v22, v22, v20[1]
    5b94: 4e76d463     	fadd.2d	v3, v3, v22
    5b98: 4fd59276     	fmul.2d	v22, v19, v21[0]
    5b9c: 4e76d741     	fadd.2d	v1, v26, v22
    5ba0: 4fd59a75     	fmul.2d	v21, v19, v21[1]
    5ba4: 4e75d484     	fadd.2d	v4, v4, v21
    5ba8: 4fd49275     	fmul.2d	v21, v19, v20[0]
    5bac: 4e75d4e7     	fadd.2d	v7, v7, v21
    5bb0: 4fd49a73     	fmul.2d	v19, v19, v20[1]
    5bb4: 4e73d652     	fadd.2d	v18, v18, v19
    5bb8: d37df2e0     	lsl	x0, x23, #3
    5bbc: 3ce06a74     	ldr	q20, [x19, x0]
    5bc0: 8b170100     	add	x0, x8, x23
    5bc4: d37df000     	lsl	x0, x0, #3
    5bc8: 3ce06a73     	ldr	q19, [x19, x0]
    5bcc: 4ec618b5     	uzp1.2d	v21, v5, v6
    5bd0: 6e74de34     	fmul.2d	v20, v17, v20
    5bd4: 4e74d6b4     	fadd.2d	v20, v21, v20
    5bd8: d37df2fb     	lsl	x27, x23, #3
    5bdc: 8b170eba     	add	x26, x21, x23, lsl #3
    5be0: 3cbb6ab4     	str	q20, [x21, x27]
    5be4: 4ec658a6     	uzp2.2d	v6, v5, v6
    5be8: 6e73de33     	fmul.2d	v19, v17, v19
    5bec: 4e73d4c6     	fadd.2d	v6, v6, v19
    5bf0: 8b080f58     	add	x24, x26, x8, lsl #3
    5bf4: 3cae6b46     	str	q6, [x26, x14]
    5bf8: 91000af9     	add	x25, x23, #2
    5bfc: d37df320     	lsl	x0, x25, #3
    5c00: 3ce06a74     	ldr	q20, [x19, x0]
    5c04: 8b190100     	add	x0, x8, x25
    5c08: d37df000     	lsl	x0, x0, #3
    5c0c: 3ce06a73     	ldr	q19, [x19, x0]
    5c10: 4ec31855     	uzp1.2d	v21, v2, v3
    5c14: 6e74de34     	fmul.2d	v20, v17, v20
    5c18: 4e74d6b4     	fadd.2d	v20, v21, v20
    5c1c: 910042a0     	add	x0, x21, #16
    5c20: 3cbb6814     	str	q20, [x0, x27]
    5c24: 4ec35854     	uzp2.2d	v20, v2, v3
    5c28: 6e73de33     	fmul.2d	v19, v17, v19
    5c2c: 4e73d693     	fadd.2d	v19, v20, v19
    5c30: 91004340     	add	x0, x26, #16
    5c34: 3cae6813     	str	q19, [x0, x14]
    5c38: 8b1701e0     	add	x0, x15, x23
    5c3c: d37df000     	lsl	x0, x0, #3
    5c40: 3ce06a74     	ldr	q20, [x19, x0]
    5c44: 9b0b5d00     	madd	x0, x8, x11, x23
    5c48: d37df000     	lsl	x0, x0, #3
    5c4c: 3ce06a73     	ldr	q19, [x19, x0]
    5c50: 4ec41835     	uzp1.2d	v21, v1, v4
    5c54: 6e74de34     	fmul.2d	v20, v17, v20
    5c58: 4e74d6b4     	fadd.2d	v20, v21, v20
    5c5c: 8b080f1a     	add	x26, x24, x8, lsl #3
    5c60: 3cae6b14     	str	q20, [x24, x14]
    5c64: 4ec45834     	uzp2.2d	v20, v1, v4
    5c68: 6e73de33     	fmul.2d	v19, v17, v19
    5c6c: 4e73d693     	fadd.2d	v19, v20, v19
    5c70: 3cae6b53     	str	q19, [x26, x14]
    5c74: 8b1901e0     	add	x0, x15, x25
    5c78: d37df000     	lsl	x0, x0, #3
    5c7c: 3ce06a74     	ldr	q20, [x19, x0]
    5c80: 9b0b6500     	madd	x0, x8, x11, x25
    5c84: d37df000     	lsl	x0, x0, #3
    5c88: 3ce06a73     	ldr	q19, [x19, x0]
    5c8c: 4ed218f5     	uzp1.2d	v21, v7, v18
    5c90: 6e74de34     	fmul.2d	v20, v17, v20
    5c94: 4e74d6b4     	fadd.2d	v20, v21, v20
    5c98: 91004300     	add	x0, x24, #16
    5c9c: 3cae6814     	str	q20, [x0, x14]
    5ca0: 4ed258f2     	uzp2.2d	v18, v7, v18
    5ca4: 6e73de33     	fmul.2d	v19, v17, v19
    5ca8: 4e73d652     	fadd.2d	v18, v18, v19
    5cac: 91004340     	add	x0, x26, #16
    5cb0: 3cae6812     	str	q18, [x0, x14]
    5cb4: 910012f7     	add	x23, x23, #4
    5cb8: eb1402ff     	cmp	x23, x20
    5cbc: 54ff7943     	b.lo	0x4be4 <_mech_compact_f64_products+0x3064>
    5cc0: 3608bb48     	tbz	w8, #1, 0x7428 <_mech_compact_f64_products+0x58a8>
    5cc4: b2407fe0     	mov	x0, #4294967295
    5cc8: eb0001bf     	cmp	x13, x0
    5ccc: 540001a9     	b.ls	0x5d00 <_mech_compact_f64_products+0x4180>
    5cd0: 4ea01c01     	mov.16b	v1, v0
    5cd4: 4ea01c02     	mov.16b	v2, v0
    5cd8: 4ea01c03     	mov.16b	v3, v0
    5cdc: 4ea01c04     	mov.16b	v4, v0
    5ce0: 4ea01c05     	mov.16b	v5, v0
    5ce4: 4ea01c06     	mov.16b	v6, v0
    5ce8: 4ea01c07     	mov.16b	v7, v0
    5cec: 4ea01c12     	mov.16b	v18, v0
    5cf0: 4ea01c13     	mov.16b	v19, v0
    5cf4: 4ea01c14     	mov.16b	v20, v0
    5cf8: 4ea01c15     	mov.16b	v21, v0
    5cfc: 1400056c     	b	0x72ac <_mech_compact_f64_products+0x572c>
    5d00: d37df298     	lsl	x24, x20, #3
    5d04: 8b140c97     	add	x23, x4, x20, lsl #3
    5d08: 710081bf     	cmp	w13, #32
    5d0c: 540004c2     	b.hs	0x5da4 <_mech_compact_f64_products+0x4224>
    5d10: 9a8d23e0     	csel	x0, xzr, x13, hs
    5d14: 10000099     	adr	x25, #16
    5d18: b8a05b20     	ldrsw	x0, [x25, w0, uxtw #2]
    5d1c: 8b000339     	add	x25, x25, x0
    5d20: d61f0320     	br	x25
    5d24: 00000684     	udf	#1668
    5d28: 000000b0     	udf	#176
    5d2c: 000000e0     	udf	#224
    5d30: 00000110     	udf	#272
    5d34: 00000140     	udf	#320
    5d38: 00000170     	udf	#368
    5d3c: 000001a0     	udf	#416
    5d40: 000001d0     	udf	#464
    5d44: 00000200     	udf	#512
    5d48: 00000230     	udf	#560
    5d4c: 00000260     	udf	#608
    5d50: 00000290     	udf	#656
    5d54: 000002c0     	udf	#704
    5d58: 000002f0     	udf	#752
    5d5c: 00000320     	udf	#800
    5d60: 00000350     	udf	#848
    5d64: 00000380     	udf	#896
    5d68: 000003b0     	udf	#944
    5d6c: 000003e0     	udf	#992
    5d70: 00000410     	udf	#1040
    5d74: 00000440     	udf	#1088
    5d78: 00000470     	udf	#1136
    5d7c: 000004a0     	udf	#1184
    5d80: 000004d0     	udf	#1232
    5d84: 00000500     	udf	#1280
    5d88: 00000530     	udf	#1328
    5d8c: 00000560     	udf	#1376
    5d90: 00000590     	udf	#1424
    5d94: 000005c0     	udf	#1472
    5d98: 000005f0     	udf	#1520
    5d9c: 00000620     	udf	#1568
    5da0: 00000650     	udf	#1616
    5da4: 4ea01c01     	mov.16b	v1, v0
    5da8: 4ea01c02     	mov.16b	v2, v0
    5dac: 4ea01c03     	mov.16b	v3, v0
    5db0: 4ea01c04     	mov.16b	v4, v0
    5db4: 4ea01c05     	mov.16b	v5, v0
    5db8: 4ea01c06     	mov.16b	v6, v0
    5dbc: 4ea01c07     	mov.16b	v7, v0
    5dc0: 4ea01c12     	mov.16b	v18, v0
    5dc4: 4ea01c13     	mov.16b	v19, v0
    5dc8: 4ea01c14     	mov.16b	v20, v0
    5dcc: 4ea01c15     	mov.16b	v21, v0
    5dd0: 14000537     	b	0x72ac <_mech_compact_f64_products+0x572c>
    5dd4: 4ea01c07     	mov.16b	v7, v0
    5dd8: 4ea01c12     	mov.16b	v18, v0
    5ddc: 4ea01c13     	mov.16b	v19, v0
    5de0: 4ea01c14     	mov.16b	v20, v0
    5de4: 4ea01c15     	mov.16b	v21, v0
    5de8: 4ea01c16     	mov.16b	v22, v0
    5dec: 4ea01c17     	mov.16b	v23, v0
    5df0: 4ea01c18     	mov.16b	v24, v0
    5df4: 4ea01c19     	mov.16b	v25, v0
    5df8: 4ea01c1c     	mov.16b	v28, v0
    5dfc: 4ea01c1f     	mov.16b	v31, v0
    5e00: 1400018a     	b	0x6428 <_mech_compact_f64_products+0x48a8>
    5e04: 4ea01c01     	mov.16b	v1, v0
    5e08: 4ea01c02     	mov.16b	v2, v0
    5e0c: 4ea01c03     	mov.16b	v3, v0
    5e10: 4ea01c04     	mov.16b	v4, v0
    5e14: 4ea01c05     	mov.16b	v5, v0
    5e18: 4ea01c06     	mov.16b	v6, v0
    5e1c: 4ea01c16     	mov.16b	v22, v0
    5e20: 4ea01c17     	mov.16b	v23, v0
    5e24: 4ea01c18     	mov.16b	v24, v0
    5e28: 4ea01c19     	mov.16b	v25, v0
    5e2c: 4ea01c1a     	mov.16b	v26, v0
    5e30: 1400019c     	b	0x64a0 <_mech_compact_f64_products+0x4920>
    5e34: 4ea01c01     	mov.16b	v1, v0
    5e38: 4ea01c02     	mov.16b	v2, v0
    5e3c: 4ea01c03     	mov.16b	v3, v0
    5e40: 4ea01c04     	mov.16b	v4, v0
    5e44: 4ea01c05     	mov.16b	v5, v0
    5e48: 4ea01c06     	mov.16b	v6, v0
    5e4c: 4ea01c07     	mov.16b	v7, v0
    5e50: 4ea01c12     	mov.16b	v18, v0
    5e54: 4ea01c13     	mov.16b	v19, v0
    5e58: 4ea01c14     	mov.16b	v20, v0
    5e5c: 4ea01c15     	mov.16b	v21, v0
    5e60: 140001ae     	b	0x6518 <_mech_compact_f64_products+0x4998>
    5e64: 4ea01c05     	mov.16b	v5, v0
    5e68: 4ea01c07     	mov.16b	v7, v0
    5e6c: 4ea01c12     	mov.16b	v18, v0
    5e70: 4ea01c13     	mov.16b	v19, v0
    5e74: 4ea01c14     	mov.16b	v20, v0
    5e78: 4ea01c15     	mov.16b	v21, v0
    5e7c: 4ea01c16     	mov.16b	v22, v0
    5e80: 4ea01c17     	mov.16b	v23, v0
    5e84: 4ea01c19     	mov.16b	v25, v0
    5e88: 4ea01c1c     	mov.16b	v28, v0
    5e8c: 4ea01c1f     	mov.16b	v31, v0
    5e90: 140001c0     	b	0x6590 <_mech_compact_f64_products+0x4a10>
    5e94: 4ea01c01     	mov.16b	v1, v0
    5e98: 4ea01c02     	mov.16b	v2, v0
    5e9c: 4ea01c03     	mov.16b	v3, v0
    5ea0: 4ea01c04     	mov.16b	v4, v0
    5ea4: 4ea01c06     	mov.16b	v6, v0
    5ea8: 4ea01c16     	mov.16b	v22, v0
    5eac: 4ea01c17     	mov.16b	v23, v0
    5eb0: 4ea01c18     	mov.16b	v24, v0
    5eb4: 4ea01c19     	mov.16b	v25, v0
    5eb8: 4ea01c1a     	mov.16b	v26, v0
    5ebc: 4ea01c1b     	mov.16b	v27, v0
    5ec0: 140001d2     	b	0x6608 <_mech_compact_f64_products+0x4a88>
    5ec4: 4ea01c01     	mov.16b	v1, v0
    5ec8: 4ea01c02     	mov.16b	v2, v0
    5ecc: 4ea01c03     	mov.16b	v3, v0
    5ed0: 4ea01c04     	mov.16b	v4, v0
    5ed4: 4ea01c05     	mov.16b	v5, v0
    5ed8: 4ea01c06     	mov.16b	v6, v0
    5edc: 4ea01c07     	mov.16b	v7, v0
    5ee0: 4ea01c12     	mov.16b	v18, v0
    5ee4: 4ea01c13     	mov.16b	v19, v0
    5ee8: 4ea01c14     	mov.16b	v20, v0
    5eec: 4ea01c15     	mov.16b	v21, v0
    5ef0: 140001e4     	b	0x6680 <_mech_compact_f64_products+0x4b00>
    5ef4: 4ea01c02     	mov.16b	v2, v0
    5ef8: 4ea01c04     	mov.16b	v4, v0
    5efc: 4ea01c05     	mov.16b	v5, v0
    5f00: 4ea01c07     	mov.16b	v7, v0
    5f04: 4ea01c12     	mov.16b	v18, v0
    5f08: 4ea01c13     	mov.16b	v19, v0
    5f0c: 4ea01c14     	mov.16b	v20, v0
    5f10: 4ea01c16     	mov.16b	v22, v0
    5f14: 4ea01c19     	mov.16b	v25, v0
    5f18: 4ea01c1c     	mov.16b	v28, v0
    5f1c: 4ea01c1f     	mov.16b	v31, v0
    5f20: 140001f6     	b	0x66f8 <_mech_compact_f64_products+0x4b78>
    5f24: 4ea01c01     	mov.16b	v1, v0
    5f28: 4ea01c03     	mov.16b	v3, v0
    5f2c: 4ea01c06     	mov.16b	v6, v0
    5f30: 4ea01c14     	mov.16b	v20, v0
    5f34: 4ea01c15     	mov.16b	v21, v0
    5f38: 4ea01c16     	mov.16b	v22, v0
    5f3c: 4ea01c17     	mov.16b	v23, v0
    5f40: 4ea01c18     	mov.16b	v24, v0
    5f44: 4ea01c19     	mov.16b	v25, v0
    5f48: 4ea01c1b     	mov.16b	v27, v0
    5f4c: 4ea01c1e     	mov.16b	v30, v0
    5f50: 14000208     	b	0x6770 <_mech_compact_f64_products+0x4bf0>
    5f54: 4ea01c01     	mov.16b	v1, v0
    5f58: 4ea01c02     	mov.16b	v2, v0
    5f5c: 4ea01c03     	mov.16b	v3, v0
    5f60: 4ea01c04     	mov.16b	v4, v0
    5f64: 4ea01c05     	mov.16b	v5, v0
    5f68: 4ea01c06     	mov.16b	v6, v0
    5f6c: 4ea01c07     	mov.16b	v7, v0
    5f70: 4ea01c12     	mov.16b	v18, v0
    5f74: 4ea01c13     	mov.16b	v19, v0
    5f78: 4ea01c14     	mov.16b	v20, v0
    5f7c: 4ea01c15     	mov.16b	v21, v0
    5f80: 1400021a     	b	0x67e8 <_mech_compact_f64_products+0x4c68>
    5f84: 4ea01c01     	mov.16b	v1, v0
    5f88: 4ea01c02     	mov.16b	v2, v0
    5f8c: 4ea01c03     	mov.16b	v3, v0
    5f90: 4ea01c04     	mov.16b	v4, v0
    5f94: 4ea01c05     	mov.16b	v5, v0
    5f98: 4ea01c07     	mov.16b	v7, v0
    5f9c: 4ea01c12     	mov.16b	v18, v0
    5fa0: 4ea01c13     	mov.16b	v19, v0
    5fa4: 4ea01c19     	mov.16b	v25, v0
    5fa8: 4ea01c1c     	mov.16b	v28, v0
    5fac: 4ea01c1f     	mov.16b	v31, v0
    5fb0: 1400022c     	b	0x6860 <_mech_compact_f64_products+0x4ce0>
    5fb4: 4ea01c06     	mov.16b	v6, v0
    5fb8: 4ea01c12     	mov.16b	v18, v0
    5fbc: 4ea01c13     	mov.16b	v19, v0
    5fc0: 4ea01c14     	mov.16b	v20, v0
    5fc4: 4ea01c15     	mov.16b	v21, v0
    5fc8: 4ea01c16     	mov.16b	v22, v0
    5fcc: 4ea01c17     	mov.16b	v23, v0
    5fd0: 4ea01c18     	mov.16b	v24, v0
    5fd4: 4ea01c19     	mov.16b	v25, v0
    5fd8: 4ea01c1b     	mov.16b	v27, v0
    5fdc: 4ea01c1e     	mov.16b	v30, v0
    5fe0: 1400023e     	b	0x68d8 <_mech_compact_f64_products+0x4d58>
    5fe4: 4ea01c01     	mov.16b	v1, v0
    5fe8: 4ea01c02     	mov.16b	v2, v0
    5fec: 4ea01c03     	mov.16b	v3, v0
    5ff0: 4ea01c04     	mov.16b	v4, v0
    5ff4: 4ea01c05     	mov.16b	v5, v0
    5ff8: 4ea01c06     	mov.16b	v6, v0
    5ffc: 4ea01c07     	mov.16b	v7, v0
    6000: 4ea01c15     	mov.16b	v21, v0
    6004: 4ea01c16     	mov.16b	v22, v0
    6008: 4ea01c17     	mov.16b	v23, v0
    600c: 4ea01c18     	mov.16b	v24, v0
    6010: 14000250     	b	0x6950 <_mech_compact_f64_products+0x4dd0>
    6014: 4ea01c01     	mov.16b	v1, v0
    6018: 4ea01c02     	mov.16b	v2, v0
    601c: 4ea01c03     	mov.16b	v3, v0
    6020: 4ea01c04     	mov.16b	v4, v0
    6024: 4ea01c05     	mov.16b	v5, v0
    6028: 4ea01c06     	mov.16b	v6, v0
    602c: 4ea01c07     	mov.16b	v7, v0
    6030: 4ea01c12     	mov.16b	v18, v0
    6034: 4ea01c13     	mov.16b	v19, v0
    6038: 4ea01c14     	mov.16b	v20, v0
    603c: 4ea01c1f     	mov.16b	v31, v0
    6040: 14000262     	b	0x69c8 <_mech_compact_f64_products+0x4e48>
    6044: 4ea01c06     	mov.16b	v6, v0
    6048: 4ea01c07     	mov.16b	v7, v0
    604c: 4ea01c12     	mov.16b	v18, v0
    6050: 4ea01c13     	mov.16b	v19, v0
    6054: 4ea01c14     	mov.16b	v20, v0
    6058: 4ea01c15     	mov.16b	v21, v0
    605c: 4ea01c16     	mov.16b	v22, v0
    6060: 4ea01c17     	mov.16b	v23, v0
    6064: 4ea01c18     	mov.16b	v24, v0
    6068: 4ea01c1b     	mov.16b	v27, v0
    606c: 4ea01c1e     	mov.16b	v30, v0
    6070: 14000274     	b	0x6a40 <_mech_compact_f64_products+0x4ec0>
    6074: 4ea01c01     	mov.16b	v1, v0
    6078: 4ea01c02     	mov.16b	v2, v0
    607c: 4ea01c03     	mov.16b	v3, v0
    6080: 4ea01c04     	mov.16b	v4, v0
    6084: 4ea01c05     	mov.16b	v5, v0
    6088: 4ea01c16     	mov.16b	v22, v0
    608c: 4ea01c17     	mov.16b	v23, v0
    6090: 4ea01c18     	mov.16b	v24, v0
    6094: 4ea01c19     	mov.16b	v25, v0
    6098: 4ea01c1a     	mov.16b	v26, v0
    609c: 4ea01c1b     	mov.16b	v27, v0
    60a0: 14000286     	b	0x6ab8 <_mech_compact_f64_products+0x4f38>
    60a4: 4ea01c01     	mov.16b	v1, v0
    60a8: 4ea01c02     	mov.16b	v2, v0
    60ac: 4ea01c03     	mov.16b	v3, v0
    60b0: 4ea01c04     	mov.16b	v4, v0
    60b4: 4ea01c05     	mov.16b	v5, v0
    60b8: 4ea01c06     	mov.16b	v6, v0
    60bc: 4ea01c07     	mov.16b	v7, v0
    60c0: 4ea01c12     	mov.16b	v18, v0
    60c4: 4ea01c13     	mov.16b	v19, v0
    60c8: 4ea01c14     	mov.16b	v20, v0
    60cc: 4ea01c15     	mov.16b	v21, v0
    60d0: 14000298     	b	0x6b30 <_mech_compact_f64_products+0x4fb0>
    60d4: 4ea01c03     	mov.16b	v3, v0
    60d8: 4ea01c04     	mov.16b	v4, v0
    60dc: 4ea01c06     	mov.16b	v6, v0
    60e0: 4ea01c07     	mov.16b	v7, v0
    60e4: 4ea01c12     	mov.16b	v18, v0
    60e8: 4ea01c13     	mov.16b	v19, v0
    60ec: 4ea01c14     	mov.16b	v20, v0
    60f0: 4ea01c15     	mov.16b	v21, v0
    60f4: 4ea01c18     	mov.16b	v24, v0
    60f8: 4ea01c1b     	mov.16b	v27, v0
    60fc: 4ea01c1e     	mov.16b	v30, v0
    6100: 140002aa     	b	0x6ba8 <_mech_compact_f64_products+0x5028>
    6104: 4ea01c01     	mov.16b	v1, v0
    6108: 4ea01c02     	mov.16b	v2, v0
    610c: 4ea01c05     	mov.16b	v5, v0
    6110: 4ea01c14     	mov.16b	v20, v0
    6114: 4ea01c15     	mov.16b	v21, v0
    6118: 4ea01c16     	mov.16b	v22, v0
    611c: 4ea01c17     	mov.16b	v23, v0
    6120: 4ea01c18     	mov.16b	v24, v0
    6124: 4ea01c19     	mov.16b	v25, v0
    6128: 4ea01c1a     	mov.16b	v26, v0
    612c: 4ea01c1d     	mov.16b	v29, v0
    6130: 140002bc     	b	0x6c20 <_mech_compact_f64_products+0x50a0>
    6134: 4ea01c01     	mov.16b	v1, v0
    6138: 4ea01c02     	mov.16b	v2, v0
    613c: 4ea01c03     	mov.16b	v3, v0
    6140: 4ea01c04     	mov.16b	v4, v0
    6144: 4ea01c05     	mov.16b	v5, v0
    6148: 4ea01c06     	mov.16b	v6, v0
    614c: 4ea01c07     	mov.16b	v7, v0
    6150: 4ea01c12     	mov.16b	v18, v0
    6154: 4ea01c13     	mov.16b	v19, v0
    6158: 4ea01c14     	mov.16b	v20, v0
    615c: 4ea01c15     	mov.16b	v21, v0
    6160: 140002ce     	b	0x6c98 <_mech_compact_f64_products+0x5118>
    6164: 4ea01c01     	mov.16b	v1, v0
    6168: 4ea01c02     	mov.16b	v2, v0
    616c: 4ea01c03     	mov.16b	v3, v0
    6170: 4ea01c04     	mov.16b	v4, v0
    6174: 4ea01c06     	mov.16b	v6, v0
    6178: 4ea01c07     	mov.16b	v7, v0
    617c: 4ea01c12     	mov.16b	v18, v0
    6180: 4ea01c13     	mov.16b	v19, v0
    6184: 4ea01c18     	mov.16b	v24, v0
    6188: 4ea01c1b     	mov.16b	v27, v0
    618c: 4ea01c1e     	mov.16b	v30, v0
    6190: 140002e0     	b	0x6d10 <_mech_compact_f64_products+0x5190>
    6194: 4ea01c05     	mov.16b	v5, v0
    6198: 4ea01c12     	mov.16b	v18, v0
    619c: 4ea01c13     	mov.16b	v19, v0
    61a0: 4ea01c14     	mov.16b	v20, v0
    61a4: 4ea01c15     	mov.16b	v21, v0
    61a8: 4ea01c16     	mov.16b	v22, v0
    61ac: 4ea01c17     	mov.16b	v23, v0
    61b0: 4ea01c18     	mov.16b	v24, v0
    61b4: 4ea01c19     	mov.16b	v25, v0
    61b8: 4ea01c1a     	mov.16b	v26, v0
    61bc: 4ea01c1d     	mov.16b	v29, v0
    61c0: 140002f2     	b	0x6d88 <_mech_compact_f64_products+0x5208>
    61c4: 4ea01c01     	mov.16b	v1, v0
    61c8: 4ea01c02     	mov.16b	v2, v0
    61cc: 4ea01c03     	mov.16b	v3, v0
    61d0: 4ea01c04     	mov.16b	v4, v0
    61d4: 4ea01c05     	mov.16b	v5, v0
    61d8: 4ea01c06     	mov.16b	v6, v0
    61dc: 4ea01c07     	mov.16b	v7, v0
    61e0: 4ea01c15     	mov.16b	v21, v0
    61e4: 4ea01c16     	mov.16b	v22, v0
    61e8: 4ea01c17     	mov.16b	v23, v0
    61ec: 4ea01c18     	mov.16b	v24, v0
    61f0: 14000304     	b	0x6e00 <_mech_compact_f64_products+0x5280>
    61f4: 4ea01c01     	mov.16b	v1, v0
    61f8: 4ea01c02     	mov.16b	v2, v0
    61fc: 4ea01c03     	mov.16b	v3, v0
    6200: 4ea01c04     	mov.16b	v4, v0
    6204: 4ea01c05     	mov.16b	v5, v0
    6208: 4ea01c06     	mov.16b	v6, v0
    620c: 4ea01c07     	mov.16b	v7, v0
    6210: 4ea01c12     	mov.16b	v18, v0
    6214: 4ea01c13     	mov.16b	v19, v0
    6218: 4ea01c14     	mov.16b	v20, v0
    621c: 4ea01c1e     	mov.16b	v30, v0
    6220: 14000316     	b	0x6e78 <_mech_compact_f64_products+0x52f8>
    6224: 4ea01c06     	mov.16b	v6, v0
    6228: 4ea01c07     	mov.16b	v7, v0
    622c: 4ea01c12     	mov.16b	v18, v0
    6230: 4ea01c13     	mov.16b	v19, v0
    6234: 4ea01c14     	mov.16b	v20, v0
    6238: 4ea01c15     	mov.16b	v21, v0
    623c: 4ea01c16     	mov.16b	v22, v0
    6240: 4ea01c17     	mov.16b	v23, v0
    6244: 4ea01c18     	mov.16b	v24, v0
    6248: 4ea01c1a     	mov.16b	v26, v0
    624c: 4ea01c1d     	mov.16b	v29, v0
    6250: 14000328     	b	0x6ef0 <_mech_compact_f64_products+0x5370>
    6254: 4ea01c01     	mov.16b	v1, v0
    6258: 4ea01c02     	mov.16b	v2, v0
    625c: 4ea01c03     	mov.16b	v3, v0
    6260: 4ea01c04     	mov.16b	v4, v0
    6264: 4ea01c05     	mov.16b	v5, v0
    6268: 4ea01c16     	mov.16b	v22, v0
    626c: 4ea01c17     	mov.16b	v23, v0
    6270: 4ea01c18     	mov.16b	v24, v0
    6274: 4ea01c19     	mov.16b	v25, v0
    6278: 4ea01c1a     	mov.16b	v26, v0
    627c: 4ea01c1b     	mov.16b	v27, v0
    6280: 1400033a     	b	0x6f68 <_mech_compact_f64_products+0x53e8>
    6284: 4ea01c01     	mov.16b	v1, v0
    6288: 4ea01c02     	mov.16b	v2, v0
    628c: 4ea01c03     	mov.16b	v3, v0
    6290: 4ea01c04     	mov.16b	v4, v0
    6294: 4ea01c05     	mov.16b	v5, v0
    6298: 4ea01c06     	mov.16b	v6, v0
    629c: 4ea01c07     	mov.16b	v7, v0
    62a0: 4ea01c12     	mov.16b	v18, v0
    62a4: 4ea01c13     	mov.16b	v19, v0
    62a8: 4ea01c14     	mov.16b	v20, v0
    62ac: 4ea01c15     	mov.16b	v21, v0
    62b0: 1400034c     	b	0x6fe0 <_mech_compact_f64_products+0x5460>
    62b4: 4ea01c03     	mov.16b	v3, v0
    62b8: 4ea01c05     	mov.16b	v5, v0
    62bc: 4ea01c06     	mov.16b	v6, v0
    62c0: 4ea01c12     	mov.16b	v18, v0
    62c4: 4ea01c13     	mov.16b	v19, v0
    62c8: 4ea01c14     	mov.16b	v20, v0
    62cc: 4ea01c15     	mov.16b	v21, v0
    62d0: 4ea01c16     	mov.16b	v22, v0
    62d4: 4ea01c17     	mov.16b	v23, v0
    62d8: 4ea01c1a     	mov.16b	v26, v0
    62dc: 4ea01c1d     	mov.16b	v29, v0
    62e0: 1400035e     	b	0x7058 <_mech_compact_f64_products+0x54d8>
    62e4: 4ea01c01     	mov.16b	v1, v0
    62e8: 4ea01c02     	mov.16b	v2, v0
    62ec: 4ea01c04     	mov.16b	v4, v0
    62f0: 4ea01c07     	mov.16b	v7, v0
    62f4: 4ea01c14     	mov.16b	v20, v0
    62f8: 4ea01c16     	mov.16b	v22, v0
    62fc: 4ea01c17     	mov.16b	v23, v0
    6300: 4ea01c18     	mov.16b	v24, v0
    6304: 4ea01c19     	mov.16b	v25, v0
    6308: 4ea01c1a     	mov.16b	v26, v0
    630c: 4ea01c1c     	mov.16b	v28, v0
    6310: 14000370     	b	0x70d0 <_mech_compact_f64_products+0x5550>
    6314: 4ea01c01     	mov.16b	v1, v0
    6318: 4ea01c02     	mov.16b	v2, v0
    631c: 4ea01c03     	mov.16b	v3, v0
    6320: 4ea01c04     	mov.16b	v4, v0
    6324: 4ea01c05     	mov.16b	v5, v0
    6328: 4ea01c06     	mov.16b	v6, v0
    632c: 4ea01c07     	mov.16b	v7, v0
    6330: 4ea01c12     	mov.16b	v18, v0
    6334: 4ea01c13     	mov.16b	v19, v0
    6338: 4ea01c14     	mov.16b	v20, v0
    633c: 4ea01c15     	mov.16b	v21, v0
    6340: 14000382     	b	0x7148 <_mech_compact_f64_products+0x55c8>
    6344: 4ea01c01     	mov.16b	v1, v0
    6348: 4ea01c02     	mov.16b	v2, v0
    634c: 4ea01c03     	mov.16b	v3, v0
    6350: 4ea01c04     	mov.16b	v4, v0
    6354: 4ea01c05     	mov.16b	v5, v0
    6358: 4ea01c06     	mov.16b	v6, v0
    635c: 4ea01c12     	mov.16b	v18, v0
    6360: 4ea01c13     	mov.16b	v19, v0
    6364: 4ea01c17     	mov.16b	v23, v0
    6368: 4ea01c1a     	mov.16b	v26, v0
    636c: 4ea01c1d     	mov.16b	v29, v0
    6370: 14000394     	b	0x71c0 <_mech_compact_f64_products+0x5640>
    6374: 4ea01c01     	mov.16b	v1, v0
    6378: 4ea01c07     	mov.16b	v7, v0
    637c: 4ea01c12     	mov.16b	v18, v0
    6380: 4ea01c13     	mov.16b	v19, v0
    6384: 4ea01c14     	mov.16b	v20, v0
    6388: 4ea01c15     	mov.16b	v21, v0
    638c: 4ea01c16     	mov.16b	v22, v0
    6390: 4ea01c19     	mov.16b	v25, v0
    6394: 4ea01c1a     	mov.16b	v26, v0
    6398: 4ea01c1c     	mov.16b	v28, v0
    639c: 4ea01c1d     	mov.16b	v29, v0
    63a0: 4ea01c1f     	mov.16b	v31, v0
    63a4: 140003a5     	b	0x7238 <_mech_compact_f64_products+0x56b8>
    63a8: 3dc002c2     	ldr	q2, [x22]
    63ac: 3dc006c1     	ldr	q1, [x22, #16]
    63b0: 3cf86885     	ldr	q5, [x4, x24]
    63b4: 91004080     	add	x0, x4, #16
    63b8: 3cf86804     	ldr	q4, [x0, x24]
    63bc: 91008080     	add	x0, x4, #32
    63c0: 3cf86803     	ldr	q3, [x0, x24]
    63c4: 8b080ef7     	add	x23, x23, x8, lsl #3
    63c8: 4fc59046     	fmul.2d	v6, v2, v5[0]
    63cc: 4e66d418     	fadd.2d	v24, v0, v6
    63d0: 4fc59026     	fmul.2d	v6, v1, v5[0]
    63d4: 4e66d417     	fadd.2d	v23, v0, v6
    63d8: 4fc59846     	fmul.2d	v6, v2, v5[1]
    63dc: 4e66d415     	fadd.2d	v21, v0, v6
    63e0: 4fc59825     	fmul.2d	v5, v1, v5[1]
    63e4: 4e65d414     	fadd.2d	v20, v0, v5
    63e8: 4fc49045     	fmul.2d	v5, v2, v4[0]
    63ec: 4e65d413     	fadd.2d	v19, v0, v5
    63f0: 4fc49025     	fmul.2d	v5, v1, v4[0]
    63f4: 4e65d416     	fadd.2d	v22, v0, v5
    63f8: 4fc49845     	fmul.2d	v5, v2, v4[1]
    63fc: 4e65d419     	fadd.2d	v25, v0, v5
    6400: 4fc49824     	fmul.2d	v4, v1, v4[1]
    6404: 4e64d41c     	fadd.2d	v28, v0, v4
    6408: 4fc39044     	fmul.2d	v4, v2, v3[0]
    640c: 4e64d41f     	fadd.2d	v31, v0, v4
    6410: 4fc39024     	fmul.2d	v4, v1, v3[0]
    6414: 4e64d412     	fadd.2d	v18, v0, v4
    6418: 4fc39842     	fmul.2d	v2, v2, v3[1]
    641c: 4e62d407     	fadd.2d	v7, v0, v2
    6420: 4fc39821     	fmul.2d	v1, v1, v3[1]
    6424: 4e61d400     	fadd.2d	v0, v0, v1
    6428: 3dc00add     	ldr	q29, [x22, #32]
    642c: 3dc00edb     	ldr	q27, [x22, #48]
    6430: 3dc002e1     	ldr	q1, [x23]
    6434: 3dc006e8     	ldr	q8, [x23, #16]
    6438: 3dc00afe     	ldr	q30, [x23, #32]
    643c: 8b080ef7     	add	x23, x23, x8, lsl #3
    6440: 4fc193a2     	fmul.2d	v2, v29, v1[0]
    6444: 4e62d706     	fadd.2d	v6, v24, v2
    6448: 4fc19362     	fmul.2d	v2, v27, v1[0]
    644c: 4e62d6e5     	fadd.2d	v5, v23, v2
    6450: 4fc19ba2     	fmul.2d	v2, v29, v1[1]
    6454: 4e62d6a4     	fadd.2d	v4, v21, v2
    6458: 4fc19b61     	fmul.2d	v1, v27, v1[1]
    645c: 4e61d682     	fadd.2d	v2, v20, v1
    6460: 4fc893a1     	fmul.2d	v1, v29, v8[0]
    6464: 4e61d661     	fadd.2d	v1, v19, v1
    6468: 4fc89363     	fmul.2d	v3, v27, v8[0]
    646c: 4e63d6c3     	fadd.2d	v3, v22, v3
    6470: 4fc89bb3     	fmul.2d	v19, v29, v8[1]
    6474: 4e73d73a     	fadd.2d	v26, v25, v19
    6478: 4fc89b73     	fmul.2d	v19, v27, v8[1]
    647c: 4e73d799     	fadd.2d	v25, v28, v19
    6480: 4fde93b3     	fmul.2d	v19, v29, v30[0]
    6484: 4e73d7f8     	fadd.2d	v24, v31, v19
    6488: 4fde9373     	fmul.2d	v19, v27, v30[0]
    648c: 4e73d657     	fadd.2d	v23, v18, v19
    6490: 4fde9bb2     	fmul.2d	v18, v29, v30[1]
    6494: 4e72d4f6     	fadd.2d	v22, v7, v18
    6498: 4fde9b67     	fmul.2d	v7, v27, v30[1]
    649c: 4e67d400     	fadd.2d	v0, v0, v7
    64a0: 3dc012dc     	ldr	q28, [x22, #64]
    64a4: 3dc016db     	ldr	q27, [x22, #80]
    64a8: 3dc002e7     	ldr	q7, [x23]
    64ac: 3dc006fe     	ldr	q30, [x23, #16]
    64b0: 3dc00afd     	ldr	q29, [x23, #32]
    64b4: 8b080ef7     	add	x23, x23, x8, lsl #3
    64b8: 4fc79392     	fmul.2d	v18, v28, v7[0]
    64bc: 4e72d4d5     	fadd.2d	v21, v6, v18
    64c0: 4fc79366     	fmul.2d	v6, v27, v7[0]
    64c4: 4e66d4b4     	fadd.2d	v20, v5, v6
    64c8: 4fc79b85     	fmul.2d	v5, v28, v7[1]
    64cc: 4e65d493     	fadd.2d	v19, v4, v5
    64d0: 4fc79b64     	fmul.2d	v4, v27, v7[1]
    64d4: 4e64d452     	fadd.2d	v18, v2, v4
    64d8: 4fde9382     	fmul.2d	v2, v28, v30[0]
    64dc: 4e62d427     	fadd.2d	v7, v1, v2
    64e0: 4fde9361     	fmul.2d	v1, v27, v30[0]
    64e4: 4e61d466     	fadd.2d	v6, v3, v1
    64e8: 4fde9b81     	fmul.2d	v1, v28, v30[1]
    64ec: 4e61d745     	fadd.2d	v5, v26, v1
    64f0: 4fde9b61     	fmul.2d	v1, v27, v30[1]
    64f4: 4e61d724     	fadd.2d	v4, v25, v1
    64f8: 4fdd9381     	fmul.2d	v1, v28, v29[0]
    64fc: 4e61d703     	fadd.2d	v3, v24, v1
    6500: 4fdd9361     	fmul.2d	v1, v27, v29[0]
    6504: 4e61d6e2     	fadd.2d	v2, v23, v1
    6508: 4fdd9b81     	fmul.2d	v1, v28, v29[1]
    650c: 4e61d6c1     	fadd.2d	v1, v22, v1
    6510: 4fdd9b76     	fmul.2d	v22, v27, v29[1]
    6514: 4e76d400     	fadd.2d	v0, v0, v22
    6518: 3dc01ada     	ldr	q26, [x22, #96]
    651c: 3dc01ed8     	ldr	q24, [x22, #112]
    6520: 3dc002f6     	ldr	q22, [x23]
    6524: 3dc006fd     	ldr	q29, [x23, #16]
    6528: 3dc00afb     	ldr	q27, [x23, #32]
    652c: 8b080ef7     	add	x23, x23, x8, lsl #3
    6530: 4fd69357     	fmul.2d	v23, v26, v22[0]
    6534: 4e77d6b7     	fadd.2d	v23, v21, v23
    6538: 4fd69315     	fmul.2d	v21, v24, v22[0]
    653c: 4e75d695     	fadd.2d	v21, v20, v21
    6540: 4fd69b54     	fmul.2d	v20, v26, v22[1]
    6544: 4e74d674     	fadd.2d	v20, v19, v20
    6548: 4fd69b13     	fmul.2d	v19, v24, v22[1]
    654c: 4e73d656     	fadd.2d	v22, v18, v19
    6550: 4fdd9352     	fmul.2d	v18, v26, v29[0]
    6554: 4e72d4f9     	fadd.2d	v25, v7, v18
    6558: 4fdd9307     	fmul.2d	v7, v24, v29[0]
    655c: 4e67d4dc     	fadd.2d	v28, v6, v7
    6560: 4fdd9b46     	fmul.2d	v6, v26, v29[1]
    6564: 4e66d4bf     	fadd.2d	v31, v5, v6
    6568: 4fdd9b05     	fmul.2d	v5, v24, v29[1]
    656c: 4e65d493     	fadd.2d	v19, v4, v5
    6570: 4fdb9344     	fmul.2d	v4, v26, v27[0]
    6574: 4e64d472     	fadd.2d	v18, v3, v4
    6578: 4fdb9303     	fmul.2d	v3, v24, v27[0]
    657c: 4e63d447     	fadd.2d	v7, v2, v3
    6580: 4fdb9b42     	fmul.2d	v2, v26, v27[1]
    6584: 4e62d425     	fadd.2d	v5, v1, v2
    6588: 4fdb9b01     	fmul.2d	v1, v24, v27[1]
    658c: 4e61d400     	fadd.2d	v0, v0, v1
    6590: 3dc022d8     	ldr	q24, [x22, #128]
    6594: 3dc026dd     	ldr	q29, [x22, #144]
    6598: 3dc002e3     	ldr	q3, [x23]
    659c: 3dc006e8     	ldr	q8, [x23, #16]
    65a0: 3dc00afe     	ldr	q30, [x23, #32]
    65a4: 8b080ef7     	add	x23, x23, x8, lsl #3
    65a8: 4fc39301     	fmul.2d	v1, v24, v3[0]
    65ac: 4e61d6e4     	fadd.2d	v4, v23, v1
    65b0: 4fc393a1     	fmul.2d	v1, v29, v3[0]
    65b4: 4e61d6a2     	fadd.2d	v2, v21, v1
    65b8: 4fc39b01     	fmul.2d	v1, v24, v3[1]
    65bc: 4e61d681     	fadd.2d	v1, v20, v1
    65c0: 4fc39ba3     	fmul.2d	v3, v29, v3[1]
    65c4: 4e63d6c3     	fadd.2d	v3, v22, v3
    65c8: 4fc89306     	fmul.2d	v6, v24, v8[0]
    65cc: 4e66d726     	fadd.2d	v6, v25, v6
    65d0: 4fc893b4     	fmul.2d	v20, v29, v8[0]
    65d4: 4e74d79b     	fadd.2d	v27, v28, v20
    65d8: 4fc89b14     	fmul.2d	v20, v24, v8[1]
    65dc: 4e74d7fa     	fadd.2d	v26, v31, v20
    65e0: 4fc89bb4     	fmul.2d	v20, v29, v8[1]
    65e4: 4e74d679     	fadd.2d	v25, v19, v20
    65e8: 4fde9313     	fmul.2d	v19, v24, v30[0]
    65ec: 4e73d657     	fadd.2d	v23, v18, v19
    65f0: 4fde93b2     	fmul.2d	v18, v29, v30[0]
    65f4: 4e72d4f6     	fadd.2d	v22, v7, v18
    65f8: 4fde9b07     	fmul.2d	v7, v24, v30[1]
    65fc: 4e67d4b8     	fadd.2d	v24, v5, v7
    6600: 4fde9ba5     	fmul.2d	v5, v29, v30[1]
    6604: 4e65d400     	fadd.2d	v0, v0, v5
    6608: 3dc02add     	ldr	q29, [x22, #160]
    660c: 3dc02edc     	ldr	q28, [x22, #176]
    6610: 3dc002e5     	ldr	q5, [x23]
    6614: 3dc006ff     	ldr	q31, [x23, #16]
    6618: 3dc00afe     	ldr	q30, [x23, #32]
    661c: 8b080ef7     	add	x23, x23, x8, lsl #3
    6620: 4fc593a7     	fmul.2d	v7, v29, v5[0]
    6624: 4e67d494     	fadd.2d	v20, v4, v7
    6628: 4fc59384     	fmul.2d	v4, v28, v5[0]
    662c: 4e64d455     	fadd.2d	v21, v2, v4
    6630: 4fc59ba2     	fmul.2d	v2, v29, v5[1]
    6634: 4e62d433     	fadd.2d	v19, v1, v2
    6638: 4fc59b81     	fmul.2d	v1, v28, v5[1]
    663c: 4e61d472     	fadd.2d	v18, v3, v1
    6640: 4fdf93a1     	fmul.2d	v1, v29, v31[0]
    6644: 4e61d4c7     	fadd.2d	v7, v6, v1
    6648: 4fdf9381     	fmul.2d	v1, v28, v31[0]
    664c: 4e61d765     	fadd.2d	v5, v27, v1
    6650: 4fdf9ba1     	fmul.2d	v1, v29, v31[1]
    6654: 4e61d744     	fadd.2d	v4, v26, v1
    6658: 4fdf9b81     	fmul.2d	v1, v28, v31[1]
    665c: 4e61d723     	fadd.2d	v3, v25, v1
    6660: 4fde93a1     	fmul.2d	v1, v29, v30[0]
    6664: 4e61d6e1     	fadd.2d	v1, v23, v1
    6668: 4fde9382     	fmul.2d	v2, v28, v30[0]
    666c: 4e62d6c2     	fadd.2d	v2, v22, v2
    6670: 4fde9ba6     	fmul.2d	v6, v29, v30[1]
    6674: 4e66d706     	fadd.2d	v6, v24, v6
    6678: 4fde9b96     	fmul.2d	v22, v28, v30[1]
    667c: 4e76d400     	fadd.2d	v0, v0, v22
    6680: 3dc032d8     	ldr	q24, [x22, #192]
    6684: 3dc036d7     	ldr	q23, [x22, #208]
    6688: 3dc002fc     	ldr	q28, [x23]
    668c: 3dc006fb     	ldr	q27, [x23, #16]
    6690: 3dc00afa     	ldr	q26, [x23, #32]
    6694: 8b080ef7     	add	x23, x23, x8, lsl #3
    6698: 4fdc9316     	fmul.2d	v22, v24, v28[0]
    669c: 4e76d694     	fadd.2d	v20, v20, v22
    66a0: 4fdc92f6     	fmul.2d	v22, v23, v28[0]
    66a4: 4e76d6b6     	fadd.2d	v22, v21, v22
    66a8: 4fdc9b15     	fmul.2d	v21, v24, v28[1]
    66ac: 4e75d679     	fadd.2d	v25, v19, v21
    66b0: 4fdc9af3     	fmul.2d	v19, v23, v28[1]
    66b4: 4e73d65c     	fadd.2d	v28, v18, v19
    66b8: 4fdb9312     	fmul.2d	v18, v24, v27[0]
    66bc: 4e72d4ff     	fadd.2d	v31, v7, v18
    66c0: 4fdb92e7     	fmul.2d	v7, v23, v27[0]
    66c4: 4e67d4b3     	fadd.2d	v19, v5, v7
    66c8: 4fdb9b05     	fmul.2d	v5, v24, v27[1]
    66cc: 4e65d492     	fadd.2d	v18, v4, v5
    66d0: 4fdb9ae4     	fmul.2d	v4, v23, v27[1]
    66d4: 4e64d467     	fadd.2d	v7, v3, v4
    66d8: 4fda9303     	fmul.2d	v3, v24, v26[0]
    66dc: 4e63d425     	fadd.2d	v5, v1, v3
    66e0: 4fda92e1     	fmul.2d	v1, v23, v26[0]
    66e4: 4e61d444     	fadd.2d	v4, v2, v1
    66e8: 4fda9b01     	fmul.2d	v1, v24, v26[1]
    66ec: 4e61d4c2     	fadd.2d	v2, v6, v1
    66f0: 4fda9ae1     	fmul.2d	v1, v23, v26[1]
    66f4: 4e61d400     	fadd.2d	v0, v0, v1
    66f8: 3dc03add     	ldr	q29, [x22, #224]
    66fc: 3dc03eda     	ldr	q26, [x22, #240]
    6700: 3dc002f7     	ldr	q23, [x23]
    6704: 3dc006f5     	ldr	q21, [x23, #16]
    6708: 3dc00ae8     	ldr	q8, [x23, #32]
    670c: 8b080ef7     	add	x23, x23, x8, lsl #3
    6710: 4fd793a1     	fmul.2d	v1, v29, v23[0]
    6714: 4e61d681     	fadd.2d	v1, v20, v1
    6718: 4fd79343     	fmul.2d	v3, v26, v23[0]
    671c: 4e63d6c3     	fadd.2d	v3, v22, v3
    6720: 4fd79ba6     	fmul.2d	v6, v29, v23[1]
    6724: 4e66d726     	fadd.2d	v6, v25, v6
    6728: 4fd79b54     	fmul.2d	v20, v26, v23[1]
    672c: 4e74d799     	fadd.2d	v25, v28, v20
    6730: 4fd593b4     	fmul.2d	v20, v29, v21[0]
    6734: 4e74d7f7     	fadd.2d	v23, v31, v20
    6738: 4fd59354     	fmul.2d	v20, v26, v21[0]
    673c: 4e74d676     	fadd.2d	v22, v19, v20
    6740: 4fd59bb3     	fmul.2d	v19, v29, v21[1]
    6744: 4e73d654     	fadd.2d	v20, v18, v19
    6748: 4fd59b52     	fmul.2d	v18, v26, v21[1]
    674c: 4e72d4f5     	fadd.2d	v21, v7, v18
    6750: 4fc893a7     	fmul.2d	v7, v29, v8[0]
    6754: 4e67d4b8     	fadd.2d	v24, v5, v7
    6758: 4fc89345     	fmul.2d	v5, v26, v8[0]
    675c: 4e65d49b     	fadd.2d	v27, v4, v5
    6760: 4fc89ba4     	fmul.2d	v4, v29, v8[1]
    6764: 4e64d45e     	fadd.2d	v30, v2, v4
    6768: 4fc89b42     	fmul.2d	v2, v26, v8[1]
    676c: 4e62d400     	fadd.2d	v0, v0, v2
    6770: 3dc042dc     	ldr	q28, [x22, #256]
    6774: 3dc046da     	ldr	q26, [x22, #272]
    6778: 3dc002e4     	ldr	q4, [x23]
    677c: 3dc006e2     	ldr	q2, [x23, #16]
    6780: 3dc00afd     	ldr	q29, [x23, #32]
    6784: 8b080ef7     	add	x23, x23, x8, lsl #3
    6788: 4fc49385     	fmul.2d	v5, v28, v4[0]
    678c: 4e65d433     	fadd.2d	v19, v1, v5
    6790: 4fc49341     	fmul.2d	v1, v26, v4[0]
    6794: 4e61d472     	fadd.2d	v18, v3, v1
    6798: 4fc49b81     	fmul.2d	v1, v28, v4[1]
    679c: 4e61d4c7     	fadd.2d	v7, v6, v1
    67a0: 4fc49b41     	fmul.2d	v1, v26, v4[1]
    67a4: 4e61d725     	fadd.2d	v5, v25, v1
    67a8: 4fc29381     	fmul.2d	v1, v28, v2[0]
    67ac: 4e61d6e4     	fadd.2d	v4, v23, v1
    67b0: 4fc29341     	fmul.2d	v1, v26, v2[0]
    67b4: 4e61d6c3     	fadd.2d	v3, v22, v1
    67b8: 4fc29b81     	fmul.2d	v1, v28, v2[1]
    67bc: 4e61d681     	fadd.2d	v1, v20, v1
    67c0: 4fc29b42     	fmul.2d	v2, v26, v2[1]
    67c4: 4e62d6a2     	fadd.2d	v2, v21, v2
    67c8: 4fdd9386     	fmul.2d	v6, v28, v29[0]
    67cc: 4e66d706     	fadd.2d	v6, v24, v6
    67d0: 4fdd9354     	fmul.2d	v20, v26, v29[0]
    67d4: 4e74d775     	fadd.2d	v21, v27, v20
    67d8: 4fdd9b94     	fmul.2d	v20, v28, v29[1]
    67dc: 4e74d7d4     	fadd.2d	v20, v30, v20
    67e0: 4fdd9b56     	fmul.2d	v22, v26, v29[1]
    67e4: 4e76d400     	fadd.2d	v0, v0, v22
    67e8: 3dc04ad7     	ldr	q23, [x22, #288]
    67ec: 3dc04ed6     	ldr	q22, [x22, #304]
    67f0: 3dc002fb     	ldr	q27, [x23]
    67f4: 3dc006fa     	ldr	q26, [x23, #16]
    67f8: 3dc00af8     	ldr	q24, [x23, #32]
    67fc: 8b080ef7     	add	x23, x23, x8, lsl #3
    6800: 4fdb92f9     	fmul.2d	v25, v23, v27[0]
    6804: 4e79d679     	fadd.2d	v25, v19, v25
    6808: 4fdb92d3     	fmul.2d	v19, v22, v27[0]
    680c: 4e73d65c     	fadd.2d	v28, v18, v19
    6810: 4fdb9af2     	fmul.2d	v18, v23, v27[1]
    6814: 4e72d4ff     	fadd.2d	v31, v7, v18
    6818: 4fdb9ac7     	fmul.2d	v7, v22, v27[1]
    681c: 4e67d4b3     	fadd.2d	v19, v5, v7
    6820: 4fda92e5     	fmul.2d	v5, v23, v26[0]
    6824: 4e65d492     	fadd.2d	v18, v4, v5
    6828: 4fda92c4     	fmul.2d	v4, v22, v26[0]
    682c: 4e64d467     	fadd.2d	v7, v3, v4
    6830: 4fda9ae3     	fmul.2d	v3, v23, v26[1]
    6834: 4e63d425     	fadd.2d	v5, v1, v3
    6838: 4fda9ac1     	fmul.2d	v1, v22, v26[1]
    683c: 4e61d444     	fadd.2d	v4, v2, v1
    6840: 4fd892e1     	fmul.2d	v1, v23, v24[0]
    6844: 4e61d4c3     	fadd.2d	v3, v6, v1
    6848: 4fd892c1     	fmul.2d	v1, v22, v24[0]
    684c: 4e61d6a2     	fadd.2d	v2, v21, v1
    6850: 4fd89ae1     	fmul.2d	v1, v23, v24[1]
    6854: 4e61d681     	fadd.2d	v1, v20, v1
    6858: 4fd89ac6     	fmul.2d	v6, v22, v24[1]
    685c: 4e66d400     	fadd.2d	v0, v0, v6
    6860: 3dc052dd     	ldr	q29, [x22, #320]
    6864: 3dc056da     	ldr	q26, [x22, #336]
    6868: 3dc002f4     	ldr	q20, [x23]
    686c: 3dc006fb     	ldr	q27, [x23, #16]
    6870: 3dc00ae8     	ldr	q8, [x23, #32]
    6874: 8b080ef7     	add	x23, x23, x8, lsl #3
    6878: 4fd493a6     	fmul.2d	v6, v29, v20[0]
    687c: 4e66d726     	fadd.2d	v6, v25, v6
    6880: 4fd49355     	fmul.2d	v21, v26, v20[0]
    6884: 4e75d799     	fadd.2d	v25, v28, v21
    6888: 4fd49bb5     	fmul.2d	v21, v29, v20[1]
    688c: 4e75d7f7     	fadd.2d	v23, v31, v21
    6890: 4fd49b54     	fmul.2d	v20, v26, v20[1]
    6894: 4e74d676     	fadd.2d	v22, v19, v20
    6898: 4fdb93b3     	fmul.2d	v19, v29, v27[0]
    689c: 4e73d654     	fadd.2d	v20, v18, v19
    68a0: 4fdb9352     	fmul.2d	v18, v26, v27[0]
    68a4: 4e72d4f5     	fadd.2d	v21, v7, v18
    68a8: 4fdb9ba7     	fmul.2d	v7, v29, v27[1]
    68ac: 4e67d4b8     	fadd.2d	v24, v5, v7
    68b0: 4fdb9b45     	fmul.2d	v5, v26, v27[1]
    68b4: 4e65d49b     	fadd.2d	v27, v4, v5
    68b8: 4fc893a4     	fmul.2d	v4, v29, v8[0]
    68bc: 4e64d47e     	fadd.2d	v30, v3, v4
    68c0: 4fc89343     	fmul.2d	v3, v26, v8[0]
    68c4: 4e63d453     	fadd.2d	v19, v2, v3
    68c8: 4fc89ba2     	fmul.2d	v2, v29, v8[1]
    68cc: 4e62d432     	fadd.2d	v18, v1, v2
    68d0: 4fc89b41     	fmul.2d	v1, v26, v8[1]
    68d4: 4e61d400     	fadd.2d	v0, v0, v1
    68d8: 3dc05adc     	ldr	q28, [x22, #352]
    68dc: 3dc05eda     	ldr	q26, [x22, #368]
    68e0: 3dc002e2     	ldr	q2, [x23]
    68e4: 3dc006ff     	ldr	q31, [x23, #16]
    68e8: 3dc00afd     	ldr	q29, [x23, #32]
    68ec: 8b080ef7     	add	x23, x23, x8, lsl #3
    68f0: 4fc29383     	fmul.2d	v3, v28, v2[0]
    68f4: 4e63d4c7     	fadd.2d	v7, v6, v3
    68f8: 4fc29343     	fmul.2d	v3, v26, v2[0]
    68fc: 4e63d726     	fadd.2d	v6, v25, v3
    6900: 4fc29b83     	fmul.2d	v3, v28, v2[1]
    6904: 4e63d6e4     	fadd.2d	v4, v23, v3
    6908: 4fc29b42     	fmul.2d	v2, v26, v2[1]
    690c: 4e62d6c3     	fadd.2d	v3, v22, v2
    6910: 4fdf9382     	fmul.2d	v2, v28, v31[0]
    6914: 4e62d681     	fadd.2d	v1, v20, v2
    6918: 4fdf9342     	fmul.2d	v2, v26, v31[0]
    691c: 4e62d6a2     	fadd.2d	v2, v21, v2
    6920: 4fdf9b85     	fmul.2d	v5, v28, v31[1]
    6924: 4e65d705     	fadd.2d	v5, v24, v5
    6928: 4fdf9b54     	fmul.2d	v20, v26, v31[1]
    692c: 4e74d778     	fadd.2d	v24, v27, v20
    6930: 4fdd9394     	fmul.2d	v20, v28, v29[0]
    6934: 4e74d7d7     	fadd.2d	v23, v30, v20
    6938: 4fdd9354     	fmul.2d	v20, v26, v29[0]
    693c: 4e74d676     	fadd.2d	v22, v19, v20
    6940: 4fdd9b93     	fmul.2d	v19, v28, v29[1]
    6944: 4e73d655     	fadd.2d	v21, v18, v19
    6948: 4fdd9b52     	fmul.2d	v18, v26, v29[1]
    694c: 4e72d400     	fadd.2d	v0, v0, v18
    6950: 3dc062da     	ldr	q26, [x22, #384]
    6954: 3dc066d9     	ldr	q25, [x22, #400]
    6958: 3dc002f2     	ldr	q18, [x23]
    695c: 3dc006fc     	ldr	q28, [x23, #16]
    6960: 3dc00afb     	ldr	q27, [x23, #32]
    6964: 8b080ef7     	add	x23, x23, x8, lsl #3
    6968: 4fd29353     	fmul.2d	v19, v26, v18[0]
    696c: 4e73d4ff     	fadd.2d	v31, v7, v19
    6970: 4fd29327     	fmul.2d	v7, v25, v18[0]
    6974: 4e67d4d4     	fadd.2d	v20, v6, v7
    6978: 4fd29b46     	fmul.2d	v6, v26, v18[1]
    697c: 4e66d493     	fadd.2d	v19, v4, v6
    6980: 4fd29b24     	fmul.2d	v4, v25, v18[1]
    6984: 4e64d472     	fadd.2d	v18, v3, v4
    6988: 4fdc9343     	fmul.2d	v3, v26, v28[0]
    698c: 4e63d427     	fadd.2d	v7, v1, v3
    6990: 4fdc9323     	fmul.2d	v3, v25, v28[0]
    6994: 4e63d446     	fadd.2d	v6, v2, v3
    6998: 4fdc9b43     	fmul.2d	v3, v26, v28[1]
    699c: 4e63d4a5     	fadd.2d	v5, v5, v3
    69a0: 4fdc9b23     	fmul.2d	v3, v25, v28[1]
    69a4: 4e63d704     	fadd.2d	v4, v24, v3
    69a8: 4fdb9343     	fmul.2d	v3, v26, v27[0]
    69ac: 4e63d6e3     	fadd.2d	v3, v23, v3
    69b0: 4fdb9337     	fmul.2d	v23, v25, v27[0]
    69b4: 4e77d6c2     	fadd.2d	v2, v22, v23
    69b8: 4fdb9b56     	fmul.2d	v22, v26, v27[1]
    69bc: 4e76d6a1     	fadd.2d	v1, v21, v22
    69c0: 4fdb9b35     	fmul.2d	v21, v25, v27[1]
    69c4: 4e75d400     	fadd.2d	v0, v0, v21
    69c8: 3dc06ada     	ldr	q26, [x22, #416]
    69cc: 3dc06ed9     	ldr	q25, [x22, #432]
    69d0: 3dc002f5     	ldr	q21, [x23]
    69d4: 3dc006fd     	ldr	q29, [x23, #16]
    69d8: 3dc00afc     	ldr	q28, [x23, #32]
    69dc: 8b080ef7     	add	x23, x23, x8, lsl #3
    69e0: 4fd59356     	fmul.2d	v22, v26, v21[0]
    69e4: 4e76d7f7     	fadd.2d	v23, v31, v22
    69e8: 4fd59336     	fmul.2d	v22, v25, v21[0]
    69ec: 4e76d696     	fadd.2d	v22, v20, v22
    69f0: 4fd59b54     	fmul.2d	v20, v26, v21[1]
    69f4: 4e74d674     	fadd.2d	v20, v19, v20
    69f8: 4fd59b33     	fmul.2d	v19, v25, v21[1]
    69fc: 4e73d655     	fadd.2d	v21, v18, v19
    6a00: 4fdd9352     	fmul.2d	v18, v26, v29[0]
    6a04: 4e72d4f8     	fadd.2d	v24, v7, v18
    6a08: 4fdd9327     	fmul.2d	v7, v25, v29[0]
    6a0c: 4e67d4db     	fadd.2d	v27, v6, v7
    6a10: 4fdd9b46     	fmul.2d	v6, v26, v29[1]
    6a14: 4e66d4be     	fadd.2d	v30, v5, v6
    6a18: 4fdd9b25     	fmul.2d	v5, v25, v29[1]
    6a1c: 4e65d493     	fadd.2d	v19, v4, v5
    6a20: 4fdc9344     	fmul.2d	v4, v26, v28[0]
    6a24: 4e64d472     	fadd.2d	v18, v3, v4
    6a28: 4fdc9324     	fmul.2d	v4, v25, v28[0]
    6a2c: 4e64d447     	fadd.2d	v7, v2, v4
    6a30: 4fdc9b44     	fmul.2d	v4, v26, v28[1]
    6a34: 4e64d426     	fadd.2d	v6, v1, v4
    6a38: 4fdc9b24     	fmul.2d	v4, v25, v28[1]
    6a3c: 4e64d400     	fadd.2d	v0, v0, v4
    6a40: 3dc072dd     	ldr	q29, [x22, #448]
    6a44: 3dc076dc     	ldr	q28, [x22, #464]
    6a48: 3dc002e5     	ldr	q5, [x23]
    6a4c: 3dc006f9     	ldr	q25, [x23, #16]
    6a50: 3dc00aff     	ldr	q31, [x23, #32]
    6a54: 8b080ef7     	add	x23, x23, x8, lsl #3
    6a58: 4fc593ba     	fmul.2d	v26, v29, v5[0]
    6a5c: 4e7ad6e4     	fadd.2d	v4, v23, v26
    6a60: 4fc59397     	fmul.2d	v23, v28, v5[0]
    6a64: 4e77d6c3     	fadd.2d	v3, v22, v23
    6a68: 4fc59bb6     	fmul.2d	v22, v29, v5[1]
    6a6c: 4e76d681     	fadd.2d	v1, v20, v22
    6a70: 4fc59b85     	fmul.2d	v5, v28, v5[1]
    6a74: 4e65d6a2     	fadd.2d	v2, v21, v5
    6a78: 4fd993a5     	fmul.2d	v5, v29, v25[0]
    6a7c: 4e65d705     	fadd.2d	v5, v24, v5
    6a80: 4fd99394     	fmul.2d	v20, v28, v25[0]
    6a84: 4e74d77b     	fadd.2d	v27, v27, v20
    6a88: 4fd99bb4     	fmul.2d	v20, v29, v25[1]
    6a8c: 4e74d7da     	fadd.2d	v26, v30, v20
    6a90: 4fd99b94     	fmul.2d	v20, v28, v25[1]
    6a94: 4e74d679     	fadd.2d	v25, v19, v20
    6a98: 4fdf93b3     	fmul.2d	v19, v29, v31[0]
    6a9c: 4e73d658     	fadd.2d	v24, v18, v19
    6aa0: 4fdf9392     	fmul.2d	v18, v28, v31[0]
    6aa4: 4e72d4f6     	fadd.2d	v22, v7, v18
    6aa8: 4fdf9ba7     	fmul.2d	v7, v29, v31[1]
    6aac: 4e67d4d7     	fadd.2d	v23, v6, v7
    6ab0: 4fdf9b86     	fmul.2d	v6, v28, v31[1]
    6ab4: 4e66d400     	fadd.2d	v0, v0, v6
    6ab8: 3dc07add     	ldr	q29, [x22, #480]
    6abc: 3dc07edc     	ldr	q28, [x22, #496]
    6ac0: 3dc002e6     	ldr	q6, [x23]
    6ac4: 3dc006ff     	ldr	q31, [x23, #16]
    6ac8: 3dc00afe     	ldr	q30, [x23, #32]
    6acc: 8b080ef7     	add	x23, x23, x8, lsl #3
    6ad0: 4fc693a7     	fmul.2d	v7, v29, v6[0]
    6ad4: 4e67d494     	fadd.2d	v20, v4, v7
    6ad8: 4fc69387     	fmul.2d	v7, v28, v6[0]
    6adc: 4e67d475     	fadd.2d	v21, v3, v7
    6ae0: 4fc69ba7     	fmul.2d	v7, v29, v6[1]
    6ae4: 4e67d433     	fadd.2d	v19, v1, v7
    6ae8: 4fc69b86     	fmul.2d	v6, v28, v6[1]
    6aec: 4e66d452     	fadd.2d	v18, v2, v6
    6af0: 4fdf93a6     	fmul.2d	v6, v29, v31[0]
    6af4: 4e66d4a7     	fadd.2d	v7, v5, v6
    6af8: 4fdf9386     	fmul.2d	v6, v28, v31[0]
    6afc: 4e66d766     	fadd.2d	v6, v27, v6
    6b00: 4fdf9bbb     	fmul.2d	v27, v29, v31[1]
    6b04: 4e7bd744     	fadd.2d	v4, v26, v27
    6b08: 4fdf9b9a     	fmul.2d	v26, v28, v31[1]
    6b0c: 4e7ad723     	fadd.2d	v3, v25, v26
    6b10: 4fde93b9     	fmul.2d	v25, v29, v30[0]
    6b14: 4e79d702     	fadd.2d	v2, v24, v25
    6b18: 4fde9398     	fmul.2d	v24, v28, v30[0]
    6b1c: 4e78d6c1     	fadd.2d	v1, v22, v24
    6b20: 4fde9bb6     	fmul.2d	v22, v29, v30[1]
    6b24: 4e76d6e5     	fadd.2d	v5, v23, v22
    6b28: 4fde9b96     	fmul.2d	v22, v28, v30[1]
    6b2c: 4e76d400     	fadd.2d	v0, v0, v22
    6b30: 3dc082d7     	ldr	q23, [x22, #512]
    6b34: 3dc086d6     	ldr	q22, [x22, #528]
    6b38: 3dc002fb     	ldr	q27, [x23]
    6b3c: 3dc006fa     	ldr	q26, [x23, #16]
    6b40: 3dc00af9     	ldr	q25, [x23, #32]
    6b44: 8b080ef7     	add	x23, x23, x8, lsl #3
    6b48: 4fdb92f8     	fmul.2d	v24, v23, v27[0]
    6b4c: 4e78d694     	fadd.2d	v20, v20, v24
    6b50: 4fdb92d8     	fmul.2d	v24, v22, v27[0]
    6b54: 4e78d6b5     	fadd.2d	v21, v21, v24
    6b58: 4fdb9af8     	fmul.2d	v24, v23, v27[1]
    6b5c: 4e78d678     	fadd.2d	v24, v19, v24
    6b60: 4fdb9ad3     	fmul.2d	v19, v22, v27[1]
    6b64: 4e73d65b     	fadd.2d	v27, v18, v19
    6b68: 4fda92f2     	fmul.2d	v18, v23, v26[0]
    6b6c: 4e72d4fe     	fadd.2d	v30, v7, v18
    6b70: 4fda92c7     	fmul.2d	v7, v22, v26[0]
    6b74: 4e67d4d3     	fadd.2d	v19, v6, v7
    6b78: 4fda9ae7     	fmul.2d	v7, v23, v26[1]
    6b7c: 4e67d492     	fadd.2d	v18, v4, v7
    6b80: 4fda9ac7     	fmul.2d	v7, v22, v26[1]
    6b84: 4e67d467     	fadd.2d	v7, v3, v7
    6b88: 4fd992fa     	fmul.2d	v26, v23, v25[0]
    6b8c: 4e7ad446     	fadd.2d	v6, v2, v26
    6b90: 4fd992da     	fmul.2d	v26, v22, v25[0]
    6b94: 4e7ad424     	fadd.2d	v4, v1, v26
    6b98: 4fd99af7     	fmul.2d	v23, v23, v25[1]
    6b9c: 4e77d4a3     	fadd.2d	v3, v5, v23
    6ba0: 4fd99ad6     	fmul.2d	v22, v22, v25[1]
    6ba4: 4e76d400     	fadd.2d	v0, v0, v22
    6ba8: 3dc08add     	ldr	q29, [x22, #544]
    6bac: 3dc08edc     	ldr	q28, [x22, #560]
    6bb0: 3dc002f6     	ldr	q22, [x23]
    6bb4: 3dc006f7     	ldr	q23, [x23, #16]
    6bb8: 3dc00aff     	ldr	q31, [x23, #32]
    6bbc: 8b080ef7     	add	x23, x23, x8, lsl #3
    6bc0: 4fd693b9     	fmul.2d	v25, v29, v22[0]
    6bc4: 4e79d681     	fadd.2d	v1, v20, v25
    6bc8: 4fd69394     	fmul.2d	v20, v28, v22[0]
    6bcc: 4e74d6a2     	fadd.2d	v2, v21, v20
    6bd0: 4fd69bb4     	fmul.2d	v20, v29, v22[1]
    6bd4: 4e74d705     	fadd.2d	v5, v24, v20
    6bd8: 4fd69b94     	fmul.2d	v20, v28, v22[1]
    6bdc: 4e74d779     	fadd.2d	v25, v27, v20
    6be0: 4fd793b4     	fmul.2d	v20, v29, v23[0]
    6be4: 4e74d7d8     	fadd.2d	v24, v30, v20
    6be8: 4fd79394     	fmul.2d	v20, v28, v23[0]
    6bec: 4e74d676     	fadd.2d	v22, v19, v20
    6bf0: 4fd79bb3     	fmul.2d	v19, v29, v23[1]
    6bf4: 4e73d655     	fadd.2d	v21, v18, v19
    6bf8: 4fd79b92     	fmul.2d	v18, v28, v23[1]
    6bfc: 4e72d4f4     	fadd.2d	v20, v7, v18
    6c00: 4fdf93b2     	fmul.2d	v18, v29, v31[0]
    6c04: 4e72d4d7     	fadd.2d	v23, v6, v18
    6c08: 4fdf9392     	fmul.2d	v18, v28, v31[0]
    6c0c: 4e72d49a     	fadd.2d	v26, v4, v18
    6c10: 4fdf9bb2     	fmul.2d	v18, v29, v31[1]
    6c14: 4e72d47d     	fadd.2d	v29, v3, v18
    6c18: 4fdf9b92     	fmul.2d	v18, v28, v31[1]
    6c1c: 4e72d400     	fadd.2d	v0, v0, v18
    6c20: 3dc092dc     	ldr	q28, [x22, #576]
    6c24: 3dc096db     	ldr	q27, [x22, #592]
    6c28: 3dc002e3     	ldr	q3, [x23]
    6c2c: 3dc006ff     	ldr	q31, [x23, #16]
    6c30: 3dc00afe     	ldr	q30, [x23, #32]
    6c34: 8b080ef7     	add	x23, x23, x8, lsl #3
    6c38: 4fc39392     	fmul.2d	v18, v28, v3[0]
    6c3c: 4e72d433     	fadd.2d	v19, v1, v18
    6c40: 4fc39372     	fmul.2d	v18, v27, v3[0]
    6c44: 4e72d452     	fadd.2d	v18, v2, v18
    6c48: 4fc39b81     	fmul.2d	v1, v28, v3[1]
    6c4c: 4e61d4a7     	fadd.2d	v7, v5, v1
    6c50: 4fc39b61     	fmul.2d	v1, v27, v3[1]
    6c54: 4e61d726     	fadd.2d	v6, v25, v1
    6c58: 4fdf9399     	fmul.2d	v25, v28, v31[0]
    6c5c: 4e79d704     	fadd.2d	v4, v24, v25
    6c60: 4fdf9378     	fmul.2d	v24, v27, v31[0]
    6c64: 4e78d6c3     	fadd.2d	v3, v22, v24
    6c68: 4fdf9b96     	fmul.2d	v22, v28, v31[1]
    6c6c: 4e76d6a2     	fadd.2d	v2, v21, v22
    6c70: 4fdf9b75     	fmul.2d	v21, v27, v31[1]
    6c74: 4e75d681     	fadd.2d	v1, v20, v21
    6c78: 4fde9394     	fmul.2d	v20, v28, v30[0]
    6c7c: 4e74d6e5     	fadd.2d	v5, v23, v20
    6c80: 4fde9374     	fmul.2d	v20, v27, v30[0]
    6c84: 4e74d755     	fadd.2d	v21, v26, v20
    6c88: 4fde9b94     	fmul.2d	v20, v28, v30[1]
    6c8c: 4e74d7b4     	fadd.2d	v20, v29, v20
    6c90: 4fde9b76     	fmul.2d	v22, v27, v30[1]
    6c94: 4e76d400     	fadd.2d	v0, v0, v22
    6c98: 3dc09ad7     	ldr	q23, [x22, #608]
    6c9c: 3dc09ed6     	ldr	q22, [x22, #624]
    6ca0: 3dc002fc     	ldr	q28, [x23]
    6ca4: 3dc006fa     	ldr	q26, [x23, #16]
    6ca8: 3dc00af9     	ldr	q25, [x23, #32]
    6cac: 8b080ef7     	add	x23, x23, x8, lsl #3
    6cb0: 4fdc92f8     	fmul.2d	v24, v23, v28[0]
    6cb4: 4e78d678     	fadd.2d	v24, v19, v24
    6cb8: 4fdc92d3     	fmul.2d	v19, v22, v28[0]
    6cbc: 4e73d65b     	fadd.2d	v27, v18, v19
    6cc0: 4fdc9af2     	fmul.2d	v18, v23, v28[1]
    6cc4: 4e72d4fe     	fadd.2d	v30, v7, v18
    6cc8: 4fdc9ad2     	fmul.2d	v18, v22, v28[1]
    6ccc: 4e72d4d3     	fadd.2d	v19, v6, v18
    6cd0: 4fda92f2     	fmul.2d	v18, v23, v26[0]
    6cd4: 4e72d492     	fadd.2d	v18, v4, v18
    6cd8: 4fda92dc     	fmul.2d	v28, v22, v26[0]
    6cdc: 4e7cd467     	fadd.2d	v7, v3, v28
    6ce0: 4fda9afc     	fmul.2d	v28, v23, v26[1]
    6ce4: 4e7cd446     	fadd.2d	v6, v2, v28
    6ce8: 4fda9ada     	fmul.2d	v26, v22, v26[1]
    6cec: 4e7ad424     	fadd.2d	v4, v1, v26
    6cf0: 4fd992fa     	fmul.2d	v26, v23, v25[0]
    6cf4: 4e7ad4a3     	fadd.2d	v3, v5, v26
    6cf8: 4fd992da     	fmul.2d	v26, v22, v25[0]
    6cfc: 4e7ad6a2     	fadd.2d	v2, v21, v26
    6d00: 4fd99af5     	fmul.2d	v21, v23, v25[1]
    6d04: 4e75d681     	fadd.2d	v1, v20, v21
    6d08: 4fd99ad4     	fmul.2d	v20, v22, v25[1]
    6d0c: 4e74d400     	fadd.2d	v0, v0, v20
    6d10: 3dc0a2df     	ldr	q31, [x22, #640]
    6d14: 3dc0a6dc     	ldr	q28, [x22, #656]
    6d18: 3dc002f4     	ldr	q20, [x23]
    6d1c: 3dc006fa     	ldr	q26, [x23, #16]
    6d20: 3dc00aeb     	ldr	q11, [x23, #32]
    6d24: 8b080ef7     	add	x23, x23, x8, lsl #3
    6d28: 4fd493f5     	fmul.2d	v21, v31, v20[0]
    6d2c: 4e75d705     	fadd.2d	v5, v24, v21
    6d30: 4fd49395     	fmul.2d	v21, v28, v20[0]
    6d34: 4e75d779     	fadd.2d	v25, v27, v21
    6d38: 4fd49bf5     	fmul.2d	v21, v31, v20[1]
    6d3c: 4e75d7d8     	fadd.2d	v24, v30, v21
    6d40: 4fd49b94     	fmul.2d	v20, v28, v20[1]
    6d44: 4e74d676     	fadd.2d	v22, v19, v20
    6d48: 4fda93f3     	fmul.2d	v19, v31, v26[0]
    6d4c: 4e73d655     	fadd.2d	v21, v18, v19
    6d50: 4fda9392     	fmul.2d	v18, v28, v26[0]
    6d54: 4e72d4f4     	fadd.2d	v20, v7, v18
    6d58: 4fda9bf2     	fmul.2d	v18, v31, v26[1]
    6d5c: 4e72d4d7     	fadd.2d	v23, v6, v18
    6d60: 4fda9b92     	fmul.2d	v18, v28, v26[1]
    6d64: 4e72d49a     	fadd.2d	v26, v4, v18
    6d68: 4fcb93f2     	fmul.2d	v18, v31, v11[0]
    6d6c: 4e72d47d     	fadd.2d	v29, v3, v18
    6d70: 4fcb9392     	fmul.2d	v18, v28, v11[0]
    6d74: 4e72d453     	fadd.2d	v19, v2, v18
    6d78: 4fcb9bf2     	fmul.2d	v18, v31, v11[1]
    6d7c: 4e72d432     	fadd.2d	v18, v1, v18
    6d80: 4fcb9b9b     	fmul.2d	v27, v28, v11[1]
    6d84: 4e7bd400     	fadd.2d	v0, v0, v27
    6d88: 3dc0aadc     	ldr	q28, [x22, #672]
    6d8c: 3dc0aedb     	ldr	q27, [x22, #688]
    6d90: 3dc002e1     	ldr	q1, [x23]
    6d94: 3dc006ff     	ldr	q31, [x23, #16]
    6d98: 3dc00afe     	ldr	q30, [x23, #32]
    6d9c: 8b080ef7     	add	x23, x23, x8, lsl #3
    6da0: 4fc19382     	fmul.2d	v2, v28, v1[0]
    6da4: 4e62d4a7     	fadd.2d	v7, v5, v2
    6da8: 4fc19362     	fmul.2d	v2, v27, v1[0]
    6dac: 4e62d726     	fadd.2d	v6, v25, v2
    6db0: 4fc19b99     	fmul.2d	v25, v28, v1[1]
    6db4: 4e79d705     	fadd.2d	v5, v24, v25
    6db8: 4fc19b78     	fmul.2d	v24, v27, v1[1]
    6dbc: 4e78d6c3     	fadd.2d	v3, v22, v24
    6dc0: 4fdf9396     	fmul.2d	v22, v28, v31[0]
    6dc4: 4e76d6a2     	fadd.2d	v2, v21, v22
    6dc8: 4fdf9375     	fmul.2d	v21, v27, v31[0]
    6dcc: 4e75d681     	fadd.2d	v1, v20, v21
    6dd0: 4fdf9b94     	fmul.2d	v20, v28, v31[1]
    6dd4: 4e74d6e4     	fadd.2d	v4, v23, v20
    6dd8: 4fdf9b74     	fmul.2d	v20, v27, v31[1]
    6ddc: 4e74d758     	fadd.2d	v24, v26, v20
    6de0: 4fde9394     	fmul.2d	v20, v28, v30[0]
    6de4: 4e74d7b7     	fadd.2d	v23, v29, v20
    6de8: 4fde9374     	fmul.2d	v20, v27, v30[0]
    6dec: 4e74d676     	fadd.2d	v22, v19, v20
    6df0: 4fde9b93     	fmul.2d	v19, v28, v30[1]
    6df4: 4e73d655     	fadd.2d	v21, v18, v19
    6df8: 4fde9b72     	fmul.2d	v18, v27, v30[1]
    6dfc: 4e72d400     	fadd.2d	v0, v0, v18
    6e00: 3dc0b2da     	ldr	q26, [x22, #704]
    6e04: 3dc0b6d9     	ldr	q25, [x22, #720]
    6e08: 3dc002f2     	ldr	q18, [x23]
    6e0c: 3dc006fc     	ldr	q28, [x23, #16]
    6e10: 3dc00afb     	ldr	q27, [x23, #32]
    6e14: 8b080ef7     	add	x23, x23, x8, lsl #3
    6e18: 4fd29353     	fmul.2d	v19, v26, v18[0]
    6e1c: 4e73d4fe     	fadd.2d	v30, v7, v19
    6e20: 4fd29333     	fmul.2d	v19, v25, v18[0]
    6e24: 4e73d4d4     	fadd.2d	v20, v6, v19
    6e28: 4fd29b53     	fmul.2d	v19, v26, v18[1]
    6e2c: 4e73d4b3     	fadd.2d	v19, v5, v19
    6e30: 4fd29b32     	fmul.2d	v18, v25, v18[1]
    6e34: 4e72d472     	fadd.2d	v18, v3, v18
    6e38: 4fdc935d     	fmul.2d	v29, v26, v28[0]
    6e3c: 4e7dd447     	fadd.2d	v7, v2, v29
    6e40: 4fdc933d     	fmul.2d	v29, v25, v28[0]
    6e44: 4e7dd426     	fadd.2d	v6, v1, v29
    6e48: 4fdc9b5d     	fmul.2d	v29, v26, v28[1]
    6e4c: 4e7dd485     	fadd.2d	v5, v4, v29
    6e50: 4fdc9b3c     	fmul.2d	v28, v25, v28[1]
    6e54: 4e7cd704     	fadd.2d	v4, v24, v28
    6e58: 4fdb9358     	fmul.2d	v24, v26, v27[0]
    6e5c: 4e78d6e3     	fadd.2d	v3, v23, v24
    6e60: 4fdb9337     	fmul.2d	v23, v25, v27[0]
    6e64: 4e77d6c2     	fadd.2d	v2, v22, v23
    6e68: 4fdb9b56     	fmul.2d	v22, v26, v27[1]
    6e6c: 4e76d6a1     	fadd.2d	v1, v21, v22
    6e70: 4fdb9b35     	fmul.2d	v21, v25, v27[1]
    6e74: 4e75d400     	fadd.2d	v0, v0, v21
    6e78: 3dc0badb     	ldr	q27, [x22, #736]
    6e7c: 3dc0bed9     	ldr	q25, [x22, #752]
    6e80: 3dc002f7     	ldr	q23, [x23]
    6e84: 3dc006ff     	ldr	q31, [x23, #16]
    6e88: 3dc00afc     	ldr	q28, [x23, #32]
    6e8c: 8b080ef7     	add	x23, x23, x8, lsl #3
    6e90: 4fd79375     	fmul.2d	v21, v27, v23[0]
    6e94: 4e75d7d8     	fadd.2d	v24, v30, v21
    6e98: 4fd79335     	fmul.2d	v21, v25, v23[0]
    6e9c: 4e75d696     	fadd.2d	v22, v20, v21
    6ea0: 4fd79b74     	fmul.2d	v20, v27, v23[1]
    6ea4: 4e74d675     	fadd.2d	v21, v19, v20
    6ea8: 4fd79b33     	fmul.2d	v19, v25, v23[1]
    6eac: 4e73d654     	fadd.2d	v20, v18, v19
    6eb0: 4fdf9372     	fmul.2d	v18, v27, v31[0]
    6eb4: 4e72d4f7     	fadd.2d	v23, v7, v18
    6eb8: 4fdf9332     	fmul.2d	v18, v25, v31[0]
    6ebc: 4e72d4da     	fadd.2d	v26, v6, v18
    6ec0: 4fdf9b72     	fmul.2d	v18, v27, v31[1]
    6ec4: 4e72d4bd     	fadd.2d	v29, v5, v18
    6ec8: 4fdf9b32     	fmul.2d	v18, v25, v31[1]
    6ecc: 4e72d493     	fadd.2d	v19, v4, v18
    6ed0: 4fdc9372     	fmul.2d	v18, v27, v28[0]
    6ed4: 4e72d472     	fadd.2d	v18, v3, v18
    6ed8: 4fdc933e     	fmul.2d	v30, v25, v28[0]
    6edc: 4e7ed447     	fadd.2d	v7, v2, v30
    6ee0: 4fdc9b7b     	fmul.2d	v27, v27, v28[1]
    6ee4: 4e7bd426     	fadd.2d	v6, v1, v27
    6ee8: 4fdc9b39     	fmul.2d	v25, v25, v28[1]
    6eec: 4e79d400     	fadd.2d	v0, v0, v25
    6ef0: 3dc0c2de     	ldr	q30, [x22, #768]
    6ef4: 3dc0c6dc     	ldr	q28, [x22, #784]
    6ef8: 3dc002fb     	ldr	q27, [x23]
    6efc: 3dc006f9     	ldr	q25, [x23, #16]
    6f00: 3dc00aff     	ldr	q31, [x23, #32]
    6f04: 8b080ef7     	add	x23, x23, x8, lsl #3
    6f08: 4fdb93c1     	fmul.2d	v1, v30, v27[0]
    6f0c: 4e61d705     	fadd.2d	v5, v24, v1
    6f10: 4fdb9398     	fmul.2d	v24, v28, v27[0]
    6f14: 4e78d6c3     	fadd.2d	v3, v22, v24
    6f18: 4fdb9bd6     	fmul.2d	v22, v30, v27[1]
    6f1c: 4e76d6a2     	fadd.2d	v2, v21, v22
    6f20: 4fdb9b95     	fmul.2d	v21, v28, v27[1]
    6f24: 4e75d681     	fadd.2d	v1, v20, v21
    6f28: 4fd993d4     	fmul.2d	v20, v30, v25[0]
    6f2c: 4e74d6e4     	fadd.2d	v4, v23, v20
    6f30: 4fd99394     	fmul.2d	v20, v28, v25[0]
    6f34: 4e74d75b     	fadd.2d	v27, v26, v20
    6f38: 4fd99bd4     	fmul.2d	v20, v30, v25[1]
    6f3c: 4e74d7ba     	fadd.2d	v26, v29, v20
    6f40: 4fd99b94     	fmul.2d	v20, v28, v25[1]
    6f44: 4e74d679     	fadd.2d	v25, v19, v20
    6f48: 4fdf93d3     	fmul.2d	v19, v30, v31[0]
    6f4c: 4e73d658     	fadd.2d	v24, v18, v19
    6f50: 4fdf9392     	fmul.2d	v18, v28, v31[0]
    6f54: 4e72d4f7     	fadd.2d	v23, v7, v18
    6f58: 4fdf9bd2     	fmul.2d	v18, v30, v31[1]
    6f5c: 4e72d4d6     	fadd.2d	v22, v6, v18
    6f60: 4fdf9b92     	fmul.2d	v18, v28, v31[1]
    6f64: 4e72d400     	fadd.2d	v0, v0, v18
    6f68: 3dc0cadd     	ldr	q29, [x22, #800]
    6f6c: 3dc0cedc     	ldr	q28, [x22, #816]
    6f70: 3dc002f2     	ldr	q18, [x23]
    6f74: 3dc006ff     	ldr	q31, [x23, #16]
    6f78: 3dc00afe     	ldr	q30, [x23, #32]
    6f7c: 8b080ef7     	add	x23, x23, x8, lsl #3
    6f80: 4fd293b3     	fmul.2d	v19, v29, v18[0]
    6f84: 4e73d4b5     	fadd.2d	v21, v5, v19
    6f88: 4fd29393     	fmul.2d	v19, v28, v18[0]
    6f8c: 4e73d474     	fadd.2d	v20, v3, v19
    6f90: 4fd29bb3     	fmul.2d	v19, v29, v18[1]
    6f94: 4e73d453     	fadd.2d	v19, v2, v19
    6f98: 4fd29b92     	fmul.2d	v18, v28, v18[1]
    6f9c: 4e72d432     	fadd.2d	v18, v1, v18
    6fa0: 4fdf93a1     	fmul.2d	v1, v29, v31[0]
    6fa4: 4e61d487     	fadd.2d	v7, v4, v1
    6fa8: 4fdf9381     	fmul.2d	v1, v28, v31[0]
    6fac: 4e61d766     	fadd.2d	v6, v27, v1
    6fb0: 4fdf9bbb     	fmul.2d	v27, v29, v31[1]
    6fb4: 4e7bd745     	fadd.2d	v5, v26, v27
    6fb8: 4fdf9b9a     	fmul.2d	v26, v28, v31[1]
    6fbc: 4e7ad724     	fadd.2d	v4, v25, v26
    6fc0: 4fde93b9     	fmul.2d	v25, v29, v30[0]
    6fc4: 4e79d702     	fadd.2d	v2, v24, v25
    6fc8: 4fde9398     	fmul.2d	v24, v28, v30[0]
    6fcc: 4e78d6e1     	fadd.2d	v1, v23, v24
    6fd0: 4fde9bb7     	fmul.2d	v23, v29, v30[1]
    6fd4: 4e77d6c3     	fadd.2d	v3, v22, v23
    6fd8: 4fde9b96     	fmul.2d	v22, v28, v30[1]
    6fdc: 4e76d400     	fadd.2d	v0, v0, v22
    6fe0: 3dc0d2d9     	ldr	q25, [x22, #832]
    6fe4: 3dc0d6d8     	ldr	q24, [x22, #848]
    6fe8: 3dc002fa     	ldr	q26, [x23]
    6fec: 3dc006fc     	ldr	q28, [x23, #16]
    6ff0: 3dc00afb     	ldr	q27, [x23, #32]
    6ff4: 8b080ef7     	add	x23, x23, x8, lsl #3
    6ff8: 4fda9336     	fmul.2d	v22, v25, v26[0]
    6ffc: 4e76d6b6     	fadd.2d	v22, v21, v22
    7000: 4fda9315     	fmul.2d	v21, v24, v26[0]
    7004: 4e75d695     	fadd.2d	v21, v20, v21
    7008: 4fda9b34     	fmul.2d	v20, v25, v26[1]
    700c: 4e74d677     	fadd.2d	v23, v19, v20
    7010: 4fda9b13     	fmul.2d	v19, v24, v26[1]
    7014: 4e73d65a     	fadd.2d	v26, v18, v19
    7018: 4fdc9332     	fmul.2d	v18, v25, v28[0]
    701c: 4e72d4fd     	fadd.2d	v29, v7, v18
    7020: 4fdc9312     	fmul.2d	v18, v24, v28[0]
    7024: 4e72d4d4     	fadd.2d	v20, v6, v18
    7028: 4fdc9b32     	fmul.2d	v18, v25, v28[1]
    702c: 4e72d4b3     	fadd.2d	v19, v5, v18
    7030: 4fdc9b12     	fmul.2d	v18, v24, v28[1]
    7034: 4e72d492     	fadd.2d	v18, v4, v18
    7038: 4fdb933c     	fmul.2d	v28, v25, v27[0]
    703c: 4e7cd446     	fadd.2d	v6, v2, v28
    7040: 4fdb931c     	fmul.2d	v28, v24, v27[0]
    7044: 4e7cd425     	fadd.2d	v5, v1, v28
    7048: 4fdb9b39     	fmul.2d	v25, v25, v27[1]
    704c: 4e79d463     	fadd.2d	v3, v3, v25
    7050: 4fdb9b18     	fmul.2d	v24, v24, v27[1]
    7054: 4e78d400     	fadd.2d	v0, v0, v24
    7058: 3dc0dadc     	ldr	q28, [x22, #864]
    705c: 3dc0dedb     	ldr	q27, [x22, #880]
    7060: 3dc002f8     	ldr	q24, [x23]
    7064: 3dc006f9     	ldr	q25, [x23, #16]
    7068: 3dc00afe     	ldr	q30, [x23, #32]
    706c: 8b080ef7     	add	x23, x23, x8, lsl #3
    7070: 4fd8939f     	fmul.2d	v31, v28, v24[0]
    7074: 4e7fd6c2     	fadd.2d	v2, v22, v31
    7078: 4fd89376     	fmul.2d	v22, v27, v24[0]
    707c: 4e76d6a1     	fadd.2d	v1, v21, v22
    7080: 4fd89b95     	fmul.2d	v21, v28, v24[1]
    7084: 4e75d6e4     	fadd.2d	v4, v23, v21
    7088: 4fd89b75     	fmul.2d	v21, v27, v24[1]
    708c: 4e75d747     	fadd.2d	v7, v26, v21
    7090: 4fd99395     	fmul.2d	v21, v28, v25[0]
    7094: 4e75d7ba     	fadd.2d	v26, v29, v21
    7098: 4fd99375     	fmul.2d	v21, v27, v25[0]
    709c: 4e75d698     	fadd.2d	v24, v20, v21
    70a0: 4fd99b94     	fmul.2d	v20, v28, v25[1]
    70a4: 4e74d677     	fadd.2d	v23, v19, v20
    70a8: 4fd99b73     	fmul.2d	v19, v27, v25[1]
    70ac: 4e73d654     	fadd.2d	v20, v18, v19
    70b0: 4fde9392     	fmul.2d	v18, v28, v30[0]
    70b4: 4e72d4d6     	fadd.2d	v22, v6, v18
    70b8: 4fde9372     	fmul.2d	v18, v27, v30[0]
    70bc: 4e72d4b9     	fadd.2d	v25, v5, v18
    70c0: 4fde9b92     	fmul.2d	v18, v28, v30[1]
    70c4: 4e72d47c     	fadd.2d	v28, v3, v18
    70c8: 4fde9b72     	fmul.2d	v18, v27, v30[1]
    70cc: 4e72d400     	fadd.2d	v0, v0, v18
    70d0: 3dc0e2dd     	ldr	q29, [x22, #896]
    70d4: 3dc0e6db     	ldr	q27, [x22, #912]
    70d8: 3dc002e3     	ldr	q3, [x23]
    70dc: 3dc006ff     	ldr	q31, [x23, #16]
    70e0: 3dc00afe     	ldr	q30, [x23, #32]
    70e4: 8b080ef7     	add	x23, x23, x8, lsl #3
    70e8: 4fc393b3     	fmul.2d	v19, v29, v3[0]
    70ec: 4e73d455     	fadd.2d	v21, v2, v19
    70f0: 4fc39373     	fmul.2d	v19, v27, v3[0]
    70f4: 4e73d433     	fadd.2d	v19, v1, v19
    70f8: 4fc39ba1     	fmul.2d	v1, v29, v3[1]
    70fc: 4e61d492     	fadd.2d	v18, v4, v1
    7100: 4fc39b61     	fmul.2d	v1, v27, v3[1]
    7104: 4e61d4e6     	fadd.2d	v6, v7, v1
    7108: 4fdf93a1     	fmul.2d	v1, v29, v31[0]
    710c: 4e61d745     	fadd.2d	v5, v26, v1
    7110: 4fdf937a     	fmul.2d	v26, v27, v31[0]
    7114: 4e7ad704     	fadd.2d	v4, v24, v26
    7118: 4fdf9bb8     	fmul.2d	v24, v29, v31[1]
    711c: 4e78d6e2     	fadd.2d	v2, v23, v24
    7120: 4fdf9b77     	fmul.2d	v23, v27, v31[1]
    7124: 4e77d681     	fadd.2d	v1, v20, v23
    7128: 4fde93b4     	fmul.2d	v20, v29, v30[0]
    712c: 4e74d6c3     	fadd.2d	v3, v22, v20
    7130: 4fde9374     	fmul.2d	v20, v27, v30[0]
    7134: 4e74d727     	fadd.2d	v7, v25, v20
    7138: 4fde9bb4     	fmul.2d	v20, v29, v30[1]
    713c: 4e74d794     	fadd.2d	v20, v28, v20
    7140: 4fde9b76     	fmul.2d	v22, v27, v30[1]
    7144: 4e76d400     	fadd.2d	v0, v0, v22
    7148: 3dc0ead8     	ldr	q24, [x22, #928]
    714c: 3dc0eed6     	ldr	q22, [x22, #944]
    7150: 3dc002fc     	ldr	q28, [x23]
    7154: 3dc006fb     	ldr	q27, [x23, #16]
    7158: 3dc00af9     	ldr	q25, [x23, #32]
    715c: 8b080ef7     	add	x23, x23, x8, lsl #3
    7160: 4fdc9317     	fmul.2d	v23, v24, v28[0]
    7164: 4e77d6b7     	fadd.2d	v23, v21, v23
    7168: 4fdc92d5     	fmul.2d	v21, v22, v28[0]
    716c: 4e75d67a     	fadd.2d	v26, v19, v21
    7170: 4fdc9b15     	fmul.2d	v21, v24, v28[1]
    7174: 4e75d65d     	fadd.2d	v29, v18, v21
    7178: 4fdc9ad5     	fmul.2d	v21, v22, v28[1]
    717c: 4e75d4d2     	fadd.2d	v18, v6, v21
    7180: 4fdb9315     	fmul.2d	v21, v24, v27[0]
    7184: 4e75d4b3     	fadd.2d	v19, v5, v21
    7188: 4fdb92d5     	fmul.2d	v21, v22, v27[0]
    718c: 4e75d486     	fadd.2d	v6, v4, v21
    7190: 4fdb9b15     	fmul.2d	v21, v24, v27[1]
    7194: 4e75d445     	fadd.2d	v5, v2, v21
    7198: 4fdb9ad5     	fmul.2d	v21, v22, v27[1]
    719c: 4e75d424     	fadd.2d	v4, v1, v21
    71a0: 4fd99315     	fmul.2d	v21, v24, v25[0]
    71a4: 4e75d463     	fadd.2d	v3, v3, v21
    71a8: 4fd992d5     	fmul.2d	v21, v22, v25[0]
    71ac: 4e75d4e2     	fadd.2d	v2, v7, v21
    71b0: 4fd99b15     	fmul.2d	v21, v24, v25[1]
    71b4: 4e75d681     	fadd.2d	v1, v20, v21
    71b8: 4fd99ad4     	fmul.2d	v20, v22, v25[1]
    71bc: 4e74d400     	fadd.2d	v0, v0, v20
    71c0: 3dc0f2d8     	ldr	q24, [x22, #960]
    71c4: 3dc0f6d6     	ldr	q22, [x22, #976]
    71c8: 3dc002fc     	ldr	q28, [x23]
    71cc: 3dc006f9     	ldr	q25, [x23, #16]
    71d0: 3dc00afb     	ldr	q27, [x23, #32]
    71d4: 8b080ef7     	add	x23, x23, x8, lsl #3
    71d8: 4fdc9315     	fmul.2d	v21, v24, v28[0]
    71dc: 4e75d6f4     	fadd.2d	v20, v23, v21
    71e0: 4fdc92d5     	fmul.2d	v21, v22, v28[0]
    71e4: 4e75d747     	fadd.2d	v7, v26, v21
    71e8: 4fdc9b15     	fmul.2d	v21, v24, v28[1]
    71ec: 4e75d7b5     	fadd.2d	v21, v29, v21
    71f0: 4fdc9ad7     	fmul.2d	v23, v22, v28[1]
    71f4: 4e77d652     	fadd.2d	v18, v18, v23
    71f8: 4fd99317     	fmul.2d	v23, v24, v25[0]
    71fc: 4e77d67a     	fadd.2d	v26, v19, v23
    7200: 4fd992d7     	fmul.2d	v23, v22, v25[0]
    7204: 4e77d4d3     	fadd.2d	v19, v6, v23
    7208: 4fd99b17     	fmul.2d	v23, v24, v25[1]
    720c: 4e77d4bc     	fadd.2d	v28, v5, v23
    7210: 4fd99ad7     	fmul.2d	v23, v22, v25[1]
    7214: 4e77d499     	fadd.2d	v25, v4, v23
    7218: 4fdb9317     	fmul.2d	v23, v24, v27[0]
    721c: 4e77d47d     	fadd.2d	v29, v3, v23
    7220: 4fdb92d7     	fmul.2d	v23, v22, v27[0]
    7224: 4e77d45f     	fadd.2d	v31, v2, v23
    7228: 4fdb9b17     	fmul.2d	v23, v24, v27[1]
    722c: 4e77d421     	fadd.2d	v1, v1, v23
    7230: 4fdb9ad6     	fmul.2d	v22, v22, v27[1]
    7234: 4e76d416     	fadd.2d	v22, v0, v22
    7238: 3dc0fac3     	ldr	q3, [x22, #992]
    723c: 3dc0fed7     	ldr	q23, [x22, #1008]
    7240: 3dc002fe     	ldr	q30, [x23]
    7244: 3dc006fb     	ldr	q27, [x23, #16]
    7248: 3dc00af8     	ldr	q24, [x23, #32]
    724c: 4fde9060     	fmul.2d	v0, v3, v30[0]
    7250: 4e60d680     	fadd.2d	v0, v20, v0
    7254: 4fde9862     	fmul.2d	v2, v3, v30[1]
    7258: 4e62d6b5     	fadd.2d	v21, v21, v2
    725c: 4fdb9062     	fmul.2d	v2, v3, v27[0]
    7260: 4e62d745     	fadd.2d	v5, v26, v2
    7264: 4fdb987a     	fmul.2d	v26, v3, v27[1]
    7268: 4e7ad786     	fadd.2d	v6, v28, v26
    726c: 4fd8907a     	fmul.2d	v26, v3, v24[0]
    7270: 4e7ad7a2     	fadd.2d	v2, v29, v26
    7274: 4fd8987a     	fmul.2d	v26, v3, v24[1]
    7278: 4e7ad423     	fadd.2d	v3, v1, v26
    727c: 4fde92fa     	fmul.2d	v26, v23, v30[0]
    7280: 4e7ad4e1     	fadd.2d	v1, v7, v26
    7284: 4fde9afa     	fmul.2d	v26, v23, v30[1]
    7288: 4e7ad644     	fadd.2d	v4, v18, v26
    728c: 4fdb92fa     	fmul.2d	v26, v23, v27[0]
    7290: 4e7ad667     	fadd.2d	v7, v19, v26
    7294: 4fdb9afa     	fmul.2d	v26, v23, v27[1]
    7298: 4e7ad734     	fadd.2d	v20, v25, v26
    729c: 4fd892f9     	fmul.2d	v25, v23, v24[0]
    72a0: 4e79d7f2     	fadd.2d	v18, v31, v25
    72a4: 4fd89af7     	fmul.2d	v23, v23, v24[1]
    72a8: 4e77d6d3     	fadd.2d	v19, v22, v23
    72ac: d37df280     	lsl	x0, x20, #3
    72b0: 3ce06a78     	ldr	q24, [x19, x0]
    72b4: 8b140100     	add	x0, x8, x20
    72b8: d37df000     	lsl	x0, x0, #3
    72bc: 3ce06a77     	ldr	q23, [x19, x0]
    72c0: 4ed51819     	uzp1.2d	v25, v0, v21
    72c4: 6e78de38     	fmul.2d	v24, v17, v24
    72c8: 4e78d738     	fadd.2d	v24, v25, v24
    72cc: d37df29a     	lsl	x26, x20, #3
    72d0: 8b140eb7     	add	x23, x21, x20, lsl #3
    72d4: 3cba6ab8     	str	q24, [x21, x26]
    72d8: 4ed55818     	uzp2.2d	v24, v0, v21
    72dc: 6e77de39     	fmul.2d	v25, v17, v23
    72e0: 4e79d718     	fadd.2d	v24, v24, v25
    72e4: 8b080ef8     	add	x24, x23, x8, lsl #3
    72e8: 3cae6af8     	str	q24, [x23, x14]
    72ec: 91000a99     	add	x25, x20, #2
    72f0: d37df320     	lsl	x0, x25, #3
    72f4: 3ce06a7a     	ldr	q26, [x19, x0]
    72f8: 8b190100     	add	x0, x8, x25
    72fc: d37df000     	lsl	x0, x0, #3
    7300: 3ce06a79     	ldr	q25, [x19, x0]
    7304: 4ec618bb     	uzp1.2d	v27, v5, v6
    7308: 6e7ade3a     	fmul.2d	v26, v17, v26
    730c: 4e7ad77a     	fadd.2d	v26, v27, v26
    7310: 910042a0     	add	x0, x21, #16
    7314: 3cba681a     	str	q26, [x0, x26]
    7318: 4ec658ba     	uzp2.2d	v26, v5, v6
    731c: 6e79de3b     	fmul.2d	v27, v17, v25
    7320: 4e7bd75a     	fadd.2d	v26, v26, v27
    7324: 910042e0     	add	x0, x23, #16
    7328: 3cae681a     	str	q26, [x0, x14]
    732c: 9100129b     	add	x27, x20, #4
    7330: d37df360     	lsl	x0, x27, #3
    7334: 3ce06a7c     	ldr	q28, [x19, x0]
    7338: 8b1b0100     	add	x0, x8, x27
    733c: d37df000     	lsl	x0, x0, #3
    7340: 3ce06a7b     	ldr	q27, [x19, x0]
    7344: 4ec3185d     	uzp1.2d	v29, v2, v3
    7348: 6e7cde3c     	fmul.2d	v28, v17, v28
    734c: 4e7cd7bc     	fadd.2d	v28, v29, v28
    7350: 910082a0     	add	x0, x21, #32
    7354: 3cba681c     	str	q28, [x0, x26]
    7358: 4ec3585c     	uzp2.2d	v28, v2, v3
    735c: 6e7bde3d     	fmul.2d	v29, v17, v27
    7360: 4e7dd79c     	fadd.2d	v28, v28, v29
    7364: 910082e0     	add	x0, x23, #32
    7368: 3cae681c     	str	q28, [x0, x14]
    736c: 8b1401e0     	add	x0, x15, x20
    7370: d37df000     	lsl	x0, x0, #3
    7374: 3ce06a7e     	ldr	q30, [x19, x0]
    7378: 9b0b5100     	madd	x0, x8, x11, x20
    737c: d37df000     	lsl	x0, x0, #3
    7380: 3ce06a7d     	ldr	q29, [x19, x0]
    7384: 4ec4183f     	uzp1.2d	v31, v1, v4
    7388: 6e7ede3e     	fmul.2d	v30, v17, v30
    738c: 4e7ed7fe     	fadd.2d	v30, v31, v30
    7390: 8b080f14     	add	x20, x24, x8, lsl #3
    7394: 3cae6b1e     	str	q30, [x24, x14]
    7398: 4ec4583e     	uzp2.2d	v30, v1, v4
    739c: 6e7dde3f     	fmul.2d	v31, v17, v29
    73a0: 4e7fd7de     	fadd.2d	v30, v30, v31
    73a4: 3cae6a9e     	str	q30, [x20, x14]
    73a8: 8b1901e0     	add	x0, x15, x25
    73ac: d37df000     	lsl	x0, x0, #3
    73b0: 3ce06a60     	ldr	q0, [x19, x0]
    73b4: 9b0b6500     	madd	x0, x8, x11, x25
    73b8: d37df000     	lsl	x0, x0, #3
    73bc: 3ce06a7f     	ldr	q31, [x19, x0]
    73c0: 4ed418e1     	uzp1.2d	v1, v7, v20
    73c4: 6e60de20     	fmul.2d	v0, v17, v0
    73c8: 4e60d420     	fadd.2d	v0, v1, v0
    73cc: 91004300     	add	x0, x24, #16
    73d0: 3cae6800     	str	q0, [x0, x14]
    73d4: 4ed458e0     	uzp2.2d	v0, v7, v20
    73d8: 6e7fde21     	fmul.2d	v1, v17, v31
    73dc: 4e61d400     	fadd.2d	v0, v0, v1
    73e0: 91004280     	add	x0, x20, #16
    73e4: 3cae6800     	str	q0, [x0, x14]
    73e8: 8b1b01e0     	add	x0, x15, x27
    73ec: d37df000     	lsl	x0, x0, #3
    73f0: 3ce06a61     	ldr	q1, [x19, x0]
    73f4: 9b0b6d00     	madd	x0, x8, x11, x27
    73f8: d37df000     	lsl	x0, x0, #3
    73fc: 3ce06a60     	ldr	q0, [x19, x0]
    7400: 4ed31a42     	uzp1.2d	v2, v18, v19
    7404: 6e61de21     	fmul.2d	v1, v17, v1
    7408: 4e61d441     	fadd.2d	v1, v2, v1
    740c: 91008300     	add	x0, x24, #32
    7410: 3cae6801     	str	q1, [x0, x14]
    7414: 4ed35a41     	uzp2.2d	v1, v18, v19
    7418: 6e60de20     	fmul.2d	v0, v17, v0
    741c: 4e60d420     	fadd.2d	v0, v1, v0
    7420: 91008280     	add	x0, x20, #32
    7424: 3cae6800     	str	q0, [x0, x14]
    7428: 91001129     	add	x9, x9, #4
    742c: eb02013f     	cmp	x9, x2
    7430: 54fd7c63     	b.lo	0x23bc <_mech_compact_f64_products+0x83c>
    7434: 91400bff     	add	sp, sp, #2, lsl #12     ; =8192
    7438: 6cc127e8     	ldp	d8, d9, [sp], #16
    743c: fc4107eb     	ldr	d11, [sp], #16
    7440: a8c153f3     	ldp	x19, x20, [sp], #16
    7444: a8c15bf5     	ldp	x21, x22, [sp], #16
    7448: a8c163f7     	ldp	x23, x24, [sp], #16
    744c: a8c16bf9     	ldp	x25, x26, [sp], #16
    7450: a8c173fb     	ldp	x27, x28, [sp], #16
    7454: a8c17bfd     	ldp	x29, x30, [sp], #16
    7458: d65f0fff     	retab
		...
