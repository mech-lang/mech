// Qualification host. The Mech compiler supplies the operations and the
// layout of a full, row-major input frame. No host arithmetic on FP values.
import Foundation
import Metal

struct StreamPlan: Decodable {
    struct Layout: Decodable {
        let input_bytes, output_bytes: Int
        let output_shape: [Int]
        let element, schedule: String
    }
    let layout: Layout
    let source: String
    let count_offset, turns_offset: Int
}

enum StreamError: Error { case invalidPlan, invalidFrame, device, arithmetic }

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
        guard CommandLine.arguments.count == 2 else { throw StreamError.invalidPlan }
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
        guard let device = MTLCreateSystemDefaultDevice(), let queue = device.makeCommandQueue(),
              let frame = data.withUnsafeBytes({ bytes in
                  device.makeBuffer(bytes: bytes.baseAddress!, length: data.count, options: .storageModeShared)
              }),
              let a = device.makeBuffer(length: 2*layout.output_bytes, options:.storageModeShared),
              let b = device.makeBuffer(length: 2*layout.output_bytes, options:.storageModeShared),
              let fault = device.makeBuffer(length:4, options:.storageModeShared)
        else { throw StreamError.device }
        fault.contents().storeBytes(of: UInt32(0), as: UInt32.self)
        let library = try device.makeLibrary(source: plan.source, options: nil)
        func pipeline(_ name: String) throws -> MTLComputePipelineState {
            guard let fn = library.makeFunction(name: name) else { throw StreamError.invalidPlan }
            return try device.makeComputePipelineState(function: fn)
        }
        let initialize = try pipeline("initialize")
        let advance = try pipeline("advance")
        func enqueue(_ command: MTLCommandBuffer, _ fn: MTLComputePipelineState,
                     _ buffers: [MTLBuffer], _ length: Int) throws {
            guard let encoder = command.makeComputeCommandEncoder() else { throw StreamError.device }
            encoder.setComputePipelineState(fn)
            for (i, buffer) in buffers.enumerated() { encoder.setBuffer(buffer, offset: 0, index: i) }
            encoder.dispatchThreads(MTLSize(width:length,height:1,depth:1),
                                    threadsPerThreadgroup:MTLSize(width:fn.threadExecutionWidth,height:1,depth:1))
            encoder.endEncoding()
        }
        var current = a, next = b
        var completed: UInt64 = 0
        var seconds = 0.0
        // Bound per-submission work. Each dispatch reads a completed snapshot.
        repeat {
            guard let command = queue.makeCommandBuffer() else { throw StreamError.device }
            if completed == 0 { try enqueue(command, initialize, [frame,current,fault], layout.output_bytes/8) }
            let batch = min(steps-completed, UInt64(max(1, min(64, 1000000/(n*n)))))
            for _ in 0..<batch {
                try enqueue(command, advance, [frame,current,next,fault], n)
                swap(&current, &next)
            }
            command.commit()
            command.waitUntilCompleted()
            guard command.status == .completed else { throw StreamError.device }
            guard fault.contents().load(as: UInt32.self) == 0 else { throw StreamError.arithmetic }
            seconds += command.gpuEndTime-command.gpuStartTime
            completed += batch
        } while completed < steps
        FileHandle.standardError.write(Data("\(device.name) GPU seconds \(seconds)\n".utf8))
        FileHandle.standardOutput.write(Data(bytes: current.contents(), count: layout.output_bytes))
    }
}
