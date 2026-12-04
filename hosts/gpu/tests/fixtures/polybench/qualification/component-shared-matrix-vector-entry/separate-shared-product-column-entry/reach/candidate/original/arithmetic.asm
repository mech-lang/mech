
/private/tmp/mech-polybench-optimization/separate-shared-product-column-entry/qualified/entry/mvt/original/entry.o:	file format mach-o arm64

Disassembly of section __TEXT,__text:

0000000000001e00 <_mech_compact_closed_v2>:
    1e00: d503237f     	pacibsp
    1e04: a9bf7bfd     	stp	x29, x30, [sp, #-16]!
    1e08: 910003fd     	mov	x29, sp
    1e0c: a9bf73fb     	stp	x27, x28, [sp, #-16]!
    1e10: a9bf6bf9     	stp	x25, x26, [sp, #-16]!
    1e14: a9bf63f7     	stp	x23, x24, [sp, #-16]!
    1e18: a9bf5bf5     	stp	x21, x22, [sp, #-16]!
    1e1c: a9bf53f3     	stp	x19, x20, [sp, #-16]!
    1e20: 6dbf27e8     	stp	d8, d9, [sp, #-16]!
    1e24: d10043ff     	sub	sp, sp, #16
    1e28: aa0203fb     	mov	x27, x2
    1e2c: f80003e0     	stur	x0, [sp]
    1e30: f9400035     	ldr	x21, [x1]
    1e34: f940042b     	ldr	x11, [x1, #8]
    1e38: f940082c     	ldr	x12, [x1, #16]
    1e3c: f9400c34     	ldr	x20, [x1, #24]
    1e40: f9401033     	ldr	x19, [x1, #32]
    1e44: f940142a     	ldr	x10, [x1, #40]
    1e48: 9b137e88     	mul	x8, x20, x19
    1e4c: 9bd37e8d     	umulh	x13, x20, x19
    1e50: f10001bf     	cmp	x13, #0
    1e54: 9a9f07ed     	cset	x13, ne
    1e58: 52928063     	mov	w3, #37891
    1e5c: 72a00023     	movk	w3, #1, lsl #16
    1e60: 53001dad     	uxtb	w13, w13
    1e64: 710001bf     	cmp	w13, #0
    1e68: 54007fc1     	b.ne	0x2e60 <_mech_compact_closed_v2+0x1060>
    1e6c: 92fe000e     	mov	x14, #1152921504606846975
    1e70: 52928063     	mov	w3, #37891
    1e74: 72a00023     	movk	w3, #1, lsl #16
    1e78: eb0b011f     	cmp	x8, x11
    1e7c: fa4c0162     	ccmp	x11, x12, #2, eq
    1e80: fa4e9162     	ccmp	x11, x14, #2, ls
    1e84: 54007ee8     	b.hi	0x2e60 <_mech_compact_closed_v2+0x1060>
    1e88: d37df160     	lsl	x0, x11, #3
    1e8c: ab0002a0     	adds	x0, x21, x0
    1e90: 9a9f37e0     	cset	x0, hs
    1e94: f100017f     	cmp	x11, #0
    1e98: 9a9f17e2     	cset	x2, eq
    1e9c: f10002bf     	cmp	x21, #0
    1ea0: 9a9f07e3     	cset	x3, ne
    1ea4: 2a030042     	orr	w2, w2, w3
    1ea8: 92400aa3     	and	x3, x21, #0x7
    1eac: f100007f     	cmp	x3, #0
    1eb0: 9a9f17e3     	cset	x3, eq
    1eb4: 0a030042     	and	w2, w2, w3
    1eb8: 53001c00     	uxtb	w0, w0
    1ebc: 7100001f     	cmp	w0, #0
    1ec0: 9a9f17e0     	cset	x0, eq
    1ec4: 0a000040     	and	w0, w2, w0
    1ec8: 52928063     	mov	w3, #37891
    1ecc: 72a00023     	movk	w3, #1, lsl #16
    1ed0: 53001c00     	uxtb	w0, w0
    1ed4: b4007680     	cbz	x0, 0x2da4 <_mech_compact_closed_v2+0xfa4>
    1ed8: 52928063     	mov	w3, #37891
    1edc: 72a00023     	movk	w3, #1, lsl #16
    1ee0: f100015f     	cmp	x10, #0
    1ee4: 54007661     	b.ne	0x2db0 <_mech_compact_closed_v2+0xfb0>
    1ee8: 52928063     	mov	w3, #37891
    1eec: 72a00023     	movk	w3, #1, lsl #16
    1ef0: f100029f     	cmp	x20, #0
    1ef4: 54007640     	b.eq	0x2dbc <_mech_compact_closed_v2+0xfbc>
    1ef8: 52928063     	mov	w3, #37891
    1efc: 72a00023     	movk	w3, #1, lsl #16
    1f00: f100027f     	cmp	x19, #0
    1f04: 54007620     	b.eq	0x2dc8 <_mech_compact_closed_v2+0xfc8>
    1f08: f9403037     	ldr	x23, [x1, #96]
    1f0c: f9403422     	ldr	x2, [x1, #104]
    1f10: f9403820     	ldr	x0, [x1, #112]
    1f14: f9403c25     	ldr	x5, [x1, #120]
    1f18: f9404026     	ldr	x6, [x1, #128]
    1f1c: f9404424     	ldr	x4, [x1, #136]
    1f20: d2800028     	mov	x8, #1
    1f24: d2800007     	mov	x7, #0
    1f28: 52928063     	mov	w3, #37891
    1f2c: 72a00023     	movk	w3, #1, lsl #16
    1f30: eb13005f     	cmp	x2, x19
    1f34: fa5300a0     	ccmp	x5, x19, #0, eq
    1f38: fa4800c0     	ccmp	x6, x8, #0, eq
    1f3c: fa530000     	ccmp	x0, x19, #0, eq
    1f40: fa472080     	ccmp	x4, x7, #0, hs
    1f44: 54007481     	b.ne	0x2dd4 <_mech_compact_closed_v2+0xfd4>
    1f48: d37df27a     	lsl	x26, x19, #3
    1f4c: ab1a02e0     	adds	x0, x23, x26
    1f50: 9a9f37e4     	cset	x4, hs
    1f54: 92400ae0     	and	x0, x23, #0x7
    1f58: d2800002     	mov	x2, #0
    1f5c: 52800005     	mov	w5, #0
    1f60: 52928063     	mov	w3, #37891
    1f64: 72a00023     	movk	w3, #1, lsl #16
    1f68: 53001c84     	uxtb	w4, w4
    1f6c: 53001ca5     	uxtb	w5, w5
    1f70: f100001f     	cmp	x0, #0
    1f74: fa4202e4     	ccmp	x23, x2, #4, eq
    1f78: 7a451080     	ccmp	w4, w5, #0, ne
    1f7c: 54007321     	b.ne	0x2de0 <_mech_compact_closed_v2+0xfe0>
    1f80: f9401836     	ldr	x22, [x1, #48]
    1f84: f9401c22     	ldr	x2, [x1, #56]
    1f88: f9402020     	ldr	x0, [x1, #64]
    1f8c: f9402425     	ldr	x5, [x1, #72]
    1f90: f9402826     	ldr	x6, [x1, #80]
    1f94: f9402c24     	ldr	x4, [x1, #88]
    1f98: d2800028     	mov	x8, #1
    1f9c: d2800007     	mov	x7, #0
    1fa0: 52928063     	mov	w3, #37891
    1fa4: 72a00023     	movk	w3, #1, lsl #16
    1fa8: eb14005f     	cmp	x2, x20
    1fac: fa5400a0     	ccmp	x5, x20, #0, eq
    1fb0: fa4800c0     	ccmp	x6, x8, #0, eq
    1fb4: fa540000     	ccmp	x0, x20, #0, eq
    1fb8: fa472080     	ccmp	x4, x7, #0, hs
    1fbc: 54007181     	b.ne	0x2dec <_mech_compact_closed_v2+0xfec>
    1fc0: d37df280     	lsl	x0, x20, #3
    1fc4: ab0002c2     	adds	x2, x22, x0
    1fc8: 9a9f37e5     	cset	x5, hs
    1fcc: 92400ac2     	and	x2, x22, #0x7
    1fd0: d2800004     	mov	x4, #0
    1fd4: 52800006     	mov	w6, #0
    1fd8: 52928063     	mov	w3, #37891
    1fdc: 72a00023     	movk	w3, #1, lsl #16
    1fe0: 53001ca5     	uxtb	w5, w5
    1fe4: 53001cc6     	uxtb	w6, w6
    1fe8: f100005f     	cmp	x2, #0
    1fec: fa4402c4     	ccmp	x22, x4, #4, eq
    1ff0: 7a4610a0     	ccmp	w5, w6, #0, ne
    1ff4: 54007021     	b.ne	0x2df8 <_mech_compact_closed_v2+0xff8>
    1ff8: 52928063     	mov	w3, #37891
    1ffc: 72a00023     	movk	w3, #1, lsl #16
    2000: b2407fe2     	mov	x2, #4294967295
    2004: eb02029f     	cmp	x20, x2
    2008: 54006fe8     	b.hi	0x2e04 <_mech_compact_closed_v2+0x1004>
    200c: f9406039     	ldr	x25, [x1, #192]
    2010: f9406424     	ldr	x4, [x1, #200]
    2014: f9406822     	ldr	x2, [x1, #208]
    2018: f9406c26     	ldr	x6, [x1, #216]
    201c: f9407027     	ldr	x7, [x1, #224]
    2020: f9407425     	ldr	x5, [x1, #232]
    2024: d2800029     	mov	x9, #1
    2028: d2800008     	mov	x8, #0
    202c: 52928063     	mov	w3, #37891
    2030: 72a00023     	movk	w3, #1, lsl #16
    2034: eb14009f     	cmp	x4, x20
    2038: fa5400c0     	ccmp	x6, x20, #0, eq
    203c: fa4900e0     	ccmp	x7, x9, #0, eq
    2040: fa540040     	ccmp	x2, x20, #0, eq
    2044: fa4820a0     	ccmp	x5, x8, #0, hs
    2048: 54006e41     	b.ne	0x2e10 <_mech_compact_closed_v2+0x1010>
    204c: ab000324     	adds	x4, x25, x0
    2050: 9a9f37e7     	cset	x7, hs
    2054: 92400b25     	and	x5, x25, #0x7
    2058: d2800006     	mov	x6, #0
    205c: 52800008     	mov	w8, #0
    2060: 52928063     	mov	w3, #37891
    2064: 72a00023     	movk	w3, #1, lsl #16
    2068: 53001ce4     	uxtb	w4, w7
    206c: 53001d07     	uxtb	w7, w8
    2070: f10000bf     	cmp	x5, #0
    2074: fa460324     	ccmp	x25, x6, #4, eq
    2078: 7a471080     	ccmp	w4, w7, #0, ne
    207c: 54006d01     	b.ne	0x2e1c <_mech_compact_closed_v2+0x101c>
    2080: f9404838     	ldr	x24, [x1, #144]
    2084: f9404c2b     	ldr	x11, [x1, #152]
    2088: f940502a     	ldr	x10, [x1, #160]
    208c: f940542d     	ldr	x13, [x1, #168]
    2090: f940582e     	ldr	x14, [x1, #176]
    2094: f9405c2c     	ldr	x12, [x1, #184]
    2098: aa0103fc     	mov	x28, x1
    209c: d2800020     	mov	x0, #1
    20a0: d280000f     	mov	x15, #0
    20a4: 52928063     	mov	w3, #37891
    20a8: 72a00023     	movk	w3, #1, lsl #16
    20ac: eb13017f     	cmp	x11, x19
    20b0: fa5301a0     	ccmp	x13, x19, #0, eq
    20b4: fa4001c0     	ccmp	x14, x0, #0, eq
    20b8: fa530140     	ccmp	x10, x19, #0, eq
    20bc: fa4f2180     	ccmp	x12, x15, #0, hs
    20c0: 54006b41     	b.ne	0x2e28 <_mech_compact_closed_v2+0x1028>
    20c4: ab1a0300     	adds	x0, x24, x26
    20c8: 9a9f37e2     	cset	x2, hs
    20cc: 92400b00     	and	x0, x24, #0x7
    20d0: d2800001     	mov	x1, #0
    20d4: 52800004     	mov	w4, #0
    20d8: 52928063     	mov	w3, #37891
    20dc: 72a00023     	movk	w3, #1, lsl #16
    20e0: 53001c42     	uxtb	w2, w2
    20e4: 53001c84     	uxtb	w4, w4
    20e8: f100001f     	cmp	x0, #0
    20ec: fa410304     	ccmp	x24, x1, #4, eq
    20f0: 7a441040     	ccmp	w2, w4, #0, ne
    20f4: 54006a01     	b.ne	0x2e34 <_mech_compact_closed_v2+0x1034>
    20f8: 52928063     	mov	w3, #37891
    20fc: 72a00023     	movk	w3, #1, lsl #16
    2100: b2407fe0     	mov	x0, #4294967295
    2104: eb00027f     	cmp	x19, x0
    2108: 540069e8     	b.hi	0x2e44 <_mech_compact_closed_v2+0x1044>
    210c: 90000003     	adrp	x3, 0x2000 <_mech_compact_closed_v2+0x30c>
    2110: f9400063     	ldr	x3, [x3]
    2114: f84003e0     	ldur	x0, [sp]
    2118: aa1403e1     	mov	x1, x20
    211c: aa1303e2     	mov	x2, x19
    2120: d63f0060     	blr	x3
    2124: 52928063     	mov	w3, #37891
    2128: 72a00023     	movk	w3, #1, lsl #16
    212c: f100001f     	cmp	x0, #0
    2130: 54006920     	b.eq	0x2e54 <_mech_compact_closed_v2+0x1054>
    2134: aa1b03e2     	mov	x2, x27
    2138: f9400803     	ldr	x3, [x0, #16]
    213c: f9402001     	ldr	x1, [x0, #64]
    2140: d29999a4     	mov	x4, #52429
    2144: f2b99984     	movk	x4, #52428, lsl #16
    2148: f2d99984     	movk	x4, #52428, lsl #32
    214c: f2f99984     	movk	x4, #52428, lsl #48
    2150: 9bc47e64     	umulh	x4, x19, x4
    2154: d343fc84     	lsr	x4, x4, #3
    2158: d2800145     	mov	x5, #10
    215c: 9b057c85     	mul	x5, x4, x5
    2160: d2800046     	mov	x6, #2
    2164: 92400287     	and	x7, x20, #0x1
    2168: d2800008     	mov	x8, #0
    216c: eb1300bf     	cmp	x5, x19
    2170: fa460080     	ccmp	x4, x6, #0, eq
    2174: fa4820e0     	ccmp	x7, x8, #0, hs
    2178: 540040e0     	b.eq	0x2994 <_mech_compact_closed_v2+0xb94>
    217c: d2955564     	mov	x4, #43691
    2180: f2b55544     	movk	x4, #43690, lsl #16
    2184: f2d55544     	movk	x4, #43690, lsl #32
    2188: f2f55544     	movk	x4, #43690, lsl #48
    218c: 9bc47e84     	umulh	x4, x20, x4
    2190: d2800046     	mov	x6, #2
    2194: d342fc88     	lsr	x8, x4, #2
    2198: d28000c4     	mov	x4, #6
    219c: 9b047d07     	mul	x7, x8, x4
    21a0: 92400269     	and	x9, x19, #0x1
    21a4: d280000a     	mov	x10, #0
    21a8: d280006c     	mov	x12, #3
    21ac: 9280000d     	mov	x13, #-1
    21b0: 9b0c3504     	madd	x4, x8, x12, x13
    21b4: 8b140285     	add	x5, x20, x20
    21b8: 9b04166b     	madd	x11, x19, x4, x5
    21bc: d343fe65     	lsr	x5, x19, #3
    21c0: d341fe64     	lsr	x4, x19, #1
    21c4: 9240048e     	and	x14, x4, #0x3
    21c8: 8b0e00ae     	add	x14, x5, x14
    21cc: 9b0c35cc     	madd	x12, x14, x12, x13
    21d0: 8b13026d     	add	x13, x19, x19
    21d4: 9b0c368c     	madd	x12, x20, x12, x13
    21d8: eb1400ff     	cmp	x7, x20
    21dc: fa4a0120     	ccmp	x9, x10, #0, eq
    21e0: fa460100     	ccmp	x8, x6, #0, eq
    21e4: fa4c2162     	ccmp	x11, x12, #2, hs
    21e8: 54002ca3     	b.lo	0x277c <_mech_compact_closed_v2+0x97c>
    21ec: b5000645     	cbnz	x5, 0x22b4 <_mech_compact_closed_v2+0x4b4>
    21f0: f1000a7f     	cmp	x19, #2
    21f4: 540002e2     	b.hs	0x2250 <_mech_compact_closed_v2+0x450>
    21f8: fd4002e0     	ldr	d0, [x23]
    21fc: 0f00041b     	movi.2s	v27, #0
    2200: aa1403e4     	mov	x4, x20
    2204: aa1903e5     	mov	x5, x25
    2208: aa0303e6     	mov	x6, x3
    220c: aa1503e7     	mov	x7, x21
    2210: fd4000a1     	ldr	d1, [x5]
    2214: fd4000e2     	ldr	d2, [x7]
    2218: 1e600843     	fmul	d3, d2, d0
    221c: 0f000404     	movi.2s	v4, #0
    2220: 1e632883     	fadd	d3, d4, d3
    2224: fd0000c3     	str	d3, [x6]
    2228: d1000484     	sub	x4, x4, #1
    222c: 8b130ce7     	add	x7, x7, x19, lsl #3
    2230: 910020c6     	add	x6, x6, #8
    2234: 910020a5     	add	x5, x5, #8
    2238: 1e610841     	fmul	d1, d2, d1
    223c: 1e612b7b     	fadd	d27, d27, d1
    2240: b5fffe84     	cbnz	x4, 0x2210 <_mech_compact_closed_v2+0x410>
    2244: fd00003b     	str	d27, [x1]
    2248: d2800024     	mov	x4, #1
    224c: 14000097     	b	0x24a8 <_mech_compact_closed_v2+0x6a8>
    2250: 3dc002e0     	ldr	q0, [x23]
    2254: 4f00e401     	movi.16b	v1, #0
    2258: 0f000402     	movi.2s	v2, #0
    225c: aa1403e4     	mov	x4, x20
    2260: aa1903e5     	mov	x5, x25
    2264: aa0303e6     	mov	x6, x3
    2268: aa1503e7     	mov	x7, x21
    226c: fd4000a3     	ldr	d3, [x5]
    2270: 3dc000e4     	ldr	q4, [x7]
    2274: 6e60dc85     	fmul.2d	v5, v4, v0
    2278: 1e652846     	fadd	d6, d2, d5
    227c: 5e1804a5     	mov	d5, v5[1]
    2280: 1e6528c5     	fadd	d5, d6, d5
    2284: fd0000c5     	str	d5, [x6]
    2288: d1000484     	sub	x4, x4, #1
    228c: 8b130ce7     	add	x7, x7, x19, lsl #3
    2290: 910020c6     	add	x6, x6, #8
    2294: 910020a5     	add	x5, x5, #8
    2298: 4e080463     	dup.2d	v3, v3[0]
    229c: 6e63dc83     	fmul.2d	v3, v4, v3
    22a0: 4e63d421     	fadd.2d	v1, v1, v3
    22a4: b5fffe44     	cbnz	x4, 0x226c <_mech_compact_closed_v2+0x46c>
    22a8: 3d800021     	str	q1, [x1]
    22ac: d2800044     	mov	x4, #2
    22b0: 1400007e     	b	0x24a8 <_mech_compact_closed_v2+0x6a8>
    22b4: 3dc002f0     	ldr	q16, [x23]
    22b8: 3dc006e7     	ldr	q7, [x23, #16]
    22bc: 3dc00ae6     	ldr	q6, [x23, #32]
    22c0: 3dc00ee5     	ldr	q5, [x23, #48]
    22c4: d341fe84     	lsr	x4, x20, #1
    22c8: 4f00e400     	movi.16b	v0, #0
    22cc: b4000144     	cbz	x4, 0x22f4 <_mech_compact_closed_v2+0x4f4>
    22d0: aa0303e6     	mov	x6, x3
    22d4: aa1903e7     	mov	x7, x25
    22d8: aa0403e8     	mov	x8, x4
    22dc: aa1503e9     	mov	x9, x21
    22e0: 4ea01c01     	mov.16b	v1, v0
    22e4: 4ea01c02     	mov.16b	v2, v0
    22e8: 4ea01c03     	mov.16b	v3, v0
    22ec: 4ea01c04     	mov.16b	v4, v0
    22f0: 14000009     	b	0x2314 <_mech_compact_closed_v2+0x514>
    22f4: aa0303e6     	mov	x6, x3
    22f8: aa1903e7     	mov	x7, x25
    22fc: aa1503e9     	mov	x9, x21
    2300: 4ea01c01     	mov.16b	v1, v0
    2304: 4ea01c02     	mov.16b	v2, v0
    2308: 4ea01c03     	mov.16b	v3, v0
    230c: 4ea01c04     	mov.16b	v4, v0
    2310: 1400003c     	b	0x2400 <_mech_compact_closed_v2+0x600>
    2314: 3dc000f1     	ldr	q17, [x7]
    2318: 3dc00138     	ldr	q24, [x9]
    231c: 8b130d2a     	add	x10, x9, x19, lsl #3
    2320: 3cfa6939     	ldr	q25, [x9, x26]
    2324: 3dc00536     	ldr	q22, [x9, #16]
    2328: 9100412b     	add	x11, x9, #16
    232c: 3cfa6977     	ldr	q23, [x11, x26]
    2330: 3dc00934     	ldr	q20, [x9, #32]
    2334: 9100812b     	add	x11, x9, #32
    2338: 3cfa6975     	ldr	q21, [x11, x26]
    233c: 3dc00d32     	ldr	q18, [x9, #48]
    2340: 9100c129     	add	x9, x9, #48
    2344: 3cfa6933     	ldr	q19, [x9, x26]
    2348: 6e70df1a     	fmul.2d	v26, v24, v16
    234c: 6e70df3b     	fmul.2d	v27, v25, v16
    2350: 4edb1b5c     	uzp1.2d	v28, v26, v27
    2354: 4e7cd41c     	fadd.2d	v28, v0, v28
    2358: 4edb5b5a     	uzp2.2d	v26, v26, v27
    235c: 4e7ad79a     	fadd.2d	v26, v28, v26
    2360: 6e67dedb     	fmul.2d	v27, v22, v7
    2364: 6e67defc     	fmul.2d	v28, v23, v7
    2368: 4edc1b7d     	uzp1.2d	v29, v27, v28
    236c: 4e7dd75a     	fadd.2d	v26, v26, v29
    2370: 4edc5b7b     	uzp2.2d	v27, v27, v28
    2374: 4e7bd75a     	fadd.2d	v26, v26, v27
    2378: 6e66de9b     	fmul.2d	v27, v20, v6
    237c: 6e66debc     	fmul.2d	v28, v21, v6
    2380: 4edc1b7d     	uzp1.2d	v29, v27, v28
    2384: 4e7dd75a     	fadd.2d	v26, v26, v29
    2388: 4edc5b7b     	uzp2.2d	v27, v27, v28
    238c: 4e7bd75a     	fadd.2d	v26, v26, v27
    2390: 6e65de5b     	fmul.2d	v27, v18, v5
    2394: 6e65de7c     	fmul.2d	v28, v19, v5
    2398: 4edc1b7d     	uzp1.2d	v29, v27, v28
    239c: 4e7dd75a     	fadd.2d	v26, v26, v29
    23a0: 4edc5b7b     	uzp2.2d	v27, v27, v28
    23a4: 4e7bd75a     	fadd.2d	v26, v26, v27
    23a8: 3d8000da     	str	q26, [x6]
    23ac: d1000508     	sub	x8, x8, #1
    23b0: 8b130d49     	add	x9, x10, x19, lsl #3
    23b4: 910040c6     	add	x6, x6, #16
    23b8: 910040e7     	add	x7, x7, #16
    23bc: 4fd19318     	fmul.2d	v24, v24, v17[0]
    23c0: 4e78d484     	fadd.2d	v4, v4, v24
    23c4: 4fd19b38     	fmul.2d	v24, v25, v17[1]
    23c8: 4e78d484     	fadd.2d	v4, v4, v24
    23cc: 4fd192d6     	fmul.2d	v22, v22, v17[0]
    23d0: 4e76d463     	fadd.2d	v3, v3, v22
    23d4: 4fd19af6     	fmul.2d	v22, v23, v17[1]
    23d8: 4e76d463     	fadd.2d	v3, v3, v22
    23dc: 4fd19294     	fmul.2d	v20, v20, v17[0]
    23e0: 4e74d442     	fadd.2d	v2, v2, v20
    23e4: 4fd19ab4     	fmul.2d	v20, v21, v17[1]
    23e8: 4e74d442     	fadd.2d	v2, v2, v20
    23ec: 4fd19252     	fmul.2d	v18, v18, v17[0]
    23f0: 4e72d421     	fadd.2d	v1, v1, v18
    23f4: 4fd19a71     	fmul.2d	v17, v19, v17[1]
    23f8: 4e71d421     	fadd.2d	v1, v1, v17
    23fc: b5fff8c8     	cbnz	x8, 0x2314 <_mech_compact_closed_v2+0x514>
    2400: 36000434     	tbz	w20, #0, 0x2484 <_mech_compact_closed_v2+0x684>
    2404: fd4000f4     	ldr	d20, [x7]
    2408: 3dc00135     	ldr	q21, [x9]
    240c: 3dc00533     	ldr	q19, [x9, #16]
    2410: 3dc00932     	ldr	q18, [x9, #32]
    2414: 3dc00d31     	ldr	q17, [x9, #48]
    2418: 0f000416     	movi.2s	v22, #0
    241c: 6e70deb0     	fmul.2d	v16, v21, v16
    2420: 1e702ad6     	fadd	d22, d22, d16
    2424: 5e180610     	mov	d16, v16[1]
    2428: 1e702ad0     	fadd	d16, d22, d16
    242c: 6e67de67     	fmul.2d	v7, v19, v7
    2430: 1e672a10     	fadd	d16, d16, d7
    2434: 5e1804e7     	mov	d7, v7[1]
    2438: 1e672a07     	fadd	d7, d16, d7
    243c: 6e66de46     	fmul.2d	v6, v18, v6
    2440: 1e6628e7     	fadd	d7, d7, d6
    2444: 5e1804c6     	mov	d6, v6[1]
    2448: 1e6628e6     	fadd	d6, d7, d6
    244c: 6e65de25     	fmul.2d	v5, v17, v5
    2450: 1e6528c6     	fadd	d6, d6, d5
    2454: 5e1804a5     	mov	d5, v5[1]
    2458: 1e6528c5     	fadd	d5, d6, d5
    245c: fd0000c5     	str	d5, [x6]
    2460: 4e080685     	dup.2d	v5, v20[0]
    2464: 6e65dea6     	fmul.2d	v6, v21, v5
    2468: 4e66d484     	fadd.2d	v4, v4, v6
    246c: 6e65de66     	fmul.2d	v6, v19, v5
    2470: 4e66d463     	fadd.2d	v3, v3, v6
    2474: 6e65de46     	fmul.2d	v6, v18, v5
    2478: 4e66d442     	fadd.2d	v2, v2, v6
    247c: 6e65de25     	fmul.2d	v5, v17, v5
    2480: 4e65d421     	fadd.2d	v1, v1, v5
    2484: 3d800024     	str	q4, [x1]
    2488: 3d800423     	str	q3, [x1, #16]
    248c: 3d800822     	str	q2, [x1, #32]
    2490: 3d800c21     	str	q1, [x1, #48]
    2494: d2800006     	mov	x6, #0
    2498: d10004a5     	sub	x5, x5, #1
    249c: eb0500df     	cmp	x6, x5
    24a0: 54000703     	b.lo	0x2580 <_mech_compact_closed_v2+0x780>
    24a4: 927df264     	and	x4, x19, #0xfffffffffffffff8
    24a8: d2800005     	mov	x5, #0
    24ac: cb040268     	sub	x8, x19, x4
    24b0: d341fd09     	lsr	x9, x8, #1
    24b4: eb0900bf     	cmp	x5, x9
    24b8: 540002e3     	b.lo	0x2514 <_mech_compact_closed_v2+0x714>
    24bc: 360032e8     	tbz	w8, #0, 0x2b18 <_mech_compact_closed_v2+0xd18>
    24c0: d100066d     	sub	x13, x19, #1
    24c4: fc6d7af0     	ldr	d16, [x23, x13, lsl #3]
    24c8: 8b0d0eae     	add	x14, x21, x13, lsl #3
    24cc: 0f000413     	movi.2s	v19, #0
    24d0: aa1403e4     	mov	x4, x20
    24d4: aa0303e5     	mov	x5, x3
    24d8: fd400331     	ldr	d17, [x25]
    24dc: fd4000b4     	ldr	d20, [x5]
    24e0: fd4001d2     	ldr	d18, [x14]
    24e4: 1e700a55     	fmul	d21, d18, d16
    24e8: 1e752a94     	fadd	d20, d20, d21
    24ec: fd0000b4     	str	d20, [x5]
    24f0: d1000484     	sub	x4, x4, #1
    24f4: 8b130dce     	add	x14, x14, x19, lsl #3
    24f8: 910020a5     	add	x5, x5, #8
    24fc: 91002339     	add	x25, x25, #8
    2500: 1e710a51     	fmul	d17, d18, d17
    2504: 1e712a73     	fadd	d19, d19, d17
    2508: b5fffe84     	cbnz	x4, 0x24d8 <_mech_compact_closed_v2+0x6d8>
    250c: fc2d7833     	str	d19, [x1, x13, lsl #3]
    2510: 14000182     	b	0x2b18 <_mech_compact_closed_v2+0xd18>
    2514: 8b050487     	add	x7, x4, x5, lsl #1
    2518: d37df0e6     	lsl	x6, x7, #3
    251c: 3ce66af4     	ldr	q20, [x23, x6]
    2520: 8b070ea7     	add	x7, x21, x7, lsl #3
    2524: 4f00e400     	movi.16b	v0, #0
    2528: aa1403ea     	mov	x10, x20
    252c: aa1903eb     	mov	x11, x25
    2530: aa0303ec     	mov	x12, x3
    2534: fd400175     	ldr	d21, [x11]
    2538: fd400197     	ldr	d23, [x12]
    253c: 3dc000f6     	ldr	q22, [x7]
    2540: 6e74ded8     	fmul.2d	v24, v22, v20
    2544: 1e782af7     	fadd	d23, d23, d24
    2548: 5e180718     	mov	d24, v24[1]
    254c: 1e782af7     	fadd	d23, d23, d24
    2550: fd000197     	str	d23, [x12]
    2554: d100054a     	sub	x10, x10, #1
    2558: 8b130ce7     	add	x7, x7, x19, lsl #3
    255c: 9100218c     	add	x12, x12, #8
    2560: 9100216b     	add	x11, x11, #8
    2564: 4e0806b7     	dup.2d	v23, v21[0]
    2568: 6e77ded6     	fmul.2d	v22, v22, v23
    256c: 4e76d400     	fadd.2d	v0, v0, v22
    2570: b5fffe2a     	cbnz	x10, 0x2534 <_mech_compact_closed_v2+0x734>
    2574: 3ca66820     	str	q0, [x1, x6]
    2578: 910004a5     	add	x5, x5, #1
    257c: 17ffffce     	b	0x24b4 <_mech_compact_closed_v2+0x6b4>
    2580: 910004c6     	add	x6, x6, #1
    2584: d37ae4c7     	lsl	x7, x6, #6
    2588: 3ce76afa     	ldr	q26, [x23, x7]
    258c: 910042e8     	add	x8, x23, #16
    2590: 3ce7691d     	ldr	q29, [x8, x7]
    2594: 910082e8     	add	x8, x23, #32
    2598: 3ce7691c     	ldr	q28, [x8, x7]
    259c: 9100c2e8     	add	x8, x23, #48
    25a0: 3ce7691b     	ldr	q27, [x8, x7]
    25a4: 8b061aab     	add	x11, x21, x6, lsl #6
    25a8: b4000124     	cbz	x4, 0x25cc <_mech_compact_closed_v2+0x7cc>
    25ac: aa0303e8     	mov	x8, x3
    25b0: aa1903e9     	mov	x9, x25
    25b4: aa0403ea     	mov	x10, x4
    25b8: 4ea01c01     	mov.16b	v1, v0
    25bc: 4ea01c02     	mov.16b	v2, v0
    25c0: 4ea01c03     	mov.16b	v3, v0
    25c4: 4ea01c04     	mov.16b	v4, v0
    25c8: 14000008     	b	0x25e8 <_mech_compact_closed_v2+0x7e8>
    25cc: aa0303e8     	mov	x8, x3
    25d0: aa1903e9     	mov	x9, x25
    25d4: 4ea01c01     	mov.16b	v1, v0
    25d8: 4ea01c02     	mov.16b	v2, v0
    25dc: 4ea01c03     	mov.16b	v3, v0
    25e0: 4ea01c04     	mov.16b	v4, v0
    25e4: 1400003d     	b	0x26d8 <_mech_compact_closed_v2+0x8d8>
    25e8: 3dc0013e     	ldr	q30, [x9]
    25ec: 3dc00114     	ldr	q20, [x8]
    25f0: 3dc00172     	ldr	q18, [x11]
    25f4: 8b130d6c     	add	x12, x11, x19, lsl #3
    25f8: 3cfa6973     	ldr	q19, [x11, x26]
    25fc: 3dc00570     	ldr	q16, [x11, #16]
    2600: 9100416d     	add	x13, x11, #16
    2604: 3cfa69b1     	ldr	q17, [x13, x26]
    2608: 3dc00966     	ldr	q6, [x11, #32]
    260c: 9100816d     	add	x13, x11, #32
    2610: 3cfa69a7     	ldr	q7, [x13, x26]
    2614: 3dc00d7f     	ldr	q31, [x11, #48]
    2618: 9100c16b     	add	x11, x11, #48
    261c: 3cfa6965     	ldr	q5, [x11, x26]
    2620: 6e7ade55     	fmul.2d	v21, v18, v26
    2624: 6e7ade76     	fmul.2d	v22, v19, v26
    2628: 4ed61ab7     	uzp1.2d	v23, v21, v22
    262c: 4e77d694     	fadd.2d	v20, v20, v23
    2630: 4ed65ab5     	uzp2.2d	v21, v21, v22
    2634: 4e75d694     	fadd.2d	v20, v20, v21
    2638: 6e7dde15     	fmul.2d	v21, v16, v29
    263c: 6e7dde36     	fmul.2d	v22, v17, v29
    2640: 4ed61ab7     	uzp1.2d	v23, v21, v22
    2644: 4e77d694     	fadd.2d	v20, v20, v23
    2648: 4ed65ab5     	uzp2.2d	v21, v21, v22
    264c: 4e75d694     	fadd.2d	v20, v20, v21
    2650: 6e7cdcd5     	fmul.2d	v21, v6, v28
    2654: 6e7cdcf6     	fmul.2d	v22, v7, v28
    2658: 4ed61ab7     	uzp1.2d	v23, v21, v22
    265c: 4e77d694     	fadd.2d	v20, v20, v23
    2660: 4ed65ab5     	uzp2.2d	v21, v21, v22
    2664: 4e75d694     	fadd.2d	v20, v20, v21
    2668: 6e7bdff5     	fmul.2d	v21, v31, v27
    266c: 6e7bdcb6     	fmul.2d	v22, v5, v27
    2670: 4ed61ab7     	uzp1.2d	v23, v21, v22
    2674: 4e77d694     	fadd.2d	v20, v20, v23
    2678: 4ed65ab5     	uzp2.2d	v21, v21, v22
    267c: 4e75d694     	fadd.2d	v20, v20, v21
    2680: 3d800114     	str	q20, [x8]
    2684: d100054a     	sub	x10, x10, #1
    2688: 8b130d8b     	add	x11, x12, x19, lsl #3
    268c: 91004108     	add	x8, x8, #16
    2690: 91004129     	add	x9, x9, #16
    2694: 4fde9252     	fmul.2d	v18, v18, v30[0]
    2698: 4e72d484     	fadd.2d	v4, v4, v18
    269c: 4fde9a72     	fmul.2d	v18, v19, v30[1]
    26a0: 4e72d484     	fadd.2d	v4, v4, v18
    26a4: 4fde9210     	fmul.2d	v16, v16, v30[0]
    26a8: 4e70d463     	fadd.2d	v3, v3, v16
    26ac: 4fde9a30     	fmul.2d	v16, v17, v30[1]
    26b0: 4e70d463     	fadd.2d	v3, v3, v16
    26b4: 4fde90c6     	fmul.2d	v6, v6, v30[0]
    26b8: 4e66d442     	fadd.2d	v2, v2, v6
    26bc: 4fde98e6     	fmul.2d	v6, v7, v30[1]
    26c0: 4e66d442     	fadd.2d	v2, v2, v6
    26c4: 4fde93ff     	fmul.2d	v31, v31, v30[0]
    26c8: 4e7fd43f     	fadd.2d	v31, v1, v31
    26cc: 4fde98be     	fmul.2d	v30, v5, v30[1]
    26d0: 4e7ed7e1     	fadd.2d	v1, v31, v30
    26d4: b5fff8aa     	cbnz	x10, 0x25e8 <_mech_compact_closed_v2+0x7e8>
    26d8: 36000434     	tbz	w20, #0, 0x275c <_mech_compact_closed_v2+0x95c>
    26dc: fd400127     	ldr	d7, [x9]
    26e0: fd400112     	ldr	d18, [x8]
    26e4: 3dc00171     	ldr	q17, [x11]
    26e8: 3dc00570     	ldr	q16, [x11, #16]
    26ec: 3dc00966     	ldr	q6, [x11, #32]
    26f0: 3dc00d65     	ldr	q5, [x11, #48]
    26f4: 6e7ade33     	fmul.2d	v19, v17, v26
    26f8: 1e732a52     	fadd	d18, d18, d19
    26fc: 5e180673     	mov	d19, v19[1]
    2700: 1e732a52     	fadd	d18, d18, d19
    2704: 6e7dde13     	fmul.2d	v19, v16, v29
    2708: 1e732a52     	fadd	d18, d18, d19
    270c: 5e180673     	mov	d19, v19[1]
    2710: 1e732a52     	fadd	d18, d18, d19
    2714: 6e7cdcd3     	fmul.2d	v19, v6, v28
    2718: 1e732a52     	fadd	d18, d18, d19
    271c: 5e180673     	mov	d19, v19[1]
    2720: 1e732a52     	fadd	d18, d18, d19
    2724: 6e7bdcb3     	fmul.2d	v19, v5, v27
    2728: 1e732a52     	fadd	d18, d18, d19
    272c: 5e180673     	mov	d19, v19[1]
    2730: 1e732a52     	fadd	d18, d18, d19
    2734: fd000112     	str	d18, [x8]
    2738: 4e0804e7     	dup.2d	v7, v7[0]
    273c: 6e67de31     	fmul.2d	v17, v17, v7
    2740: 4e71d484     	fadd.2d	v4, v4, v17
    2744: 6e67de10     	fmul.2d	v16, v16, v7
    2748: 4e70d463     	fadd.2d	v3, v3, v16
    274c: 6e67dcc6     	fmul.2d	v6, v6, v7
    2750: 4e66d442     	fadd.2d	v2, v2, v6
    2754: 6e67dca5     	fmul.2d	v5, v5, v7
    2758: 4e65d421     	fadd.2d	v1, v1, v5
    275c: 3ca76824     	str	q4, [x1, x7]
    2760: 91004028     	add	x8, x1, #16
    2764: 3ca76903     	str	q3, [x8, x7]
    2768: 91008028     	add	x8, x1, #32
    276c: 3ca76902     	str	q2, [x8, x7]
    2770: 9100c028     	add	x8, x1, #48
    2774: 3ca76901     	str	q1, [x8, x7]
    2778: 17ffff49     	b	0x249c <_mech_compact_closed_v2+0x69c>
    277c: 3dc00321     	ldr	q1, [x25]
    2780: 3dc00722     	ldr	q2, [x25, #16]
    2784: 3dc00b23     	ldr	q3, [x25, #32]
    2788: 4f00e400     	movi.16b	v0, #0
    278c: d2800305     	mov	x5, #24
    2790: 9b057e65     	mul	x5, x19, x5
    2794: d37bea66     	lsl	x6, x19, #5
    2798: d2800507     	mov	x7, #40
    279c: 9b077e67     	mul	x7, x19, x7
    27a0: aa0403e9     	mov	x9, x4
    27a4: aa0103ea     	mov	x10, x1
    27a8: aa1703eb     	mov	x11, x23
    27ac: aa1503ec     	mov	x12, x21
    27b0: 4ea01c04     	mov.16b	v4, v0
    27b4: 4ea01c05     	mov.16b	v5, v0
    27b8: 4ea01c06     	mov.16b	v6, v0
    27bc: 3dc00167     	ldr	q7, [x11]
    27c0: 3dc00194     	ldr	q20, [x12]
    27c4: 3cfa6995     	ldr	q21, [x12, x26]
    27c8: 3cf37992     	ldr	q18, [x12, x19, lsl #4]
    27cc: 3ce56993     	ldr	q19, [x12, x5]
    27d0: 3ce66990     	ldr	q16, [x12, x6]
    27d4: 3ce76991     	ldr	q17, [x12, x7]
    27d8: 4fc19296     	fmul.2d	v22, v20, v1[0]
    27dc: 4e76d416     	fadd.2d	v22, v0, v22
    27e0: 4fc19ab7     	fmul.2d	v23, v21, v1[1]
    27e4: 4e77d6d6     	fadd.2d	v22, v22, v23
    27e8: 4fc29257     	fmul.2d	v23, v18, v2[0]
    27ec: 4e77d6d6     	fadd.2d	v22, v22, v23
    27f0: 4fc29a77     	fmul.2d	v23, v19, v2[1]
    27f4: 4e77d6d6     	fadd.2d	v22, v22, v23
    27f8: 4fc39217     	fmul.2d	v23, v16, v3[0]
    27fc: 4e77d6d6     	fadd.2d	v22, v22, v23
    2800: 4fc39a37     	fmul.2d	v23, v17, v3[1]
    2804: 4e77d6d6     	fadd.2d	v22, v22, v23
    2808: 3d800156     	str	q22, [x10]
    280c: d1000529     	sub	x9, x9, #1
    2810: 9100418c     	add	x12, x12, #16
    2814: 9100416b     	add	x11, x11, #16
    2818: 9100414a     	add	x10, x10, #16
    281c: 6e67de94     	fmul.2d	v20, v20, v7
    2820: 6e67deb5     	fmul.2d	v21, v21, v7
    2824: 4ed51a96     	uzp1.2d	v22, v20, v21
    2828: 4e76d4c6     	fadd.2d	v6, v6, v22
    282c: 4ed55a94     	uzp2.2d	v20, v20, v21
    2830: 4e74d4c6     	fadd.2d	v6, v6, v20
    2834: 6e67de52     	fmul.2d	v18, v18, v7
    2838: 6e67de73     	fmul.2d	v19, v19, v7
    283c: 4ed31a54     	uzp1.2d	v20, v18, v19
    2840: 4e74d4a5     	fadd.2d	v5, v5, v20
    2844: 4ed35a52     	uzp2.2d	v18, v18, v19
    2848: 4e72d4a5     	fadd.2d	v5, v5, v18
    284c: 6e67de10     	fmul.2d	v16, v16, v7
    2850: 6e67de27     	fmul.2d	v7, v17, v7
    2854: 4ec71a11     	uzp1.2d	v17, v16, v7
    2858: 4e71d484     	fadd.2d	v4, v4, v17
    285c: 4ec75a07     	uzp2.2d	v7, v16, v7
    2860: 4e67d484     	fadd.2d	v4, v4, v7
    2864: b5fffac9     	cbnz	x9, 0x27bc <_mech_compact_closed_v2+0x9bc>
    2868: 3d800066     	str	q6, [x3]
    286c: 3d800465     	str	q5, [x3, #16]
    2870: 3d800864     	str	q4, [x3, #32]
    2874: d2800009     	mov	x9, #0
    2878: d1000508     	sub	x8, x8, #1
    287c: eb08013f     	cmp	x9, x8
    2880: 540014c2     	b.hs	0x2b18 <_mech_compact_closed_v2+0xd18>
    2884: 91000529     	add	x9, x9, #1
    2888: d280060a     	mov	x10, #48
    288c: 9b0a7d2a     	mul	x10, x9, x10
    2890: 3cea6b21     	ldr	q1, [x25, x10]
    2894: 9100432b     	add	x11, x25, #16
    2898: 3cea6962     	ldr	q2, [x11, x10]
    289c: 9100832b     	add	x11, x25, #32
    28a0: 3cea6963     	ldr	q3, [x11, x10]
    28a4: d28000cb     	mov	x11, #6
    28a8: 9b0b7d2b     	mul	x11, x9, x11
    28ac: 9b137d6b     	mul	x11, x11, x19
    28b0: 8b0b0eab     	add	x11, x21, x11, lsl #3
    28b4: aa0403ec     	mov	x12, x4
    28b8: aa0103ed     	mov	x13, x1
    28bc: aa1703ee     	mov	x14, x23
    28c0: 4ea01c06     	mov.16b	v6, v0
    28c4: 4ea01c07     	mov.16b	v7, v0
    28c8: 4ea01c10     	mov.16b	v16, v0
    28cc: 3dc001c4     	ldr	q4, [x14]
    28d0: 3dc001b6     	ldr	q22, [x13]
    28d4: 3dc00174     	ldr	q20, [x11]
    28d8: 3cfa6975     	ldr	q21, [x11, x26]
    28dc: 3cf37972     	ldr	q18, [x11, x19, lsl #4]
    28e0: 3ce56973     	ldr	q19, [x11, x5]
    28e4: 3ce66965     	ldr	q5, [x11, x6]
    28e8: 3ce76971     	ldr	q17, [x11, x7]
    28ec: 4fc19297     	fmul.2d	v23, v20, v1[0]
    28f0: 4e77d6d6     	fadd.2d	v22, v22, v23
    28f4: 4fc19ab7     	fmul.2d	v23, v21, v1[1]
    28f8: 4e77d6d6     	fadd.2d	v22, v22, v23
    28fc: 4fc29257     	fmul.2d	v23, v18, v2[0]
    2900: 4e77d6d6     	fadd.2d	v22, v22, v23
    2904: 4fc29a77     	fmul.2d	v23, v19, v2[1]
    2908: 4e77d6d6     	fadd.2d	v22, v22, v23
    290c: 4fc390b7     	fmul.2d	v23, v5, v3[0]
    2910: 4e77d6d6     	fadd.2d	v22, v22, v23
    2914: 4fc39a37     	fmul.2d	v23, v17, v3[1]
    2918: 4e77d6d6     	fadd.2d	v22, v22, v23
    291c: 3d8001b6     	str	q22, [x13]
    2920: d100058c     	sub	x12, x12, #1
    2924: 9100416b     	add	x11, x11, #16
    2928: 910041ce     	add	x14, x14, #16
    292c: 910041ad     	add	x13, x13, #16
    2930: 6e64de94     	fmul.2d	v20, v20, v4
    2934: 6e64deb5     	fmul.2d	v21, v21, v4
    2938: 4ed51a96     	uzp1.2d	v22, v20, v21
    293c: 4e76d4c6     	fadd.2d	v6, v6, v22
    2940: 4ed55a94     	uzp2.2d	v20, v20, v21
    2944: 4e74d4c6     	fadd.2d	v6, v6, v20
    2948: 6e64de52     	fmul.2d	v18, v18, v4
    294c: 6e64de73     	fmul.2d	v19, v19, v4
    2950: 4ed31a54     	uzp1.2d	v20, v18, v19
    2954: 4e74d4e7     	fadd.2d	v7, v7, v20
    2958: 4ed35a52     	uzp2.2d	v18, v18, v19
    295c: 4e72d4e7     	fadd.2d	v7, v7, v18
    2960: 6e64dca5     	fmul.2d	v5, v5, v4
    2964: 6e64de24     	fmul.2d	v4, v17, v4
    2968: 4ec418b1     	uzp1.2d	v17, v5, v4
    296c: 4e71d610     	fadd.2d	v16, v16, v17
    2970: 4ec458a4     	uzp2.2d	v4, v5, v4
    2974: 4e64d610     	fadd.2d	v16, v16, v4
    2978: b5fffaac     	cbnz	x12, 0x28cc <_mech_compact_closed_v2+0xacc>
    297c: 3caa6866     	str	q6, [x3, x10]
    2980: 9100406b     	add	x11, x3, #16
    2984: 3caa6967     	str	q7, [x11, x10]
    2988: 9100806b     	add	x11, x3, #32
    298c: 3caa6970     	str	q16, [x11, x10]
    2990: 17ffffbb     	b	0x287c <_mech_compact_closed_v2+0xa7c>
    2994: 3dc002e1     	ldr	q1, [x23]
    2998: 3dc006e2     	ldr	q2, [x23, #16]
    299c: 3dc00ae3     	ldr	q3, [x23, #32]
    29a0: 3dc00ee4     	ldr	q4, [x23, #48]
    29a4: 3dc012e5     	ldr	q5, [x23, #64]
    29a8: d341fe85     	lsr	x5, x20, #1
    29ac: 4f00e400     	movi.16b	v0, #0
    29b0: aa0503e6     	mov	x6, x5
    29b4: aa1903e7     	mov	x7, x25
    29b8: aa0303e8     	mov	x8, x3
    29bc: aa1503ea     	mov	x10, x21
    29c0: 4ea01c06     	mov.16b	v6, v0
    29c4: 4ea01c07     	mov.16b	v7, v0
    29c8: 4ea01c10     	mov.16b	v16, v0
    29cc: 4ea01c11     	mov.16b	v17, v0
    29d0: 4ea01c12     	mov.16b	v18, v0
    29d4: 3dc000f3     	ldr	q19, [x7]
    29d8: 3dc0015c     	ldr	q28, [x10]
    29dc: 8b130d49     	add	x9, x10, x19, lsl #3
    29e0: 3cfa695d     	ldr	q29, [x10, x26]
    29e4: 3dc0055a     	ldr	q26, [x10, #16]
    29e8: 9100414b     	add	x11, x10, #16
    29ec: 3cfa697b     	ldr	q27, [x11, x26]
    29f0: 3dc00958     	ldr	q24, [x10, #32]
    29f4: 9100814b     	add	x11, x10, #32
    29f8: 3cfa6979     	ldr	q25, [x11, x26]
    29fc: 3dc00d56     	ldr	q22, [x10, #48]
    2a00: 9100c14b     	add	x11, x10, #48
    2a04: 3cfa6977     	ldr	q23, [x11, x26]
    2a08: 3dc01154     	ldr	q20, [x10, #64]
    2a0c: 9101014a     	add	x10, x10, #64
    2a10: 3cfa6955     	ldr	q21, [x10, x26]
    2a14: 6e61df9e     	fmul.2d	v30, v28, v1
    2a18: 6e61dfbf     	fmul.2d	v31, v29, v1
    2a1c: 4edf1bc8     	uzp1.2d	v8, v30, v31
    2a20: 4e68d408     	fadd.2d	v8, v0, v8
    2a24: 4edf5bde     	uzp2.2d	v30, v30, v31
    2a28: 4e7ed51e     	fadd.2d	v30, v8, v30
    2a2c: 6e62df5f     	fmul.2d	v31, v26, v2
    2a30: 6e62df68     	fmul.2d	v8, v27, v2
    2a34: 4ec81be9     	uzp1.2d	v9, v31, v8
    2a38: 4e69d7de     	fadd.2d	v30, v30, v9
    2a3c: 4ec85bff     	uzp2.2d	v31, v31, v8
    2a40: 4e7fd7de     	fadd.2d	v30, v30, v31
    2a44: 6e63df1f     	fmul.2d	v31, v24, v3
    2a48: 6e63df28     	fmul.2d	v8, v25, v3
    2a4c: 4ec81be9     	uzp1.2d	v9, v31, v8
    2a50: 4e69d7de     	fadd.2d	v30, v30, v9
    2a54: 4ec85bff     	uzp2.2d	v31, v31, v8
    2a58: 4e7fd7de     	fadd.2d	v30, v30, v31
    2a5c: 6e64dedf     	fmul.2d	v31, v22, v4
    2a60: 6e64dee8     	fmul.2d	v8, v23, v4
    2a64: 4ec81be9     	uzp1.2d	v9, v31, v8
    2a68: 4e69d7de     	fadd.2d	v30, v30, v9
    2a6c: 4ec85bff     	uzp2.2d	v31, v31, v8
    2a70: 4e7fd7de     	fadd.2d	v30, v30, v31
    2a74: 6e65de9f     	fmul.2d	v31, v20, v5
    2a78: 6e65dea8     	fmul.2d	v8, v21, v5
    2a7c: 4ec81be9     	uzp1.2d	v9, v31, v8
    2a80: 4e69d7de     	fadd.2d	v30, v30, v9
    2a84: 4ec85bff     	uzp2.2d	v31, v31, v8
    2a88: 4e7fd7de     	fadd.2d	v30, v30, v31
    2a8c: 3d80011e     	str	q30, [x8]
    2a90: d10004c6     	sub	x6, x6, #1
    2a94: 8b130d2a     	add	x10, x9, x19, lsl #3
    2a98: 91004108     	add	x8, x8, #16
    2a9c: 910040e7     	add	x7, x7, #16
    2aa0: 4fd3939c     	fmul.2d	v28, v28, v19[0]
    2aa4: 4e7cd652     	fadd.2d	v18, v18, v28
    2aa8: 4fd39bbc     	fmul.2d	v28, v29, v19[1]
    2aac: 4e7cd652     	fadd.2d	v18, v18, v28
    2ab0: 4fd3935a     	fmul.2d	v26, v26, v19[0]
    2ab4: 4e7ad631     	fadd.2d	v17, v17, v26
    2ab8: 4fd39b7a     	fmul.2d	v26, v27, v19[1]
    2abc: 4e7ad631     	fadd.2d	v17, v17, v26
    2ac0: 4fd39318     	fmul.2d	v24, v24, v19[0]
    2ac4: 4e78d610     	fadd.2d	v16, v16, v24
    2ac8: 4fd39b38     	fmul.2d	v24, v25, v19[1]
    2acc: 4e78d610     	fadd.2d	v16, v16, v24
    2ad0: 4fd392d6     	fmul.2d	v22, v22, v19[0]
    2ad4: 4e76d4e7     	fadd.2d	v7, v7, v22
    2ad8: 4fd39af6     	fmul.2d	v22, v23, v19[1]
    2adc: 4e76d4e7     	fadd.2d	v7, v7, v22
    2ae0: 4fd39294     	fmul.2d	v20, v20, v19[0]
    2ae4: 4e74d4c6     	fadd.2d	v6, v6, v20
    2ae8: 4fd39ab3     	fmul.2d	v19, v21, v19[1]
    2aec: 4e73d4c6     	fadd.2d	v6, v6, v19
    2af0: b5fff726     	cbnz	x6, 0x29d4 <_mech_compact_closed_v2+0xbd4>
    2af4: 3d800032     	str	q18, [x1]
    2af8: 3d800431     	str	q17, [x1, #16]
    2afc: 3d800830     	str	q16, [x1, #32]
    2b00: 3d800c27     	str	q7, [x1, #48]
    2b04: 3d801026     	str	q6, [x1, #64]
    2b08: d2800006     	mov	x6, #0
    2b0c: d1000488     	sub	x8, x4, #1
    2b10: eb0800df     	cmp	x6, x8
    2b14: 54000783     	b.lo	0x2c04 <_mech_compact_closed_v2+0xe04>
    2b18: d2800004     	mov	x4, #0
    2b1c: cb04028c     	sub	x12, x20, x4
    2b20: f100099f     	cmp	x12, #2
    2b24: 54000622     	b.hs	0x2be8 <_mech_compact_closed_v2+0xde8>
    2b28: eb14009f     	cmp	x4, x20
    2b2c: 540000a2     	b.hs	0x2b40 <_mech_compact_closed_v2+0xd40>
    2b30: fc647ad1     	ldr	d17, [x22, x4, lsl #3]
    2b34: fc647872     	ldr	d18, [x3, x4, lsl #3]
    2b38: 1e722a31     	fadd	d17, d17, d18
    2b3c: fc247871     	str	d17, [x3, x4, lsl #3]
    2b40: d2800004     	mov	x4, #0
    2b44: cb040265     	sub	x5, x19, x4
    2b48: f10008bf     	cmp	x5, #2
    2b4c: 54000402     	b.hs	0x2bcc <_mech_compact_closed_v2+0xdcc>
    2b50: eb13009f     	cmp	x4, x19
    2b54: 540000a2     	b.hs	0x2b68 <_mech_compact_closed_v2+0xd68>
    2b58: fc647b19     	ldr	d25, [x24, x4, lsl #3]
    2b5c: fc64783a     	ldr	d26, [x1, x4, lsl #3]
    2b60: 1e7a2b39     	fadd	d25, d25, d26
    2b64: fc247839     	str	d25, [x1, x4, lsl #3]
    2b68: f9000043     	str	x3, [x2]
    2b6c: f9000454     	str	x20, [x2, #8]
    2b70: f9000854     	str	x20, [x2, #16]
    2b74: f9000c54     	str	x20, [x2, #24]
    2b78: d2800023     	mov	x3, #1
    2b7c: f9001043     	str	x3, [x2, #32]
    2b80: f9001440     	str	x0, [x2, #40]
    2b84: f9001841     	str	x1, [x2, #48]
    2b88: f9001c53     	str	x19, [x2, #56]
    2b8c: f9002053     	str	x19, [x2, #64]
    2b90: f9002453     	str	x19, [x2, #72]
    2b94: f9002843     	str	x3, [x2, #80]
    2b98: 9100c000     	add	x0, x0, #48
    2b9c: f9002c40     	str	x0, [x2, #88]
    2ba0: d2800001     	mov	x1, #0
    2ba4: aa0103e0     	mov	x0, x1
    2ba8: 910043ff     	add	sp, sp, #16
    2bac: 6cc127e8     	ldp	d8, d9, [sp], #16
    2bb0: a8c153f3     	ldp	x19, x20, [sp], #16
    2bb4: a8c15bf5     	ldp	x21, x22, [sp], #16
    2bb8: a8c163f7     	ldp	x23, x24, [sp], #16
    2bbc: a8c16bf9     	ldp	x25, x26, [sp], #16
    2bc0: a8c173fb     	ldp	x27, x28, [sp], #16
    2bc4: a8c17bfd     	ldp	x29, x30, [sp], #16
    2bc8: d65f0fff     	retab
    2bcc: d37df085     	lsl	x5, x4, #3
    2bd0: 3ce56b00     	ldr	q0, [x24, x5]
    2bd4: 3ce56821     	ldr	q1, [x1, x5]
    2bd8: 4e61d400     	fadd.2d	v0, v0, v1
    2bdc: 3ca56820     	str	q0, [x1, x5]
    2be0: 91000884     	add	x4, x4, #2
    2be4: 17ffffd8     	b	0x2b44 <_mech_compact_closed_v2+0xd44>
    2be8: d37df085     	lsl	x5, x4, #3
    2bec: 3ce56ac0     	ldr	q0, [x22, x5]
    2bf0: 3ce56861     	ldr	q1, [x3, x5]
    2bf4: 4e61d400     	fadd.2d	v0, v0, v1
    2bf8: 3ca56860     	str	q0, [x3, x5]
    2bfc: 91000884     	add	x4, x4, #2
    2c00: 17ffffc7     	b	0x2b1c <_mech_compact_closed_v2+0xd1c>
    2c04: 910004c6     	add	x6, x6, #1
    2c08: d2800a08     	mov	x8, #80
    2c0c: 9b087cc7     	mul	x7, x6, x8
    2c10: 3ce76ae1     	ldr	q1, [x23, x7]
    2c14: 910042e9     	add	x9, x23, #16
    2c18: 3ce76922     	ldr	q2, [x9, x7]
    2c1c: 910082e9     	add	x9, x23, #32
    2c20: 3ce76923     	ldr	q3, [x9, x7]
    2c24: 9100c2e9     	add	x9, x23, #48
    2c28: 3ce76924     	ldr	q4, [x9, x7]
    2c2c: 910102e9     	add	x9, x23, #64
    2c30: 3ce76925     	ldr	q5, [x9, x7]
    2c34: 9b0854c9     	madd	x9, x6, x8, x21
    2c38: aa0303ea     	mov	x10, x3
    2c3c: aa1903eb     	mov	x11, x25
    2c40: aa0503ec     	mov	x12, x5
    2c44: 4ea01c10     	mov.16b	v16, v0
    2c48: 4ea01c11     	mov.16b	v17, v0
    2c4c: 4ea01c12     	mov.16b	v18, v0
    2c50: 4ea01c13     	mov.16b	v19, v0
    2c54: 4ea01c14     	mov.16b	v20, v0
    2c58: 3dc00166     	ldr	q6, [x11]
    2c5c: 3dc0015e     	ldr	q30, [x10]
    2c60: 3dc0013c     	ldr	q28, [x9]
    2c64: 8b130d28     	add	x8, x9, x19, lsl #3
    2c68: 3cfa693d     	ldr	q29, [x9, x26]
    2c6c: 3dc0053a     	ldr	q26, [x9, #16]
    2c70: 9100412d     	add	x13, x9, #16
    2c74: 3cfa69bb     	ldr	q27, [x13, x26]
    2c78: 3dc00938     	ldr	q24, [x9, #32]
    2c7c: 9100812d     	add	x13, x9, #32
    2c80: 3cfa69b9     	ldr	q25, [x13, x26]
    2c84: 3dc00d36     	ldr	q22, [x9, #48]
    2c88: 9100c12d     	add	x13, x9, #48
    2c8c: 3cfa69b7     	ldr	q23, [x13, x26]
    2c90: 3dc01127     	ldr	q7, [x9, #64]
    2c94: 91010129     	add	x9, x9, #64
    2c98: 3cfa6935     	ldr	q21, [x9, x26]
    2c9c: 6e61df9f     	fmul.2d	v31, v28, v1
    2ca0: 6e61dfa8     	fmul.2d	v8, v29, v1
    2ca4: 4ec81be9     	uzp1.2d	v9, v31, v8
    2ca8: 4e69d7de     	fadd.2d	v30, v30, v9
    2cac: 4ec85bff     	uzp2.2d	v31, v31, v8
    2cb0: 4e7fd7de     	fadd.2d	v30, v30, v31
    2cb4: 6e62df5f     	fmul.2d	v31, v26, v2
    2cb8: 6e62df68     	fmul.2d	v8, v27, v2
    2cbc: 4ec81be9     	uzp1.2d	v9, v31, v8
    2cc0: 4e69d7de     	fadd.2d	v30, v30, v9
    2cc4: 4ec85bff     	uzp2.2d	v31, v31, v8
    2cc8: 4e7fd7de     	fadd.2d	v30, v30, v31
    2ccc: 6e63df1f     	fmul.2d	v31, v24, v3
    2cd0: 6e63df28     	fmul.2d	v8, v25, v3
    2cd4: 4ec81be9     	uzp1.2d	v9, v31, v8
    2cd8: 4e69d7de     	fadd.2d	v30, v30, v9
    2cdc: 4ec85bff     	uzp2.2d	v31, v31, v8
    2ce0: 4e7fd7de     	fadd.2d	v30, v30, v31
    2ce4: 6e64dedf     	fmul.2d	v31, v22, v4
    2ce8: 6e64dee8     	fmul.2d	v8, v23, v4
    2cec: 4ec81be9     	uzp1.2d	v9, v31, v8
    2cf0: 4e69d7de     	fadd.2d	v30, v30, v9
    2cf4: 4ec85bff     	uzp2.2d	v31, v31, v8
    2cf8: 4e7fd7de     	fadd.2d	v30, v30, v31
    2cfc: 6e65dcff     	fmul.2d	v31, v7, v5
    2d00: 6e65dea8     	fmul.2d	v8, v21, v5
    2d04: 4ec81be9     	uzp1.2d	v9, v31, v8
    2d08: 4e69d7de     	fadd.2d	v30, v30, v9
    2d0c: 4ec85bff     	uzp2.2d	v31, v31, v8
    2d10: 4e7fd7de     	fadd.2d	v30, v30, v31
    2d14: 3d80015e     	str	q30, [x10]
    2d18: d100058c     	sub	x12, x12, #1
    2d1c: 8b130d09     	add	x9, x8, x19, lsl #3
    2d20: 9100414a     	add	x10, x10, #16
    2d24: 9100416b     	add	x11, x11, #16
    2d28: 4fc6939c     	fmul.2d	v28, v28, v6[0]
    2d2c: 4e7cd694     	fadd.2d	v20, v20, v28
    2d30: 4fc69bbc     	fmul.2d	v28, v29, v6[1]
    2d34: 4e7cd694     	fadd.2d	v20, v20, v28
    2d38: 4fc6935a     	fmul.2d	v26, v26, v6[0]
    2d3c: 4e7ad673     	fadd.2d	v19, v19, v26
    2d40: 4fc69b7a     	fmul.2d	v26, v27, v6[1]
    2d44: 4e7ad673     	fadd.2d	v19, v19, v26
    2d48: 4fc69318     	fmul.2d	v24, v24, v6[0]
    2d4c: 4e78d652     	fadd.2d	v18, v18, v24
    2d50: 4fc69b38     	fmul.2d	v24, v25, v6[1]
    2d54: 4e78d652     	fadd.2d	v18, v18, v24
    2d58: 4fc692d6     	fmul.2d	v22, v22, v6[0]
    2d5c: 4e76d610     	fadd.2d	v16, v16, v22
    2d60: 4fc69af6     	fmul.2d	v22, v23, v6[1]
    2d64: 4e76d610     	fadd.2d	v16, v16, v22
    2d68: 4fc690e7     	fmul.2d	v7, v7, v6[0]
    2d6c: 4e67d627     	fadd.2d	v7, v17, v7
    2d70: 4fc69aa6     	fmul.2d	v6, v21, v6[1]
    2d74: 4e66d4f1     	fadd.2d	v17, v7, v6
    2d78: b5fff70c     	cbnz	x12, 0x2c58 <_mech_compact_closed_v2+0xe58>
    2d7c: 3ca76834     	str	q20, [x1, x7]
    2d80: 91004028     	add	x8, x1, #16
    2d84: 3ca76913     	str	q19, [x8, x7]
    2d88: 91008028     	add	x8, x1, #32
    2d8c: 3ca76912     	str	q18, [x8, x7]
    2d90: 9100c028     	add	x8, x1, #48
    2d94: 3ca76910     	str	q16, [x8, x7]
    2d98: 91010028     	add	x8, x1, #64
    2d9c: 3ca76911     	str	q17, [x8, x7]
    2da0: 17ffff5b     	b	0x2b0c <_mech_compact_closed_v2+0xd0c>
    2da4: f84003e0     	ldur	x0, [sp]
    2da8: aa1b03e2     	mov	x2, x27
    2dac: 1400002d     	b	0x2e60 <_mech_compact_closed_v2+0x1060>
    2db0: f84003e0     	ldur	x0, [sp]
    2db4: aa1b03e2     	mov	x2, x27
    2db8: 1400002a     	b	0x2e60 <_mech_compact_closed_v2+0x1060>
    2dbc: f84003e0     	ldur	x0, [sp]
    2dc0: aa1b03e2     	mov	x2, x27
    2dc4: 14000027     	b	0x2e60 <_mech_compact_closed_v2+0x1060>
    2dc8: f84003e0     	ldur	x0, [sp]
    2dcc: aa1b03e2     	mov	x2, x27
    2dd0: 14000024     	b	0x2e60 <_mech_compact_closed_v2+0x1060>
    2dd4: f84003e0     	ldur	x0, [sp]
    2dd8: aa1b03e2     	mov	x2, x27
    2ddc: 14000021     	b	0x2e60 <_mech_compact_closed_v2+0x1060>
    2de0: f84003e0     	ldur	x0, [sp]
    2de4: aa1b03e2     	mov	x2, x27
    2de8: 1400001e     	b	0x2e60 <_mech_compact_closed_v2+0x1060>
    2dec: f84003e0     	ldur	x0, [sp]
    2df0: aa1b03e2     	mov	x2, x27
    2df4: 1400001b     	b	0x2e60 <_mech_compact_closed_v2+0x1060>
    2df8: f84003e0     	ldur	x0, [sp]
    2dfc: aa1b03e2     	mov	x2, x27
    2e00: 14000018     	b	0x2e60 <_mech_compact_closed_v2+0x1060>
    2e04: f84003e0     	ldur	x0, [sp]
    2e08: aa1b03e2     	mov	x2, x27
    2e0c: 14000015     	b	0x2e60 <_mech_compact_closed_v2+0x1060>
    2e10: f84003e0     	ldur	x0, [sp]
    2e14: aa1b03e2     	mov	x2, x27
    2e18: 14000012     	b	0x2e60 <_mech_compact_closed_v2+0x1060>
    2e1c: f84003e0     	ldur	x0, [sp]
    2e20: aa1b03e2     	mov	x2, x27
    2e24: 1400000f     	b	0x2e60 <_mech_compact_closed_v2+0x1060>
    2e28: f84003e0     	ldur	x0, [sp]
    2e2c: aa1b03e2     	mov	x2, x27
    2e30: 1400000c     	b	0x2e60 <_mech_compact_closed_v2+0x1060>
    2e34: f84003e0     	ldur	x0, [sp]
    2e38: aa1c03e1     	mov	x1, x28
    2e3c: aa1b03e2     	mov	x2, x27
    2e40: 14000008     	b	0x2e60 <_mech_compact_closed_v2+0x1060>
    2e44: f84003e0     	ldur	x0, [sp]
    2e48: aa1c03e1     	mov	x1, x28
    2e4c: aa1b03e2     	mov	x2, x27
    2e50: 14000004     	b	0x2e60 <_mech_compact_closed_v2+0x1060>
    2e54: f84003e0     	ldur	x0, [sp]
    2e58: aa1c03e1     	mov	x1, x28
    2e5c: aa1b03e2     	mov	x2, x27
    2e60: 94000000     	bl	0x2e60 <_mech_compact_closed_v2+0x1060>
    2e64: 910043ff     	add	sp, sp, #16
    2e68: 6cc127e8     	ldp	d8, d9, [sp], #16
    2e6c: a8c153f3     	ldp	x19, x20, [sp], #16
    2e70: a8c15bf5     	ldp	x21, x22, [sp], #16
    2e74: a8c163f7     	ldp	x23, x24, [sp], #16
    2e78: a8c16bf9     	ldp	x25, x26, [sp], #16
    2e7c: a8c173fb     	ldp	x27, x28, [sp], #16
    2e80: a8c17bfd     	ldp	x29, x30, [sp], #16
    2e84: d65f0fff     	retab
