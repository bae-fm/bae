#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    final class FakePersonPictures: Sendable {
        private let line: OwedAnswers
        private let state: FakePeopleState?
        private let editor: FakePersonEditor?
        private let changedPictures = Recorded<[String: BridgePersonPictures]>(
            [:])
        private let picturesReads = CallLog<
            (personId: String, read: FakePersonPicturesRead)
        >()
        private let keptReads = CallLog<KeptRead>()

        private struct KeptRead {
            let personId: String
            let url: String
            let read: FakeSourcePictureKeptRead
        }

        init(
            line: OwedAnswers,
            state: FakePeopleState?,
            editor: FakePersonEditor?
        ) {
            self.line = line
            self.state = state
            self.editor = editor
        }

        func subscribePersonPictures(personId: String)
            -> PersonPicturesSubscription
        {
            line.record("subscribePersonPictures", personId)
            let read = FakePersonPicturesRead(
                line: line,
                arguments: .of("\(personId)"),
                result: Result { try pictures(for: personId) }
            )
            picturesReads.record((personId, read))
            return read
        }

        func subscribePersonPicture(
            personId: String,
            pictureId: String
        )
            -> PersonPictureSubscription
        {
            line.record("subscribePersonPicture", "\(personId), \(pictureId)")
            return FakePersonPictureRead(
                line: line,
                arguments: .of("\(personId), \(pictureId)"),
                result: Result {
                    try pictures(for: personId).pictures
                        .first { $0.pictureId == pictureId }
                }
            )
        }

        func subscribeSourcePictureKept(
            personId: String,
            url: String
        )
            -> SourcePictureKeptSubscription
        {
            line.record("subscribeSourcePictureKept", "\(personId), \(url)")
            let read = FakeSourcePictureKeptRead(
                line: line,
                arguments: .of("\(personId), \(url)"),
                result: Result {
                    try pictures(for: personId).pictures
                        .contains { $0.originUrl == url }
                }
            )
            keptReads.record(KeptRead(personId: personId, url: url, read: read))
            return read
        }

        private func pictures(for id: String) throws -> BridgePersonPictures {
            try changedPictures.value[id]
                ?? person(id, read: "personPictures").pictures
        }

        private func person(_ id: String, read: String) throws -> FakePerson {
            try FakePeopleState.require(
                state,
                for: "\(read)(\(id))",
                line: line
            )
            .person(id, read: read, line: line)
        }

        private func updatePictures(
            for id: String,
            change: (inout [BridgePersonPicture]) -> Void
        ) throws {
            let initial =
                try person(id, read: "personPictures")
                .pictures
            let (previous, updated) = changedPictures.change { states in
                let previous = states[id] ?? initial
                var items = previous.pictures
                change(&items)
                let updated = BridgePersonPictures(
                    pictures: items,
                    count: UInt32(items.count)
                )
                states[id] = updated
                return (previous, updated)
            }
            for entry in picturesReads.all where entry.personId == id {
                entry.read.owe(updated)
            }
            for entry in keptReads.all where entry.personId == id {
                let before = previous.pictures.contains {
                    $0.originUrl == entry.url
                }
                let after = updated.pictures.contains {
                    $0.originUrl == entry.url
                }
                if before != after { entry.read.owe(after) }
            }
        }

        func keepPersonSourcePicture(
            personId: String,
            url: String
        )
            async throws -> String
        {
            try await line.write(
                "keepPersonSourcePicture",
                "\(personId), \(url)"
            ) { [self] in
                let id = "copied-source-picture"
                try updatePictures(for: personId) { pictures in
                    pictures.append(
                        BridgePersonPicture(
                            pictureId: id,
                            image: nil,
                            isMain: pictures.isEmpty,
                            originUrl: url
                        )
                    )
                }
                return id
            }
        }

        func removePersonPicture(
            personId: String,
            pictureId: String
        )
            async throws
        {
            try await line.write(
                "removePersonPicture",
                "\(personId), \(pictureId)"
            ) { [self] in
                try updatePictures(for: personId) { pictures in
                    pictures.removeAll { $0.pictureId == pictureId }
                    if !pictures.contains(where: \.isMain), !pictures.isEmpty {
                        pictures[0].isMain = true
                    }
                }
            }
        }

        func setMainPersonPicture(
            personId: String,
            pictureId: String
        )
            async throws
        {
            try await line.write(
                "setMainPersonPicture",
                "\(personId), \(pictureId)"
            ) { [self] in
                try updatePictures(for: personId) { pictures in
                    for index in pictures.indices {
                        pictures[index].isMain =
                            pictures[index].pictureId == pictureId
                    }
                }
            }
        }

        func sourcePictureBytes(url: String) async throws
            -> Data
        {
            try await line.read("sourcePictureBytes", url) {
                [line, state, editor] in
                _ = try FakePeopleState.require(
                    state,
                    for: "sourcePictureBytes(\(url))",
                    line: line
                )
                guard let image = editor?.sourceImage else {
                    preconditionFailure("the test gave no bytes for \(url)")
                }
                return image
            }
        }

        func subscribePersonSourcePictures(personId: String)
            async throws -> PersonSourcePicturesSubscription
        {
            return try await line.callOnMainActor(
                "subscribePersonSourcePictures",
                personId,
                isCommand: false
            ) {
                let person = try person(personId, read: "personSourcePictures")
                return FakePersonSourcePicturesRead(
                    line: line,
                    arguments: .of("\(personId)"),
                    value: person.sourcePictures
                )
            }
        }
    }
#endif
