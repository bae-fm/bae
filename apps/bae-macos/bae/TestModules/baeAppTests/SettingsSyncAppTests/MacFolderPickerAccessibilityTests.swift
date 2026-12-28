@testable import BaeKitServices

#if BAE_OAUTH_PROVIDERS
    import AppKit
    import ApplicationServices
    import BaeKit
    import SwiftUI
    import Testing

    @testable import SettingsWindow
    @testable import ShotsHarness
    @testable import bae
    @testable import baeTestSupport

    @MainActor
    @Suite("Folder picker accessibility")
    struct MacFolderPickerAccessibilityTests {
        @Test(
            "VoiceOver reads the Dropbox folder picker heading before the rows"
        )
        func readsHeadingBeforeFolderRows() async throws {
            let (browser, listing) = dropboxBrowser()
            try await SnapshotTestSupport.withHostedWindow(
                MacFolderPicker(browser: browser, listing: listing),
                size: NSSize(width: 460, height: 180)
            ) { window, host in
                try await SnapshotTestSupport.settle(host)
                let tree = try AccessibilityTree.read(
                    of: window,
                    subject: "the Dropbox folder picker"
                )
                let words = tree.nodes.compactMap { node -> String? in
                    node.role == kAXButtonRole
                        ? node.controlName.map { "button \($0)" }
                        : node.textWords
                }
                #expect(
                    words == [
                        String(localized: browser.provider.words.heading),
                        "button Music",
                    ]
                )
            }
        }

        @Test("VoiceOver reads the heading and the line of an empty list")
        func readsTheMessageOfAnEmptyList() async throws {
            let listing = StorageFolderBrowser.Listing(path: [], folders: [])
            let browser = StorageFolderBrowser(
                staged: .dropbox,
                listing: listing,
                nests: false
            )
            try await SnapshotTestSupport.withHostedWindow(
                MacFolderPicker(browser: browser, listing: listing),
                size: NSSize(width: 460, height: 180)
            ) { window, host in
                try await SnapshotTestSupport.settle(host)
                let tree = try AccessibilityTree.read(
                    of: window,
                    subject: "the empty Dropbox folder picker"
                )
                #expect(
                    tree.nodes.compactMap(\.textWords) == [
                        String(localized: browser.provider.words.heading),
                        String(localized: browser.provider.words.empty),
                    ]
                )
            }
        }

        @Test("one named Dropbox folder button chooses the folder")
        func choosingADropboxFolder() async throws {
            let (browser, listing) = dropboxBrowser()
            try await SnapshotTestSupport.withHostedWindow(
                MacFolderPicker(browser: browser, listing: listing),
                size: NSSize(width: 460, height: 180)
            ) { window, host in
                try await SnapshotTestSupport.settle(host)
                let subject = "the Dropbox folder picker"
                let node = try pressOnlyButton(
                    named: "Music",
                    in: window,
                    subject: subject
                )
                try await Wait.until { browser.selected != nil }
                try await Wait.untilLaidOut(host) {
                    try isChosen("Music", in: window, subject: subject)
                }
                let actions = try customActions(at: node, in: window)
                #expect(
                    !actions.contains {
                        $0.name == String(localized: "Open folder")
                    }
                )
            }
        }

        /// A Dropbox browser that lists one folder, none chosen.
        private func dropboxBrowser()
            -> (StorageFolderBrowser, StorageFolderBrowser.Listing)
        {
            let listing = StorageFolderBrowser.Listing(
                path: [],
                folders: [
                    BridgeStorageFolder(
                        name: "Music",
                        location: .dropbox(
                            location: .sharedFolder(namespaceId: "music"),
                            accountLabel: nil,
                            folderLabel: nil
                        )
                    )
                ]
            )
            let browser = StorageFolderBrowser(
                staged: .dropbox,
                listing: listing,
                nests: false
            )
            return (browser, listing)
        }

        /// Presses the window's only button through the accessibility API,
        /// after expecting it to be the one named `name`, and returns its
        /// node.
        private func pressOnlyButton(
            named name: String,
            in window: NSWindow,
            subject: String
        ) throws -> AccessibilityTree.Node {
            let tree = try AccessibilityTree.read(of: window, subject: subject)
            let nodes = tree.nodes.filter { $0.role == kAXButtonRole }
            #expect(nodes.map(\.controlName) == [name])
            let node = try #require(nodes.first)
            let buttons = try AccessibilityTree.elements(
                of: window,
                roles: [kAXButtonRole],
                subject: subject
            )
            let button = try #require(buttons.first)
            #expect(
                AXUIElementPerformAction(button, kAXPressAction as CFString)
                    == .success
            )
            return node
        }

        /// Whether the window has a button named `name` that reads as chosen.
        private func isChosen(
            _ name: String,
            in window: NSWindow,
            subject: String
        ) throws -> Bool {
            try AccessibilityTree.read(of: window, subject: subject)
                .nodes
                .contains {
                    $0.role == kAXButtonRole && $0.controlName == name
                        && $0.selected == true
                }
        }

        @Test("one named OneDrive folder button chooses and opens the folder")
        func choosingAndOpeningTheFolder() async throws {
            let music = BridgeStorageFolder(
                name: "Music",
                location: .oneDrive(
                    driveId: "drive",
                    folderId: "music",
                    accountLabel: nil,
                    folderLabel: nil
                )
            )
            let listing = StorageFolderBrowser.Listing(
                path: [],
                folders: [music]
            )
            let browser = StorageFolderBrowser(
                provider: .oneDrive,
                operations: StorageFolderBrowser.Operations(
                    signIn: { _ in },
                    top: { listing },
                    inside: { _ in [] },
                    make: { _, _ in throw CancellationError() }
                )
            )
            browser.signIn()
            try await Wait.until { browser.listing != nil }

            try await SnapshotTestSupport.withHostedWindow(
                MacFolderPicker(browser: browser, listing: listing),
                size: NSSize(width: 460, height: 180)
            ) { window, host in
                try await SnapshotTestSupport.settle(host)
                let subject = "the OneDrive folder picker"
                let node = try pressOnlyButton(
                    named: "Music",
                    in: window,
                    subject: subject
                )
                try await Wait.until { browser.selected == music }
                try await Wait.untilLaidOut(host) {
                    try isChosen("Music", in: window, subject: subject)
                }

                try openFolder(at: node, in: window)
                try await Wait.until { browser.listing?.path == [music] }
            }
        }

        private func openFolder(
            at node: AccessibilityTree.Node,
            in window: NSWindow
        ) throws {
            let actions = try customActions(at: node, in: window)
            let action = try #require(
                actions.first { $0.name == String(localized: "Open folder") }
            )
            let perform = try #require(action.handler)
            #expect(perform())
        }

        /// The custom actions of the element at `node`, none when it has
        /// none.
        private func customActions(
            at node: AccessibilityTree.Node,
            in window: NSWindow
        ) throws -> [NSAccessibilityCustomAction] {
            let point = window.convertPoint(toScreen: node.center(in: window))
            let element = try #require(
                window.accessibilityHitTest(point) as? NSObject
            )
            // The hit test gives a SwiftUI element without declared
            // conformance to NSAccessibilityProtocol.
            let selector = #selector(
                NSAccessibilityProtocol.accessibilityCustomActions
            )
            try #require(element.responds(to: selector))
            guard let actions = element.perform(selector) else { return [] }
            return try #require(
                actions.takeUnretainedValue() as? [NSAccessibilityCustomAction]
            )
        }
    }

    /// The notice under the picker's list.
    extension MacFolderPickerAccessibilityTests {
        @Test("a folder setup found holding files replaces a taken name")
        func aFolderThatHoldsFilesReplacesATakenName() async throws {
            let (_, listing) = dropboxBrowser()
            let music = try #require(listing.folders.first)
            let browser = StorageFolderBrowser(
                provider: .dropbox,
                operations: StorageFolderBrowser.Operations(
                    signIn: { _ in },
                    top: { listing },
                    inside: nil,
                    make: { _, _ in
                        throw BridgeError.Diagnostic(
                            category: .storage(failure: .alreadyExists),
                            detail: "taken"
                        )
                    }
                )
            )
            browser.signIn()
            try await Wait.until { browser.listing != nil }
            browser.startNaming()
            browser.newFolderName = "Music"
            browser.createFolder()
            try await Wait.until { browser.working == nil }
            let taken = String(localized: "That name is taken")
            let notEmpty = String(
                localized:
                    "This folder is not empty. Choose an empty folder, or make a new one."
            )

            try await SnapshotTestSupport.withHostedWindow(
                MacFolderPicker(browser: browser, listing: listing),
                size: NSSize(width: 460, height: 300)
            ) { window, host in
                @MainActor
                func words() throws -> [String] {
                    try AccessibilityTree.read(
                        of: window,
                        subject: "the Dropbox folder picker"
                    )
                    .nodes
                    .compactMap(\.textWords)
                }
                try await SnapshotTestSupport.settle(host)
                #expect(try words().contains(taken))

                browser.select(music)
                #expect(
                    browser.place(
                        BridgeError.Diagnostic(
                            category: .storage(failure: .ownLocationRequired),
                            detail: ""
                        )
                    )
                )
                try await Wait.untilLaidOut(host) {
                    try words().contains(notEmpty)
                }
                #expect(try !words().contains(taken))
            }
        }
    }
#endif
