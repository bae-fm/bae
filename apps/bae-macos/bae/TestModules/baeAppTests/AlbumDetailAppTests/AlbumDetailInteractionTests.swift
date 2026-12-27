import AppKit
import FakeCore
import QuartzCore
import Testing

@testable import ShotsHarness
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// The person opens albums' details, reads them and resizes the window over
/// them, in a window of the running app.
///
/// Spec, §2.1, *How the album grid moves*: a detail opens once its page has
/// read; opening another album while a detail is open closes the old detail
/// and opens the new one under the clicked card, and the old one keeps drawing
/// its album until then; the detail on top stays where it stands as the
/// columns change. An open album's detail comes after the row of its card.
@MainActor
@Suite("Opening and switching albums' details")
struct AlbumDetailInteractionTests {
    @Test("An album of the next row moves the detail under its row")
    func anAlbumOfTheNextRowMovesTheDetail() async throws {
        try await GridWindow.openFake(.landscape, hosting: .library) { run in
            let recording = run.recording
            let rows = recording.cardRows()
            try #require(rows.count >= 2, "\(rows.count) rows of cards")
            let first = rows[0][0].title
            let sameRow = rows[0][rows[0].count - 1].title
            let nextRow = rows[1][0].title
            // How far one row of cards is below the one above it.
            let rowPitch = rows[1][0].frame.minY - rows[0][0].frame.minY
            _ = try await run.click(card: first, then: .open)
            // The next row is under the detail; scroll it into view.
            let open = try #require(recording.passes().last)
            let nextCard = try run.slot(of: nextRow, in: open)
            try await run.scroll(
                by: nextCard.minY - open.visible.minY - rowPitch
            )
            try await run.settled("the card \(nextRow) to be in view") {
                recording.card(nextRow) != nil
            }
            let id = try run.albumId(of: nextRow)

            let over = try await run.overBudget(
                .albumDetail(.switchAlbumDetailToAnotherRow),
                settling: "the detail to show \(nextRow)",
                until: { run.showsDetail(of: id) }
            ) {
                try await run.click(card: nextRow)
            }

            let moved = try #require(recording.passes().last)
            // The detail left the first row, so the next row sits right
            // under it again, and the detail is under the next row.
            let sameRowCard = try run.slot(of: sameRow, in: moved)
            let nextRowCard = try run.slot(of: nextRow, in: moved)
            let nextDetail = try #require(moved.detail)
            #expect(abs(nextRowCard.minY - sameRowCard.minY - rowPitch) <= 1)
            #expect(nextDetail.minY > nextRowCard.maxY)
            #expect(run.calls("albumHead.setId").last == id)
            #expect(try run.lists("\(nextRow) Track 1"))
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test(
        "A detail on top stays at its height as the columns change and change back",
        arguments: [CGFloat(20), 60]
    )
    func aDetailOnTopStaysThereAsTheColumnsChange(past: CGFloat) async throws {
        try await GridWindow.openFake(.landscape, hosting: .library) { run in
            let title = try #require(run.recording.cardRows().first?.first)
                .title
            try await Self.openOnTop(title, past: past, in: run)
            let before = try #require(run.recording.passes().last)
            let detail = try #require(before.detail)
            let columns = run.recording.cardRows().first?.count
            let wide = run.window.frame.width

            for width in [wide - 300, wide] {
                try await run.checkBudget(
                    .albumDetail(.resizeWindowOverAlbumDetail)
                ) {
                    AlbumGridColumnChangeTests.resize(
                        run.window,
                        toWidth: width
                    )
                    try await run.settled(
                        "the columns to change and come to rest"
                    ) {
                        let count = run.recording.cardRows().first?.count
                        return run.recording.passes().last?.motion == false
                            && (count == columns) == (width == wide)
                    }
                }
                let now = try #require(run.recording.passes().last?.detail)
                #expect(abs(now.minY - detail.minY) < 0.5)
            }
        }
    }

    @Test("A detail takes its row once it has read its album")
    func aDetailTakesItsRowOnceItHasReadItsAlbum() async throws {
        try await GridWindow.openFake(.landscape, hosting: .library) { run in
            let rows = run.recording.cardRows()
            try #require(rows.count >= 2, "\(rows.count) rows of cards")
            let first = rows[0][0].title
            let next = rows[1][0]
            let id = try run.albumId(of: first)
            run.app.line.hold(read: "AlbumHeadSubscription")

            try await run.checkBudget(.albumDetail(.openAlbumDetail)) {
                try await run.click(card: first)
                try await run.settled("core to be asked for the album")
                #expect(run.recording.passes().last?.detail == nil)
                #expect(
                    run.recording.card(next.title)?.frame.minY
                        == next.frame.minY
                )

                try await run.handOn(read: "AlbumHeadSubscription")
                try await run.settled("the detail to open") {
                    run.showsDetail(of: id)
                }
            }

            let pass = try #require(run.recording.passes().last)
            let card = try run.slot(of: first, in: pass)
            #expect(try #require(pass.detail).minY >= card.maxY)
        }
    }

    @Test("VoiceOver reads an open detail after its card's row")
    func anOpenDetailIsReadAfterItsCardsRow() async throws {
        try await GridWindow.openFake(.landscape, hosting: .library) { run in
            let rows = run.recording.cardRows()
            try #require(rows.count >= 2, "\(rows.count) rows of cards")
            let first = rows[0][0].title
            let last = rows[0][rows[0].count - 1].title
            let next = rows[1][0].title

            try await run.checkBudget(.albumDetail(.openAlbumDetail)) {
                try await run.clickAndSettle(card: last, then: .open)
            }

            let nodes = try run.nodes()
            @MainActor
            func place(of words: String) throws -> Int {
                let index = nodes.firstIndex { run.words($0).contains(words) }
                return try #require(index, "no element reads \(words)")
            }
            let read = [
                try place(of: first),
                try place(of: last),
                try place(of: "Close"),
                try place(of: next),
            ]
            #expect(read == read.sorted(), "\(read)")
        }
    }

    @Test("A moving card takes a click where it is drawn")
    func aMovingCardTakesAClickWhereItIsDrawn() async throws {
        try await GridWindow.openFake(.landscape, hosting: .library) { run in
            let rows = run.recording.cardRows()
            try #require(rows.count >= 2, "\(rows.count) rows of cards")
            let above = rows[0][0].title
            let below = rows[1][0]
            let id = try run.albumId(of: below.title)

            try await run.window.holdingMotion { clock in
                try await run.click(card: above)
                try await run.handingOnAnswers {
                    run.recording.passes().last?.motion == true
                }
                try await clock.startMotions()
                clock.advance(by: 0.1)
                let advanced = CACurrentMediaTime()
                let pass = try #require(run.recording.passes().last)
                try await run.sampleOfMotion(
                    "a sample of the detail opening",
                    on: try #require(pass.spring),
                    after: advanced
                )
                let key = try #require(
                    run.recording.key(of: below.title, in: pass)
                )
                let drawn = try #require(
                    run.recording.samples().last?.slots[key]
                )
                // The window's bottom cuts the card off.
                let shown = drawn.intersection(pass.visible)
                try #require(!shown.isEmpty, "\(drawn) is out of view")
                let place = CGPoint(x: shown.midX, y: shown.midY)
                #expect(
                    try !run.slot(of: below.title, in: pass).contains(place),
                    "the card is at its final place already"
                )
                run.viewWork.startInteraction()
                try run.click(at: place)
            }

            try await run.settled("the card's detail to open") {
                run.showsDetail(of: id)
            }
            WorkBudgets.expectWithin(
                .albumDetail(.switchAlbumDetailToAnotherRow),
                counter: run.viewWork
            )
            #expect(run.calls("albumHead.setId").last == id)
        }
    }

    @Test("A card's options button opens its menu while a detail closes")
    func theOptionsButtonOpensItsMenuWhileADetailCloses() async throws {
        try await GridWindow.openFake(.landscape, hosting: .library) { run in
            let row = try #require(run.recording.cardRows().first)
            try #require(row.count >= 2, "\(row.count) cards in a row")
            let open = row[0].title
            let id = try run.albumId(of: open)
            try await run.click(card: open)
            try await run.settled("the card's detail to open") {
                run.showsDetail(of: id)
            }
            let button = try await run.optionsButton(ofCard: row[1].title)

            // The menu takes the Mac's key focus for its life.
            try await run.withKeyFocus {
                try await run.window.holdingMotion { clock in
                    try await run.click(card: open)
                    try await run.handingOnAnswers {
                        run.recording.passes().last?.motion == true
                    }
                    try await clock.startMotions()
                    run.viewWork.startInteraction()
                    try run.click(at: CGPoint(x: button.midX, y: button.midY))
                    try await run.handingOnAnswers { OpenMenu.lines() != nil }
                    WorkBudgets.expectWithin(
                        .libraryGrid(.openCardOptionsMenu),
                        counter: run.viewWork
                    )
                }
            }

            #expect(run.calls("albumHead.setId").last == id)
        }
    }

    @Test("The detail open before stays until the next one has read its album")
    func theDetailOpenBeforeStaysUntilTheNextHasRead() async throws {
        try await GridWindow.openFake(.landscape, hosting: .library) { run in
            let row = try #require(run.recording.cardRows().first)
            try #require(row.count >= 2, "\(row.count) cards in a row")
            let first = row[0].title
            let second = row[1].title
            _ = try await run.click(card: first, then: .open)
            let detail = try #require(run.recording.passes().last?.detail)
            let id = try run.albumId(of: second)
            run.app.line.hold(read: "AlbumHeadSubscription")

            let clicked = run.recording.passes().count
            try await run.checkBudget(.albumDetail(.switchAlbumDetailInRow)) {
                try await run.click(card: second)
                try await run.settled("core to be asked for the album")
                #expect(run.recording.passes().last?.detail == detail)
                #expect(try run.lists("\(first) Track 1"))

                try await run.handOn(read: "AlbumHeadSubscription")
                try await run.settled("the detail to show \(second)") {
                    run.showsDetail(of: id)
                }
            }

            #expect(try run.lists("\(second) Track 1"))
            #expect(try !run.lists("\(first) Track 1"))
            // The detail never leaves the row on the way.
            #expect(
                run.recording.passes().dropFirst(clicked)
                    .allSatisfy { $0.detail != nil }
            )
        }
    }

    /// Opens the album of the card titled `title`, and scrolls its detail
    /// `past` points above the top of the view.
    static func openOnTop(
        _ title: String,
        past: CGFloat,
        in run: GridWindow
    ) async throws {
        _ = try await run.click(card: title, then: .open)
        let open = try #require(run.recording.passes().last)
        let detail = try #require(open.detail)
        try await run.scroll(by: detail.minY - open.visible.minY + past)
        let scrolled = try #require(run.recording.passes().last)
        try #require(
            try #require(scrolled.detail).minY < scrolled.visible.minY,
            "the detail is not on top"
        )
    }
}
