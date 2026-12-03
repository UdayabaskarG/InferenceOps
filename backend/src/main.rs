use clap::Parser;
use inferenceops::api;
use inferenceops::db::Database;
use inferenceops::state::AppState;
use std::net::SocketAddr;
use std::path::PathBuf;
use tracing_subscriber::EnvFilter;

#[derive(Parser, Debug)]
#[command(name = "inferenceops", about = "InferenceOps API server")]
struct Args {
    /// Listen address
    #[arg(long, env = "INFERENCEOPS_BIND", default_value = "0.0.0.0:8080")]
    bind: SocketAddr,

    /// SQLite database path
    #[arg(long, env = "INFERENCEOPS_DB", default_value = "data/inferenceops.db")]
    db: PathBuf,

    /// Enable demo/mock collectors (default true)
    #[arg(long, env = "INFERENCEOPS_DEMO", default_value_t = true)]
    demo: bool,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();

    let args = Args::parse();
    tracing::info!(?args.bind, demo = args.demo, db = %args.db.display(), "starting InferenceOps");

    let db = Database::open(&args.db)?;
    let state = AppState::bootstrap(db, args.demo)?;
    let app = api::router(state);

    let listener = tokio::net::TcpListener::bind(args.bind).await?;
    tracing::info!("listening on http://{}", args.bind);
    axum::serve(listener, app).await?;
    Ok(())
}
