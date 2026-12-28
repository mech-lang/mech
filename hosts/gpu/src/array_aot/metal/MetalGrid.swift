// Synchronous qualification bridge for compact programs. Only a trusted
// compiler-generated call may supply the grid pointers and kernel string.
import Foundation
import Metal

private enum GridError: Error { case device, bindings }

// The caller retains every borrowed matrix until completion. Copying the
// inputs and staging the result avoids alignment assumptions and keeps
// failed calls from publishing any partial write.
private final class GridDevice {
    let device: MTLDevice
    let queue: MTLCommandQueue
    var cache = [String: MTLComputePipelineState]()
    init?() {
        guard let d = MTLCreateSystemDefaultDevice(), let q = d.makeCommandQueue() else { return nil }
        device = d
        queue = q
    }
    func pipeline(_ source: String) throws -> MTLComputePipelineState {
        if let saved = cache[source] { return saved }
        let library = try device.makeLibrary(source: source, options: nil)
        guard let fn = library.makeFunction(name: "grid64") else { throw GridError.device }
        let compiled = try device.makeComputePipelineState(function: fn)
        cache[source] = compiled
        return compiled
    }
    func run(_ source: String, _ table: UnsafePointer<UInt64>, _ words: Int,
             _ n: Int, _ output: UnsafeMutableRawPointer) throws -> UInt64 {
        let kernel = try pipeline(source)
        let bytes = n*n*n*8
        guard bytes <= device.maxBufferLength,
              let out = device.makeBuffer(length: bytes, options: .storageModeShared),
              let fault = device.makeBuffer(length: 4, options: .storageModeShared),
              let command = queue.makeCommandBuffer(),
              let encoder = command.makeComputeCommandEncoder() else { throw GridError.device }
        fault.contents().storeBytes(of: UInt32(0), as: UInt32.self)
        encoder.setComputePipelineState(kernel)
        encoder.setBuffer(out, offset: 0, index: 0)
        encoder.setBuffer(fault, offset: 0, index: 1)
        var side = UInt32(n)
        encoder.setBytes(&side, length: 4, index: 2)
        let values = table.advanced(by: words)
        var constants = [UInt64](repeating: 0, count: words)
        var index = 4
        for i in 0..<words {
            if table[i] == 0 { constants[i] = values[i]; continue }
            guard table[i] == 1, index < 31, let p = UnsafeRawPointer(bitPattern: UInt(values[i])),
                  let input = device.makeBuffer(bytes:p, length:bytes, options:.storageModeShared)
            else { throw GridError.bindings }
            encoder.setBuffer(input, offset: 0, index: index)
            index += 1
        }
        constants.withUnsafeBytes { encoder.setBytes($0.baseAddress!, length: $0.count, index: 3) }
        let width = kernel.threadExecutionWidth
        encoder.dispatchThreads(MTLSize(width:n,height:n,depth:n),
                                threadsPerThreadgroup:MTLSize(width:width,height:1,depth:1))
        encoder.endEncoding()
        command.commit()
        command.waitUntilCompleted()
        guard command.status == .completed else { throw GridError.device }
        let elapsed = command.gpuEndTime - command.gpuStartTime
        FileHandle.standardError.write(Data("metal-grid \(n) \(elapsed)\n".utf8))
        if fault.contents().load(as: UInt32.self) != 0 { return 1 }
        output.copyMemory(from: out.contents(), byteCount: bytes)
        return 0
    }
}

private let lock = NSLock()
private let gpu = GridDevice()

@_cdecl("mech_metal_grid64")
public func grid64(_ source: UnsafePointer<CChar>, _ table: UnsafePointer<UInt64>,
                   _ words: UInt64, _ side: UInt64, _ output: UnsafeMutableRawPointer) -> UInt64 {
    lock.lock()
    defer { lock.unlock() }
    guard (1...256).contains(words), (4...1024).contains(side), let gpu else { return 2 }
    do {
        return try autoreleasepool {
            try gpu.run(String(cString: source), table, Int(words), Int(side), output)
        }
    } catch {
        FileHandle.standardError.write(Data("Metal grid failed \(error)\n".utf8))
        return 2
    }
}
