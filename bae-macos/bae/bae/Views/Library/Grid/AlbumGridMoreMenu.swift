import AppKit
import BaeKit
import SwiftUI

/// The hosting view of the grid's one ⋯ button, which the document stacks
/// over its cards.
final class AlbumCardMoreButton: NSHostingView<AnyView> {}

/// The ⋯ button of the card under the pointer: one for the whole grid, which
/// stands over the top trailing corner of that card's cover and stays while
/// its menu is open.
@MainActor
final class AlbumGridMoreMenu {
    let button = AlbumCardMoreButton(rootView: AnyView(EmptyView()))
    /// The card the button stands over, while it shows.
    private(set) var card: AlbumGridCell.Identity?
    /// Whether the button's menu is open.
    private(set) var isOpen = false
    /// Runs when the button's menu closes, after which the pointer may stand
    /// over another card or none.
    var onClose: () -> Void = {}

    init() {
        button.sizingOptions = []
        button.safeAreaRegions = []
        button.isHidden = true
    }

    /// Shows the button over the card `id`, with the items of `menu`. While
    /// its menu is open, the button stays where it is.
    func show(
        over id: AlbumGridCell.Identity,
        menu: AlbumCardMenu,
        hosted: HostedEnvironment?
    ) {
        guard !isOpen else { return }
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
        button.isHidden = false
    }

    /// Takes the button away, unless its menu is open.
    func hide() {
        guard !isOpen, card != nil else { return }
        card = nil
        button.isHidden = true
    }

    /// Puts the button over the cover of the card at `frame`, whose parts
    /// `layout` places, in the document.
    func place(over frame: CGRect, layout: AlbumCardLayout) {
        let size = button.frame.size
        button.setFrameOrigin(
            CGPoint(
                x: frame.minX + layout.cover.maxX - ThemeSpace.compact
                    - size.width,
                y: frame.minY + layout.cover.minY + ThemeSpace.compact
            )
        )
    }

    private func menuOpened(_ open: Bool) {
        isOpen = open
        if !open { onClose() }
    }
}
