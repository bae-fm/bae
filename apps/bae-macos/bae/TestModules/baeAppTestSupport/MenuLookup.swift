import AppKit
import Testing

/// Items of a menu found by their actions, its submenus' included, and the
/// main menu's lines by their titles.
@MainActor
enum MenuLookup {
    /// The main menu's `title` menu.
    static func mainMenu(_ title: String) throws -> NSMenu {
        try #require(
            NSApp.mainMenu?.items.first { $0.title == title }?.submenu,
            "the main menu has no \(title) menu"
        )
    }

    /// Chooses the line titled `title` of the main menu's `name` menu, which
    /// goes to the key window's responder chain.
    static func choose(_ title: String, inMainMenu name: String) throws {
        let menu = try mainMenu(name)
        menu.update()
        let index = menu.indexOfItem(withTitle: title)
        try #require(index >= 0, "the \(name) menu has no \(title) item")
        try #require(
            menu.items[index].isEnabled,
            "\(title) is not enabled in the \(name) menu"
        )
        menu.performActionForItem(at: index)
    }

    static func submenu(_ menu: NSMenu, at index: Int) throws -> NSMenu {
        try #require(menu.items[index].submenu)
    }

    /// Every item under `menu`, its submenus' included.
    static func allItems(_ menu: NSMenu) -> [NSMenuItem] {
        menu.items.flatMap { item in
            [item] + (item.submenu.map(allItems) ?? [])
        }
    }

    static func items(_ menu: NSMenu, _ action: String) -> [NSMenuItem] {
        allItems(menu).filter { $0.action == Selector(action) }
    }

    static func item(_ menu: NSMenu, _ action: String) throws
        -> NSMenuItem
    {
        try #require(items(menu, action).first, "\(action)")
    }

    static func expect(
        _ menu: NSMenu,
        _ actions: [String],
        sourceLocation: SourceLocation = #_sourceLocation
    ) {
        let present = Set(allItems(menu).compactMap(\.action))
        for action in actions {
            #expect(
                present.contains(Selector(action)),
                "\(menu.title) has \(action)",
                sourceLocation: sourceLocation
            )
        }
    }
}
