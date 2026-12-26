import BaeKit
import FakeCore
import OSLog
import Testing

@Suite("The apps' own bug reports")
struct AppBugTests {
    private struct UnreadableFile: Error {
        let path: String
    }

    @Test("a report has none of its error's text, which the device keeps")
    func aReportHasNoneOfItsErrorsText() throws {
        let bugs = RecordingBugReporter()
        let bug = AppBug(
            "reading the file failed",
            error: UnreadableFile(path: "/fixture/private.flac"),
            localDetail: "the file of row 7"
        )

        let shown = Logger.bae("AppBugTests")
            .reportBug(
                operation: "read a fixture",
                detail: bug,
                to: BugReports(bugs)
            )

        let sent = try #require(bugs.details.first)
        #expect(!sent.contains("/fixture/private.flac"))
        #expect(!sent.contains("row 7"))
        #expect(sent.hasPrefix("reading the file failed ("))
        #expect(sent.contains("UnreadableFile"))
        guard case .Diagnostic(_, let detail) = shown else {
            Issue.record("a bug shows \(shown)")
            return
        }
        #expect(detail == "read a fixture: \(bug.localText)")
        #expect(bug.localText.contains("row 7: "))
        #expect(bug.localText.contains("/fixture/private.flac"))
    }
}
