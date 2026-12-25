import AppKit
import ApplicationServices
import Testing

@testable import ShotsHarness
@testable import baeAppTestSupport
@testable import baeSettingsTestSupport

extension PeoplePageChangeTests {
    /// Spec, §5.3: a blank name is refused.
    @Test("A blank name keeps Save off in the rename sheet")
    func aBlankNameKeepsSaveOff() async throws {
        try await PeoplePageWindow.open { settings in
            try await settings.withKeyFocus {
                try settings.click(
                    settings.control("Change…", role: kAXButtonRole)
                )
                try await settings.settled("the sheet to open") {
                    settings.window.attachedSheet != nil
                }
                let sheet = try #require(settings.window.attachedSheet)
                try settings.type(
                    "  ",
                    into: settings.control(
                        "Name",
                        role: kAXTextFieldRole,
                        in: sheet
                    ),
                    in: sheet
                )
                try await settings.settled()
                #expect(
                    try
                        !settings.control(
                            "Save",
                            role: kAXButtonRole,
                            in: sheet
                        )
                        .enabled
                )
            }
        }
    }
}
