import BaeKit
import BaeKitViews
import SwiftUI

/// The button that fixes the sync state: its words, what it runs, and the
/// destructive choice it asks from itself (`confirmation`), which its action
/// presents.
public struct IosSyncFix {
    let label: Text
    let confirmation: IosConfirmation?
    let action: () -> Void

    public init(
        label: Text,
        confirmation: IosConfirmation? = nil,
        action: @escaping () -> Void
    ) {
        self.label = label
        self.confirmation = confirmation
        self.action = action
    }
}

/// How the library syncs, at the top of the Sync page: the Status row with
/// the state in its `tone`; what caused it (`cause`) and, while a wait
/// counts down, the countdown (`countdown`) under it in the same row; a row
/// in the accent that fixes it (`fix`); then when this iPhone last synced
/// (`lastSynced`). Each shows only when given.
public struct IosSyncStatus<Countdown: View>: View {
    @CountsBody(IosSyncStatus.self)
    private var countsBody

    private let status: Text
    private let tone: StatusTone?
    private let cause: Text?
    private let fix: IosSyncFix?
    private let lastSynced: Text?
    private let countdown: Countdown

    public init(
        _ status: Text,
        tone: StatusTone? = nil,
        cause: Text? = nil,
        fix: IosSyncFix? = nil,
        lastSynced: Text? = nil,
        @ViewBuilder countdown: () -> Countdown
    ) {
        self.status = status
        self.tone = tone
        self.cause = cause
        self.fix = fix
        self.lastSynced = lastSynced
        self.countdown = countdown()
    }

    public var body: some View {
        IosSection {
            IosList {
                if let cause {
                    statusWithCause(cause)
                }
                else {
                    IosRow(Text("Status"), value: status, tone: tone)
                }
                if let fix {
                    fixRow(fix)
                }
                if let lastSynced {
                    IosRow(Text("Last synced"), value: lastSynced)
                }
            }
        }
        .countsLayout(countsBody)
    }

    /// The fix's row in the accent, which asks its confirmation from itself.
    @ViewBuilder
    private func fixRow(_ fix: IosSyncFix) -> some View {
        let row = IosRow(fix.label, look: .action, press: .runs(fix.action))
        if let confirmation = fix.confirmation {
            row.confirmation(confirmation)
        }
        else {
            row
        }
    }

    /// The Status row with the state on its first line, and the cause and
    /// any countdown under it in secondary text.
    private func statusWithCause(_ cause: Text) -> some View {
        VStack(alignment: .leading, spacing: ThemeSpace.line) {
            HStack(spacing: ThemeSpace.group) {
                Text("Status")
                    .themeText(.body)
                    .foregroundStyle(Theme.textPrimary)
                Spacer(minLength: 0)
                status
                    .themeText(.body)
                    .lineLimit(1)
                    .foregroundStyle(tone?.color ?? Theme.textSecondary)
            }
            // Each takes the role on its own, as the role pads the lines of
            // one text, and on the stack it would pad the pair once.
            VStack(alignment: .leading, spacing: 0) {
                cause
                    .themeText(.detail)
                countdown
                    .themeText(.detail)
                    .monospacedDigit()
                    .accessibilityAddTraits(.updatesFrequently)
            }
            .foregroundStyle(Theme.textSecondary)
            .multilineTextAlignment(.leading)
        }
        .frame(maxWidth: .infinity, alignment: .leading)
        .padding(.vertical, ThemeSpace.fieldInset)
        .padding(.horizontal, ThemeSpace.edge)
        .frame(minHeight: ThemeSize.hitTarget)
        .accessibilityElement(children: .combine)
    }
}

extension IosSyncStatus where Countdown == EmptyView {
    public init(
        _ status: Text,
        tone: StatusTone? = nil,
        cause: Text? = nil,
        fix: IosSyncFix? = nil,
        lastSynced: Text? = nil
    ) {
        self.init(
            status,
            tone: tone,
            cause: cause,
            fix: fix,
            lastSynced: lastSynced
        ) {
            EmptyView()
        }
    }
}
