import BaeKit
import SwiftUI

/// Storage: what this iPhone keeps for the open library, which it follows
/// while it shows, with Clear cache, Keep up to, Ask before unpinning and,
/// while a reset's data is here, its deletion. Nothing shows under the bar
/// before the first measurement, and a failed measurement replaces the
/// lists with why, and Retry.
struct StorageScreen: View {
    let back: Text

    @Environment(SettingsCalls.self)
    private var calls

    @State
    private var storage = SettingsRead<BridgeDeviceStorage>("device storage")

    var body: some View {
        IosScreen(Text("Storage"), back: back) {
            GeometryReader { screen in
                ScrollView {
                    switch storage.state {
                    case .loading:
                        EmptyView()
                    case .loaded(let measured):
                        StorageLists(storage: measured)
                    case .failed(let error):
                        SettingsReadFailure(error: error, retry: storage.retry)
                    }
                }
                .environment(\.iosScreenRemainingHeight, screen.size.height)
            }
        }
        .task(id: storage.attempt) {
            await storage.follow(calls.deviceStorage)
        }
    }
}

/// The Storage page's lists, over what core measured.
private struct StorageLists: View {
    let storage: BridgeDeviceStorage

    @Environment(SettingsCalls.self)
    private var calls
    @Environment(ConfigStore.self)
    private var configStore
    @Environment(Downloads.self)
    private var downloads
    @Environment(SessionMessages.self)
    private var messages

    @State
    private var isChoosingLimit = false
    @State
    private var isAskingDelete = false

    var body: some View {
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
                        messages.perform("clear cache") { try await calls.clearCache() }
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
                    messages.perform("set cache limit") {
                        try await calls.setCacheLimit(limit.choice)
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
                IosRow(
                    Text("Ask before unpinning"),
                    subtitle: Text("Unpinning removes a release’s files from this iPhone at once")
                ) {
                    IosSwitch(Text("Ask before unpinning"), isOn: asksBeforeUnpinning)
                }
            }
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
                }
            }
            .confirmationDialog(
                Text("Delete this data?"),
                isPresented: $isAskingDelete,
                titleVisibility: .visible
            ) {
                Button("Delete", role: .destructive) {
                    messages.perform("delete data from before the reset") {
                        try await calls.deleteDataFromBeforeReset()
                    }
                }
            } message: {
                Text(
                    "bae will delete \(beforeReset.fileSizeText) from this iPhone. You cannot get this data back. Your library stays as it is."
                )
            }
        }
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
