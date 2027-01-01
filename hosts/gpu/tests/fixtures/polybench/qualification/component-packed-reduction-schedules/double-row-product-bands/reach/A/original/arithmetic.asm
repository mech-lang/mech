
/private/tmp/mech-polybench-optimization/projection-triangular-seed-loop/full/entry/2mm/original/entry.o:	file format mach-o arm64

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
    1ba0: d1400bff     	sub	sp, sp, #2, lsl #12     ; =8192
    1ba4: f940001b     	ldr	x27, [x0]
    1ba8: f9400403     	ldr	x3, [x0, #8]
    1bac: f9400804     	ldr	x4, [x0, #16]
    1bb0: f9400c05     	ldr	x5, [x0, #24]
    1bb4: f940100e     	ldr	x14, [x0, #32]
    1bb8: f940140d     	ldr	x13, [x0, #40]
    1bbc: f9401c06     	ldr	x6, [x0, #56]
    1bc0: f9402007     	ldr	x7, [x0, #64]
    1bc4: f9402808     	ldr	x8, [x0, #80]
    1bc8: f9402c09     	ldr	x9, [x0, #88]
    1bcc: f100005f     	cmp	x2, #0
    1bd0: 9a9f07ea     	cset	x10, ne
    1bd4: 92400440     	and	x0, x2, #0x3
    1bd8: f100001f     	cmp	x0, #0
    1bdc: 9a9f17eb     	cset	x11, eq
    1be0: 0a0b014b     	and	w11, w10, w11
    1be4: d10004ec     	sub	x12, x7, #1
    1be8: f100819f     	cmp	x12, #32
    1bec: 9a9f27ec     	cset	x12, lo
    1bf0: 0a0c016b     	and	w11, w11, w12
    1bf4: f10030df     	cmp	x6, #12
    1bf8: 9a9f37ec     	cset	x12, hs
    1bfc: f10080df     	cmp	x6, #32
    1c00: 9a9f87ef     	cset	x15, ls
    1c04: 0a0f018c     	and	w12, w12, w15
    1c08: f100311f     	cmp	x8, #12
    1c0c: 9a9f37ef     	cset	x15, hs
    1c10: aa0800c0     	orr	x0, x6, x8
    1c14: 92400000     	and	x0, x0, #0x1
    1c18: f100001f     	cmp	x0, #0
    1c1c: 9a9f17e0     	cset	x0, eq
    1c20: 0a0001ef     	and	w15, w15, w0
    1c24: 0a0f018c     	and	w12, w12, w15
    1c28: 0a0c016b     	and	w11, w11, w12
    1c2c: 8b0600ec     	add	x12, x7, x6
    1c30: f104019f     	cmp	x12, #256
    1c34: 9a9f87ec     	cset	x12, ls
    1c38: 0a0c016b     	and	w11, w11, w12
    1c3c: 53001d6b     	uxtb	w11, w11
    1c40: b5003a2b     	cbnz	x11, 0x2384 <_mech_compact_f64_products+0x804>
    1c44: f10000df     	cmp	x6, #0
    1c48: 9a9f07eb     	cset	x11, ne
    1c4c: f100011f     	cmp	x8, #0
    1c50: 9a9f07ec     	cset	x12, ne
    1c54: 2a0c016b     	orr	w11, w11, w12
    1c58: 0a0b014a     	and	w10, w10, w11
    1c5c: 53001d4a     	uxtb	w10, w10
    1c60: b400726a     	cbz	x10, 0x2aac <_mech_compact_f64_products+0xf2c>
    1c64: d280000a     	mov	x10, #0
    1c68: 9e6701b0     	fmov	d16, x13
    1c6c: d37df10c     	lsl	x12, x8, #3
    1c70: 910003ed     	mov	x13, sp
    1c74: 4f00e411     	movi.16b	v17, #0
    1c78: 4e080612     	dup.2d	v18, v16[0]
    1c7c: 9e6701d3     	fmov	d19, x14
    1c80: d37df0ce     	lsl	x14, x6, #3
    1c84: 4e080674     	dup.2d	v20, v19[0]
    1c88: eb02015f     	cmp	x10, x2
    1c8c: 54007102     	b.hs	0x2aac <_mech_compact_f64_products+0xf2c>
    1c90: cb0a0040     	sub	x0, x2, x10
    1c94: f100101f     	cmp	x0, #4
    1c98: 54001d22     	b.hs	0x203c <_mech_compact_f64_products+0x4bc>
    1c9c: f100081f     	cmp	x0, #2
    1ca0: 54000c22     	b.hs	0x1e24 <_mech_compact_f64_products+0x2a4>
    1ca4: d280000b     	mov	x11, #0
    1ca8: eb06017f     	cmp	x11, x6
    1cac: 540006a3     	b.lo	0x1d80 <_mech_compact_f64_products+0x200>
    1cb0: d280000b     	mov	x11, #0
    1cb4: eb08017f     	cmp	x11, x8
    1cb8: 54000063     	b.lo	0x1cc4 <_mech_compact_f64_products+0x144>
    1cbc: 9100054a     	add	x10, x10, #1
    1cc0: 17fffff2     	b	0x1c88 <_mech_compact_f64_products+0x108>
    1cc4: cb0b0100     	sub	x0, x8, x11
    1cc8: f100081f     	cmp	x0, #2
    1ccc: 540002c2     	b.hs	0x1d24 <_mech_compact_f64_products+0x1a4>
    1cd0: d280000f     	mov	x15, #0
    1cd4: 0f000400     	movi.2s	v0, #0
    1cd8: eb0901ff     	cmp	x15, x9
    1cdc: 54000143     	b.lo	0x1d04 <_mech_compact_f64_products+0x184>
    1ce0: 9b087d40     	mul	x0, x10, x8
    1ce4: 8b000caf     	add	x15, x5, x0, lsl #3
    1ce8: fc6b79e1     	ldr	d1, [x15, x11, lsl #3]
    1cec: 1e610a01     	fmul	d1, d16, d1
    1cf0: 1e612800     	fadd	d0, d0, d1
    1cf4: 8b000c20     	add	x0, x1, x0, lsl #3
    1cf8: fc2b7800     	str	d0, [x0, x11, lsl #3]
    1cfc: 9100056b     	add	x11, x11, #1
    1d00: 17ffffed     	b	0x1cb4 <_mech_compact_f64_products+0x134>
    1d04: 8b0b0c80     	add	x0, x4, x11, lsl #3
    1d08: 9b0c7df3     	mul	x19, x15, x12
    1d0c: fc736801     	ldr	d1, [x0, x19]
    1d10: fc6f79a2     	ldr	d2, [x13, x15, lsl #3]
    1d14: 910005ef     	add	x15, x15, #1
    1d18: 1e610841     	fmul	d1, d2, d1
    1d1c: 1e612800     	fadd	d0, d0, d1
    1d20: 17ffffee     	b	0x1cd8 <_mech_compact_f64_products+0x158>
    1d24: d280000f     	mov	x15, #0
    1d28: 4eb11e35     	mov.16b	v21, v17
    1d2c: eb0901ff     	cmp	x15, x9
    1d30: 54000163     	b.lo	0x1d5c <_mech_compact_f64_products+0x1dc>
    1d34: 9b087d40     	mul	x0, x10, x8
    1d38: 8b000cb3     	add	x19, x5, x0, lsl #3
    1d3c: d37df16f     	lsl	x15, x11, #3
    1d40: 3cef6a60     	ldr	q0, [x19, x15]
    1d44: 6e60de40     	fmul.2d	v0, v18, v0
    1d48: 4e60d6a0     	fadd.2d	v0, v21, v0
    1d4c: 8b000c20     	add	x0, x1, x0, lsl #3
    1d50: 3caf6800     	str	q0, [x0, x15]
    1d54: 9100096b     	add	x11, x11, #2
    1d58: 17ffffd7     	b	0x1cb4 <_mech_compact_f64_products+0x134>
    1d5c: 8b0b0c80     	add	x0, x4, x11, lsl #3
    1d60: 9b0c7df3     	mul	x19, x15, x12
    1d64: 3cf36800     	ldr	q0, [x0, x19]
    1d68: 8b0f0da0     	add	x0, x13, x15, lsl #3
    1d6c: 910005ef     	add	x15, x15, #1
    1d70: 4d40cc01     	ld1r.2d	{ v1 }, [x0]
    1d74: 6e60dc20     	fmul.2d	v0, v1, v0
    1d78: 4e60d6b5     	fadd.2d	v21, v21, v0
    1d7c: 17ffffec     	b	0x1d2c <_mech_compact_f64_products+0x1ac>
    1d80: cb0b00c0     	sub	x0, x6, x11
    1d84: f100081f     	cmp	x0, #2
    1d88: 54000262     	b.hs	0x1dd4 <_mech_compact_f64_products+0x254>
    1d8c: d280000f     	mov	x15, #0
    1d90: 0f000400     	movi.2s	v0, #0
    1d94: eb0701ff     	cmp	x15, x7
    1d98: 540000a3     	b.lo	0x1dac <_mech_compact_f64_products+0x22c>
    1d9c: 1e600a60     	fmul	d0, d19, d0
    1da0: fc2b79a0     	str	d0, [x13, x11, lsl #3]
    1da4: 9100056b     	add	x11, x11, #1
    1da8: 17ffffc0     	b	0x1ca8 <_mech_compact_f64_products+0x128>
    1dac: 8b0b0c60     	add	x0, x3, x11, lsl #3
    1db0: 9b0e7df3     	mul	x19, x15, x14
    1db4: fc736801     	ldr	d1, [x0, x19]
    1db8: 9b077d40     	mul	x0, x10, x7
    1dbc: 8b000f60     	add	x0, x27, x0, lsl #3
    1dc0: fc6f7802     	ldr	d2, [x0, x15, lsl #3]
    1dc4: 910005ef     	add	x15, x15, #1
    1dc8: 1e610841     	fmul	d1, d2, d1
    1dcc: 1e612800     	fadd	d0, d0, d1
    1dd0: 17fffff1     	b	0x1d94 <_mech_compact_f64_products+0x214>
    1dd4: d280000f     	mov	x15, #0
    1dd8: 4eb11e20     	mov.16b	v0, v17
    1ddc: eb0701ff     	cmp	x15, x7
    1de0: 540000c3     	b.lo	0x1df8 <_mech_compact_f64_products+0x278>
    1de4: 6e60de80     	fmul.2d	v0, v20, v0
    1de8: d37df160     	lsl	x0, x11, #3
    1dec: 3ca069a0     	str	q0, [x13, x0]
    1df0: 9100096b     	add	x11, x11, #2
    1df4: 17ffffad     	b	0x1ca8 <_mech_compact_f64_products+0x128>
    1df8: 8b0b0c60     	add	x0, x3, x11, lsl #3
    1dfc: 9b0e7df3     	mul	x19, x15, x14
    1e00: 3cf36801     	ldr	q1, [x0, x19]
    1e04: 9b077d40     	mul	x0, x10, x7
    1e08: 8b000f60     	add	x0, x27, x0, lsl #3
    1e0c: 8b0f0c00     	add	x0, x0, x15, lsl #3
    1e10: 910005ef     	add	x15, x15, #1
    1e14: 4d40cc02     	ld1r.2d	{ v2 }, [x0]
    1e18: 6e61dc41     	fmul.2d	v1, v2, v1
    1e1c: 4e61d400     	fadd.2d	v0, v0, v1
    1e20: 17ffffef     	b	0x1ddc <_mech_compact_f64_products+0x25c>
    1e24: d280000b     	mov	x11, #0
    1e28: eb06017f     	cmp	x11, x6
    1e2c: 54000943     	b.lo	0x1f54 <_mech_compact_f64_products+0x3d4>
    1e30: d280000b     	mov	x11, #0
    1e34: eb08017f     	cmp	x11, x8
    1e38: 54000063     	b.lo	0x1e44 <_mech_compact_f64_products+0x2c4>
    1e3c: 9100094a     	add	x10, x10, #2
    1e40: 17ffff92     	b	0x1c88 <_mech_compact_f64_products+0x108>
    1e44: cb0b0100     	sub	x0, x8, x11
    1e48: f100081f     	cmp	x0, #2
    1e4c: 54000402     	b.hs	0x1ecc <_mech_compact_f64_products+0x34c>
    1e50: d280000f     	mov	x15, #0
    1e54: 0f000418     	movi.2s	v24, #0
    1e58: 4eb81f1b     	mov.16b	v27, v24
    1e5c: eb0901ff     	cmp	x15, x9
    1e60: 540001e3     	b.lo	0x1e9c <_mech_compact_f64_products+0x31c>
    1e64: 9b087d40     	mul	x0, x10, x8
    1e68: 8b000caf     	add	x15, x5, x0, lsl #3
    1e6c: fc6b79e4     	ldr	d4, [x15, x11, lsl #3]
    1e70: 1e640a04     	fmul	d4, d16, d4
    1e74: 1e642b04     	fadd	d4, d24, d4
    1e78: 8b000c20     	add	x0, x1, x0, lsl #3
    1e7c: fc2b7804     	str	d4, [x0, x11, lsl #3]
    1e80: 8b080173     	add	x19, x11, x8
    1e84: fc7379e5     	ldr	d5, [x15, x19, lsl #3]
    1e88: 1e650a05     	fmul	d5, d16, d5
    1e8c: 1e652b65     	fadd	d5, d27, d5
    1e90: fc337805     	str	d5, [x0, x19, lsl #3]
    1e94: 9100056b     	add	x11, x11, #1
    1e98: 17ffffe7     	b	0x1e34 <_mech_compact_f64_products+0x2b4>
    1e9c: 8b0b0c80     	add	x0, x4, x11, lsl #3
    1ea0: 9b0c7df3     	mul	x19, x15, x12
    1ea4: fc736807     	ldr	d7, [x0, x19]
    1ea8: 8b0f0da0     	add	x0, x13, x15, lsl #3
    1eac: fc6f79b6     	ldr	d22, [x13, x15, lsl #3]
    1eb0: fc697815     	ldr	d21, [x0, x9, lsl #3]
    1eb4: 910005ef     	add	x15, x15, #1
    1eb8: 1e670ad6     	fmul	d22, d22, d7
    1ebc: 1e762b18     	fadd	d24, d24, d22
    1ec0: 1e670aa7     	fmul	d7, d21, d7
    1ec4: 1e672b7b     	fadd	d27, d27, d7
    1ec8: 17ffffe5     	b	0x1e5c <_mech_compact_f64_products+0x2dc>
    1ecc: d280000f     	mov	x15, #0
    1ed0: 4eb11e20     	mov.16b	v0, v17
    1ed4: 4eb11e21     	mov.16b	v1, v17
    1ed8: eb0901ff     	cmp	x15, x9
    1edc: 54000223     	b.lo	0x1f20 <_mech_compact_f64_products+0x3a0>
    1ee0: 9b087d40     	mul	x0, x10, x8
    1ee4: 8b000caf     	add	x15, x5, x0, lsl #3
    1ee8: d37df173     	lsl	x19, x11, #3
    1eec: 3cf369f5     	ldr	q21, [x15, x19]
    1ef0: 6e75de55     	fmul.2d	v21, v18, v21
    1ef4: 4e75d435     	fadd.2d	v21, v1, v21
    1ef8: 8b000c20     	add	x0, x1, x0, lsl #3
    1efc: 3cb36815     	str	q21, [x0, x19]
    1f00: 8b080173     	add	x19, x11, x8
    1f04: d37df273     	lsl	x19, x19, #3
    1f08: 3cf369f5     	ldr	q21, [x15, x19]
    1f0c: 6e75de55     	fmul.2d	v21, v18, v21
    1f10: 4e75d415     	fadd.2d	v21, v0, v21
    1f14: 3cb36815     	str	q21, [x0, x19]
    1f18: 9100096b     	add	x11, x11, #2
    1f1c: 17ffffc6     	b	0x1e34 <_mech_compact_f64_products+0x2b4>
    1f20: 8b0b0c80     	add	x0, x4, x11, lsl #3
    1f24: 9b0c7df3     	mul	x19, x15, x12
    1f28: 3cf36815     	ldr	q21, [x0, x19]
    1f2c: 8b0f0db3     	add	x19, x13, x15, lsl #3
    1f30: 8b090e60     	add	x0, x19, x9, lsl #3
    1f34: 910005ef     	add	x15, x15, #1
    1f38: 4d40ce76     	ld1r.2d	{ v22 }, [x19]
    1f3c: 6e75ded6     	fmul.2d	v22, v22, v21
    1f40: 4e76d421     	fadd.2d	v1, v1, v22
    1f44: 4d40cc16     	ld1r.2d	{ v22 }, [x0]
    1f48: 6e75ded5     	fmul.2d	v21, v22, v21
    1f4c: 4e75d400     	fadd.2d	v0, v0, v21
    1f50: 17ffffe2     	b	0x1ed8 <_mech_compact_f64_products+0x358>
    1f54: cb0b00cf     	sub	x15, x6, x11
    1f58: f10009ff     	cmp	x15, #2
    1f5c: 54000362     	b.hs	0x1fc8 <_mech_compact_f64_products+0x448>
    1f60: d280000f     	mov	x15, #0
    1f64: 0f000415     	movi.2s	v21, #0
    1f68: 4eb51eb8     	mov.16b	v24, v21
    1f6c: eb0701ff     	cmp	x15, x7
    1f70: 54000103     	b.lo	0x1f90 <_mech_compact_f64_products+0x410>
    1f74: 1e750a75     	fmul	d21, d19, d21
    1f78: fc2b79b5     	str	d21, [x13, x11, lsl #3]
    1f7c: 1e780a75     	fmul	d21, d19, d24
    1f80: 8b060160     	add	x0, x11, x6
    1f84: fc2079b5     	str	d21, [x13, x0, lsl #3]
    1f88: 9100056b     	add	x11, x11, #1
    1f8c: 17ffffa7     	b	0x1e28 <_mech_compact_f64_products+0x2a8>
    1f90: 8b0b0c60     	add	x0, x3, x11, lsl #3
    1f94: 9b0e7df7     	mul	x23, x15, x14
    1f98: fc776817     	ldr	d23, [x0, x23]
    1f9c: 9b077d40     	mul	x0, x10, x7
    1fa0: 8b000f60     	add	x0, x27, x0, lsl #3
    1fa4: 8b0f0c17     	add	x23, x0, x15, lsl #3
    1fa8: fc6f781a     	ldr	d26, [x0, x15, lsl #3]
    1fac: fc677af9     	ldr	d25, [x23, x7, lsl #3]
    1fb0: 910005ef     	add	x15, x15, #1
    1fb4: 1e770b5a     	fmul	d26, d26, d23
    1fb8: 1e7a2ab5     	fadd	d21, d21, d26
    1fbc: 1e770b37     	fmul	d23, d25, d23
    1fc0: 1e772b18     	fadd	d24, d24, d23
    1fc4: 17ffffea     	b	0x1f6c <_mech_compact_f64_products+0x3ec>
    1fc8: d280000f     	mov	x15, #0
    1fcc: 4eb11e20     	mov.16b	v0, v17
    1fd0: 4eb11e21     	mov.16b	v1, v17
    1fd4: eb0701ff     	cmp	x15, x7
    1fd8: 54000143     	b.lo	0x2000 <_mech_compact_f64_products+0x480>
    1fdc: 6e61de9b     	fmul.2d	v27, v20, v1
    1fe0: d37df160     	lsl	x0, x11, #3
    1fe4: 3ca069bb     	str	q27, [x13, x0]
    1fe8: 6e60de9c     	fmul.2d	v28, v20, v0
    1fec: 8b060160     	add	x0, x11, x6
    1ff0: d37df000     	lsl	x0, x0, #3
    1ff4: 3ca069bc     	str	q28, [x13, x0]
    1ff8: 9100096b     	add	x11, x11, #2
    1ffc: 17ffff8b     	b	0x1e28 <_mech_compact_f64_products+0x2a8>
    2000: 8b0b0c60     	add	x0, x3, x11, lsl #3
    2004: 9b0e7df3     	mul	x19, x15, x14
    2008: 3cf3681e     	ldr	q30, [x0, x19]
    200c: 9b077d40     	mul	x0, x10, x7
    2010: 8b000f60     	add	x0, x27, x0, lsl #3
    2014: 8b0f0c13     	add	x19, x0, x15, lsl #3
    2018: 8b070e60     	add	x0, x19, x7, lsl #3
    201c: 910005ef     	add	x15, x15, #1
    2020: 4d40ce7f     	ld1r.2d	{ v31 }, [x19]
    2024: 6e7edfff     	fmul.2d	v31, v31, v30
    2028: 4e7fd421     	fadd.2d	v1, v1, v31
    202c: 4d40cc1f     	ld1r.2d	{ v31 }, [x0]
    2030: 6e7edffe     	fmul.2d	v30, v31, v30
    2034: 4e7ed400     	fadd.2d	v0, v0, v30
    2038: 17ffffe7     	b	0x1fd4 <_mech_compact_f64_products+0x454>
    203c: d280000b     	mov	x11, #0
    2040: eb06017f     	cmp	x11, x6
    2044: 54000e83     	b.lo	0x2214 <_mech_compact_f64_products+0x694>
    2048: d280000b     	mov	x11, #0
    204c: eb08017f     	cmp	x11, x8
    2050: 54000063     	b.lo	0x205c <_mech_compact_f64_products+0x4dc>
    2054: 9100114a     	add	x10, x10, #4
    2058: 17ffff0c     	b	0x1c88 <_mech_compact_f64_products+0x108>
    205c: cb0b0100     	sub	x0, x8, x11
    2060: f100081f     	cmp	x0, #2
    2064: 54000682     	b.hs	0x2134 <_mech_compact_f64_products+0x5b4>
    2068: d280000f     	mov	x15, #0
    206c: 0f000418     	movi.2s	v24, #0
    2070: 4eb81f15     	mov.16b	v21, v24
    2074: 4eb81f16     	mov.16b	v22, v24
    2078: 4eb81f17     	mov.16b	v23, v24
    207c: eb0901ff     	cmp	x15, x9
    2080: 54000323     	b.lo	0x20e4 <_mech_compact_f64_products+0x564>
    2084: 9b087d40     	mul	x0, x10, x8
    2088: 8b000caf     	add	x15, x5, x0, lsl #3
    208c: fc6b79e0     	ldr	d0, [x15, x11, lsl #3]
    2090: 1e600a00     	fmul	d0, d16, d0
    2094: 1e602b00     	fadd	d0, d24, d0
    2098: 8b000c33     	add	x19, x1, x0, lsl #3
    209c: fc2b7a60     	str	d0, [x19, x11, lsl #3]
    20a0: 8b080160     	add	x0, x11, x8
    20a4: fc6079e0     	ldr	d0, [x15, x0, lsl #3]
    20a8: 1e600a00     	fmul	d0, d16, d0
    20ac: 1e602ae0     	fadd	d0, d23, d0
    20b0: fc207a60     	str	d0, [x19, x0, lsl #3]
    20b4: 8b080000     	add	x0, x0, x8
    20b8: fc6079e0     	ldr	d0, [x15, x0, lsl #3]
    20bc: 1e600a00     	fmul	d0, d16, d0
    20c0: 1e602ac0     	fadd	d0, d22, d0
    20c4: fc207a60     	str	d0, [x19, x0, lsl #3]
    20c8: 8b080000     	add	x0, x0, x8
    20cc: fc6079e0     	ldr	d0, [x15, x0, lsl #3]
    20d0: 1e600a00     	fmul	d0, d16, d0
    20d4: 1e602aa0     	fadd	d0, d21, d0
    20d8: fc207a60     	str	d0, [x19, x0, lsl #3]
    20dc: 9100056b     	add	x11, x11, #1
    20e0: 17ffffdb     	b	0x204c <_mech_compact_f64_products+0x4cc>
    20e4: 8b0b0c80     	add	x0, x4, x11, lsl #3
    20e8: 9b0c7df3     	mul	x19, x15, x12
    20ec: fc736800     	ldr	d0, [x0, x19]
    20f0: 8b0f0da0     	add	x0, x13, x15, lsl #3
    20f4: fc6f79a2     	ldr	d2, [x13, x15, lsl #3]
    20f8: 8b090c13     	add	x19, x0, x9, lsl #3
    20fc: fc697803     	ldr	d3, [x0, x9, lsl #3]
    2100: 8b090e60     	add	x0, x19, x9, lsl #3
    2104: fc697a64     	ldr	d4, [x19, x9, lsl #3]
    2108: fc697801     	ldr	d1, [x0, x9, lsl #3]
    210c: 910005ef     	add	x15, x15, #1
    2110: 1e600842     	fmul	d2, d2, d0
    2114: 1e622b18     	fadd	d24, d24, d2
    2118: 1e600862     	fmul	d2, d3, d0
    211c: 1e622af7     	fadd	d23, d23, d2
    2120: 1e600882     	fmul	d2, d4, d0
    2124: 1e622ad6     	fadd	d22, d22, d2
    2128: 1e600820     	fmul	d0, d1, d0
    212c: 1e602ab5     	fadd	d21, d21, d0
    2130: 17ffffd3     	b	0x207c <_mech_compact_f64_products+0x4fc>
    2134: d280000f     	mov	x15, #0
    2138: 4eb11e20     	mov.16b	v0, v17
    213c: 4eb11e21     	mov.16b	v1, v17
    2140: 4eb11e22     	mov.16b	v2, v17
    2144: 4eb11e23     	mov.16b	v3, v17
    2148: eb0901ff     	cmp	x15, x9
    214c: 540003a3     	b.lo	0x21c0 <_mech_compact_f64_products+0x640>
    2150: 9b087d40     	mul	x0, x10, x8
    2154: 8b000caf     	add	x15, x5, x0, lsl #3
    2158: d37df174     	lsl	x20, x11, #3
    215c: 3cf469e4     	ldr	q4, [x15, x20]
    2160: 6e64de44     	fmul.2d	v4, v18, v4
    2164: 4e64d463     	fadd.2d	v3, v3, v4
    2168: 8b000c33     	add	x19, x1, x0, lsl #3
    216c: 3cb46a63     	str	q3, [x19, x20]
    2170: 8b080160     	add	x0, x11, x8
    2174: d37df014     	lsl	x20, x0, #3
    2178: 3cf469e3     	ldr	q3, [x15, x20]
    217c: 6e63de43     	fmul.2d	v3, v18, v3
    2180: 4e63d442     	fadd.2d	v2, v2, v3
    2184: 3cb46a62     	str	q2, [x19, x20]
    2188: 8b080000     	add	x0, x0, x8
    218c: d37df014     	lsl	x20, x0, #3
    2190: 3cf469e2     	ldr	q2, [x15, x20]
    2194: 6e62de42     	fmul.2d	v2, v18, v2
    2198: 4e62d400     	fadd.2d	v0, v0, v2
    219c: 3cb46a60     	str	q0, [x19, x20]
    21a0: 8b080000     	add	x0, x0, x8
    21a4: d37df000     	lsl	x0, x0, #3
    21a8: 3ce069e0     	ldr	q0, [x15, x0]
    21ac: 6e60de40     	fmul.2d	v0, v18, v0
    21b0: 4e60d420     	fadd.2d	v0, v1, v0
    21b4: 3ca06a60     	str	q0, [x19, x0]
    21b8: 9100096b     	add	x11, x11, #2
    21bc: 17ffffa4     	b	0x204c <_mech_compact_f64_products+0x4cc>
    21c0: 8b0b0c80     	add	x0, x4, x11, lsl #3
    21c4: 9b0c7df3     	mul	x19, x15, x12
    21c8: 3cf36804     	ldr	q4, [x0, x19]
    21cc: 8b0f0db5     	add	x21, x13, x15, lsl #3
    21d0: 8b090eb4     	add	x20, x21, x9, lsl #3
    21d4: 8b090e80     	add	x0, x20, x9, lsl #3
    21d8: 8b090c13     	add	x19, x0, x9, lsl #3
    21dc: 910005ef     	add	x15, x15, #1
    21e0: 4d40cea5     	ld1r.2d	{ v5 }, [x21]
    21e4: 6e64dca5     	fmul.2d	v5, v5, v4
    21e8: 4e65d463     	fadd.2d	v3, v3, v5
    21ec: 4d40ce85     	ld1r.2d	{ v5 }, [x20]
    21f0: 6e64dca5     	fmul.2d	v5, v5, v4
    21f4: 4e65d442     	fadd.2d	v2, v2, v5
    21f8: 4d40cc05     	ld1r.2d	{ v5 }, [x0]
    21fc: 6e64dca5     	fmul.2d	v5, v5, v4
    2200: 4e65d400     	fadd.2d	v0, v0, v5
    2204: 4d40ce65     	ld1r.2d	{ v5 }, [x19]
    2208: 6e64dca4     	fmul.2d	v4, v5, v4
    220c: 4e64d421     	fadd.2d	v1, v1, v4
    2210: 17ffffce     	b	0x2148 <_mech_compact_f64_products+0x5c8>
    2214: cb0b00c0     	sub	x0, x6, x11
    2218: f100081f     	cmp	x0, #2
    221c: 54000562     	b.hs	0x22c8 <_mech_compact_f64_products+0x748>
    2220: d280000f     	mov	x15, #0
    2224: 0f000403     	movi.2s	v3, #0
    2228: 4ea31c60     	mov.16b	v0, v3
    222c: 4ea31c61     	mov.16b	v1, v3
    2230: 4ea31c62     	mov.16b	v2, v3
    2234: eb0701ff     	cmp	x15, x7
    2238: 540001c3     	b.lo	0x2270 <_mech_compact_f64_products+0x6f0>
    223c: 1e630a63     	fmul	d3, d19, d3
    2240: fc2b79a3     	str	d3, [x13, x11, lsl #3]
    2244: 1e620a62     	fmul	d2, d19, d2
    2248: 8b06016f     	add	x15, x11, x6
    224c: fc2f79a2     	str	d2, [x13, x15, lsl #3]
    2250: 1e610a62     	fmul	d2, d19, d1
    2254: 8b0601ef     	add	x15, x15, x6
    2258: fc2f79a2     	str	d2, [x13, x15, lsl #3]
    225c: 1e600a63     	fmul	d3, d19, d0
    2260: 8b0601ef     	add	x15, x15, x6
    2264: fc2f79a3     	str	d3, [x13, x15, lsl #3]
    2268: 9100056b     	add	x11, x11, #1
    226c: 17ffff75     	b	0x2040 <_mech_compact_f64_products+0x4c0>
    2270: 8b0b0c60     	add	x0, x3, x11, lsl #3
    2274: 9b0e7df3     	mul	x19, x15, x14
    2278: fc736805     	ldr	d5, [x0, x19]
    227c: 9b077d40     	mul	x0, x10, x7
    2280: 8b000f73     	add	x19, x27, x0, lsl #3
    2284: 8b0f0e60     	add	x0, x19, x15, lsl #3
    2288: fc6f7a67     	ldr	d7, [x19, x15, lsl #3]
    228c: 8b070c13     	add	x19, x0, x7, lsl #3
    2290: fc677815     	ldr	d21, [x0, x7, lsl #3]
    2294: 8b070e60     	add	x0, x19, x7, lsl #3
    2298: fc677a76     	ldr	d22, [x19, x7, lsl #3]
    229c: fc677806     	ldr	d6, [x0, x7, lsl #3]
    22a0: 910005ef     	add	x15, x15, #1
    22a4: 1e6508e7     	fmul	d7, d7, d5
    22a8: 1e672863     	fadd	d3, d3, d7
    22ac: 1e650aa7     	fmul	d7, d21, d5
    22b0: 1e672842     	fadd	d2, d2, d7
    22b4: 1e650ac7     	fmul	d7, d22, d5
    22b8: 1e672821     	fadd	d1, d1, d7
    22bc: 1e6508c5     	fmul	d5, d6, d5
    22c0: 1e652800     	fadd	d0, d0, d5
    22c4: 17ffffdc     	b	0x2234 <_mech_compact_f64_products+0x6b4>
    22c8: d280000f     	mov	x15, #0
    22cc: 4eb11e35     	mov.16b	v21, v17
    22d0: 4eb11e36     	mov.16b	v22, v17
    22d4: 4eb11e37     	mov.16b	v23, v17
    22d8: 4eb11e38     	mov.16b	v24, v17
    22dc: eb0701ff     	cmp	x15, x7
    22e0: 54000243     	b.lo	0x2328 <_mech_compact_f64_products+0x7a8>
    22e4: 6e78de98     	fmul.2d	v24, v20, v24
    22e8: d37df16f     	lsl	x15, x11, #3
    22ec: 3caf69b8     	str	q24, [x13, x15]
    22f0: 6e75de95     	fmul.2d	v21, v20, v21
    22f4: 8b06016f     	add	x15, x11, x6
    22f8: d37df1e0     	lsl	x0, x15, #3
    22fc: 3ca069b5     	str	q21, [x13, x0]
    2300: 6e76de95     	fmul.2d	v21, v20, v22
    2304: 8b0601ef     	add	x15, x15, x6
    2308: d37df1e0     	lsl	x0, x15, #3
    230c: 3ca069b5     	str	q21, [x13, x0]
    2310: 6e77de95     	fmul.2d	v21, v20, v23
    2314: 8b0601ef     	add	x15, x15, x6
    2318: d37df1ef     	lsl	x15, x15, #3
    231c: 3caf69b5     	str	q21, [x13, x15]
    2320: 9100096b     	add	x11, x11, #2
    2324: 17ffff47     	b	0x2040 <_mech_compact_f64_products+0x4c0>
    2328: 8b0b0c60     	add	x0, x3, x11, lsl #3
    232c: 9b0e7df3     	mul	x19, x15, x14
    2330: 3cf36819     	ldr	q25, [x0, x19]
    2334: 9b077d40     	mul	x0, x10, x7
    2338: 8b000f60     	add	x0, x27, x0, lsl #3
    233c: 8b0f0c15     	add	x21, x0, x15, lsl #3
    2340: 8b070eb4     	add	x20, x21, x7, lsl #3
    2344: 8b070e80     	add	x0, x20, x7, lsl #3
    2348: 8b070c13     	add	x19, x0, x7, lsl #3
    234c: 910005ef     	add	x15, x15, #1
    2350: 4d40ceba     	ld1r.2d	{ v26 }, [x21]
    2354: 6e79df5a     	fmul.2d	v26, v26, v25
    2358: 4e7ad718     	fadd.2d	v24, v24, v26
    235c: 4d40ce9a     	ld1r.2d	{ v26 }, [x20]
    2360: 6e79df5a     	fmul.2d	v26, v26, v25
    2364: 4e7ad6b5     	fadd.2d	v21, v21, v26
    2368: 4d40cc1a     	ld1r.2d	{ v26 }, [x0]
    236c: 6e79df5a     	fmul.2d	v26, v26, v25
    2370: 4e7ad6d6     	fadd.2d	v22, v22, v26
    2374: 4d40ce7a     	ld1r.2d	{ v26 }, [x19]
    2378: 6e79df59     	fmul.2d	v25, v26, v25
    237c: 4e79d6f7     	fadd.2d	v23, v23, v25
    2380: 17ffffd7     	b	0x22dc <_mech_compact_f64_products+0x75c>
    2384: d280000a     	mov	x10, #0
    2388: 927ff8ef     	and	x15, x7, #0xfffffffffffffffe
    238c: d280006b     	mov	x11, #3
    2390: 9e6701d0     	fmov	d16, x14
    2394: 4e080610     	dup.2d	v16, v16[0]
    2398: d37df10c     	lsl	x12, x8, #3
    239c: 9e6701b1     	fmov	d17, x13
    23a0: 4e080631     	dup.2d	v17, v17[0]
    23a4: 8b08010d     	add	x13, x8, x8
    23a8: 927ff8e0     	and	x0, x7, #0xfffffffffffffffe
    23ac: d2800017     	mov	x23, #0
    23b0: 9b077d4e     	mul	x14, x10, x7
    23b4: 8b0e0f6e     	add	x14, x27, x14, lsl #3
    23b8: 8b070dd4     	add	x20, x14, x7, lsl #3
    23bc: 8b070e95     	add	x21, x20, x7, lsl #3
    23c0: 8b070eb6     	add	x22, x21, x7, lsl #3
    23c4: 910003f3     	mov	x19, sp
    23c8: b40002c0     	cbz	x0, 0x2420 <_mech_compact_f64_products+0x8a0>
    23cc: d37df2e0     	lsl	x0, x23, #3
    23d0: 3ce069d5     	ldr	q21, [x14, x0]
    23d4: 3ce06a96     	ldr	q22, [x20, x0]
    23d8: 3ce06ab3     	ldr	q19, [x21, x0]
    23dc: 3ce06ad4     	ldr	q20, [x22, x0]
    23e0: 4ed61ab7     	uzp1.2d	v23, v21, v22
    23e4: d37beaf8     	lsl	x24, x23, #5
    23e8: 3cb86a77     	str	q23, [x19, x24]
    23ec: 4ed65ab5     	uzp2.2d	v21, v21, v22
    23f0: 91008260     	add	x0, x19, #32
    23f4: 3cb86815     	str	q21, [x0, x24]
    23f8: 4ed41a75     	uzp1.2d	v21, v19, v20
    23fc: 91004260     	add	x0, x19, #16
    2400: 3cb86815     	str	q21, [x0, x24]
    2404: 4ed45a76     	uzp2.2d	v22, v19, v20
    2408: 9100c260     	add	x0, x19, #48
    240c: 3cb86816     	str	q22, [x0, x24]
    2410: 91000af7     	add	x23, x23, #2
    2414: 927ff8e0     	and	x0, x7, #0xfffffffffffffffe
    2418: eb0002ff     	cmp	x23, x0
    241c: 54fffd83     	b.lo	0x23cc <_mech_compact_f64_products+0x84c>
    2420: 360001c7     	tbz	w7, #0, 0x2458 <_mech_compact_f64_products+0x8d8>
    2424: fc6f79c0     	ldr	d0, [x14, x15, lsl #3]
    2428: fc6f7a9f     	ldr	d31, [x20, x15, lsl #3]
    242c: fc6f7abe     	ldr	d30, [x21, x15, lsl #3]
    2430: fc6f7add     	ldr	d29, [x22, x15, lsl #3]
    2434: 4e08041c     	dup.2d	v28, v0[0]
    2438: 6e1807fc     	mov.d	v28[1], v31[0]
    243c: 927ff8e0     	and	x0, x7, #0xfffffffffffffffe
    2440: d37be800     	lsl	x0, x0, #5
    2444: 3ca06a7c     	str	q28, [x19, x0]
    2448: 4e0807de     	dup.2d	v30, v30[0]
    244c: 6e1807be     	mov.d	v30[1], v29[0]
    2450: 9100426e     	add	x14, x19, #16
    2454: 3ca069de     	str	q30, [x14, x0]
    2458: d2800015     	mov	x21, #0
    245c: 4f00e400     	movi.16b	v0, #0
    2460: 8b07166e     	add	x14, x19, x7, lsl #5
    2464: 927ef4c0     	and	x0, x6, #0xfffffffffffffffc
    2468: 927f00d4     	and	x20, x6, #0x2
    246c: cb140414     	sub	x20, x0, x20, lsl #1
    2470: 8b150c76     	add	x22, x3, x21, lsl #3
    2474: aa0703f7     	mov	x23, x7
    2478: aa1303f8     	mov	x24, x19
    247c: 4ea01c12     	mov.16b	v18, v0
    2480: 4ea01c13     	mov.16b	v19, v0
    2484: 4ea01c14     	mov.16b	v20, v0
    2488: 4ea01c15     	mov.16b	v21, v0
    248c: 4ea01c16     	mov.16b	v22, v0
    2490: 4ea01c17     	mov.16b	v23, v0
    2494: 4ea01c18     	mov.16b	v24, v0
    2498: 4ea01c19     	mov.16b	v25, v0
    249c: 3dc00302     	ldr	q2, [x24]
    24a0: 3dc00701     	ldr	q1, [x24, #16]
    24a4: 3dc002c4     	ldr	q4, [x22]
    24a8: 3dc006c3     	ldr	q3, [x22, #16]
    24ac: d10006f7     	sub	x23, x23, #1
    24b0: 91008318     	add	x24, x24, #32
    24b4: 8b060ed6     	add	x22, x22, x6, lsl #3
    24b8: 4fc49045     	fmul.2d	v5, v2, v4[0]
    24bc: 4e65d739     	fadd.2d	v25, v25, v5
    24c0: 4fc49025     	fmul.2d	v5, v1, v4[0]
    24c4: 4e65d673     	fadd.2d	v19, v19, v5
    24c8: 4fc49845     	fmul.2d	v5, v2, v4[1]
    24cc: 4e65d718     	fadd.2d	v24, v24, v5
    24d0: 4fc49824     	fmul.2d	v4, v1, v4[1]
    24d4: 4e64d652     	fadd.2d	v18, v18, v4
    24d8: 4fc39044     	fmul.2d	v4, v2, v3[0]
    24dc: 4e64d6f7     	fadd.2d	v23, v23, v4
    24e0: 4fc39024     	fmul.2d	v4, v1, v3[0]
    24e4: 4e64d694     	fadd.2d	v20, v20, v4
    24e8: 4fc39842     	fmul.2d	v2, v2, v3[1]
    24ec: 4e62d6b5     	fadd.2d	v21, v21, v2
    24f0: 4fc39821     	fmul.2d	v1, v1, v3[1]
    24f4: 4e61d6d6     	fadd.2d	v22, v22, v1
    24f8: b5fffd37     	cbnz	x23, 0x249c <_mech_compact_f64_products+0x91c>
    24fc: 6e79de01     	fmul.2d	v1, v16, v25
    2500: d37beab6     	lsl	x22, x21, #5
    2504: 3cb669c1     	str	q1, [x14, x22]
    2508: 6e78de01     	fmul.2d	v1, v16, v24
    250c: 910081c0     	add	x0, x14, #32
    2510: 3cb66801     	str	q1, [x0, x22]
    2514: 6e77de01     	fmul.2d	v1, v16, v23
    2518: 910101c0     	add	x0, x14, #64
    251c: 3cb66801     	str	q1, [x0, x22]
    2520: 6e75de01     	fmul.2d	v1, v16, v21
    2524: 910181c0     	add	x0, x14, #96
    2528: 3cb66801     	str	q1, [x0, x22]
    252c: 6e73de01     	fmul.2d	v1, v16, v19
    2530: 910041c0     	add	x0, x14, #16
    2534: 3cb66801     	str	q1, [x0, x22]
    2538: 6e72de01     	fmul.2d	v1, v16, v18
    253c: 9100c1c0     	add	x0, x14, #48
    2540: 3cb66801     	str	q1, [x0, x22]
    2544: 6e74de01     	fmul.2d	v1, v16, v20
    2548: 910141c0     	add	x0, x14, #80
    254c: 3cb66801     	str	q1, [x0, x22]
    2550: 6e76de01     	fmul.2d	v1, v16, v22
    2554: 9101c1c0     	add	x0, x14, #112
    2558: 3cb66801     	str	q1, [x0, x22]
    255c: 910012b5     	add	x21, x21, #4
    2560: eb1402bf     	cmp	x21, x20
    2564: 54fff863     	b.lo	0x2470 <_mech_compact_f64_products+0x8f0>
    2568: 36080a86     	tbz	w6, #1, 0x26b8 <_mech_compact_f64_products+0xb38>
    256c: 8b140c75     	add	x21, x3, x20, lsl #3
    2570: aa0703f6     	mov	x22, x7
    2574: 4ea01c14     	mov.16b	v20, v0
    2578: 4ea01c15     	mov.16b	v21, v0
    257c: 4ea01c16     	mov.16b	v22, v0
    2580: 4ea01c17     	mov.16b	v23, v0
    2584: 4ea01c18     	mov.16b	v24, v0
    2588: 4ea01c19     	mov.16b	v25, v0
    258c: 4ea01c1a     	mov.16b	v26, v0
    2590: 4ea01c1b     	mov.16b	v27, v0
    2594: 4ea01c1c     	mov.16b	v28, v0
    2598: 4ea01c1d     	mov.16b	v29, v0
    259c: 4ea01c1e     	mov.16b	v30, v0
    25a0: 4ea01c1f     	mov.16b	v31, v0
    25a4: 3dc00262     	ldr	q2, [x19]
    25a8: 3dc00661     	ldr	q1, [x19, #16]
    25ac: 3dc002a5     	ldr	q5, [x21]
    25b0: 3dc006a4     	ldr	q4, [x21, #16]
    25b4: 3dc00aa3     	ldr	q3, [x21, #32]
    25b8: d10006d6     	sub	x22, x22, #1
    25bc: 91008273     	add	x19, x19, #32
    25c0: 8b060eb5     	add	x21, x21, x6, lsl #3
    25c4: 4fc59046     	fmul.2d	v6, v2, v5[0]
    25c8: 4e66d694     	fadd.2d	v20, v20, v6
    25cc: 4fc59026     	fmul.2d	v6, v1, v5[0]
    25d0: 4e66d6b5     	fadd.2d	v21, v21, v6
    25d4: 4fc59846     	fmul.2d	v6, v2, v5[1]
    25d8: 4e66d6d6     	fadd.2d	v22, v22, v6
    25dc: 4fc59825     	fmul.2d	v5, v1, v5[1]
    25e0: 4e65d6f7     	fadd.2d	v23, v23, v5
    25e4: 4fc49045     	fmul.2d	v5, v2, v4[0]
    25e8: 4e65d718     	fadd.2d	v24, v24, v5
    25ec: 4fc49025     	fmul.2d	v5, v1, v4[0]
    25f0: 4e65d739     	fadd.2d	v25, v25, v5
    25f4: 4fc49845     	fmul.2d	v5, v2, v4[1]
    25f8: 4e65d75a     	fadd.2d	v26, v26, v5
    25fc: 4fc49824     	fmul.2d	v4, v1, v4[1]
    2600: 4e64d77b     	fadd.2d	v27, v27, v4
    2604: 4fc39044     	fmul.2d	v4, v2, v3[0]
    2608: 4e64d79c     	fadd.2d	v28, v28, v4
    260c: 4fc39024     	fmul.2d	v4, v1, v3[0]
    2610: 4e64d7bd     	fadd.2d	v29, v29, v4
    2614: 4fc39842     	fmul.2d	v2, v2, v3[1]
    2618: 4e62d7de     	fadd.2d	v30, v30, v2
    261c: 4fc39821     	fmul.2d	v1, v1, v3[1]
    2620: 4e61d7ff     	fadd.2d	v31, v31, v1
    2624: b5fffc16     	cbnz	x22, 0x25a4 <_mech_compact_f64_products+0xa24>
    2628: 6e74de01     	fmul.2d	v1, v16, v20
    262c: d37bea93     	lsl	x19, x20, #5
    2630: 3cb369c1     	str	q1, [x14, x19]
    2634: 6e76de01     	fmul.2d	v1, v16, v22
    2638: 910081c0     	add	x0, x14, #32
    263c: 3cb36801     	str	q1, [x0, x19]
    2640: 6e78de01     	fmul.2d	v1, v16, v24
    2644: 910101c0     	add	x0, x14, #64
    2648: 3cb36801     	str	q1, [x0, x19]
    264c: 6e7ade01     	fmul.2d	v1, v16, v26
    2650: 910181c0     	add	x0, x14, #96
    2654: 3cb36801     	str	q1, [x0, x19]
    2658: 6e7cde01     	fmul.2d	v1, v16, v28
    265c: 910201c0     	add	x0, x14, #128
    2660: 3cb36801     	str	q1, [x0, x19]
    2664: 6e7ede01     	fmul.2d	v1, v16, v30
    2668: 910281c0     	add	x0, x14, #160
    266c: 3cb36801     	str	q1, [x0, x19]
    2670: 6e75de01     	fmul.2d	v1, v16, v21
    2674: 910041c0     	add	x0, x14, #16
    2678: 3cb36801     	str	q1, [x0, x19]
    267c: 6e77de01     	fmul.2d	v1, v16, v23
    2680: 9100c1c0     	add	x0, x14, #48
    2684: 3cb36801     	str	q1, [x0, x19]
    2688: 6e79de01     	fmul.2d	v1, v16, v25
    268c: 910141c0     	add	x0, x14, #80
    2690: 3cb36801     	str	q1, [x0, x19]
    2694: 6e7bde01     	fmul.2d	v1, v16, v27
    2698: 9101c1c0     	add	x0, x14, #112
    269c: 3cb36801     	str	q1, [x0, x19]
    26a0: 6e7dde01     	fmul.2d	v1, v16, v29
    26a4: 910241c0     	add	x0, x14, #144
    26a8: 3cb36801     	str	q1, [x0, x19]
    26ac: 6e7fde01     	fmul.2d	v1, v16, v31
    26b0: 9102c1c0     	add	x0, x14, #176
    26b4: 3cb36801     	str	q1, [x0, x19]
    26b8: d2800016     	mov	x22, #0
    26bc: 9b087d40     	mul	x0, x10, x8
    26c0: 8b000cb3     	add	x19, x5, x0, lsl #3
    26c4: 8b000c35     	add	x21, x1, x0, lsl #3
    26c8: 927ef500     	and	x0, x8, #0xfffffffffffffffc
    26cc: 927f0114     	and	x20, x8, #0x2
    26d0: cb140414     	sub	x20, x0, x20, lsl #1
    26d4: d37df2d7     	lsl	x23, x22, #3
    26d8: 8b160c98     	add	x24, x4, x22, lsl #3
    26dc: aa0903f9     	mov	x25, x9
    26e0: aa0e03fa     	mov	x26, x14
    26e4: 4ea01c01     	mov.16b	v1, v0
    26e8: 4ea01c02     	mov.16b	v2, v0
    26ec: 4ea01c03     	mov.16b	v3, v0
    26f0: 4ea01c04     	mov.16b	v4, v0
    26f4: 4ea01c05     	mov.16b	v5, v0
    26f8: 4ea01c06     	mov.16b	v6, v0
    26fc: 4ea01c07     	mov.16b	v7, v0
    2700: 4ea01c12     	mov.16b	v18, v0
    2704: 3dc00354     	ldr	q20, [x26]
    2708: 3dc00753     	ldr	q19, [x26, #16]
    270c: 3dc00316     	ldr	q22, [x24]
    2710: 3dc00715     	ldr	q21, [x24, #16]
    2714: d1000739     	sub	x25, x25, #1
    2718: 9100835a     	add	x26, x26, #32
    271c: 8b080f18     	add	x24, x24, x8, lsl #3
    2720: 4fd69297     	fmul.2d	v23, v20, v22[0]
    2724: 4e77d652     	fadd.2d	v18, v18, v23
    2728: 4fd69277     	fmul.2d	v23, v19, v22[0]
    272c: 4e77d484     	fadd.2d	v4, v4, v23
    2730: 4fd69a97     	fmul.2d	v23, v20, v22[1]
    2734: 4e77d4e7     	fadd.2d	v7, v7, v23
    2738: 4fd69a76     	fmul.2d	v22, v19, v22[1]
    273c: 4e76d463     	fadd.2d	v3, v3, v22
    2740: 4fd59296     	fmul.2d	v22, v20, v21[0]
    2744: 4e76d4c6     	fadd.2d	v6, v6, v22
    2748: 4fd59276     	fmul.2d	v22, v19, v21[0]
    274c: 4e76d442     	fadd.2d	v2, v2, v22
    2750: 4fd59a94     	fmul.2d	v20, v20, v21[1]
    2754: 4e74d4a5     	fadd.2d	v5, v5, v20
    2758: 4fd59a73     	fmul.2d	v19, v19, v21[1]
    275c: 4e73d421     	fadd.2d	v1, v1, v19
    2760: b5fffd39     	cbnz	x25, 0x2704 <_mech_compact_f64_products+0xb84>
    2764: d37df2c0     	lsl	x0, x22, #3
    2768: 3ce06a74     	ldr	q20, [x19, x0]
    276c: 8b160100     	add	x0, x8, x22
    2770: d37df000     	lsl	x0, x0, #3
    2774: 3ce06a73     	ldr	q19, [x19, x0]
    2778: 4ec71a55     	uzp1.2d	v21, v18, v7
    277c: 6e74de34     	fmul.2d	v20, v17, v20
    2780: 4e74d6b4     	fadd.2d	v20, v21, v20
    2784: 8b160eba     	add	x26, x21, x22, lsl #3
    2788: 3cb76ab4     	str	q20, [x21, x23]
    278c: 4ec75a47     	uzp2.2d	v7, v18, v7
    2790: 6e73de32     	fmul.2d	v18, v17, v19
    2794: 4e72d4e7     	fadd.2d	v7, v7, v18
    2798: 8b080f58     	add	x24, x26, x8, lsl #3
    279c: 3cac6b47     	str	q7, [x26, x12]
    27a0: 91000ad9     	add	x25, x22, #2
    27a4: d37df320     	lsl	x0, x25, #3
    27a8: 3ce06a73     	ldr	q19, [x19, x0]
    27ac: 8b190100     	add	x0, x8, x25
    27b0: d37df000     	lsl	x0, x0, #3
    27b4: 3ce06a72     	ldr	q18, [x19, x0]
    27b8: 4ec518d4     	uzp1.2d	v20, v6, v5
    27bc: 6e73de33     	fmul.2d	v19, v17, v19
    27c0: 4e73d693     	fadd.2d	v19, v20, v19
    27c4: 910042a0     	add	x0, x21, #16
    27c8: 3cb76813     	str	q19, [x0, x23]
    27cc: 4ec558d3     	uzp2.2d	v19, v6, v5
    27d0: 6e72de32     	fmul.2d	v18, v17, v18
    27d4: 4e72d672     	fadd.2d	v18, v19, v18
    27d8: 91004340     	add	x0, x26, #16
    27dc: 3cac6812     	str	q18, [x0, x12]
    27e0: 8b1601a0     	add	x0, x13, x22
    27e4: d37df000     	lsl	x0, x0, #3
    27e8: 3ce06a73     	ldr	q19, [x19, x0]
    27ec: 9b0b5900     	madd	x0, x8, x11, x22
    27f0: d37df000     	lsl	x0, x0, #3
    27f4: 3ce06a72     	ldr	q18, [x19, x0]
    27f8: 4ec31894     	uzp1.2d	v20, v4, v3
    27fc: 6e73de33     	fmul.2d	v19, v17, v19
    2800: 4e73d693     	fadd.2d	v19, v20, v19
    2804: 8b080f17     	add	x23, x24, x8, lsl #3
    2808: 3cac6b13     	str	q19, [x24, x12]
    280c: 4ec35893     	uzp2.2d	v19, v4, v3
    2810: 6e72de32     	fmul.2d	v18, v17, v18
    2814: 4e72d672     	fadd.2d	v18, v19, v18
    2818: 3cac6af2     	str	q18, [x23, x12]
    281c: 8b1901a0     	add	x0, x13, x25
    2820: d37df000     	lsl	x0, x0, #3
    2824: 3ce06a73     	ldr	q19, [x19, x0]
    2828: 9b0b6500     	madd	x0, x8, x11, x25
    282c: d37df000     	lsl	x0, x0, #3
    2830: 3ce06a72     	ldr	q18, [x19, x0]
    2834: 4ec11854     	uzp1.2d	v20, v2, v1
    2838: 6e73de33     	fmul.2d	v19, v17, v19
    283c: 4e73d693     	fadd.2d	v19, v20, v19
    2840: 91004300     	add	x0, x24, #16
    2844: 3cac6813     	str	q19, [x0, x12]
    2848: 4ec15853     	uzp2.2d	v19, v2, v1
    284c: 6e72de32     	fmul.2d	v18, v17, v18
    2850: 4e72d672     	fadd.2d	v18, v19, v18
    2854: 910042e0     	add	x0, x23, #16
    2858: 3cac6812     	str	q18, [x0, x12]
    285c: 910012d6     	add	x22, x22, #4
    2860: eb1402df     	cmp	x22, x20
    2864: 54fff383     	b.lo	0x26d4 <_mech_compact_f64_products+0xb54>
    2868: 360811c8     	tbz	w8, #1, 0x2aa0 <_mech_compact_f64_products+0xf20>
    286c: d37df296     	lsl	x22, x20, #3
    2870: 8b140c97     	add	x23, x4, x20, lsl #3
    2874: aa0903f8     	mov	x24, x9
    2878: 4ea01c01     	mov.16b	v1, v0
    287c: 4ea01c02     	mov.16b	v2, v0
    2880: 4ea01c03     	mov.16b	v3, v0
    2884: 4ea01c04     	mov.16b	v4, v0
    2888: 4ea01c05     	mov.16b	v5, v0
    288c: 4ea01c06     	mov.16b	v6, v0
    2890: 4ea01c07     	mov.16b	v7, v0
    2894: 4ea01c12     	mov.16b	v18, v0
    2898: 4ea01c13     	mov.16b	v19, v0
    289c: 4ea01c14     	mov.16b	v20, v0
    28a0: 4ea01c15     	mov.16b	v21, v0
    28a4: 3dc001d7     	ldr	q23, [x14]
    28a8: 3dc005d6     	ldr	q22, [x14, #16]
    28ac: 3dc002fa     	ldr	q26, [x23]
    28b0: 3dc006f9     	ldr	q25, [x23, #16]
    28b4: 3dc00af8     	ldr	q24, [x23, #32]
    28b8: d1000718     	sub	x24, x24, #1
    28bc: 910081ce     	add	x14, x14, #32
    28c0: 8b080ef7     	add	x23, x23, x8, lsl #3
    28c4: 4fda92fb     	fmul.2d	v27, v23, v26[0]
    28c8: 4e7bd400     	fadd.2d	v0, v0, v27
    28cc: 4fda92db     	fmul.2d	v27, v22, v26[0]
    28d0: 4e7bd4c6     	fadd.2d	v6, v6, v27
    28d4: 4fda9afb     	fmul.2d	v27, v23, v26[1]
    28d8: 4e7bd6b5     	fadd.2d	v21, v21, v27
    28dc: 4fda9ada     	fmul.2d	v26, v22, v26[1]
    28e0: 4e7ad4a5     	fadd.2d	v5, v5, v26
    28e4: 4fd992fa     	fmul.2d	v26, v23, v25[0]
    28e8: 4e7ad694     	fadd.2d	v20, v20, v26
    28ec: 4fd992da     	fmul.2d	v26, v22, v25[0]
    28f0: 4e7ad484     	fadd.2d	v4, v4, v26
    28f4: 4fd99afa     	fmul.2d	v26, v23, v25[1]
    28f8: 4e7ad673     	fadd.2d	v19, v19, v26
    28fc: 4fd99ad9     	fmul.2d	v25, v22, v25[1]
    2900: 4e79d463     	fadd.2d	v3, v3, v25
    2904: 4fd892f9     	fmul.2d	v25, v23, v24[0]
    2908: 4e79d652     	fadd.2d	v18, v18, v25
    290c: 4fd892d9     	fmul.2d	v25, v22, v24[0]
    2910: 4e79d442     	fadd.2d	v2, v2, v25
    2914: 4fd89af7     	fmul.2d	v23, v23, v24[1]
    2918: 4e77d4e7     	fadd.2d	v7, v7, v23
    291c: 4fd89ad6     	fmul.2d	v22, v22, v24[1]
    2920: 4e76d421     	fadd.2d	v1, v1, v22
    2924: b5fffc18     	cbnz	x24, 0x28a4 <_mech_compact_f64_products+0xd24>
    2928: d37df280     	lsl	x0, x20, #3
    292c: 3ce06a77     	ldr	q23, [x19, x0]
    2930: 8b140100     	add	x0, x8, x20
    2934: d37df000     	lsl	x0, x0, #3
    2938: 3ce06a76     	ldr	q22, [x19, x0]
    293c: 4ed51818     	uzp1.2d	v24, v0, v21
    2940: 6e77de37     	fmul.2d	v23, v17, v23
    2944: 4e77d717     	fadd.2d	v23, v24, v23
    2948: 8b140eb7     	add	x23, x21, x20, lsl #3
    294c: 3cb66ab7     	str	q23, [x21, x22]
    2950: 4ed55817     	uzp2.2d	v23, v0, v21
    2954: 6e76de38     	fmul.2d	v24, v17, v22
    2958: 4e78d6f7     	fadd.2d	v23, v23, v24
    295c: 8b080eee     	add	x14, x23, x8, lsl #3
    2960: 3cac6af7     	str	q23, [x23, x12]
    2964: 91000a98     	add	x24, x20, #2
    2968: d37df300     	lsl	x0, x24, #3
    296c: 3ce06a79     	ldr	q25, [x19, x0]
    2970: 8b180100     	add	x0, x8, x24
    2974: d37df000     	lsl	x0, x0, #3
    2978: 3ce06a78     	ldr	q24, [x19, x0]
    297c: 4ed31a9a     	uzp1.2d	v26, v20, v19
    2980: 6e79de39     	fmul.2d	v25, v17, v25
    2984: 4e79d759     	fadd.2d	v25, v26, v25
    2988: 910042a0     	add	x0, x21, #16
    298c: 3cb66819     	str	q25, [x0, x22]
    2990: 4ed35a99     	uzp2.2d	v25, v20, v19
    2994: 6e78de3a     	fmul.2d	v26, v17, v24
    2998: 4e7ad739     	fadd.2d	v25, v25, v26
    299c: 910042e0     	add	x0, x23, #16
    29a0: 3cac6819     	str	q25, [x0, x12]
    29a4: 9100129a     	add	x26, x20, #4
    29a8: d37df340     	lsl	x0, x26, #3
    29ac: 3ce06a7b     	ldr	q27, [x19, x0]
    29b0: 8b1a0100     	add	x0, x8, x26
    29b4: d37df000     	lsl	x0, x0, #3
    29b8: 3ce06a7a     	ldr	q26, [x19, x0]
    29bc: 4ec71a5c     	uzp1.2d	v28, v18, v7
    29c0: 6e7bde3b     	fmul.2d	v27, v17, v27
    29c4: 4e7bd79b     	fadd.2d	v27, v28, v27
    29c8: 910082a0     	add	x0, x21, #32
    29cc: 3cb6681b     	str	q27, [x0, x22]
    29d0: 4ec75a5b     	uzp2.2d	v27, v18, v7
    29d4: 6e7ade3c     	fmul.2d	v28, v17, v26
    29d8: 4e7cd77b     	fadd.2d	v27, v27, v28
    29dc: 910082e0     	add	x0, x23, #32
    29e0: 3cac681b     	str	q27, [x0, x12]
    29e4: 8b1401a0     	add	x0, x13, x20
    29e8: d37df000     	lsl	x0, x0, #3
    29ec: 3ce06a7d     	ldr	q29, [x19, x0]
    29f0: 9b0b5100     	madd	x0, x8, x11, x20
    29f4: d37df000     	lsl	x0, x0, #3
    29f8: 3ce06a7c     	ldr	q28, [x19, x0]
    29fc: 4ec518de     	uzp1.2d	v30, v6, v5
    2a00: 6e7dde3d     	fmul.2d	v29, v17, v29
    2a04: 4e7dd7dd     	fadd.2d	v29, v30, v29
    2a08: 8b080ddc     	add	x28, x14, x8, lsl #3
    2a0c: 3cac69dd     	str	q29, [x14, x12]
    2a10: 4ec558dd     	uzp2.2d	v29, v6, v5
    2a14: 6e7cde3e     	fmul.2d	v30, v17, v28
    2a18: 4e7ed7bd     	fadd.2d	v29, v29, v30
    2a1c: 3cac6b9d     	str	q29, [x28, x12]
    2a20: 8b1801a0     	add	x0, x13, x24
    2a24: d37df000     	lsl	x0, x0, #3
    2a28: 3ce06a7f     	ldr	q31, [x19, x0]
    2a2c: 9b0b6100     	madd	x0, x8, x11, x24
    2a30: d37df000     	lsl	x0, x0, #3
    2a34: 3ce06a7e     	ldr	q30, [x19, x0]
    2a38: 4ec31880     	uzp1.2d	v0, v4, v3
    2a3c: 6e7fde3f     	fmul.2d	v31, v17, v31
    2a40: 4e7fd41f     	fadd.2d	v31, v0, v31
    2a44: 910041c0     	add	x0, x14, #16
    2a48: 3cac681f     	str	q31, [x0, x12]
    2a4c: 4ec3589f     	uzp2.2d	v31, v4, v3
    2a50: 6e7ede20     	fmul.2d	v0, v17, v30
    2a54: 4e60d7ff     	fadd.2d	v31, v31, v0
    2a58: 91004380     	add	x0, x28, #16
    2a5c: 3cac681f     	str	q31, [x0, x12]
    2a60: 8b1a01a0     	add	x0, x13, x26
    2a64: d37df000     	lsl	x0, x0, #3
    2a68: 3ce06a63     	ldr	q3, [x19, x0]
    2a6c: 9b0b6900     	madd	x0, x8, x11, x26
    2a70: d37df000     	lsl	x0, x0, #3
    2a74: 3ce06a60     	ldr	q0, [x19, x0]
    2a78: 4ec11844     	uzp1.2d	v4, v2, v1
    2a7c: 6e63de23     	fmul.2d	v3, v17, v3
    2a80: 4e63d483     	fadd.2d	v3, v4, v3
    2a84: 910081c0     	add	x0, x14, #32
    2a88: 3cac6803     	str	q3, [x0, x12]
    2a8c: 4ec15841     	uzp2.2d	v1, v2, v1
    2a90: 6e60de20     	fmul.2d	v0, v17, v0
    2a94: 4e60d420     	fadd.2d	v0, v1, v0
    2a98: 91008380     	add	x0, x28, #32
    2a9c: 3cac6800     	str	q0, [x0, x12]
    2aa0: 9100114a     	add	x10, x10, #4
    2aa4: eb02015f     	cmp	x10, x2
    2aa8: 54ffc803     	b.lo	0x23a8 <_mech_compact_f64_products+0x828>
    2aac: 91400bff     	add	sp, sp, #2, lsl #12     ; =8192
    2ab0: a8c153f3     	ldp	x19, x20, [sp], #16
    2ab4: a8c15bf5     	ldp	x21, x22, [sp], #16
    2ab8: a8c163f7     	ldp	x23, x24, [sp], #16
    2abc: a8c16bf9     	ldp	x25, x26, [sp], #16
    2ac0: a8c173fb     	ldp	x27, x28, [sp], #16
    2ac4: a8c17bfd     	ldp	x29, x30, [sp], #16
    2ac8: d65f0fff     	retab
		...
