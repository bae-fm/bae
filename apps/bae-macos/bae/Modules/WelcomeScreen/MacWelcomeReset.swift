import BaeKit
import BaeKitViews
import MacComponents
import MacServices
import SettingsWindow
import SwiftUI

/// The screen that offers resetting this device's copy of a library, from
/// Settings when sync stopped on it and from the welcome when it did not
/// open. A centred notice says what is wrong and offers the reset, whose
/// warning an alert shows before it runs. When a reset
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
        case offered(cause: Cause, retry: (LoadError) -> Void)
        /// A reset already under way stopped partway, and finishing it
        /// failed; finishing tries again, or `signIn` signs in to the
        /// provider again and then finishes it.
        case unfinished(signIn: () -> Void)
    }

    /// Why this device's copy can't be used.
    public enum Cause {
        /// The library did not open.
        case openFailed
        /// Sync stopped on it, for the cause the Sync page's fix carries.
        case syncStopped(BridgeSyncResetCause)

        /// The notice's title.
        fileprivate var title: String {
            switch self {
            case .openFailed:
                LoadError.libraryOpenTitle
            case .syncStopped:
                BridgeErrorCategory.deviceResetRequired.localizedLine
            }
        }

        /// What the notice says under its title, of a library whose reset says
        /// `words`.
        fileprivate func advice(_ words: BridgeResetWords) -> String {
            switch self {
            case .openFailed:
                LoadError.damagedLibraryLine
            case .syncStopped(.replaced):
                BridgeSyncCause.macReplacedLine
            case .syncStopped(.dataDamaged):
                words.dataDamaged.localizedLine
            }
        }
    }

    /// Where the library is stored, which the reset loads it from.
    let from: BridgeStoredAt
    let prompt: Prompt
    /// Why the last reset failed.
    let error: LoadError?
    let onReset: () -> Void
    let onCancel: () -> Void

    @State
    private var confirming = false

    public init(
        from: BridgeStoredAt,
        prompt: Prompt,
        error: LoadError?,
        onReset: @escaping () -> Void,
        onCancel: @escaping () -> Void
    ) {
        self.from = from
        self.prompt = prompt
        self.error = error
        self.onReset = onReset
        self.onCancel = onCancel
    }

    public var body: some View {
        Group {
            switch prompt {
            case .offered(let cause, let retry):
                offered(cause: cause, retry: retry)
            case .unfinished(let signIn): unfinished(signIn: signIn)
            }
        }
        .countsLayout(countsBody)
    }

    private func offered(
        cause: Cause,
        retry: @escaping (LoadError) -> Void
    ) -> some View {
        offeredNotice(cause: cause, retry: retry)
            .padding()
            .frame(maxWidth: .infinity, maxHeight: .infinity)
            .macAlert(isPresented: $confirming) {
                DeviceResetConfirmation.alert(from: from) { onReset() }
            }
    }

    /// The notice says what is wrong by `cause`, or after a failed reset,
    /// shows the step that failed as its title with the error behind Details.
    @ViewBuilder
    private func offeredNotice(
        cause: Cause,
        retry: @escaping (LoadError) -> Void
    ) -> some View {
        let cancel = ErrorAction(
            "Cancel",
            shortcut: .cancelAction,
            perform: onCancel
        )
        let words = bridgeResetWords(from: from)
        let offer = ErrorAction(verbatim: words.offer.localizedLine) {
            confirming = true
        }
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
                title: cause.title,
                advice: cause.advice(words),
                error: nil,
                look: .centered,
                action: offer,
                secondary: cancel
            )
        }
    }

    private func unfinished(signIn: @escaping () -> Void) -> some View {
        let words = bridgeResetWords(from: from)
        return MacStep(
            words.finishQuestion.localizedLine,
            text: words.unfinished.localizedLine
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
                    MacButton(
                        verbatim: words.finish.localizedLine,
                        action: onReset
                    )
                    .destructive()
                }
            }
        }
    }
}

/// The alert that asks before the library on this device is loaded again.
enum DeviceResetConfirmation {
    /// The alert before a reset that loads the library `from` where it is
    /// stored; Reset runs `onReset`.
    static func alert(
        from: BridgeStoredAt,
        onReset: @escaping @MainActor () -> Void
    ) -> (MacAlertWords, [MacAlertButton]) {
        (
            MacAlertWords(
                bridgeResetWords(from: from).question.localizedLine,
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
