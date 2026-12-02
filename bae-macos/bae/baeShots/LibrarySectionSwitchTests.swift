import AppKit
import BaeKit
import SwiftUI
import Testing

@testable import bae

/// The library as the person leaves it for Import and comes back, with an
/// album open, over the real main window, watched from outside the grid
/// (`MotionWatch`): the grid is built again when the library appears, and an
/// open detail is not an open. From the first frame that shows the detail's
/// slot, the slot stands at its full height, and no frame shows the slot
/// growing.
@MainActor
@Suite("Library section switch", .serialized)
struct LibrarySectionSwitchTests {
    static let open = 7

    @Test("the library comes back with its detail open, not opening")
    func comesBack() async throws {
        let display = try await ShotDisplay.forTests()
        let hosted = try await HostedMainWindow.host(
            uiStore: UiStore(),
            openPosition: Self.open,
            on: try display.visibleFrame(),
            extraTracks: 40,
            readDelay: .milliseconds(35)
        )
        defer { hosted.window.close() }
        try await hosted.place(.top)
        let watch = try MotionWatch(hosted: hosted, on: display.screen())
        defer { watch.stop() }
        try await watch.untilRest(afterMotion: false)
        let before = try #require(watch.frames.last)
        let full = try #require(before.slotHeight)

        hosted.uiStore.navigateToImport()
        try await hosted.settle()
        watch.record()
        hosted.uiStore.navigateToLibraryRoot()
        try await Wait.untilLaidOut(try #require(hosted.window.contentView)) {
            watch.frames.contains { ($0.slotHeight ?? 0) > 2 }
        }
        try await watch.untilRest(afterMotion: false)

        let heights = watch.frames.compactMap(\.slotHeight)
        let growing = heights.filter { $0 > 2 && $0 < full - 2 }
        #expect(
            growing.isEmpty,
            "the slot grew to \(MotionCheck.points(full)) over \(growing.count) frames: \(heights.map(MotionCheck.points).joined(separator: " "))"
        )
    }
}
