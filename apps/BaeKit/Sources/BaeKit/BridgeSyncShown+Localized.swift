import Foundation

extension BridgeSyncShown {
    /// The state in the person's language.
    public var statusLine: String {
        localizedCoreString(statusKey)
    }

    /// The state in the person's language where room is short, such as beside
    /// the Library item in the settings sidebar.
    public var shortStatusLine: String {
        localizedCoreString(shortStatusKey)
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

extension Date {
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
