import AppKit
import BaeKit
import FakeCore
import Testing

@testable import BaeKitViews
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport
@testable import baeWorkBudgets

/// A file's audio preview takes the keys as it starts, and gives them back as
/// it ends.
@MainActor
@Suite("The audio preview's keys", .serialized)
struct PreviewFocusTests {
    private static let playing = BridgePreviewState.playing(
        target: BridgePreviewTarget(
            path: Data("/music/Here/01 Low Tide Hours.flac".utf8),
            name: "01 Low Tide Hours.flac",
            startSample: 0,
            endSample: nil
        ),
        durationMs: 120_000
    )

    @Test("A preview gives the keys back as it ends")
    func aClosedPreviewGivesTheKeysBack() async throws {
        try await GridWindow.openFake(.landscape) { run in
            try await run.withKeyFocus {
                try await run.focusSearchField()
                try await Self.startPreview(in: run)
                try await run.checkBudget(.playback(.endPreview)) {
                    run.app.handle.deliverPreview(.idle)
                    try await run.settled("the search field to take the keys") {
                        NSApp.keyWindow === run.window && run.isEditingText
                    }
                }
            }
        }
    }

    @Test("A preview that ends under an alert gives the keys back as it closes")
    func aPreviewThatEndsUnderAnAlertGivesTheKeysBackAsItCloses()
        async throws
    {
        try await GridWindow.openFake(.landscape) { run in
            try await run.withKeyFocus {
                try await run.focusSearchField()
                try await Self.startPreview(in: run)
                var failed = BridgePlaybackValues.fake(.stopped)
                failed.failure = .audioOutput(problem: .deviceUnavailable)
                try await run.checkBudget(
                    .playback(.showPlaybackFailureOverPreview)
                ) {
                    run.app.handle.deliverPlayback(failed)
                    try await run.settled("the alert to take the keys") {
                        NSApp.keyWindow?.sheetParent != nil
                    }
                }

                try await run.checkBudget(.playback(.endPreviewUnderAlert)) {
                    run.app.handle.deliverPreview(.idle)
                    try await run.settled("the alert to show on the window") {
                        run.window.attachedSheet != nil
                            && NSApp.keyWindow === run.window.attachedSheet
                    }
                }

                let alert = try await run.openSheet()
                let ok = try run.button("OK", of: alert)
                try await run.checkInteraction(
                    .playback(.dismissPlaybackFailure),
                    on: run.app.line,
                    call: RecordedCall("dismissPlaybackFailure"),
                    answer: {
                        run.app.handle.deliverPlayback(.fake(.stopped))
                    }
                ) {
                    HostedInput.press(ok)
                }
                try await run.settled("the search field to take the keys") {
                    NSApp.keyWindow === run.window && run.isEditingText
                }
            }
        }
    }

    /// Core starts a preview, whose layer takes the keys from the window.
    private static func startPreview(in run: GridWindow) async throws {
        try await run.checkBudget(.playback(.startPreview)) {
            run.app.handle.deliverPreview(playing)
            try await run.settled("the preview to take the keys") {
                NSApp.keyWindow !== run.window
            }
        }
    }
}
