import AppKit
import BaeKit
import SwiftUI
import UniformTypeIdentifiers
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

/// A file panel: what the app uses of `NSSavePanel`, under AppKit's names.
@MainActor
public protocol FilePanel: AnyObject {
    var nameFieldStringValue: String { get set }
    var directoryURL: URL? { get set }
    var prompt: String! { get set }
    var canCreateDirectories: Bool { get set }
    var allowedContentTypes: [UTType] { get set }
    var accessoryView: NSView? { get set }
    var url: URL? { get }
    func runModal() -> NSApplication.ModalResponse
    func begin(
        completionHandler: @escaping (NSApplication.ModalResponse) -> Void
    )
}

/// A file panel that opens files and folders: what the app uses of
/// `NSOpenPanel`, under AppKit's names.
@MainActor
public protocol OpenFilePanel: FilePanel {
    var canChooseFiles: Bool { get set }
    var canChooseDirectories: Bool { get set }
    var allowsMultipleSelection: Bool { get set }
}

extension NSSavePanel: FilePanel {}
extension NSOpenPanel: OpenFilePanel {}

extension FilePanel {
    /// Shows the panel modally and returns what the person chose in it, or
    /// `nil` when they cancelled. A panel that closes with OK and no URL is a
    /// bug, which this reports to `bugReporter` and throws as the error to
    /// show the person.
    public func runModal(
        reportingTo bugReporter: BugReports
    ) throws -> URL? {
        try chosen(answered: runModal(), reportingTo: bugReporter)
    }

    /// `runModal(reportingTo:)` without blocking the app.
    public func begin(
        reportingTo bugReporter: BugReports
    ) async throws -> URL? {
        let response = await withCheckedContinuation { continuation in
            begin { continuation.resume(returning: $0) }
        }
        return try chosen(answered: response, reportingTo: bugReporter)
    }

    private func chosen(
        answered response: NSApplication.ModalResponse,
        reportingTo bugReporter: BugReports
    ) throws -> URL? {
        guard response == .OK else { return nil }
        guard let url else {
            throw logger.reportBug(
                operation: "Read what a file panel chose",
                detail: "The panel answered OK with no URL",
                to: bugReporter
            )
        }
        return url
    }
}

/// How the app makes its file panels, and how it shows a folder in Finder. The
/// app makes every open and save panel through the window's `filePanels`, so
/// that a test makes a panel of its own and answers it. macOS draws a
/// real panel out of process: making one blocks the main thread until that
/// process answers, and the window's key and main changes that its arrival and
/// its close cause land at different times on each run. A test's presenter also
/// records a folder shown in Finder, so that no Finder window opens.
@MainActor
public protocol FilePanelPresenter {
    /// A new open panel, for the caller to set up and show.
    func makeOpenPanel() -> any OpenFilePanel

    /// A new save panel, for the caller to set up and show.
    func makeSavePanel() -> any FilePanel

    /// Reveals in Finder, selected, the folder whose path is `folder`, coven's
    /// bytes for it.
    func reveal(folder: Data)

    /// Reveals in Finder, selected, the file or folder whose path is `item`,
    /// coven's bytes for it.
    func reveal(item: Data)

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

/// Makes macOS's own panels.
@MainActor
public struct SystemFilePanels: FilePanelPresenter {
    nonisolated public init() {}

    public func makeOpenPanel() -> any OpenFilePanel {
        NSOpenPanel()
    }

    public func makeSavePanel() -> any FilePanel {
        NSSavePanel()
    }

    public func reveal(folder: Data) {
        SystemActions.revealInFinder(folder: folder)
    }

    public func reveal(item: Data) {
        SystemActions.revealInFinder(item: item)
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
}
