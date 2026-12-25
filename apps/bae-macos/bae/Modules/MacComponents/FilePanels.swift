import AppKit
import SwiftUI

/// How the app shows a file panel and gets the person's answer, and how it
/// shows a folder in Finder. The app shows every open and save panel through
/// the window's `filePanels`, so that a test can answer each one at once:
/// macOS draws a real panel out of process, and the window's key and main
/// changes that its arrival and its close cause land at different times on
/// each run. A test's presenter records a folder shown in Finder, so that no
/// Finder window opens.
@MainActor
public protocol FilePanelPresenter {
    /// Shows `panel` modally and returns how the person closed it.
    func runModal(_ panel: NSSavePanel) -> NSApplication.ModalResponse

    /// Shows `panel` without blocking the app, and returns how the person
    /// closed it.
    func begin(_ panel: NSSavePanel) async -> NSApplication.ModalResponse

    /// Reveals in Finder, selected, the folder whose path is `folder`, coven's
    /// bytes for it.
    func reveal(folder: Data)
}

extension EnvironmentValues {
    /// The presenter of the window's file panels: macOS's own in a window the
    /// person uses, a test's in a window a test opens.
    @Entry
    public var filePanels: any FilePanelPresenter = SystemFilePanels()
}

/// Shows each panel on screen, as macOS draws it.
@MainActor
public struct SystemFilePanels: FilePanelPresenter {
    nonisolated public init() {}

    public func runModal(_ panel: NSSavePanel) -> NSApplication.ModalResponse {
        panel.runModal()
    }

    public func begin(_ panel: NSSavePanel) async -> NSApplication.ModalResponse
    {
        await withCheckedContinuation { continuation in
            panel.begin { continuation.resume(returning: $0) }
        }
    }

    public func reveal(folder: Data) {
        SystemActions.revealInFinder(folder: folder)
    }
}
