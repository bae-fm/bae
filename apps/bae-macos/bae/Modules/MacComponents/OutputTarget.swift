import AppKit
import BaeKit
import BaeKitServices
import Foundation
import MacServices

/// One preset the user can pick in a save flow: its display name, the file
/// extension its codec produces (as core gives it), and its id. Built from the
/// configured presets, every one of which a track and a release save offer.
public struct SaveFormatChoice {
    let title: String
    public let extensionName: String
    let presetId: String

    static func choices(presets: [BridgeSavePreset]) -> [SaveFormatChoice] {
        presets.map {
            SaveFormatChoice(
                title: $0.name,
                extensionName: $0.codec.fileExtension,
                presetId: $0.id
            )
        }
    }
}

/// A resolved release-save destination: the chosen folder plus the preset to
/// render with.
public struct ReleaseSaveTarget {
    public let targetDir: URL
    public let presetId: String
}

/// Destination pickers for release-level output. Export chooses a folder only
/// (verbatim, no format); save chooses a folder plus a preset. Both seed and
/// write back `lastOutputFolder` (per-device UI memory, not synced config).
/// Returns `nil` when the user cancels, so the caller enqueues nothing.
public enum OutputTarget {
    /// UserDefaults key for the last folder a release output was written to.
    /// Per-device UI convenience, not synced config — it only seeds the picker.
    static let lastOutputFolderKey = "lastOutputFolder"

    /// Verbatim export: a plain folder dialog, no format anywhere. Returns the
    /// chosen directory.
    @MainActor
    public static func resolveExportDir(
        panels: any FilePanelPresenter,
        reportingTo bugReporter: any BridgeBugReporter
    ) throws -> URL? {
        let panel = makeFolderPanel(panels)
        guard
            let url = try panel.runModal(reportingTo: bugReporter)
        else {
            return nil
        }
        UserDefaults.standard.set(
            url.path(percentEncoded: false),
            forKey: lastOutputFolderKey
        )
        return url
    }

    /// Release save: a folder dialog with a format-picker accessory, starting
    /// at the format the last save used. The dialog does not block the app, so
    /// Edit Formats… can open Settings in front of it. Returns the chosen
    /// folder plus preset id.
    @MainActor
    public static func resolveReleaseSave(
        panels: any FilePanelPresenter,
        configStore: ConfigStore,
        outputs: Outputs,
        openFormats: @escaping @MainActor () -> Void,
        reportingTo bugReporter: any BridgeBugReporter
    ) async throws -> ReleaseSaveTarget? {
        let panel = makeFolderPanel(panels)
        let picker = SaveFormatPicker(
            configStore: configStore,
            outputs: outputs,
            frame: MacSavePanelFormat.popupFrame,
            openFormats: openFormats,
            onChange: { _ in }
        )
        defer { picker.stop() }
        panel.accessoryView = MacSavePanelFormat(popup: picker.popup)
        guard
            let url = try await panel.begin(reportingTo: bugReporter)
        else {
            return nil
        }
        UserDefaults.standard.set(
            url.path(percentEncoded: false),
            forKey: lastOutputFolderKey
        )
        return ReleaseSaveTarget(
            targetDir: url,
            presetId: picker.selectedPresetId
        )
    }

    @MainActor
    private static func makeFolderPanel(
        _ panels: any FilePanelPresenter
    ) -> any OpenFilePanel {
        let panel = panels.makeOpenPanel()
        panel.canChooseDirectories = true
        panel.canChooseFiles = false
        panel.canCreateDirectories = true
        panel.prompt = String(localized: "Export here")
        if let last = UserDefaults.standard.string(forKey: lastOutputFolderKey),
            !last.isEmpty
        {
            panel.directoryURL = URL(fileURLWithPath: last)
        }
        return panel
    }
}
