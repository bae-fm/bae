import BaeKit
import BaeKitServices
import BaeKitStore
import MacServices
import ReleaseEditing
import SettingsWindow
import SwiftUI

/// The desktop-only domain services of one open library, which the views read
/// from the environment: import and export, the preview player, release
/// editing, the save format editors, Discogs, automation, the Subsonic server
/// and keeping the library on this Mac.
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
    private let savePresetEditors = SavePresetEditors()
    private let automation: Automation
    private let subsonic: SubsonicServer
    /// What the Subsonic server is doing, read by its settings, the Settings
    /// sidebar and the Activity panel.
    let subsonicStore: SubsonicStore
    private let libraryKeeping: LibraryKeeping
    /// How this Mac serves a library that it keeps, read by the Sync page.
    let keptLibraryStore: KeptLibraryStore
    private let export: TrackSave
    #if BAE_OAUTH_PROVIDERS
        private let cloudSyncSetup: CloudSyncSetup
    #endif

    init(
        appHandle: AppHandle,
        unanswered: UnansweredCount?,
        bugReports: BugReports
    ) {
        previewAudio = PreviewAudio(handle: appHandle)
        storageReads = StorageReads(
            handle: appHandle,
            unanswered: unanswered
        )
        albumDetailsReads = AlbumDetailsReads(
            handle: appHandle,
            unanswered: unanswered
        )
        personEditorReads = PersonEditorReads(
            handle: appHandle,
            unanswered: unanswered,
            bugReporter: bugReports
        )
        personWrites = PersonWrites(handle: appHandle)
        personSources = PersonSources(
            handle: appHandle,
            unanswered: unanswered
        )
        releaseEditor = ReleaseEditor(
            handle: appHandle,
            unanswered: unanswered,
            bugReporter: bugReports
        )
        importer = Importer(handle: appHandle, unanswered: unanswered)
        outputs = Outputs(
            handle: appHandle,
            unanswered: unanswered,
            bugReporter: bugReports
        )
        discogs = Discogs(handle: appHandle)
        automation = Automation(handle: appHandle, unanswered: unanswered)
        subsonic = SubsonicServer(handle: appHandle)
        subsonicStore = SubsonicStore()
        libraryKeeping = LibraryKeeping(handle: appHandle)
        keptLibraryStore = KeptLibraryStore()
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
            .environment(savePresetEditors)
            .environment(discogs)
            .environment(automation)
            .environment(subsonic)
            .environment(subsonicStore)
            .environment(libraryKeeping)
            .environment(keptLibraryStore)
            .environment(export)
            #if BAE_OAUTH_PROVIDERS
                .environment(cloudSyncSetup)
            #endif
    }
}
