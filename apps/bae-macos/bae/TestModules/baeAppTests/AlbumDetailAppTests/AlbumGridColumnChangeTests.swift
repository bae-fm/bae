import AppKit
import BaeKit
import QuartzCore
import Testing

@testable import AlbumGrid
@testable import MacComponents
@testable import ShotsHarness
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport

/// The person resizes the window across a column count, in a window of the
/// running app, read from the app's own recording of its grid
/// (`MotionRecording`). At two scroll places and both window sizes:
/// - the column change runs on its spring until the spring settles, and every
///   frame, the frames at rest included, shows each card in view before and
///   after the change on the straight path between its places, as far along it
///   as the spring has come;
/// - the card on top stays at its place on screen, where the content allows;
/// - a change that comes while a slide still runs starts from where the cards
///   stand: no card jumps.
///
/// Spec, §2.1, *How the album grid moves*: "the grid moves every card and
/// detail from where it stands to where the new rows put it, on the change's
/// spring" and "A change that comes while a motion runs starts from where the
/// cards stand."
@MainActor
@Suite("The grid's column change", .serialized)
struct AlbumGridColumnChangeTests {
    @Test("At the middle", arguments: GridWindowSize.allCases)
    func atTheMiddle(size: GridWindowSize) async throws {
        try await slide(at: .middle, in: size)
    }

    @Test("At the end", arguments: GridWindowSize.allCases)
    func atTheEnd(size: GridWindowSize) async throws {
        try await slide(at: .end, in: size)
    }

    @Test(
        "A second change during the slide, at the middle",
        arguments: GridWindowSize.allCases
    )
    func secondChangeAtTheMiddle(size: GridWindowSize) async throws {
        try await retarget(at: .middle, in: size)
    }

    @Test(
        "A second change during the slide, at the end",
        arguments: GridWindowSize.allCases
    )
    func secondChangeAtTheEnd(size: GridWindowSize) async throws {
        try await retarget(at: .end, in: size)
    }

    @Test("A card that widens as it leaves draws its words at its new width")
    func aLeavingCardsWordsTakeItsWidth() async throws {
        try await GridWindow.openFake(.landscape, hosting: .library) { run in
            try await run.scroll(to: .middle)
            let content = try #require(run.window.contentView)
            let document = try #require(
                content.firstDescendant(ofType: AlbumGridDocumentView.self)
            )
            let narrow = try #require(
                content.firstDescendant(ofType: MacAlbumTile.self)
            )
            .bounds.width
            // The cards the grid builds no more and keeps while they leave.
            @MainActor
            func leaving() -> [MacAlbumTile] {
                document.slots.compactMap { id, slot in
                    guard !document.builtIds.contains(id),
                        case .card(let card, _) = slot
                    else { return nil }
                    return card
                }
            }
            // The clock stands, so a card that leaves stays. The smallest
            // window builds few enough rows that cards in view leave them.
            try await run.window.holdingMotion { _ in
                Self.resize(
                    run.window,
                    toWidth: MainWindow.minSize.width,
                    height: MainWindow.minSize.height
                )
                try await Wait.untilIdle(
                    before: .now.advanced(by: .seconds(5)),
                    file: #filePath,
                    line: #line
                ) { !leaving().isEmpty }
                for card in leaving() {
                    #expect(card.bounds.width > narrow)
                    #expect(
                        card.title.frame.width == card.cardLayout.title.width,
                        "\(card.props.title) is \(card.bounds.width) wide"
                    )
                }
            }
        }
    }

    /// The width that crosses a column count from `size`: a wide window
    /// narrows, and the narrowest widens.
    private static func crossing(_ size: GridWindowSize) -> CGFloat {
        size.size.width > 1_000 ? size.size.width - 300 : size.size.width + 300
    }

    static func resize(
        _ window: NSWindow,
        toWidth width: CGFloat,
        height: CGFloat? = nil
    ) {
        let frame = window.frame
        window.setFrame(
            CGRect(
                x: frame.minX,
                y: frame.minY,
                width: width,
                height: height ?? frame.height
            ),
            display: true
        )
    }

    /// A card's frame in the grid's visible area, which the recording gives
    /// for every pass and sample whatever the scroll offset.
    private static func seen(
        _ key: String,
        in facts: some GridFacts
    ) -> CGRect? {
        GridMotionChecks.slot(key, in: facts)
    }

    private func slide(
        at place: GridWindow.Place,
        in size: GridWindowSize
    ) async throws {
        try await GridWindow.openFake(size, hosting: .library) { run in
            try await run.scroll(to: place)
            let before = try #require(run.recording.passes().last)
            let columns = GridMotionChecks.topRow(before).count
            let change = try await run.change(
                until: { GridMotionChecks.topRow($0).count != columns }
            ) {
                Self.resize(run.window, toWidth: Self.crossing(size))
            }
            let after = try #require(change.passes.last)
            var found = Self.springRuns(change.passes)
            found += bridgeMotionItemsFollowPath(
                frames: change.samples.frames.map(\.view),
                before: before.frame.view,
                after: after.frame.view,
                shares: try change.springShares
            )
            // The card on top stays where it stands on screen, where the
            // content allows: not at the end of the list.
            if place == .middle {
                found += Self.topCardStays(before, after)
            }
            found += bridgeMotionScrollInsideContent(
                frames: change.samples.frames.map(\.view)
            )
            #expect(
                found.isEmpty,
                """
                \(place): \(found.count) problems: \(found.prefix(8).joined(separator: " / "))
                before: \(GridMotionChecks.timeline([before]))
                passes:
                \(GridMotionChecks.timeline(change.passes))
                """
            )
        }
    }

    /// The motion of `passes` runs on its spring until the spring settles:
    /// the first pass at rest after the last pass on the spring comes no
    /// sooner than the spring's settling time after that spring began, less
    /// 50 ms for the time between the spring's begin and the moment the
    /// pass reads the clock.
    fileprivate static func springRuns(
        _ passes: [MotionRecording.Pass]
    ) -> [String] {
        guard let last = passes.lastIndex(where: { $0.spring != nil }),
            let spring = passes[last].spring
        else { return ["no pass laid the cards out on a spring"] }
        guard
            let rest = passes[(last + 1)...].first(where: { !$0.motion })
        else { return ["the motion came to no rest"] }
        let settles = BridgeSpring.rows.spring.settlingDuration
        let ran = rest.time - spring.start
        return ran >= settles - 0.05
            ? []
            : [
                "the motion came to rest \(Int(ran * 1000)) ms after its spring began, which settles in \(Int(settles * 1000)) ms"
            ]
    }

    private static func topCardStays(
        _ before: MotionRecording.Pass,
        _ after: MotionRecording.Pass
    ) -> [String] {
        guard let top = GridMotionChecks.topCard(before),
            let was = seen(top.key, in: before)
        else { return ["no card stood on top before the change"] }
        guard let now = seen(top.key, in: after) else {
            return ["the card on top, \(top.key), is out of view after it"]
        }
        return abs(was.minY - now.minY) > 1
            ? [
                "the card on top stood at \(was.minY) and stands at \(now.minY)"
            ] : []
    }

    private func retarget(
        at place: GridWindow.Place,
        in size: GridWindowSize
    ) async throws {
        try await GridWindow.openFake(size, hosting: .library) { run in
            try await run.scroll(to: place)
            let before = try #require(run.recording.passes().last)
            let columns = GridMotionChecks.topRow(before).count
            let began = CACurrentMediaTime()
            Self.resize(run.window, toWidth: Self.crossing(size))
            // The slide is under way: two frames have shown the cards on the
            // spring, the later more than 50 ms after it began, so the
            // second change comes while the cards move and the jump check
            // reads their speed from the two, however few frames the machine
            // draws.
            try await Wait.until("two frames to show the slide partway") {
                // The samples come first: the wait looks again at each
                // sample, and none tells it of the spring's begin.
                let samples = run.recording.samples()
                guard
                    let start = run.recording.passes()
                        .last(where: { $0.time > began })?
                        .spring?
                        .begin.time
                else { return false }
                let moving = samples.filter { $0.motion && $0.time >= start }
                return moving.count >= 2
                    && moving.last.map { $0.time > start + 0.05 }
                        == true
            }
            let second = CACurrentMediaTime()
            Self.resize(run.window, toWidth: size.size.width)
            try await Wait.until("the grid to rest in its first columns") {
                guard let pass = run.recording.passes().last else {
                    return false
                }
                return pass.time > second && !pass.motion
                    && GridMotionChecks.topRow(pass).count == columns
            }
            try await run.recording.samplesCatchUp()
            let samples = run.recording.samples().filter { $0.time >= began }
            let recorded = run.recording.passes()
            var found = Self.springRuns(recorded.filter { $0.time > second })
            found += bridgeMotionScrollInsideContent(
                frames: samples.frames.map(\.view)
            )
            found += Self.jumps(samples, at: second)
            #expect(
                found.isEmpty,
                "\(place): \(found.count) problems: \(found.prefix(8).joined(separator: " / "))"
            )
        }
    }
}

extension AlbumGridColumnChangeTests {
    /// A change that comes at `time` starts from where the cards stand: in
    /// the first sample after it, no card moves more than 40 points past
    /// three times as far as its speed between the last two samples before
    /// it carries it in the time to that sample. A main thread that lays
    /// out the change for several display frames shows no sample in that
    /// time, so the next sample shows the cards that much farther. A card
    /// that had not moved yet may start moving from its place with the
    /// speed the change carries, which the first sample after the change
    /// does not show.
    fileprivate static func jumps(
        _ samples: [MotionRecording.Sample],
        at time: CFTimeInterval
    ) -> [String] {
        let earlier = samples.filter { $0.time < time }
        guard let last = earlier.last, earlier.count > 1 else {
            return ["no two samples before the second change"]
        }
        let before = earlier[earlier.count - 2]
        guard let next = samples.first(where: { $0.time >= time }) else {
            return ["no sample after the second change"]
        }
        // How many of the gaps between the last two samples before the
        // change the gap to the first sample after it spans.
        let gaps = max(1, (next.time - last.time) / (last.time - before.time))
        return GridMotionChecks.cards(next).keys
            .compactMap { key in
                guard let was = seen(key, in: last),
                    let now = seen(key, in: next)
                else { return nil }
                let carried =
                    seen(key, in: before)
                    .map { GridMotionChecks.distance($0, was) }
                    ?? 0
                let moved = GridMotionChecks.distance(was, now)
                return moved > 3 * carried * gaps + 40
                    ? "\(GridMotionChecks.at(next)): \(key) jumped from \(was) to \(now), after moving \(Int(carried)) in the \(Int((last.time - before.time) * 1000)) ms before, and \(Int((next.time - last.time) * 1000)) ms from the last sample before the change"
                    : nil
            }
    }
}
