import AppKit
import BaeKit
import BaeKitViews
import SwiftUI
import Testing

@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeTestSupport

/// Return and Escape answer an alert whose accessory view holds text that can
/// be selected, which would take the keyboard from the alert as it opens.
extension SystemAlertTests {
    /// A view that shows an alert of `message`, `details` and `buttons` while
    /// `answers.isPresented`, and records the button pressed.
    struct Telling: View {
        @Bindable
        var answers: Answers
        var message = "Could not reach the cloud."
        var details: MacAlertWords.Details? = nil
        let buttons: [(String, MacAlertButton.Role)]

        var body: some View {
            Color.clear.macAlert(isPresented: $answers.isPresented) {
                (
                    MacAlertWords(
                        "Error",
                        message: message,
                        details: details
                    ),
                    buttons.map { title, role in
                        MacAlertButton(title, role: role) {
                            answers.pressed.append(title)
                        }
                    }
                )
            }
        }
    }

    /// Presses `key` on the alert that `view` raises, made the key window as
    /// an alert is when the person sees it, and expects the alert to close.
    func press(
        _ key: HostedInput.Key,
        onTheAlertOf view: Telling
    ) async throws {
        try await SnapshotTestSupport.withHostedWindow(
            view.modalWindows(modals),
            size: NSSize(width: 900, height: 632),
            styleMask: [.titled]
        ) { window, _ in
            try await SnapshotTestSupport.untilSheet(on: window, attached: true)
            let alert = try #require(autoreleasepool { window.attachedSheet })
            try await KeyFocusScope.makeKey(alert)
            try HostedInput.dispatch(key, in: alert)
            #expect(
                await SnapshotTestSupport.windowsHold {
                    window.attachedSheet == nil
                },
                "the key answers the alert"
            )
        }
    }

    private static let causes = MacAlertWords.Details(
        copyText: "SqliteFailure(DatabaseBusy)\ndatabase is locked",
        causes: "SqliteFailure(DatabaseBusy)\ndatabase is locked"
    )

    @Test(
        "Return presses the default button of an alert with causes",
        AppHost.foreground
    )
    func returnAnswersAnAlertWithCauses() async throws {
        let answers = Answers()
        try await press(
            .return,
            onTheAlertOf: Telling(
                answers: answers,
                details: Self.causes,
                buttons: [("OK", .regular), ("Cancel", .cancel)]
            )
        )
        #expect(answers.pressed == ["OK"])
    }

    @Test(
        "Escape presses Cancel on an alert with causes",
        AppHost.foreground
    )
    func escapeCancelsAnAlertWithCauses() async throws {
        let answers = Answers()
        try await press(
            .escape,
            onTheAlertOf: Telling(
                answers: answers,
                details: Self.causes,
                buttons: [("OK", .regular), ("Cancel", .cancel)]
            )
        )
        #expect(answers.pressed == ["Cancel"])
    }
}
