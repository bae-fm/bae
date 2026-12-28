import BaeKit
import Foundation

/// What one row of a field's menu shows: a source that gives a value carries
/// what choosing it does.
public enum SourceMenuLine {
    case asking
    case gives(String, choose: () -> Void)
    case nothing
    case needsKey
}

extension SourceMenuLine {
    /// What choosing the row does: nothing for a row that gives no value.
    public var choose: (() -> Void)? {
        if case .gives(_, let choose) = self {
            choose
        }
        else {
            nil
        }
    }

    /// Whether the row's source has not answered.
    public var isAsking: Bool {
        if case .asking = self {
            true
        }
        else {
            false
        }
    }

    /// Whether the row gives a value to choose.
    public var gives: Bool {
        if case .gives = self {
            true
        }
        else {
            false
        }
    }
}

/// What a field's pop-up lists once core has answered.
public enum SourceMenuAnswer {
    /// The person links no record, so there is no source to list.
    case noLinkedRecord
    /// What the sources of the records the person links give the field.
    case sources(SourceMenuModel)

    /// What the pop-up of the field whose menu `field` takes from the linked
    /// sources lists.
    public init(
        _ menus: BridgePersonSourceMenus,
        field: (BridgeLinkedSourceMenus) -> SourceMenuModel
    ) {
        switch menus {
        case .noLinkedRecord: self = .noLinkedRecord
        case .linked(let menus): self = .sources(field(menus))
        }
    }

    /// The line that says the person links no record.
    public static var noLinkedRecordLine: String {
        String(localized: "No linked record", table: "Person", bundle: .baeKit)
    }
}

/// What the linked sources give a field, as core hands it over: a row for each source
/// that can give the field, whether a busy MusicBrainz keeps them asking, the
/// sources core could not reach, and the page the Discogs data notice at its
/// end opens. The editor sets what choosing a row does from the typed menu of
/// the field.
public struct SourceMenuModel {
    public struct Row {
        public let source: BridgePersonSource
        public let line: SourceMenuLine
    }

    public let rows: [Row]
    public let musicBrainzBusy: Bool
    public let unreachable: [BridgePersonSource]?
    /// `nil` while no row shows a value from Discogs.
    public let discogsPage: URL?

    public init(
        rows: [Row],
        musicBrainzBusy: Bool,
        unreachable: [BridgePersonSource]?,
        discogsPage: URL?
    ) {
        self.rows = rows
        self.musicBrainzBusy = musicBrainzBusy
        self.unreachable = unreachable
        self.discogsPage = discogsPage
    }
}

extension SourceMenuModel {
    /// The menu of a field that takes text, a name or a bio.
    public init(
        _ menu: BridgeTextMenu,
        pick: @escaping (BridgePersonSource, String) -> Void
    ) {
        self.init(
            rows: menu.rows.map { row in
                Row(source: row.source, state: row.state) {
                    pick(row.source, $0)
                }
            },
            musicBrainzBusy: menu.musicbrainzBusy,
            unreachable: menu.unreachable,
            discogsPage: menu.discogsPage
        )
    }

    /// The menu of the links field: a row that gives addresses shows them in
    /// one line and picks them all.
    public init(
        _ menu: BridgeLinksMenu,
        pick: @escaping (BridgePersonSource, [String]) -> Void
    ) {
        self.init(
            rows: menu.rows.map { row in
                switch row.state {
                case .gives(let urls):
                    Row(
                        source: row.source,
                        state: .gives(value: urls.commaLine)
                    ) { _ in pick(row.source, urls) }
                case .asking:
                    Row(source: row.source, state: .asking) { _ in }
                case .nothing:
                    Row(source: row.source, state: .nothing) { _ in }
                case .needsKey:
                    Row(source: row.source, state: .needsKey) { _ in }
                }
            },
            musicBrainzBusy: menu.musicbrainzBusy,
            unreachable: menu.unreachable,
            discogsPage: menu.discogsPage
        )
    }
}

extension SourceMenuModel.Row {
    /// The row of a source whose answer is `state`; `choose` gets the value
    /// the row gives.
    public init(
        source: BridgePersonSource,
        state: BridgeTextRowState,
        choose: @escaping (String) -> Void
    ) {
        self.source = source
        line =
            switch state {
            case .asking: .asking
            case .gives(let value): .gives(value, choose: { choose(value) })
            case .nothing: .nothing
            case .needsKey: .needsKey
            }
    }
}
