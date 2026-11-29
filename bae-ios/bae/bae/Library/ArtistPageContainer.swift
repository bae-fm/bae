import BaeKit
import SwiftUI

/// An artist's page: the artist's row, the other names their tracks credit
/// them by, and their albums, each opening its page.
struct ArtistPageContainer: View {
    let artistId: String
    let back: Text

    @Environment(Library.self)
    private var library
    @Environment(\.openLibraryRoute)
    private var open

    var body: some View {
        IosDetailScreen(back: back) {
            EmptyView()
        } content: {
            DetailReadContainer(id: artistId, open: library.artistDetail) { state, retry in
                switch state {
                case .reading, .missing:
                    EmptyView()
                case .failed(let error):
                    DetailReadFailure(
                        title: Text("Could not load this artist"),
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

    private func page(_ detail: BridgeArtistDetail) -> some View {
        LazyVStack(alignment: .leading, spacing: 0) {
            IosLibraryRow(
                title: detail.artist.name,
                subtitle: detail.artist.countLine.localizedLine,
                art: .picture(detail.artist.image.map(ImageContent.libraryImage)),
                first: true,
                action: nil
            )
            if !detail.creditNames.isEmpty {
                IosArtistOtherNames(detail.creditNames.map(\.credit.name))
            }
            IosListHeading(Text("Albums"))
            ForEach(Array(detail.albums.enumerated()), id: \.element.album.id) { index, row in
                IosLibraryRow(
                    title: row.album.title,
                    subtitle: row.album.year.map { PressingText.year($0) },
                    art: .cover(row.album.cover.map(ImageContent.libraryImage)),
                    first: index == 0
                ) {
                    open(.album(id: row.album.id))
                }
            }
        }
    }
}
