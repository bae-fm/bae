import BaeKit
import BaeKitViews
import IosComponents
import IosServices
import SwiftUI

/// bae can't open this iPhone's copy of the library, and only a device reset
/// fixes it: the offer, which names where the library is stored, asks first, with the reset's warning. After a
/// failed open, the notice says the library did not open and that its data
/// is wrong. When a reset fails, the notice names the failed step instead,
/// and Retry resets again without the warning the person already accepted,
/// with the notice that the failed reset was to show. When the provider
/// refused the sign-in the reset started from, the notice names the provider
/// and Sign in again… takes Retry's place: it signs in, then resets.
public struct IosWelcomeReset: View {
    @CountsBody(IosWelcomeReset.self)
    private var countsBody

    /// Where the library is stored, which the reset loads it from.
    let from: BridgeStoredAt
    let failure: ScreenFailure?
    let onReset: (DisplayError?) -> Void
    let onSignIn: (ScreenFailure) -> Void

    @State
    private var asksToReset = false
    @State
    private var details: DisplayError?

    public init(
        from: BridgeStoredAt,
        failure: ScreenFailure?,
        onReset: @escaping (DisplayError?) -> Void,
        onSignIn: @escaping (ScreenFailure) -> Void
    ) {
        self.from = from
        self.failure = failure
        self.onReset = onReset
        self.onSignIn = onSignIn
    }

    public var body: some View {
        NoticeScreen(notice: notice, details: $details)
            .countsLayout(countsBody)
    }

    private var notice: IosNotice {
        let offer = IosNoticeButton(
            label: Text(verbatim: bridgeResetWords(from: from).offer.localizedLine),
            confirmation: .reset(asking: $asksToReset, from: from) { onReset(nil) }
        ) {
            asksToReset = true
        }
        let detailsButton = failure?.error
            .map { error in
                IosNoticeButton(label: Text("Details")) { details = error }
            }
        guard let shown = failure else { return resetRequired(offering: offer) }
        switch shown.step {
        case .deviceReset(_, let resetNotice, let offersSignIn):
            let retry =
                shown.error?.offersRetry == true
                ? IosNoticeButton(label: Text("Retry")) {
                    onReset(resetNotice)
                } : nil
            return IosNotice(
                Text(verbatim: shown.step.title),
                subtitle: shown.signInLine.map { Text(verbatim: $0) },
                tone: .danger,
                look: .centered,
                primary: offersSignIn ? signInButton(after: shown) : retry,
                secondary: detailsButton
            )
        case .libraryOpen:
            return IosNotice(
                Text(verbatim: shown.step.title),
                subtitle: Text("Something is wrong with this library’s data."),
                tone: .danger,
                look: .centered,
                primary: offer,
                secondary: detailsButton
            )
        case .startup, .secureStorage, .libraryList, .removal:
            return resetRequired(offering: offer)
        }
    }

    /// The offer of a reset with no failure to show: this iPhone's copy needs
    /// one.
    private func resetRequired(offering offer: IosNoticeButton) -> IosNotice {
        IosNotice(
            Text(
                verbatim: localizedCoreString(
                    bridgeRecoveryLines().deviceResetRequired
                )
            ),
            tone: .danger,
            look: .centered,
            primary: offer
        )
    }

    /// Sign in again…, which resets after signing in to the provider; `failure`
    /// is what the screen shows now.
    private func signInButton(after failure: ScreenFailure) -> IosNoticeButton {
        IosNoticeButton(label: Text("Sign in again…")) {
            onSignIn(failure)
        }
    }
}

extension IosConfirmation {
    /// The question a reset asks while `asking` is true: the one that names
    /// `from`, where the library is stored, the reset's warning, and Reset,
    /// which runs `onReset`.
    public static func reset(
        asking: Binding<Bool>,
        from: BridgeStoredAt,
        onReset: @escaping () -> Void
    ) -> IosConfirmation {
        IosConfirmation(
            Text(verbatim: bridgeResetWords(from: from).question.localizedLine),
            message: Text(verbatim: localizedCoreString(bridgeRecoveryLines().resetWarning)),
            confirm: Text("Reset"),
            isPresented: asking,
            onConfirm: onReset
        )
    }
}
