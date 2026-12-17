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

    private let connection: FileHandle?
    private let preparation: Result<Void, Error>

    /// Register before XCTest can start cases, including after a relaunch.
    /// The window tests report a display setup error before opening a window.
    public init(address: String?, prepare: () throws -> Void = {}) {
        // Get the runner's permission before setting up the test display.
        do {
            connection = try address.map(Self.connect)
            preparation = Result(catching: prepare)
            if let connection {
                try connection.write(contentsOf: Data([UInt8(ascii: "P")]))
                try Self.expect("R", from: connection)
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
            try connection.write(contentsOf: Data([UInt8(ascii: "E")]))
            try Self.expect("E", from: connection)
        }
        catch {
            Self.endHost(error)
        }
    }

    private static func endHost(_ error: Error) -> Never {
        NSLog(
            "The foreground connection failed before the test run could continue: %@",
            String(describing: error)
        )
        exit(EXIT_FAILURE)
    }

    /// The hosted runner runs cases sequentially in this process.
    public func acquire() async throws -> Turn {
        try preparation.get()
        let file = connection
        try Task.checkCancellation()
        if let file {
            try await Self.exchange(file, request: "A", reply: "F")
        }
        let turn = Turn(file: file)
        if Task.isCancelled {
            try await turn.release()
            throw CancellationError()
        }
        return turn
    }

    public struct Turn: Sendable {
        fileprivate let file: FileHandle?

        public func release() async throws {
            if let file {
                try await HostForeground.exchange(
                    file,
                    request: "D",
                    reply: "D"
                )
            }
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
        try expect("L", from: connection)
        return connection
    }

    private static func socketError() -> NSError {
        NSError(domain: NSPOSIXErrorDomain, code: Int(errno))
    }
}
