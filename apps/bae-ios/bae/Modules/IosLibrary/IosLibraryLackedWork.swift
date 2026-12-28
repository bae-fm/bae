import BaeKit
import BaeKitServices
import BaeKitViews
import IosComponents
import IosServices
import SwiftUI

/// The page of a work the library lacks, named by its MusicBrainz id: its
/// title, then its type, the people who wrote it, the works that are its
/// parts and its link to MusicBrainz. While the page shows, its read has bae
/// read the work from MusicBrainz.
public struct IosLibraryLackedWork: View {
    @CountsBody(IosLibraryLackedWork.self)
    private var countsBody

    let workKey: String
    let back: Text

    @Environment(Library.self)
    private var library

    public init(workKey: String, back: Text) {
        self.workKey = workKey
        self.back = back
    }

    public var body: some View {
        DetailReadContainer(id: workKey, open: library.workPageReads.lackedWork) { state, retry in
            IosLackedPageScreen(
                state: state,
                retry: retry,
                back: back,
                failureTitle: Text("Could not load this work"),
                unlisted: Text("MusicBrainz no longer lists this work."),
                subject: { page in (page.title, .cover(nil)) },
                content: { page, scroll in
                    LackedWorkContent(page: page, scroll: scroll)
                }
            )
        }
        .countsLayout(countsBody)
    }
}

/// The work's row, then what bae has of the work, then its link to
/// MusicBrainz.
private struct LackedWorkContent: View {
    @CountsBody(LackedWorkContent.self)
    private var countsBody

    let page: BridgeLackedWork
    let scroll: IosPageScroll

    @Environment(\.openLibraryRoute)
    private var open

    var body: some View {
        LazyVStack(alignment: .leading, spacing: 0) {
            head
            content
            IosReleaseDetails(
                lines: [],
                sections: [],
                links: [
                    BridgeReleaseRecord(catalog: .musicBrainz, url: page.musicbrainzUrl).link
                ],
                discogsPage: nil
            )
        }
        .countsLayout(countsBody)
    }

    /// The work's row, which says its type and that the library lacks it. Once
    /// the library holds the work, View in library under the row takes those
    /// words' place.
    private var head: some View {
        VStack(alignment: .leading, spacing: 0) {
            IosLibraryRow(
                title: page.title,
                subtitle: subtitle,
                art: .cover(nil),
                action: nil
            )
            if let workId = page.heldWorkId {
                IosButton(Text(verbatim: .viewInLibrary), kind: .plain) {
                    open(.work(id: workId))
                }
                .padding(.horizontal, ThemeSpace.edge)
            }
        }
        .iosPageHeader(scroll)
    }

    private var subtitle: String? {
        let type: String? =
            if case .kept(let work) = page.content { work.workType }
            else { nil }
        let line = FactList.joined([type, page.heldWorkId == nil ? String.notInLibrary : nil])
        return line.isEmpty ? nil : line
    }

    @ViewBuilder
    private var content: some View {
        switch page.content {
        case .fetching:
            IosSpinner(Text.fetchingCreditsAndParts)
                .frame(maxWidth: .infinity)
                .padding(.vertical, ThemeSpace.section)
                .padding(.horizontal, ThemeSpace.edge)
        case .unread(let failure):
            IosNote(failure.workLine(catalog: bridgeCatalogName(catalog: .musicBrainz)))
        case .kept(let work):
            if !work.writers.isEmpty {
                writers(work.writers)
            }
            if !work.parts.isEmpty {
                parts(work.parts)
            }
        }
    }

    @ViewBuilder
    private func writers(_ writers: [BridgeLackedWorkWriter]) -> some View {
        IosListHeading(Text("Credits"))
        ForEach(Array(writers.enumerated()), id: \.offset) { _, writer in
            IosLibraryRow(
                title: writer.name,
                subtitle: writer.role.text,
                art: .picture(writer.picture.map(ImageContent.libraryImage))
            ) {
                open(writer.link.route)
            }
        }
    }

    @ViewBuilder
    private func parts(_ parts: [BridgeLackedWorkPart]) -> some View {
        IosListHeading(Text("Works"))
        ForEach(Array(parts.enumerated()), id: \.offset) { _, part in
            IosLibraryRow(
                title: part.title,
                subtitle: part.writers,
                art: .cover(nil)
            ) {
                open(part.page.route)
            }
        }
    }
}
