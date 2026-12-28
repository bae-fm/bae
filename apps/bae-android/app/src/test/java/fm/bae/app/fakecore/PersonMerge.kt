package fm.bae.app.fakecore

import uniffi.bae_bridge_people.BridgeListedAlbum
import uniffi.bae_bridge_people.BridgeListedRows
import uniffi.bae_bridge_people.BridgeListedWork
import uniffi.bae_bridge_people.BridgeMergePerson
import uniffi.bae_bridge_people.BridgeMergePreview
import uniffi.bae_bridge_people.BridgeMergeSection
import uniffi.bae_bridge_people.BridgeMergedPage
import uniffi.bae_bridge_people.BridgePeopleListRows
import uniffi.bae_bridge_people.BridgePersonSectionKind

/** Two people's pages as a merge of them combines the two: the preview's, and the sections of the one that stays. */
internal class PersonMerge(
    val first: PersonPageModel,
    val second: PersonPageModel,
) {
    val survivor = if (first.head.personId < second.head.personId) first else second
    val absorbed = if (survivor === first) second else first

    fun picture() = survivor.head.picture ?: absorbed.head.picture

    fun preview() =
        BridgeMergePreview(
            first.mergePerson(),
            second.mergePerson(),
            BridgeMergedPage(picture(), sections("subscribeMergePreview").map { it.mergeSection() }),
        )

    fun sections(method: String): List<PersonSectionModel> =
        (survivor.sections + absorbed.sections)
            .groupBy { it.section.kind }
            .mapNotNull { (kind, group) ->
                when (kind) {
                    BridgePersonSectionKind.Albums, is BridgePersonSectionKind.Role -> {
                        val rows = group.flatMap { it.listedRows<BridgeListedRows.Albums>(method).rows }
                        val albums =
                            rows
                                .mapNotNull { (it as? BridgeListedAlbum.Held)?.album }
                                .distinctBy { it.album.id }
                                .sortedBy { it.album.title }
                        val lacked =
                            rows
                                .mapNotNull { (it as? BridgeListedAlbum.Lacked)?.item }
                                .distinctBy { it.id }
                                .sortedBy { it.title }
                        PeopleLibrary.albumSection(kind, albums, lacked)
                    }

                    BridgePersonSectionKind.Works -> {
                        val works =
                            group
                                .flatMap { it.listedRows<BridgeListedRows.Works>(method).rows }
                                .map { (it as? BridgeListedWork.Credited)?.work ?: unfaked("$method for $kind") }
                                .distinctBy { it.work.workId to it.pageWorkId }
                                .mapIndexed { index, work -> work.copy(id = index.toLong()) }
                        // The people a test merges have at most five works, so the page shows each row.
                        PeopleLibrary.workSection(works, shown = works.size)
                    }

                    BridgePersonSectionKind.Members, BridgePersonSectionKind.MemberOf -> {
                        val members =
                            group
                                .flatMap {
                                    val rows = (it.rows as? PersonSectionRows.Members)?.rows
                                    (rows as? BridgePeopleListRows.PersonMembers)?.rows ?: unfaked("$method for $kind")
                                }.filter { it.personId != first.head.personId && it.personId != second.head.personId }
                                .groupBy { it.personId }
                                .values
                                .map { rows -> rows.first().copy(instruments = rows.flatMap { it.instruments }.distinct()) }
                                .sortedBy { it.name }
                        members.takeIf { it.isNotEmpty() }?.let { PeopleLibrary.membersSection(kind, it) }
                    }
                }
            }.sortedBy { sectionRank(it.section.kind) }
}

private fun PersonPageModel.mergePerson() = BridgeMergePerson(head, sections.map { it.mergeSection() })

// A merge's preview counts what the library holds.
private fun PersonSectionModel.mergeSection() = BridgeMergeSection(section.kind, section.held)

/** The rows of a section of albums or works, as [method] combines two people's. */
private inline fun <reified Rows : BridgeListedRows> PersonSectionModel.listedRows(method: String): Rows =
    (rows as? PersonSectionRows.Listed)?.rows as? Rows ?: unfaked("$method for ${section.kind}")

private fun sectionRank(kind: BridgePersonSectionKind): Int =
    when (kind) {
        BridgePersonSectionKind.Albums -> 0
        BridgePersonSectionKind.Works -> 1
        BridgePersonSectionKind.Members -> 2
        BridgePersonSectionKind.MemberOf -> 3
        is BridgePersonSectionKind.Role -> 4
    }
