import BaeKit
import BaeKitServices
import BaeKitViews
import IosComponents
import IosServices
import SwiftUI

/// An invite a sharing refusal ended, in its row's place: the address it was
/// to share with, why the provider refused and what to fix, and Dismiss,
/// which removes the notice for good.
struct RefusedInviteRow: View {
    @CountsBody(RefusedInviteRow.self)
    private var countsBody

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
        .countsLayout(countsBody)
    }
}
