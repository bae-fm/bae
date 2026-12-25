import AppKit
import BaeKit
import BaeKitViews
import SwiftUI
import Testing

@testable import MacComponents
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeTestSupport

/// Every Mac alert is macOS's own alert, NSAlert, as a sheet on the window,
/// sheet or layer it opens from, with the app icon.
@MainActor
@Suite("System alert", .serialized)
struct SystemAlertTests {
    /// The stack the test's window presents its layers on. Its alerts and
    /// layers show at once, with no animation.
    let modals = ModalWindows(
        animates: false,
        bugReporter: BugReports.recording()
    )

    /// What a test's alert did: the button whose action ran.
    @MainActor
    @Observable
    final class Answers {
        var pressed: [String] = []
        var isPresented = true
        var suppressed = false
        /// Whether the view that raises the alert is in the window.
        var holdsRaiser = true
        /// How many alerts were built.
        var built = 0
    }

    /// The buttons the alert window holds, by title.
    func buttons(in alert: NSWindow) -> [String: NSButton] {
        var found: [String: NSButton] = [:]
        func visit(_ view: NSView) {
            if let button = view as? NSButton { found[button.title] = button }
            view.subviews.forEach(visit)
        }
        autoreleasepool { alert.contentView.map(visit) }
        return found
    }

    /// A view that shows a destructive confirmation with a suppression box
    /// while `answers.isPresented`, and records the button pressed.
    private struct Confirming: View {
        @Bindable
        var answers: Answers

        var body: some View {
            Color.clear.macAlert(isPresented: $answers.isPresented) {
                answers.built += 1
                return (
                    MacAlertWords(
                        "Delete this album?",
                        message: "Its files will be deleted.",
                        suppression: .init(
                            "Do not show this again",
                            isOn: $answers.suppressed
                        )
                    ),
                    [
                        MacAlertButton("Delete", role: .destructive) {
                            answers.pressed.append("Delete")
                        },
                        MacAlertButton("Keep", role: .cancel) {
                            answers.pressed.append("Keep")
                        },
                    ]
                )
            }
        }
    }

    @Test(
        "an alert is a sheet of macOS's own on its window until it closes",
        AppHost.foreground
    )
    func anAlertIsASheetOnItsWindow() async throws {
        let answers = Answers()
        try await SnapshotTestSupport.withHostedWindow(
            Confirming(answers: answers).modalWindows(modals),
            size: NSSize(width: 600, height: 400)
        ) { window, _ in
            #expect(
                await SnapshotTestSupport.windowsHold {
                    window.attachedSheet != nil
                },
                "the alert is raised"
            )
            let alert = try #require(autoreleasepool { window.attachedSheet })
            let shown = buttons(in: alert)
            // Listed first, the default sits on the right; a destructive
            // default takes no Return, and the cancel button takes Escape.
            let delete = try #require(shown["Delete"])
            let keep = try #require(shown["Keep"])
            #expect(delete.hasDestructiveAction)
            #expect(delete.keyEquivalent.isEmpty)
            #expect(keep.keyEquivalent == "\u{1b}")
            #expect(shown["Do not show this again"] != nil)

            answers.isPresented = false
            #expect(
                await SnapshotTestSupport.windowsHold {
                    window.attachedSheet == nil
                },
                "the alert closes with its view's state"
            )
            #expect(!alert.isVisible, "the closed alert leaves the screen")
            #expect(answers.pressed.isEmpty, "closing presses no button")
        }
    }

    @Test(
        "a button runs its action, the box writes its binding, and the alert closes",
        AppHost.foreground
    )
    func aButtonAnswersTheAlert() async throws {
        let answers = Answers()
        try await SnapshotTestSupport.withHostedWindow(
            Confirming(answers: answers).modalWindows(modals),
            size: NSSize(width: 600, height: 400)
        ) { window, _ in
            #expect(
                await SnapshotTestSupport.windowsHold {
                    window.attachedSheet != nil
                },
                "the alert is raised"
            )
            let alert = try #require(autoreleasepool { window.attachedSheet })
            let shown = buttons(in: alert)
            HostedInput.press(try #require(shown["Do not show this again"]))
            HostedInput.press(try #require(shown["Delete"]))
            #expect(
                await SnapshotTestSupport.windowsHold {
                    window.attachedSheet == nil
                },
                "the answer closes the alert"
            )
            #expect(answers.pressed == ["Delete"])
            #expect(answers.suppressed)
            #expect(!answers.isPresented)
        }
    }

    /// A window with a sheet, whose alert is raised by the window's view and
    /// not by the sheet's.
    private struct RaisedUnderASheet: View {
        @Bindable
        var answers: Answers
        @Bindable
        var sheet: Sheet

        var body: some View {
            Confirming(answers: answers)
                .sheet(isPresented: $sheet.isPresented) {
                    Color.clear.frame(width: 300, height: 200)
                }
        }
    }

    @MainActor
    @Observable
    final class Sheet {
        var isPresented = true
        /// Whether the sheet's content holds the view that raises its
        /// failure.
        var holdsRaiser = true
    }

    @Test(
        "an alert on a sheet that closes under it answers as cancelled",
        AppHost.foreground
    )
    func anAlertGoesWithItsSheet() async throws {
        let answers = Answers()
        answers.isPresented = false
        let sheet = Sheet()
        try await SnapshotTestSupport.withHostedWindow(
            RaisedUnderASheet(answers: answers, sheet: sheet)
                .modalWindows(modals),
            size: NSSize(width: 600, height: 400)
        ) { window, _ in
            try await SnapshotTestSupport.untilSheet(on: window, attached: true)
            let under = try #require(autoreleasepool { window.attachedSheet })
            answers.isPresented = true
            #expect(
                await SnapshotTestSupport.windowsHold {
                    under.attachedSheet != nil
                },
                "the alert is raised on the sheet"
            )
            sheet.isPresented = false
            #expect(
                await SnapshotTestSupport.windowsHold {
                    !answers.isPresented && under.attachedSheet == nil
                        && window.attachedSheet == nil
                },
                "the alert goes with the sheet"
            )
            #expect(answers.pressed == ["Keep"])
        }
    }

    @Test(
        "an alert raised from a layer shows on the layer's panel",
        AppHost.foreground
    )
    func anAlertFromALayerShowsOnItsPanel() async throws {
        let answers = Answers()
        try await SnapshotTestSupport.withHostedWindow(
            Color.clear
                .macLayers([
                    MacLayer(id: "editor") { Confirming(answers: answers) }
                ])
                .modalWindows(modals),
            size: NSSize(width: 600, height: 400)
        ) { window, _ in
            #expect(
                await SnapshotTestSupport.windowsHold {
                    modals.panels.first?.attachedSheet != nil
                },
                "the alert is raised on the layer"
            )
            #expect(autoreleasepool { window.attachedSheet } == nil)
            answers.isPresented = false
            #expect(
                await SnapshotTestSupport.windowsHold {
                    modals.panels.first?.attachedSheet == nil
                },
                "the alert closes"
            )
        }
    }
}

extension SystemAlertTests {
    /// `Confirming`, while `answers.holdsRaiser`.
    private struct ConfirmingWhileHeld: View {
        let answers: Answers

        var body: some View {
            if answers.holdsRaiser {
                Confirming(answers: answers)
            }
            else {
                Color.clear
            }
        }
    }

    @Test(
        "an alert whose state clears closes after its window's layout",
        AppHost.foreground
    )
    func anAlertWhoseStateClearsClosesAfterLayout() async throws {
        let answers = Answers()
        try await SnapshotTestSupport.withHostedWindow(
            Confirming(answers: answers).modalWindows(modals),
            size: NSSize(width: 600, height: 400)
        ) { window, _ in
            try await SnapshotTestSupport.untilSheet(on: window, attached: true)
            try window.closeSheet { answers.isPresented = false }
            try await SnapshotTestSupport.untilSheet(
                on: window,
                attached: false
            )
            #expect(answers.pressed.isEmpty)
        }
    }

    @Test(
        "an alert whose view leaves closes after its window's layout",
        AppHost.foreground
    )
    func anAlertWhoseViewLeavesClosesAfterLayout() async throws {
        let answers = Answers()
        try await SnapshotTestSupport.withHostedWindow(
            ConfirmingWhileHeld(answers: answers).modalWindows(modals),
            size: NSSize(width: 600, height: 400)
        ) { window, _ in
            try await SnapshotTestSupport.untilSheet(on: window, attached: true)
            try window.closeSheet { answers.holdsRaiser = false }
            try await SnapshotTestSupport.untilSheet(
                on: window,
                attached: false
            )
            #expect(answers.pressed.isEmpty)
        }
    }

    @Test(
        "a state set and cleared before the run loop turns leaves no alert up",
        AppHost.foreground
    )
    func aStateClearedBeforeTheRunLoopTurnsLeavesNoAlert() async throws {
        let answers = Answers()
        answers.isPresented = false
        try await SnapshotTestSupport.withHostedWindow(
            Confirming(answers: answers).modalWindows(modals),
            size: NSSize(width: 600, height: 400)
        ) { window, _ in
            answers.isPresented = true
            window.layoutIfNeeded()
            answers.isPresented = false
            window.layoutIfNeeded()
            // Runs after the blocks that the two changes asked for.
            await withCheckedContinuation { ran in
                RunLoop.main.perform(inModes: [.common]) { ran.resume() }
            }
            #expect(answers.built == 1, "the first change raised no alert")
            try await SnapshotTestSupport.untilSheet(
                on: window,
                attached: false
            )
        }
    }
}
