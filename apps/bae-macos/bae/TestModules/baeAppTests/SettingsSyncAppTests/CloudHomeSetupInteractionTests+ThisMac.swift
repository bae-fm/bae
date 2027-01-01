import AppKit
import ApplicationServices
import BaeKit
import FakeCore
import Testing

@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeSettingsTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// Spec, §6.2 *Choosing where, on macOS*: *This Mac* in the setup sheet, which
/// makes this Mac keep the library.
extension CloudHomeSetupInteractionTests {
    private static let thisMacSummary =
        "Your devices connect to this Mac, with no cloud account."

    @Test("Set up on This Mac makes the shared copy and shows the restore code")
    func setUpOnThisMacShowsTheRestoreCode() async throws {
        try await Self.open { settings, sheet in
            try await Self.continueToThisMac(settings, sheet)
            try settings.expectText(
                "Your other devices can connect while this library is open in bae and this Mac is awake. The library’s shared copy will be on this Mac alone. If you lose this Mac, your other devices keep only what they already have.",
                in: sheet
            )
            let setUp = try settings.control(
                "Set up",
                role: kAXButtonRole,
                in: sheet
            )
            try await settings.interact(
                .cloudHomeSetup(.setUpThisMac),
                calls: [
                    RecordedCall("keepLibraryHere"),
                    RecordedCall("generateRestoreCode"),
                ]
            ) {
                try settings.click(setUp, in: sheet)
            } check: {
                try settings.expectText(
                    "Print this code or save it in a password manager. It adds a new device while this Mac keeps this library. It cannot bring the library back if you lose this Mac.",
                    in: sheet
                )
                _ = try settings.control("Done", role: kAXButtonRole, in: sheet)
            }
        }
    }

    @Test("A full disk stops the setup on This Mac, and Set up tries again")
    func aFullDiskStopsTheSetupOnThisMac() async throws {
        try await Self.open(
            prepare: {
                $0.handle.fakeSync.setupError.change {
                    $0 = .Diagnostic(category: .diskFull, detail: "ENOSPC")
                }
            },
            { settings, sheet in
                try await Self.continueToThisMac(settings, sheet)
                let setUp = try settings.control(
                    "Set up",
                    role: kAXButtonRole,
                    in: sheet
                )
                try await settings.interact(
                    .cloudHomeSetup(.setUpThisMacThatFails),
                    calls: [RecordedCall("keepLibraryHere")]
                ) {
                    try settings.click(setUp, in: sheet)
                } check: {
                    try settings.expectText(
                        "Could not create the shared copy",
                        in: sheet
                    )
                    try settings.expectText(
                        "There is no space left on this Mac.",
                        in: sheet
                    )
                    _ = try settings.control(
                        "Set up",
                        role: kAXButtonRole,
                        in: sheet
                    )
                }
            }
        )
    }

    /// Continues to the step that makes this Mac keep the library.
    private static func continueToThisMac(
        _ settings: SettingsInteractionWindow,
        _ sheet: NSWindow
    ) async throws {
        try await choose(thisMacSummary, settings, sheet)
        try settings.click(
            settings.control("Continue", role: kAXButtonRole, in: sheet),
            in: sheet
        )
        try await settings.settled("the step of This Mac to show") {
            try find("Set up", kAXButtonRole, settings, sheet) != nil
        }
    }
}
