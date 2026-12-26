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
/// `changeFormat`, the quality writes the whole preset through `update`, and
/// the name through `rename`, so Done only closes it. Closing it and choosing
/// a format each write a name still to be written.
struct SavePresetEditor: View {
    @CountsBody(SavePresetEditor.self)
    private var countsBody

    let preset: BridgeSavePreset
    /// Whether what presents the editor still presents it.
    let isPresented: @MainActor () -> Bool
    /// Switch the preset to a format; core renames it from the stored presets
    /// in the same write.
    let changeFormat: @MainActor (BridgeSaveFormat) async throws -> Void
    let update: @MainActor (BridgeSavePreset) async throws -> Void
    /// Write the preset with a new name; core answers whether another format
    /// has it.
    let rename:
        @MainActor (BridgeSavePreset) async throws -> BridgeSavePresetWrite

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
    /// The name's writes, sent one at a time, which a format change waits for:
    /// core then names a default format anew only after it has the typed name,
    /// and no earlier name write, which carries the codec, puts the old codec
    /// back.
    @State
    private var nameWrites = SerialCommands()
    /// What the Format pop-up writes with.
    @State
    private var formatWrite = PresetWrite<BridgeSaveFormat>()
    @State
    private var presence = ScreenPresence()

    init(
        preset: BridgeSavePreset,
        isPresented: @escaping @MainActor () -> Bool,
        changeFormat:
            @escaping @MainActor (BridgeSaveFormat) async throws -> Void,
        update: @escaping @MainActor (BridgeSavePreset) async throws -> Void,
        rename:
            @escaping @MainActor (BridgeSavePreset) async throws
            -> BridgeSavePresetWrite
    ) {
        self.preset = preset
        self.isPresented = isPresented
        self.changeFormat = changeFormat
        self.update = update
        self.rename = rename
        _nameDraft = State(initialValue: preset.name)
    }

    var body: some View {
        MacSheet(width: 480) {
            MacBox {
                nameRow
                formatRow
                qualityRow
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
                preset: preset,
                bitDepth: bitDepth,
                update: update
            )
        }
        else if let bitrate = preset.codec.bitrateKbps,
            let accepted = bridgeSaveFormatBitratesKbps(
                format: preset.codec.format
            )
        {
            PresetBitrateRow(
                preset: preset,
                bitrate: bitrate,
                accepted: accepted,
                update: update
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
        formatWrite.send = changeFormatAfterName
        return PresetPopUpButton(
            "Format",
            value: preset.codec.format,
            write: formatWrite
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
        // A turn that ends once the name writes asked for before it have.
        await nameWrites.enqueue(counting: commandCount) {}.value
        try await changeFormat(format)
    }

    private func commitName() {
        // The name core is writing, or else the one it has.
        guard nameValid, nameDraft != sentName ?? preset.name else { return }
        var changed = preset
        changed.name = nameDraft
        sentName = changed.name
        let (presence, uiStore, nameWrites) = (presence, uiStore, nameWrites)
        renaming.replace(task: {
            nameWrites.enqueue(counting: commandCount) {
                do {
                    let written = try await rename(changed)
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
                            refusedName = changed.name
                        }
                    }
                }
                catch is CancellationError {
                    return
                }
                catch {
                    if sentName == changed.name { sentName = nil }
                    uiStore.showError(error)
                }
            }
        })
    }
}
