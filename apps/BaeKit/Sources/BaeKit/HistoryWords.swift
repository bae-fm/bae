import Foundation

/// The words History uses in the person's language.
public enum HistoryWords {
    public static var everyone: String {
        String(localized: "Everyone", table: "History", bundle: .baeKit)
    }

    /// The people History offers and whose plays its count describes.
    public struct Menu {
        public let people: [BridgeHistoryMember]
        public let shown: BridgeHistoryShown

        public init(extra: BridgeListCountExtra?) {
            guard case .history(let people, let shown)? = extra else {
                preconditionFailure(
                    "History's count carried another list's extra"
                )
            }
            self.people = people
            self.shown = shown
        }

        public var shownName: String {
            switch shown {
            case .everyone: HistoryWords.everyone
            case .member(let name): name
            }
        }

        public var emptyTitle: String {
            switch shown {
            case .everyone: HistoryWords.noPlays
            case .member(let name):
                String(
                    localized: "No plays from \(name)",
                    table: "History",
                    bundle: .baeKit
                )
            }
        }
    }

    public static var noPlays: String {
        String(localized: "No plays yet", table: "History", bundle: .baeKit)
    }

    /// The time a play began, as `locale`'s clock shows times in `timeZone`.
    public static func time(
        _ startedAt: Int64,
        locale: Locale = .autoupdatingCurrent,
        timeZone: TimeZone = .autoupdatingCurrent
    ) -> String {
        Date(timeIntervalSince1970: TimeInterval(startedAt) / 1000)
            .formatted(
                Date.FormatStyle(
                    date: .omitted,
                    time: .shortened,
                    locale: locale,
                    timeZone: timeZone
                )
            )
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
            return String(localized: "Today", table: "History", bundle: .baeKit)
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
                bundle: .baeKit
            )
        }
        return date.formatted(date: .complete, time: .omitted)
    }
}
