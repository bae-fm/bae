import AppKit
import BaeKit
import SwiftUI

/// The ⋯ button of the tile under the pointer: one for the whole grid,
/// which the tile shows over the top trailing corner of its cover while its
/// `hover` holds, and which stays while its menu is open.
@MainActor
final class AlbumGridMoreMenu {
    let button = NSHostingView(rootView: AnyView(EmptyView()))
    /// The tile that shows the button, and its slot, while it shows.
    private(set) weak var tile: MacAlbumTile?
    private(set) var card: AlbumGridCell.Identity?
    /// Whether the button's menu is open.
    private(set) var isOpen = false
    /// Runs when the button's menu closes, after which the pointer may stand
    /// over another tile or none.
    var onClose: () -> Void = {}

    init() {
        button.sizingOptions = []
        button.safeAreaRegions = []
    }

    /// Shows the button on `tile`, the tile of the slot `id`, with the
    /// items of `menu`. While its menu is open, the button stays where it
    /// is.
    func show(
        on tile: MacAlbumTile,
        id: AlbumGridCell.Identity,
        menu: AlbumCardMenu,
        hosted: HostedEnvironment?
    ) {
        guard !isOpen else { return }
        if tile !== self.tile {
            self.tile?.props.hover = false
        }
        self.tile = tile
        card = id
        let isOpen = Binding(
            get: { [weak self] in self?.isOpen ?? false },
            set: { [weak self] in self?.menuOpened($0) }
        )
        button.rootView = hosted.installed(
            on: MacMoreMenu(
                look: .overlay,
                label: Text("Album options"),
                isOpen: isOpen
            ) {
                menu.moreItems
            }
        )
        // A hosting view with no sizing options reports no fitting size; the
        // button takes its own size.
        button.setFrameSize(button.sizeThatFits(.unspecified))
        tile.optionsButton = button
        tile.props.hover = true
    }

    /// Takes the button away, unless its menu is open.
    func hide() {
        guard !isOpen, card != nil else { return }
        tile?.props.hover = false
        tile = nil
        card = nil
    }

    private func menuOpened(_ open: Bool) {
        isOpen = open
        if !open { onClose() }
    }
}
