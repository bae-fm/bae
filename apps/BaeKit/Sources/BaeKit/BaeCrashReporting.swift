import Foundation
import OSLog
import Sentry

private let logger = Logger.bae("BaeCrashReporting")

public enum BaeCrashReporting {
    public static func configure(edition: AppEdition) {
        // The baeium edition ships without crash reporting by design, so its
        // absence is expected and silent.
        guard edition == .bae,
            let config = config(
                dsn: BuildInfo.infoString("BaeSentryDsn"),
                environment: BuildInfo.infoString("BaeEnvironment"),
                appVersion: BuildInfo.infoString("CFBundleShortVersionString"),
                gitCommit: BuildInfo.infoString("BaeGitCommit"),
                warn: logger.warning
            )
        else { return }
        SentrySDK.start { options in
            options.dsn = config.dsn
            options.environment = config.environment
            options.releaseName = config.releaseName
            options.dist = config.gitCommit
            options.sendDefaultPii = false
        }
        SentrySDK.configureScope { scope in
            scope.setTag(value: config.edition, key: "edition")
            scope.setTag(value: config.gitCommit, key: "git_commit")
        }
    }

    /// The bae edition's crash-reporting config the build's values make, or
    /// nil — with a `warn`ing naming what was missing — when any is missing.
    static func config(
        dsn: String?,
        environment: String?,
        appVersion: String?,
        gitCommit: String?,
        warn: (String) -> Void
    ) -> CrashReportingConfig? {
        guard let dsn, let environment, let appVersion, let gitCommit else {
            let missing = [
                ("BaeSentryDsn", dsn),
                ("BaeEnvironment", environment),
                ("CFBundleShortVersionString", appVersion),
                ("BaeGitCommit", gitCommit),
            ]
            .filter { $0.1 == nil }
            .map(\.0)
            warn(
                "Crash reporting disabled: not configured at build time "
                    + "(missing \(missing.joined(separator: ", "))). "
                    + "Crashes will not be reported."
            )
            return nil
        }
        return CrashReportingConfig(
            dsn: dsn,
            environment: environment,
            releaseName: "bae@\(appVersion)+\(gitCommit)",
            edition: AppEdition.bae.rawValue,
            gitCommit: gitCommit
        )
    }
}

struct CrashReportingConfig {
    let dsn: String
    let environment: String
    let releaseName: String
    let edition: String
    let gitCommit: String
}

/// The crash reporter bugs are reported to — code that broke its own
/// guarantee: each one a non-fatal Sentry event carrying the operation and a
/// detail. Core reports its own, with a detail that may leave the device, and
/// the app a bridge object that answered what it never answers; whichever
/// reports it has already logged it. Without Sentry started (the baeium
/// edition, a shot, a test) the event goes nowhere. It is called from whatever
/// thread found the bug; Sentry's capture is thread-safe.
public final class CoreBugReporter: BridgeBugReporter, Sendable {
    public init() {}

    public func report(operation: String, detail: String) {
        SentrySDK.capture(error: CoreBug(operation: operation, detail: detail))
        {
            scope in
            scope.setExtra(value: operation, key: "operation")
        }
    }

    public func reportPanic(
        operation: String,
        detail: String,
        addresses: [UInt64]
    ) {
        SentrySDK.capture(
            event: Self.panicEvent(
                operation: operation,
                detail: detail,
                addresses: addresses
            )
        )
    }

    /// The event of a panic, with the stack at `addresses`, innermost frame
    /// first. The stack is in a thread because the SDK sends with an event the
    /// debug images at the image addresses of its threads' frames.
    static func panicEvent(
        operation: String,
        detail: String,
        addresses: [UInt64]
    ) -> Event {
        let thread = SentryThread(threadId: nil)
        thread.current = true
        // Sentry lists a stack's frames outermost first.
        thread.stacktrace = SentryStacktrace(
            frames: addresses.reversed().map(frame(at:)),
            registers: [:]
        )
        let event = Event(level: .error)
        event.exceptions = [Exception(value: detail, type: "Panic")]
        event.threads = [thread]
        event.extra = ["operation": operation]
        return event
    }

    private static func frame(at address: UInt64) -> Frame {
        let frame = Frame()
        frame.instructionAddress = hex(address)
        var image = Dl_info()
        if dladdr(UnsafeRawPointer(bitPattern: UInt(address)), &image) != 0 {
            frame.imageAddress = hex(
                UInt64(UInt(bitPattern: image.dli_fbase))
            )
        }
        else {
            let unplaced = hex(address)
            logger.warning("No loaded image has a panic's frame at \(unplaced)")
        }
        return frame
    }

    private static func hex(_ address: UInt64) -> String {
        "0x" + String(address, radix: 16)
    }
}

/// The app's one bug reporter, which it makes at its top and hands down:
/// services take it as they are built, and views read it from the
/// environment, which holds an object under its type. Each report goes to
/// `reporter`, the crash reporter in the app and a reporter a test reads in a
/// test.
public final class BugReports: BridgeBugReporter, Observable, Sendable {
    private let reporter: any BridgeBugReporter

    public init(_ reporter: any BridgeBugReporter) {
        self.reporter = reporter
    }

    public func report(operation: String, detail: String) {
        reporter.report(operation: operation, detail: detail)
    }

    public func reportPanic(
        operation: String,
        detail: String,
        addresses: [UInt64]
    ) {
        reporter.reportPanic(
            operation: operation,
            detail: detail,
            addresses: addresses
        )
    }
}

/// A bug core reported, as the error Sentry records.
struct CoreBug: LocalizedError {
    let operation: String
    let detail: String

    var errorDescription: String? { "\(operation): \(detail)" }
}
