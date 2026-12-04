#if DEBUG
    import Foundation

    extension PersonEditorReads {
        /// The reads of one person's editor, pictures sheet and merge over
        /// fixed values, for shots and tests: the source pictures in
        /// `keptSources` are the ones the library keeps a copy of. Debug
        /// builds only.
        public static func fixed(
            editText:
                @escaping @Sendable (BridgePersonEditTextRequest)
                -> BridgePersonEditText?,
            pictures: [BridgePersonPicture],
            keptSources: Set<String>,
            merge: (
                candidates: [BridgeMergeCandidate], preview: BridgeMergePreview?
            ),
            answers: UnansweredCount = UnansweredCount()
        ) -> PersonEditorReads {
            return PersonEditorReads(
                editText: {
                    .fixed(answers: answers, editText)
                },
                pictures: { _ in
                    // The read counts in `answers` until it delivers.
                    answers.change(by: 1)
                    let answered = FixedAnswer()
                    return PulledValues(read: {
                        if answered.take() {
                            answers.change(by: -1)
                            return BridgePersonPictures(
                                pictures: pictures,
                                count: UInt32(pictures.count)
                            )
                        }
                        try await Task.sleep(for: .seconds(3600))
                        throw CancellationError()
                    })
                },
                picture: { _, id in
                    .fixed(pictures.first { $0.pictureId == id })
                },
                sourcePictureKept: { _, url in
                    .fixed(keptSources.contains(url))
                },
                mergeFinder: { _, _ in
                    .fixed(merge.candidates, answers: answers)
                },
                mergePreview: { _, _ in .fixed(merge.preview) }
            )
        }
    }
#endif
