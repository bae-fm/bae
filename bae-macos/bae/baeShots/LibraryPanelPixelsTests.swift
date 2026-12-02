import AppKit
import BaeKit
import SwiftUI
import Testing

@testable import bae

/// The album grid while the person opens and closes a detail taller than the
/// grid's visible area, read from the pixels the window draws
/// (`WindowPixels`) rather than from the accessibility tree: on every frame
/// that shows the detail's panel, the panel's top edge stands at its slot's
/// top, so the panel opens and closes with its row, never drawn above it.
@MainActor
@Suite("Library panel pixels", .serialized)
struct LibraryPanelPixelsTests {
    @Test("the detail panel stays at the top of its row as it opens and closes")
    func openAndClose() async throws {
        let display = try await ShotDisplay.forTests()
        let hosted = try await HostedMainWindow.host(
            uiStore: UiStore(),
            openPosition: nil,
            on: try display.visibleFrame(),
            extraTracks: 40,
            readDelay: .milliseconds(35)
        )
        defer { hosted.window.close() }
        try await hosted.place(.top)
        let watch = try MotionWatch(hosted: hosted, on: display.screen())
        defer { watch.stop() }
        try await watch.untilRest(afterMotion: false)
        let start = try #require(watch.frames.last)
        let scroll = try #require(hosted.scrollView)
        let visible = scroll.contentView.convert(
            scroll.contentView.bounds,
            to: nil
        )
        // The panel's right margin: inside the panel, right of its close
        // button, clear of the covers.
        let x = Int(visible.minX) + 16 + 1148 - 12
        let pixels = WindowPixels()
        try await pixels.start(window: hosted.window, columns: [x])
        defer { Task { await pixels.stop() } }
        let first = try #require(start.firstCard)
        let viewTop = Int(hosted.window.frame.height - visible.maxY)
        var found: [String] = []
        var panel: [UInt8] = []
        var slotTop = 0
        for step in ["open", "close"] {
            pixels.forget()
            watch.record()
            if step == "open" {
                try watch.click(card: first.words, in: start)
            }
            else {
                hosted.uiStore.closeAlbumDetail()
            }
            try await watch.untilRest(afterMotion: true)
            try await Task.sleep(for: .milliseconds(300))
            let frames = pixels.frames
            guard let last = frames.last else {
                found.append("\(step): no pixel frames")
                continue
            }
            if step == "open" {
                slotTop = Int(watch.frames.last?.slotTop ?? 0)
                panel = last.colour(column: 0, row: viewTop + slotTop + 20)
            }
            found += Self.offTop(
                step,
                frames,
                panel: panel,
                slotTop: slotTop,
                viewTop: viewTop
            )
        }
        #expect(
            found.isEmpty,
            "\(found.count) frames draw the panel off its slot's top: \(found.prefix(10).joined(separator: " / "))"
        )
    }

    /// The frames whose panel, found by its colour down the column, has its
    /// top anywhere but at the slot's top.
    static func offTop(
        _ step: String,
        _ frames: [WindowPixels.Frame],
        panel colour: [UInt8],
        slotTop: Int,
        viewTop: Int
    ) -> [String] {
        // The panel draws only inside the visible area.
        guard slotTop >= 0 else { return [] }
        return frames.compactMap { frame in
            guard let run = frame.run(column: 0, colour: colour),
                run.count > 8
            else { return nil }
            let top = max(run.lowerBound - viewTop, 0)
            return abs(top - slotTop) > 2
                ? "\(step) t=\(Int((frame.time - frames[0].time) * 1000))ms: the panel's top is at \(top), its slot's at \(slotTop)"
                : nil
        }
    }
}

extension MotionFrame {
    /// The card at the top left of the cards in view.
    var firstCard: Card? {
        cards.min {
            ($0.frame.minY, $0.frame.minX) < ($1.frame.minY, $1.frame.minX)
        }
    }
}
