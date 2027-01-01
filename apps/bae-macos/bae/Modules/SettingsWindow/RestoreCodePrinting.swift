import AppKit
import BaeKit
import BaeKitViews
import SwiftUI

/// Prints a `RestoreCodePage` through the system's print panel.
@MainActor
enum RestoreCodePrinting {
    static func print(code: String, location: BridgeStorageLocation) {
        let page = RestoreCodePage(code: code, location: location, date: .now)
        let view = NSHostingView(rootView: page)
        view.frame = NSRect(origin: .zero, size: RestoreCodePage.size)
        let info = NSPrintInfo.shared.copy() as? NSPrintInfo ?? NSPrintInfo()
        info.topMargin = 0
        info.bottomMargin = 0
        info.leftMargin = 0
        info.rightMargin = 0
        info.isHorizontallyCentered = true
        info.isVerticallyCentered = false
        let operation = NSPrintOperation(view: view, printInfo: info)
        operation.jobTitle = String(
            localized: "bae restore code",
            comment: "The print job's name for the restore code"
        )
        operation.run()
    }
}
