import AppKit
import FakeCore
import Testing

@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeWorkBudgets

/// Spec, §9.1: Quit waits for the open library's close, which saves the
/// playback state. A quit in a test would end the test's own app, so each
/// test asks the delegate what AppKit asks it on *Quit bae*.
@MainActor
@Suite("Quit", .serialized)
struct QuitTests {
    @Test("A quit closes the library once and lets the app end")
    func quitBaeSavesPlaybackOnceAndClosesSettings() async throws {
        try await OpenApp.with { open in
            _ = try await open.openSettings()
            let application = FakeApplicationTermination()

            try await open.count(.appLifecycle(.quit)) {
                #expect(
                    open.delegate.answerQuit(of: application)
                        == .terminateLater
                )
            } until: {
                application.replies == [true]
            }

            // The close saves the playback state.
            #expect(open.calls("closeLibrary") == [""])
        }
    }

    @Test("A quit whose close fails keeps bae open until the next one")
    func aQuitWhoseCloseFailsKeepsBaeOpenUntilTheNextOne() async throws {
        try await OpenApp.with { handle in
            handle.closeError.change {
                $0 = .Diagnostic(
                    category: .internal,
                    detail: "The fixture could not close"
                )
            }
        } _: { open in
            let settings = try await open.openSettings()
            let application = FakeApplicationTermination()

            try await settings.withKeyFocus {
                try await open.count(.appLifecycle(.quitWithFailingClose)) {
                    #expect(
                        open.delegate.answerQuit(of: application)
                            == .terminateLater
                    )
                } until: {
                    application.replies == [false]
                        && settings.window.attachedSheet != nil
                }

                #expect(open.main.isVisible)
                #expect(settings.window.isVisible)
                try await settings.closeAlert(
                    saying: "The fixture could not close"
                )
            }

            #expect(
                open.delegate.answerQuit(of: application) == .terminateNow
            )
            #expect(open.calls("closeLibrary") == [""])
        }
    }
}

@MainActor
private final class FakeApplicationTermination: ApplicationTermination {
    private(set) var replies: [Bool] = []

    func reply(toApplicationShouldTerminate shouldTerminate: Bool) {
        replies.append(shouldTerminate)
    }
}
