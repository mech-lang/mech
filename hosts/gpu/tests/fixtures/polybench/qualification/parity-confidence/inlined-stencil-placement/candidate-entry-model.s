.text
.Lloop:
  uzp1.2d v25, v16, v0
  fadd.2d v26, v25, v3
  fadd.2d v25, v1, v0
  fadd.2d v26, v26, v23
  uzp2.2d v27, v3, v16
  fadd.2d v27, v25, v27
  fmul.2d v25, v24, v26
  fmul.2d v26, v24, v27
  fadd.2d v3, v3, v23
  fadd.2d v23, v23, v2
  fadd.2d v27, v2, v6
  fadd.2d v28, v6, v4
  fadd.2d v2, v3, v2
  fadd.2d v3, v23, v6
  fadd.2d v6, v27, v4
  fadd.2d v23, v28, v22
  fmul.2d v2, v24, v2
  fmul.2d v3, v24, v3
  fmul.2d v27, v24, v6
  fmul.2d v28, v24, v23
  uzp1.2d v6, v17, v26
  fadd.2d v6, v6, v25
  fadd.2d v23, v25, v2
  fadd.2d v29, v2, v3
  fadd.2d v30, v3, v27
  fadd.2d v2, v6, v2
  fadd.2d v6, v23, v3
  fadd.2d v29, v29, v27
  fadd.2d v30, v30, v28
  fmul.2d v3, v24, v2
  fmul.2d v23, v24, v6
  fmul.2d v2, v24, v29
  fmul.2d v6, v24, v30
  fadd.2d v4, v4, v22
  fadd.2d v22, v22, v5
  fadd.2d v29, v5, v7
  fadd.2d v30, v7, v20
  fadd.2d v4, v4, v5
  fadd.2d v5, v22, v7
  fadd.2d v7, v29, v20
  fadd.2d v22, v30, v21
  fmul.2d v4, v24, v4
  fmul.2d v5, v24, v5
  fmul.2d v29, v24, v7
  fmul.2d v30, v24, v22
  fadd.2d v7, v27, v28
  fadd.2d v22, v28, v4
  fadd.2d v27, v4, v5
  fadd.2d v28, v5, v29
  fadd.2d v4, v7, v4
  fadd.2d v5, v22, v5
  fadd.2d v7, v27, v29
  fadd.2d v27, v28, v30
  fmul.2d v4, v24, v4
  fmul.2d v22, v24, v5
  fmul.2d v5, v24, v7
  fmul.2d v7, v24, v27
  fadd.2d v20, v20, v21
  fadd.2d v21, v21, v18
  fadd.2d v27, v18, v19
  fadd.2d v28, v19, v1
  fadd.2d v18, v20, v18
  fadd.2d v19, v21, v19
  fadd.2d v1, v27, v1
  fadd.2d v20, v28, v0
  fmul.2d v18, v24, v18
  fmul.2d v19, v24, v19
  fmul.2d v1, v24, v1
  fmul.2d v27, v24, v20
  fadd.2d v20, v29, v30
  fadd.2d v21, v30, v18
  fadd.2d v28, v18, v19
  fadd.2d v29, v19, v1
  fadd.2d v18, v20, v18
  fadd.2d v19, v21, v19
  fadd.2d v28, v28, v1
  fadd.2d v29, v29, v27
  fmul.2d v20, v24, v18
  fmul.2d v21, v24, v19
  fmul.2d v18, v24, v28
  fmul.2d v19, v24, v29
  fadd.2d v28, v1, v27
  fadd.2d v1, v27, v26
  fadd.2d v26, v28, v26
  uzp2.2d v25, v25, v17
  fadd.2d v25, v1, v25
  fmul.2d v1, v24, v26
  fmul.2d v0, v24, v25
  cmp x19, #0
  b.ne .Lloop
  mov x1, x3
  mov x2, x23
  sub x19, x19, #1
  b .Lloop
  cmp x19, #0
  b.ne .Lloop
