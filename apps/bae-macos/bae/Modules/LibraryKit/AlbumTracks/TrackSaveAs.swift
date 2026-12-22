import AppKit
import BaeKit
import BaeKitServices
import BaeKitStore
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

    /// Save `trackId` in a new task, which nothing cancels: the person asked
    /// for the file, so closing the screen or another save leaves this one
    /// running. Core renders the suggested stem from the library's one filename pattern; `failed` takes
    /// a failure rather than a raw title standing in. Saves nothing when the
    /// person cancels the panel. The ask for the name counts in
    /// `commandCount` from now, and the save from the person's answer in the
    /// panel.
    public func start(
        trackId: String,
        counting commandCount: UnansweredCount?,
        failed: @escaping @MainActor (any Error) -> Void
    ) {
        UnansweredCommand.task(counting: commandCount) {
            try await export.suggestedName(trackId)
        } then: { stem in
            do {
                try await save(trackId, as: stem.get(), counting: commandCount)
            }
            catch is CancellationError {
                // Core ended the save, as closing the library does.
            }
            catch {
                failed(error)
            }
        }
    }

    /// Ask where to put the track, under the name `stem`, and save it there.
    private func save(
        _ trackId: String,
        as stem: String,
        counting commandCount: UnansweredCount?
    ) async throws {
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
        try await UnansweredCommand.run(counting: commandCount) {
            try await export.saveTrack(
                trackId,
                url,
                panel.picker.selectedPresetId
            )
        }
    }
}
