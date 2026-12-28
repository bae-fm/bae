import Foundation
import OSLog

#if DEBUG
    import os
#endif

/// Local, on-device logging. Writes to OSLog only — nothing here ships to
/// Datadog. Shipped telemetry is the typed catalog the Rust core emits; host
/// events go through `AppHandle.telemetry`. Messages are public so Console
/// shows them outside a debugger.
public struct BaeLogger: Sendable {
    private let osLog: Logger
    private let category: String

    fileprivate init(category: String) {
        self.category = category
        osLog = Logger(subsystem: "fm.bae.desktop", category: category)
    }

    public func debug(_ message: String) {
        osLog.debug("\(message, privacy: .public)")
        keep("debug", message)
    }

    public func info(_ message: String) {
        osLog.info("\(message, privacy: .public)")
        keep("info", message)
    }

    public func warning(_ message: String) {
        osLog.warning("\(message, privacy: .public)")
        keep("warning", message)
    }

    public func error(_ message: String) {
        osLog.error("\(message, privacy: .public)")
        keep("error", message)
    }

    /// Hands `message` to whoever reads the log back: the file a UI test
    /// names, and the capture a test bound to the task that logs.
    private func keep(_ level: String, _ message: String) {
        launchLogFile?.append(level, category, message)
        #if DEBUG
            LogCapture.current?.append("\(level) [\(category)] \(message)")
        #endif
    }
}

#if DEBUG
    /// The lines logged by a task that a test binds this to, and by the tasks that
    /// task starts:
    ///
    ///     let logged = LogCapture()
    ///     await LogCapture.$current.withValue(logged) { … }
    public final class LogCapture: Sendable {
        /// The capture of the task that logs; nil unless a test bound one.
        @TaskLocal
        public static var current: LogCapture?

        private let kept = OSAllocatedUnfairLock<[String]>(initialState: [])

        public init() {}

        /// Each line logged so far, as `level [category] message`.
        public var lines: [String] { kept.withLock { $0 } }

        fileprivate func append(_ line: String) {
            kept.withLock { $0.append(line) }
        }
    }
#endif

/// The file a UI test names in `BAE_UI_TESTING_LOG` when it launches the
/// app, which every logger appends every message to, at every level; nil when
/// the launch names none. The unified log keeps no debug messages and a CI job
/// log shows none of the app's, so the test reads this file back and prints it
/// when it fails. A relative path names a file in the process's temporary
/// folder, which a sandboxed app can write, as the iPhone app's hosted tests
/// name theirs. The first message a logger logs opens the file, once for the
/// process; the app stops when it cannot open it, since the test would then
/// read no log.
private let launchLogFile: LogFile? = {
    guard
        let named = ProcessInfo.processInfo.environment["BAE_UI_TESTING_LOG"]
    else { return nil }
    let path =
        named.hasPrefix("/")
        ? named
        : FileManager.default.temporaryDirectory.appending(path: named).path
    guard let file = LogFile(path: path) else {
        preconditionFailure("cannot open the UI test log at \(path)")
    }
    return file
}()

/// A file that the loggers append every message to.
private final class LogFile: Sendable {
    let path: String
    private let handle: FileHandle
    private let queue = DispatchQueue(label: "fm.bae.log-file")

    /// Opens the file at `path` empty, creating it. Returns nil when it
    /// cannot create the file or open it for writing.
    init?(path: String) {
        guard FileManager.default.createFile(atPath: path, contents: nil),
            let handle = FileHandle(forWritingAtPath: path)
        else { return nil }
        self.path = path
        self.handle = handle
    }

    /// Returns once every queued write has been made.
    func flush() {
        queue.sync {}
    }

    func append(_ level: String, _ category: String, _ message: String) {
        let line =
            "\(Date().timeIntervalSince1970) \(level) [\(category)] \(message)\n"
        queue.async { [handle] in
            handle.write(Data(line.utf8))
        }
    }
}

extension BaeLogger {
    /// The file the test host can read when it reports a launch failure.
    static var launchLogPath: String? { launchLogFile?.path }

    /// Returns once every message logged so far is in the UI test's log
    /// file, for a message logged just before the process ends.
    public static func flushLaunchLog() {
        launchLogFile?.flush()
    }
}

extension Logger {
    public static func bae(_ category: String) -> BaeLogger {
        BaeLogger(category: category)
    }
}
