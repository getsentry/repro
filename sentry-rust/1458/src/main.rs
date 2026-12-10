//! Sends a `tracing::error!` to Sentry through the sentry `tracing` integration,
//! with `attach_stacktrace = true` and no `in_app_include`, set up like
//! Symbolicator. In Sentry, the issue's culprit and top in-app frame should be the
//! call site in this crate (`repro_1458::leaf_report`). Since sentry 0.46.0 they
//! are a `tracing_subscriber` frame.

use std::process::ExitCode;

#[cfg(feature = "sentry_0_45")]
use sentry_0_45 as sentry;
#[cfg(feature = "sentry_0_46")]
use sentry_0_46 as sentry;
#[cfg(feature = "sentry_0_49")]
use sentry_0_49 as sentry;

use sentry::ClientOptions;
use tracing_subscriber::prelude::*;

/// The sentry version selected by the Cargo feature.
const SENTRY_VERSION: &str = if cfg!(feature = "sentry_0_49") {
    "0.49.6"
} else if cfg!(feature = "sentry_0_46") {
    "0.46.0"
} else {
    "0.45.0"
};

#[derive(Debug)]
struct DownloadError;

impl std::fmt::Display for DownloadError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("failed to download debug file")
    }
}

impl std::error::Error for DownloadError {}

#[inline(never)]
fn leaf_report() {
    let err = DownloadError;
    tracing::error!(
        error = &err as &dyn std::error::Error,
        "symbolication failed"
    );
}

#[inline(never)]
fn compute_stage() {
    leaf_report();
    std::hint::black_box(());
}

/// Returns the ID of the event sent from this task.
#[tracing::instrument]
async fn process_job() -> Option<sentry::types::Uuid> {
    tokio::task::yield_now().await;
    compute_stage();
    sentry::last_event_id()
}

/// Same layers as symbolicator-service/src/logging.rs.
#[cfg(feature = "sentry_0_49")]
fn sentry_layer<S>() -> impl tracing_subscriber::Layer<S>
where
    S: tracing::Subscriber + for<'a> tracing_subscriber::registry::LookupSpan<'a>,
{
    use sentry::integrations::tracing::{ErrorLayer, LogLayer, SpanLayer};
    use tracing_subscriber::filter::LevelFilter;
    use tracing_subscriber::Layer;
    SpanLayer::new()
        .with_filter(LevelFilter::INFO)
        .and_then(ErrorLayer::new().with_filter(LevelFilter::ERROR))
        .and_then(LogLayer::new().with_filter(LevelFilter::INFO))
}

/// `ErrorLayer`, `SpanLayer`, and `LogLayer` do not exist before 0.49.4.
#[cfg(not(feature = "sentry_0_49"))]
fn sentry_layer<S>() -> impl tracing_subscriber::Layer<S>
where
    S: tracing::Subscriber + for<'a> tracing_subscriber::registry::LookupSpan<'a>,
{
    sentry::integrations::tracing::layer()
}

fn main() -> ExitCode {
    let dsn = match std::env::var("SENTRY_DSN") {
        Ok(dsn) if !dsn.is_empty() => dsn,
        _ => {
            eprintln!("set SENTRY_DSN to the DSN of a Sentry project");
            return ExitCode::FAILURE;
        }
    };

    let mut options = ClientOptions::default();
    options.dsn = Some(dsn.parse().expect("invalid SENTRY_DSN"));
    options.release = Some(format!("repro-1458@sentry-{SENTRY_VERSION}").into());
    options.attach_stacktrace = true;
    let guard = sentry::init(options);

    tracing_subscriber::registry().with(sentry_layer()).init();

    let event_id = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .unwrap()
        .block_on(async { tokio::spawn(process_job()).await.unwrap() });

    match event_id {
        Some(id) => println!("sentry {SENTRY_VERSION}: sent event {}", id.simple()),
        None => {
            eprintln!("sentry {SENTRY_VERSION}: no event was captured");
            return ExitCode::FAILURE;
        }
    }

    // Flushes the event to Sentry.
    drop(guard);
    ExitCode::SUCCESS
}
