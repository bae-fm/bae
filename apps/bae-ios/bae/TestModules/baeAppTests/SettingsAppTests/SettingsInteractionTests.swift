import BaeKit
import BaeKitStore
import FakeCore
import XCTest

@testable import IosComponents
@testable import IosServices
@testable import baeAppTestSupport

/// Settings and its pages, over a fake core that gives the library the
/// storage, name and ratings the pages show. Each test performs one
/// interaction as the person does, waits until the app has settled, reads the
/// budget check before it reads the window's accessibility tree, then checks
/// what the screen shows and which call the screen made.
///
/// Spec, §9.5 Settings, Appendix C; §11.6: each view's work in an
/// interaction stays within its budget.
@MainActor
final class SettingsInteractionTests: HostedTestCase {
    func testChoosingSettingsInTheMoreMenuOpensTheListOfPages() async throws {
        let settings = try await SettingsFixture.open(for: self, page: nil, open: false)
        try await checkSettings(settings, from: "More")
        let screen = settings.screen
        XCTAssertNotNil(screen.find(.button(containing: "on this iPhone")))
    }

    func testThePersonsMenuOpensSettings() async throws {
        let person = BridgeMemberRef(
            member: "member-1",
            name: "Lena Torvell",
            initials: "LT",
            avatarVersion: nil
        )
        let settings = try await SettingsFixture.open(
            for: self,
            page: nil,
            open: false,
            people: .fakeAlone(person)
        )
        try await checkSettings(settings, from: "Your menu")
    }

    private func checkSettings(_ settings: SettingsFixture, from menu: String) async throws {
        let screen = settings.screen
        let start = settings.library.line.calls.all.count
        let over = try await screen.performing(
            .openSettingsFromMenu,
            settling: "Settings to open from \(menu)"
        ) {
            try await screen.tap(.button(menu))
            try await screen.tap(.button("Settings"))
        }
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"))
        XCTAssertEqual(Array(settings.library.line.calls.all.dropFirst(start)), [])
        for page in ["Appearance", "Library", "Playback", "Transfers", "Storage", "About"] {
            _ = try XCTUnwrap(screen.find(.button(starting: page)))
        }
    }

    func testTappingAboutShowsTheVersion() async throws {
        let settings = try await SettingsFixture.open(for: self, page: nil)
        let screen = settings.screen
        let about = try await screen.element(.button(starting: "About"))
        let over = try await screen.performing(
            .openAbout,
            settling: "About to show the version",
            until: {
                screen.find(.any(starting: "Version")) != nil
                    && screen.find(.button("Settings")) != nil
            }
        ) {
            try await screen.activate(about)
        }
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"))
        _ = try XCTUnwrap(screen.find(.any(starting: bridgeDiscogsApiNotice())))
    }

    func testTappingToneOpensItsChoicesAndAChoiceChecksIt() async throws {
        let settings = try await SettingsFixture.open(for: self, page: "Appearance")
        let screen = settings.screen
        let tone = try await screen.element(.button(starting: "Tone, "))
        let chosen = "Midnight"
        XCTAssertFalse(tone.label.hasSuffix(chosen), "the screen's own store starts empty")
        let over = try await screen.performing(
            .chooseTone,
            settling: "\(chosen) to be checked",
            until: { screen.find(.button(chosen))?.isSelected == true }
        ) {
            try await screen.activate(tone)
            try await screen.tap(.button(chosen))
        }
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"))
        try await screen.settledTap(.button("Appearance"))
        XCTAssertNotNil(screen.find(.button("Tone, \(chosen)")))
        try await screen.settledTap(.button("Settings"))
        XCTAssertNotNil(screen.find(.button(containing: " · \(chosen) · ")))
    }

    func testTappingLibraryShowsItsNameAndSyncAndRatings() async throws {
        let settings = try await SettingsFixture.open(for: self, page: nil, storage: true)
        let screen = settings.screen
        let library = try await screen.element(.button(starting: "Library"))
        let over = try await screen.performing(
            .openLibraryPage,
            settling: "the Library page to show its rows",
            until: {
                screen.find(.button(starting: "Sync")) != nil
                    && screen.find(.button(starting: "Name")) != nil
            }
        ) {
            try await screen.activate(library)
        }
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"))
        _ = try await screen.element(.button(starting: "Name, \(SettingsFixture.libraryName)"))
        _ = try await screen.element(.button(starting: "Albums"))
        _ = try await screen.element(.button(starting: "Tracks"))
    }

    func testTappingNameOpensTheRenameSheetForAnAdmin() async throws {
        let settings = try await SettingsFixture.open(for: self, page: "Library", storage: true)
        let screen = settings.screen
        let name = try await screen.element(.button(starting: "Name"))
        let over = try await screen.performing(
            .openRenameLibrary,
            settling: "the Rename library sheet to show",
            until: { screen.find(.text("Rename library")) != nil }
        ) {
            try await screen.activate(name)
        }
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"))
        _ = try await screen.element(.button("Rename"))
        let field = try await screen.element(.field("New name"))
        XCTAssertEqual(field.value, SettingsFixture.libraryName)
        XCTAssertFalse(settings.library.line.calls.all.contains { $0.name == "renameLibrary" })
    }

    func testTurningPauseBetweenSidesOffTurnsResumeAutomaticallyOff() async throws {
        let settings = try await SettingsFixture.open(
            for: self,
            page: "Playback",
            config: .fake(pauseBetweenSides: true)
        )
        let screen = settings.screen
        let pause = HostedQuery.toggle("Pause between sides and discs")
        let resume = HostedQuery.button(starting: "Resume automatically")
        let pauseShown = try await screen.element(pause)
        XCTAssertEqual(pauseShown.value, "1")
        let over = try await screen.performing(
            .turnOffPauseBetweenSides,
            settling: "Resume automatically to turn off",
            until: { screen.find(resume)?.isEnabled == false }
        ) {
            try await screen.tap(pause)
        }
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"))
        XCTAssertTrue(
            settings.calls.contains("setPauseBetweenSides(false)"),
            "\(settings.calls)"
        )
    }

    func testTurningRestoreOnLaunchOffIsLastingForTheNextLaunch() async throws {
        let settings = try await SettingsFixture.open(for: self, page: "Playback")
        let screen = settings.screen
        let restore = HostedQuery.toggle("Restore on launch")
        let shown = try await screen.element(restore)
        XCTAssertEqual(shown.value, "1")
        let over = try await screen.performing(
            .turnOffRestoreOnLaunch,
            settling: "Restore on launch to turn off",
            until: { screen.find(restore)?.value == "0" }
        ) {
            try await screen.tap(restore)
        }
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"))
        XCTAssertEqual(
            screen.defaults?.object(forKey: RestorePlayback.key) as? Bool,
            false,
            "the next launch restores no playback"
        )
    }

    func testChoosingPerTrackLoudnessChecksItAndSetsLoudness() async throws {
        let settings = try await SettingsFixture.open(for: self, page: "Playback")
        let screen = settings.screen
        let perTrack = try await screen.element(.button("Per track"))
        let over = try await screen.performing(
            .chooseLoudness,
            settling: "Per track to be checked",
            until: { screen.find(.button("Per track"))?.isSelected == true }
        ) {
            try await screen.activate(perTrack)
        }
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"))
        XCTAssertTrue(settings.calls.contains("setLoudness(track)"), "\(settings.calls)")
    }

    func testTurningOnPlayOnOtherDevicesSearchesForReceivers() async throws {
        let settings = try await SettingsFixture.open(for: self, page: "Playback")
        let screen = settings.screen
        let playOn = HostedQuery.toggle("Play on other devices")
        _ = try await screen.element(playOn)
        let over = try await screen.performing(
            .turnOnPlayOnOtherDevices,
            settling: "the receivers to list",
            until: { screen.find(.any(starting: "Convert to")) != nil }
        ) {
            try await screen.tap(playOn)
        }
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"))
        XCTAssertTrue(settings.calls.contains("setCastEnabled(true)"), "\(settings.calls)")
    }

    func testTurningPlayOnOtherDevicesOffWhileAReceiverPlaysAsksFirst() async throws {
        let livingRoom = BridgeCastReceiver(
            id: "living-room",
            name: "Living Room",
            kind: .cast,
            model: nil,
            address: "192.168.1.42",
            takesVolume: true
        )
        let settings = try await SettingsFixture.open(
            for: self,
            page: "Playback",
            config: .fake(castEnabled: true),
            castReceivers: [BridgeListedCastReceiver(receiver: livingRoom, isCasting: true)]
        )
        let screen = settings.screen
        let playOn = HostedQuery.toggle("Play on other devices")
        _ = try await screen.element(playOn)
        let over = try await screen.performing(
            .turnOffPlayOnOtherDevicesWhilePlaying,
            settling: "Play on other devices to turn off",
            until: { screen.find(playOn)?.value == "0" }
        ) {
            try await screen.tap(playOn)
            try await screen.untilSettled("the page to ask before stopping Living Room") {
                screen.find(.text("Stop playing on Living Room?")) != nil
            }
            XCTAssertFalse(settings.calls.contains("setCastEnabled(false)"), "\(settings.calls)")
            try await screen.tap(.button("Turn off"))
        }
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"))
        XCTAssertTrue(settings.calls.contains("setCastEnabled(false)"), "\(settings.calls)")
    }

    func testTurningPinOverWiFiOnSetsItAndTheSwitchReadsOn() async throws {
        let settings = try await SettingsFixture.open(for: self, page: "Transfers")
        let screen = settings.screen
        let wifi = HostedQuery.toggle("Pin over Wi-Fi only")
        _ = try await screen.element(wifi)
        let over = try await screen.performing(
            .turnOnPinOverWiFi,
            settling: "the switch to read on",
            until: { screen.find(wifi)?.value == "1" }
        ) {
            try await screen.tap(wifi)
        }
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"))
        XCTAssertTrue(settings.calls.contains("setUnmeteredOnly(true)"), "\(settings.calls)")
    }

    func testChoosingFivePinsAtOnceShowsFiveAsTheRowsValue() async throws {
        let settings = try await SettingsFixture.open(for: self, page: "Transfers")
        let screen = settings.screen
        let row = try await screen.element(.button(starting: "Pins at once"))
        let over = try await screen.performing(
            .choosePinsAtOnceInSettings,
            settling: "5 to be checked",
            until: { screen.find(.button("5"))?.isSelected == true }
        ) {
            try await screen.activate(row)
            try await screen.tap(.button("5"))
        }
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"))
        XCTAssertNotNil(screen.find(.button("8")))
        XCTAssertTrue(settings.calls.contains("setMaxConcurrentDownloads(5)"), "\(settings.calls)")
        try await screen.settledTap(.button("Transfers"))
        XCTAssertNotNil(screen.find(.button(starting: "Pins at once, 5")))
    }
}

extension SettingsInteractionTests {
    func testChoosingTenGigabytesForKeepUpToChecksItAndSetsTheLimit() async throws {
        let settings = try await SettingsFixture.open(for: self, page: "Storage")
        let screen = settings.screen
        XCTAssertNotNil(screen.find(.any(containing: "on this iPhone")))
        XCTAssertNotNil(screen.find(.any(starting: "Clear cache")))
        let keep = try await screen.element(.button(starting: "Keep up to"))
        let over = try await screen.performing(
            .storage(.chooseKeepUpTo),
            settling: "the call to reach the core",
            until: { settings.calls.contains("setCacheLimit(gb10)") }
        ) {
            try await screen.activate(keep)
            try await screen.untilSettled("the cache limits to show")
            for choice in ["1 GB", "5 GB", "10 GB", "20 GB", "50 GB"] {
                XCTAssertNotNil(screen.find(.button(choice)))
            }
            try await screen.tap(.button("10 GB"))
        }
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"))
        XCTAssertTrue(settings.calls.contains("setCacheLimit(gb10)"), "\(settings.calls)")
    }

    func testTappingClearCacheClearsTheCache() async throws {
        let settings = try await SettingsFixture.open(for: self, page: "Storage")
        let screen = settings.screen
        let clear = try await screen.element(.button(starting: "Clear cache"))
        let over = try await screen.performing(
            .storage(.clearCache),
            settling: "the call to reach the core",
            until: { settings.calls.contains("clearCache") }
        ) {
            try await screen.activate(clear)
        }
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"))
    }

    func testDeletingTheDataFromBeforeAResetKeepsItsRowOffUntilItEnds() async throws {
        let settings = try await SettingsFixture.open(for: self, page: "Storage")
        let screen = settings.screen
        let fake = settings.library.handle.fakeSettings
        var storage = BridgeDeviceStorage.fakeUsual()
        storage.beforeReset = 540_000_000
        fake.setDeviceStorage(storage)
        let row = HostedQuery.button(starting: "Delete this data")
        try await screen.untilSettled("the old data's row to show") {
            screen.find(row) != nil
        }
        try await screen.scrollToEnd()
        try await screen.settledTap(row)
        let line = settings.library.line
        let deletion = "deleteDataFromBeforeReset"
        line.hold(call: deletion)
        let over = try await screen.performing(
            .storage(.confirmDeleteBeforeReset),
            settling: "the row to turn off",
            until: { screen.find(row)?.isEnabled == false }
        ) {
            try await screen.tap(.button("Delete"))
            try await screen.untilSettled("the deletion to be asked for") {
                !settings.library.calls(startingWith: deletion).isEmpty
            }
            // The measurement stops counting the old data as its deletion
            // starts.
            fake.setDeviceStorage(.fakeUsual())
        }
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"))
        let running = try await screen.element(row)
        XCTAssertTrue(running.label.contains("540 MB · nothing uses it"), running.label)
        XCTAssertNotNil(screen.find(.any(containing: "Loading")))
        XCTAssertTrue(line.handOnHeld(call: deletion))
        try await screen.untilSettled("the row to go") {
            screen.find(row) == nil
        }
        XCTAssertEqual(settings.library.calls(startingWith: deletion).count, 1)
    }
}

/// A library over the fake core with Settings open, on `page` when given.
@MainActor
struct SettingsFixture {
    static let libraryName = "Fake Library"

    let library: FakeLibrary
    let screen: HostedScreen

    var calls: PlayerFixture.Calls {
        PlayerFixture.Calls(all: library.line.calls.all.map(\.description))
    }

    static func open(
        for test: HostedTestCase,
        page: String?,
        storage: Bool = false,
        open: Bool = true,
        config: BridgeConfig = .fake(),
        people: BridgeMembersView? = nil,
        castReceivers: [BridgeListedCastReceiver]? = nil
    ) async throws -> SettingsFixture {
        let library = FakeLibrary(
            people: people,
            recordedStorage: storage ? .fakeS3() : nil,
            restoreCode: .fake,
            config: config,
            castReceivers: castReceivers
        )
        let settings = library.handle.fakeSettings
        settings.libraryName = libraryName
        settings.deviceStorage = .fakeUsual()
        settings.ratingSystems = .fake(canChange: true)
        library.handle.fakeSync.unmeteredOnly = false
        let screen = try await HostedScreen.fakeLibrary(
            library,
            showing: "Twelve Discs, Wilder Fenn",
            for: test
        )
        settings.deliverMembership(BridgeMembership(members: [], selfIsAdmin: true))
        if open {
            try await screen.tap(.button("More"))
            try await screen.tap(.button("Settings"))
            try await screen.untilSettled("Settings to list its pages") {
                screen.find(.button(starting: "Appearance")) != nil
            }
            if let page {
                try await screen.tap(.button(starting: page))
                try await screen.untilSettled("the \(page) page to show") {
                    screen.find(.button("Settings")) != nil
                }
            }
        }
        return SettingsFixture(library: library, screen: screen)
    }
}

extension SettingsInteractionTests {
    /// Spec, §9.5: the app disables the choices while it saves a new rating
    /// system, also on a choices screen the person opens again and during a
    /// Retry.
    func testChoosingStarsForTracksChecksItAndSetsTheRatingSystem() async throws {
        let settings = try await SettingsFixture.open(for: self, page: "Library", storage: true)
        let screen = settings.screen
        let tracks = try await screen.element(.button(starting: "Tracks"))
        let over = try await screen.performing(
            .chooseTrackRatings,
            settling: "Stars to be checked",
            until: { screen.find(.button("Stars"))?.isSelected == true }
        ) {
            try await screen.activate(tracks)
            try await screen.untilSettled("the Tracks choices to show")
            let heart = try XCTUnwrap(screen.find(.button("Heart")))
            XCTAssertTrue(heart.isSelected)
            let stars = try XCTUnwrap(screen.find(.button("Stars")))
            try await screen.activate(stars)
        }
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"))
        XCTAssertTrue(
            settings.calls.contains("setRatingSystem(tracks, stars)"),
            "\(settings.calls)"
        )

        let line = settings.library.line
        let save = "setRatingSystem"
        let heart = HostedQuery.button("Heart")
        line.hold(call: save)
        try await screen.settledTap(heart)
        try await screen.settledTap(.button("Library"))
        try await screen.settledTap(.button(starting: "Tracks"))
        let reopened = try await screen.element(heart)
        XCTAssertFalse(reopened.isEnabled)
        let library = settings.library
        library.handle.fakeSettings.ratingSaveFailure = .Diagnostic(
            category: .databaseBusy,
            detail: "The rating system cannot be saved."
        )
        XCTAssertTrue(line.handOnHeld(call: save))
        let retry = HostedQuery.button("Retry")
        try await screen.untilSettled("the failed save to offer Retry") {
            screen.find(retry) != nil
        }
        library.handle.fakeSettings.ratingSaveFailure = nil
        try await screen.settledTap(retry)
        XCTAssertEqual(library.calls(startingWith: save).count, 3)
        let retrying = try await screen.element(heart)
        XCTAssertFalse(retrying.isEnabled)
        XCTAssertTrue(line.handOnHeld(call: save))
        try await screen.untilSettled("the choices to turn on") {
            screen.find(heart)?.isEnabled == true
        }
    }
}
