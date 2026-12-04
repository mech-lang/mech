
/private/tmp/mech-polybench-optimization/double-row-product-bands/qualified/entry/2mm/original/entry.o:	file format mach-o arm64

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
    1ba4: d2840210     	mov	x16, #8208
    1ba8: cb3063ff     	sub	sp, sp, x16
    1bac: aa0103ef     	mov	x15, x1
    1bb0: f9400001     	ldr	x1, [x0]
    1bb4: f9400403     	ldr	x3, [x0, #8]
    1bb8: f9400804     	ldr	x4, [x0, #16]
    1bbc: f9400c05     	ldr	x5, [x0, #24]
    1bc0: f940100d     	ldr	x13, [x0, #32]
    1bc4: f940140e     	ldr	x14, [x0, #40]
    1bc8: f9401c06     	ldr	x6, [x0, #56]
    1bcc: f9402007     	ldr	x7, [x0, #64]
    1bd0: f9402808     	ldr	x8, [x0, #80]
    1bd4: f9402c09     	ldr	x9, [x0, #88]
    1bd8: f100005f     	cmp	x2, #0
    1bdc: 9a9f07ea     	cset	x10, ne
    1be0: 92400440     	and	x0, x2, #0x3
    1be4: f91003e2     	str	x2, [sp, #8192]
    1be8: f100001f     	cmp	x0, #0
    1bec: 9a9f17e0     	cset	x0, eq
    1bf0: 0a000140     	and	w0, w10, w0
    1bf4: d10004e2     	sub	x2, x7, #1
    1bf8: f100805f     	cmp	x2, #32
    1bfc: 9a9f27e2     	cset	x2, lo
    1c00: 0a020002     	and	w2, w0, w2
    1c04: f10030df     	cmp	x6, #12
    1c08: 9a9f37e0     	cset	x0, hs
    1c0c: f10080df     	cmp	x6, #32
    1c10: 9a9f87eb     	cset	x11, ls
    1c14: 0a0b0000     	and	w0, w0, w11
    1c18: f100311f     	cmp	x8, #12
    1c1c: 9a9f37eb     	cset	x11, hs
    1c20: aa0800cc     	orr	x12, x6, x8
    1c24: 9240018c     	and	x12, x12, #0x1
    1c28: f100019f     	cmp	x12, #0
    1c2c: 9a9f17ec     	cset	x12, eq
    1c30: 0a0c016b     	and	w11, w11, w12
    1c34: 0a0b0000     	and	w0, w0, w11
    1c38: 0a000040     	and	w0, w2, w0
    1c3c: 8b0600e2     	add	x2, x7, x6
    1c40: f104005f     	cmp	x2, #256
    1c44: 9a9f87eb     	cset	x11, ls
    1c48: 0a0b0000     	and	w0, w0, w11
    1c4c: 53001c00     	uxtb	w0, w0
    1c50: b5003c40     	cbnz	x0, 0x23d8 <_mech_compact_f64_products+0x858>
    1c54: f10000df     	cmp	x6, #0
    1c58: 9a9f07e2     	cset	x2, ne
    1c5c: f100011f     	cmp	x8, #0
    1c60: 9a9f07eb     	cset	x11, ne
    1c64: 2a0b004b     	orr	w11, w2, w11
    1c68: 0a0b014a     	and	w10, w10, w11
    1c6c: 53001d4a     	uxtb	w10, w10
    1c70: b400bc6a     	cbz	x10, 0x33fc <_mech_compact_f64_products+0x187c>
    1c74: d280000a     	mov	x10, #0
    1c78: 9e6701c5     	fmov	d5, x14
    1c7c: d37df10b     	lsl	x11, x8, #3
    1c80: 910003ec     	mov	x12, sp
    1c84: 4f00e406     	movi.16b	v6, #0
    1c88: 4e0804a7     	dup.2d	v7, v5[0]
    1c8c: 9e6701b0     	fmov	d16, x13
    1c90: d37df0cd     	lsl	x13, x6, #3
    1c94: 4e080611     	dup.2d	v17, v16[0]
    1c98: f95003e0     	ldr	x0, [sp, #8192]
    1c9c: eb00015f     	cmp	x10, x0
    1ca0: f91003e0     	str	x0, [sp, #8192]
    1ca4: 5400bac2     	b.hs	0x33fc <_mech_compact_f64_products+0x187c>
    1ca8: cb0a000e     	sub	x14, x0, x10
    1cac: f10011df     	cmp	x14, #4
    1cb0: 54001ea2     	b.hs	0x2084 <_mech_compact_f64_products+0x504>
    1cb4: f10009df     	cmp	x14, #2
    1cb8: 54000d42     	b.hs	0x1e60 <_mech_compact_f64_products+0x2e0>
    1cbc: d280000e     	mov	x14, #0
    1cc0: eb0601df     	cmp	x14, x6
    1cc4: 54000763     	b.lo	0x1db0 <_mech_compact_f64_products+0x230>
    1cc8: d280000e     	mov	x14, #0
    1ccc: eb0801df     	cmp	x14, x8
    1cd0: 54000083     	b.lo	0x1ce0 <_mech_compact_f64_products+0x160>
    1cd4: 9100054a     	add	x10, x10, #1
    1cd8: f95003e0     	ldr	x0, [sp, #8192]
    1cdc: 17fffff0     	b	0x1c9c <_mech_compact_f64_products+0x11c>
    1ce0: cb0e0100     	sub	x0, x8, x14
    1ce4: f100081f     	cmp	x0, #2
    1ce8: 54000322     	b.hs	0x1d4c <_mech_compact_f64_products+0x1cc>
    1cec: d2800002     	mov	x2, #0
    1cf0: 0f000400     	movi.2s	v0, #0
    1cf4: eb09005f     	cmp	x2, x9
    1cf8: 54000163     	b.lo	0x1d24 <_mech_compact_f64_products+0x1a4>
    1cfc: 9b087d42     	mul	x2, x10, x8
    1d00: 8b020ca0     	add	x0, x5, x2, lsl #3
    1d04: fc6e7819     	ldr	d25, [x0, x14, lsl #3]
    1d08: 1e7908b9     	fmul	d25, d5, d25
    1d0c: 1e792819     	fadd	d25, d0, d25
    1d10: aa0f03e0     	mov	x0, x15
    1d14: 8b020c02     	add	x2, x0, x2, lsl #3
    1d18: fc2e7859     	str	d25, [x2, x14, lsl #3]
    1d1c: 910005ce     	add	x14, x14, #1
    1d20: 17ffffeb     	b	0x1ccc <_mech_compact_f64_products+0x14c>
    1d24: aa0f03e0     	mov	x0, x15
    1d28: 8b0e0c8f     	add	x15, x4, x14, lsl #3
    1d2c: 9b0b7c5b     	mul	x27, x2, x11
    1d30: fc7b69fb     	ldr	d27, [x15, x27]
    1d34: fc62799c     	ldr	d28, [x12, x2, lsl #3]
    1d38: 91000442     	add	x2, x2, #1
    1d3c: 1e7b0b9b     	fmul	d27, d28, d27
    1d40: 1e7b2800     	fadd	d0, d0, d27
    1d44: aa0003ef     	mov	x15, x0
    1d48: 17ffffeb     	b	0x1cf4 <_mech_compact_f64_products+0x174>
    1d4c: aa0f03e0     	mov	x0, x15
    1d50: d2800002     	mov	x2, #0
    1d54: 4ea61cd4     	mov.16b	v20, v6
    1d58: eb09005f     	cmp	x2, x9
    1d5c: 54000183     	b.lo	0x1d8c <_mech_compact_f64_products+0x20c>
    1d60: 9b087d42     	mul	x2, x10, x8
    1d64: 8b020cb3     	add	x19, x5, x2, lsl #3
    1d68: d37df1cf     	lsl	x15, x14, #3
    1d6c: 3cef6a7f     	ldr	q31, [x19, x15]
    1d70: 6e7fdcff     	fmul.2d	v31, v7, v31
    1d74: 4e7fd69f     	fadd.2d	v31, v20, v31
    1d78: 8b020c02     	add	x2, x0, x2, lsl #3
    1d7c: 3caf685f     	str	q31, [x2, x15]
    1d80: 910009ce     	add	x14, x14, #2
    1d84: aa0003ef     	mov	x15, x0
    1d88: 17ffffd1     	b	0x1ccc <_mech_compact_f64_products+0x14c>
    1d8c: 8b0e0c8f     	add	x15, x4, x14, lsl #3
    1d90: 9b0b7c53     	mul	x19, x2, x11
    1d94: 3cf369e0     	ldr	q0, [x15, x19]
    1d98: 8b020d8f     	add	x15, x12, x2, lsl #3
    1d9c: 91000442     	add	x2, x2, #1
    1da0: 4d40cde1     	ld1r.2d	{ v1 }, [x15]
    1da4: 6e60dc20     	fmul.2d	v0, v1, v0
    1da8: 4e60d694     	fadd.2d	v20, v20, v0
    1dac: 17ffffeb     	b	0x1d58 <_mech_compact_f64_products+0x1d8>
    1db0: aa0f03e0     	mov	x0, x15
    1db4: cb0e00c2     	sub	x2, x6, x14
    1db8: f100085f     	cmp	x2, #2
    1dbc: 54000282     	b.hs	0x1e0c <_mech_compact_f64_products+0x28c>
    1dc0: d2800002     	mov	x2, #0
    1dc4: 0f000400     	movi.2s	v0, #0
    1dc8: eb07005f     	cmp	x2, x7
    1dcc: 540000c3     	b.lo	0x1de4 <_mech_compact_f64_products+0x264>
    1dd0: 1e600a00     	fmul	d0, d16, d0
    1dd4: fc2e7980     	str	d0, [x12, x14, lsl #3]
    1dd8: 910005ce     	add	x14, x14, #1
    1ddc: aa0003ef     	mov	x15, x0
    1de0: 17ffffb8     	b	0x1cc0 <_mech_compact_f64_products+0x140>
    1de4: 8b0e0c6f     	add	x15, x3, x14, lsl #3
    1de8: 9b0d7c53     	mul	x19, x2, x13
    1dec: fc7369e1     	ldr	d1, [x15, x19]
    1df0: 9b077d4f     	mul	x15, x10, x7
    1df4: 8b0f0c2f     	add	x15, x1, x15, lsl #3
    1df8: fc6279e2     	ldr	d2, [x15, x2, lsl #3]
    1dfc: 91000442     	add	x2, x2, #1
    1e00: 1e610841     	fmul	d1, d2, d1
    1e04: 1e612800     	fadd	d0, d0, d1
    1e08: 17fffff0     	b	0x1dc8 <_mech_compact_f64_products+0x248>
    1e0c: d2800002     	mov	x2, #0
    1e10: 4ea61cc0     	mov.16b	v0, v6
    1e14: eb07005f     	cmp	x2, x7
    1e18: 540000e3     	b.lo	0x1e34 <_mech_compact_f64_products+0x2b4>
    1e1c: 6e60de20     	fmul.2d	v0, v17, v0
    1e20: d37df1c2     	lsl	x2, x14, #3
    1e24: 3ca26980     	str	q0, [x12, x2]
    1e28: 910009ce     	add	x14, x14, #2
    1e2c: aa0003ef     	mov	x15, x0
    1e30: 17ffffa4     	b	0x1cc0 <_mech_compact_f64_products+0x140>
    1e34: 8b0e0c6f     	add	x15, x3, x14, lsl #3
    1e38: 9b0d7c53     	mul	x19, x2, x13
    1e3c: 3cf369e1     	ldr	q1, [x15, x19]
    1e40: 9b077d4f     	mul	x15, x10, x7
    1e44: 8b0f0c2f     	add	x15, x1, x15, lsl #3
    1e48: 8b020def     	add	x15, x15, x2, lsl #3
    1e4c: 91000442     	add	x2, x2, #1
    1e50: 4d40cde2     	ld1r.2d	{ v2 }, [x15]
    1e54: 6e61dc41     	fmul.2d	v1, v2, v1
    1e58: 4e61d400     	fadd.2d	v0, v0, v1
    1e5c: 17ffffee     	b	0x1e14 <_mech_compact_f64_products+0x294>
    1e60: aa0f03e0     	mov	x0, x15
    1e64: d280000e     	mov	x14, #0
    1e68: eb0601df     	cmp	x14, x6
    1e6c: 54000983     	b.lo	0x1f9c <_mech_compact_f64_products+0x41c>
    1e70: d280000e     	mov	x14, #0
    1e74: eb0801df     	cmp	x14, x8
    1e78: 540000a3     	b.lo	0x1e8c <_mech_compact_f64_products+0x30c>
    1e7c: 9100094a     	add	x10, x10, #2
    1e80: aa0003ef     	mov	x15, x0
    1e84: f95003e0     	ldr	x0, [sp, #8192]
    1e88: 17ffff85     	b	0x1c9c <_mech_compact_f64_products+0x11c>
    1e8c: cb0e0102     	sub	x2, x8, x14
    1e90: f100085f     	cmp	x2, #2
    1e94: 54000402     	b.hs	0x1f14 <_mech_compact_f64_products+0x394>
    1e98: d2800002     	mov	x2, #0
    1e9c: 0f000419     	movi.2s	v25, #0
    1ea0: 4eb91f3c     	mov.16b	v28, v25
    1ea4: eb09005f     	cmp	x2, x9
    1ea8: 540001e3     	b.lo	0x1ee4 <_mech_compact_f64_products+0x364>
    1eac: 9b087d4f     	mul	x15, x10, x8
    1eb0: 8b0f0ca2     	add	x2, x5, x15, lsl #3
    1eb4: fc6e7840     	ldr	d0, [x2, x14, lsl #3]
    1eb8: 1e6008a0     	fmul	d0, d5, d0
    1ebc: 1e602b20     	fadd	d0, d25, d0
    1ec0: 8b0f0c0f     	add	x15, x0, x15, lsl #3
    1ec4: fc2e79e0     	str	d0, [x15, x14, lsl #3]
    1ec8: 8b0801d3     	add	x19, x14, x8
    1ecc: fc737840     	ldr	d0, [x2, x19, lsl #3]
    1ed0: 1e6008a0     	fmul	d0, d5, d0
    1ed4: 1e602b80     	fadd	d0, d28, d0
    1ed8: fc3379e0     	str	d0, [x15, x19, lsl #3]
    1edc: 910005ce     	add	x14, x14, #1
    1ee0: 17ffffe5     	b	0x1e74 <_mech_compact_f64_products+0x2f4>
    1ee4: 8b0e0c8f     	add	x15, x4, x14, lsl #3
    1ee8: 9b0b7c53     	mul	x19, x2, x11
    1eec: fc7369e0     	ldr	d0, [x15, x19]
    1ef0: 8b020d8f     	add	x15, x12, x2, lsl #3
    1ef4: fc627982     	ldr	d2, [x12, x2, lsl #3]
    1ef8: fc6979e1     	ldr	d1, [x15, x9, lsl #3]
    1efc: 91000442     	add	x2, x2, #1
    1f00: 1e600842     	fmul	d2, d2, d0
    1f04: 1e622b39     	fadd	d25, d25, d2
    1f08: 1e600820     	fmul	d0, d1, d0
    1f0c: 1e602b9c     	fadd	d28, d28, d0
    1f10: 17ffffe5     	b	0x1ea4 <_mech_compact_f64_products+0x324>
    1f14: d2800002     	mov	x2, #0
    1f18: 4ea61cc0     	mov.16b	v0, v6
    1f1c: 4ea61cc1     	mov.16b	v1, v6
    1f20: eb09005f     	cmp	x2, x9
    1f24: 54000223     	b.lo	0x1f68 <_mech_compact_f64_products+0x3e8>
    1f28: 9b087d42     	mul	x2, x10, x8
    1f2c: 8b020caf     	add	x15, x5, x2, lsl #3
    1f30: d37df1d3     	lsl	x19, x14, #3
    1f34: 3cf369e4     	ldr	q4, [x15, x19]
    1f38: 6e64dce4     	fmul.2d	v4, v7, v4
    1f3c: 4e64d424     	fadd.2d	v4, v1, v4
    1f40: 8b020c02     	add	x2, x0, x2, lsl #3
    1f44: 3cb36844     	str	q4, [x2, x19]
    1f48: 8b0801d3     	add	x19, x14, x8
    1f4c: d37df273     	lsl	x19, x19, #3
    1f50: 3cf369f2     	ldr	q18, [x15, x19]
    1f54: 6e72dcf2     	fmul.2d	v18, v7, v18
    1f58: 4e72d412     	fadd.2d	v18, v0, v18
    1f5c: 3cb36852     	str	q18, [x2, x19]
    1f60: 910009ce     	add	x14, x14, #2
    1f64: 17ffffc4     	b	0x1e74 <_mech_compact_f64_products+0x2f4>
    1f68: 8b0e0c8f     	add	x15, x4, x14, lsl #3
    1f6c: 9b0b7c53     	mul	x19, x2, x11
    1f70: 3cf369f2     	ldr	q18, [x15, x19]
    1f74: 8b020d93     	add	x19, x12, x2, lsl #3
    1f78: 8b090e6f     	add	x15, x19, x9, lsl #3
    1f7c: 91000442     	add	x2, x2, #1
    1f80: 4d40ce73     	ld1r.2d	{ v19 }, [x19]
    1f84: 6e72de73     	fmul.2d	v19, v19, v18
    1f88: 4e73d421     	fadd.2d	v1, v1, v19
    1f8c: 4d40cdf3     	ld1r.2d	{ v19 }, [x15]
    1f90: 6e72de72     	fmul.2d	v18, v19, v18
    1f94: 4e72d400     	fadd.2d	v0, v0, v18
    1f98: 17ffffe2     	b	0x1f20 <_mech_compact_f64_products+0x3a0>
    1f9c: cb0e00cf     	sub	x15, x6, x14
    1fa0: f10009ff     	cmp	x15, #2
    1fa4: 54000362     	b.hs	0x2010 <_mech_compact_f64_products+0x490>
    1fa8: d2800002     	mov	x2, #0
    1fac: 0f000416     	movi.2s	v22, #0
    1fb0: 4eb61ed9     	mov.16b	v25, v22
    1fb4: eb07005f     	cmp	x2, x7
    1fb8: 54000103     	b.lo	0x1fd8 <_mech_compact_f64_products+0x458>
    1fbc: 1e760a12     	fmul	d18, d16, d22
    1fc0: fc2e7992     	str	d18, [x12, x14, lsl #3]
    1fc4: 1e790a12     	fmul	d18, d16, d25
    1fc8: 8b0601cf     	add	x15, x14, x6
    1fcc: fc2f7992     	str	d18, [x12, x15, lsl #3]
    1fd0: 910005ce     	add	x14, x14, #1
    1fd4: 17ffffa5     	b	0x1e68 <_mech_compact_f64_products+0x2e8>
    1fd8: 8b0e0c6f     	add	x15, x3, x14, lsl #3
    1fdc: 9b0d7c53     	mul	x19, x2, x13
    1fe0: fc7369f2     	ldr	d18, [x15, x19]
    1fe4: 9b077d4f     	mul	x15, x10, x7
    1fe8: 8b0f0c2f     	add	x15, x1, x15, lsl #3
    1fec: 8b020df3     	add	x19, x15, x2, lsl #3
    1ff0: fc6279f4     	ldr	d20, [x15, x2, lsl #3]
    1ff4: fc677a73     	ldr	d19, [x19, x7, lsl #3]
    1ff8: 91000442     	add	x2, x2, #1
    1ffc: 1e720a94     	fmul	d20, d20, d18
    2000: 1e742ad6     	fadd	d22, d22, d20
    2004: 1e720a72     	fmul	d18, d19, d18
    2008: 1e722b39     	fadd	d25, d25, d18
    200c: 17ffffea     	b	0x1fb4 <_mech_compact_f64_products+0x434>
    2010: d2800002     	mov	x2, #0
    2014: 4ea61cc0     	mov.16b	v0, v6
    2018: 4ea61cc1     	mov.16b	v1, v6
    201c: eb07005f     	cmp	x2, x7
    2020: 54000143     	b.lo	0x2048 <_mech_compact_f64_products+0x4c8>
    2024: 6e61de34     	fmul.2d	v20, v17, v1
    2028: d37df1c2     	lsl	x2, x14, #3
    202c: 3ca26994     	str	q20, [x12, x2]
    2030: 6e60de35     	fmul.2d	v21, v17, v0
    2034: 8b0601c2     	add	x2, x14, x6
    2038: d37df042     	lsl	x2, x2, #3
    203c: 3ca26995     	str	q21, [x12, x2]
    2040: 910009ce     	add	x14, x14, #2
    2044: 17ffff89     	b	0x1e68 <_mech_compact_f64_products+0x2e8>
    2048: 8b0e0c6f     	add	x15, x3, x14, lsl #3
    204c: 9b0d7c57     	mul	x23, x2, x13
    2050: 3cf769f7     	ldr	q23, [x15, x23]
    2054: 9b077d4f     	mul	x15, x10, x7
    2058: 8b0f0c2f     	add	x15, x1, x15, lsl #3
    205c: 8b020df7     	add	x23, x15, x2, lsl #3
    2060: 8b070eef     	add	x15, x23, x7, lsl #3
    2064: 91000442     	add	x2, x2, #1
    2068: 4d40cef8     	ld1r.2d	{ v24 }, [x23]
    206c: 6e77df18     	fmul.2d	v24, v24, v23
    2070: 4e78d421     	fadd.2d	v1, v1, v24
    2074: 4d40cdf8     	ld1r.2d	{ v24 }, [x15]
    2078: 6e77df17     	fmul.2d	v23, v24, v23
    207c: 4e77d400     	fadd.2d	v0, v0, v23
    2080: 17ffffe7     	b	0x201c <_mech_compact_f64_products+0x49c>
    2084: aa0f03e0     	mov	x0, x15
    2088: d280000e     	mov	x14, #0
    208c: eb0601df     	cmp	x14, x6
    2090: 54000ec3     	b.lo	0x2268 <_mech_compact_f64_products+0x6e8>
    2094: d280000e     	mov	x14, #0
    2098: eb0801df     	cmp	x14, x8
    209c: 540000a3     	b.lo	0x20b0 <_mech_compact_f64_products+0x530>
    20a0: 9100114a     	add	x10, x10, #4
    20a4: aa0003ef     	mov	x15, x0
    20a8: f95003e0     	ldr	x0, [sp, #8192]
    20ac: 17fffefc     	b	0x1c9c <_mech_compact_f64_products+0x11c>
    20b0: cb0e0102     	sub	x2, x8, x14
    20b4: f100085f     	cmp	x2, #2
    20b8: 54000682     	b.hs	0x2188 <_mech_compact_f64_products+0x608>
    20bc: d280000f     	mov	x15, #0
    20c0: 0f000412     	movi.2s	v18, #0
    20c4: 4eb21e54     	mov.16b	v20, v18
    20c8: 4eb21e55     	mov.16b	v21, v18
    20cc: 4eb21e56     	mov.16b	v22, v18
    20d0: eb0901ff     	cmp	x15, x9
    20d4: 54000323     	b.lo	0x2138 <_mech_compact_f64_products+0x5b8>
    20d8: 9b087d4f     	mul	x15, x10, x8
    20dc: 8b0f0ca2     	add	x2, x5, x15, lsl #3
    20e0: fc6e7840     	ldr	d0, [x2, x14, lsl #3]
    20e4: 1e6008a0     	fmul	d0, d5, d0
    20e8: 1e602a40     	fadd	d0, d18, d0
    20ec: 8b0f0c0f     	add	x15, x0, x15, lsl #3
    20f0: fc2e79e0     	str	d0, [x15, x14, lsl #3]
    20f4: 8b0801d3     	add	x19, x14, x8
    20f8: fc737840     	ldr	d0, [x2, x19, lsl #3]
    20fc: 1e6008a0     	fmul	d0, d5, d0
    2100: 1e602a80     	fadd	d0, d20, d0
    2104: fc3379e0     	str	d0, [x15, x19, lsl #3]
    2108: 8b080273     	add	x19, x19, x8
    210c: fc737840     	ldr	d0, [x2, x19, lsl #3]
    2110: 1e6008a0     	fmul	d0, d5, d0
    2114: 1e602aa0     	fadd	d0, d21, d0
    2118: fc3379e0     	str	d0, [x15, x19, lsl #3]
    211c: 8b080273     	add	x19, x19, x8
    2120: fc737840     	ldr	d0, [x2, x19, lsl #3]
    2124: 1e6008a0     	fmul	d0, d5, d0
    2128: 1e602ac0     	fadd	d0, d22, d0
    212c: fc3379e0     	str	d0, [x15, x19, lsl #3]
    2130: 910005ce     	add	x14, x14, #1
    2134: 17ffffd9     	b	0x2098 <_mech_compact_f64_products+0x518>
    2138: 8b0e0c82     	add	x2, x4, x14, lsl #3
    213c: 9b0b7df3     	mul	x19, x15, x11
    2140: fc736840     	ldr	d0, [x2, x19]
    2144: 8b0f0d82     	add	x2, x12, x15, lsl #3
    2148: fc6f7982     	ldr	d2, [x12, x15, lsl #3]
    214c: 8b090c53     	add	x19, x2, x9, lsl #3
    2150: fc697843     	ldr	d3, [x2, x9, lsl #3]
    2154: 8b090e62     	add	x2, x19, x9, lsl #3
    2158: fc697a64     	ldr	d4, [x19, x9, lsl #3]
    215c: fc697841     	ldr	d1, [x2, x9, lsl #3]
    2160: 910005ef     	add	x15, x15, #1
    2164: 1e600842     	fmul	d2, d2, d0
    2168: 1e622a52     	fadd	d18, d18, d2
    216c: 1e600862     	fmul	d2, d3, d0
    2170: 1e622a94     	fadd	d20, d20, d2
    2174: 1e600882     	fmul	d2, d4, d0
    2178: 1e622ab5     	fadd	d21, d21, d2
    217c: 1e600820     	fmul	d0, d1, d0
    2180: 1e602ad6     	fadd	d22, d22, d0
    2184: 17ffffd3     	b	0x20d0 <_mech_compact_f64_products+0x550>
    2188: d280000f     	mov	x15, #0
    218c: 4ea61cc0     	mov.16b	v0, v6
    2190: 4ea61cc1     	mov.16b	v1, v6
    2194: 4ea61cc2     	mov.16b	v2, v6
    2198: 4ea61cc3     	mov.16b	v3, v6
    219c: eb0901ff     	cmp	x15, x9
    21a0: 540003a3     	b.lo	0x2214 <_mech_compact_f64_products+0x694>
    21a4: 9b087d4f     	mul	x15, x10, x8
    21a8: 8b0f0ca2     	add	x2, x5, x15, lsl #3
    21ac: d37df1d3     	lsl	x19, x14, #3
    21b0: 3cf36844     	ldr	q4, [x2, x19]
    21b4: 6e64dce4     	fmul.2d	v4, v7, v4
    21b8: 4e64d463     	fadd.2d	v3, v3, v4
    21bc: 8b0f0c0f     	add	x15, x0, x15, lsl #3
    21c0: 3cb369e3     	str	q3, [x15, x19]
    21c4: 8b0801d3     	add	x19, x14, x8
    21c8: d37df274     	lsl	x20, x19, #3
    21cc: 3cf46843     	ldr	q3, [x2, x20]
    21d0: 6e63dce3     	fmul.2d	v3, v7, v3
    21d4: 4e63d400     	fadd.2d	v0, v0, v3
    21d8: 3cb469e0     	str	q0, [x15, x20]
    21dc: 8b080273     	add	x19, x19, x8
    21e0: d37df274     	lsl	x20, x19, #3
    21e4: 3cf46840     	ldr	q0, [x2, x20]
    21e8: 6e60dce0     	fmul.2d	v0, v7, v0
    21ec: 4e60d420     	fadd.2d	v0, v1, v0
    21f0: 3cb469e0     	str	q0, [x15, x20]
    21f4: 8b080273     	add	x19, x19, x8
    21f8: d37df273     	lsl	x19, x19, #3
    21fc: 3cf36840     	ldr	q0, [x2, x19]
    2200: 6e60dce0     	fmul.2d	v0, v7, v0
    2204: 4e60d440     	fadd.2d	v0, v2, v0
    2208: 3cb369e0     	str	q0, [x15, x19]
    220c: 910009ce     	add	x14, x14, #2
    2210: 17ffffa2     	b	0x2098 <_mech_compact_f64_products+0x518>
    2214: 8b0e0c82     	add	x2, x4, x14, lsl #3
    2218: 9b0b7df3     	mul	x19, x15, x11
    221c: 3cf36844     	ldr	q4, [x2, x19]
    2220: 8b0f0d95     	add	x21, x12, x15, lsl #3
    2224: 8b090eb4     	add	x20, x21, x9, lsl #3
    2228: 8b090e93     	add	x19, x20, x9, lsl #3
    222c: 8b090e62     	add	x2, x19, x9, lsl #3
    2230: 910005ef     	add	x15, x15, #1
    2234: 4d40ceb2     	ld1r.2d	{ v18 }, [x21]
    2238: 6e64de52     	fmul.2d	v18, v18, v4
    223c: 4e72d463     	fadd.2d	v3, v3, v18
    2240: 4d40ce92     	ld1r.2d	{ v18 }, [x20]
    2244: 6e64de52     	fmul.2d	v18, v18, v4
    2248: 4e72d400     	fadd.2d	v0, v0, v18
    224c: 4d40ce72     	ld1r.2d	{ v18 }, [x19]
    2250: 6e64de52     	fmul.2d	v18, v18, v4
    2254: 4e72d421     	fadd.2d	v1, v1, v18
    2258: 4d40cc52     	ld1r.2d	{ v18 }, [x2]
    225c: 6e64de44     	fmul.2d	v4, v18, v4
    2260: 4e64d442     	fadd.2d	v2, v2, v4
    2264: 17ffffce     	b	0x219c <_mech_compact_f64_products+0x61c>
    2268: cb0e00c2     	sub	x2, x6, x14
    226c: f100085f     	cmp	x2, #2
    2270: 54000562     	b.hs	0x231c <_mech_compact_f64_products+0x79c>
    2274: d280000f     	mov	x15, #0
    2278: 0f000403     	movi.2s	v3, #0
    227c: 4ea31c60     	mov.16b	v0, v3
    2280: 4ea31c61     	mov.16b	v1, v3
    2284: 4ea31c62     	mov.16b	v2, v3
    2288: eb0701ff     	cmp	x15, x7
    228c: 540001c3     	b.lo	0x22c4 <_mech_compact_f64_products+0x744>
    2290: 1e630a03     	fmul	d3, d16, d3
    2294: fc2e7983     	str	d3, [x12, x14, lsl #3]
    2298: 1e620a02     	fmul	d2, d16, d2
    229c: 8b0601c2     	add	x2, x14, x6
    22a0: fc227982     	str	d2, [x12, x2, lsl #3]
    22a4: 1e610a01     	fmul	d1, d16, d1
    22a8: 8b060042     	add	x2, x2, x6
    22ac: fc227981     	str	d1, [x12, x2, lsl #3]
    22b0: 1e600a00     	fmul	d0, d16, d0
    22b4: 8b060042     	add	x2, x2, x6
    22b8: fc227980     	str	d0, [x12, x2, lsl #3]
    22bc: 910005ce     	add	x14, x14, #1
    22c0: 17ffff73     	b	0x208c <_mech_compact_f64_products+0x50c>
    22c4: 8b0e0c62     	add	x2, x3, x14, lsl #3
    22c8: 9b0d7df3     	mul	x19, x15, x13
    22cc: fc736844     	ldr	d4, [x2, x19]
    22d0: 9b077d42     	mul	x2, x10, x7
    22d4: 8b020c33     	add	x19, x1, x2, lsl #3
    22d8: 8b0f0e62     	add	x2, x19, x15, lsl #3
    22dc: fc6f7a73     	ldr	d19, [x19, x15, lsl #3]
    22e0: 8b070c53     	add	x19, x2, x7, lsl #3
    22e4: fc677854     	ldr	d20, [x2, x7, lsl #3]
    22e8: 8b070e62     	add	x2, x19, x7, lsl #3
    22ec: fc677a75     	ldr	d21, [x19, x7, lsl #3]
    22f0: fc677852     	ldr	d18, [x2, x7, lsl #3]
    22f4: 910005ef     	add	x15, x15, #1
    22f8: 1e640a73     	fmul	d19, d19, d4
    22fc: 1e732863     	fadd	d3, d3, d19
    2300: 1e640a93     	fmul	d19, d20, d4
    2304: 1e732842     	fadd	d2, d2, d19
    2308: 1e640ab3     	fmul	d19, d21, d4
    230c: 1e732821     	fadd	d1, d1, d19
    2310: 1e640a44     	fmul	d4, d18, d4
    2314: 1e642800     	fadd	d0, d0, d4
    2318: 17ffffdc     	b	0x2288 <_mech_compact_f64_products+0x708>
    231c: d280000f     	mov	x15, #0
    2320: 4ea61cd5     	mov.16b	v21, v6
    2324: 4ea61cd6     	mov.16b	v22, v6
    2328: 4ea61cd7     	mov.16b	v23, v6
    232c: 4ea61cd8     	mov.16b	v24, v6
    2330: eb0701ff     	cmp	x15, x7
    2334: 54000243     	b.lo	0x237c <_mech_compact_f64_products+0x7fc>
    2338: 6e75de22     	fmul.2d	v2, v17, v21
    233c: d37df1c2     	lsl	x2, x14, #3
    2340: 3ca26982     	str	q2, [x12, x2]
    2344: 6e76de23     	fmul.2d	v3, v17, v22
    2348: 8b0601cf     	add	x15, x14, x6
    234c: d37df1e2     	lsl	x2, x15, #3
    2350: 3ca26983     	str	q3, [x12, x2]
    2354: 6e77de24     	fmul.2d	v4, v17, v23
    2358: 8b0601ef     	add	x15, x15, x6
    235c: d37df1e2     	lsl	x2, x15, #3
    2360: 3ca26984     	str	q4, [x12, x2]
    2364: 6e78de32     	fmul.2d	v18, v17, v24
    2368: 8b0601ef     	add	x15, x15, x6
    236c: d37df1ef     	lsl	x15, x15, #3
    2370: 3caf6992     	str	q18, [x12, x15]
    2374: 910009ce     	add	x14, x14, #2
    2378: 17ffff45     	b	0x208c <_mech_compact_f64_products+0x50c>
    237c: 8b0e0c62     	add	x2, x3, x14, lsl #3
    2380: 9b0d7df3     	mul	x19, x15, x13
    2384: 3cf36852     	ldr	q18, [x2, x19]
    2388: 9b077d42     	mul	x2, x10, x7
    238c: 8b020c22     	add	x2, x1, x2, lsl #3
    2390: 8b0f0c55     	add	x21, x2, x15, lsl #3
    2394: 8b070eb4     	add	x20, x21, x7, lsl #3
    2398: 8b070e93     	add	x19, x20, x7, lsl #3
    239c: 8b070e62     	add	x2, x19, x7, lsl #3
    23a0: 910005ef     	add	x15, x15, #1
    23a4: 4d40ceb3     	ld1r.2d	{ v19 }, [x21]
    23a8: 6e72de73     	fmul.2d	v19, v19, v18
    23ac: 4e73d6b5     	fadd.2d	v21, v21, v19
    23b0: 4d40ce93     	ld1r.2d	{ v19 }, [x20]
    23b4: 6e72de73     	fmul.2d	v19, v19, v18
    23b8: 4e73d6d6     	fadd.2d	v22, v22, v19
    23bc: 4d40ce73     	ld1r.2d	{ v19 }, [x19]
    23c0: 6e72de73     	fmul.2d	v19, v19, v18
    23c4: 4e73d6f7     	fadd.2d	v23, v23, v19
    23c8: 4d40cc53     	ld1r.2d	{ v19 }, [x2]
    23cc: 6e72de72     	fmul.2d	v18, v19, v18
    23d0: 4e72d718     	fadd.2d	v24, v24, v18
    23d4: 17ffffd7     	b	0x2330 <_mech_compact_f64_products+0x7b0>
    23d8: aa0f03e0     	mov	x0, x15
    23dc: f95003ea     	ldr	x10, [sp, #8192]
    23e0: 9240094a     	and	x10, x10, #0x7
    23e4: d280100b     	mov	x11, #128
    23e8: f100015f     	cmp	x10, #0
    23ec: fa4b0042     	ccmp	x2, x11, #2, eq
    23f0: 540039a9     	b.ls	0x2b24 <_mech_compact_f64_products+0xfa4>
    23f4: d280000a     	mov	x10, #0
    23f8: 927ff8eb     	and	x11, x7, #0xfffffffffffffffe
    23fc: d280006c     	mov	x12, #3
    2400: 9e6701b0     	fmov	d16, x13
    2404: 4e080610     	dup.2d	v16, v16[0]
    2408: d37df10d     	lsl	x13, x8, #3
    240c: 9e6701d1     	fmov	d17, x14
    2410: 4e080631     	dup.2d	v17, v17[0]
    2414: 8b08010e     	add	x14, x8, x8
    2418: 927ff8e2     	and	x2, x7, #0xfffffffffffffffe
    241c: d2800017     	mov	x23, #0
    2420: 9b077d4f     	mul	x15, x10, x7
    2424: 8b0f0c2f     	add	x15, x1, x15, lsl #3
    2428: 8b070df4     	add	x20, x15, x7, lsl #3
    242c: 8b070e95     	add	x21, x20, x7, lsl #3
    2430: 8b070eb6     	add	x22, x21, x7, lsl #3
    2434: 910003f3     	mov	x19, sp
    2438: b40002c2     	cbz	x2, 0x2490 <_mech_compact_f64_products+0x910>
    243c: d37df2e2     	lsl	x2, x23, #3
    2440: 3ce269f4     	ldr	q20, [x15, x2]
    2444: 3ce26a95     	ldr	q21, [x20, x2]
    2448: 3ce26ab2     	ldr	q18, [x21, x2]
    244c: 3ce26ad3     	ldr	q19, [x22, x2]
    2450: 4ed51a96     	uzp1.2d	v22, v20, v21
    2454: d37beae2     	lsl	x2, x23, #5
    2458: 3ca26a76     	str	q22, [x19, x2]
    245c: 4ed55a94     	uzp2.2d	v20, v20, v21
    2460: 91008278     	add	x24, x19, #32
    2464: 3ca26b14     	str	q20, [x24, x2]
    2468: 4ed31a54     	uzp1.2d	v20, v18, v19
    246c: 91004278     	add	x24, x19, #16
    2470: 3ca26b14     	str	q20, [x24, x2]
    2474: 4ed35a52     	uzp2.2d	v18, v18, v19
    2478: 9100c278     	add	x24, x19, #48
    247c: 3ca26b12     	str	q18, [x24, x2]
    2480: 91000af7     	add	x23, x23, #2
    2484: 927ff8e2     	and	x2, x7, #0xfffffffffffffffe
    2488: eb0202ff     	cmp	x23, x2
    248c: 54fffd83     	b.lo	0x243c <_mech_compact_f64_products+0x8bc>
    2490: 360001c7     	tbz	w7, #0, 0x24c8 <_mech_compact_f64_products+0x948>
    2494: fc6b79fc     	ldr	d28, [x15, x11, lsl #3]
    2498: fc6b7a9b     	ldr	d27, [x20, x11, lsl #3]
    249c: fc6b7aba     	ldr	d26, [x21, x11, lsl #3]
    24a0: fc6b7ad9     	ldr	d25, [x22, x11, lsl #3]
    24a4: 4e080798     	dup.2d	v24, v28[0]
    24a8: 6e180778     	mov.d	v24[1], v27[0]
    24ac: 927ff8e2     	and	x2, x7, #0xfffffffffffffffe
    24b0: d37be842     	lsl	x2, x2, #5
    24b4: 3ca26a78     	str	q24, [x19, x2]
    24b8: 4e08075a     	dup.2d	v26, v26[0]
    24bc: 6e18073a     	mov.d	v26[1], v25[0]
    24c0: 9100426f     	add	x15, x19, #16
    24c4: 3ca269fa     	str	q26, [x15, x2]
    24c8: d2800014     	mov	x20, #0
    24cc: 4f00e400     	movi.16b	v0, #0
    24d0: 8b07166f     	add	x15, x19, x7, lsl #5
    24d4: 927ef4c2     	and	x2, x6, #0xfffffffffffffffc
    24d8: 927f00dc     	and	x28, x6, #0x2
    24dc: cb1c045c     	sub	x28, x2, x28, lsl #1
    24e0: 8b140c75     	add	x21, x3, x20, lsl #3
    24e4: aa0703f6     	mov	x22, x7
    24e8: aa1303f7     	mov	x23, x19
    24ec: 4ea01c15     	mov.16b	v21, v0
    24f0: 4ea01c16     	mov.16b	v22, v0
    24f4: 4ea01c17     	mov.16b	v23, v0
    24f8: 4ea01c18     	mov.16b	v24, v0
    24fc: 4ea01c19     	mov.16b	v25, v0
    2500: 4ea01c1a     	mov.16b	v26, v0
    2504: 4ea01c1b     	mov.16b	v27, v0
    2508: 4ea01c1c     	mov.16b	v28, v0
    250c: 3dc002ff     	ldr	q31, [x23]
    2510: 3dc006fe     	ldr	q30, [x23, #16]
    2514: 3dc002a2     	ldr	q2, [x21]
    2518: 3dc006a1     	ldr	q1, [x21, #16]
    251c: d10006d6     	sub	x22, x22, #1
    2520: 910082f7     	add	x23, x23, #32
    2524: 8b060eb5     	add	x21, x21, x6, lsl #3
    2528: 4fc293e3     	fmul.2d	v3, v31, v2[0]
    252c: 4e63d6b5     	fadd.2d	v21, v21, v3
    2530: 4fc293c3     	fmul.2d	v3, v30, v2[0]
    2534: 4e63d6d6     	fadd.2d	v22, v22, v3
    2538: 4fc29be3     	fmul.2d	v3, v31, v2[1]
    253c: 4e63d6f7     	fadd.2d	v23, v23, v3
    2540: 4fc29bc2     	fmul.2d	v2, v30, v2[1]
    2544: 4e62d718     	fadd.2d	v24, v24, v2
    2548: 4fc193e2     	fmul.2d	v2, v31, v1[0]
    254c: 4e62d739     	fadd.2d	v25, v25, v2
    2550: 4fc193c2     	fmul.2d	v2, v30, v1[0]
    2554: 4e62d75a     	fadd.2d	v26, v26, v2
    2558: 4fc19bff     	fmul.2d	v31, v31, v1[1]
    255c: 4e7fd77b     	fadd.2d	v27, v27, v31
    2560: 4fc19bde     	fmul.2d	v30, v30, v1[1]
    2564: 4e7ed79c     	fadd.2d	v28, v28, v30
    2568: b5fffd36     	cbnz	x22, 0x250c <_mech_compact_f64_products+0x98c>
    256c: 6e75de01     	fmul.2d	v1, v16, v21
    2570: d37bea95     	lsl	x21, x20, #5
    2574: 3cb569e1     	str	q1, [x15, x21]
    2578: 6e77de01     	fmul.2d	v1, v16, v23
    257c: 910081e2     	add	x2, x15, #32
    2580: 3cb56841     	str	q1, [x2, x21]
    2584: 6e79de01     	fmul.2d	v1, v16, v25
    2588: 910101e2     	add	x2, x15, #64
    258c: 3cb56841     	str	q1, [x2, x21]
    2590: 6e7bde01     	fmul.2d	v1, v16, v27
    2594: 910181e2     	add	x2, x15, #96
    2598: 3cb56841     	str	q1, [x2, x21]
    259c: 6e76de01     	fmul.2d	v1, v16, v22
    25a0: 910041e2     	add	x2, x15, #16
    25a4: 3cb56841     	str	q1, [x2, x21]
    25a8: 6e78de01     	fmul.2d	v1, v16, v24
    25ac: 9100c1e2     	add	x2, x15, #48
    25b0: 3cb56841     	str	q1, [x2, x21]
    25b4: 6e7ade01     	fmul.2d	v1, v16, v26
    25b8: 910141e2     	add	x2, x15, #80
    25bc: 3cb56841     	str	q1, [x2, x21]
    25c0: 6e7cde01     	fmul.2d	v1, v16, v28
    25c4: 9101c1e2     	add	x2, x15, #112
    25c8: 3cb56841     	str	q1, [x2, x21]
    25cc: 91001294     	add	x20, x20, #4
    25d0: eb1c029f     	cmp	x20, x28
    25d4: 54fff863     	b.lo	0x24e0 <_mech_compact_f64_products+0x960>
    25d8: 36080a86     	tbz	w6, #1, 0x2728 <_mech_compact_f64_products+0xba8>
    25dc: 8b1c0c76     	add	x22, x3, x28, lsl #3
    25e0: aa0703f9     	mov	x25, x7
    25e4: 4ea01c01     	mov.16b	v1, v0
    25e8: 4ea01c02     	mov.16b	v2, v0
    25ec: 4ea01c03     	mov.16b	v3, v0
    25f0: 4ea01c04     	mov.16b	v4, v0
    25f4: 4ea01c05     	mov.16b	v5, v0
    25f8: 4ea01c06     	mov.16b	v6, v0
    25fc: 4ea01c1a     	mov.16b	v26, v0
    2600: 4ea01c1b     	mov.16b	v27, v0
    2604: 4ea01c1c     	mov.16b	v28, v0
    2608: 4ea01c1d     	mov.16b	v29, v0
    260c: 4ea01c1e     	mov.16b	v30, v0
    2610: 4ea01c1f     	mov.16b	v31, v0
    2614: 3dc00272     	ldr	q18, [x19]
    2618: 3dc00667     	ldr	q7, [x19, #16]
    261c: 3dc002d5     	ldr	q21, [x22]
    2620: 3dc006d4     	ldr	q20, [x22, #16]
    2624: 3dc00ad3     	ldr	q19, [x22, #32]
    2628: d1000739     	sub	x25, x25, #1
    262c: 91008273     	add	x19, x19, #32
    2630: 8b060ed6     	add	x22, x22, x6, lsl #3
    2634: 4fd59256     	fmul.2d	v22, v18, v21[0]
    2638: 4e76d75a     	fadd.2d	v26, v26, v22
    263c: 4fd590f6     	fmul.2d	v22, v7, v21[0]
    2640: 4e76d77b     	fadd.2d	v27, v27, v22
    2644: 4fd59a56     	fmul.2d	v22, v18, v21[1]
    2648: 4e76d79c     	fadd.2d	v28, v28, v22
    264c: 4fd598f5     	fmul.2d	v21, v7, v21[1]
    2650: 4e75d7bd     	fadd.2d	v29, v29, v21
    2654: 4fd49255     	fmul.2d	v21, v18, v20[0]
    2658: 4e75d7de     	fadd.2d	v30, v30, v21
    265c: 4fd490f5     	fmul.2d	v21, v7, v20[0]
    2660: 4e75d7ff     	fadd.2d	v31, v31, v21
    2664: 4fd49a55     	fmul.2d	v21, v18, v20[1]
    2668: 4e75d4c6     	fadd.2d	v6, v6, v21
    266c: 4fd498f4     	fmul.2d	v20, v7, v20[1]
    2670: 4e74d463     	fadd.2d	v3, v3, v20
    2674: 4fd39254     	fmul.2d	v20, v18, v19[0]
    2678: 4e74d4a5     	fadd.2d	v5, v5, v20
    267c: 4fd390f4     	fmul.2d	v20, v7, v19[0]
    2680: 4e74d442     	fadd.2d	v2, v2, v20
    2684: 4fd39a52     	fmul.2d	v18, v18, v19[1]
    2688: 4e72d484     	fadd.2d	v4, v4, v18
    268c: 4fd398e7     	fmul.2d	v7, v7, v19[1]
    2690: 4e67d421     	fadd.2d	v1, v1, v7
    2694: b5fffc19     	cbnz	x25, 0x2614 <_mech_compact_f64_products+0xa94>
    2698: 6e7ade07     	fmul.2d	v7, v16, v26
    269c: d37beb93     	lsl	x19, x28, #5
    26a0: 3cb369e7     	str	q7, [x15, x19]
    26a4: 6e7cde07     	fmul.2d	v7, v16, v28
    26a8: 910081e2     	add	x2, x15, #32
    26ac: 3cb36847     	str	q7, [x2, x19]
    26b0: 6e7ede07     	fmul.2d	v7, v16, v30
    26b4: 910101e2     	add	x2, x15, #64
    26b8: 3cb36847     	str	q7, [x2, x19]
    26bc: 6e66de06     	fmul.2d	v6, v16, v6
    26c0: 910181e2     	add	x2, x15, #96
    26c4: 3cb36846     	str	q6, [x2, x19]
    26c8: 6e65de05     	fmul.2d	v5, v16, v5
    26cc: 910201e2     	add	x2, x15, #128
    26d0: 3cb36845     	str	q5, [x2, x19]
    26d4: 6e64de04     	fmul.2d	v4, v16, v4
    26d8: 910281e2     	add	x2, x15, #160
    26dc: 3cb36844     	str	q4, [x2, x19]
    26e0: 6e7bde04     	fmul.2d	v4, v16, v27
    26e4: 910041e2     	add	x2, x15, #16
    26e8: 3cb36844     	str	q4, [x2, x19]
    26ec: 6e7dde04     	fmul.2d	v4, v16, v29
    26f0: 9100c1e2     	add	x2, x15, #48
    26f4: 3cb36844     	str	q4, [x2, x19]
    26f8: 6e7fde04     	fmul.2d	v4, v16, v31
    26fc: 910141e2     	add	x2, x15, #80
    2700: 3cb36844     	str	q4, [x2, x19]
    2704: 6e63de03     	fmul.2d	v3, v16, v3
    2708: 9101c1e2     	add	x2, x15, #112
    270c: 3cb36843     	str	q3, [x2, x19]
    2710: 6e62de02     	fmul.2d	v2, v16, v2
    2714: 910241e2     	add	x2, x15, #144
    2718: 3cb36842     	str	q2, [x2, x19]
    271c: 6e61de01     	fmul.2d	v1, v16, v1
    2720: 9102c1e2     	add	x2, x15, #176
    2724: 3cb36841     	str	q1, [x2, x19]
    2728: d2800016     	mov	x22, #0
    272c: 9b087d42     	mul	x2, x10, x8
    2730: 8b020cb3     	add	x19, x5, x2, lsl #3
    2734: 8b020c15     	add	x21, x0, x2, lsl #3
    2738: 927ef502     	and	x2, x8, #0xfffffffffffffffc
    273c: 927f0114     	and	x20, x8, #0x2
    2740: cb140454     	sub	x20, x2, x20, lsl #1
    2744: d37df2d7     	lsl	x23, x22, #3
    2748: 8b160c98     	add	x24, x4, x22, lsl #3
    274c: aa0903f9     	mov	x25, x9
    2750: aa0f03fa     	mov	x26, x15
    2754: 4ea01c01     	mov.16b	v1, v0
    2758: 4ea01c02     	mov.16b	v2, v0
    275c: 4ea01c03     	mov.16b	v3, v0
    2760: 4ea01c04     	mov.16b	v4, v0
    2764: 4ea01c05     	mov.16b	v5, v0
    2768: 4ea01c06     	mov.16b	v6, v0
    276c: 4ea01c07     	mov.16b	v7, v0
    2770: 4ea01c12     	mov.16b	v18, v0
    2774: 3dc00354     	ldr	q20, [x26]
    2778: 3dc00753     	ldr	q19, [x26, #16]
    277c: 3dc00316     	ldr	q22, [x24]
    2780: 3dc00715     	ldr	q21, [x24, #16]
    2784: d1000739     	sub	x25, x25, #1
    2788: 9100835a     	add	x26, x26, #32
    278c: 8b080f18     	add	x24, x24, x8, lsl #3
    2790: 4fd69297     	fmul.2d	v23, v20, v22[0]
    2794: 4e77d652     	fadd.2d	v18, v18, v23
    2798: 4fd69277     	fmul.2d	v23, v19, v22[0]
    279c: 4e77d442     	fadd.2d	v2, v2, v23
    27a0: 4fd69a97     	fmul.2d	v23, v20, v22[1]
    27a4: 4e77d4e7     	fadd.2d	v7, v7, v23
    27a8: 4fd69a76     	fmul.2d	v22, v19, v22[1]
    27ac: 4e76d421     	fadd.2d	v1, v1, v22
    27b0: 4fd59296     	fmul.2d	v22, v20, v21[0]
    27b4: 4e76d4c6     	fadd.2d	v6, v6, v22
    27b8: 4fd59276     	fmul.2d	v22, v19, v21[0]
    27bc: 4e76d463     	fadd.2d	v3, v3, v22
    27c0: 4fd59a94     	fmul.2d	v20, v20, v21[1]
    27c4: 4e74d484     	fadd.2d	v4, v4, v20
    27c8: 4fd59a73     	fmul.2d	v19, v19, v21[1]
    27cc: 4e73d4a5     	fadd.2d	v5, v5, v19
    27d0: b5fffd39     	cbnz	x25, 0x2774 <_mech_compact_f64_products+0xbf4>
    27d4: d37df2c2     	lsl	x2, x22, #3
    27d8: 3ce26a74     	ldr	q20, [x19, x2]
    27dc: 8b160102     	add	x2, x8, x22
    27e0: d37df042     	lsl	x2, x2, #3
    27e4: 3ce26a73     	ldr	q19, [x19, x2]
    27e8: 4ec71a55     	uzp1.2d	v21, v18, v7
    27ec: 6e74de34     	fmul.2d	v20, v17, v20
    27f0: 4e74d6b4     	fadd.2d	v20, v21, v20
    27f4: 8b160ea2     	add	x2, x21, x22, lsl #3
    27f8: 3cb76ab4     	str	q20, [x21, x23]
    27fc: 4ec75a47     	uzp2.2d	v7, v18, v7
    2800: 6e73de32     	fmul.2d	v18, v17, v19
    2804: 4e72d4e7     	fadd.2d	v7, v7, v18
    2808: 8b080c58     	add	x24, x2, x8, lsl #3
    280c: 3cad6847     	str	q7, [x2, x13]
    2810: 91000ad9     	add	x25, x22, #2
    2814: d37df33a     	lsl	x26, x25, #3
    2818: 3cfa6a72     	ldr	q18, [x19, x26]
    281c: 8b19011a     	add	x26, x8, x25
    2820: d37df35a     	lsl	x26, x26, #3
    2824: 3cfa6a67     	ldr	q7, [x19, x26]
    2828: 4ec418d3     	uzp1.2d	v19, v6, v4
    282c: 6e72de32     	fmul.2d	v18, v17, v18
    2830: 4e72d672     	fadd.2d	v18, v19, v18
    2834: 910042ba     	add	x26, x21, #16
    2838: 3cb76b52     	str	q18, [x26, x23]
    283c: 4ec458c6     	uzp2.2d	v6, v6, v4
    2840: 6e67de27     	fmul.2d	v7, v17, v7
    2844: 4e67d4c6     	fadd.2d	v6, v6, v7
    2848: 91004042     	add	x2, x2, #16
    284c: 3cad6846     	str	q6, [x2, x13]
    2850: 8b1601c2     	add	x2, x14, x22
    2854: d37df042     	lsl	x2, x2, #3
    2858: 3ce26a67     	ldr	q7, [x19, x2]
    285c: 9b0c5902     	madd	x2, x8, x12, x22
    2860: d37df042     	lsl	x2, x2, #3
    2864: 3ce26a66     	ldr	q6, [x19, x2]
    2868: 4ec11852     	uzp1.2d	v18, v2, v1
    286c: 6e67de27     	fmul.2d	v7, v17, v7
    2870: 4e67d647     	fadd.2d	v7, v18, v7
    2874: 8b080f02     	add	x2, x24, x8, lsl #3
    2878: 3cad6b07     	str	q7, [x24, x13]
    287c: 4ec15847     	uzp2.2d	v7, v2, v1
    2880: 6e66de32     	fmul.2d	v18, v17, v6
    2884: 4e72d4e7     	fadd.2d	v7, v7, v18
    2888: 3cad6847     	str	q7, [x2, x13]
    288c: 8b1901d7     	add	x23, x14, x25
    2890: d37df2f7     	lsl	x23, x23, #3
    2894: 3cf76a73     	ldr	q19, [x19, x23]
    2898: 9b0c6517     	madd	x23, x8, x12, x25
    289c: d37df2f7     	lsl	x23, x23, #3
    28a0: 3cf76a72     	ldr	q18, [x19, x23]
    28a4: 4ec51874     	uzp1.2d	v20, v3, v5
    28a8: 6e73de33     	fmul.2d	v19, v17, v19
    28ac: 4e73d693     	fadd.2d	v19, v20, v19
    28b0: 91004317     	add	x23, x24, #16
    28b4: 3cad6af3     	str	q19, [x23, x13]
    28b8: 4ec55873     	uzp2.2d	v19, v3, v5
    28bc: 6e72de32     	fmul.2d	v18, v17, v18
    28c0: 4e72d672     	fadd.2d	v18, v19, v18
    28c4: 91004042     	add	x2, x2, #16
    28c8: 3cad6852     	str	q18, [x2, x13]
    28cc: 910012d6     	add	x22, x22, #4
    28d0: eb1402df     	cmp	x22, x20
    28d4: 54fff383     	b.lo	0x2744 <_mech_compact_f64_products+0xbc4>
    28d8: 360811c8     	tbz	w8, #1, 0x2b10 <_mech_compact_f64_products+0xf90>
    28dc: d37df296     	lsl	x22, x20, #3
    28e0: 8b140c97     	add	x23, x4, x20, lsl #3
    28e4: aa0903f8     	mov	x24, x9
    28e8: 4ea01c01     	mov.16b	v1, v0
    28ec: 4ea01c02     	mov.16b	v2, v0
    28f0: 4ea01c03     	mov.16b	v3, v0
    28f4: 4ea01c04     	mov.16b	v4, v0
    28f8: 4ea01c05     	mov.16b	v5, v0
    28fc: 4ea01c06     	mov.16b	v6, v0
    2900: 4ea01c07     	mov.16b	v7, v0
    2904: 4ea01c12     	mov.16b	v18, v0
    2908: 4ea01c13     	mov.16b	v19, v0
    290c: 4ea01c14     	mov.16b	v20, v0
    2910: 4ea01c15     	mov.16b	v21, v0
    2914: 3dc001f7     	ldr	q23, [x15]
    2918: 3dc005f6     	ldr	q22, [x15, #16]
    291c: 3dc002fa     	ldr	q26, [x23]
    2920: 3dc006f9     	ldr	q25, [x23, #16]
    2924: 3dc00af8     	ldr	q24, [x23, #32]
    2928: d1000718     	sub	x24, x24, #1
    292c: 910081ef     	add	x15, x15, #32
    2930: 8b080ef7     	add	x23, x23, x8, lsl #3
    2934: 4fda92fb     	fmul.2d	v27, v23, v26[0]
    2938: 4e7bd400     	fadd.2d	v0, v0, v27
    293c: 4fda92db     	fmul.2d	v27, v22, v26[0]
    2940: 4e7bd4c6     	fadd.2d	v6, v6, v27
    2944: 4fda9afb     	fmul.2d	v27, v23, v26[1]
    2948: 4e7bd6b5     	fadd.2d	v21, v21, v27
    294c: 4fda9ada     	fmul.2d	v26, v22, v26[1]
    2950: 4e7ad4a5     	fadd.2d	v5, v5, v26
    2954: 4fd992fa     	fmul.2d	v26, v23, v25[0]
    2958: 4e7ad694     	fadd.2d	v20, v20, v26
    295c: 4fd992da     	fmul.2d	v26, v22, v25[0]
    2960: 4e7ad484     	fadd.2d	v4, v4, v26
    2964: 4fd99afa     	fmul.2d	v26, v23, v25[1]
    2968: 4e7ad673     	fadd.2d	v19, v19, v26
    296c: 4fd99ad9     	fmul.2d	v25, v22, v25[1]
    2970: 4e79d463     	fadd.2d	v3, v3, v25
    2974: 4fd892f9     	fmul.2d	v25, v23, v24[0]
    2978: 4e79d652     	fadd.2d	v18, v18, v25
    297c: 4fd892d9     	fmul.2d	v25, v22, v24[0]
    2980: 4e79d442     	fadd.2d	v2, v2, v25
    2984: 4fd89af7     	fmul.2d	v23, v23, v24[1]
    2988: 4e77d4e7     	fadd.2d	v7, v7, v23
    298c: 4fd89ad6     	fmul.2d	v22, v22, v24[1]
    2990: 4e76d421     	fadd.2d	v1, v1, v22
    2994: b5fffc18     	cbnz	x24, 0x2914 <_mech_compact_f64_products+0xd94>
    2998: d37df282     	lsl	x2, x20, #3
    299c: 3ce26a77     	ldr	q23, [x19, x2]
    29a0: 8b140102     	add	x2, x8, x20
    29a4: d37df042     	lsl	x2, x2, #3
    29a8: 3ce26a76     	ldr	q22, [x19, x2]
    29ac: 4ed51818     	uzp1.2d	v24, v0, v21
    29b0: 6e77de37     	fmul.2d	v23, v17, v23
    29b4: 4e77d717     	fadd.2d	v23, v24, v23
    29b8: 8b140eb9     	add	x25, x21, x20, lsl #3
    29bc: 3cb66ab7     	str	q23, [x21, x22]
    29c0: 4ed55815     	uzp2.2d	v21, v0, v21
    29c4: 6e76de36     	fmul.2d	v22, v17, v22
    29c8: 4e76d6b5     	fadd.2d	v21, v21, v22
    29cc: 8b080f2f     	add	x15, x25, x8, lsl #3
    29d0: 3cad6b35     	str	q21, [x25, x13]
    29d4: 91000a97     	add	x23, x20, #2
    29d8: d37df2e2     	lsl	x2, x23, #3
    29dc: 3ce26a76     	ldr	q22, [x19, x2]
    29e0: 8b170102     	add	x2, x8, x23
    29e4: d37df042     	lsl	x2, x2, #3
    29e8: 3ce26a75     	ldr	q21, [x19, x2]
    29ec: 4ed31a97     	uzp1.2d	v23, v20, v19
    29f0: 6e76de36     	fmul.2d	v22, v17, v22
    29f4: 4e76d6f6     	fadd.2d	v22, v23, v22
    29f8: 910042a2     	add	x2, x21, #16
    29fc: 3cb66856     	str	q22, [x2, x22]
    2a00: 4ed35a96     	uzp2.2d	v22, v20, v19
    2a04: 6e75de35     	fmul.2d	v21, v17, v21
    2a08: 4e75d6d5     	fadd.2d	v21, v22, v21
    2a0c: 91004322     	add	x2, x25, #16
    2a10: 3cad6855     	str	q21, [x2, x13]
    2a14: 91001298     	add	x24, x20, #4
    2a18: d37df302     	lsl	x2, x24, #3
    2a1c: 3ce26a77     	ldr	q23, [x19, x2]
    2a20: 8b180102     	add	x2, x8, x24
    2a24: d37df042     	lsl	x2, x2, #3
    2a28: 3ce26a76     	ldr	q22, [x19, x2]
    2a2c: 4ec71a58     	uzp1.2d	v24, v18, v7
    2a30: 6e77de37     	fmul.2d	v23, v17, v23
    2a34: 4e77d717     	fadd.2d	v23, v24, v23
    2a38: 910082a2     	add	x2, x21, #32
    2a3c: 3cb66857     	str	q23, [x2, x22]
    2a40: 4ec75a57     	uzp2.2d	v23, v18, v7
    2a44: 6e76de38     	fmul.2d	v24, v17, v22
    2a48: 4e78d6f7     	fadd.2d	v23, v23, v24
    2a4c: 91008322     	add	x2, x25, #32
    2a50: 3cad6857     	str	q23, [x2, x13]
    2a54: 8b1401c2     	add	x2, x14, x20
    2a58: d37df042     	lsl	x2, x2, #3
    2a5c: 3ce26a79     	ldr	q25, [x19, x2]
    2a60: 9b0c5102     	madd	x2, x8, x12, x20
    2a64: d37df042     	lsl	x2, x2, #3
    2a68: 3ce26a78     	ldr	q24, [x19, x2]
    2a6c: 4ec518da     	uzp1.2d	v26, v6, v5
    2a70: 6e79de39     	fmul.2d	v25, v17, v25
    2a74: 4e79d759     	fadd.2d	v25, v26, v25
    2a78: 8b080df9     	add	x25, x15, x8, lsl #3
    2a7c: 3cad69f9     	str	q25, [x15, x13]
    2a80: 4ec558d9     	uzp2.2d	v25, v6, v5
    2a84: 6e78de3a     	fmul.2d	v26, v17, v24
    2a88: 4e7ad739     	fadd.2d	v25, v25, v26
    2a8c: 3cad6b39     	str	q25, [x25, x13]
    2a90: 8b1701c2     	add	x2, x14, x23
    2a94: d37df042     	lsl	x2, x2, #3
    2a98: 3ce26a7b     	ldr	q27, [x19, x2]
    2a9c: 9b0c5d02     	madd	x2, x8, x12, x23
    2aa0: d37df042     	lsl	x2, x2, #3
    2aa4: 3ce26a7a     	ldr	q26, [x19, x2]
    2aa8: 4ec3189c     	uzp1.2d	v28, v4, v3
    2aac: 6e7bde3b     	fmul.2d	v27, v17, v27
    2ab0: 4e7bd79b     	fadd.2d	v27, v28, v27
    2ab4: 910041e2     	add	x2, x15, #16
    2ab8: 3cad685b     	str	q27, [x2, x13]
    2abc: 4ec3589b     	uzp2.2d	v27, v4, v3
    2ac0: 6e7ade3c     	fmul.2d	v28, v17, v26
    2ac4: 4e7cd77b     	fadd.2d	v27, v27, v28
    2ac8: 91004322     	add	x2, x25, #16
    2acc: 3cad685b     	str	q27, [x2, x13]
    2ad0: 8b1801c2     	add	x2, x14, x24
    2ad4: d37df042     	lsl	x2, x2, #3
    2ad8: 3ce26a7d     	ldr	q29, [x19, x2]
    2adc: 9b0c6102     	madd	x2, x8, x12, x24
    2ae0: d37df042     	lsl	x2, x2, #3
    2ae4: 3ce26a7c     	ldr	q28, [x19, x2]
    2ae8: 4ec1185e     	uzp1.2d	v30, v2, v1
    2aec: 6e7dde3d     	fmul.2d	v29, v17, v29
    2af0: 4e7dd7dd     	fadd.2d	v29, v30, v29
    2af4: 910081e2     	add	x2, x15, #32
    2af8: 3cad685d     	str	q29, [x2, x13]
    2afc: 4ec1585d     	uzp2.2d	v29, v2, v1
    2b00: 6e7cde3e     	fmul.2d	v30, v17, v28
    2b04: 4e7ed7bd     	fadd.2d	v29, v29, v30
    2b08: 91008322     	add	x2, x25, #32
    2b0c: 3cad685d     	str	q29, [x2, x13]
    2b10: 9100114a     	add	x10, x10, #4
    2b14: f95003e2     	ldr	x2, [sp, #8192]
    2b18: eb02015f     	cmp	x10, x2
    2b1c: 54ffc7e3     	b.lo	0x2418 <_mech_compact_f64_products+0x898>
    2b20: 14000237     	b	0x33fc <_mech_compact_f64_products+0x187c>
    2b24: d280000a     	mov	x10, #0
    2b28: f91007ea     	str	x10, [sp, #8200]
    2b2c: 927ff8eb     	and	x11, x7, #0xfffffffffffffffe
    2b30: d280006c     	mov	x12, #3
    2b34: 9e6701a0     	fmov	d0, x13
    2b38: 4e080400     	dup.2d	v0, v0[0]
    2b3c: d37df10d     	lsl	x13, x8, #3
    2b40: 9e6701c1     	fmov	d1, x14
    2b44: 4e080421     	dup.2d	v1, v1[0]
    2b48: 8b08010e     	add	x14, x8, x8
    2b4c: d28000ef     	mov	x15, #7
    2b50: d280001c     	mov	x28, #0
    2b54: f95007ea     	ldr	x10, [sp, #8200]
    2b58: 9b077d42     	mul	x2, x10, x7
    2b5c: 8b020c34     	add	x20, x1, x2, lsl #3
    2b60: 8b070e95     	add	x21, x20, x7, lsl #3
    2b64: 8b070eb6     	add	x22, x21, x7, lsl #3
    2b68: 8b070ed7     	add	x23, x22, x7, lsl #3
    2b6c: 8b070ef8     	add	x24, x23, x7, lsl #3
    2b70: 8b070f19     	add	x25, x24, x7, lsl #3
    2b74: 8b070f3a     	add	x26, x25, x7, lsl #3
    2b78: 8b070f5b     	add	x27, x26, x7, lsl #3
    2b7c: 910003f3     	mov	x19, sp
    2b80: b40004ab     	cbz	x11, 0x2c14 <_mech_compact_f64_products+0x1094>
    2b84: d37df382     	lsl	x2, x28, #3
    2b88: 3ce26a90     	ldr	q16, [x20, x2]
    2b8c: 3ce26ab1     	ldr	q17, [x21, x2]
    2b90: 3ce26ac6     	ldr	q6, [x22, x2]
    2b94: 3ce26ae7     	ldr	q7, [x23, x2]
    2b98: 3ce26b04     	ldr	q4, [x24, x2]
    2b9c: 3ce26b25     	ldr	q5, [x25, x2]
    2ba0: 3ce26b42     	ldr	q2, [x26, x2]
    2ba4: 3ce26b63     	ldr	q3, [x27, x2]
    2ba8: 4ed11a12     	uzp1.2d	v18, v16, v17
    2bac: d37ae782     	lsl	x2, x28, #6
    2bb0: 3ca26a72     	str	q18, [x19, x2]
    2bb4: 4ed15a10     	uzp2.2d	v16, v16, v17
    2bb8: 9101026a     	add	x10, x19, #64
    2bbc: 3ca26950     	str	q16, [x10, x2]
    2bc0: 4ec718d0     	uzp1.2d	v16, v6, v7
    2bc4: 9100426a     	add	x10, x19, #16
    2bc8: 3ca26950     	str	q16, [x10, x2]
    2bcc: 4ec758c6     	uzp2.2d	v6, v6, v7
    2bd0: 9101426a     	add	x10, x19, #80
    2bd4: 3ca26946     	str	q6, [x10, x2]
    2bd8: 4ec51886     	uzp1.2d	v6, v4, v5
    2bdc: 9100826a     	add	x10, x19, #32
    2be0: 3ca26946     	str	q6, [x10, x2]
    2be4: 4ec55884     	uzp2.2d	v4, v4, v5
    2be8: 9101826a     	add	x10, x19, #96
    2bec: 3ca26944     	str	q4, [x10, x2]
    2bf0: 4ec31844     	uzp1.2d	v4, v2, v3
    2bf4: 9100c26a     	add	x10, x19, #48
    2bf8: 3ca26944     	str	q4, [x10, x2]
    2bfc: 4ec35842     	uzp2.2d	v2, v2, v3
    2c00: 9101c26a     	add	x10, x19, #112
    2c04: 3ca26942     	str	q2, [x10, x2]
    2c08: 91000b9c     	add	x28, x28, #2
    2c0c: eb0b039f     	cmp	x28, x11
    2c10: 54fffba3     	b.lo	0x2b84 <_mech_compact_f64_products+0x1004>
    2c14: 36000327     	tbz	w7, #0, 0x2c78 <_mech_compact_f64_products+0x10f8>
    2c18: fc6b7a91     	ldr	d17, [x20, x11, lsl #3]
    2c1c: fc6b7ab0     	ldr	d16, [x21, x11, lsl #3]
    2c20: fc6b7ac7     	ldr	d7, [x22, x11, lsl #3]
    2c24: fc6b7ae6     	ldr	d6, [x23, x11, lsl #3]
    2c28: fc6b7b05     	ldr	d5, [x24, x11, lsl #3]
    2c2c: fc6b7b24     	ldr	d4, [x25, x11, lsl #3]
    2c30: fc6b7b43     	ldr	d3, [x26, x11, lsl #3]
    2c34: fc6b7b62     	ldr	d2, [x27, x11, lsl #3]
    2c38: 4e080631     	dup.2d	v17, v17[0]
    2c3c: 6e180611     	mov.d	v17[1], v16[0]
    2c40: d37ae562     	lsl	x2, x11, #6
    2c44: 3ca26a71     	str	q17, [x19, x2]
    2c48: 4e0804e7     	dup.2d	v7, v7[0]
    2c4c: 6e1804c7     	mov.d	v7[1], v6[0]
    2c50: 9100426a     	add	x10, x19, #16
    2c54: 3ca26947     	str	q7, [x10, x2]
    2c58: 4e0804a5     	dup.2d	v5, v5[0]
    2c5c: 6e180485     	mov.d	v5[1], v4[0]
    2c60: 9100826a     	add	x10, x19, #32
    2c64: 3ca26945     	str	q5, [x10, x2]
    2c68: 4e080463     	dup.2d	v3, v3[0]
    2c6c: 6e180443     	mov.d	v3[1], v2[0]
    2c70: 9100c26a     	add	x10, x19, #48
    2c74: 3ca26943     	str	q3, [x10, x2]
    2c78: d2800015     	mov	x21, #0
    2c7c: 4f00e41a     	movi.16b	v26, #0
    2c80: 8b071a78     	add	x24, x19, x7, lsl #6
    2c84: 927ef4d4     	and	x20, x6, #0xfffffffffffffffc
    2c88: 8b150c76     	add	x22, x3, x21, lsl #3
    2c8c: aa0703f7     	mov	x23, x7
    2c90: aa1303f9     	mov	x25, x19
    2c94: 4eba1f42     	mov.16b	v2, v26
    2c98: 4eba1f43     	mov.16b	v3, v26
    2c9c: 4eba1f44     	mov.16b	v4, v26
    2ca0: 4eba1f45     	mov.16b	v5, v26
    2ca4: 4eba1f46     	mov.16b	v6, v26
    2ca8: 4eba1f47     	mov.16b	v7, v26
    2cac: 4eba1f50     	mov.16b	v16, v26
    2cb0: 4eba1f51     	mov.16b	v17, v26
    2cb4: 4eba1f52     	mov.16b	v18, v26
    2cb8: 4eba1f53     	mov.16b	v19, v26
    2cbc: 4eba1f54     	mov.16b	v20, v26
    2cc0: 4eba1f55     	mov.16b	v21, v26
    2cc4: 4eba1f56     	mov.16b	v22, v26
    2cc8: 4eba1f57     	mov.16b	v23, v26
    2ccc: 4eba1f58     	mov.16b	v24, v26
    2cd0: 4eba1f59     	mov.16b	v25, v26
    2cd4: 3dc0033f     	ldr	q31, [x25]
    2cd8: 3dc0073d     	ldr	q29, [x25, #16]
    2cdc: 3dc00b3c     	ldr	q28, [x25, #32]
    2ce0: 3dc00f3b     	ldr	q27, [x25, #48]
    2ce4: 3dc002c8     	ldr	q8, [x22]
    2ce8: 3dc006de     	ldr	q30, [x22, #16]
    2cec: d10006f7     	sub	x23, x23, #1
    2cf0: 91010339     	add	x25, x25, #64
    2cf4: 8b060ed6     	add	x22, x22, x6, lsl #3
    2cf8: 4fc893e9     	fmul.2d	v9, v31, v8[0]
    2cfc: 4e69d739     	fadd.2d	v25, v25, v9
    2d00: 4fc893a9     	fmul.2d	v9, v29, v8[0]
    2d04: 4e69d6b5     	fadd.2d	v21, v21, v9
    2d08: 4fc89389     	fmul.2d	v9, v28, v8[0]
    2d0c: 4e69d631     	fadd.2d	v17, v17, v9
    2d10: 4fc89369     	fmul.2d	v9, v27, v8[0]
    2d14: 4e69d4a5     	fadd.2d	v5, v5, v9
    2d18: 4fc89be9     	fmul.2d	v9, v31, v8[1]
    2d1c: 4e69d718     	fadd.2d	v24, v24, v9
    2d20: 4fc89ba9     	fmul.2d	v9, v29, v8[1]
    2d24: 4e69d694     	fadd.2d	v20, v20, v9
    2d28: 4fc89b89     	fmul.2d	v9, v28, v8[1]
    2d2c: 4e69d610     	fadd.2d	v16, v16, v9
    2d30: 4fc89b68     	fmul.2d	v8, v27, v8[1]
    2d34: 4e68d484     	fadd.2d	v4, v4, v8
    2d38: 4fde93e8     	fmul.2d	v8, v31, v30[0]
    2d3c: 4e68d6f7     	fadd.2d	v23, v23, v8
    2d40: 4fde93a8     	fmul.2d	v8, v29, v30[0]
    2d44: 4e68d673     	fadd.2d	v19, v19, v8
    2d48: 4fde9388     	fmul.2d	v8, v28, v30[0]
    2d4c: 4e68d4e7     	fadd.2d	v7, v7, v8
    2d50: 4fde9368     	fmul.2d	v8, v27, v30[0]
    2d54: 4e68d463     	fadd.2d	v3, v3, v8
    2d58: 4fde9bff     	fmul.2d	v31, v31, v30[1]
    2d5c: 4e7fd6d6     	fadd.2d	v22, v22, v31
    2d60: 4fde9bbd     	fmul.2d	v29, v29, v30[1]
    2d64: 4e7dd652     	fadd.2d	v18, v18, v29
    2d68: 4fde9b9c     	fmul.2d	v28, v28, v30[1]
    2d6c: 4e7cd4c6     	fadd.2d	v6, v6, v28
    2d70: 4fde9b7b     	fmul.2d	v27, v27, v30[1]
    2d74: 4e7bd442     	fadd.2d	v2, v2, v27
    2d78: b5fffaf7     	cbnz	x23, 0x2cd4 <_mech_compact_f64_products+0x1154>
    2d7c: 6e79dc19     	fmul.2d	v25, v0, v25
    2d80: d37ae6b6     	lsl	x22, x21, #6
    2d84: 3cb66b19     	str	q25, [x24, x22]
    2d88: 6e78dc18     	fmul.2d	v24, v0, v24
    2d8c: 91010302     	add	x2, x24, #64
    2d90: 3cb66858     	str	q24, [x2, x22]
    2d94: 6e77dc17     	fmul.2d	v23, v0, v23
    2d98: 91020302     	add	x2, x24, #128
    2d9c: 3cb66857     	str	q23, [x2, x22]
    2da0: 6e76dc16     	fmul.2d	v22, v0, v22
    2da4: 91030302     	add	x2, x24, #192
    2da8: 3cb66856     	str	q22, [x2, x22]
    2dac: 6e75dc15     	fmul.2d	v21, v0, v21
    2db0: 9100430a     	add	x10, x24, #16
    2db4: 3cb66955     	str	q21, [x10, x22]
    2db8: 6e74dc14     	fmul.2d	v20, v0, v20
    2dbc: 9101430a     	add	x10, x24, #80
    2dc0: 3cb66954     	str	q20, [x10, x22]
    2dc4: 6e73dc13     	fmul.2d	v19, v0, v19
    2dc8: 9102430a     	add	x10, x24, #144
    2dcc: 3cb66953     	str	q19, [x10, x22]
    2dd0: 6e72dc12     	fmul.2d	v18, v0, v18
    2dd4: 9103430a     	add	x10, x24, #208
    2dd8: 3cb66952     	str	q18, [x10, x22]
    2ddc: 6e71dc11     	fmul.2d	v17, v0, v17
    2de0: 9100830a     	add	x10, x24, #32
    2de4: 3cb66951     	str	q17, [x10, x22]
    2de8: 6e70dc10     	fmul.2d	v16, v0, v16
    2dec: 9101830a     	add	x10, x24, #96
    2df0: 3cb66950     	str	q16, [x10, x22]
    2df4: 6e67dc10     	fmul.2d	v16, v0, v7
    2df8: 9102830a     	add	x10, x24, #160
    2dfc: 3cb66950     	str	q16, [x10, x22]
    2e00: 6e66dc10     	fmul.2d	v16, v0, v6
    2e04: 9103830a     	add	x10, x24, #224
    2e08: 3cb66950     	str	q16, [x10, x22]
    2e0c: 6e65dc10     	fmul.2d	v16, v0, v5
    2e10: 9100c302     	add	x2, x24, #48
    2e14: 3cb66850     	str	q16, [x2, x22]
    2e18: 6e64dc10     	fmul.2d	v16, v0, v4
    2e1c: 9101c302     	add	x2, x24, #112
    2e20: 3cb66850     	str	q16, [x2, x22]
    2e24: 6e63dc10     	fmul.2d	v16, v0, v3
    2e28: 9102c302     	add	x2, x24, #176
    2e2c: 3cb66850     	str	q16, [x2, x22]
    2e30: 6e62dc10     	fmul.2d	v16, v0, v2
    2e34: 9103c302     	add	x2, x24, #240
    2e38: 3cb66850     	str	q16, [x2, x22]
    2e3c: 910012b5     	add	x21, x21, #4
    2e40: eb1402bf     	cmp	x21, x20
    2e44: 54fff223     	b.lo	0x2c88 <_mech_compact_f64_products+0x1108>
    2e48: 36080786     	tbz	w6, #1, 0x2f38 <_mech_compact_f64_products+0x13b8>
    2e4c: 8b140c75     	add	x21, x3, x20, lsl #3
    2e50: aa0703f6     	mov	x22, x7
    2e54: 4eba1f42     	mov.16b	v2, v26
    2e58: 4eba1f43     	mov.16b	v3, v26
    2e5c: 4eba1f44     	mov.16b	v4, v26
    2e60: 4eba1f45     	mov.16b	v5, v26
    2e64: 4eba1f46     	mov.16b	v6, v26
    2e68: 4eba1f47     	mov.16b	v7, v26
    2e6c: 4eba1f50     	mov.16b	v16, v26
    2e70: 4eba1f51     	mov.16b	v17, v26
    2e74: 3dc00279     	ldr	q25, [x19]
    2e78: 3dc00678     	ldr	q24, [x19, #16]
    2e7c: 3dc00a76     	ldr	q22, [x19, #32]
    2e80: 3dc00e75     	ldr	q21, [x19, #48]
    2e84: 3dc002b7     	ldr	q23, [x21]
    2e88: d10006d6     	sub	x22, x22, #1
    2e8c: 91010273     	add	x19, x19, #64
    2e90: 8b060eb5     	add	x21, x21, x6, lsl #3
    2e94: 4fd7933b     	fmul.2d	v27, v25, v23[0]
    2e98: 4e7bd631     	fadd.2d	v17, v17, v27
    2e9c: 4fd7931b     	fmul.2d	v27, v24, v23[0]
    2ea0: 4e7bd4e7     	fadd.2d	v7, v7, v27
    2ea4: 4fd792db     	fmul.2d	v27, v22, v23[0]
    2ea8: 4e7bd4a5     	fadd.2d	v5, v5, v27
    2eac: 4fd792bb     	fmul.2d	v27, v21, v23[0]
    2eb0: 4e7bd463     	fadd.2d	v3, v3, v27
    2eb4: 4fd79b39     	fmul.2d	v25, v25, v23[1]
    2eb8: 4e79d610     	fadd.2d	v16, v16, v25
    2ebc: 4fd79b18     	fmul.2d	v24, v24, v23[1]
    2ec0: 4e78d4c6     	fadd.2d	v6, v6, v24
    2ec4: 4fd79ad6     	fmul.2d	v22, v22, v23[1]
    2ec8: 4e76d484     	fadd.2d	v4, v4, v22
    2ecc: 4fd79ab5     	fmul.2d	v21, v21, v23[1]
    2ed0: 4e75d442     	fadd.2d	v2, v2, v21
    2ed4: b5fffd16     	cbnz	x22, 0x2e74 <_mech_compact_f64_products+0x12f4>
    2ed8: 6e71dc17     	fmul.2d	v23, v0, v17
    2edc: d37ae682     	lsl	x2, x20, #6
    2ee0: 3ca26b17     	str	q23, [x24, x2]
    2ee4: 6e70dc18     	fmul.2d	v24, v0, v16
    2ee8: 9101030a     	add	x10, x24, #64
    2eec: 3ca26958     	str	q24, [x10, x2]
    2ef0: 6e67dc19     	fmul.2d	v25, v0, v7
    2ef4: 9100430a     	add	x10, x24, #16
    2ef8: 3ca26959     	str	q25, [x10, x2]
    2efc: 6e66dc1b     	fmul.2d	v27, v0, v6
    2f00: 9101430a     	add	x10, x24, #80
    2f04: 3ca2695b     	str	q27, [x10, x2]
    2f08: 6e65dc1b     	fmul.2d	v27, v0, v5
    2f0c: 9100830a     	add	x10, x24, #32
    2f10: 3ca2695b     	str	q27, [x10, x2]
    2f14: 6e64dc1c     	fmul.2d	v28, v0, v4
    2f18: 9101830a     	add	x10, x24, #96
    2f1c: 3ca2695c     	str	q28, [x10, x2]
    2f20: 6e63dc1d     	fmul.2d	v29, v0, v3
    2f24: 9100c30a     	add	x10, x24, #48
    2f28: 3ca2695d     	str	q29, [x10, x2]
    2f2c: 6e62dc1e     	fmul.2d	v30, v0, v2
    2f30: 9101c30a     	add	x10, x24, #112
    2f34: 3ca2695e     	str	q30, [x10, x2]
    2f38: d2800017     	mov	x23, #0
    2f3c: f95007ea     	ldr	x10, [sp, #8200]
    2f40: 9b087d42     	mul	x2, x10, x8
    2f44: 8b020cb3     	add	x19, x5, x2, lsl #3
    2f48: 8b020c16     	add	x22, x0, x2, lsl #3
    2f4c: d28000b5     	mov	x21, #5
    2f50: d28000d4     	mov	x20, #6
    2f54: d37df2fa     	lsl	x26, x23, #3
    2f58: 8b170c99     	add	x25, x4, x23, lsl #3
    2f5c: aa0903fb     	mov	x27, x9
    2f60: aa1803fc     	mov	x28, x24
    2f64: 4eba1f42     	mov.16b	v2, v26
    2f68: 4eba1f43     	mov.16b	v3, v26
    2f6c: 4eba1f44     	mov.16b	v4, v26
    2f70: 4eba1f45     	mov.16b	v5, v26
    2f74: 4eba1f46     	mov.16b	v6, v26
    2f78: 4eba1f47     	mov.16b	v7, v26
    2f7c: 4eba1f50     	mov.16b	v16, v26
    2f80: 4eba1f51     	mov.16b	v17, v26
    2f84: 4eba1f52     	mov.16b	v18, v26
    2f88: 4eba1f53     	mov.16b	v19, v26
    2f8c: 4eba1f54     	mov.16b	v20, v26
    2f90: 4eba1f55     	mov.16b	v21, v26
    2f94: 4eba1f56     	mov.16b	v22, v26
    2f98: 4eba1f57     	mov.16b	v23, v26
    2f9c: 4eba1f58     	mov.16b	v24, v26
    2fa0: 4eba1f59     	mov.16b	v25, v26
    2fa4: 3dc0039f     	ldr	q31, [x28]
    2fa8: 3dc0079d     	ldr	q29, [x28, #16]
    2fac: 3dc00b9c     	ldr	q28, [x28, #32]
    2fb0: 3dc00f9b     	ldr	q27, [x28, #48]
    2fb4: 3dc00328     	ldr	q8, [x25]
    2fb8: 3dc0073e     	ldr	q30, [x25, #16]
    2fbc: d100077b     	sub	x27, x27, #1
    2fc0: 9101039c     	add	x28, x28, #64
    2fc4: 8b080f39     	add	x25, x25, x8, lsl #3
    2fc8: 4fc893e9     	fmul.2d	v9, v31, v8[0]
    2fcc: 4e69d739     	fadd.2d	v25, v25, v9
    2fd0: 4fc893a9     	fmul.2d	v9, v29, v8[0]
    2fd4: 4e69d6b5     	fadd.2d	v21, v21, v9
    2fd8: 4fc89389     	fmul.2d	v9, v28, v8[0]
    2fdc: 4e69d631     	fadd.2d	v17, v17, v9
    2fe0: 4fc89369     	fmul.2d	v9, v27, v8[0]
    2fe4: 4e69d4a5     	fadd.2d	v5, v5, v9
    2fe8: 4fc89be9     	fmul.2d	v9, v31, v8[1]
    2fec: 4e69d718     	fadd.2d	v24, v24, v9
    2ff0: 4fc89ba9     	fmul.2d	v9, v29, v8[1]
    2ff4: 4e69d694     	fadd.2d	v20, v20, v9
    2ff8: 4fc89b89     	fmul.2d	v9, v28, v8[1]
    2ffc: 4e69d610     	fadd.2d	v16, v16, v9
    3000: 4fc89b68     	fmul.2d	v8, v27, v8[1]
    3004: 4e68d484     	fadd.2d	v4, v4, v8
    3008: 4fde93e8     	fmul.2d	v8, v31, v30[0]
    300c: 4e68d6f7     	fadd.2d	v23, v23, v8
    3010: 4fde93a8     	fmul.2d	v8, v29, v30[0]
    3014: 4e68d673     	fadd.2d	v19, v19, v8
    3018: 4fde9388     	fmul.2d	v8, v28, v30[0]
    301c: 4e68d4e7     	fadd.2d	v7, v7, v8
    3020: 4fde9368     	fmul.2d	v8, v27, v30[0]
    3024: 4e68d463     	fadd.2d	v3, v3, v8
    3028: 4fde9bff     	fmul.2d	v31, v31, v30[1]
    302c: 4e7fd6d6     	fadd.2d	v22, v22, v31
    3030: 4fde9bbd     	fmul.2d	v29, v29, v30[1]
    3034: 4e7dd652     	fadd.2d	v18, v18, v29
    3038: 4fde9b9c     	fmul.2d	v28, v28, v30[1]
    303c: 4e7cd4c6     	fadd.2d	v6, v6, v28
    3040: 4fde9b7b     	fmul.2d	v27, v27, v30[1]
    3044: 4e7bd442     	fadd.2d	v2, v2, v27
    3048: b5fffafb     	cbnz	x27, 0x2fa4 <_mech_compact_f64_products+0x1424>
    304c: d37df2e2     	lsl	x2, x23, #3
    3050: 3ce26a7c     	ldr	q28, [x19, x2]
    3054: 8b170102     	add	x2, x8, x23
    3058: d37df042     	lsl	x2, x2, #3
    305c: 3ce26a7b     	ldr	q27, [x19, x2]
    3060: 4ed81b3d     	uzp1.2d	v29, v25, v24
    3064: 6e7cdc3c     	fmul.2d	v28, v1, v28
    3068: 4e7cd7bc     	fadd.2d	v28, v29, v28
    306c: 8b170ec2     	add	x2, x22, x23, lsl #3
    3070: 3cba6adc     	str	q28, [x22, x26]
    3074: 4ed85b38     	uzp2.2d	v24, v25, v24
    3078: 6e7bdc39     	fmul.2d	v25, v1, v27
    307c: 4e79d718     	fadd.2d	v24, v24, v25
    3080: 8b080c5b     	add	x27, x2, x8, lsl #3
    3084: 3cad6858     	str	q24, [x2, x13]
    3088: 91000af9     	add	x25, x23, #2
    308c: d37df33c     	lsl	x28, x25, #3
    3090: 3cfc6a79     	ldr	q25, [x19, x28]
    3094: 8b19011c     	add	x28, x8, x25
    3098: d37df39c     	lsl	x28, x28, #3
    309c: 3cfc6a78     	ldr	q24, [x19, x28]
    30a0: 4ed61afb     	uzp1.2d	v27, v23, v22
    30a4: 6e79dc39     	fmul.2d	v25, v1, v25
    30a8: 4e79d779     	fadd.2d	v25, v27, v25
    30ac: 910042dc     	add	x28, x22, #16
    30b0: 3cba6b99     	str	q25, [x28, x26]
    30b4: 4ed65af6     	uzp2.2d	v22, v23, v22
    30b8: 6e78dc37     	fmul.2d	v23, v1, v24
    30bc: 4e77d6d6     	fadd.2d	v22, v22, v23
    30c0: 91004042     	add	x2, x2, #16
    30c4: 3cad6856     	str	q22, [x2, x13]
    30c8: 8b1701c2     	add	x2, x14, x23
    30cc: d37df042     	lsl	x2, x2, #3
    30d0: 3ce26a77     	ldr	q23, [x19, x2]
    30d4: 9b0c5d02     	madd	x2, x8, x12, x23
    30d8: d37df042     	lsl	x2, x2, #3
    30dc: 3ce26a76     	ldr	q22, [x19, x2]
    30e0: 4ed41ab8     	uzp1.2d	v24, v21, v20
    30e4: 6e77dc37     	fmul.2d	v23, v1, v23
    30e8: 4e77d717     	fadd.2d	v23, v24, v23
    30ec: 8b080f62     	add	x2, x27, x8, lsl #3
    30f0: 3cad6b77     	str	q23, [x27, x13]
    30f4: 4ed45ab4     	uzp2.2d	v20, v21, v20
    30f8: 6e76dc35     	fmul.2d	v21, v1, v22
    30fc: 4e75d694     	fadd.2d	v20, v20, v21
    3100: 8b080c5a     	add	x26, x2, x8, lsl #3
    3104: 3cad6854     	str	q20, [x2, x13]
    3108: 8b1901dc     	add	x28, x14, x25
    310c: d37df39c     	lsl	x28, x28, #3
    3110: 3cfc6a75     	ldr	q21, [x19, x28]
    3114: 9b0c651c     	madd	x28, x8, x12, x25
    3118: d37df39c     	lsl	x28, x28, #3
    311c: 3cfc6a74     	ldr	q20, [x19, x28]
    3120: 4ed21a76     	uzp1.2d	v22, v19, v18
    3124: 6e75dc35     	fmul.2d	v21, v1, v21
    3128: 4e75d6d5     	fadd.2d	v21, v22, v21
    312c: 9100437b     	add	x27, x27, #16
    3130: 3cad6b75     	str	q21, [x27, x13]
    3134: 4ed25a72     	uzp2.2d	v18, v19, v18
    3138: 6e74dc33     	fmul.2d	v19, v1, v20
    313c: 4e73d652     	fadd.2d	v18, v18, v19
    3140: 91004042     	add	x2, x2, #16
    3144: 3cad6852     	str	q18, [x2, x13]
    3148: 8b080ae2     	add	x2, x23, x8, lsl #2
    314c: d37df042     	lsl	x2, x2, #3
    3150: 3ce26a73     	ldr	q19, [x19, x2]
    3154: 9b155d02     	madd	x2, x8, x21, x23
    3158: d37df042     	lsl	x2, x2, #3
    315c: 3ce26a72     	ldr	q18, [x19, x2]
    3160: 4ed01a34     	uzp1.2d	v20, v17, v16
    3164: 6e73dc33     	fmul.2d	v19, v1, v19
    3168: 4e73d693     	fadd.2d	v19, v20, v19
    316c: 8b080f42     	add	x2, x26, x8, lsl #3
    3170: 3cad6b53     	str	q19, [x26, x13]
    3174: 4ed05a30     	uzp2.2d	v16, v17, v16
    3178: 6e72dc31     	fmul.2d	v17, v1, v18
    317c: 4e71d610     	fadd.2d	v16, v16, v17
    3180: 8b080c5b     	add	x27, x2, x8, lsl #3
    3184: 3cad6850     	str	q16, [x2, x13]
    3188: 8b080b3c     	add	x28, x25, x8, lsl #2
    318c: d37df39c     	lsl	x28, x28, #3
    3190: 3cfc6a71     	ldr	q17, [x19, x28]
    3194: 9b15651c     	madd	x28, x8, x21, x25
    3198: d37df39c     	lsl	x28, x28, #3
    319c: 3cfc6a70     	ldr	q16, [x19, x28]
    31a0: 4ec618f2     	uzp1.2d	v18, v7, v6
    31a4: 6e71dc31     	fmul.2d	v17, v1, v17
    31a8: 4e71d651     	fadd.2d	v17, v18, v17
    31ac: 9100435a     	add	x26, x26, #16
    31b0: 3cad6b51     	str	q17, [x26, x13]
    31b4: 4ec658e6     	uzp2.2d	v6, v7, v6
    31b8: 6e70dc27     	fmul.2d	v7, v1, v16
    31bc: 4e67d4c6     	fadd.2d	v6, v6, v7
    31c0: 91004042     	add	x2, x2, #16
    31c4: 3cad6846     	str	q6, [x2, x13]
    31c8: 9b145d02     	madd	x2, x8, x20, x23
    31cc: d37df042     	lsl	x2, x2, #3
    31d0: 3ce26a67     	ldr	q7, [x19, x2]
    31d4: 9b0f5d02     	madd	x2, x8, x15, x23
    31d8: d37df042     	lsl	x2, x2, #3
    31dc: 3ce26a66     	ldr	q6, [x19, x2]
    31e0: 4ec418b0     	uzp1.2d	v16, v5, v4
    31e4: 6e67dc27     	fmul.2d	v7, v1, v7
    31e8: 4e67d607     	fadd.2d	v7, v16, v7
    31ec: 8b080f62     	add	x2, x27, x8, lsl #3
    31f0: 3cad6b67     	str	q7, [x27, x13]
    31f4: 4ec458a4     	uzp2.2d	v4, v5, v4
    31f8: 6e66dc25     	fmul.2d	v5, v1, v6
    31fc: 4e65d484     	fadd.2d	v4, v4, v5
    3200: 3cad6844     	str	q4, [x2, x13]
    3204: 9b14651a     	madd	x26, x8, x20, x25
    3208: d37df35a     	lsl	x26, x26, #3
    320c: 3cfa6a65     	ldr	q5, [x19, x26]
    3210: 9b0f6519     	madd	x25, x8, x15, x25
    3214: d37df339     	lsl	x25, x25, #3
    3218: 3cf96a64     	ldr	q4, [x19, x25]
    321c: 4ec21866     	uzp1.2d	v6, v3, v2
    3220: 6e65dc25     	fmul.2d	v5, v1, v5
    3224: 4e65d4c5     	fadd.2d	v5, v6, v5
    3228: 91004379     	add	x25, x27, #16
    322c: 3cad6b25     	str	q5, [x25, x13]
    3230: 4ec25862     	uzp2.2d	v2, v3, v2
    3234: 6e64dc23     	fmul.2d	v3, v1, v4
    3238: 4e63d442     	fadd.2d	v2, v2, v3
    323c: 91004042     	add	x2, x2, #16
    3240: 3cad6842     	str	q2, [x2, x13]
    3244: 910012f7     	add	x23, x23, #4
    3248: 927ef502     	and	x2, x8, #0xfffffffffffffffc
    324c: eb0202ff     	cmp	x23, x2
    3250: 54ffe823     	b.lo	0x2f54 <_mech_compact_f64_products+0x13d4>
    3254: 36080c88     	tbz	w8, #1, 0x33e4 <_mech_compact_f64_products+0x1864>
    3258: 927ef519     	and	x25, x8, #0xfffffffffffffffc
    325c: d37df33a     	lsl	x26, x25, #3
    3260: 8b190c97     	add	x23, x4, x25, lsl #3
    3264: aa0903fb     	mov	x27, x9
    3268: 4eba1f42     	mov.16b	v2, v26
    326c: 4eba1f43     	mov.16b	v3, v26
    3270: 4eba1f44     	mov.16b	v4, v26
    3274: 4eba1f45     	mov.16b	v5, v26
    3278: 4eba1f46     	mov.16b	v6, v26
    327c: 4eba1f47     	mov.16b	v7, v26
    3280: 4eba1f50     	mov.16b	v16, v26
    3284: 3dc00315     	ldr	q21, [x24]
    3288: 3dc00714     	ldr	q20, [x24, #16]
    328c: 3dc00b12     	ldr	q18, [x24, #32]
    3290: 3dc00f11     	ldr	q17, [x24, #48]
    3294: 3dc002f3     	ldr	q19, [x23]
    3298: d100077b     	sub	x27, x27, #1
    329c: 91010318     	add	x24, x24, #64
    32a0: 8b080ef7     	add	x23, x23, x8, lsl #3
    32a4: 4fd392b6     	fmul.2d	v22, v21, v19[0]
    32a8: 4e76d75a     	fadd.2d	v26, v26, v22
    32ac: 4fd39296     	fmul.2d	v22, v20, v19[0]
    32b0: 4e76d4e7     	fadd.2d	v7, v7, v22
    32b4: 4fd39256     	fmul.2d	v22, v18, v19[0]
    32b8: 4e76d4a5     	fadd.2d	v5, v5, v22
    32bc: 4fd39236     	fmul.2d	v22, v17, v19[0]
    32c0: 4e76d463     	fadd.2d	v3, v3, v22
    32c4: 4fd39ab5     	fmul.2d	v21, v21, v19[1]
    32c8: 4e75d610     	fadd.2d	v16, v16, v21
    32cc: 4fd39a94     	fmul.2d	v20, v20, v19[1]
    32d0: 4e74d4c6     	fadd.2d	v6, v6, v20
    32d4: 4fd39a52     	fmul.2d	v18, v18, v19[1]
    32d8: 4e72d484     	fadd.2d	v4, v4, v18
    32dc: 4fd39a31     	fmul.2d	v17, v17, v19[1]
    32e0: 4e71d442     	fadd.2d	v2, v2, v17
    32e4: b5fffd1b     	cbnz	x27, 0x3284 <_mech_compact_f64_products+0x1704>
    32e8: 927ef517     	and	x23, x8, #0xfffffffffffffffc
    32ec: d37df2e2     	lsl	x2, x23, #3
    32f0: 3ce26a72     	ldr	q18, [x19, x2]
    32f4: 8b170102     	add	x2, x8, x23
    32f8: d37df042     	lsl	x2, x2, #3
    32fc: 3ce26a71     	ldr	q17, [x19, x2]
    3300: 4ed01b53     	uzp1.2d	v19, v26, v16
    3304: 6e72dc32     	fmul.2d	v18, v1, v18
    3308: 4e72d672     	fadd.2d	v18, v19, v18
    330c: 8b190ed8     	add	x24, x22, x25, lsl #3
    3310: 3cba6ad2     	str	q18, [x22, x26]
    3314: 4ed05b50     	uzp2.2d	v16, v26, v16
    3318: 6e71dc31     	fmul.2d	v17, v1, v17
    331c: 4e71d610     	fadd.2d	v16, v16, v17
    3320: 8b080f02     	add	x2, x24, x8, lsl #3
    3324: 3cad6b10     	str	q16, [x24, x13]
    3328: 8b1701d6     	add	x22, x14, x23
    332c: d37df2d6     	lsl	x22, x22, #3
    3330: 3cf66a71     	ldr	q17, [x19, x22]
    3334: 9b0c5d16     	madd	x22, x8, x12, x23
    3338: d37df2d6     	lsl	x22, x22, #3
    333c: 3cf66a70     	ldr	q16, [x19, x22]
    3340: 4ec618f2     	uzp1.2d	v18, v7, v6
    3344: 6e71dc31     	fmul.2d	v17, v1, v17
    3348: 4e71d651     	fadd.2d	v17, v18, v17
    334c: 8b080c56     	add	x22, x2, x8, lsl #3
    3350: 3cad6851     	str	q17, [x2, x13]
    3354: 4ec658e6     	uzp2.2d	v6, v7, v6
    3358: 6e70dc27     	fmul.2d	v7, v1, v16
    335c: 4e67d4c6     	fadd.2d	v6, v6, v7
    3360: 8b080ec2     	add	x2, x22, x8, lsl #3
    3364: 3cad6ac6     	str	q6, [x22, x13]
    3368: 8b080af6     	add	x22, x23, x8, lsl #2
    336c: d37df2d6     	lsl	x22, x22, #3
    3370: 3cf66a67     	ldr	q7, [x19, x22]
    3374: 9b155d15     	madd	x21, x8, x21, x23
    3378: d37df2b5     	lsl	x21, x21, #3
    337c: 3cf56a66     	ldr	q6, [x19, x21]
    3380: 4ec418b0     	uzp1.2d	v16, v5, v4
    3384: 6e67dc27     	fmul.2d	v7, v1, v7
    3388: 4e67d607     	fadd.2d	v7, v16, v7
    338c: 8b080c55     	add	x21, x2, x8, lsl #3
    3390: 3cad6847     	str	q7, [x2, x13]
    3394: 4ec458a4     	uzp2.2d	v4, v5, v4
    3398: 6e66dc25     	fmul.2d	v5, v1, v6
    339c: 4e65d484     	fadd.2d	v4, v4, v5
    33a0: 8b080ea2     	add	x2, x21, x8, lsl #3
    33a4: 3cad6aa4     	str	q4, [x21, x13]
    33a8: 9b145d14     	madd	x20, x8, x20, x23
    33ac: d37df294     	lsl	x20, x20, #3
    33b0: 3cf46a65     	ldr	q5, [x19, x20]
    33b4: 9b0f5d14     	madd	x20, x8, x15, x23
    33b8: d37df294     	lsl	x20, x20, #3
    33bc: 3cf46a64     	ldr	q4, [x19, x20]
    33c0: 4ec21866     	uzp1.2d	v6, v3, v2
    33c4: 6e65dc25     	fmul.2d	v5, v1, v5
    33c8: 4e65d4c5     	fadd.2d	v5, v6, v5
    33cc: 8b080c53     	add	x19, x2, x8, lsl #3
    33d0: 3cad6845     	str	q5, [x2, x13]
    33d4: 4ec25865     	uzp2.2d	v5, v3, v2
    33d8: 6e64dc24     	fmul.2d	v4, v1, v4
    33dc: 4e64d4a4     	fadd.2d	v4, v5, v4
    33e0: 3cad6a64     	str	q4, [x19, x13]
    33e4: 9100214a     	add	x10, x10, #8
    33e8: f95003e2     	ldr	x2, [sp, #8192]
    33ec: eb02015f     	cmp	x10, x2
    33f0: 54000062     	b.hs	0x33fc <_mech_compact_f64_products+0x187c>
    33f4: f91007ea     	str	x10, [sp, #8200]
    33f8: 17fffdd6     	b	0x2b50 <_mech_compact_f64_products+0xfd0>
    33fc: d2840210     	mov	x16, #8208
    3400: 8b3063ff     	add	sp, sp, x16
    3404: 6cc127e8     	ldp	d8, d9, [sp], #16
    3408: a8c153f3     	ldp	x19, x20, [sp], #16
    340c: a8c15bf5     	ldp	x21, x22, [sp], #16
    3410: a8c163f7     	ldp	x23, x24, [sp], #16
    3414: a8c16bf9     	ldp	x25, x26, [sp], #16
    3418: a8c173fb     	ldp	x27, x28, [sp], #16
    341c: a8c17bfd     	ldp	x29, x30, [sp], #16
    3420: d65f0fff     	retab
		...
