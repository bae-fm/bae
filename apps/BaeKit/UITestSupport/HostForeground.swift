import Darwin
import Foundation

/// The runner takes the foreground before Xcode can activate the app. Once
/// the host registers, a window test keeps it by keeping a connection open.
/// A separate runner on the same Mac waits on the same file in the Mac's
/// user folder. The iPhone sandbox needs no access to that folder.
public enum HostForeground {
    private struct Failure: Error, CustomStringConvertible {
        let description: String

        init(_ reason: String) {
            description =
                "The hosted test could not reserve the foreground. " + reason
        }
    }

    /// The simulator and tests launched from the IDE have no runner.
    public static func register() throws {
        try connect(expecting: UInt8(ascii: "R"))?.close()
    }

    /// The runner replies after the preceding test releases its window.
    public static func acquire() async throws -> FileHandle? {
        // Waiting for the other app can take a test's full duration. Keep
        // the blocking read off the main actor and Swift's cooperative pool.
        try await withCheckedThrowingContinuation { continuation in
            DispatchQueue.global()
                .async {
                    continuation.resume(
                        with: Result {
                            try connect(expecting: UInt8(ascii: "F"))
                        }
                    )
                }
        }
    }

    private static func connect(expecting reply: UInt8) throws -> FileHandle? {
        guard
            let address = ProcessInfo.processInfo.environment["BAE_FOREGROUND"]
        else {
            return nil
        }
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
        guard fd >= 0 else {
            throw NSError(domain: NSPOSIXErrorDomain, code: Int(errno))
        }
        let connection = FileHandle(fileDescriptor: fd, closeOnDealloc: true)
        let length = socklen_t(remote.sin_len)
        let result = withUnsafePointer(to: &remote) {
            $0.withMemoryRebound(to: sockaddr.self, capacity: 1) {
                Darwin.connect(fd, $0, length)
            }
        }
        guard result == 0 else {
            throw NSError(domain: NSPOSIXErrorDomain, code: Int(errno))
        }
        try connection.write(contentsOf: Data((parts[1] + "\n").utf8))
        guard try connection.read(upToCount: 1) == Data([reply]) else {
            throw Failure("The runner did not grant the requested turn.")
        }
        return connection
    }
}
