import SwiftUI
import os.log

private let logger = Logger.bae("OpenFolderPage")

/// Open `folder`'s page at its provider, and hand `failed` why when nothing
/// opened it. coven records an https address for every Dropbox and OneDrive
/// folder, and core offers Open in browser only for such a folder, so a
/// missing folder or an address Foundation can't read is a broken guarantee,
/// reported as a bug.
@MainActor
public func openFolderPage(
    _ folder: BridgeFolderLabel?,
    openURL: OpenURLAction,
    bugReports: BugReports,
    failed: @escaping (DisplayError) -> Void
) {
    guard let folder else {
        brokenGuarantee(
            "Open in browser showed for storage with no folder",
            bugReports,
            failed
        )
        return
    }
    guard let url = URL(string: folder.webUrl) else {
        brokenGuarantee(
            "the folder's web address isn't a URL: \(folder.webUrl)",
            bugReports,
            failed
        )
        return
    }
    openURL(url) { opened in
        guard !opened else { return }
        logger.warning("no app opened the folder's web address \(url)")
        failed(
            DisplayError(
                line: String(
                    localized: "No app on this device opened the folder’s page."
                )
            )
        )
    }
}

@MainActor
private func brokenGuarantee(
    _ detail: String,
    _ bugReports: BugReports,
    _ failed: (DisplayError) -> Void
) {
    logger.error("\(detail)")
    bugReports.report(
        operation: "open the folder in the browser",
        detail: detail
    )
    failed(
        DisplayError(line: localizedCoreString("core.error.category.internal"))
    )
}
