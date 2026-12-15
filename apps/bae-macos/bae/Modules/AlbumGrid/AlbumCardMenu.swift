import AppKit
import BaeKit
import BaeKitViews

/// The bulk-action menu a grid card presents: how many albums it targets and
/// its actions, each already bound to those targets. Built by the grid from
/// `AlbumGridSelection.targets`; the card's context menu and its ⋯ menu
/// both draw from this one definition. Labels switch to the
/// plural form (carrying the count) when more than one album is targeted.
struct AlbumCardMenu {
    let targetCount: Int
    let onPlay: () -> Void
    let onAddToQueue: () -> Void
    let onAddNext: () -> Void
    /// Ask to delete the album the menu targets; `nil` when it targets
    /// several, since an album is deleted one at a time.
    let onDelete: (() -> Void)?

    var playLabel: String {
        targetCount > 1
            ? String(localized: "Play \(targetCount) albums")
            : String(localized: "Play")
    }

    var addToQueueLabel: String {
        targetCount > 1
            ? String(localized: "Add \(targetCount) albums to queue")
            : String(localized: "Add to queue")
    }

    var addNextLabel: String {
        targetCount > 1
            ? String(localized: "Add \(targetCount) albums next")
            : String(localized: "Add next")
    }

    var deleteLabel: String {
        String(localized: "Delete album…")
    }
}

extension AlbumCardMenu {
    /// The card's context menu: its actions, with no divider after Play.
    func contextMenu() -> NSMenu {
        let menu = NSMenu()
        menu.addItem(ActionMenuItem(playLabel, run: onPlay))
        menu.addItem(ActionMenuItem(addToQueueLabel, run: onAddToQueue))
        menu.addItem(ActionMenuItem(addNextLabel, run: onAddNext))
        if let onDelete {
            menu.addItem(.separator())
            menu.addItem(ActionMenuItem(deleteLabel, run: onDelete))
        }
        return menu
    }

    /// The items of the card's ⋯ menu.
    @MacMenuBuilder
    var moreItems: [MacMenuEntry] {
        MacMenuItem(verbatim: playLabel, action: onPlay)
        MacMenuItem.divider
        MacMenuItem(verbatim: addToQueueLabel, action: onAddToQueue)
        MacMenuItem(verbatim: addNextLabel, action: onAddNext)
        if let onDelete {
            MacMenuItem.divider
            MacMenuItem(verbatim: deleteLabel, action: onDelete)
        }
    }
}

/// A menu item that runs `run` when the person picks it.
private final class ActionMenuItem: NSMenuItem {
    private let run: () -> Void

    init(_ title: String, run: @escaping () -> Void) {
        self.run = run
        super.init(title: title, action: #selector(pick), keyEquivalent: "")
        target = self
    }

    @available(*, unavailable)
    required init(coder: NSCoder) {
        preconditionFailure("an action menu item is made in code")
    }

    @objc
    private func pick() {
        run()
    }
}
