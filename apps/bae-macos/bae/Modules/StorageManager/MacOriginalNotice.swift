import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import MacComponents
import MacServices
import SwiftUI

/// What happened to a release's original files on the Mac that keeps the
/// library, and what the person can do about it: a warning with Reveal in
/// Finder, which shows the first of the files, or the nearest folder above it
/// that is there. Nothing uploads there, so it speaks of no upload.
public struct MacOriginalNotice: View {
    @CountsBody(MacOriginalNotice.self)
    private var countsBody

    /// Where the notice shows, which decides how it looks.
    public enum Place: Sendable {
        /// A filled notice in the release's Storage sheet.
        case storageSheet
        /// A row at the top of the Storage Manager's inspector: a quiet
        /// notice with the row's padding and the line under it.
        case inspector
    }

    @Environment(StorageReads.self)
    private var storageReads
    @Environment(UiStore.self)
    private var uiStore
    @Environment(\.filePanels)
    private var filePanels
    @Environment(\.commandCount)
    private var commandCount

    let releaseId: String
    let originals: BridgeUnavailableOriginals
    let place: Place

    public init(
        releaseId: String,
        originals: BridgeUnavailableOriginals,
        place: Place
    ) {
        self.releaseId = releaseId
        self.originals = originals
        self.place = place
    }

    public var body: some View {
        Group {
            switch place {
            case .storageSheet:
                notice(.filled)
            case .inspector:
                VStack(spacing: 0) {
                    notice(.quiet)
                        .padding(.horizontal, ThemeSpace.edge)
                        .padding(.vertical, ThemeSpace.related)
                    MacDivider()
                }
            }
        }
        .countsLayout(countsBody)
    }

    private func notice(_ look: NoticeLook) -> some View {
        MacNotice(
            title: originals.noticeTitle,
            advice: originals.noticeAdvice,
            error: nil,
            tone: .warning,
            look: look,
            action: ErrorAction("Reveal in Finder", perform: reveal),
            buttons: .below
        )
    }

    private func reveal() {
        let (releaseId, fileName) = (releaseId, originals.fileName)
        let originalPlace = storageReads.originalPlace
        UnansweredCommand.task(counting: commandCount) {
            do {
                if let place = try await originalPlace(releaseId, fileName) {
                    filePanels.reveal(item: place)
                }
                else {
                    uiStore.showError(
                        DisplayError(
                            line: String(
                                localized:
                                    "This release is no longer in the library."
                            )
                        )
                    )
                }
            }
            catch { uiStore.showError(error) }
        }
    }
}

extension BridgeUnavailableOriginals {
    /// What happened: the file by name, or how many files have the problem.
    var noticeTitle: String {
        let count = Int64(files)
        return switch problem {
        case .missing:
            if files == 1 {
                String(localized: "\(fileName) is missing")
            }
            else {
                String(localized: "\(count) files are missing")
            }
        case .changed:
            if files == 1 {
                String(localized: "\(fileName) has changed")
            }
            else {
                String(localized: "\(count) files have changed")
            }
        case .permissionDenied, .unreadable:
            if files == 1 {
                String(localized: "bae cannot open \(fileName)")
            }
            else {
                String(localized: "bae cannot open \(count) files")
            }
        }
    }

    /// What the person can do about it.
    var noticeAdvice: String {
        switch problem {
        case .missing:
            if files == 1 {
                String(
                    localized:
                        "Put it back in its folder, or connect the drive it is on."
                )
            }
            else {
                String(
                    localized:
                        "Put them back in their folder, or connect the drive they are on."
                )
            }
        case .changed:
            if files == 1 {
                String(
                    localized:
                        "Put the original file back, or delete this release and import it again."
                )
            }
            else {
                String(
                    localized:
                        "Put the original files back, or delete this release and import it again."
                )
            }
        case .permissionDenied, .unreadable:
            if files == 1 {
                String(
                    localized:
                        "Check that your account on this computer may read the file."
                )
            }
            else {
                String(
                    localized:
                        "Check that your account on this computer may read the files."
                )
            }
        }
    }
}
