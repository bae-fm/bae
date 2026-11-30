import BaeKit
import SwiftUI

/// One of this device's open invites: the address it shares with (the key's
/// id on S3) with its initials, marked Invited, which a tap opens; "Shares
/// access once online" while sync can't share the library because this
/// device is `offline`; and why coven holds its work, when it does. Once
/// approval has begun the row is the person's name, marked Joining, with the
/// address under it, and opens nothing: nothing is left to decide or cancel.
/// While the invite's request waits for a decision the alert for it covers
/// the row.
struct InviteRow: View {
    let invite: BridgeInvite
    let offline: Bool
    let onOpen: () -> Void

    var body: some View {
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

    private var subtitle: Text? {
        if let held = invite.held {
            return Text(verbatim: localizedCoreString(held.reason.key))
        }
        if offline, case .granting = invite.shown {
            return Text("Shares access once online")
        }
        return nil
    }
}

/// An invite a sharing refusal ended, in its row's place: the address it was
/// to share with, why the provider refused and what to fix, and Dismiss,
/// which removes the notice for good.
struct RefusedInviteRow: View {
    let refused: BridgeRefusedInvite

    @Environment(Sync.self)
    private var sync
    @Environment(SessionMessages.self)
    private var messages

    var body: some View {
        IosRow(
            Text(verbatim: refused.address),
            subtitle: Text(
                "Could not invite: \(localizedCoreString(refused.reasonKey))"
            ),
            tone: .danger,
            lead: .avatar(initials: refused.addressInitials, picture: nil)
        ) {
            IosButton(Text("Dismiss"), kind: .plain) {
                messages.perform("dismiss a refused invite") {
                    try await sync.dismissRefusedInvite(refused.operation)
                }
            }
        }
    }
}
