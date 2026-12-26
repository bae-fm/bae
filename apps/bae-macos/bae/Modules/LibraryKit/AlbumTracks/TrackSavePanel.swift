import AppKit
import BaeKit
import BaeKitServices
import Foundation
import MacComponents
import MacServices
import UniformTypeIdentifiers

/// The pieces of a configured track-save panel: the panel itself and the
/// format picker the caller reads the chosen preset from.
struct SaveFilePanel {
    let savePanel: any FilePanel
    let picker: SaveFormatPicker
}

/// Builds the save panel for a track save, with its format picker
/// accessory swapping the extension as the format changes. The name never
/// depends on the format, so a format change leaves the stem alone.
enum TrackSavePanel {
    /// Build the save panel for a track save, seeded with `suggestedStem`, which
    /// core renders from the library's one filename pattern, and the format
    /// the last save used; the caller shows the panel and reads `picker` for
    /// the chosen preset, and stops it when the panel closes.
    @MainActor
    static func make(
        panels: any FilePanelPresenter,
        suggestedStem stem: String,
        configStore: ConfigStore,
        outputs: Outputs,
        openFormats: @escaping @MainActor () -> Void
    ) -> SaveFilePanel {
        let panel = panels.makeSavePanel()
        panel.canCreateDirectories = true

        let picker = SaveFormatPicker(
            configStore: configStore,
            outputs: outputs,
            frame: MacSavePanelFormat.popupFrame,
            openFormats: openFormats,
            onChange: { [weak panel] choice in
                // The stem, suggested or typed, stays as it is.
                guard let panel else { return }
                let stem = (panel.nameFieldStringValue as NSString)
                    .deletingPathExtension
                panel.nameFieldStringValue = "\(stem).\(choice.extensionName)"
                if let type = UTType(filenameExtension: choice.extensionName) {
                    panel.allowedContentTypes = [type]
                }
            }
        )
        let selected = picker.selectedChoice
        panel.nameFieldStringValue = "\(stem).\(selected.extensionName)"
        if let type = UTType(filenameExtension: selected.extensionName) {
            panel.allowedContentTypes = [type]
        }

        panel.accessoryView = MacSavePanelFormat(popup: picker.popup)

        return SaveFilePanel(savePanel: panel, picker: picker)
    }
}
