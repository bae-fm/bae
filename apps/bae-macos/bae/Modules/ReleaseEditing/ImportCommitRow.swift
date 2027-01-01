import BaeKit
import BaeKitServices
import BaeKitViews
import ImportConfirmation
import SwiftUI

/// The card's commit controls: the folder check, how many rows nobody has
/// named, storage, and Import, which nothing here disables.
struct ImportCommitControls: Equatable {
    let untitledTrackCount: Int
    /// Why the folder keeps this candidate out of a bulk import, such as a
    /// release that lists no tracks; shown beside Import, which stays
    /// available.
    let folderCheck: BridgeFolderCheck?
    /// The audio the import leaves out, which a warning beside Import names;
    /// `nil` where it takes all the folder's audio.
    let leftOutAudio: BridgeLeftOutAudio?
    /// What the last import left: a failure, which Import retries, or
    /// nothing.
    let importStatus: BridgeCandidateImportStatus?
    /// Send the import destination the person picks.
    let selectDestination: (BridgeImportDestination) -> Void
    let actions: ImportCommitActions

    /// Two are equal when they show the same; the actions name the candidate
    /// alone, so they stay out of the comparison.
    static func == (lhs: Self, rhs: Self) -> Bool {
        lhs.untitledTrackCount == rhs.untitledTrackCount
            && lhs.folderCheck == rhs.folderCheck
            && lhs.leftOutAudio == rhs.leftOutAudio
            && lhs.importStatus == rhs.importStatus
    }
}

/// The identify bar's trailing controls on an import's card: how many rows
/// nobody has named, where the import goes when the person chooses it, and
/// Import.
struct ImportCommitRow: View {
    @CountsBody(ImportCommitRow.self)
    private var countsBody

    let commit: ImportCommitControls

    @Environment(ConfigStore.self)
    private var configStore

    var body: some View {
        HStack(spacing: ThemeSpace.related) {
            if commit.untitledTrackCount > 0 {
                Text(
                    localizedCoreString(
                        "ui.import.commit.unanswered",
                        commit.untitledTrackCount
                    )
                )
                .themeText(.detail)
                .foregroundStyle(Theme.warning)
            }
            if configStore.choosesImportDestination {
                StoredImportDestination(select: commit.selectDestination)
            }
            ImportConfirmationCardAction(
                importStatus: commit.importStatus,
                onConfirmImport: commit.actions.confirmImport
            )
        }
        .countsLayout(countsBody)
    }
}

/// The import destination menu over the stored choice. A view of its own,
/// so that a change to the stored settings redraws the menu and not the row
/// around it.
private struct StoredImportDestination: View {
    @CountsBody(StoredImportDestination.self)
    private var countsBody

    /// Send the import destination the person picks.
    let select: (BridgeImportDestination) -> Void

    @Environment(ConfigStore.self)
    private var configStore

    var body: some View {
        MacImportDestination(
            destination: configStore.config.importDestination,
            select: select
        )
        .countsLayout(countsBody)
    }
}
