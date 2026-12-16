import Darwin
import Foundation

/// One connection from the hosted test bundle to its runner. The runner
/// shares the Mac's foreground lock with other launches. The sandboxed
/// iPhone app needs no access to the Mac's files.
@MainActor
public final class HostForeground {
    private struct Failure: Error, CustomStringConvertible {
        let description: String
        init(_ reason: String) {
            description =
                "The hosted test could not reserve the foreground. " + reason
        }
    }

    private let registration: Result<FileHandle?, Error>
    private var running = false
    private var waiting: [CheckedContinuation<Void, Never>] = []

    /// The bundle loads before a test can report a setup error. Save the
    /// failure so that its window tests throw before opening a window.
    public init(address: String?, prepare: () throws -> Void = {}) {
        registration = Result {
            try prepare()
            guard let address else { return nil }
            return try Self.register(at: address)
        }
    }

    /// A bundle can run Swift Testing cases concurrently. Requests on this
    /// connection must alternate with releases, even within one process.
    public func acquire() async throws {
        let file = try registration.get()
        try Task.checkCancellation()
        if running {
            await withCheckedContinuation { waiting.append($0) }
        }
        running = true
        do {
            try Task.checkCancellation()
            if let file {
                try await Self.exchange(file, request: "A", reply: "F")
            }
        }
        catch {
            next()
            throw error
        }
        if Task.isCancelled {
            try await release()
            throw CancellationError()
        }
    }

    public func release() async throws {
        defer { next() }
        if let file = try registration.get() {
            try await Self.exchange(file, request: "D", reply: "D")
        }
    }

    private func next() {
        if waiting.isEmpty {
            running = false
        }
        else {
            waiting.removeFirst().resume()
        }
    }

    private nonisolated static func exchange(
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
                            try file.write(
                                contentsOf: Data([UInt8(ascii: request)])
                            )
                            try expect(reply, from: file)
                        }
                    )
                }
        }
    }

    private nonisolated static func expect(
        _ reply: Unicode.Scalar,
        from file: FileHandle
    ) throws {
        guard try file.read(upToCount: 1) == Data([UInt8(ascii: reply)]) else {
            throw Failure("The runner did not acknowledge the request.")
        }
    }

    private static func register(at address: String) throws -> FileHandle {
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
        guard fd >= 0 else { throw socketError() }
        let connection = FileHandle(fileDescriptor: fd, closeOnDealloc: true)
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
            throw socketError()
        }
        let length = socklen_t(remote.sin_len)
        let result = withUnsafePointer(to: &remote) {
            $0.withMemoryRebound(to: sockaddr.self, capacity: 1) {
                Darwin.connect(fd, $0, length)
            }
        }
        guard result == 0 else { throw socketError() }
        try connection.write(contentsOf: Data((parts[1] + "\n").utf8))
        try expect("R", from: connection)
        return connection
    }

    private static func socketError() -> NSError {
        NSError(domain: NSPOSIXErrorDomain, code: Int(errno))
    }
}
