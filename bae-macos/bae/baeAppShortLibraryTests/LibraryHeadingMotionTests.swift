import Foundation
import QuartzCore
import Testing

@testable import bae

/// The library's heading above the grid moves with the grid's changes, read
/// from the app's own recording of its window (`MotionRecording`), over a
/// list of six albums: two rows of cards, which fill less than the window.
/// The person opens an album, scrolls the open detail up until the heading
/// has collapsed, and closes the album with a click on its card. The closed
/// rows are shorter than the window, so the grid comes back to the top of
/// its content and the heading opens again: it moves on the same passes as
/// the cards, as far along its way as they are on theirs, and nothing moves
/// once the cards have come to rest.
///
/// Spec, §2.1, *How the album grid moves*: "Every change of the album grid's
/// rows is one motion. When the change begins, the grid works out where every
/// card and detail ends, and how far the heading above the grid collapses
/// there." and "Nothing moves after that spring comes to rest: the grid never
/// corrects a card's place, the scroll offset or the heading once a change
/// has settled."
@MainActor
@Suite("The heading moves with the grid's changes")
struct LibraryHeadingMotionTests {
    @Test(
        "Closing an album on a short list opens the heading with the cards",
        arguments: GridWindowSize.allCases
    )
    func closingOnAShortListOpensTheHeadingWithTheCards(size: GridWindowSize)
        async throws
    {
        try await GridWindow.open(size) { run in
            let closing = try await run.closeScrolledDetail()
            let before = try #require(closing.change.before)
            let end = try #require(closing.change.passes.last)
            let start = try #require(before.heading)
            let rested = try #require(end.heading)
            // The closed rows fill less than the window: the grid ends at the
            // top of its content, with the heading open.
            #expect(end.offset < 0.5, "the grid ends at \(end.offset)")
            #expect(
                rested.minY - start.minY > 20,
                "the heading moves from \(start) to \(rested)"
            )
            let found =
                Self.headingAfterRest(closing.change.passes)
                + Self.headingWithCards(
                    closing.change.passes,
                    card: closing.below,
                    before: before,
                    end: end
                )
            #expect(
                found.isEmpty,
                "\(found.count) passes: \(found.prefix(6).joined(separator: " / "))"
            )
        }
    }

    /// No pass after the last pass of the motion moves the heading. Spec:
    /// "Nothing moves after that spring comes to rest: the grid never
    /// corrects a card's place, the scroll offset or the heading once a
    /// change has settled."
    static func headingAfterRest(_ passes: [MotionRecording.Pass]) -> [String] {
        guard let last = passes.lastIndex(where: \.motion),
            let rest = passes[last].heading
        else { return ["no pass of the change ran a motion"] }
        return passes[(last + 1)...]
            .compactMap { pass in
                guard let heading = pass.heading,
                    GridMotionChecks.distance(heading, rest) > 0.5
                else { return nil }
                return
                    "\(GridMotionChecks.at(pass)): the heading moved from \(rest) to \(heading) after the motion, offset \(Int(pass.offset))"
            }
    }

    /// On each pass of the motion, the heading has come as far along its way
    /// as the card `card` has along its own, within 4%: they move on one
    /// spring, in the same frames, and more than one pass shows the heading
    /// on its way. Spec: "The grid moves whatever the offset cannot absorb,
    /// and the heading, on the change's own spring, in the same motion."
    static func headingWithCards(
        _ passes: [MotionRecording.Pass],
        card: String,
        before: MotionRecording.Pass,
        end: MotionRecording.Pass
    ) -> [String] {
        guard let headingFrom = before.heading?.minY,
            let headingTo = end.heading?.minY,
            let cardFrom = GridMotionChecks.slot(card, in: before)?.minY,
            let cardTo = GridMotionChecks.slot(card, in: end)?.minY,
            abs(headingTo - headingFrom) > 20, abs(cardTo - cardFrom) > 20
        else {
            return [
                "the heading or \(card) does not move: the heading from \(String(describing: before.heading)) to \(String(describing: end.heading)), the card from \(String(describing: GridMotionChecks.slot(card, in: before))) to \(String(describing: GridMotionChecks.slot(card, in: end)))"
            ]
        }
        var found: [String] = []
        var onItsWay = 0
        for pass in passes where pass.motion {
            guard let heading = pass.heading?.minY,
                let cardY = GridMotionChecks.slot(card, in: pass)?.minY
            else { continue }
            let headingShare =
                (heading - headingFrom) / (headingTo - headingFrom)
            let cardShare = (cardY - cardFrom) / (cardTo - cardFrom)
            if headingShare > 0.02, headingShare < 0.98 {
                onItsWay += 1
            }
            if abs(headingShare - cardShare) > 0.04 {
                found.append(
                    "\(GridMotionChecks.at(pass)): the heading has come \(Int(headingShare * 100))% of its way and \(card) \(Int(cardShare * 100))%"
                )
            }
        }
        if onItsWay < 2 {
            found.append(
                "the heading shows on its way on \(onItsWay) passes of the motion"
            )
        }
        return found
    }
}

/// A detail closed after the person scrolled it up past the heading's
/// collapse: the recording of the close, and the card of the second row,
/// which the close moves.
struct ScrolledDetailClose {
    let change: RecordedChange
    let below: String
}

extension GridWindow {
    /// Opens the first album, scrolls until the heading has collapsed and
    /// the album's card still shows in part, and closes the album with a
    /// click on the part of its card that shows.
    func closeScrolledDetail() async throws -> ScrolledDetailClose {
        let rows = recording.cardRows()
        let first = try #require(rows.first?.first)
        let second = try #require(rows.dropFirst().first?.first)
        let openId = try albumId(of: first.title)
        let secondId = try albumId(of: second.title)
        let below = try #require(
            recording.passes().last
                .flatMap { GridMotionChecks.card(ofAlbum: secondId, in: $0) }?
                .key
        )
        _ = try await click(
            card: first.title,
            expecting: { .detailOpened(albumId: $0) }
        )
        try await scroll(by: 120)
        let scrolled = try #require(recording.passes().last)
        try #require(
            scrolled.offset >= HeaderCollapse.trackDistance,
            "the grid scrolled to \(scrolled.offset), short of the heading's collapse"
        )
        let card = try #require(
            GridMotionChecks.card(ofAlbum: openId, in: scrolled)?.frame
                .intersection(scrolled.visible),
            "the open album's card is out of view"
        )
        try #require(card.height > 20, "too little of the card shows: \(card)")
        let time = CACurrentMediaTime()
        let mark = recording.mark()
        try click(at: CGPoint(x: card.midX, y: card.midY))
        try await recording.waitFor(
            .detailClosed(albumId: openId),
            since: mark
        )
        try await recording.picturesCatchUp()
        let passes = recording.passes()
        return ScrolledDetailClose(
            change: RecordedChange(
                before: passes.last { $0.time < time },
                frames: recording.frames().filter { $0.time >= time },
                passes: passes.filter { $0.time >= time }
            ),
            below: below
        )
    }
}
