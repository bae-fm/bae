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
        expecting event: MotionRecording.Event,
        pictures: Bool = false,
        _ change: () throws -> Void
    ) async throws -> RecordedChange {
        let mark = recording.mark()
        let time = CACurrentMediaTime()
        try change()
        try await recording.waitFor(event, since: mark)
        if pictures { try await recording.picturesCatchUp() }
        return recorded(since: time)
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
        return recorded(since: time)
    }

    /// What the grid drew since `time`, for a failure to show: each pass's
    /// offset, motion and top card.
    func trace(since time: CFTimeInterval) -> String {
        let passes = recording.passes().filter { $0.time >= time }
        return "\(passes.count) passes: "
            + passes.suffix(12)
            .map {
                "\(String(format: "%.3f", $0.time)) offset \($0.offset) motion \($0.motion) top \(GridMotionChecks.topCard($0)?.key ?? "none")"
            }
            .joined(separator: " | ")
    }

    private func recorded(since time: CFTimeInterval) -> RecordedChange {
        RecordedChange(
            frames: recording.frames().filter { $0.time >= time },
            passes: recording.passes().filter { $0.time >= time }
        )
    }

    /// Clicks the card titled `title` and waits for `event`.
    func click(
        card title: String,
        expecting event: MotionRecording.Event,
        pictures: Bool = false
    ) async throws -> RecordedChange {
        let time = CACurrentMediaTime()
        let mark = recording.mark()
        try await click(card: title)
        try await recording.waitFor(event, since: mark)
        if pictures { try await recording.picturesCatchUp() }
        return recorded(since: time)
    }
}

/// The recording of one change: the frames and passes from the change on.
struct RecordedChange {
    let frames: [MotionRecording.Frame]
    let passes: [MotionRecording.Pass]

    /// The first passes of the change, for a failure to show: each pass's
    /// offset, content height and the top card's place.
    var trace: String {
        passes.prefix(12)
            .map {
                let top = GridMotionChecks.topCard($0)
                return
                    "\(String(format: "%.3f", $0.time)) offset \($0.offset) content \($0.content) anchor \($0.anchor) top \(top.map { "\($0.frame.minY)" } ?? "none")"
            }
            .joined(separator: " | ")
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
        case .top:
            // The grid rests a card's ring away from the start while it keeps
            // an album on top; the person's wheel brings it to the start.
            let offset = try last().offset
            if offset > 0.5 { try await scroll(by: -offset) }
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
                // long scrolls past the end.
                let delta = remaining * (step == 0 ? 0.7 : 0.97) / scale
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
