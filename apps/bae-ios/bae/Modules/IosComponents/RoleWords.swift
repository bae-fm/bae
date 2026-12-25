import BaeKit
import SwiftUI
import UIKit

/// Words drawn in `role`.
struct RoleWords {
    let text: String
    let role: ThemeText

    /// The words between which a line may break: at spaces, after a hyphen or
    /// a link's slash, and in Chinese, Japanese and Thai also between the
    /// system's words within a run of characters. A Korean word stays whole,
    /// as UIKit keeps it.
    var pieces: [RoleWords] {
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
            RoleWords(text: piece.trimmingCharacters(in: .whitespacesAndNewlines), role: role)
        }
    }

    /// The width of the text on one line at the text size `size`.
    func width(at size: DynamicTypeSize) -> CGFloat {
        (text as NSString).size(withAttributes: [.font: role.uiFont(at: size)]).width
    }

    /// The width of the longest of the words between which a line may break,
    /// at the text size `size`.
    func longestWordWidth(at size: DynamicTypeSize) -> CGFloat {
        pieces.reduce(0) { longest, piece in max(longest, piece.width(at: size)) }
    }
}
