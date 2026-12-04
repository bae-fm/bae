import Foundation

/// One clock label's text, rendered again only when its clock or the locale
/// changes. A view that shows a playing position reads it on every display
/// frame, while the clock that core makes from it changes once a second, so
/// rendering each frame's clock would format the same text again many times
/// a second. Each label keeps its own `ClockText`.
public struct ClockText {
    /// A clock, the locale it was rendered in, and the text it rendered to.
    private struct Rendered {
        let clock: BridgeDurationClock
        let locale: Locale
        let text: String
    }

    /// The clock last rendered; `nil` until one is.
    private var rendered: Rendered?

    public init() {}

    /// The label's text for `clock`; "" for no clock.
    public mutating func text(for clock: BridgeDurationClock?) -> String {
        guard let clock else { return "" }
        let locale = Locale.current
        if let rendered, rendered.clock == clock, rendered.locale == locale {
            return rendered.text
        }
        let text = DurationClock.render(clock, locale: locale)
        rendered = Rendered(clock: clock, locale: locale, text: text)
        return text
    }
}
