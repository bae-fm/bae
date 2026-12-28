import BaeKit
import SwiftUI
import UIKit

extension IosTrackLead {
    /// The width of the number column that shows each of `positions` on one
    /// line at the person's text size, never narrower than the column of a
    /// track's number.
    public static func positionColumn(
        of positions: [String],
        dynamicTypeSize: DynamicTypeSize
    ) -> CGFloat {
        let traits = UITraitCollection(
            preferredContentSizeCategory: UIContentSizeCategory(dynamicTypeSize)
        )
        let size = UIFont.preferredFont(forTextStyle: .body, compatibleWith: traits).pointSize
        let font = UIFont.monospacedDigitSystemFont(ofSize: size, weight: .regular)
        return positions.reduce(ThemeSize.lead) { widest, position in
            max(
                widest,
                (position as NSString).size(withAttributes: [.font: font]).width.rounded(.up)
            )
        }
    }
}
