// Run directly on a Metal device. Supply the path to binary64.metal.
import Foundation
import Metal

let device = MTLCreateSystemDefaultDevice()!
let source = try String(contentsOfFile: CommandLine.arguments[1], encoding: .utf8) + """
kernel void operations(const device ulong2 *input [[buffer(0)]],
                       device ulong *output [[buffer(1)]], uint i [[thread_position_in_grid]]) {
    ulong a=input[i].x, b=input[i].y;
    output[5*i]=add64(a,b);
    output[5*i+1]=sub64(a,b);
    output[5*i+2]=mul64(a,b);
    output[5*i+3]=div64(a,b);
    output[5*i+4]=sqrt64(a);
}
"""
let library = try device.makeLibrary(source: source, options: nil)
let pipeline = try device.makeComputePipelineState(function: library.makeFunction(name:"operations")!)
let edges: [Double] = [0, -0.0, .leastNonzeroMagnitude, .leastNormalMagnitude,
    .leastNormalMagnitude.nextDown, 1, 1.nextDown, 1.nextUp, 2, 3, 0x1p-53,
    0x1p-54, 0x1p-1020, .greatestFiniteMagnitude, .infinity, .nan]
let values = edges + edges.map { -$0 }
var pairs = values.flatMap { a in values.map { b in SIMD2(a.bitPattern,b.bitPattern) } }
var seed: UInt64 = 821
func next() -> UInt64 {
    seed = seed &* 6364136223846793005 &+ 1442695040888963407
    return seed
}
for _ in 0..<65536 { pairs.append(SIMD2(next(), next())) }
// Consecutive values on both sides of every exponent transition.
// Exercise cancellation, half-ULP alignment, the quotient carry,
// exact squares and the transition between subnormal and normal.
for field in 1...2046 {
    let power = Double(bitPattern: UInt64(field) << 52)
    let half = power.ulp / 2
    for x in [power.nextDown, power, power.nextUp] {
        for y in [-power, -x.nextDown, half, -half, half.nextUp,
                  1.nextUp, 1.nextDown, 2, 2.nextUp, power] {
            pairs.append(SIMD2(x.bitPattern, y.bitPattern))
        }
    }
}
let input = device.makeBuffer(bytes: pairs, length: 16*pairs.count, options: .storageModeShared)!
let output = device.makeBuffer(length: 40*pairs.count, options: .storageModeShared)!
let queue = device.makeCommandQueue()!
let command = queue.makeCommandBuffer()!
let encoder = command.makeComputeCommandEncoder()!
encoder.setComputePipelineState(pipeline)
encoder.setBuffer(input, offset:0, index:0)
encoder.setBuffer(output, offset:0, index:1)
encoder.dispatchThreads(MTLSize(width:pairs.count,height:1,depth:1),
                        threadsPerThreadgroup:MTLSize(width:32,height:1,depth:1))
encoder.endEncoding()
command.commit()
command.waitUntilCompleted()
precondition(command.status == .completed)
let results = output.contents().bindMemory(to: UInt64.self, capacity: 5*pairs.count)
var errors = 0
for (i, pair) in pairs.enumerated() {
    let a = Double(bitPattern: pair.x), b = Double(bitPattern: pair.y)
    for (op, v) in [a+b,a-b,a*b,a/b,a.squareRoot()].enumerated() {
        let got = Double(bitPattern: results[5*i+op])
        if a.isFinite && (op == 4 || b.isFinite) && v.isFinite {
            if got.bitPattern == v.bitPattern { continue }
        } else if !got.isFinite { continue }
        if errors < 8 { print(i, op, a, b, v, got) }
        errors += 1
    }
}
print(device.name, pairs.count * 5, "results,", errors, "mismatches")
if errors > 0 { exit(1) }
