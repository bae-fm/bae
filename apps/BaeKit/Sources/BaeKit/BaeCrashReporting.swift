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
        SentrySDK.start { options in setOptions(options, config: config) }
        SentrySDK.configureScope { scope in
            scope.setTag(value: config.edition, key: "edition")
            scope.setTag(value: config.gitCommit, key: "git_commit")
        }
    }

    /// Sets on `options` what bae's crash reporting starts with.
    static func setOptions(_ options: Options, config: CrashReportingConfig) {
        options.dsn = config.dsn
        options.environment = config.environment
        options.releaseName = config.releaseName
        options.dist = config.gitCommit
        options.sendDefaultPii = false
        options.beforeSend = withoutCrashText
    }

    /// Takes the text out of a crash's `event`, since the message of an
    /// exception or of the Swift runtime can contain a path, a tag value or a
    /// credential. A fatal event is a crash, and an event of another level
    /// stays as the code that reports it built it. A bad memory access loses
    /// its value too, because the SDK can make that value from strings it
    /// finds in memory near the crashed thread's stack.
    private static func withoutCrashText(_ event: Event) -> Event {
        guard event.level == .fatal else { return event }
        for exception in event.exceptions ?? [] {
            exception.value = nil
            exception.mechanism?.data?["crash_info_messages"] = nil
        }
        return event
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
            let missing = BuildInfo.notConfigured([
                ("BaeSentryDsn", dsn),
                ("BaeEnvironment", environment),
                ("CFBundleShortVersionString", appVersion),
                ("BaeGitCommit", gitCommit),
            ])
            warn(
                "Crash reporting disabled: \(missing). "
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
/// guarantee: each one a non-fatal Sentry event carrying the operation, a
/// description that may leave the device and, as its context `error`, the
/// fields that say what kind of failure core found. Core reports its own here,
/// and the app's code reports through `BugReports`; whichever reports a bug has
/// already logged it in full. Without Sentry started (the baeium edition, a
/// shot, a test) the event goes nowhere. It is called from whatever thread
/// found the bug; Sentry's capture is thread-safe.
public final class CoreBugReporter: BridgeBugReporter, Sendable {
    public init() {}

    public func report(
        operation: String,
        detail: String,
        fields: [BridgeErrorField]
    ) {
        SentrySDK.capture(error: CoreBug(operation: operation, detail: detail))
        {
            scope in
            Self.fill(scope, operation: operation, fields: fields)
        }
    }

    /// Puts a bug's operation on its event's `scope`, and the fields of its
    /// error as the context `error`. A report with no field has no context.
    static func fill(
        _ scope: Scope,
        operation: String,
        fields: [BridgeErrorField]
    ) {
        scope.setExtra(value: operation, key: "operation")
        setErrorContext(scope, fields: fields)
    }

    /// Puts the `fields` of an error on `scope` as the context `error`.
    static func setErrorContext(
        _ scope: Scope,
        fields: [BridgeErrorField]
    ) {
        guard !fields.isEmpty else { return }
        scope.setContext(
            value: Dictionary(
                uniqueKeysWithValues: fields.map { ($0.name, $0.value) }
            ),
            key: "error"
        )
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

/// What the apps' code reports its bugs to. The app makes one at its top and
/// hands it down: services take it as they are built, and views read it from
/// the environment, which holds an object under its type. Each report goes to
/// `reporter`, the crash reporter in the app and a reporter a test reads in a
/// test, with the description of the `AppBug` that may leave the device.
public final class BugReports: Observable, Sendable {
    private let reporter: any BridgeBugReporter

    public init(_ reporter: any BridgeBugReporter) {
        self.reporter = reporter
    }

    /// `BaeLogger.reportBug` calls this, having logged the bug.
    func report(operation: StaticString, _ bug: AppBug) {
        reporter.report(
            operation: "\(operation)",
            detail: bug.uploadDescription,
            fields: bug.fields
        )
    }
}

extension BaeCrashReporting {
    /// Call this before stopping the process over `error`: it puts the error's
    /// fields on the process's scope, which the SDK writes into the crash's
    /// report. The report has none of the error's text.
    public static func describeCrash(over error: any Error) {
        SentrySDK.configureScope { scope in
            CoreBugReporter.setErrorContext(
                scope,
                fields: AppBug.errorFields(of: error)
            )
        }
    }
}

/// A bug, as the error Sentry records.
struct CoreBug: LocalizedError {
    let operation: String
    let detail: String

    var errorDescription: String? { "\(operation): \(detail)" }
}
