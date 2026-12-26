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

/// Spec, §6.2 *Choosing where, on macOS*: the setup sheet's S3 form, its
/// cancel, its refusal and the values it waits for.
extension CloudHomeSetupInteractionTests {
    @Test("Cancel during a setup shows Cancelling… and then the form again")
    func cancelDuringASetupBringsTheFormBack() async throws {
        try await Self.open { settings, sheet in
            let line = settings.app.line
            try await Self.fillS3(settings, sheet)
            line.hold(call: "saveSyncConfig")
            try settings.click(
                settings.control("Set up", role: kAXButtonRole, in: sheet),
                in: sheet
            )
            try await settings.settled("the setup to reach core") {
                line.waitingCalls.contains { $0.name == "saveSyncConfig" }
            }
            let cancel = try settings.control(
                "Cancel",
                role: kAXButtonRole,
                in: sheet
            )
            try await settings.interact(
                .cloudHomeSetup(.cancelSetup),
                calls: [RecordedCall("cancelStorageSetup")]
            ) {
                try settings.click(cancel, in: sheet)
            } check: {
                try settings.expectText("Cancelling…", in: sheet)
            }
            #expect(line.handOnHeld(call: "saveSyncConfig"))
            try await settings.settled("the form to come back") {
                try Self.find("Bucket", kAXTextFieldRole, settings, sheet)
                    != nil
            }
            line.release(call: "saveSyncConfig")
            let words = try settings.screen.layerWords(in: sheet)
            #expect(!words.contains("Cancelling…"))

            try settings.click(
                settings.control("Set up", role: kAXButtonRole, in: sheet),
                in: sheet
            )
            try await settings.settled("the restore code to show") {
                try Self.find("Done", kAXButtonRole, settings, sheet) != nil
            }
            let configs = settings.app.handle.fakeSync.savedConfigs.all
            #expect(configs.count == 2)
            #expect(configs.first == configs.last)
        }
    }

    @Test("A refused setup keeps the typed values, and Set up sends them again")
    func aRefusalKeepsTheTypedValues() async throws {
        let refusal = "The region or endpoint does not match this S3 storage."
        try await Self.open { settings, sheet in
            let fake = settings.app.handle.fakeSync
            try await Self.fillS3(settings, sheet)
            fake.setupError.change {
                $0 = BridgeError.Diagnostic(
                    category: .storage(failure: .regionMismatch),
                    detail: ""
                )
            }
            try settings.click(
                settings.control("Set up", role: kAXButtonRole, in: sheet),
                in: sheet
            )
            try await settings.settled("the refusal to show") {
                try settings.screen.layerWords(in: sheet).contains(refusal)
            }
            fake.setupError.change { $0 = nil }
            settings.app.line.hold(call: "saveSyncConfig")
            let setUp = try settings.control(
                "Set up",
                role: kAXButtonRole,
                in: sheet
            )
            try await settings.interactHolding(
                .cloudHomeSetup(.setUpAgain),
                call: RecordedCall(
                    "saveSyncConfig",
                    "household-music, eu-west-1, AKIAEXAMPLE"
                ),
                then: [RecordedCall("generateRestoreCode")]
            ) {
                try settings.click(setUp, in: sheet)
            } whileHeld: {
                let words = try settings.screen.layerWords(in: sheet)
                #expect(
                    !words.contains(refusal),
                    "a new setup clears the refusal"
                )
            } check: {
                try settings.expectText("Restore code", in: sheet)
            }
            #expect(fake.savedConfigs.all.count == 2)
            #expect(fake.savedConfigs.all.first == fake.savedConfigs.all.last)
        }
    }

    @Test("Return in a field of the S3 form sets up")
    func enterInAFieldSetsUp() async throws {
        try await Self.open { settings, sheet in
            try await Self.fillS3(settings, sheet)
            try settings.click(
                Self.field("Region", settings, sheet),
                in: sheet
            )
            try await settings.settled("the field to take the keys") {
                sheet.firstResponder is NSTextView
            }
            try await settings.interact(
                .cloudHomeSetup(.pressReturnInField),
                calls: [
                    RecordedCall(
                        "saveSyncConfig",
                        "household-music, eu-west-1, AKIAEXAMPLE"
                    ),
                    RecordedCall("generateRestoreCode"),
                ]
            ) {
                try HostedInput.queuedPress(.return, in: sheet)
                try await settings.settled("the restore code to show") {
                    try Self.find("Done", kAXButtonRole, settings, sheet) != nil
                }
            } check: {
                try settings.expectText("Restore code", in: sheet)
            }
        }
    }

    @Test("Set up does nothing until each required value is typed")
    func setUpWaitsForTheRequiredValues() async throws {
        try await Self.open { settings, sheet in
            try await Self.continueToS3(settings, sheet)
            try await Self.typeS3(
                [
                    ("Region", "eu-west-1"),
                    ("Bucket", "household-music"),
                    ("Access key ID", "AKIAEXAMPLE"),
                ],
                settings,
                sheet
            )
            let off = try settings.control(
                "Set up",
                role: kAXButtonRole,
                in: sheet
            )
            #expect(off.enabled == false)
            try await settings.interact(.cloudHomeSetup(.pressSetUpOff)) {
                try settings.click(off, in: sheet)
            } check: {
                _ = try Self.field("Secret access key", settings, sheet)
            }

            try await Self.typeS3(
                [("Secret access key", "s")],
                settings,
                sheet
            )
            try await settings.settled("Set up to turn on") {
                try Self.find("Set up", kAXButtonRole, settings, sheet)?
                    .enabled == true
            }
            try settings.click(
                settings.control("Set up", role: kAXButtonRole, in: sheet),
                in: sheet
            )
            try await settings.settled("the restore code to show") {
                try Self.find("Done", kAXButtonRole, settings, sheet) != nil
            }
            #expect(
                settings.app.handle.fakeSync.savedConfigs.all
                    .map(\.secretKey) == ["s"]
            )
        }
    }
}
