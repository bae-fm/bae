import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import MacServices
import ReleaseEditing
import SwiftUI

/// Import metadata defaults and the sources bae looks albums up in; every
/// control writes through core and redraws from config. A build with mirrors
/// lists each catalog's sources, and a build without them has one switch for
/// each catalog.
struct MacSettingsImport: View {
    @CountsBody(MacSettingsImport.self)
    private var countsBody

    @Environment(ConfigStore.self)
    private var configStore
    @Environment(Importer.self)
    private var importer
    @Environment(UiStore.self)
    private var uiStore
    @Environment(\.commandCount)
    private var commandCount

    /// Set while the person is asked to confirm turning discogs.com off, which
    /// clears its saved key.
    @State
    private var confirmsTurningDiscogsOff = false

    var body: some View {
        SettingsPane(.import) {
            Form {
                if hasMirrors {
                    sourceLists
                }
                else {
                    catalogSwitches
                }

                MacSection {
                    SettingToggleRow(
                        title: "Import automatically when identified",
                        note:
                            "bae adds the album to your library once it is sure of the match.",
                        isOn: configStore.config.importWhenIdentified,
                        set: setImportWhenIdentified
                    )
                    if configStore.syncs {
                        MacRow("Import to") {
                            MacImportDestination(
                                destination: configStore.config
                                    .importDestination,
                                select: setImportDestination
                            )
                            .stoppingAlignmentQuestions()
                        }
                        .nested()
                        .disabled(!configStore.config.importWhenIdentified)
                    }
                }
            }
            .formStyle(.settings)
        }
        .macAlert(isPresented: $confirmsTurningDiscogsOff) {
            TurnOffDiscogsConfirmation.alert(besideAMirror: hasMirrors) {
                setSource(.discogs, .official, enabled: false)
            }
        }
        .countsLayout(countsBody)
    }

    /// Whether this build asks mirrors of the catalogs, which core lists
    /// among the sources.
    private var hasMirrors: Bool {
        configStore.config.lookupCatalogs.contains { $0.service == .mirror }
    }

    private var identifyRow: some View {
        SettingToggleRow(
            title: "Identify automatically",
            note: "bae looks up each new album as soon as you add it.",
            isOn: configStore.config.identifyAutomatically,
            set: setIdentifyAutomatically
        )
    }

    /// Identify automatically, then a list of each catalog's sources.
    @ViewBuilder
    private var sourceLists: some View {
        MacSection {
            identifyRow
        } footer: {
            Text(
                "In each list below, bae asks the top one first, and the next if that finds nothing."
            )
        }
        let settings = configStore.config.lookupCatalogs
        ForEach(catalogs, id: \.self) { catalog in
            MacCatalogSources(
                catalog: catalog,
                settings: settings.filter { $0.catalog == catalog },
                keySaved: configStore.config.discogsTokenStatus == .valid,
                turn: turn
            )
        }
    }

    /// The catalogs the settings list, in core's order.
    private var catalogs: [BridgeLookupCatalog] {
        configStore.config.lookupCatalogs.reduce(into: []) {
            catalogs,
            setting in
            if !catalogs.contains(setting.catalog) {
                catalogs.append(setting.catalog)
            }
        }
    }

    /// Identify automatically and each catalog's switch in one box, with
    /// discogs.com's key under the Discogs switch while it is on.
    private var catalogSwitches: some View {
        MacSection {
            identifyRow
            ForEach(configStore.config.lookupCatalogs, id: \.catalog) {
                setting in
                catalogSwitch(setting)
                if setting.catalog == .discogs, isOn(setting) {
                    // The key belongs to the Discogs switch above it.
                    MacNested {
                        DiscogsKeySection()
                    }
                }
            }
        } footer: {
            Text(
                "Searching both MusicBrainz and Discogs helps bae recognise more of your albums automatically."
            )
            MacLinkedText(MacCatalogWords.alone(.musicBrainz))
            MacLinkedText(MacCatalogWords.alone(.discogs))
        }
    }

    private func catalogSwitch(
        _ setting: BridgeLookupCatalogSetting
    ) -> some View {
        let title: LocalizedStringKey =
            "Search \(bridgeLookupCatalogName(catalog: setting.catalog))"
        let keySaved =
            setting.catalog == .discogs && isOn(setting)
            && configStore.config.discogsTokenStatus == .valid
        return SettingToggleRow(
            title: title,
            note: keySaved ? "Key saved" : nil,
            isOn: isOn(setting),
            set: { turn(setting, $0) },
            canChange: setting.canChange
        )
    }

    /// Whether the person has the source switched on, key or no key.
    private func isOn(_ setting: BridgeLookupCatalogSetting) -> Bool {
        setting.availability != .off
    }

    /// Turns a source's switch. Turning discogs.com off with a key saved asks
    /// first, since that clears the key.
    private func turn(_ setting: BridgeLookupCatalogSetting, _ enabled: Bool) {
        let clearsKey =
            !enabled && setting.catalog == .discogs
            && setting.service == .official
            && configStore.config.discogsTokenStatus != .notConfigured
        if clearsKey {
            confirmsTurningDiscogsOff = true
        }
        else {
            setSource(setting.catalog, setting.service, enabled: enabled)
        }
    }

    private func setSource(
        _ catalog: BridgeLookupCatalog,
        _ service: BridgeCatalogService,
        enabled: Bool
    ) {
        write {
            try await importer.setMetadataSourceEnabled(
                catalog,
                service,
                enabled
            )
        }
    }

    private func setImportDestination(
        _ destination: BridgeImportDestination
    ) {
        write { try await importer.setImportDestination(destination) }
    }

    private func setImportWhenIdentified(_ enabled: Bool) {
        write { try await importer.setImportWhenIdentified(enabled) }
    }

    private func write(_ write: @escaping @MainActor () async throws -> Void) {
        UnansweredCommand.task(counting: commandCount) {
            do { try await write() }
            catch { uiStore.showError(error) }
        }
    }

    private func setIdentifyAutomatically(_ enabled: Bool) {
        write { try await importer.setIdentifyAutomatically(enabled) }
    }
}

/// The alert that asks before discogs.com is turned off and its saved key
/// cleared.
enum TurnOffDiscogsConfirmation {
    /// The alert; Turn off runs `onTurnOff`. With a mirror of Discogs, which
    /// bae goes on asking, the title names discogs.com alone.
    static func alert(
        besideAMirror: Bool,
        onTurnOff: @escaping @MainActor () -> Void
    ) -> (MacAlertWords, [MacAlertButton]) {
        (
            MacAlertWords(
                besideAMirror
                    ? String(localized: "Turn off discogs.com?")
                    : String(localized: "Turn off Discogs?"),
                message: String(localized: "bae will delete your saved key.")
            ),
            [
                MacAlertButton(
                    String(localized: "Turn off"),
                    action: onTurnOff
                ),
                MacAlertButton(String(localized: "Cancel"), role: .cancel),
            ]
        )
    }
}
