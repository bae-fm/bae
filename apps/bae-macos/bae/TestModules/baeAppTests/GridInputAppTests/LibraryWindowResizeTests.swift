import AppKit
import BaeKit
import FakeCore
import Testing

@testable import MacComponents
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// The person drags the window's side edge across a column count, then its
/// bottom edge, in a window of the running app. The window's AppKit layout
/// sets the section's frame, and the album grid reads its own width in its
/// own layout pass, as it does while the side pane moves: no step of the drag
/// reaches SwiftUI. Through the steps, the main window gives its hosting
/// views no new roots, the grid's SwiftUI view gives its AppKit view new
/// input only once, for the album the column change keeps on top, and no
/// album card takes new content: no card takes a width, and no list takes a
/// height. A drag of the bottom edge alone then tells core which rows the
/// shorter grid shows.
@MainActor
@Suite("A live resize of the window")
struct LibraryWindowResizeTests {
    /// How many times the window has done each kind of SwiftUI work.
    private struct SwiftUIWork {
        let roots: Int
        let inputs: Int
        let cards: Int

        @MainActor
        init(_ recorder: MotionRecorder) {
            roots = recorder.count(of: .windowRoots)
            inputs = recorder.count(of: .gridInput)
            cards = recorder.count(of: .cardContent)
        }
    }

    @Test(
        "Resizing across a column change and in height reaches no SwiftUI view"
    )
    func resizeReachesNoSwiftUI() async throws {
        try await GridWindow.openFake(.landscape) { run in
            let before = try #require(run.recording.passes().last)
            let columns = GridMotionChecks.topRow(before).count
            let recorder = run.recorder
            let start = run.window.frame
            let atStart = SwiftUIWork(recorder)
            var afterSteps: SwiftUIWork?
            let change = try await run.change(
                until: { GridMotionChecks.topRow($0).count != columns }
            ) {
                // A drag of the window's side edge, then of its bottom edge:
                // steps of ten points, each laid out and drawn at once, as
                // the window server gives it.
                let width = start.width - 300
                for step in 1...30 {
                    run.window.setFrame(
                        CGRect(
                            x: start.minX,
                            y: start.minY,
                            width: start.width - CGFloat(10 * step),
                            height: start.height
                        ),
                        display: true
                    )
                }
                for step in 1...10 {
                    let height = start.height - CGFloat(10 * step)
                    run.window.setFrame(
                        CGRect(
                            x: start.minX,
                            y: start.maxY - height,
                            width: width,
                            height: height
                        ),
                        display: true
                    )
                }
                afterSteps = SwiftUIWork(recorder)
            }
            #expect(
                change.passes.count >= 40,
                "the grid laid out \(change.passes.count) passes for 40 steps"
            )
            let steps = try #require(afterSteps)
            #expect(
                steps.roots == atStart.roots,
                "the window gave its hosting views new roots \(steps.roots - atStart.roots) times"
            )
            // The column change scrolls to its new rows as it starts and
            // tells core which album it keeps on top, a change of what the
            // grid reads, which its SwiftUI view draws once.
            #expect(
                steps.inputs <= atStart.inputs + 1,
                "the grid's SwiftUI view gave new input \(steps.inputs - atStart.inputs) times"
            )
            #expect(
                steps.cards == atStart.cards,
                "album cards took new content \(steps.cards - atStart.cards) times"
            )
        }
    }

    @Test("A shorter window tells core once which rows are then in view")
    func aResizedGridReportsTheRowsInView() async throws {
        try await GridWindow.openFake(.landscape) { run in
            let told = run.calls("listView.setVisible").count
            // As far up as the person can drag the bottom edge.
            let travel = run.window.frame.height - MainWindow.minSize.height

            let over = try await run.overBudget(
                .libraryGrid(.resizeGridHeight),
                settling: "core to hear of the shorter grid's rows",
                until: { run.calls("listView.setVisible").count > told }
            ) {
                try await HostedResize.shorten(
                    run.window,
                    steps: 1,
                    stride: travel
                )
            }

            // From the top: the rows that cover the shorter grid, and one
            // more for the rows its edges cut.
            #expect(
                Array(run.calls("listView.setVisible").dropFirst(told))
                    == ["0, 14"]
            )
            // The shorter grid draws the library's first row whole.
            #expect(
                run.recording.cardRows().map { $0.map(\.title) }
                    == [
                        [
                            "Album 39", "Album 38", "Album 37", "Album 36",
                            "Album 35",
                        ]
                    ]
            )
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    /// The Mac closes a menu as its window changes size, so the drag's first
    /// step closes the card's menu, and no step reaches SwiftUI.
    @Test("Resizing under a card's open menu reaches no SwiftUI view")
    func resizeUnderAnOpenMenuRendersEachPartOnceADraw() async throws {
        try await GridWindow.openFake(.landscape) { run in
            let card = try #require(run.recording.cardRows().first?.first)
            try await run.withKeyFocus {
                try await run.pointAtCard(titled: card.title)
                try run.press("Album options", as: .popUpButton)
                try await run.settled("the card's menu to open") {
                    OpenMenu.lines() != nil
                }
                let recorder = run.recorder
                let before = SwiftUIWork(recorder)

                // Thirty steps of a point stay inside one column count.
                try await HostedResize.narrow(
                    run.window,
                    steps: 30,
                    stride: 1
                )

                let after = SwiftUIWork(recorder)
                #expect(OpenMenu.lines() == nil)
                #expect(
                    after.roots == before.roots,
                    "the window gave its hosting views new roots \(after.roots - before.roots) times"
                )
                #expect(
                    after.inputs == before.inputs,
                    "the grid's SwiftUI view gave new input \(after.inputs - before.inputs) times"
                )
                #expect(
                    after.cards == before.cards,
                    "album cards took new content \(after.cards - before.cards) times"
                )
            }
        }
    }

    @Test(
        "Resizing under an open search dropdown gives the window no new roots"
    )
    func resizeUnderSearchGivesNoNewRoots() async throws {
        let query = "zzz"
        let clock = ManualClock()
        try await FakeApp.with(
            albums: GridLibraryFixture.albums,
            searchResults: [query: .fake()],
            searchClock: clock
        ) { app in
            // The title bar places the results card after its person menu
            // appears.
            app.handle.fakeSync.syncStatus.values.owe(.fakeSynced())
            try await GridWindow.open(.landscape, on: app) { run in
                // The window reads where the search field is only while the
                // dropdown shows: open it with results that found nothing.
                let uiStore = run.target.uiStore
                try await run.withKeyFocus {
                    try await run.search(for: query)
                    try await clock.untilSleeps(begun: 1)
                    try await run.settled("the search subscription to open")
                    clock.advance(by: .milliseconds(300))
                    try await run.settled("the dropdown to open") {
                        uiStore.showSearchPopover
                    }
                    let recorder = run.recorder
                    let before = recorder.count(of: .windowRoots)
                    // Thirty steps of a point stay inside one column count.
                    try await HostedResize.narrow(
                        run.window,
                        steps: 30,
                        stride: 1
                    )
                    let roots = recorder.count(of: .windowRoots) - before
                    #expect(uiStore.showSearchPopover)
                    #expect(
                        roots == 0,
                        "the window gave its hosting views new roots \(roots) times for 30 steps"
                    )
                }
            }
        }
    }
}
