import XCTest

/// Settings and its pages, opened on a library of the app's own. The staged
/// library has no cloud home, which every phone library has, so no test
/// opens the Library page, which reports such a library as a bug.
final class SettingsScreenTests: XCTestCase {
    override func setUp() {
        continueAfterFailure = false
    }

    @MainActor
    func testThePersonsMenuOpensSettings() throws {
        let app = try launchApp()
        let picture = app.buttons["Your menu"]
        XCTAssertTrue(picture.waitForExistence(timeout: 30))
        picture.tap()
        app.buttons["Settings"].tap()
        assertListsEveryPage(app)
    }

    @MainActor
    func testTheMoreMenuOpensSettings() throws {
        let app = try launchApp()
        app.buttons["More"].tap()
        app.buttons["Settings"].tap()
        assertListsEveryPage(app)
    }

    /// A Tone choice checks its row, and Back shows it as Tone's value and
    /// in Settings' Appearance line.
    @MainActor
    func testAToneChoiceShowsInAppearanceAndSettings() throws {
        let app = try openSettings()
        app.buttons.starting(with: "Appearance").tap()
        let tone = app.buttons.starting(with: "Tone, ")
        XCTAssertTrue(tone.waitForExistence(timeout: 30))
        let earlier = String(tone.label.dropFirst("Tone, ".count))
        let chosen = earlier == "Midnight" ? "Plum" : "Midnight"
        tone.tap()
        let choice = app.buttons[chosen]
        XCTAssertTrue(choice.waitForExistence(timeout: 30))
        choice.tap()
        XCTAssertTrue(choice.isSelected)

        app.buttons["Appearance"].tap()
        XCTAssertTrue(app.buttons["Tone, \(chosen)"].waitForExistence(timeout: 30))
        app.buttons["Settings"].tap()
        XCTAssertTrue(app.buttons.containing(" · \(chosen) · ").waitForExistence(timeout: 30))

        // The tone lasts on the simulator, so the test puts back the one it found.
        app.buttons.starting(with: "Appearance").tap()
        app.buttons.starting(with: "Tone, ").tap()
        app.buttons[earlier].tap()
    }

    /// Turning Pause between sides and discs off turns Resume automatically
    /// off, and Restore on launch, turned off, stays off after a relaunch.
    @MainActor
    func testPlaybackSwitchesTurnOffAndRestoreOnLaunchLasts() throws {
        var app = try openSettings()
        app.buttons.starting(with: "Playback").tap()
        let pause = app.switches["Pause between sides and discs"]
        XCTAssertTrue(pause.waitForExistence(timeout: 30))
        XCTAssertEqual(pause.value as? String, "1")
        let resume = app.buttons.starting(with: "Resume automatically")
        XCTAssertTrue(resume.isEnabled)
        pause.tap()
        wait(until: { !resume.isEnabled }, "Resume automatically turns off")

        let restore = app.switches["Restore on launch"]
        XCTAssertEqual(restore.value as? String, "1")
        restore.tap()
        wait(until: { restore.value as? String == "0" }, "Restore on launch turns off")
        app.terminate()

        app = try openSettings()
        app.buttons.starting(with: "Playback").tap()
        let restored = app.switches["Restore on launch"]
        XCTAssertTrue(restored.waitForExistence(timeout: 30))
        XCTAssertEqual(restored.value as? String, "0")
        // The choice lasts on the simulator, so the test turns it back on.
        restored.tap()
        wait(until: { restored.value as? String == "1" }, "Restore on launch turns back on")
    }

    /// Pins at once opens each count from 1 up to the limit, and a choice
    /// shows as the row's value.
    @MainActor
    func testPinsAtOnceShowsTheCountChosen() throws {
        let app = try openSettings()
        app.buttons.starting(with: "Transfers").tap()
        app.buttons.starting(with: "Pins at once").tap()
        XCTAssertTrue(app.buttons["1"].waitForExistence(timeout: 30))
        XCTAssertTrue(app.buttons["8"].exists)
        app.buttons["5"].tap()
        XCTAssertTrue(app.buttons["5"].isSelected)
        app.buttons["Transfers"].tap()
        XCTAssertTrue(app.buttons.starting(with: "Pins at once, 5").waitForExistence(timeout: 30))
    }

    /// Storage shows what this iPhone keeps and Clear cache, and Keep up to
    /// opens its five choices.
    @MainActor
    func testStorageOffersClearCacheAndKeepUpTo() throws {
        let app = try openSettings()
        app.buttons.starting(with: "Storage").tap()
        XCTAssertTrue(
            app.descendants(matching: .any).containing("on this iPhone")
                .waitForExistence(timeout: 30)
        )
        XCTAssertTrue(app.descendants(matching: .any).starting(with: "Clear cache").exists)
        app.buttons.starting(with: "Keep up to").tap()
        for choice in ["1 GB", "5 GB", "10 GB", "20 GB", "50 GB"] {
            XCTAssertTrue(app.buttons[choice].waitForExistence(timeout: 30), choice)
        }
    }

    @MainActor
    func testAboutShowsTheVersion() throws {
        let app = try openSettings()
        app.buttons.starting(with: "About").tap()
        XCTAssertTrue(
            app.descendants(matching: .any).starting(with: "Version").waitForExistence(timeout: 30)
        )
    }

    /// The app on its library, with Settings open from the More menu.
    @MainActor
    private func openSettings() throws -> XCUIApplication {
        let app = try launchApp()
        app.buttons["More"].tap()
        app.buttons["Settings"].tap()
        XCTAssertTrue(app.buttons.starting(with: "Appearance").waitForExistence(timeout: 30))
        return app
    }

    private func assertListsEveryPage(_ app: XCUIApplication) {
        for page in ["Appearance", "Library", "Playback", "Transfers", "Storage", "About"] {
            XCTAssertTrue(app.buttons.starting(with: page).waitForExistence(timeout: 30), page)
        }
    }
}
