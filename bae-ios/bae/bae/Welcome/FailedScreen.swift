import BaeKit
import SwiftUI

/// What stopped the app getting further: bae could not start, could not
/// list this iPhone's libraries, or a library did not open. A listing or an
/// open offers Retry when making the same call again can get past the
/// failure, and Details shows the causes.
struct FailedScreen: View {
    let failure: ScreenFailure
    let onRetry: () -> Void

    @State
    private var details: DisplayError?

    var body: some View {
        NoticeScreen(
            notice: IosNotice(
                Text(verbatim: failure.step.title),
                subtitle: advice.map { Text(verbatim: $0) },
                tone: .danger,
                look: .centered,
                primary: retry,
                secondary: failure.error.map { error in
                    IosNoticeButton(label: Text("Details")) { details = error }
                }
            ),
            details: $details
        )
    }

    /// What to do next, except after a failed open, which offers Retry in
    /// place of opening bae again.
    private var advice: String? {
        if case .libraryOpen = failure.step { return nil }
        return failure.step.advice
    }

    private var retry: IosNoticeButton? {
        guard failure.error?.offersRetry == true else { return nil }
        switch failure.step {
        case .libraryOpen, .libraryList:
            return IosNoticeButton(label: Text("Retry"), action: onRetry)
        case .startup, .deviceReset, .removal:
            return nil
        }
    }
}
