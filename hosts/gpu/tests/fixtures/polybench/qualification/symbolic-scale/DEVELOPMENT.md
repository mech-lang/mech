# Frozen matched comparisons

Lower Mech/C is faster. Each interval beside a ratio is an individual 95% interval. A check means its unrounded upper endpoint is below one. Joint bands include both boundaries within each experiment. Speedup is 100 × (previous ratio / revised ratio − 1). Shared launches compare identical worker code and bindings.

## before-schedule-small

Measured `aa64cf88d49ad98f6de77fc01eb8eb4acd4fb6bc` against `eb80e279e49dc050e332f11fd87deee3c34f74e0`.

### Compiled entry

The geometric mean changed from 8.958× to 0.894× (+901.6%). Individual wins changed from 0/5 to 2/5. Simultaneous wins total 2/5.

| Program | Previous / C | Revised / C | Speedup % [95%] | Revised joint 95% |
|---|---:|---:|---:|---:|
| fdtd-2d | 3.356× [3.305, 3.381] loss | 2.038× [2.009, 2.051] loss | +64.7 [+63.6, +65.5] | [2.006, 2.071] loss |
| jacobi-2d | 3.043× [3.021, 3.079] loss | 1.583× [1.572, 1.603] loss | +92.2 [+90.9, +92.8] | [1.559, 1.607] loss |
| heat-3d | 14.737× [14.627, 14.755] loss | 1.277× [1.267, 1.278] loss | +1054.4 [+1051.0, +1055.6] | [1.267, 1.287] loss |
| ludcmp | 23.503× [23.115, 23.910] loss | 0.488× [0.482, 0.494] ✓ | +4719.5 [+4666.6, +4790.1] | [0.477, 0.499] ✓ |
| lu | 16.307× [15.878, 22.524] loss | 0.285× [0.279, 0.395] ✓ | +5623.6 [+5499.2, +5659.4] | [0.202, 0.401] ✓ |

### Complete call

The geometric mean changed from 9.414× to 0.930× (+912.5%). Individual wins changed from 0/5 to 2/5. Simultaneous wins total 2/5.

| Program | Previous / C | Revised / C | Speedup % [95%] | Revised joint 95% |
|---|---:|---:|---:|---:|
| fdtd-2d | 3.408× [3.352, 3.433] loss | 1.958× [1.922, 1.982] loss | +74.1 [+72.5, +75.4] | [1.906, 2.012] loss |
| jacobi-2d | 3.104× [3.081, 3.113] loss | 1.613× [1.600, 1.624] loss | +92.4 [+91.3, +92.8] | [1.596, 1.631] loss |
| heat-3d | 14.754× [14.732, 14.786] loss | 1.281× [1.280, 1.282] loss | +1051.8 [+1050.2, +1054.4] | [1.279, 1.283] loss |
| ludcmp | 21.727× [16.246, 23.005] loss | 0.453× [0.339, 0.478] ✓ | +4695.2 [+4642.8, +4776.3] | [0.323, 0.635] ✓ |
| lu | 21.806× [16.150, 23.395] loss | 0.379× [0.282, 0.407] ✓ | +5652.6 [+5607.8, +5672.4] | [0.241, 0.596] ✓ |

## before-schedule-mini

Measured `aa64cf88d49ad98f6de77fc01eb8eb4acd4fb6bc` against `eb80e279e49dc050e332f11fd87deee3c34f74e0`.

### Compiled entry

The geometric mean changed from 0.843× to 0.756× (+11.6%). Individual wins changed from 1/1 to 1/1. Simultaneous wins total 1/1.

| Program | Previous / C | Revised / C | Speedup % [95%] | Revised joint 95% |
|---|---:|---:|---:|---:|
| heat-3d | 0.843× [0.836, 0.853] ✓ | 0.756× [0.749, 0.764] ✓ | +11.6 [+10.4, +13.0] | [0.747, 0.765] ✓ |

### Complete call

The geometric mean changed from 0.897× to 0.799× (+12.3%). Individual wins changed from 1/1 to 1/1. Simultaneous wins total 1/1.

| Program | Previous / C | Revised / C | Speedup % [95%] | Revised joint 95% |
|---|---:|---:|---:|---:|
| heat-3d | 0.897× [0.885, 0.916] ✓ | 0.799× [0.789, 0.813] ✓ | +12.3 [+10.2, +14.3] | [0.784, 0.813] ✓ |

## rows-small

Measured `eb80e279e49dc050e332f11fd87deee3c34f74e0` against `6231c57829f26e5efd0e51fbdf678157b8e67c6d`.

### Compiled entry

The geometric mean changed from 1.634× to 0.949× (+72.1%). Individual wins changed from 0/3 to 2/3. Simultaneous wins total 2/3.

| Program | Previous / C | Revised / C | Speedup % [95%] | Revised joint 95% |
|---|---:|---:|---:|---:|
| heat-3d | 1.280× [1.278, 1.305] loss | 1.042× [1.041, 1.064] loss | +22.8 [+22.4, +23.2] | [1.021, 1.064] loss |
| fdtd-2d | 2.165× [2.068, 2.190] loss | 0.932× [0.916, 0.942] ✓ | +132.3 [+122.7, +135.7] | [0.909, 0.956] ✓ |
| jacobi-2d | 1.574× [1.565, 1.603] loss | 0.881× [0.872, 0.904] ✓ | +78.6 [+76.2, +80.6] | [0.848, 0.915] ✓ |

### Complete call

The geometric mean changed from 1.593× to 0.955× (+66.8%). Individual wins changed from 0/3 to 2/3. Simultaneous wins total 2/3.

| Program | Previous / C | Revised / C | Speedup % [95%] | Revised joint 95% |
|---|---:|---:|---:|---:|
| heat-3d | 1.284× [1.281, 1.290] loss | 1.046× [1.044, 1.055] loss | +22.8 [+22.0, +23.0] | [1.036, 1.056] loss |
| fdtd-2d | 1.944× [1.930, 1.983] loss | 0.915× [0.909, 0.930] ✓ | +112.4 [+111.1, +114.2] | [0.891, 0.939] ✓ |
| jacobi-2d | 1.620× [1.612, 1.634] loss | 0.911× [0.904, 0.917] ✓ | +77.9 [+77.0, +79.3] | [0.899, 0.923] ✓ |

## rows-mini

Measured `eb80e279e49dc050e332f11fd87deee3c34f74e0` against `6231c57829f26e5efd0e51fbdf678157b8e67c6d`.

### Compiled entry

The geometric mean changed from 0.758× to 0.743× (+2.1%). Individual wins changed from 1/1 to 1/1. Simultaneous wins total 1/1.

| Program | Previous / C | Revised / C | Speedup % [95%] | Revised joint 95% |
|---|---:|---:|---:|---:|
| heat-3d | 0.758× [0.752, 0.770] ✓ | 0.743× [0.736, 0.749] ✓ | +2.1 [+1.3, +3.9] | [0.735, 0.750] ✓ |

### Complete call

The geometric mean changed from 0.791× to 0.784× (+0.9%). Individual wins changed from 1/1 to 1/1. Simultaneous wins total 1/1.

| Program | Previous / C | Revised / C | Speedup % [95%] | Revised joint 95% |
|---|---:|---:|---:|---:|
| heat-3d | 0.791× [0.784, 0.796] ✓ | 0.784× [0.775, 0.795] ✓ | +0.9 [-0.6, +2.2] | [0.771, 0.797] ✓ |

## interference

Measured `aa64cf88d49ad98f6de77fc01eb8eb4acd4fb6bc` against `fe72eb61cf7ba9140113fe863dd037f8ce356494`.

### Compiled entry

The geometric mean changed from 2.865× to 2.448× (+17.0%). Individual wins changed from 0/2 to 0/2. Simultaneous wins total 0/2.

| Program | Previous / C | Revised / C | Speedup % [95%] | Revised joint 95% |
|---|---:|---:|---:|---:|
| interference-9x31 | 3.251× [3.198, 3.472] loss | 3.251× [3.198, 3.472] loss | shared | [3.008, 3.513] loss |
| interference-27x39 | 2.524× [2.468, 2.566] loss | 1.844× [1.791, 1.885] loss | +36.9 [+33.9, +39.7] | [1.768, 1.924] loss |

### Complete call

The geometric mean changed from 2.271× to 1.918× (+18.4%). Individual wins changed from 0/2 to 0/2. Simultaneous wins total 0/2.

| Program | Previous / C | Revised / C | Speedup % [95%] | Revised joint 95% |
|---|---:|---:|---:|---:|
| interference-9x31 | 3.179× [3.038, 4.319] loss | 3.179× [3.038, 4.319] loss | shared | [2.406, 4.200] loss |
| interference-27x39 | 1.622× [1.206, 1.724] loss | 1.157× [0.865, 1.227] | +40.2 [+37.2, +43.6] | [0.799, 1.675] |
