import XCTest

@testable import ShotsHarness
@testable import baeTestLimits

extension XCUIElement {
    /// Whether the element exists within the hang guard. An element that
    /// already exists returns at once: XCUIElement's own wait spends a
    /// polling interval of about a second on it.
    func appears() -> Bool {
        exists || waitForExistence(timeout: HangGuard.seconds)
    }

    /// The title bar's tab that selects the section named `name`: the strip
    /// reports each tab as a radio button with the tab subrole, which
    /// XCUITest reports as its own element type, `.tab`.
    func sectionTab(_ name: String) -> XCUIElement {
        descendants(matching: .tab)
            .matching(NSPredicate(format: "label == %@", name))
            .firstMatch
    }
}
