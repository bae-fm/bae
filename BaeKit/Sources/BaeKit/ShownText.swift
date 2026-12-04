import Foundation

/// One label's text, rendered again only when what the label shows, or the
/// locale, changes. A view that shows a fast value reads it on every display
/// frame, while the words it shows change less often: a playing position's
/// clock changes once a second, and a byte count's words once its rounded
/// tenths change. `Shown` is what the words depend on, so rendering only on a
/// new `Shown` never formats the same words twice. Each label keeps its own.
public struct ShownText<Shown: Equatable> {
    /// What was shown, the locale it was rendered in, and the text it
    /// rendered to.
    private struct Rendered {
        let shown: Shown
        let locale: Locale
        let text: String
    }

    private let render: (Shown, Locale) -> String
    /// What was last rendered; `nil` until something is.
    private var rendered: Rendered?

    public init(render: @escaping (Shown, Locale) -> String) {
        self.render = render
    }

    /// The label's text for `shown`; "" for nothing shown.
    public mutating func text(for shown: Shown?) -> String {
        guard let shown else { return "" }
        let locale = Locale.current
        if let rendered, rendered.shown == shown, rendered.locale == locale {
            return rendered.text
        }
        let text = render(shown, locale)
        rendered = Rendered(shown: shown, locale: locale, text: text)
        return text
    }
}

extension ShownText where Shown == BridgeDurationClock {
    /// A clock label's text, as `DurationClock` renders it.
    public static func clock() -> Self {
        Self(render: DurationClock.render)
    }
}
