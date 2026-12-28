import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import IosComponents
import IosServices
import IosStorage
import SwiftUI

/// Storage: what this iPhone keeps for the open library, which it follows
/// while it shows, with Clear cache, Keep up to, Releases (which opens the
/// release list), Ask before unpinning and, while a reset's data is here or
/// its deletion runs, its deletion. Nothing shows under the
/// title before the first measurement, and a failed measurement replaces
/// the lists with why, and Retry.
struct IosSettingsStorage: View {
    @CountsBody(IosSettingsStorage.self)
    private var countsBody

    let back: Text

    @Environment(DeviceStorageStore.self)
    private var store

    var body: some View {
        IosScreen(Text("Storage"), back: back) {
            GeometryReader { _ in
                ScrollView {
                    switch store.measurement {
                    case .loading:
                        EmptyView()
                    case .loaded(let storage):
                        StorageLists(storage: storage)
                    case .failed(let error):
                        SettingsReadFailure(error: error, retry: store.retry)
                    }
                }
                .iosFillsScrollView()
            }
        }
        .task { await store.follow() }
        .countsLayout(countsBody)
    }
}

/// The Storage page's lists, over what core measured.
private struct StorageLists: View {
    @CountsBody(StorageLists.self)
    private var countsBody

    let storage: BridgeDeviceStorage

    @Environment(DeviceStorageStore.self)
    private var store
    @Environment(\.commandCount)
    private var commandCount

    @State
    private var isChoosingLimit = false
    @State
    private var isOpeningReleases = false

    var body: some View {
        VStack(spacing: 0) {
            IosSection {
                IosList {
                    IosStorageUsage(usage: StorageUsage(storage))
                }
            }
            IosSection(Text("Cache"), note: cacheNote) {
                IosList {
                    IosRow(
                        Text("Clear cache"),
                        value: Text(verbatim: storage.cache.fileSizeText),
                        look: .action,
                        press: .runs {
                            UnansweredCommand.task(counting: commandCount) {
                                await store.clearCache()
                            }
                        },
                        off: !storage.canClearCache
                    )
                    IosRow(
                        Text("Keep up to"),
                        value: Text(verbatim: storage.cacheLimit.bytes.fileSizeText),
                        press: .opens { isChoosingLimit = true }
                    )
                }
            }
            .navigationDestination(isPresented: $isChoosingLimit) {
                SettingsChoiceScreen(
                    title: Text("Keep up to"),
                    back: Text("Storage"),
                    choices: storage.cacheLimits,
                    chosen: storage.cacheLimit,
                    note: cacheNote,
                    words: { Text(verbatim: $0.bytes.fileSizeText) },
                    choose: { limit in
                        UnansweredCommand.task(counting: commandCount) {
                            await store.setCacheLimit(limit.choice)
                        }
                    }
                )
            }
            IosSection(
                Text("Pinned"),
                note: Text(
                    "Pinned releases stay whole on this iPhone to play offline, and do not count toward the cache."
                )
            ) {
                IosList {
                    IosRow(Text("Releases"), press: .opens { isOpeningReleases = true })
                    AskBeforeUnpinningRow()
                }
            }
            .navigationDestination(isPresented: $isOpeningReleases) {
                IosStorageReleases(back: Text("Storage"))
            }
            BeforeResetSection()
        }
        .countsLayout(countsBody)
    }

    private var cacheNote: Text {
        Text(
            "bae keeps tracks you played from the cloud, covers and pictures here, and downloads them again when you play or open them."
        )
    }
}

/// The *Ask before unpinning* row and its switch. A view of its own, which
/// takes nothing from the measurement, so that a new measurement runs neither
/// it nor its switch.
private struct AskBeforeUnpinningRow: View {
    @CountsBody(AskBeforeUnpinningRow.self)
    private var countsBody

    @Environment(ConfigStore.self)
    private var configStore
    @Environment(Downloads.self)
    private var downloads
    @Environment(SessionMessages.self)
    private var messages

    @State
    private var setAsks = LatestActionSlot<@MainActor (Bool) -> Void>()

    var body: some View {
        IosRow(
            Text("Ask before unpinning"),
            subtitle: Text(
                "Unpinning removes a release’s files from this iPhone at once"
            )
        ) {
            IosSwitch(
                Text("Ask before unpinning"),
                isOn: configStore.config.askBeforeUnpinning,
                set: setAsks.keep(setAsksBeforeUnpinning)
            )
        }
        .countsLayout(countsBody)
    }

    private func setAsksBeforeUnpinning(_ asks: Bool) {
        messages.perform("set ask before unpinning") {
            try await downloads.setAskBeforeUnpinning(asks)
        }
    }
}

/// The data a reset left behind, with *Delete this data*, or, while its
/// deletion runs, the row off with the deletion's ring. A deletion starting or
/// ending runs this view and not the lists around it.
private struct BeforeResetSection: View {
    @CountsBody(BeforeResetSection.self)
    private var countsBody

    @Environment(DeviceStorageStore.self)
    private var store

    var body: some View {
        // swiftlint:disable:next redundant_discardable_let
        let _ = countsBody
        // The section stays while a deletion runs, whose start takes the old
        // data off the measurement. The measurement is read here, and only
        // while no deletion runs, so that a new one does not run this view
        // during a deletion.
        if let size = store.deletingBeforeReset ?? store.storage?.beforeReset {
            IosSection(Text("From before the reset")) {
                IosList {
                    if store.deletingBeforeReset == nil {
                        DeleteBeforeResetRow(size: size)
                    }
                    else {
                        deletingRow(size)
                    }
                }
            }
        }
    }

    /// The row while the deletion runs: its button off, with the deletion's
    /// ring at its end.
    private func deletingRow(_ size: UInt64) -> some View {
        IosRow(
            Text("Delete this data"),
            subtitle: beforeResetUnused(size),
            look: .destructive,
            // The row is a button that is off, so its press never runs.
            press: .runs {},
            off: true
        ) {
            // VoiceOver reads the ring, which is decoration, as the wait it
            // shows.
            IosProgressRing(
                .followed(store.deletionShare, turnsWithoutShare: true)
            )
            .accessibilityRepresentation {
                ProgressView {
                    Text("Loading")
                }
            }
        }
    }
}

/// *Delete this data*, which asks before bae deletes the `size` bytes. The
/// question's state is here, so that it opening or closing runs this row and
/// not the section around it.
private struct DeleteBeforeResetRow: View {
    @CountsBody(DeleteBeforeResetRow.self)
    private var countsBody

    let size: UInt64

    @Environment(DeviceStorageStore.self)
    private var store
    @Environment(\.commandCount)
    private var commandCount

    @State
    private var isAskingDelete = false

    var body: some View {
        IosRow(
            Text("Delete this data"),
            subtitle: beforeResetUnused(size),
            look: .destructive,
            press: .runs { isAskingDelete = true }
        )
        .confirmation(
            IosConfirmation(
                Text("Delete this data?"),
                message: Text(
                    "bae will delete \(size.fileSizeText) from this iPhone. You cannot get this data back. Your library stays as it is."
                ),
                confirm: Text("Delete"),
                isPresented: $isAskingDelete
            ) {
                UnansweredCommand.task(counting: commandCount) {
                    await store.deleteDataFromBeforeReset(size: size)
                }
            }
        )
        .countsLayout(countsBody)
    }
}

private func beforeResetUnused(_ size: UInt64) -> Text {
    Text("\(size.fileSizeText) · nothing uses it")
}
