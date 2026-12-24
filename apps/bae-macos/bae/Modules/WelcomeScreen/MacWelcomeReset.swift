import BaeKit
import BaeKitViews
import MacComponents
import MacServices
import SwiftUI

/// Settings shows this screen when sync finds another installation in this
/// device's place. The screen says why in a centred notice and offers the
/// reset, whose warning an alert shows before the reset runs. When a reset
/// fails, the screen says so, and Retry runs it again without the warning
/// the person already accepted; Sign in again does so after signing in to
/// the provider that refused the sign-in. The screen also offers finishing a
/// reset that stopped partway, once finishing it failed, and signing in again
/// first when the provider refused the sign-in the reset kept. Cancel leaves
/// the first without resetting; Close leaves the second waiting.
public struct MacWelcomeReset: View {
    @CountsBody(MacWelcomeReset.self)
    private var countsBody

    /// Why the screen asks for a reset.
    public enum Prompt {
        /// This device's copy can't be used; resetting discards its unsynced
        /// edits, which the warning says before the person chooses. `retry`
        /// runs a failed reset again, signing in first where the failure
        /// offers Sign in again.
        case offered(retry: (LoadError) -> Void)
        /// A reset already under way stopped partway, and finishing it
        /// failed; finishing tries again, or `signIn` signs in to the
        /// provider again and then finishes it.
        case unfinished(signIn: () -> Void)
    }

    let prompt: Prompt
    /// Why the last reset failed.
    let error: LoadError?
    let onReset: () -> Void
    let onCancel: () -> Void

    @State
    private var confirming = false

    public init(
        prompt: Prompt,
        error: LoadError?,
        onReset: @escaping () -> Void,
        onCancel: @escaping () -> Void
    ) {
        self.prompt = prompt
        self.error = error
        self.onReset = onReset
        self.onCancel = onCancel
    }

    public var body: some View {
        Group {
            switch prompt {
            case .offered(let retry): offered(retry: retry)
            case .unfinished(let signIn): unfinished(signIn: signIn)
            }
        }
        .countsLayout(countsBody)
    }

    private func offered(
        retry: @escaping (LoadError) -> Void
    ) -> some View {
        offeredNotice(retry: retry)
            .padding()
            .frame(maxWidth: .infinity, maxHeight: .infinity)
            .macAlert(isPresented: $confirming) {
                DeviceResetConfirmation.alert { onReset() }
            }
    }

    /// The notice shows the reset's own line, or after a failed reset, the
    /// step that failed as its title with the error behind Details.
    @ViewBuilder
    private func offeredNotice(
        retry: @escaping (LoadError) -> Void
    ) -> some View {
        let cancel = ErrorAction(
            "Cancel",
            shortcut: .cancelAction,
            perform: onCancel
        )
        let offer = ErrorAction("Reset from cloud…") { confirming = true }
        if let error {
            MacNotice(
                title: error.step.title,
                advice: error.noticeLine,
                error: error.error,
                action: error.noticeAction(retry),
                leave: cancel
            )
        }
        else {
            MacNotice(
                title: BridgeErrorCategory.deviceResetRequired.localizedLine,
                advice: nil,
                error: nil,
                look: .centered,
                action: offer,
                secondary: cancel
            )
        }
    }

    private func unfinished(signIn: @escaping () -> Void) -> some View {
        MacStep(
            String(localized: "Finish reset from cloud?"),
            text: BridgeErrorCategory.replacementUnfinished(by: .reset)
                .localizedLine
        ) {
            if let error {
                MacNotice(error: error.error)
                    .frame(maxWidth: WelcomeLayout.columnWidth)
            }
            MacStepActions {
                MacButton("Close", action: onCancel)
                    .keyboardShortcut(.cancelAction)
                if error?.offersSignIn == true {
                    MacButton("Sign in again…", action: signIn)
                        .destructive()
                }
                else {
                    MacButton("Finish reset from cloud", action: onReset)
                        .destructive()
                }
            }
        }
    }
}

/// The alert that asks before this device resets from the cloud.
enum DeviceResetConfirmation {
    /// The alert; Reset runs `onReset`.
    static func alert(
        onReset: @escaping @MainActor () -> Void
    ) -> (MacAlertWords, [MacAlertButton]) {
        (
            MacAlertWords(
                String(localized: "Reset from cloud?"),
                message: localizedCoreString(
                    bridgeRecoveryLines().resetWarning
                )
            ),
            [
                MacAlertButton(
                    String(localized: "Reset"),
                    role: .destructive,
                    action: onReset
                ),
                MacAlertButton(String(localized: "Cancel"), role: .cancel),
            ]
        )
    }
}
