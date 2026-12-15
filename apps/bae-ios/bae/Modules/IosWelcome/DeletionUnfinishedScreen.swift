import BaeKit
import BaeKitViews
import IosComponents
import IosServices
import SwiftUI

/// Removing a library from this iPhone stopped partway, after this iPhone
/// began leaving it; finishing removes it. Cancel leaves it waiting.
public struct DeletionUnfinishedScreen: View {
    @CountsBody(DeletionUnfinishedScreen.self)
    private var countsBody

    let failure: ScreenFailure?
    let onFinish: () -> Void
    let onLeave: () -> Void

    @State
    private var details: DisplayError?

    public init(
        failure: ScreenFailure?,
        onFinish: @escaping () -> Void,
        onLeave: @escaping () -> Void
    ) {
        self.failure = failure
        self.onFinish = onFinish
        self.onLeave = onLeave
    }

    public var body: some View {
        IosScreen {
            VStack(spacing: ThemeSpace.section) {
                IosNotice(
                    Text(
                        verbatim: localizedCoreString(
                            bridgeRecoveryLines().deletionUnfinished
                        )
                    ),
                    tone: .warning,
                    look: .centered,
                    primary: IosNoticeButton(
                        label: Text("Finish removing this library"),
                        action: onFinish
                    ),
                    secondary: IosNoticeButton(label: Text("Cancel"), action: onLeave)
                )
                if let failure, let error = failure.error {
                    IosNotice(
                        Text(verbatim: failure.step.title),
                        subtitle: Text(verbatim: error.line),
                        tone: .danger,
                        primary: error.detail == nil
                            ? nil
                            : IosNoticeButton(label: Text("Details")) {
                                details = error
                            }
                    )
                }
            }
            .padding(.vertical, ThemeSpace.page)
            .padding(.horizontal, ThemeSpace.edge)
            .frame(maxWidth: .infinity, maxHeight: .infinity)
        }
        .failureAlert($details)
        .countsLayout(countsBody)
    }
}
