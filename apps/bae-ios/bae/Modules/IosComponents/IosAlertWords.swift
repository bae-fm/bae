import BaeKit
import SwiftUI
import UIKit

/// Words an `IosAlert` draws in `role` on lines `lineWidth` points wide.
struct IosAlertWords {
    let text: String
    let role: ThemeText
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

    /// The words between which a line may break: at spaces, after a hyphen or
    /// a link's slash, and in Chinese, Japanese and Thai also between the
    /// system's words within a run of characters. A Korean word stays whole,
    /// as UIKit keeps it.
    private var pieces: [IosAlertWords] {
        let string = text as NSString
        let tokenizer = CFStringTokenizerCreate(
            nil,
            string,
            CFRange(location: 0, length: string.length),
            kCFStringTokenizerUnitLineBreak,
            Locale.current as CFLocale
        )
        var pieces: [String] = []
        while CFStringTokenizerAdvanceToNextToken(tokenizer) != [] {
            let range = CFStringTokenizerGetCurrentTokenRange(tokenizer)
            let token = string.substring(
                with: NSRange(location: range.location, length: range.length)
            )
            if let last = pieces.last, last.contains(/\p{Hangul}$/),
                token.starts(with: /\p{Hangul}/)
            {
                pieces[pieces.count - 1] += token
            }
            else {
                pieces.append(token)
            }
        }
        return pieces.map { piece in
            IosAlertWords(
                text: piece.trimmingCharacters(in: .whitespacesAndNewlines),
                role: role,
                lineWidth: lineWidth
            )
        }
    }

    /// Whether the text is no wider than its line at the text size `size`.
    private func fits(at size: DynamicTypeSize) -> Bool {
        let traits = UITraitCollection(
            preferredContentSizeCategory: UIContentSizeCategory(size)
        )
        let font = role.uiFont(compatibleWith: traits)
        return (text as NSString).size(withAttributes: [.font: font]).width <= lineWidth
    }
}
