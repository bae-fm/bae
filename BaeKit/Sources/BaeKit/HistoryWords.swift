import Foundation

/// How History words a play's time and day, in the person's language.
public enum HistoryWords {
    /// The time a play began, as the person's clock shows times.
    public static func time(_ startedAt: Int64) -> String {
        Date(timeIntervalSince1970: TimeInterval(startedAt) / 1000)
            .formatted(date: .omitted, time: .shortened)
    }

    /// A day's heading: Today, Yesterday, or the weekday and date.
    public static func day(
        _ day: BridgeDay,
        now: Date = .now,
        calendar: Calendar = .current
    ) -> String {
        let components = DateComponents(
            year: Int(day.year),
            month: Int(day.month),
            day: Int(day.day)
        )
        guard let date = calendar.date(from: components) else {
            preconditionFailure("core sent a day no calendar holds: \(day)")
        }
        let today = calendar.startOfDay(for: now)
        if calendar.isDate(date, inSameDayAs: today) {
            return String(localized: "Today", table: "History", bundle: .module)
        }
        guard
            let yesterday = calendar.date(byAdding: .day, value: -1, to: today)
        else {
            preconditionFailure("no calendar holds the day before \(today)")
        }
        if calendar.isDate(date, inSameDayAs: yesterday) {
            return String(
                localized: "Yesterday",
                table: "History",
                bundle: .module
            )
        }
        return date.formatted(date: .complete, time: .omitted)
    }
}
