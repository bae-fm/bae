import BaeKit
import BaeKitViews
import Foundation

/// The words of an invite that names nobody, as each invite does in a library
/// that a computer keeps.
extension BridgeInvite {
    /// The invite by the role it gives: "Member invite".
    var roleLine: String {
        switch role {
        case .member: String(localized: "Member invite")
        case .admin: String(localized: "Admin invite")
        // An invite for a member's new keys gives no role.
        case nil: localizedCoreString("core.invite.open")
        }
    }

    /// When the person made it and when it ends: "Made Dec 31 at 2:14 PM · Ends
    /// Jan 7".
    var lifetimeLine: String {
        let made = madeAt.formatted(
            .dateTime.month(.abbreviated).day().hour().minute()
        )
        return FactList.joined([
            String(localized: "Made \(made)"),
            String(localized: "Ends \(endDay)"),
        ])
    }

    /// What the question before a cancel says: "The member invite that ends Jan
    /// 7 will stop working."
    var cancelLine: String {
        switch role {
        case .member:
            String(
                localized:
                    "The member invite that ends \(endDay) will stop working."
            )
        case .admin:
            String(
                localized:
                    "The admin invite that ends \(endDay) will stop working."
            )
        case nil: localizedCoreString("core.invite.cancel_confirm.nobody")
        }
    }

    private var endDay: String {
        endsAt.formatted(.dateTime.month(.abbreviated).day())
    }
}

extension BridgeActiveDevice {
    /// The device's second line: that it is this Mac, and that it keeps the
    /// library.
    var note: String? {
        let facts = FactList.joined([
            isSelf ? String(localized: "This device") : nil,
            keepsLibrary ? String(localized: "Keeps this library") : nil,
        ])
        return facts.isEmpty ? nil : facts
    }
}

extension BridgeMember {
    /// The person's computer that keeps the library.
    var keepingComputer: BridgeActiveDevice? {
        activeDevices.first(where: \.keepsLibrary)
    }
}
