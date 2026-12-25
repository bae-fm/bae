import SwiftUI

/// Words an `IosAlert` draws on lines `lineWidth` points wide.
struct IosAlertWords {
    let words: RoleWords
    let lineWidth: CGFloat

    /// The largest text size, up to the person's `size`, at which each word of
    /// `words` fits on its line. A size below the accessibility sizes comes
    /// back unchanged. A word too wide for its line at `.accessibility1` too,
    /// such as a name a person typed, does not count: it breaks, and does not
    /// shrink the other words.
    static func textSize(
        keepingWhole words: [IosAlertWords],
        upTo size: DynamicTypeSize
    ) -> DynamicTypeSize {
        let smallest = DynamicTypeSize.accessibility1
        guard size > smallest else { return size }
        let counted = words.flatMap(\.pieces).filter { $0.fits(at: smallest) }
        let larger = DynamicTypeSize.allCases.filter { $0 > smallest && $0 <= size }
        return larger.last { candidate in counted.allSatisfy { $0.fits(at: candidate) } }
            ?? smallest
    }

    /// The words between which a line may break, each on the same line.
    private var pieces: [IosAlertWords] {
        words.pieces.map { piece in IosAlertWords(words: piece, lineWidth: lineWidth) }
    }

    /// Whether the text is no wider than its line at the text size `size`.
    private func fits(at size: DynamicTypeSize) -> Bool {
        words.width(at: size) <= lineWidth
    }
}
