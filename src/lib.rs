pub mod error;
pub mod tools;

use rmcp::model::{
    CallToolRequestParams, CallToolResult, ContentBlock, ErrorData, Implementation,
    ServerCapabilities, ServerInfo,
};
use rmcp::service::RequestContext;
use rmcp::{RoleServer, ServerHandler};
use serde_json::{Map, Value, json};

use crate::tools::client::MusicBrainzClient;

/// Main MCP server
#[derive(Debug)]
pub struct MusicBrainzServer {
    client: MusicBrainzClient,
}

impl MusicBrainzServer {
    pub fn new() -> Self {
        Self {
            client: MusicBrainzClient::new(),
        }
    }
}

impl ServerHandler for MusicBrainzServer {
    async fn list_tools(
        &self,
        _request: Option<rmcp::model::PaginatedRequestParams>,
        _context: RequestContext<RoleServer>,
    ) -> Result<rmcp::model::ListToolsResult, ErrorData> {
        Ok(rmcp::model::ListToolsResult {
            tools: tools::tool_defs::all_tools(),
            meta: None,
            next_cursor: None,
        })
    }

    async fn call_tool(
        &self,
        request: CallToolRequestParams,
        _context: RequestContext<RoleServer>,
    ) -> Result<CallToolResult, ErrorData> {
        let args = request.arguments.unwrap_or_default();
        match request.name.as_ref() {
            "musicbrainz_lookup" => self.handle_lookup(&args).await,
            "musicbrainz_search" => self.handle_search(&args).await,
            "musicbrainz_browse" => self.handle_browse(&args).await,
            "musicbrainz_cover_art" => self.handle_cover_art(&args).await,
            "musicbrainz_resolve" => self.handle_resolve(&args).await,
            "musicbrainz_healthcheck" => Ok(self.handle_healthcheck(&args).await),
            other => Err(ErrorData::internal_error(
                format!("Unknown tool: {other}"),
                None,
            )),
        }
    }

    fn get_info(&self) -> ServerInfo {
        ServerInfo::new(ServerCapabilities::builder().enable_tools().build())
            .with_server_info(Implementation::new(
                env!("CARGO_CRATE_NAME"),
                env!("CARGO_PKG_VERSION"),
            ))
    }
}

impl MusicBrainzServer {
    async fn handle_lookup(
        &self,
        args: &Map<String, Value>,
    ) -> Result<CallToolResult, ErrorData> {
        let entity = get_str(args, "entity")?;
        let mbid = get_str(args, "mbid")?;
        validate_mbid(mbid)?;
        let inc = get_inc(args);

        let result = self
            .client
            .lookup(entity, mbid, &inc)
            .await
            .map_err(|e| ErrorData::internal_error(e.to_string(), None))?;
        Ok(CallToolResult::success(vec![ContentBlock::text(
            serde_json::to_string_pretty(&result).unwrap_or_default(),
        )]))
    }

    async fn handle_search(
        &self,
        args: &Map<String, Value>,
    ) -> Result<CallToolResult, ErrorData> {
        let entity = get_str(args, "entity")?;
        let query = get_str(args, "query")?;
        let limit = args.get("limit").and_then(|v| v.as_u64()).unwrap_or(25) as u8;
        let offset = args.get("offset").and_then(|v| v.as_u64()).unwrap_or(0) as u16;

        let result = self
            .client
            .search(entity, query, limit, offset)
            .await
            .map_err(|e| ErrorData::internal_error(e.to_string(), None))?;
        Ok(CallToolResult::success(vec![ContentBlock::text(
            serde_json::to_string_pretty(&result).unwrap_or_default(),
        )]))
    }

    async fn handle_browse(
        &self,
        args: &Map<String, Value>,
    ) -> Result<CallToolResult, ErrorData> {
        let entity = get_str(args, "entity")?;
        let linked_by = get_str(args, "linkedBy")?;
        let mbid = get_str(args, "mbid")?;
        validate_mbid(mbid)?;
        let inc = get_inc(args);
        let limit = args.get("limit").and_then(|v| v.as_u64()).map(|v| v as u8);
        let offset = args.get("offset").and_then(|v| v.as_u64()).map(|v| v as u16);

        let result = self
            .client
            .browse(entity, linked_by, mbid, &inc, limit, offset)
            .await
            .map_err(|e| ErrorData::internal_error(e.to_string(), None))?;
        Ok(CallToolResult::success(vec![ContentBlock::text(
            serde_json::to_string_pretty(&result).unwrap_or_default(),
        )]))
    }

    async fn handle_cover_art(
        &self,
        args: &Map<String, Value>,
    ) -> Result<CallToolResult, ErrorData> {
        let entity = get_str(args, "entity")?;
        let mbid = get_str(args, "mbid")?;
        validate_mbid(mbid)?;

        let result = self
            .client
            .fetch_cover_art(entity, mbid)
            .await
            .map_err(|e| ErrorData::internal_error(e.to_string(), None))?;
        Ok(CallToolResult::success(vec![ContentBlock::text(
            serde_json::to_string_pretty(&result).unwrap_or_default(),
        )]))
    }

    async fn handle_resolve(
        &self,
        args: &Map<String, Value>,
    ) -> Result<CallToolResult, ErrorData> {
        let url = get_str(args, "url")?;
        let (entity, mbid) = tools::resolve::parse_musicbrainz_url(url).ok_or_else(|| {
            ErrorData::invalid_params(
                format!("Cannot parse MusicBrainz URL: {url}"),
                None,
            )
        })?;
        let inc = get_inc(args);

        let data = self
            .client
            .lookup(&entity, &mbid, &inc)
            .await
            .map_err(|e| ErrorData::internal_error(e.to_string(), None))?;

        let result = json!({ "entity": entity, "mbid": mbid, "data": data });
        Ok(CallToolResult::success(vec![ContentBlock::text(
            serde_json::to_string_pretty(&result).unwrap_or_default(),
        )]))
    }

    async fn handle_healthcheck(&self, _args: &Map<String, Value>) -> CallToolResult {
        const VARIOUS_ARTISTS: &str = "89ad4ac3-39f7-470e-963a-56509c546377";
        match self.client.lookup("artist", VARIOUS_ARTISTS, &[]).await {
            Ok(_) => {
                let result = json!({"ok": true, "reachable": true, "oauth_configured": false, "hint": "MusicBrainz reachable — all read tools available."});
                CallToolResult::success(vec![ContentBlock::text(
                    serde_json::to_string_pretty(&result).unwrap_or_default(),
                )])
            }
            Err(e) => {
                let result = json!({"ok": false, "reachable": false, "oauth_configured": false, "error": e.to_string(), "hint": "MusicBrainz unreachable."});
                CallToolResult::success(vec![ContentBlock::text(
                    serde_json::to_string_pretty(&result).unwrap_or_default(),
                )])
            }
        }
    }
}

fn get_str<'a>(map: &'a Map<String, Value>, key: &str) -> Result<&'a str, ErrorData> {
    map.get(key)
        .and_then(|v| v.as_str())
        .ok_or_else(|| ErrorData::invalid_params(format!("missing '{key}'"), None))
}

fn get_inc(map: &Map<String, Value>) -> Vec<String> {
    map.get("inc")
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|v| v.as_str())
                .map(String::from)
                .collect()
        })
        .unwrap_or_default()
}

fn validate_mbid(s: &str) -> Result<(), ErrorData> {
    let uuid_re = regex::Regex::new(
        r"^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$",
    )
    .unwrap();
    if uuid_re.is_match(s) {
        Ok(())
    } else {
        Err(ErrorData::invalid_params(
            format!("invalid MBID: {s}"),
            None,
        ))
    }
}