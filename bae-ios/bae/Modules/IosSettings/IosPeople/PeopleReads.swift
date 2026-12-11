import BaeKit
import BaeKitServices
import IosServices
import SwiftUI

extension View {
    /// Read the library's people, their invites and the admin changes of
    /// People and a person's page while a screen of People and devices is in
    /// `path`, and a person's page while it is the top screen. One owner
    /// reads for all those screens, since the screens appear and disappear
    /// in an order that would end a read the next screen needs.
    public func readsPeople(while path: [LibraryRoute]) -> some View {
        modifier(PeopleReads(path: path))
    }
}

private struct PeopleReads: ViewModifier {
    let path: [LibraryRoute]

    @Environment(MembershipStore.self)
    private var membership

    /// What the screens in the path ask to read.
    private struct Asked: Equatable {
        /// Whether any screen of People and devices is open.
        let isOpen: Bool
        /// The top screen when it is People or a person's page.
        let top: LibraryRoute?
    }

    private var asked: Asked {
        let top = path.last
        return Asked(
            isOpen: path.contains(where: \.isPeopleScreen),
            top: top.flatMap { route in
                switch route {
                case .people, .person: route
                default: nil
                }
            }
        )
    }

    func body(content: Content) -> some View {
        content.onChange(of: asked, initial: true) { _, asked in
            read(asked)
        }
    }

    private func read(_ asked: Asked) {
        guard asked.isOpen else {
            membership.hide()
            return
        }
        membership.show()
        switch asked.top {
        case .people:
            membership.hidePerson()
            membership.showAdminChanges(at: .members)
        case .person(let id):
            membership.showPerson(id)
            membership.showAdminChanges(at: .member(member: id))
        default:
            break
        }
    }
}
