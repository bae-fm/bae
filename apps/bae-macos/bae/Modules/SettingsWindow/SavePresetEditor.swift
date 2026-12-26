import BaeKit
import BaeKitConcurrency
import BaeKitServices
import BaeKitStore
import BaeKitViews
import FormFields
import MacComponents
import MacServices
import SwiftUI

/// The edit sheet for one export preset; the format writes through
/// `changeFormat`, the quality through `changeQuality` and the name through
/// `rename`, one at a time in the order the person made them, so Done only
/// closes it. Closing it and choosing a format each write a name still to be
/// written. While a format is written, the quality row takes no choice.
struct SavePresetEditor: View {
    @CountsBody(SavePresetEditor.self)
    private var countsBody

    let preset: BridgeSavePreset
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
    /// The name core last refused because another format has it, while the
    /// field still holds it.
    @State
    private var refusedName: String?
    /// The name core is writing, until its write returns. A refused name
    /// stays here when the sheet is closing and can't mark it.
    @State
    private var sentName: String?
    /// The write of the last name the person committed, which a newer name
    /// replaces, so a reply to an older name never marks the name the field
    /// holds now. Closing the sheet leaves it running.
    @State
    private var renaming = CancellableTaskSlot()
    /// The sheet's writes of the format, sent one at a time in the order the
    /// person made them, so that core ends with what they did last. Core names
    /// a default format anew only after it has a name typed before the codec
    /// was chosen.
    @State
    private var writes = SerialCommands()
    /// The format the Format pop-up writes.
    @State
    private var formatChoice = PresetChoice<BridgeSaveFormat>()
    /// What the Format pop-up writes with.
    @State
    private var formatWrite = LatestActionSlot<
        @MainActor (BridgeSaveFormat) async throws -> Void
    >()
    @State
    private var presence = ScreenPresence()

    init(
        preset: BridgeSavePreset,
        isPresented: @escaping @MainActor () -> Bool,
        changeFormat:
            @escaping @MainActor (BridgeSaveFormat) async throws -> Void,
        changeQuality:
            @escaping @MainActor (BridgeSaveQuality) async throws -> Void,
        rename:
            @escaping @MainActor (String) async throws -> BridgeSavePresetWrite
    ) {
        self.preset = preset
        self.isPresented = isPresented
        self.changeFormat = changeFormat
        self.changeQuality = changeQuality
        self.rename = rename
        _nameDraft = State(initialValue: preset.name)
    }

    var body: some View {
        MacSheet(width: 480) {
            MacBox {
                nameRow
                formatRow
                qualityRow
                    .modifier(ClosedWhileWriting(format: formatChoice))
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
            if nameDraft == old && sentName != nameDraft {
                nameDraft = name
            }
        }
        // No way of closing the sheet takes the focus from the field.
        .onSheetEnd(perform: commitName)
        .tracksPresence(presence, while: isPresented)
        .countsLayout(countsBody)
    }

    private static var nameTakenLine: String {
        String(
            localized: "Another format has this name.",
            comment: "Format editor, under the name field: the name is taken."
        )
    }

    private var nameValid: Bool {
        !nameDraft.trimmingCharacters(in: .whitespaces).isEmpty && !nameTaken
    }

    /// Core refused the name in the field: another format has it.
    private var nameTaken: Bool {
        refusedName == nameDraft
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
            choice: formatChoice,
            write: formatWrite.keep(changeFormatAfterName)
        ) {
            Self.formatOptions
        }
    }

    /// A pop-up takes no focus from the name field, so choosing a format
    /// sends the name. The format changes whatever becomes of the name.
    private func changeFormatAfterName(
        _ format: BridgeSaveFormat
    ) async throws {
        commitName()
        try await writes.perform(counting: commandCount) {
            try await changeFormat(format)
        }
    }

    private func commitName() {
        // The name core is writing, or else the one it has.
        guard nameValid, nameDraft != sentName ?? preset.name else { return }
        let name = nameDraft
        sentName = name
        let (presence, uiStore, writes) = (presence, uiStore, writes)
        renaming.replace(task: {
            writes.enqueue(counting: commandCount) {
                do {
                    let written = try await rename(name)
                    try Task.checkCancellation()
                    switch written {
                    case .saved:
                        sentName = nil
                        refusedName = nil
                    case .nameTaken:
                        presence.show(
                            DisplayError(line: Self.nameTakenLine),
                            orAlertIn: uiStore
                        ) { _ in
                            sentName = nil
                            refusedName = name
                        }
                    }
                }
                catch is CancellationError {
                    return
                }
                catch {
                    if sentName == name { sentName = nil }
                    uiStore.showError(error)
                }
            }
        })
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
