import BaeKit
import BaeKitServices
import BaeKitViews
import IosComponents
import SwiftUI

/// One of this device's open invites: the address it shares with (the key's
/// id on S3) with its initials, marked Invited, which a tap opens; "Shares
/// access once online" while sync can't share the library because this
/// device is offline; and why coven holds its work, when it does. Once
/// approval has begun the row is the person's name, marked Joining, with the
/// address under it, and opens nothing: nothing is left to decide or cancel.
/// While the invite's request waits for a decision the alert for it covers
/// the row.
struct InviteRow: View {
    @CountsBody(InviteRow.self)
    private var countsBody

    let invite: BridgeInvite
    let onOpen: () -> Void

    @Environment(SyncStatusStore.self)
    private var syncStatus

    var body: some View {
        Group {
            if case .code(_, .joining(let name, let initials)) = invite.shown {
                IosRow(
                    Text(verbatim: name),
                    subtitle: Text(verbatim: invite.label),
                    lead: .avatar(initials: initials, picture: nil),
                    tag: Text("Joining")
                )
            }
            else {
                IosRow(
                    Text(verbatim: invite.label),
                    subtitle: subtitle,
                    tone: invite.held == nil ? nil : .danger,
                    lead: .avatar(initials: invite.labelInitials, picture: nil),
                    tag: Text("Invited"),
                    press: .opens(onOpen)
                )
            }
        }
        .countsLayout(countsBody)
    }

    private var subtitle: Text? {
        if let held = invite.held {
            return Text(verbatim: localizedCoreString(held.reason.key))
        }
        if syncStatus.offline, case .granting = invite.shown {
            return Text("Shares access once online")
        }
        return nil
    }
}
