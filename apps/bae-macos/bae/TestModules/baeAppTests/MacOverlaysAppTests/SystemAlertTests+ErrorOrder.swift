import AppKit
import BaeKit
import BaeKitViews
import SwiftUI
import Testing

@testable import MacComponents
@testable import MacServices
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeTestSupport

/// The shared error alert shows every error reported to it, one after another.
extension SystemAlertTests {
    @Test(
        "errors reported before the first is dismissed follow it in order",
        AppHost.foreground
    )
    func errorsFollowOneAnother() async throws {
        try await HostedInApp.withUiStore { uiStore in
            try await SnapshotTestSupport.withHostedWindow(
                Color.clear.errorAlert(uiStore, in: .main)
                    .modalWindows(modals),
                size: NSSize(width: 600, height: 400)
            ) { window, _ in
                window.identifier = ErrorAlertWindow.main.identifier
                uiStore.showError("Could not reach the cloud.")
                uiStore.showError("Could not save the window position.")
                try await untilAlert(
                    saying: "Could not reach the cloud.",
                    on: window
                )
                uiStore.showError("The folder is gone.")
                // An error that says what a waiting one says adds nothing.
                uiStore.showError("Could not save the window position.")
                try await answerAlert(
                    saying: "Could not reach the cloud.",
                    on: window
                )
                try await answerAlert(
                    saying: "Could not save the window position.",
                    on: window
                )
                try await answerAlert(
                    saying: "The folder is gone.",
                    on: window
                )
                try await SnapshotTestSupport.untilSheet(
                    on: window,
                    attached: false
                )
                #expect(uiStore.error(in: .main) == nil)
            }
        }
    }

    @Test(
        "an error whose window has closed shows on another",
        AppHost.foreground
    )
    func anErrorOfAClosedWindowMoves() async throws {
        try await HostedInApp.withUiStore { uiStore in
            try await SnapshotTestSupport.withHostedWindow(
                Color.clear.errorAlert(uiStore, in: .settings)
                    .modalWindows(modals),
                size: NSSize(width: 600, height: 400)
            ) { settings, _ in
                settings.identifier = ErrorAlertWindow.settings.identifier
                try await SnapshotTestSupport.withHostedWindow(
                    Color.clear.errorAlert(uiStore, in: .main)
                        .modalWindows(modals),
                    size: NSSize(width: 600, height: 400)
                ) { main, _ in
                    main.identifier = ErrorAlertWindow.main.identifier
                    uiStore.showError(
                        DisplayError(line: "Could not reach the cloud."),
                        in: .main
                    )
                    uiStore.showError(
                        DisplayError(line: "The folder is gone."),
                        in: .settings
                    )
                    try await untilAlert(
                        saying: "Could not reach the cloud.",
                        on: main
                    )
                    settings.orderOut(nil)
                    try await answerAlert(
                        saying: "Could not reach the cloud.",
                        on: main
                    )
                    try await answerAlert(
                        saying: "The folder is gone.",
                        on: main
                    )
                    // One that arrives for a window already closed, with no
                    // error ahead of it, does too.
                    uiStore.showError(
                        DisplayError(line: "The disk is full."),
                        in: .settings
                    )
                    try await answerAlert(
                        saying: "The disk is full.",
                        on: main
                    )
                }
            }
        }
    }

    /// A window's content, which comes once the window has its identifier: the
    /// app gives a window its identifier before the window shows.
    private struct Opening: View {
        @Bindable
        var answers: Answers
        let uiStore: UiStore

        var body: some View {
            Color.clear.overlay {
                if answers.holdsRaiser {
                    Color.clear.errorAlert(uiStore, in: .main)
                }
            }
        }
    }

    @Test(
        "an error with no window open shows in the next window that opens",
        AppHost.foreground
    )
    func anErrorWaitsForAWindow() async throws {
        try await HostedInApp.withUiStore { uiStore in
            uiStore.showError(
                DisplayError(line: "Could not reach the cloud."),
                in: .settings
            )
            #expect(uiStore.error(in: .settings) == nil)
            let answers = Answers()
            answers.holdsRaiser = false
            try await SnapshotTestSupport.withHostedWindow(
                Opening(answers: answers, uiStore: uiStore)
                    .modalWindows(modals),
                size: NSSize(width: 600, height: 400)
            ) { window, _ in
                window.identifier = ErrorAlertWindow.main.identifier
                answers.holdsRaiser = true
                try await answerAlert(
                    saying: "Could not reach the cloud.",
                    on: window
                )
                try await SnapshotTestSupport.untilSheet(
                    on: window,
                    attached: false
                )
            }
        }
    }

    @Test(
        "an error of a library that closed shows in the open window",
        AppHost.foreground
    )
    func anErrorOfAClosedLibraryShows() async throws {
        try await HostedInApp.withUiStore { closed in
            let open = UiStore(after: closed)
            try await SnapshotTestSupport.withHostedWindow(
                Color.clear.errorAlert(open, in: .main)
                    .modalWindows(modals),
                size: NSSize(width: 600, height: 400)
            ) { window, _ in
                window.identifier = ErrorAlertWindow.main.identifier
                closed.showError("Could not reach the cloud.")
                try await answerAlert(
                    saying: "Could not reach the cloud.",
                    on: window
                )
                try await SnapshotTestSupport.untilSheet(
                    on: window,
                    attached: false
                )
            }
        }
    }

    private func untilAlert(saying message: String, on window: NSWindow)
        async throws
    {
        try await SnapshotTestSupport.untilWindows {
            autoreleasepool {
                window.attachedSheet.map { words(in: $0).contains(message) }
                    == true
            }
        }
    }

    /// Waits for the alert saying `message` on `window`, and presses its OK.
    private func answerAlert(saying message: String, on window: NSWindow)
        async throws
    {
        try await untilAlert(saying: message, on: window)
        let alert = try #require(autoreleasepool { window.attachedSheet })
        HostedInput.press(try #require(buttons(in: alert)["OK"]))
    }

    /// The texts the alert window shows. An alert keeps its last two words on
    /// one line, with a no-break space between them.
    private func words(in alert: NSWindow) -> [String] {
        autoreleasepool {
            alert.contentView.map(SnapshotTestSupport.descendants(of:))?
                .compactMap { $0 as? NSTextField }
                .map {
                    $0.stringValue.replacingOccurrences(
                        of: "\u{00A0}",
                        with: " "
                    )
                } ?? []
        }
    }
}
