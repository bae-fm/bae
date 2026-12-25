import AppKit
import ApplicationServices
import BaeKit
import FakeCore
import Foundation
import Testing

@testable import Fixtures
@testable import MacServices
@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeSettingsTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// Spec, §5.6, *People and devices*: the person's name and picture. A change
/// that fails says why, and *Choose…* sends the picture the person picks.
extension PeoplePageChangeTests {
    @Test("A failed Remove of the picture says why and keeps the picture")
    func aFailedPictureRemovalSaysSoOnThePage() async throws {
        try await PeoplePageWindow.open { settings in
            let fake = settings.app.handle.fakeSettings
            var people = PreviewData.members(
                reaching: PreviewData.previewStorage
            )
            people.own?.profile?.avatarVersion = "picture-1"
            fake.owePeople(people)
            fake.avatarError.change { $0 = PeoplePageLeavingTests.refusal }
            try await settings.settled("Remove to show") {
                try settings.nodes().contains { $0.controlName == "Remove" }
            }
            try await settings.settled()
            let line = try #require(
                DisplayError(PeoplePageLeavingTests.refusal)
            )
            .line
            let remove = try settings.control("Remove", role: kAXButtonRole)
            try await settings.interact(
                .peoplePage(.removePicture),
                calls: [
                    RecordedCall("setAvatar", "none"),
                    // The fake has no picture bytes, so the picture that
                    // stays is asked for again.
                    RecordedCall("avatar", Self.ownId),
                ]
            ) {
                try settings.click(remove)
                try await settings.settled("the page to say why") {
                    try settings.nodes().contains { $0.textWords == line }
                }
            } check: {
                _ = try settings.control("Remove", role: kAXButtonRole)
            }
        }
    }

    @Test("A failed rename keeps the typed name for a second Save")
    func aFailedRenameKeepsTheNameForASecondTry() async throws {
        try await PeoplePageWindow.open { settings in
            try await settings.withKeyFocus {
                let fake = settings.app.handle.fakeSettings
                fake.renameProfileError.change {
                    $0 = PeoplePageLeavingTests.refusal
                }
                let sheet = try await Self.openRenameSheet(
                    settings,
                    typing: "Ana Lee"
                )
                let save = {
                    try settings.click(
                        settings.control(
                            "Save",
                            role: kAXButtonRole,
                            in: sheet
                        ),
                        in: sheet
                    )
                }
                try save()
                try await settings.settled("the sheet to say why") {
                    try settings.nodes(in: sheet)
                        .contains { $0.textWords == "Save failed" }
                }
                try settings.expectText("Try saving again.", in: sheet)
                _ = try settings.control(
                    "Details",
                    role: kAXButtonRole,
                    in: sheet
                )
                let name = try settings.control(
                    "Name",
                    role: kAXTextFieldRole,
                    in: sheet
                )
                guard case .text(let typed) = name.value else {
                    Issue.record("The Name field has no text")
                    return
                }
                #expect(typed == "Ana Lee")

                fake.renameProfileError.change { $0 = nil }
                try save()
                try await settings.settled("the sheet to close") {
                    settings.window.attachedSheet == nil
                }
                #expect(
                    settings.screen.calls("renameProfile")
                        == ["Ana Lee", "Ana Lee"]
                )
                try settings.expectText("Ana Lee")
            }
        }
    }

    @Test("A picked file that cannot be read says why and sends nothing")
    func aPictureThatCannotBeReadSaysWhy() async throws {
        let missing = FileManager.default.temporaryDirectory
            .appending(path: "\(UUID().uuidString).png")
        let failure = try #require(throws: (any Error).self) {
            try Data(contentsOf: missing)
        }
        let why = try #require(DisplayError(failure)).line
        try await PeoplePageWindow.open { settings in
            settings.panels.answer = .choose(missing)
            try settings.click(
                settings.control("Choose…", role: kAXButtonRole)
            )
            try await settings.settled("the page to say why") {
                try settings.nodes().contains { $0.textWords == why }
            }
            #expect(settings.screen.calls("setAvatar").isEmpty)
        }
    }

    @Test("Choose… sends the picture the person picks in the file panel")
    func choosingAPictureSendsIt() async throws {
        let picture = FileManager.default.temporaryDirectory
            .appending(path: "\(UUID().uuidString).png")
        try Data([1, 2, 3]).write(to: picture)
        defer {
            #expect(throws: Never.self) {
                try FileManager.default.removeItem(at: picture)
            }
        }
        try await PeoplePageWindow.open { settings in
            settings.panels.answer = .choose(picture)
            let choose = try settings.control("Choose…", role: kAXButtonRole)
            try await settings.interact(
                .peoplePage(.choosePicture),
                calls: [
                    RecordedCall("setAvatar", "picture"),
                    RecordedCall("avatar", Self.ownId),
                ]
            ) {
                try settings.click(choose)
                try await settings.settled("Remove to show") {
                    try settings.nodes().contains { $0.controlName == "Remove" }
                }
            } check: {
                #expect(settings.panels.shown != nil)
                _ = try settings.control("Remove", role: kAXButtonRole)
            }
        }
    }
}
