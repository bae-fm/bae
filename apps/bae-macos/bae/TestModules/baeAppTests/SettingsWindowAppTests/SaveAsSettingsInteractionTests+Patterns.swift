import AppKit
import ApplicationServices
import BaeKit
import BaeKitServices
import FakeCore
import Testing

@testable import ShotsHarness
@testable import baeAppTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

extension SaveAsSettingsInteractionTests {
    @Test("Adding Track № puts the number in the file name preview")
    func addingATrackNumberUpdatesTheFileNamePreview() async throws {
        try await SettingsInteractionWindow.open(.formats, seed: namePatterns) {
            settings in
            #expect(settings.window.makeFirstResponder(nil))
            let add = try settings.control("Track №", role: kAXButtonRole)
            let expected: [BridgeSaveFilenamePiece] = [
                .text(text: "Copy "), .value(value: .trackNumber),
            ]
            try await settings.interact(
                .addSettingsFilenameValue,
                calls: [RecordedCall("setFilenamePieces", "\(expected)")]
            ) {
                try settings.click(add)
            } check: {
                try settings.expectText("Preview: Copy 04.flac")
            }
        }
    }

    @Test("Adding Catalog number puts it in the folder name preview")
    func addingACatalogNumberUpdatesTheFolderNamePreview() async throws {
        try await SettingsInteractionWindow.open(.formats, seed: namePatterns) {
            settings in
            try await settings.reveal("Catalog number", role: kAXButtonRole)
            let add = try settings.control(
                "Catalog number",
                role: kAXButtonRole
            )
            let expected: [BridgeSaveFolderPiece] = [
                .text(text: "Copy "), .value(value: .catalogNumber),
            ]
            try await settings.interact(
                .addSettingsFolderValue,
                calls: [RecordedCall("setFolderPieces", "\(expected)")]
            ) {
                try settings.click(add)
            } check: {
                try settings.expectText("Preview: Copy HR-1042")
            }
        }
    }

    @Test("Typing in the file name pattern changes the file name preview")
    func editingFilenameUpdatesItsPreview() async throws {
        try await SettingsInteractionWindow.open(.formats, seed: namePatterns) {
            settings in
            let field = try settings.control("File name", role: kAXTextAreaRole)
            let first: [BridgeSaveFilenamePiece] = [.text(text: "Copy C")]
            let last: [BridgeSaveFilenamePiece] = [.text(text: "Copy CD")]
            try await settings.interact(
                .typeSettingsFilename,
                calls: [
                    RecordedCall("setFilenamePieces", "\(first)"),
                    RecordedCall("setFilenamePieces", "\(last)"),
                ]
            ) {
                try settings.click(field)
                try HostedInput.type("CD", in: settings.window)
            } check: {
                try settings.expectText("Preview: Copy CD.flac")
            }
        }
    }

    @Test("Typing in the folder name pattern changes the folder name preview")
    func editingFolderNameUpdatesItsPreview() async throws {
        try await SettingsInteractionWindow.open(.formats, seed: namePatterns) {
            settings in
            try await settings.reveal("Folder name", role: kAXTextAreaRole)
            let field = try settings.control(
                "Folder name",
                role: kAXTextAreaRole
            )
            let first: [BridgeSaveFolderPiece] = [.text(text: "Copy L")]
            let last: [BridgeSaveFolderPiece] = [.text(text: "Copy LP")]
            try await settings.interact(
                .typeSettingsFolderName,
                calls: [
                    RecordedCall("setFolderPieces", "\(first)"),
                    RecordedCall("setFolderPieces", "\(last)"),
                ]
            ) {
                try settings.click(field)
                try HostedInput.type("LP", in: settings.window)
            } check: {
                try settings.expectText("Preview: Copy LP")
            }
        }
    }

    @Test("Delete after a chip removes its value from the file name preview")
    func deletingAfterAChipRemovesTheValue() async throws {
        try await SettingsInteractionWindow.open(
            .formats,
            seed: filenameWithChip
        ) { settings in
            let editor = try await focusFilename(in: settings)
            try await removeNameChip(
                by: .delete,
                in: editor,
                interaction: .deleteSettingsFilenameValue,
                settings: settings
            )
        }
    }

    @Test(
        "Forward Delete before a chip removes its value from the file name preview"
    )
    func deletingBeforeAChipRemovesTheValue() async throws {
        try await SettingsInteractionWindow.open(
            .formats,
            seed: filenameWithChip
        ) { settings in
            let editor = try await focusFilename(in: settings)
            try await removeNameChip(
                by: .forwardDelete,
                in: editor,
                interaction: .forwardDeleteSettingsFilenameValue,
                settings: settings
            )
        }
    }

    private func focusFilename(in settings: SettingsInteractionWindow)
        async throws -> NSTextView
    {
        let field = try settings.control("File name", role: kAXTextAreaRole)
        try settings.click(field)
        try await settings.settled()
        return try #require(settings.window.firstResponder as? NSTextView)
    }

    private func removeNameChip(
        by key: HostedInput.Key,
        in editor: NSTextView,
        interaction: Interaction,
        settings: SettingsInteractionWindow
    ) async throws {
        try settings.expectText("Preview: Copy 04.flac")
        let expected: [BridgeSaveFilenamePiece] = [.text(text: "Copy ")]
        let text = editor.string as NSString
        let chip = text.range(of: "\u{FFFC}")
        try #require(chip.location != NSNotFound)
        editor.setSelectedRange(
            NSRange(
                location: key == .delete ? NSMaxRange(chip) : chip.location,
                length: 0
            )
        )
        try await settings.interact(
            interaction,
            calls: [RecordedCall("setFilenamePieces", "\(expected)")]
        ) {
            try HostedInput.keyDown(key, in: settings.window)
        } check: {
            try settings.expectText("Preview: Copy .flac")
        }
    }

    private var filenameWithChip: LibrarySessionSeed {
        var saving = namePatterns.saving
        saving.filenamePieces.append(.value(value: .trackNumber))
        return LibrarySessionSeed(
            uploadsPaused: false,
            saving: saving,
            recordedStorage: namePatterns.recordedStorage
        )
    }

    private var namePatterns: LibrarySessionSeed {
        var saving = LibrarySessionSeed.fake.saving
        saving.filenamePieces = [.text(text: "Copy ")]
        saving.folderPieces = [.text(text: "Copy ")]
        return LibrarySessionSeed(
            uploadsPaused: false,
            saving: saving,
            recordedStorage: LibrarySessionSeed.fake.recordedStorage
        )
    }
}
