import Foundation

/// The words of an invite that names nobody, as each invite does in a library
/// that a computer keeps.
extension BridgeInvite {
    /// The invite by the role it gives: "Member invite".
    public var roleLine: String {
        switch role {
        case .member:
            String(
                localized: "Member invite",
                table: "KeptLibrary",
                bundle: .baeKit
            )
        case .admin:
            String(
                localized: "Admin invite",
                table: "KeptLibrary",
                bundle: .baeKit
            )
        // An invite for a member's new keys gives no role.
        case nil: localizedCoreString("core.invite.open")
        }
    }

    /// When the person made it and when it ends: "Made Dec 31 at 2:14 PM · Ends
    /// Jan 7".
    public var lifetimeLine: String {
        let made = madeAt.formatted(
            .dateTime.month(.abbreviated).day().hour().minute()
        )
        return FactList.joined([
            String(
                localized: "Made \(made)",
                table: "KeptLibrary",
                bundle: .baeKit
            ),
            String(
                localized: "Ends \(endDay)",
                table: "KeptLibrary",
                bundle: .baeKit
            ),
        ])
    }

    /// What the question before a cancel says: "The member invite that ends Jan
    /// 7 will stop working."
    public var cancelLine: String {
        switch role {
        case .member:
            String(
                localized:
                    "The member invite that ends \(endDay) will stop working.",
                table: "KeptLibrary",
                bundle: .baeKit
            )
        case .admin:
            String(
                localized:
                    "The admin invite that ends \(endDay) will stop working.",
                table: "KeptLibrary",
                bundle: .baeKit
            )
        case nil: localizedCoreString("core.invite.cancel_confirm.nobody")
        }
    }

    private var endDay: String {
        endsAt.formatted(.dateTime.month(.abbreviated).day())
    }
}
