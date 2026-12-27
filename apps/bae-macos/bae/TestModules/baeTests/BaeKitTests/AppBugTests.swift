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
        guard case .Diagnostic(_, let detail, _) = shown else {
            Issue.record("a bug shows \(shown)")
            return
        }
        #expect(detail == "read a fixture: \(bug.localText)")
        #expect(bug.localText.contains("row 7: "))
        #expect(bug.localText.contains("/fixture/private.flac"))
    }

    @Test("a report of a bridge error has the fields core gave it")
    func aReportOfABridgeErrorHasItsFields() throws {
        let bugs = RecordingBugReporter()
        let fields = [
            BridgeErrorField(name: "kind", value: "bae_store::DbError::Sqlite"),
            BridgeErrorField(name: "sqlite_code", value: "5"),
        ]
        let error = BridgeError.Diagnostic(
            category: .databaseBusy,
            detail: "database is locked: /fixture/private.db",
            fields: fields
        )

        Logger.bae("AppBugTests")
            .reportBug(
                operation: "read a fixture",
                detail: AppBug("reading the rows failed", error: error),
                to: BugReports(bugs)
            )

        #expect(bugs.fields == [fields])
    }

    @Test("a report of a platform's error has its type and its codes")
    func aReportOfAPlatformErrorHasItsTypeAndCodes() throws {
        let bugs = RecordingBugReporter()
        let path = "/fixture/private.flac"
        let error = NSError(
            domain: NSCocoaErrorDomain,
            code: NSFileReadUnknownError,
            userInfo: [
                NSFilePathErrorKey: path,
                NSUnderlyingErrorKey: NSError(
                    domain: NSPOSIXErrorDomain,
                    code: Int(EACCES),
                    userInfo: [NSFilePathErrorKey: path]
                ),
            ]
        )

        Logger.bae("AppBugTests")
            .reportBug(
                operation: "read a fixture",
                detail: AppBug("reading the file failed", error: error),
                to: BugReports(bugs)
            )

        #expect(
            bugs.fields == [
                [
                    BridgeErrorField(name: "kind", value: NSCocoaErrorDomain),
                    BridgeErrorField(
                        name: "code",
                        value: String(NSFileReadUnknownError)
                    ),
                    BridgeErrorField(
                        name: "system_error",
                        value: String(EACCES)
                    ),
                ]
            ]
        )
    }

    @Test("a report of a Swift error has none of its case's values")
    func aReportOfASwiftErrorHasNoneOfItsValues() throws {
        let bugs = RecordingBugReporter()
        let error = UnreadableFile(path: "/fixture/private.flac")

        Logger.bae("AppBugTests")
            .reportBug(
                operation: "read a fixture",
                detail: AppBug("reading the file failed", error: error),
                to: BugReports(bugs)
            )

        let fields = try #require(bugs.fields.first)
        #expect(fields.map(\.name) == ["kind", "code"])
        #expect(fields.first?.value.hasSuffix("UnreadableFile") == true)
        #expect(!fields.contains { $0.value.contains("fixture") })
    }
}
