# MachSuite timings for Mech `679bb88a76`

The optimization set covers ten kernels at small, stock, and large sizes. The frozen holdout covers nine stock cases.

Both timing boundaries compare fresh samples of `7a97401cda` and `679bb88a76` against strict Clang 23.1.4 C on Apple M3. Each case and boundary has 48 matched blocks. Speedup uses the previous Mech runtime divided by the new runtime, minus one. ✓ marks an upper 95% confidence bound below 1×.

| Set | Complete call Mech/C | Speedup | Parity | Compiled entry Mech/C | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Optimization | 1.220× → 1.216× | +0.3% | 8/30 | 1.290× → 1.282× | +0.6% | 7/30 |
| Frozen holdout | 3.114× → 3.139× | -0.8% | 1/9 | 3.125× → 3.132× | -0.2% | 1/9 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.216× → 2.266× | -2.2% | 2.882× → 2.892× | -0.3% |
| Stencil 2D, stock | 1.976× → 1.976× | 0.0% | 2.496× → 2.437× | +2.4% |
| SpMV CRS, stock | 1.983× → 1.958× | +1.3% | 1.264× → 1.236× | +2.3% |
| MD Grid, small | 1.740× → 1.716× | +1.4% | 1.708× → 1.906× | -10.4% |
| SpMV CRS, small | 1.588× → 1.589× | 0.0% | 1.554× → 1.537× | +1.1% |
| SpMV ELLPACK, small | 1.618× → 1.578× | +2.5% | 1.856× → 1.750× | +6.1% |
| MD Grid, stock | 1.503× → 1.545× | -2.7% | 1.423× → 1.439× | -1.1% |
| Radix Sort, small | 1.477× → 1.475× | +0.1% | 1.456× → 1.454× | +0.1% |
| Needleman–Wunsch, small | 1.578× → 1.467× | +7.5% | 1.736× → 1.733× | +0.2% |
| MD KNN, small | 1.472× → 1.431× | +2.9% | 1.239× → 1.239× | 0.0% |
| MD Grid, large | 1.426× → 1.423× | +0.2% | 1.405× → 1.399× | +0.4% |
| Backprop, large | 1.349× → 1.353× | -0.3% | 1.046× → 1.046× | 0.0% |
| Stencil 3D, large | 1.318× → 1.324× | -0.4% | 1.306× → 1.303× | +0.2% |
| Stencil 2D, large | 1.316× → 1.304× | +0.9% | 1.529× → 1.527× | +0.1% |
| Radix Sort, large | 1.294× → 1.302× | -0.6% | 1.335× → 1.330× | +0.4% |
| SpMV ELLPACK, large | 1.303× → 1.276× | +2.1% | 1.530× → 1.429× | +7.1% |
| Radix Sort, stock | 1.176× → 1.171× | +0.4% | 1.232× → 1.226× | +0.5% |
| Stencil 2D, small | 1.159× → 1.158× | 0.0% | 2.306× → 2.279× | +1.2% |
| Merge Sort, small | 1.169× → 1.146× | +2.1% | 1.098× → 1.068× | +2.8% |
| SpMV CRS, large | 1.107× → 1.135× | -2.5% | 1.510× → 1.449× | +4.2% |
| Backprop, small | 1.109× → 1.107× | +0.2% | 1.373× → 1.379× | -0.5% |
| Backprop, stock | 1.052× → 1.052× | +0.1% | 1.054× → 1.055× | -0.1% |
| MD KNN, stock | 0.889× → 0.920× ✓ | -3.3% | 0.949× → 0.966× ✓ | -1.8% |
| Stencil 3D, small | 0.891× → 0.862× ✓ | +3.4% | 1.145× → 1.197× | -4.4% |
| MD KNN, large | 0.812× → 0.843× ✓ | -3.7% | 0.790× → 0.735× ✓ | +7.5% |
| Merge Sort, stock | 0.833× → 0.825× ✓ | +1.0% | 0.798× → 0.801× ✓ | -0.4% |
| Needleman–Wunsch, stock | 0.784× → 0.794× ✓ | -1.2% | 0.876× → 0.878× ✓ | -0.2% |
| Merge Sort, large | 0.778× → 0.779× ✓ | -0.2% | 0.773× → 0.770× ✓ | +0.3% |
| Stencil 3D, stock | 0.746× → 0.737× ✓ | +1.3% | 0.697× → 0.679× ✓ | +2.7% |
| Needleman–Wunsch, large | 0.692× → 0.693× ✓ | -0.1% | 0.788× → 0.791× ✓ | -0.4% |

## Frozen holdout cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| FFT | 9.422× → 9.429× | -0.1% | 9.128× → 9.101× | +0.3% |
| Viterbi | 8.180× → 8.206× | -0.3% | 8.427× → 8.410× | +0.2% |
| AES | 7.603× → 7.728× | -1.6% | 8.878× → 8.939× | -0.7% |
| FFT Transpose | 6.468× → 6.420× | +0.7% | 6.219× → 6.337× | -1.9% |
| BFS Queue | 2.720× → 2.835× | -4.0% | 2.701× → 2.711× | -0.3% |
| GEMM Blocked | 2.425× → 2.427× | -0.1% | 2.306× → 2.319× | -0.5% |
| BFS Bulk | 2.323× → 2.367× | -1.8% | 2.286× → 2.256× | +1.4% |
| KMP | 1.754× → 1.754× | 0.0% | 1.769× → 1.768× | 0.0% |
| GEMM Cubic | 0.270× → 0.270× ✓ | -0.1% | 0.266× → 0.267× ✓ | -0.4% |

## Compiler evidence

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



e

s

t

i

m

a

t

e

s



t

h

e



d

e

c

l

a

r

e

d



i

n

p

u

t



a

n

d



r

e

s

u

l

t



f

o

o

t

p

r

i

n

t



f

o

r



a

n



a

d

m

i

t

t

e

d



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



c

y

c

l

e

.



O

n



m

a

c

O

S



A

A

r

c

h

6

4



i

t



a

p

p

l

i

e

s



t

h

e



w

i

d

e

r



e

i

g

h

t

-

k

e

y



s

c

h

e

d

u

l

e



a

b

o

v

e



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



1

2

8



K

i

B



t

h

r

e

s

h

o

l

d

.



T

h

e



t

h

r

e

e



M

D



K

N

N



f

o

o

t

p

r

i

n

t

s



a

r

e



1

6

,

7

2

0

,



4

5

,

0

5

6



a

n

d



1

4

0

,

9

7

6



b

y

t

e

s

.



T

h

e



l

a

r

g

e



O

b

j

e

c

t



e

q

u

a

l

s



t

h

e



f

i

r

s

t



w

i

d

e

r



t

r

i

a

l



b

y

t

e

-

f

o

r

-

b

y

t

e

.



T

h

e



s

m

a

l

l



a

n

d



s

t

o

c

k



O

b

j

e

c

t

s

,



t

h

e



o

t

h

e

r



2

7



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



O

b

j

e

c

t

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



m

a

t

c

h



t

h

e



p

u

b

l

i

s

h

e

d



c

o

m

p

a

r

a

t

o

r

.







I

n



t

h

e



f

r

e

s

h



p

r

i

m

a

r

y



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



l

a

r

g

e



c

o

m

p

i

l

e

d



e

n

t

r

y



i

m

p

r

o

v

e

d



f

r

o

m



0

.

7

9

0

×



t

o



0

.

7

3

5

×



C



(

+

7

.

5

%

,



p

a

i

r

e

d



9

5

%



i

n

t

e

r

v

a

l



+

3

.

4

%



t

o



+

9

.

2

%

)

.



T

h

i

s



c

o

r

r

o

b

o

r

a

t

e

s



t

h

e



f

i

r

s

t



t

r

i

a

l

'

s



+

5

.

8

%



p

r

i

m

a

r

y



i

m

p

r

o

v

e

m

e

n

t

.



T

h

e



t

w

o



a

l

t

e

r

n

a

t

e



c

o

m

p

i

l

e

d

-

e

n

t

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

s



i

n

c

l

u

d

e



z

e

r

o

.



L

a

r

g

e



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



m

o

v

e

d



f

r

o

m



0

.

8

1

2

×



t

o



0

.

8

4

3

×



C



(

−

3

.

7

%

,



p

a

i

r

e

d



i

n

t

e

r

v

a

l



−

7

.

2

%



t

o



+

0

.

2

%

)

.



B

o

t

h



l

a

r

g

e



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



a

n

d



b

o

t

h



s

t

o

c

k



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



s

t

i

l

l



c

l

e

a

r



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

.



T

h

e



l

a

r

g

e



c

o

m

p

l

e

t

e

-

c

a

l

l



t

r

a

d

e

o

f

f



r

e

m

a

i

n

s



o

p

e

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



o

p

e

n

i

n

g



t

h

e



h

o

l

d

o

u

t



r

u

n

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



t

e

s

t

s

,



8

,

9

8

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



n

u

m

e

r

i

c



a

n

d



f

i

r

s

t

-

e

r

r

o

r



c

h

e

c

k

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



T

h

e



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



s

u

i

t

e



c

o

v

e

r

s



b

e

l

o

w

-

t

h

r

e

s

h

o

l

d



c

a

s

e

s



a

n

d



a



s

e

c

o

n

d



l

a

r

g

e



w

o

r

k

i

n

g



s

e

t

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



o

u

t

p

u

t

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



s

t

r

i

c

t



C



r

e

f

e

r

e

n

c

e

.



S

y

n

t

h

e

t

i

c



a

n

d



b

e

n

c

h

m

a

r

k



s

o

u

r

c

e



f

i

l

e

s



a

r

e



o

u

t

s

i

d

e



t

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



c

h

a

n

g

e

.


[Compiler draft PR](https://github.com/mech-lang/mech/pull/1020)

## Reached gather loop

Each SIMD lane retains its ordered sum for an independent row. The wider loop checks all eight keys in one group and feeds four terms per row in order. The previous loop processed two terms per row. Numeric and publication behavior stays exact, including replay from the first row of a pair on any missed key check.

| Size | Instructions per eight interactions | Stack accesses | Key-check branches |
| --- | ---: | ---: | ---: |
| Large | 152 → 146 | 6 → 5 | 2 → 1 |

The emitted group retains the same ordered arithmetic, index validation, key reads, and output stores. The counts exclude row setup and the cold retry. Loop bytes were checked in both measured executables.

## Fixed placement diagnostics

Each measurement uses the same 48 matched blocks at its chosen addresses. The two alternate placements identify sensitivity apart from the primary links.

| Size | Boundary | Primary speedup and 95% interval | 0x2e00 | 0x2e80 |
| --- | --- | ---: | ---: | ---: |
| Large | Complete call | -3.7% (-7.2% to +0.2%) | +7.9% (+3.0% to +12.0%) | -1.4% (-4.1% to +1.2%) |
| Large | Compiled entry | +7.5% (+3.4% to +9.2%) | -0.9% (-2.3% to +1.5%) | +0.3% (-1.1% to +3.2%) |
