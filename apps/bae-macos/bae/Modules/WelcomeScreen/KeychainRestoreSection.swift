import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import MacComponents
import SwiftUI

/// The restore codes coven saved in iCloud Keychain for libraries not on this
/// Mac yet, in a box of rows under "Saved in iCloud Keychain", with a note under
/// the box. Each row shows the library's name over its provider and the account
/// or bucket the code holds: two libraries can share a name, or one renamed on
/// another device still shows its old name, and the location tells them apart.
/// A readable code has Restore; an entry bae can't read shows why and its
/// library id. Every row ends in a ⋯ menu holding Delete….
struct KeychainRestoreSection: View {
    @CountsBody(KeychainRestoreSection.self)
    private var countsBody

    let entries: [SavedRestoreEntry]
    let disabled: Bool
    let onRestore: (SavedRestoreCode) -> Void
    let onDelete: (SavedRestoreEntry) -> Void

    var body: some View {
        VStack(alignment: .leading, spacing: ThemeSpace.compact) {
            Text("Saved in iCloud Keychain")
                .themeText(.strong)
                .foregroundStyle(Theme.textSecondary)
                .padding(.horizontal, ThemeSpace.inline)
            VStack(spacing: 0) {
                ForEach(
                    Array(entries.enumerated()),
                    id: \.element.libraryId
                ) { index, entry in
                    if index > 0 {
                        FieldBoxDivider()
                    }
                    SavedCodeRow(
                        entry: entry,
                        onRestore: onRestore,
                        onDelete: { onDelete(entry) }
                    )
                }
            }
            .card()
            Text(
                "Restore codes your other Apple devices saved. Restoring brings that library onto this Mac."
            )
            .themeText(.detail)
            .foregroundStyle(Theme.textSecondary)
            .padding(.horizontal, ThemeSpace.group)
            .padding(.top, ThemeSpace.line)
        }
        .frame(maxWidth: WelcomeLayout.columnWidth)
        .disabled(disabled)
        .countsLayout(countsBody)
    }
}

/// The saved codes the welcome lists, as `codes` read them into `listing`:
/// restoring one, and deleting one, which asks first, then removes the code
/// from iCloud Keychain on all the person's Apple devices.
struct KeychainRestoreContainer: View {
    @CountsBody(KeychainRestoreContainer.self)
    private var countsBody

    let codes: SavedRestoreCodes
    let listing: SavedRestoreListing
    let disabled: Bool
    let onRestore: (SavedRestoreCode) -> Void

    @Environment(LibrarySetup.self)
    private var setup

    var body: some View {
        KeychainRestoreSection(
            entries: listing.entries,
            disabled: disabled,
            onRestore: onRestore,
            onDelete: { codes.askToDelete($0) }
        )
        .macAlert(
            item: Binding(
                get: { codes.pendingDelete },
                set: { if $0 == nil { codes.dismissDelete() } }
            )
        ) { pending in
            SavedCodeDeletion.alert(for: pending) {
                // The person confirmed; the delete finishes even if the
                // welcome closes meanwhile.
                UnansweredCommand.task(counting: setup.unanswered) {
                    await codes.delete(pending, from: setup)
                }
            }
        }
        .countsLayout(countsBody)
    }
}

/// What the confirmation to delete a saved restore code says.
enum SavedCodeDeletion {
    /// The alert for deleting `entry`'s code; Delete runs `onDelete`.
    static func alert(
        for entry: SavedRestoreEntry,
        onDelete: @escaping @MainActor () -> Void
    ) -> (MacAlertWords, [MacAlertButton]) {
        (
            MacAlertWords(
                String(localized: "Delete this restore code?"),
                message: message(for: entry)
            ),
            [
                MacAlertButton(
                    String(localized: "Delete"),
                    role: .destructive,
                    action: onDelete
                ),
                MacAlertButton(String(localized: "Cancel"), role: .cancel),
            ]
        )
    }

    /// That the code goes from iCloud Keychain on all the person's Apple
    /// devices and nothing else does, naming the library when the code says
    /// which it is for.
    static func message(for entry: SavedRestoreEntry) -> String {
        switch entry {
        case .readable(let saved):
            if case .ownComputer = saved.info.location {
                String(
                    localized:
                        "This removes the restore code for \(saved.info.name) from iCloud Keychain on all your Apple devices. It does not delete the library, or anything on this Mac or on the computer that keeps the library."
                )
            }
            else {
                String(
                    localized:
                        "This removes the restore code for \(saved.info.name) from iCloud Keychain on all your Apple devices. It does not delete the library, or anything on this Mac or in the cloud."
                )
            }
        case .unreadable:
            String(
                localized:
                    "This removes the restore code from iCloud Keychain on all your Apple devices. It does not delete the library, or anything on this Mac or in the cloud."
            )
        }
    }
}

/// One saved entry. A readable code shows the library's name over its provider
/// and location, with Restore; one bae can't read says why, with its library
/// id, and only deletes. Both end in the ⋯ menu.
private struct SavedCodeRow: View {
    @CountsBody(SavedCodeRow.self)
    private var countsBody

    let entry: SavedRestoreEntry
    let onRestore: (SavedRestoreCode) -> Void
    let onDelete: () -> Void

    var body: some View {
        HStack(spacing: ThemeSpace.group) {
            VStack(alignment: .leading, spacing: ThemeSpace.inline) {
                Text(verbatim: title)
                    .themeText(.strong)
                    .foregroundStyle(Theme.textPrimary)
                    .lineLimit(1)
                Text(verbatim: detail)
                    .themeText(.detail)
                    .foregroundStyle(Theme.textSecondary)
                    .cutLine(.prose)
            }
            // The name and its line read together, before the buttons.
            .accessibilityElement(children: .contain)
            Spacer(minLength: ThemeSpace.group)
            // The row's controls sit a related space apart, as the board's row
            // trail does.
            HStack(spacing: ThemeSpace.related) {
                if case .readable(let saved) = entry {
                    MacButton("Restore") { onRestore(saved) }
                }
                MacMoreMenu {
                    MacMenuItem("Delete…", action: onDelete)
                }
            }
        }
        .padding(.horizontal, ThemeSpace.group)
        .padding(.vertical, ThemeSpace.related + ThemeSpace.line)
        .frame(maxWidth: .infinity, alignment: .leading)
        .countsLayout(countsBody)
    }

    private var title: String {
        switch entry {
        case .readable(let saved): saved.info.name
        case .unreadable:
            String(localized: "Restore code cannot be used")
        }
    }

    private var detail: String {
        switch entry {
        case .readable(let saved):
            // The provider and the account side by side, as the unreadable
            // line puts its reason and library.
            saved.info.location.accountLabel.map {
                "\(saved.info.location.displayName) · \($0)"
            } ?? saved.info.location.accountLine
        case .unreadable(let libraryId, let reason):
            "\(reason.label) · \(libraryId)"
        }
    }
}
