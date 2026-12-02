import BaeKit
import SwiftUI

/// An album's Details sheet. It follows the release's own live read, whose
/// rows core grouped, and `MacReleaseDetailsView` draws them.
struct MacReleaseDetails: View {
    @Environment(AlbumDetailsReads.self)
    private var reads
    @Environment(UiStore.self)
    private var uiStore

    let releaseId: String
    let onDone: () -> Void

    @State
    private var details: BridgeReleaseDetails?
    @State
    private var error: DisplayError?
    @State
    private var reader: DetailReader<BridgeReleaseDetails>?

    var body: some View {
        MacReleaseDetailsView(
            details: details,
            error: error,
            onDone: onDone,
            onOpen: open,
            onOpenWork: openWork
        )
        .onAppear { show() }
        .onDisappear { reader?.close() }
    }

    private func open(_ link: BridgePersonLink) {
        uiStore.dismissAllModals()
        uiStore.navigate(to: link)
    }

    private func openWork(_ workId: String) {
        uiStore.dismissAllModals()
        uiStore.navigateToWork(workId)
    }

    private func show() {
        let reader =
            reader
            ?? DetailReader(
                open: reads.releaseDetails,
                onValue: { _, read in
                    // A release the library no longer has closes the sheet.
                    guard let read else {
                        onDone()
                        return
                    }
                    details = read
                    error = nil
                },
                onError: { _, failure in error = DisplayError(failure) }
            )
        self.reader = reader
        reader.show(releaseId)
    }
}

/// What the Details sheet draws: the release's cover and its catalogs' links
/// at the left, the album's head with the release's lines over the credits at
/// the right, and Done in the top right corner. The sheet lists no files.
struct MacReleaseDetailsView: View {
    let details: BridgeReleaseDetails?
    var error: DisplayError?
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
            MacButton("Done") { onDone() }
                .keyboardShortcut(.cancelAction)
                .padding(ThemeSpace.section)
        }
    }

    private func content(_ details: BridgeReleaseDetails) -> some View {
        ScrollView {
            HStack(alignment: .top, spacing: ThemeSpace.section) {
                VStack(alignment: .leading, spacing: ThemeSpace.section) {
                    Artwork(
                        imageRef: details.cover,
                        pointSize: Self.sideWidth,
                        cornerRadius: ThemeRadius.cover
                    )
                    .frame(width: Self.sideWidth, height: Self.sideWidth)
                    MacSiteLinks(links: details.catalogLinks)
                }
                .frame(width: Self.sideWidth, alignment: .leading)
                VStack(alignment: .leading, spacing: ThemeSpace.section) {
                    MacAlbumHead(
                        title: details.title,
                        artist: details.artistLine.text,
                        year: details.releasedYear,
                        lines: details.headLines
                    ) {}
                    // The head stands lower than Done's top, as the board
                    // draws it.
                    .padding(.top, ThemeSpace.related)
                    MacDetailsCredits(
                        sections: details.creditSections,
                        onOpen: onOpen,
                        onOpenWork: onOpenWork
                    )
                }
                .frame(maxWidth: .infinity, alignment: .leading)
            }
            .padding(ThemeSpace.section)
        }
    }
}
