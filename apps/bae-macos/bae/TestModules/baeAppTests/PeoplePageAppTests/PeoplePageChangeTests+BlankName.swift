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
                let sheet = try await Self.openRenameSheet(
                    settings,
                    typing: "  "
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
