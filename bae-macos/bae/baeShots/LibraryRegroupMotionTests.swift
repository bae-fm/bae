import AppKit
import BaeKit
import SwiftUI
import Testing

@testable import bae

/// The album grid while the person turns Group by artist on and then off,
/// and sorts the list up and down, over the real main window, watched from outside the grid as the side
/// pane's motion test watches it (`MotionWatch`).
///
/// At each scroll place, with no open album, with the last album open and
/// with an album open in view:
/// - the scroll stays inside the content;
/// - a card in view before the change, or the open album's detail, keeps
///   its height on screen on every frame, unless the scroll comes to rest
///   at the content's start or end, where the scroll cannot keep it there:
///   the grid keeps the album on top, or the detail when it is on top;
/// - every frame shows the cards as they stand before the change or as
///   they stand after it, and no frame in between;
/// - the content's height is its height before the change or after it on
///   every frame: the open album's detail, built again in the new list,
///   keeps its row's height.
@MainActor
@Suite("Library regroup motion", .serialized)
struct LibraryRegroupMotionTests {
    struct Scene: Sendable, CustomTestStringConvertible {
        let place: HostedMainWindow.Place
        let open: Int?

        var name: String {
            "\(place)-\(open.map { "open\($0)" } ?? "none")"
        }
        var testDescription: String { name }
    }

    nonisolated static let sweep: [Scene] =
        [HostedMainWindow.Place.top, .share(0.4), .beforeEnd(150)]
        .flatMap { place in
            [
                Scene(place: place, open: nil),
                Scene(place: place, open: 7),
                Scene(place: place, open: LibrarySidePaneMotionTests.lastAlbum),
            ]
        }

    /// One change of the list the person makes, and what shows it made.
    struct Change {
        let name: String
        let apply: @MainActor () -> Void
        let done: @MainActor () -> Bool
    }

    @Test("the grid keeps its place when regrouped", arguments: sweep)
    func regroup(scene: Scene) async throws {
        try await watching(scene) { hosted in
            [true, false]
                .map { grouped in
                    Change(
                        name: grouped ? "group" : "ungroup",
                        apply: {
                            hosted.session.setGroupAlbumsByArtist(grouped)
                        },
                        done: { hosted.regrouped(grouped) }
                    )
                }
        }
    }

    @Test("the grid keeps its place when resorted", arguments: sweep)
    func resort(scene: Scene) async throws {
        try await watching(scene) { hosted in
            [true, false]
                .map { ascending in
                    Change(
                        name: ascending ? "sort up" : "sort down",
                        apply: {
                            hosted.session.albums.setSortCriteria([
                                BridgeSortCriterion(
                                    field: .dateAdded,
                                    direction: ascending
                                        ? .ascending : .descending
                                )
                            ])
                        },
                        done: { hosted.sorted(ascending: ascending) }
                    )
                }
        }
    }

    /// Hosts the window at `scene`'s place, makes each of `changes` in turn
    /// and checks the frames each one draws.
    private func watching(
        _ scene: Scene,
        _ changes: (HostedMainWindow) -> [Change]
    ) async throws {
        let display = try await ShotDisplay.forTests()
        let hosted = try await HostedMainWindow.host(
            uiStore: UiStore(),
            openPosition: scene.open,
            on: try display.visibleFrame()
        )
        defer { hosted.window.close() }
        try await hosted.place(scene.place)
        let watch = try MotionWatch(hosted: hosted, on: display.screen())
        defer { watch.stop() }
        try await watch.untilRest(afterMotion: false)

        for step in changes(hosted) {
            let change = "\(scene.name) \(step.name)"
            let start = try #require(
                watch.frames.last,
                "\(change): no frame before the change"
            )
            watch.record()
            step.apply()
            try await watch.untilRest(afterMotion: true)
            #expect(step.done(), "\(change): the list did not change")
            // A reading that failed to read an element read the tree while
            // views went away, and may miss what its frame showed.
            let read = [start] + watch.frames
            let frames = read.filter { $0.failedReads == 0 }
            let partial = read.filter { $0.failedReads > 0 }
                .map {
                    "#\($0.number) (\($0.failedReads), \($0.cards.count) cards)"
                }
            let end = try #require(frames.last)
            let found =
                MotionCheck.scroll(frames)
                + Self.held(start, frames)
                + Self.beforeOrAfter(frames, start: start, end: end)
                + Self.contentHeights(frames, start: start, end: end)
            #expect(
                found.isEmpty,
                "\(change): \(found.count) problems over \(frames.count) frames, with partial readings \(partial) left out: \(found.prefix(8).joined(separator: " / "))"
            )
        }
    }

    /// A card in view in `start`, or the detail, stands at its height in
    /// `start` on every frame, unless the scroll comes to rest at the
    /// content's start or end, or `start` shows no card and no track row of
    /// the detail, such as the detail's header alone, with nothing to hold.
    static func held(_ start: MotionFrame, _ frames: [MotionFrame])
        -> [String]
    {
        guard let rest = frames.last,
            rest.offset > 0.5, rest.offset < rest.end - 0.5,
            !start.cards.isEmpty || start.detailTop != nil
        else { return [] }
        let cardHeld = start.cards.contains { card in
            frames.allSatisfy { frame in
                frame.card(card.words)
                    .map { abs($0.frame.minY - card.frame.minY) <= 1 } ?? false
            }
        }
        let detailHeld =
            start.detailTop.map { top in
                frames.allSatisfy { frame in
                    frame.detailTop.map { abs($0 - top) <= 1 } ?? false
                }
            } ?? false
        if cardHeld || detailHeld {
            return []
        }
        let top = start.top.map {
            MotionCheck.held($0, frames).prefix(3)
                .joined(separator: " / ")
        }
        let detail = frames.map {
            "#\($0.number) \(MotionCheck.points($0.offset)): \($0.detailTop.map(MotionCheck.points) ?? "-")"
        }
        return [
            "no card in view before the change, nor the detail, keeps its place: \(top ?? "no card in view"); offset and detail top by frame: \(detail.joined(separator: " "))"
        ]
    }

    /// Each frame shows every card where `start` or `end` shows it, and the
    /// same cards.
    static func beforeOrAfter(
        _ frames: [MotionFrame],
        start: MotionFrame,
        end: MotionFrame
    ) -> [String] {
        frames.compactMap { frame in
            if shows(frame, like: start) || shows(frame, like: end) {
                return nil
            }
            let cards = frame.cards.prefix(4)
                .map { "\($0.words) at \(MotionCheck.rect($0.frame))" }
            let nearest = frame.built
                .sorted { abs($0.frame.midY) < abs($1.frame.midY) }
                .prefix(3)
                .map { "\($0.words) at \(MotionCheck.points($0.frame.minY))" }
            return
                "#\(frame.number): offset \(MotionCheck.points(frame.offset)) of \(MotionCheck.points(frame.end)) shows neither the grid before nor after: \(cards.joined(separator: ", ")); \(frame.built.count) cards built, nearest \(nearest.joined(separator: ", "))"
        }
    }

    /// Each frame's content has the height it had before the change or the
    /// height it has after: the content takes no height in between.
    static func contentHeights(
        _ frames: [MotionFrame],
        start: MotionFrame,
        end: MotionFrame
    ) -> [String] {
        let between = frames.filter { frame in
            abs(frame.contentHeight - start.contentHeight) > 1
                && abs(frame.contentHeight - end.contentHeight) > 1
        }
        guard !between.isEmpty else { return [] }
        let heights = frames.map {
            "#\($0.number) \(MotionCheck.points($0.contentHeight))"
        }
        return [
            "the content is neither \(MotionCheck.points(start.contentHeight)) high, as before, nor \(MotionCheck.points(end.contentHeight)), as after, on \(between.count) frames: \(heights.joined(separator: " "))"
        ]
    }

    private static func shows(_ frame: MotionFrame, like other: MotionFrame)
        -> Bool
    {
        frame.cards.count == other.cards.count
            && zip(frame.cards, other.cards)
                .allSatisfy {
                    $0.words == $1.words
                        && MotionCheck.distance($0.frame, $1.frame) <= 1
                }
    }
}
