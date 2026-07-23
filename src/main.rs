use musicbrainz_mcp::MusicBrainzServer;
use rmcp::ServiceExt;
use rmcp::transport::io;
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::from_default_env().add_directive("musicbrainz_mcp=debug".parse()?),
        )
        .with_writer(std::io::stderr)
        .init();

    let server = MusicBrainzServer::new();

    let service = server.serve(io::stdio()).await?;

    service.waiting().await?;

    Ok(())
}
