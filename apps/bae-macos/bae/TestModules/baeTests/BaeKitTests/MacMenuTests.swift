import BaeKit
import BaeKitViews
import Testing

@testable import MacServices

/// What a menu's builder collects, which is all the menus' sites hand over.
@MainActor
@Suite("Mac menu builder")
struct MacMenuTests {
    @Test
    func builderKeepsOrderAcrossSectionsLoopsAndConditions() {
        let on = true
        let off = false
        let entries = menu {
            MacMenuItem(verbatim: "Play") {}
            MacMenuItem.divider
            MacMenuSection(verbatim: "Queue") {
                for name in ["Next", "Last"] {
                    MacMenuItem(verbatim: name) {}
                }
            }
            if on {
                MacMenuSubmenu(verbatim: "More") {
                    MacMenuItem(verbatim: "Inside") {}
                }
            }
            if off {
                MacMenuItem(verbatim: "Never") {}
            }
        }
        #expect(
            entries.map(describe)
                == ["Play", "-", "#Queue", "Next", "Last", ">More[Inside]"]
        )
    }

    @Test
    func itemsKeepTheirMarkAndDisabledState() {
        let entries = menu {
            MacMenuItem(verbatim: "A", checked: true) {}
            MacMenuItem(verbatim: "B", disabled: true) {}
        }
        guard case .item(let a) = entries[0], case .item(let b) = entries[1]
        else {
            Issue.record("two items")
            return
        }
        #expect(a.isChecked)
        #expect(!a.isDisabled)
        #expect(b.isDisabled)
    }

    @Test
    func popUpBuilderListsOptionsAndDividersInOrder() {
        let entries = popUp {
            MacPopUpOption(verbatim: "FLAC", value: 1)
            MacMenuItem.divider
            for n in 2...3 {
                MacPopUpOption(verbatim: "n\(n)", value: n)
            }
        }
        let described = entries.map { entry -> String in
            switch entry {
            case .divider: "-"
            case .note(let words): "#\(words)"
            case .waiting: "..."
            case .option(let option): "\(option.title)=\(option.value)"
            case .command(let item): item.title
            }
        }
        #expect(described == ["FLAC=1", "-", "n2=2", "n3=3"])
    }

    @Test
    func aPopUpOptionWithADetailBecomesATwoLineItem() {
        let options: [MacPopUpEntry<Int>] = [
            .option(
                MacPopUpOption(
                    verbatim: "Discogs",
                    value: 1,
                    detail: .text("Juno Vale")
                )
            ),
            .note("Offline"),
            .waiting,
        ]
        let entries = MacMenu(options, selection: 1) { _ in }.entries
        guard case .item(let first) = entries[0],
            case .note("Offline") = entries[1],
            case .item(let waiting) = entries[2]
        else {
            Issue.record("an item, a quiet line and a waiting item")
            return
        }
        #expect(first.detail == .text("Juno Vale"))
        #expect(first.isChecked)
        #expect(waiting.isDisabled)
    }

    @Test
    func theChosenOptionIsCheckedOnlyOnceItsValueIsRead() {
        func chosen(_ detail: MacMenuDetail) -> MacMenuItem? {
            let option = MacPopUpOption(
                verbatim: "Discogs",
                value: 1,
                detail: detail
            )
            let menu = MacMenu([.option(option)], selection: 1) { _ in }
            guard case .item(let item) = menu.entries[0] else { return nil }
            return item
        }
        #expect(chosen(.spinner)?.isChecked == false)
        #expect(chosen(.text("Juno Vale"))?.isChecked == true)
    }

    private func menu(
        @MacMenuBuilder _ content: () -> [MacMenuEntry]
    ) -> [MacMenuEntry] {
        content()
    }

    private func popUp(
        @MacPopUpBuilder<Int> _ content: () -> [MacPopUpEntry<Int>]
    ) -> [MacPopUpEntry<Int>] {
        content()
    }

    private func describe(_ entry: MacMenuEntry) -> String {
        switch entry {
        case .item(let item): item.title
        case .divider: "-"
        case .header(let title): "#\(title)"
        case .note(let words): "\(words)"
        case .submenu(let submenu):
            ">\(submenu.title)[\(submenu.content.map(describe).joined(separator: ","))]"
        }
    }
}
