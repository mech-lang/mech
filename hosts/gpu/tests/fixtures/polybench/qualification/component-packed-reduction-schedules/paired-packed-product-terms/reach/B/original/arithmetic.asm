
/private/tmp/mech-polybench-optimization/paired-packed-product-terms/qualified/entry/2mm/original/entry.o:	file format mach-o arm64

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
    1ba0: 6dbf27e8     	stp	d8, d9, [sp, #-16]!
    1ba4: d1400bff     	sub	sp, sp, #2, lsl #12     ; =8192
    1ba8: f940001c     	ldr	x28, [x0]
    1bac: f9400403     	ldr	x3, [x0, #8]
    1bb0: f9400804     	ldr	x4, [x0, #16]
    1bb4: f9400c05     	ldr	x5, [x0, #24]
    1bb8: f940100e     	ldr	x14, [x0, #32]
    1bbc: f940140f     	ldr	x15, [x0, #40]
    1bc0: f9401c06     	ldr	x6, [x0, #56]
    1bc4: f9402007     	ldr	x7, [x0, #64]
    1bc8: f9402808     	ldr	x8, [x0, #80]
    1bcc: f9402c09     	ldr	x9, [x0, #88]
    1bd0: f100005f     	cmp	x2, #0
    1bd4: 9a9f07ea     	cset	x10, ne
    1bd8: 92400440     	and	x0, x2, #0x3
    1bdc: f100001f     	cmp	x0, #0
    1be0: 9a9f17e0     	cset	x0, eq
    1be4: 0a000140     	and	w0, w10, w0
    1be8: d10004eb     	sub	x11, x7, #1
    1bec: f100817f     	cmp	x11, #32
    1bf0: 9a9f27eb     	cset	x11, lo
    1bf4: 0a0b000b     	and	w11, w0, w11
    1bf8: f10030df     	cmp	x6, #12
    1bfc: 9a9f37e0     	cset	x0, hs
    1c00: f10080df     	cmp	x6, #32
    1c04: 9a9f87ec     	cset	x12, ls
    1c08: 0a0c0000     	and	w0, w0, w12
    1c0c: f100311f     	cmp	x8, #12
    1c10: 9a9f37ec     	cset	x12, hs
    1c14: aa0800cd     	orr	x13, x6, x8
    1c18: 924001ad     	and	x13, x13, #0x1
    1c1c: f10001bf     	cmp	x13, #0
    1c20: 9a9f17ed     	cset	x13, eq
    1c24: 0a0d018c     	and	w12, w12, w13
    1c28: 0a0c0000     	and	w0, w0, w12
    1c2c: 0a000160     	and	w0, w11, w0
    1c30: 8b0600eb     	add	x11, x7, x6
    1c34: f104017f     	cmp	x11, #256
    1c38: 9a9f87eb     	cset	x11, ls
    1c3c: 0a0b0000     	and	w0, w0, w11
    1c40: 53001c00     	uxtb	w0, w0
    1c44: b5003a20     	cbnz	x0, 0x2388 <_mech_compact_f64_products+0x808>
    1c48: f10000df     	cmp	x6, #0
    1c4c: 9a9f07e0     	cset	x0, ne
    1c50: f100011f     	cmp	x8, #0
    1c54: 9a9f07eb     	cset	x11, ne
    1c58: 2a0b0000     	orr	w0, w0, w11
    1c5c: 0a000140     	and	w0, w10, w0
    1c60: 53001c00     	uxtb	w0, w0
    1c64: b4009360     	cbz	x0, 0x2ed0 <_mech_compact_f64_products+0x1350>
    1c68: d280000a     	mov	x10, #0
    1c6c: 9e6701e0     	fmov	d0, x15
    1c70: d37df10b     	lsl	x11, x8, #3
    1c74: 910003ec     	mov	x12, sp
    1c78: 4f00e401     	movi.16b	v1, #0
    1c7c: 4e080402     	dup.2d	v2, v0[0]
    1c80: 9e6701c3     	fmov	d3, x14
    1c84: d37df0cd     	lsl	x13, x6, #3
    1c88: 4e080464     	dup.2d	v4, v3[0]
    1c8c: eb02015f     	cmp	x10, x2
    1c90: 54009202     	b.hs	0x2ed0 <_mech_compact_f64_products+0x1350>
    1c94: cb0a0040     	sub	x0, x2, x10
    1c98: f100101f     	cmp	x0, #4
    1c9c: 54001d22     	b.hs	0x2040 <_mech_compact_f64_products+0x4c0>
    1ca0: f100081f     	cmp	x0, #2
    1ca4: 54000c22     	b.hs	0x1e28 <_mech_compact_f64_products+0x2a8>
    1ca8: d280000e     	mov	x14, #0
    1cac: eb0601df     	cmp	x14, x6
    1cb0: 540006a3     	b.lo	0x1d84 <_mech_compact_f64_products+0x204>
    1cb4: d280000e     	mov	x14, #0
    1cb8: eb0801df     	cmp	x14, x8
    1cbc: 54000063     	b.lo	0x1cc8 <_mech_compact_f64_products+0x148>
    1cc0: 9100054a     	add	x10, x10, #1
    1cc4: 17fffff2     	b	0x1c8c <_mech_compact_f64_products+0x10c>
    1cc8: cb0e010f     	sub	x15, x8, x14
    1ccc: f10009ff     	cmp	x15, #2
    1cd0: 540002c2     	b.hs	0x1d28 <_mech_compact_f64_products+0x1a8>
    1cd4: d280000f     	mov	x15, #0
    1cd8: 0f000417     	movi.2s	v23, #0
    1cdc: eb0901ff     	cmp	x15, x9
    1ce0: 54000143     	b.lo	0x1d08 <_mech_compact_f64_products+0x188>
    1ce4: 9b087d40     	mul	x0, x10, x8
    1ce8: 8b000caf     	add	x15, x5, x0, lsl #3
    1cec: fc6e79f0     	ldr	d16, [x15, x14, lsl #3]
    1cf0: 1e700810     	fmul	d16, d0, d16
    1cf4: 1e702af0     	fadd	d16, d23, d16
    1cf8: 8b000c20     	add	x0, x1, x0, lsl #3
    1cfc: fc2e7810     	str	d16, [x0, x14, lsl #3]
    1d00: 910005ce     	add	x14, x14, #1
    1d04: 17ffffed     	b	0x1cb8 <_mech_compact_f64_products+0x138>
    1d08: 8b0e0c80     	add	x0, x4, x14, lsl #3
    1d0c: 9b0b7df3     	mul	x19, x15, x11
    1d10: fc736812     	ldr	d18, [x0, x19]
    1d14: fc6f7993     	ldr	d19, [x12, x15, lsl #3]
    1d18: 910005ef     	add	x15, x15, #1
    1d1c: 1e720a72     	fmul	d18, d19, d18
    1d20: 1e722af7     	fadd	d23, d23, d18
    1d24: 17ffffee     	b	0x1cdc <_mech_compact_f64_products+0x15c>
    1d28: d280000f     	mov	x15, #0
    1d2c: 4ea11c25     	mov.16b	v5, v1
    1d30: eb0901ff     	cmp	x15, x9
    1d34: 54000163     	b.lo	0x1d60 <_mech_compact_f64_products+0x1e0>
    1d38: 9b087d40     	mul	x0, x10, x8
    1d3c: 8b000cb6     	add	x22, x5, x0, lsl #3
    1d40: d37df1cf     	lsl	x15, x14, #3
    1d44: 3cef6ad6     	ldr	q22, [x22, x15]
    1d48: 6e76dc56     	fmul.2d	v22, v2, v22
    1d4c: 4e76d4b6     	fadd.2d	v22, v5, v22
    1d50: 8b000c20     	add	x0, x1, x0, lsl #3
    1d54: 3caf6816     	str	q22, [x0, x15]
    1d58: 910009ce     	add	x14, x14, #2
    1d5c: 17ffffd7     	b	0x1cb8 <_mech_compact_f64_products+0x138>
    1d60: 8b0e0c80     	add	x0, x4, x14, lsl #3
    1d64: 9b0b7df8     	mul	x24, x15, x11
    1d68: 3cf86818     	ldr	q24, [x0, x24]
    1d6c: 8b0f0d80     	add	x0, x12, x15, lsl #3
    1d70: 910005ef     	add	x15, x15, #1
    1d74: 4d40cc19     	ld1r.2d	{ v25 }, [x0]
    1d78: 6e78df38     	fmul.2d	v24, v25, v24
    1d7c: 4e78d4a5     	fadd.2d	v5, v5, v24
    1d80: 17ffffec     	b	0x1d30 <_mech_compact_f64_products+0x1b0>
    1d84: cb0e00c0     	sub	x0, x6, x14
    1d88: f100081f     	cmp	x0, #2
    1d8c: 54000262     	b.hs	0x1dd8 <_mech_compact_f64_products+0x258>
    1d90: d280000f     	mov	x15, #0
    1d94: 0f000405     	movi.2s	v5, #0
    1d98: eb0701ff     	cmp	x15, x7
    1d9c: 540000a3     	b.lo	0x1db0 <_mech_compact_f64_products+0x230>
    1da0: 1e65087e     	fmul	d30, d3, d5
    1da4: fc2e799e     	str	d30, [x12, x14, lsl #3]
    1da8: 910005ce     	add	x14, x14, #1
    1dac: 17ffffc0     	b	0x1cac <_mech_compact_f64_products+0x12c>
    1db0: 8b0e0c60     	add	x0, x3, x14, lsl #3
    1db4: 9b0d7df3     	mul	x19, x15, x13
    1db8: fc736806     	ldr	d6, [x0, x19]
    1dbc: 9b077d40     	mul	x0, x10, x7
    1dc0: 8b000f80     	add	x0, x28, x0, lsl #3
    1dc4: fc6f7807     	ldr	d7, [x0, x15, lsl #3]
    1dc8: 910005ef     	add	x15, x15, #1
    1dcc: 1e6608e6     	fmul	d6, d7, d6
    1dd0: 1e6628a5     	fadd	d5, d5, d6
    1dd4: 17fffff1     	b	0x1d98 <_mech_compact_f64_products+0x218>
    1dd8: d280000f     	mov	x15, #0
    1ddc: 4ea11c35     	mov.16b	v21, v1
    1de0: eb0701ff     	cmp	x15, x7
    1de4: 540000c3     	b.lo	0x1dfc <_mech_compact_f64_products+0x27c>
    1de8: 6e75dc85     	fmul.2d	v5, v4, v21
    1dec: d37df1c0     	lsl	x0, x14, #3
    1df0: 3ca06985     	str	q5, [x12, x0]
    1df4: 910009ce     	add	x14, x14, #2
    1df8: 17ffffad     	b	0x1cac <_mech_compact_f64_products+0x12c>
    1dfc: 8b0e0c60     	add	x0, x3, x14, lsl #3
    1e00: 9b0d7df3     	mul	x19, x15, x13
    1e04: 3cf36805     	ldr	q5, [x0, x19]
    1e08: 9b077d40     	mul	x0, x10, x7
    1e0c: 8b000f80     	add	x0, x28, x0, lsl #3
    1e10: 8b0f0c00     	add	x0, x0, x15, lsl #3
    1e14: 910005ef     	add	x15, x15, #1
    1e18: 4d40cc06     	ld1r.2d	{ v6 }, [x0]
    1e1c: 6e65dcc5     	fmul.2d	v5, v6, v5
    1e20: 4e65d6b5     	fadd.2d	v21, v21, v5
    1e24: 17ffffef     	b	0x1de0 <_mech_compact_f64_products+0x260>
    1e28: d280000e     	mov	x14, #0
    1e2c: eb0601df     	cmp	x14, x6
    1e30: 54000943     	b.lo	0x1f58 <_mech_compact_f64_products+0x3d8>
    1e34: d280000e     	mov	x14, #0
    1e38: eb0801df     	cmp	x14, x8
    1e3c: 54000063     	b.lo	0x1e48 <_mech_compact_f64_products+0x2c8>
    1e40: 9100094a     	add	x10, x10, #2
    1e44: 17ffff92     	b	0x1c8c <_mech_compact_f64_products+0x10c>
    1e48: cb0e0100     	sub	x0, x8, x14
    1e4c: f100081f     	cmp	x0, #2
    1e50: 54000402     	b.hs	0x1ed0 <_mech_compact_f64_products+0x350>
    1e54: d280000f     	mov	x15, #0
    1e58: 0f000406     	movi.2s	v6, #0
    1e5c: 4ea61cc5     	mov.16b	v5, v6
    1e60: eb0901ff     	cmp	x15, x9
    1e64: 540001e3     	b.lo	0x1ea0 <_mech_compact_f64_products+0x320>
    1e68: 9b087d4f     	mul	x15, x10, x8
    1e6c: 8b0f0ca0     	add	x0, x5, x15, lsl #3
    1e70: fc6e7807     	ldr	d7, [x0, x14, lsl #3]
    1e74: 1e670807     	fmul	d7, d0, d7
    1e78: 1e6728c6     	fadd	d6, d6, d7
    1e7c: 8b0f0c2f     	add	x15, x1, x15, lsl #3
    1e80: fc2e79e6     	str	d6, [x15, x14, lsl #3]
    1e84: 8b0801d3     	add	x19, x14, x8
    1e88: fc737806     	ldr	d6, [x0, x19, lsl #3]
    1e8c: 1e660806     	fmul	d6, d0, d6
    1e90: 1e6628a5     	fadd	d5, d5, d6
    1e94: fc3379e5     	str	d5, [x15, x19, lsl #3]
    1e98: 910005ce     	add	x14, x14, #1
    1e9c: 17ffffe7     	b	0x1e38 <_mech_compact_f64_products+0x2b8>
    1ea0: 8b0e0c80     	add	x0, x4, x14, lsl #3
    1ea4: 9b0b7df3     	mul	x19, x15, x11
    1ea8: fc736807     	ldr	d7, [x0, x19]
    1eac: 8b0f0d80     	add	x0, x12, x15, lsl #3
    1eb0: fc6f7991     	ldr	d17, [x12, x15, lsl #3]
    1eb4: fc697810     	ldr	d16, [x0, x9, lsl #3]
    1eb8: 910005ef     	add	x15, x15, #1
    1ebc: 1e670a31     	fmul	d17, d17, d7
    1ec0: 1e7128c6     	fadd	d6, d6, d17
    1ec4: 1e670a07     	fmul	d7, d16, d7
    1ec8: 1e6728a5     	fadd	d5, d5, d7
    1ecc: 17ffffe5     	b	0x1e60 <_mech_compact_f64_products+0x2e0>
    1ed0: d280000f     	mov	x15, #0
    1ed4: 4ea11c30     	mov.16b	v16, v1
    1ed8: 4ea11c31     	mov.16b	v17, v1
    1edc: eb0901ff     	cmp	x15, x9
    1ee0: 54000223     	b.lo	0x1f24 <_mech_compact_f64_products+0x3a4>
    1ee4: 9b087d4f     	mul	x15, x10, x8
    1ee8: 8b0f0ca0     	add	x0, x5, x15, lsl #3
    1eec: d37df1d3     	lsl	x19, x14, #3
    1ef0: 3cf36805     	ldr	q5, [x0, x19]
    1ef4: 6e65dc45     	fmul.2d	v5, v2, v5
    1ef8: 4e65d625     	fadd.2d	v5, v17, v5
    1efc: 8b0f0c2f     	add	x15, x1, x15, lsl #3
    1f00: 3cb369e5     	str	q5, [x15, x19]
    1f04: 8b0801d3     	add	x19, x14, x8
    1f08: d37df273     	lsl	x19, x19, #3
    1f0c: 3cf36805     	ldr	q5, [x0, x19]
    1f10: 6e65dc45     	fmul.2d	v5, v2, v5
    1f14: 4e65d605     	fadd.2d	v5, v16, v5
    1f18: 3cb369e5     	str	q5, [x15, x19]
    1f1c: 910009ce     	add	x14, x14, #2
    1f20: 17ffffc6     	b	0x1e38 <_mech_compact_f64_products+0x2b8>
    1f24: 8b0e0c80     	add	x0, x4, x14, lsl #3
    1f28: 9b0b7df3     	mul	x19, x15, x11
    1f2c: 3cf36805     	ldr	q5, [x0, x19]
    1f30: 8b0f0d93     	add	x19, x12, x15, lsl #3
    1f34: 8b090e60     	add	x0, x19, x9, lsl #3
    1f38: 910005ef     	add	x15, x15, #1
    1f3c: 4d40ce66     	ld1r.2d	{ v6 }, [x19]
    1f40: 6e65dcc6     	fmul.2d	v6, v6, v5
    1f44: 4e66d631     	fadd.2d	v17, v17, v6
    1f48: 4d40cc06     	ld1r.2d	{ v6 }, [x0]
    1f4c: 6e65dcc5     	fmul.2d	v5, v6, v5
    1f50: 4e65d610     	fadd.2d	v16, v16, v5
    1f54: 17ffffe2     	b	0x1edc <_mech_compact_f64_products+0x35c>
    1f58: cb0e00c0     	sub	x0, x6, x14
    1f5c: f100081f     	cmp	x0, #2
    1f60: 54000362     	b.hs	0x1fcc <_mech_compact_f64_products+0x44c>
    1f64: d280000f     	mov	x15, #0
    1f68: 0f000406     	movi.2s	v6, #0
    1f6c: 4ea61cc5     	mov.16b	v5, v6
    1f70: eb0701ff     	cmp	x15, x7
    1f74: 54000103     	b.lo	0x1f94 <_mech_compact_f64_products+0x414>
    1f78: 1e660866     	fmul	d6, d3, d6
    1f7c: fc2e7986     	str	d6, [x12, x14, lsl #3]
    1f80: 1e650865     	fmul	d5, d3, d5
    1f84: 8b0601cf     	add	x15, x14, x6
    1f88: fc2f7985     	str	d5, [x12, x15, lsl #3]
    1f8c: 910005ce     	add	x14, x14, #1
    1f90: 17ffffa7     	b	0x1e2c <_mech_compact_f64_products+0x2ac>
    1f94: 8b0e0c60     	add	x0, x3, x14, lsl #3
    1f98: 9b0d7df3     	mul	x19, x15, x13
    1f9c: fc736807     	ldr	d7, [x0, x19]
    1fa0: 9b077d40     	mul	x0, x10, x7
    1fa4: 8b000f80     	add	x0, x28, x0, lsl #3
    1fa8: 8b0f0c13     	add	x19, x0, x15, lsl #3
    1fac: fc6f7811     	ldr	d17, [x0, x15, lsl #3]
    1fb0: fc677a70     	ldr	d16, [x19, x7, lsl #3]
    1fb4: 910005ef     	add	x15, x15, #1
    1fb8: 1e670a31     	fmul	d17, d17, d7
    1fbc: 1e7128c6     	fadd	d6, d6, d17
    1fc0: 1e670a07     	fmul	d7, d16, d7
    1fc4: 1e6728a5     	fadd	d5, d5, d7
    1fc8: 17ffffea     	b	0x1f70 <_mech_compact_f64_products+0x3f0>
    1fcc: d280000f     	mov	x15, #0
    1fd0: 4ea11c27     	mov.16b	v7, v1
    1fd4: 4ea11c30     	mov.16b	v16, v1
    1fd8: eb0701ff     	cmp	x15, x7
    1fdc: 54000143     	b.lo	0x2004 <_mech_compact_f64_products+0x484>
    1fe0: 6e67dc91     	fmul.2d	v17, v4, v7
    1fe4: d37df1cf     	lsl	x15, x14, #3
    1fe8: 3caf6991     	str	q17, [x12, x15]
    1fec: 6e70dc90     	fmul.2d	v16, v4, v16
    1ff0: 8b0601cf     	add	x15, x14, x6
    1ff4: d37df1ef     	lsl	x15, x15, #3
    1ff8: 3caf6990     	str	q16, [x12, x15]
    1ffc: 910009ce     	add	x14, x14, #2
    2000: 17ffff8b     	b	0x1e2c <_mech_compact_f64_products+0x2ac>
    2004: 8b0e0c60     	add	x0, x3, x14, lsl #3
    2008: 9b0d7df3     	mul	x19, x15, x13
    200c: 3cf36811     	ldr	q17, [x0, x19]
    2010: 9b077d40     	mul	x0, x10, x7
    2014: 8b000f80     	add	x0, x28, x0, lsl #3
    2018: 8b0f0c13     	add	x19, x0, x15, lsl #3
    201c: 8b070e60     	add	x0, x19, x7, lsl #3
    2020: 910005ef     	add	x15, x15, #1
    2024: 4d40ce72     	ld1r.2d	{ v18 }, [x19]
    2028: 6e71de52     	fmul.2d	v18, v18, v17
    202c: 4e72d4e7     	fadd.2d	v7, v7, v18
    2030: 4d40cc12     	ld1r.2d	{ v18 }, [x0]
    2034: 6e71de51     	fmul.2d	v17, v18, v17
    2038: 4e71d610     	fadd.2d	v16, v16, v17
    203c: 17ffffe7     	b	0x1fd8 <_mech_compact_f64_products+0x458>
    2040: d280000e     	mov	x14, #0
    2044: eb0601df     	cmp	x14, x6
    2048: 54000e83     	b.lo	0x2218 <_mech_compact_f64_products+0x698>
    204c: d280000e     	mov	x14, #0
    2050: eb0801df     	cmp	x14, x8
    2054: 54000063     	b.lo	0x2060 <_mech_compact_f64_products+0x4e0>
    2058: 9100114a     	add	x10, x10, #4
    205c: 17ffff0c     	b	0x1c8c <_mech_compact_f64_products+0x10c>
    2060: cb0e0100     	sub	x0, x8, x14
    2064: f100081f     	cmp	x0, #2
    2068: 54000682     	b.hs	0x2138 <_mech_compact_f64_products+0x5b8>
    206c: d280000f     	mov	x15, #0
    2070: 0f000410     	movi.2s	v16, #0
    2074: 4eb01e05     	mov.16b	v5, v16
    2078: 4eb01e06     	mov.16b	v6, v16
    207c: 4eb01e07     	mov.16b	v7, v16
    2080: eb0901ff     	cmp	x15, x9
    2084: 54000323     	b.lo	0x20e8 <_mech_compact_f64_products+0x568>
    2088: 9b087d40     	mul	x0, x10, x8
    208c: 8b000caf     	add	x15, x5, x0, lsl #3
    2090: fc6e79fb     	ldr	d27, [x15, x14, lsl #3]
    2094: 1e7b081b     	fmul	d27, d0, d27
    2098: 1e7b2a1b     	fadd	d27, d16, d27
    209c: 8b000c3b     	add	x27, x1, x0, lsl #3
    20a0: fc2e7b7b     	str	d27, [x27, x14, lsl #3]
    20a4: 8b0801c0     	add	x0, x14, x8
    20a8: fc6079fc     	ldr	d28, [x15, x0, lsl #3]
    20ac: 1e7c081c     	fmul	d28, d0, d28
    20b0: 1e7c28fc     	fadd	d28, d7, d28
    20b4: fc207b7c     	str	d28, [x27, x0, lsl #3]
    20b8: 8b080000     	add	x0, x0, x8
    20bc: fc6079fd     	ldr	d29, [x15, x0, lsl #3]
    20c0: 1e7d081d     	fmul	d29, d0, d29
    20c4: 1e7d28dd     	fadd	d29, d6, d29
    20c8: fc207b7d     	str	d29, [x27, x0, lsl #3]
    20cc: 8b080000     	add	x0, x0, x8
    20d0: fc6079fe     	ldr	d30, [x15, x0, lsl #3]
    20d4: 1e7e081e     	fmul	d30, d0, d30
    20d8: 1e7e28be     	fadd	d30, d5, d30
    20dc: fc207b7e     	str	d30, [x27, x0, lsl #3]
    20e0: 910005ce     	add	x14, x14, #1
    20e4: 17ffffdb     	b	0x2050 <_mech_compact_f64_products+0x4d0>
    20e8: 8b0e0c80     	add	x0, x4, x14, lsl #3
    20ec: 9b0b7df3     	mul	x19, x15, x11
    20f0: fc736811     	ldr	d17, [x0, x19]
    20f4: 8b0f0d80     	add	x0, x12, x15, lsl #3
    20f8: fc6f7993     	ldr	d19, [x12, x15, lsl #3]
    20fc: 8b090c13     	add	x19, x0, x9, lsl #3
    2100: fc697814     	ldr	d20, [x0, x9, lsl #3]
    2104: 8b090e60     	add	x0, x19, x9, lsl #3
    2108: fc697a75     	ldr	d21, [x19, x9, lsl #3]
    210c: fc697812     	ldr	d18, [x0, x9, lsl #3]
    2110: 910005ef     	add	x15, x15, #1
    2114: 1e710a73     	fmul	d19, d19, d17
    2118: 1e732a10     	fadd	d16, d16, d19
    211c: 1e710a93     	fmul	d19, d20, d17
    2120: 1e7328e7     	fadd	d7, d7, d19
    2124: 1e710ab3     	fmul	d19, d21, d17
    2128: 1e7328c6     	fadd	d6, d6, d19
    212c: 1e710a51     	fmul	d17, d18, d17
    2130: 1e7128a5     	fadd	d5, d5, d17
    2134: 17ffffd3     	b	0x2080 <_mech_compact_f64_products+0x500>
    2138: d280000f     	mov	x15, #0
    213c: 4ea11c37     	mov.16b	v23, v1
    2140: 4ea11c38     	mov.16b	v24, v1
    2144: 4ea11c39     	mov.16b	v25, v1
    2148: 4ea11c3a     	mov.16b	v26, v1
    214c: eb0901ff     	cmp	x15, x9
    2150: 540003a3     	b.lo	0x21c4 <_mech_compact_f64_products+0x644>
    2154: 9b087d40     	mul	x0, x10, x8
    2158: 8b000caf     	add	x15, x5, x0, lsl #3
    215c: d37df1d4     	lsl	x20, x14, #3
    2160: 3cf469e5     	ldr	q5, [x15, x20]
    2164: 6e65dc45     	fmul.2d	v5, v2, v5
    2168: 4e65d6e5     	fadd.2d	v5, v23, v5
    216c: 8b000c33     	add	x19, x1, x0, lsl #3
    2170: 3cb46a65     	str	q5, [x19, x20]
    2174: 8b0801c0     	add	x0, x14, x8
    2178: d37df014     	lsl	x20, x0, #3
    217c: 3cf469e5     	ldr	q5, [x15, x20]
    2180: 6e65dc45     	fmul.2d	v5, v2, v5
    2184: 4e65d705     	fadd.2d	v5, v24, v5
    2188: 3cb46a65     	str	q5, [x19, x20]
    218c: 8b080000     	add	x0, x0, x8
    2190: d37df014     	lsl	x20, x0, #3
    2194: 3cf469e5     	ldr	q5, [x15, x20]
    2198: 6e65dc45     	fmul.2d	v5, v2, v5
    219c: 4e65d725     	fadd.2d	v5, v25, v5
    21a0: 3cb46a65     	str	q5, [x19, x20]
    21a4: 8b080000     	add	x0, x0, x8
    21a8: d37df000     	lsl	x0, x0, #3
    21ac: 3ce069e5     	ldr	q5, [x15, x0]
    21b0: 6e65dc45     	fmul.2d	v5, v2, v5
    21b4: 4e65d745     	fadd.2d	v5, v26, v5
    21b8: 3ca06a65     	str	q5, [x19, x0]
    21bc: 910009ce     	add	x14, x14, #2
    21c0: 17ffffa4     	b	0x2050 <_mech_compact_f64_products+0x4d0>
    21c4: 8b0e0c80     	add	x0, x4, x14, lsl #3
    21c8: 9b0b7df3     	mul	x19, x15, x11
    21cc: 3cf36805     	ldr	q5, [x0, x19]
    21d0: 8b0f0d95     	add	x21, x12, x15, lsl #3
    21d4: 8b090eb4     	add	x20, x21, x9, lsl #3
    21d8: 8b090e80     	add	x0, x20, x9, lsl #3
    21dc: 8b090c13     	add	x19, x0, x9, lsl #3
    21e0: 910005ef     	add	x15, x15, #1
    21e4: 4d40cea6     	ld1r.2d	{ v6 }, [x21]
    21e8: 6e65dcc6     	fmul.2d	v6, v6, v5
    21ec: 4e66d6f7     	fadd.2d	v23, v23, v6
    21f0: 4d40ce86     	ld1r.2d	{ v6 }, [x20]
    21f4: 6e65dcc6     	fmul.2d	v6, v6, v5
    21f8: 4e66d718     	fadd.2d	v24, v24, v6
    21fc: 4d40cc06     	ld1r.2d	{ v6 }, [x0]
    2200: 6e65dcc6     	fmul.2d	v6, v6, v5
    2204: 4e66d739     	fadd.2d	v25, v25, v6
    2208: 4d40ce66     	ld1r.2d	{ v6 }, [x19]
    220c: 6e65dcc5     	fmul.2d	v5, v6, v5
    2210: 4e65d75a     	fadd.2d	v26, v26, v5
    2214: 17ffffce     	b	0x214c <_mech_compact_f64_products+0x5cc>
    2218: cb0e00c0     	sub	x0, x6, x14
    221c: f100081f     	cmp	x0, #2
    2220: 54000562     	b.hs	0x22cc <_mech_compact_f64_products+0x74c>
    2224: d280000f     	mov	x15, #0
    2228: 0f000413     	movi.2s	v19, #0
    222c: 4eb31e70     	mov.16b	v16, v19
    2230: 4eb31e71     	mov.16b	v17, v19
    2234: 4eb31e72     	mov.16b	v18, v19
    2238: eb0701ff     	cmp	x15, x7
    223c: 540001c3     	b.lo	0x2274 <_mech_compact_f64_products+0x6f4>
    2240: 1e730865     	fmul	d5, d3, d19
    2244: fc2e7985     	str	d5, [x12, x14, lsl #3]
    2248: 1e720865     	fmul	d5, d3, d18
    224c: 8b0601c0     	add	x0, x14, x6
    2250: fc207985     	str	d5, [x12, x0, lsl #3]
    2254: 1e710865     	fmul	d5, d3, d17
    2258: 8b060000     	add	x0, x0, x6
    225c: fc207985     	str	d5, [x12, x0, lsl #3]
    2260: 1e700865     	fmul	d5, d3, d16
    2264: 8b060000     	add	x0, x0, x6
    2268: fc207985     	str	d5, [x12, x0, lsl #3]
    226c: 910005ce     	add	x14, x14, #1
    2270: 17ffff75     	b	0x2044 <_mech_compact_f64_products+0x4c4>
    2274: 8b0e0c60     	add	x0, x3, x14, lsl #3
    2278: 9b0d7df3     	mul	x19, x15, x13
    227c: fc736805     	ldr	d5, [x0, x19]
    2280: 9b077d40     	mul	x0, x10, x7
    2284: 8b000f93     	add	x19, x28, x0, lsl #3
    2288: 8b0f0e60     	add	x0, x19, x15, lsl #3
    228c: fc6f7a67     	ldr	d7, [x19, x15, lsl #3]
    2290: 8b070c13     	add	x19, x0, x7, lsl #3
    2294: fc677814     	ldr	d20, [x0, x7, lsl #3]
    2298: 8b070e60     	add	x0, x19, x7, lsl #3
    229c: fc677a75     	ldr	d21, [x19, x7, lsl #3]
    22a0: fc677806     	ldr	d6, [x0, x7, lsl #3]
    22a4: 910005ef     	add	x15, x15, #1
    22a8: 1e6508e7     	fmul	d7, d7, d5
    22ac: 1e672a73     	fadd	d19, d19, d7
    22b0: 1e650a87     	fmul	d7, d20, d5
    22b4: 1e672a52     	fadd	d18, d18, d7
    22b8: 1e650aa7     	fmul	d7, d21, d5
    22bc: 1e672a31     	fadd	d17, d17, d7
    22c0: 1e6508c5     	fmul	d5, d6, d5
    22c4: 1e652a10     	fadd	d16, d16, d5
    22c8: 17ffffdc     	b	0x2238 <_mech_compact_f64_products+0x6b8>
    22cc: d280000f     	mov	x15, #0
    22d0: 4ea11c25     	mov.16b	v5, v1
    22d4: 4ea11c26     	mov.16b	v6, v1
    22d8: 4ea11c27     	mov.16b	v7, v1
    22dc: 4ea11c30     	mov.16b	v16, v1
    22e0: eb0701ff     	cmp	x15, x7
    22e4: 54000243     	b.lo	0x232c <_mech_compact_f64_products+0x7ac>
    22e8: 6e70dc90     	fmul.2d	v16, v4, v16
    22ec: d37df1c0     	lsl	x0, x14, #3
    22f0: 3ca06990     	str	q16, [x12, x0]
    22f4: 6e67dc87     	fmul.2d	v7, v4, v7
    22f8: 8b0601c0     	add	x0, x14, x6
    22fc: d37df00f     	lsl	x15, x0, #3
    2300: 3caf6987     	str	q7, [x12, x15]
    2304: 6e66dc86     	fmul.2d	v6, v4, v6
    2308: 8b060000     	add	x0, x0, x6
    230c: d37df00f     	lsl	x15, x0, #3
    2310: 3caf6986     	str	q6, [x12, x15]
    2314: 6e65dc85     	fmul.2d	v5, v4, v5
    2318: 8b060000     	add	x0, x0, x6
    231c: d37df000     	lsl	x0, x0, #3
    2320: 3ca06985     	str	q5, [x12, x0]
    2324: 910009ce     	add	x14, x14, #2
    2328: 17ffff47     	b	0x2044 <_mech_compact_f64_products+0x4c4>
    232c: 8b0e0c60     	add	x0, x3, x14, lsl #3
    2330: 9b0d7df3     	mul	x19, x15, x13
    2334: 3cf36811     	ldr	q17, [x0, x19]
    2338: 9b077d40     	mul	x0, x10, x7
    233c: 8b000f80     	add	x0, x28, x0, lsl #3
    2340: 8b0f0c15     	add	x21, x0, x15, lsl #3
    2344: 8b070eb4     	add	x20, x21, x7, lsl #3
    2348: 8b070e80     	add	x0, x20, x7, lsl #3
    234c: 8b070c13     	add	x19, x0, x7, lsl #3
    2350: 910005ef     	add	x15, x15, #1
    2354: 4d40ceb2     	ld1r.2d	{ v18 }, [x21]
    2358: 6e71de52     	fmul.2d	v18, v18, v17
    235c: 4e72d610     	fadd.2d	v16, v16, v18
    2360: 4d40ce92     	ld1r.2d	{ v18 }, [x20]
    2364: 6e71de52     	fmul.2d	v18, v18, v17
    2368: 4e72d4e7     	fadd.2d	v7, v7, v18
    236c: 4d40cc12     	ld1r.2d	{ v18 }, [x0]
    2370: 6e71de52     	fmul.2d	v18, v18, v17
    2374: 4e72d4c6     	fadd.2d	v6, v6, v18
    2378: 4d40ce72     	ld1r.2d	{ v18 }, [x19]
    237c: 6e71de51     	fmul.2d	v17, v18, v17
    2380: 4e71d4a5     	fadd.2d	v5, v5, v17
    2384: 17ffffd7     	b	0x22e0 <_mech_compact_f64_products+0x760>
    2388: d280000a     	mov	x10, #0
    238c: 927ff8eb     	and	x11, x7, #0xfffffffffffffffe
    2390: d280006c     	mov	x12, #3
    2394: d37df0cd     	lsl	x13, x6, #3
    2398: 9e6701c0     	fmov	d0, x14
    239c: 4e080400     	dup.2d	v0, v0[0]
    23a0: d37df10e     	lsl	x14, x8, #3
    23a4: 9e6701e1     	fmov	d1, x15
    23a8: 4e080421     	dup.2d	v1, v1[0]
    23ac: 8b08010f     	add	x15, x8, x8
    23b0: 927ff8e0     	and	x0, x7, #0xfffffffffffffffe
    23b4: d2800018     	mov	x24, #0
    23b8: 9b077d53     	mul	x19, x10, x7
    23bc: 8b130f93     	add	x19, x28, x19, lsl #3
    23c0: 8b070e75     	add	x21, x19, x7, lsl #3
    23c4: 8b070eb6     	add	x22, x21, x7, lsl #3
    23c8: 8b070ed7     	add	x23, x22, x7, lsl #3
    23cc: 910003f4     	mov	x20, sp
    23d0: b40002c0     	cbz	x0, 0x2428 <_mech_compact_f64_products+0x8a8>
    23d4: d37df300     	lsl	x0, x24, #3
    23d8: 3ce06a65     	ldr	q5, [x19, x0]
    23dc: 3ce06aa6     	ldr	q6, [x21, x0]
    23e0: 3ce06ac3     	ldr	q3, [x22, x0]
    23e4: 3ce06ae4     	ldr	q4, [x23, x0]
    23e8: 4ec618a7     	uzp1.2d	v7, v5, v6
    23ec: d37beb19     	lsl	x25, x24, #5
    23f0: 3cb96a87     	str	q7, [x20, x25]
    23f4: 4ec658a5     	uzp2.2d	v5, v5, v6
    23f8: 91008280     	add	x0, x20, #32
    23fc: 3cb96805     	str	q5, [x0, x25]
    2400: 4ec41865     	uzp1.2d	v5, v3, v4
    2404: 91004280     	add	x0, x20, #16
    2408: 3cb96805     	str	q5, [x0, x25]
    240c: 4ec45866     	uzp2.2d	v6, v3, v4
    2410: 9100c280     	add	x0, x20, #48
    2414: 3cb96806     	str	q6, [x0, x25]
    2418: 91000b18     	add	x24, x24, #2
    241c: 927ff8e0     	and	x0, x7, #0xfffffffffffffffe
    2420: eb00031f     	cmp	x24, x0
    2424: 54fffd83     	b.lo	0x23d4 <_mech_compact_f64_products+0x854>
    2428: 360001c7     	tbz	w7, #0, 0x2460 <_mech_compact_f64_products+0x8e0>
    242c: fc6b7a73     	ldr	d19, [x19, x11, lsl #3]
    2430: fc6b7ab2     	ldr	d18, [x21, x11, lsl #3]
    2434: fc6b7ad1     	ldr	d17, [x22, x11, lsl #3]
    2438: fc6b7af0     	ldr	d16, [x23, x11, lsl #3]
    243c: 4e080673     	dup.2d	v19, v19[0]
    2440: 6e180653     	mov.d	v19[1], v18[0]
    2444: 927ff8e0     	and	x0, x7, #0xfffffffffffffffe
    2448: d37be800     	lsl	x0, x0, #5
    244c: 3ca06a93     	str	q19, [x20, x0]
    2450: 4e080631     	dup.2d	v17, v17[0]
    2454: 6e180611     	mov.d	v17[1], v16[0]
    2458: 91004293     	add	x19, x20, #16
    245c: 3ca06a71     	str	q17, [x19, x0]
    2460: d2800016     	mov	x22, #0
    2464: 4f00e410     	movi.16b	v16, #0
    2468: 8b071693     	add	x19, x20, x7, lsl #5
    246c: 927ef4c0     	and	x0, x6, #0xfffffffffffffffc
    2470: 927f00d5     	and	x21, x6, #0x2
    2474: cb150415     	sub	x21, x0, x21, lsl #1
    2478: 927ff8f8     	and	x24, x7, #0xfffffffffffffffe
    247c: 8b160c77     	add	x23, x3, x22, lsl #3
    2480: b4000178     	cbz	x24, 0x24ac <_mech_compact_f64_products+0x92c>
    2484: aa1403f9     	mov	x25, x20
    2488: 4eb01e02     	mov.16b	v2, v16
    248c: 4eb01e03     	mov.16b	v3, v16
    2490: 4eb01e04     	mov.16b	v4, v16
    2494: 4eb01e05     	mov.16b	v5, v16
    2498: 4eb01e06     	mov.16b	v6, v16
    249c: 4eb01e07     	mov.16b	v7, v16
    24a0: 4eb01e11     	mov.16b	v17, v16
    24a4: 4eb01e12     	mov.16b	v18, v16
    24a8: 1400000b     	b	0x24d4 <_mech_compact_f64_products+0x954>
    24ac: aa1403f9     	mov	x25, x20
    24b0: 4eb01e02     	mov.16b	v2, v16
    24b4: 4eb01e03     	mov.16b	v3, v16
    24b8: 4eb01e04     	mov.16b	v4, v16
    24bc: 4eb01e05     	mov.16b	v5, v16
    24c0: 4eb01e06     	mov.16b	v6, v16
    24c4: 4eb01e07     	mov.16b	v7, v16
    24c8: 4eb01e11     	mov.16b	v17, v16
    24cc: 4eb01e12     	mov.16b	v18, v16
    24d0: 1400002f     	b	0x258c <_mech_compact_f64_products+0xa0c>
    24d4: 3dc00337     	ldr	q23, [x25]
    24d8: 3dc00734     	ldr	q20, [x25, #16]
    24dc: 3dc002fa     	ldr	q26, [x23]
    24e0: 3dc006f5     	ldr	q21, [x23, #16]
    24e4: 3dc00b38     	ldr	q24, [x25, #32]
    24e8: 3dc00f36     	ldr	q22, [x25, #48]
    24ec: 8b060ee0     	add	x0, x23, x6, lsl #3
    24f0: 3ced6afb     	ldr	q27, [x23, x13]
    24f4: 910042f7     	add	x23, x23, #16
    24f8: 3ced6af9     	ldr	q25, [x23, x13]
    24fc: d1000b18     	sub	x24, x24, #2
    2500: 91010339     	add	x25, x25, #64
    2504: 8b060c17     	add	x23, x0, x6, lsl #3
    2508: 4fda92fc     	fmul.2d	v28, v23, v26[0]
    250c: 4e7cd65c     	fadd.2d	v28, v18, v28
    2510: 4fdb931d     	fmul.2d	v29, v24, v27[0]
    2514: 4e7dd792     	fadd.2d	v18, v28, v29
    2518: 4fda929c     	fmul.2d	v28, v20, v26[0]
    251c: 4e7cd4bc     	fadd.2d	v28, v5, v28
    2520: 4fdb92dd     	fmul.2d	v29, v22, v27[0]
    2524: 4e7dd785     	fadd.2d	v5, v28, v29
    2528: 4fda9afc     	fmul.2d	v28, v23, v26[1]
    252c: 4e7cd63c     	fadd.2d	v28, v17, v28
    2530: 4fdb9b1d     	fmul.2d	v29, v24, v27[1]
    2534: 4e7dd791     	fadd.2d	v17, v28, v29
    2538: 4fda9a9a     	fmul.2d	v26, v20, v26[1]
    253c: 4e7ad49a     	fadd.2d	v26, v4, v26
    2540: 4fdb9adb     	fmul.2d	v27, v22, v27[1]
    2544: 4e7bd744     	fadd.2d	v4, v26, v27
    2548: 4fd592fa     	fmul.2d	v26, v23, v21[0]
    254c: 4e7ad4fa     	fadd.2d	v26, v7, v26
    2550: 4fd9931b     	fmul.2d	v27, v24, v25[0]
    2554: 4e7bd747     	fadd.2d	v7, v26, v27
    2558: 4fd5929a     	fmul.2d	v26, v20, v21[0]
    255c: 4e7ad47a     	fadd.2d	v26, v3, v26
    2560: 4fd992db     	fmul.2d	v27, v22, v25[0]
    2564: 4e7bd743     	fadd.2d	v3, v26, v27
    2568: 4fd59af7     	fmul.2d	v23, v23, v21[1]
    256c: 4e77d4d7     	fadd.2d	v23, v6, v23
    2570: 4fd99b18     	fmul.2d	v24, v24, v25[1]
    2574: 4e78d6e6     	fadd.2d	v6, v23, v24
    2578: 4fd59a94     	fmul.2d	v20, v20, v21[1]
    257c: 4e74d454     	fadd.2d	v20, v2, v20
    2580: 4fd99ad5     	fmul.2d	v21, v22, v25[1]
    2584: 4e75d682     	fadd.2d	v2, v20, v21
    2588: b5fffa78     	cbnz	x24, 0x24d4 <_mech_compact_f64_products+0x954>
    258c: 360002a7     	tbz	w7, #0, 0x25e0 <_mech_compact_f64_products+0xa60>
    2590: 3dc0033c     	ldr	q28, [x25]
    2594: 3dc00739     	ldr	q25, [x25, #16]
    2598: 3dc002fb     	ldr	q27, [x23]
    259c: 3dc006fa     	ldr	q26, [x23, #16]
    25a0: 4fdb939d     	fmul.2d	v29, v28, v27[0]
    25a4: 4e7dd652     	fadd.2d	v18, v18, v29
    25a8: 4fdb9b9d     	fmul.2d	v29, v28, v27[1]
    25ac: 4e7dd631     	fadd.2d	v17, v17, v29
    25b0: 4fda939d     	fmul.2d	v29, v28, v26[0]
    25b4: 4e7dd4e7     	fadd.2d	v7, v7, v29
    25b8: 4fda9b9c     	fmul.2d	v28, v28, v26[1]
    25bc: 4e7cd4c6     	fadd.2d	v6, v6, v28
    25c0: 4fdb933c     	fmul.2d	v28, v25, v27[0]
    25c4: 4e7cd4a5     	fadd.2d	v5, v5, v28
    25c8: 4fdb9b3b     	fmul.2d	v27, v25, v27[1]
    25cc: 4e7bd484     	fadd.2d	v4, v4, v27
    25d0: 4fda933b     	fmul.2d	v27, v25, v26[0]
    25d4: 4e7bd463     	fadd.2d	v3, v3, v27
    25d8: 4fda9b39     	fmul.2d	v25, v25, v26[1]
    25dc: 4e79d442     	fadd.2d	v2, v2, v25
    25e0: 6e72dc1a     	fmul.2d	v26, v0, v18
    25e4: d37beada     	lsl	x26, x22, #5
    25e8: 3cba6a7a     	str	q26, [x19, x26]
    25ec: 6e71dc1b     	fmul.2d	v27, v0, v17
    25f0: 91008260     	add	x0, x19, #32
    25f4: 3cba681b     	str	q27, [x0, x26]
    25f8: 6e67dc1c     	fmul.2d	v28, v0, v7
    25fc: 91010260     	add	x0, x19, #64
    2600: 3cba681c     	str	q28, [x0, x26]
    2604: 6e66dc1d     	fmul.2d	v29, v0, v6
    2608: 91018260     	add	x0, x19, #96
    260c: 3cba681d     	str	q29, [x0, x26]
    2610: 6e65dc1e     	fmul.2d	v30, v0, v5
    2614: 91004260     	add	x0, x19, #16
    2618: 3cba681e     	str	q30, [x0, x26]
    261c: 6e64dc1f     	fmul.2d	v31, v0, v4
    2620: 9100c260     	add	x0, x19, #48
    2624: 3cba681f     	str	q31, [x0, x26]
    2628: 6e63dc03     	fmul.2d	v3, v0, v3
    262c: 91014260     	add	x0, x19, #80
    2630: 3cba6803     	str	q3, [x0, x26]
    2634: 6e62dc02     	fmul.2d	v2, v0, v2
    2638: 9101c260     	add	x0, x19, #112
    263c: 3cba6802     	str	q2, [x0, x26]
    2640: 910012d6     	add	x22, x22, #4
    2644: eb1502df     	cmp	x22, x21
    2648: 54fff183     	b.lo	0x2478 <_mech_compact_f64_products+0x8f8>
    264c: 36081426     	tbz	w6, #1, 0x28d0 <_mech_compact_f64_products+0xd50>
    2650: 927ff8f7     	and	x23, x7, #0xfffffffffffffffe
    2654: 8b150c76     	add	x22, x3, x21, lsl #3
    2658: b40001d7     	cbz	x23, 0x2690 <_mech_compact_f64_products+0xb10>
    265c: 4eb01e02     	mov.16b	v2, v16
    2660: 4eb01e03     	mov.16b	v3, v16
    2664: 4eb01e04     	mov.16b	v4, v16
    2668: 4eb01e05     	mov.16b	v5, v16
    266c: 4eb01e06     	mov.16b	v6, v16
    2670: 4eb01e07     	mov.16b	v7, v16
    2674: 4eb01e11     	mov.16b	v17, v16
    2678: 4eb01e12     	mov.16b	v18, v16
    267c: 4eb01e13     	mov.16b	v19, v16
    2680: 4eb01e14     	mov.16b	v20, v16
    2684: 4eb01e15     	mov.16b	v21, v16
    2688: 4eb01e16     	mov.16b	v22, v16
    268c: 1400000e     	b	0x26c4 <_mech_compact_f64_products+0xb44>
    2690: 4eb01e02     	mov.16b	v2, v16
    2694: 4eb01e03     	mov.16b	v3, v16
    2698: 4eb01e04     	mov.16b	v4, v16
    269c: 4eb01e05     	mov.16b	v5, v16
    26a0: 4eb01e06     	mov.16b	v6, v16
    26a4: 4eb01e07     	mov.16b	v7, v16
    26a8: 4eb01e11     	mov.16b	v17, v16
    26ac: 4eb01e12     	mov.16b	v18, v16
    26b0: 4eb01e13     	mov.16b	v19, v16
    26b4: 4eb01e14     	mov.16b	v20, v16
    26b8: 4eb01e15     	mov.16b	v21, v16
    26bc: 4eb01e16     	mov.16b	v22, v16
    26c0: 14000042     	b	0x27c8 <_mech_compact_f64_products+0xc48>
    26c4: 3dc00298     	ldr	q24, [x20]
    26c8: 3dc00697     	ldr	q23, [x20, #16]
    26cc: 3dc002df     	ldr	q31, [x22]
    26d0: 3dc006dd     	ldr	q29, [x22, #16]
    26d4: 3dc00ad9     	ldr	q25, [x22, #32]
    26d8: 3dc00a9b     	ldr	q27, [x20, #32]
    26dc: 3dc00e9a     	ldr	q26, [x20, #48]
    26e0: 8b060ec0     	add	x0, x22, x6, lsl #3
    26e4: 3ced6ac8     	ldr	q8, [x22, x13]
    26e8: 910042d8     	add	x24, x22, #16
    26ec: 3ced6b1e     	ldr	q30, [x24, x13]
    26f0: 910082d6     	add	x22, x22, #32
    26f4: 3ced6adc     	ldr	q28, [x22, x13]
    26f8: d1000af7     	sub	x23, x23, #2
    26fc: 91010294     	add	x20, x20, #64
    2700: 8b060c16     	add	x22, x0, x6, lsl #3
    2704: 4fdf9309     	fmul.2d	v9, v24, v31[0]
    2708: 4e69d6d6     	fadd.2d	v22, v22, v9
    270c: 4fc89369     	fmul.2d	v9, v27, v8[0]
    2710: 4e69d6d6     	fadd.2d	v22, v22, v9
    2714: 4fdf92e9     	fmul.2d	v9, v23, v31[0]
    2718: 4e69d4e7     	fadd.2d	v7, v7, v9
    271c: 4fc89349     	fmul.2d	v9, v26, v8[0]
    2720: 4e69d4e7     	fadd.2d	v7, v7, v9
    2724: 4fdf9b09     	fmul.2d	v9, v24, v31[1]
    2728: 4e69d6b5     	fadd.2d	v21, v21, v9
    272c: 4fc89b69     	fmul.2d	v9, v27, v8[1]
    2730: 4e69d6b5     	fadd.2d	v21, v21, v9
    2734: 4fdf9aff     	fmul.2d	v31, v23, v31[1]
    2738: 4e7fd4c6     	fadd.2d	v6, v6, v31
    273c: 4fc89b5f     	fmul.2d	v31, v26, v8[1]
    2740: 4e7fd4c6     	fadd.2d	v6, v6, v31
    2744: 4fdd931f     	fmul.2d	v31, v24, v29[0]
    2748: 4e7fd694     	fadd.2d	v20, v20, v31
    274c: 4fde937f     	fmul.2d	v31, v27, v30[0]
    2750: 4e7fd694     	fadd.2d	v20, v20, v31
    2754: 4fdd92ff     	fmul.2d	v31, v23, v29[0]
    2758: 4e7fd4a5     	fadd.2d	v5, v5, v31
    275c: 4fde935f     	fmul.2d	v31, v26, v30[0]
    2760: 4e7fd4a5     	fadd.2d	v5, v5, v31
    2764: 4fdd9b1f     	fmul.2d	v31, v24, v29[1]
    2768: 4e7fd673     	fadd.2d	v19, v19, v31
    276c: 4fde9b7f     	fmul.2d	v31, v27, v30[1]
    2770: 4e7fd673     	fadd.2d	v19, v19, v31
    2774: 4fdd9afd     	fmul.2d	v29, v23, v29[1]
    2778: 4e7dd484     	fadd.2d	v4, v4, v29
    277c: 4fde9b5d     	fmul.2d	v29, v26, v30[1]
    2780: 4e7dd484     	fadd.2d	v4, v4, v29
    2784: 4fd9931d     	fmul.2d	v29, v24, v25[0]
    2788: 4e7dd652     	fadd.2d	v18, v18, v29
    278c: 4fdc937d     	fmul.2d	v29, v27, v28[0]
    2790: 4e7dd652     	fadd.2d	v18, v18, v29
    2794: 4fd992fd     	fmul.2d	v29, v23, v25[0]
    2798: 4e7dd463     	fadd.2d	v3, v3, v29
    279c: 4fdc935d     	fmul.2d	v29, v26, v28[0]
    27a0: 4e7dd463     	fadd.2d	v3, v3, v29
    27a4: 4fd99b18     	fmul.2d	v24, v24, v25[1]
    27a8: 4e78d631     	fadd.2d	v17, v17, v24
    27ac: 4fdc9b78     	fmul.2d	v24, v27, v28[1]
    27b0: 4e78d631     	fadd.2d	v17, v17, v24
    27b4: 4fd99af7     	fmul.2d	v23, v23, v25[1]
    27b8: 4e77d442     	fadd.2d	v2, v2, v23
    27bc: 4fdc9b57     	fmul.2d	v23, v26, v28[1]
    27c0: 4e77d442     	fadd.2d	v2, v2, v23
    27c4: b5fff817     	cbnz	x23, 0x26c4 <_mech_compact_f64_products+0xb44>
    27c8: 360003c7     	tbz	w7, #0, 0x2840 <_mech_compact_f64_products+0xcc0>
    27cc: 3dc0029b     	ldr	q27, [x20]
    27d0: 3dc00697     	ldr	q23, [x20, #16]
    27d4: 3dc002da     	ldr	q26, [x22]
    27d8: 3dc006d9     	ldr	q25, [x22, #16]
    27dc: 3dc00ad8     	ldr	q24, [x22, #32]
    27e0: 4fda937c     	fmul.2d	v28, v27, v26[0]
    27e4: 4e7cd6d6     	fadd.2d	v22, v22, v28
    27e8: 4fda9b7c     	fmul.2d	v28, v27, v26[1]
    27ec: 4e7cd6b5     	fadd.2d	v21, v21, v28
    27f0: 4fd9937c     	fmul.2d	v28, v27, v25[0]
    27f4: 4e7cd694     	fadd.2d	v20, v20, v28
    27f8: 4fd99b7c     	fmul.2d	v28, v27, v25[1]
    27fc: 4e7cd673     	fadd.2d	v19, v19, v28
    2800: 4fd8937c     	fmul.2d	v28, v27, v24[0]
    2804: 4e7cd652     	fadd.2d	v18, v18, v28
    2808: 4fd89b7b     	fmul.2d	v27, v27, v24[1]
    280c: 4e7bd631     	fadd.2d	v17, v17, v27
    2810: 4fda92fb     	fmul.2d	v27, v23, v26[0]
    2814: 4e7bd4e7     	fadd.2d	v7, v7, v27
    2818: 4fda9afa     	fmul.2d	v26, v23, v26[1]
    281c: 4e7ad4c6     	fadd.2d	v6, v6, v26
    2820: 4fd992fa     	fmul.2d	v26, v23, v25[0]
    2824: 4e7ad4a5     	fadd.2d	v5, v5, v26
    2828: 4fd99af9     	fmul.2d	v25, v23, v25[1]
    282c: 4e79d484     	fadd.2d	v4, v4, v25
    2830: 4fd892f9     	fmul.2d	v25, v23, v24[0]
    2834: 4e79d463     	fadd.2d	v3, v3, v25
    2838: 4fd89af7     	fmul.2d	v23, v23, v24[1]
    283c: 4e77d442     	fadd.2d	v2, v2, v23
    2840: 6e76dc16     	fmul.2d	v22, v0, v22
    2844: d37beab4     	lsl	x20, x21, #5
    2848: 3cb46a76     	str	q22, [x19, x20]
    284c: 6e75dc15     	fmul.2d	v21, v0, v21
    2850: 91008260     	add	x0, x19, #32
    2854: 3cb46815     	str	q21, [x0, x20]
    2858: 6e74dc14     	fmul.2d	v20, v0, v20
    285c: 91010260     	add	x0, x19, #64
    2860: 3cb46814     	str	q20, [x0, x20]
    2864: 6e73dc13     	fmul.2d	v19, v0, v19
    2868: 91018260     	add	x0, x19, #96
    286c: 3cb46813     	str	q19, [x0, x20]
    2870: 6e72dc12     	fmul.2d	v18, v0, v18
    2874: 91020260     	add	x0, x19, #128
    2878: 3cb46812     	str	q18, [x0, x20]
    287c: 6e71dc11     	fmul.2d	v17, v0, v17
    2880: 91028260     	add	x0, x19, #160
    2884: 3cb46811     	str	q17, [x0, x20]
    2888: 6e67dc07     	fmul.2d	v7, v0, v7
    288c: 91004260     	add	x0, x19, #16
    2890: 3cb46807     	str	q7, [x0, x20]
    2894: 6e66dc06     	fmul.2d	v6, v0, v6
    2898: 9100c260     	add	x0, x19, #48
    289c: 3cb46806     	str	q6, [x0, x20]
    28a0: 6e65dc05     	fmul.2d	v5, v0, v5
    28a4: 91014260     	add	x0, x19, #80
    28a8: 3cb46805     	str	q5, [x0, x20]
    28ac: 6e64dc04     	fmul.2d	v4, v0, v4
    28b0: 9101c260     	add	x0, x19, #112
    28b4: 3cb46804     	str	q4, [x0, x20]
    28b8: 6e63dc03     	fmul.2d	v3, v0, v3
    28bc: 91024260     	add	x0, x19, #144
    28c0: 3cb46803     	str	q3, [x0, x20]
    28c4: 6e62dc02     	fmul.2d	v2, v0, v2
    28c8: 9102c260     	add	x0, x19, #176
    28cc: 3cb46802     	str	q2, [x0, x20]
    28d0: d2800017     	mov	x23, #0
    28d4: 9b087d40     	mul	x0, x10, x8
    28d8: 8b000cb4     	add	x20, x5, x0, lsl #3
    28dc: 8b000c36     	add	x22, x1, x0, lsl #3
    28e0: 927ef500     	and	x0, x8, #0xfffffffffffffffc
    28e4: 927f0115     	and	x21, x8, #0x2
    28e8: cb150415     	sub	x21, x0, x21, lsl #1
    28ec: 927ff93a     	and	x26, x9, #0xfffffffffffffffe
    28f0: d37df2f8     	lsl	x24, x23, #3
    28f4: 8b170c99     	add	x25, x4, x23, lsl #3
    28f8: b400017a     	cbz	x26, 0x2924 <_mech_compact_f64_products+0xda4>
    28fc: aa1303fb     	mov	x27, x19
    2900: 4eb01e02     	mov.16b	v2, v16
    2904: 4eb01e03     	mov.16b	v3, v16
    2908: 4eb01e04     	mov.16b	v4, v16
    290c: 4eb01e05     	mov.16b	v5, v16
    2910: 4eb01e06     	mov.16b	v6, v16
    2914: 4eb01e07     	mov.16b	v7, v16
    2918: 4eb01e11     	mov.16b	v17, v16
    291c: 4eb01e12     	mov.16b	v18, v16
    2920: 1400000b     	b	0x294c <_mech_compact_f64_products+0xdcc>
    2924: aa1303fb     	mov	x27, x19
    2928: 4eb01e02     	mov.16b	v2, v16
    292c: 4eb01e03     	mov.16b	v3, v16
    2930: 4eb01e04     	mov.16b	v4, v16
    2934: 4eb01e05     	mov.16b	v5, v16
    2938: 4eb01e06     	mov.16b	v6, v16
    293c: 4eb01e07     	mov.16b	v7, v16
    2940: 4eb01e11     	mov.16b	v17, v16
    2944: 4eb01e12     	mov.16b	v18, v16
    2948: 1400002f     	b	0x2a04 <_mech_compact_f64_products+0xe84>
    294c: 3dc00376     	ldr	q22, [x27]
    2950: 3dc00773     	ldr	q19, [x27, #16]
    2954: 3dc00339     	ldr	q25, [x25]
    2958: 3dc00734     	ldr	q20, [x25, #16]
    295c: 3dc00b77     	ldr	q23, [x27, #32]
    2960: 3dc00f75     	ldr	q21, [x27, #48]
    2964: 8b080f20     	add	x0, x25, x8, lsl #3
    2968: 3cee6b3a     	ldr	q26, [x25, x14]
    296c: 91004339     	add	x25, x25, #16
    2970: 3cee6b38     	ldr	q24, [x25, x14]
    2974: d1000b5a     	sub	x26, x26, #2
    2978: 9101037b     	add	x27, x27, #64
    297c: 8b080c19     	add	x25, x0, x8, lsl #3
    2980: 4fd992db     	fmul.2d	v27, v22, v25[0]
    2984: 4e7bd652     	fadd.2d	v18, v18, v27
    2988: 4fda92fb     	fmul.2d	v27, v23, v26[0]
    298c: 4e7bd652     	fadd.2d	v18, v18, v27
    2990: 4fd9927b     	fmul.2d	v27, v19, v25[0]
    2994: 4e7bd4a5     	fadd.2d	v5, v5, v27
    2998: 4fda92bb     	fmul.2d	v27, v21, v26[0]
    299c: 4e7bd4a5     	fadd.2d	v5, v5, v27
    29a0: 4fd99adb     	fmul.2d	v27, v22, v25[1]
    29a4: 4e7bd631     	fadd.2d	v17, v17, v27
    29a8: 4fda9afb     	fmul.2d	v27, v23, v26[1]
    29ac: 4e7bd631     	fadd.2d	v17, v17, v27
    29b0: 4fd99a79     	fmul.2d	v25, v19, v25[1]
    29b4: 4e79d484     	fadd.2d	v4, v4, v25
    29b8: 4fda9ab9     	fmul.2d	v25, v21, v26[1]
    29bc: 4e79d484     	fadd.2d	v4, v4, v25
    29c0: 4fd492d9     	fmul.2d	v25, v22, v20[0]
    29c4: 4e79d4e7     	fadd.2d	v7, v7, v25
    29c8: 4fd892f9     	fmul.2d	v25, v23, v24[0]
    29cc: 4e79d4e7     	fadd.2d	v7, v7, v25
    29d0: 4fd49279     	fmul.2d	v25, v19, v20[0]
    29d4: 4e79d463     	fadd.2d	v3, v3, v25
    29d8: 4fd892b9     	fmul.2d	v25, v21, v24[0]
    29dc: 4e79d463     	fadd.2d	v3, v3, v25
    29e0: 4fd49ad6     	fmul.2d	v22, v22, v20[1]
    29e4: 4e76d4c6     	fadd.2d	v6, v6, v22
    29e8: 4fd89af6     	fmul.2d	v22, v23, v24[1]
    29ec: 4e76d4c6     	fadd.2d	v6, v6, v22
    29f0: 4fd49a73     	fmul.2d	v19, v19, v20[1]
    29f4: 4e73d442     	fadd.2d	v2, v2, v19
    29f8: 4fd89ab3     	fmul.2d	v19, v21, v24[1]
    29fc: 4e73d442     	fadd.2d	v2, v2, v19
    2a00: b5fffa7a     	cbnz	x26, 0x294c <_mech_compact_f64_products+0xdcc>
    2a04: 360002a9     	tbz	w9, #0, 0x2a58 <_mech_compact_f64_products+0xed8>
    2a08: 3dc00376     	ldr	q22, [x27]
    2a0c: 3dc00773     	ldr	q19, [x27, #16]
    2a10: 3dc00335     	ldr	q21, [x25]
    2a14: 3dc00734     	ldr	q20, [x25, #16]
    2a18: 4fd592d7     	fmul.2d	v23, v22, v21[0]
    2a1c: 4e77d652     	fadd.2d	v18, v18, v23
    2a20: 4fd59ad7     	fmul.2d	v23, v22, v21[1]
    2a24: 4e77d631     	fadd.2d	v17, v17, v23
    2a28: 4fd492d7     	fmul.2d	v23, v22, v20[0]
    2a2c: 4e77d4e7     	fadd.2d	v7, v7, v23
    2a30: 4fd49ad6     	fmul.2d	v22, v22, v20[1]
    2a34: 4e76d4c6     	fadd.2d	v6, v6, v22
    2a38: 4fd59276     	fmul.2d	v22, v19, v21[0]
    2a3c: 4e76d4a5     	fadd.2d	v5, v5, v22
    2a40: 4fd59a75     	fmul.2d	v21, v19, v21[1]
    2a44: 4e75d484     	fadd.2d	v4, v4, v21
    2a48: 4fd49275     	fmul.2d	v21, v19, v20[0]
    2a4c: 4e75d463     	fadd.2d	v3, v3, v21
    2a50: 4fd49a73     	fmul.2d	v19, v19, v20[1]
    2a54: 4e73d442     	fadd.2d	v2, v2, v19
    2a58: d37df2e0     	lsl	x0, x23, #3
    2a5c: 3ce06a94     	ldr	q20, [x20, x0]
    2a60: 8b170100     	add	x0, x8, x23
    2a64: d37df000     	lsl	x0, x0, #3
    2a68: 3ce06a93     	ldr	q19, [x20, x0]
    2a6c: 4ed11a55     	uzp1.2d	v21, v18, v17
    2a70: 6e74dc34     	fmul.2d	v20, v1, v20
    2a74: 4e74d6b4     	fadd.2d	v20, v21, v20
    2a78: 8b170edb     	add	x27, x22, x23, lsl #3
    2a7c: 3cb86ad4     	str	q20, [x22, x24]
    2a80: 4ed15a51     	uzp2.2d	v17, v18, v17
    2a84: 6e73dc32     	fmul.2d	v18, v1, v19
    2a88: 4e72d631     	fadd.2d	v17, v17, v18
    2a8c: 8b080f79     	add	x25, x27, x8, lsl #3
    2a90: 3cae6b71     	str	q17, [x27, x14]
    2a94: 91000afa     	add	x26, x23, #2
    2a98: d37df340     	lsl	x0, x26, #3
    2a9c: 3ce06a92     	ldr	q18, [x20, x0]
    2aa0: 8b1a0100     	add	x0, x8, x26
    2aa4: d37df000     	lsl	x0, x0, #3
    2aa8: 3ce06a91     	ldr	q17, [x20, x0]
    2aac: 4ec618f3     	uzp1.2d	v19, v7, v6
    2ab0: 6e72dc32     	fmul.2d	v18, v1, v18
    2ab4: 4e72d672     	fadd.2d	v18, v19, v18
    2ab8: 910042c0     	add	x0, x22, #16
    2abc: 3cb86812     	str	q18, [x0, x24]
    2ac0: 4ec658f2     	uzp2.2d	v18, v7, v6
    2ac4: 6e71dc31     	fmul.2d	v17, v1, v17
    2ac8: 4e71d651     	fadd.2d	v17, v18, v17
    2acc: 91004360     	add	x0, x27, #16
    2ad0: 3cae6811     	str	q17, [x0, x14]
    2ad4: 8b1701e0     	add	x0, x15, x23
    2ad8: d37df000     	lsl	x0, x0, #3
    2adc: 3ce06a92     	ldr	q18, [x20, x0]
    2ae0: 9b0c5d00     	madd	x0, x8, x12, x23
    2ae4: d37df000     	lsl	x0, x0, #3
    2ae8: 3ce06a91     	ldr	q17, [x20, x0]
    2aec: 4ec418b3     	uzp1.2d	v19, v5, v4
    2af0: 6e72dc32     	fmul.2d	v18, v1, v18
    2af4: 4e72d672     	fadd.2d	v18, v19, v18
    2af8: 8b080f38     	add	x24, x25, x8, lsl #3
    2afc: 3cae6b32     	str	q18, [x25, x14]
    2b00: 4ec458b2     	uzp2.2d	v18, v5, v4
    2b04: 6e71dc31     	fmul.2d	v17, v1, v17
    2b08: 4e71d651     	fadd.2d	v17, v18, v17
    2b0c: 3cae6b11     	str	q17, [x24, x14]
    2b10: 8b1a01e0     	add	x0, x15, x26
    2b14: d37df000     	lsl	x0, x0, #3
    2b18: 3ce06a92     	ldr	q18, [x20, x0]
    2b1c: 9b0c6900     	madd	x0, x8, x12, x26
    2b20: d37df000     	lsl	x0, x0, #3
    2b24: 3ce06a91     	ldr	q17, [x20, x0]
    2b28: 4ec21873     	uzp1.2d	v19, v3, v2
    2b2c: 6e72dc32     	fmul.2d	v18, v1, v18
    2b30: 4e72d672     	fadd.2d	v18, v19, v18
    2b34: 91004320     	add	x0, x25, #16
    2b38: 3cae6812     	str	q18, [x0, x14]
    2b3c: 4ec25872     	uzp2.2d	v18, v3, v2
    2b40: 6e71dc31     	fmul.2d	v17, v1, v17
    2b44: 4e71d651     	fadd.2d	v17, v18, v17
    2b48: 91004300     	add	x0, x24, #16
    2b4c: 3cae6811     	str	q17, [x0, x14]
    2b50: 910012f7     	add	x23, x23, #4
    2b54: eb1502ff     	cmp	x23, x21
    2b58: 54ffeca3     	b.lo	0x28ec <_mech_compact_f64_products+0xd6c>
    2b5c: 36081b48     	tbz	w8, #1, 0x2ec4 <_mech_compact_f64_products+0x1344>
    2b60: 927ff939     	and	x25, x9, #0xfffffffffffffffe
    2b64: d37df2b7     	lsl	x23, x21, #3
    2b68: 8b150c98     	add	x24, x4, x21, lsl #3
    2b6c: b40001b9     	cbz	x25, 0x2ba0 <_mech_compact_f64_products+0x1020>
    2b70: 4eb01e02     	mov.16b	v2, v16
    2b74: 4eb01e03     	mov.16b	v3, v16
    2b78: 4eb01e04     	mov.16b	v4, v16
    2b7c: 4eb01e05     	mov.16b	v5, v16
    2b80: 4eb01e06     	mov.16b	v6, v16
    2b84: 4eb01e07     	mov.16b	v7, v16
    2b88: 4eb01e11     	mov.16b	v17, v16
    2b8c: 4eb01e12     	mov.16b	v18, v16
    2b90: 4eb01e13     	mov.16b	v19, v16
    2b94: 4eb01e14     	mov.16b	v20, v16
    2b98: 4eb01e15     	mov.16b	v21, v16
    2b9c: 1400000d     	b	0x2bd0 <_mech_compact_f64_products+0x1050>
    2ba0: 4eb01e02     	mov.16b	v2, v16
    2ba4: 4eb01e03     	mov.16b	v3, v16
    2ba8: 4eb01e04     	mov.16b	v4, v16
    2bac: 4eb01e05     	mov.16b	v5, v16
    2bb0: 4eb01e06     	mov.16b	v6, v16
    2bb4: 4eb01e07     	mov.16b	v7, v16
    2bb8: 4eb01e11     	mov.16b	v17, v16
    2bbc: 4eb01e12     	mov.16b	v18, v16
    2bc0: 4eb01e13     	mov.16b	v19, v16
    2bc4: 4eb01e14     	mov.16b	v20, v16
    2bc8: 4eb01e15     	mov.16b	v21, v16
    2bcc: 14000042     	b	0x2cd4 <_mech_compact_f64_products+0x1154>
    2bd0: 3dc00279     	ldr	q25, [x19]
    2bd4: 3dc00678     	ldr	q24, [x19, #16]
    2bd8: 3dc00316     	ldr	q22, [x24]
    2bdc: 3dc0071e     	ldr	q30, [x24, #16]
    2be0: 3dc00b1a     	ldr	q26, [x24, #32]
    2be4: 3dc00a7c     	ldr	q28, [x19, #32]
    2be8: 3dc00e7b     	ldr	q27, [x19, #48]
    2bec: 8b080f00     	add	x0, x24, x8, lsl #3
    2bf0: 3cee6b17     	ldr	q23, [x24, x14]
    2bf4: 9100431a     	add	x26, x24, #16
    2bf8: 3cee6b5f     	ldr	q31, [x26, x14]
    2bfc: 91008318     	add	x24, x24, #32
    2c00: 3cee6b1d     	ldr	q29, [x24, x14]
    2c04: d1000b39     	sub	x25, x25, #2
    2c08: 91010273     	add	x19, x19, #64
    2c0c: 8b080c18     	add	x24, x0, x8, lsl #3
    2c10: 4fd69328     	fmul.2d	v8, v25, v22[0]
    2c14: 4e68d610     	fadd.2d	v16, v16, v8
    2c18: 4fd79388     	fmul.2d	v8, v28, v23[0]
    2c1c: 4e68d610     	fadd.2d	v16, v16, v8
    2c20: 4fd69308     	fmul.2d	v8, v24, v22[0]
    2c24: 4e68d4e7     	fadd.2d	v7, v7, v8
    2c28: 4fd79368     	fmul.2d	v8, v27, v23[0]
    2c2c: 4e68d4e7     	fadd.2d	v7, v7, v8
    2c30: 4fd69b28     	fmul.2d	v8, v25, v22[1]
    2c34: 4e68d6b5     	fadd.2d	v21, v21, v8
    2c38: 4fd79b88     	fmul.2d	v8, v28, v23[1]
    2c3c: 4e68d6b5     	fadd.2d	v21, v21, v8
    2c40: 4fd69b16     	fmul.2d	v22, v24, v22[1]
    2c44: 4e76d4c6     	fadd.2d	v6, v6, v22
    2c48: 4fd79b76     	fmul.2d	v22, v27, v23[1]
    2c4c: 4e76d4c6     	fadd.2d	v6, v6, v22
    2c50: 4fde9336     	fmul.2d	v22, v25, v30[0]
    2c54: 4e76d694     	fadd.2d	v20, v20, v22
    2c58: 4fdf9396     	fmul.2d	v22, v28, v31[0]
    2c5c: 4e76d694     	fadd.2d	v20, v20, v22
    2c60: 4fde9316     	fmul.2d	v22, v24, v30[0]
    2c64: 4e76d4a5     	fadd.2d	v5, v5, v22
    2c68: 4fdf9376     	fmul.2d	v22, v27, v31[0]
    2c6c: 4e76d4a5     	fadd.2d	v5, v5, v22
    2c70: 4fde9b36     	fmul.2d	v22, v25, v30[1]
    2c74: 4e76d673     	fadd.2d	v19, v19, v22
    2c78: 4fdf9b96     	fmul.2d	v22, v28, v31[1]
    2c7c: 4e76d673     	fadd.2d	v19, v19, v22
    2c80: 4fde9b1e     	fmul.2d	v30, v24, v30[1]
    2c84: 4e7ed49e     	fadd.2d	v30, v4, v30
    2c88: 4fdf9b7f     	fmul.2d	v31, v27, v31[1]
    2c8c: 4e7fd7c4     	fadd.2d	v4, v30, v31
    2c90: 4fda933e     	fmul.2d	v30, v25, v26[0]
    2c94: 4e7ed65e     	fadd.2d	v30, v18, v30
    2c98: 4fdd939f     	fmul.2d	v31, v28, v29[0]
    2c9c: 4e7fd7d2     	fadd.2d	v18, v30, v31
    2ca0: 4fda931e     	fmul.2d	v30, v24, v26[0]
    2ca4: 4e7ed47e     	fadd.2d	v30, v3, v30
    2ca8: 4fdd937f     	fmul.2d	v31, v27, v29[0]
    2cac: 4e7fd7c3     	fadd.2d	v3, v30, v31
    2cb0: 4fda9b39     	fmul.2d	v25, v25, v26[1]
    2cb4: 4e79d639     	fadd.2d	v25, v17, v25
    2cb8: 4fdd9b9c     	fmul.2d	v28, v28, v29[1]
    2cbc: 4e7cd731     	fadd.2d	v17, v25, v28
    2cc0: 4fda9b18     	fmul.2d	v24, v24, v26[1]
    2cc4: 4e78d458     	fadd.2d	v24, v2, v24
    2cc8: 4fdd9b79     	fmul.2d	v25, v27, v29[1]
    2ccc: 4e79d702     	fadd.2d	v2, v24, v25
    2cd0: b5fff819     	cbnz	x25, 0x2bd0 <_mech_compact_f64_products+0x1050>
    2cd4: 360003c9     	tbz	w9, #0, 0x2d4c <_mech_compact_f64_products+0x11cc>
    2cd8: 3dc00277     	ldr	q23, [x19]
    2cdc: 3dc0067d     	ldr	q29, [x19, #16]
    2ce0: 3dc00316     	ldr	q22, [x24]
    2ce4: 3dc0071f     	ldr	q31, [x24, #16]
    2ce8: 3dc00b1e     	ldr	q30, [x24, #32]
    2cec: 4fd692f8     	fmul.2d	v24, v23, v22[0]
    2cf0: 4e78d610     	fadd.2d	v16, v16, v24
    2cf4: 4fd69af8     	fmul.2d	v24, v23, v22[1]
    2cf8: 4e78d6b5     	fadd.2d	v21, v21, v24
    2cfc: 4fdf92f8     	fmul.2d	v24, v23, v31[0]
    2d00: 4e78d694     	fadd.2d	v20, v20, v24
    2d04: 4fdf9af8     	fmul.2d	v24, v23, v31[1]
    2d08: 4e78d673     	fadd.2d	v19, v19, v24
    2d0c: 4fde92f8     	fmul.2d	v24, v23, v30[0]
    2d10: 4e78d652     	fadd.2d	v18, v18, v24
    2d14: 4fde9af7     	fmul.2d	v23, v23, v30[1]
    2d18: 4e77d631     	fadd.2d	v17, v17, v23
    2d1c: 4fd693b7     	fmul.2d	v23, v29, v22[0]
    2d20: 4e77d4e7     	fadd.2d	v7, v7, v23
    2d24: 4fd69bb6     	fmul.2d	v22, v29, v22[1]
    2d28: 4e76d4c6     	fadd.2d	v6, v6, v22
    2d2c: 4fdf93b6     	fmul.2d	v22, v29, v31[0]
    2d30: 4e76d4a5     	fadd.2d	v5, v5, v22
    2d34: 4fdf9bbf     	fmul.2d	v31, v29, v31[1]
    2d38: 4e7fd484     	fadd.2d	v4, v4, v31
    2d3c: 4fde93bf     	fmul.2d	v31, v29, v30[0]
    2d40: 4e7fd463     	fadd.2d	v3, v3, v31
    2d44: 4fde9bbd     	fmul.2d	v29, v29, v30[1]
    2d48: 4e7dd442     	fadd.2d	v2, v2, v29
    2d4c: d37df2a0     	lsl	x0, x21, #3
    2d50: 3ce06a9f     	ldr	q31, [x20, x0]
    2d54: 8b150100     	add	x0, x8, x21
    2d58: d37df000     	lsl	x0, x0, #3
    2d5c: 3ce06a9e     	ldr	q30, [x20, x0]
    2d60: 4ed51a16     	uzp1.2d	v22, v16, v21
    2d64: 6e7fdc3f     	fmul.2d	v31, v1, v31
    2d68: 4e7fd6df     	fadd.2d	v31, v22, v31
    2d6c: 8b150eda     	add	x26, x22, x21, lsl #3
    2d70: 3cb76adf     	str	q31, [x22, x23]
    2d74: 4ed55a1f     	uzp2.2d	v31, v16, v21
    2d78: 6e7edc30     	fmul.2d	v16, v1, v30
    2d7c: 4e70d7ff     	fadd.2d	v31, v31, v16
    2d80: 8b080f53     	add	x19, x26, x8, lsl #3
    2d84: 3cae6b5f     	str	q31, [x26, x14]
    2d88: 91000ab8     	add	x24, x21, #2
    2d8c: d37df300     	lsl	x0, x24, #3
    2d90: 3ce06a95     	ldr	q21, [x20, x0]
    2d94: 8b180100     	add	x0, x8, x24
    2d98: d37df000     	lsl	x0, x0, #3
    2d9c: 3ce06a90     	ldr	q16, [x20, x0]
    2da0: 4ed31a96     	uzp1.2d	v22, v20, v19
    2da4: 6e75dc35     	fmul.2d	v21, v1, v21
    2da8: 4e75d6d5     	fadd.2d	v21, v22, v21
    2dac: 910042c0     	add	x0, x22, #16
    2db0: 3cb76815     	str	q21, [x0, x23]
    2db4: 4ed35a93     	uzp2.2d	v19, v20, v19
    2db8: 6e70dc30     	fmul.2d	v16, v1, v16
    2dbc: 4e70d670     	fadd.2d	v16, v19, v16
    2dc0: 91004340     	add	x0, x26, #16
    2dc4: 3cae6810     	str	q16, [x0, x14]
    2dc8: 910012b9     	add	x25, x21, #4
    2dcc: d37df320     	lsl	x0, x25, #3
    2dd0: 3ce06a93     	ldr	q19, [x20, x0]
    2dd4: 8b190100     	add	x0, x8, x25
    2dd8: d37df000     	lsl	x0, x0, #3
    2ddc: 3ce06a90     	ldr	q16, [x20, x0]
    2de0: 4ed11a54     	uzp1.2d	v20, v18, v17
    2de4: 6e73dc33     	fmul.2d	v19, v1, v19
    2de8: 4e73d693     	fadd.2d	v19, v20, v19
    2dec: 910082c0     	add	x0, x22, #32
    2df0: 3cb76813     	str	q19, [x0, x23]
    2df4: 4ed15a51     	uzp2.2d	v17, v18, v17
    2df8: 6e70dc30     	fmul.2d	v16, v1, v16
    2dfc: 4e70d630     	fadd.2d	v16, v17, v16
    2e00: 91008340     	add	x0, x26, #32
    2e04: 3cae6810     	str	q16, [x0, x14]
    2e08: 8b1501e0     	add	x0, x15, x21
    2e0c: d37df000     	lsl	x0, x0, #3
    2e10: 3ce06a91     	ldr	q17, [x20, x0]
    2e14: 9b0c5500     	madd	x0, x8, x12, x21
    2e18: d37df000     	lsl	x0, x0, #3
    2e1c: 3ce06a90     	ldr	q16, [x20, x0]
    2e20: 4ec618f2     	uzp1.2d	v18, v7, v6
    2e24: 6e71dc31     	fmul.2d	v17, v1, v17
    2e28: 4e71d651     	fadd.2d	v17, v18, v17
    2e2c: 8b080e75     	add	x21, x19, x8, lsl #3
    2e30: 3cae6a71     	str	q17, [x19, x14]
    2e34: 4ec658e6     	uzp2.2d	v6, v7, v6
    2e38: 6e70dc27     	fmul.2d	v7, v1, v16
    2e3c: 4e67d4c6     	fadd.2d	v6, v6, v7
    2e40: 3cae6aa6     	str	q6, [x21, x14]
    2e44: 8b1801e0     	add	x0, x15, x24
    2e48: d37df000     	lsl	x0, x0, #3
    2e4c: 3ce06a87     	ldr	q7, [x20, x0]
    2e50: 9b0c6100     	madd	x0, x8, x12, x24
    2e54: d37df000     	lsl	x0, x0, #3
    2e58: 3ce06a86     	ldr	q6, [x20, x0]
    2e5c: 4ec418b0     	uzp1.2d	v16, v5, v4
    2e60: 6e67dc27     	fmul.2d	v7, v1, v7
    2e64: 4e67d607     	fadd.2d	v7, v16, v7
    2e68: 91004260     	add	x0, x19, #16
    2e6c: 3cae6807     	str	q7, [x0, x14]
    2e70: 4ec458a4     	uzp2.2d	v4, v5, v4
    2e74: 6e66dc25     	fmul.2d	v5, v1, v6
    2e78: 4e65d484     	fadd.2d	v4, v4, v5
    2e7c: 910042a0     	add	x0, x21, #16
    2e80: 3cae6804     	str	q4, [x0, x14]
    2e84: 8b1901e0     	add	x0, x15, x25
    2e88: d37df000     	lsl	x0, x0, #3
    2e8c: 3ce06a85     	ldr	q5, [x20, x0]
    2e90: 9b0c6500     	madd	x0, x8, x12, x25
    2e94: d37df000     	lsl	x0, x0, #3
    2e98: 3ce06a84     	ldr	q4, [x20, x0]
    2e9c: 4ec21866     	uzp1.2d	v6, v3, v2
    2ea0: 6e65dc25     	fmul.2d	v5, v1, v5
    2ea4: 4e65d4c5     	fadd.2d	v5, v6, v5
    2ea8: 91008260     	add	x0, x19, #32
    2eac: 3cae6805     	str	q5, [x0, x14]
    2eb0: 4ec25862     	uzp2.2d	v2, v3, v2
    2eb4: 6e64dc23     	fmul.2d	v3, v1, v4
    2eb8: 4e63d442     	fadd.2d	v2, v2, v3
    2ebc: 910082a0     	add	x0, x21, #32
    2ec0: 3cae6802     	str	q2, [x0, x14]
    2ec4: 9100114a     	add	x10, x10, #4
    2ec8: eb02015f     	cmp	x10, x2
    2ecc: 54ffa723     	b.lo	0x23b0 <_mech_compact_f64_products+0x830>
    2ed0: 91400bff     	add	sp, sp, #2, lsl #12     ; =8192
    2ed4: 6cc127e8     	ldp	d8, d9, [sp], #16
    2ed8: a8c153f3     	ldp	x19, x20, [sp], #16
    2edc: a8c15bf5     	ldp	x21, x22, [sp], #16
    2ee0: a8c163f7     	ldp	x23, x24, [sp], #16
    2ee4: a8c16bf9     	ldp	x25, x26, [sp], #16
    2ee8: a8c173fb     	ldp	x27, x28, [sp], #16
    2eec: a8c17bfd     	ldp	x29, x30, [sp], #16
    2ef0: d65f0fff     	retab
		...
