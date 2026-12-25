import BaeKit
import SwiftUI
import UIKit

@testable import baeAppTestSupport

extension HostedTestCase {
    /// How wide `word` is on one line, as SwiftUI draws it in `role` at the
    /// text size `size`.
    @MainActor
    func wordWidth(_ word: String, role: ThemeText, at size: DynamicTypeSize) -> CGFloat {
        UIHostingController(
            rootView: Text(verbatim: word)
                .themeText(role)
                .dynamicTypeSize(size)
        )
        .sizeThatFits(in: CGSize(width: 1000, height: 1000))
        .width
    }
}
