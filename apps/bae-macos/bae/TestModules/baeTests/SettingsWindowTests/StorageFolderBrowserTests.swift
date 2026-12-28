@testable import BaeKitServices

#if BAE_OAUTH_PROVIDERS
    import AppKit
    import BaeKit
    import FakeCore
    import Observation
    import SwiftUI
    import Testing

    @testable import MacServices
    @testable import SettingsWindow
    @testable import ShotsHarness

    /// A provider call waiting on its continuation until the test lets it
    /// answer.
    @MainActor
    @Observable
    private final class HeldCall<Value: Sendable> {
        private var waiting: CheckedContinuation<Value, Never>?

        var isWaiting: Bool { waiting != nil }

        func call() async -> Value {
            await withCheckedContinuation { waiting = $0 }
        }

        func answer(_ value: Value) {
            waiting?.resume(returning: value)
            waiting = nil
        }
    }

    private func dropboxFolder(_ name: String) -> BridgeStorageFolder {
        BridgeStorageFolder(
            name: name,
            location: .dropbox(
                location: .sharedFolder(namespaceId: name),
                accountLabel: nil,
                folderLabel: nil
            )
        )
    }

    private func oneDriveFolder(_ name: String) -> BridgeStorageFolder {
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

    /// A flat provider's calls: its shared folders, and what making one does.
    private func flatOperations(
        folders: @escaping @Sendable () async -> [BridgeStorageFolder],
        make: @escaping @Sendable (String) async throws -> BridgeStorageFolder
    ) -> StorageFolderBrowser.Operations {
        StorageFolderBrowser.Operations(
            signIn: { _ in },
            top: {
                StorageFolderBrowser.Listing(path: [], folders: await folders())
            },
            inside: nil,
            make: { _, name in try await make(name) }
        )
    }

    /// Folder choice names the provider call it runs: signing in, then
    /// listing, and nothing once the folders show.
    @MainActor
    @Suite("Storage folder browser")
    struct StorageFolderBrowserTests {
        @Test("signing in, then listing, are each named while they run")
        func namesEachCall() async throws {
            let signIn = HeldCall<Void>()
            let folders = HeldCall<[BridgeStorageFolder]>()
            let browser = StorageFolderBrowser(
                provider: .dropbox,
                operations: StorageFolderBrowser.Operations(
                    signIn: { _ in await signIn.call() },
                    top: {
                        StorageFolderBrowser.Listing(
                            path: [],
                            folders: await folders.call()
                        )
                    },
                    inside: nil,
                    make: { _, _ in
                        preconditionFailure("this test makes no folder")
                    }
                )
            )

            browser.signIn()
            #expect(browser.working == .signingIn)
            try await Wait.until { signIn.isWaiting }
            signIn.answer(())

            try await Wait.until { folders.isWaiting }
            #expect(browser.working == .listing)
            folders.answer([])

            try await Wait.until { browser.listing != nil }
            #expect(browser.working == nil)
        }

        @Test("a name already taken leaves the listing and names it")
        func takenNameIsSaid() async throws {
            let existing = dropboxFolder("Music")
            let browser = StorageFolderBrowser(
                provider: .dropbox,
                operations: flatOperations(
                    folders: { [existing] },
                    make: { _ in
                        throw BridgeError.Diagnostic(
                            category: .storage(failure: .alreadyExists),
                            detail: "taken"
                        )
                    }
                )
            )
            browser.signIn()
            try await Wait.until { browser.listing != nil }

            browser.newFolderName = " Music "
            browser.createFolder()
            try await Wait.until { browser.problem != nil }
            try await Wait.until { browser.working == nil }

            guard case .nameTaken? = browser.problem else {
                Issue.record(
                    "the picker says \(String(describing: browser.problem))"
                )
                return
            }
            #expect(browser.listing?.folders == [existing])
            #expect(browser.selected == nil)
        }

        @Test("a made folder joins the list and is chosen")
        func madeFolderIsChosen() async throws {
            let made = dropboxFolder("bae")
            let browser = StorageFolderBrowser(
                provider: .dropbox,
                operations: flatOperations(folders: { [] }, make: { _ in made })
            )
            browser.signIn()
            try await Wait.until { browser.listing != nil }
            browser.startNaming()
            browser.newFolderName = "bae"
            browser.createFolder()
            try await Wait.until { browser.selected == made }
            try await Wait.until { browser.working == nil }

            #expect(browser.listing?.folders == [made])
            #expect(browser.target == made)
            #expect(!browser.isNaming)
        }

        @Test("a folder setup found holding other files is not set up again")
        func notEmptyFolderIsNamed() async throws {
            let music = dropboxFolder("Music")
            let other = dropboxFolder("Photos")
            let browser = StorageFolderBrowser(
                provider: .dropbox,
                operations: flatOperations(
                    folders: { [music, other] },
                    make: { _ in music }
                )
            )
            browser.signIn()
            try await Wait.until { browser.listing != nil }
            browser.select(music)

            let taken = BridgeError.Diagnostic(
                category: .storage(failure: .ownLocationRequired),
                detail: ""
            )
            #expect(browser.place(taken))
            guard case .notEmpty(let refused)? = browser.problem else {
                Issue.record(
                    "the picker says \(String(describing: browser.problem))"
                )
                return
            }
            #expect(refused == music)
            #expect(browser.target == nil)

            browser.select(other)
            #expect(browser.target == other)
            #expect(
                !browser.place(
                    BridgeError.Diagnostic(
                        category: .storage(failure: .authentication),
                        detail: ""
                    )
                )
            )
        }

        @Test("a list that answers after the person left changes nothing")
        func aLateAnswerForAFolderLeftChangesNoRow() async throws {
            let top = oneDriveFolder("OneDrive")
            let music = oneDriveFolder("Music")
            let handle = FakeAppHandle()
            handle.fakeSync.oneDriveTop = top
            handle.fakeSync.oneDriveFolderLists = [
                top.location: .success([music]),
                music.location: .success([oneDriveFolder("Albums")]),
            ]
            let line = handle.line
            let browser = CloudSyncSetup(handle: handle)
                .folderBrowser(.oneDrive, counting: line.unanswered)
            browser.lookAgain()
            // The top folder, then the folders inside it.
            for _ in 0..<2 {
                try await Wait.until { line.owed == 1 }
                line.handOnNext()
            }
            try await Wait.until { browser.working == nil }

            line.hold(call: "onedriveFolders")
            browser.open(music)
            try await Wait.until {
                line.calls.all.filter { $0.name == "onedriveFolders" }.count
                    == 2
            }
            browser.cancel()
            try await Wait.until { browser.working == nil }

            // Leaving cancels the call, so its answer never arrives.
            #expect(!line.handOnHeld(call: "onedriveFolders"))
            #expect(browser.listing?.path == [top])
            #expect(browser.listing?.folders == [music])
            #expect(browser.problem == nil)
        }

        @Test("the line names the call its provider runs")
        func lineNamesTheCall() {
            func title(
                _ work: StorageFolderBrowser.Work,
                _ provider: StorageFolderBrowser.Provider
            ) -> String {
                String(
                    localized: FolderBrowserWorkLine(
                        work: work,
                        provider: provider
                    )
                    .title
                )
            }
            #expect(
                title(.signingIn, .dropbox)
                    == "Signing in to Dropbox in your browser…"
            )
            #expect(
                title(.listing, .dropbox)
                    == "Reading your shared Dropbox folders…"
            )
            #expect(
                title(.listing, .oneDrive)
                    == "Reading the folders on your OneDrive…"
            )
            #expect(
                title(.makingFolder("bae"), .oneDrive)
                    == "Making the bae folder…"
            )
            #expect(
                title(.makingFolder("bae"), .dropbox)
                    == "Making and sharing the bae folder…"
            )
        }
    }
#endif
