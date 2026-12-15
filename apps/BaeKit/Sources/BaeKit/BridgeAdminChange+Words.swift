import Foundation

extension BridgeAdminChange {
    /// What the change asks for, as its row names it, from the app's own
    /// string catalog.
    public var asked: String {
        switch change {
        case .renameLibrary(let name):
            String(localized: "Rename the library to \(name)")
        case .setRole(_, let person, let role):
            switch role {
            case .admin:
                String(localized: "Make \(Self.personName(person)) an admin")
            case .member:
                String(localized: "Make \(Self.personName(person)) a member")
            }
        case .removeMember(_, let person):
            String(localized: "Remove \(Self.personName(person))")
        case .removeDevice(_, let name):
            // A device this device hasn't read yet has no name to show.
            if let name {
                String(localized: "Remove \(name)")
            }
            else {
                String(localized: "Remove a device")
            }
        case .approve(_, let person):
            String(localized: "Let \(Self.personName(person)) in")
        }
    }

    /// Why the change ended without being made, once it has.
    public var endedWhy: String? {
        switch state {
        case .waiting, .done: nil
        case .refused(let reason): reason.label
        case .stopped(let stop): stop.label
        }
    }

    private static func personName(_ person: String?) -> String {
        person ?? String(localized: "This person")
    }
}
