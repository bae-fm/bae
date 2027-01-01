import AppKit
import BaeKit
import FakeCore
import Testing

@testable import BaeKitViews
@testable import MacComponents
@testable import ShotsHarness
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// The sheet that plays one of a candidate's files before the import, over the
/// app's main window.
@MainActor
@Suite("The audio preview's sheet", .serialized)
struct PreviewOverlayTests {
    private static let target = BridgePreviewTarget(
        path: Data("/music/Here/01 Low Tide Hours.flac".utf8),
        name: "01 Low Tide Hours.flac",
        startSample: 0,
        endSample: nil
    )

    private static let stop = RecordedCall("previewStop")

    @Test("Close stops the preview once and the sheet closes")
    func closeStopsThePreviewOnce() async throws {
        try await Self.checkClosing(.close) { run, _ in
            try run.press(
                try await run.layerControl(named: "Close", "the sheet's Close")
            )
        }
    }

    @Test("Escape stops the preview once and the sheet closes")
    func escapeStopsThePreviewOnce() async throws {
        try await Self.checkClosing(.pressEscape) { run, _ in
            try run.key(.escape)
        }
    }

    @Test("A click beside the sheet stops the preview once and closes it")
    func aPressBesideTheSheetStopsThePreviewOnce() async throws {
        try await Self.checkClosing(.clickScrim) { _, sheet in
            try HostedInput.click(at: NSPoint(x: 20, y: 20), in: sheet)
        }
    }

    @Test("A click on the sheet keeps the preview")
    func aPressOnTheSheetKeepsThePreview() async throws {
        try await Self.withPreview { run, sheet in
            let name = try #require(
                try AccessibilityTree.layerNodes(in: sheet)
                    .first { $0.textWords == Self.target.name }
            )
            let calls = Self.previewCalls(run)
            try await run.checkBudget(.previewOverlay(.clickSheet)) {
                // In the sheet's padding, left of the file's name.
                try HostedInput.click(
                    name,
                    in: sheet,
                    xOffset: -name.width / 2 - 8
                )
                try await run.settled("the click to be taken")
            }
            #expect(Self.previewCalls(run) == calls)
            #expect(sheet.isVisible)
        }
    }

    @Test("The button pauses a preview that plays and plays a paused one")
    func theButtonPausesAPlayingPreviewAndPlaysAPausedOne() async throws {
        try await Self.withPreview { run, _ in
            try await run.checkInteraction(
                .previewOverlay(.pause),
                on: run.app.line,
                call: RecordedCall("previewSetPaused", "true"),
                answer: {
                    run.app.handle.deliverPreview(
                        .paused(target: Self.target, durationMs: 120_000)
                    )
                }
            ) {
                try run.press(
                    try await run.layerControl(named: "Pause", "Pause")
                )
            }
            try await run.checkInteraction(
                .previewOverlay(.play),
                on: run.app.line,
                call: RecordedCall("previewSetPaused", "false"),
                answer: {
                    run.app.handle.deliverPreview(
                        .playing(target: Self.target, durationMs: 120_000)
                    )
                }
            ) {
                try run.press(try await run.layerControl(named: "Play", "Play"))
            }
            _ = try await run.layerControl(named: "Pause", "Pause after Play")
        }
    }

    @Test("A click in the middle of the seek bar seeks to half of the file")
    func aPressOnTheSeekBarSeeksThePreview() async throws {
        try await Self.withPreview { run, sheet in
            let content = try #require(sheet.contentView)
            let bar = try HostedBar(in: content)
            let slider = bar.slider
            #expect(bar.clocks == ["0:30", "2:00"])
            try await run.checkInteraction(
                .previewOverlay(.seek),
                on: run.app.line,
                call: RecordedCall("previewSeekByRatio", "0.5"),
                // The preview has played on for a second past the seek's
                // target, so the bar reads core's line, not the press.
                answer: {
                    run.app.handle.deliverTimeline(
                        Self.timeline(positionMs: 61_000, seeks: 1)
                    )
                }
            ) {
                try HostedInput.track(
                    slider,
                    at: slider.convert(
                        NSPoint(x: slider.bounds.midX, y: slider.bounds.midY),
                        to: nil
                    )
                )
            }
            #expect(bar.clocks == ["1:01", "2:00"])
            #expect(slider.value == 61_000.0 / 120_000)
        }
    }

    /// No step presses Tab to a button and Space: AppKit puts a button in
    /// Tab's order while macOS's Keyboard navigation setting is on, which a
    /// test can turn on only in a hosted window.
    @Test("VoiceOver reads the sheet's controls, and Tab stays in the sheet")
    func theSheetHasNamedControlsAndKeepsTheKeys() async throws {
        try await Self.withPreview { run, sheet in
            let controls = try AccessibilityTree.layerNodes(in: sheet)
                .filter {
                    $0.role == kAXButtonRole || $0.role == kAXSliderRole
                }
                .compactMap(\.controlName)
            #expect(controls == ["Close", "Pause", "Position"])

            for _ in 0..<4 {
                HostedInput.selectNextKey(in: sheet)
                try await run.settled("Tab to move the keys")
                #expect(NSApp.keyWindow === sheet)
            }
            try await run.checkInteraction(
                .previewOverlay(.pressEscape),
                on: run.app.line,
                call: Self.stop,
                answer: { run.app.handle.deliverPreview(.idle) }
            ) {
                try run.key(.escape)
            }
        }
    }

    // MARK: - Staging

    /// The main window with the sheet open on a preview that plays, a quarter
    /// of the way through its file.
    private static func withPreview(
        _ body: (GridWindow, NSWindow) async throws -> Void
    ) async throws {
        try await GridWindow.openFake(.landscape) { run in
            try await run.withKeyFocus {
                run.app.handle.deliverTimeline(
                    timeline(positionMs: 30_000, seeks: 0)
                )
                run.app.handle.deliverPreview(
                    .playing(target: target, durationMs: 120_000)
                )
                try await run.settled("the preview to take the keys") {
                    NSApp.keyWindow !== run.window
                }
                let sheet = try #require(NSApp.keyWindow)
                try await Wait.untilListed(sheet)
                try await body(run, sheet)
            }
        }
    }

    /// Core's timeline of the preview, standing at `positionMs` of its two
    /// minutes.
    private static func timeline(
        positionMs: UInt64,
        seeks: UInt64
    ) -> BridgePlaybackTimeline {
        BridgePlaybackTimeline(
            library: nil,
            preview: BridgePreviewTimelinePoint(
                target: target,
                positionMs: positionMs,
                durationMs: 120_000,
                moving: false,
                atMs: 0,
                seeks: seeks
            )
        )
    }

    /// Closes the sheet with `close`, which stops the preview once, and the
    /// sheet goes once core says the preview has stopped.
    private static func checkClosing(
        _ interaction: PreviewOverlayInteraction,
        _ close: (GridWindow, NSWindow) async throws -> Void
    ) async throws {
        try await withPreview { run, sheet in
            try await run.checkInteraction(
                .previewOverlay(interaction),
                on: run.app.line,
                call: stop,
                answer: { run.app.handle.deliverPreview(.idle) }
            ) {
                try await close(run, sheet)
            }
            try await run.settled("the sheet to close") {
                !sheet.isVisible && NSApp.keyWindow === run.window
            }
        }
    }

    private static func previewCalls(_ run: GridWindow) -> [RecordedCall] {
        run.app.line.calls.all.filter { $0.name.hasPrefix("preview") }
    }
}
