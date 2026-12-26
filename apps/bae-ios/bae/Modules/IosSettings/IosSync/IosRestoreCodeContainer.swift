import BaeKit
import BaeKitServices
import BaeKitViews
import IosComponents
import SwiftUI
import UIKit
import os.log

private let logger = Logger.bae("IosRestoreCodeContainer")

/// The Sync page's restore code from `reveal`: a spinner while bae makes it,
/// then the code masked or shown with Show code or Hide, Copy and Print, or
/// why bae could not make it. Copy copies the whole code, shown or not, and
/// Print prints the code's page, which names where `location` keeps the
/// library, and says under the code why a print failed.
struct IosRestoreCodeContainer: View {
    @CountsBody(IosRestoreCodeContainer.self)
    private var countsBody

    let reveal: RestoreCodeReveal
    let location: BridgeStorageLocation

    @Environment(BugReports.self)
    private var bugReports
    /// The moment a shot fixes, which the printed page's date reads in
    /// place of the clock.
    @Environment(\.clockNow)
    private var clockNow

    /// Why the last print failed, until the next one.
    @State
    private var printFailure: DisplayError?

    var body: some View {
        Group {
            switch reveal.state {
            case .closed:
                EmptyView()
            case .loading:
                IosSection(Text("Restore code")) {
                    IosSpinner(Text("Making your restore code…"))
                        .padding(.horizontal, ThemeSpace.edge)
                }
            case .masked(let share):
                code(share, groups: share.maskedGroups.joined(separator: " "), shown: false)
            case .shown(let share):
                code(share, groups: share.code, shown: true)
            case .failed(let error):
                IosSection(Text("Restore code")) {
                    IosNotice(Text(verbatim: error.line), tone: .danger)
                }
            }
        }
        .countsLayout(countsBody)
    }

    private func code(
        _ share: BridgeRestoreCodeShare,
        groups: String,
        shown: Bool
    ) -> some View {
        VStack(alignment: .leading, spacing: 0) {
            restoreCode(share, groups: groups, shown: shown)
            if let printFailure {
                IosNotice(Text(verbatim: printFailure.line), tone: .danger)
                    .padding(.horizontal, ThemeSpace.edge)
            }
        }
    }

    private func restoreCode(
        _ share: BridgeRestoreCodeShare,
        groups: String,
        shown: Bool
    ) -> some View {
        IosRestoreCode(
            groups: groups,
            shown: shown,
            s3: isS3,
            onShow: reveal.show,
            onHide: reveal.hide,
            onCopy: { Pasteboard.copy(share.code) },
            onPrint: {
                printFailure = nil
                RestoreCodePrinting.print(
                    RestoreCodePage(
                        code: share.code,
                        location: location.accountLine,
                        date: clockNow ?? .now
                    ),
                    bugReports: bugReports
                ) { printFailure = $0 }
            }
        )
    }

    /// An S3 library's storage opens only with an access key, which the code
    /// doesn't carry.
    private var isS3: Bool {
        if case .s3 = location { return true }
        return false
    }
}

/// Prints a `RestoreCodePage` through the system's print sheet: the page
/// drawn into a PDF of its own size. A print that fails hands `failed` why.
@MainActor
enum RestoreCodePrinting {
    static func print(
        _ page: RestoreCodePage,
        bugReports: BugReports,
        failed: @escaping (DisplayError) -> Void
    ) {
        guard let pdf = pdf(of: page) else {
            logger.reportBug(
                operation: "print the restore code",
                detail:
                    "Core Graphics made no PDF context for the restore code's page",
                to: bugReports
            )
            failed(DisplayError(line: localizedCoreString("core.error.category.internal")))
            return
        }
        let info = UIPrintInfo.printInfo()
        info.jobName = String(
            localized: "bae restore code",
            comment: "The print job's name for the restore code"
        )
        info.outputType = .general
        let controller = UIPrintInteractionController.shared
        controller.printInfo = info
        controller.printingItem = pdf
        controller.present(animated: true) { _, _, error in
            guard let error else { return }
            logger.error("Printing the restore code failed: \(String(reflecting: error))")
            // UIKit's print errors come localized.
            failed(DisplayError(line: error.localizedDescription))
        }
    }

    /// `page` as a one-page PDF, or nil when Core Graphics makes no PDF
    /// context.
    private static func pdf(of page: RestoreCodePage) -> Data? {
        let pdf = NSMutableData()
        var made = false
        ImageRenderer(content: page)
            .render { _, draw in
                var box = CGRect(origin: .zero, size: RestoreCodePage.size)
                guard let consumer = CGDataConsumer(data: pdf),
                    let context = CGContext(consumer: consumer, mediaBox: &box, nil)
                else { return }
                context.beginPDFPage(nil)
                draw(context)
                context.endPDFPage()
                context.closePDF()
                made = true
            }
        return made ? pdf as Data : nil
    }
}
