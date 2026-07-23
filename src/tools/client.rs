use musicbrainz_rs::entity::CoverartResponse;
use musicbrainz_rs::entity::area::Area;
use musicbrainz_rs::entity::artist::Artist;
use musicbrainz_rs::entity::event::Event;
use musicbrainz_rs::entity::instrument::Instrument;
use musicbrainz_rs::entity::label::Label;
use musicbrainz_rs::entity::place::Place;
use musicbrainz_rs::entity::recording::Recording;
use musicbrainz_rs::entity::release::Release;
use musicbrainz_rs::entity::release_group::ReleaseGroup;
use musicbrainz_rs::entity::series::Series;
use musicbrainz_rs::entity::url::Url;
use musicbrainz_rs::entity::work::Work;
use musicbrainz_rs::prelude::*;
use serde_json::Value;

/// Thin wrapper around the musicbrainz_rs crate. The crate handles rate
/// limiting (1 req/s, 5 burst cells) and User-Agent via its global
/// MUSICBRAINZ_CLIENT singleton.
#[derive(Debug)]
pub struct MusicBrainzClient;

impl MusicBrainzClient {
    pub fn new() -> Self {
        Self
    }

    // ── Lookup ──────────────────────────────────────────────────────────

    pub async fn lookup(
        &self,
        entity: &str,
        mbid: &str,
        inc: &[String],
    ) -> Result<Value, Box<dyn std::error::Error>> {
        match entity {
            "artist" => {
                let mut q = Artist::fetch();
                q.id(mbid);
                for i in inc {
                    match i.as_str() {
                        "releases" => { q.with_releases(); }
                        "recordings" => { q.with_recordings(); }
                        "release-groups" => { q.with_release_groups(); }
                        "works" => { q.with_works(); }
                        "tags" => { q.with_tags(); }
                        "ratings" => { q.with_rating(); }
                        "genres" => { q.with_genres(); }
                        "aliases" => { q.with_aliases(); }
                        "annotations" => { q.with_annotations(); }
                        "url-rels" => { q.with_url_relations(); }
                        "artist-rels" => { q.with_artist_relations(); }
                        _ => {}
                    }
                }
                Ok(compact_value(serde_json::to_value(q.execute_async().await?)?))
            }
            "release" => {
                let mut q = Release::fetch();
                q.id(mbid);
                for i in inc {
                    match i.as_str() {
                        "artists" => { q.with_artists(); }
                        "labels" => { q.with_labels(); }
                        "recordings" => { q.with_recordings(); }
                        "release-groups" => { q.with_release_groups(); }
                        "tags" => { q.with_tags(); }
                        "ratings" => { q.with_ratings(); }
                        "genres" => { q.with_genres(); }
                        "aliases" => { q.with_aliases(); }
                        "annotations" => { q.with_annotations(); }
                        "media" => { q.with_media(); }
                        "discids" => { q.with_discids(); }
                        "isrcs" => { q.with_isrcs(); }
                        "artist-credits" => { q.with_artist_credits(); }
                        "recording-level-rels" => { q.with_recording_level_relations(); }
                        "work-level-rels" => { q.with_work_level_relations(); }
                        "url-rels" => { q.with_url_relations(); }
                        _ => {}
                    }
                }
                Ok(compact_value(serde_json::to_value(q.execute_async().await?)?))
            }
            "recording" => {
                let mut q = Recording::fetch();
                q.id(mbid);
                for i in inc {
                    match i.as_str() {
                        "artists" => { q.with_artists(); }
                        "releases" => { q.with_releases(); }
                        "tags" => { q.with_tags(); }
                        "ratings" => { q.with_ratings(); }
                        "genres" => { q.with_genres(); }
                        "aliases" => { q.with_aliases(); }
                        "annotations" => { q.with_annotations(); }
                        "isrcs" => { q.with_isrcs(); }
                        "url-rels" => { q.with_url_relations(); }
                        _ => {}
                    }
                }
                Ok(compact_value(serde_json::to_value(q.execute_async().await?)?))
            }
            "release-group" => {
                let mut q = ReleaseGroup::fetch();
                q.id(mbid);
                for i in inc {
                    match i.as_str() {
                        "artists" => { q.with_artists(); }
                        "releases" => { q.with_releases(); }
                        "tags" => { q.with_tags(); }
                        "ratings" => { q.with_ratings(); }
                        "genres" => { q.with_genres(); }
                        "aliases" => { q.with_aliases(); }
                        "annotations" => { q.with_annotations(); }
                        "url-rels" => { q.with_url_relations(); }
                        _ => {}
                    }
                }
                Ok(compact_value(serde_json::to_value(q.execute_async().await?)?))
            }
            "label" => {
                let mut q = Label::fetch();
                q.id(mbid);
                for i in inc {
                    match i.as_str() {
                        "releases" => { q.with_releases(); }
                        "tags" => { q.with_tags(); }
                        "ratings" => { q.with_ratings(); }
                        "genres" => { q.with_genres(); }
                        "aliases" => { q.with_aliases(); }
                        "annotations" => { q.with_annotations(); }
                        "url-rels" => { q.with_url_relations(); }
                        _ => {}
                    }
                }
                Ok(compact_value(serde_json::to_value(q.execute_async().await?)?))
            }
            "work" => {
                let mut q = Work::fetch();
                q.id(mbid);
                for i in inc {
                    match i.as_str() {
                        "tags" => { q.with_tags(); }
                        "ratings" => { q.with_ratings(); }
                        "genres" => { q.with_genres(); }
                        "aliases" => { q.with_aliases(); }
                        "annotations" => { q.with_annotations(); }
                        "url-rels" => { q.with_url_relations(); }
                        _ => {}
                    }
                }
                Ok(compact_value(serde_json::to_value(q.execute_async().await?)?))
            }
            "instrument" => {
                let mut q = Instrument::fetch();
                q.id(mbid);
                for i in inc {
                    match i.as_str() {
                        "tags" => { q.with_tags(); }
                        "genres" => { q.with_genres(); }
                        "aliases" => { q.with_aliases(); }
                        "annotations" => { q.with_annotations(); }
                        "url-rels" => { q.with_url_relations(); }
                        _ => {}
                    }
                }
                Ok(compact_value(serde_json::to_value(q.execute_async().await?)?))
            }
            "area" => {
                let mut q = Area::fetch();
                q.id(mbid);
                Ok(compact_value(serde_json::to_value(q.execute_async().await?)?))
            }
            "place" => {
                let mut q = Place::fetch();
                q.id(mbid);
                Ok(compact_value(serde_json::to_value(q.execute_async().await?)?))
            }
            "event" => {
                let mut q = Event::fetch();
                q.id(mbid);
                Ok(compact_value(serde_json::to_value(q.execute_async().await?)?))
            }
            "series" => {
                let mut q = Series::fetch();
                q.id(mbid);
                Ok(compact_value(serde_json::to_value(q.execute_async().await?)?))
            }
            "url" => {
                let mut q = Url::fetch();
                q.id(mbid);
                Ok(compact_value(serde_json::to_value(q.execute_async().await?)?))
            }
            "genre" => Err(
                "Genre lookup by MBID is not supported by musicbrainz_rs (genre is part of the tag system). Use search instead.".into(),
            ),
            other => Err(format!("Unknown entity for lookup: {other}").into()),
        }
    }

    // ── Search ──────────────────────────────────────────────────────────

    pub async fn search(
        &self,
        entity: &str,
        query: &str,
        limit: u8,
        offset: u16,
    ) -> Result<Value, Box<dyn std::error::Error>> {
        let qs = query.to_string();
        match entity {
            "artist" => search_typed::<Artist>(&qs, limit, offset).await,
            "release" => search_typed::<Release>(&qs, limit, offset).await,
            "recording" => search_typed::<Recording>(&qs, limit, offset).await,
            "release-group" => search_typed::<ReleaseGroup>(&qs, limit, offset).await,
            "label" => search_typed::<Label>(&qs, limit, offset).await,
            "work" => search_typed::<Work>(&qs, limit, offset).await,
            "area" => search_typed::<Area>(&qs, limit, offset).await,
            "event" => search_typed::<Event>(&qs, limit, offset).await,
            "instrument" => search_typed::<Instrument>(&qs, limit, offset).await,
            "series" => search_typed::<Series>(&qs, limit, offset).await,
            "genre" | "place" | "url" => Err(format!(
                "Search for entity '{entity}' is not supported by musicbrainz_rs."
            )
            .into()),
            other => Err(format!("Unknown entity for search: {other}").into()),
        }
    }

    // ── Browse ──────────────────────────────────────────────────────────

    #[allow(clippy::too_many_lines)]
    pub async fn browse(
        &self,
        entity: &str,
        linked_by: &str,
        mbid: &str,
        _inc: &[String],
        limit: Option<u8>,
        offset: Option<u16>,
    ) -> Result<Value, Box<dyn std::error::Error>> {
        // Only combinations supported by musicbrainz_rs are listed.
        // Unsupported combinations return a clear error.
        let result = match (entity, linked_by) {
            ("artist", "area") => {
                let mut q = Artist::browse();
                q.by_area(mbid);
                apply_limit_offset(&mut q, limit, offset);
                serde_json::to_value(q.execute_async().await?)?
            }
            ("artist", "collection") => {
                let mut q = Artist::browse();
                q.by_collection(mbid);
                apply_limit_offset(&mut q, limit, offset);
                serde_json::to_value(q.execute_async().await?)?
            }
            ("artist", "recording") => {
                let mut q = Artist::browse();
                q.by_recording(mbid);
                apply_limit_offset(&mut q, limit, offset);
                serde_json::to_value(q.execute_async().await?)?
            }
            ("artist", "release") => {
                let mut q = Artist::browse();
                q.by_release(mbid);
                apply_limit_offset(&mut q, limit, offset);
                serde_json::to_value(q.execute_async().await?)?
            }
            ("artist", "release-group") => {
                let mut q = Artist::browse();
                q.by_release_group(mbid);
                apply_limit_offset(&mut q, limit, offset);
                serde_json::to_value(q.execute_async().await?)?
            }
            ("artist", "work") => {
                let mut q = Artist::browse();
                q.by_work(mbid);
                apply_limit_offset(&mut q, limit, offset);
                serde_json::to_value(q.execute_async().await?)?
            }

            ("release", "artist") => {
                let mut q = Release::browse();
                q.by_artist(mbid);
                apply_limit_offset(&mut q, limit, offset);
                serde_json::to_value(q.execute_async().await?)?
            }
            ("release", "label") => {
                let mut q = Release::browse();
                q.by_label(mbid);
                apply_limit_offset(&mut q, limit, offset);
                serde_json::to_value(q.execute_async().await?)?
            }
            ("release", "recording") => {
                let mut q = Release::browse();
                q.by_recording(mbid);
                apply_limit_offset(&mut q, limit, offset);
                serde_json::to_value(q.execute_async().await?)?
            }
            ("release", "release-group") => {
                let mut q = Release::browse();
                q.by_release_group(mbid);
                apply_limit_offset(&mut q, limit, offset);
                serde_json::to_value(q.execute_async().await?)?
            }
            ("release", "collection") => {
                let mut q = Release::browse();
                q.by_collection(mbid);
                apply_limit_offset(&mut q, limit, offset);
                serde_json::to_value(q.execute_async().await?)?
            }
            ("release", "track") => {
                let mut q = Release::browse();
                q.by_track(mbid);
                apply_limit_offset(&mut q, limit, offset);
                serde_json::to_value(q.execute_async().await?)?
            }
            ("release", "track_artist") => {
                let mut q = Release::browse();
                q.by_track_artist(mbid);
                apply_limit_offset(&mut q, limit, offset);
                serde_json::to_value(q.execute_async().await?)?
            }

            ("recording", "artist") => {
                let mut q = Recording::browse();
                q.by_artist(mbid);
                apply_limit_offset(&mut q, limit, offset);
                serde_json::to_value(q.execute_async().await?)?
            }
            ("recording", "release") => {
                let mut q = Recording::browse();
                q.by_release(mbid);
                apply_limit_offset(&mut q, limit, offset);
                serde_json::to_value(q.execute_async().await?)?
            }
            ("recording", "work") => {
                let mut q = Recording::browse();
                q.by_work(mbid);
                apply_limit_offset(&mut q, limit, offset);
                serde_json::to_value(q.execute_async().await?)?
            }

            ("release-group", "artist") => {
                let mut q = ReleaseGroup::browse();
                q.by_artist(mbid);
                apply_limit_offset(&mut q, limit, offset);
                serde_json::to_value(q.execute_async().await?)?
            }
            ("release-group", "release") => {
                let mut q = ReleaseGroup::browse();
                q.by_release(mbid);
                apply_limit_offset(&mut q, limit, offset);
                serde_json::to_value(q.execute_async().await?)?
            }
            ("release-group", "collection") => {
                let mut q = ReleaseGroup::browse();
                q.by_collection(mbid);
                apply_limit_offset(&mut q, limit, offset);
                serde_json::to_value(q.execute_async().await?)?
            }

            ("label", "area") => {
                let mut q = Label::browse();
                q.by_area(mbid);
                apply_limit_offset(&mut q, limit, offset);
                serde_json::to_value(q.execute_async().await?)?
            }
            ("label", "release") => {
                let mut q = Label::browse();
                q.by_release(mbid);
                apply_limit_offset(&mut q, limit, offset);
                serde_json::to_value(q.execute_async().await?)?
            }
            ("label", "collection") => {
                let mut q = Label::browse();
                q.by_collection(mbid);
                apply_limit_offset(&mut q, limit, offset);
                serde_json::to_value(q.execute_async().await?)?
            }

            ("work", "artist") => {
                let mut q = Work::browse();
                q.by_artist(mbid);
                apply_limit_offset(&mut q, limit, offset);
                serde_json::to_value(q.execute_async().await?)?
            }
            ("work", "collection") => {
                let mut q = Work::browse();
                q.by_collection(mbid);
                apply_limit_offset(&mut q, limit, offset);
                serde_json::to_value(q.execute_async().await?)?
            }

            ("area", "collection") => {
                let mut q = Area::browse();
                q.by_collection(mbid);
                apply_limit_offset(&mut q, limit, offset);
                serde_json::to_value(q.execute_async().await?)?
            }

            ("event", "area") => {
                let mut q = Event::browse();
                q.by_area(mbid);
                apply_limit_offset(&mut q, limit, offset);
                serde_json::to_value(q.execute_async().await?)?
            }
            ("event", "artist") => {
                let mut q = Event::browse();
                q.by_artist(mbid);
                apply_limit_offset(&mut q, limit, offset);
                serde_json::to_value(q.execute_async().await?)?
            }
            ("event", "collection") => {
                let mut q = Event::browse();
                q.by_collection(mbid);
                apply_limit_offset(&mut q, limit, offset);
                serde_json::to_value(q.execute_async().await?)?
            }
            ("event", "place") => {
                let mut q = Event::browse();
                q.by_place(mbid);
                apply_limit_offset(&mut q, limit, offset);
                serde_json::to_value(q.execute_async().await?)?
            }

            ("place", "area") => {
                let mut q = Place::browse();
                q.by_area(mbid);
                apply_limit_offset(&mut q, limit, offset);
                serde_json::to_value(q.execute_async().await?)?
            }
            ("place", "collection") => {
                let mut q = Place::browse();
                q.by_collection(mbid);
                apply_limit_offset(&mut q, limit, offset);
                serde_json::to_value(q.execute_async().await?)?
            }

            ("instrument", "collection") => {
                let mut q = Instrument::browse();
                q.by_collection(mbid);
                apply_limit_offset(&mut q, limit, offset);
                serde_json::to_value(q.execute_async().await?)?
            }

            ("series", "collection") => {
                let mut q = Series::browse();
                q.by_collection(mbid);
                apply_limit_offset(&mut q, limit, offset);
                serde_json::to_value(q.execute_async().await?)?
            }

            _ => {
                return Err(format!(
                    "Browse '{entity} by {linked_by}' is not supported by musicbrainz_rs."
                )
                .into());
            }
        };

        Ok(result)
    }

    // ── Cover Art ───────────────────────────────────────────────────────

    pub async fn fetch_cover_art(
        &self,
        entity: &str,
        mbid: &str,
    ) -> Result<Value, Box<dyn std::error::Error>> {
        match entity {
            "release" => {
                let mut q = Release::fetch_coverart();
                q.id(mbid);
                match q.execute_async().await? {
                    CoverartResponse::Json(c) => Ok(compact_value(serde_json::to_value(c)?)),
                    CoverartResponse::Url(u) => Ok(serde_json::json!({"url": u})),
                }
            }
            "release-group" => {
                let mut q = ReleaseGroup::fetch_coverart();
                q.id(mbid);
                match q.execute_async().await? {
                    CoverartResponse::Json(c) => Ok(compact_value(serde_json::to_value(c)?)),
                    CoverartResponse::Url(u) => Ok(serde_json::json!({"url": u})),
                }
            }
            other => Err(format!("Cover art not supported for entity: {other}").into()),
        }
    }
}

// ── Helpers ─────────────────────────────────────────────────────────────

async fn search_typed<T>(
    query: &str,
    limit: u8,
    offset: u16,
) -> Result<Value, Box<dyn std::error::Error>>
where
    T: Search
        + musicbrainz_rs::entity::search::Searchable
        + serde::Serialize
        + serde::de::DeserializeOwned
        + Sync
        + Clone
        + musicbrainz_rs::APIPath,
{
    let mut q = T::search(query.to_string());
    q.limit(limit).offset(offset);
    Ok(compact_value(serde_json::to_value(
        q.execute_async().await?,
    )?))
}

fn apply_limit_offset<T: Clone>(
    q: &mut musicbrainz_rs::BrowseQuery<T>,
    limit: Option<u8>,
    offset: Option<u16>,
) {
    if let Some(l) = limit {
        q.limit(l);
    }
    if let Some(o) = offset {
        q.offset(o);
    }
}

/// Restructure MusicBrainz release into Vorbis-comment–style flat output.
/// Tracks get: title, artist[], track_number, track_total, disc_number,
/// disc_total, length_ms. Album gets: album, album_artist[], date, year,
/// total_discs, total_tracks, label[], catalog_number[], barcode, country.
fn compact_value(mut v: Value) -> Value {
    if let Some(obj) = v.as_object_mut() {
        // If this is a release with media, restructure to vorbis format
        if obj.contains_key("media") {
            return vorbisify_release(v);
        }
        // For non-release entities, keep id + tag-relevant fields
        obj.retain(|k, _| {
            matches!(
                k.as_str(),
                "id" | "title" | "date" | "country" | "disambiguation"
                    | "barcode" | "asin" | "status" | "quality" | "packaging"
                    | "artist-credit" | "release-group" | "media" | "releases"
                    | "cover-art-archive" | "text-representation"
                    | "name" | "sort-name" | "type" | "life-span" | "area"
                    | "length" | "count" | "offset"
                    // Entity list keys (search results)
                    | "artists" | "recordings" | "release-groups"
                    | "labels" | "works" | "areas" | "places" | "events"
                    | "instruments" | "series"
                    // Tag/genre data
                    | "tags" | "genres"
            )
        });
        slim_artist_credit(obj);
        // Recursively compact nested entity arrays (search results, lookups)
        for key in &[
            "releases",
            "artists",
            "recordings",
            "release-groups",
            "labels",
            "works",
            "areas",
            "places",
            "events",
            "instruments",
            "series",
        ] {
            if let Some(arr) = obj.get_mut(*key).and_then(|r| r.as_array_mut()) {
                for item in arr {
                    *item = compact_value(item.clone());
                }
            }
        }
    }
    v
}

/// Extract artist names from an artist-credit array, returning a Vec<String>.
fn ac_names(ac: &Value) -> Vec<String> {
    ac.as_array()
        .map(|a| {
            a.iter()
                .filter_map(|e| e.get("name").and_then(|n| n.as_str()).map(String::from))
                .collect()
        })
        .unwrap_or_default()
}

/// Convert a MusicBrainz release JSON into Vorbis-comment–style flat structure.
fn vorbisify_release(v: Value) -> Value {
    use serde_json::json;

    let obj = v.as_object().unwrap();
    let album_title = obj.get("title").and_then(|t| t.as_str()).unwrap_or("");
    let mbid = obj.get("id").and_then(|i| i.as_str()).unwrap_or("");
    let date = obj.get("date").and_then(|d| d.as_str()).unwrap_or("");
    let year: Option<i32> = date.split('-').next().and_then(|y| y.parse().ok());
    let country = obj.get("country").and_then(|c| c.as_str()).unwrap_or("");
    let barcode = obj.get("barcode").and_then(|b| b.as_str()).unwrap_or("");
    let album_artist = obj.get("artist-credit").map(ac_names).unwrap_or_default();

    // Labels
    let labels: Vec<Value> = obj
        .get("label-info")
        .and_then(|l| l.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|li| {
                    let name = li
                        .get("label")
                        .and_then(|l| l.get("name"))
                        .and_then(|n| n.as_str());
                    let cat = li.get("catalog-number").and_then(|c| c.as_str());
                    name.map(|n| json!({"name": n, "catalog": cat}))
                })
                .collect()
        })
        .unwrap_or_default();

    // Media → discs with tracks
    let media = obj
        .get("media")
        .and_then(|m| m.as_array())
        .cloned()
        .unwrap_or_default();
    let total_discs = media.len() as u32;
    let mut total_tracks: u32 = 0;
    let mut discs: Vec<Value> = Vec::new();

    for m in &media {
        let mo = m.as_object().unwrap();
        let disc_num = mo.get("position").and_then(|p| p.as_u64()).unwrap_or(0) as u32;
        let format = mo.get("format").and_then(|f| f.as_str()).unwrap_or("");
        let disc_title = mo.get("title").and_then(|t| t.as_str()).unwrap_or("");
        let track_count = mo.get("track-count").and_then(|t| t.as_u64()).unwrap_or(0) as u32;
        total_tracks += track_count;

        let tracks: Vec<Value> = mo
            .get("tracks")
            .and_then(|t| t.as_array())
            .map(|arr| {
                arr.iter()
                    .map(|t| {
                        let to = t.as_object().unwrap();
                        let title = to.get("title").and_then(|t| t.as_str()).unwrap_or("");
                        let pos = to.get("position").and_then(|p| p.as_u64()).unwrap_or(0) as u32;
                        let len = to.get("length").and_then(|l| l.as_u64()).unwrap_or(0);
                        let artist = to
                            .get("recording")
                            .and_then(|r| r.get("artist-credit"))
                            .map(ac_names)
                            .unwrap_or_default();
                        let rec_mbid = to
                            .get("recording")
                            .and_then(|r| r.get("id"))
                            .and_then(|id| id.as_str())
                            .unwrap_or("");
                        // Composer: extract from recording-level relations
                        let composer: Vec<String> = to
                            .get("recording")
                            .and_then(|r| r.get("relations"))
                            .and_then(|rels| rels.as_array())
                            .map(|arr| {
                                arr.iter()
                                    .filter_map(|rel| {
                                        let typ =
                                            rel.get("type").and_then(|t| t.as_str()).unwrap_or("");
                                        if typ == "composer" {
                                            rel.get("artist")
                                                .and_then(|a| a.get("name"))
                                                .and_then(|n| n.as_str())
                                                .map(String::from)
                                        } else {
                                            None
                                        }
                                    })
                                    .collect()
                            })
                            .unwrap_or_default();
                        json!({
                            "title": title,
                            "artist": artist,
                            "composer": composer,
                            "track_number": pos,
                            "track_total": track_count,
                            "disc_number": disc_num,
                            "disc_total": total_discs,
                            "length_ms": len,
                            "mbid": rec_mbid
                        })
                    })
                    .collect()
            })
            .unwrap_or_default();

        discs.push(json!({
            "disc_number": disc_num,
            "format": format,
            "title": disc_title,
            "track_count": track_count,
            "tracks": tracks
        }));
    }

    let release_type = obj
        .get("release-group")
        .and_then(|rg| rg.get("primary-type"))
        .and_then(|t| t.as_str())
        .unwrap_or("");

    // Genres: from tags + release-group.genres
    let mut genres: Vec<String> = obj
        .get("tags")
        .and_then(|t| t.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|tag| tag.get("name").and_then(|n| n.as_str()).map(String::from))
                .collect()
        })
        .unwrap_or_default();
    // Also collect genres from release-group
    if let Some(rg_genres) = obj
        .get("release-group")
        .and_then(|rg| rg.get("genres"))
        .and_then(|g| g.as_array())
    {
        for g in rg_genres {
            if let Some(name) = g.get("name").and_then(|n| n.as_str()) {
                if !genres.contains(&name.to_string()) {
                    genres.push(name.to_string());
                }
            }
        }
    }

    json!({
        "album": album_title,
        "id": mbid,
        "album_artist": album_artist,
        "date": date,
        "year": year,
        "country": country,
        "barcode": barcode,
        "release_type": release_type,
        "genre": genres,
        "label": labels,
        "total_discs": total_discs,
        "total_tracks": total_tracks,
        "discs": discs
    })
}

fn slim_artist_credit(obj: &mut serde_json::Map<String, Value>) {
    if let Some(ac) = obj.get_mut("artist-credit").and_then(|a| a.as_array_mut()) {
        for entry in ac {
            if let Some(eo) = entry.as_object_mut() {
                eo.retain(|k, _| k == "name" || k == "joinphrase");
            }
        }
    }
}
