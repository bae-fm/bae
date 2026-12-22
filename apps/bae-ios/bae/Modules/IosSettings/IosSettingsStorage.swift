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
/// release list), Ask before unpinning and, while a reset's data is here,
/// its deletion. Nothing shows under the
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
    @Environment(ConfigStore.self)
    private var configStore
    @Environment(Downloads.self)
    private var downloads
    @Environment(SessionMessages.self)
    private var messages
    @Environment(\.commandCount)
    private var commandCount

    @State
    private var isChoosingLimit = false
    @State
    private var isAskingDelete = false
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
                    IosRow(
                        Text("Ask before unpinning"),
                        subtitle: Text(
                            "Unpinning removes a release’s files from this iPhone at once"
                        )
                    ) {
                        IosSwitch(Text("Ask before unpinning"), isOn: asksBeforeUnpinning)
                    }
                }
            }
            .navigationDestination(isPresented: $isOpeningReleases) {
                IosStorageReleases(back: Text("Storage"))
            }
            if let beforeReset = storage.beforeReset {
                IosSection(Text("From before the reset")) {
                    IosList {
                        IosRow(
                            Text("Delete this data"),
                            subtitle: Text("\(beforeReset.fileSizeText) · nothing uses it"),
                            look: .destructive,
                            press: .runs { isAskingDelete = true }
                        )
                        .confirmation(
                            IosConfirmation(
                                Text("Delete this data?"),
                                message: Text(
                                    "bae will delete \(beforeReset.fileSizeText) from this iPhone. You cannot get this data back. Your library stays as it is."
                                ),
                                confirm: Text("Delete"),
                                isPresented: $isAskingDelete
                            ) {
                                UnansweredCommand.task(counting: commandCount) {
                                    await store.deleteDataFromBeforeReset()
                                }
                            }
                        )
                    }
                }
            }
        }
        .countsLayout(countsBody)
    }

    private var cacheNote: Text {
        Text(
            "bae keeps tracks you played from the cloud, covers and pictures here, and downloads them again when you play or open them."
        )
    }

    private var asksBeforeUnpinning: Binding<Bool> {
        Binding(
            get: { configStore.config.askBeforeUnpinning },
            set: { asks in
                messages.perform("set ask before unpinning") {
                    try await downloads.setAskBeforeUnpinning(asks)
                }
            }
        )
    }
}
