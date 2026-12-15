import AppKit
import BaeKit
import FakeCore
import SwiftUI
import Testing

@testable import PageHeading
@testable import baeAppTestSupport
@testable import baeTestSupport

/// A view that makes the library's heading follow its scroll view stands in
/// the content of a scroll view; one that stands in none is a bug, which the
/// view reports.
@MainActor
@Suite("Library scroll follower")
struct LibraryScrollFollowerTests {
    @Test("a view that follows no scroll view reports a bug")
    func noScrollViewReportsABug() async throws {
        let reporter = RecordingBugReporter()
        try await SnapshotTestSupport.withHostedWindow(
            Color.clear
                .collapsesLibraryHeading()
                .environment(\.libraryPageScrolls, LibraryPageScrolls())
                .environment(BugReports(reporter)),
            size: NSSize(width: 100, height: 100)
        ) { _, host in
            try await SnapshotTestSupport.settle(host)
            #expect(
                reporter.operations == ["follow a library page's scroll view"]
            )
        }
    }
}
