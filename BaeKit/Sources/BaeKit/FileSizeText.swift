import Foundation

/// A byte count as a label shows it: the decimal unit (1 KB is 1000 bytes)
/// and the tenths of that unit it rounds to. Two counts with the same shown
/// size print the same words, so a label that follows a moving count renders
/// again only when its shown size changes (`ShownText`).
public struct ShownFileSize: Equatable, Sendable {
    /// 0 for bytes, then KB, MB, GB and TB.
    private let unit: Int
    /// Tenths of `unit`, rounded half up.
    private let tenths: UInt64

    /// The largest unit that keeps the number at 1 or more. A value that
    /// rounds up to 1000 moves to the next unit, so 999,960 bytes is 1 MB.
    public init(bytes: UInt64) {
        var unit = 0
        var divisor: UInt64 = 1
        // Tenths of the current unit, rounded half up.
        func tenths() -> UInt64 {
            UInt64((Double(bytes) * 10 / Double(divisor) + 0.5).rounded(.down))
        }
        while unit < 4, tenths() >= 10_000 {
            divisor *= 1000
            unit += 1
        }
        self.unit = unit
        self.tenths = tenths()
    }

    /// The count as the boards print it, in `locale`'s language: "3.9 GB",
    /// "420 MB", "1 GB": at most one decimal and none when the rounded number
    /// is whole, with `locale`'s separator and digits, in the catalog's text
    /// for the unit.
    public func text(locale: Locale) -> String {
        let value = Double(tenths) / 10
        if unit == 0 {
            return String(
                localized: LocalizedStringResource(
                    "\(Int(value)) B",
                    locale: locale
                )
            )
        }
        let number = value.formatted(
            .number.precision(.fractionLength(0...1)).locale(locale)
        )
        let text: LocalizedStringResource =
            switch unit {
            case 1: LocalizedStringResource("\(number) KB", locale: locale)
            case 2: LocalizedStringResource("\(number) MB", locale: locale)
            case 3: LocalizedStringResource("\(number) GB", locale: locale)
            default: LocalizedStringResource("\(number) TB", locale: locale)
            }
        return String(localized: text)
    }
}

extension BinaryInteger {
    /// A byte count as the boards print it, in the person's language.
    public var fileSizeText: String {
        fileSizeText(locale: .current)
    }

    /// A byte count as `ShownFileSize` prints it in `locale`.
    public func fileSizeText(locale: Locale) -> String {
        ShownFileSize(bytes: UInt64(clamping: self)).text(locale: locale)
    }
}
