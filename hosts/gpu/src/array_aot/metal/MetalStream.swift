// Qualification host. The Mech compiler supplies the operations and the
// layout of a full, row-major input frame. No host arithmetic on FP values.
import Foundation
import Metal

struct StreamPlan: Decodable {
    struct Layout: Decodable {
        let input_bytes, output_bytes, scratch_bytes: Int
        let output_shape: [Int]
        let element, schedule: String
    }
    let layout: Layout
    let source: String
    let count_offset, turns_offset, pair_block: Int
}

enum StreamError: Error { case invalidPlan, invalidFrame, device, arithmetic, retry }

@main
struct Stream {
    static func main() {
        do {
            try run()
        } catch {
            FileHandle.standardError.write(Data("Mech stream failed \(error)\n".utf8))
            exit(1)
        }
    }

    static func run() throws {
        guard (2...3).contains(CommandLine.arguments.count) else { throw StreamError.invalidPlan }
        let path = URL(fileURLWithPath: CommandLine.arguments[1])
        let plan = try JSONDecoder().decode(StreamPlan.self, from: Data(contentsOf: path))
        let layout = plan.layout
        guard layout.schedule == "metal-ordered-stream", layout.element == "f64",
              layout.output_shape.count == 2,
              (1...1048576).contains(layout.output_shape[0]),
              (1...8).contains(layout.output_shape[1]),
              layout.output_bytes == layout.output_shape.reduce(8,*),
              layout.input_bytes >= 24,
              [plan.count_offset, plan.turns_offset].allSatisfy({
                  (0...(layout.input_bytes-8)).contains($0) && $0 % 8 == 0
              }) else { throw StreamError.invalidPlan }
        let data = FileHandle.standardInput.readDataToEndOfFile()
        guard data.count == layout.input_bytes else { throw StreamError.invalidFrame }
        let n = layout.output_shape[0]
        func word(_ i: Int) -> UInt64 {
            data.withUnsafeBytes { $0.loadUnaligned(fromByteOffset: i, as: UInt64.self) }
        }
        guard word(plan.count_offset) == n else { throw StreamError.invalidFrame }
        let steps = word(plan.turns_offset)
        let w = layout.output_shape[1], block = plan.pair_block
        guard steps <= 1_000_000_000_000_000 / UInt64(n*n*w) else { throw StreamError.invalidFrame }
        guard [0,16,32,64,128,256].contains(block) else { throw StreamError.invalidPlan }
        let blocks = block == 0 ? 0 : (n + block - 1) / block
        let scratch = ((blocks + 1) / 2) * block * block * 8 * w
        guard scratch <= 128 << 20, layout.scratch_bytes == 4*layout.output_bytes + 4 + scratch
        else { throw StreamError.invalidPlan }
        guard let device = MTLCreateSystemDefaultDevice(), let queue = device.makeCommandQueue(),
              let frame = data.withUnsafeBytes({ bytes in
                  device.makeBuffer(bytes: bytes.baseAddress!, length: data.count, options: .storageModeShared)
              }),
              let a = device.makeBuffer(length: 2*layout.output_bytes, options:.storageModeShared),
              let b = device.makeBuffer(length: 2*layout.output_bytes, options:.storageModeShared),
              let fault = device.makeBuffer(length:4, options:.storageModeShared)
        else { throw StreamError.device }
        let library = try device.makeLibrary(source: plan.source, options: nil)
        func pipeline(_ name: String) throws -> MTLComputePipelineState {
            guard let fn = library.makeFunction(name: name) else { throw StreamError.invalidPlan }
            return try device.makeComputePipelineState(function: fn)
        }
        let initialize = try pipeline("initialize")
        let advance = try pipeline("advance")
        let interact = block > 0 ? try pipeline("interact") : nil
        let accumulate = block > 0 ? try pipeline("accumulate") : nil
        let publish = block > 0 ? try pipeline("publish") : nil
        let values = scratch > 0 ? device.makeBuffer(length: scratch, options: .storageModePrivate) : nil

        // Limit the number of pair visits per command, even if a single
        // timestep needs many dispatches. Adjacent dispatches are serial.
        let budget = 1 << 24
        var command: MTLCommandBuffer?
        var encoder: MTLComputeCommandEncoder?
        var work = 0, calls = 0, submissions = 0
        var seconds = 0.0
        func flush() throws {
            guard let cb = command else { return }
            encoder?.endEncoding()
            encoder = nil
            command = nil
            work = 0
            calls = 0
            cb.commit()
            cb.waitUntilCompleted()
            guard cb.status == .completed else { throw StreamError.device }
            seconds += cb.gpuEndTime - cb.gpuStartTime
            submissions += 1
            let status = fault.contents().load(as: UInt32.self)
            if status & 2 != 0 { throw StreamError.retry }
            if status != 0 { throw StreamError.arithmetic }
        }
        func enqueue(_ fn: MTLComputePipelineState, _ buffers: [MTLBuffer], _ count: Int,
                     _ cost: Int = 0, _ bounds: SIMD2<UInt32>? = nil) throws {
            if work + cost > budget || calls >= 512 { try flush() }
            if command == nil {
                autoreleasepool {
                    command = queue.makeCommandBuffer()
                    encoder = command?.makeComputeCommandEncoder(dispatchType: .serial)
                }
            }
            guard let enc = encoder else { throw StreamError.device }
            enc.setComputePipelineState(fn)
            for (i, buffer) in buffers.enumerated() { enc.setBuffer(buffer, offset: 0, index: i) }
            if var range = bounds {
                enc.setBytes(&range, length: 8, index: buffers.count)
            }
            enc.dispatchThreads(MTLSize(width: count, height: 1, depth: 1),
                                threadsPerThreadgroup: MTLSize(width: fn.threadExecutionWidth, height: 1, depth: 1))
            calls += 1
            work += cost
        }

        func simulate(_ paired: Bool) throws -> MTLBuffer {
            var current = a, next = b
            fault.contents().storeBytes(of: UInt32(0), as: UInt32.self)
            try enqueue(initialize, [frame, current, fault], n*w)
            for _ in 0..<steps {
                if paired, let terms = values, let map = interact, let fold = accumulate, let end = publish {
                    for s in 0..<(2*blocks-1) {
                        // Each tile computes (p,q) and its transpose. Wave
                        // s contains exactly the pairs with p+q == s.
                        let first = max(0, s+1-blocks)
                        let count = (s/2-first+1)*block*block
                        let wave = SIMD2(UInt32(first),UInt32(s))
                        try enqueue(map, [frame,current,terms,fault], count, count, wave)
                        try enqueue(fold, [terms,next], (s-2*first+1)*block*w, 0, wave)
                    }
                    try enqueue(end, [frame,current,next,fault], n)
                } else {
                    // Carry each ordered partial sum in the unpublished
                    // output buffer. Only the final stripe runs the update.
                    for start in stride(from: 0, to: n, by: budget/n) {
                        let stop = min(start + budget/n, n)
                        try enqueue(advance, [frame,current,next,fault], n, (stop-start)*n,
                                    SIMD2(UInt32(start),UInt32(stop)))
                    }
                }
                swap(&current, &next)
            }
            try flush()
            return current
        }
        var paired = values != nil
        let start = DispatchTime.now().uptimeNanoseconds
        let result: MTLBuffer
        do {
            result = try simulate(paired)
        } catch StreamError.retry {
            // A runtime premise failed. No output from the speculative
            // attempt has escaped. Restart with the original input frame.
            paired = false
            result = try simulate(false)
        }
        let elapsed = Double(DispatchTime.now().uptimeNanoseconds - start) * 1e-9
        if CommandLine.arguments.count == 3 {
            let report: [String: Any] = ["device": device.name, "gpu_seconds": seconds,
                "seconds": elapsed, "paired": paired, "submissions": submissions]
            let dest = URL(fileURLWithPath: CommandLine.arguments[2])
            try JSONSerialization.data(withJSONObject: report, options: [.sortedKeys]).write(to: dest)
        }
        FileHandle.standardError.write(Data("\(device.name) GPU seconds \(seconds)\n".utf8))
        FileHandle.standardOutput.write(Data(bytes: result.contents(), count: layout.output_bytes))
    }
}
