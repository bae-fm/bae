import BaeKit
import BaeKitServices
import BaeKitViews
import SwiftUI

/// A playlist's picture: one cover filling the square, or four covers as a
/// 2×2 square. A missing cover draws the missing-art tile in its place.
struct PlaylistPicture: View {
    @CountsBody(PlaylistPicture.self)
    private var countsBody

    private let cover: BridgePlaylistCover
    private let cornerRadius: CGFloat

    init(_ cover: BridgePlaylistCover, cornerRadius: CGFloat = ThemeRadius.artwork) {
        self.cover = cover
        self.cornerRadius = cornerRadius
    }

    var body: some View {
        Group {
            switch cover {
            case .single(let cover):
                Artwork(cover.map(ImageContent.libraryImage), cornerRadius: 0)
            case .grid(let covers):
                Grid(horizontalSpacing: 0, verticalSpacing: 0) {
                    GridRow {
                        cell(covers, 0)
                        cell(covers, 1)
                    }
                    GridRow {
                        cell(covers, 2)
                        cell(covers, 3)
                    }
                }
            }
        }
        .aspectRatio(1, contentMode: .fit)
        .clipShape(.rect(cornerRadius: cornerRadius))
        .accessibilityHidden(true)
        .countsLayout(countsBody)
    }

    private func cell(_ covers: [BridgeImageRef?], _ index: Int) -> some View {
        Artwork(
            index < covers.count ? covers[index].map(ImageContent.libraryImage) : nil,
            cornerRadius: 0
        )
    }
}
