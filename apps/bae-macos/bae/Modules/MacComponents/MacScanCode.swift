import BaeKit
import BaeKitViews
import SwiftUI

/// A code another device scans, one thing at a time: what to do, in
/// `instruction`; the QR code of `qr`; then Copy code and Share…, which hand
/// out `code` as text and nothing else. The code's text is never shown beside
/// the QR code. `code` is not always what the QR code holds: a QR code can
/// carry what a person typing the text does not need to.
public struct MacScanCode: View {
    @CountsBody(MacScanCode.self)
    private var countsBody

    @Environment(\.copyText)
    private var copyText

    let instruction: LocalizedStringKey
    let qr: String
    let code: String

    public init(
        instruction: LocalizedStringKey,
        qr: String,
        code: String
    ) {
        self.instruction = instruction
        self.qr = qr
        self.code = code
    }

    public var body: some View {
        VStack(spacing: ThemeSpace.edge) {
            Text(instruction)
                .themeText(.body)
                .multilineTextAlignment(.center)
                .padding(.bottom, ThemeSpace.related)
            if let modules = QRCode.modules(for: qr) {
                QRCode(modules: modules)
                    .accessibilityLabel("QR code")
            }
            else {
                MacNotice(
                    title: localizedCoreString("ui.qr_code.failed"),
                    advice: nil,
                    error: nil,
                    look: .quiet
                )
            }
            HStack(spacing: ThemeSpace.related) {
                MacButton("Copy code") {
                    copyText(code)
                }
                // A share link is not a MacButton, so it takes the look of
                // one.
                ShareLink(item: code) {
                    Text("Share…")
                }
                .macButtonStyle(.secondary)
                .lineLimit(1)
                .fixedSize(horizontal: true, vertical: false)
            }
            .padding(.top, -ThemeSpace.inline)
        }
        .padding(.vertical, ThemeSpace.related)
        .frame(maxWidth: .infinity)
        .countsLayout(countsBody)
    }
}
