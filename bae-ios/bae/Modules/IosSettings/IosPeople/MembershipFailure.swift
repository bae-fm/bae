import BaeKit
import BaeKitServices
import BaeKitViews
import IosComponents
import IosServices
import IosSettings
import SwiftUI

/// Why the last membership read failed: in place of the lists, with Retry,
/// while no people have been read, and otherwise a notice above the lists.
struct MembershipFailure: View {
    @CountsBody(MembershipFailure.self)
    private var countsBody

    @Environment(MembershipStore.self)
    private var membership
    @Environment(SessionMessages.self)
    private var messages

    var body: some View {
        Group {
            if membership.people == nil, let error = membership.error {
                SettingsReadFailure(error: error, retry: membership.retry)
            }
            else if let error = membership.error {
                IosNotice(
                    Text(verbatim: error.line),
                    tone: .danger,
                    secondary: IosNoticeButton(label: Text("Details")) {
                        messages.show(error)
                    }
                )
                .padding(.horizontal, ThemeSpace.edge)
                .padding(.top, ThemeSpace.related)
            }
        }
        .countsLayout(countsBody)
    }
}
