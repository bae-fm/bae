import AlbumGrid
import AlbumPage
import BaeKitServices
import LibraryKit
import MacServices
import SwiftUI
import Testing

/// The album grid as the Library shows it, with no other part of the main
/// window: the session's albums and grid state, the app's album detail, and
/// the library's heading above the cards when `heading` is set. As in the
/// main window, the grid shows only while the Library section is active, so
/// that its views are first made once the window has its size.
struct AlbumGridAlone: View {
    @Environment(UiStore.self)
    private var uiStore
    @Environment(LibraryBrowseSession.self)
    private var session
    @Environment(Library.self)
    private var library
    @Environment(ConfigStore.self)
    private var configStore

    let heading: Bool

    var body: some View {
        if uiStore.activeSection == .library,
            let albums = session.albums.shown
        {
            MacAlbumGrid(
                source: albums,
                fullWidth: configStore.config.libraryFullWidth,
                selection: session.albumSelection,
                onPlay: { _ in Self.unhosted("Play") },
                onAddToQueue: { _ in Self.unhosted("Add to queue") },
                onAddNext: { _ in Self.unhosted("Play next") },
                onDeleteAlbum: { _ in Self.unhosted("Delete album") },
                state: session.albumGrid,
                heading: heading
                    ? .full(back: nil, controls: AnyView(EmptyView())) : nil,
                expansionContent: { albumId, reader in
                    AlbumDetailView(
                        albumId: albumId,
                        library: library,
                        pageReader: reader
                    )
                    .equatable()
                }
            )
        }
    }

    /// A card's action that the Library runs: a test of it opens the main
    /// window, which runs it.
    private static func unhosted(_ action: String) {
        Issue.record(
            "\(action) runs in the main window; the grid alone does not run it"
        )
    }
}
