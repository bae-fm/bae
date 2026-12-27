import BaeKit
import FakeCore
import SwiftUI
import XCTest

@testable import IosComponents
@testable import baeAppTestSupport

/// The rows of a `List` that keeps its top row, where SwiftUI builds them in no
/// scroll view.
final class KeptListRowTests: HostedTestCase {
    @MainActor
    func testRowsInNoScrollViewAreReportedOnceAndStillShow() async throws {
        let names = ShownNames(["First", "Second"])
        let reporter = RecordingBugReporter()
        let screen = try await HostedScreen.viewOnFakeHost(
            RowsInNoList(names: names).environment(BugReports(reporter)),
            for: self
        )
        _ = try await screen.element(.text("Second"))
        XCTAssertEqual(reporter.operations, ["find the scroll view of a list's rows"])

        names.shown = ["Added", "First", "Second"]

        _ = try await screen.element(.text("Added"))
        XCTAssertNotNil(screen.find(.text("Second")))
        XCTAssertEqual(reporter.operations.count, 1)
        XCTAssertFalse(names.keepsTopRow)
    }
}

/// The names a test's rows show, which the test changes.
@MainActor
@Observable
final class ShownNames {
    var shown: [String]
    @ObservationIgnored
    var keepsTopRow = false

    init(_ shown: [String]) {
        self.shown = shown
    }
}

/// The rows of a `List`, in a stack, which has no scroll view.
private struct RowsInNoList: View {
    let names: ShownNames

    @State
    private var rows = IosKeptListRows<String>()

    var body: some View {
        VStack {
            ForEach(names.shown, id: \.self) { name in
                Text(verbatim: name).keptListRow(id: name, .aboveList, in: rows)
            }
        }
        .keepsTopListRow(
            rows,
            shown: { IosShownListRows(list: nil, movedBy: 0, revision: names.shown) },
            keep: { _, kept in names.keepsTopRow = kept },
            place: { names.shown.firstIndex(of: $0) },
            listPlace: { _ in nil }
        )
    }
}
