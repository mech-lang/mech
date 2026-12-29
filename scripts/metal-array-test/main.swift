// Small independent host for test-metal-array.py. The supplied matrices are
// row-major. No expression, dimension or input name is inferred in the host.
import Foundation
import Metal

enum TestFailure: Error {
    case unavailable, allocation, countAccepted, incomplete
}

func check(_ directory: URL, _ rows: UInt64, _ cells: Int) throws {
    guard let device = MTLCreateSystemDefaultDevice(), let queue = device.makeCommandQueue()
    else { throw TestFailure.unavailable }
    let data = try Data(contentsOf: directory.appendingPathComponent("inputs.json"))
    let values = try JSONDecoder().decode([String: [Float]].self, from: data)
    let inputs = try values.mapValues { floats -> MTLBuffer in
        try floats.withUnsafeBytes { bytes in
            guard let buffer = device.makeBuffer(bytes: bytes.baseAddress!, length: bytes.count,
                                                 options: .storageModeShared)
            else { throw TestFailure.allocation }
            return buffer
        }
    }
    let length = cells * MemoryLayout<Float>.stride
    guard let output = device.makeBuffer(length: length, options: .storageModeShared)
    else { throw TestFailure.allocation }
    output.contents().initializeMemory(as: Float.self, repeating: .nan, count: cells)
    func prepare(_ count: UInt64) throws -> MetalArray {
        try MetalArray(device: device, directory: directory, inputs: inputs,
                       scalars: ["rows": count], output: output)
    }
    let program = try prepare(rows)
    guard (try? prepare(rows - 1)) == nil else { throw TestFailure.countAccepted }
    guard let command = queue.makeCommandBuffer() else { throw TestFailure.unavailable }
    let validate = try program.encodeChecked(command)
    command.commit()
    command.waitUntilCompleted()
    if let error = command.error { throw error }
    guard command.status == .completed else { throw TestFailure.incomplete }
    try validate()
    try Data(bytes: output.contents(), count: length)
        .write(to: directory.appendingPathComponent("result.bin"))
}

let args = CommandLine.arguments
do {
    try check(URL(fileURLWithPath: args[1]), UInt64(args[2])!, Int(args[3])!)
} catch {
    FileHandle.standardError.write(Data("\(error)\n".utf8))
    exit(1)
}
