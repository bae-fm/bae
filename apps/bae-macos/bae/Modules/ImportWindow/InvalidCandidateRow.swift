import BaeKit
import BaeKitServices
import BaeKitViews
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
    /// The lines of the row's menu.
    let menu: () -> [MacMenuEntry]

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
        .macContextMenu { menu() }
        .countsLayout(countsBody)
    }
}
