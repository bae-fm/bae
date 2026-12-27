#if DEBUG
    import BaeKit
    import Foundation

    /// The writes of a person's pictures, each of which changes what the
    /// open reads answer.
    extension FakePersonPictures {
        func keepPersonPicture(
            personId: String,
            bytes: Data,
            originUrl: String?
        )
            async throws -> String
        {
            try await line.write(
                "keepPersonPicture",
                "\(personId), \(bytes.base64EncodedString())"
            ) { [self] in
                try keep("added-picture", for: personId, originUrl: originUrl)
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
                try keep(
                    "copied-source-picture",
                    for: personId,
                    originUrl: url
                )
            }
        }

        /// Adds the picture `id` to what `personId` keeps, or throws the
        /// refusal the test set.
        private func keep(
            _ id: String,
            for personId: String,
            originUrl: String?
        ) throws -> String {
            if let error = keepError.value { throw error }
            try updatePictures(for: personId) { pictures in
                pictures.append(
                    BridgePersonPicture(
                        pictureId: id,
                        image: nil,
                        isMain: pictures.isEmpty,
                        originUrl: originUrl,
                        discogsPage: nil
                    )
                )
            }
            return id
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
    }
#endif
