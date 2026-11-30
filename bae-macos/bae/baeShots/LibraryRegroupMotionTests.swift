import AppKit
import BaeKit
import SwiftUI
import Testing

@testable import bae

/// The album grid while the person turns Group by artist on and then off
/// over the real main window, watched from outside the grid as the side
/// pane's motion test watches it (`MotionWatch`).
///
/// At each scroll place, with no open album, with the last album open and
/// with an album open in view:
/// - the scroll stays inside the content;
/// - the album on top before the change keeps its height on screen on
///   every frame, unless the scroll comes to rest at the content's start or
///   end, where the scroll cannot keep it there;
/// - every frame shows the cards as they stand before the change or as
///   they stand after it, and no frame in between.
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

    @Test("the grid keeps its place when regrouped", arguments: sweep)
    func regroup(scene: Scene) async throws {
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

        for grouped in [true, false] {
            let change = "\(scene.name) \(grouped ? "group" : "ungroup")"
            let start = try #require(
                watch.frames.last,
                "\(change): no frame before the change"
            )
            watch.record()
            hosted.session.setGroupAlbumsByArtist(grouped)
            try await watch.untilRest(afterMotion: true)
            #expect(
                hosted.regrouped(grouped),
                "\(change): the list did not change"
            )
            let frames = [start] + watch.frames
            let end = try #require(frames.last)
            let found =
                MotionCheck.scroll(frames)
                + (start.top.map { MotionCheck.held($0, frames) } ?? [])
                + Self.beforeOrAfter(frames, start: start, end: end)
            #expect(
                found.isEmpty,
                "\(change): \(found.count) problems over \(frames.count) frames: \(found.prefix(8).joined(separator: " / "))"
            )
        }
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
            return
                "#\(frame.number): offset \(MotionCheck.points(frame.offset)) shows neither the grid before nor after: \(cards.joined(separator: ", "))"
        }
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
