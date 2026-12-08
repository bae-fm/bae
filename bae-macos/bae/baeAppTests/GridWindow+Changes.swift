import AppKit
import QuartzCore
import Testing

@testable import bae

/// What a test waits for after it changed something in its window.
extension GridWindow {
    /// Runs `change` and waits for `event`, which the app announces once the
    /// change has finished; returns what the app recorded from the start.
    /// With `pictures`, it also waits for the window's pictures of the change.
    func change(
        expecting event: UiTestEvent,
        pictures: Bool = false,
        _ change: () throws -> Void
    ) async throws -> RecordedChange {
        let mark = recording.mark()
        let time = CACurrentMediaTime()
        try change()
        try await recording.waitFor(event, since: mark)
        if pictures { try await recording.picturesCatchUp() }
        return try await recorded(since: time)
    }

    /// Runs `change` and waits until the grid's last pass satisfies `done`
    /// with no motion running, for a change that has no event of its own;
    /// returns what the app recorded from the start.
    func change(
        until done: (MotionRecording.Pass) -> Bool,
        perform change: () throws -> Void
    ) async throws -> RecordedChange {
        let time = CACurrentMediaTime()
        try change()
        try await Wait.until("the grid to show the change") {
            guard let pass = recording.passes().last else { return false }
            return pass.time > time && !pass.motion && done(pass)
        }
        return try await recorded(since: time)
    }

    /// What the app recorded from `time` on, once the samples show the
    /// grid's last pass.
    func recorded(since time: CFTimeInterval) async throws -> RecordedChange {
        try await recording.samplesCatchUp()
        let passes = recording.passes()
        let samples = recording.samples()
        return RecordedChange(
            before: passes.last { $0.time < time },
            sampleBefore: samples.last { $0.time < time },
            frames: recording.frames().filter { $0.time >= time },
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

    /// Clicks the card titled `title` and waits for the event `event` makes of
    /// its album's id.
    func click(
        card title: String,
        expecting event: (String) -> UiTestEvent,
        pictures: Bool = false
    ) async throws -> RecordedChange {
        let time = CACurrentMediaTime()
        let mark = recording.mark()
        try await click(card: title)
        try await recording.waitFor(event(try albumId(of: title)), since: mark)
        if pictures { try await recording.picturesCatchUp() }
        return try await recorded(since: time)
    }
}

/// The recording of one change: the pictures, passes and samples from the
/// change on, and the last pass and the last sample before it. The first
/// pictures can still show the grid as it stood before the change.
struct RecordedChange {
    let before: MotionRecording.Pass?
    let sampleBefore: MotionRecording.Sample?
    let frames: [MotionRecording.Frame]
    let passes: [MotionRecording.Pass]
    /// What the screen showed of the grid at each display frame from the
    /// change on, through at least two samples after its last pass.
    let samples: [MotionRecording.Sample]

    /// The samples a picture of the change may show: the last before the
    /// change, then the change's own.
    var shownSamples: [MotionRecording.Sample] {
        (sampleBefore.map { [$0] } ?? []) + samples
    }

    /// Where in `shown` the samples a picture taken at `time` may show
    /// stand: the last sample at or before it and the first after it; nil
    /// when no sample came before it. A sample reads what the window has
    /// committed, and a picture can show a commit that came after the last
    /// sample before it, which the next sample reads.
    static func indices(
        around time: Double,
        in shown: [MotionRecording.Sample]
    ) -> ClosedRange<Int>? {
        shown.lastIndex { $0.time <= time }
            .map { $0...min($0 + 1, shown.count - 1) }
    }

    /// The samples a picture taken at `time` may show
    /// (`indices(around:in:)`), none when no sample came before it.
    func samples(around time: Double) -> ArraySlice<MotionRecording.Sample> {
        let shown = shownSamples
        return Self.indices(around: time, in: shown).map { shown[$0] } ?? []
    }

    /// What one picture shows of the detail's panel.
    struct PanelSight {
        /// The picture, and its time since the first, for a message.
        let frame: MotionRecording.Frame
        let at: String
        /// The samples the picture may show (`samples(around:)`).
        let may: ArraySlice<MotionRecording.Sample>
        /// The detail's slot in the newest of them.
        let slot: CGRect
        /// The panel's rows down the column, nil when the picture does not
        /// decode or shows nothing but the page at the row.
        let run: ClosedRange<Int>?
    }

    /// Each picture whose newest sample has a detail slot taller than 100
    /// and the row `offset` points below the slot's visible top, within the
    /// grid's visible area: the run of the panel's colour down column `x`
    /// through that row. The panel's colour is the picture's own at the row, which
    /// shows a panel that is still fading in, unless it is the colour of the
    /// page at the window's left margin, where nothing is drawn yet.
    func panelSights(x: Int, below offset: Int) -> [PanelSight] {
        let first = frames.first?.time ?? 0
        return frames.compactMap { frame -> PanelSight? in
            let may = samples(around: frame.time)
            guard let sample = may.last, let slot = sample.detail,
                slot.height > 100
            else { return nil }
            let row = Int(max(slot.minY, sample.visible.minY)) + offset
            // Below the grid's visible area the window draws no panel.
            guard Double(row) < sample.visible.maxY else { return nil }
            let pixels = frame.pixels()
            var run: ClosedRange<Int>?
            if let pixels {
                let own = pixels.colour(x: x, y: row)
                let page = pixels.colour(x: 8, y: row)
                if !MotionRecording.Pixels.similar(own, page) {
                    run = pixels.run(x: x, containing: row, colour: own)
                }
            }
            return PanelSight(
                frame: frame,
                at: "t=\(Int((frame.time - first) * 1000))ms",
                may: may,
                slot: slot,
                run: run
            )
        }
    }

    /// Attaches the picture `frame`, named for `problem`, and beside it the
    /// change's record from 150 ms before the picture to 50 ms after: the
    /// time of each pass and sample, with its detail slots' frames and
    /// opacities, and the times of the pictures, so a failure on another
    /// host shows which pass and sample the picture draws.
    func attach(_ frame: MotionRecording.Frame, named problem: String) {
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

        var description: String {
            switch self {
            case .top: "top"
            case .middle: "middle"
            case .end: "end"
            }
        }
    }

    /// Scrolls the grid by `delta` points with the wheel, and waits for the
    /// app to announce that the scroll has come to rest.
    func scroll(by delta: Double) async throws {
        let mark = recording.mark()
        try await scrollWheel(by: delta)
        try await recording.waitFor(.scrollRested, since: mark)
    }

    /// Scrolls the grid to `place` with the person's wheel. The end is
    /// reached in steps that stop short of it, because a wheel that scrolls
    /// past the end leaves the scroll view stretched there.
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
        case .end:
            // How far the wheel moves the grid for a delta, learned from
            // each step.
            var scale = 1.0
            for step in 0..<8 {
                let pass = try last()
                let remaining = end(of: pass) - pass.offset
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
                abs(pass.offset - end(of: pass)) <= 1,
                "the grid did not scroll to its end"
            )
        }
    }

    /// Opens the side pane or closes it with its button in the title bar, and
    /// waits for the app to announce that its motion has rested.
    func toggleSidePane(
        opening: Bool,
        pictures: Bool = false
    ) async throws -> RecordedChange {
        try await change(
            expecting: opening ? .sidePaneOpened : .sidePaneClosed,
            pictures: pictures
        ) {
            try press("Queue")
        }
    }
}
