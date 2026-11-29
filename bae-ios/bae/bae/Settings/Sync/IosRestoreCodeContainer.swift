import BaeKit
import SwiftUI
import UIKit

/// The Sync page's restore code from `reveal`: a spinner while bae makes it,
/// then the code masked or shown with Show code or Hide, Copy and Print, or
/// why bae could not make it. Copy copies the whole code, shown or not, and
/// Print prints the code's page, which names where `location` keeps the
/// library.
struct IosRestoreCodeContainer: View {
    let reveal: RestoreCodeReveal
    let location: BridgeStorageLocation

    var body: some View {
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

    private func code(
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
                RestoreCodePrinting.print(code: share.code, location: location.accountLine)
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
/// drawn into a PDF of its own size.
@MainActor
enum RestoreCodePrinting {
    static func print(code: String, location: String) {
        let renderer = ImageRenderer(
            content: RestoreCodePage(code: code, location: location, date: .now)
        )
        let pdf = NSMutableData()
        renderer.render { _, draw in
            var page = CGRect(origin: .zero, size: RestoreCodePage.size)
            guard let consumer = CGDataConsumer(data: pdf),
                let context = CGContext(consumer: consumer, mediaBox: &page, nil)
            else {
                preconditionFailure("Core Graphics makes a PDF context for a data consumer")
            }
            context.beginPDFPage(nil)
            draw(context)
            context.endPDFPage()
            context.closePDF()
        }
        let info = UIPrintInfo.printInfo()
        info.jobName = String(
            localized: "bae restore code",
            comment: "The print job's name for the restore code"
        )
        info.outputType = .general
        let controller = UIPrintInteractionController.shared
        controller.printInfo = info
        controller.printingItem = pdf as Data
        controller.present(animated: true)
    }
}
