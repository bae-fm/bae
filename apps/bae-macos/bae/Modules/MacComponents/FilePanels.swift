import AppKit
import BaeKit
import SwiftUI
import os.log

/// Why Finder did not show a folder.
public enum FinderError: Equatable, Sendable {
    /// Nothing is at the folder's path.
    case missing
    /// macOS did not show the folder.
    case failed

    /// The line the app says it with.
    public var line: String {
        switch self {
        case .missing: String(localized: "The folder is no longer there.")
        case .failed: String(localized: "Could not show the folder in Finder.")
        }
    }
}

private let logger = Logger.bae("FilePanels")

/// How the app shows a file panel and gets what the person chose, and how it
/// shows a folder in Finder. The app shows every open and save panel through
/// the window's `filePanels`, so that a test can answer each one at once:
/// macOS draws a real panel out of process, and the window's key and main
/// changes that its arrival and its close cause land at different times on
/// each run. A test's presenter records a folder shown in Finder, so that no
/// Finder window opens.
@MainActor
public protocol FilePanelPresenter {
    /// Shows `panel` modally and returns what the person chose in it, or
    /// `nil` when they cancelled.
    func runModal(_ panel: NSSavePanel) -> URL?

    /// Shows `panel` without blocking the app, and returns what the person
    /// chose in it, or `nil` when they cancelled.
    func begin(_ panel: NSSavePanel) async -> URL?

    /// Reveals in Finder, selected, the folder whose path is `folder`, coven's
    /// bytes for it.
    func reveal(folder: Data)

    /// Opens a Finder window on the folder at `path`, and returns why Finder
    /// did not show it, or nil when it did.
    func openInFinder(folderAt path: String) -> FinderError?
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

    public func runModal(_ panel: NSSavePanel) -> URL? {
        chosen(in: panel, answered: panel.runModal())
    }

    public func begin(_ panel: NSSavePanel) async -> URL? {
        let response = await withCheckedContinuation { continuation in
            panel.begin { continuation.resume(returning: $0) }
        }
        return chosen(in: panel, answered: response)
    }

    public func reveal(folder: Data) {
        SystemActions.revealInFinder(folder: folder)
    }

    public func openInFinder(folderAt path: String) -> FinderError? {
        guard FileManager.default.fileExists(atPath: path) else {
            logger.warning("no folder to show in Finder at \(path)")
            return .missing
        }
        guard
            NSWorkspace.shared.selectFile(
                nil,
                inFileViewerRootedAtPath: path
            )
        else {
            logger.warning("Finder did not show the folder at \(path)")
            return .failed
        }
        return nil
    }

    private func chosen(
        in panel: NSSavePanel,
        answered response: NSApplication.ModalResponse
    ) -> URL? {
        guard response == .OK else { return nil }
        guard let url = panel.url else {
            logger.warning("a file panel answered OK with no URL")
            return nil
        }
        return url
    }
}
