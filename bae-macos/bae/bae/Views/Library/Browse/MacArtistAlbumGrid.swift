import BaeKit
import SwiftUI

/// A grid of album tiles on a person's page, each a `MacArtistAlbumTile`
/// that opens the album.
struct MacArtistAlbumGrid: View {
    let positions: Int
    /// The tile at a position, or `nil` while core's window lacks it.
    let entry: (Int) -> BridgeAlbumAppearance?
    /// How many tiles a row holds.
    let columns: Int
    /// Which list the tiles read, so a swapped list restarts each tile's
    /// load.
    let epoch: AnyHashable
    /// Runs while the tile at a position is on screen, which keeps the list
    /// loading it.
    let hold: (Int) async -> Void
    @Environment(UiStore.self)
    private var uiStore

    private static var minimumTile: CGFloat { 140 }

    /// How many tiles a row of `width` holds.
    static func columns(in width: CGFloat) -> Int {
        max(
            1,
            Int(
                (width + ThemeSpace.group)
                    / (minimumTile + ThemeSpace.group)
            )
        )
    }

    init(
        positions: Int,
        columns: Int,
        epoch: AnyHashable,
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
            ForEach(0..<positions, id: \.self) { index in
                Group {
                    if let entry = entry(index) {
                        MacArtistAlbumTile(entry: entry) {
                            uiStore.navigateToAlbum(entry.album.id)
                        }
                    }
                    else {
                        Color.clear.aspectRatio(0.75, contentMode: .fit)
                    }
                }
                .task(id: RowTaskID(epoch: epoch, index: index)) {
                    await hold(index)
                }
            }
        }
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

/// What a row's load task is keyed on: the list it belongs to and its
/// position, so a row's load restarts when either changes.
private struct RowTaskID: Hashable {
    let epoch: AnyHashable
    let index: Int
}
