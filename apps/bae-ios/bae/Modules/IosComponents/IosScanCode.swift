import BaeKit
import BaeKitViews
import SwiftUI

/// A code for another device to scan. Copy code and Share hand out the text
/// to type. The QR code can carry more than a person typing the code needs.
public struct IosScanCode: View {
    @CountsBody(IosScanCode.self)
    private var countsBody

    private let instruction: Text
    private let qr: String
    private let code: String

    public init(_ instruction: Text, qr: String, code: String) {
        self.instruction = instruction
        self.qr = qr
        self.code = code
    }

    public var body: some View {
        VStack(spacing: ThemeSpace.edge) {
            instruction
                .themeText(.body)
                .foregroundStyle(Theme.textPrimary)
                .multilineTextAlignment(.center)
                .padding(.bottom, ThemeSpace.related)
            if let modules = QRCode.modules(for: qr) {
                QRCode(modules: modules)
                    .accessibilityLabel(Text("QR code"))
            }
            else {
                IosNotice(
                    Text(localizedCoreString("ui.qr_code.failed")),
                    tone: .danger,
                    look: .quiet
                )
            }
            HStack(spacing: ThemeSpace.related) {
                IosButton(Text("Copy code"), icon: "doc.on.doc", kind: .plain) {
                    Pasteboard.copy(code)
                }
                ShareLink(item: code) {
                    IosButtonLabel(Text("Share"), icon: "square.and.arrow.up")
                }
                .iosButtonStyle(.plain)
            }
            .padding(.top, -ThemeSpace.inline)
        }
        .padding(.vertical, ThemeSpace.related)
        .frame(maxWidth: .infinity)
        .countsLayout(countsBody)
    }
}
