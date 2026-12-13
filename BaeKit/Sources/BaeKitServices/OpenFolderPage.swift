import BaeKit
import SwiftUI
import os.log

private let logger = Logger.bae("OpenFolderPage")

/// Opening a library folder's page at its provider, for sync's Open in
/// browser and the cloud home's.
@MainActor
public enum OpenFolderPage {
    /// Open `folder`'s page at its provider, and hand `failed` why when nothing
    /// opened it. coven records only an https address, so one Foundation can't
    /// read is a broken guarantee, reported as a bug.
    public static func open(
        _ folder: BridgeFolderLabel,
        openURL: OpenURLAction,
        bugReports: BugReports,
        failed: @escaping (DisplayError) -> Void
    ) {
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
                        localized:
                            "No app on this device opened the folder’s page."
                    )
                )
            )
        }
    }

    private static func brokenGuarantee(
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
            DisplayError(
                line: localizedCoreString("core.error.category.internal")
            )
        )
    }
}
