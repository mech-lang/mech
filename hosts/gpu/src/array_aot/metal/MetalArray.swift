// Resident executor for Mech-generated Metal kernels. The compiler owns MSL,
// buffer dependencies and launch geometry. Only scheduled writes need storage.
import Foundation
import Metal

struct ArrayFailure: Error, CustomStringConvertible {
    let description: String
    init(_ message: String) { description = message }
}

private struct Plan: Decodable {
    struct Port: Decodable {
        let name, element: String
        let shape: [Int]
    }
    struct Layout: Decodable {
        let inputs: [Port]
        let output_shape: [Int]
        let output_bytes: Int
        let element: String
    }
    struct Node: Decodable {
        let op: String
        let args, shape: [Int]
    }
    struct Kernel: Decodable {
        let name: String
        let inputs: [Int]
        let output, groups, threads: Int
        let bounds_groups: Int?
    }
    struct Schedule: Decodable {
        let kind, source: String
        let kernels: [Kernel]
    }
    let profile: String
    let count, result: Int
    let nodes: [Node]
    let layout: Layout
    let schedule: Schedule
}

private func byteCount(_ dims: [Int], external: Bool = true) throws -> Int {
    guard dims.count == 2, dims.allSatisfy({ (1...1_048_576).contains($0) }),
          !external || dims[0] * dims[1] <= 16_777_216
    else { throw ArrayFailure("invalid matrix size") }
    return dims[0] * dims[1] * MemoryLayout<Float>.stride
}

final class MetalArray {
    private struct Dispatch {
        let pipeline: MTLComputePipelineState
        let buffers: [MTLBuffer]
        let groups, threads: MTLSize
    }

    private let dispatches: [Dispatch]

    // The stream reduction uses XOR 1 and 8 to combine four lanes per row.
    // Check the device's actual 8×8 matrix layout once before any timed calls.
    private static func checkLayout(device: MTLDevice, library: MTLLibrary) throws {
        guard let function = library.makeFunction(name: "layout_check") else {
            throw ArrayFailure("missing SIMD matrix layout check")
        }
        let pipeline = try device.makeComputePipelineState(function: function)
        let labels = (0..<64).map { Float($0) }
        let bytes = labels.count * MemoryLayout<Float>.stride
        guard pipeline.threadExecutionWidth == 32, pipeline.maxTotalThreadsPerThreadgroup >= 32,
              let src = device.makeBuffer(bytes: labels, length: bytes, options: .storageModeShared),
              let dst = device.makeBuffer(length: bytes, options: .storageModeShared),
              let queue = device.makeCommandQueue(), let command = queue.makeCommandBuffer(),
              let encoder = command.makeComputeCommandEncoder()
        else { throw ArrayFailure("cannot prepare SIMD matrix layout check") }

        let cells = dst.contents().initializeMemory(as: Float.self, repeating: .nan, count: 64)
        encoder.setComputePipelineState(pipeline)
        encoder.setBuffer(src, offset: 0, index: 0)
        encoder.setBuffer(dst, offset: 0, index: 1)
        encoder.dispatchThreadgroups(MTLSize(width: 1, height: 1, depth: 1),
                                    threadsPerThreadgroup: MTLSize(width: 32, height: 1, depth: 1))
        encoder.endEncoding()
        command.commit()
        command.waitUntilCompleted()
        if let error = command.error { throw error }
        guard command.status == .completed else {
            throw ArrayFailure("SIMD matrix layout check did not complete")
        }

        let indices = withExtendedLifetime(dst) { Array(UnsafeBufferPointer(start: cells, count: 64)) }
        guard Set(indices) == Set(labels) else {
            throw ArrayFailure("SIMD matrix lanes did not cover all 64 elements")
        }
        for lane in 0..<32 {
            let row = Int(indices[2 * lane]) / 8
            for mask in [0, 1, 8, 9] {
                let i = 2 * (lane ^ mask)
                guard Int(indices[i]) / 8 == row, Int(indices[i + 1]) / 8 == row else {
                    throw ArrayFailure("SIMD matrix lanes do not share the expected row")
                }
            }
        }
    }

    init(device: MTLDevice, directory: URL, inputs: [String: MTLBuffer],
         scalars: [String: UInt64], output: MTLBuffer) throws {
        let data = try Data(contentsOf: directory.appendingPathComponent("plan.json"))
        let plan = try JSONDecoder().decode(Plan.self, from: data)
        let ports = plan.layout.inputs
        let dims = plan.layout.output_shape
        guard plan.profile == "metal", ports.indices.contains(plan.count),
              ports[plan.count].element == "u64", ports[plan.count].shape.isEmpty,
              plan.layout.element == "f32", output.device.registryID == device.registryID,
              try byteCount(dims) == output.length, output.length == plan.layout.output_bytes,
              scalars[ports[plan.count].name] == UInt64(dims[0]),
              plan.nodes.indices.contains(plan.result), plan.nodes[plan.result].shape == dims,
              plan.nodes[plan.result].op != "input", plan.schedule.kernels.last?.output == plan.result
        else { throw ArrayFailure("wrong plan, row count or result buffer") }

        var registers = [Int: MTLBuffer]()
        for (reg, node) in plan.nodes.enumerated() {
            if node.op == "input" {
                guard let index = node.args.first, node.args.count == 1, ports.indices.contains(index),
                      ports[index].shape == node.shape, ports[index].element == "f32",
                      let buffer = inputs[ports[index].name], buffer !== output,
                      buffer.device.registryID == device.registryID,
                      try byteCount(node.shape) == buffer.length
                else { throw ArrayFailure("wrong input matrix") }
                registers[reg] = buffer
            } else {
                guard node.args.allSatisfy((0..<reg).contains) else {
                    throw ArrayFailure("invalid tensor register")
                }
                // Even a multi-gigabyte logical tensor can be fully virtual.
                _ = try byteCount(node.shape, external: false)
            }
        }

        // Follow physical dependencies only. Fused-away graph nodes do not
        // need storage, and dead dispatches must not consume the scratch budget.
        var live: Set<Int> = [plan.result]
        for kernel in plan.schedule.kernels.reversed() {
            guard live.remove(kernel.output) != nil else {
                throw ArrayFailure("unused kernel output")
            }
            live.formUnion(kernel.inputs)
        }
        guard live.allSatisfy({ registers[$0] != nil }) else {
            throw ArrayFailure("missing kernel input")
        }

        let stream = plan.schedule.kind == "stream"
        guard !stream || device.supportsFamily(.apple7) else {
            throw ArrayFailure("stream kernels need Apple family 7 SIMD matrices")
        }
        let options = MTLCompileOptions()
        // This schedule explicitly opts into fast math. Older Metal SDKs
        // expose the same choice through the Boolean compile option.
        #if compiler(>=6.0)
        if #available(macOS 15.0, *) {
            options.mathMode = .fast
        } else {
            options.fastMathEnabled = true
        }
        #else
        options.fastMathEnabled = true
        #endif
        let library = try device.makeLibrary(source: plan.schedule.source, options: options)
        if stream { try Self.checkLayout(device: device, library: library) }
        var scratchLeft = 512 * 1024 * 1024
        var steps = [Dispatch]()
        for kernel in plan.schedule.kernels {
            guard plan.nodes.indices.contains(kernel.output), registers[kernel.output] == nil,
                  kernel.inputs.count < 31, kernel.threads > 0, kernel.groups > 0,
                  kernel.groups <= Int(UInt32.max) / kernel.threads
            else { throw ArrayFailure("invalid kernel \(kernel.name)") }

            func launch(_ function: MTLFunction, _ args: [MTLBuffer], _ groups: Int) throws {
                let pipeline = try device.makeComputePipelineState(function: function)
                guard kernel.threads <= pipeline.maxTotalThreadsPerThreadgroup,
                      kernel.threads <= device.maxThreadsPerThreadgroup.width,
                      pipeline.staticThreadgroupMemoryLength <= device.maxThreadgroupMemoryLength,
                      !stream || (pipeline.threadExecutionWidth == 32 && kernel.threads % 32 == 0)
                else { throw ArrayFailure("unsupported launch geometry for \(kernel.name)") }
                steps.append(Dispatch(pipeline: pipeline, buffers: args,
                    groups: MTLSize(width: groups, height: 1, depth: 1),
                    threads: MTLSize(width: kernel.threads, height: 1, depth: 1)))
            }
            var buffers = try kernel.inputs.map { reg -> MTLBuffer in
                guard let buffer = registers[reg] else {
                    throw ArrayFailure("unavailable input register \(reg) for \(kernel.name)")
                }
                return buffer
            }
            let destination: MTLBuffer
            if kernel.output == plan.result {
                destination = output
            } else {
                let bytes = try byteCount(plan.nodes[kernel.output].shape, external: false)
                guard bytes <= scratchLeft, bytes <= device.maxBufferLength,
                      let scratch = device.makeBuffer(length: bytes, options: .storageModePrivate)
                else { throw ArrayFailure("cannot allocate kernel output within 512 MiB scratch budget") }
                scratchLeft -= bytes
                destination = scratch
            }
            registers[kernel.output] = destination
            buffers.append(destination)
            if let groups = kernel.bounds_groups {
                // Check the actual resident inputs again on every submission.
                // The serial encoder orders the preflight before both versions.
                // Exactly one version performs any array reads or writes.
                guard stream, buffers.count == 4,
                      groups == ((buffers[0].length + buffers[1].length) / 16
                                 + kernel.threads - 1) / kernel.threads,
                      let test = library.makeFunction(name: "input_bounds")
                else { throw ArrayFailure("invalid input bounds dispatch") }
                try launch(test, Array(buffers.prefix(2)), groups)
                for checked in [true, false] {
                    var flag = checked
                    let constants = MTLFunctionConstantValues()
                    constants.setConstantValue(&flag, type: .bool, index: 0)
                    let variant = try library.makeFunction(name: kernel.name, constantValues: constants)
                    try launch(variant, buffers, kernel.groups)
                }
            } else {
                guard let function = library.makeFunction(name: kernel.name)
                else { throw ArrayFailure("missing function \(kernel.name)") }
                try launch(function, buffers, kernel.groups)
            }
        }
        dispatches = steps
    }

    // A failure is per submission, even on concurrent buffers that use the same program.
    // The caller must validate completion before publishing any output.
    func encodeChecked(_ cb: MTLCommandBuffer) throws -> () throws -> Void {
        guard let fault = cb.device.makeBuffer(length: 8, options: .storageModeShared) else {
            throw ArrayFailure("cannot allocate numerical status")
        }
        fault.contents().initializeMemory(as: UInt32.self, repeating: 0, count: 2)
        guard let encoder = cb.makeComputeCommandEncoder(dispatchType: .serial) else {
            throw ArrayFailure("cannot create Metal compute encoder")
        }
        for step in dispatches {
            encoder.setComputePipelineState(step.pipeline)
            for (index, buffer) in step.buffers.enumerated() {
                encoder.setBuffer(buffer, offset: 0, index: index)
            }
            encoder.setBuffer(fault, offset: 0, index: step.buffers.count)
            encoder.dispatchThreadgroups(step.groups, threadsPerThreadgroup: step.threads)
        }
        encoder.endEncoding()
        return {
            guard cb.status == .completed, fault.contents().load(as: UInt32.self) == 0 else {
                throw ArrayFailure("incomplete or nonfinite Metal array result")
            }
        }
    }
}
