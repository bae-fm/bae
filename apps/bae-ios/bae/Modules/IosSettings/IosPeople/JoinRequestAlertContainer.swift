import BaeKit
import BaeKitServices
import BaeKitViews
import IosServices
import SwiftUI

/// The alert for the first waiting join request, while People and devices
/// reads it (`JoinRequestAlert` over the request's person and code).
struct JoinRequestAlertContainer: View {
    @CountsBody(JoinRequestAlertContainer.self)
    private var countsBody

    @Environment(MembershipStore.self)
    private var membership
    @Environment(Sync.self)
    private var sync
    @Environment(SessionMessages.self)
    private var messages

    var body: some View {
        Group {
            if let invite = membership.waitingRequest.shown?.value,
                let request = invite.requestToDecide
            {
                let info = request.info()
                JoinRequestAlert(
                    name: info.name,
                    confirmation: info.confirmation,
                    onDecline: {
                        messages.perform("decline a join request") {
                            try await sync.declineJoinRequest(request)
                        }
                    },
                    onApprove: {
                        messages.perform("approve a join request") {
                            try await sync.approveJoinRequest(request)
                        }
                    }
                )
            }
        }
        .countsLayout(countsBody)
    }
}
