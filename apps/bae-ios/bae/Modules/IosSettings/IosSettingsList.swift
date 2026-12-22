import BaeKit
import BaeKitServices
import BaeKitViews
import IosComponents
import IosServices
import SwiftUI

/// Settings, which the person's menu and the More menu open: one list of
/// rows that open its pages, each with where its setting stands under its
/// title. Settings offers no library switch: the More menu's Libraries
/// switches.
public struct IosSettingsList: View {
    @CountsBody(IosSettingsList.self)
    private var countsBody

    let back: Text

    @Environment(SettingsCalls.self)
    private var calls
    @Environment(\.openLibraryRoute)
    private var open
    @Environment(ConfigStore.self)
    private var configStore
    @Environment(SyncStatusStore.self)
    private var syncStatus
    @Environment(DeviceStorageStore.self)
    private var deviceStorage
    private var appearance = AppearancePreferences()
    @AppStorage(RestorePlayback.key)
    private var restoresOnLaunch = RestorePlayback.standard

    @State
    private var libraryName = SettingsRead<String>("library name")

    public init(back: Text) {
        self.back = back
    }

    public var body: some View {
        IosScreen(Text("Settings"), back: back) {
            ScrollView {
                IosSection {
                    IosList {
                        ForEach(SettingsPage.allCases, id: \.self) { page in
                            IosRow(
                                page.title,
                                subtitle: summary(page).map { Text(verbatim: $0) },
                                press: .opens { open(.settingsPage(page)) }
                            )
                        }
                    }
                }
            }
        }
        .task { await libraryName.follow(calls.libraryName) }
        .task { await deviceStorage.follow() }
        .countsLayout(countsBody)
    }

    private func summary(_ page: SettingsPage) -> String? {
        switch page {
        case .appearance:
            FactList.joined([
                appearance.mode.title, appearance.tone.title, appearance.accent.title,
            ])
        case .library:
            libraryLine
        case .playback:
            playbackLine
        case .transfers:
            String(localized: "\(Int(configStore.config.maxConcurrentDownloads)) pins at once")
        case .storage:
            deviceStorage.storage.map {
                String(localized: "\($0.total.fileSizeText) on this iPhone")
            }
        case .about:
            String(localized: "Version \(AppVersion.shown)")
        }
    }

    /// The library's name and its sync state's words, whichever has been
    /// read so far; none before either has.
    private var libraryLine: String? {
        let sync: String? =
            syncStatus.unreadable
            ? String(localized: "Could not read sync status")
            : syncStatus.shown?.statusLine
        let line = FactList.joined([libraryName.value, sync])
        return line.isEmpty ? nil : line
    }

    /// Pausing between sides and restoring on launch, each while on, or Off.
    private var playbackLine: String {
        var words: [String?] = []
        if configStore.config.pauseBetweenSides {
            words.append(String(localized: "Pauses between sides"))
        }
        if restoresOnLaunch {
            words.append(String(localized: "Restores on launch"))
        }
        return words.isEmpty ? String(localized: "Off") : FactList.joined(words)
    }
}

/// The version of bae installed, as its bundle states it.
enum AppVersion {
    static var shown: String {
        guard let version = Bundle.main.infoDictionary?["CFBundleShortVersionString"] as? String
        else {
            preconditionFailure("the app's Info.plist states its version")
        }
        return version
    }
}
