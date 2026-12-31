// Synchronous qualification bridge for compact programs. Only a trusted
// compiler-generated call may supply the grid pointers and kernel string.
import Foundation
import Metal

private enum GridError: Error { case device, bindings }

// The caller retains every borrowed matrix until completion. Only private
// destinations can be written before a successful return.
private final class GridDevice {
    let device: MTLDevice
    let queue: MTLCommandQueue
    struct Page {
        let buffer: MTLBuffer
        let thread: ObjectIdentifier
    }
    var pages = [UInt: Page]()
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
        FileHandle.standardError.write(Data("metal-pipeline \(device.name)\n".utf8))
        cache[source] = compiled
        return compiled
    }
    // Only whole pages entirely inside a validated span can be lent to
    // the device. The compact caller keeps them live until we join.
    func borrow(_ p: UnsafeMutableRawPointer, _ bytes: Int) -> (MTLBuffer, Int)? {
        let ptr = UInt(bitPattern: p)
        for (base,page) in pages where ptr >= base && ptr-base < UInt(page.buffer.length) {
            let buffer = page.buffer
            let offset = Int(ptr-base)
            guard bytes <= buffer.length-offset else { return nil }
            return (buffer,offset)
        }
        let page = Int(getpagesize())
        guard device.hasUnifiedMemory, bytes % page == 0,
              Int(bitPattern: p) % page == 0 else { return nil }
        return device.makeBuffer(bytesNoCopy: p, length: bytes, options: .storageModeShared, deallocator: nil).map { ($0,0) }
    }

    func run(_ source: String, _ table: UnsafePointer<UInt64>, _ words: Int,
             _ n: Int, _ output: UnsafeMutableRawPointer) throws -> UInt64 {
        let tags = UnsafeBufferPointer(start: table, count: words)
        let update = tags.contains(5)
        guard let tag = update ? 2 : tags.first(where: { $0 != 0 }), (1...4).contains(tag),
              tags.allSatisfy({ $0 == 0 || $0 == tag || $0 == 5 }),
              tag == 1 || n % 2 == 0 else { throw GridError.bindings }
        let kernel = try pipeline(source)
        let bytes = n*n*n*8
        let inputBytes = tag == 4 ? bytes/8 : bytes
        let outputBytes = tag == 3 ? bytes/8 : bytes
        guard bytes <= device.maxBufferLength else { throw GridError.device }
        // The destination of a generated Metal call is always private.
        // On failure, Cranelift drops it before returning to the caller.
        let direct = tag == 1 ? nil : borrow(output, outputBytes)
        guard let out = direct?.0 ?? device.makeBuffer(length: outputBytes, options: .storageModeShared),
              let fault = device.makeBuffer(length: 4, options: .storageModeShared),
              let command = queue.makeCommandBuffer(),
              let encoder = command.makeComputeCommandEncoder() else { throw GridError.device }
        if update && direct == nil {
            out.contents().copyMemory(from: output, byteCount: outputBytes)
        }
        fault.contents().storeBytes(of: UInt32(0), as: UInt32.self)
        encoder.setComputePipelineState(kernel)
        // While small levels execute, large live buffers can lose residency
        // between synchronous submissions. Declare the caller's retained
        // pages on each transfer-mode encoder while the working set fits.
        // This is only a residency hint. No new shader bindings or reads.
        // The destination has its own writable binding, including subviews.
        if tag != 1 && !pages.isEmpty && device.currentAllocatedSize <= device.recommendedMaxWorkingSetSize {
            let thread = ObjectIdentifier(Thread.current)
            for page in pages.values where page.thread == thread && page.buffer !== out {
                encoder.useResource(page.buffer, usage: .read)
            }
        }
        encoder.setBuffer(out, offset: direct?.1 ?? 0, index: 0)
        encoder.setBuffer(fault, offset: 0, index: 1)
        var side = UInt32(n)
        encoder.setBytes(&side, length: 4, index: 2)
        let values = table.advanced(by: words)
        var constants = [UInt64](repeating: 0, count: words)
        var index = 4
        for i in 0..<words {
            if table[i] == 0 { constants[i] = values[i]; continue }
            if table[i] == 5 {
                guard values[i] == UInt(bitPattern: output) else { throw GridError.bindings }
                continue
            }
            guard index < 31, let p = UnsafeMutableRawPointer(bitPattern: UInt(values[i]))
            else { throw GridError.bindings }
            let loan = tag == 1 ? nil : borrow(p, inputBytes)
            guard let input = loan?.0 ?? device.makeBuffer(bytes:p, length:inputBytes, options:.storageModeShared)
            else { throw GridError.device }
            encoder.setBuffer(input, offset: loan?.1 ?? 0, index: index)
            index += 1
        }
        constants.withUnsafeBytes { encoder.setBytes($0.baseAddress!, length: $0.count, index: 3) }
        let width = kernel.threadExecutionWidth
        let size = tag >= 3 ? n/2 : n
        let depth = tag == 2 ? (n+15)/16 : size
        encoder.dispatchThreads(MTLSize(width:size,height:size,depth:depth),
                                threadsPerThreadgroup:MTLSize(width:width,height:1,depth:1))
        encoder.endEncoding()
        command.commit()
        command.waitUntilCompleted()
        guard command.status == .completed else { throw GridError.device }
        let elapsed = command.gpuEndTime - command.gpuStartTime
        FileHandle.standardError.write(Data("metal-grid \(n) \(elapsed)\n".utf8))
        if tag != 1 {
            FileHandle.standardError.write(Data("metal-domain \(n) \(update ? 5 : tag)\n".utf8))
        }
        let flags = fault.contents().load(as: UInt32.self)
        if flags & 1 != 0 { return 1 }
        if direct == nil { output.copyMemory(from: out.contents(), byteCount: outputBytes) }
        // Slabs also report whether every exponent was below 1023+32.
        return tag == 2 && flags == 0 ? 3 : 0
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

// A compact heap can opt into shared allocations. The dictionary holds
// only live backing spans and releases them with the owning heap.
@_cdecl("mech_metal_grid_allocate")
public func gridAllocate(_ bytes: UInt) -> UnsafeMutableRawPointer? {
    lock.lock()
    defer { lock.unlock() }
    guard let gpu, gpu.device.hasUnifiedMemory, bytes > 0, bytes <= UInt(gpu.device.maxBufferLength),
          let buffer = gpu.device.makeBuffer(length: Int(bytes), options: .storageModeShared)
    else { return nil }
    let p = buffer.contents()
    gpu.pages[UInt(bitPattern:p)] = GridDevice.Page(buffer: buffer, thread: ObjectIdentifier(Thread.current))
    return p
}

@_cdecl("mech_metal_grid_release")
public func gridRelease(_ p: UnsafeMutableRawPointer) {
    lock.lock()
    defer { lock.unlock() }
    gpu?.pages.removeValue(forKey: UInt(bitPattern:p))
}
