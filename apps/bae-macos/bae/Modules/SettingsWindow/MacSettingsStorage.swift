import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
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
            onDeleteBeforeReset: { size in
                Task {
                    guard
                        await StorageAlerts.confirms(
                            StorageAlerts.deleteBeforeReset(size: size),
                            asking: asker
                        )
                    else { return }
                    // The question waits for the person, so the command
                    // counts from their answer.
                    await UnansweredCommand.run(counting: commandCount) {
                        await store.deleteDataFromBeforeReset()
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

/// The Storage pane's form. It does nothing itself, and the Ask before
/// unpinning row is the one part of it that reads app state.
struct StorageSettingsForm: View {
    @CountsBody(StorageSettingsForm.self)
    private var countsBody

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
    /// Asks to delete the data from before the reset, whose size is given.
    let onDeleteBeforeReset: (String) -> Void

    var body: some View {
        SettingsPane(.storage) {
            form
        }
        .countsLayout(countsBody)
    }

    private var storage: BridgeDeviceStorage? { measurement.value }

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
                        row(
                            "Cached files",
                            note:
                                "bae keeps tracks you played from the cloud, covers and pictures here, and downloads them again when you play or open them."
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
                    if storage?.beforeReset == nil { localReleasesNote }
                }
            }
            if let beforeReset = storage?.beforeReset {
                MacSection {
                    MacRow {
                        MacButton(
                            "Delete…",
                            action: {
                                onDeleteBeforeReset(beforeReset.fileSizeText)
                            }
                        )
                        .destructive()
                    } label: {
                        row(
                            "Old library",
                            note:
                                "bae kept the library as it was on this Mac. Nothing uses it."
                        )
                    }
                } header: {
                    Text("From before the reset")
                } footer: {
                    localReleasesNote
                }
            }
        }
        .formStyle(.settings)
    }

    private var localReleasesNote: some View {
        Text(
            "Local releases stay in your folders, and bae does not count them here."
        )
    }

    private func row(
        _ title: LocalizedStringKey,
        note: LocalizedStringKey
    ) -> some View {
        VStack(alignment: .leading, spacing: ThemeSpace.inline) {
            Text(title)
            Text(note)
                .themeText(.detail)
                .foregroundStyle(Theme.textSecondary)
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
