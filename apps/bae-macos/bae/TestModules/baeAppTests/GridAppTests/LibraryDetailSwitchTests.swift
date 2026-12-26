import BaeKit
import Foundation
import QuartzCore
import Testing

@testable import ShotsHarness
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport
@testable import baeWorkBudgets

/// The person opens another album while a detail is open, in a window of the
/// running app, with events sent to the window, read from the app's own
/// recording of its grid (`MotionRecording`). One rule holds for every
/// switch: the old detail closes and the new one opens under the clicked
/// card, both on one spring, and the clicked card stays where it stands on
/// screen. In the same row the detail's slot stays and shows the new album;
/// in another row the old slot shrinks while the new one grows, and no
/// panel ever moves between rows.
///
/// Spec, §2.1, *How the album grid moves*: "When the person opens another
/// album while a detail is open, the old detail closes and the new detail
/// opens under the clicked card, both on the same spring, and the clicked
/// card stays where it stands on screen." and "No detail moves between
/// rows."
@MainActor
@Suite("Switching the open detail")
struct LibraryDetailSwitchTests {
    /// Spec: "When the new album's card is in the old detail's row, the
    /// detail's slot stays and shows the new album, and its height moves on
    /// the spring." The switch stays within its view work budget, the
    /// detail shows the new album's tracks, and core is asked for it.
    @Test(
        "Another album of the same row takes the slot",
        arguments: GridWindowSize.allCases
    )
    func anotherAlbumOfTheSameRowTakesTheSlot(size: GridWindowSize)
        async throws
    {
        try await GridWindow.openFake(size, hosting: .library) { run in
            let first = try #require(run.recording.cardRows().first)
            let opened = first[0].title
            let other = first[1].title
            let opening = try await run.click(
                card: opened,
                then: .open
            )
            let open = try #require(opening.passes.last)
            let detail = try #require(open.detail)
            let openedCard = try run.slot(of: opened, in: open)
            let id = try run.albumId(of: other)
            let (switched, over) = try await run.switching(
                to: other,
                counting: .switchAlbumDetailInRow
            )
            let after = try #require(switched.change.passes.last)
            #expect(abs(try #require(after.detail).minY - detail.minY) <= 1)
            #expect(
                abs(try run.slot(of: opened, in: after).minY - openedCard.minY)
                    <= 1
            )
            #expect(run.calls("albumHead.setId").last == id)
            #expect(try run.lists("\(other) Track 1"))
            #expect(try !run.lists("\(opened) Track 1"))
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            var found = switched.clickedCardMoves()
            let keys = Set(
                switched.samples.flatMap { $0.slots.keys }
                    .filter { $0.hasPrefix("detail") }
            )
            if keys.count != 1 {
                found.append(
                    "the detail has \(keys.count) slots, not one: \(keys.sorted())"
                )
            }
            found += switched.panelMovesFromItsCard(
                clicked: switched.clickedKey
            )
            #expect(
                found.isEmpty,
                "\(found.prefix(8).joined(separator: " / "))"
            )
        }
    }

    /// Spec: "A detail fades in as it grows open", and the slot that stays
    /// for another album of its row keeps its fade: its opacity goes on from
    /// where it stands.
    @Test("A detail that takes a fading slot is as faded as the slot")
    func aDetailThatTakesAFadingSlotIsAsFadedAsTheSlot() async throws {
        try await GridWindow.openFake(.landscape, hosting: .library) { run in
            let cards = try #require(run.recording.cardRows().first)
            let first = cards[0].title
            let other = cards[1].title
            let slot = "detail(\"\(try run.albumId(of: first))\")"
            let otherId = try run.albumId(of: other)
            let answers = try #require(run.fake, "the window has no fake core")
                .line
            try await run.holdingMotion { clock in
                try await run.click(card: first)
                try await run.handingOnAnswers {
                    let pass = run.recording.passes().last
                    return pass?.openDetail == slot && pass?.motion == true
                }
                try await clock.startMotions()
                clock.advance(by: 0.1)
                let fading = try await run.opacity(
                    of: slot,
                    "a detail that fades in"
                )
                #expect(fading > 0 && fading < 1, "the slot is at \(fading)")

                let counter = run.viewWork
                let samples = run.recording.samples().count
                try await run.counting(
                    "a click on another card while a detail opens",
                    counter: counter
                ) {
                    try await run.click(card: other)
                    // The page asks for its four reads at once, so the fake
                    // owes nothing only when the app has taken all four.
                    try await run.handingOnAnswers {
                        run.calls("albumHead.setId").last == otherId
                            && answers.isSettled
                    }
                    // Returns once a sample shows the motion from now on,
                    // the last of the samples checked below.
                    _ = try await run.opacity(
                        of: slot,
                        "the slot that is taken"
                    )
                    let shown = run.recording.samples().dropFirst(samples)
                        .map { $0.opacities[slot] }
                    #expect(
                        shown.allSatisfy { opacity in
                            opacity.map { abs($0 - fading) < 0.1 } ?? false
                        },
                        "the slot was at \(fading), then at \(shown)"
                    )
                    clock.release()
                    try await run.settled("the detail to show \(other)") {
                        run.showsDetail(of: otherId)
                    }
                }
                let over = WorkBudgets.overBudget(
                    .switchAlbumDetailInRow,
                    counter: counter
                )
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
            // The grid's last pass comes as the fade ends, and the samples
            // after it show the slot with no spring on it.
            try await run.recording.samplesCatchUp()
            #expect(run.recording.samples().last?.opacities[slot] == 1)
            #expect(try run.lists("\(other) Track 1"))
        }
    }

    /// Spec: "When the card is in another row, the old slot shrinks while the
    /// new one grows, and the rows between them move by the difference."
    @Test(
        "Another row closes the old detail while the new one opens",
        arguments: GridWindowSize.allCases
    )
    func anotherRowClosesTheOldDetailWhileTheNewOneOpens(size: GridWindowSize)
        async throws
    {
        try await GridWindow.openFake(size, hosting: .library) { run in
            let rows = run.recording.cardRows()
            // The detail of the second row's album is open; the first row's
            // album, above it, is clicked.
            _ = try await run.click(
                card: rows[1][0].title,
                then: .open
            )
            let switched = try await run.switching(to: rows[0][0].title)
            var found = switched.clickedCardMoves()
            found += switched.panelMovesFromItsCard(
                clicked: switched.clickedKey
            )
            found += switched.opensAndClosesTogether()
            #expect(
                found.isEmpty,
                "\(found.prefix(8).joined(separator: " / "))"
            )
        }
    }

    /// Spec: "When the old detail is above the view, it closes there, and
    /// only the new detail's opening shows."
    @Test(
        "An old detail above the view closes there and only the opening shows",
        arguments: GridWindowSize.allCases
    )
    func oldDetailAboveTheViewClosesThereAndOnlyTheOpeningShows(
        size: GridWindowSize
    ) async throws {
        try await GridWindow.openFake(size, hosting: .library) { run in
            let recording = run.recording
            let first = try #require(recording.cardRows().first?.first)
            _ = try await run.click(
                card: first.title,
                then: .open
            )
            // Scroll until the open detail stands above the view.
            let pass = try #require(recording.passes().last)
            let detail = try #require(pass.detail)
            try await run.scroll(by: detail.maxY - pass.visible.minY + 60)
            try await Wait.until("the detail to scroll out of view") {
                guard let pass = recording.passes().last,
                    let detail = pass.detail
                else { return false }
                return detail.maxY < pass.visible.minY
            }
            let rows = recording.cardRows()
            let middle = try #require(rows[rows.count / 2].first)
            let switched = try await run.switching(to: middle.title)
            var found = switched.clickedCardMoves()
            found += switched.panelMovesFromItsCard(
                clicked: switched.clickedKey
            )
            found += switched.oldDetailStaysOutOfView()
            #expect(
                found.isEmpty,
                "\(found.prefix(8).joined(separator: " / "))"
            )
        }
    }
}

extension GridWindow {
    /// Clicks the card titled `title` while a detail is open and waits for
    /// the app to announce the switch.
    func switching(to title: String) async throws -> Switch {
        let before = recording.passes().last
        let key = try slotKey(ofCard: title, in: before)
        let change = try await click(
            card: title,
            then: .open
        )
        return Switch(change: change, before: before, clickedKey: key)
    }

    /// Clicks the card titled `title` while a detail is open, waits for the
    /// app to settle with its album open, and returns the switch with each
    /// view type over the budget of `interaction`.
    func switching(
        to title: String,
        counting interaction: baeWorkBudgets.Interaction
    ) async throws -> (Switch, over: [String]) {
        let before = recording.passes().last
        let key = try slotKey(ofCard: title, in: before)
        let id = try albumId(of: title)
        let (change, over) = try await self.change(
            counting: interaction,
            settling: "the detail to show \(title)",
            until: { showsDetail(of: id) },
            { try await click(card: title) }
        )
        return (Switch(change: change, before: before, clickedKey: key), over)
    }

    /// The opacity on screen of the slot named `slot`, once a sample shows
    /// after now the motion of the grid's last pass, which `what` names.
    func opacity(of slot: String, _ what: String) async throws -> Double {
        let spring = try #require(
            recording.passes().last?.spring,
            "\(what) has no spring"
        )
        CATransaction.flush()
        let now = CACurrentMediaTime()
        try await sampleOfMotion(what, on: spring, after: now)
        return try #require(recording.samples().last?.opacities[slot])
    }

    /// The key of the slot that `pass` draws the card titled `title` in.
    private func slotKey(
        ofCard title: String,
        in pass: MotionRecording.Pass?
    ) throws -> String {
        let card = try #require(recording.card(title))
        let key = pass.flatMap { pass in
            pass.slots.first {
                $0.key.hasPrefix("album") && $0.value == card.frame
            }?
            .key
        }
        return try #require(key, "no slot for \(title)")
    }
}

/// What the grid did for one click on a card while a detail was open.
struct Switch {
    let change: RecordedChange
    let before: MotionRecording.Pass?
    let clickedKey: String
    /// What the screen showed of the grid through the switch.
    var samples: [MotionRecording.Sample] { change.samples }

    /// The frames where the clicked card is not where it stood. Spec: "the
    /// clicked card stays where it stands on screen".
    func clickedCardMoves() -> [String] {
        guard let before else { return ["no pass ran before the click"] }
        return bridgeMotionHeldItemStays(
            frames: samples.frames.map(\.view),
            held: before.cardName(ofSlot: clickedKey),
            before: before.frame.view,
            after: before.frame.view
        )
    }

    /// The frames where the detail that stays open is anywhere but at the
    /// distance below the clicked card that it ends at: a panel moves with
    /// its row and never between rows. Spec: "No detail moves between rows."
    func panelMovesFromItsCard(clicked: String) -> [String] {
        guard let last = change.passes.last,
            let open = last.slots.filter({ $0.key.hasPrefix("detail") })
                .max(by: { $0.value.height < $1.value.height }),
            let card = last.slots[clicked]
        else { return [] }
        let gap = open.value.minY - card.maxY
        return samples.compactMap { sample in
            guard let panel = sample.slots[open.key], panel.height > 2,
                let own = sample.slots[clicked]
            else { return nil }
            let distance = panel.minY - own.maxY
            return abs(distance - gap) > 3
                ? "\(open.key) stands \(Int(distance)) below the clicked card at \(String(format: "%.3f", sample.time)), not \(Int(gap)) (offset \(Int(sample.offset)))"
                : nil
        }
    }

    /// The old detail shrinks while the new one grows on the same frames:
    /// at each frame the share the old has closed equals the share the new
    /// has opened. Spec: "When the card is in another row, the old slot
    /// shrinks while the new one grows".
    func opensAndClosesTogether() -> [String] {
        let keys = Set(
            samples.flatMap { $0.slots.keys }
                .filter { $0.hasPrefix("detail") }
        )
        guard keys.count == 2, let start = before else {
            return ["the switch has \(keys.count) detail slots, not two"]
        }
        guard let old = keys.first(where: { start.slots[$0] != nil }),
            let new = keys.first(where: { $0 != old }),
            let oldHeight = start.slots[old]?.height,
            let newHeight = change.passes.last?.slots[new]?.height,
            newHeight > 40
        else { return ["the switch's slots are not an old and a new one"] }
        return samples.compactMap { sample in
            let closed = 1 - (sample.slots[old]?.height ?? 0) / oldHeight
            let opened = (sample.slots[new]?.height ?? 0) / newHeight
            return abs(closed - opened) > 0.08
                ? "at \(String(format: "%.3f", sample.time)) the old detail has closed \(Int(closed * 100))% and the new one opened \(Int(opened * 100))%"
                : nil
        }
    }

    /// No frame draws the old detail in view: it closes above the view.
    /// Spec: "When the old detail is above the view, it closes there, and
    /// only the new detail's opening shows."
    func oldDetailStaysOutOfView() -> [String] {
        guard let start = before, let old = start.detail else { return [] }
        return samples.compactMap { sample in
            guard
                let slot = sample.slots.first(where: {
                    $0.key.hasPrefix("detail") && $0.value.height > 2
                        && abs($0.value.minY - old.minY) < 1
                })?
                .value
            else { return nil }
            return slot.maxY > sample.visible.minY
                ? "the old detail shows in view at \(String(format: "%.3f", sample.time))"
                : nil
        }
    }
}
