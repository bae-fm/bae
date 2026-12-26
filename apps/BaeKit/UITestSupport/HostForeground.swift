import BaeKit
import Darwin
import Foundation
import OSLog

/// One connection from the hosted test bundle to its runner. The runner
/// shares the Mac's foreground lock with other launches. The sandboxed
/// iPhone app needs no access to the Mac's files. A crash of the app sends the
/// runner its signal and stack over the connection (`sendCrash`).
@MainActor
public final class HostForeground {
    private struct Failure: Error, CustomStringConvertible {
        let description: String
        init(_ reason: String) {
            description =
                "The hosted test could not reserve the foreground. " + reason
        }
    }

    private let connection: FileHandle?

    /// Register before XCTest can start cases, including after a relaunch.
    /// A setup failure ends the host before it acknowledges registration, once
    /// the host has logged the reason and sent it to the runner, which prints it.
    public init(address: String?, prepare: () throws -> Void = {}) {
        // Get the runner's permission before setting up the test display.
        do {
            connection = try address.map(Self.connect)
            do {
                if let connection {
                    try Self.sendCrashes(to: connection.fileDescriptor)
                }
                try prepare()
            }
            catch { Self.endHost(error, telling: connection) }
            if let connection {
                try Self.register(connection)
            }
        }
        catch {
            Self.endHost(error)
        }
    }

    /// The runner can distinguish bundle completion from a lost process.
    public func finish() {
        guard let connection else { return }
        do {
            try Self.exchange(connection, request: "E", reply: "E")
        }
        catch {
            Self.endHost(error)
        }
    }

    /// Logs `error` before it sends it to `runner`, so the log has the reason
    /// even when the runner has closed the connection.
    private static func endHost(
        _ error: Error,
        telling runner: FileHandle? = nil
    ) -> Never {
        let log = Logger.bae("hosted-tests")
        log.error(
            "The host could not continue the foreground session. \(error)"
        )
        do { try runner?.write(contentsOf: Data("X\(error)\n".utf8)) }
        catch {
            log.error(
                "The host could not send the runner that reason. \(error)"
            )
        }
        BaeLogger.flushLaunchLog()
        exit(EXIT_FAILURE)
    }

    /// The hosted runner runs cases sequentially in this process.
    public func acquire() async throws {
        try Task.checkCancellation()
        if let connection {
            try await Self.exchangeOffMainActor(
                connection,
                request: "A",
                reply: "F"
            )
        }
        if Task.isCancelled {
            try await release()
            throw CancellationError()
        }
    }

    public func release() async throws {
        if let connection {
            try await Self.exchangeOffMainActor(
                connection,
                request: "D",
                reply: "D"
            )
        }
    }

    private nonisolated static func exchangeOffMainActor(
        _ file: FileHandle,
        request: Unicode.Scalar,
        reply: Unicode.Scalar
    ) async throws {
        // The other app may still have a test in progress. Keep the
        // blocking read off the main actor and Swift's cooperative pool.
        try await withCheckedThrowingContinuation { continuation in
            DispatchQueue.global()
                .async {
                    continuation.resume(
                        with: Result {
                            try exchange(file, request: request, reply: reply)
                        }
                    )
                }
        }
    }

    private nonisolated static func exchange(
        _ file: FileHandle,
        request: Unicode.Scalar,
        reply: Unicode.Scalar
    ) throws {
        try file.write(contentsOf: Data([UInt8(ascii: request)]))
        try expect(reply, from: file)
    }

    /// Sends the runner this process's id, which it samples when the run
    /// passes a time limit.
    private static func register(_ file: FileHandle) throws {
        try file.write(contentsOf: Data("P\(getpid())\n".utf8))
        try expect("R", from: file)
    }

    private nonisolated static func expect(
        _ reply: Unicode.Scalar,
        from file: FileHandle
    ) throws {
        guard try file.read(upToCount: 1) == Data([UInt8(ascii: reply)]) else {
            throw Failure("The runner did not acknowledge the request.")
        }
    }

    private static func connect(_ address: String) throws -> FileHandle {
        let parts = address.split(separator: ":")
        guard parts.count == 2, let port = UInt16(parts[0]) else {
            throw Failure("The runner supplied an invalid address.")
        }
        var remote = sockaddr_in()
        remote.sin_len = UInt8(MemoryLayout<sockaddr_in>.size)
        remote.sin_family = sa_family_t(AF_INET)
        remote.sin_port = port.bigEndian
        remote.sin_addr.s_addr = INADDR_LOOPBACK.bigEndian
        let fd = socket(AF_INET, SOCK_STREAM, 0)
        guard fd >= 0 else { throw posixError() }
        // The connection stays open for as long as the process runs, since the
        // crash handler writes to it.
        let connection = FileHandle(fileDescriptor: fd, closeOnDealloc: false)
        var enabled: Int32 = 1
        guard
            setsockopt(
                fd,
                SOL_SOCKET,
                SO_NOSIGPIPE,
                &enabled,
                socklen_t(MemoryLayout.size(ofValue: enabled))
            ) == 0
        else {
            throw posixError()
        }
        let length = socklen_t(remote.sin_len)
        let result = withUnsafePointer(to: &remote) {
            $0.withMemoryRebound(to: sockaddr.self, capacity: 1) {
                Darwin.connect(fd, $0, length)
            }
        }
        guard result == 0 else { throw posixError() }
        try connection.write(contentsOf: Data((parts[1] + "\n").utf8))
        try expect("L", from: connection)
        return connection
    }

    /// Has a crash of the app send the runner its signal and stack over
    /// `socket` (`sendCrash`).
    private static func sendCrashes(to socket: Int32) throws {
        // The handler may take no lock, so everything it reads is initialized
        // here: Swift takes one to initialize a static property.
        CrashBuffers.socket.initialize(to: socket)
        CrashBuffers.line.initialize(repeating: 0, count: CrashBuffers.lineSize)
        CrashBuffers.frames.initialize(
            repeating: nil,
            count: CrashBuffers.frameLimit
        )
        // The handler runs on its own stack, since the main thread's may be
        // what overflowed.
        var stack = stack_t()
        stack.ss_size = Int(SIGSTKSZ)
        stack.ss_sp = UnsafeMutableRawPointer.allocate(
            byteCount: stack.ss_size,
            alignment: 16
        )
        guard sigaltstack(&stack, nil) == 0 else { throw posixError() }
        var action = sigaction()
        action.__sigaction_u.__sa_sigaction = sendCrash
        action.sa_flags = SA_SIGINFO | SA_ONSTACK
        sigemptyset(&action.sa_mask)
        for number in [SIGTRAP, SIGSEGV, SIGBUS, SIGILL, SIGABRT, SIGFPE] {
            guard sigaction(number, &action, nil) == 0 else {
                throw posixError()
            }
        }
    }

    private static func posixError() -> NSError {
        NSError(domain: NSPOSIXErrorDomain, code: Int(errno))
    }
}

/// What the crash handler writes with, allocated before the handler is
/// installed, since the handler may allocate nothing.
private enum CrashBuffers {
    nonisolated(unsafe) static let socket =
        UnsafeMutablePointer<Int32>.allocate(capacity: 1)
    /// `C`, the signal's number in two digits and a line end.
    static let lineSize = 4
    nonisolated(unsafe) static let line =
        UnsafeMutablePointer<UInt8>.allocate(capacity: lineSize)
    static let frameLimit = 128
    nonisolated(unsafe) static let frames =
        UnsafeMutablePointer<UnsafeMutableRawPointer?>
        .allocate(capacity: frameLimit)
}

/// Puts the crashed thread's stack in `CrashBuffers.frames` and returns how many
/// frames it has: where the thread was, its link register, then the return
/// address of each frame record the frame pointer leads to. The link register
/// names the caller of a function that crashes before it makes its record. When
/// it points into the crashed function it names no caller, and the stack leaves
/// it out.
///
/// `backtrace_from_fp` returns no frames when the caller runs on an alternate
/// stack, as the crash handler does, so the handler follows the records itself.
/// It reads them only within the crashed thread's stack.
private func crashedStack(_ registers: __darwin_arm_thread_state64) -> Int32 {
    let frames = CrashBuffers.frames
    frames[0] = UnsafeMutableRawPointer(bitPattern: UInt(registers.__pc))
    var count = 1
    let link = UnsafeMutableRawPointer(bitPattern: UInt(registers.__lr))
    if !inOneFunction(frames[0], link) {
        frames[count] = link
        count += 1
    }
    let thread = pthread_self()
    let top = UInt(bitPattern: pthread_get_stackaddr_np(thread))
    let bottom = top - UInt(pthread_get_stacksize_np(thread))
    // A frame record is the caller's frame pointer and the return address.
    let recordSize = UInt(2 * MemoryLayout<UInt>.size)
    var record = UInt(registers.__fp)
    while count < CrashBuffers.frameLimit, record >= bottom,
        record <= top - recordSize, record % recordSize == 0,
        let words = UnsafePointer<UInt>(bitPattern: record)
    {
        frames[count] = UnsafeMutableRawPointer(bitPattern: words[1])
        count += 1
        // Swift marks an async function's saved frame pointer in its top bits.
        let caller = words[0] & 0x0fff_ffff_ffff_ffff
        // Callers are higher up the stack, so this ends at a record that
        // leads anywhere else.
        record = caller > record ? caller : 0
    }
    return Int32(count)
}

/// Whether the two addresses are in one function, as `backtrace_symbols_fd`
/// names them.
private func inOneFunction(
    _ first: UnsafeMutableRawPointer?,
    _ second: UnsafeMutableRawPointer?
) -> Bool {
    var one = Dl_info()
    var other = Dl_info()
    return dladdr(first, &one) != 0 && dladdr(second, &other) != 0
        && one.dli_saddr == other.dli_saddr
}

/// Sends the runner the signal that crashed the app and the crashed thread's
/// stack, then lets the signal end the process as it would have, so that macOS
/// can still save its report.
///
/// A signal handler: it allocates no memory and calls no Swift runtime function
/// that may allocate or take a lock. A write that fails has nowhere to be
/// reported, and the runner then says that the app sent no reason.
private func sendCrash(
    _ number: Int32,
    _: UnsafeMutablePointer<__siginfo>?,
    _ context: UnsafeMutableRawPointer?
) {
    let socket = CrashBuffers.socket.pointee
    let line = CrashBuffers.line
    line[0] = UInt8(ascii: "C")
    line[1] = UInt8(ascii: "0") + UInt8(truncatingIfNeeded: number / 10)
    line[2] = UInt8(ascii: "0") + UInt8(truncatingIfNeeded: number % 10)
    line[3] = UInt8(ascii: "\n")
    _ = write(socket, line, CrashBuffers.lineSize)

    guard let context else {
        preconditionFailure("SA_SIGINFO gives a handler its context")
    }
    let registers = context.assumingMemoryBound(to: ucontext_t.self)
        .pointee.uc_mcontext.pointee.__ss
    backtrace_symbols_fd(
        CrashBuffers.frames,
        crashedStack(registers),
        socket
    )

    signal(number, SIG_DFL)
    raise(number)
}
