import AppKit
import FakeCore
import QuartzCore
import Testing

@testable import MacComponents
@testable import ShotsHarness
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeWorkBudgets

/// What a test waits for after it changed something in its window.
extension GridWindow {
    /// What a change leaves of the album detail once the app has settled.
    enum DetailEnd {
        /// The clicked card's album is open, its detail drawn under the card.
        case open
        /// No album is open, and no detail is drawn.
        case closed
    }

    /// Runs `change`, waits until the app has settled and `shows` holds,
    /// and returns what the app recorded from the start. `what` names the
    /// change's result for the failure. With `pictures`, the recording has
    /// the window's pictures of the change.
    func change(
        settling what: @autoclosure () -> String,
        pictures: Bool = false,
        until shows: @MainActor () throws -> Bool = { true },
        _ change: () throws -> Void
    ) async throws -> RecordedChange {
        try await recorded(pictures: pictures) {
            try change()
            try await settled(what(), shows)
        }
    }

    /// Performs `interaction` with `perform`, counts its view work as
    /// `overBudget(_:settling:until:_:)` does, and returns what the app
    /// recorded from the input on with each view type over its budget. The
    /// recorder runs whether or not a test counts, so a count and the
    /// recording of one change read the same frames.
    func change(
        counting interaction: baeWorkBudgets.Interaction,
        settling what: String,
        until shows: @MainActor () throws -> Bool,
        _ perform: @MainActor () async throws -> Void
    ) async throws -> (change: RecordedChange, over: [String]) {
        var roots = 0
        var time: CFTimeInterval = 0
        let over = try await overBudget(
            interaction,
            settling: what,
            until: shows
        ) {
            roots = recorder.count(of: .windowRoots)
            time = CACurrentMediaTime()
            try await perform()
        }
        return (
            try await recorded(since: time, roots: roots, pictures: false),
            over
        )
    }

    /// Runs `change`, which closes the open album, and waits until the app
    /// has settled with no detail drawn.
    func closingDetail(
        _ change: () throws -> Void
    ) async throws -> RecordedChange {
        try await self.change(
            settling: "the detail to close; \(detailState())",
            until: { showsDetail(of: nil) },
            change
        )
    }

    /// Runs `change`, which closes the open album on springs, with the
    /// window's clock held (`holdingMotion`), and steps through the whole
    /// spring, so that the recording has a sample at each step however late
    /// the display link calls. Then waits until the app has settled with no
    /// detail drawn. Calls `beforeClockStarts` once the closing springs are
    /// added, before the clock is asked to start (`startMotions`).
    func closingDetailOnHeldClock(
        beforeClockStarts: () -> Void = {},
        _ change: () throws -> Void
    ) async throws -> RecordedChange {
        try await recorded(pictures: false) {
            try await holdingMotion { clock in
                try change()
                try await Wait.until("the detail to start closing") {
                    recording.passes().last?.motion == true
                }
                let spring = try #require(
                    recording.passes().last?.spring,
                    "the closing pass has no spring"
                )
                CATransaction.flush()
                beforeClockStarts()
                try await clock.startMotions()
                // The last step stops short of the spring's end, so that
                // each step's sample shows a motion.
                let step = 0.03
                let steps = Int(
                    (spring.spring.settlingDuration - 0.02) / step
                )
                for number in 1...steps {
                    clock.advance(by: step)
                    CATransaction.flush()
                    let advanced = CACurrentMediaTime()
                    try await sampleOfMotion(
                        "a sample of the close at step \(number) of \(steps)",
                        on: spring,
                        after: advanced
                    )
                }
            }
            try await settled("the detail to close; \(detailState())") {
                showsDetail(of: nil)
            }
        }
    }

    /// Hands on the owed answer of the fake's first read named `name` alone,
    /// and waits until the app has taken it and stands still.
    func handOn(read name: String) async throws {
        let line = try #require(fake, "the window has no fake core").line
        try #require(
            line.handOn(read: name),
            "the fake owes no answer of \(name)"
        )
        try await Wait.untilTaken(window: window, fake: line)
    }

    /// Waits for the fake to receive the call named `name`, then returns what
    /// `drawn` reads at each of the fake's answers
    /// (`FakeSettling.drawnAtEachAnswer`).
    func drawnAtEachStep<Value>(
        after name: String,
        _ drawn: @MainActor () throws -> Value
    ) async throws -> [Value] {
        let line = try #require(fake, "the window has no fake core").line
        try await Wait.until("core to receive \(name)") {
            line.calls.all.contains { $0.name == name }
        }
        return try await FakeSettling.drawnAtEachAnswer(
            line: line,
            taken: {
                try await Wait.untilTaken(window: window, fake: line)
            },
            drawn: drawn
        )
    }

    /// Hands on the answers of the open album page's four reads one at a
    /// time, after the album left the library, until its detail is closed,
    /// which ends the reads. Checks after each that the detail still draws
    /// `track` or is closed.
    func handOnAlbumPageReads(keeping track: String) async throws {
        for read in [
            "AlbumHeadSubscription", "AlbumReleaseChoicesSubscription",
            "AlbumReleaseSubscription", "AlbumTrackListSubscription",
        ] {
            try await handOn(read: read)
            #expect(
                try lists(track) || showsDetail(of: nil),
                "after \(read), \(detailState())"
            )
            if showsDetail(of: nil) { break }
        }
    }

    /// Runs `change` and waits until the grid's last pass satisfies `done`
    /// with no motion running, for a change that has no event of its own;
    /// returns what the app recorded from the start.
    func change(
        until done: (MotionRecording.Pass) -> Bool,
        perform change: () throws -> Void
    ) async throws -> RecordedChange {
        try await recorded(pictures: false) {
            let time = CACurrentMediaTime()
            try change()
            try await settled("the grid to show the change") {
                guard let pass = recording.passes().last else { return false }
                return pass.time > time && !pass.motion && done(pass)
            }
        }
    }

    /// Runs `change`, which sends its input and waits until the app has
    /// settled, and returns what the app recorded from the start. With
    /// `pictures`, the change is a stretch of the recording
    /// (`MotionRecording.stretch(_:)`), which ends once the pictures show the
    /// grid's last pass.
    private func recorded(
        pictures: Bool,
        _ change: @MainActor () async throws -> Void
    ) async throws -> RecordedChange {
        let roots = recorder.count(of: .windowRoots)
        guard pictures else {
            let time = CACurrentMediaTime()
            try await change()
            return try await recorded(
                since: time,
                roots: roots,
                pictures: false
            )
        }
        return try await recording.stretch {
            let time = CACurrentMediaTime()
            try await change()
            try await recording.picturesCatchUp()
            return try await recorded(since: time, roots: roots, pictures: true)
        }
    }

    /// What the app recorded from `time` on, once the samples show the
    /// grid's last pass, when the window had given its hosting views new
    /// roots `roots` times before it. The recording has pictures only of a
    /// change that ran in a stretch, which `pictures` says.
    private func recorded(
        since time: CFTimeInterval,
        roots: Int,
        pictures: Bool
    ) async throws -> RecordedChange {
        try await recording.samplesCatchUp()
        let passes = recording.passes()
        let samples = recording.samples()
        return RecordedChange(
            input: time,
            windowRoots: recorder.count(of: .windowRoots) - roots,
            before: passes.last { $0.time < time },
            sampleBefore: samples.last { $0.time < time },
            frames: pictures
                ? recording.frames().filter { $0.time >= time } : nil,
            passes: passes.filter { $0.time >= time },
            samples: samples.filter { $0.time >= time }
        )
    }

    /// The id of the album the grid draws under `title`.
    func albumId(of title: String) throws -> String {
        try #require(
            recording.albumIds()[title],
            "the grid has drawn no card titled \(title)"
        )
    }

    /// The frame `pass` gives the card of the album titled `title`.
    func slot(of title: String, in pass: MotionRecording.Pass) throws
        -> CGRect
    {
        let key = try #require(
            recording.key(of: title, in: pass),
            "the pass has no slot for \(title)"
        )
        return try #require(pass.slots[key])
    }

    /// Clicks the card titled `title`, and waits until the app has settled
    /// with its album's detail as `end` says.
    func click(
        card title: String,
        then end: DetailEnd,
        pictures: Bool = false
    ) async throws -> RecordedChange {
        try await recorded(pictures: pictures) {
            try await clickAndSettle(card: title, then: end)
        }
    }

    /// Clicks a card and waits until the app has settled with the requested detail.
    func clickAndSettle(card title: String, then end: DetailEnd) async throws {
        let headCalls = fake.map { _ in calls("albumHead.setId").count }
        try await click(card: title)
        let id = try albumId(of: title)
        try await settled(
            (end == .open
                ? "the detail of \(title) (\(id)) to open"
                : "the detail to close") + "; \(detailState())"
        ) {
            showsDetail(of: end == .open ? id : nil)
        }
        if let headCalls, end == .open {
            #expect(calls("albumHead.setId").dropFirst(headCalls).contains(id))
        }
    }

    /// Whether the album `albumId` is the open one, with one detail drawn
    /// in the grid's last pass; with nil, whether no album is open and no
    /// detail is drawn. A detail's slot keeps the key of the album it
    /// opened for while it shows another album of its row, so the slot's
    /// key does not say which album it shows.
    func showsDetail(of albumId: String?) -> Bool {
        guard target.uiStore.selectedAlbumId == albumId else { return false }
        let details = drawnDetails()
        return details.count == (albumId == nil ? 0 : 1)
    }

    /// The detail slots of the grid's last pass.
    private func drawnDetails() -> [String] {
        (recording.passes().last?.slots.keys)
            .map { keys in
                keys.filter { $0.hasPrefix("detail") }.sorted()
            } ?? []
    }

    /// The open album and the grid's drawn details, for a wait's failure.
    func detailState() -> String {
        let passes = recording.passes()
        return "the open album is \(target.uiStore.selectedAlbumId ?? "none"), "
            + "the last of \(passes.count) passes draws \(drawnDetails())"
    }
}

/// The recording of one change: the pictures, passes and samples from the
/// change on, and the last pass and the last sample before it. The first
/// pictures can still show the grid as it stood before the change.
struct RecordedChange {
    /// When the test sent the input that starts the change.
    let input: Double
    /// How many times the window gave its hosting views new roots from the
    /// input on.
    let windowRoots: Int
    let before: MotionRecording.Pass?
    let sampleBefore: MotionRecording.Sample?
    /// The window's pictures from the change on: empty when the window drew
    /// none, and nil when the test recorded the change without pictures.
    let frames: [MotionRecording.Frame]?
    let passes: [MotionRecording.Pass]
    /// What the screen showed of the grid at each display frame from the
    /// change on, through at least two samples after its last pass.
    let samples: [MotionRecording.Sample]

    /// The samples a picture of the change may show: the last before the
    /// change, then the change's own.
    var shownSamples: [MotionRecording.Sample] {
        (sampleBefore.map { [$0] } ?? []) + samples
    }

    /// The spring of the change's motion, and when it began: nil for a
    /// change that has no one spring (`oneSpring`).
    var spring: GridMotionChecks.ChangeSpring? { try? oneSpring() }

    /// Why a change's frames follow no one spring.
    struct NoOneSpring: Error {
        let why: String
    }

    /// The spring of the change's motion, and when it began. Throws for a
    /// change that runs no motion, runs more than one, or begins while a
    /// motion of an earlier change runs. A test reads it once the change's
    /// springs have begun (`MotionRecorder.PassSpring.start`).
    func oneSpring() throws -> GridMotionChecks.ChangeSpring {
        guard before?.motion != true else {
            throw NoOneSpring(why: "a motion of an earlier change runs")
        }
        let springs = passes.compactMap(\.spring)
        guard let first = springs.first else {
            throw NoOneSpring(why: "no spring ran")
        }
        guard springs.allSatisfy({ $0.begin === first.begin }) else {
            throw NoOneSpring(why: "more than one spring ran")
        }
        return GridMotionChecks.ChangeSpring(
            spring: first.spring,
            begin: first.start
        )
    }

    /// Attaches the picture `frame` of the change's `frames`, named for `problem`, and beside it the
    /// change's record from 150 ms before the picture to 50 ms after: the
    /// time of each pass and sample, with its detail slots' frames and
    /// opacities, and the times of the pictures, so a failure on another
    /// host shows which pass and sample the picture draws.
    func attach(
        _ frame: MotionRecording.Frame,
        of frames: [MotionRecording.Frame],
        named problem: String
    ) {
        frame.attach(named: problem)
        let span = (frame.time - 0.15)...(frame.time + 0.05)
        func rect(_ frame: CGRect) -> String {
            "x \(Int(frame.minX)) y \(Int(frame.minY)) to \(Int(frame.maxX)), \(Int(frame.maxY))"
        }
        func lines(_ kind: String, _ record: [some GridFacts])
            -> [(Double, String)]
        {
            record.filter { span.contains($0.time) }
                .map { facts in
                    let details = facts.slots
                        .filter { $0.key.hasPrefix("detail") }
                        .sorted { $0.key < $1.key }
                        .map { key, slot in
                            let opacity = facts.opacities[key]
                                .map {
                                    "opacity \(String(format: "%.2f", $0))"
                                }
                            return
                                "\(key) \(rect(slot)) \(opacity ?? "no opacity recorded")"
                        }
                    return (
                        facts.time,
                        "\(kind) \(String(format: "%.4f", facts.time)): \(details.isEmpty ? "no detail" : details.joined(separator: "; "))"
                    )
                }
        }
        let recordLines =
            lines("pass", [before].compactMap { $0 } + passes)
            + lines("sample", shownSamples)
        let pictureLines = frames.filter { span.contains($0.time) }
            .map { picture in
                (
                    picture.time,
                    "picture \(String(format: "%.4f", picture.time))\(picture.time == frame.time ? " (this one)" : "")"
                )
            }
        let text = (recordLines + pictureLines).sorted { $0.0 < $1.0 }
            .map(\.1).joined(separator: "\n")
        Attachment.record(
            Data(text.utf8),
            named:
                "\(problem) t=\(String(format: "%.3f", frame.time)) passes.txt"
        )
    }
}

extension GridWindow {
    /// A scroll place the grid stands at.
    enum Place: CustomStringConvertible {
        case top
        /// Half way down the content.
        case middle
        case end
        /// Thirteen points short of the end, where a detail that opens in
        /// the last row moves the scroll offset by less than a row's gap.
        case shortOfEnd

        var description: String {
            switch self {
            case .top: "top"
            case .middle: "middle"
            case .end: "end"
            case .shortOfEnd: "thirteen points short of the end"
            }
        }

        /// How far short of the content's end the place stands.
        fileprivate var shortOfEnd: Double { self == .shortOfEnd ? 13 : 0 }
    }

    /// Scrolls the grid by `delta` points with the wheel, and waits for the
    /// app to announce that the scroll has come to rest.
    func scroll(by delta: Double) async throws {
        let mark = recording.mark()
        try await scrollWheel(by: delta)
        try await recording.waitFor(.scrollRested, since: mark)
    }

    /// Scrolls the grid to `place` with the person's wheel. The end, and a
    /// place short of it, are reached in steps that stop short of them,
    /// because a wheel that scrolls past the end leaves the scroll view
    /// stretched there.
    func scroll(to place: Place) async throws {
        func last() throws -> MotionRecording.Pass {
            try #require(recording.passes().last)
        }
        func end(of pass: MotionRecording.Pass) -> Double {
            max(0, pass.content - pass.visible.height)
        }
        switch place {
        case .top: return
        case .middle:
            try await scroll(by: end(of: try last()) / 2)
        case .end, .shortOfEnd:
            // How far the wheel moves the grid for a delta, learned from
            // each step.
            var scale = 1.0
            for step in 0..<8 {
                let pass = try last()
                let remaining = end(of: pass) - place.shortOfEnd - pass.offset
                if remaining < 1 { break }
                // The first turn only learns the scale: a turn that is too
                // long scrolls past the end. The wheel turns by whole pixels,
                // and a turn of none moves nothing.
                let delta = max(
                    1,
                    (remaining * (step == 0 ? 0.7 : 0.97) / scale)
                        .rounded(.down)
                )
                try await scroll(by: delta)
                let moved = try last().offset - pass.offset
                if moved > 1 { scale = moved / delta }
            }
            let pass = try last()
            #expect(
                abs(pass.offset - (end(of: pass) - place.shortOfEnd)) <= 1,
                "the grid did not scroll to \(place)"
            )
        }
    }

    /// Opens the side pane or closes it with its button in the now playing
    /// bar, and waits until the app has settled with the pane at rest. The
    /// change starts at the click: the test finds the button before it.
    func toggleSidePane(
        opening: Bool,
        pictures: Bool = false
    ) async throws -> RecordedChange {
        let queue = try control("Queue")
        // The lookup turns on accessibility in SwiftUI's environment,
        // which gives the window new parts: the window lays them out before
        // the click, so that the toggle's own layout applies none of them.
        window.layoutIfNeeded()
        return try await change(
            settling: opening
                ? "the side pane to open" : "the side pane to close",
            pictures: pictures
        ) {
            try click(centerOf: queue)
        }
    }
}

extension GridWindow {
    /// Opens the side pane or closes it (`toggleSidePane`), and returns the
    /// recorded change with the slide the grid's checks judge it by.
    func recordedPaneSlide(
        opening: Bool,
        pictures: Bool = false
    ) async throws -> (
        change: RecordedChange, slide: GridMotionChecks.PaneSlide
    ) {
        let before = try #require(recording.passes().last)
        let begins = recorder.paneBegins.count
        let change = try await toggleSidePane(
            opening: opening,
            pictures: pictures
        )
        let after = try #require(change.passes.last)
        let begin = try #require(
            recorder.paneBegins.dropFirst(begins).first,
            "the pane's toggle began no spring"
        )
        let slide = GridMotionChecks.PaneSlide(
            before: before,
            after: after,
            spring: GridMotionChecks.ChangeSpring(
                spring: SidePaneSpring.spring,
                begin: begin
            )
        )
        return (change, slide)
    }
}

extension GridWindow {
    /// Waits until the window's last picture shows each card's cover in its
    /// colour.
    func waitForCovers() async throws {
        // A picture older than the last pass can show the cards a few
        // points from where that pass puts them, as the end of the grid's
        // scroll does.
        try await recording.picturesCatchUp()
        try await settled()
        // The window's newest picture can still show the grid before its
        // last pass once the app has settled, so the wait reads each new
        // one as it comes.
        try await Wait.until("the cards in view to show their covers") {
            guard let pass = self.recording.passes().last,
                let frame = self.recording.frames().last
            else { return false }
            let pixels = try frame.pixels()
            return GridMotionChecks.showsCovers(
                of: pass,
                titles: self.recorder.titles,
                in: pixels
            )
        }
    }

    /// Waits until the window's last picture shows the open detail's panel
    /// at rest, where the grid's last pass puts it, and returns that
    /// picture's colours of the panel. Throws for a detail whose slot ends
    /// below the view.
    func panelColoursAtRest() async throws -> GridMotionChecks.PanelColours {
        try await recording.picturesCatchUp()
        // That picture can still show the grid before its last pass, so the
        // wait reads each new one as it comes.
        var colours: GridMotionChecks.PanelColours?
        var seen = "the test read nothing"
        do {
            try await Wait.until(
                "a picture of the open detail's panel at rest: \(seen)"
            ) {
                guard let pass = self.recording.passes().last,
                    let slot = pass.detail,
                    let frame = self.recording.frames().last
                else {
                    seen =
                        "the grid's last pass has no detail, or the window has no picture"
                    return false
                }
                // A detail fades in as it grows, so while it fades its panel
                // can already reach the view's end. Only the slot's own end,
                // in view, shows a panel at rest.
                try #require(
                    slot.maxY <= pass.visible.maxY,
                    "The panel's bottom at \(slot.maxY) is below the view, which ends at \(pass.visible.maxY)."
                )
                do {
                    colours = try GridMotionChecks.PanelColours(
                        atRestIn: try frame.pixels(),
                        slot: slot
                    )
                    return true
                }
                catch let missing as GridMotionChecks.NoPanel {
                    seen =
                        "\(missing). The slot is \(slot) in the view \(pass.visible). The picture is from \(frame.time), and the last pass from \(pass.time)."
                    return false
                }
            }
        }
        catch let overdue as Wait.Overdue {
            recording.frames().last?.attach(named: "no panel at rest")
            throw overdue
        }
        return try #require(colours)
    }
}

extension RecordedChange {
    /// Expects the change to show the grid's end at once: no spring ran, and
    /// every sample shows each card and detail where the last pass before the
    /// change drew it or where the change's last pass does.
    func expectAtOnce() throws {
        let before = try #require(before)
        let after = try #require(passes.last)
        let sprung = passes.filter(\.motion)
        #expect(sprung.isEmpty, "a spring ran")
        let between = samples.flatMap { sample in
            sample.slots.compactMap { key, frame -> String? in
                let places = [before.slots[key], after.slots[key]]
                    .compactMap(\.self)
                return places.contains {
                    GridMotionChecks.distance($0, frame) <= 1
                }
                    ? nil
                    : "\(GridMotionChecks.at(sample)): \(key) at \(frame), not at \(places)"
            }
        }
        #expect(
            between.isEmpty,
            "\(between.count) places: \(between.prefix(4).joined(separator: " / "))"
        )
    }
}
