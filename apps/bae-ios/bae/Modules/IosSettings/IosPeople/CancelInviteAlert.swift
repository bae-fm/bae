import BaeKit
import BaeKitViews
import IosComponents
import SwiftUI

/// The alert that asks before an invite is cancelled, over People and
/// devices once the invite's sheet has closed. It names the address that
/// can't use the invite then, and on S3 the key the invite carried, which
/// bae keeps no record of. An invite that names nobody says that nobody can
/// use it. Cancel invite runs `onCancel`.
struct CancelInviteAlert: View {
    @CountsBody(CancelInviteAlert.self)
    private var countsBody

    let invite: BridgeInvite
    @Binding
    var isPresented: Bool
    let onCancel: () -> Void

    var body: some View {
        IosAlert(
            localizedCoreString("core.invite.cancel_confirm.title"),
            message: message,
            isPresented: $isPresented,
            buttons: [
                IosAlertButton(
                    localizedCoreString("core.invite.cancel_confirm.keep")
                ),
                IosAlertButton(
                    String(localized: "Cancel invite"),
                    preferred: true,
                    action: onCancel
                ),
            ]
        )
        .countsLayout(countsBody)
    }

    private var message: String {
        let line =
            invite.label.map { String(localized: "\($0) will not be able to use this invite.") }
            ?? localizedCoreString("core.invite.cancel_confirm.nobody")
        guard let forgetLine = invite.access.forgetLine else { return line }
        return line + "\n\n\(forgetLine)"
    }
}
