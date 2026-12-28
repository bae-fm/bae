import BaeKit
import BaeKitViews
import MacServices
import SwiftUI

/// A grid of album tiles on a person's page, `columns` to a row, each tile
/// a `MacArtistAlbumSlot`.
struct MacArtistAlbumGrid<Slots: View>: View {
    @CountsBody(MacArtistAlbumGrid.self)
    private var countsBody

    /// How many tiles a row holds.
    let columns: Int
    private let slots: Slots

    init(columns: Int, @ViewBuilder slots: () -> Slots) {
        self.columns = columns
        self.slots = slots()
    }

    var body: some View {
        LazyVGrid(
            columns: gridColumns,
            alignment: .leading,
            spacing: ThemeSpace.group
        ) {
            slots
        }
        .countsLayout(countsBody)
    }

    private var gridColumns: [GridItem] {
        Array(
            repeating: GridItem(
                .flexible(),
                spacing: ThemeSpace.group,
                alignment: .top
            ),
            count: columns
        )
    }
}

/// The sizes of the grid's tiles, which its callers ask before they make one.
extension MacArtistAlbumGrid where Slots == EmptyView {
    private nonisolated static var minimumTile: CGFloat { 140 }

    /// The widest a tile grows while a row holds `columns` tiles: the
    /// row's width just short of fitting one more tile, shared out.
    static func widestTile(columns: Int) -> CGFloat {
        let count = CGFloat(columns)
        return ((count + 1) * minimumTile + ThemeSpace.group) / count
    }

    /// How many tiles a row of `width` holds.
    nonisolated static func columns(in width: CGFloat) -> Int {
        max(
            1,
            Int(
                (width + ThemeSpace.group)
                    / (minimumTile + ThemeSpace.group)
            )
        )
    }
}

/// One position of a `MacArtistAlbumGrid`: a `MacArtistAlbumTile` that opens
/// the album, or its place while core's window lacks it. A list of albums has
/// no work, so a work's item shows the place too.
struct MacArtistAlbumSlot: View {
    @CountsBody(MacArtistAlbumSlot.self)
    private var countsBody

    let item: BridgeListedItem?
    /// The slot is in a role's section, whose tiles say who each album is
    /// credited to.
    var credited = false
    /// How many tiles a row holds.
    let columns: Int
    @Environment(UiStore.self)
    private var uiStore

    var body: some View {
        // One view for the position, whichever it shows: a modifier on a
        // `Group` goes to each branch, and SwiftUI leaves the read of a
        // branch it never shows unstarted.
        ZStack {
            switch item {
            case .album(let entry):
                MacArtistAlbumTile(
                    entry: entry,
                    coverDecodeSide: coverDecodeSide
                ) {
                    uiStore.navigateToAlbum(entry.album.id)
                }
            case .lacked(let lacked):
                MacArtistAlbumTile(
                    lacked: lacked,
                    credited: credited,
                    coverDecodeSide: coverDecodeSide,
                    onTap: {}
                )
            case .work, .cataloguedWork, nil:
                // The tile's square cover, and room for what the tile draws
                // under it.
                Color.clear
                    .aspectRatio(1, contentMode: .fit)
                    .padding(.bottom, MacArtistAlbumTile.heightUnderCover)
            }
        }
        .countsLayout(countsBody)
    }

    /// The side changes only with the column count, so a resize within one
    /// count decodes nothing anew.
    private var coverDecodeSide: CGFloat {
        MacArtistAlbumGrid.widestTile(columns: columns)
    }
}
