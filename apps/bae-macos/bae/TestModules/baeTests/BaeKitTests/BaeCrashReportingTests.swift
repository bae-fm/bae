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

    @Test("each way a bug is reported keeps its operation")
    func aBugReportKeepsItsOperation() {
        let bugs = RecordingBugReporter()

        let shown = Logger.bae("BaeCrashReportingTests")
            .reportBug(
                operation: "Read the index",
                detail: "The index entry was invalid",
                to: bugs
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
