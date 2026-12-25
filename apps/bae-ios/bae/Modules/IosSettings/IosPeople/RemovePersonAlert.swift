import BaeKit
import BaeKitServices
import BaeKitViews
import IosComponents
import IosServices
import SwiftUI

/// The alert that asks before a person is removed from the library, titled
/// with their name. On S3 it also says that bae forgets their key, which
/// the admin deletes in the provider's console. Remove calls `removeMember`
/// and the page closes once the person has left.
struct RemovePersonAlert: View {
    @CountsBody(RemovePersonAlert.self)
    private var countsBody

    let person: BridgeLibraryMember
    @Binding
    var isPresented: Bool

    @Environment(Sync.self)
    private var sync
    @Environment(SessionMessages.self)
    private var messages

    var body: some View {
        IosAlert(
            String(
                localized: "Remove \(person.profile?.name ?? String(localized: "No name yet"))?"
            ),
            message: message,
            isPresented: $isPresented,
            buttons: [
                IosAlertButton(String(localized: "Cancel")),
                IosAlertButton(String(localized: "Remove"), destructive: true) {
                    messages.perform("remove a person") {
                        try await sync.removeMember(person.membership.id)
                    }
                },
            ]
        )
        .countsLayout(countsBody)
    }

    private var message: String {
        let lose = String(
            localized:
                "They lose access to this library. Their private history and playlists are deleted; what they shared with the household stays."
        )
        guard let forgetLine = person.membership.access?.forgetLine else { return lose }
        return lose + "\n\n\(forgetLine)"
    }
}
