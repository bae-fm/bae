import BaeKit
import BaeKitConcurrency
import BaeKitServices
import BaeKitStore
import BaeKitViews
import FormFields
import MacComponents
import MacServices
import SwiftUI

/// The edit sheet for one export preset; every control writes the whole
/// preset through `update`, and the name through `rename`, so Done only
/// closes it, and closing it writes a name still to be written.
struct SavePresetEditor: View {
    @CountsBody(SavePresetEditor.self)
    private var countsBody

    let preset: BridgeSavePreset
    /// Whether what presents the editor still presents it.
    let isPresented: @MainActor () -> Bool
    let changeFormat: (BridgeSaveFormat) -> Void
    let update: (BridgeSavePreset) -> Void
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

    /// The name field, committed on submit, on focus loss and as the sheet
    /// closes; an empty draft disables Done instead.
    @State
    private var nameDraft: String
    @FocusState
    private var nameFocused: Bool
    /// The name core last refused because another format has it, while the
    /// field still holds it.
    @State
    private var refusedName: String?
    /// The name last sent to core, which isn't sent again unless its write
    /// failed or the stored name has changed since.
    @State
    private var sentName: String?
    /// The write of the last name the person committed, which a newer name
    /// replaces, so a reply to an older name never marks the name the field
    /// holds now. Closing the sheet leaves it running.
    @State
    private var renaming = CancellableTaskSlot()
    @State
    private var presence = ScreenPresence()

    init(
        preset: BridgeSavePreset,
        isPresented: @escaping @MainActor () -> Bool,
        changeFormat: @escaping (BridgeSaveFormat) -> Void,
        update: @escaping (BridgeSavePreset) -> Void,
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
        .onChange(of: preset.name) { _, name in
            nameDraft = name
            sentName = nil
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
        MacPopUpButton(
            "Format",
            selection: preset.codec.format,
            select: changeFormat
        ) {
            Self.formatOptions
        }
    }

    private func commitName() {
        guard nameValid, nameDraft != preset.name, nameDraft != sentName
        else { return }
        var changed = preset
        changed.name = nameDraft
        sentName = changed.name
        let (presence, uiStore) = (presence, uiStore)
        renaming.replace(counting: commandCount) {
            do {
                let written = try await rename(changed)
                try Task.checkCancellation()
                switch written {
                case .saved: refusedName = nil
                case .nameTaken:
                    presence.show(
                        DisplayError(line: Self.nameTakenLine),
                        orAlertIn: uiStore
                    ) { _ in refusedName = changed.name }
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
    }
}
