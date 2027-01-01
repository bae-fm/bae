import BaeKit
import BaeKitViews
import IosComponents
import SwiftUI

/// One of this device's open invites: the address it shares with (the key's
/// id on S3) with its initials, marked Invited, which a tap opens; "Shares
/// access once online" while its grant waits for this device to reach its
/// storage; and why coven holds its work, when it does. Once
/// approval has begun the row is the person's name, marked Joining, with the
/// address under it, and opens nothing: nothing is left to decide or cancel.
/// While the invite's request waits for a decision the alert for it covers
/// the row. An invite to a library that a computer keeps names nobody: its row
/// is the role it gives, over when the person made it and when it ends.
struct InviteRow: View {
    @CountsBody(InviteRow.self)
    private var countsBody

    let invite: BridgeInvite
    let onOpen: () -> Void

    var body: some View {
        Group {
            if case .code(_, .joining(let name, let initials)) = invite.shown {
                IosRow(
                    Text(verbatim: name),
                    subtitle: invite.label.map { Text(verbatim: $0) },
                    lead: .avatar(initials: initials, picture: nil),
                    tag: Text("Joining")
                )
            }
            else {
                IosRow(
                    Text(verbatim: invite.label ?? invite.roleLine),
                    subtitle: subtitle,
                    tone: invite.held == nil ? nil : .danger,
                    lead: invite.labelInitials.map { .avatar(initials: $0, picture: nil) },
                    tag: invite.label == nil ? nil : Text("Invited"),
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
        if case .waitingForStorage = invite.shown {
            return Text("Shares access once online")
        }
        return invite.label == nil ? Text(verbatim: invite.lifetimeLine) : nil
    }
}
