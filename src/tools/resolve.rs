use regex::Regex;

/// Parse a musicbrainz.org URL into (entity_type, mbid).
pub fn parse_musicbrainz_url(input: &str) -> Option<(String, String)> {
    let re = Regex::new(
        r"(?:^|/)(area|artist|event|genre|instrument|label|place|recording|release|release-group|series|work|url)/([0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12})"
    ).unwrap();
    let caps = re.captures(input.trim())?;
    Some((caps[1].to_lowercase(), caps[2].to_lowercase()))
}

// delete old stale files — they're replaced by client.rs
