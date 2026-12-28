import BaeKit
import BaeKitStore
import Foundation
import UniformTypeIdentifiers
import os.log

private let logger = Logger.bae("ImportFolderEntry")

/// The one way a folder someone chose becomes something to import. The folder
/// picker (from the menu, the import tab or the empty library), a drop on the
/// window and Finder's Open With all come through here, so what each of them
/// checks, reports and navigates to is the same: the folder is handed to core
/// and the window goes to the import tab, where its releases appear as the
/// scan finds them.
@MainActor
public struct ImportFolderEntry {
    let importer: Importer
    let uiStore: UiStore

    public init(
        importer: Importer,
        uiStore: UiStore
    ) {
        self.importer = importer
        self.uiStore = uiStore
    }

    /// What the folder picker handed back: a folder, or why there is none.
    public func take(_ result: Result<URL, any Error>) {
        switch result {
        case .success(let url):
            take(url)
        case .failure(let error):
            report(error)
        }
    }

    /// Take in the folder at `url`. Only a folder can be imported; anything
    /// else is said so rather than ignored, as is why a path can't be read.
    @discardableResult
    public func take(_ url: URL) -> Task<Void, Never>? {
        var status = stat()
        guard stat(url.path, &status) == 0 else {
            report(unread: url, code: errno)
            return nil
        }
        guard status.st_mode & S_IFMT == S_IFDIR else {
            uiStore.showError(
                String(localized: "Choose a folder to import, not a file")
            )
            return nil
        }
        uiStore.navigateToImport()
        return UnansweredCommand.task(counting: importer.unanswered) {
            do {
                try await importer.addWatchedFolder(url.pathBytes)
            }
            catch {
                report(error)
            }
        }
    }

    /// Take in every folder dropped on the window, each as if it were chosen.
    /// Declines a drop that holds anything but files.
    public func take(dropped providers: [NSItemProvider]) -> Bool {
        let fileURL = UTType.fileURL.identifier
        guard !providers.isEmpty,
            providers.allSatisfy({
                $0.hasItemConformingToTypeIdentifier(fileURL)
            })
        else {
            return false
        }
        providers.loadDropped(
            .fileURL,
            counting: importer.unanswered,
            read: { item in
                (item as? Data)
                    .flatMap { URL(dataRepresentation: $0, relativeTo: nil) }
            },
            then: { loaded in
                for item in loaded {
                    switch item {
                    case .success(let url): take(url)
                    case .failure(let unread): report(dropped: unread)
                    }
                }
            }
        )
        return true
    }

    /// Says that a dropped item can't be read, with why as the details.
    private func report(dropped unread: UnreadDroppedItem) {
        logger.error("could not read a dropped item: \(unread.reason)")
        uiStore.showError(
            DisplayError(
                line: String(localized: "Could not read dropped item"),
                detail: unread.reason
            )
        )
    }

    /// Says why the path at `url` can't be read, with the system's error for
    /// `code` as the details.
    private func report(unread url: URL, code: Int32) {
        let system = String(cString: strerror(code))
        logger.error("could not read the chosen folder \(url.path): \(system)")
        let why =
            code == ENOENT
            ? String(localized: "The folder is no longer there.")
            : localizedCoreString("core.error.category.folder_scan")
        uiStore.showError(
            DisplayError(line: why, detail: system)
                .addingContext(String(localized: "Could not add folder"))
        )
    }

    /// `DisplayError` is nil when core says the failure has no line — a
    /// cancellation — and there is then no alert to raise. Passing the typed
    /// failure rather than a formatted `String` is what keeps the fault line
    /// and Copy details in the alert; `addingContext` puts the operation in
    /// front of core's line without discarding either.
    private func report(_ error: any Error) {
        guard let displayed = DisplayError(error) else { return }
        uiStore.showError(
            displayed.addingContext(String(localized: "Could not add folder"))
        )
    }
}
