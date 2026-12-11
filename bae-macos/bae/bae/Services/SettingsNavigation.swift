import SwiftUI

/// The panes, in the order the sidebar lists them (`allCases`): what the app
/// looks like, then the library it holds, then playing from it, then the
/// files that move to and from storage, then what this Mac keeps of them,
/// then getting releases in and out, then the servers and automation around
/// it, then the app itself.
enum SettingsTab: Hashable, CaseIterable {
    case appearance, library, playback, transfers, storage, importing, formats,
        subsonic, automation, about

    var title: LocalizedStringKey {
        switch self {
        case .appearance: "Appearance"
        case .library: "Library"
        case .playback: "Playback"
        case .importing: "Import"
        case .formats: "Save as"
        case .transfers: "Transfers"
        case .storage: "Storage"
        case .subsonic: "Subsonic"
        case .automation: "Automation"
        case .about: "About"
        }
    }
}

@MainActor
@Observable
final class SettingsNavigation {
    var selectedTab: SettingsTab = .appearance

    func open(_ tab: SettingsTab, present: () -> Void) {
        selectedTab = tab
        present()
    }

    /// Moves the chosen pane `step` panes down the sidebar's list, stopping at
    /// its ends.
    func step(by step: Int) {
        let tabs = SettingsTab.allCases
        guard let index = tabs.firstIndex(of: selectedTab) else {
            preconditionFailure("SettingsTab.allCases holds every tab")
        }
        selectedTab = tabs[min(max(index + step, 0), tabs.count - 1)]
    }
}
