package fm.bae.app.fakecore

import uniffi.bae_bridge_people.BridgeKeptName
import uniffi.bae_bridge_people.BridgePersonEdit
import uniffi.bae_bridge_shared.BridgeLookupCatalog

/** A call or a keyed read the person screens made. */
internal sealed interface PersonCall {
    data class Edit(
        val id: String,
        val edit: BridgePersonEdit,
    ) : PersonCall

    data class Link(
        val id: String,
        val catalog: BridgeLookupCatalog,
        val record: String,
    ) : PersonCall

    data class CatalogSearch(
        val catalog: BridgeLookupCatalog,
        val name: String,
    ) : PersonCall

    data class SourceMenus(
        val id: String,
        val language: String?,
    ) : PersonCall

    data class SourcePictures(
        val id: String,
    ) : PersonCall

    data class Gallery(
        val id: String,
    ) : PersonCall

    data class SourcePictureKept(
        val id: String,
        val url: String,
    ) : PersonCall

    data class SourcePictureBytes(
        val url: String,
    ) : PersonCall

    data class CatalogCoverBytes(
        val url: String,
    ) : PersonCall

    data class KeepPicture(
        val id: String,
        val bytes: List<Byte>,
        val origin: String?,
    ) : PersonCall

    data class KeepSource(
        val id: String,
        val url: String,
    ) : PersonCall

    data class MainPicture(
        val id: String,
        val picture: String,
    ) : PersonCall

    data class RemovePicture(
        val id: String,
        val picture: String,
    ) : PersonCall

    data class MergePreview(
        val first: String,
        val second: String,
    ) : PersonCall

    data class Merge(
        val first: String,
        val second: String,
        val kept: BridgeKeptName,
    ) : PersonCall
}
