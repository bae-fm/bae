import AppKit
import BaeKit
import Testing

@testable import BaeKitViews
@testable import MacServices
@testable import ShotsHarness
@testable import bae
@testable import baeAppTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// How an interaction test performs its interaction, counts the views' work
/// for it and sends the input that only some of these tests need.
extension GridWindow {
    /// Performs `interaction` with `perform`, waits until the app has settled
    /// and `shows` holds, and returns each view type over its budget, counted
    /// from the input on. `shows` reads state and the grid's recording, not
    /// the accessibility tree: reading the tree starts SwiftUI transactions of
    /// its own.
    func overBudget(
        _ interaction: baeWorkBudgets.Interaction,
        settling what: String,
        until shows: @MainActor () throws -> Bool,
        _ perform: @MainActor () async throws -> Void
    ) async throws -> [String] {
        // The person's input lands in the window they work in, in the active
        // app, both drawn as such.
        // While a question shows, that window is its sheet.
        try await focus(questionPanel)
        try await settled("the app to be active") { NSApp.isActive }
        let counter = recorder.viewWork
        try await counting("\(interaction)", counter: counter) {
            try await perform()
            try await settled(what, shows)
        }
        return WorkBudgets.overBudget(interaction, counter: counter)
    }

    func expectBrowse(_ list: BridgeAlbumsList) {
        #expect(calls("subscribeListCount").last == "\(list)")
        #expect(calls("subscribeListView").last?.hasPrefix("\(list), ") == true)
    }

    /// The middle of the control of `role` named `name`, in points from the
    /// window's top left.
    func middle(of name: String, as role: Role = .button) throws -> CGPoint {
        let box = frame(of: try control(name, as: role))
        return CGPoint(x: box.midX, y: box.midY)
    }

    /// Clicks at `point`, which opens one of bae's menus, and presses the
    /// menu's line titled `line`.
    func choose(_ line: String, fromMenuAt point: CGPoint) async throws {
        try click(at: point)
        try await OpenMenu.choose(line)
    }

    /// Chooses the line titled `line` of the menu a right click on the card
    /// titled `title` opens: the view under the click gives the menu, and the
    /// line runs as `choose(_:in:)` runs the main menu's. A menu opened on
    /// screen tracks the mouse in a loop of its own, which no event sent to
    /// the window ends, so the menu is not opened.
    func chooseFromCardMenu(_ line: String, of title: String) throws {
        let card = try #require(
            recording.card(title),
            "\(title) is not drawn in view"
        )
        let location = NSPoint(
            x: card.frame.midX,
            y: window.frame.height - card.frame.midY
        )
        try autoreleasepool {
            let event = try #require(
                NSEvent.mouseEvent(
                    with: .rightMouseDown,
                    location: location,
                    modifierFlags: [],
                    timestamp: ProcessInfo.processInfo.systemUptime,
                    windowNumber: window.windowNumber,
                    context: nil,
                    eventNumber: 0,
                    clickCount: 1,
                    pressure: 1
                )
            )
            var view = window.contentView?.superview?.hitTest(location)
            while let found = view, found.menu(for: event) == nil {
                view = found.superview
            }
            let menu = try #require(
                view?.menu(for: event),
                "a right click on \(title) opens no menu"
            )
            let index = menu.indexOfItem(withTitle: line)
            try #require(
                index >= 0,
                "the card's menu lists \(menu.items.map(\.title))"
            )
            menu.performActionForItem(at: index)
        }
    }

    /// Whether the row of the button named `first` stands above the row of
    /// the button named `second`.
    func stands(_ first: String, above second: String) throws -> Bool {
        try middle(of: first).y < middle(of: second).y
    }

    /// Puts the sort of `slot` back once the window has closed.
    func restoreSort<
        List: WarmList,
        Criterion: SortCriterionRepresentable & Codable
    >(of slot: BrowseListSlot<List, Criterion>) {
        let criteria = slot.sortCriteria
        afterwards {
            do {
                try Self.setUpSort(criteria, of: slot)
            }
            catch {
                Issue.record("Could not restore the sort: \(error)")
            }
        }
    }

    /// Sets a fixture or restores the original sort through the slot's edits.
    static func setUpSort<
        List: WarmList,
        Criterion: SortCriterionRepresentable & Codable
    >(
        _ criteria: [Criterion],
        of slot: BrowseListSlot<List, Criterion>
    ) throws {
        let before = slot.sortCriteria
        guard before != criteria else { return }
        let first = try #require(before.first)
        let desired = try #require(criteria.first)
        let reporter = BugReports.recording()
        for criterion in before.dropFirst() {
            slot.removeSortCriterion(criterion.field)
        }
        if first.field != desired.field {
            try slot.replaceSortCriterion(
                first.field,
                with: desired.field,
                reportingTo: reporter
            )
        }
        for criterion in criteria.dropFirst() {
            slot.addSortCriterion(criterion.field)
        }
        for (current, desired) in zip(slot.sortCriteria, criteria)
        where current.direction != desired.direction {
            try slot.setSortDirection(
                desired.direction,
                for: desired.field,
                reportingTo: reporter
            )
        }
    }

    /// The titles of the tracks the queue lists under Up next, in order.
    func upNext() throws -> [String] {
        let texts = try texts()
        guard let heading = texts.first(where: { $0.text == "Up next" }) else {
            return []
        }
        let end =
            texts.first { $0.text.hasPrefix("Playing from") }?.frame.minY
            ?? .infinity
        return
            texts.filter {
                $0.frame.minX >= heading.frame.minX - 1
                    && $0.frame.midY > heading.frame.maxY
                    && $0.frame.midY < end
                    && $0.text.contains(" Track ")
            }
            .sorted { $0.frame.midY < $1.frame.midY }
            .map(\.text)
    }

    /// The page of the person or work named `name` shows in place of the grid,
    /// with Back.
    func expectPage(of name: String) throws {
        #expect(try lists(name))
        #expect(
            buttonNames().contains { $0.hasPrefix("Back to") },
            "the window has no Back: \(buttonNames())"
        )
    }

    /// The window of the alert that asks a question on this window, its
    /// attached sheet, while one shows.
    var questionPanel: NSWindow? {
        window.attachedSheet
    }

    /// The enabled button titled `name` of the question `panel` shows. The
    /// button comes from the alert's views: the accessibility tree lists no
    /// window for a sheet.
    func button(_ name: String, of panel: NSWindow) throws -> NSButton {
        let content = try #require(panel.contentView)
        return try #require(
            SnapshotTestSupport.descendants(of: content)
                .compactMap { $0 as? NSButton }
                .first { $0.isEnabled && $0.title == name },
            "the question has no \(name) button"
        )
    }

    /// The titles of the headings and cards the grid's last pass draws.
    func headingSlots() -> [String] {
        (recording.passes().last?.slots.keys)
            .map { keys in keys.filter { $0.hasPrefix("heading") }.sorted() }
            ?? []
    }

    /// Turns on *Group by artist*, as the setup of an interaction with the
    /// grouped grid, and returns once the headings stand.
    func groupByArtist() async throws {
        try press("Group by artist", as: .checkBox)
        try await settled("the grid to group by artist") {
            !headingSlots().isEmpty
        }
    }
}
