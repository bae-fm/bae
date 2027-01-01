import BaeKit
import BaeKitViews
import IosComponents
import IosServices
import SwiftUI
import os.log

private let logger = Logger.bae("IosWelcomeReset")

/// bae can't open this iPhone's copy of the library, and only a device reset
/// fixes it: the offer, which names where the library is stored, asks first, with the reset's warning. After a
/// failed open, the notice says the library did not open and that its data
/// is wrong. When a reset fails, the notice names the failed step instead,
/// and Retry resets again without the warning the person already accepted,
/// with the notice that the failed reset was to show. When the provider
/// refused the sign-in the reset started from, the notice names the provider
/// and Sign in again… takes Retry's place: it signs in, then resets.
/// Preparing the reset reads this iPhone's state and can fail, which shows
/// as a failed reset does.
public struct IosWelcomeReset: View {
    @CountsBody(IosWelcomeReset.self)
    private var countsBody

    let libraryId: String
    /// Where the library is stored, which the reset loads it from.
    let from: BridgeStoredAt
    let failure: ScreenFailure?
    let prepare: () throws -> BridgeDeviceReset
    let onReset: (BridgeDeviceReset, DisplayError?) -> Void
    let onSignIn: (BridgeDeviceReset, ScreenFailure) -> Void

    @State
    private var offered: BridgeDeviceReset?
    @State
    private var prepareFailure: ScreenFailure?
    @State
    private var details: DisplayError?

    public init(
        libraryId: String,
        from: BridgeStoredAt,
        failure: ScreenFailure?,
        prepare: @escaping () throws -> BridgeDeviceReset,
        onReset: @escaping (BridgeDeviceReset, DisplayError?) -> Void,
        onSignIn: @escaping (BridgeDeviceReset, ScreenFailure) -> Void
    ) {
        self.libraryId = libraryId
        self.from = from
        self.failure = failure
        self.prepare = prepare
        self.onReset = onReset
        self.onSignIn = onSignIn
    }

    public var body: some View {
        NoticeScreen(notice: notice, details: $details)
            .countsLayout(countsBody)
    }

    private var notice: IosNotice {
        let shown = prepareFailure ?? failure
        let offer = IosNoticeButton(
            label: Text(verbatim: bridgeResetWords(from: from).offer.localizedLine),
            confirmation: .reset($offered, from: from) { onReset($0, nil) }
        ) {
            prepared(keeping: nil) { offered = $0 }
        }
        let detailsButton = shown?.error
            .map { error in
                IosNoticeButton(label: Text("Details")) { details = error }
            }
        guard let shown else { return resetRequired(offering: offer) }
        switch shown.step {
        case .deviceReset(_, let resetNotice, let offersSignIn):
            let retry =
                shown.error?.offersRetry == true
                ? IosNoticeButton(label: Text("Retry")) {
                    prepared(keeping: resetNotice) { onReset($0, resetNotice) }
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

    /// Sign in again…, which prepares a reset as Retry does and runs it after
    /// signing in to the provider; `failure` is what the screen shows now.
    private func signInButton(after failure: ScreenFailure) -> IosNoticeButton {
        IosNoticeButton(label: Text("Sign in again…")) {
            prepared(keeping: failure.resetNotice) { onSignIn($0, failure) }
        }
    }

    /// Run `then` on the prepared reset; a failed preparation replaces the
    /// screen's failure and keeps `notice`, which the reset was to show.
    private func prepared(
        keeping notice: DisplayError?,
        then: (BridgeDeviceReset) -> Void
    ) {
        prepareFailure = nil
        do {
            then(try prepare())
        }
        catch {
            logger.failure("Preparing the reset of \(libraryId) failed", error)
            prepareFailure = ScreenFailure(
                resetFrom: from,
                failedWith: error,
                notice: notice
            )
        }
    }
}

extension IosConfirmation {
    /// The question a reset asks while `offered` holds a prepared reset:
    /// the one that names `from`, where the library is stored, the reset's warning, and Reset, which runs
    /// `onReset`.
    public static func reset(
        _ offered: Binding<BridgeDeviceReset?>,
        from: BridgeStoredAt,
        onReset: @escaping (BridgeDeviceReset) -> Void
    ) -> IosConfirmation {
        .presenting(
            offered,
            title: Text(verbatim: bridgeResetWords(from: from).question.localizedLine),
            message: Text(verbatim: localizedCoreString(bridgeRecoveryLines().resetWarning)),
            confirm: Text("Reset"),
            onConfirm: onReset
        )
    }
}
