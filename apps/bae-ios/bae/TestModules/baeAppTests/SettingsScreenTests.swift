import BaeKit
import BaeKitServices
import SwiftUI
import Synchronization
import XCTest

@testable import baeAppTestSupport
@testable import IosComponents
@testable import IosServices
@testable import IosSession
@testable import IosSettings
@testable import ShotsHarness

/// Settings and its pages, opened on the fixture's library. The library has
/// no cloud home, which every phone library has, so no test opens the
/// Library page, which reports such a library as a bug.
final class SettingsScreenTests: XCTestCase {
    @MainActor
    func testPageScrollAnchorWithoutScrollViewLeavesTitleInactive() async throws {
        let scroll = IosPageScroll()
        let messages = SessionMessages()
        let reporter = PageScrollBugReporter()
        let screen = try await HostedScreen.view(
            Text("Page header")
                .background { IosPageScrollAnchor(scroll: scroll) }
                .environment(messages)
                .environment(BugReports(reporter)),
            for: self
        )
        try await screen.wait(for: "the layout failure") {
            messages.shown != nil
        }
        guard case .failure(let error, _) = messages.shown else {
            return XCTFail("The layout fault did not show as a failure")
        }
        XCTAssertEqual(error.line, "Something went wrong.")
        XCTAssertTrue(error.isBug)
        XCTAssertEqual(
            error.detail,
            "attach the page's scroll view: the scroll anchor has no scroll view ancestor"
        )
        _ = try await screen.element(.text("Page header"))
        XCTAssertTrue(reporter.didReport)
        XCTAssertNil(scroll.scrollView)
        XCTAssertEqual(scroll.strength, 0)
    }

    @MainActor
    func testMoreMenuFitsTheRowsMinimumHeight() async throws {
        var rowHeight: CGFloat?
        let screen = try await HostedScreen.view(
            IosList {
                IosRow(Text("Storage")) {
                    IosMoreMenu {
                        Button("Details") {}
                    }
                }
                .onGeometryChange(for: CGFloat.self) {
                    $0.size.height
                } action: {
                    rowHeight = $0
                }
            },
            for: self
        )
        let menu = try await screen.element(.button("More"))
        XCTAssertEqual(try XCTUnwrap(rowHeight), ThemeSize.hitTarget, accuracy: 1)
        XCTAssertEqual(menu.frame.height, ThemeSize.hitTarget, accuracy: 1)
    }

    @MainActor
    func testARenameThatFailsWhileClosingShowsAnAlert() async throws {
        try await assertRenameFailureDuringDismissal { screen in
            try await screen.tap(.button("Cancel"))
        }
    }

    @MainActor
    func testARenameThatFailsDuringSystemDismissalShowsAnAlert() async throws {
        try await assertRenameFailureDuringDismissal { screen in
            // UIKit closes a sheet on a swipe without running its Cancel button.
            let sheet = try XCTUnwrap(screen.window.presentedControllers.last)
            sheet.dismiss(animated: true)
        }
    }

    @MainActor
    private func assertRenameFailureDuringDismissal(
        dismiss: (HostedScreen) async throws -> Void
    ) async throws {
        let library = try await HostedApp.library()
        let write = RenameWrite()
        let messages = SessionMessages()
        let screen = try await HostedScreen.view(
            library.installEnvironment(DelayedRenameSheet(write: write, messages: messages)),
            for: self
        )
        defer { write.release() }
        try await screen.tap(.button("Save"))
        try await Wait.until { write.isWaiting }
        screen.work.startInteraction()

        try await dismiss(screen)
        write.release()
        try await Wait.until { write.returned }

        guard let line = write.failureLine else {
            return XCTFail("The profile write did not return a failure")
        }
        try await screen.untilSettled("the name sheet to close and the failure alert to show") {
            screen.find(.button("Save")) == nil
                && screen.find(.text(line)) != nil
                && screen.find(.button("OK")) != nil
        }
        for (view, work) in screen.work.allWork.sorted(by: { $0.key < $1.key }) {
            XCTAssertLessThanOrEqual(work.bodies, work.instances, "\(view) ran a body again")
        }
    }

    @MainActor
    func testThePersonsMenuOpensSettings() async throws {
        let screen = try await HostedScreen.library(for: self)
        try await screen.tap(.button("Your menu"))
        try await screen.tap(.button("Settings"))
        try await assertListsEveryPage(screen)
    }

    @MainActor
    func testTheMoreMenuOpensSettings() async throws {
        let screen = try await HostedScreen.library(for: self)
        try await screen.tap(.button("More"))
        try await screen.tap(.button("Settings"))
        try await assertListsEveryPage(screen)
    }

    /// A Tone choice checks its row, and Back shows it as Tone's value and
    /// in Settings' Appearance line.
    @MainActor
    func testAToneChoiceShowsInAppearanceAndSettings() async throws {
        let screen = try await openSettings()
        try await screen.tap(.button(starting: "Appearance"))
        let tone = try await screen.element(.button(starting: "Tone, "))
        let earlier = String(tone.label.dropFirst("Tone, ".count))
        let chosen = earlier == "Midnight" ? "Plum" : "Midnight"
        try tone.activate(menus: screen.menus)
        try await screen.tap(.button(chosen))
        try await screen.wait(for: "\(chosen) to be checked") {
            screen.find(.button(chosen))?.isSelected == true
        }

        try await screen.tap(.button("Appearance"))
        _ = try await screen.element(.button("Tone, \(chosen)"))
        try await screen.tap(.button("Settings"))
        _ = try await screen.element(.button(containing: " · \(chosen) · "))

        // The tone lasts from one run to the next, so the test puts back the
        // one it found.
        try await screen.tap(.button(starting: "Appearance"))
        try await screen.tap(.button(starting: "Tone, "))
        try await screen.tap(.button(earlier))
    }

    /// Turning Pause between sides and discs off turns Resume automatically
    /// off, and Restore on launch, turned off, is off for the next launch.
    @MainActor
    func testPlaybackSwitchesTurnOffAndRestoreOnLaunchLasts() async throws {
        let screen = try await openSettings()
        try await screen.tap(.button(starting: "Playback"))
        let pause = HostedQuery.toggle("Pause between sides and discs")
        let pauseShown = try await screen.element(pause)
        XCTAssertEqual(pauseShown.value, "1")
        let resume = HostedQuery.button(starting: "Resume automatically")
        let resumeShown = try await screen.element(resume)
        XCTAssertTrue(resumeShown.isEnabled)
        try await screen.tap(pause)
        try await screen.wait(for: "Resume automatically to turn off") {
            screen.find(resume)?.isEnabled == false
        }

        let restore = HostedQuery.toggle("Restore on launch")
        let restoreShown = try await screen.element(restore)
        XCTAssertEqual(restoreShown.value, "1")
        try await screen.tap(restore)
        try await screen.wait(for: "Restore on launch to turn off") {
            screen.find(restore)?.value == "0"
        }
        XCTAssertFalse(RestorePlayback.isOn, "the next launch restores no playback")
        // The choice lasts from one run to the next, so the test turns it
        // back on.
        try await screen.tap(restore)
        try await screen.wait(for: "Restore on launch to turn back on") {
            screen.find(restore)?.value == "1"
        }
        XCTAssertTrue(RestorePlayback.isOn)
    }

    /// Pins at once opens each count from 1 up to the limit, and a choice
    /// shows as the row's value.
    @MainActor
    func testPinsAtOnceShowsTheCountChosen() async throws {
        let screen = try await openSettings()
        try await screen.tap(.button(starting: "Transfers"))
        try await screen.tap(.button(starting: "Pins at once"))
        _ = try await screen.element(.button("1"))
        XCTAssertNotNil(screen.find(.button("8")))
        try await screen.tap(.button("5"))
        try await screen.wait(for: "5 to be checked") {
            screen.find(.button("5"))?.isSelected == true
        }
        try await screen.tap(.button("Transfers"))
        _ = try await screen.element(.button(starting: "Pins at once, 5"))
    }

    /// Storage shows what this iPhone keeps and Clear cache, and Keep up to
    /// opens its five choices.
    @MainActor
    func testStorageOffersClearCacheAndKeepUpTo() async throws {
        let screen = try await openSettings()
        try await screen.tap(.button(starting: "Storage"))
        _ = try await screen.element(.any(containing: "on this iPhone"))
        XCTAssertNotNil(screen.find(.any(starting: "Clear cache")))
        try await screen.tap(.button(starting: "Keep up to"))
        for choice in ["1 GB", "5 GB", "10 GB", "20 GB", "50 GB"] {
            _ = try await screen.element(.button(choice))
        }
    }

    @MainActor
    func testAboutShowsTheVersion() async throws {
        let screen = try await openSettings()
        try await screen.tap(.button(starting: "About"))
        _ = try await screen.element(.any(starting: "Version"))
    }

    /// The library's screen with Settings open from the More menu.
    @MainActor
    private func openSettings() async throws -> HostedScreen {
        let screen = try await HostedScreen.library(for: self)
        try await screen.tap(.button("More"))
        try await screen.tap(.button("Settings"))
        _ = try await screen.element(.button(starting: "Appearance"))
        return screen
    }

    @MainActor
    private func assertListsEveryPage(_ screen: HostedScreen) async throws {
        for page in ["Appearance", "Library", "Playback", "Transfers", "Storage", "About"] {
            _ = try await screen.element(.button(starting: page))
        }
    }
}

private final class PageScrollBugReporter: BridgeBugReporter {
    private let reported = Mutex(false)

    var didReport: Bool {
        reported.withLock { $0 }
    }

    func report(operation _: String, detail _: String) {
        reported.withLock { $0 = true }
    }
}

@MainActor
@Observable
private final class RenameWrite {
    private var pending: CheckedContinuation<Void, Never>?
    var returned = false
    var failureLine: String?

    var isWaiting: Bool { pending != nil }

    func wait() async {
        await withCheckedContinuation { pending = $0 }
    }

    func release() {
        let waiting = pending
        pending = nil
        waiting?.resume()
    }
}

private struct DelayedRenameSheet: View {
    let write: RenameWrite
    let messages: SessionMessages

    @Environment(Sync.self)
    private var sync
    @State
    private var isShown = true

    var body: some View {
        Text("Library")
            .overlay { SessionAlertContainer().environment(messages) }
            .sheet(isPresented: $isShown) {
                IosNameSheet(
                    Text("Your name"),
                    action: Text("Save"),
                    // The profile's SQL check rejects a name starting with NUL.
                    current: "\0Name",
                    placeholder: Text("Name"),
                    onSave: save,
                    onFailure: { _ in }
                ) {
                    EmptyView()
                }
                .environment(messages)
            }
    }

    private func save(_ name: String) async throws {
        await write.wait()
        defer { write.returned = true }
        do {
            try await sync.renameProfile(name)
        }
        catch {
            write.failureLine = DisplayError(error)?.line
            throw error
        }
    }
}
