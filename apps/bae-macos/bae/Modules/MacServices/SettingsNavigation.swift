import SwiftUI

/// The pages, in the order the sidebar lists them (`allCases`): what the app
/// looks like, then the library it holds, then playing from it, then the
/// files that move to and from storage, then what this Mac keeps of them,
/// then getting releases in and out, then the servers and automation around
/// it, then the app itself.
public enum SettingsPage: Hashable, CaseIterable {
    case appearance, library, playback, transfers, storage, `import`, saveAs,
        subsonic, automation, about

    /// The pages of a library, in the sidebar's order. A library that this Mac
    /// keeps moves no album to or from storage, so it has no Transfers.
    public static func pages(keptHere: Bool) -> [SettingsPage] {
        allCases.filter { !(keptHere && $0 == .transfers) }
    }

    public var title: LocalizedStringKey {
        switch self {
        case .appearance: "Appearance"
        case .library: "Library"
        case .playback: "Playback"
        case .import: "Import"
        case .saveAs: "Save as"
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
public final class SettingsNavigation {
    public init() {}

    public var selectedPage: SettingsPage = .appearance

    public func open(_ page: SettingsPage, present: () -> Void) {
        selectedPage = page
        present()
    }

    /// Moves the chosen page `step` pages down `pages`, the sidebar's list,
    /// stopping at its ends.
    public func step(by step: Int, in pages: [SettingsPage]) {
        guard let index = pages.firstIndex(of: selectedPage) else {
            preconditionFailure("the sidebar lists the chosen page")
        }
        selectedPage = pages[min(max(index + step, 0), pages.count - 1)]
    }
}
