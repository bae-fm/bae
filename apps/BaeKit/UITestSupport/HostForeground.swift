import BaeKit
import Darwin
import Foundation
import OSLog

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

    /// Register before XCTest can start cases, including after a relaunch.
    /// A setup failure ends the host before it acknowledges registration.
    public init(address: String?, prepare: () throws -> Void = {}) {
        // Get the runner's permission before setting up the test display.
        do {
            connection = try address.map(Self.connect)
            try prepare()
            if let connection {
                try Self.exchange(connection, request: "P", reply: "R")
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

    /// Runs `closing` in a turn of its own and then reports that the bundle
    /// finished, for work at the bundle's end that changes what other runs'
    /// cases see, such as the removal of the host's test display. XCTest
    /// ends the bundle with no async context, so the main thread waits for
    /// the turn. A failure of `closing` ends the host.
    public func finish(closingInTurn closing: () throws -> Void) {
        do {
            if let connection {
                try Self.exchange(connection, request: "A", reply: "F")
            }
            try closing()
            if let connection {
                try Self.exchange(connection, request: "D", reply: "D")
            }
        }
        catch {
            Self.endHost(error)
        }
        finish()
    }

    private static func endHost(_ error: Error) -> Never {
        Logger.bae("hosted-tests")
            .error(
                "The host could not continue the foreground session. \(error)"
            )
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
