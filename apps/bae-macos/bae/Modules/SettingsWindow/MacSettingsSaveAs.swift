import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import MacComponents
import MacServices
import SwiftUI

/// The Save as pane: the formats, the names and the extras, each written through
/// `Outputs` and read back from config.
struct MacSettingsSaveAs: View {
    @CountsBody(MacSettingsSaveAs.self)
    private var countsBody

    @Environment(ConfigStore.self)
    private var configStore
    @Environment(Outputs.self)
    private var outputs
    @Environment(UiStore.self)
    private var uiStore
    @Environment(\.commandCount)
    private var commandCount

    /// The id of the preset whose edit sheet is open; the sheet reads the
    /// preset by it.
    private struct EditingPreset: Identifiable {
        let id: String
    }

    @State
    private var editingPreset: EditingPreset?

    var body: some View {
        SettingsPane(.saveAs) {
            Form {
                FormatsSection(
                    edit: { editingPreset = EditingPreset(id: $0) },
                    delete: { id in
                        set { try await outputs.deleteSavePreset(id) }
                    },
                    add: addPreset
                )
                namesSection
                extrasSection
            }
            .formStyle(.settings)
            // Inside the pane, so that the sheet reads the pane's page.
            .sheet(item: $editingPreset) { editing in
                SavePresetSheet(
                    presetId: editing.id,
                    isPresented: { editingPreset?.id == editing.id },
                    update: replacePreset,
                    onEnded: { editingPreset = nil }
                )
            }
        }
        .countsLayout(countsBody)
    }

    private var namesSection: some View {
        MacSection("Names") {
            MacFileNameFieldContainer(kind: .file)
            MacFileNameFieldContainer(kind: .folder)
        }
    }

    private var extrasSection: some View {
        MacSection {
            extraRow(
                "Embed cover art",
                isOn: configStore.config.saveExtras.embedCover,
                set: outputs.setSaveEmbedCover
            )
            extraRow(
                "Cover image in the folder",
                note:
                    "Adds cover.jpg, which many car stereos and players show.",
                isOn: configStore.config.saveExtras.coverFile,
                set: outputs.setSaveCoverFile
            )
            extraRow(
                "Loudness tags",
                note:
                    "Writes bae’s loudness measurements as ReplayGain, so other players even out the volume.",
                isOn: configStore.config.saveExtras.loudnessTags,
                set: outputs.setSaveLoudnessTags
            )
        } header: {
            Text("Extras")
        }
    }

    /// One switch of the Extras section, with the note that says what it does.
    private func extraRow(
        _ title: LocalizedStringKey,
        note: LocalizedStringKey? = nil,
        isOn: Bool,
        set write: @escaping @Sendable (Bool) async throws -> Void
    ) -> some View {
        SettingToggleRow(
            title: title,
            note: note,
            isOn: isOn,
            set: { on in set { try await write(on) } }
        )
    }

    /// Write a change of a preset's codec or quality, which keeps its name.
    private func replacePreset(_ preset: BridgeSavePreset) {
        set {
            if try await outputs.replaceSavePreset(preset) == .nameTaken {
                throw SavePresetNameTaken(name: preset.name)
            }
        }
    }

    /// Adds the preset core makes for a new format and opens its editor once
    /// config holds it.
    private func addPreset() {
        set {
            editingPreset = EditingPreset(
                id: try await outputs.addNewSavePreset()
            )
        }
    }

    /// Run a config write off the main thread — each is a durable file
    /// replace — and show a failure.
    private func set(_ apply: @escaping @MainActor () async throws -> Void) {
        UnansweredCommand.task(counting: commandCount) {
            do {
                try await apply()
            }
            catch {
                uiStore.showError(error)
            }
        }
    }
}

private struct FormatsSection: View {
    @CountsBody(FormatsSection.self)
    private var countsBody

    let edit: (String) -> Void
    let delete: (String) -> Void
    let add: () -> Void

    @Environment(ConfigStore.self)
    private var configStore

    var body: some View {
        // swiftlint:disable:next redundant_discardable_let
        let _ = countsBody
        let presets = configStore.savePresets
        let canDelete = configStore.canDeleteSavePreset
        MacSection {
            ForEach(presets, id: \.id) { preset in
                PresetRow(
                    preset: preset,
                    canDelete: canDelete,
                    edit: { edit(preset.id) },
                    delete: { delete(preset.id) }
                )
            }
        } header: {
            Text("Formats")
        } footer: {
            MacSheetFooter {
                MacButton("Add format…", action: add)
            }
        }
    }
}

/// Core refused a preset's write because another preset has its name, where
/// the screen had no field to say so in.
private struct SavePresetNameTaken: LocalizedError {
    let name: String

    var errorDescription: String? {
        String(localized: "Another format is named \(name).")
    }
}

/// The edit sheet of the preset `presetId`, drawn from the preset's own live
/// read. The sheet closes when the read returns no preset for the id.
private struct SavePresetSheet: View {
    @CountsBody(SavePresetSheet.self)
    private var countsBody

    let presetId: String
    /// Whether the pane still presents this sheet.
    let isPresented: @MainActor () -> Bool
    let update: (BridgeSavePreset) -> Void
    let onEnded: () -> Void

    @Environment(Outputs.self)
    private var outputs
    @Environment(UiStore.self)
    private var uiStore
    @Environment(\.commandCount)
    private var commandCount
    @State
    private var read = SavePresetRead()

    var body: some View {
        // A stack, not a group: it is on screen before the read answers, so
        // its appearance starts the read.
        ZStack {
            if case .showing(let preset) = read.state {
                SavePresetEditor(
                    preset: preset,
                    isPresented: isPresented,
                    changeFormat: { changeFormat(of: preset, to: $0) },
                    // A pop-up also selects the line it already has chosen.
                    update: { if $0 != preset { update($0) } },
                    rename: { try await outputs.replaceSavePreset($0) }
                )
            }
        }
        .readOnAppear {
            do {
                try read.open(
                    outputs.subscribeSavePreset(presetId),
                    fail: { uiStore.showError($0) }
                )
            }
            catch {
                uiStore.showError(error)
            }
        }
        .onDisappear { read.close() }
        .onChange(of: read.state) { _, state in
            if state == .ended { onEnded() }
        }
        .countsLayout(countsBody)
    }

    /// Switch the preset to `format`; core renames it from the stored
    /// presets in the same write.
    private func changeFormat(
        of preset: BridgeSavePreset,
        to format: BridgeSaveFormat
    ) {
        // The chosen format again changes nothing, and core would name a
        // format that has a default name anew.
        guard format != preset.codec.format else { return }
        let outputs = outputs
        let uiStore = uiStore
        UnansweredCommand.task(counting: commandCount) {
            do {
                try await outputs.changeSavePresetFormat(preset.id, format)
            }
            catch {
                uiStore.showError(error)
            }
        }
    }
}

/// What one save preset's live read has returned so far.
private enum SavePresetReadState: Equatable {
    /// The read has returned nothing yet.
    case waiting
    /// The read last returned this preset.
    case showing(BridgeSavePreset)
    /// The read returned that no preset has the id.
    case ended
}

/// One save preset's live read, while its edit sheet shows.
@MainActor
@Observable
private final class SavePresetRead {
    private(set) var state = SavePresetReadState.waiting
    @ObservationIgnored
    private var subscription:
        ScreenSubscription<PulledValues<BridgeSavePreset?>>?

    /// Follow `source`, handing a failed read to `fail`.
    func open(
        _ source: PulledValues<BridgeSavePreset?>,
        fail: @escaping @MainActor @Sendable (any Error) -> Void
    ) {
        subscription = ScreenSubscription(
            source,
            onValue: { [weak self] preset in
                self?.state = preset.map { .showing($0) } ?? .ended
            },
            onError: fail
        )
    }

    func close() {
        subscription = nil
    }
}

/// One format in the settings list: its name as text, as the board draws it,
/// and the ⋯ menu, which offers Edit… and Delete…. A click on the row opens
/// the edit sheet too.
private struct PresetRow: View {
    @CountsBody(PresetRow.self)
    private var countsBody

    let preset: BridgeSavePreset
    /// Core's answer for the list: the only format left can't be deleted.
    let canDelete: Bool
    let edit: () -> Void
    let delete: () -> Void

    @State
    private var confirmingDelete = false

    var body: some View {
        HStack(spacing: ThemeSpace.group) {
            // The menu's Edit… edits the format from the keyboard and
            // VoiceOver; the click is for the pointer.
            SavePresetSummaryRow(preset: preset)
                .contentShape(Rectangle())
                .onTapGesture(perform: edit)
            MacMoreMenu {
                FormatRowMenu.entries(canDelete: canDelete, edit: edit) {
                    confirmingDelete = true
                }
            }
            .macAlert(isPresented: $confirmingDelete) {
                DeleteFormatConfirmation.alert(named: preset.name) { delete() }
            }
        }
        .countsLayout(countsBody)
    }
}

/// The lines of a format's ⋯ menu.
enum FormatRowMenu {
    /// Edit… runs `edit`, and Delete…, off unless `canDelete`, runs `delete`.
    @MacMenuBuilder
    static func entries(
        canDelete: Bool,
        edit: @escaping () -> Void,
        delete: @escaping () -> Void
    ) -> [MacMenuEntry] {
        MacMenuItem("Edit…", action: edit)
        MacMenuItem("Delete…", disabled: !canDelete, action: delete)
    }
}

/// The alert that asks before a format is deleted.
enum DeleteFormatConfirmation {
    /// The alert for the format called `name`; Delete runs `onDelete`.
    static func alert(
        named name: String,
        onDelete: @escaping @MainActor () -> Void
    ) -> (MacAlertWords, [MacAlertButton]) {
        (
            MacAlertWords(String(localized: "Delete the \(name) format?")),
            [
                MacAlertButton(
                    String(localized: "Delete"),
                    role: .destructive,
                    action: onDelete
                ),
                MacAlertButton(String(localized: "Cancel"), role: .cancel),
            ]
        )
    }
}
