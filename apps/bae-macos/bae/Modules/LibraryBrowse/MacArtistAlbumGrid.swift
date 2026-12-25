import BaeKit
import BaeKitServices
import BaeKitViews
import MacServices
import SwiftUI

/// A grid of album tiles on a person's page, each a `MacArtistAlbumTile`
/// that opens the album.
struct MacArtistAlbumGrid: View {
    @CountsBody(MacArtistAlbumGrid.self)
    private var countsBody

    let positions: () -> Int
    /// The tile at a position, or `nil` while core's window lacks it.
    let entry: (Int) -> BridgeAlbumAppearance?
    /// How many tiles a row holds.
    let columns: Int
    /// Which list the tiles read, so a swapped list restarts each tile's
    /// load.
    let epoch: LoadEpoch
    /// Runs while the tile at a position is on screen, which keeps the list
    /// loading it.
    let hold: (Int) async -> Void
    @Environment(UiStore.self)
    private var uiStore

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

    init(
        positions: @escaping () -> Int,
        columns: Int,
        epoch: LoadEpoch,
        entry: @escaping (Int) -> BridgeAlbumAppearance?,
        hold: @escaping (Int) async -> Void
    ) {
        self.positions = positions
        self.columns = columns
        self.epoch = epoch
        self.entry = entry
        self.hold = hold
    }

    var body: some View {
        LazyVGrid(
            columns: gridColumns,
            alignment: .leading,
            spacing: ThemeSpace.group
        ) {
            ForEach(0..<positions(), id: \.self) { index in
                // One view for the position, whichever it shows: a modifier
                // on a `Group` goes to each branch, and SwiftUI leaves the
                // read of a branch it never shows unstarted.
                ZStack {
                    if let entry = entry(index) {
                        MacArtistAlbumTile(
                            entry: entry,
                            // The side changes only with the column count, so
                            // a resize within one count decodes nothing anew.
                            coverDecodeSide: Self.widestTile(columns: columns)
                        ) {
                            uiStore.navigateToAlbum(entry.album.id)
                        }
                    }
                    else {
                        Color.clear.aspectRatio(0.75, contentMode: .fit)
                    }
                }
                .readTaskOnAppearance(id: RowLoadID(epoch: epoch, index: index))
                {
                    await hold(index)
                }
            }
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
