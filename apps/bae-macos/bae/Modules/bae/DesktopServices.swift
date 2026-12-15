import BaeKit
import BaeKitServices
import BaeKitStore
import MacServices
import ReleaseEditing
import SwiftUI

/// The desktop-only domain services of one open library, which the views read
/// from the environment: import and export, the preview player, release
/// editing, Discogs, automation and the Subsonic server.
@MainActor
final class DesktopServices {
    let previewAudio: PreviewAudio
    /// The Storage Manager inspector's and the Storage sheet's reads of a
    /// release's files.
    private let storageReads: StorageReads
    /// The Details sheet's and the track Credits popover's reads.
    private let albumDetailsReads: AlbumDetailsReads
    private let personEditorReads: PersonEditorReads
    private let personWrites: PersonWrites
    private let personSources: PersonSources
    private let releaseEditor: ReleaseEditor
    let importer: Importer
    private let outputs: Outputs
    let discogs: Discogs
    private let automation: Automation
    private let subsonic: SubsonicServer
    /// What the Subsonic server is doing, read by its settings, the Settings
    /// sidebar and the Activity panel.
    let subsonicStore: SubsonicStore
    private let export: TrackSave
    #if BAE_OAUTH_PROVIDERS
        private let cloudSyncSetup: CloudSyncSetup
    #endif

    init(
        appHandle: AppHandle,
        holding: HeldAnswers?,
        host: BridgeHost,
        bugReports: BugReports
    ) {
        previewAudio = PreviewAudio(handle: appHandle)
        storageReads = StorageReads(
            handle: appHandle,
            holding: holding
        )
        albumDetailsReads = AlbumDetailsReads(
            handle: appHandle,
            holding: holding
        )
        personEditorReads = PersonEditorReads(
            handle: appHandle,
            holding: holding
        )
        personWrites = PersonWrites(handle: appHandle)
        personSources = PersonSources(
            handle: appHandle,
            holding: holding
        )
        releaseEditor = ReleaseEditor(
            handle: appHandle,
            holding: holding,
            bugReporter: bugReports
        )
        importer = Importer(handle: appHandle, holding: holding)
        outputs = Outputs(
            handle: appHandle,
            holding: holding,
            host: host
        )
        discogs = Discogs(handle: appHandle)
        automation = Automation(handle: appHandle)
        subsonic = SubsonicServer(handle: appHandle)
        subsonicStore = SubsonicStore()
        export = TrackSave(handle: appHandle)
        #if BAE_OAUTH_PROVIDERS
            cloudSyncSetup = CloudSyncSetup(handle: appHandle)
        #endif
    }

    /// `content` with each service in its environment.
    func install<Content: View>(_ content: Content) -> some View {
        content
            .environment(previewAudio)
            .environment(storageReads)
            .environment(albumDetailsReads)
            .environment(personEditorReads)
            .environment(personWrites)
            .environment(personSources)
            .environment(releaseEditor)
            .environment(importer)
            .environment(outputs)
            .environment(discogs)
            .environment(automation)
            .environment(subsonic)
            .environment(subsonicStore)
            .environment(export)
            #if BAE_OAUTH_PROVIDERS
                .environment(cloudSyncSetup)
            #endif
    }
}
