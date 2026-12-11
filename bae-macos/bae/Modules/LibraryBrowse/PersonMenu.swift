import BaeKit
import BaeKitViews

/// The person page's menu: edit the person, or merge them with another.
struct PersonMenu: MacMenuPart {
    let onEdit: () -> Void
    let onMerge: () -> Void

    @MacMenuBuilder
    var entries: [MacMenuEntry] {
        MacMenuItem("Edit…", action: onEdit)
        MacMenuItem("Merge…", action: onMerge)
    }
}
