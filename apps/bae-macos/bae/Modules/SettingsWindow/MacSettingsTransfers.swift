import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import MacServices
import SwiftUI
import os.log

private let logger = Logger.bae("TransfersSettings")

/// Which transfers the person paused, as the Settings sidebar flags them.
enum PausedTransfers {
    case uploads, downloads, both

    /// What is paused, or nil when nothing is known to be: `downloads` is nil
    /// before core says whether they are.
    init?(uploads: Bool, downloads: Bool?) {
        switch (uploads, downloads) {
        case (true, true?): self = .both
        case (true, false?), (true, nil): self = .uploads
        case (false, true?): self = .downloads
        case (false, false?), (false, nil): return nil
        }
    }

    var arrow: String {
        switch self {
        case .uploads: "\u{2191}"
        case .downloads: "\u{2193}"
        case .both: "\u{21C5}"
        }
    }

    var accessibilityLabel: LocalizedStringKey {
        switch self {
        case .uploads: "Uploads paused"
        case .downloads: "Downloads paused"
        case .both: "Uploads and downloads paused"
        }
    }
}

/// Pausing the transfers this device makes, and how many files move to and
/// from cloud storage at once, set per device.
struct MacSettingsTransfers: View {
    @CountsBody(MacSettingsTransfers.self)
    private var countsBody

    @Environment(ConfigStore.self)
    private var configStore
    @Environment(Downloads.self)
    private var downloads
    @Environment(DownloadStore.self)
    private var downloadStore
    @Environment(OutboxStore.self)
    private var outboxStore
    @Environment(Sync.self)
    private var sync
    @Environment(UiStore.self)
    private var uiStore
    @Environment(\.commandCount)
    private var commandCount

    var body: some View {
        SettingsPane(.transfers) {
            Form {
                MacSection {
                    MacRow("Pause uploads") {
                        PauseSwitch(
                            "Pause uploads",
                            store: outboxStore,
                            isPaused: \.uploadsPaused.read,
                            set: { paused in
                                setPaused(
                                    paused,
                                    through: sync.setSyncPaused,
                                    failure: "upload pause"
                                )
                            }
                        )
                    }
                    MacRow("Pause downloads") {
                        PauseSwitch(
                            "Pause downloads",
                            store: downloadStore,
                            isPaused: \.downloadsPaused,
                            set: { paused in
                                setPaused(
                                    paused,
                                    through: downloads.setDownloadsPaused,
                                    failure: "download pause"
                                )
                            }
                        )
                    }
                } footer: {
                    Text(
                        "Paused files keep their place and continue when you resume. Changes to the library still sync."
                    )
                }

                MacSection {
                    control(
                        label: "Uploads at once",
                        value: configStore.config.maxConcurrentUploads,
                        setValue: sync.setMaxConcurrentUploads
                    )
                    control(
                        label: "Downloads at once",
                        value: configStore.config.maxConcurrentDownloads,
                        setValue: downloads.setMaxConcurrentDownloads
                    )
                } footer: {
                    Text(
                        "How many files upload to the cloud at once after an import, and how many download at once. Downloads are pinning and moving to This Mac; they share this limit and Pause downloads."
                    )
                }
            }
            .formStyle(.settings)
        }
        .countsLayout(countsBody)
    }

    /// Asks for the pause a switch is turned to.
    private func setPaused(
        _ paused: Bool,
        through set: @escaping @Sendable (Bool) async throws -> Void,
        failure: String
    ) {
        UnansweredCommand.task(counting: commandCount) {
            do { try await set(paused) }
            catch {
                logger.error(
                    "Failed to set \(failure): \(String(reflecting: error))"
                )
                uiStore.showError(error)
            }
        }
    }

    private func control(
        label: LocalizedStringKey,
        value: UInt32,
        setValue: @escaping @Sendable (UInt32) async throws -> Void
    ) -> some View {
        TransferConcurrencyPicker(
            title: label,
            value: value,
            limit: configStore.config.maxConcurrentTransfers,
            setValue: setValue,
            showError: { uiStore.showError($0) }
        )
    }
}

extension Bool {
    /// A flag a store holds from the start, as `PauseSwitch` takes it: a key
    /// path to a `Bool` doesn't convert to one to a `Bool?`.
    fileprivate var read: Bool? { self }
}

/// A pause switch that reads its own flag, so a change of the pause runs this
/// view and not the pane around it. It shows no switch while the flag is nil,
/// before core says whether the transfers are paused.
private struct PauseSwitch<Store: AnyObject>: View {
    @CountsBody(PauseSwitch.self)
    private var countsBody

    @State
    private var action = LatestActionSlot<@MainActor (Bool) -> Void>()

    private let title: LocalizedStringKey
    private let store: Store
    private let isPaused: KeyPath<Store, Bool?>
    private let set: @MainActor (Bool) -> Void

    init(
        _ title: LocalizedStringKey,
        store: Store,
        isPaused: KeyPath<Store, Bool?>,
        set: @escaping @MainActor (Bool) -> Void
    ) {
        self.title = title
        self.store = store
        self.isPaused = isPaused
        self.set = set
    }

    var body: some View {
        // swiftlint:disable:next redundant_discardable_let
        let _ = countsBody
        if let isOn = store[keyPath: isPaused] {
            MacSwitch(title, isOn: isOn, set: action.keep(set))
        }
    }
}
