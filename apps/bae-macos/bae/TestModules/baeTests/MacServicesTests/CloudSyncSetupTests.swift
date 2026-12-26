import BaeKit
import BaeKitServices
import FakeCore
import Testing

@testable import MacServices
@testable import ShotsHarness
@testable import baeTestSupport

/// Setting up a cloud home through the Mac's services, on a fake core.
@MainActor
@Suite("Cloud home setup calls", .serialized)
struct CloudSyncSetupTests {
    @Test(
        "the S3 setup reaches core and gives the location, the folder browser lists the provider's folders, and a connect of one reaches core"
    )
    func storageSetupSavesAndListsFolders() async throws {
        let handle = FakeAppHandle()
        let folder = BridgeStorageFolder(
            name: "Fixture folder",
            location: .dropbox(
                location: .sharedFolder(namespaceId: "fixture-space"),
                accountLabel: nil,
                folderLabel: nil
            )
        )
        handle.fakeSync.sharedFolders = [folder]
        let sync = Sync(
            handle: handle,
            bugReporter: BugReports(RecordingBugReporter())
        )
        let setup = CloudSyncSetup(handle: handle)

        let saveRun = sync.followStorageSetup()
        let saved = try await handle.line.answering {
            try await sync.saveSyncConfig(
                BridgeSaveSyncConfig(
                    bucket: "fixture-bucket",
                    region: "fixture-region",
                    endpoint: nil,
                    accessKey: "public-id",
                    secretKey: "fixture-secret",
                    profile: nil
                ),
                saveRun.setup
            )
        }
        #expect(
            saved.location
                == .s3(
                    bucket: "fixture-bucket",
                    region: "fixture-region",
                    endpoint: nil,
                    profile: nil
                )
        )

        let browser = setup.folderBrowser(
            .dropbox,
            counting: handle.line.unanswered
        )
        browser.lookAgain()
        try await Wait.until { handle.line.owed == 1 }
        handle.line.handOnNext()
        try await Wait.until { browser.listing != nil }
        #expect(browser.listing?.folders == [folder])

        let connectRun = sync.followStorageSetup()
        let connected = try await handle.line.answering {
            try await setup.connect(folder.location, connectRun.setup)
        }
        #expect(connected.location == folder.location)
        #expect(
            handle.line.calls.all.map(\.name)
                == [
                    "saveSyncConfig",
                    "dropboxSharedFolders",
                    "setupOauthStorage",
                ]
        )
    }
}
