import BaeKit
import BaeKitViews
import SwiftUI

/// Why a settings screen's read failed, in the middle of the screen in
/// place of what the read shows, with Details, and Retry unless core says
/// reading again can't get past the failure.
struct SettingsReadFailure: View {
    @CountsBody(SettingsReadFailure.self)
    private var countsBody

    let error: DisplayError
    let retry: () -> Void

    @Environment(SessionMessages.self)
    private var messages

    var body: some View {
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
