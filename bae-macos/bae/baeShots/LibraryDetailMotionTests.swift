import AppKit
import BaeKit
import SwiftUI
import Testing

@testable import bae

/// The album grid while the person opens an album's detail, opens the album
/// beside it in its place, and closes the detail again over the real main
/// window, watched from outside the grid as the side pane's motion test
/// watches it (`MotionWatch`).
///
/// At each scroll place, for an album in the list's last row, one in the row
/// above it and one near the top:
/// - the scroll stays inside the content;
/// - every frame draws each card in its own row: no two cards overlap;
/// - as the detail opens, its row opens on the detail's spring: each card
///   below the open card that stays in view shows on more than one frame on
///   its way;
/// - as another album opens in its place, every frame shows the detail, at
///   the height it stood;
/// - the detail's slot grows to its height on more than one frame;
/// - the open album's card keeps its height on screen on every frame, or,
///   when the content's new height moves the scroll, moves between where it
///   stood before and where it stands after, and never past either.
@MainActor
@Suite("Library detail motion", .serialized)
struct LibraryDetailMotionTests {
    struct Scene: Sendable, CustomTestStringConvertible {
        let place: HostedMainWindow.Place
        let open: Int

        var name: String { "\(place)-open\(open)" }
        /// The album beside the open one in its row of five.
        var beside: Int { open % 5 == 0 ? open + 1 : open - 1 }
        var testDescription: String { name }
    }

    nonisolated static let sweep: [Scene] =
        [HostedMainWindow.Place.top, .share(0.4), .beforeEnd(150), .end]
        .flatMap { place in
            [
                LibrarySidePaneMotionTests.lastAlbum,
                LibrarySidePaneMotionTests.lastAlbum - 4,
                7,
            ]
            .map { Scene(place: place, open: $0) }
        }

    @Test(
        "the grid holds still as a detail opens, changes album and closes",
        arguments: sweep
    )
    func openAndClose(scene: Scene) async throws {
        let display = try await ShotDisplay.forTests()
        // The host opens the album; the test closes it before it scrolls,
        // and opens it again under the watch.
        let hosted = try await HostedMainWindow.host(
            uiStore: UiStore(),
            openPosition: scene.open,
            on: try display.visibleFrame()
        )
        defer { hosted.window.close() }
        hosted.uiStore.selectAlbum(nil)
        try await hosted.settle()
        try await hosted.place(scene.place)
        let watch = try MotionWatch(hosted: hosted, on: display.screen())
        defer { watch.stop() }
        try await watch.untilRest(afterMotion: false)

        for step in Step.allCases {
            let change = "\(scene.name) \(step)"
            let start = try #require(
                watch.frames.last,
                "\(change): no frame before the change"
            )
            watch.record()
            switch step {
            case .open, .close:
                // The detail can open or close out of view, so the watch
                // waits for the content's new height rather than for a
                // motion.
                try await hosted.resizing {
                    hosted.uiStore.selectAlbum(
                        step == .open ? "grid-\(scene.open)" : nil
                    )
                }
                try await watch.untilRest(afterMotion: false)
            case .switchAlbum:
                // The detail shows the other album's title once it has read
                // it, when the title is in view.
                hosted.uiStore.selectAlbum("grid-\(scene.beside)")
                try await watch.untilRest(
                    afterMotion: start.detailTitle != nil
                )
            }
            let read = [start] + watch.frames
            let frames = read.filter { $0.failedReads == 0 }
            let end = try #require(frames.last)
            let found =
                MotionCheck.scroll(frames) + Self.ownRows(frames)
                + Self.check(step, frames, start: start, end: end, in: scene)
            #expect(
                found.isEmpty,
                "\(change): \(found.count) problems over \(frames.count) frames: \(found.prefix(8).joined(separator: " / "))"
            )
        }
    }

    /// What the person does in turn: opens an album, opens the album beside
    /// it in its place, and closes the detail.
    enum Step: CaseIterable, CustomStringConvertible {
        case open, switchAlbum, close

        var description: String {
            switch self {
            case .open: "open"
            case .switchAlbum: "switch"
            case .close: "close"
            }
        }
    }

    /// What `step`'s frames break of its own rules: an open's rows follow
    /// the detail and keep the opened card still, a switch keeps the detail
    /// and ends on the album beside, and a close keeps that album still.
    static func check(
        _ step: Step,
        _ frames: [MotionFrame],
        start: MotionFrame,
        end: MotionFrame,
        in scene: Scene
    ) -> [String] {
        let opened = "Album Title \(scene.open)"
        let beside = "Album Title \(scene.beside)"
        switch step {
        case .open:
            return onTheirWay(frames, start: start, end: end, opened: opened)
                + steady(opened, frames, start: start, end: end)
                + grows(frames, end: end)
        case .switchAlbum:
            let shown =
                start.detailTitle == nil || end.detailTitle == beside
                ? []
                : [
                    "the detail shows \(end.detailTitle ?? "no title"), not \(beside)"
                ]
            return keepsDetail(frames, start: start) + shown
        case .close:
            return steady(beside, frames, start: start, end: end)
        }
    }

    /// Each card below the `opened` card in `start` that moves more than
    /// 20 points and stays in view shows on more than one frame on its way:
    /// at least 2 points from where it starts and from where it ends. A card
    /// that lands in one frame does not move on the detail's spring. A card
    /// that leaves the view can leave in the spring's first, fastest frames.
    static func onTheirWay(
        _ frames: [MotionFrame],
        start: MotionFrame,
        end: MotionFrame,
        opened: String
    ) -> [String] {
        guard let card = start.card(opened) else { return [] }
        return start.cards.filter { $0.frame.minY > card.frame.maxY }
            .compactMap { below in
                let first = below.frame.minY
                guard let last = end.card(below.words)?.frame.minY,
                    abs(last - first) > 20
                else { return nil }
                let between =
                    frames.compactMap {
                        $0.card(below.words)?.frame.minY
                    }
                    .filter { abs($0 - first) > 2 && abs($0 - last) > 2 }
                return between.count > 1
                    ? nil
                    : "\(below.words) moves from \(MotionCheck.points(first)) to \(MotionCheck.points(last)) with \(between.count) frames on its way"
            }
    }

    /// The detail's slot grows from nothing to the height it ends at on
    /// more than one frame: its row opens on the spring, not in one frame.
    /// The slot's height is the grid's own frame of it, whether in view or
    /// not.
    static func grows(_ frames: [MotionFrame], end: MotionFrame) -> [String] {
        guard let full = end.slotHeight, full > 40 else { return [] }
        let heights = frames.compactMap(\.slotHeight)
        let between = heights.filter { $0 > 2 && $0 < full - 2 }
        return between.count > 1
            ? []
            : [
                "the detail's slot grows to \(MotionCheck.points(full)) with \(between.count) frames between; slot heights by frame: \(heights.map(MotionCheck.points).joined(separator: " "))"
            ]
    }

    /// Every frame shows the detail where `start` shows it.
    static func keepsDetail(_ frames: [MotionFrame], start: MotionFrame)
        -> [String]
    {
        guard let before = start.detail else { return [] }
        return frames.compactMap { frame in
            guard let detail = frame.detail else {
                return "#\(frame.number): no detail"
            }
            return abs(detail.minY - before.minY) > 1
                ? "#\(frame.number): the detail at \(MotionCheck.rect(detail)), not at \(MotionCheck.points(before.minY))"
                : nil
        }
    }

    /// No frame draws two cards over each other. Each overlap names where
    /// the two cards stand on every frame, and the offset.
    static func ownRows(_ frames: [MotionFrame]) -> [String] {
        frames.compactMap { frame in
            for (index, card) in frame.cards.enumerated() {
                for other in frame.cards[(index + 1)...]
                where card.frame.insetBy(dx: 1, dy: 1)
                    .intersects(other.frame.insetBy(dx: 1, dy: 1))
                {
                    let path = frames.map { each in
                        let tops = [card.words, other.words]
                            .map { words in
                                each.card(words)
                                    .map {
                                        MotionCheck.points($0.frame.minY)
                                    } ?? "-"
                            }
                        return
                            "#\(each.number) \(MotionCheck.points(each.offset)): \(tops.joined(separator: ","))"
                    }
                    return
                        "#\(frame.number): \(other.words) at \(MotionCheck.rect(other.frame)) over \(card.words) at \(MotionCheck.rect(card.frame)); offset: tops of both by frame: \(path.joined(separator: " "))"
                }
            }
            return nil
        }
    }

    /// The card titled `title`, in view in `start` and `end`, stands on
    /// every frame between its height in `start` and its height in `end`,
    /// and in view.
    static func steady(
        _ title: String,
        _ frames: [MotionFrame],
        start: MotionFrame,
        end: MotionFrame
    ) -> [String] {
        guard let before = start.card(title)?.frame.minY,
            let after = end.card(title)?.frame.minY
        else { return [] }
        let low = min(before, after) - 1
        let high = max(before, after) + 1
        return frames.compactMap { frame in
            guard let card = frame.card(title) else {
                return
                    "#\(frame.number): \(title) out of view at offset \(MotionCheck.points(frame.offset)) of \(MotionCheck.points(frame.end))"
            }
            let top = card.frame.minY
            if top >= low, top <= high {
                return nil
            }
            return
                "#\(frame.number): \(title) at \(MotionCheck.points(top)), outside \(MotionCheck.points(before))...\(MotionCheck.points(after)), offset \(MotionCheck.points(frame.offset)) of \(MotionCheck.points(frame.end))"
        }
    }
}
