import BaeKit
import MacComponents
import ReleaseEditing
import SwiftUI

// MARK: - Body layout

extension MacImportWindow {
    /// What the pane beside the list keeps when the main window is at its
    /// smallest width, 900 points, and the list is at its 410-point floor.
    /// Whatever the pane holds fits this width, or wraps or scrolls inside it.
    static let paneFloor: CGFloat = 489

    @ViewBuilder
    var splitContent: some View {
        // The list's floor, 410 points, is what the four tab labels and their
        // count badges need on one line in English; wider locales get the
        // labels' scale-down allowance on top.
        ImportListSplit(paneFloor: Self.paneFloor) {
            candidateList
        } pane: {
            switch importSelection.pane {
            case .several:
                MacImportBulk(
                    onSelectDestination: setImportDestination,
                    onPerform: requestCandidateAction
                )
                .frame(
                    minWidth: Self.paneFloor,
                    maxWidth: .infinity,
                    maxHeight: .infinity
                )
            case .folder:
                if let candidate = importStore.shownCandidate {
                    mainPane(for: candidate)
                        // The identify bar wraps its destination and Import
                        // onto a second line when the pane is narrow. The
                        // mapping table keeps its columns' floors and scrolls
                        // sideways inside the pane when the pane has less than
                        // that.
                        .frame(
                            minWidth: Self.paneFloor,
                            maxWidth: .infinity,
                            maxHeight: .infinity
                        )
                }
                else {
                    unreadFolderPane
                }
            case .failedFolder:
                if let invalid = importStore.shownInvalidCandidate {
                    MacImportFolderSkipped(
                        detail: invalid,
                        mappingActions: ImportMappingFlow.actions(
                            key: invalid.head.candidateKey,
                            services: mappingServices
                        ),
                        onNavigateToPlacement: {
                            uiStore.navigateToImportCandidate(
                                invalid.head.candidateKey
                            )
                        }
                    )
                    .frame(
                        minWidth: Self.paneFloor,
                        maxWidth: .infinity,
                        maxHeight: .infinity
                    )
                }
                else {
                    unreadFolderPane
                }
            case .nothing:
                MacContentUnavailable(
                    title: "Select a folder",
                    description:
                        "Choose a scanned folder to search for metadata."
                )
                .frame(maxWidth: .infinity, maxHeight: .infinity)
            }
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity)
    }

    /// The pane of a selected folder that no folder was drawn before, until
    /// its reads have answered. Blank, not the placeholder: "select a folder"
    /// would be false about a folder that is selected, and it was flashing on
    /// every click.
    private var unreadFolderPane: some View {
        Color.clear
            .frame(
                minWidth: Self.paneFloor,
                maxWidth: .infinity,
                maxHeight: .infinity
            )
    }
}
