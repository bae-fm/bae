import BaeKit
import BaeKitViews
import Testing

@testable import AlbumTracks

struct RateMenuTests {
    private func submenu(
        _ stars: BridgeStars?,
        onRate: @escaping (BridgeStars?) -> Void = { _ in }
    ) throws -> [MacMenuEntry] {
        let entries = RateMenu(stars: stars, onRate: onRate).entries
        guard
            case .submenu(let title, let items, _) = try #require(
                entries.first
            )
        else {
            Issue.record("Rate is not a submenu")
            return []
        }
        #expect(title == "Rate")
        return items
    }

    @Test(
        "the menu lists five stars down to one and checks the person's rating"
    )
    func listsStars() throws {
        let items = try submenu(.four)
        let rows: [(String, Bool)] = items.compactMap {
            guard case .item(let item) = $0 else { return nil }
            return (item.title, item.isChecked)
        }
        #expect(
            rows.map(\.0) == [
                "5 of 5 stars", "4 of 5 stars", "3 of 5 stars", "2 of 5 stars",
                "1 of 5 stars", "Clear rating",
            ]
        )
        #expect(rows.map(\.1) == [false, true, false, false, false, false])
    }

    @Test("Clear rating is off for an unrated track and clears a rated one")
    func clearRating() throws {
        var rated: [BridgeStars?] = []
        let unrated = try submenu(nil)
        guard case .item(let off) = try #require(unrated.last) else { return }
        #expect(off.isDisabled)
        let items = try submenu(.two) { rated.append($0) }
        guard case .item(let clear) = try #require(items.last) else { return }
        #expect(!clear.isDisabled)
        clear.action()
        guard case .item(let five) = try #require(items.first) else { return }
        five.action()
        #expect(rated == [nil, .five])
    }

    @Test("an album's submenu leads with a disabled line of who rated it")
    func leadsWithWhoRated() throws {
        let entries = RateMenu(
            stars: .four,
            raters: [.you, .member(name: "Ana", stars: .five)],
            onRate: { _ in }
        )
        .entries
        guard
            case .submenu(_, let items, _) = try #require(entries.first),
            case .item(let line) = try #require(items.first)
        else {
            Issue.record("Rate is not a submenu led by a line")
            return
        }
        #expect(line.title == "You · Ana rated it 5")
        #expect(line.isDisabled)
        guard case .divider = items[1] else {
            Issue.record("No divider under the line")
            return
        }
    }
}
