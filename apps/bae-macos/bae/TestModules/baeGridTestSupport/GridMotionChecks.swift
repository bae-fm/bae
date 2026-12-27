import BaeKit
import Foundation

@testable import MacComponents
@testable import baeAppTestSupport

/// The rules the grid keeps through one change that judge how the Mac draws
/// it, each returning what breaks it. The rules both desktop apps' grids keep
/// are the grid model's frame checks (`bridgeAlbumGrid…`) and the shared ones
/// (`bridgeMotion…`), which judge the frame records. A rule of a motion's
/// frames reads samples, one for each display frame, of what the screen shows
/// of the grid; a rule of the grid at rest reads the layout passes, which set
/// what the grid shows. Each rule names the sentence of spec/bae.md §2.1, *How
/// the album grid moves*, that it holds.
enum GridMotionChecks {
    static func at(_ facts: some GridFacts) -> String {
        String(format: "%.3f", facts.time)
    }

    /// One line for each of `passes`, for a failure to print: when it ran,
    /// how long after the pass before, whether a motion ran, the scroll
    /// offset, the anchor, and the top card with its frame.
    static func timeline(_ passes: [MotionRecording.Pass]) -> String {
        zip([nil] + passes.map(Optional.some), passes)
            .map { previous, pass in
                let gap =
                    previous.map {
                        String(format: "+%.0f ms", (pass.time - $0.time) * 1000)
                    } ?? "first"
                let top = topCard(pass).map { "\($0.key) at \($0.frame)" }
                let spring =
                    pass.spring.map {
                        String(format: " on a spring begun at %.3f", $0.start)
                    } ?? ""
                return
                    "\(at(pass)) \(gap) \(pass.motion ? "motion" : "rest")\(spring) offset \(pass.offset) visible \(pass.visible) anchor \(pass.anchor) top \(top ?? "none")"
            }
            .joined(separator: "\n")
    }

    /// The album cards of a pass or a sample, by slot name.
    static func cards(_ facts: some GridFacts) -> [String: CGRect] {
        facts.slots.filter { $0.key.hasPrefix("album(") }
    }

    /// The frame of the slot `key` names in `facts`, a pass or a sample: an album's card is the
    /// same card whichever section it stands in.
    static func slot(_ key: String, in facts: some GridFacts) -> CGRect? {
        if let exact = facts.slots[key] { return exact }
        let id = albumId(key)
        guard key.hasPrefix("album(") else { return nil }
        return facts.slots.first { $0.key.hasPrefix(id + "\"") }?.value
    }

    /// The leftmost card of the top row of `facts`, a pass or a sample.
    static func topCard(
        _ facts: some GridFacts
    ) -> (key: String, frame: CGRect)? {
        // The grid keeps the row on top: the first row of which at least
        // half shows.
        let top = cards(facts)
            .filter {
                $0.value.midY > facts.visible.minY
                    && $0.value.minY < facts.visible.maxY
            }
            .min {
                ($0.value.minY, $0.value.minX) < ($1.value.minY, $1.value.minX)
            }
        return top.map { ($0.key, $0.value) }
    }

    /// The cards of the top row of `facts`, left to right.
    static func topRow(_ facts: some GridFacts) -> [String] {
        guard let top = topCard(facts) else { return [] }
        return cards(facts)
            .filter { abs($0.value.minY - top.frame.minY) < 1 }
            .sorted { $0.value.minX < $1.value.minX }
            .map(\.key)
    }
}

/// The checks of how the grid lays out its motions.
extension GridMotionChecks {
    /// bae draws every frame of the side pane's motion that the display
    /// asks for: past the motion's start, each tick of the window's clock,
    /// which the display link calls once for each display frame, lays out a
    /// pass of the motion. The check prints how long the ticks take and how many take
    /// longer than their display frame, and fails only on a tick that lays
    /// out no pass. The motion's start is its first `startTicks` ticks after its first pass:
    /// the main thread does the change's own work in them, and for the side
    /// pane the mount of its content. The check judges no gap between two
    /// ticks: the host delivers the link's callbacks, and a host that skips
    /// display frames, such as a virtual machine, skips them for every app.
    /// The numbers go to the test's output. Spec: "The side pane's motion
    /// lays the grid out on every frame the display shows, at the place the
    /// pane stands."
    static func missedFrames(
        _ step: String,
        _ passes: [MotionRecording.Pass],
        ticks: [MotionRecorder.Tick],
        startTicks: Int = 2
    ) -> [String] {
        let moving = passes.filter(\.motion)
        guard let first = moving.first, let last = moving.last else {
            print("FRAMES \(step): no pass of a motion")
            return []
        }
        let after = ticks.filter { $0.began > first.time }
        let judged = after.dropFirst(startTicks)
            .filter { $0.began < last.time }
        let start = after.dropFirst(startTicks).first
            .map {
                Int(($0.began - first.time) * 1000)
            }
        let gaps = zip(judged, judged.dropFirst()).map { $1.began - $0.began }
        func ms(_ seconds: Double?) -> String {
            seconds.map { "\(Int($0 * 1000)) ms" } ?? "none"
        }
        let long = judged.filter { $0.seconds > $0.frame }.count
        print(
            "FRAMES \(step): \(moving.count) passes, \(judged.count) ticks judged, start latency \(start.map { "\($0) ms" } ?? "none"), display frame \(ms(judged.map(\.frame).max())), slowest tick \(ms(judged.map(\.seconds).max())), \(long) ticks longer than their frame, longest gap between ticks \(ms(gaps.max()))"
        )
        return judged.enumerated()
            .filter { _, tick in
                !moving.contains {
                    $0.time >= tick.began
                        && $0.time <= tick.began + tick.seconds
                }
            }
            .map { index, tick in
                "\(step) tick \(index + 1) of \(judged.count) at \(String(format: "%.3f", tick.began)) laid out no pass of the motion"
            }
    }

    /// A change of the grid's own lays the grid out once, where the change
    /// ends, and Core Animation plays the motion: between the motion's first
    /// pass and its pass at rest, no pass moves a slot from where the first
    /// pass put it, and the window's clock ticks no frame. The motion's
    /// first pass is the first that moves a slot from where the pass before
    /// it (`before` for the change's first pass) put it: a pass that moves
    /// nothing, such as one for new input, or the click that opens a detail
    /// at no height while it reads, lays out no frame of the motion. A
    /// change that moves no slot has no motion to judge. The check prints
    /// how long the motion ran from its first pass to its rest. Spec: "A
    /// change of the grid's own then runs with no layout of the grid on any
    /// frame".
    static func laysOutOnce(
        _ step: String,
        _ passes: [MotionRecording.Pass],
        before: MotionRecording.Pass?,
        ticks: [MotionRecorder.Tick]
    ) -> [String] {
        let previous = [before] + passes.dropLast().map(Optional.some)
        guard
            let first = passes.indices.first(where: { index in
                passes[index].motion
                    && moves(passes[index], from: previous[index])
            })
        else {
            print("FRAMES \(step): no pass of a motion")
            return []
        }
        guard
            let rest = passes[(first + 1)...].firstIndex(where: { !$0.motion })
        else { return ["\(step): the motion came to no rest"] }
        let began = passes[first].time
        let ended = passes[rest].time
        print(
            "FRAMES \(step): first pass at \(at(passes[first])), at rest \(Int((ended - began) * 1000)) ms later"
        )
        let placed = passes[first].slots
        return passes[(first + 1)..<rest]
            .compactMap { pass in
                let moved = movedSlots(pass, from: placed)
                guard !moved.isEmpty else { return nil }
                return
                    "\(step): a pass at \(at(pass)), \(Int((pass.time - began) * 1000)) ms in, moved \(moved.count) slots in the motion: \(moved.prefix(3).joined(separator: ", "))"
            }
            + ticks.filter { $0.began > began && $0.began < ended }
            .map {
                "\(step): the clock ticked at \(String(format: "%.3f", $0.began)) in the motion"
            }
    }

    /// Prints how long after its input a change's motion began: when the
    /// motion's first pass ran, and when the first sample after that pass
    /// showed the grid moved from the last sample before it. The test judges
    /// no time: a loaded host delays every frame of every app. A change that
    /// moves no slot has no motion to time.
    static func printFirstFrame(_ step: String, _ change: RecordedChange) {
        guard let pass = change.passes.first(where: \.motion) else {
            print("FIRST FRAME \(step): no pass of a motion")
            return
        }
        let shown = change.shownSamples
        func ms(_ seconds: Double) -> String {
            "\(Int((seconds * 1000).rounded())) ms"
        }
        let still = shown.last { $0.time <= pass.time }
        let first = still.flatMap { still in
            shown.first {
                $0.time > pass.time && $0.looksDifferent(from: still)
            }
        }
        print(
            "FIRST FRAME \(step): the motion's first pass \(ms(pass.time - change.input)) after the input, its first frame \(first.map { ms($0.time - change.input) } ?? "in no sample")"
        )
    }
}

extension GridMotionChecks {
    /// The card of the album `albumId` in `facts`, a pass or a sample.
    static func card(
        ofAlbum albumId: String,
        in facts: some GridFacts
    ) -> (key: String, frame: CGRect)? {
        cards(facts).first { $0.key.hasPrefix("album(\"\(albumId)\"") }
            .map { ($0.key, $0.value) }
    }

    /// The frame of the card of the album `albumId` in `facts`, a pass or a
    /// sample, from the top left of the grid's visible area; nil when `facts`
    /// has no card of the album.
    static func cardInView(
        ofAlbum albumId: String,
        in facts: some GridFacts
    ) -> CGRect? {
        card(ofAlbum: albumId, in: facts)?.frame
            .offsetBy(dx: -facts.visible.minX, dy: -facts.visible.minY)
    }

    /// Every frame stacks the cards and headings under every panel shadow,
    /// and every shadow under every detail. Spec: "Cards and artist headings
    /// draw over each other as they slide, and under the open detail's panel
    /// and its shadow."
    static func stacking(_ samples: [MotionRecording.Sample]) -> [String] {
        func layer(_ name: String) -> Int {
            if name.hasPrefix("shadow ") { return 1 }
            return name.hasPrefix("detail") ? 2 : 0
        }
        return samples.compactMap { sample in
            let layers = sample.stack.map(layer)
            return layers == layers.sorted()
                ? nil
                : "\(at(sample)): stacked from the bottom \(layers.map(String.init).joined())"
        }
    }

    static func distance(_ a: CGRect, _ b: CGRect) -> Double {
        max(
            abs(a.minX - b.minX),
            abs(a.minY - b.minY),
            abs(a.maxX - b.maxX),
            abs(a.maxY - b.maxY)
        )
    }

    /// Whether `pass` put a slot somewhere other than `previous` had it; a
    /// change's first pass with no pass before it moves its slots.
    private static func moves(
        _ pass: MotionRecording.Pass,
        from previous: MotionRecording.Pass?
    ) -> Bool {
        guard let previous else { return true }
        return !movedSlots(pass, from: previous.slots).isEmpty
    }

    /// Each slot `pass` put more than half a point from where `placed` had
    /// it, with both frames, in key order.
    private static func movedSlots(
        _ pass: MotionRecording.Pass,
        from placed: [String: CGRect]
    ) -> [String] {
        pass.slots
            .compactMap { key, frame -> String? in
                guard let from = placed[key], distance(from, frame) > 0.5
                else { return nil }
                return "\(key) \(from) to \(frame)"
            }
            .sorted()
    }
}

extension Sequence where Element: GridFacts {
    /// The frame records, which the grid model's checks judge.
    var frames: [BridgeAlbumGridFrame] { map(\.frame) }
}

extension RecordedChange {
    /// How far the change's one spring has come at each of its samples.
    var springShares: [Double] {
        get throws {
            let spring = try oneSpring()
            return samples.map { spring.share(at: $0.time) }
        }
    }
}
