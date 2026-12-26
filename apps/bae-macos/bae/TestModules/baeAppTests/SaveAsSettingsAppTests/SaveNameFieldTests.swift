import AppKit
import BaeKit
import BaeKitViews
import Combine
import Foundation
import SwiftUI
import Testing

@testable import SettingsWindow
@testable import baeAppTestSupport
@testable import baeTestSupport

@Suite("SaveNameField")
@MainActor
struct SaveNameFieldTests {
    typealias Field = SaveNameField<BridgeSaveFilenamePiece>

    /// A field in a window, holding `pieces`, with the patterns the store is
    /// handed recorded in order.
    @MainActor
    final class Bench<Piece: SaveNamePiece> {
        let coordinator = SaveNameField<Piece>.Coordinator(accent: .standard)
        let field: SaveNameFieldView
        let window: NSWindow
        /// The Add row's values.
        let adds = PassthroughSubject<Piece.Value, Never>()
        var stored: [[Piece]] = []

        init(_ pieces: [Piece]) {
            field = SaveNameField<Piece>.makeField(coordinator: coordinator)
            window = NSWindow(
                contentRect: NSRect(x: 0, y: 0, width: 400, height: 100),
                styleMask: [.titled],
                backing: .buffered,
                defer: false
            )
            field.frame = NSRect(x: 10, y: 10, width: 380, height: 30)
            window.contentView?.addSubview(field)
            coordinator.setPieces = { [self] pieces in stored.append(pieces) }
            coordinator.receive(adds.eraseToAnyPublisher())
            coordinator.stored(pieces)
        }

        /// The field being typed in.
        func edit() throws -> NSTextView {
            #expect(window.makeFirstResponder(field))
            return field
        }

        /// Wait until every pattern handed over is stored or refused.
        func settle() async {
            await coordinator.writes?.task.value
        }
    }

    static let defaultPieces: [BridgeSaveFilenamePiece] = [
        .value(value: .trackNumber), .text(text: " "), .value(value: .title),
    ]

    @Test("the name field selects its text and points in the chosen accent")
    func theNameFieldSelectsInTheChosenAccent() async throws {
        let size = NSSize(width: 400, height: 60)
        let accent = AccentChoice.mint
        try await SnapshotTestSupport.withHostedWindow(
            Field(
                pieces: Self.defaultPieces,
                adds: Empty().eraseToAnyPublisher(),
                focused: .constant(false),
                setPieces: { _ in },
                fail: { _ in }
            )
            .frame(width: size.width, height: size.height)
            .appearance(mode: .dark, accent: accent, tone: .midnight),
            size: size
        ) { window, host in
            window.appearance = NSAppearance(named: .darkAqua)
            try await SnapshotTestSupport.settle(host)
            let field = try #require(
                host.firstDescendant(ofType: SaveNameFieldView.self)
            )
            #expect(window.makeFirstResponder(field))
            try SnapshotTestSupport.expectColours(
                of: field,
                in: window,
                are: accent
            )
        }
    }

    @Test("a stored pattern shows as chips and text kept exactly")
    func showsTheStoredPatternAsItIs() {
        let pieces: [BridgeSaveFilenamePiece] = [
            .text(text: "  "), .value(value: .artist),
            .text(text: " -   "), .value(value: .album), .text(text: "  "),
        ]
        let bench = Bench(pieces)
        #expect(bench.coordinator.pieces(in: bench.field) == pieces)
    }

    @Test("typing text beside a chip is stored as typed")
    func typedTextIsStoredAsTyped() async throws {
        let bench = Bench(Self.defaultPieces)
        let editor = try bench.edit()
        editor.setSelectedRange(
            NSRange(location: editor.string.count, length: 0)
        )
        editor.insertText(
            "  (live)  ",
            replacementRange: editor.selectedRange()
        )
        await bench.settle()
        #expect(
            bench.stored.last == [
                .value(value: .trackNumber), .text(text: " "),
                .value(value: .title), .text(text: "  (live)  "),
            ]
        )
    }

    @Test("a chip from the Add row lands after what is typed")
    func addedChipFollowsTheTypedText() async throws {
        let bench = Bench(Self.defaultPieces)
        let editor = try bench.edit()
        editor.setSelectedRange(
            NSRange(location: editor.string.count, length: 0)
        )
        editor.insertText(" - ", replacementRange: editor.selectedRange())
        await bench.settle()
        bench.adds.send(.artist)
        await bench.settle()
        #expect(
            bench.stored.last == [
                .value(value: .trackNumber), .text(text: " "),
                .value(value: .title), .text(text: " - "),
                .value(value: .artist),
            ]
        )
        #expect(!bench.field.isEditing)
    }

    @Test("a pattern that is stored while typing doesn't reset the field")
    func theStoredPatternDoesNotOverwriteWhatIsBeingTyped() async throws {
        let bench = Bench(Self.defaultPieces)
        let editor = try bench.edit()
        editor.setSelectedRange(
            NSRange(location: editor.string.count, length: 0)
        )
        editor.insertText("ab", replacementRange: editor.selectedRange())
        // The store shows the pattern as it was a keystroke ago.
        bench.coordinator.stored(
            Self.defaultPieces + [.text(text: "a")]
        )
        #expect(
            bench.coordinator.pieces(in: bench.field)
                == Self.defaultPieces + [.text(text: "ab")]
        )
    }

    @Test("a pattern that is stored while not typing is shown")
    func theStoredPatternIsShownWhenNotTyping() {
        let bench = Bench(Self.defaultPieces)
        let changed: [BridgeSaveFilenamePiece] = [
            .value(value: .artist), .text(text: " - "), .value(value: .title),
        ]
        bench.coordinator.stored(changed)
        #expect(bench.coordinator.pieces(in: bench.field) == changed)
    }

    @Test("a refused write leaves the field showing what is stored")
    func aRefusedWriteIsNotKept() async throws {
        let bench = Bench(Self.defaultPieces)
        var failures = 0
        bench.coordinator.setPieces = { _ in throw RefusedWrite() }
        bench.coordinator.fail = { _ in failures += 1 }
        let editor = try bench.edit()
        editor.setSelectedRange(
            NSRange(location: editor.string.count, length: 0)
        )
        editor.insertText("x", replacementRange: editor.selectedRange())
        await bench.settle()
        bench.window.makeFirstResponder(nil)
        await bench.settle()
        #expect(failures >= 1)
        #expect(bench.coordinator.pieces(in: bench.field) == Self.defaultPieces)
    }

    @Test(
        "once its write returns, a field not typed in draws the stored pattern"
    )
    func theFieldDrawsTheStoredPatternOnceItsWriteReturns() async throws {
        let bench = Bench(Self.defaultPieces)
        let editor = try bench.edit()
        editor.setSelectedRange(
            NSRange(location: editor.string.count, length: 0)
        )
        editor.insertText("x", replacementRange: editor.selectedRange())
        bench.window.makeFirstResponder(nil)
        await bench.settle()
        #expect(bench.stored.last == Self.defaultPieces + [.text(text: "x")])
        // The store has not shown the write yet, so the field draws what it
        // shows.
        #expect(bench.coordinator.pieces(in: bench.field) == Self.defaultPieces)
    }

    @Test("typing between two chips is stored between them")
    func typedTextBetweenChipsIsStoredBetweenThem() async throws {
        let bench = Bench(Self.defaultPieces)
        let editor = try bench.edit()
        // After the first chip, before the space.
        editor.setSelectedRange(NSRange(location: 1, length: 0))
        editor.insertText("-", replacementRange: editor.selectedRange())
        await bench.settle()
        #expect(
            bench.stored.last == [
                .value(value: .trackNumber), .text(text: "- "),
                .value(value: .title),
            ]
        )
    }

    @Test("text an input method composes is stored once it is accepted")
    func markedTextIsStoredOnceItIsAccepted() async throws {
        let bench = Bench(Self.defaultPieces)
        let editor = try bench.edit()
        editor.setSelectedRange(
            NSRange(location: editor.string.count, length: 0)
        )
        editor.setMarkedText(
            "か",
            selectedRange: NSRange(location: 1, length: 0),
            replacementRange: editor.selectedRange()
        )
        await bench.settle()
        #expect(bench.stored.isEmpty)

        editor.unmarkText()
        await bench.settle()
        #expect(
            bench.stored == [Self.defaultPieces + [.text(text: "か")]]
        )
    }

    @Test("the newest pattern waiting to be written replaces an older one")
    func theNewestWaitingPatternReplacesAnOlderOne() async throws {
        let bench = Bench(Self.defaultPieces)
        let (released, release) = AsyncStream.makeStream(of: Void.self)
        bench.coordinator.setPieces = { [bench] pieces in
            bench.stored.append(pieces)
            if bench.stored.count == 1 {
                for await _ in released { break }
            }
        }
        let editor = try bench.edit()
        editor.setSelectedRange(
            NSRange(location: editor.string.count, length: 0)
        )
        for letter in ["a", "b", "c"] {
            editor.insertText(letter, replacementRange: editor.selectedRange())
        }
        release.yield()
        await bench.settle()
        #expect(
            bench.stored == [
                Self.defaultPieces + [.text(text: "a")],
                Self.defaultPieces + [.text(text: "abc")],
            ]
        )
    }

    @Test("VoiceOver reads each chip by its value's name")
    func aChipReadsAsItsValue() throws {
        let bench = Bench(Self.defaultPieces)
        let storage = try #require(bench.field.textStorage)
        let chip = try #require(
            storage.attribute(.attachment, at: 0, effectiveRange: nil)
                as? NSTextAttachment
        )
        let cell = try #require(chip.attachmentCell as? NSCell)
        #expect(cell.accessibilityLabel() == "Track №")
        #expect(bench.field.accessibilityValue() == "Track № Title")
        #expect(
            bench.field.accessibilityString(
                for: NSRange(location: 1, length: 2)
            )
                == " Title"
        )
    }

    struct RefusedWrite: Error {}
}

@Suite("Save as names in a window")
@MainActor
struct MacFileNameFieldLayoutTests {
    /// Clicking into a name field settles: the layout it causes comes to
    /// rest, rather than invalidating the hosting view on every pass.
    @Test("clicking into a name field leaves the layout at rest")
    func focusingANameFieldSettlesLayout() async throws {
        try await AppHostedWindow.with(
            MacSettingsSaveAs(),
            in: .stores,
            size: NSSize(width: 690, height: 632)
        ) { window, host in
            try await SnapshotTestSupport.settle(host)
            let fields = SnapshotTestSupport.descendants(of: host)
                .compactMap { $0 as? SaveNameFieldView }
            #expect(fields.count == 2)
            for field in fields {
                window.makeFirstResponder(field)
                try await SnapshotTestSupport.settle(host)
                #expect(field.isEditing)
            }
        }
    }
}

/// Drag, copy and paste in the field.
extension SaveNameFieldTests {
    @Test("a dragged chip lands as the chip where it is dropped")
    func aDraggedChipComesBackAsTheChip() async throws {
        let bench = Bench(Self.defaultPieces)
        let editor = try bench.edit()
        let pasteboard = NSPasteboard(name: .init("save-name-chip-test"))
        pasteboard.clearContents()
        // The second chip.
        editor.setSelectedRange(NSRange(location: 2, length: 1))
        #expect(
            bench.field.writeSelection(
                to: pasteboard,
                types: bench.field.writablePasteboardTypes
            )
        )
        #expect(pasteboard.string(forType: .string) == "Title")
        editor.setSelectedRange(NSRange(location: 0, length: 0))
        #expect(bench.field.readSelection(from: pasteboard))
        await bench.settle()
        #expect(
            bench.stored.last == [
                .value(value: .title), .value(value: .trackNumber),
                .text(text: " "), .value(value: .title),
            ]
        )
    }

    @Test("a field that doesn't know a copied chip pastes its name")
    func aFieldThatDoesNotKnowACopiedChipPastesItsName() async throws {
        let bench = Bench(Self.defaultPieces)
        let editor = try bench.edit()
        let pasteboard = NSPasteboard(name: .init("save-name-unknown-test"))
        // The Title chip.
        editor.setSelectedRange(NSRange(location: 2, length: 1))
        #expect(
            bench.field.writeSelection(
                to: pasteboard,
                types: bench.field.writablePasteboardTypes
            )
        )
        // The folder name field has no Title value.
        let folder = Bench([BridgeSaveFolderPiece.value(value: .album)])
        let folderEditor = try folder.edit()
        folderEditor.setSelectedRange(NSRange(location: 1, length: 0))
        #expect(folder.field.readSelection(from: pasteboard))
        await folder.settle()
        #expect(
            folder.stored.last == [
                .value(value: .album), .text(text: "Title"),
            ]
        )
    }

    @Test("a selection of chips and text copies as plain text")
    func aSelectionOfChipsAndTextCopiesAsPlainText() throws {
        let bench = Bench<BridgeSaveFilenamePiece>([
            .value(value: .title), .text(text: " by "), .value(value: .artist),
        ])
        let editor = try bench.edit()
        let pasteboard = NSPasteboard(name: .init("save-name-mixed-test"))
        editor.selectAll(nil)
        #expect(
            bench.field.writeSelection(
                to: pasteboard,
                types: bench.field.writablePasteboardTypes
            )
        )
        #expect(pasteboard.string(forType: .string) == "Title by Artist")
        #expect(
            pasteboard.availableType(from: [SaveNameFieldView.chipType]) == nil
        )
    }

    @Test("a selection in two parts copies both")
    func aSelectionInTwoPartsCopiesBoth() throws {
        let bench = Bench(Self.defaultPieces)
        let editor = try bench.edit()
        let pasteboard = NSPasteboard(name: .init("save-name-parts-test"))
        // Each chip, without the space between them.
        editor.selectedRanges = [
            NSValue(range: NSRange(location: 0, length: 1)),
            NSValue(range: NSRange(location: 2, length: 1)),
        ]
        #expect(
            bench.field.writeSelection(
                to: pasteboard,
                types: bench.field.writablePasteboardTypes
            )
        )
        #expect(pasteboard.string(forType: .string) == "Track №\nTitle")
        #expect(
            pasteboard.availableType(from: [SaveNameFieldView.chipType]) == nil
        )
    }

    @Test("pasted text comes in as text on one line")
    func pastedTextIsPlainTextOnOneLine() async throws {
        let bench = Bench(Self.defaultPieces)
        let editor = try bench.edit()
        let pasteboard = NSPasteboard(name: .init("save-name-text-test"))
        pasteboard.clearContents()
        pasteboard.setString("a\nb", forType: .string)
        editor.setSelectedRange(NSRange(location: 3, length: 0))
        #expect(bench.field.readSelection(from: pasteboard, type: .string))
        await bench.settle()
        #expect(
            bench.stored.last == Self.defaultPieces + [.text(text: "a b")]
        )
    }
}

/// Undo and Redo in the field.
extension SaveNameFieldTests {
    @Test("Undo and Redo of a removed chip store the pattern they show")
    func undoAndRedoStoreThePatternTheyShow() async throws {
        let bench = Bench(Self.defaultPieces)
        let editor = try bench.edit()
        /// The store shows each pattern it takes.
        func echo() async {
            await bench.settle()
            if let last = bench.stored.last {
                bench.coordinator.stored(last)
            }
        }
        let shortened: [BridgeSaveFilenamePiece] = [
            .value(value: .trackNumber), .text(text: " "),
        ]
        editor.setSelectedRange(NSRange(location: 2, length: 1))
        try HostedInput.keyDown(.delete, in: bench.window)
        await echo()
        #expect(bench.coordinator.pieces(in: bench.field) == shortened)

        try HostedInput.undo(in: bench.window)
        await echo()
        #expect(
            bench.coordinator.pieces(in: bench.field) == Self.defaultPieces
        )
        try HostedInput.redo(in: bench.window)
        await echo()
        #expect(bench.coordinator.pieces(in: bench.field) == shortened)

        #expect(bench.stored == [shortened, Self.defaultPieces, shortened])
    }

    /// The field draws the stored pattern over what was typed, as after a
    /// refused write, and Undo's edits were of the typed text.
    @Test("Undo after the field draws another pattern leaves that pattern")
    func undoAfterARedrawLeavesTheDrawnPattern() async throws {
        let bench = Bench(Self.defaultPieces)
        let editor = try bench.edit()
        editor.setSelectedRange(
            NSRange(location: editor.string.count, length: 0)
        )
        editor.insertText("  (live)", replacementRange: editor.selectedRange())
        #expect(bench.window.makeFirstResponder(nil))
        await bench.settle()
        let drawn: [BridgeSaveFilenamePiece] = [.text(text: "live")]
        bench.coordinator.stored(drawn)

        _ = try bench.edit()
        try HostedInput.undo(in: bench.window)
        await bench.settle()

        #expect(bench.coordinator.pieces(in: bench.field) == drawn)
        #expect(bench.stored.count == 1)
    }
}
