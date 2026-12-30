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

    @Environment(Importer.self)
    private var importer
    @Environment(UiStore.self)
    private var uiStore
    @Environment(\.commandCount)
    private var commandCount

    /// Set while the person is asked to confirm turning discogs.com off, which
    /// clears its saved key: whether a mirror of Discogs is beside it.
    @State
    private var asksBesideAMirror: Bool?
    /// Keeps its identity, so that the sources are left as they are while the
    /// question shows.
    @State
    private var ask = LatestActionSlot<@MainActor (Bool) -> Void>()

    // The pane reads nothing of the config, and its views hand their boxes
    // values that compare, so that a setting that arrives runs the views that
    // read it and leaves a box that draws nothing new as it is.
    var body: some View {
        SettingsPane(.import) {
            Form {
                MacImportSources(
                    askToTurnDiscogsOff: ask.keep { asksBesideAMirror = $0 }
                )
                MacImportWhenIdentifiedSection()
            }
            .formStyle(.settings)
        }
        .macAlert(isPresented: asks) {
            TurnOffDiscogsConfirmation.alert(
                besideAMirror: asksBesideAMirror == true
            ) {
                turnDiscogsOff()
            }
        }
        .countsLayout(countsBody)
    }

    private var asks: Binding<Bool> {
        Binding(
            get: { asksBesideAMirror != nil },
            set: { if !$0 { asksBesideAMirror = nil } }
        )
    }

    private func turnDiscogsOff() {
        writeSetting(counting: commandCount, showingErrorsIn: uiStore) {
            try await importer.setMetadataSourceEnabled(
                .discogs,
                .official,
                false
            )
        }
    }
}

/// Runs a setting's write, counted with the window's commands; a failure shows
/// in the window.
@MainActor
private func writeSetting(
    counting commandCount: UnansweredCount?,
    showingErrorsIn uiStore: UiStore,
    _ write: @escaping @MainActor () async throws -> Void
) {
    UnansweredCommand.task(counting: commandCount) {
        do { try await write() }
        catch { uiStore.showError(error) }
    }
}

/// Identify automatically and the sources bae looks albums up in.
private struct MacImportSources: View {
    @CountsBody(MacImportSources.self)
    private var countsBody

    @Environment(ConfigStore.self)
    private var configStore
    @Environment(Importer.self)
    private var importer
    @Environment(UiStore.self)
    private var uiStore
    @Environment(\.commandCount)
    private var commandCount

    /// Asks before discogs.com is turned off, told whether a mirror of
    /// Discogs is beside it.
    let askToTurnDiscogsOff: LatestAction<@MainActor (Bool) -> Void>

    /// The rows' actions keep their identity, so that a box whose values stay
    /// as they were is left as it is.
    @State
    private var identifying = LatestActionSlot<@MainActor (Bool) -> Void>()
    @State
    private var turning = LatestActionSlot<MacCatalogSources.Turn>()

    var body: some View {
        // swiftlint:disable:next redundant_discardable_let
        let _ = countsBody
        if configStore.config.hasMirrors {
            sourceLists
        }
        else {
            catalogSwitches
        }
    }

    private var identifyRow: some View {
        MacIdentifyRow(
            isOn: configStore.config.identifyAutomatically,
            set: identifying.keep(setIdentifyAutomatically)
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
        MacCatalogSections(
            catalogs: configStore.config.lookupCatalogs.map(\.catalog),
            turn: turning.keep(turn)
        )
    }

    /// Identify automatically and each catalog's switch in one box, with
    /// discogs.com's key under the Discogs switch while it is on.
    private var catalogSwitches: some View {
        MacSection {
            identifyRow
            ForEach(configStore.config.lookupCatalogs, id: \.catalog) {
                list in
                ForEach(list.sources, id: \.service) { source in
                    catalogSwitch(list.catalog, source)
                    if list.catalog == .discogs, isOn(source) {
                        // The key belongs to the Discogs switch above it.
                        MacNested {
                            DiscogsKeySection()
                        }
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
        _ catalog: BridgeLookupCatalog,
        _ source: BridgeCatalogSource
    ) -> some View {
        let title: LocalizedStringKey =
            "Search \(bridgeLookupCatalogName(catalog: catalog))"
        let keySaved =
            catalog == .discogs && isOn(source)
            && configStore.config.discogsTokenStatus == .valid
        return SettingToggleRow(
            title: title,
            note: keySaved ? "Key saved" : nil,
            isOn: isOn(source),
            set: { turn(catalog, source, $0) },
            canChange: source.canChange
        )
    }

    /// Whether the person has the source switched on, key or no key.
    private func isOn(_ source: BridgeCatalogSource) -> Bool {
        source.availability != .off
    }

    /// Turns a source's switch. Turning discogs.com off with a key saved asks
    /// first, since that clears the key.
    private func turn(
        _ catalog: BridgeLookupCatalog,
        _ source: BridgeCatalogSource,
        _ enabled: Bool
    ) {
        let clearsKey =
            !enabled && catalog == .discogs && source.service == .official
            && configStore.config.discogsTokenStatus != .notConfigured
        if clearsKey {
            askToTurnDiscogsOff.run(configStore.config.hasMirrors)
        }
        else {
            write {
                try await importer.setMetadataSourceEnabled(
                    catalog,
                    source.service,
                    enabled
                )
            }
        }
    }

    private func setIdentifyAutomatically(_ enabled: Bool) {
        write { try await importer.setIdentifyAutomatically(enabled) }
    }

    private func write(_ write: @escaping @MainActor () async throws -> Void) {
        writeSetting(
            counting: commandCount,
            showingErrorsIn: uiStore,
            write
        )
    }
}

/// A section for each catalog's sources.
private struct MacCatalogSections: View {
    @CountsBody(MacCatalogSections.self)
    private var countsBody

    let catalogs: [BridgeLookupCatalog]
    let turn: LatestAction<MacCatalogSources.Turn>

    var body: some View {
        // swiftlint:disable:next redundant_discardable_let
        let _ = countsBody
        ForEach(catalogs, id: \.self) { catalog in
            MacCatalogSources(catalog: catalog, turn: turn)
        }
    }
}

/// The Identify automatically switch.
private struct MacIdentifyRow: View {
    @CountsBody(MacIdentifyRow.self)
    private var countsBody

    let isOn: Bool
    let set: LatestAction<@MainActor (Bool) -> Void>

    var body: some View {
        // swiftlint:disable:next redundant_discardable_let
        let _ = countsBody
        SettingToggleRow(
            title: "Identify automatically",
            note: "bae looks up each new album as soon as you add it.",
            isOn: isOn,
            set: { set.run($0) }
        )
    }
}

/// Import automatically when identified, and where those imports go.
private struct MacImportWhenIdentifiedSection: View {
    @CountsBody(MacImportWhenIdentifiedSection.self)
    private var countsBody

    @Environment(ConfigStore.self)
    private var configStore
    @Environment(Importer.self)
    private var importer
    @Environment(UiStore.self)
    private var uiStore
    @Environment(\.commandCount)
    private var commandCount

    @State
    private var turning = LatestActionSlot<@MainActor (Bool) -> Void>()
    @State
    private var selecting =
        LatestActionSlot<@MainActor (BridgeImportDestination) -> Void>()

    var body: some View {
        // swiftlint:disable:next redundant_discardable_let
        let _ = countsBody
        MacSection {
            MacImportWhenIdentifiedRows(
                isOn: configStore.config.importWhenIdentified,
                destination: configStore.syncs
                    ? configStore.config.importDestination : nil,
                set: turning.keep { enabled in
                    write {
                        try await importer.setImportWhenIdentified(enabled)
                    }
                },
                select: selecting.keep { destination in
                    write {
                        try await importer.setImportDestination(destination)
                    }
                }
            )
        }
    }

    private func write(_ write: @escaping @MainActor () async throws -> Void) {
        writeSetting(
            counting: commandCount,
            showingErrorsIn: uiStore,
            write
        )
    }
}

/// The rows of the section, which take values that compare.
private struct MacImportWhenIdentifiedRows: View {
    @CountsBody(MacImportWhenIdentifiedRows.self)
    private var countsBody

    let isOn: Bool
    /// Where imports go, which a library that syncs chooses.
    let destination: BridgeImportDestination?
    let set: LatestAction<@MainActor (Bool) -> Void>
    let select: LatestAction<@MainActor (BridgeImportDestination) -> Void>

    var body: some View {
        // swiftlint:disable:next redundant_discardable_let
        let _ = countsBody
        SettingToggleRow(
            title: "Import automatically when identified",
            note:
                "bae adds the album to your library once it is sure of the match.",
            isOn: isOn,
            set: { set.run($0) }
        )
        if let destination {
            MacRow("Import to") {
                MacImportDestination(
                    destination: destination,
                    select: { select.run($0) }
                )
                .stoppingAlignmentQuestions()
            }
            .nested()
            .disabled(!isOn)
        }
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
