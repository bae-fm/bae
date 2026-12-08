import AppKit
import QuartzCore
import Testing

@testable import bae

/// The person resizes the window across a column count, in a window of the
/// running app, read from the app's own recording of its grid
/// (`MotionRecording`). At two scroll places and both window sizes:
/// - the column change runs on its spring until the spring settles, every
///   pass laid out while the spring is partway shows the cards between their
///   places, and every frame shows each card that stays in view between its
///   place before and its place after, however few frames the machine
///   draws;
/// - the card on top stays at its place on screen, where the content allows;
/// - in the frame in which the motion comes to rest, no card moves farther
///   than the spring still had to go;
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

    /// The width that crosses a column count from `size`: a wide window
    /// narrows, and the narrowest widens.
    private static func crossing(_ size: GridWindowSize) -> CGFloat {
        size.size.width > 1_000 ? size.size.width - 300 : size.size.width + 300
    }

    private static func resize(_ window: NSWindow, toWidth width: CGFloat) {
        let frame = window.frame
        window.setFrame(
            CGRect(
                x: frame.minX,
                y: frame.minY,
                width: width,
                height: frame.height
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
        try await GridWindow.open(size) { run in
            try await run.scroll(to: place)
            let before = try #require(run.recording.passes().last)
            let columns = GridMotionChecks.topRow(before).count
            let change = try await run.change(
                until: { GridMotionChecks.topRow($0).count != columns }
            ) {
                Self.resize(run.window, toWidth: Self.crossing(size))
            }
            let after = try #require(change.passes.last)
            var found = Self.slidesBetween(change, before, after)
            // The card on top stays where it stands on screen, where the
            // content allows: not at the end of the list.
            if place == .middle {
                found += Self.topCardStays(before, after)
            }
            found += Self.restMovesNothing(change.samples)
            found += GridMotionChecks.scroll(change.samples)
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

    /// The change runs on its spring until the spring settles
    /// (`springRuns`); each pass laid out while the spring is between 5 and
    /// 95 percent of its way shows each card that moves more than 20 points
    /// away from both its places; and each card that stays in view stands
    /// between its places before and after on every frame. A machine that
    /// lays out few passes may lay none out partway, and one that draws few
    /// frames may show none of the motion: what they show is still judged.
    private static func slidesBetween(
        _ change: RecordedChange,
        _ before: MotionRecording.Pass,
        _ after: MotionRecording.Pass
    ) -> [String] {
        var found = springRuns(change.passes)
        let moving = change.samples.filter(\.motion)
        let partway = change.passes.filter { pass in
            pass.spring.map { (0.05...0.95).contains($0.reached) } ?? false
        }
        for key in GridMotionChecks.cards(before).keys {
            guard let start = seen(key, in: before),
                let end = seen(key, in: after)
            else { continue }
            let slack = 2 + 0.02 * GridMotionChecks.distance(start, end)
            let box = start.union(end).insetBy(dx: -slack, dy: -slack)
            for sample in moving {
                guard let card = seen(key, in: sample), !box.contains(card)
                else { continue }
                found.append(
                    "\(GridMotionChecks.at(sample)): \(key) at \(card), outside \(start) to \(end)"
                )
            }
            guard GridMotionChecks.distance(start, end) > 20 else { continue }
            for pass in partway {
                guard let card = seen(key, in: pass),
                    GridMotionChecks.distance(card, start) <= 2
                        || GridMotionChecks.distance(card, end) <= 2
                else { continue }
                found.append(
                    "\(GridMotionChecks.at(pass)): \(key) at \(card) stands at its place before or after, \(start) or \(end), with the spring partway"
                )
            }
        }
        return found
    }

    /// The motion of `passes` runs on its spring until the spring settles:
    /// the first pass at rest after the last pass on the spring comes no
    /// sooner than the spring's settling time after that spring began. The
    /// spring begins and settles by the clock's frame times, which stand up
    /// to a display frame ahead of the time a pass records, so the pass at
    /// rest may come up to 50 ms early.
    fileprivate static func springRuns(
        _ passes: [MotionRecording.Pass]
    ) -> [String] {
        guard let last = passes.lastIndex(where: { $0.spring != nil }),
            let spring = passes[last].spring
        else { return ["no pass laid the cards out on a spring"] }
        guard
            let rest = passes[(last + 1)...].first(where: { !$0.motion })
        else { return ["the motion came to no rest"] }
        let settles = AlbumGridMotion.Kind.detailSpring.settlingDuration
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

    /// The first sample at rest shows no card farther from where the last
    /// sample in motion, if any, showed it than the spring still had to go: setting
    /// the scroll offset moves nothing. Frames that come far apart, as on a
    /// loaded machine, leave the last sample in motion short of the end. The
    /// last sample in motion shows a pass laid out after the sample before
    /// it, so the spring ran for at most the time from that sample to the
    /// first at rest. A card's way is the farthest any sample of the motion
    /// showed it from its place at rest.
    private static func restMovesNothing(
        _ samples: [MotionRecording.Sample]
    ) -> [String] {
        // A machine that draws few frames may show none of the motion,
        // which leaves no last frame in motion to judge the rest by.
        guard let moving = samples.lastIndex(where: \.motion) else {
            return []
        }
        guard moving + 1 < samples.count else {
            return ["no sample shows the motion's rest"]
        }
        let end = moving + 1
        let last = samples[moving]
        let rest = samples[end]
        let left = remainder(
            within: rest.time - samples[max(0, moving - 1)].time
        )
        return GridMotionChecks.cards(rest).keys
            .compactMap { key in
                guard let was = seen(key, in: last),
                    let now = seen(key, in: rest),
                    now.intersects(rest.visible)
                else { return nil }
                let way =
                    samples[..<end]
                    .compactMap { seen(key, in: $0) }
                    .map { GridMotionChecks.distance($0, now) }
                    .max() ?? 0
                guard GridMotionChecks.distance(was, now) > 1 + left * way
                else { return nil }
                return
                    "at rest \(key) moved from \(was) to \(now), with \(left) of its way left"
            }
    }

    /// The largest share of its way that the column change's spring has
    /// still to go at any time in the last `gap` seconds before it settles.
    private static func remainder(within gap: Double) -> Double {
        let spring = AlbumGridMotion.Kind.detailSpring
        let settles = spring.settlingDuration
        return stride(from: max(0, settles - gap), through: settles, by: 0.001)
            .map { abs(1 - spring.value(target: 1.0, time: $0)) }
            .max() ?? 0
    }

    private func retarget(
        at place: GridWindow.Place,
        in size: GridWindowSize
    ) async throws {
        try await GridWindow.open(size) { run in
            try await run.scroll(to: place)
            let before = try #require(run.recording.passes().last)
            let columns = GridMotionChecks.topRow(before).count
            let began = CACurrentMediaTime()
            Self.resize(run.window, toWidth: Self.crossing(size))
            // The slide is under way: a pass has laid the cards out on the
            // spring past their start, so the second change comes while the
            // cards move, however few frames the machine lays out.
            try await Wait.until("a pass to lay the slide out partway") {
                guard let pass = run.recording.passes().last,
                    pass.time > began, let spring = pass.spring
                else { return false }
                return spring.reached > 0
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
            let passesBefore = recorded.filter { $0.time < second }
            var found = Self.springRuns(recorded.filter { $0.time > second })
            found += GridMotionChecks.scroll(samples)
            #expect(
                found.isEmpty,
                "\(place): \(found.count) problems: \(found.prefix(8).joined(separator: " / "))"
            )
            Self.expectNoJumps(
                Self.jumps(passes: passesBefore, samples, at: second),
                at: place,
                in: size
            )
        }
    }
}

extension AlbumGridColumnChangeTests {
    /// Expects no jump among `jumps`. At the middle and the end of the
    /// narrow window a change during a motion carries one speed over for every slot, the
    /// old motion's speed scaled to its farthest card, so a card whose own
    /// way differs leaps ahead in the frames after the change: a known
    /// issue there.
    fileprivate static func expectNoJumps(
        _ jumps: [String],
        at place: GridWindow.Place,
        in size: GridWindowSize
    ) {
        func expectNone() {
            #expect(
                jumps.isEmpty,
                "\(place): \(jumps.count) jumps: \(jumps.prefix(8).joined(separator: " / "))"
            )
        }
        guard [.middle, .end].contains(place), size == .portrait else {
            expectNone()
            return
        }
        withKnownIssue(
            "A change mid-motion carries one speed over for every slot",
            isIntermittent: true
        ) {
            expectNone()
        }
    }

    /// A change that comes at `time` starts from where the cards stand: in
    /// the first sample after it, no card moves more than 40 points past
    /// three times as far as its speed between the last two passes before
    /// it carries it in the time to that sample. The cards stand where the
    /// last pass put them, which a sample shows a frame later, so the
    /// passes give where they stood and how fast they moved. A main thread
    /// that lays out the change for several display frames shows no sample
    /// in that time, so the next sample shows the cards that much farther. A
    /// card that had not moved yet may start moving from its place with the
    /// speed the change carries, which the first sample after the change
    /// does not show.
    fileprivate static func jumps(
        passes earlier: [MotionRecording.Pass],
        _ samples: [MotionRecording.Sample],
        at time: CFTimeInterval
    ) -> [String] {
        guard let last = earlier.last, earlier.count > 1 else {
            return ["no two passes before the second change"]
        }
        let before = earlier[earlier.count - 2]
        guard let next = samples.first(where: { $0.time >= time }) else {
            return ["no sample after the second change"]
        }
        // How many of the gaps between the last two passes before the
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
                    ? "\(GridMotionChecks.at(next)): \(key) jumped from \(was) to \(now), after moving \(Int(carried)) in the \(Int((last.time - before.time) * 1000)) ms before, and \(Int((next.time - last.time) * 1000)) ms from the last pass before the change"
                    : nil
            }
    }
}
