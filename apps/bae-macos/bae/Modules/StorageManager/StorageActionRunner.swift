import AppKit
import BaeKit
import BaeKitServices
import BaeKitStore
import MacComponents
import MacServices
import Observation
import ReleaseEditing
import SwiftUI

/// Runs Storage Manager row context-menu actions against a set of releases.
///
/// The Storage Manager rows render the `storageActions` the core already
/// computed per release (plus the cancel a transitioning release offers);
/// this type performs the chosen transition for every targeted release,
/// reusing the same `ReleaseEditor` / `Sync` service calls the album-detail
/// "Manage storage…" sheet uses. Errors surface through `UiStore` (shown by the
/// Storage Manager window's alert); subscribed rows and outbox values carry
/// transition results.
///
/// Moving to cloud storage is confirmed first, beside the stored pin choice,
/// so it stashes the targets in `pendingMoveToCloud` and the view presents
/// `moveToCloudConfirmation`. Making
/// a release local opens an `NSOpenPanel` for the destination folder. The other
/// transitions run straight away. Unpin asks first while "Ask before
/// unpinning" is on, so it stashes the targets in `pendingUnpin` and the view
/// shows the alert (`unpinConfirmation`).
///
/// Every action passes core the ids the person picked. Core refuses a
/// release it can't act on, and the Storage Manager window shows the refusal.
@MainActor
@Observable
public final class StorageActionRunner {
    private let releaseEditor: ReleaseEditor
    private let sync: Sync
    private let downloads: Downloads
    private let outputs: Outputs
    private let configStore: ConfigStore
    private let uiStore: UiStore
    /// Shows each open panel.
    private let panels: any FilePanelPresenter
    /// Takes a panel's bug.
    private let bugReporter: any BridgeBugReporter
    /// Opens Settings at the Save as pane, in front of a save panel.
    private let openSaveAsSettings: @MainActor () -> Void
    /// Where each action's calls count.
    private let commandCount: UnansweredCount?

    /// Releases awaiting the "Move to cloud" confirm sheet. Non-nil while
    /// the sheet is up; the view binds its presentation to this.
    var pendingMoveToCloud: [String]?

    /// Releases awaiting the Unpin alert. Non-nil while it is up; the view
    /// binds its presentation to this.
    var pendingUnpin: PendingUnpin?

    init(
        releaseEditor: ReleaseEditor,
        sync: Sync,
        downloads: Downloads,
        outputs: Outputs,
        configStore: ConfigStore,
        uiStore: UiStore,
        panels: any FilePanelPresenter,
        bugReporter: any BridgeBugReporter,
        openSaveAsSettings: @escaping @MainActor () -> Void,
        counting commandCount: UnansweredCount?
    ) {
        self.releaseEditor = releaseEditor
        self.sync = sync
        self.downloads = downloads
        self.outputs = outputs
        self.configStore = configStore
        self.uiStore = uiStore
        self.panels = panels
        self.bugReporter = bugReporter
        self.openSaveAsSettings = openSaveAsSettings
        self.commandCount = commandCount
    }

    /// Export each release verbatim to a folder chosen once for the whole batch.
    /// No folder chosen → nothing enqueued. Each enqueue joins the in-memory
    /// output queue, which serializes the batch and reports progress via the
    /// Exporting pane.
    func export(releaseIds: [String]) {
        guard
            let targetDir = chosen({
                try OutputTarget.resolveExportDir(
                    panels: panels,
                    reportingTo: bugReporter
                )
            })
        else {
            return
        }
        UnansweredCommand.task(counting: commandCount) { [self] in
            for releaseId in releaseIds {
                do {
                    try await outputs.enqueueExport(releaseId, targetDir)
                }
                catch {
                    uiStore.showError(error)
                    return
                }
            }
        }
    }

    /// Save each release under one preset + folder chosen once for the whole
    /// batch. No folder chosen → nothing enqueued. Joins the same output queue as
    /// export.
    func saveAs(releaseIds: [String]) {
        Task {
            let answer: ReleaseSaveTarget?
            do {
                answer = try await OutputTarget.resolveReleaseSave(
                    panels: panels,
                    configStore: configStore,
                    outputs: outputs,
                    openFormats: openSaveAsSettings,
                    reportingTo: bugReporter
                )
            }
            catch {
                uiStore.showError(error)
                return
            }
            guard let target = answer else { return }
            // The saves count from the person's answer in the panel.
            await UnansweredCommand.run(counting: commandCount) {
                for releaseId in releaseIds {
                    do {
                        try await outputs.enqueueReleaseSave(
                            releaseId,
                            target.targetDir,
                            target.presetId
                        )
                    }
                    catch {
                        uiStore.showError(error)
                        return
                    }
                }
            }
        }
    }

    /// Run `action` against every release `releaseIds` names, which the Unpin
    /// alert names as `naming` says. Moving to cloud
    /// defers to the confirm sheet; moving to This Mac asks for a destination folder
    /// once and queues the whole batch on the download queue, each release in
    /// a folder of its own below it; pin enqueues the whole batch on the
    /// download queue; unpin asks first while the setting says to, then releases
    /// the whole batch's pins in one call.
    func run(
        _ action: BridgeReleaseStorageAction,
        releaseIds: [String],
        naming: PendingUnpin.Naming
    ) {
        switch action {
        case .upload:
            pendingMoveToCloud = releaseIds
        case .moveToThisDevice:
            moveToThisDevice(releaseIds: releaseIds)
        case .pin:
            // Pinning routes through the download queue, which
            // serializes the batch and reports progress via the Downloads pane
            // and per-release transfer events — not an awaited per-release loop.
            UnansweredCommand.task(counting: commandCount) { [self] in
                do { try await downloads.queuePins(releaseIds) }
                catch { uiStore.showError(error) }
            }
        case .unpin:
            if UnpinAsk.asks(
                askBeforeUnpinning: configStore.config.askBeforeUnpinning
            ) {
                pendingUnpin = PendingUnpin(
                    releaseIds: releaseIds,
                    naming: naming
                )
            }
            else {
                unpin(releaseIds, steps: UnpinAsk.withoutAsking)
            }
        }
    }

    /// How the Unpin alert closed: the releases it asked about unpin as the
    /// answer says.
    func answerUnpin(_ pending: PendingUnpin, _ answer: UnpinAsk.Answer) {
        let steps = UnpinAsk.steps(after: answer)
        guard !steps.isEmpty else { return }
        unpin(pending.releaseIds, steps: steps)
    }

    private func unpin(_ releaseIds: [String], steps: [UnpinAsk.Step]) {
        let downloads = downloads
        UnansweredCommand.task(counting: commandCount) { [self] in
            do {
                try await UnpinAsk.run(
                    steps,
                    stopAsking: {
                        try await downloads.setAskBeforeUnpinning(false)
                    },
                    unpin: { try await downloads.unpinReleases(releaseIds) }
                )
            }
            catch { uiStore.showError(error) }
        }
    }

    /// Confirm callback for `moveToCloudConfirmation`: admit each pending
    /// release independently.
    func confirmMoveToCloud() {
        guard let releaseIds = pendingMoveToCloud else {
            preconditionFailure("move-to-cloud confirmation has no releases")
        }
        pendingMoveToCloud = nil
        UnansweredCommand.task(counting: commandCount) { [self] in
            do {
                try await releaseEditor.moveReleasesToCloud(releaseIds)
            }
            catch {
                uiStore.showError(error)
            }
        }
    }

    func cancelMoveToCloud() {
        pendingMoveToCloud = nil
    }

    /// Cancel each release's in-progress transition (pin / upload / move to This Mac),
    /// leaving it in its prior state — core dispatches to whichever is running.
    func cancelTransitions(releaseIds: [String]) {
        UnansweredCommand.task(counting: commandCount) { [self] in
            for id in releaseIds {
                do {
                    try await sync.cancelReleaseTransition(id)
                }
                catch {
                    uiStore.showError(error)
                    return
                }
            }
        }
    }

    /// Prompt for the folder a local release's files move into. Returns
    /// the chosen directory, or nil when the user cancels the panel.
    public static func promptMoveToThisDeviceDestination(
        panels: any FilePanelPresenter,
        reportingTo bugReporter: any BridgeBugReporter
    ) throws -> URL? {
        let panel = NSOpenPanel()
        panel.canChooseDirectories = true
        panel.canChooseFiles = false
        panel.canCreateDirectories = true
        panel.prompt = String(localized: "Move here")
        return try panels.runModal(panel, reportingTo: bugReporter)
    }

    /// What the person chose in the panel `ask` shows, or `nil` when they
    /// cancelled, or when the panel failed, which the window's alert then
    /// says.
    private func chosen(_ ask: () throws -> URL?) -> URL? {
        do {
            return try ask()
        }
        catch {
            uiStore.showError(error)
            return nil
        }
    }

    private func moveToThisDevice(releaseIds: [String]) {
        guard
            let newPath = chosen({
                try Self.promptMoveToThisDeviceDestination(
                    panels: panels,
                    reportingTo: bugReporter
                )
            })
        else {
            return
        }
        UnansweredCommand.task(counting: commandCount) { [self] in
            do {
                try await releaseEditor.moveReleasesToThisDevice(
                    releaseIds,
                    newPath
                )
            }
            catch {
                uiStore.showError(error)
            }
        }
    }
}
