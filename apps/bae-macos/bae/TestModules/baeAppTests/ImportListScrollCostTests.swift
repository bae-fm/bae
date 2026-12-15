import AppKit
import BaeKit
import SwiftUI
import Testing

@testable import ShotsHarness
@testable import baeAppTestSupport

/// What scrolling the import list end to end costs, step by step, over the
/// 200 candidates of the run's fixture library, each in one of Found's
/// states. A measurement, run on demand with `BAE_MEASURE` set; it prints its
/// numbers and checks nothing. The fixture library has no group, broken
/// folder or imported release, so the list draws Found's rows only.
@MainActor
@Suite("Import list scroll cost")
struct ImportListScrollCostTests {
    /// The sidebar's width, and a tall window's height.
    static let size = NSSize(width: 360, height: 800)

    @Test(
        "scrolling the list end to end, its rows hosted SwiftUI views",
        .enabled(if: ProcessInfo.processInfo.environment["BAE_MEASURE"] != nil)
    )
    func hostedRows() async throws {
        try await ImportListHosting.withApp { app in
            try await app.hosting(size: Self.size) { table in
                try await Wait.until("the table to hold every row") {
                    table.numberOfRows
                        == ImportListHosting.fixtureCandidateCount
                }
                ScrollCost.measure(table, named: "hosted rows")
            }
        }
    }
}

/// Scrolling a table end to end in three passes, each step timed from the
/// clip view's move through the table's layout and display: steps of one
/// row from the top with cells made as rows enter, the same again over cells
/// reused, then steps of one viewport, every visible cell reused per step.
@MainActor
enum ScrollCost {
    /// One 120 Hz frame.
    static let frame: Duration = .microseconds(8_333)

    static func measure(_ table: NSTableView, named name: String) {
        guard let scrollView = table.enclosingScrollView else {
            Issue.record("the table is not in a scroll view")
            return
        }
        let clip = scrollView.contentView
        let rowHeight = table.rect(ofRow: 0).height
        let viewport = clip.bounds.height
        let end = table.bounds.height - viewport
        let rowSteps = Array(stride(from: 0, through: end, by: rowHeight))
        let viewportRows = (viewport / rowHeight).rounded(.down)
        let viewportSteps = Array(
            stride(from: 0, through: end, by: viewportRows * rowHeight)
        )
        print(
            "scroll cost [\(name)]: \(table.numberOfRows) rows of \(rowHeight) pt, viewport \(viewport) pt, load \(loadAverage())"
        )
        report(
            name,
            "pass 1, one row a step, cells made",
            steps(rowSteps, table, scrollView)
        )
        report(
            name,
            "pass 2, one row a step, cells reused",
            steps(rowSteps, table, scrollView)
        )
        report(
            name,
            "pass 3, one viewport a step",
            steps(viewportSteps, table, scrollView),
            rowsPerStep: Int(viewportRows)
        )
        print("scroll cost [\(name)]: load after \(loadAverage())")
    }

    /// Each step's time, from the top: a step moves the clip view to its
    /// offset and has the table lay out and draw what it shows there.
    private static func steps(
        _ offsets: [CGFloat],
        _ table: NSTableView,
        _ scrollView: NSScrollView
    ) -> [Duration] {
        let clock = ContinuousClock()
        move(to: 0, table, scrollView)
        return offsets.dropFirst()
            .map { offset in
                autoreleasepool {
                    clock.measure { move(to: offset, table, scrollView) }
                }
            }
    }

    private static func move(
        to offset: CGFloat,
        _ table: NSTableView,
        _ scrollView: NSScrollView
    ) {
        let clip = scrollView.contentView
        clip.scroll(to: NSPoint(x: 0, y: offset))
        scrollView.reflectScrolledClipView(clip)
        table.layoutSubtreeIfNeeded()
        scrollView.displayIfNeeded()
    }

    private static func report(
        _ name: String,
        _ pass: String,
        _ times: [Duration],
        rowsPerStep: Int? = nil
    ) {
        let sorted = times.sorted()
        guard !sorted.isEmpty else {
            Issue.record("\(pass) took no steps")
            return
        }
        let median = sorted[sorted.count / 2]
        let p95 = sorted[min(sorted.count - 1, sorted.count * 95 / 100)]
        let longest = sorted[sorted.count - 1]
        let overFrame = sorted.filter { $0 > frame }.count
        var line =
            "scroll cost [\(name)] \(pass): \(sorted.count) steps, median \(ms(median)), p95 \(ms(p95)), max \(ms(longest)), \(overFrame) over 8.3 ms"
        if let rowsPerStep, rowsPerStep > 0 {
            line += ", per reused cell \(ms(median / rowsPerStep)) (median)"
        }
        print(line)
    }

    private static func ms(_ duration: Duration) -> String {
        let (seconds, attoseconds) = duration.components
        let value =
            Double(seconds) * 1_000 + Double(attoseconds)
            / 1_000_000_000_000_000
        return String(format: "%.2f ms", value)
    }

    private static func loadAverage() -> String {
        var loads = [Double](repeating: 0, count: 3)
        guard getloadavg(&loads, 3) == 3 else { return "unknown" }
        return loads.map { String(format: "%.2f", $0) }.joined(separator: " ")
    }
}
