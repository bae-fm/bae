#if canImport(UIKit)
    import UIKit

    extension UIFont {
        /// This font with digits as wide as each other, which a label that ticks
        /// needs so its text keeps its width as the digits change.
        public var monospacedDigits: UIFont {
            UIFont(
                descriptor: fontDescriptor.addingAttributes([
                    .featureSettings: [
                        [
                            UIFontDescriptor.FeatureKey.type:
                                kNumberSpacingType,
                            UIFontDescriptor.FeatureKey.selector:
                                kMonospacedNumbersSelector,
                        ]
                    ]
                ]),
                size: 0
            )
        }
    }
#endif
