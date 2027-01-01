import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import MacComponents
import MacServices
import SwiftUI
import os.log

private let logger = Logger.bae("StorageSettings")

/// What this Mac keeps for the library, and what the person can do about it:
/// how much is cached and for how long it stays, whether Unpin asks first,
/// and the data a reset left behind.
struct MacSettingsStorage: View {
    @CountsBody(MacSettingsStorage.self)
    private var countsBody

    @Environment(DeviceStorageStore.self)
    private var store
    @Environment(ConfigStore.self)
    private var configStore
    @Environment(Downloads.self)
    private var downloads
    @Environment(UiStore.self)
    private var uiStore
    @Environment(\.commandCount)
    private var commandCount

    @State
    private var asker = AlertAsker()

    var body: some View {
        StorageSettingsForm(
            measurement: store.measurement,
            onRetry: { store.retry() },
            configStore: configStore,
            onAskBeforeUnpinning: setAskBeforeUnpinning,
            onClearCache: {
                UnansweredCommand.task(counting: commandCount) {
                    await store.clearCache()
                }
            },
            onSetCacheLimit: { choice in
                UnansweredCommand.task(counting: commandCount) {
                    await store.setCacheLimit(choice)
                }
            },
            deletion: store,
            onDeleteBeforeReset: { size in
                Task {
                    guard
                        await StorageAlerts.confirms(
                            StorageAlerts.deleteBeforeReset(
                                size: size.fileSizeText
                            ),
                            asking: asker
                        )
                    else { return }
                    // The question waits for the person, so the command
                    // counts from their answer.
                    await UnansweredCommand.run(counting: commandCount) {
                        await store.deleteDataFromBeforeReset(size: size)
                    }
                }
            }
        )
        .presentsAlerts(of: asker)
        .readTask { await store.follow() }
        .countsLayout(countsBody)
    }

    private func setAskBeforeUnpinning(_ asks: Bool) {
        UnansweredCommand.task(counting: commandCount) {
            do { try await downloads.setAskBeforeUnpinning(asks) }
            catch {
                if let failure = logger.failure(
                    "Failed to set ask before unpinning",
                    error
                ) {
                    uiStore.showError(failure)
                }
            }
        }
    }
}

/// The Storage pane's form. It does nothing itself. The Ask before unpinning
/// row and the parts about the data from before a reset are the parts of it
/// that read app state. The Mac that keeps the library plays tracks from their
/// own files, so its cache has none, and it pins nothing and has no local
/// releases.
struct StorageSettingsForm: View {
    @CountsBody(StorageSettingsForm.self)
    private var countsBody

    @Environment(\.libraryHome)
    private var home

    /// What the device keeps, or why it could not be read; before core's
    /// first value only the Unpin switch shows.
    let measurement: SectionLoad<BridgeDeviceStorage>
    /// Reads the storage again after a failure.
    let onRetry: () -> Void
    /// Read by the Ask before unpinning row alone.
    let configStore: ConfigStore
    let onAskBeforeUnpinning: @MainActor (Bool) -> Void
    let onClearCache: () -> Void
    let onSetCacheLimit: (BridgeCacheLimitChoice) -> Void
    /// Read by the parts about the data from before a reset, which a running
    /// deletion of it keeps on the pane.
    let deletion: DeviceStorageStore
    /// Asks to delete the data from before the reset, whose size in bytes is
    /// given.
    let onDeleteBeforeReset: (UInt64) -> Void

    var body: some View {
        SettingsPane(.storage) {
            form
        }
        .countsLayout(countsBody)
    }

    private var storage: BridgeDeviceStorage? { measurement.value }

    private var keptHere: Bool { home == .thisComputer }

    /// What the cache has, and when bae downloads it again.
    private var cacheNote: LocalizedStringKey {
        keptHere
            ? "bae keeps covers and pictures here, and downloads them again when you open them."
            : "bae keeps tracks you played, covers and pictures here, and downloads them again when you play or open them."
    }

    private var form: some View {
        Form {
            if let failure = measurement.failure {
                MacSection {
                    MacNotice(
                        error: failure,
                        action: failure.retryAction(perform: onRetry)
                    )
                }
            }
            if let storage {
                MacSection {
                    MacStorageUsage(usage: StorageUsage(storage))
                }
                MacSection("Cache") {
                    MacRow {
                        MacButton("Clear cache", action: onClearCache)
                            .disabled(!storage.canClearCache)
                    } label: {
                        SettingsStorageRowWords(
                            title: "Cached files",
                            note: cacheNote
                        )
                    }
                    MacRow("Keep up to") {
                        MacPopUpButton(
                            "Keep up to",
                            selection: storage.cacheLimit.choice,
                            select: onSetCacheLimit
                        ) {
                            for limit in storage.cacheLimits {
                                MacPopUpOption(
                                    verbatim: limit.bytes.fileSizeText,
                                    value: limit.choice
                                )
                            }
                        }
                    }
                }
            }
            if !keptHere {
                MacSection {
                    AskBeforeUnpinningRow(
                        configStore: configStore,
                        set: onAskBeforeUnpinning
                    )
                } header: {
                    Text("Pinned")
                } footer: {
                    VStack(alignment: .leading, spacing: ThemeSpace.related) {
                        Text(
                            "Pinned releases stay whole on this Mac to play offline, and do not count toward the cache."
                        )
                        PinnedLocalReleasesNote(
                            deletion: deletion,
                            measured: storage?.beforeReset
                        )
                    }
                }
            }
            BeforeResetSection(
                deletion: deletion,
                measured: storage?.beforeReset,
                hasLocalReleases: !keptHere,
                onDelete: onDeleteBeforeReset
            )
        }
        .formStyle(.settings)
    }
}

/// A storage row's title over its note.
private struct SettingsStorageRowWords: View {
    @CountsBody(SettingsStorageRowWords.self)
    private var countsBody

    let title: LocalizedStringKey
    let note: LocalizedStringKey

    var body: some View {
        VStack(alignment: .leading, spacing: ThemeSpace.inline) {
            Text(title)
            Text(note)
                .themeText(.detail)
                .foregroundStyle(Theme.textSecondary)
        }
        .countsLayout(countsBody)
    }
}

/// The note that closes the pane, under its last section.
private struct LocalReleasesNote: View {
    @CountsBody(LocalReleasesNote.self)
    private var countsBody

    var body: some View {
        Text(
            "Local releases stay in your folders, and bae does not count them here."
        )
        .countsLayout(countsBody)
    }
}

/// The size of the data from before a reset that the pane shows: what a
/// running deletion was confirmed for, whose start takes the data off the
/// measurement, else what the measurement holds.
@MainActor
private func shownBeforeReset(
    _ deletion: DeviceStorageStore,
    measured: UInt64?
) -> UInt64? {
    deletion.deletingBeforeReset ?? measured
}

/// The closing note under the Pinned section, while no section of the data
/// from before a reset follows it.
private struct PinnedLocalReleasesNote: View {
    @CountsBody(PinnedLocalReleasesNote.self)
    private var countsBody

    let deletion: DeviceStorageStore
    let measured: UInt64?

    var body: some View {
        // swiftlint:disable:next redundant_discardable_let
        let _ = countsBody
        if shownBeforeReset(deletion, measured: measured) == nil {
            LocalReleasesNote()
        }
    }
}

/// The data a reset left behind, with its Delete button, or the ring of its
/// deletion while one runs. A deletion starting or ending runs this view and
/// not the pane around it.
private struct BeforeResetSection: View {
    @CountsBody(BeforeResetSection.self)
    private var countsBody

    let deletion: DeviceStorageStore
    let measured: UInt64?
    /// Releases can be local to this Mac, which the section's note is about.
    let hasLocalReleases: Bool
    let onDelete: (UInt64) -> Void

    var body: some View {
        // swiftlint:disable:next redundant_discardable_let
        let _ = countsBody
        if let size = shownBeforeReset(deletion, measured: measured) {
            MacSection {
                MacRow {
                    if deletion.deletingBeforeReset == nil {
                        MacButton("Delete…", action: { onDelete(size) })
                            .destructive()
                    }
                    else {
                        MacProgressRing(
                            .followed(
                                deletion.deletionShare,
                                turnsWithoutShare: true
                            ),
                            name: String(localized: "Old library")
                        )
                    }
                } label: {
                    SettingsStorageRowWords(
                        title: "Old library",
                        note:
                            "bae kept the library as it was on this Mac. Nothing uses it."
                    )
                }
            } header: {
                Text("From before the reset")
            } footer: {
                if hasLocalReleases { LocalReleasesNote() }
            }
        }
    }
}

/// The Ask before unpinning switch. It reads the setting itself, so a change
/// of the config runs this view and not the pane around it.
private struct AskBeforeUnpinningRow: View {
    @CountsBody(AskBeforeUnpinningRow.self)
    private var countsBody

    let configStore: ConfigStore
    let set: @MainActor (Bool) -> Void

    var body: some View {
        // swiftlint:disable:next redundant_discardable_let
        let _ = countsBody
        SettingToggleRow(
            title: "Ask before unpinning",
            note: "Unpinning removes a release’s files from this Mac at once.",
            isOn: configStore.config.askBeforeUnpinning,
            set: set
        )
    }
}
