import BaeKit
import BaeKitStore
import FakeCore

extension BugReports {
    /// The reporter a test gives the views it hosts, when it reads none of
    /// what they report.
    public static func recording() -> BugReports {
        BugReports(RecordingBugReporter())
    }
}
