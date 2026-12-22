import BaeKit
import BaeKitViews
import IosComponents
import IosServices
import SwiftUI

/// A reset of this iPhone's copy stopped partway, and finishing it failed;
/// finishing tries again from what core kept, without the warning the
/// person already accepted. With no failure, the screen says the reset
/// didn't finish.
public struct IosWelcomeResetUnfinished: View {
    @CountsBody(IosWelcomeResetUnfinished.self)
    private var countsBody

    let failure: ScreenFailure?
    let onFinish: () -> Void

    @State
    private var details: DisplayError?

    public init(
        failure: ScreenFailure?,
        onFinish: @escaping () -> Void
    ) {
        self.failure = failure
        self.onFinish = onFinish
    }

    public var body: some View {
        let finish = IosNoticeButton(
            label: Text("Finish reset from cloud"),
            action: onFinish
        )
        NoticeScreen(
            notice: failure.map { failure in
                IosNotice(
                    Text(verbatim: failure.step.title),
                    tone: .danger,
                    look: .centered,
                    primary: finish,
                    secondary: failure.error.map { error in
                        IosNoticeButton(label: Text("Details")) { details = error }
                    }
                )
            }
                ?? IosNotice(
                    Text(
                        verbatim: localizedCoreString(
                            bridgeRecoveryLines().resetUnfinished
                        )
                    ),
                    tone: .warning,
                    look: .centered,
                    primary: finish
                ),
            details: $details
        )
        .countsLayout(countsBody)
    }
}
