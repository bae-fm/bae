import BaeKit
import BaeKitViews
import MacComponents
import SwiftUI

/// What the Details sheet draws: the release's cover and its catalogs' links
/// at the left, the album's head with the release's lines over the credits at
/// the right, and Done in the top right corner. The sheet lists no files.
struct MacReleaseDetails: View {
    @CountsBody(MacReleaseDetails.self)
    private var countsBody

    @Environment(\.openURL)
    private var openURL

    let details: BridgeReleaseDetails?
    var error: DisplayError?
    var pointerOver: String?
    let onDone: () -> Void
    let onOpen: (BridgePersonLink) -> Void
    let onOpenWork: (String) -> Void

    /// The left column's width, and the cover's side.
    private static let sideWidth: CGFloat = 300

    var body: some View {
        ZStack(alignment: .topTrailing) {
            if let error {
                MacNotice(error: error, look: .centered)
            }
            else if let details {
                content(details)
            }
            // The board lists Done after the content, as the last thing
            // VoiceOver reaches.
            MacButton("Done", action: onDone)
                .keyboardShortcut(.cancelAction)
                .padding(ThemeSpace.page)
                .accessibilitySortPriority(-1)
        }
        .accessibilityElement(children: .contain)
        .countsLayout(countsBody)
    }

    private func content(_ details: BridgeReleaseDetails) -> some View {
        ScrollView {
            HStack(alignment: .top, spacing: ThemeSpace.page) {
                VStack(alignment: .leading, spacing: ThemeSpace.section) {
                    Artwork(
                        imageRef: details.cover,
                        pointSize: Self.sideWidth,
                        cornerRadius: ThemeRadius.cover
                    )
                    .frame(width: Self.sideWidth, height: Self.sideWidth)
                    // VoiceOver reads the cover by name, and a failed load's
                    // Retry inside it.
                    .accessibilityElement(children: .contain)
                    .accessibilityLabel(Text("Cover"))
                    .accessibilityAddTraits(.isImage)
                    .accessibilityHidden(details.cover == nil)
                    MacSiteLinks(
                        links: (details.head.catalogs ?? [])
                            .map { record in
                                MacSiteLink(
                                    mark: SiteMarkKind(catalog: record.catalog),
                                    name: bridgeCatalogName(
                                        catalog: record.catalog
                                    ),
                                    id: record.url.absoluteString,
                                    open: { openURL(record.url) }
                                )
                            }
                    )
                }
                .frame(width: Self.sideWidth, alignment: .leading)
                // The board lists the cover and the links before the head.
                .accessibilityElement(children: .contain)
                .accessibilitySortPriority(1)
                VStack(alignment: .leading, spacing: ThemeSpace.section) {
                    MacAlbumHeader(
                        title: details.title,
                        artists: details.artistLine,
                        year: details.head.year,
                        release: details.head,
                        pointerOver: pointerOver,
                        onOpenArtist: onOpen
                    )
                    // The head stands lower than Done's top, as the board
                    // draws it.
                    .padding(.top, ThemeSpace.related)
                    MacDetailsCredits(
                        sections: details.creditSections,
                        pointerOver: pointerOver,
                        onOpen: onOpen,
                        onOpenWork: onOpenWork
                    )
                }
                .frame(maxWidth: .infinity, alignment: .leading)
            }
            .padding(ThemeSpace.page)
        }
    }
}
