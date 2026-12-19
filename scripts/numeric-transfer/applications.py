"""Post-freeze applications. No benchmark transcription or source rewriting."""
import random


def matrix(values, width=1):
    return {"shape":[len(values)//width, width], "values":list(values)}


def observations(rng, n):
    return [rng.randrange(-31,32)/128.0 for _ in range(n)]


def interference(rng, m, n):
    # Repeatedly attenuate one sensor-space mode in each time sample.
    # All samples are active. No triangular stores, normalization or pivot.
    steps = 9
    channel = observations(rng,m)
    frames = observations(rng,m*n)
    t, w = f"[f64]:{m},{n}", f"[f64]:{m},1"
    mech = f"""+> stats
#Reject(samples<{t}>, coupling<{w}>, rounds<u64>) => <{t}>
  | :Cancel(frame<{t}>, pass<u64>)
  | :Filtered(frame<{t}>).
#Reject(samples, coupling, rounds) -> :Cancel(samples, 1u64)
  :Cancel(frame, pass)
    | pass <= rounds -> {{
        combined := [stats/sum/column([frame[s,t] * coupling[s] | s <- 1u64..={m}u64])[1u64] | t <- 1u64..={n}u64]
        clean := [[frame[s,t] - coupling[s] * combined[t] | s <- 1u64..={m}u64]' | t <- 1u64..={n}u64]
      }} -> :Cancel(clean, pass + 1u64)
    | * -> :Filtered(frame)
  :Filtered(frame) => frame.
#Reject(measurements<{t}>, pattern<{w}>, steps<u64>)
"""
    inputs = dict(measurements=matrix(frames,n),pattern=matrix(channel),steps={"u64":steps})
    for _ in range(steps):
        for j in range(n):
            projection = 0.0
            for i,wgt in enumerate(channel):
                projection += frames[i*n+j]*wgt
            for i,wgt in enumerate(channel):
                frames[i*n+j] -= wgt*projection
    c = f"""#include <stddef.h>
#include <string.h>
enum {{ M = {m}, N = {n} }};
void compute(const double *const *input, size_t rounds, double *out, double *scratch) {{
    const double *coupling = input[1];
    memcpy(out,input[0],M*N*sizeof(double));
    for (size_t p=0;p<rounds;p++) {{
        double combined[N] = {{0}};
        for (size_t i=0;i<M;i++)
            for (size_t j=0;j<N;j++) combined[j] += out[i*N+j]*coupling[i];
        for (size_t i=0;i<M;i++)
            for (size_t j=0;j<N;j++) out[i*N+j] -= coupling[i]*combined[j];
    }}
}}
"""
    return dict(name=f"interference-{m}x{n}",family="reduction",marker="column_reduction",
                mech=mech,c=c,inputs=inputs,expected=frames,shapes=[[m,n]],scratch=0)


def filter_bank(rng,n):
    # Damped directional filtering with reversed taps on the return pass.
    steps = 21
    signal, reverse = observations(rng,n), observations(rng,n)
    inputs = dict(samples=matrix(signal),pad=matrix(reverse),steps={"u64":steps})
    t = f"[f64]:{n},1"
    mech = f"""#Damp(trace<{t}>, buffer<{t}>, width<u64>, cycles<u64>) => <{t}>
  | :Lead(line<{t}>, aux<{t}>, left<u64>)
  | :Lag(line<{t}>, aux<{t}>, left<u64>)
  | :Read(line<{t}>).
#Damp(trace, buffer, width, cycles) -> :Lead(trace, buffer, cycles)
  :Lead(line, aux, left)
    | left > 0u64 -> {{
        a := [((i == width || i == 1u64)? | true => aux[i] | false => 0.625 * line[i] + (0.125 * line[i + 1u64] - 0.0625 * line[i - 1u64])) | i <- 1u64..={n}u64]'
      }} -> :Lag(line, a, left)
    | * -> :Read(line)
  :Lag(line, aux, left) -> {{
        b := [((i == width || i == 1u64)? | true => line[i] | false => 0.625 * aux[i] + (0.125 * aux[i - 1u64] - 0.0625 * aux[i + 1u64])) | i <- 1u64..={n}u64]'
      }} -> :Lead(b, aux, left - 1u64)
  :Read(line) => line.
#Damp(samples<{t}>, pad<{t}>, {n}u64, steps<u64>)
"""
    for _ in range(steps):
        for src,dst,d in ((signal,reverse,1),(reverse,signal,-1)):
            for i in range(1,n-1):
                dst[i] = 0.625*src[i] + (0.125*src[i+d] - 0.0625*src[i-d])
    c = f"""#include <stddef.h>
#include <string.h>
enum {{ N = {n} }};
void compute(const double *const *input, size_t cycles, double *out, double *temp) {{
    memcpy(out,input[0],N*sizeof(double));
    temp[0] = input[1][0];
    temp[N-1] = input[1][N-1];
    for (size_t p=0;p<cycles;p++) {{
        for (size_t i=1;i+1<N;i++)
            temp[i] = 0.625*out[i] + (0.125*out[i+1] - 0.0625*out[i-1]);
        for (size_t i=1;i+1<N;i++)
            out[i] = 0.625*temp[i] + (0.125*temp[i-1] - 0.0625*temp[i+1]);
    }}
}}
"""
    return dict(name=f"directional-filter-{n}",family="stencil",marker="stencil_seeds",
                mech=mech,c=c,inputs=inputs,expected=signal,shapes=[[n,1]],scratch=n)


def routing(rng,m,h,n):
    # Lowest direct or two-leg cost between disjoint sets of endpoints.
    # The rectangular cost tables do not depend on the output, even partially.
    def costs(count):
        return [rng.randrange(1,251)/16.0 for _ in range(count)]
    direct,first,last = costs(m*n),costs(m*h),costs(h*n)
    inputs = dict(direct=matrix(direct,n),tohub=matrix(first,h),fromhub=matrix(last,n),
                  steps={"u64":h+1})
    t, a, b = f"[f64]:{m},{n}", f"[f64]:{m},{h}", f"[f64]:{h},{n}"
    mech = f"""cheaper(x<f64>, y<f64>) => <f64> := (y < x? | true => y | false => x).
#Via(fares<{t}>, first<{a}>, last<{b}>, end<u64>) => <{t}>
  | :Pair(prices<{t}>, i<u64>, j<u64>)
  | :Hub(prices<{t}>, i<u64>, j<u64>, k<u64>, cost<f64>)
  | :Ready(prices<{t}>).
#Via(fares, first, last, end) -> :Pair(fares, 1u64, 1u64)
  :Pair(prices, i, j)
    | i > {m}u64 -> :Ready(prices)
    | j > {n}u64 -> :Pair(prices, i + 1u64, 1u64)
    | * -> :Hub(prices, i, j, 1u64, prices[i,j])
  :Hub(prices, i, j, k, cost)
    | k < end -> :Hub(prices, i, j, k + 1u64, cheaper(cost, first[i,k] + last[k,j]))
    | * -> {{
        ~result := prices
        result[i,j] = cost
      }} -> :Pair(result, i, j + 1u64)
  :Ready(prices) => prices.
#Via(direct<{t}>, tohub<{a}>, fromhub<{b}>, steps<u64>)
"""
    expected = [min([direct[i*n+j]]+[first[i*h+k]+last[k*n+j] for k in range(h)])
                for i in range(m) for j in range(n)]
    c = f"""#include <stddef.h>
enum {{ M = {m}, H = {h}, N = {n} }};
void compute(const double *const *input, size_t end, double *out, double *scratch) {{
    for (size_t i=0;i<M;i++) for (size_t j=0;j<N;j++) {{
        double price = input[0][i*N+j];
        for (size_t k=0;k+1<end;k++) {{
            double via = input[1][i*H+k] + input[2][k*N+j];
            if (via < price) price = via;
        }}
        out[i*N+j] = price;
    }}
}}
"""
    return dict(name=f"routing-{m}x{h}x{n}",family="selection",marker="ordered_conditional_folds",
                mech=mech,c=c,inputs=inputs,expected=expected,shapes=[[m,n]],scratch=0)


def cases():
    rng = random.Random(192637)
    for m,n in [(9,31),(27,39)]:
        yield interference(rng,m,n)
    for n in (71,193):
        yield filter_bank(rng,n)
    for m,h,n in [(9,19,11),(21,37,16)]:
        yield routing(rng,m,h,n)
