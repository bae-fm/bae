import BaeKit
import BaeKitServices
import BaeKitStore
import FakeCore
import Testing

@Suite("Settings read")
@MainActor
struct SettingsReadTests {
    @Test("Retry after the read stopped reports the bug and shows the failure")
    func retryAfterStopIsAShownBug() {
        let read = SettingsRead<Int>("number")
        let bugs = RecordingBugReporter()
        read.start {
            PulledValues(FixedSubscription(value: 1), unanswered: nil)
        }
        read.stop()

        read.retry(reportingTo: BugReports(bugs))

        #expect(bugs.operations == ["SettingsRead.retry"])
        #expect(read.state.failure?.isBug == true)
    }
}
