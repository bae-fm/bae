import AppKit
import BaeKit
import BaeKitServices
import BaeKitViews
import FakeCore
import SwiftUI
import Testing

@testable import MacServices
@testable import ShotsHarness
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// Spec, §2.1 *Browsing* and *The person's menu*, §6.4 *The Activity
/// button*, and §9.1: the title bar's section tabs, the person's menu, the
/// Activity button and the main menu's commands whose result shows in the
/// main window.
@MainActor
@Suite("Title bar and menu interactions", .serialized)
struct TitleBarInteractionTests {
    @Test("A click on Import in the title bar shows Import")
    func importTabShowsImport() async throws {
        try await Self.open { _, run in
            let album = try Self.firstAlbum(run)
            let tab = try run.middle(of: "Import", as: .tab)
            try await run.checkBudget(.mainWindow(.showImportSection)) {
                try run.click(at: tab)
            }
            #expect(run.target.uiStore.activeSection == .importing)
            #expect(try !run.lists(album))
        }
    }

    @Test("A click on Library in the title bar shows the albums again")
    func libraryTabShowsTheAlbums() async throws {
        try await Self.open { _, run in
            let album = try Self.firstAlbum(run)
            try await run.showImport()
            let tab = try run.middle(of: "Library", as: .tab)
            try await run.checkBudget(.mainWindow(.showLibrarySection)) {
                try run.click(at: tab)
            }
            #expect(run.target.uiStore.activeSection == .library)
            #expect(try run.lists(album))
        }
    }

    @Test("Playlists in the person's menu opens the list of playlists")
    func playlistsInThePersonsMenuOpensTheList() async throws {
        try await Self.open { _, run in
            try await run.withKeyFocus {
                let avatar = try run.middle(of: "Your menu", as: .popUpButton)
                try await run.checkBudget(
                    .mainWindow(.openPlaylistsFromPersonMenu)
                ) {
                    try await run.choose("Playlists", fromMenuAt: avatar)
                }
                _ = try run.playlistRow("Night Drive")
            }
        }
    }

    @Test("Done on Add a device from the person's menu ends the pairing")
    func doneOnAddDeviceEndsThePairing() async throws {
        try await Self.open { app, run in
            try await run.withKeyFocus {
                let avatar = try run.middle(of: "Your menu", as: .popUpButton)
                try await run.choose("Add device…", fromMenuAt: avatar)
                let sheet = try await run.openSheet()
                try await run.settled("the pairing's code to show") {
                    try run.layerWords(in: sheet)
                        .contains("Scan or enter the code on the new device.")
                }
                let done = try run.listedControl(named: "Done", in: sheet)
                try await run.checkInteraction(
                    .mainWindow(.closeAddDeviceFromPersonMenu),
                    on: app.line,
                    call: RecordedCall("endAddDevice", "1"),
                    answer: {}
                ) {
                    try run.window.closeSheet { try run.press(done) }
                    try await run.settled("the sheet to close") {
                        run.window.attachedSheet == nil
                    }
                }
            }
        }
    }

    @Test("A click on the Activity button shows what moves in its panel")
    func activityButtonShowsTheTransfers() async throws {
        try await Self.open { app, run in
            app.handle.deliverSyncIndicator(
                BridgeSyncIndicator(
                    ring: .fills(line: .uploading),
                    held: false,
                    metadataWaiting: false,
                    failure: nil,
                    fullDisk: nil
                )
            )
            app.handle.deliverUploadingLine(
                BridgeUploadQueueActivity(
                    batch: BridgeTransferBatch(done: 1, total: 2),
                    wait: nil,
                    paused: false
                )
            )
            try await run.settled("the Activity button to show") {
                try run.element(named: "Activity", as: .button) != nil
            }
            try await run.withKeyFocus {
                let activity = try run.middle(of: "Activity", as: .button)
                try await run.checkBudget(.mainWindow(.openActivityPanel)) {
                    try run.click(at: activity)
                }
                _ = try await run.layerElement("Uploading")
                _ = try await run.layerControl(
                    named: "Open storage manager",
                    "Open storage manager"
                )
            }
        }
    }

    @Test("Toggle Queue in the View menu opens the queue beside the albums")
    func toggleQueueOpensTheQueue() async throws {
        try await Self.open { app, run in
            app.handle.deliverQueueStatus(.fake())
            try await run.settled()
            try await run.withKeyFocus {
                try await run.checkBudget(
                    .queueAndPlaylists(.toggleQueueFromViewMenu)
                ) {
                    try run.choose("Toggle Queue", in: "View")
                }
                let uiStore = run.target.uiStore
                #expect(uiStore.showSidePane)
                #expect(uiStore.sidePaneTab == .queue)
                #expect(try run.lists("Queue is empty"))
            }
        }
    }

    @Test("Full-Width Library in the View menu widens the albums")
    func fullWidthLibraryWidensTheAlbums() async throws {
        try await Self.open { app, run in
            try await run.withKeyFocus {
                let capped = try Self.firstRowSpan(run)
                try await run.checkInteraction(
                    .libraryGrid(.fullWidthFromViewMenu),
                    on: app.line,
                    call: RecordedCall("setLibraryFullWidth", "true")
                ) {
                    try run.choose("Full-Width Library", in: "View")
                }
                #expect(run.target.configStore.config.libraryFullWidth)
                try await run.settled("the albums to widen") {
                    let row = try Self.firstRowSpan(run)
                    return row.lowerBound < capped.lowerBound
                        && row.upperBound > capped.upperBound
                }
                let menu = try run.menu("View")
                menu.update()
                #expect(
                    menu.item(withTitle: "Full-Width Library")?.state == .on
                )
            }
        }
    }

    @Test("Artists in the View menu shows the artists")
    func artistsInTheViewMenuShowsThem() async throws {
        try await Self.open { _, run in
            let album = try Self.firstAlbum(run)
            try await run.withKeyFocus {
                try await run.checkBudget(.libraryGrid(.artistsFromViewMenu)) {
                    try run.choose("Artists", in: "View")
                }
                #expect(
                    run.target.uiStore.libraryBrowserMode == .artists
                )
                #expect(try !run.lists(album), "\(run.shownWords())")
            }
        }
    }

    @Test("Shuffle Library in the Playback menu plays the library shuffled")
    func shuffleLibraryPlaysShuffled() async throws {
        try await Self.open { app, run in
            try await run.withKeyFocus {
                try await run.checkInteraction(
                    .playback(.shuffleLibraryFromMenu),
                    on: app.line,
                    call: RecordedCall("playLibraryShuffled")
                ) {
                    try run.choose("Shuffle Library", in: "Playback")
                }
            }
        }
    }

    /// The title of the first album the grid draws.
    private static func firstAlbum(_ run: GridWindow) throws -> String {
        try #require(run.recording.cardRows().first?.first).title
    }

    /// From the left edge of the first card to the right edge of the last one
    /// in the grid's top row.
    private static func firstRowSpan(
        _ run: GridWindow
    ) throws -> ClosedRange<CGFloat> {
        let row = try #require(run.recording.cardRows().first)
        let first = try #require(row.first)
        let last = try #require(row.last)
        return first.frame.minX...last.frame.maxX
    }

    /// The main window over a fake core with a grid of albums and the
    /// household's playlists, of a library with a cloud home on S3, or with
    /// none.
    static func open(
        hasCloudHome: Bool = true,
        setupRuns: Bool = false,
        layoutDirection: LayoutDirection = .leftToRight,
        _ body: (FakeApp, GridWindow) async throws -> Void
    ) async throws {
        let albums = FakeAlbumPage.runLibrary()
        try await FakeApp.with(
            albums: albums,
            people: .runLibrary(albums: albums),
            cover: FakeAlbumPage.runCover,
            // A setup records the storage as it ends.
            recordedStorage: hasCloudHome && !setupRuns ? .fakeS3() : nil,
            config: .fake(),
            playlists: .household(),
            playAnswer: .fake(.stopped)
        ) { app in
            var status = BridgeSyncStatusSnapshot.fakeSynced()
            status.cloudHome =
                if !hasCloudHome { .absent }
                else if setupRuns { .settingUp }
                else { .recorded(location: .fakeS3) }
            status.setupRunning = setupRuns
            app.handle.deliverSyncStatus(status)
            try await GridWindow.open(
                .landscape,
                on: app,
                layoutDirection: layoutDirection
            ) { run in
                try await waitForThePersonsMenu(run)
                try await body(app, run)
            }
        }
    }

    private static func waitForThePersonsMenu(
        _ run: GridWindow
    ) async throws {
        try await run.settled("the person's menu to show") {
            try run.element(named: "Your menu", as: .popUpButton) != nil
        }
    }
}

/// The Activity panel's link to the Storage Manager.
extension TitleBarInteractionTests {
    @Test("Open storage manager in Activity opens its window")
    func openStorageManagerInActivityOpensItsWindow() async throws {
        try await FakeApp.with(handle: FakeAppHandle(albumRows: [])) { app in
            app.handle.deliverSyncStatus(.fakeSynced())
            let delegate = app.appDelegate()
            let storage = try CompanionWindow(
                modalWindows: app.modalWindows,
                size: CGSize(width: 1_100, height: 660)
            )
            delegate.storageManagerWindow = storage.controller
            defer { storage.window.close() }

            try await GridWindow.open(
                .landscape,
                hosting: .primaryWindow(delegate),
                on: app,
                minimumCardRows: 0
            ) { run in
                app.handle.deliverUploadingLine(
                    BridgeUploadQueueActivity(
                        batch: BridgeTransferBatch(done: 1, total: 2),
                        wait: nil,
                        paused: false
                    )
                )
                try await Self.startMovingBytes(on: app, run)
                try await run.withKeyFocus {
                    try run.click(
                        at: run.middle(of: "Activity", as: .button)
                    )
                    let link = try await run.layerControl(
                        named: "Open storage manager",
                        "Open storage manager"
                    )
                    #expect(!storage.window.isVisible)
                    try await run.checkBudget(
                        .mainWindow(.openStorageManagerFromActivity)
                    ) {
                        try run.press(link)
                        try await run.settled("the panel to close") {
                            run.popover == nil
                        }
                    }
                    #expect(storage.window.isVisible)
                }
            }
        }
    }
}

/// The person's menu: its lines and what each opens.
extension TitleBarInteractionTests {
    @Test("A member made an admin gets Invite someone… in their menu")
    func aMemberMadeAdminGetsInviteInTheirMenu() async throws {
        try await Self.open { app, run in
            try await Self.give(.member, on: app, run)
            try await run.withKeyFocus {
                let member = try await Self.menuTitles(run)
                #expect(member.contains("Add device…"), "\(member)")
                #expect(!member.contains("Invite someone…"), "\(member)")

                try await Self.give(.admin, on: app, run)
                let admin = try await Self.menuTitles(run)
                #expect(admin.contains("Invite someone…"), "\(admin)")
            }
        }
    }

    @Test("Invite someone… in the person's menu opens the invite")
    func inviteAsksTheWindowToInvite() async throws {
        try await Self.open { app, run in
            try await Self.give(.admin, on: app, run)
            try await Self.choose(
                "Invite someone…",
                in: run,
                counting: .mainWindow(.openInviteFromPersonMenu),
                opensSheetShowing: "Invite a person"
            )
        }
    }

    @Test("Invite someone… waits for the storage that a running setup records")
    func inviteWaitsForTheSetupsStorage() async throws {
        try await Self.open(setupRuns: true) { app, run in
            try await Self.give(.admin, on: app, run)
            try await run.withKeyFocus {
                try run.click(
                    at: run.middle(of: "Your menu", as: .popUpButton)
                )
                try await Wait.until("the menu to open") {
                    OpenMenu.lines() != nil
                }
                let invite = try #require(
                    OpenMenu.line("Invite someone…"),
                    "\(OpenMenu.titles())"
                )
                #expect(!invite.isAccessibilityEnabled())
                #expect(OpenMenu.line("Set up a cloud home…") == nil)
                try run.key(.escape)
                try await run.settled("the menu to close") {
                    OpenMenu.lines() == nil
                }
            }
        }
    }

    @Test("Set up a cloud home… in the person's menu opens the setup")
    func setUpACloudHomeAsksTheWindowForTheSetup() async throws {
        try await Self.open(hasCloudHome: false) { _, run in
            try await Self.choose(
                "Set up a cloud home…",
                in: run,
                counting: .cloudHomeSetup(.openCloudHomeSetupFromPersonMenu),
                opensSheetShowing: "Set up a cloud home"
            )
        }
    }

    @Test("Add device… with no cloud home says the cloud home comes first")
    func aLibraryWithNoCloudHomeAsksForOneFirst() async throws {
        try await Self.open(hasCloudHome: false) { app, run in
            try await Self.choose(
                "Add device…",
                in: run,
                counting: .cloudHomeSetup(.askForCloudHomeFromPersonMenu),
                opensSheetShowing:
                    "To add a device, set up a cloud home first. Your library and music stay on this Mac until you do."
            )
            #expect(!app.line.calls.all.contains { $0.name == "addDevice" })
        }
    }

    @Test("Cancel on the sheet that asks for a cloud home first closes it")
    func cancelClosesTheQuestion() async throws {
        try await Self.open(hasCloudHome: false) { app, run in
            try await Self.give(.admin, on: app, run)
            try await run.withKeyFocus {
                let sheet = try await Self.askForCloudHome(
                    "Invite someone…",
                    saying: "To invite someone, set up a cloud home first.",
                    in: run
                )
                let cancel = try run.listedControl(named: "Cancel", in: sheet)
                try await run.checkBudget(.cloudHomeSetup(.closeCloudHomeFirst))
                {
                    try run.window.closeSheet { try run.press(cancel) }
                }
                try await run.settled("the sheet to close") {
                    run.window.attachedSheet == nil
                }
            }
        }
    }

    @Test("Set up a cloud home… on that sheet opens the setup")
    func setUpACloudHomeOpensTheSetup() async throws {
        try await Self.open(hasCloudHome: false) { _, run in
            try await run.withKeyFocus {
                let question = try await Self.askForCloudHome(
                    "Add device…",
                    saying: "To add a device, set up a cloud home first.",
                    in: run
                )
                let setUp = try run.listedControl(
                    named: "Set up a cloud home…",
                    in: question
                )
                try await run.checkBudget(
                    .cloudHomeSetup(.openSetupFromCloudHomeFirst)
                ) {
                    try run.press(setUp)
                }
                // The sheet's window stays, and shows the setup in place of
                // the question.
                let setup = try #require(run.window.attachedSheet)
                #expect(
                    try run.alertWords(in: setup)
                        .contains("Set up a cloud home")
                )
                let cancel = try run.listedControl(named: "Cancel", in: setup)
                try run.window.closeSheet { try run.press(cancel) }
                try await run.settled("the sheet to close") {
                    run.window.attachedSheet == nil
                }
            }
        }
    }

    @Test("Settings… in the person's menu opens Settings")
    func settingsAsksTheWindowForItsSettings() async throws {
        try await FakeApp.with(handle: FakeAppHandle(albumRows: [])) { app in
            app.handle.deliverSyncStatus(.fakeSynced())
            let delegate = app.appDelegate()
            let settings = try CompanionWindow(
                modalWindows: app.modalWindows,
                size: CGSize(width: 690, height: 600)
            )
            let window = settings.window
            delegate.settingsWindow = settings.controller
            defer { window.close() }

            try await GridWindow.open(
                .landscape,
                hosting: .primaryWindow(delegate),
                on: app,
                minimumCardRows: 0
            ) { run in
                try await Self.waitForThePersonsMenu(run)
                try await run.withKeyFocus {
                    let avatar = try run.middle(
                        of: "Your menu",
                        as: .popUpButton
                    )
                    #expect(!window.isVisible)
                    try await run.checkBudget(
                        .mainWindow(.openSettingsFromPersonMenu)
                    ) {
                        try await run.choose("Settings…", fromMenuAt: avatar)
                    }
                    #expect(window.isVisible)
                }
            }
        }
    }

    /// Gives the library one person, this device's, with `role`, as core
    /// tells the reads of the people and of the members.
    private static func give(
        _ role: BridgeMemberRole,
        on app: FakeApp,
        _ run: GridWindow
    ) async throws {
        var people = BridgeMembersView.fakeAlone(
            BridgeMemberRef(
                member: "member-1",
                name: "Ines Hart",
                initials: "IH",
                avatarVersion: nil
            )
        )
        people.own?.membership.role = role
        let own = try #require(people.own)
        app.handle.fakeSettings.owePeople(people)
        app.handle.fakeSettings.deliverMembership(
            BridgeMembership(
                members: [own.membership],
                selfIsAdmin: role == .admin
            )
        )
        try await run.settled("the person's new role")
    }

    /// The titles of the person's menu, which it opens and closes again. The
    /// case runs it in a key focus scope.
    private static func menuTitles(_ run: GridWindow) async throws
        -> [String]
    {
        try run.click(at: run.middle(of: "Your menu", as: .popUpButton))
        try await Wait.until("the menu to open") { OpenMenu.lines() != nil }
        let titles = OpenMenu.titles()
        try run.key(.escape)
        try await run.settled("the menu to close") { OpenMenu.lines() == nil }
        return titles
    }

    /// Chooses `line` in the person's menu of a library with no cloud home,
    /// and returns the sheet once it says `words`. The case runs it in a key
    /// focus scope.
    private static func askForCloudHome(
        _ line: String,
        saying words: String,
        in run: GridWindow
    ) async throws -> NSWindow {
        let avatar = try run.middle(of: "Your menu", as: .popUpButton)
        try await run.choose(line, fromMenuAt: avatar)
        let sheet = try await run.openSheet()
        try await run.settled("the sheet to ask for a cloud home") {
            try run.alertWords(in: sheet).contains { $0.hasPrefix(words) }
        }
        return sheet
    }

    /// Chooses `line` in the person's menu, checks that the sheet it opens
    /// shows `words`, and cancels the sheet.
    private static func choose(
        _ line: String,
        in run: GridWindow,
        counting interaction: baeWorkBudgets.Interaction,
        opensSheetShowing words: String
    ) async throws {
        try await run.withKeyFocus {
            let avatar = try run.middle(of: "Your menu", as: .popUpButton)
            try await run.checkBudget(interaction) {
                try await run.choose(line, fromMenuAt: avatar)
                _ = try await run.openSheet()
            }
            let sheet = try await run.openSheet()
            try await run.settled("the sheet to show \(words)") {
                try run.alertWords(in: sheet).contains(words)
            }
            let cancel = try run.listedControl(named: "Cancel", in: sheet)
            try run.window.closeSheet { try run.press(cancel) }
            try await run.settled("the sheet to close") {
                run.window.attachedSheet == nil
            }
        }
    }
}

/// The bar itself: its keys, what it draws again, the order of its parts and
/// its empty part.
extension TitleBarInteractionTests {
    @Test("Escape in the search field takes the keys out of it")
    func escapeTakesTheFocusOutOfTheField() async throws {
        try await Self.open { _, run in
            try await run.withKeyFocus {
                try await run.focusSearchField()
                try await run.checkBudget(.mainWindow(.leaveSearchField)) {
                    try run.key(.escape)
                }
                #expect(!run.isEditingText)
            }
        }
    }

    @Test("A sync that starts or pauses redraws the Activity button alone")
    func aChangeOfActivityRendersTheButtonAlone() async throws {
        try await Self.open { app, run in
            for (moving, held) in [(true, false), (false, true)] {
                let button = try run.viewWork.bodies(of: "MacActivityButton")
                let tabs = try run.viewWork.bodies(of: "MacSectionTabs")
                let avatar = try run.viewWork.bodies(of: "MacAvatarButton")

                app.handle.deliverSyncIndicator(
                    BridgeSyncIndicator(
                        ring: moving ? .turns : nil,
                        held: held,
                        metadataWaiting: false,
                        failure: nil,
                        fullDisk: nil
                    )
                )
                try await run.settled("the sync's new activity") {
                    let shown = app.service.syncActivityStoreForTesting
                        .indicator
                    return (shown?.ring != nil) == moving && shown?.held == held
                }

                #expect(
                    try run.viewWork.bodies(of: "MacActivityButton")
                        == button + 1
                )
                #expect(
                    try run.viewWork.bodies(of: "MacSectionTabs") == tabs
                )
                #expect(
                    try run.viewWork.bodies(of: "MacAvatarButton") == avatar
                )
            }
        }
    }

    @Test("A new role leaves the Activity button as drawn")
    func aChangeOfThePersonsRoleLeavesTheActivityButtonAsDrawn()
        async throws
    {
        try await Self.open { app, run in
            try await Self.give(.member, on: app, run)
            try await Self.startMovingBytes(on: app, run)
            let button = try run.viewWork.bodies(of: "MacActivityButton")
            let avatar = try run.viewWork.bodies(of: "MacAvatarButton")

            try await Self.give(.admin, on: app, run)

            // The person's button, which reads the people, shows that the
            // window drew.
            #expect(try run.viewWork.bodies(of: "MacAvatarButton") > avatar)
            #expect(
                try run.viewWork.bodies(of: "MacActivityButton") == button
            )
        }
    }

    @Test("A screen reader reads the bar from the tabs to the person's menu")
    func aScreenReaderReadsTheBarFromTheTabsToClose() async throws {
        try await Self.open { app, run in
            try await Self.startMovingBytes(on: app, run)
            let roles: Set = [
                HarnessWindow.Role.tab, .textField, .button, .popUpButton,
            ]
            let controls = try run.nodes()
                .filter { node in
                    run.frame(of: node).maxY <= MacTitleBar.height
                        && roles.contains { $0.rawValue == node.role }
                }
                .flatMap { $0.names }

            #expect(
                controls == [
                    "Library", "Import", "Search", "Activity", "Your menu",
                ]
            )
        }
    }

    @Test("The title bar's parts stand from the left in English")
    func theTitleBarRunsFromTheLeftInEnglish() async throws {
        try await Self.expectThePartsInOrder(.leftToRight)
    }

    @Test("The title bar's parts stand from the right in Hebrew")
    func theTitleBarMirrorsInHebrew() async throws {
        try await Self.expectThePartsInOrder(.rightToLeft)
    }

    @Test("From right to left, a double click beside the field zooms")
    func theRoomBesideTheSearchFieldDragsTheWindowInHebrew() async throws {
        try await Self.open(layoutDirection: .rightToLeft) { _, run in
            let tabs = try Self.tabsFrame(run)
            let field = try Self.frame(of: "Search", as: .textField, run)
            // From right to left the field is left of the tabs.
            let room = CGPoint(
                x: (field.maxX + tabs.minX) / 2,
                y: field.midY
            )
            try await run.withKeyFocus {
                let before = run.window.frame
                try await run.checkBudget(.mainWindow(.zoomFromTitleBar)) {
                    try run.take(.leftMouseDown, at: room, count: 2)
                    try run.take(.leftMouseUp, at: room, count: 2)
                }
                #expect(run.window.frame != before)
            }
        }
    }

    /// Checks that the bar, while bytes move, has its tabs, search field,
    /// Activity button and person's menu in order from the side where the
    /// language starts.
    private static func expectThePartsInOrder(
        _ direction: LayoutDirection
    ) async throws {
        try await open(layoutDirection: direction) { app, run in
            try await startMovingBytes(on: app, run)
            let width = run.window.frame.width
            // How far a part starts and ends from the side where the
            // language starts.
            func fromStart(_ part: CGRect) -> ClosedRange<CGFloat> {
                direction == .leftToRight
                    ? part.minX...part.maxX
                    : (width - part.maxX)...(width - part.minX)
            }
            let tabs = try tabsFrame(run)
            let field = try frame(of: "Search", as: .textField, run)
            let activity = fromStart(
                try frame(of: "Activity", as: .button, run)
            )
            let menu = fromStart(
                try frame(of: "Your menu", as: .popUpButton, run)
            )
            let parts = [fromStart(tabs), fromStart(field), activity, menu]

            #expect(
                zip(parts, parts.dropFirst())
                    .allSatisfy {
                        $0.upperBound <= $1.lowerBound
                    },
                "\(parts)"
            )
            // The tabs' edges are rounded to whole pixels.
            #expect(abs(tabs.midX - width / 2) <= 0.5)
            #expect(menu.lowerBound - activity.upperBound == ThemeSpace.group)
        }
    }

    private static func frame(
        of name: String,
        as role: HarnessWindow.Role,
        _ run: GridWindow
    ) throws -> CGRect {
        run.frame(of: try run.control(name, as: role))
    }

    private static func tabsFrame(_ run: GridWindow) throws -> CGRect {
        try frame(of: "Library", as: .tab, run)
            .union(frame(of: "Import", as: .tab, run))
    }

    static func startMovingBytes(
        on app: FakeApp,
        _ run: GridWindow
    ) async throws {
        app.handle.deliverSyncIndicator(
            BridgeSyncIndicator(
                ring: .fills(line: .uploading),
                held: false,
                metadataWaiting: false,
                failure: nil,
                fullDisk: nil
            )
        )
        try await run.settled("the Activity button to show") {
            try run.element(named: "Activity", as: .button) != nil
        }
    }
}
