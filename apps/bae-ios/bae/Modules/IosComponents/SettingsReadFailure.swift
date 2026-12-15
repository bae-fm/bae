import BaeKit
import BaeKitViews
import IosServices
import SwiftUI

/// Why a settings screen's read failed, in the middle of the screen in
/// place of what the read shows, with Details, and Retry unless core says
/// reading again can't get past the failure.
public struct SettingsReadFailure: View {
    @CountsBody(SettingsReadFailure.self)
    private var countsBody

    let error: DisplayError
    let retry: () -> Void

    public init(
        error: DisplayError,
        retry: @escaping () -> Void
    ) {
        self.error = error
        self.retry = retry
    }

    @Environment(SessionMessages.self)
    private var messages

    public var body: some View {
        IosNotice(
            Text(verbatim: error.line),
            tone: .danger,
            look: .centered,
            primary: error.offersRetry ? IosNoticeButton(label: Text("Retry"), action: retry) : nil,
            secondary: IosNoticeButton(label: Text("Details")) {
                messages.show(error)
            }
        )
        .padding(.horizontal, ThemeSpace.edge)
        .iosFillsScreen()
        .countsLayout(countsBody)
    }
}
