import BaeKit
import BaeKitViews
import IosComponents
import IosServices
import SwiftUI

/// What stopped the app getting further: bae could not start or open its
/// secure storage, could not list this iPhone's libraries, or a library did
/// not open. A listing or an
/// open offers Retry when making the same call again can get past the
/// failure, and Details shows the causes.
public struct IosWelcomeOpeningFailed: View {
    @CountsBody(IosWelcomeOpeningFailed.self)
    private var countsBody

    let failure: ScreenFailure
    let onRetry: () -> Void

    @State
    private var details: DisplayError?

    public init(
        failure: ScreenFailure,
        onRetry: @escaping () -> Void
    ) {
        self.failure = failure
        self.onRetry = onRetry
    }

    public var body: some View {
        NoticeScreen(
            notice: IosNotice(
                Text(verbatim: failure.step.title),
                subtitle: failure.step.line.map { Text(verbatim: $0) },
                tone: .danger,
                look: .centered,
                primary: retry,
                secondary: failure.error.map { error in
                    IosNoticeButton(label: Text("Details")) { details = error }
                }
            ),
            details: $details
        )
        .countsLayout(countsBody)
    }

    private var retry: IosNoticeButton? {
        guard failure.error?.offersRetry == true else { return nil }
        switch failure.step {
        case .libraryOpen, .libraryList:
            return IosNoticeButton(label: Text("Retry"), action: onRetry)
        case .startup, .secureStorage, .deviceReset, .removal:
            return nil
        }
    }
}
