import BaeKit
import BaeKitServices
import BaeKitViews
import MacComponents
import ReleaseEditing
import SwiftUI

/// A folder that looked like a release but failed validation, drawn the way a
/// Found row is: its own cover, what its tags call the release — or its
/// folder's name when they name none — and, under it, why it can't be
/// imported. Selecting it opens the pane that looks into it; it offers nothing
/// to do.
struct InvalidCandidateRow: View {
    @CountsBody(InvalidCandidateRow.self)
    private var countsBody

    let invalid: BridgeInvalidCandidate
    /// Read the folders a grouping took in as the releases they are again.
    let onSeparate: () -> Void

    var body: some View {
        ImportListRowLayout(
            coverContent: invalid.cover.map(ImageContent.init(bridge:))
        ) {
            VStack(alignment: .leading, spacing: ThemeSpace.line) {
                if let tags = invalid.tags {
                    MacImportReleaseSummary(
                        summary: ImportReleaseSummary(tags: tags),
                        style: .sidebar
                    )
                }
                else {
                    ImportFolderNameLine(folderName: invalid.sourceFolderName)
                }
                ImportRowStateText(text: invalid.reason.localizedText)
            }
        }
        .frame(minHeight: ImportCandidateTableLayout.height(for: invalid))
        .contentShape(Rectangle())
        .help(invalid.reason.localizedText)
        .macContextMenu {
            MacMenuItem("Reveal in Finder") {
                SystemActions.revealInFinder(folder: invalid.folderPath)
            }
            // An unreadable combined folder can only be separated from here.
            if invalid.separable {
                MacMenuItem("Keep as separate releases", action: onSeparate)
            }
        }
        .countsLayout(countsBody)
    }
}
