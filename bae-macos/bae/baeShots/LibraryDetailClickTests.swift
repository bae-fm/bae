import AppKit
import BaeKit
import SwiftUI
import Testing

@testable import bae

/// The album grid while the person clicks cards, over the real main window,
/// watched from outside the grid (`MotionWatch`). Each click presses the
/// card as a click does, so the grid keeps the clicked card where it is.
///
/// - A second click while the detail's spring runs, on the same card or on
///   the card beside it: no frame draws two cards over each other, the scroll
///   stays inside the content, and the card clicked stands where it stood
///   before the first click.
/// - A click on a card of another row while the old detail stands above the
///   view: the clicked card stays where it is on every frame.
@MainActor
@Suite("Library detail clicks", .serialized)
struct LibraryDetailClickTests {
    /// Where the second click goes while the first click's spring runs.
    enum Second: Sendable, CustomStringConvertible {
        case sameCard, cardBeside

        var description: String {
            switch self {
            case .sameCard: "same card"
            case .cardBeside: "card beside"
            }
        }
    }

    struct Scene: Sendable, CustomTestStringConvertible {
        let place: HostedMainWindow.Place
        let second: Second

        var testDescription: String { "\(place)-\(second)" }
    }

    nonisolated static let sweep: [Scene] =
        [HostedMainWindow.Place.top, .share(0.4), .end]
        .flatMap { place in
            [Second.sameCard, .cardBeside]
                .map {
                    Scene(place: place, second: $0)
                }
        }

    /// The album the first click opens, and the one beside it in its row.
    static let first = 7
    static let beside = 6

    /// How many display frames the first click's spring runs before the
    /// second click.
    static let springFrames = 5

    @Test(
        "a second click while the detail's spring runs keeps the grid steady",
        arguments: sweep
    )
    func secondClick(scene: Scene) async throws {
        let display = try await ShotDisplay.forTests()
        let hosted = try await HostedMainWindow.host(
            uiStore: UiStore(),
            openPosition: nil,
            on: try display.visibleFrame()
        )
        defer { hosted.window.close() }
        try await hosted.place(scene.place)
        let watch = try MotionWatch(hosted: hosted, on: display.screen())
        defer { watch.stop() }
        try await watch.untilRest(afterMotion: false)

        let opened = "Album Title \(Self.first)"
        let start = try #require(watch.frames.last)
        watch.record()
        try watch.click(card: opened, in: start)
        let content = try #require(hosted.window.contentView)
        try await Wait.untilLaidOut(content) {
            watch.frames.count >= Self.springFrames
        }
        let spring = try #require(watch.frames.last)
        switch scene.second {
        case .sameCard: try watch.click(card: opened, in: spring)
        case .cardBeside:
            try watch.click(card: "Album Title \(Self.beside)", in: spring)
        }
        try await watch.untilRest(afterMotion: true)

        let read = [start] + watch.frames
        let frames = read.filter { $0.failedReads == 0 }
        let end = try #require(frames.last)
        let found =
            MotionCheck.scroll(frames)
            + LibraryDetailMotionTests.ownRows(frames)
            + LibraryDetailMotionTests.steady(
                opened,
                frames,
                start: start,
                end: end
            )
        #expect(
            found.isEmpty,
            "\(scene.testDescription): \(found.count) problems over \(frames.count) frames: \(found.prefix(8).joined(separator: " / "))"
        )
    }

    /// The albums the click on another row opens: the last, in the last row,
    /// while the first row's detail stands above the view.
    @Test("a click on another row's card keeps the card where it is")
    func anotherRow() async throws {
        let display = try await ShotDisplay.forTests()
        let hosted = try await HostedMainWindow.host(
            uiStore: UiStore(),
            openPosition: 0,
            on: try display.visibleFrame()
        )
        defer { hosted.window.close() }
        try await hosted.place(.end)
        let watch = try MotionWatch(hosted: hosted, on: display.screen())
        defer { watch.stop() }
        try await watch.untilRest(afterMotion: false)
        let start = try #require(watch.frames.last)
        #expect(
            start.detail.map { $0.maxY <= 0 } ?? true,
            "the first row's detail is in view: \(start.detail.map(MotionCheck.rect) ?? "")"
        )

        let clicked = "Album Title \(HostedMainWindow.albumCount - 1)"
        watch.record()
        try watch.click(card: clicked, in: start)
        try await watch.untilRest(afterMotion: true)

        let read = [start] + watch.frames
        let frames = read.filter { $0.failedReads == 0 }
        let end = try #require(frames.last)
        let found =
            MotionCheck.scroll(frames)
            + LibraryDetailMotionTests.ownRows(frames)
            + LibraryDetailMotionTests.steady(
                clicked,
                frames,
                start: start,
                end: end
            )
        #expect(
            found.isEmpty,
            "\(found.count) problems over \(frames.count) frames: \(found.prefix(8).joined(separator: " / "))"
        )
    }
}

extension MotionWatch {
    /// Clicks the card titled `words` in `frame`, with the mouse events a
    /// click sends the window.
    @discardableResult
    func click(card words: String, in frame: MotionFrame) throws -> String {
        let card = try #require(
            frame.card(words),
            "no card titled \(words) in view to click"
        )
        let window = hosted.window
        let clip = try #require(hosted.scrollView).contentView
        let visible = clip.convert(clip.bounds, to: nil)
        // The middle of the part of the card in view.
        let top = max(card.frame.minY, 0)
        let bottom = min(card.frame.maxY, frame.visibleHeight)
        let point = NSPoint(
            x: visible.minX + card.frame.midX,
            y: visible.maxY - (top + bottom) / 2
        )
        let hit = window.contentView.flatMap {
            $0.hitTest($0.convert(point, from: nil))
        }
        var slot: NSView? = hit
        while let view = slot, !(view is AlbumGridSlotView) {
            slot = view.superview
        }
        let reached =
            slot.map {
                "the slot at \(MotionCheck.rect($0.frame))"
            } ?? "\(hit.map { String(describing: type(of: $0)) } ?? "no view")"
        for type in [NSEvent.EventType.leftMouseDown, .leftMouseUp] {
            let event = try #require(
                NSEvent.mouseEvent(
                    with: type,
                    location: point,
                    modifierFlags: [],
                    timestamp: ProcessInfo.processInfo.systemUptime,
                    windowNumber: window.windowNumber,
                    context: nil,
                    eventNumber: 0,
                    clickCount: 1,
                    pressure: type == .leftMouseDown ? 1 : 0
                )
            )
            window.sendEvent(event)
        }
        return reached
    }
}
