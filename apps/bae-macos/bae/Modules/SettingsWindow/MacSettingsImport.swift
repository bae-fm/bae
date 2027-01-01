import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import MacServices
import ReleaseEditing
import SwiftUI

/// Import metadata defaults and where bae looks albums up; every control
/// writes through core and redraws from config. A build with mirrors has a
/// menu of the servers of each catalog, and a build without them has one
/// switch for each catalog.
struct MacSettingsImport: View {
    @CountsBody(MacSettingsImport.self)
    private var countsBody

    @Environment(Importer.self)
    private var importer
    @Environment(UiStore.self)
    private var uiStore
    @Environment(\.commandCount)
    private var commandCount

    /// Set while the person is asked to confirm turning Discogs off, which
    /// clears its saved key.
    @State
    private var isAskingToTurnDiscogsOff = false
    /// Keeps its identity, so that the switches are left as they are while the
    /// question shows.
    @State
    private var ask = LatestActionSlot<@MainActor () -> Void>()

    // The pane reads nothing of the config, and its views hand their boxes
    // values that compare, so that a setting that arrives runs the views that
    // read it and leaves a box that draws nothing new as it is.
    var body: some View {
        SettingsPane(.import) {
            Form {
                MacImportCatalogs(
                    askToTurnDiscogsOff: ask.keep {
                        isAskingToTurnDiscogsOff = true
                    }
                )
                MacImportWhenIdentifiedSection()
            }
            .formStyle(.settings)
        }
        .macAlert(isPresented: $isAskingToTurnDiscogsOff) {
            TurnOffDiscogsConfirmation.alert {
                turnDiscogsOff()
            }
        }
        .countsLayout(countsBody)
    }

    private func turnDiscogsOff() {
        writeSetting(counting: commandCount, showingErrorsIn: uiStore) {
            try await importer.setCatalogEnabled(.discogs, false)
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

/// Identify automatically, then where bae looks albums up.
private struct MacImportCatalogs: View {
    @CountsBody(MacImportCatalogs.self)
    private var countsBody

    @Environment(ConfigStore.self)
    private var configStore
    @Environment(Importer.self)
    private var importer
    @Environment(UiStore.self)
    private var uiStore
    @Environment(\.commandCount)
    private var commandCount

    /// Asks before Discogs is turned off.
    let askToTurnDiscogsOff: LatestAction<@MainActor () -> Void>

    /// The rows' actions keep their identity, so that a box whose values stay
    /// as they were is left as it is.
    @State
    private var identifying = LatestActionSlot<@MainActor (Bool) -> Void>()
    @State
    private var picking = LatestActionSlot<MacCatalogServerSection.Pick>()

    var body: some View {
        // swiftlint:disable:next redundant_discardable_let
        let _ = countsBody
        if configStore.config.hasMirrors {
            serverMenus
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

    /// Identify automatically, then a box for each catalog's server.
    @ViewBuilder
    private var serverMenus: some View {
        MacSection {
            identifyRow
        }
        ForEach(configStore.config.lookupCatalogs, id: \.catalog) { setting in
            MacCatalogServerSection(
                catalog: setting.catalog,
                server: serverPicked(setting),
                pick: picking.keep(pickServer)
            )
        }
    }

    private func serverPicked(_ setting: BridgeLookupCatalogSetting)
        -> BridgeCatalogServer
    {
        guard let server = setting.server else {
            preconditionFailure("a build with mirrors asks every catalog")
        }
        return server
    }

    /// Identify automatically and each catalog's switch in one box, with
    /// Discogs's key under the Discogs switch while it is on.
    private var catalogSwitches: some View {
        MacSection {
            identifyRow
            ForEach(configStore.config.lookupCatalogs, id: \.catalog) {
                setting in
                catalogSwitch(setting)
                if setting.catalog == .discogs, setting.server != nil {
                    // The key belongs to the Discogs switch above it.
                    MacNested {
                        DiscogsKeySection(hasOwnRow: false)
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

    private func catalogSwitch(_ setting: BridgeLookupCatalogSetting)
        -> some View
    {
        let title: LocalizedStringKey =
            "Search \(bridgeLookupCatalogName(catalog: setting.catalog))"
        let isOn = setting.server != nil
        let keySaved =
            setting.catalog == .discogs && isOn
            && configStore.config.discogsTokenStatus == .valid
        return SettingToggleRow(
            title: title,
            note: keySaved ? "Key saved" : nil,
            isOn: isOn,
            set: { turn(setting.catalog, $0) },
            canChange: setting.canSwitch
        )
    }

    /// Turns a catalog's switch. Turning Discogs off with a key saved asks
    /// first, since that clears the key.
    private func turn(_ catalog: BridgeLookupCatalog, _ enabled: Bool) {
        let clearsKey =
            !enabled && catalog == .discogs
            && configStore.config.discogsTokenStatus != .notConfigured
        if clearsKey {
            askToTurnDiscogsOff.run()
        }
        else {
            write {
                try await importer.setCatalogEnabled(catalog, enabled)
            }
        }
    }

    private func pickServer(
        _ catalog: BridgeLookupCatalog,
        _ server: BridgeCatalogServer
    ) async throws {
        try await importer.setCatalogServer(catalog, server)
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

/// One catalog's box: the menu of its servers, and discogs.com's key under it
/// while discogs.com is picked. The Discogs box says under it what discogs.com
/// adds to browsing.
private struct MacCatalogServerSection: View {
    @CountsBody(MacCatalogServerSection.self)
    private var countsBody

    @Environment(UiStore.self)
    private var uiStore
    @Environment(\.commandCount)
    private var commandCount

    let catalog: BridgeLookupCatalog
    /// What the library's settings have.
    let server: BridgeCatalogServer
    let pick: LatestAction<Pick>

    /// The server picked while its write runs.
    @State
    private var held: HeldWhileWriting<BridgeCatalogServer>?
    /// Keeps its identity, so that the menu's row is left as it is while its
    /// server is.
    @State
    private var choosing =
        LatestActionSlot<@MainActor (BridgeCatalogServer) -> Void>()

    /// Writes the server the person picks for a catalog.
    typealias Pick =
        @MainActor (BridgeLookupCatalog, BridgeCatalogServer) async throws
        -> Void

    private var shown: BridgeCatalogServer {
        held?.value ?? server
    }

    var body: some View {
        // swiftlint:disable:next redundant_discardable_let
        let _ = countsBody
        MacSection {
            MacCatalogServerRow(
                catalog: catalog,
                server: shown,
                choose: choosing.keep(choose)
            )
            if catalog == .discogs, shown == .official {
                // One view whatever the key's rows are, so that a change of
                // them runs no box of the form again.
                VStack(spacing: 0) {
                    DiscogsKeySection(hasOwnRow: true)
                }
                // A row that holds a field, inset as the other field rows are.
                .settingsRowInset(ThemeSpace.compact)
            }
        } footer: {
            if catalog == .discogs {
                Text(
                    "With discogs.com, you can also browse Discogs’ pictures of albums and people."
                )
            }
        }
    }

    private func choose(_ chosen: BridgeCatalogServer) {
        let send = pick.run
        let catalog = catalog
        HeldWhileWriting.start(&held, holding: chosen)
        UnansweredCommand.task(counting: commandCount) {
            do {
                try await send(catalog, chosen)
            }
            catch {
                uiStore.showError(error)
            }
            HeldWhileWriting.end(&held)
        }
    }
}

/// The menu of the two servers a catalog can be asked at.
private struct MacCatalogServerRow: View {
    @CountsBody(MacCatalogServerRow.self)
    private var countsBody

    let catalog: BridgeLookupCatalog
    let server: BridgeCatalogServer
    let choose: LatestAction<@MainActor (BridgeCatalogServer) -> Void>

    var body: some View {
        MacRow(title) {
            MacPopUpButton(
                title,
                selection: server,
                select: { choose.run($0) }
            ) {
                MacPopUpOption(
                    "bae mirror",
                    value: BridgeCatalogServer.mirror
                )
                MacPopUpOption(
                    verbatim: site,
                    value: BridgeCatalogServer.official
                )
            }
            .fixedSize()
        }
        .countsLayout(countsBody)
    }

    private var title: LocalizedStringKey {
        switch catalog {
        case .musicBrainz: "MusicBrainz server"
        case .discogs: "Discogs server"
        }
    }

    /// The catalog's own site, which is its name in the menu.
    private var site: String {
        switch catalog {
        case .musicBrainz: "musicbrainz.org"
        case .discogs: "discogs.com"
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
        SettingToggleRow(
            title: "Identify automatically",
            note: "bae looks up each new album as soon as you add it.",
            isOn: isOn,
            set: { set.run($0) }
        )
        .countsLayout(countsBody)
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
                destination: configStore.choosesImportDestination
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

/// The alert that asks before Discogs is turned off and its saved key
/// cleared, in a build with no mirrors.
enum TurnOffDiscogsConfirmation {
    /// The alert; Turn off runs `onTurnOff`.
    static func alert(
        onTurnOff: @escaping @MainActor () -> Void
    ) -> (MacAlertWords, [MacAlertButton]) {
        (
            MacAlertWords(
                String(localized: "Turn off Discogs?"),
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
