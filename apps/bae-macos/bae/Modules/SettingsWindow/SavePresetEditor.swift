import BaeKit
import BaeKitConcurrency
import BaeKitServices
import BaeKitStore
import BaeKitViews
import FormFields
import MacComponents
import MacServices
import SwiftUI
import os.log

private let logger = Logger.bae("SavePresetEditor")

/// The edit sheet for one export preset; the format writes through
/// `changeFormat`, the quality through `changeQuality` and the name through
/// `rename`, one at a time in the order the person made them, so Done only
/// closes it. Closing it and choosing a format each write a name still to be
/// written. While a format is written, the quality row takes no choice. What
/// is chosen and still unanswered stays in `writes`, so a sheet opened again
/// shows it.
struct SavePresetEditor: View {
    @CountsBody(SavePresetEditor.self)
    private var countsBody

    let preset: BridgeSavePreset
    /// What the format's sheets share while its writes are unanswered.
    let writes: SavePresetWrites
    /// Whether what presents the editor still presents it.
    let isPresented: @MainActor () -> Bool
    /// Switch the preset to a format; core renames it from the stored presets
    /// in the same write.
    let changeFormat: @MainActor (BridgeSaveFormat) async throws -> Void
    /// Set the preset's bit depth or bitrate.
    let changeQuality: @MainActor (BridgeSaveQuality) async throws -> Void
    /// Rename the preset; core answers whether another format has the name.
    let rename: @MainActor (String) async throws -> BridgeSavePresetWrite

    @Environment(\.dismiss)
    private var dismiss
    @Environment(UiStore.self)
    private var uiStore
    @Environment(\.commandCount)
    private var commandCount

    /// The name field, committed on submit, on focus loss, as a format is
    /// chosen and as the sheet closes; an empty draft disables Done instead.
    @State
    private var nameDraft: String
    @FocusState
    private var nameFocused: Bool
    /// What this opening takes from core's answers to names.
    @State
    private var opening = SavePresetOpening()
    /// What the Format pop-up writes with.
    @State
    private var formatWrite = LatestActionSlot<
        @MainActor (BridgeSaveFormat) async throws -> Void
    >()

    init(
        preset: BridgeSavePreset,
        writes: SavePresetWrites,
        isPresented: @escaping @MainActor () -> Bool,
        changeFormat:
            @escaping @MainActor (BridgeSaveFormat) async throws -> Void,
        changeQuality:
            @escaping @MainActor (BridgeSaveQuality) async throws -> Void,
        rename:
            @escaping @MainActor (String) async throws -> BridgeSavePresetWrite
    ) {
        self.preset = preset
        self.writes = writes
        self.isPresented = isPresented
        self.changeFormat = changeFormat
        self.changeQuality = changeQuality
        self.rename = rename
        _nameDraft = State(initialValue: writes.sentName ?? preset.name)
    }

    var body: some View {
        MacSheet(width: 480) {
            MacBox {
                nameRow
                formatRow
                qualityRow
                    .modifier(ClosedWhileWriting(format: writes.formatChoice))
            }
        } footer: {
            MacSheetFooter {
                MacButton("Done", kind: .primary) { dismiss() }
                    .keyboardShortcut(.defaultAction)
                    .disabled(!nameValid)
            }
        }
        // A draft that core has not stored stays, as when core names the
        // format anew after it refused the typed name.
        .onChange(of: preset.name) { old, name in
            if nameDraft == old && writes.sentName != nameDraft {
                nameDraft = name
            }
        }
        .onAppear { writes.opening = opening }
        // No way of closing the sheet takes the focus from the field.
        .onSheetEnd(perform: commitName)
        .tracksPresence(opening.presence, while: isPresented)
        .countsLayout(countsBody)
    }

    private static var nameTakenLine: String {
        String(
            localized: "Another format has this name.",
            comment: "Format editor, under the name field: the name is taken."
        )
    }

    private var nameValid: Bool {
        Self.isValid(nameDraft, refused: opening.refusedName)
    }

    /// Whether `name` is not blank and core has not refused it.
    private static func isValid(_ name: String, refused: String?) -> Bool {
        !name.trimmingCharacters(in: .whitespaces).isEmpty && refused != name
    }

    /// Core refused the name in the field: another format has it.
    private var nameTaken: Bool {
        opening.refusedName == nameDraft
    }

    /// The format's one quality setting: a bit depth for a lossless codec, a
    /// bitrate from the format's list for a lossy one.
    @ViewBuilder
    private var qualityRow: some View {
        if let bitDepth = preset.codec.bitDepth {
            PresetBitDepthRow(
                bitDepth: bitDepth,
                writes: writes,
                changeQuality: changeQuality
            )
        }
        else if let bitrate = preset.codec.bitrateKbps,
            let accepted = bridgeSaveFormatBitratesKbps(
                format: preset.codec.format
            )
        {
            PresetBitrateRow(
                bitrate: bitrate,
                accepted: accepted,
                writes: writes,
                changeQuality: changeQuality
            )
        }
    }

    private var nameRow: some View {
        MacFieldRow("Name", labelWidth: 90) {
            MacTextField(
                "Name",
                error: nameTaken ? Self.nameTakenLine : nil,
                labelHidden: true
            ) {
                BoxedField(
                    text: $nameDraft,
                    focus: $nameFocused,
                    invalid: nameTaken
                )
                .onFieldSubmit(commitName)
                .onChange(of: nameFocused) { _, focused in
                    if !focused {
                        commitName()
                    }
                }
            }
        }
        .settingsRowInset(ThemeSpace.compact)
    }

    /// The formats the Format pop-up offers, in core's order and groups.
    @MacPopUpBuilder<BridgeSaveFormat>
    static var formatOptions: [MacPopUpEntry<BridgeSaveFormat>] {
        let groups = bridgeSaveFormatGroups()
        for group in groups.indices {
            if group > 0 {
                MacMenuItem.divider
            }
            for format in groups[group] {
                MacPopUpOption(verbatim: format.label, value: format)
            }
        }
    }

    private var formatRow: some View {
        MacRow("Format") {
            formatPicker
        }
    }

    private var formatPicker: some View {
        PresetPopUpButton(
            "Format",
            value: preset.codec.format,
            choice: writes.formatChoice,
            write: formatWrite.keep(changeFormatAfterName)
        ) {
            Self.formatOptions
        }
    }

    /// A pop-up takes no focus from the name field, so choosing a format
    /// sends the name. The format changes whatever becomes of the name.
    ///
    /// The view keeps this closure in `formatWrite`, so it takes what it uses
    /// and not the view, which would then keep itself and `writes` for good.
    private var changeFormatAfterName:
        @MainActor (BridgeSaveFormat) async throws -> Void
    {
        let commit = nameCommit
        let (writes, commandCount) = (writes, commandCount)
        let changeFormat = changeFormat
        return { format in
            commit()
            try await writes.turns.perform(counting: commandCount) {
                try await changeFormat(format)
            }
        }
    }

    private func commitName() {
        nameCommit()
    }

    /// Writes the typed name. The write outlasts the sheet, so this too takes
    /// what it uses and not the view.
    private var nameCommit: @MainActor () -> Void {
        let (draft, storedName) = ($nameDraft, preset.name)
        let (writes, opening, uiStore) = (writes, opening, uiStore)
        let (rename, commandCount) = (rename, commandCount)
        let taken = Self.nameTakenLine
        return {
            let name = draft.wrappedValue
            // The name core is writing, or else the one it has.
            guard Self.isValid(name, refused: opening.refusedName),
                name != opening.unsendableName,
                name != writes.sentName ?? storedName
            else { return }
            opening.unsendableName = nil
            writes.sentName = name
            writes.renaming.replace(task: {
                writes.turns.enqueue(counting: commandCount) {
                    do {
                        let written = try await rename(name)
                        try Task.checkCancellation()
                        writes.sentName = nil
                        switch written {
                        case .saved:
                            writes.opening?.refusedName = nil
                        case .nameTaken:
                            let line = DisplayError(line: taken)
                            if let shown = writes.opening {
                                shown.refuse(
                                    name,
                                    saying: line,
                                    orAlertIn: uiStore
                                )
                            }
                            else {
                                uiStore.showError(line)
                            }
                        }
                    }
                    catch is CancellationError {
                        return
                    }
                    catch {
                        // A newer name replaced this one; its write says how
                        // the rename ends.
                        if Task.isCancelled {
                            logger.failure("A replaced rename failed", error)
                            return
                        }
                        if writes.sentName == name { writes.sentName = nil }
                        uiStore.showError(error)
                    }
                }
            })
        }
    }
}

/// Keeps the menus of the pop-ups inside it closed while `format` writes, since
/// core picks the quality that a new codec starts with. The modifier reads
/// `format` itself, so the editor's body doesn't run as the write starts and
/// ends.
private struct ClosedWhileWriting: ViewModifier {
    let format: PresetChoice<BridgeSaveFormat>

    func body(content: Content) -> some View {
        content.keepsPopUpMenusClosed(format.isWriting)
    }
}
