import BaeKit
import BaeKitViews
import SwiftUI

/// The library's cloud home on the Sync page: the Cloud home section over
/// where `location` keeps its data. Its provider; on S3 the endpoint, region
/// and bucket, then, when the library records one for the person, the
/// access key this iPhone uses (`keyId`) and Replace key; on Dropbox and
/// OneDrive the account and the folder, each once coven has recorded it, and
/// Open in browser with the folder. `notice` goes under the list, such as
/// the line after a key was replaced that asks the person to delete the old
/// one.
public struct IosCloudHome<Notice: View>: View {
    @CountsBody(IosCloudHome.self)
    private var countsBody

    private let location: BridgeStorageLocation
    private let keyId: String?
    private let onReplaceKey: () -> Void
    private let onOpenFolder: (BridgeFolderLabel) -> Void
    private let notice: Notice

    public init(
        _ location: BridgeStorageLocation,
        keyId: String?,
        onReplaceKey: @escaping () -> Void,
        onOpenFolder: @escaping (BridgeFolderLabel) -> Void,
        @ViewBuilder notice: () -> Notice
    ) {
        self.location = location
        self.keyId = keyId
        self.onReplaceKey = onReplaceKey
        self.onOpenFolder = onOpenFolder
        self.notice = notice()
    }

    public var body: some View {
        IosSection(Text("Cloud home")) {
            IosList {
                IosRow(Text("Provider"), value: Text(verbatim: location.displayName))
                rows
            }
            Group(subviews: notice) { notices in
                if !notices.isEmpty {
                    VStack(alignment: .leading, spacing: ThemeSpace.related) { notices }
                        .padding(.top, ThemeSpace.group)
                }
            }
        }
        .countsLayout(countsBody)
    }

    @ViewBuilder
    private var rows: some View {
        switch location {
        case .s3(let bucket, let region, let endpoint, _):
            if let endpoint {
                IosRow(Text("Endpoint"), value: Text(verbatim: endpoint))
            }
            IosRow(Text("Region"), value: Text(verbatim: region))
            IosRow(Text("Bucket"), value: Text(verbatim: bucket))
            if let keyId {
                IosRow(Text("Access key ID"), value: Text(verbatim: keyId))
                IosRow(Text("Replace key"), look: .action, press: .runs(onReplaceKey))
            }
        case .dropbox, .oneDrive:
            if let account = location.accountLabel {
                IosRow(Text("Account"), value: Text(verbatim: account))
            }
            if let folder = location.folderLabel {
                IosRow(Text("Folder"), value: Text(verbatim: folder.name))
                IosRow(
                    Text("Open in browser"),
                    look: .action,
                    press: .runs { onOpenFolder(folder) }
                )
            }
        case .cloudKit:
            EmptyView()
        }
    }
}

extension IosCloudHome where Notice == EmptyView {
    public init(
        _ location: BridgeStorageLocation,
        keyId: String?,
        onReplaceKey: @escaping () -> Void,
        onOpenFolder: @escaping (BridgeFolderLabel) -> Void
    ) {
        self.init(
            location,
            keyId: keyId,
            onReplaceKey: onReplaceKey,
            onOpenFolder: onOpenFolder
        ) {
            EmptyView()
        }
    }
}
