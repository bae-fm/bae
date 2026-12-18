import AppKit
import Testing

@testable import BaeKitViews
@testable import ShotsHarness
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeTestSupport

/// How a grid test reads what the grid draws and shows the Import section.
extension GridWindow {
    /// Whether a static text reading `words` is drawn wholly inside the grid's
    /// visible area in the last pass.
    func gridShows(_ words: String) throws -> Bool {
        guard let visible = recording.passes().last?.visible else {
            return false
        }
        return try texts()
            .contains {
                $0.text == words && visible.contains($0.frame)
            }
    }
}

extension GridWindow {
    /// Shows the Import section by pressing its tab, and waits until the
    /// app has settled with it shown.
    func showImport() async throws {
        try press("Import", as: .tab)
        try await settled("the Import section to show") {
            target.uiStore.activeSection == .importing
        }
    }
}
