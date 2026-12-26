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

    /// Chooses the line titled `title` of the main menu's `name` menu, or of
    /// that menu's submenu `submenu`, which goes to the key window's
    /// responder chain.
    static func choose(
        _ title: String,
        inMainMenu name: String,
        submenu: String? = nil
    ) throws {
        var menu = try mainMenu(name)
        if let submenu {
            menu = try #require(
                menu.item(withTitle: submenu)?.submenu,
                "the \(name) menu has no \(submenu) submenu"
            )
        }
        menu.update()
        let index = menu.indexOfItem(withTitle: title)
        try #require(index >= 0, "the \(menu.title) menu has no \(title) item")
        try #require(
            menu.items[index].isEnabled,
            "\(title) is not enabled in the \(menu.title) menu"
        )
        menu.performActionForItem(at: index)
    }

    /// The line titled `title` of the main menu's `name` menu, once the menu
    /// has validated its items.
    static func validated(_ title: String, inMainMenu name: String) throws
        -> NSMenuItem
    {
        let menu = try mainMenu(name)
        menu.update()
        return try #require(
            menu.item(withTitle: title),
            "the \(name) menu has no \(title) item"
        )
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
