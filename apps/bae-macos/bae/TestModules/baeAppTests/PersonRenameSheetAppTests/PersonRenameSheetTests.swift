import ApplicationServices
import Testing

@testable import baeAppTestSupport
@testable import baeSettingsTestSupport
@testable import baeWorkBudgets

/// The People and devices page's rename sheet, counted in a launch of its
/// own. After an earlier case of the launch has typed in a sheet's text
/// field, AppKit keeps that sheet's closed window, AutoFill's window and its
/// text input window, and lays the rename sheet's fields out once more as
/// the sheet opens: Change… asks 323 layout questions in a launch of its own
/// and more after Save in the rename sheet, so this module holds no other
/// case.
@MainActor
@Suite("The person rename sheet")
struct PersonRenameSheetTests {
    @Test("Change… opens the rename sheet on the person's name")
    func changeOpensTheRenameSheet() async throws {
        try await PeoplePageWindow.open { settings in
            try await settings.withKeyFocus {
                let change = try settings.control(
                    "Change…",
                    role: kAXButtonRole
                )
                try await settings.interact(.peoplePage(.openRenameProfile)) {
                    try settings.click(change)
                    try await settings.settled("the sheet to open") {
                        settings.window.attachedSheet != nil
                    }
                } check: {
                    let sheet = try #require(settings.window.attachedSheet)
                    try settings.expectText(
                        "Everyone in the library sees this name.",
                        in: sheet
                    )
                }
            }
        }
    }
}
