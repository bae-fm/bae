import BaeKit
import BaeKitServices
import BaeKitViews
import IosComponents
import SwiftUI

/// A work's page: the work's row, its parts, the releases that perform it
/// and the recordings of it, each opening its page.
public struct WorkPageContainer: View {
    @CountsBody(WorkPageContainer.self)
    private var countsBody

    let workId: String
    let back: Text

    @Environment(Library.self)
    private var library
    @Environment(\.openLibraryRoute)
    private var open
    /// How far the page has scrolled, which only the bar's title reads.
    @State
    private var scroll = IosPageScroll()

    public init(
        workId: String,
        back: Text
    ) {
        self.workId = workId
        self.back = back
    }

    public var body: some View {
        DetailReadContainer(id: workId, open: library.workDetail) { state, retry in
            IosDetailScreen(back: back, subject: barSubject(state)) {
                EmptyView()
            } content: {
                switch state {
                case .reading, .missing:
                    EmptyView()
                case .failed(let error):
                    DetailReadFailure(
                        title: Text("Could not load this work"),
                        error: error,
                        retry: retry
                    )
                case .read(let detail):
                    TrackMenuHost { opener in page(detail, opener: opener) }
                }
            } nowPlaying: {
                IosNowPlayingBarContainer()
            }
        }
        .countsLayout(countsBody)
    }

    /// The work in the bar, once the page has read it.
    private func barSubject(_ state: DetailReadState<BridgeWorkDetail>) -> IosBarSubject? {
        guard case .read(let detail) = state else { return nil }
        return IosBarSubject(
            name: detail.work.title,
            picture: .cover(detail.work.representativeCover.map(ImageContent.libraryImage)),
            scroll: scroll
        )
    }

    private func page(_ detail: BridgeWorkDetail, opener: TrackMenuOpener) -> some View {
        LazyVStack(alignment: .leading, spacing: 0) {
            IosLibraryRow(
                title: detail.work.title,
                subtitle: detail.work.composerNames,
                art: .cover(detail.work.representativeCover.map(ImageContent.libraryImage)),
                action: nil
            )
            .iosPageHeader(scroll)
            if !detail.childWorks.isEmpty {
                IosListHeading(Text("Works"))
                ForEach(detail.childWorks, id: \.workId) { work in
                    IosLibraryRow(
                        title: work.title,
                        subtitle: work.composerNames,
                        art: .cover(work.representativeCover.map(ImageContent.libraryImage))
                    ) {
                        open(.work(id: work.workId))
                    }
                }
            }
            if !detail.releases.isEmpty {
                IosListHeading(Text("Releases"))
                ForEach(detail.releases, id: \.releaseId) { release in
                    IosLibraryRow(
                        title: release.albumTitle,
                        subtitle: release.metadataText,
                        art: .cover(release.cover.map(ImageContent.libraryImage))
                    ) {
                        open(.album(id: release.albumId))
                    }
                }
            }
            if !detail.tracks.isEmpty {
                IosListHeading(Text("Recordings"))
                ForEach(detail.tracks) { track in
                    TrackRow(listed: track, opener: opener, tap: .opensAlbum)
                }
            }
        }
    }
}
