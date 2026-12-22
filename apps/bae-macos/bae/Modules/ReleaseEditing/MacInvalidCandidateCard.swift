import BaeKit
import BaeKitServices
import BaeKitViews
import SwiftUI

/// A skipped folder's card: why the folder can't be imported and how to
/// repair it, over its cover and what its tags call the release, or the
/// folder's name when they call it nothing.
struct MacInvalidCandidateCard: View {
    @CountsBody(MacInvalidCandidateCard.self)
    private var countsBody

    let invalid: BridgeInvalidCandidate

    var body: some View {
        Group {
            VStack(
                alignment: .leading,
                spacing: ReleaseMetadataLayout.blockSpacing
            ) {
                MacNotice(
                    title: String(localized: "Folder skipped"),
                    advice: invalid.reason.localizedNotice,
                    error: nil,
                    tone: .warning
                )
                HStack(alignment: .top, spacing: ThemeSpace.group) {
                    ReleaseCoverWell(
                        coverContent: invalid.cover.map(
                            ImageContent.init(bridge:)
                        ),
                        onEditCover: nil,
                        onDropImage: nil
                    )
                    if let tags = invalid.tags {
                        MacImportReleaseSummary(
                            summary: ImportReleaseSummary(tags: tags),
                            style: .card
                        )
                    }
                    else {
                        Text(invalid.sourceFolderName)
                            .themeText(.mono)
                            .textSelection(.enabled)
                    }
                }
            }
            .padding(.vertical, ThemeSpace.edge)
            .padding(.horizontal, ThemeSpace.section)
            .card()
        }
        .countsLayout(countsBody)
    }
}
