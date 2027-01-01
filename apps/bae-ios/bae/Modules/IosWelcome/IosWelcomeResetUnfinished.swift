import BaeKit
import BaeKitViews
import IosComponents
import IosServices
import SwiftUI

/// A reset of this iPhone's copy stopped partway, and finishing it failed;
/// finishing tries again from what core kept, without the warning the
/// person already accepted. When the provider refused the sign-in the reset
/// kept, the screen names the provider and offers Sign in again… instead,
/// which signs in, then finishes. With no failure, the screen says the reset
/// didn't finish.
public struct IosWelcomeResetUnfinished: View {
    @CountsBody(IosWelcomeResetUnfinished.self)
    private var countsBody

    /// Where the library is stored, which the reset loads it from.
    let from: BridgeStoredAt
    let failure: ScreenFailure?
    let onFinish: () -> Void
    let onSignIn: (ScreenFailure) -> Void

    @State
    private var details: DisplayError?

    public init(
        from: BridgeStoredAt,
        failure: ScreenFailure?,
        onFinish: @escaping () -> Void,
        onSignIn: @escaping (ScreenFailure) -> Void
    ) {
        self.from = from
        self.failure = failure
        self.onFinish = onFinish
        self.onSignIn = onSignIn
    }

    public var body: some View {
        let words = bridgeResetWords(from: from)
        let finish = IosNoticeButton(
            label: Text(verbatim: words.finish.localizedLine),
            action: onFinish
        )
        NoticeScreen(
            notice: failure.map { failure in
                IosNotice(
                    Text(verbatim: failure.step.title),
                    subtitle: failure.signInLine.map { Text(verbatim: $0) },
                    tone: .danger,
                    look: .centered,
                    primary: failure.offersSignIn
                        ? IosNoticeButton(label: Text("Sign in again…")) {
                            onSignIn(failure)
                        } : finish,
                    secondary: failure.error.map { error in
                        IosNoticeButton(label: Text("Details")) { details = error }
                    }
                )
            }
                ?? IosNotice(
                    Text(verbatim: words.unfinished.localizedLine),
                    tone: .warning,
                    look: .centered,
                    primary: finish
                ),
            details: $details
        )
        .countsLayout(countsBody)
    }
}
