import BaeKit
import SwiftUI

/// The admin changes this iPhone asked for that show in `place`, under
/// Changes from this device: each named by what it asks, with how it stands
/// as a chip at the row's end, waiting until sync publishes it, then done,
/// refused with why, or stopped with why, and Dismiss once it has ended. The
/// list follows the place's changes while it shows, unless an owner reads
/// them (`followed: false`), and shows only while there is one.
struct AdminChangesList: View {
    let place: BridgeAdminChangePlace
    var followed = true

    @Environment(MembershipStore.self)
    private var membership
    @Environment(Sync.self)
    private var sync
    @Environment(SessionMessages.self)
    private var messages

    var body: some View {
        Group {
            if let changes = membership.adminChanges(at: place), changes.any {
                IosSection(Text("Changes from this device")) {
                    IosList {
                        ForEach(changes.changes, id: \.operation) { change in
                            AdminChangeRow(change: change) {
                                messages.perform("dismiss an admin change") {
                                    try await sync.acknowledgeAdminChange(change.operation)
                                }
                            }
                        }
                    }
                }
            }
        }
        .onAppear { if followed { membership.showAdminChanges(at: place) } }
        .onDisappear { if followed { membership.hideAdminChanges(at: place) } }
    }
}

/// One change: what it asks for, why it ended without being made, and how
/// it stands, with Dismiss once it has ended.
private struct AdminChangeRow: View {
    let change: BridgeAdminChange
    let onDismiss: () -> Void

    var body: some View {
        IosRow(
            Text(verbatim: change.asked),
            subtitle: change.endedWhy.map { Text(verbatim: $0) }
        ) {
            // VoiceOver reads how the change stands before Dismiss, as the
            // board lists them, though Dismiss reaches higher on the row.
            switch change.state {
            case .waiting:
                chip(Text("Waiting to sync"))
            case .done:
                chip(Text("Done"), tone: .success)
                dismiss
            case .refused:
                chip(Text("Refused"), tone: .danger)
                dismiss
            case .stopped:
                chip(Text("Stopped"), tone: .danger)
                dismiss
            }
        }
    }

    private func chip(_ words: Text, tone: StatusTone = .neutral) -> some View {
        StatusChip(words, tone: tone)
            .accessibilitySortPriority(1)
    }

    private var dismiss: some View {
        IosButton(Text("Dismiss"), kind: .plain, action: onDismiss)
    }
}
