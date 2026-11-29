import BaeKit
import SwiftUI

/// An album's page: the release the person picked, else the primary
/// release, read live.
struct AlbumPageContainer: View {
    let albumId: String
    let back: Text

    @Environment(Library.self)
    private var library
    /// The release the person picked on the page; nil shows the primary.
    @State
    private var chosenReleaseId: String?

    var body: some View {
        IosDetailScreen(back: back) {
            EmptyView()
        } content: {
            DetailReadContainer(
                id: BridgeAlbumDetailRequest(albumId: albumId, chosenReleaseId: chosenReleaseId),
                open: library.albumDetail
            ) { state, retry in
                switch state {
                case .reading, .missing:
                    EmptyView()
                case .failed(let error):
                    DetailReadFailure(
                        title: Text("Could not load this album"),
                        error: error,
                        retry: retry
                    )
                case .read(let detail):
                    AlbumPage(
                        detail: detail,
                        rating: detail.rating,
                        onPickRelease: { chosenReleaseId = $0 }
                    )
                }
            }
        } nowPlaying: {
            IosNowPlayingBarContainer()
        }
    }
}
