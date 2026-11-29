use super::*;

forward! { async this => {
    /// Rename the artist `artist_id` to `name` and change its picture as
    /// `picture` says, in one write.
    fn edit_artist(
        artist_id: String,
        name: String,
        picture: crate::types::BridgeArtistPictureChange,
    ) -> () {
        Ok(this.services.edit_artist(&artist_id, &name, picture.into_core()).await?)
    }

    /// Merge the artists `artist_id` and `other_artist_id`, which the person
    /// says are one, under the name `kept` names, and return the id of the
    /// artist both show as, whose page shows them.
    fn merge_artists(
        artist_id: String,
        other_artist_id: String,
        kept: crate::types::BridgeKeptName,
    ) -> String {
        Ok(this.services.merge_artists(&artist_id, &other_artist_id, kept.into_core()).await?)
    }
}}
