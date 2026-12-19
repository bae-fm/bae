import BaeKit
import BaeKitServices
import BaeKitViews
import IosComponents
import IosServices
import SwiftUI

/// Transfers: whether pins wait for Wi-Fi, which core holds with coven's
/// setting, then how many pins run at once, opening its choices from 1 up to
/// the limit core gives. An iPhone never uploads release files, so there is
/// no pause.
struct TransfersScreen: View {
    @CountsBody(TransfersScreen.self)
    private var countsBody

    let back: Text

    @Environment(SettingsCalls.self)
    private var calls
    @Environment(ConfigStore.self)
    private var configStore
    @Environment(SessionMessages.self)
    private var messages
    @Environment(Downloads.self)
    private var downloads

    @State
    private var unmeteredOnly = SettingsRead<Bool>("Wi-Fi only")
    @State
    private var isChoosing = false

    var body: some View {
        IosScreen(Text("Transfers"), back: back) {
            ScrollView {
                VStack(spacing: 0) {
                    IosSection(
                        note: Text(
                            "Pinned releases wait for Wi-Fi. Playing a track that is not pinned still uses mobile data."
                        )
                    ) {
                        IosList {
                            wifiOnlyRow
                        }
                    }
                    IosSection(note: Text("How many files are pinned at once.")) {
                        IosList {
                            IosRow(
                                Text("Pins at once"),
                                value: Text(verbatim: pinsAtOnce.formatted()),
                                press: .opens { isChoosing = true }
                            )
                        }
                    }
                }
            }
        }
        .navigationDestination(isPresented: $isChoosing) {
            SettingsChoiceScreen(
                title: Text("Pins at once"),
                back: Text("Transfers"),
                choices: Array(1...configStore.config.maxConcurrentTransfers),
                chosen: pinsAtOnce,
                note: Text("How many files are pinned at once."),
                words: { Text(verbatim: $0.formatted()) },
                choose: { count in
                    messages.perform("set download concurrency") {
                        try await downloads.setMaxConcurrentDownloads(count)
                    }
                }
            )
        }
        .task {
            await unmeteredOnly.follow(calls.unmeteredOnly)
        }
        .countsLayout(countsBody)
    }

    private var pinsAtOnce: UInt32 { configStore.config.maxConcurrentDownloads }

    /// Pin over Wi-Fi only with its switch, or why whether it is on can't
    /// be told; with no switch before its first read.
    @ViewBuilder
    private var wifiOnlyRow: some View {
        switch unmeteredOnly.state {
        case .loading:
            IosRow(Text("Pin over Wi-Fi only"))
        case .loaded(let isOn):
            IosRow(Text("Pin over Wi-Fi only")) {
                IosSwitch(
                    Text("Pin over Wi-Fi only"),
                    isOn: Binding(
                        get: { isOn },
                        set: { on in
                            messages.perform("set Wi-Fi only") {
                                try await calls.setUnmeteredOnly(on)
                            }
                        }
                    )
                )
            }
        case .failed(let error):
            IosRow(Text("Pin over Wi-Fi only"), subtitle: Text(verbatim: error.line), tone: .danger)
        }
    }
}
