use rmcp::model::Tool;
use std::borrow::Cow;
use std::sync::Arc;

macro_rules! schema {
    ($($tt:tt)*) => {
        Arc::new(serde_json::json!($($tt)*).as_object().unwrap().clone())
    };
}

fn ann(read_only: bool) -> rmcp::model::ToolAnnotations {
    rmcp::model::ToolAnnotations::new()
        .read_only(read_only)
        .destructive(false)
        .idempotent(true)
        .open_world(true)
}

pub fn lookup_tool() -> Tool {
    Tool::new_with_raw(
        "musicbrainz_lookup",
        Some(Cow::Borrowed(
            "Fetch a MusicBrainz entity by MBID. Use `inc` for sub-entities. Read-only.",
        )),
        schema!({
            "type": "object",
            "properties": {
                "entity": { "type": "string", "enum": ["area","artist","event","genre","instrument","label","place","recording","release","release-group","series","work","url"] },
                "mbid": { "type": "string", "pattern": "^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$" },
                "inc": { "type": "array", "items": { "type": "string" } }
            },
            "required": ["entity", "mbid"]
        }),
    )
    .with_title("Lookup MusicBrainz")
    .with_annotations(ann(true))
}

pub fn search_tool() -> Tool {
    Tool::new_with_raw(
        "musicbrainz_search",
        Some(Cow::Borrowed(
            "Search a MusicBrainz entity type with a Lucene query. Read-only.",
        )),
        schema!({
            "type": "object",
            "properties": {
                "entity": { "type": "string", "enum": ["area","artist","event","genre","instrument","label","place","recording","release","release-group","series","work"] },
                "query": { "type": "string", "minLength": 1 },
                "limit": { "type": "integer", "minimum": 1, "maximum": 100 },
                "offset": { "type": "integer", "minimum": 0 }
            },
            "required": ["entity", "query"]
        }),
    )
    .with_title("Search MusicBrainz")
    .with_annotations(ann(true))
}

pub fn browse_tool() -> Tool {
    Tool::new_with_raw(
        "musicbrainz_browse",
        Some(Cow::Borrowed(
            "List all entities of one type linked to another entity. Read-only.",
        )),
        schema!({
            "type": "object",
            "properties": {
                "entity": { "type": "string", "enum": ["area","artist","event","genre","instrument","label","place","recording","release","release-group","series","work","url"] },
                "linkedBy": { "type": "string", "enum": ["area","artist","collection","event","label","place","recording","release","release-group","series","track","track_artist","work"] },
                "mbid": { "type": "string", "pattern": "^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$" },
                "inc": { "type": "array", "items": { "type": "string" } },
                "limit": { "type": "integer", "minimum": 1, "maximum": 100 },
                "offset": { "type": "integer", "minimum": 0 }
            },
            "required": ["entity", "linkedBy", "mbid"]
        }),
    )
    .with_title("Browse MusicBrainz")
    .with_annotations(ann(true))
}

pub fn cover_art_tool() -> Tool {
    Tool::new_with_raw(
        "musicbrainz_cover_art",
        Some(Cow::Borrowed(
            "Fetch cover art metadata for a release/release-group. Read-only.",
        )),
        schema!({
            "type": "object",
            "properties": {
                "entity": { "type": "string", "enum": ["release", "release-group"] },
                "mbid": { "type": "string", "pattern": "^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$" }
            },
            "required": ["entity", "mbid"]
        }),
    )
    .with_title("Cover Art")
    .with_annotations(ann(true))
}

pub fn resolve_tool() -> Tool {
    Tool::new_with_raw(
        "musicbrainz_resolve",
        Some(Cow::Borrowed(
            "Turn a musicbrainz.org URL into an entity lookup. Read-only.",
        )),
        schema!({
            "type": "object",
            "properties": {
                "url": { "type": "string", "minLength": 1 },
                "inc": { "type": "array", "items": { "type": "string" } }
            },
            "required": ["url"]
        }),
    )
    .with_title("Resolve URL")
    .with_annotations(ann(true))
}

pub fn healthcheck_tool() -> Tool {
    Tool::new_with_raw(
        "musicbrainz_healthcheck",
        Some(Cow::Borrowed(
            "Confirm MusicBrainz API is reachable. Read-only.",
        )),
        schema!({ "type": "object", "properties": {} }),
    )
    .with_title("Health Check")
    .with_annotations(ann(true))
}

pub fn all_tools() -> Vec<Tool> {
    vec![
        lookup_tool(),
        search_tool(),
        browse_tool(),
        cover_art_tool(),
        resolve_tool(),
        healthcheck_tool(),
    ]
}
