import Foundation

extension BridgeSyncShown {
    /// The state in the person's language.
    public var statusLine: String {
        status.localizedLine
    }

    /// The state in the person's language where room is short, such as beside
    /// the Library item in the settings sidebar.
    public var shortStatusLine: String {
        shortStatus.localizedLine
    }

    /// The color the state reads in.
    public var statusTone: StatusTone {
        switch tone {
        case .neutral: .neutral
        case .success: .success
        case .warning: .warning
        case .danger: .danger
        }
    }

    /// The line under the cause that counts down to when sync resumes, when
    /// the cause names that moment.
    public var causeCountdown: BridgeCountdown? {
        guard case .message(_, let countdown) = cause else { return nil }
        return countdown
    }

    /// When sync last finished, as "2 hours ago" at `now`, while the state is
    /// a problem.
    public func lastSyncedLine(now: Date) -> String? {
        lastSynced.map { $0.agoLine(now: now) }
    }
}

extension BridgeMessage {
    /// That the computer that keeps the library does not answer, and since
    /// when: since a time of `now`'s day, or a date.
    public static func computerNotReached(
        _ computer: String,
        since: Date?,
        now: Date
    ) -> BridgeMessage {
        let named = BridgeMessageArg(name: "computer", value: computer)
        guard let since else {
            return BridgeMessage(
                key: "core.sync.cause.computer_never_reached",
                args: [named]
            )
        }
        return BridgeMessage(
            key: "core.sync.cause.computer_not_reached",
            args: [
                named,
                BridgeMessageArg(
                    name: "since",
                    value: since.timeOrDate(now: now)
                ),
            ]
        )
    }

    /// That the system refuses bae the local network, where bae looks for the
    /// computer that keeps the library.
    public static func localNetworkOff(_ computer: String) -> BridgeMessage {
        BridgeMessage(
            key: "core.sync.cause.local_network_off",
            args: [BridgeMessageArg(name: "computer", value: computer)]
        )
    }
}

extension Date {
    /// The moment as the person's locale writes it: its time when it is on
    /// `now`'s day ("2:14 PM"), its date on another day ("Dec 30"), with the
    /// year when that is another one.
    public func timeOrDate(now: Date, calendar: Calendar = .current) -> String {
        if calendar.isDate(self, inSameDayAs: now) {
            return formatted(date: .omitted, time: .shortened)
        }
        let day = Date.FormatStyle.dateTime.month(.abbreviated).day()
        let isThisYear = calendar.isDate(
            self,
            equalTo: now,
            toGranularity: .year
        )
        return formatted(isThisYear ? day : day.year())
    }

    /// How long before `now` this moment was, as "2 hours ago" in the full
    /// style and "2 hr. ago" in the abbreviated one.
    public func agoLine(
        now: Date,
        style: RelativeDateTimeFormatter.UnitsStyle = .full,
        locale: Locale = .current
    ) -> String {
        let formatter = RelativeDateTimeFormatter()
        formatter.unitsStyle = style
        formatter.locale = locale
        // The formatter words an age under one second as a time to come.
        let age = now.timeIntervalSince(self)
        let moment = (0..<1).contains(age) ? now - 1 : self
        return formatter.localizedString(for: moment, relativeTo: now)
    }
}
