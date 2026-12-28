import AppKit
import ApplicationServices
import BaeKit
import FakeCore
import Testing

@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeSettingsTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// Spec, §6.2 *Choosing where, on macOS*: the folders that Dropbox and
/// OneDrive setup list in the setup sheet, and the sign-in before them.
extension CloudHomeSetupInteractionTests {
    @Test(
        "A folder list taller than the window scrolls, with the buttons in the sheet"
    )
    func aLongFolderListScrolls() async throws {
        try await Self.openDropboxFolders((1...40).map { "Folder \($0)" }) {
            settings,
            sheet in
            #expect(sheet.frame.height <= settings.window.frame.height - 36)
            let content = try #require(sheet.contentView)
            let scrolls = try SnapshotTestSupport.descendants(of: content)
                .compactMap { $0 as? NSScrollView }
                .contains { scroll in
                    let document = try #require(scroll.documentView)
                    return document.frame.height
                        > scroll.contentView.bounds.height
                }
            #expect(scrolls)
            // The tree gives each element's frame from the top of the window
            // the sheet hangs from.
            for name in ["Set up", "Cancel"] {
                let button = try settings.control(
                    name,
                    role: kAXButtonRole,
                    in: sheet
                )
                let top = settings.window.frame.maxY - button.y
                #expect(
                    top <= sheet.frame.maxY
                        && top - button.height >= sheet.frame.minY,
                    "\(name) is outside the sheet"
                )
            }
        }
    }

    @Test("A sign-in that runs as the sheet closes opens nothing")
    func aSignInThatAnswersAfterTheSheetClosedChangesNoView() async throws {
        try await Self.open { settings, sheet in
            let line = settings.app.line
            line.hold(call: "signIn")
            try await Self.choose(Self.dropboxSummary, settings, sheet)
            try settings.click(
                settings.control("Continue", role: kAXButtonRole, in: sheet),
                in: sheet
            )
            try await settings.settled("the sign-in to reach core") {
                line.waitingCalls.contains { $0.name == "signIn" }
            }
            try await settings.interact(.cloudHomeSetup(.cancelSignIn)) {
                try settings.click(
                    settings.control("Cancel", role: kAXButtonRole, in: sheet),
                    in: sheet
                )
            } check: {
                _ = try settings.control(
                    "Continue",
                    role: kAXButtonRole,
                    in: sheet
                )
                try Self.expectSelected(Self.dropboxSummary, settings, sheet)
            }
            try settings.click(
                settings.control("Cancel", role: kAXButtonRole, in: sheet),
                in: sheet
            )
            try await settings.settled("the sheet to close") {
                settings.window.attachedSheet == nil
            }

            // Cancel cancelled the sign-in's call, so no answer of it is left
            // to arrive.
            #expect(!line.handOnHeld(call: "signIn"))
            try await settings.settled()
            #expect(settings.window.attachedSheet == nil)
            #expect(settings.screen.calls("dropboxSharedFolders").isEmpty)
        }
    }

    @Test("Sign in… after a refused sign-in signs in again")
    func signInAfterARefusedSignInSignsInAgain() async throws {
        try await Self.open(
            prepare: { app in
                app.handle.fakeSync.sharedFolders = [Self.dropbox("Music")]
                app.handle.fakeSync.signInError.change {
                    $0 = BridgeError.Diagnostic(
                        category: .storage(failure: .providerUnavailable),
                        detail: ""
                    )
                }
            },
            { settings, sheet in
                try await Self.choose(Self.dropboxSummary, settings, sheet)
                try settings.click(
                    settings.control(
                        "Continue",
                        role: kAXButtonRole,
                        in: sheet
                    ),
                    in: sheet
                )
                try await settings.settled("Sign in… to show") {
                    try Self.find("Sign in…", kAXButtonRole, settings, sheet)
                        != nil
                }
                let music = try Self.find(
                    "Music",
                    kAXButtonRole,
                    settings,
                    sheet
                )
                #expect(music == nil)
                settings.app.handle.fakeSync.signInError.change { $0 = nil }
                let signIn = try settings.control(
                    "Sign in…",
                    role: kAXButtonRole,
                    in: sheet
                )
                try await settings.interact(
                    .cloudHomeSetup(.signInAgain),
                    calls: [
                        RecordedCall("signIn", "dropbox"),
                        RecordedCall("dropboxSharedFolders"),
                    ]
                ) {
                    try settings.click(signIn, in: sheet)
                } check: {
                    _ = try settings.control(
                        "Music",
                        role: kAXButtonRole,
                        in: sheet
                    )
                }
            }
        )
    }

    @Test("Look again reads the folders again")
    func lookAgainReadsTheFoldersAgain() async throws {
        try await Self.openDropboxFolders(["Music", "Photos"]) {
            settings,
            sheet in
            settings.app.handle.fakeSync.sharedFolders = [
                Self.dropbox("Records")
            ]
            let lookAgain = try settings.control(
                "Look again",
                role: kAXButtonRole,
                in: sheet
            )
            try await settings.interact(
                .cloudHomeSetup(.lookAgain),
                calls: [RecordedCall("dropboxSharedFolders")]
            ) {
                try settings.click(lookAgain, in: sheet)
            } check: {
                _ = try settings.control(
                    "Records",
                    role: kAXButtonRole,
                    in: sheet
                )
                let photos = try Self.find(
                    "Photos",
                    kAXButtonRole,
                    settings,
                    sheet
                )
                #expect(photos == nil)
            }
        }
    }

    @Test("Set up on a chosen folder connects it and shows the restore code")
    func setUpOnAChosenFolderConnectsIt() async throws {
        try await Self.openDropboxFolders(
            ["Music"],
            prepare: { app in
                app.handle.fakeSync.setupStep = BridgeStorageSetupProgress(
                    step: .checkingLocation,
                    key: "core.library.storage_setup_step.checking_location",
                    done: 0,
                    total: 1,
                    fraction: nil
                )
            },
            { settings, sheet in
                try settings.click(
                    settings.control("Music", role: kAXButtonRole, in: sheet),
                    in: sheet
                )
                try await settings.settled("Set up to turn on") {
                    try Self.find("Set up", kAXButtonRole, settings, sheet)?
                        .enabled == true
                }
                let setUp = try settings.control(
                    "Set up",
                    role: kAXButtonRole,
                    in: sheet
                )
                try await settings.interactHolding(
                    .cloudHomeSetup(.setUpFolder),
                    call: RecordedCall(
                        "setupOauthStorage",
                        "\(Self.dropbox("Music").location)"
                    ),
                    then: [RecordedCall("generateRestoreCode")]
                ) {
                    try settings.click(setUp, in: sheet)
                } whileHeld: {
                    try settings.expectText(
                        "Checking the folder Music…",
                        in: sheet
                    )
                } check: {
                    try settings.expectText("Restore code", in: sheet)
                    _ = try settings.control(
                        "Done",
                        role: kAXButtonRole,
                        in: sheet
                    )
                }
            }
        )
    }

    @Test("A setup that fails says only its own reason")
    func aSetupThatFailsReplacesThePickersReason() async throws {
        try await Self.openDropboxFolders(["Music", "Photos"]) {
            settings,
            sheet in
            Self.failSetups(with: .ownLocationRequired, settings)
            try await Self.chooseForSetUp("Music", settings, sheet)
            try settings.click(
                settings.control("Set up", role: kAXButtonRole, in: sheet),
                in: sheet
            )
            try await settings.settled("the folder to be refused") {
                try settings.says(Self.notEmpty, in: sheet)
            }

            Self.failSetups(with: .providerUnavailable, settings)
            try await Self.chooseForSetUp("Photos", settings, sheet)
            let setUp = try settings.control(
                "Set up",
                role: kAXButtonRole,
                in: sheet
            )
            try await settings.interact(
                .cloudHomeSetup(.setUpFolderThatFails),
                calls: [
                    RecordedCall(
                        "setupOauthStorage",
                        "\(Self.dropbox("Photos").location)"
                    )
                ]
            ) {
                try settings.click(setUp, in: sheet)
            } check: {
                _ = try settings.control(
                    "Details",
                    role: kAXButtonRole,
                    in: sheet
                )
                #expect(try !settings.says(Self.notEmpty, in: sheet))
            }

            try settings.click(
                settings.control(
                    "Look again",
                    role: kAXButtonRole,
                    in: sheet
                ),
                in: sheet
            )
            try await settings.settled("the failure to go") {
                try Self.find("Details", kAXButtonRole, settings, sheet) == nil
                    && Self.find("Music", kAXButtonRole, settings, sheet) != nil
            }
        }
    }

    @Test("A first list that fails shows the failure and no picker")
    func aFailedFirstReadShowsOnlyTheFailure() async throws {
        try await Self.open(
            prepare: { app in
                app.handle.fakeSync.sharedFoldersError.change {
                    $0 = Self.offline
                }
            },
            { settings, sheet in
                try await Self.choose(Self.dropboxSummary, settings, sheet)
                let next = try settings.control(
                    "Continue",
                    role: kAXButtonRole,
                    in: sheet
                )
                try await settings.interact(
                    .cloudHomeSetup(.continueToFailedList),
                    calls: [
                        RecordedCall("signIn", "dropbox"),
                        RecordedCall("dropboxSharedFolders"),
                    ]
                ) {
                    try settings.click(next, in: sheet)
                } check: {
                    _ = try settings.control(
                        "Sign in…",
                        role: kAXButtonRole,
                        in: sheet
                    )
                    _ = try settings.control(
                        "Details",
                        role: kAXButtonRole,
                        in: sheet
                    )
                    let words = try settings.screen.layerWords(in: sheet)
                    #expect(
                        !words.contains(
                            "Choose an empty shared folder for this library."
                        )
                    )
                }
            }
        )
    }

    @Test("A press on a row chooses its folder, its chevron opens it")
    func aPressChoosesAFolderAndItsChevronOpensIt() async throws {
        try await Self.openOneDrive(music: .success([])) { settings, sheet in
            let row = try settings.control(
                "Music",
                role: kAXButtonRole,
                in: sheet
            )
            try await settings.interact(.cloudHomeSetup(.chooseFolder)) {
                try settings.click(row, in: sheet)
            } check: {
                let chosen = try settings.control(
                    "Music",
                    role: kAXButtonRole,
                    in: sheet
                )
                #expect(chosen.selected == true)
                try settings.expectText("OneDrive", in: sheet)
            }

            try await settings.interact(
                .cloudHomeSetup(.openFolder),
                calls: [Self.listing(Self.oneDrive("Music"))]
            ) {
                try Self.pressChevron(of: "Music", settings, sheet)
            } check: {
                try settings.expectText("OneDrive › Music", in: sheet)
                try settings.expectText("No folders here yet", in: sheet)
            }

            let up = try settings.control(
                "Up",
                role: kAXButtonRole,
                in: sheet
            )
            try await settings.interact(
                .cloudHomeSetup(.goUp),
                calls: [Self.listing(Self.oneDrive("OneDrive"))]
            ) {
                try settings.click(up, in: sheet)
            } check: {
                try settings.expectText("OneDrive", in: sheet)
                _ = try settings.control(
                    "Music",
                    role: kAXButtonRole,
                    in: sheet
                )
            }
        }
    }

    @Test("A folder that can't be read leaves the list above and says why")
    func aFailedReadKeepsTheEarlierFolders() async throws {
        try await Self.openOneDrive(music: .failure(Self.offline)) {
            settings,
            sheet in
            try await settings.interact(
                .cloudHomeSetup(.openUnreadableFolder),
                calls: [Self.listing(Self.oneDrive("Music"))]
            ) {
                try Self.pressChevron(of: "Music", settings, sheet)
            } check: {
                try settings.expectText("OneDrive", in: sheet)
                _ = try settings.control(
                    "Music",
                    role: kAXButtonRole,
                    in: sheet
                )
                _ = try settings.control(
                    "Details",
                    role: kAXButtonRole,
                    in: sheet
                )
            }
        }
    }

    @Test("Escape in the new folder's name field closes the field")
    func escapeLeavesTheNameField() async throws {
        try await Self.openDropboxFolders(["Music"]) { settings, sheet in
            try settings.click(
                settings.control(
                    "New folder…",
                    role: kAXButtonRole,
                    in: sheet
                ),
                in: sheet
            )
            try await settings.settled("the name field to take the keys") {
                sheet.firstResponder is NSTextView
            }
            try await settings.interact(.cloudHomeSetup(.leaveNameField)) {
                try HostedInput.dispatch(.escape, in: sheet)
            } check: {
                #expect(settings.window.attachedSheet === sheet)
                let create = try Self.find(
                    "Create",
                    kAXButtonRole,
                    settings,
                    sheet
                )
                #expect(create == nil)
            }
        }
    }

    @Test("Two folders with one name are two rows")
    func twoFoldersWithOneNameAreTwoRows() async throws {
        let second = Self.dropbox("Music", namespace: "shared")
        try await Self.open(
            prepare: { app in
                app.handle.fakeSync.sharedFolders = [
                    Self.dropbox("Music"),
                    second,
                ]
            },
            { settings, sheet in
                try await Self.continueToDropbox(settings, sheet)
                let rows = try Self.rows(named: "Music", settings, sheet)
                try #require(rows.count == 2)
                try settings.click(rows[1], in: sheet)
                try await settings.settled("Set up to turn on") {
                    try Self.find("Set up", kAXButtonRole, settings, sheet)?
                        .enabled == true
                }
                let chosen = try Self.rows(named: "Music", settings, sheet)
                    .map { $0.selected == true }
                #expect(chosen == [false, true])
                try settings.click(
                    settings.control("Set up", role: kAXButtonRole, in: sheet),
                    in: sheet
                )
                try await settings.settled("the restore code to show") {
                    try Self.find("Done", kAXButtonRole, settings, sheet) != nil
                }
                #expect(
                    settings.screen.calls("setupOauthStorage")
                        == ["\(second.location)"]
                )
            }
        )
    }

    /// A Dropbox shared folder named `name`, whose namespace is `namespace`,
    /// the name itself unless given.
    static func dropbox(
        _ name: String,
        namespace: String? = nil
    ) -> BridgeStorageFolder {
        BridgeStorageFolder(
            name: name,
            location: .dropbox(
                location: .sharedFolder(namespaceId: namespace ?? name),
                accountLabel: nil,
                folderLabel: nil
            )
        )
    }

    /// The setup sheet on Dropbox's folders, over an account with the shared
    /// folders `names`.
    static func openDropboxFolders(
        _ names: [String],
        prepare: (FakeApp) -> Void = { _ in },
        _ body: (SettingsInteractionWindow, NSWindow) async throws -> Void
    ) async throws {
        try await open(
            prepare: { app in
                app.handle.fakeSync.sharedFolders = names.map {
                    dropbox($0)
                }
                prepare(app)
            },
            { settings, sheet in
                try await continueToDropbox(settings, sheet)
                try await body(settings, sheet)
            }
        )
    }

    /// Chooses Dropbox and continues, which signs in and lists its folders.
    static func continueToDropbox(
        _ settings: SettingsInteractionWindow,
        _ sheet: NSWindow
    ) async throws {
        try await continueToFolders(dropboxSummary, settings, sheet)
    }

    /// Continues to the folders of the provider whose line is `summary`.
    private static func continueToFolders(
        _ summary: String,
        _ settings: SettingsInteractionWindow,
        _ sheet: NSWindow
    ) async throws {
        try await choose(summary, settings, sheet)
        try settings.click(
            settings.control("Continue", role: kAXButtonRole, in: sheet),
            in: sheet
        )
        try await settings.settled("the folders to show") {
            try find("Look again", kAXButtonRole, settings, sheet) != nil
        }
    }

    /// Makes each setup from here on fail for `failure`.
    private static func failSetups(
        with failure: BridgeStorageFailure,
        _ settings: SettingsInteractionWindow
    ) {
        settings.app.handle.fakeSync.setupError.change {
            $0 = BridgeError.Diagnostic(
                category: .storage(failure: failure),
                detail: ""
            )
        }
    }

    /// Clicks the row of the folder `name` and waits for Set up to turn on.
    private static func chooseForSetUp(
        _ name: String,
        _ settings: SettingsInteractionWindow,
        _ sheet: NSWindow
    ) async throws {
        try settings.click(
            settings.control(name, role: kAXButtonRole, in: sheet),
            in: sheet
        )
        try await settings.settled("Set up to turn on") {
            try find("Set up", kAXButtonRole, settings, sheet)?.enabled == true
        }
    }

    private static let notEmpty =
        "This folder is not empty. Choose an empty folder, or make a new one."

    private static let offline = BridgeError.Diagnostic(
        category: .network,
        detail: "The drive did not answer"
    )

    private static func oneDrive(_ name: String) -> BridgeStorageFolder {
        BridgeStorageFolder(
            name: name,
            location: .oneDrive(
                driveId: "drive",
                folderId: name,
                accountLabel: nil,
                folderLabel: nil
            )
        )
    }

    /// The call that lists the folders inside `folder`.
    private static func listing(_ folder: BridgeStorageFolder) -> RecordedCall {
        RecordedCall("onedriveFolders", "\(folder.location)")
    }

    /// The setup sheet on the top of a OneDrive whose one folder, Music,
    /// lists as `music` answers.
    private static func openOneDrive(
        music: Result<[BridgeStorageFolder], BridgeError>,
        _ body: (SettingsInteractionWindow, NSWindow) async throws -> Void
    ) async throws {
        try await open(
            prepare: { app in
                let top = oneDrive("OneDrive")
                app.handle.fakeSync.oneDriveTop = top
                app.handle.fakeSync.oneDriveFolderLists = [
                    top.location: .success([oneDrive("Music")]),
                    oneDrive("Music").location: music,
                ]
            },
            { settings, sheet in
                try await continueToFolders(
                    "A folder in your OneDrive.",
                    settings,
                    sheet
                )
                try await body(settings, sheet)
            }
        )
    }

    /// The rows of the folders named `name`, in the list's order.
    private static func rows(
        named name: String,
        _ settings: SettingsInteractionWindow,
        _ sheet: NSWindow
    ) throws -> [AccessibilityTree.Node] {
        try settings.nodes(in: sheet)
            .filter { $0.role == kAXButtonRole && $0.controlName == name }
    }

    /// Clicks the chevron at the trailing end of the row of the folder
    /// `name`, which the accessibility tree offers as the row's action.
    private static func pressChevron(
        of name: String,
        _ settings: SettingsInteractionWindow,
        _ sheet: NSWindow
    ) throws {
        let row = try settings.control(name, role: kAXButtonRole, in: sheet)
        try HostedInput.click(
            row,
            in: sheet,
            xOffset: row.frame.width / 2 - 16
        )
    }
}
