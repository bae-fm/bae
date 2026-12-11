import BaeKit
import BaeKitServices
import BaeKitViews
import MacServices
import SwiftUI

/// Add Discogs Key..., beside the first-import actions of an empty library
/// and an empty Import tab. It opens Settings on the Import pane, as the Find
/// online Discogs bar's Open settings does: the key is entered under the
/// Discogs source switch there, and its field takes focus while no key is
/// stored.
///
/// Present while core says Discogs can't be used — no key, or one Discogs
/// rejected — the same condition the Find online bar shows on. Saving a key
/// changes the config core sends, so the button goes as soon as it is saved.
public struct AddDiscogsKeyButton: View {

    public init() {}
    @CountsBody(AddDiscogsKeyButton.self)
    private var countsBody

    @Environment(ConfigStore.self)
    private var configStore
    @Environment(SettingsNavigation.self)
    private var settingsNavigation
    @Environment(\.openSettingsWindow)
    private var openSettings

    public var body: some View {
        Group {
            if !configStore.config.discogsUsable {
                MacButton(
                    "Add \(bridgeCatalogName(catalog: .discogs)) key…"
                ) {
                    Self.openKeySettings(
                        navigation: settingsNavigation,
                        openSettings: openSettings
                    )
                }
            }
        }
        .countsLayout(countsBody)
    }

    /// What pressing the button does: open Settings on the Import pane,
    /// where the key is entered.
    static func openKeySettings(
        navigation: SettingsNavigation,
        openSettings: OpenSettingsWindowAction
    ) {
        navigation.open(.importing, present: { openSettings() })
    }
}
