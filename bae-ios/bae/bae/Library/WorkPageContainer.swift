import BaeKit
import SwiftUI

/// A work's page: the work's row, its parts, the releases that perform it
/// and the recordings of it, each opening its page.
struct WorkPageContainer: View {
    @CountsBody(WorkPageContainer.self)
    private var countsBody

    let workId: String
    let back: Text

    @Environment(Library.self)
    private var library
    @Environment(\.openLibraryRoute)
    private var open

    var body: some View {
        IosDetailScreen(back: back) {
            EmptyView()
        } content: {
            DetailReadContainer(id: workId, open: library.workDetail) { state, retry in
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
            }
        } nowPlaying: {
            IosNowPlayingBarContainer()
        }
        .countsLayout(countsBody)
    }

    private func page(_ detail: BridgeWorkDetail, opener: TrackMenuOpener) -> some View {
        LazyVStack(alignment: .leading, spacing: 0) {
            IosLibraryRow(
                title: detail.work.title,
                subtitle: detail.work.composerNames,
                art: .cover(detail.work.representativeCover.map(ImageContent.libraryImage)),
                action: nil
            )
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
