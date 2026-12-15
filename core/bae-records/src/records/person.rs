use super::*;

// The credits the track `track` shows
// ([`TrackCredits`](super::credit_fragments::TrackCredits)); no row when the
// library holds no such track.
#[cfg(any(test, feature = "test-utils"))]
coven::read!(
    ShownCreditsOfTrack(track: String),
    r#"
    SELECT @crate::records::credit_fragments::TrackCredits(parent: track) AS shown
    FROM tracks AS track
    WHERE track.id = :track
"#
);

// The artist `artist`'s row; no row when the library holds no such artist.
#[cfg(any(test, feature = "test-utils"))]
coven::read!(
    OnePerson(artist: String),
    r#"
    SELECT artist.*
    FROM @crate::records::browse_fragments::PersonRecord AS artist
    WHERE artist.person_id = :artist
"#
);

// The unmerged people who go by `name`.
#[cfg(any(test, feature = "test-utils"))]
coven::read!(
    PeopleGoingBy(name: String),
    r#"
    SELECT artist.*
    FROM @crate::records::credit_rule::PeopleNamed(
        names: (SELECT bae_person_name_key(:name))) AS named
    JOIN @crate::records::browse_fragments::PersonRecord AS artist
      ON artist.person_id = named.person_id
"#
);

impl Records {
    #[cfg(any(test, feature = "test-utils"))]
    pub async fn insert_person(&self, artist: &DbPerson) -> Result<(), DbError> {
        let artist = artist.clone();
        self.store.call_sql(move |sql| insert_person_row(&sql, &artist)).await
    }
    #[cfg(any(test, feature = "test-utils"))]
    pub async fn insert_album_person(&self, album_person: &DbAlbumPerson) -> Result<(), DbError> {
        let album_person = album_person.clone();
        self.store.call_sql(move |sql| insert_album_person_row(&sql, &album_person)).await
    }
    #[cfg(any(test, feature = "test-utils"))]
    pub async fn insert_track_person(&self, track_person: &DbTrackPerson) -> Result<(), DbError> {
        let track_person = track_person.clone();
        self.store.call_sql(move |sql| insert_track_person_row(&sql, &track_person)).await
    }
    /// The album's credits in list order, each the artist it shows after
    /// merges; a list naming one artist twice gives it twice.
    pub async fn get_people_for_album(
        &self,
        album_id: &str,
    ) -> Result<Vec<LibraryCredit>, DbError> {
        let album_id = album_id.to_string();
        self.store.read(move |sql| get_people_for_album_on(&sql, &album_id)).await
    }
    /// The credits the track shows, in list order: its own, else its
    /// album's, each the artist it shows after merges. The rule is
    /// [`super::credit_fragments::TrackCredits`]'s, which every read of a
    /// track's shown credits goes through. None for an unknown track.
    #[cfg(any(test, feature = "test-utils"))]
    pub async fn get_shown_people_for_track(
        &self,
        track_id: &str,
    ) -> Result<Vec<LibraryCredit>, DbError> {
        let track_id = track_id.to_string();
        let statement = ShownCreditsOfTrackParams { track: track_id };
        let row =
            self.store.read(move |sql| bae_store::statement_optional(&sql, &statement)).await?;
        match row {
            Some(row) => {
                let shown = row.shown.ok_or_else(|| {
                    DbError::unreadable("a track's shown credits", None::<String>)
                })?;
                super::read::credits_from_json(&shown.credits)
            }
            None => Ok(Vec::new()),
        }
    }
    /// The unmerged people who go by `name`, for tests of credit identity.
    #[cfg(any(test, feature = "test-utils"))]
    pub async fn people_going_by(&self, name: &str) -> Result<Vec<DbPerson>, DbError> {
        self.store
            .read_rows(PeopleGoingByParams { name: name.to_string() })
            .await?
            .into_iter()
            .map(|row| row.artist.into_person())
            .collect()
    }

    /// Find artist by ID. Caller-provided ID — may not exist.
    #[cfg(any(test, feature = "test-utils"))]
    pub async fn find_person_by_id(&self, person_id: &str) -> Result<Option<DbPerson>, DbError> {
        let person_id = person_id.to_string();
        let statement = OnePersonParams { artist: person_id };
        let row =
            self.store.read(move |sql| bae_store::statement_optional(&sql, &statement)).await?;
        row.map(|row| row.artist.into_person()).transpose()
    }
}

// The id of each artist.
#[cfg(test)]
coven::read!(PersonIds, "SELECT artist.id FROM people AS artist");

/// Every person's id.
#[cfg(test)]
pub(crate) fn person_ids(
) -> bae_store::test_devices::ComparedRead<PersonIdsParams, impl std::fmt::Debug> {
    bae_store::test_devices::ComparedRead::new(PersonIdsParams {}, |row| row.id)
}
