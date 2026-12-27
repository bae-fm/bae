import BaeKit
import BaeKitViews
import IosComponents
import IosServices
import SwiftUI

/// A library left its store, but deleting this iPhone's files for it
/// failed; Retry finishes deleting them when core says a second attempt can
/// succeed (`canRetry`). The library already left its store, so there is nothing to
/// reset from the cloud.
public struct RemovalIncompleteScreen: View {
    @CountsBody(RemovalIncompleteScreen.self)
    private var countsBody

    let error: DisplayError?
    let canRetry: Bool
    let onRetry: () -> Void

    @State
    private var details: DisplayError?

    public init(
        error: DisplayError?,
        canRetry: Bool,
        onRetry: @escaping () -> Void
    ) {
        self.error = error
        self.canRetry = canRetry
        self.onRetry = onRetry
    }

    public var body: some View {
        NoticeScreen(
            notice: IosNotice(
                Text(verbatim: FailedStep.removal.title),
                tone: .danger,
                look: .centered,
                primary: canRetry
                    ? IosNoticeButton(label: Text("Retry"), action: onRetry)
                    : nil,
                secondary: error.map { error in
                    IosNoticeButton(label: Text("Details")) { details = error }
                }
            ),
            details: $details
        )
        .countsLayout(countsBody)
    }
}
