import BaeKit
import BaeKitServices
import BaeKitViews
import IosComponents
import IosServices
import IosSettings
import SwiftUI

/// Listening history: Off, Only me and Everyone as rows that choose, the
/// chosen one checked, and under them who sees what the person plays. A tap
/// writes the choice and checks it at once.
public struct IosSettingsListeningHistory: View {
    @CountsBody(IosSettingsListeningHistory.self)
    private var countsBody

    let back: Text

    @Environment(MembershipStore.self)
    private var membership
    @Environment(Sync.self)
    private var sync
    @Environment(SessionMessages.self)
    private var messages

    /// The newest choice the person tapped and the number of writes that
    /// still run, which the screen checks until the last write returns. Then
    /// the people's read gives the checked choice.
    @State
    private var tapped: HeldWhileWriting<BridgeHistorySharing>?

    public init(
        back: Text
    ) {
        self.back = back
    }

    public var body: some View {
        Group {
            if let current = membership.selfProfile?.historySharing {
                SettingsChoiceScreen(
                    title: Text("Listening history"),
                    back: back,
                    choices: [BridgeHistorySharing.off, .private, .household],
                    chosen: tapped?.value ?? current,
                    note: Text(
                        "Who sees what you play, or Off to keep no record. A change applies to plays from now on; earlier plays keep who could see them."
                    ),
                    words: { $0.words },
                    choose: choose
                )
            }
            else {
                IosScreen(Text("Listening history"), back: back) {}
            }
        }
        .countsLayout(countsBody)
    }

    private func choose(_ sharing: BridgeHistorySharing) {
        HeldWhileWriting.show(&tapped, sharing)
        messages.perform("set history sharing") {
            // The count rises here, not in `choose`, because a retry of a
            // failed write runs this closure again and so counts again.
            HeldWhileWriting.start(&tapped, holding: sharing)
            defer { HeldWhileWriting.end(&tapped) }
            try await sync.setHistorySharing(sharing)
        }
    }
}
