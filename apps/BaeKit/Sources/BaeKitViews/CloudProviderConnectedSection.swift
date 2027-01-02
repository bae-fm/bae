import BaeKit
import BaeKitServices
import SwiftUI

/// The library's storage as coven records it, one row per field: what
/// `MacCloudHome` draws under its heading, and what Welcome's library
/// details show alone.
public struct CloudProviderConnectedSection: View {
    @CountsBody(CloudProviderConnectedSection.self)
    private var countsBody

    public let location: BridgeStorageLocation

    public init(location: BridgeStorageLocation) {
        self.location = location
    }

    public var body: some View {
        // swiftlint:disable:next redundant_discardable_let
        let _ = countsBody
        if case .ownComputer(let computer?) = location {
            MacRow("Kept on", value: computer)
        }
        else {
            MacRow("Provider", value: location.displayName)
        }
        switch location {
        case .s3(let bucket, let region, let endpoint, _):
            if let endpoint {
                MacRow("Endpoint", value: endpoint)
            }
            MacRow("Region", value: region)
            MacRow("Bucket", value: bucket)
        case .dropbox, .oneDrive:
            if let account = location.accountLabel {
                MacRow("Account", value: account)
            }
            if let folder = location.folderLabel {
                MacRow("Folder", value: folder.name)
            }
        case .cloudKit, .ownComputer, .storageService:
            EmptyView()
        }
    }
}

/// Open in browser, which opens a Dropbox shared folder's or a OneDrive
/// folder's page at the provider.
public struct OpenFolderInBrowserRow: View {
    @CountsBody(OpenFolderInBrowserRow.self)
    private var countsBody

    public let folder: BridgeFolderLabel

    public init(folder: BridgeFolderLabel) {
        self.folder = folder
    }

    @Environment(\.openURL)
    private var openURL
    @Environment(BugReports.self)
    private var bugReports
    /// Why the folder's page didn't open, until the next try.
    @State
    private var openFailure: DisplayError?

    public var body: some View {
        // swiftlint:disable:next redundant_discardable_let
        let _ = countsBody
        MacRow(
            content: { MacButton("Open in browser", action: open) },
            label: { EmptyView() }
        )
        if let openFailure {
            MacNotice(error: openFailure)
        }
    }

    private func open() {
        openFailure = nil
        OpenFolderPage.open(folder, openURL: openURL, bugReports: bugReports) {
            openFailure = $0
        }
    }
}
