import BaeKit
import BaeKitViews
import IosComponents
import SwiftUI

/// A request to join: the person's name and the code their screen shows, to
/// compare before approving. The alert offers no other way to close it, so
/// the request waits until the admin decides.
struct JoinRequestAlert: View {
    @CountsBody(JoinRequestAlert.self)
    private var countsBody

    let name: String
    let confirmation: String
    let onDecline: () -> Void
    let onApprove: () -> Void

    var body: some View {
        IosAlert(
            String(localized: "\(name) wants to join"),
            message: String(localized: "Approve them if their screen shows this code:"),
            isPresented: .constant(true),
            buttons: [
                IosAlertButton(String(localized: "Decline"), action: onDecline),
                IosAlertButton(String(localized: "Approve"), preferred: true, action: onApprove),
            ]
        ) {
            IosMatchCode(confirmation, dialog: true)
        }
        .countsLayout(countsBody)
    }
}
