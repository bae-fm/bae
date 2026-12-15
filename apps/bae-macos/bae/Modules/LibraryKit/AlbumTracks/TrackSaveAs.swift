import AppKit
import BaeKit
import BaeKitServices
import MacComponents
import MacServices
import OSLog

/// A track's Save as…: asks core for the file's name, asks the person where to
/// put the file and in which format, and saves the track there. The album
/// page and every other track list's menu share it.
@MainActor
public struct TrackSaveAs {
    let panels: any FilePanelPresenter
    let export: TrackSave
    let configStore: ConfigStore
    let outputs: Outputs
    /// Open the settings page that sets the save formats.
    let openFormats: @MainActor () -> Void

    public init(
        panels: any FilePanelPresenter,
        export: TrackSave,
        configStore: ConfigStore,
        outputs: Outputs,
        openFormats: @escaping @MainActor () -> Void
    ) {
        self.panels = panels
        self.export = export
        self.configStore = configStore
        self.outputs = outputs
        self.openFormats = openFormats
    }

    /// Save `trackId`. Core renders the suggested stem from the library's one
    /// filename pattern; a failure throws rather than falling back to a raw
    /// title. Returns without saving when the person cancels the panel.
    public func run(trackId: String) async throws {
        let stem = try await export.suggestedName(trackId)
        let panel = TrackSavePanel.make(
            suggestedStem: stem,
            configStore: configStore,
            outputs: outputs,
            openFormats: openFormats
        )
        defer { panel.picker.stop() }
        let response = await panels.begin(panel.savePanel)
        guard response == .OK else {
            return  // user cancelled the save panel
        }
        guard let url = panel.savePanel.url else {
            Logger.bae("export")
                .warning("save panel returned .OK with no URL; skipping save")
            return
        }
        try await export.saveTrack(
            trackId,
            url,
            panel.picker.selectedPresetId
        )
    }
}
