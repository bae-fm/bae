import BaeKit
import BaeKitServices
import BaeKitViews
import IosComponents
import SwiftUI

/// The alert that asks before a release's files leave this iPhone, over the
/// album's page. It says where the release stays: on the computer that keeps
/// the library, or in the cloud. Unpin, with or without asking again, hands
/// its answer to `onAnswer`; Cancel hands it nothing.
struct UnpinAlert: View {
    @CountsBody(UnpinAlert.self)
    private var countsBody

    @Environment(\.libraryHome)
    private var home
    @Binding
    var isPresented: Bool
    let onAnswer: (UnpinAsk.Answer) -> Void

    var body: some View {
        IosAlert(
            String(localized: "Unpin this release?"),
            message: message,
            isPresented: $isPresented,
            buttons: [
                IosAlertButton(String(localized: "Unpin"), preferred: true) {
                    onAnswer(.unpin(dontShowAgain: false))
                },
                IosAlertButton(String(localized: "Unpin, do not ask again")) {
                    onAnswer(.unpin(dontShowAgain: true))
                },
                IosAlertButton(String(localized: "Cancel")),
            ]
        )
        .countsLayout(countsBody)
    }

    /// What unpinning the release removes and keeps.
    private var message: String {
        if case .computer(let name) = home {
            return String(
                localized:
                    "bae will remove its files from this iPhone now. The release stays on \(name) and plays from there while it answers."
            )
        }
        return String(
            localized:
                "bae will remove its files from this iPhone now. The release stays in the cloud and streams while you are online."
        )
    }
}
