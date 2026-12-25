import BaeKit
import FakeCore
import Testing

struct MemberCountTextTests {
    @Test("the library line counts the people, then their devices")
    func peopleAndDevices() {
        var people = anaAlone()
        people.members = 2
        people.devices = 3
        #expect(people.countsText == "2 people · 3 devices")
    }

    @Test("the library line words one person and one device in the singular")
    func onePersonOneDevice() {
        #expect(anaAlone().countsText == "1 person · 1 device")
    }

    @Test("a person's row names their role, then counts their devices")
    func roleAndDevices() throws {
        var member = try #require(anaAlone().own).membership
        member.role = .member
        #expect(member.roleAndDevicesText == "Member · 1 device")
    }

    private func anaAlone() -> BridgeMembersView {
        .fakeAlone(
            BridgeMemberRef(
                member: "ana",
                name: "Ana",
                initials: "A",
                avatarVersion: nil
            )
        )
    }
}
