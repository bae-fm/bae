import Foundation

extension BridgeCreditLine {
    /// The line in the viewer's language. Each run of names with no join
    /// between them is joined by the list formatter; a recognized join is
    /// worded from its `Core` message, and any other join is shown as its
    /// source wrote it.
    public var text: String {
        Self.text(of: names.map(\.name), joins: names.map(\.join))
    }

    /// The line as runs of text, each name that opens a page carrying its
    /// page: the joined text of the line with each name drawn as a marker
    /// character that no text holds, which is then replaced by the name.
    var linkedRuns: [(text: String, page: BridgePersonLink?)] {
        let markers = names.indices.map { index in
            guard let scalar = Unicode.Scalar(0xE000 + index) else {
                preconditionFailure("No private-use character for \(index)")
            }
            return String(Character(scalar))
        }
        var runs: [(text: String, page: BridgePersonLink?)] = []
        var words = ""
        for character in Self.text(of: markers, joins: names.map(\.join)) {
            guard let index = markers.firstIndex(of: String(character)) else {
                words.append(character)
                continue
            }
            if !words.isEmpty {
                runs.append((words, nil))
                words = ""
            }
            runs.append((names[index].name, names[index].link))
        }
        if !words.isEmpty {
            runs.append((words, nil))
        }
        return runs
    }

    private static func text(
        of printed: [String],
        joins: [BridgeCreditJoin?]
    ) -> String {
        var runs: [(names: [String], join: BridgeCreditJoin?)] = []
        var run: [String] = []
        for (name, join) in zip(printed, joins) {
            run.append(name)
            if let join {
                runs.append((run, join))
                run = []
            }
        }
        if !run.isEmpty || runs.isEmpty {
            runs.append((run, nil))
        }
        var text = ListFormatter.localizedString(byJoining: runs[0].names)
        for index in 1..<runs.count {
            let after = ListFormatter.localizedString(
                byJoining: runs[index].names
            )
            text = joined(text, runs[index - 1].join, after)
        }
        return text
    }

    private static func joined(
        _ before: String,
        _ join: BridgeCreditJoin?,
        _ after: String
    ) -> String {
        switch join {
        case nil:
            return before + after
        case .unrecognized(let text):
            return before + text + after
        case let recognized?:
            guard let key = bridgeCreditJoinKey(join: recognized) else {
                preconditionFailure(
                    "a recognized credit join has a catalog message"
                )
            }
            return localizedCoreString(key, before, after)
        }
    }
}

extension BridgeCreditLine {
    /// A line of one name, for a fixture or a preview.
    public static func named(_ name: String) -> BridgeCreditLine {
        BridgeCreditLine(names: [
            BridgeCreditedName(name: name, join: nil, link: nil)
        ])
    }

    /// A line of one name that opens the page of the artist `artistId`, for
    /// a fixture or a preview.
    public static func linked(_ name: String, artistId: String)
        -> BridgeCreditLine
    {
        BridgeCreditLine(names: [
            BridgeCreditedName(
                name: name,
                join: nil,
                link: .artist(id: artistId)
            )
        ])
    }
}
