import FakeCore
import Foundation
import OSLog
import Sentry
import Testing

@testable import BaeKit

/// Crash reporting needs every build value; a build missing one leaves it off
/// and says so in the log, naming what was missing.
@Suite("Crash-reporting config")
struct BaeCrashReportingTests {
    @Test("every value present makes the config")
    func everyValuePresentMakesTheConfig() {
        var warnings: [String] = []

        let config = BaeCrashReporting.config(
            dsn: "https://key@sentry.example/1",
            environment: "production",
            appVersion: "1.2.3",
            gitCommit: "abc1234",
            warn: { warnings.append($0) }
        )

        #expect(config?.releaseName == "bae@1.2.3+abc1234")
        #expect(warnings.isEmpty)
    }

    @Test("a missing value leaves crash reporting off and warns which")
    func aMissingValueWarnsWhich() {
        var warnings: [String] = []

        let config = BaeCrashReporting.config(
            dsn: nil,
            environment: "production",
            appVersion: "1.2.3",
            gitCommit: nil,
            warn: { warnings.append($0) }
        )

        #expect(config == nil)
        #expect(warnings.count == 1)
        #expect(warnings.first?.contains("BaeSentryDsn, BaeGitCommit") == true)
    }

    @Test("a bug's event has its error's fields as the context error")
    func aBugsScopeHasItsErrorsFields() throws {
        let scope = Scope()

        CoreBugReporter.fill(
            scope,
            operation: "save the fixture",
            fields: [
                BridgeErrorField(name: "kind", value: "std::io::Error"),
                BridgeErrorField(name: "system_error", value: "28"),
            ]
        )

        let context = try #require(
            scope.serialize()["context"] as? [String: [String: Any]]
        )
        #expect(
            context["error"] as? [String: String] == [
                "kind": "std::io::Error", "system_error": "28",
            ]
        )
    }

    @Test("a bug with no field has no context error")
    func aBugWithNoFieldHasNoErrorContext() {
        let scope = Scope()

        CoreBugReporter.fill(scope, operation: "save the fixture", fields: [])

        let context = scope.serialize()["context"] as? [String: Any]
        #expect(context?["error"] == nil)
    }

    @Test("a panic's event has its stack, outermost frame first")
    func aPanicsEventHasItsStack() throws {
        let ownImage = UInt64(UInt(bitPattern: #dsohandle))
        let ownAddress = ownImage + 16
        let libraryAddress = try UInt64(
            UInt(bitPattern: #require(dlsym(dlopen(nil, RTLD_NOW), "malloc")))
        )

        let event = CoreBugReporter.panicEvent(
            operation: "read the upload queue",
            detail: "The operation panicked at queue.rs:7:5",
            addresses: [ownAddress, libraryAddress]
        )

        #expect(event.exceptions?.count == 1)
        #expect(
            event.exceptions?.first?.value
                == "The operation panicked at queue.rs:7:5"
        )
        #expect(event.threads?.count == 1)
        let frames = try #require(event.threads?.first?.stacktrace?.frames)
        #expect(
            frames.map(\.instructionAddress) == [
                "0x" + String(libraryAddress, radix: 16),
                "0x" + String(ownAddress, radix: 16),
            ]
        )
        #expect(
            frames.last?.imageAddress == "0x" + String(ownImage, radix: 16)
        )
        #expect(frames.first?.imageAddress != nil)
        #expect(frames.first?.imageAddress != frames.last?.imageAddress)
    }

    @Test("a crash's event has none of its text")
    func aCrashsEventHasNoneOfItsText() throws {
        let path = "/fixture/private.flac"
        let mechanism = Mechanism(type: "mach")
        mechanism.data = [
            "relevant_address": "0x1f00",
            "crash_info_messages": ["Fatal error: \(path)"],
        ]
        let meta = MechanismContext()
        meta.signal = ["number": 5]
        mechanism.meta = meta
        let exception = Exception(
            value: "Fatal error: \(path)",
            type: "EXC_BREAKPOINT"
        )
        exception.mechanism = mechanism
        let crash = Event(level: .fatal)
        crash.exceptions = [exception]

        let sent = try #require(try options().beforeSend?(crash))

        let json = try #require(
            String(
                data: JSONSerialization.data(
                    withJSONObject: sent.serialize(),
                    options: .withoutEscapingSlashes
                ),
                encoding: .utf8
            )
        )
        #expect(!json.contains(path))
        #expect(json.contains(#""type":"EXC_BREAKPOINT""#))
        #expect(json.contains(#""relevant_address":"0x1f00""#))
        #expect(json.contains(#""signal":{"number":5}"#))
    }

    @Test("a bug report keeps its description")
    func aBugReportKeepsItsDescription() throws {
        let report = CoreBugReporter.panicEvent(
            operation: "read the upload queue",
            detail: "The operation panicked at queue.rs:7:5",
            addresses: []
        )

        let sent = try #require(try options().beforeSend?(report))

        #expect(sent === report)
        #expect(
            sent.exceptions?.first?.value
                == "The operation panicked at queue.rs:7:5"
        )
    }

    /// The options that crash reporting starts with.
    private func options() throws -> Options {
        let config = try #require(
            BaeCrashReporting.config(
                dsn: "https://key@localhost/1",
                environment: "test",
                appVersion: "1.2.3",
                gitCommit: "abc1234",
                warn: { _ in }
            )
        )
        let options = Options()
        BaeCrashReporting.setOptions(options, config: config)
        return options
    }

    @Test("each way a bug is reported keeps its operation")
    func aBugReportKeepsItsOperation() {
        let bugs = RecordingBugReporter()

        let shown = Logger.bae("BaeCrashReportingTests")
            .reportBug(
                operation: "Read the index",
                detail: "The index entry was invalid",
                to: BugReports(bugs)
            )

        #expect(shown.isBug)
        #expect(bugs.operations == ["Read the index"])
        #expect(bugs.details == ["The index entry was invalid"])
        #expect(
            CoreBug(
                operation: "Read the index",
                detail: "The index entry was invalid"
            )
            .errorDescription
                == "Read the index: The index entry was invalid"
        )
        let panic = CoreBugReporter.panicEvent(
            operation: "Read the index",
            detail: "The operation panicked at index.rs:1:1",
            addresses: []
        )
        #expect(panic.extra?["operation"] as? String == "Read the index")
    }
}
