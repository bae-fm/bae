import BaeKit
import BaeKitServices
import BaeKitViews
import SwiftUI
import os.log

private let logger = Logger.bae("AdminChangesSection")

/// The admin changes this Mac asked for that show in one place: renaming the
/// library, changing a role, removing a person or a device. Each shows
/// waiting until sync publishes it, then done, refused with why, or stopped
/// with why this Mac stopped syncing for good before it was made, until the
/// person dismisses it. Shown only while there is one.
struct AdminChangesSection: View {
    @CountsBody(AdminChangesSection.self)
    private var countsBody

    @Environment(MembershipStore.self)
    private var store
    let place: BridgeAdminChangePlace
    @Environment(Sync.self)
    private var sync

    @State
    private var task: Task<Void, Never>?
    @State
    private var error: DisplayError?

    var body: some View {
        // swiftlint:disable:next redundant_discardable_let
        let _ = countsBody
        if let changes = store.adminChanges(at: place), changes.any {
            MacSection("Changes from this Mac") {
                ForEach(changes.changes, id: \.operation) { change in
                    AdminChangeRow(
                        change: change,
                        busy: task != nil,
                        onDismiss: { dismiss(change) }
                    )
                }
                if let error {
                    MacNotice(error: error)
                }
            }
        }
    }

    private func dismiss(_ change: BridgeAdminChange) {
        error = nil
        task = Task {
            defer { task = nil }
            do { try await sync.acknowledgeAdminChange(change.operation) }
            catch is CancellationError {
                logger.debug("dismissing an admin change cancelled")
            }
            catch {
                logger.error(
                    "dismissing an admin change failed: \(String(reflecting: error))"
                )
                self.error = DisplayError(error)
            }
        }
    }
}

/// One change: what it asked for, how it stands, and Dismiss once it has
/// finished.
private struct AdminChangeRow: View {
    @CountsBody(AdminChangeRow.self)
    private var countsBody

    let change: BridgeAdminChange
    let busy: Bool
    let onDismiss: () -> Void

    var body: some View {
        VStack(alignment: .leading, spacing: ThemeSpace.line) {
            HStack(spacing: ThemeSpace.related) {
                Text(change.asked)
                    .themeText(.body)
                Spacer()
                switch change.state {
                case .waiting:
                    StatusChip("Waiting to sync")
                case .done:
                    StatusChip("Done", tone: .success)
                    dismissButton
                case .refused:
                    StatusChip("Refused", tone: .danger)
                    dismissButton
                case .stopped:
                    StatusChip("Stopped", tone: .danger)
                    dismissButton
                }
            }
            if let why = change.endedWhy {
                Text(why)
                    .themeText(.detail)
                    .foregroundStyle(Theme.textSecondary)
            }
        }
        .padding(.vertical, ThemeSpace.line)
        .countsLayout(countsBody)
    }

    private var dismissButton: some View {
        MacButton("Dismiss", action: onDismiss)
            .disabled(busy)
    }
}
