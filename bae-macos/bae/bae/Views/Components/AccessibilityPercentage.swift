/// The whole percentages assistive clients read on progress bars and sliders.
public enum AccessibilityPercentage {
    public static let range = 0.0...100.0

    public static func percent(for fraction: Double) -> Double {
        (fraction * range.upperBound).rounded()
    }

    public static func fraction(for percent: Double) -> Double {
        max(0, min(1, percent / range.upperBound))
    }
}
