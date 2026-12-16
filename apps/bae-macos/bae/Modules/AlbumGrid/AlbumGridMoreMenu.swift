import AppKit
import BaeKit
import BaeKitViews
import MacComponents
import SwiftUI

/// The ⋯ button of the tile under the pointer: one for the whole grid,
/// which the tile shows over the top trailing corner of its cover while its
/// `hover` holds, and which stays while its menu is open.
@MainActor
final class AlbumGridMoreMenu {
    let button = NSHostingView(rootView: AnyView(EmptyView()))
    /// The tile that shows the button, while it shows.
    private(set) weak var tile: MacAlbumTile?
    /// Whether the button's menu is open.
    private(set) var isOpen = false
    /// Runs when the button's menu closes, after which the pointer may stand
    /// over another tile or none.
    var onClose: () -> Void = {}
    var onMissingTile: (() -> Void)?
    private var hosted: HostedEnvironment?
    private var installed = false

    init() {
        // The button stands in its tile by frame; its own size is the one
        // measure it reports.
        button.sizingOptions = [.intrinsicContentSize]
        button.safeAreaRegions = []
    }

    /// Shows the button on `tile`. While its menu is open, the button stays
    /// where it is.
    func show(
        on tile: MacAlbumTile,
        hosted: HostedEnvironment?
    ) {
        guard !isOpen else { return }
        if tile !== self.tile {
            self.tile?.props.hover = false
        }
        self.tile = tile
        let sameEnvironment =
            hosted?.installsTheSame(as: self.hosted) ?? (self.hosted == nil)
        if !installed || !sameEnvironment {
            installButton(in: hosted)
        }
        tile.optionsButton = button
        tile.props.hover = true
    }

    private func installButton(in hosted: HostedEnvironment?) {
        installed = true
        self.hosted = hosted
        let isOpen = Binding(
            get: { [weak self] in self?.isOpen ?? false },
            set: { [weak self] in self?.menuOpened($0) }
        )
        button.rootView = hosted.installed(
            on: MacMoreMenu(
                look: .overlay,
                label: Text("Album options"),
                isOpen: isOpen
            ) { [weak self] in
                guard let self else { return [] }
                guard let tile, button.superview === tile else {
                    onMissingTile?()
                    return []
                }
                return tile.actions.menu().moreItems
            }
        )
        button.setFrameSize(button.intrinsicContentSize)
    }

    /// Takes the button away, unless its menu is open.
    func hide() {
        guard !isOpen else { return }
        tile?.props.hover = false
        self.tile = nil
    }

    private func menuOpened(_ open: Bool) {
        isOpen = open
        if !open { onClose() }
    }
}
