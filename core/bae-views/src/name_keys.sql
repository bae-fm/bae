-- When a write changes the device's language, or the version of the
-- collation data bae writes name keys with (`name_sort`, §2.1), this trigger
-- writes every listing's key columns again from the rows they come from, in
-- the same write: it lists every album again, whose refresh triggers write
-- the album's links' and releases' keys, writes the artists' and composers'
-- keys from their names, writes the title keys of the track and work search
-- entries and of the catalogs' listed items from their titles, and lists the
-- composers' pages' rows again.
CREATE TRIGGER IF NOT EXISTS name_keys_rewritten AFTER UPDATE OF language, data_version ON name_sort
BEGIN
    INSERT INTO album_listing_refresh (album_id) SELECT album_id FROM album_listing;
    UPDATE artist_listing SET
        name_sort_key = bae_name_key(people.name, NEW.language),
        sort_name_sort_key = bae_name_key(COALESCE(people.sort_name, people.name), NEW.language)
    FROM people WHERE people.id = artist_listing.person_id;
    UPDATE composer_listing SET name_sort_key = bae_name_key(people.name, NEW.language)
    FROM people WHERE people.id = composer_listing.person_id;
    UPDATE track_search_entry SET title_sort_key = bae_name_key(tracks.title, NEW.language)
    FROM tracks WHERE tracks.id = track_search_entry.track_id;
    UPDATE work_search_entry SET title_sort_key = bae_name_key(works.title, NEW.language)
    FROM works WHERE works.id = work_search_entry.work_id;
    UPDATE artist_list_title SET title_sort_key = bae_name_key(item.title, NEW.language)
    FROM artist_list_items AS item
    WHERE item.list_key = artist_list_title.list_key
      AND item.artist_key = artist_list_title.artist_key
      AND item.item_key = artist_list_title.item_key;
    INSERT INTO composer_detail_work_refresh (person_id, work_id)
    SELECT DISTINCT person_id, item_id FROM composer_detail_row WHERE section = 0;
    INSERT INTO composer_detail_credit_refresh (credit_id)
    SELECT DISTINCT item_id FROM composer_detail_row WHERE section <> 0;
END;
