import BaeKit
import SwiftUI

/// A work's page: the work's row, its parts, the releases that perform it
/// and the recordings of it, each opening its page.
struct WorkPageContainer: View {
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
                    page(detail)
                }
            }
        } nowPlaying: {
            IosNowPlayingBarContainer()
        }
    }

    private func page(_ detail: BridgeWorkDetail) -> some View {
        LazyVStack(alignment: .leading, spacing: 0) {
            IosLibraryRow(
                title: detail.work.title,
                subtitle: detail.work.composerNames,
                art: .cover(detail.work.representativeCover.map(ImageContent.libraryImage)),
                first: true,
                action: nil
            )
            if !detail.childWorks.isEmpty {
                IosListHeading(Text("Works"))
                ForEach(Array(detail.childWorks.enumerated()), id: \.element.workId) {
                    index,
                    work in
                    IosLibraryRow(
                        title: work.title,
                        subtitle: work.composerNames,
                        art: .cover(work.representativeCover.map(ImageContent.libraryImage)),
                        first: index == 0
                    ) {
                        open(.work(id: work.workId))
                    }
                }
            }
            if !detail.releases.isEmpty {
                IosListHeading(Text("Releases"))
                ForEach(Array(detail.releases.enumerated()), id: \.element.releaseId) {
                    index,
                    release in
                    IosLibraryRow(
                        title: release.albumTitle,
                        subtitle: release.metadataText,
                        art: .cover(release.cover.map(ImageContent.libraryImage)),
                        first: index == 0
                    ) {
                        open(.album(id: release.albumId))
                    }
                }
            }
            if !detail.tracks.isEmpty {
                IosListHeading(Text("Recordings"))
                ForEach(Array(detail.tracks.enumerated()), id: \.element.trackId) { index, track in
                    IosLibraryRow(
                        title: track.display.title,
                        subtitle: track.display.albumTitle,
                        art: .none,
                        first: index == 0
                    ) {
                        open(.album(id: track.display.albumId))
                    }
                }
            }
        }
    }
}
