# MachSuite timings for Mech `7a97401cda`

The optimization set covers ten kernels at small, stock, and large sizes. The frozen holdout covers nine stock cases.

Both timing boundaries compare fresh samples of `884206a66c` and `7a97401cda` against strict Clang 23.1.4 C on Apple M3. Each case and boundary has 48 matched blocks. Speedup uses the previous Mech runtime divided by the new runtime, minus one. ✓ marks an upper 95% confidence bound below 1×.

| Set | Complete call Mech/C | Speedup | Parity | Compiled entry Mech/C | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Optimization | 1.214× → 1.194× | +1.6% | 8/30 | 1.271× → 1.267× | +0.3% | 7/30 |
| Frozen holdout | 3.151× → 3.147× | +0.1% | 1/9 | 3.166× → 3.140× | +0.8% | 1/9 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.025× → 2.627× | -22.9% | 2.817× → 2.826× | -0.3% |
| Stencil 2D, stock | 1.914× → 1.908× | +0.3% | 2.425× → 2.375× | +2.1% |
| SpMV CRS, stock | 2.009× → 1.891× | +6.2% | 1.214× → 1.262× | -3.8% |
| MD Grid, small | 1.724× → 1.657× | +4.0% | 1.802× → 1.687× | +6.8% |
| SpMV ELLPACK, small | 1.666× → 1.652× | +0.9% | 1.673× → 1.783× | -6.1% |
| SpMV CRS, small | 1.530× → 1.545× | -1.0% | 1.596× → 1.577× | +1.2% |
| Needleman–Wunsch, small | 1.495× → 1.544× | -3.2% | 1.708× → 1.699× | +0.5% |
| Radix Sort, small | 1.460× → 1.463× | -0.2% | 1.422× → 1.444× | -1.5% |
| MD KNN, small | 1.486× → 1.436× | +3.5% | 1.318× → 1.182× | +11.5% |
| MD Grid, large | 1.277× → 1.355× | -5.7% | 1.324× → 1.329× | -0.4% |
| Stencil 3D, large | 1.332× → 1.342× | -0.8% | 1.295× → 1.312× | -1.4% |
| MD Grid, stock | 1.319× → 1.312× | +0.5% | 1.249× → 1.306× | -4.4% |
| Radix Sort, large | 1.291× → 1.288× | +0.3% | 1.323× → 1.321× | +0.1% |
| Stencil 2D, large | 1.285× → 1.284× | +0.1% | 1.504× → 1.525× | -1.4% |
| SpMV ELLPACK, large | 1.366× → 1.235× | +10.6% | 1.397× → 1.470× | -4.9% |
| Radix Sort, stock | 1.202× → 1.204× | -0.1% | 1.220× → 1.225× | -0.4% |
| Merge Sort, small | 1.158× → 1.164× | -0.5% | 1.072× → 1.045× | +2.6% |
| Backprop, small | 1.097× → 1.107× | -0.9% | 1.099× → 1.206× | -8.9% |
| Stencil 2D, small | 1.078× → 1.098× | -1.8% | 2.472× → 2.472× | 0.0% |
| SpMV CRS, large | 1.121× → 1.097× | +2.2% | 1.364× → 1.421× | -4.0% |
| Backprop, large | 1.331× → 1.056× | +26.0% | 1.043× → 1.045× | -0.2% |
| Backprop, stock | 1.050× → 1.049× | +0.2% | 1.056× → 1.057× | 0.0% |
| MD KNN, stock | 1.015× → 0.940× ✓ | +8.0% | 1.045× → 0.960× ✓ | +8.9% |
| Merge Sort, stock | 0.821× → 0.835× ✓ | -1.7% | 0.811× → 0.810× ✓ | +0.2% |
| Stencil 3D, small | 0.909× → 0.811× ✓ | +12.2% | 1.184× → 1.145× | +3.5% |
| MD KNN, large | 0.955× → 0.803× ✓ | +18.8% | 0.861× → 0.773× ✓ | +11.3% |
| Needleman–Wunsch, stock | 0.791× → 0.788× ✓ | +0.4% | 0.893× → 0.891× ✓ | +0.2% |
| Merge Sort, large | 0.778× → 0.776× ✓ | +0.2% | 0.769× → 0.769× ✓ | -0.1% |
| Stencil 3D, stock | 0.738× → 0.728× ✓ | +1.3% | 0.682× → 0.683× ✓ | -0.2% |
| Needleman–Wunsch, large | 0.697× → 0.690× ✓ | +1.0% | 0.802× → 0.801× ✓ | 0.0% |

## Frozen holdout cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| FFT | 9.258× → 9.356× | -1.0% | 9.189× → 9.182× | +0.1% |
| Viterbi | 8.441× → 8.385× | +0.7% | 8.376× → 8.449× | -0.9% |
| AES | 8.522× → 8.245× | +3.4% | 10.533× → 10.456× | +0.7% |
| FFT Transpose | 6.409× → 6.431× | -0.4% | 6.357× → 6.296× | +1.0% |
| BFS Queue | 2.801× → 2.844× | -1.5% | 2.599× → 2.589× | +0.4% |
| GEMM Blocked | 2.385× → 2.400× | -0.6% | 2.263× → 2.251× | +0.5% |
| BFS Bulk | 2.298× → 2.351× | -2.2% | 2.297× → 2.234× | +2.8% |
| KMP | 1.730× → 1.695× | +2.1% | 1.757× → 1.719× | +2.2% |
| GEMM Cubic | 0.270× → 0.268× ✓ | +0.7% | 0.261× → 0.260× ✓ | +0.4% |

## Compiler evidence

T

h

e



p

r

i

v

a

t

e



g

a

t

h

e

r



l

o

o

p



u

s

e

s



o

n

e



S

I

M

D



l

a

n

e



p

e

r



i

n

d

e

p

e

n

d

e

n

t



o

u

t

p

u

t



r

o

w

.



I

t



p

r

o

v

e

s



b

o

t

h



r

o

w

s



a

n

d



t

h

e



o

u

t

p

u

t



s

p

a

n

s



b

e

f

o

r

e



t

a

k

i

n

g



t

h

i

s



r

o

u

t

e

.



E

a

c

h



g

r

o

u

p

e

d



i

t

e

r

a

t

i

o

n



c

h

e

c

k

s



f

o

u

r



k

e

y

s



b

e

f

o

r

e



l

o

a

d

i

n

g



i

n

d

i

r

e

c

t



c

e

l

l

s



a

n

d



u

p

d

a

t

e

s



e

a

c

h



a

c

c

u

m

u

l

a

t

o

r



o

n

e



t

e

r

m



a

t



a



t

i

m

e

.



B

o

t

h



r

o

w

s



p

u

b

l

i

s

h



o

n

l

y



a

f

t

e

r



t

h

e

i

r



t

e

r

m

s



s

u

c

c

e

e

d

.



A



f

a

i

l

e

d



c

h

e

c

k



r

e

s

u

m

e

s



f

r

o

m



t

h

e



f

i

r

s

t



r

o

w



o

f



t

h

e



p

a

i

r



w

i

t

h



i

t

s



o

r

i

g

i

n

a

l



s

e

e

d

s

.



T

h

e



c

o

m

p

i

l

e

r



k

e

e

p

s



t

h

e



e

x

i

s

t

i

n

g



p

a

t

h



f

o

r



a

n



u

n

p

a

i

r

e

d



r

o

w

.







F

i

v

e



o

f



t

h

e



s

i

x



p

r

i

m

a

r

y



M

D



K

N

N



c

o

m

p

a

r

i

s

o

n

s



i

m

p

r

o

v

e

d



w

i

t

h



p

o

s

i

t

i

v

e



9

5

%



s

p

e

e

d

u

p



i

n

t

e

r

v

a

l

s

.



S

t

o

c

k



c

l

e

a

r

s



t

h

e



p

r

i

m

a

r

y



C

-

p

a

r

i

t

y



t

h

r

e

s

h

o

l

d



a

t



b

o

t

h



b

o

u

n

d

a

r

i

e

s

.



B

o

t

h



f

i

x

e

d



a

l

t

e

r

n

a

t

e



p

l

a

c

e

m

e

n

t

s



c

o

n

f

i

r

m



t

h

e



s

t

o

c

k



a

n

d



l

a

r

g

e



g

a

i

n

s

.



T

h

e



s

t

o

c

k



e

n

t

r

y



u

p

p

e

r



M

e

c

h

/

C



b

o

u

n

d



i

s



1

.

0

0

9

×



a

t



0

x

2

e

8

0



a

n

d



r

e

m

a

i

n

s



a



m

a

r

g

i

n



t

o



i

m

p

r

o

v

e

.



S

m

a

l

l



c

o

m

p

l

e

t

e



c

a

l

l

s



r

e

m

a

i

n



a

b

o

v

e



C



a

n

d



t

h

e

i

r



p

r

i

m

a

r

y



s

p

e

e

d

u

p



i

n

t

e

r

v

a

l



i

n

c

l

u

d

e

s



z

e

r

o

.



A

l

l



2

7



o

t

h

e

r



o

p

t

i

m

i

z

a

t

i

o

n



e

x

e

c

u

t

a

b

l

e

s



a

n

d



a

l

l



n

i

n

e



h

o

l

d

o

u

t

s



a

r

e



b

y

t

e

-

i

d

e

n

t

i

c

a

l



w

i

t

h

i

n



t

h

e



c

o

m

p

a

r

i

s

o

n

.



S

e

l

e

c

t

i

o

n



w

a

s



f

r

o

z

e

n



b

e

f

o

r

e



h

o

l

d

o

u

t



q

u

a

l

i

f

i

c

a

t

i

o

n



a

n

d



t

i

m

i

n

g

.







A

l

l



6

2

8



f

o

c

u

s

e

d



c

o

m

p

i

l

e

r



t

e

s

t

s

,



4

,

8

2

0



i

n

d

e

p

e

n

d

e

n

t



c

h

e

c

k

e

d

-

f

o

l

d



c

o

m

p

a

r

i

s

o

n

s



a

n

d



3

3

6



l

i

n

k

e

d



r

e

c

o

v

e

r

y



c

h

e

c

k

s



p

a

s

s

e

d

.



A

l

l



3

9



o

r

i

g

i

n

a

l



a

n

d



d

e

c

o

d

e

d



c

a

s

e

s



m

a

t

c

h

e

d



t

h

e



C



o

u

t

p

u

t



d

i

g

e

s

t

s

.



T

h

e



e

v

i

d

e

n

c

e



i

n

c

l

u

d

e

s



e

x

a

c

t



n

u

m

e

r

i

c



l

o

o

p



b

y

t

e

s



f

r

o

m



l

i

n

k

e

d



w

o

r

k

e

r

s



a

n

d



i

n

d

e

p

e

n

d

e

n

t



p

r

o

f

i

l

e

s



a

t



t

w

o



s

a

m

p

l

e



p

e

r

i

o

d

s

.



S

a

m

p

l

i

n

g



u

s

e

d



s

e

p

a

r

a

t

e



d

i

a

g

n

o

s

t

i

c



l

i

n

k

s

.


[Compiler draft PR](https://github.com/mech-lang/mech/pull/1020)

## Reached gather loop

Each SIMD lane accumulates a separate output row in source order. One row-pair iteration checks four keys and computes two terms per row. If a key fails, the checked source path restarts from the first row of the pair. Output ranges are admitted and disjoint. Both rows publish after every term succeeds.

| Size | Instructions per four interactions | Reduction shuffles and lane extracts | Stack reloads per four interactions |
| --- | ---: | ---: | ---: |
| Small | 86 → 76 | 6 → 0 | 3 → 3 |
| Stock | 86 → 76 | 6 → 0 | 3 → 3 |
| Large | 86 → 76 | 6 → 0 | 3 → 3 |

Clang emits 28 scalar instructions per interaction in its inner loop. The Mech counts exclude the cold retry code and row setup. Mech still loads the same number of keys and gathered values and performs the same arithmetic. The paired loop replaces six scalar output stores for two rows with three vector stores. Object and loop bytes were verified against both measured executables.

## Fixed placement diagnostics

Each measurement uses the same 48 matched blocks at its chosen addresses. The two alternate placements identify sensitivity apart from the primary links.

| Size | Boundary | Primary speedup and 95% interval | 0x2e00 | 0x2e80 |
| --- | --- | ---: | ---: | ---: |
| Small | Complete call | +3.5% (-2.8% to +9.9%) | +3.7% (-1.3% to +10.6%) | +11.7% (+3.8% to +18.0%) |
| Small | Compiled entry | +11.5% (+6.2% to +17.3%) | +10.4% (+4.9% to +15.2%) | +4.7% (-1.1% to +12.1%) |
| Stock | Complete call | +8.0% (+2.5% to +12.1%) | +10.4% (+5.4% to +15.9%) | +11.9% (+8.3% to +16.3%) |
| Stock | Compiled entry | +8.9% (+4.9% to +13.2%) | +10.5% (+8.3% to +15.0%) | +15.6% (+10.0% to +19.3%) |
| Large | Complete call | +18.8% (+15.2% to +22.8%) | +10.5% (+4.4% to +17.0%) | +12.4% (+5.2% to +14.5%) |
| Large | Compiled entry | +11.3% (+8.8% to +14.3%) | +13.6% (+11.3% to +15.4%) | +16.8% (+14.4% to +19.1%) |
