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
    /// layers show at once, with no animation on a window past every display.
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
    }

    /// The buttons the alert window holds, by title.
    private func buttons(in alert: NSWindow) -> [String: NSButton] {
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
                (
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

    /// A window with a sheet, whose failure alert is raised by the window's
    /// view and not by the sheet's.
    private struct FailedUnderASheet: View {
        @Bindable
        var failed: Failed
        @Bindable
        var sheet: Sheet

        var body: some View {
            Color.clear
                .errorAlert("Error", error: $failed.error)
                .sheet(isPresented: $sheet.isPresented) {
                    Color.clear.frame(width: 300, height: 200)
                }
        }
    }

    @MainActor
    @Observable
    final class Failed {
        var error: DisplayError?
    }

    @Test(
        "a failure's alert shows again on the window when the sheet under it closes",
        AppHost.foreground
    )
    func aFailureAlertOutlivesItsSheet() async throws {
        let failed = Failed()
        let sheet = Sheet()
        try await SnapshotTestSupport.withHostedWindow(
            FailedUnderASheet(failed: failed, sheet: sheet)
                .modalWindows(modals),
            size: NSSize(width: 600, height: 400)
        ) { window, _ in
            try await SnapshotTestSupport.untilSheet(on: window, attached: true)
            let under = try #require(autoreleasepool { window.attachedSheet })
            failed.error = DisplayError(line: "Could not reach the cloud.")
            #expect(
                await SnapshotTestSupport.windowsHold {
                    under.attachedSheet != nil
                },
                "the alert is raised on the sheet"
            )
            sheet.isPresented = false
            #expect(
                await SnapshotTestSupport.windowsHold {
                    window.attachedSheet.map { $0 !== under } == true
                },
                "the alert shows again on the window"
            )
            #expect(failed.error != nil, "the failure is not dismissed")
            let alert = try #require(autoreleasepool { window.attachedSheet })
            HostedInput.press(try #require(buttons(in: alert)["OK"]))
            #expect(
                await SnapshotTestSupport.windowsHold {
                    window.attachedSheet == nil && failed.error == nil
                },
                "the answer dismisses the failure"
            )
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
