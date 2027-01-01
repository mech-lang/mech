
/private/tmp/mech-polybench-optimization/separate-shared-product-entry/qualified/entry/bicg/original/entry.o:	file format mach-o arm64

Disassembly of section __TEXT,__text:

0000000000000e80 <_mech_compact_closed_v2>:
     e80: d503237f     	pacibsp
     e84: a9bf7bfd     	stp	x29, x30, [sp, #-16]!
     e88: 910003fd     	mov	x29, sp
     e8c: a9bf6bf9     	stp	x25, x26, [sp, #-16]!
     e90: a9bf63f7     	stp	x23, x24, [sp, #-16]!
     e94: a9bf5bf5     	stp	x21, x22, [sp, #-16]!
     e98: a9bf53f3     	stp	x19, x20, [sp, #-16]!
     e9c: 6dbf27e8     	stp	d8, d9, [sp, #-16]!
     ea0: aa0203f8     	mov	x24, x2
     ea4: aa0003fa     	mov	x26, x0
     ea8: f9400035     	ldr	x21, [x1]
     eac: f9400422     	ldr	x2, [x1, #8]
     eb0: f9400824     	ldr	x4, [x1, #16]
     eb4: f9400c33     	ldr	x19, [x1, #24]
     eb8: f9401034     	ldr	x20, [x1, #32]
     ebc: f9401420     	ldr	x0, [x1, #40]
     ec0: 9b147e65     	mul	x5, x19, x20
     ec4: 9bd47e63     	umulh	x3, x19, x20
     ec8: f100007f     	cmp	x3, #0
     ecc: 9a9f07e6     	cset	x6, ne
     ed0: 52928063     	mov	w3, #37891
     ed4: 72a00023     	movk	w3, #1, lsl #16
     ed8: 53001cc6     	uxtb	w6, w6
     edc: 710000df     	cmp	w6, #0
     ee0: 54007341     	b.ne	0x1d48 <_mech_compact_closed_v2+0xec8>
     ee4: 92fe0006     	mov	x6, #1152921504606846975
     ee8: 52928063     	mov	w3, #37891
     eec: 72a00023     	movk	w3, #1, lsl #16
     ef0: eb0200bf     	cmp	x5, x2
     ef4: fa440042     	ccmp	x2, x4, #2, eq
     ef8: fa469042     	ccmp	x2, x6, #2, ls
     efc: 540072c8     	b.hi	0x1d54 <_mech_compact_closed_v2+0xed4>
     f00: d37df043     	lsl	x3, x2, #3
     f04: ab0302a3     	adds	x3, x21, x3
     f08: 9a9f37e3     	cset	x3, hs
     f0c: f100005f     	cmp	x2, #0
     f10: 9a9f17e2     	cset	x2, eq
     f14: f10002bf     	cmp	x21, #0
     f18: 9a9f07e4     	cset	x4, ne
     f1c: 2a040042     	orr	w2, w2, w4
     f20: 92400aa4     	and	x4, x21, #0x7
     f24: f100009f     	cmp	x4, #0
     f28: 9a9f17e4     	cset	x4, eq
     f2c: 0a040042     	and	w2, w2, w4
     f30: 53001c63     	uxtb	w3, w3
     f34: 7100007f     	cmp	w3, #0
     f38: 9a9f17e3     	cset	x3, eq
     f3c: 0a030042     	and	w2, w2, w3
     f40: 52928063     	mov	w3, #37891
     f44: 72a00023     	movk	w3, #1, lsl #16
     f48: 53001c42     	uxtb	w2, w2
     f4c: b40070a2     	cbz	x2, 0x1d60 <_mech_compact_closed_v2+0xee0>
     f50: 52928063     	mov	w3, #37891
     f54: 72a00023     	movk	w3, #1, lsl #16
     f58: f100001f     	cmp	x0, #0
     f5c: 54007081     	b.ne	0x1d6c <_mech_compact_closed_v2+0xeec>
     f60: f9401836     	ldr	x22, [x1, #48]
     f64: f9401c25     	ldr	x5, [x1, #56]
     f68: f9402026     	ldr	x6, [x1, #64]
     f6c: f9402422     	ldr	x2, [x1, #72]
     f70: f9402820     	ldr	x0, [x1, #80]
     f74: f9402c24     	ldr	x4, [x1, #88]
     f78: 9b007c47     	mul	x7, x2, x0
     f7c: 9bc07c43     	umulh	x3, x2, x0
     f80: f100007f     	cmp	x3, #0
     f84: 9a9f07e8     	cset	x8, ne
     f88: 52928063     	mov	w3, #37891
     f8c: 72a00023     	movk	w3, #1, lsl #16
     f90: 53001d08     	uxtb	w8, w8
     f94: 7100011f     	cmp	w8, #0
     f98: 54006f01     	b.ne	0x1d78 <_mech_compact_closed_v2+0xef8>
     f9c: 92fe0008     	mov	x8, #1152921504606846975
     fa0: 52928063     	mov	w3, #37891
     fa4: 72a00023     	movk	w3, #1, lsl #16
     fa8: eb0500ff     	cmp	x7, x5
     fac: fa4600a2     	ccmp	x5, x6, #2, eq
     fb0: fa4890a2     	ccmp	x5, x8, #2, ls
     fb4: 54006e88     	b.hi	0x1d84 <_mech_compact_closed_v2+0xf04>
     fb8: d37df0a6     	lsl	x6, x5, #3
     fbc: ab0602c6     	adds	x6, x22, x6
     fc0: 9a9f37e7     	cset	x7, hs
     fc4: f10000bf     	cmp	x5, #0
     fc8: 9a9f17e8     	cset	x8, eq
     fcc: f10002df     	cmp	x22, #0
     fd0: 9a9f07e9     	cset	x9, ne
     fd4: 2a090108     	orr	w8, w8, w9
     fd8: 92400ac9     	and	x9, x22, #0x7
     fdc: f100013f     	cmp	x9, #0
     fe0: 9a9f17e9     	cset	x9, eq
     fe4: 0a090109     	and	w9, w8, w9
     fe8: 53001ce8     	uxtb	w8, w7
     fec: 7100011f     	cmp	w8, #0
     ff0: 9a9f17eb     	cset	x11, eq
     ff4: 0a0b012a     	and	w10, w9, w11
     ff8: 52928063     	mov	w3, #37891
     ffc: 72a00023     	movk	w3, #1, lsl #16
    1000: 53001d4a     	uxtb	w10, w10
    1004: b4006c6a     	cbz	x10, 0x1d90 <_mech_compact_closed_v2+0xf10>
    1008: 52928063     	mov	w3, #37891
    100c: 72a00023     	movk	w3, #1, lsl #16
    1010: f100009f     	cmp	x4, #0
    1014: 54006c41     	b.ne	0x1d9c <_mech_compact_closed_v2+0xf1c>
    1018: f9403037     	ldr	x23, [x1, #96]
    101c: f9403426     	ldr	x6, [x1, #104]
    1020: f9403827     	ldr	x7, [x1, #112]
    1024: f9403c24     	ldr	x4, [x1, #120]
    1028: f940402f     	ldr	x15, [x1, #128]
    102c: f9404425     	ldr	x5, [x1, #136]
    1030: aa0103f9     	mov	x25, x1
    1034: 9b0f7c8d     	mul	x13, x4, x15
    1038: 9bcf7c81     	umulh	x1, x4, x15
    103c: f100003f     	cmp	x1, #0
    1040: 9a9f07e1     	cset	x1, ne
    1044: 52928063     	mov	w3, #37891
    1048: 72a00023     	movk	w3, #1, lsl #16
    104c: 53001c21     	uxtb	w1, w1
    1050: 7100003f     	cmp	w1, #0
    1054: 54006aa1     	b.ne	0x1da8 <_mech_compact_closed_v2+0xf28>
    1058: 92fe0001     	mov	x1, #1152921504606846975
    105c: 52928063     	mov	w3, #37891
    1060: 72a00023     	movk	w3, #1, lsl #16
    1064: eb0601bf     	cmp	x13, x6
    1068: fa4700c2     	ccmp	x6, x7, #2, eq
    106c: fa4190c2     	ccmp	x6, x1, #2, ls
    1070: 54006a48     	b.hi	0x1db8 <_mech_compact_closed_v2+0xf38>
    1074: d37df0c1     	lsl	x1, x6, #3
    1078: ab0102e1     	adds	x1, x23, x1
    107c: 9a9f37e1     	cset	x1, hs
    1080: f10000df     	cmp	x6, #0
    1084: 9a9f17e3     	cset	x3, eq
    1088: f10002ff     	cmp	x23, #0
    108c: 9a9f07e6     	cset	x6, ne
    1090: 2a060063     	orr	w3, w3, w6
    1094: 92400ae6     	and	x6, x23, #0x7
    1098: f10000df     	cmp	x6, #0
    109c: 9a9f17e6     	cset	x6, eq
    10a0: 0a060063     	and	w3, w3, w6
    10a4: 53001c21     	uxtb	w1, w1
    10a8: 7100003f     	cmp	w1, #0
    10ac: 9a9f17e1     	cset	x1, eq
    10b0: 0a010061     	and	w1, w3, w1
    10b4: 52928063     	mov	w3, #37891
    10b8: 72a00023     	movk	w3, #1, lsl #16
    10bc: 53001c21     	uxtb	w1, w1
    10c0: b4006841     	cbz	x1, 0x1dc8 <_mech_compact_closed_v2+0xf48>
    10c4: 52928063     	mov	w3, #37891
    10c8: 72a00023     	movk	w3, #1, lsl #16
    10cc: f10000bf     	cmp	x5, #0
    10d0: 54006841     	b.ne	0x1dd8 <_mech_compact_closed_v2+0xf58>
    10d4: 52928063     	mov	w3, #37891
    10d8: 72a00023     	movk	w3, #1, lsl #16
    10dc: f100027f     	cmp	x19, #0
    10e0: 54006840     	b.eq	0x1de8 <_mech_compact_closed_v2+0xf68>
    10e4: 52928063     	mov	w3, #37891
    10e8: 72a00023     	movk	w3, #1, lsl #16
    10ec: f100029f     	cmp	x20, #0
    10f0: 54006840     	b.eq	0x1df8 <_mech_compact_closed_v2+0xf78>
    10f4: 52928063     	mov	w3, #37891
    10f8: 72a00023     	movk	w3, #1, lsl #16
    10fc: eb13005f     	cmp	x2, x19
    1100: 54006841     	b.ne	0x1e08 <_mech_compact_closed_v2+0xf88>
    1104: 52928063     	mov	w3, #37891
    1108: 72a00023     	movk	w3, #1, lsl #16
    110c: f100041f     	cmp	x0, #1
    1110: 54006841     	b.ne	0x1e18 <_mech_compact_closed_v2+0xf98>
    1114: 52928063     	mov	w3, #37891
    1118: 72a00023     	movk	w3, #1, lsl #16
    111c: eb14009f     	cmp	x4, x20
    1120: 54006841     	b.ne	0x1e28 <_mech_compact_closed_v2+0xfa8>
    1124: 52928063     	mov	w3, #37891
    1128: 72a00023     	movk	w3, #1, lsl #16
    112c: f10005ff     	cmp	x15, #1
    1130: 54006841     	b.ne	0x1e38 <_mech_compact_closed_v2+0xfb8>
    1134: 90000003     	adrp	x3, 0x1000 <_mech_compact_closed_v2+0x2b4>
    1138: f9400063     	ldr	x3, [x3]
    113c: aa1a03e0     	mov	x0, x26
    1140: aa1403e1     	mov	x1, x20
    1144: aa1303e2     	mov	x2, x19
    1148: d63f0060     	blr	x3
    114c: 52928063     	mov	w3, #37891
    1150: 72a00023     	movk	w3, #1, lsl #16
    1154: f100001f     	cmp	x0, #0
    1158: 54006780     	b.eq	0x1e48 <_mech_compact_closed_v2+0xfc8>
    115c: aa1803e2     	mov	x2, x24
    1160: f9400803     	ldr	x3, [x0, #16]
    1164: f9402001     	ldr	x1, [x0, #64]
    1168: d29999a4     	mov	x4, #52429
    116c: f2b99984     	movk	x4, #52428, lsl #16
    1170: f2d99984     	movk	x4, #52428, lsl #32
    1174: f2f99984     	movk	x4, #52428, lsl #48
    1178: 9bc47e84     	umulh	x4, x20, x4
    117c: d343fc84     	lsr	x4, x4, #3
    1180: d2800145     	mov	x5, #10
    1184: 9b057c85     	mul	x5, x4, x5
    1188: d2800046     	mov	x6, #2
    118c: 92400267     	and	x7, x19, #0x1
    1190: d2800008     	mov	x8, #0
    1194: eb1400bf     	cmp	x5, x20
    1198: fa460080     	ccmp	x4, x6, #0, eq
    119c: fa4820e0     	ccmp	x7, x8, #0, hs
    11a0: 54004120     	b.eq	0x19c4 <_mech_compact_closed_v2+0xb44>
    11a4: d2955564     	mov	x4, #43691
    11a8: f2b55544     	movk	x4, #43690, lsl #16
    11ac: f2d55544     	movk	x4, #43690, lsl #32
    11b0: f2f55544     	movk	x4, #43690, lsl #48
    11b4: 9bc47e64     	umulh	x4, x19, x4
    11b8: d2800046     	mov	x6, #2
    11bc: d342fc89     	lsr	x9, x4, #2
    11c0: d28000c4     	mov	x4, #6
    11c4: 9b047d27     	mul	x7, x9, x4
    11c8: 92400288     	and	x8, x20, #0x1
    11cc: d280000a     	mov	x10, #0
    11d0: d280006c     	mov	x12, #3
    11d4: 9280000d     	mov	x13, #-1
    11d8: 9b0c3524     	madd	x4, x9, x12, x13
    11dc: 8b130265     	add	x5, x19, x19
    11e0: 9b04168b     	madd	x11, x20, x4, x5
    11e4: d343fe85     	lsr	x5, x20, #3
    11e8: d341fe84     	lsr	x4, x20, #1
    11ec: 9240048e     	and	x14, x4, #0x3
    11f0: 8b0e00ae     	add	x14, x5, x14
    11f4: 9b0c35cc     	madd	x12, x14, x12, x13
    11f8: 8b14028d     	add	x13, x20, x20
    11fc: 9b0c366c     	madd	x12, x19, x12, x13
    1200: eb1300ff     	cmp	x7, x19
    1204: fa4a0100     	ccmp	x8, x10, #0, eq
    1208: fa460120     	ccmp	x9, x6, #0, eq
    120c: fa4c2162     	ccmp	x11, x12, #2, hs
    1210: 54002cc3     	b.lo	0x17a8 <_mech_compact_closed_v2+0x928>
    1214: b5000645     	cbnz	x5, 0x12dc <_mech_compact_closed_v2+0x45c>
    1218: f1000a9f     	cmp	x20, #2
    121c: 540002e2     	b.hs	0x1278 <_mech_compact_closed_v2+0x3f8>
    1220: fd4002e3     	ldr	d3, [x23]
    1224: 0f000410     	movi.2s	v16, #0
    1228: aa1503e7     	mov	x7, x21
    122c: aa0103e8     	mov	x8, x1
    1230: aa1603e9     	mov	x9, x22
    1234: aa1303ea     	mov	x10, x19
    1238: fd400124     	ldr	d4, [x9]
    123c: fd4000e5     	ldr	d5, [x7]
    1240: 1e6308a6     	fmul	d6, d5, d3
    1244: 0f000407     	movi.2s	v7, #0
    1248: 1e6628e6     	fadd	d6, d7, d6
    124c: fd000106     	str	d6, [x8]
    1250: d100054a     	sub	x10, x10, #1
    1254: 8b140ce7     	add	x7, x7, x20, lsl #3
    1258: 91002108     	add	x8, x8, #8
    125c: 91002129     	add	x9, x9, #8
    1260: 1e6408a5     	fmul	d5, d5, d4
    1264: 1e652a10     	fadd	d16, d16, d5
    1268: b5fffe8a     	cbnz	x10, 0x1238 <_mech_compact_closed_v2+0x3b8>
    126c: fd000070     	str	d16, [x3]
    1270: d2800024     	mov	x4, #1
    1274: 14000098     	b	0x14d4 <_mech_compact_closed_v2+0x654>
    1278: 3dc002f0     	ldr	q16, [x23]
    127c: 4f00e418     	movi.16b	v24, #0
    1280: 0f000411     	movi.2s	v17, #0
    1284: aa1303e4     	mov	x4, x19
    1288: aa1603e5     	mov	x5, x22
    128c: aa0103e6     	mov	x6, x1
    1290: aa1503e7     	mov	x7, x21
    1294: fd4000b2     	ldr	d18, [x5]
    1298: 3dc000f3     	ldr	q19, [x7]
    129c: 6e70de74     	fmul.2d	v20, v19, v16
    12a0: 1e742a35     	fadd	d21, d17, d20
    12a4: 5e180694     	mov	d20, v20[1]
    12a8: 1e742ab4     	fadd	d20, d21, d20
    12ac: fd0000d4     	str	d20, [x6]
    12b0: d1000484     	sub	x4, x4, #1
    12b4: 8b140ce7     	add	x7, x7, x20, lsl #3
    12b8: 910020c6     	add	x6, x6, #8
    12bc: 910020a5     	add	x5, x5, #8
    12c0: 4e080652     	dup.2d	v18, v18[0]
    12c4: 6e72de72     	fmul.2d	v18, v19, v18
    12c8: 4e72d718     	fadd.2d	v24, v24, v18
    12cc: b5fffe44     	cbnz	x4, 0x1294 <_mech_compact_closed_v2+0x414>
    12d0: 3d800078     	str	q24, [x3]
    12d4: d2800044     	mov	x4, #2
    12d8: 1400007f     	b	0x14d4 <_mech_compact_closed_v2+0x654>
    12dc: 3dc002f4     	ldr	q20, [x23]
    12e0: 3dc006f3     	ldr	q19, [x23, #16]
    12e4: 3dc00af2     	ldr	q18, [x23, #32]
    12e8: 3dc00ef1     	ldr	q17, [x23, #48]
    12ec: d341fe6f     	lsr	x15, x19, #1
    12f0: 4f00e410     	movi.16b	v16, #0
    12f4: d37df284     	lsl	x4, x20, #3
    12f8: b400014f     	cbz	x15, 0x1320 <_mech_compact_closed_v2+0x4a0>
    12fc: aa0103e6     	mov	x6, x1
    1300: aa1603e7     	mov	x7, x22
    1304: aa0f03e8     	mov	x8, x15
    1308: aa1503e9     	mov	x9, x21
    130c: 4eb01e1c     	mov.16b	v28, v16
    1310: 4eb01e1d     	mov.16b	v29, v16
    1314: 4eb01e1e     	mov.16b	v30, v16
    1318: 4eb01e1f     	mov.16b	v31, v16
    131c: 14000009     	b	0x1340 <_mech_compact_closed_v2+0x4c0>
    1320: aa0103e6     	mov	x6, x1
    1324: aa1603e7     	mov	x7, x22
    1328: aa1503e9     	mov	x9, x21
    132c: 4eb01e1c     	mov.16b	v28, v16
    1330: 4eb01e1d     	mov.16b	v29, v16
    1334: 4eb01e1e     	mov.16b	v30, v16
    1338: 4eb01e1f     	mov.16b	v31, v16
    133c: 1400003c     	b	0x142c <_mech_compact_closed_v2+0x5ac>
    1340: 3dc000f5     	ldr	q21, [x7]
    1344: 3dc00120     	ldr	q0, [x9]
    1348: 8b140d2a     	add	x10, x9, x20, lsl #3
    134c: 3ce46921     	ldr	q1, [x9, x4]
    1350: 3dc0053a     	ldr	q26, [x9, #16]
    1354: 9100412b     	add	x11, x9, #16
    1358: 3ce4697b     	ldr	q27, [x11, x4]
    135c: 3dc00938     	ldr	q24, [x9, #32]
    1360: 9100812b     	add	x11, x9, #32
    1364: 3ce46979     	ldr	q25, [x11, x4]
    1368: 3dc00d36     	ldr	q22, [x9, #48]
    136c: 9100c129     	add	x9, x9, #48
    1370: 3ce46937     	ldr	q23, [x9, x4]
    1374: 6e74dc02     	fmul.2d	v2, v0, v20
    1378: 6e74dc23     	fmul.2d	v3, v1, v20
    137c: 4ec31844     	uzp1.2d	v4, v2, v3
    1380: 4e64d604     	fadd.2d	v4, v16, v4
    1384: 4ec35842     	uzp2.2d	v2, v2, v3
    1388: 4e62d482     	fadd.2d	v2, v4, v2
    138c: 6e73df43     	fmul.2d	v3, v26, v19
    1390: 6e73df64     	fmul.2d	v4, v27, v19
    1394: 4ec41865     	uzp1.2d	v5, v3, v4
    1398: 4e65d442     	fadd.2d	v2, v2, v5
    139c: 4ec45863     	uzp2.2d	v3, v3, v4
    13a0: 4e63d442     	fadd.2d	v2, v2, v3
    13a4: 6e72df03     	fmul.2d	v3, v24, v18
    13a8: 6e72df24     	fmul.2d	v4, v25, v18
    13ac: 4ec41865     	uzp1.2d	v5, v3, v4
    13b0: 4e65d442     	fadd.2d	v2, v2, v5
    13b4: 4ec45863     	uzp2.2d	v3, v3, v4
    13b8: 4e63d442     	fadd.2d	v2, v2, v3
    13bc: 6e71dec3     	fmul.2d	v3, v22, v17
    13c0: 6e71dee4     	fmul.2d	v4, v23, v17
    13c4: 4ec41865     	uzp1.2d	v5, v3, v4
    13c8: 4e65d442     	fadd.2d	v2, v2, v5
    13cc: 4ec45863     	uzp2.2d	v3, v3, v4
    13d0: 4e63d442     	fadd.2d	v2, v2, v3
    13d4: 3d8000c2     	str	q2, [x6]
    13d8: d1000508     	sub	x8, x8, #1
    13dc: 8b140d49     	add	x9, x10, x20, lsl #3
    13e0: 910040c6     	add	x6, x6, #16
    13e4: 910040e7     	add	x7, x7, #16
    13e8: 4fd59000     	fmul.2d	v0, v0, v21[0]
    13ec: 4e60d79c     	fadd.2d	v28, v28, v0
    13f0: 4fd59820     	fmul.2d	v0, v1, v21[1]
    13f4: 4e60d79c     	fadd.2d	v28, v28, v0
    13f8: 4fd5935a     	fmul.2d	v26, v26, v21[0]
    13fc: 4e7ad7ba     	fadd.2d	v26, v29, v26
    1400: 4fd59b7b     	fmul.2d	v27, v27, v21[1]
    1404: 4e7bd75d     	fadd.2d	v29, v26, v27
    1408: 4fd59318     	fmul.2d	v24, v24, v21[0]
    140c: 4e78d7d8     	fadd.2d	v24, v30, v24
    1410: 4fd59b39     	fmul.2d	v25, v25, v21[1]
    1414: 4e79d71e     	fadd.2d	v30, v24, v25
    1418: 4fd592d6     	fmul.2d	v22, v22, v21[0]
    141c: 4e76d7f6     	fadd.2d	v22, v31, v22
    1420: 4fd59af5     	fmul.2d	v21, v23, v21[1]
    1424: 4e75d6df     	fadd.2d	v31, v22, v21
    1428: b5fff8c8     	cbnz	x8, 0x1340 <_mech_compact_closed_v2+0x4c0>
    142c: 36000433     	tbz	w19, #0, 0x14b0 <_mech_compact_closed_v2+0x630>
    1430: fd4000fb     	ldr	d27, [x7]
    1434: 3dc00120     	ldr	q0, [x9]
    1438: 3dc0053a     	ldr	q26, [x9, #16]
    143c: 3dc00939     	ldr	q25, [x9, #32]
    1440: 3dc00d38     	ldr	q24, [x9, #48]
    1444: 0f000401     	movi.2s	v1, #0
    1448: 6e74dc02     	fmul.2d	v2, v0, v20
    144c: 1e622821     	fadd	d1, d1, d2
    1450: 5e180442     	mov	d2, v2[1]
    1454: 1e622821     	fadd	d1, d1, d2
    1458: 6e73df42     	fmul.2d	v2, v26, v19
    145c: 1e622821     	fadd	d1, d1, d2
    1460: 5e180442     	mov	d2, v2[1]
    1464: 1e622821     	fadd	d1, d1, d2
    1468: 6e72df22     	fmul.2d	v2, v25, v18
    146c: 1e622821     	fadd	d1, d1, d2
    1470: 5e180442     	mov	d2, v2[1]
    1474: 1e622821     	fadd	d1, d1, d2
    1478: 6e71df02     	fmul.2d	v2, v24, v17
    147c: 1e622821     	fadd	d1, d1, d2
    1480: 5e180442     	mov	d2, v2[1]
    1484: 1e622821     	fadd	d1, d1, d2
    1488: fd0000c1     	str	d1, [x6]
    148c: 4e08077b     	dup.2d	v27, v27[0]
    1490: 6e7bdc00     	fmul.2d	v0, v0, v27
    1494: 4e60d79c     	fadd.2d	v28, v28, v0
    1498: 6e7bdf5a     	fmul.2d	v26, v26, v27
    149c: 4e7ad7bd     	fadd.2d	v29, v29, v26
    14a0: 6e7bdf39     	fmul.2d	v25, v25, v27
    14a4: 4e79d7de     	fadd.2d	v30, v30, v25
    14a8: 6e7bdf19     	fmul.2d	v25, v24, v27
    14ac: 4e79d7ff     	fadd.2d	v31, v31, v25
    14b0: 3d80007c     	str	q28, [x3]
    14b4: 3d80047d     	str	q29, [x3, #16]
    14b8: 3d80087e     	str	q30, [x3, #32]
    14bc: 3d800c7f     	str	q31, [x3, #48]
    14c0: d2800006     	mov	x6, #0
    14c4: d10004a5     	sub	x5, x5, #1
    14c8: eb0500df     	cmp	x6, x5
    14cc: 54000703     	b.lo	0x15ac <_mech_compact_closed_v2+0x72c>
    14d0: 927df284     	and	x4, x20, #0xfffffffffffffff8
    14d4: d2800005     	mov	x5, #0
    14d8: cb040286     	sub	x6, x20, x4
    14dc: d341fcc7     	lsr	x7, x6, #1
    14e0: eb0700bf     	cmp	x5, x7
    14e4: 540002e3     	b.lo	0x1540 <_mech_compact_closed_v2+0x6c0>
    14e8: 36003326     	tbz	w6, #0, 0x1b4c <_mech_compact_closed_v2+0xccc>
    14ec: d1000684     	sub	x4, x20, #1
    14f0: fc647ae0     	ldr	d0, [x23, x4, lsl #3]
    14f4: 8b040ea5     	add	x5, x21, x4, lsl #3
    14f8: 0f000402     	movi.2s	v2, #0
    14fc: aa1303e6     	mov	x6, x19
    1500: aa0103e7     	mov	x7, x1
    1504: fd4002c1     	ldr	d1, [x22]
    1508: fd4000e4     	ldr	d4, [x7]
    150c: fd4000a3     	ldr	d3, [x5]
    1510: 1e600865     	fmul	d5, d3, d0
    1514: 1e652884     	fadd	d4, d4, d5
    1518: fd0000e4     	str	d4, [x7]
    151c: d10004c6     	sub	x6, x6, #1
    1520: 8b140ca5     	add	x5, x5, x20, lsl #3
    1524: 910020e7     	add	x7, x7, #8
    1528: 910022d6     	add	x22, x22, #8
    152c: 1e610861     	fmul	d1, d3, d1
    1530: 1e612842     	fadd	d2, d2, d1
    1534: b5fffe86     	cbnz	x6, 0x1504 <_mech_compact_closed_v2+0x684>
    1538: fc247862     	str	d2, [x3, x4, lsl #3]
    153c: 14000184     	b	0x1b4c <_mech_compact_closed_v2+0xccc>
    1540: 8b050489     	add	x9, x4, x5, lsl #1
    1544: d37df128     	lsl	x8, x9, #3
    1548: 3ce86ae0     	ldr	q0, [x23, x8]
    154c: 8b090eaf     	add	x15, x21, x9, lsl #3
    1550: 4f00e414     	movi.16b	v20, #0
    1554: aa1303e9     	mov	x9, x19
    1558: aa1603ea     	mov	x10, x22
    155c: aa0103eb     	mov	x11, x1
    1560: fd400141     	ldr	d1, [x10]
    1564: fd400163     	ldr	d3, [x11]
    1568: 3dc001e2     	ldr	q2, [x15]
    156c: 6e60dc44     	fmul.2d	v4, v2, v0
    1570: 1e642863     	fadd	d3, d3, d4
    1574: 5e180484     	mov	d4, v4[1]
    1578: 1e642863     	fadd	d3, d3, d4
    157c: fd000163     	str	d3, [x11]
    1580: d1000529     	sub	x9, x9, #1
    1584: 8b140def     	add	x15, x15, x20, lsl #3
    1588: 9100216b     	add	x11, x11, #8
    158c: 9100214a     	add	x10, x10, #8
    1590: 4e080421     	dup.2d	v1, v1[0]
    1594: 6e61dc41     	fmul.2d	v1, v2, v1
    1598: 4e61d694     	fadd.2d	v20, v20, v1
    159c: b5fffe29     	cbnz	x9, 0x1560 <_mech_compact_closed_v2+0x6e0>
    15a0: 3ca86874     	str	q20, [x3, x8]
    15a4: 910004a5     	add	x5, x5, #1
    15a8: 17ffffce     	b	0x14e0 <_mech_compact_closed_v2+0x660>
    15ac: 910004c6     	add	x6, x6, #1
    15b0: d37ae4c7     	lsl	x7, x6, #6
    15b4: 3ce76ae7     	ldr	q7, [x23, x7]
    15b8: 910042e8     	add	x8, x23, #16
    15bc: 3ce76906     	ldr	q6, [x8, x7]
    15c0: 910082e8     	add	x8, x23, #32
    15c4: 3ce76905     	ldr	q5, [x8, x7]
    15c8: 9100c2e8     	add	x8, x23, #48
    15cc: 3ce76904     	ldr	q4, [x8, x7]
    15d0: 8b061aab     	add	x11, x21, x6, lsl #6
    15d4: b400012f     	cbz	x15, 0x15f8 <_mech_compact_closed_v2+0x778>
    15d8: aa0103e8     	mov	x8, x1
    15dc: aa1603e9     	mov	x9, x22
    15e0: aa0f03ea     	mov	x10, x15
    15e4: 4eb01e00     	mov.16b	v0, v16
    15e8: 4eb01e01     	mov.16b	v1, v16
    15ec: 4eb01e02     	mov.16b	v2, v16
    15f0: 4eb01e03     	mov.16b	v3, v16
    15f4: 14000008     	b	0x1614 <_mech_compact_closed_v2+0x794>
    15f8: aa0103e8     	mov	x8, x1
    15fc: aa1603e9     	mov	x9, x22
    1600: 4eb01e00     	mov.16b	v0, v16
    1604: 4eb01e01     	mov.16b	v1, v16
    1608: 4eb01e02     	mov.16b	v2, v16
    160c: 4eb01e03     	mov.16b	v3, v16
    1610: 1400003d     	b	0x1704 <_mech_compact_closed_v2+0x884>
    1614: 3dc00131     	ldr	q17, [x9]
    1618: 3dc0011a     	ldr	q26, [x8]
    161c: 3dc00178     	ldr	q24, [x11]
    1620: 8b140d6c     	add	x12, x11, x20, lsl #3
    1624: 3ce46979     	ldr	q25, [x11, x4]
    1628: 3dc00576     	ldr	q22, [x11, #16]
    162c: 9100416d     	add	x13, x11, #16
    1630: 3ce469b7     	ldr	q23, [x13, x4]
    1634: 3dc00974     	ldr	q20, [x11, #32]
    1638: 9100816d     	add	x13, x11, #32
    163c: 3ce469b5     	ldr	q21, [x13, x4]
    1640: 3dc00d72     	ldr	q18, [x11, #48]
    1644: 9100c16b     	add	x11, x11, #48
    1648: 3ce46973     	ldr	q19, [x11, x4]
    164c: 6e67df1b     	fmul.2d	v27, v24, v7
    1650: 6e67df3c     	fmul.2d	v28, v25, v7
    1654: 4edc1b7d     	uzp1.2d	v29, v27, v28
    1658: 4e7dd75a     	fadd.2d	v26, v26, v29
    165c: 4edc5b7b     	uzp2.2d	v27, v27, v28
    1660: 4e7bd75a     	fadd.2d	v26, v26, v27
    1664: 6e66dedb     	fmul.2d	v27, v22, v6
    1668: 6e66defc     	fmul.2d	v28, v23, v6
    166c: 4edc1b7d     	uzp1.2d	v29, v27, v28
    1670: 4e7dd75a     	fadd.2d	v26, v26, v29
    1674: 4edc5b7b     	uzp2.2d	v27, v27, v28
    1678: 4e7bd75a     	fadd.2d	v26, v26, v27
    167c: 6e65de9b     	fmul.2d	v27, v20, v5
    1680: 6e65debc     	fmul.2d	v28, v21, v5
    1684: 4edc1b7d     	uzp1.2d	v29, v27, v28
    1688: 4e7dd75a     	fadd.2d	v26, v26, v29
    168c: 4edc5b7b     	uzp2.2d	v27, v27, v28
    1690: 4e7bd75a     	fadd.2d	v26, v26, v27
    1694: 6e64de5b     	fmul.2d	v27, v18, v4
    1698: 6e64de7c     	fmul.2d	v28, v19, v4
    169c: 4edc1b7d     	uzp1.2d	v29, v27, v28
    16a0: 4e7dd75a     	fadd.2d	v26, v26, v29
    16a4: 4edc5b7b     	uzp2.2d	v27, v27, v28
    16a8: 4e7bd75a     	fadd.2d	v26, v26, v27
    16ac: 3d80011a     	str	q26, [x8]
    16b0: d100054a     	sub	x10, x10, #1
    16b4: 8b140d8b     	add	x11, x12, x20, lsl #3
    16b8: 91004108     	add	x8, x8, #16
    16bc: 91004129     	add	x9, x9, #16
    16c0: 4fd19318     	fmul.2d	v24, v24, v17[0]
    16c4: 4e78d463     	fadd.2d	v3, v3, v24
    16c8: 4fd19b38     	fmul.2d	v24, v25, v17[1]
    16cc: 4e78d463     	fadd.2d	v3, v3, v24
    16d0: 4fd192d6     	fmul.2d	v22, v22, v17[0]
    16d4: 4e76d442     	fadd.2d	v2, v2, v22
    16d8: 4fd19af6     	fmul.2d	v22, v23, v17[1]
    16dc: 4e76d442     	fadd.2d	v2, v2, v22
    16e0: 4fd19294     	fmul.2d	v20, v20, v17[0]
    16e4: 4e74d421     	fadd.2d	v1, v1, v20
    16e8: 4fd19ab4     	fmul.2d	v20, v21, v17[1]
    16ec: 4e74d421     	fadd.2d	v1, v1, v20
    16f0: 4fd19252     	fmul.2d	v18, v18, v17[0]
    16f4: 4e72d400     	fadd.2d	v0, v0, v18
    16f8: 4fd19a71     	fmul.2d	v17, v19, v17[1]
    16fc: 4e71d400     	fadd.2d	v0, v0, v17
    1700: b5fff8aa     	cbnz	x10, 0x1614 <_mech_compact_closed_v2+0x794>
    1704: 36000433     	tbz	w19, #0, 0x1788 <_mech_compact_closed_v2+0x908>
    1708: fd400133     	ldr	d19, [x9]
    170c: fd400116     	ldr	d22, [x8]
    1710: 3dc00175     	ldr	q21, [x11]
    1714: 3dc00574     	ldr	q20, [x11, #16]
    1718: 3dc00972     	ldr	q18, [x11, #32]
    171c: 3dc00d71     	ldr	q17, [x11, #48]
    1720: 6e67dea7     	fmul.2d	v7, v21, v7
    1724: 1e672ad6     	fadd	d22, d22, d7
    1728: 5e1804e7     	mov	d7, v7[1]
    172c: 1e672ac7     	fadd	d7, d22, d7
    1730: 6e66de86     	fmul.2d	v6, v20, v6
    1734: 1e6628e7     	fadd	d7, d7, d6
    1738: 5e1804c6     	mov	d6, v6[1]
    173c: 1e6628e6     	fadd	d6, d7, d6
    1740: 6e65de45     	fmul.2d	v5, v18, v5
    1744: 1e6528c6     	fadd	d6, d6, d5
    1748: 5e1804a5     	mov	d5, v5[1]
    174c: 1e6528c5     	fadd	d5, d6, d5
    1750: 6e64de24     	fmul.2d	v4, v17, v4
    1754: 1e6428a5     	fadd	d5, d5, d4
    1758: 5e180484     	mov	d4, v4[1]
    175c: 1e6428a4     	fadd	d4, d5, d4
    1760: fd000104     	str	d4, [x8]
    1764: 4e080664     	dup.2d	v4, v19[0]
    1768: 6e64dea5     	fmul.2d	v5, v21, v4
    176c: 4e65d463     	fadd.2d	v3, v3, v5
    1770: 6e64de85     	fmul.2d	v5, v20, v4
    1774: 4e65d442     	fadd.2d	v2, v2, v5
    1778: 6e64de45     	fmul.2d	v5, v18, v4
    177c: 4e65d421     	fadd.2d	v1, v1, v5
    1780: 6e64de24     	fmul.2d	v4, v17, v4
    1784: 4e64d400     	fadd.2d	v0, v0, v4
    1788: 3ca76863     	str	q3, [x3, x7]
    178c: 91004068     	add	x8, x3, #16
    1790: 3ca76902     	str	q2, [x8, x7]
    1794: 91008068     	add	x8, x3, #32
    1798: 3ca76901     	str	q1, [x8, x7]
    179c: 9100c068     	add	x8, x3, #48
    17a0: 3ca76900     	str	q0, [x8, x7]
    17a4: 17ffff49     	b	0x14c8 <_mech_compact_closed_v2+0x648>
    17a8: 3dc002c6     	ldr	q6, [x22]
    17ac: 3dc006c7     	ldr	q7, [x22, #16]
    17b0: 3dc00ad0     	ldr	q16, [x22, #32]
    17b4: 4f00e405     	movi.16b	v5, #0
    17b8: d37df285     	lsl	x5, x20, #3
    17bc: d2800306     	mov	x6, #24
    17c0: 9b067e86     	mul	x6, x20, x6
    17c4: d37bea87     	lsl	x7, x20, #5
    17c8: d2800508     	mov	x8, #40
    17cc: 9b087e88     	mul	x8, x20, x8
    17d0: aa0403ea     	mov	x10, x4
    17d4: aa0303eb     	mov	x11, x3
    17d8: aa1703ec     	mov	x12, x23
    17dc: aa1503ed     	mov	x13, x21
    17e0: 4ea51ca0     	mov.16b	v0, v5
    17e4: 4ea51ca1     	mov.16b	v1, v5
    17e8: 4ea51ca2     	mov.16b	v2, v5
    17ec: 3dc00191     	ldr	q17, [x12]
    17f0: 3dc001b6     	ldr	q22, [x13]
    17f4: 3ce569b7     	ldr	q23, [x13, x5]
    17f8: 3cf479b4     	ldr	q20, [x13, x20, lsl #4]
    17fc: 3ce669b5     	ldr	q21, [x13, x6]
    1800: 3ce769b2     	ldr	q18, [x13, x7]
    1804: 3ce869b3     	ldr	q19, [x13, x8]
    1808: 4fc692d8     	fmul.2d	v24, v22, v6[0]
    180c: 4e78d4b8     	fadd.2d	v24, v5, v24
    1810: 4fc69af9     	fmul.2d	v25, v23, v6[1]
    1814: 4e79d718     	fadd.2d	v24, v24, v25
    1818: 4fc79299     	fmul.2d	v25, v20, v7[0]
    181c: 4e79d718     	fadd.2d	v24, v24, v25
    1820: 4fc79ab9     	fmul.2d	v25, v21, v7[1]
    1824: 4e79d718     	fadd.2d	v24, v24, v25
    1828: 4fd09259     	fmul.2d	v25, v18, v16[0]
    182c: 4e79d718     	fadd.2d	v24, v24, v25
    1830: 4fd09a79     	fmul.2d	v25, v19, v16[1]
    1834: 4e79d718     	fadd.2d	v24, v24, v25
    1838: 3d800178     	str	q24, [x11]
    183c: d100054a     	sub	x10, x10, #1
    1840: 910041ad     	add	x13, x13, #16
    1844: 9100418c     	add	x12, x12, #16
    1848: 9100416b     	add	x11, x11, #16
    184c: 6e71ded6     	fmul.2d	v22, v22, v17
    1850: 6e71def7     	fmul.2d	v23, v23, v17
    1854: 4ed71ad8     	uzp1.2d	v24, v22, v23
    1858: 4e78d458     	fadd.2d	v24, v2, v24
    185c: 4ed75ad6     	uzp2.2d	v22, v22, v23
    1860: 4e76d702     	fadd.2d	v2, v24, v22
    1864: 6e71de94     	fmul.2d	v20, v20, v17
    1868: 6e71deb5     	fmul.2d	v21, v21, v17
    186c: 4ed51a96     	uzp1.2d	v22, v20, v21
    1870: 4e76d436     	fadd.2d	v22, v1, v22
    1874: 4ed55a94     	uzp2.2d	v20, v20, v21
    1878: 4e74d6c1     	fadd.2d	v1, v22, v20
    187c: 6e71de52     	fmul.2d	v18, v18, v17
    1880: 6e71de71     	fmul.2d	v17, v19, v17
    1884: 4ed11a53     	uzp1.2d	v19, v18, v17
    1888: 4e73d413     	fadd.2d	v19, v0, v19
    188c: 4ed15a51     	uzp2.2d	v17, v18, v17
    1890: 4e71d660     	fadd.2d	v0, v19, v17
    1894: b5fffaca     	cbnz	x10, 0x17ec <_mech_compact_closed_v2+0x96c>
    1898: 3d800022     	str	q2, [x1]
    189c: 3d800421     	str	q1, [x1, #16]
    18a0: 3d800820     	str	q0, [x1, #32]
    18a4: d280000a     	mov	x10, #0
    18a8: d100052c     	sub	x12, x9, #1
    18ac: eb0c015f     	cmp	x10, x12
    18b0: 540014e2     	b.hs	0x1b4c <_mech_compact_closed_v2+0xccc>
    18b4: 9100054a     	add	x10, x10, #1
    18b8: d2800609     	mov	x9, #48
    18bc: 9b097d49     	mul	x9, x10, x9
    18c0: 3ce96ad0     	ldr	q16, [x22, x9]
    18c4: 910042cf     	add	x15, x22, #16
    18c8: 3ce969f1     	ldr	q17, [x15, x9]
    18cc: 910082cf     	add	x15, x22, #32
    18d0: 3ce969f2     	ldr	q18, [x15, x9]
    18d4: d28000cb     	mov	x11, #6
    18d8: 9b0b7d4b     	mul	x11, x10, x11
    18dc: 9b147d6b     	mul	x11, x11, x20
    18e0: 8b0b0eab     	add	x11, x21, x11, lsl #3
    18e4: aa0403ed     	mov	x13, x4
    18e8: aa0303ee     	mov	x14, x3
    18ec: aa1703ef     	mov	x15, x23
    18f0: 4ea51ca0     	mov.16b	v0, v5
    18f4: 4ea51ca1     	mov.16b	v1, v5
    18f8: 4ea51ca2     	mov.16b	v2, v5
    18fc: 3dc001f3     	ldr	q19, [x15]
    1900: 3dc001da     	ldr	q26, [x14]
    1904: 3dc00178     	ldr	q24, [x11]
    1908: 3ce56979     	ldr	q25, [x11, x5]
    190c: 3cf47976     	ldr	q22, [x11, x20, lsl #4]
    1910: 3ce66977     	ldr	q23, [x11, x6]
    1914: 3ce76974     	ldr	q20, [x11, x7]
    1918: 3ce86975     	ldr	q21, [x11, x8]
    191c: 4fd0931b     	fmul.2d	v27, v24, v16[0]
    1920: 4e7bd75a     	fadd.2d	v26, v26, v27
    1924: 4fd09b3b     	fmul.2d	v27, v25, v16[1]
    1928: 4e7bd75a     	fadd.2d	v26, v26, v27
    192c: 4fd192db     	fmul.2d	v27, v22, v17[0]
    1930: 4e7bd75a     	fadd.2d	v26, v26, v27
    1934: 4fd19afb     	fmul.2d	v27, v23, v17[1]
    1938: 4e7bd75a     	fadd.2d	v26, v26, v27
    193c: 4fd2929b     	fmul.2d	v27, v20, v18[0]
    1940: 4e7bd75a     	fadd.2d	v26, v26, v27
    1944: 4fd29abb     	fmul.2d	v27, v21, v18[1]
    1948: 4e7bd75a     	fadd.2d	v26, v26, v27
    194c: 3d8001da     	str	q26, [x14]
    1950: d10005ad     	sub	x13, x13, #1
    1954: 9100416b     	add	x11, x11, #16
    1958: 910041ef     	add	x15, x15, #16
    195c: 910041ce     	add	x14, x14, #16
    1960: 6e73df18     	fmul.2d	v24, v24, v19
    1964: 6e73df39     	fmul.2d	v25, v25, v19
    1968: 4ed91b1a     	uzp1.2d	v26, v24, v25
    196c: 4e7ad45a     	fadd.2d	v26, v2, v26
    1970: 4ed95b18     	uzp2.2d	v24, v24, v25
    1974: 4e78d742     	fadd.2d	v2, v26, v24
    1978: 6e73ded6     	fmul.2d	v22, v22, v19
    197c: 6e73def7     	fmul.2d	v23, v23, v19
    1980: 4ed71ad8     	uzp1.2d	v24, v22, v23
    1984: 4e78d438     	fadd.2d	v24, v1, v24
    1988: 4ed75ad6     	uzp2.2d	v22, v22, v23
    198c: 4e76d701     	fadd.2d	v1, v24, v22
    1990: 6e73de94     	fmul.2d	v20, v20, v19
    1994: 6e73deb3     	fmul.2d	v19, v21, v19
    1998: 4ed31a95     	uzp1.2d	v21, v20, v19
    199c: 4e75d415     	fadd.2d	v21, v0, v21
    19a0: 4ed35a93     	uzp2.2d	v19, v20, v19
    19a4: 4e73d6a0     	fadd.2d	v0, v21, v19
    19a8: b5fffaad     	cbnz	x13, 0x18fc <_mech_compact_closed_v2+0xa7c>
    19ac: 3ca96822     	str	q2, [x1, x9]
    19b0: 9100402b     	add	x11, x1, #16
    19b4: 3ca96961     	str	q1, [x11, x9]
    19b8: 9100802b     	add	x11, x1, #32
    19bc: 3ca96960     	str	q0, [x11, x9]
    19c0: 17ffffbb     	b	0x18ac <_mech_compact_closed_v2+0xa2c>
    19c4: 3dc002f9     	ldr	q25, [x23]
    19c8: 3dc006fa     	ldr	q26, [x23, #16]
    19cc: 3dc00afb     	ldr	q27, [x23, #32]
    19d0: 3dc00efc     	ldr	q28, [x23, #48]
    19d4: 3dc012fd     	ldr	q29, [x23, #64]
    19d8: d341fe65     	lsr	x5, x19, #1
    19dc: 4f00e418     	movi.16b	v24, #0
    19e0: d37df286     	lsl	x6, x20, #3
    19e4: aa0503e7     	mov	x7, x5
    19e8: aa1603e8     	mov	x8, x22
    19ec: aa0103e9     	mov	x9, x1
    19f0: aa1503eb     	mov	x11, x21
    19f4: 4eb81f00     	mov.16b	v0, v24
    19f8: 4eb81f01     	mov.16b	v1, v24
    19fc: 4eb81f17     	mov.16b	v23, v24
    1a00: 4eb81f1e     	mov.16b	v30, v24
    1a04: 4eb81f1f     	mov.16b	v31, v24
    1a08: 3dc00102     	ldr	q2, [x8]
    1a0c: 3dc00173     	ldr	q19, [x11]
    1a10: 8b140d6a     	add	x10, x11, x20, lsl #3
    1a14: 3ce66974     	ldr	q20, [x11, x6]
    1a18: 3dc00571     	ldr	q17, [x11, #16]
    1a1c: 9100416c     	add	x12, x11, #16
    1a20: 3ce66992     	ldr	q18, [x12, x6]
    1a24: 3dc00967     	ldr	q7, [x11, #32]
    1a28: 9100816c     	add	x12, x11, #32
    1a2c: 3ce66990     	ldr	q16, [x12, x6]
    1a30: 3dc00d65     	ldr	q5, [x11, #48]
    1a34: 9100c16c     	add	x12, x11, #48
    1a38: 3ce66986     	ldr	q6, [x12, x6]
    1a3c: 3dc01163     	ldr	q3, [x11, #64]
    1a40: 9101016b     	add	x11, x11, #64
    1a44: 3ce66964     	ldr	q4, [x11, x6]
    1a48: 6e79de75     	fmul.2d	v21, v19, v25
    1a4c: 6e79de96     	fmul.2d	v22, v20, v25
    1a50: 4ed61aa8     	uzp1.2d	v8, v21, v22
    1a54: 4e68d708     	fadd.2d	v8, v24, v8
    1a58: 4ed65ab5     	uzp2.2d	v21, v21, v22
    1a5c: 4e75d515     	fadd.2d	v21, v8, v21
    1a60: 6e7ade36     	fmul.2d	v22, v17, v26
    1a64: 6e7ade48     	fmul.2d	v8, v18, v26
    1a68: 4ec81ac9     	uzp1.2d	v9, v22, v8
    1a6c: 4e69d6b5     	fadd.2d	v21, v21, v9
    1a70: 4ec85ad6     	uzp2.2d	v22, v22, v8
    1a74: 4e76d6b5     	fadd.2d	v21, v21, v22
    1a78: 6e7bdcf6     	fmul.2d	v22, v7, v27
    1a7c: 6e7bde08     	fmul.2d	v8, v16, v27
    1a80: 4ec81ac9     	uzp1.2d	v9, v22, v8
    1a84: 4e69d6b5     	fadd.2d	v21, v21, v9
    1a88: 4ec85ad6     	uzp2.2d	v22, v22, v8
    1a8c: 4e76d6b5     	fadd.2d	v21, v21, v22
    1a90: 6e7cdcb6     	fmul.2d	v22, v5, v28
    1a94: 6e7cdcc8     	fmul.2d	v8, v6, v28
    1a98: 4ec81ac9     	uzp1.2d	v9, v22, v8
    1a9c: 4e69d6b5     	fadd.2d	v21, v21, v9
    1aa0: 4ec85ad6     	uzp2.2d	v22, v22, v8
    1aa4: 4e76d6b5     	fadd.2d	v21, v21, v22
    1aa8: 6e7ddc76     	fmul.2d	v22, v3, v29
    1aac: 6e7ddc88     	fmul.2d	v8, v4, v29
    1ab0: 4ec81ac9     	uzp1.2d	v9, v22, v8
    1ab4: 4e69d6b5     	fadd.2d	v21, v21, v9
    1ab8: 4ec85ad6     	uzp2.2d	v22, v22, v8
    1abc: 4e76d6b5     	fadd.2d	v21, v21, v22
    1ac0: 3d800135     	str	q21, [x9]
    1ac4: d10004e7     	sub	x7, x7, #1
    1ac8: 8b140d4b     	add	x11, x10, x20, lsl #3
    1acc: 91004129     	add	x9, x9, #16
    1ad0: 91004108     	add	x8, x8, #16
    1ad4: 4fc29273     	fmul.2d	v19, v19, v2[0]
    1ad8: 4e73d6f3     	fadd.2d	v19, v23, v19
    1adc: 4fc29a94     	fmul.2d	v20, v20, v2[1]
    1ae0: 4e74d677     	fadd.2d	v23, v19, v20
    1ae4: 4fc29231     	fmul.2d	v17, v17, v2[0]
    1ae8: 4e71d421     	fadd.2d	v1, v1, v17
    1aec: 4fc29a51     	fmul.2d	v17, v18, v2[1]
    1af0: 4e71d421     	fadd.2d	v1, v1, v17
    1af4: 4fc290e7     	fmul.2d	v7, v7, v2[0]
    1af8: 4e67d400     	fadd.2d	v0, v0, v7
    1afc: 4fc29a07     	fmul.2d	v7, v16, v2[1]
    1b00: 4e67d400     	fadd.2d	v0, v0, v7
    1b04: 4fc290a5     	fmul.2d	v5, v5, v2[0]
    1b08: 4e65d7ff     	fadd.2d	v31, v31, v5
    1b0c: 4fc298c5     	fmul.2d	v5, v6, v2[1]
    1b10: 4e65d7ff     	fadd.2d	v31, v31, v5
    1b14: 4fc29063     	fmul.2d	v3, v3, v2[0]
    1b18: 4e63d7de     	fadd.2d	v30, v30, v3
    1b1c: 4fc29882     	fmul.2d	v2, v4, v2[1]
    1b20: 4e62d7de     	fadd.2d	v30, v30, v2
    1b24: b5fff727     	cbnz	x7, 0x1a08 <_mech_compact_closed_v2+0xb88>
    1b28: 3d800077     	str	q23, [x3]
    1b2c: 3d800461     	str	q1, [x3, #16]
    1b30: 3d800860     	str	q0, [x3, #32]
    1b34: 3d800c7f     	str	q31, [x3, #48]
    1b38: 3d80107e     	str	q30, [x3, #64]
    1b3c: d2800007     	mov	x7, #0
    1b40: d1000488     	sub	x8, x4, #1
    1b44: eb0800ff     	cmp	x7, x8
    1b48: 54000303     	b.lo	0x1ba8 <_mech_compact_closed_v2+0xd28>
    1b4c: f9000043     	str	x3, [x2]
    1b50: f9000454     	str	x20, [x2, #8]
    1b54: f9000854     	str	x20, [x2, #16]
    1b58: f9000c54     	str	x20, [x2, #24]
    1b5c: d2800023     	mov	x3, #1
    1b60: f9001043     	str	x3, [x2, #32]
    1b64: f9001440     	str	x0, [x2, #40]
    1b68: f9001841     	str	x1, [x2, #48]
    1b6c: f9001c53     	str	x19, [x2, #56]
    1b70: f9002053     	str	x19, [x2, #64]
    1b74: f9002453     	str	x19, [x2, #72]
    1b78: f9002843     	str	x3, [x2, #80]
    1b7c: 9100c000     	add	x0, x0, #48
    1b80: f9002c40     	str	x0, [x2, #88]
    1b84: d2800001     	mov	x1, #0
    1b88: aa0103e0     	mov	x0, x1
    1b8c: 6cc127e8     	ldp	d8, d9, [sp], #16
    1b90: a8c153f3     	ldp	x19, x20, [sp], #16
    1b94: a8c15bf5     	ldp	x21, x22, [sp], #16
    1b98: a8c163f7     	ldp	x23, x24, [sp], #16
    1b9c: a8c16bf9     	ldp	x25, x26, [sp], #16
    1ba0: a8c17bfd     	ldp	x29, x30, [sp], #16
    1ba4: d65f0fff     	retab
    1ba8: 910004e7     	add	x7, x7, #1
    1bac: d2800a09     	mov	x9, #80
    1bb0: 9b097ce8     	mul	x8, x7, x9
    1bb4: 3ce86ae0     	ldr	q0, [x23, x8]
    1bb8: 910042ea     	add	x10, x23, #16
    1bbc: 3ce86941     	ldr	q1, [x10, x8]
    1bc0: 910082ea     	add	x10, x23, #32
    1bc4: 3ce86942     	ldr	q2, [x10, x8]
    1bc8: 9100c2ea     	add	x10, x23, #48
    1bcc: 3ce86943     	ldr	q3, [x10, x8]
    1bd0: 910102ea     	add	x10, x23, #64
    1bd4: 3ce86944     	ldr	q4, [x10, x8]
    1bd8: 9b0954ef     	madd	x15, x7, x9, x21
    1bdc: aa0503e9     	mov	x9, x5
    1be0: aa1603ea     	mov	x10, x22
    1be4: aa0103eb     	mov	x11, x1
    1be8: 4eb81f15     	mov.16b	v21, v24
    1bec: 4eb81f16     	mov.16b	v22, v24
    1bf0: 4eb81f17     	mov.16b	v23, v24
    1bf4: 4eb81f19     	mov.16b	v25, v24
    1bf8: 4eb81f1a     	mov.16b	v26, v24
    1bfc: 3dc00145     	ldr	q5, [x10]
    1c00: 3dc0017e     	ldr	q30, [x11]
    1c04: 3dc001fc     	ldr	q28, [x15]
    1c08: 8b140dec     	add	x12, x15, x20, lsl #3
    1c0c: 3ce669fd     	ldr	q29, [x15, x6]
    1c10: 3dc005f4     	ldr	q20, [x15, #16]
    1c14: 910041ed     	add	x13, x15, #16
    1c18: 3ce669bb     	ldr	q27, [x13, x6]
    1c1c: 3dc009f2     	ldr	q18, [x15, #32]
    1c20: 910081ed     	add	x13, x15, #32
    1c24: 3ce669b3     	ldr	q19, [x13, x6]
    1c28: 3dc00df0     	ldr	q16, [x15, #48]
    1c2c: 9100c1ed     	add	x13, x15, #48
    1c30: 3ce669b1     	ldr	q17, [x13, x6]
    1c34: 3dc011e6     	ldr	q6, [x15, #64]
    1c38: 910101ed     	add	x13, x15, #64
    1c3c: 3ce669a7     	ldr	q7, [x13, x6]
    1c40: 6e60df9f     	fmul.2d	v31, v28, v0
    1c44: 6e60dfa8     	fmul.2d	v8, v29, v0
    1c48: 4ec81be9     	uzp1.2d	v9, v31, v8
    1c4c: 4e69d7de     	fadd.2d	v30, v30, v9
    1c50: 4ec85bff     	uzp2.2d	v31, v31, v8
    1c54: 4e7fd7de     	fadd.2d	v30, v30, v31
    1c58: 6e61de9f     	fmul.2d	v31, v20, v1
    1c5c: 6e61df68     	fmul.2d	v8, v27, v1
    1c60: 4ec81be9     	uzp1.2d	v9, v31, v8
    1c64: 4e69d7de     	fadd.2d	v30, v30, v9
    1c68: 4ec85bff     	uzp2.2d	v31, v31, v8
    1c6c: 4e7fd7de     	fadd.2d	v30, v30, v31
    1c70: 6e62de5f     	fmul.2d	v31, v18, v2
    1c74: 6e62de68     	fmul.2d	v8, v19, v2
    1c78: 4ec81be9     	uzp1.2d	v9, v31, v8
    1c7c: 4e69d7de     	fadd.2d	v30, v30, v9
    1c80: 4ec85bff     	uzp2.2d	v31, v31, v8
    1c84: 4e7fd7de     	fadd.2d	v30, v30, v31
    1c88: 6e63de1f     	fmul.2d	v31, v16, v3
    1c8c: 6e63de28     	fmul.2d	v8, v17, v3
    1c90: 4ec81be9     	uzp1.2d	v9, v31, v8
    1c94: 4e69d7de     	fadd.2d	v30, v30, v9
    1c98: 4ec85bff     	uzp2.2d	v31, v31, v8
    1c9c: 4e7fd7de     	fadd.2d	v30, v30, v31
    1ca0: 6e64dcdf     	fmul.2d	v31, v6, v4
    1ca4: 6e64dce8     	fmul.2d	v8, v7, v4
    1ca8: 4ec81be9     	uzp1.2d	v9, v31, v8
    1cac: 4e69d7de     	fadd.2d	v30, v30, v9
    1cb0: 4ec85bff     	uzp2.2d	v31, v31, v8
    1cb4: 4e7fd7de     	fadd.2d	v30, v30, v31
    1cb8: 3d80017e     	str	q30, [x11]
    1cbc: d1000529     	sub	x9, x9, #1
    1cc0: 8b140d8f     	add	x15, x12, x20, lsl #3
    1cc4: 9100416b     	add	x11, x11, #16
    1cc8: 9100414a     	add	x10, x10, #16
    1ccc: 4fc5939c     	fmul.2d	v28, v28, v5[0]
    1cd0: 4e7cd6b5     	fadd.2d	v21, v21, v28
    1cd4: 4fc59bbc     	fmul.2d	v28, v29, v5[1]
    1cd8: 4e7cd6b5     	fadd.2d	v21, v21, v28
    1cdc: 4fc59294     	fmul.2d	v20, v20, v5[0]
    1ce0: 4e74d6d4     	fadd.2d	v20, v22, v20
    1ce4: 4fc59b76     	fmul.2d	v22, v27, v5[1]
    1ce8: 4e76d696     	fadd.2d	v22, v20, v22
    1cec: 4fc59252     	fmul.2d	v18, v18, v5[0]
    1cf0: 4e72d6f2     	fadd.2d	v18, v23, v18
    1cf4: 4fc59a73     	fmul.2d	v19, v19, v5[1]
    1cf8: 4e73d657     	fadd.2d	v23, v18, v19
    1cfc: 4fc59210     	fmul.2d	v16, v16, v5[0]
    1d00: 4e70d750     	fadd.2d	v16, v26, v16
    1d04: 4fc59a31     	fmul.2d	v17, v17, v5[1]
    1d08: 4e71d61a     	fadd.2d	v26, v16, v17
    1d0c: 4fc590c6     	fmul.2d	v6, v6, v5[0]
    1d10: 4e66d726     	fadd.2d	v6, v25, v6
    1d14: 4fc598e5     	fmul.2d	v5, v7, v5[1]
    1d18: 4e65d4d9     	fadd.2d	v25, v6, v5
    1d1c: b5fff709     	cbnz	x9, 0x1bfc <_mech_compact_closed_v2+0xd7c>
    1d20: 3ca86875     	str	q21, [x3, x8]
    1d24: 91004069     	add	x9, x3, #16
    1d28: 3ca86936     	str	q22, [x9, x8]
    1d2c: 91008069     	add	x9, x3, #32
    1d30: 3ca86937     	str	q23, [x9, x8]
    1d34: 9100c069     	add	x9, x3, #48
    1d38: 3ca8693a     	str	q26, [x9, x8]
    1d3c: 91010069     	add	x9, x3, #64
    1d40: 3ca86939     	str	q25, [x9, x8]
    1d44: 17ffff7f     	b	0x1b40 <_mech_compact_closed_v2+0xcc0>
    1d48: aa1a03e0     	mov	x0, x26
    1d4c: aa1803e2     	mov	x2, x24
    1d50: 14000041     	b	0x1e54 <_mech_compact_closed_v2+0xfd4>
    1d54: aa1a03e0     	mov	x0, x26
    1d58: aa1803e2     	mov	x2, x24
    1d5c: 1400003e     	b	0x1e54 <_mech_compact_closed_v2+0xfd4>
    1d60: aa1a03e0     	mov	x0, x26
    1d64: aa1803e2     	mov	x2, x24
    1d68: 1400003b     	b	0x1e54 <_mech_compact_closed_v2+0xfd4>
    1d6c: aa1a03e0     	mov	x0, x26
    1d70: aa1803e2     	mov	x2, x24
    1d74: 14000038     	b	0x1e54 <_mech_compact_closed_v2+0xfd4>
    1d78: aa1a03e0     	mov	x0, x26
    1d7c: aa1803e2     	mov	x2, x24
    1d80: 14000035     	b	0x1e54 <_mech_compact_closed_v2+0xfd4>
    1d84: aa1a03e0     	mov	x0, x26
    1d88: aa1803e2     	mov	x2, x24
    1d8c: 14000032     	b	0x1e54 <_mech_compact_closed_v2+0xfd4>
    1d90: aa1a03e0     	mov	x0, x26
    1d94: aa1803e2     	mov	x2, x24
    1d98: 1400002f     	b	0x1e54 <_mech_compact_closed_v2+0xfd4>
    1d9c: aa1a03e0     	mov	x0, x26
    1da0: aa1803e2     	mov	x2, x24
    1da4: 1400002c     	b	0x1e54 <_mech_compact_closed_v2+0xfd4>
    1da8: aa1a03e0     	mov	x0, x26
    1dac: aa1903e1     	mov	x1, x25
    1db0: aa1803e2     	mov	x2, x24
    1db4: 14000028     	b	0x1e54 <_mech_compact_closed_v2+0xfd4>
    1db8: aa1a03e0     	mov	x0, x26
    1dbc: aa1903e1     	mov	x1, x25
    1dc0: aa1803e2     	mov	x2, x24
    1dc4: 14000024     	b	0x1e54 <_mech_compact_closed_v2+0xfd4>
    1dc8: aa1a03e0     	mov	x0, x26
    1dcc: aa1903e1     	mov	x1, x25
    1dd0: aa1803e2     	mov	x2, x24
    1dd4: 14000020     	b	0x1e54 <_mech_compact_closed_v2+0xfd4>
    1dd8: aa1a03e0     	mov	x0, x26
    1ddc: aa1903e1     	mov	x1, x25
    1de0: aa1803e2     	mov	x2, x24
    1de4: 1400001c     	b	0x1e54 <_mech_compact_closed_v2+0xfd4>
    1de8: aa1a03e0     	mov	x0, x26
    1dec: aa1903e1     	mov	x1, x25
    1df0: aa1803e2     	mov	x2, x24
    1df4: 14000018     	b	0x1e54 <_mech_compact_closed_v2+0xfd4>
    1df8: aa1a03e0     	mov	x0, x26
    1dfc: aa1903e1     	mov	x1, x25
    1e00: aa1803e2     	mov	x2, x24
    1e04: 14000014     	b	0x1e54 <_mech_compact_closed_v2+0xfd4>
    1e08: aa1a03e0     	mov	x0, x26
    1e0c: aa1903e1     	mov	x1, x25
    1e10: aa1803e2     	mov	x2, x24
    1e14: 14000010     	b	0x1e54 <_mech_compact_closed_v2+0xfd4>
    1e18: aa1a03e0     	mov	x0, x26
    1e1c: aa1903e1     	mov	x1, x25
    1e20: aa1803e2     	mov	x2, x24
    1e24: 1400000c     	b	0x1e54 <_mech_compact_closed_v2+0xfd4>
    1e28: aa1a03e0     	mov	x0, x26
    1e2c: aa1903e1     	mov	x1, x25
    1e30: aa1803e2     	mov	x2, x24
    1e34: 14000008     	b	0x1e54 <_mech_compact_closed_v2+0xfd4>
    1e38: aa1a03e0     	mov	x0, x26
    1e3c: aa1903e1     	mov	x1, x25
    1e40: aa1803e2     	mov	x2, x24
    1e44: 14000004     	b	0x1e54 <_mech_compact_closed_v2+0xfd4>
    1e48: aa1a03e0     	mov	x0, x26
    1e4c: aa1903e1     	mov	x1, x25
    1e50: aa1803e2     	mov	x2, x24
    1e54: 94000000     	bl	0x1e54 <_mech_compact_closed_v2+0xfd4>
    1e58: 6cc127e8     	ldp	d8, d9, [sp], #16
    1e5c: a8c153f3     	ldp	x19, x20, [sp], #16
    1e60: a8c15bf5     	ldp	x21, x22, [sp], #16
    1e64: a8c163f7     	ldp	x23, x24, [sp], #16
    1e68: a8c16bf9     	ldp	x25, x26, [sp], #16
    1e6c: a8c17bfd     	ldp	x29, x30, [sp], #16
    1e70: d65f0fff     	retab
