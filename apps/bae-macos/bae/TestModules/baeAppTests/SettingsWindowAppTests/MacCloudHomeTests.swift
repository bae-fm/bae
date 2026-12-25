import AppKit
import BaeKit
import BaeKitViews
import FakeCore
import SwiftUI
import Testing

@testable import MacComponents
@testable import SettingsWindow
@testable import ShotsHarness
@testable import baeAppHost
@testable import baeTestSupport

/// The rows of a library's cloud home box, for each provider.
///
/// Spec, §6.2, *Cloud home rows*: the Sync page's Cloud home shows its
/// provider and, on S3, the bucket's rows with the access key and Replace
/// key…, and on Dropbox and OneDrive the account, the folder and *Open in
/// browser*.
@MainActor
@Suite("Cloud home box", .serialized)
struct MacCloudHomeTests {
    private static let account = "mara.quill@example.com"

    private static let folder = BridgeFolderLabel(
        name: "Music",
        webUrl: "https://www.dropbox.com/home/Music"
    )

    @Test(
        "the box of an S3 library shows the endpoint, region, bucket, key ID and Replace key…"
    )
    func s3WithAnEndpointShowsItsRows() async throws {
        try await Self.expectSection(
            Self.s3(endpoint: "https://s3.home.lan"),
            rows: [
                "Provider", "S3-compatible",
                "Endpoint", "https://s3.home.lan",
                "Region", "us-east-1",
                "Bucket", "my-bucket",
                "Access key ID", "AKIA4EXAMPLEOLD",
                "Replace key…",
            ]
        )
    }

    @Test(
        "the box of an S3 library with no endpoint leaves the endpoint's row out"
    )
    func s3WithoutAnEndpointShowsItsRows() async throws {
        try await Self.expectSection(
            Self.s3(endpoint: nil),
            rows: [
                "Provider", "S3-compatible",
                "Region", "us-east-1",
                "Bucket", "my-bucket",
                "Access key ID", "AKIA4EXAMPLEOLD",
                "Replace key…",
            ]
        )
    }

    @Test(
        "the box of a Dropbox library shows the account, the folder and Open in browser"
    )
    func aDropboxFolderShowsItsRows() async throws {
        try await Self.expectSection(
            Self.dropbox(Self.folder),
            rows: [
                "Provider", "Dropbox",
                "Account", Self.account,
                "Folder", "Music",
                "Open in browser",
            ]
        )
    }

    @Test(
        "the box of a Dropbox library with no folder name shows the account alone"
    )
    func dropboxWithNoKnownFolderShowsItsAccount() async throws {
        try await Self.expectSection(
            Self.dropbox(nil),
            rows: ["Provider", "Dropbox", "Account", Self.account]
        )
    }

    @Test(
        "the box of a OneDrive library shows the account, the folder and Open in browser"
    )
    func aOnedriveFolderShowsItsRows() async throws {
        try await Self.expectSection(
            .oneDrive(
                driveId: "fixture-drive",
                folderId: "fixture-folder",
                accountLabel: Self.account,
                folderLabel: BridgeFolderLabel(
                    name: "Music",
                    webUrl: "https://onedrive.live.com/Music"
                )
            ),
            rows: [
                "Provider", "OneDrive",
                "Account", Self.account,
                "Folder", "Music",
                "Open in browser",
            ]
        )
    }

    @Test("the box of an iCloud library shows the provider alone")
    func icloudShowsItsProviderAlone() async throws {
        try await Self.expectSection(
            .cloudKit(
                container: "fixture-container",
                owner: "fixture-owner",
                zone: "fixture-zone"
            ),
            rows: ["Provider", "iCloud"]
        )
    }

    @Test(
        "the provider's rows show in order in a box with a status row over them"
    )
    func theProviderRowsFitABoxWithOtherRows() async throws {
        try await Self.expectWords(
            [
                "Status", "Synced",
                "Provider", "Dropbox",
                "Account", Self.account,
                "Folder", "Music",
            ]
        ) {
            MacSection {
                MacRow("Status", value: "Synced", tone: .success)
                MacCloudHome(
                    location: Self.dropbox(Self.folder),
                    shown: .bare
                )
            }
        }
    }

    private static func s3(endpoint: String?) -> BridgeStorageLocation {
        .s3(
            bucket: "my-bucket",
            region: "us-east-1",
            endpoint: endpoint,
            profile: nil
        )
    }

    private static func dropbox(_ folder: BridgeFolderLabel?)
        -> BridgeStorageLocation
    {
        .dropbox(
            location: .sharedFolder(namespaceId: "fixture-space"),
            accountLabel: account,
            folderLabel: folder
        )
    }

    /// The section of `location`, with the access key on S3, reads its
    /// heading and then `rows`.
    private static func expectSection(
        _ location: BridgeStorageLocation,
        rows: [String]
    ) async throws {
        var key: MacCloudHome.Key?
        if case .s3 = location {
            key = MacCloudHome.Key(
                id: "AKIA4EXAMPLEOLD",
                line: nil,
                onReplace: {},
                onDismissLine: {}
            )
        }
        try await expectWords(["Cloud home"] + rows) {
            MacCloudHome(location: location, shown: .section(key: key))
        }
    }

    /// `content`, in a form as on the Sync page, reads `words` in order.
    private static func expectWords(
        _ words: [String],
        @ViewBuilder content: () -> some View
    ) async throws {
        try await HostedComponent.hosting(
            Form { content() }.formStyle(.settings),
            size: NSSize(width: 600, height: 400)
        ) { component in
            let shown = try component.elements()
                .compactMap { $0.textWords ?? $0.controlName }
            #expect(shown == words)
        }
    }
}
