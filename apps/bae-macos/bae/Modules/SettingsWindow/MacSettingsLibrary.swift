import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import MacComponents
import MacServices
import SwiftUI

struct MacSettingsLibrary: View {
    @CountsBody(MacSettingsLibrary.self)
    private var countsBody

    /// Shows the screen that offers resetting this device for the active
    /// library.
    let onResetDevice: (BridgeSyncResetCause, BridgeStoredAt) -> Void
    /// Closes the active library and asks for the person's restore code to
    /// restore it over this device's copy.
    let onRestoreFromCode: (BridgeMessage) -> Void
    /// Asks Sparkle for a newer version of the app.
    let onCheckForUpdates: () -> Void
    /// Opens Rename Library on the active library's name.
    let onRenameLibrary: () -> Void
    /// Closes the active library for the welcome list, where it is removed
    /// from this Mac.
    let onRemoveLibrary: () -> Void

    @Environment(ConfigStore.self)
    var configStore
    @Environment(SyncStatusStore.self)
    private var syncStatus
    @Environment(LibraryNameStore.self)
    private var libraryName
    @Environment(MembershipStore.self)
    private var membership
    @Environment(Sync.self)
    private var sync
    @Environment(UiStore.self)
    private var uiStore
    @Environment(\.filePanels)
    private var filePanels
    @Environment(RatingSystemsStore.self)
    private var ratingSystems
    @Environment(\.commandCount)
    private var commandCount

    @State
    private var showSyncSetup = false
    /// The pages open over the Library pane.
    @State
    private var path: [Page] = []
    /// The restore code section's reveal, closed whenever this pane goes away.
    @State
    private var restoreCode = RestoreCodeReveal()

    /// The pages the Library pane opens.
    enum Page: Hashable {
        case sync, people
    }

    var body: some View {
        NavigationStack(path: $path) {
            Form {
                MacSection {
                    MacRow("Name") {
                        LibraryNameValue()
                        if canRename {
                            MacButton("Rename…", action: onRenameLibrary)
                        }
                    }
                    MacRow("Library folder") {
                        MacButton("Show in Finder") {
                            showLibraryFolder()
                        }
                    }
                }

                AdminChangesSection(place: .library)

                MacSection {
                    syncRow
                    if configStore.syncs {
                        MacRow("People and devices") {
                            PeopleAndDevicesValue()
                        }
                        .pressing(.opens { path.append(.people) })
                    }
                }

                RatingSystemsSection()
            }
            .formStyle(.settings)
            // The pane's title over the first page; the pages inside it have
            // their own.
            .safeAreaInset(edge: .top, spacing: 0) {
                MacPageHeading(title: Text(SettingsPage.library.title))
                    .placedInPane()
                    .windowBackground()
            }
            .navigationDestination(for: Page.self) { page in
                switch page {
                case .sync:
                    MacSettingsSync(
                        restoreCode: restoreCode,
                        onBack: { path.removeLast() },
                        onResetDevice: onResetDevice,
                        onRestoreFromCode: onRestoreFromCode,
                        onCheckForUpdates: onCheckForUpdates,
                        onRemoveLibrary: onRemoveLibrary
                    )
                case .people:
                    MacSettingsPeople(path: $path)
                }
            }
        }
        // The pages the stack opens and their sheets are on this pane's page.
        .environment(\.settingsPage, .library)
        // The name and the people are read while this pane shows, which
        // includes the pages it opens: the stack, not a page, owns that.
        .readTask { await libraryName.follow() }
        .readTask { await ratingSystems.follow() }
        .readOnAppear {
            membership.show()
            membership.showAdminChanges(at: .library)
        }
        // The restore code is made while this pane shows a library that
        // syncs, and dropped when it stops.
        .onChange(of: configStore.syncs, initial: true) { _, has in
            if has {
                restoreCode.open(sync: sync, counting: commandCount)
            }
            else {
                restoreCode.close()
            }
        }
        .onDisappear {
            restoreCode.close()
            membership.hideAdminChanges(at: .library)
            membership.hide()
        }
        .sheet(isPresented: $showSyncSetup) {
            // Setup ends on the Sync page, which holds the restore code;
            // Cancel leaves the pane as it was.
            MacSettingsSyncSetup(
                onCancel: { showSyncSetup = false },
                onDone: {
                    showSyncSetup = false
                    path = [.sync]
                }
            )
        }
        .countsLayout(countsBody)
    }

    /// Opens the library's folder in Finder, and says why when Finder does
    /// not show it.
    private func showLibraryFolder() {
        let path = configStore.config.libraryPath
        if let failure = filePanels.openInFinder(folderAt: path) {
            uiStore.showError(failure.line)
        }
    }

    /// Whether a storage setup runs that bae finishes on its own, such as one
    /// it was stopped partway through.
    private var setupRunning: Bool {
        syncStatus.snapshot?.setupRunning == true
    }

    /// An admin renames a synced library; a library only on this Mac is its
    /// person's to rename.
    private var canRename: Bool {
        !configStore.syncs || membership.selfIsAdmin
    }

    /// The Sync row: the state of the sync, opening its page; without
    /// storage, Set up sync….
    @ViewBuilder
    private var syncRow: some View {
        if configStore.syncs || setupRunning {
            MacRow("Sync") {
                SyncStateValue()
            }
            .pressing(.opens { path.append(.sync) })
        }
        else {
            MacRow("Sync", value: String(localized: "Not synced")) {
                MacButton("Set up sync…") {
                    showSyncSetup = true
                }
            }
            .note(Text("This library is only on this Mac."))
            .pressing(.label(showsChevron: true) { path.append(.sync) })
        }
    }
}

/// The Name row's value. It reads the name itself, so the name's arrival
/// draws no other row of the page again.
private struct LibraryNameValue: View {
    @CountsBody(LibraryNameValue.self)
    private var countsBody

    @Environment(LibraryNameStore.self)
    private var libraryName

    var body: some View {
        Group {
            if let name = libraryName.name {
                Text(verbatim: name).macRowValue()
            }
        }
        .countsLayout(countsBody)
    }
}

/// The Sync row's value: the state of the sync, after a dot of its tone.
private struct SyncStateValue: View {
    @CountsBody(SyncStateValue.self)
    private var countsBody

    @Environment(SyncStatusStore.self)
    private var syncStatus

    var body: some View {
        // swiftlint:disable:next redundant_discardable_let
        let _ = countsBody
        if let shown = syncStatus.shown {
            ToneDotValue(text: shown.statusLine, tone: shown.statusTone)
        }
    }
}

/// The People and devices row's value, "2 people · 3 devices", once the
/// people have been read.
private struct PeopleAndDevicesValue: View {
    @CountsBody(PeopleAndDevicesValue.self)
    private var countsBody

    @Environment(MembershipStore.self)
    private var membership

    var body: some View {
        Group {
            if let people = membership.people {
                Text(verbatim: people.countsText)
                    .macRowValue()
            }
        }
        .countsLayout(countsBody)
    }
}

/// The Sync page: the state sync is in, with its cause, its fix and when it
/// last finished, then where the library is stored and its restore code. On an
/// S3 library the page replaces the library's key.
private struct MacSettingsSync: View {
    @CountsBody(MacSettingsSync.self)
    private var countsBody

    let restoreCode: RestoreCodeReveal
    /// Goes back to the Library pane.
    let onBack: () -> Void
    let onResetDevice: (BridgeSyncResetCause, BridgeStoredAt) -> Void
    let onRestoreFromCode: (BridgeMessage) -> Void
    let onCheckForUpdates: () -> Void
    let onRemoveLibrary: () -> Void

    @Environment(ConfigStore.self)
    private var configStore
    /// The S3 key sheet and the line after a save, which go when the page
    /// closes.
    @State
    private var keyReplacement: S3KeyReplacement

    init(
        restoreCode: RestoreCodeReveal,
        keyReplacement: S3KeyReplacement = S3KeyReplacement(),
        onBack: @escaping () -> Void,
        onResetDevice: @escaping (BridgeSyncResetCause, BridgeStoredAt) -> Void,
        onRestoreFromCode: @escaping (BridgeMessage) -> Void,
        onCheckForUpdates: @escaping () -> Void,
        onRemoveLibrary: @escaping () -> Void
    ) {
        self.restoreCode = restoreCode
        _keyReplacement = State(initialValue: keyReplacement)
        self.onBack = onBack
        self.onResetDevice = onResetDevice
        self.onRestoreFromCode = onRestoreFromCode
        self.onCheckForUpdates = onCheckForUpdates
        self.onRemoveLibrary = onRemoveLibrary
    }

    var body: some View {
        VStack(spacing: 0) {
            MacPageHeading(
                title: Text(verbatim: String(localized: "Sync")),
                back: .init(
                    title: String(localized: "Library"),
                    action: onBack
                )
            )
            .placedInPane()
            form
        }
        .navigationBarBackButtonHidden(true)
        .sheet(
            isPresented: Binding(
                get: { keyReplacement.isOpen },
                set: { open in if !open { keyReplacement.cancel() } }
            )
        ) {
            MacSettingsSyncS3ReplaceKey(replacement: keyReplacement)
        }
        .countsLayout(countsBody)
    }

    private var form: some View {
        Form {
            MacSection {
                UndoneSetupLine()
                MacSyncStatus(
                    actions: SyncFixActions(
                        onResetDevice: onResetDevice,
                        onRestoreFromCode: onRestoreFromCode,
                        onCheckForUpdates: onCheckForUpdates,
                        onRemoveLibrary: onRemoveLibrary,
                        onEnterAccessKey: { keyReplacement.open() }
                    )
                )
            }
            place
            if let location = configStore.storage {
                LibraryRestoreCodeSection(
                    reveal: restoreCode,
                    location: location
                )
            }
        }
        .formStyle(.settings)
    }

    /// The section that says where the library is kept. Where this Mac keeps the
    /// library, core says how this Mac serves it. Core can say so before a setup's
    /// storage is recorded. Until then the library may be in no place, so a read
    /// that failed shows nothing.
    @ViewBuilder
    private var place: some View {
        switch configStore.storage {
        case nil:
            MacKeptHereContainer(isRecorded: false)
        case .ownComputer(computer: nil):
            MacKeptHereContainer(isRecorded: true)
        case .ownComputer(computer: .some):
            MacKeptOn()
        case .some(let location):
            MacCloudHomeContainer(
                location: location,
                keyReplacement: keyReplacement
            )
        }
    }
}

#if DEBUG
    // periphery:ignore - called by baeShots
    /// The Sync page with actions that do nothing, for a shot, its S3 key
    /// sheet and saved line as `keyReplacement` holds them.
    @MainActor
    func macSettingsSyncWithInertActions(
        restoreCode: RestoreCodeReveal,
        keyReplacement: S3KeyReplacement = S3KeyReplacement()
    ) -> some View {
        MacSettingsSync(
            restoreCode: restoreCode,
            keyReplacement: keyReplacement,
            onBack: {},
            onResetDevice: { _, _ in },
            onRestoreFromCode: { _ in },
            onCheckForUpdates: {},
            onRemoveLibrary: {}
        )
    }
#endif

/// The restore code section as Library settings shows it, on the Sync page:
/// printing names where the library is stored.
private struct LibraryRestoreCodeSection: View {
    @CountsBody(LibraryRestoreCodeSection.self)
    private var countsBody

    let reveal: RestoreCodeReveal
    let location: BridgeStorageLocation

    var body: some View {
        // swiftlint:disable:next redundant_discardable_let
        let _ = countsBody
        MacRestoreCode(
            reveal: reveal,
            location: location,
            onPrint: { code in
                RestoreCodePrinting.print(code: code, location: location)
            },
            header: { Text("Restore code") }
        )
    }
}
