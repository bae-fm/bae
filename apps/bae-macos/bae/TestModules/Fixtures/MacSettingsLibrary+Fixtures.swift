import BaeKit
import BaeKitServices
import Foundation
import SwiftUI

@testable import MacServices
@testable import SettingsWindow

// MARK: - Shot staging

/// The Library tab's shot stores over a library whose storage is
/// `storage`, or none: its configuration, and what the tab reads off the
/// main thread, the library's name and its people, each answered a step
/// after the tab first draws, and its rating systems, which stay unread
/// unless `ratingSystems` gives them. The people reach the library as
/// `storage`'s members do; a library with no storage has none. The person is
/// an admin unless `selfIsAdmin` says otherwise. The Library pane shows
/// `changes` as the admin changes this Mac asked for.
@MainActor
struct MacSettingsLibraryPreviewFixture {
    let configStore: ConfigStore
    let libraryName: LibraryNameStore
    let ratingSystems: RatingSystemsStore
    let membership: MembershipStore

    init(
        storage: BridgeStorageLocation?,
        storageAccess: BridgeMemberAccess? = nil,
        selfIsAdmin: Bool = true,
        libraryName: String = "Preview Library",
        ratingSystems: BridgeRatingSystems? = nil,
        changes: [BridgeAdminChange] = []
    ) {
        self.libraryName = LibraryNameStore.stub(name: libraryName)
        self.ratingSystems = RatingSystemsStore.staging(ratingSystems)
        configStore =
            storage.map {
                PreviewData.connectedConfigStore(
                    storage: $0,
                    storageAccess: storageAccess
                )
            }
            ?? PreviewData.configStore()
        membership = MembershipStore.stub(
            people: storage.map { PreviewData.members(reaching: $0) }
                ?? PreviewData.noPeople,
            selfIsAdmin: selfIsAdmin,
            adminChanges: [.library: changes]
        )
    }
}

/// The Library tab over `fixture`'s library, its sync as `shown` says.
@MainActor
func macSettingsLibraryPreview(
    _ fixture: MacSettingsLibraryPreviewFixture,
    shown: BridgeSyncShown = .fixtureSynced
) -> some View {
    MacSettingsLibrary(
        onResetDevice: { _, _ in },
        onRestoreFromCode: { _ in },
        onCheckForUpdates: {},
        onRenameLibrary: {},
        onRemoveLibrary: {}
    )
    .frame(width: 500, height: 640)
    .environment(PreviewData.previewSync())
    #if BAE_OAUTH_PROVIDERS
        .environment(CloudSyncSetup())
    #endif
    .environment(fixture.configStore)
    .environment(
        SyncStatusStore(
            snapshot: BridgeSyncStatusSnapshot(
                shown: shown,
                setupRunning: false,
                cloudHome: .recorded(
                    location: PreviewData.previewDropboxStorage
                ),
                undoneSetup: nil
            )
        )
    )
    .environment(fixture.membership)
    .environment(UiStore())
    .environment(fixture.libraryName)
    .environment(fixture.ratingSystems)
}

/// How a computer keeps the library of a shot's Sync page: none does, unless
/// `cloudHome` and `library` say otherwise.
struct KeptLibraryStaging {
    var cloudHome = BridgeCloudHome.recorded(
        location: PreviewData.previewDropboxStorage
    )
    /// Whether this Mac keeps it, as core says.
    var library = BridgeKeptLibrary.elsewhere
    var keeping = LibraryKeeping()
    var names = NetworkNames()
}

/// The Sync page over `fixture`'s library, its sync as `shown` says, with
/// a storage setup that ended undone, when given, its restore code masked
/// unless `restoreCode` says otherwise, and the S3 key sheet and saved line as
/// `keyReplacement` holds them. `kept` says how a computer keeps the library,
/// where one does.
@MainActor
func macSettingsSyncPreview(
    _ fixture: MacSettingsLibraryPreviewFixture,
    shown: BridgeSyncShown,
    undoneSetup: BridgeUndoneStorageSetup? = nil,
    restoreCode: RestoreCodeReveal.State = .masked(
        PreviewData.restoreCodeShare
    ),
    keyReplacement: S3KeyReplacement = S3KeyReplacement(),
    kept: KeptLibraryStaging = KeptLibraryStaging()
) -> some View {
    let sync = PreviewData.previewSync()
    let status = SyncStatusStore(
        snapshot: BridgeSyncStatusSnapshot(
            shown: shown,
            setupRunning: false,
            cloudHome: kept.cloudHome,
            undoneSetup: undoneSetup
        )
    )
    let uiStore = UiStore()
    // The page as the Library pane opens it: pushed over the pane, with
    // the pane's name on its back button. The page takes the stores
    // itself: those set outside a pushed page didn't reach it.
    return NavigationStack(path: .constant([0])) {
        Form {}
            .formStyle(.grouped)
            .navigationTitle("Library")
            .navigationDestination(for: Int.self) { _ in
                macSettingsSyncWithInertActions(
                    restoreCode: RestoreCodeReveal(
                        previewState: restoreCode
                    ),
                    keyReplacement: keyReplacement
                )
                .environment(sync)
                #if BAE_OAUTH_PROVIDERS
                    .environment(CloudSyncSetup())
                #endif
                .environment(fixture.configStore)
                .environment(status)
                .environment(uiStore)
                .environment(KeptLibraryStore(kept: kept.library))
                .environment(kept.keeping)
                .environment(
                    \.readNetworkNames,
                    ReadNetworkNames { kept.names }
                )
            }
    }
}
