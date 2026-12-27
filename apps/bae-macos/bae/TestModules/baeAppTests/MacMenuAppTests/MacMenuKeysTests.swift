import AppKit
import FakeCore
import SwiftUI
import Testing

@testable import BaeKit
@testable import BaeKitViews
@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport

/// What a click and the keys do in bae's menu, and what closes it.
@MainActor
@Suite("bae's menu to the pointer and the keys")
struct MacMenuKeysTests {
    @Test(
        "a click on a line runs the line once and closes the menu",
        AppHost.foreground
    )
    func aClickOnALineAnswersAndGivesTheFocusBack() throws {
        let window = try MacMenuTestWindow.open()
        defer { window.close() }
        var answers: [String] = []
        let session = try #require(
            MacMenuTestWindow.present(
                over: window,
                ["First", "Second"]
                    .map { title in
                        .item(
                            MacMenuItem(verbatim: title) {
                                answers.append(title)
                            }
                        )
                    }
            )
        )
        defer { session.close(.byOpener) }

        try MacMenuTestWindow.click("Second")

        #expect(answers == ["Second"])
        #expect(OpenMenu.lines() == nil)
    }

    @Test(
        "a menu closes when its window changes size, and runs nothing",
        AppHost.foreground
    )
    func aMenuClosesWhenItsWindowChangesSize() throws {
        let window = try MacMenuTestWindow.open()
        defer { window.close() }
        var answers: [String] = []
        let session = try #require(
            MacMenuTestWindow.present(
                over: window,
                [.item(MacMenuItem(verbatim: "First") { answers.append("") })]
            )
        )
        defer { session.close(.byOpener) }
        try #require(OpenMenu.lines() != nil)

        window.setContentSize(NSSize(width: 500, height: 300))

        #expect(OpenMenu.lines() == nil)
        #expect(answers.isEmpty)
    }

    @Test(
        "Up and Down pass the lines that are off and wrap, and Escape closes the whole menu",
        AppHost.foreground
    )
    func keyboardWrapsSkipsAndEscapeClosesTheWholeMenu() throws {
        let window = try MacMenuTestWindow.open()
        defer { window.close() }
        var answers: [String] = []
        var submenusOpened = 0
        let answer = { (title: String) in
            MacMenuItem(verbatim: title) { answers.append(title) }
        }
        let session = try #require(
            MacMenuTestWindow.present(
                over: window,
                MacMenuTestWindow.lines {
                    answer("First")
                    MacMenuItem(verbatim: "Off", disabled: true) {
                        answers.append("Off")
                    }
                    MacMenuItem.divider
                    MacMenuSubmenu(
                        verbatim: "More",
                        opened: { submenusOpened += 1 },
                        content: { answer("Inside") }
                    )
                }
            )
        )
        defer { session.close(.byOpener) }

        try HostedInput.dispatch(.downArrow, in: window)
        #expect(MacMenuTestWindow.highlighted() == ["First"])
        try HostedInput.dispatch(.upArrow, in: window)
        #expect(
            MacMenuTestWindow.highlighted() == ["More"],
            "Up wraps past the first line"
        )
        try HostedInput.dispatch(.downArrow, in: window)
        #expect(
            MacMenuTestWindow.highlighted() == ["First"],
            "Down wraps past the last line"
        )
        try HostedInput.dispatch(.downArrow, in: window)
        #expect(
            MacMenuTestWindow.highlighted() == ["More"],
            "Down passes the line that is off"
        )
        #expect(submenusOpened == 0, "a highlight opens no submenu")
        try HostedInput.dispatch(.rightArrow, in: window)
        #expect(OpenMenu.titles().contains("Inside"))
        #expect(submenusOpened == 1)

        try HostedInput.dispatch(.escape, in: window)

        #expect(OpenMenu.lines() == nil)
        #expect(answers.isEmpty)
    }

    @Test(
        "typed letters highlight a line, and a pause longer than a second starts them again",
        AppHost.foreground
    )
    func typeToSelectForgetsItsPrefixAfterAPause() throws {
        let window = try MacMenuTestWindow.open()
        defer { window.close() }
        var answers: [String] = []
        let session = try #require(
            MacMenuTestWindow.present(
                over: window,
                ["Add", "Remove", "Rename"]
                    .map { title in
                        .item(
                            MacMenuItem(verbatim: title) {
                                answers.append(title)
                            }
                        )
                    }
            )
        )
        defer { session.close(.byOpener) }
        var time = ProcessInfo.processInfo.systemUptime

        for letter in "ren" {
            try HostedInput.dispatch(typing: letter, in: window, at: time)
        }
        #expect(MacMenuTestWindow.highlighted() == ["Rename"])

        time += 1.001
        try HostedInput.dispatch(typing: "a", in: window, at: time)
        #expect(MacMenuTestWindow.highlighted() == ["Add"])
        try HostedInput.dispatch(.space, in: window, at: time)
        #expect(answers.isEmpty, "a space within the letters types a space")

        time += 1.001
        try HostedInput.dispatch(.space, in: window, at: time)
        #expect(answers == ["Add"])
    }

    @Test(
        "closing a menu that is closed already changes nothing",
        AppHost.foreground
    )
    func withdrawingAClosedMenuAgainChangesNothing() throws {
        let window = try MacMenuTestWindow.open()
        defer { window.close() }
        var closes = 0
        let session = try #require(
            MacMenuTestWindow.present(over: window) { closes += 1 }
        )
        try HostedInput.dispatch(.escape, in: window)
        try #require(closes == 1)

        session.close(.byOpener)

        #expect(closes == 1)
        #expect(OpenMenu.lines() == nil)
    }
}

/// When the pointer's rest on a line opens its submenu, and what that submenu
/// highlights.
extension MacMenuKeysTests {
    @Test(
        "a submenu opens after the pointer rests on its line for 180 ms, and not when it leaves sooner",
        AppHost.foreground
    )
    func aSubmenuOpensAfterThePointerRestsOnIt() async throws {
        let window = try MacMenuTestWindow.open()
        defer { window.close() }
        let clock = ManualClock()
        let session = try #require(
            MacMenuTestWindow.present(
                over: window,
                MacMenuTestWindow.lines {
                    MacMenuSubmenu(verbatim: "More") {
                        MacMenuItem(verbatim: "Inside") {}
                    }
                    MacMenuItem(verbatim: "Other") {}
                },
                clock: clock
            )
        )
        defer { session.close(.byOpener) }
        try MacMenuTestWindow.enter("More")
        try await clock.untilSleeps(begun: 1)
        try MacMenuTestWindow.move(to: "Other")
        clock.advance(by: .milliseconds(180))
        await session.hoverTask.latest?.value
        #expect(MacMenuTestWindow.highlighted() == ["Other"])
        #expect(!OpenMenu.titles().contains("Inside"), "on another line")

        try MacMenuTestWindow.move(to: "More")
        try await clock.untilSleeps(begun: 2)
        try MacMenuTestWindow.moveOff("More")
        #expect(MacMenuTestWindow.highlighted().isEmpty)
        // The keys bring the highlight back to the line the pointer left.
        try HostedInput.dispatch(.downArrow, in: window)
        #expect(MacMenuTestWindow.highlighted() == ["More"])
        clock.advance(by: .milliseconds(180))
        await session.hoverTask.latest?.value
        #expect(!OpenMenu.titles().contains("Inside"), "off the menu")

        try MacMenuTestWindow.move(to: "Other")
        try MacMenuTestWindow.move(to: "More")
        try await clock.untilSleeps(begun: 3)
        try HostedInput.dispatch(.downArrow, in: window)
        clock.advance(by: .milliseconds(180))
        await session.hoverTask.latest?.value
        #expect(!OpenMenu.titles().contains("Inside"), "a key moved on")

        try MacMenuTestWindow.move(to: "Other")
        try MacMenuTestWindow.move(to: "More")
        try await clock.untilSleeps(begun: 4)
        clock.advance(by: .milliseconds(179))
        #expect(clock.sleepsWaiting == 1, "the line still waits")
        clock.advance(by: .milliseconds(1))
        await session.hoverTask.latest?.value
        let parent = try MacMenuTestWindow.face(listing: "More")
        let submenu = try MacMenuTestWindow.face(listing: "Inside")
        #expect(
            submenu.minX >= parent.maxX - 8,
            "\(submenu) beside \(parent)"
        )
    }

    @Test(
        "a submenu the pointer opens highlights no line until the arrow key or Return",
        AppHost.foreground
    )
    func aSubmenuThePointerOpensHighlightsNoLineUntilAKey() async throws {
        let window = try MacMenuTestWindow.open()
        defer { window.close() }
        let clock = ManualClock()
        var answers: [String] = []
        let session = try #require(
            MacMenuTestWindow.present(
                over: window,
                MacMenuTestWindow.lines {
                    MacMenuSubmenu(verbatim: "More") {
                        MacMenuItem(verbatim: "Inside") {
                            answers.append("Inside")
                        }
                    }
                },
                clock: clock
            )
        )
        defer { session.close(.byOpener) }

        try MacMenuTestWindow.enter("More")
        try await clock.untilSleeps(begun: 1)
        clock.advance(by: .milliseconds(180))
        await session.hoverTask.latest?.value
        try #require(OpenMenu.titles().contains("Inside"))
        #expect(MacMenuTestWindow.highlighted() == ["More"], "after a rest")

        try MacMenuTestWindow.click("More")
        #expect(MacMenuTestWindow.highlighted() == ["More"], "after a click")

        try HostedInput.dispatch(.rightArrow, in: window)
        #expect(MacMenuTestWindow.highlighted() == ["More", "Inside"])

        try MacMenuTestWindow.click("More")
        try HostedInput.dispatch(.return, in: window)
        #expect(MacMenuTestWindow.highlighted() == ["More", "Inside"])
        #expect(answers.isEmpty)

        try HostedInput.dispatch(.return, in: window)
        #expect(answers == ["Inside"])
    }

    @Test(
        "a submenu that a key opened before it had a choice highlights the first that arrives",
        AppHost.foreground
    )
    func aSubmenuAKeyOpenedHighlightsTheFirstChoiceThatArrives() throws {
        let window = try MacMenuTestWindow.open()
        defer { window.close() }
        let menu = { (inside: [String], off: Bool) in
            MacMenuTestWindow.lines {
                MacMenuSubmenu(verbatim: "More") {
                    for title in inside {
                        MacMenuItem(verbatim: title, disabled: off) {}
                    }
                }
            }
        }
        let session = try #require(
            MacMenuTestWindow.present(over: window, menu(["Reading"], true))
        )
        defer { session.close(.byOpener) }
        try HostedInput.dispatch(.downArrow, in: window)
        try HostedInput.dispatch(.rightArrow, in: window)
        #expect(MacMenuTestWindow.highlighted() == ["More"])

        session.update(menu(["First", "Second"], false))
        #expect(MacMenuTestWindow.highlighted() == ["More", "First"])

        try HostedInput.dispatch(.downArrow, in: window)
        session.update(menu(["Second", "Third"], false))
        #expect(
            MacMenuTestWindow.highlighted() == ["More", "Second"],
            "the highlight stays on its line"
        )

        session.update(menu(["Reading"], true))
        #expect(MacMenuTestWindow.highlighted() == ["More"])
        session.update(menu(["Fourth", "Fifth"], false))
        #expect(
            MacMenuTestWindow.highlighted() == ["More", "Fourth"],
            "the highlight passes to the first choice after the reading line"
        )
    }

    @Test(
        "a menu taller than the screen scrolls to the first choice that arrives",
        AppHost.foreground
    )
    func aTallSubmenuScrollsToTheFirstChoiceThatArrives() throws {
        let window = try MacMenuTestWindow.open()
        defer { window.close() }
        let menu = { (refused: Int, choice: String?) in
            MacMenuTestWindow.lines {
                MacMenuSubmenu(verbatim: "More") {
                    for file in 0..<refused {
                        MacMenuItem(verbatim: "File \(file)", disabled: true) {}
                    }
                    if let choice { MacMenuItem(verbatim: choice) {} }
                }
            }
        }
        let session = try #require(
            MacMenuTestWindow.present(over: window, menu(1, nil))
        )
        defer { session.close(.byOpener) }
        try HostedInput.dispatch(.downArrow, in: window)
        try HostedInput.dispatch(.rightArrow, in: window)

        session.update(menu(200, "Last"))
        #expect(MacMenuTestWindow.highlighted() == ["More", "Last"])
        let line = try #require(OpenMenu.line("Last")).accessibilityFrame()
        let face = try MacMenuTestWindow.face(listing: "Last")
        #expect(face.contains(line), "\(line) is outside \(face)")
    }
}
