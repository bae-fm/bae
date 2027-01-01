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
    let look: NoticeLook

    public init(
        releaseId: String,
        originals: BridgeUnavailableOriginals,
        look: NoticeLook = .filled
    ) {
        self.releaseId = releaseId
        self.originals = originals
        self.look = look
    }

    public var body: some View {
        MacNotice(
            title: originals.noticeTitle,
            advice: originals.noticeAdvice,
            error: nil,
            tone: .warning,
            look: look,
            action: ErrorAction("Reveal in Finder", perform: reveal),
            buttons: .below
        )
        .countsLayout(countsBody)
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
            files == 1
                ? String(localized: "\(fileName) is missing")
                : String(localized: "\(count) files are missing")
        case .changed:
            files == 1
                ? String(localized: "\(fileName) has changed")
                : String(localized: "\(count) files have changed")
        case .permissionDenied, .unreadable:
            files == 1
                ? String(localized: "bae cannot open \(fileName)")
                : String(localized: "bae cannot open \(count) files")
        }
    }

    /// What the person can do about it.
    var noticeAdvice: String {
        switch problem {
        case .missing:
            files == 1
                ? String(
                    localized:
                        "Put it back in its folder, or connect the drive it is on."
                )
                : String(
                    localized:
                        "Put them back in their folder, or connect the drive they are on."
                )
        case .changed:
            files == 1
                ? String(
                    localized:
                        "Put the original file back, or delete this release and import it again."
                )
                : String(
                    localized:
                        "Put the original files back, or delete this release and import it again."
                )
        case .permissionDenied, .unreadable:
            files == 1
                ? String(
                    localized:
                        "Check that your account on this computer may read the file."
                )
                : String(
                    localized:
                        "Check that your account on this computer may read the files."
                )
        }
    }
}
