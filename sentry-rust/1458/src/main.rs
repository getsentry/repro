//! A `tracing::error!` captured by `ErrorLayer` with `attach_stacktrace(true)` and no
//! `in_app_include`, set up like Symbolicator. The top in-app frame should be the
//! call site in this crate (`repro_1458::leaf_report`). Since sentry 0.46.0 it is a
//! `tracing_subscriber` frame.

use std::process::ExitCode;
use std::sync::{Arc, Mutex};

use sentry::integrations::tracing::{ErrorLayer, LogLayer, SpanLayer};
use sentry::protocol::Event;
use sentry::{ClientOptions, Envelope, Transport};
use tracing_subscriber::filter::LevelFilter;
use tracing_subscriber::prelude::*;

/// Keeps events in memory after all SDK integrations ran. Sends nothing.
struct CaptureTransport(Mutex<Vec<Event<'static>>>);

impl Transport for CaptureTransport {
    fn send_envelope(&self, envelope: Envelope) {
        if let Some(event) = envelope.event() {
            self.0.lock().unwrap().push(event.clone());
        }
    }
}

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

#[tracing::instrument]
async fn process_job() {
    tokio::task::yield_now().await;
    compute_stage();
}

/// Shortens generic-heavy function names for display.
fn short(name: &str) -> String {
    match name.char_indices().nth(120) {
        Some((i, _)) => format!("{}…", &name[..i]),
        None => name.to_owned(),
    }
}

fn main() -> ExitCode {
    let transport = Arc::new(CaptureTransport(Mutex::new(Vec::new())));
    let factory = transport.clone();
    let mut options = ClientOptions::new().attach_stacktrace(true);
    options.dsn = "https://public@example.com/1".parse().ok();
    options.transport = Some(Arc::new(move |_: &ClientOptions| {
        factory.clone() as Arc<dyn Transport>
    }));
    let _guard = sentry::init(options);

    // Same layers as symbolicator-service/src/logging.rs.
    tracing_subscriber::registry()
        .with(
            SpanLayer::new()
                .with_filter(LevelFilter::INFO)
                .and_then(ErrorLayer::new().with_filter(LevelFilter::ERROR))
                .and_then(LogLayer::new().with_filter(LevelFilter::INFO)),
        )
        .init();

    tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .unwrap()
        .block_on(async { tokio::spawn(process_job()).await.unwrap() });

    sentry::Hub::current().client().unwrap().flush(None);
    let events = transport.0.lock().unwrap();
    let Some(stacktrace) = events
        .first()
        .and_then(|ev| ev.exception.iter().find_map(|exc| exc.stacktrace.as_ref()))
    else {
        println!("no event with an exception stacktrace was captured");
        return ExitCode::from(2);
    };

    // Frames are oldest first; the top frame is the last one.
    let in_app: Vec<_> = stacktrace
        .frames
        .iter()
        .rev()
        .filter(|f| f.in_app == Some(true))
        .take(5)
        .collect();
    println!(
        "newest in-app frames ({} frames total):",
        stacktrace.frames.len()
    );
    for f in &in_app {
        println!("  {}", short(f.function.as_deref().unwrap_or("<unknown>")));
    }

    let top = in_app
        .first()
        .and_then(|f| f.function.as_deref())
        .unwrap_or("<none>");
    if top.starts_with("repro_1458::") {
        println!("OK: top in-app frame is the call site");
        ExitCode::SUCCESS
    } else {
        println!(
            "BUG: top in-app frame is `{}`, expected `repro_1458::leaf_report`",
            short(top)
        );
        ExitCode::FAILURE
    }
}
