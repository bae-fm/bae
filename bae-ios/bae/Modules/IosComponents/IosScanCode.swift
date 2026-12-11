import BaeKit
import BaeKitViews
import SwiftUI

/// A code for another device to scan, as the Mac's scan code: the
/// `instruction` over the QR code of `qr`, then the buttons under it, such
/// as Copy code and Share, which hand out the code to type. The code's text
/// is never shown beside the QR code, which can carry more than a person
/// typing the code needs.
public struct IosScanCode<Buttons: View>: View {
    @CountsBody(IosScanCode.self)
    private var countsBody

    private let instruction: Text
    private let qr: String
    private let buttons: Buttons

    public init(_ instruction: Text, qr: String, @ViewBuilder buttons: () -> Buttons) {
        self.instruction = instruction
        self.qr = qr
        self.buttons = buttons()
    }

    public var body: some View {
        VStack(spacing: ThemeSpace.edge) {
            instruction
                .themeText(.body)
                .foregroundStyle(Theme.textPrimary)
                .multilineTextAlignment(.center)
                .padding(.bottom, ThemeSpace.related)
            QRCode(text: qr)
                .accessibilityLabel(Text("QR code"))
            HStack(spacing: ThemeSpace.related) {
                buttons
            }
            .padding(.top, -ThemeSpace.inline)
        }
        .padding(.vertical, ThemeSpace.related)
        .frame(maxWidth: .infinity)
        .countsLayout(countsBody)
    }
}
