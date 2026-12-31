#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    final class FakePersonPictures: Sendable {
        let line: OwedAnswers
        private let state: FakePeopleState?
        private let editor: FakePersonEditor?
        let keepError: Recorded<BridgeError?>
        private let changedPictures = Recorded<[String: BridgePersonPictures]>(
            [:])
        private let picturesReads = CallLog<
            (personId: String, read: FakePersonPicturesRead)
        >()
        private let pictureReads = CallLog<PictureRead>()
        private let sourcePicturesReads =
            CallLog<FakePersonSourcePicturesRead>()
        private let galleryReads = CallLog<FakePersonGalleryRead>()
        private let keptReads = CallLog<KeptRead>()

        private struct PictureRead {
            let personId: String
            let pictureId: String
            let read: FakePersonPictureRead
        }

        private struct KeptRead {
            let personId: String
            let url: String
            let read: FakeSourcePictureKeptRead
        }

        init(
            line: OwedAnswers,
            state: FakePeopleState?,
            editor: FakePersonEditor?,
            keepError: Recorded<BridgeError?>
        ) {
            self.line = line
            self.state = state
            self.editor = editor
            self.keepError = keepError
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
            let read = FakePersonPictureRead(
                line: line,
                arguments: .of("\(personId), \(pictureId)"),
                result: Result {
                    try pictures(for: personId).pictures
                        .first { $0.pictureId == pictureId }
                }
            )
            pictureReads.record(
                PictureRead(
                    personId: personId,
                    pictureId: pictureId,
                    read: read
                )
            )
            return read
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

        func updatePictures(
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
            for entry in pictureReads.all where entry.personId == id {
                let before = previous.pictures.first {
                    $0.pictureId == entry.pictureId
                }
                let after = updated.pictures.first {
                    $0.pictureId == entry.pictureId
                }
                if before != after { entry.read.owe(after) }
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

        func sourcePictureBytes(url: String) async throws
            -> Data
        {
            try await line.cancellableCall(
                "sourcePictureBytes",
                url,
                isCommand: false
            ) { [line, state, editor] in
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
            return try await line.readOnMainActor(
                "subscribePersonSourcePictures",
                personId
            ) {
                let person = try person(personId, read: "personSourcePictures")
                let read = FakePersonSourcePicturesRead(
                    line: line,
                    personId: personId,
                    arguments: .of("\(personId)"),
                    value: person.sourcePictures
                )
                sourcePicturesReads.record(read)
                return read
            }
        }

        func subscribePersonGallery(personId: String)
            async throws -> PersonGallerySubscription
        {
            try await line.readOnMainActor("subscribePersonGallery", personId) {
                let read = FakePersonGalleryRead(
                    line: line,
                    personId: personId,
                    value: try person(personId, read: "personGallery").gallery
                )
                galleryReads.record(read)
                return read
            }
        }

        /// Makes the open lightboxes of `personId` show `gallery`, which their
        /// reads then owe.
        func publishGallery(
            _ gallery: BridgePersonGallery,
            for personId: String
        ) {
            for read in galleryReads.all where read.personId == personId {
                read.owe(gallery)
            }
        }

        /// How many lightboxes of `personId` ended their read.
        func endedGalleries(of personId: String) -> Int {
            galleryReads.all.count { $0.personId == personId && $0.isEnded }
        }

        /// Makes the open pictures sheet of `personId` show `sourcePictures`,
        /// which its reads then owe.
        func publishSourcePictures(
            _ sourcePictures: BridgePersonSourcePictures,
            for personId: String
        ) {
            for read in sourcePicturesReads.all where read.personId == personId
            {
                read.owe(sourcePictures)
            }
        }
    }
#endif
