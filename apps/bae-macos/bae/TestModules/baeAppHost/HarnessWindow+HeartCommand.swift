import Testing

@testable import baeAppTestSupport

extension HarnessWindow {
    /// The heart command of the menu of the listed row `title`, which opens
    /// the menu and closes it again.
    func heartCommand(onRow title: String) throws -> String {
        try rightClick(at: try textFrame(title).center)
        let listed = OpenMenu.titles()
        try HostedMenus.close()
        return try #require(
            listed.first { $0.hasSuffix("heart") },
            "the menu lists \(listed)"
        )
    }
}
