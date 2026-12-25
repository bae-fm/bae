import BaeKit
import SwiftUI

/// The restore code on one page of paper, as the Mac and the iPhone print
/// it: its QR code and the code in groups of four, where the library is
/// stored and the date, and how to use it and keep it. Never the library's name, and never the S3 key: the QR code holds
/// the code to type, which has none.
public struct RestoreCodePage: View {
    @CountsBody(RestoreCodePage.self)
    private var countsBody

    @Environment(\.locale)
    private var locale

    /// The code in groups of four.
    let code: String
    let location: String
    let date: Date

    public init(code: String, location: String, date: Date) {
        self.code = code
        self.location = location
        self.date = date
    }

    public static let size = CGSize(width: 612, height: 792)

    public var body: some View {
        VStack(alignment: .leading, spacing: 20) {
            Text("bae restore code", tableName: "RestoreCode", bundle: .baeKit)
                .font(.system(size: 22, weight: .semibold))
            VStack(alignment: .leading, spacing: 0) {
                Text(verbatim: location)
                Text(
                    "Printed \(date.formatted(Date.FormatStyle(date: .long, time: .omitted, locale: locale)))",
                    tableName: "RestoreCode",
                    bundle: .baeKit,
                    comment:
                        "On the printed restore code, the day it was printed"
                )
            }
            .foregroundStyle(Color(white: 0.27))
            if let modules = QRCode.modules(for: Self.scannedText(code)) {
                QRCode(modules: modules)
                    .frame(maxWidth: .infinity)
            }
            else {
                Text(verbatim: localizedCoreString("ui.qr_code.failed_print"))
            }
            Text(verbatim: code)
                .font(.system(size: 12, design: .monospaced))
                .lineSpacing(6)
            Text(
                "If you lose all your devices, open bae on a new one and choose Scan code to scan this, or Enter code to type the code. Anyone who has this page and access to your cloud can open your library: keep it somewhere private.",
                tableName: "RestoreCode",
                bundle: .baeKit
            )
            .foregroundStyle(Color(white: 0.27))
            Spacer(minLength: 0)
        }
        .font(.system(size: 13))
        .foregroundStyle(Color(white: 0.07))
        .padding(.horizontal, 64)
        .padding(.vertical, 56)
        .frame(width: Self.size.width, height: Self.size.height)
        .background(Color.white)
        .environment(\.colorScheme, .light)
        .countsLayout(countsBody)
    }

    /// What the QR code holds: the code run together, which decodes as typed
    /// does.
    public static func scannedText(_ code: String) -> String {
        code.filter { !$0.isWhitespace }
    }
}
