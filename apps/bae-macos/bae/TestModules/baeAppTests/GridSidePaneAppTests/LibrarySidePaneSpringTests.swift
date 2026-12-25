import AppKit
import QuartzCore
import Testing

@testable import MacComponents
@testable import ShotsHarness
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport

/// The person toggles the side pane in a window of the running app. The
/// window lays out once and plays the pane's motion as a Core Animation
/// spring, and the grid's cards, heading and scroll view add their springs
/// on the same begin time; a toggle while the pane moves turns every part
/// from where it stands.
///
/// Spec, §2.1, *The side pane's slide*: "the pane's motion is a spring that
/// begins when the window commits that layout, at one time for the pane and
/// for every part of the content area that moves with it on the compositor".
@MainActor
@Suite("The side pane's springs")
struct LibrarySidePaneSpringTests {
    @Test("A toggle begins the pane's and the grid's springs together")
    func oneBeginTime() async throws {
        try await GridWindow.openFake(.landscape) { run in
            let recording = run.recording
            let mark = recording.mark()
            let change = try await run.change(
                settling: "the side pane to open"
            ) {
                try run.press("Queue")
            }
            try await recording.waitFor(.sidePaneMoved, since: mark)
            let pane = try #require(run.recorder.paneBegins.last)
            let grid = try #require(
                change.passes.compactMap(\.spring).first,
                "the grid's pass started no spring"
            )
            // Each reads its time from its own marker layer, to well under
            // a hundredth of a millisecond.
            #expect(
                abs(grid.start - pane) < 0.000_01,
                "the grid's springs begin at \(grid.start), the pane's at \(pane)"
            )
            #expect(
                recording.ticks().isEmpty,
                "the window ticked a clock while the pane moved"
            )
        }
    }

    @Test("A card drawn off its place fails the picture check")
    func aCardOffItsPlaceFails() async throws {
        try await GridWindow.openFake(.landscape, pictures: true) { run in
            let change = try await run.toggleSidePane(
                opening: true,
                pictures: true
            )
            let (slide, time) = try Self.middle(of: change)
            let middle = try #require(
                slide.samples.filter(\.motion)
                    .min { abs($0.time - time) < abs($1.time - time) }
            )
            #expect(
                GridMotionChecks.coverProblems(
                    slide,
                    titles: run.recorder.titles,
                    sizes: true
                )
                .isEmpty,
                "the pictures of the toggle show a cover off its card"
            )
            // A card whose cover another card does not overlap once it is
            // moved, which the check judges by size and place.
            let all = GridMotionChecks.cards(middle)
            let key = try #require(
                all.filter { card in
                    let moved = card.value.offsetBy(dx: 24, dy: 0)
                    return middle.visible.contains(moved)
                        && !all.contains {
                            $0.key != card.key && $0.value.intersects(moved)
                        }
                }
                .keys.sorted().first,
                "no card of the middle sample can move 24 points clear of the rest"
            )
            let moved = RecordedChange(
                input: slide.input,
                windowRoots: slide.windowRoots,
                before: slide.before,
                sampleBefore: slide.sampleBefore.map {
                    Self.moving(key, in: $0, by: 24)
                },
                frames: slide.frames,
                passes: slide.passes,
                samples: slide.samples.map { Self.moving(key, in: $0, by: 24) }
            )
            #expect(
                !GridMotionChecks.coverProblems(
                    moved,
                    titles: run.recorder.titles,
                    sizes: true
                )
                .isEmpty,
                "the check found no fault in a card drawn 24 points from its place"
            )
        }
    }

    @Test("A toggle slides the artists page's fill on the pane's spring")
    func fillsSlide() async throws {
        try await GridWindow.openFake(.landscape) { run in
            let ui = run.target.uiStore
            ui.setLibraryBrowserMode(.artists)
            run.afterwards { ui.setLibraryBrowserMode(.albums) }
            try await run.settled("the artists page to place its fill") {
                run.recorder.fillReports > 0
            }
            let mark = run.recording.mark()
            try run.press("Queue")
            try await run.recording.waitFor(.sidePaneMoved, since: mark)
            try await Wait.until("the slide to end and settle the fills") {
                !run.recorder.fillSettles.isEmpty
            }
            let slide = try #require(
                run.recorder.fillSlides.last,
                "no fill slid with the pane"
            )
            #expect(slide.count > 0)
            #expect(slide.begin.time == run.recorder.paneBegins.last)
            #expect(
                run.recorder.fillSettles.allSatisfy { $0 < 1 },
                "the end of the slide moved a fill by \(run.recorder.fillSettles)"
            )
            _ = try await run.toggleSidePane(opening: false)
        }
    }

    @Test("With reduced motion a toggle shows the end at once")
    func reducedMotionShowsTheEndAtOnce() async throws {
        try await GridWindow.openFake(
            .landscape,
            hosting: .reducedMotionMainWindow
        ) { run in
            let closed = try #require(run.recording.passes().last)
            let opening = try await run.toggleSidePane(opening: true)
            try opening.expectAtOnce(before: closed)
            let open = try #require(run.recording.passes().last)
            let closing = try await run.toggleSidePane(opening: false)
            try closing.expectAtOnce(before: open)
            #expect(run.recorder.paneBegins.isEmpty, "the pane slid")
            #expect(
                run.recorder.paneSteps == [.contentMounted],
                "the pane's content waited for a slide"
            )
        }
    }

    /// The pictures of the middle of the slide, where the cards move
    /// fastest, and the samples from just before the first of them: the
    /// picture nearest the middle of the samples that show the springs
    /// running, and the pictures within 25 ms of it, with its time. The
    /// change's samples run on from the click until the app has settled, and
    /// the pictures come as often as the capture of the window delivers
    /// them. The check judges each picture against every sample it may show,
    /// so all of the toggle's pictures take long.
    private static func middle(of change: RecordedChange)
        throws -> (RecordedChange, Double)
    {
        let moving = change.samples.filter(\.motion)
        let slide = try #require(
            moving.first.flatMap { first in
                moving.last.map { first.time...$0.time }
            },
            "no sample shows the slide's springs running"
        )
        let time = (slide.lowerBound + slide.upperBound) / 2
        let pictures = try #require(
            change.frames,
            "the test recorded the toggle without pictures"
        )
        let nearest = try #require(
            pictures.filter { slide.contains($0.time) }
                .min { abs($0.time - time) < abs($1.time - time) },
            "no picture of the slide"
        )
        let frames = pictures.filter {
            abs($0.time - nearest.time) < 0.025
        }
        let cut = (frames.first ?? nearest).time - 0.05
        return (
            RecordedChange(
                input: change.input,
                windowRoots: change.windowRoots,
                before: change.before,
                sampleBefore: change.samples.last { $0.time < cut },
                frames: frames,
                passes: change.passes,
                samples: change.samples.filter { $0.time >= cut }
            ),
            nearest.time
        )
    }

    /// `sample` with the card `key` `distance` points right of its place.
    private static func moving(
        _ key: String,
        in sample: MotionRecording.Sample,
        by distance: CGFloat
    ) -> MotionRecording.Sample {
        var slots = sample.slots
        slots[key] = slots[key]?.offsetBy(dx: distance, dy: 0)
        return MotionRecording.Sample(
            facts: MotionRecording.Facts(
                time: sample.time,
                offset: sample.offset,
                motion: sample.motion,
                visible: sample.visible,
                content: sample.content,
                heading: sample.heading,
                pinned: sample.pinned,
                slots: slots,
                opacities: sample.opacities,
                stack: sample.stack,
                albums: sample.albums,
                openDetail: sample.openDetail
            )
        )
    }

    @Test(
        "A toggle while the pane moves turns every card from where it stands",
        arguments: GridWindowSize.allCases
    )
    func turnsFromWhereItStands(size: GridWindowSize) async throws {
        try await GridWindow.openFake(size) { run in
            let recording = run.recording
            let mark = recording.mark()
            try run.press("Queue")
            try await recording.waitFor(.sidePaneMoved, since: mark)
            let begin = try #require(run.recorder.paneBegins.last)
            // Partway: the spring has run for a fifth of its time, which the
            // grid's samples show.
            try await Wait.until("a sample partway through the spring") {
                recording.samples().contains { $0.time > begin + 0.05 }
            }
            let change = try await run.change(
                settling: "the side pane to close"
            ) {
                try run.press("Queue")
            }
            #expect(
                Self.jumps(change.shownSamples).isEmpty,
                "\(Self.jumps(change.shownSamples).prefix(8).joined(separator: " / "))"
            )
        }
    }

    /// The cards that moved faster between two samples than the springs
    /// move them: a card that changes rows crosses up to the window's width in the
    /// spring's 240 ms, 9,000 points a second at most as the samples show,
    /// and a jump to a final place is a few hundred points in one frame.
    private static func jumps(_ samples: [MotionRecording.Sample]) -> [String] {
        zip(samples, samples.dropFirst())
            .flatMap { before, after in
                let seconds = max(after.time - before.time, 0.001)
                return GridMotionChecks.cards(after)
                    .compactMap { key, frame -> String? in
                        guard let was = before.slots[key],
                            before.visible.intersects(was)
                        else { return nil }
                        let moved = GridMotionChecks.distance(was, frame)
                        return moved / seconds > 15_000 && moved > 8
                            ? "\(key) moved \(Int(moved)) points in \(Int(seconds * 1000)) ms"
                            : nil
                    }
            }
    }
}
