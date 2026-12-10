//! Sends a `tracing::error!` event to Sentry the way Symbolicator does: a deep async call chain
//! on a multi-threaded tokio runtime (`tokio_metrics` task monitor, `bind_hub`, `timeout`,
//! `.instrument()` spans, a custom measuring future), Symbolicator's JSON tracing subscriber
//! with the sentry layers and an `EnvFilter`, `attach_stacktrace = true`, and Symbolicator's
//! release profile.
//!
//! With debug files uploaded, Sentry symbolicates the event again on the server. Every
//! inline frame that the SDK already resolved is expanded again, so a physical frame with N
//! inlined functions becomes N² frames (getsentry/sentry#46435). The stack then exceeds the
//! 250-frame limit, which keeps the 50 oldest and 200 newest frames. Since sentry 0.46.0 the
//! untrimmed `tracing_subscriber`/`sentry_tracing` frames take up the newest 200, and the
//! `repro_1458` frames are dropped.

use std::future::Future;
use std::pin::Pin;
use std::process::ExitCode;
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll};
use std::time::Duration;

#[cfg(feature = "sentry_0_45")]
use sentry_0_45 as sentry;
#[cfg(feature = "sentry_0_46")]
use sentry_0_46 as sentry;
#[cfg(feature = "sentry_0_49")]
use sentry_0_49 as sentry;

use sentry::{ClientOptions, Hub, SentryFutureExt};
use tracing::Instrument;
use tracing_subscriber::fmt::time::UtcTime;
use tracing_subscriber::prelude::*;
use tracing_subscriber::EnvFilter;

/// The sentry version selected by the Cargo feature.
const SENTRY_VERSION: &str = if cfg!(feature = "sentry_0_49") {
    "0.49.6"
} else if cfg!(feature = "sentry_0_46") {
    "0.46.0"
} else {
    "0.45.0"
};

#[derive(Debug)]
struct NotFound;

impl std::fmt::Display for NotFound {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("not found")
    }
}

impl std::error::Error for NotFound {}

/// Like Symbolicator's `CogsFuture`: a future that wraps another future and measures it.
struct Measured<F>(Pin<Box<F>>);

impl<F: Future> Future for Measured<F> {
    type Output = F::Output;

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<F::Output> {
        let result = self.0.as_mut().poll(cx);
        std::hint::black_box(&result);
        result
    }
}

async fn measure<F: Future>(name: &'static str, f: F) -> F::Output {
    let output = f.await;
    std::hint::black_box(name);
    output
}

async fn fetch_minified_and_sourcemap(url: &str) {
    tokio::task::yield_now().await;
    let lookup = async {
        let fetch = async {
            tracing::error!(
                error = &NotFound as &dyn std::error::Error,
                url,
                "Failed to fetch sourcemap with debug id"
            );
        };
        fetch.await;
    };
    lookup.await;
}

async fn get_module(url: &str) {
    fetch_minified_and_sourcemap(url)
        .instrument(tracing::info_span!("fetch_minified_and_sourcemap"))
        .await;
}

async fn symbolicate_js_frame(url: &str) {
    get_module(url).await;
}

async fn symbolicate_js() {
    let frames = async {
        symbolicate_js_frame("https://example.com/static/app.min.js").await;
    };
    frames
        .instrument(tracing::info_span!("symbolicate_js"))
        .await;
}

async fn symbolicate_js_stacktraces() {
    Measured(Box::pin(symbolicate_js())).await;
}

async fn create_symbolication_request() {
    let symbolication = measure(
        "symbolicate_js",
        tokio::time::timeout(Duration::from_secs(60), symbolicate_js_stacktraces()),
    );
    symbolication.await.unwrap();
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
    // Records the event ID. `last_event_id` does not work here, because the event is
    // captured on a hub that the tracing integration forks.
    let event_id: Arc<Mutex<Option<sentry::types::Uuid>>> = Arc::default();
    let sink = event_id.clone();
    options.before_send = Some(Arc::new(move |event| {
        *sink.lock().unwrap() = Some(event.event_id);
        Some(event)
    }));
    let guard = sentry::init(options);

    // Same as `json_subscriber` in symbolicator-service/src/logging.rs.
    let fmt_layer = tracing_subscriber::fmt::layer()
        .with_timer(UtcTime::rfc_3339())
        .with_target(true)
        .json()
        .flatten_event(true)
        .with_current_span(true)
        .with_span_list(true)
        .with_file(true)
        .with_line_number(true)
        .log_internal_errors(true)
        .with_writer(std::io::stdout);
    tracing_subscriber::registry()
        .with(fmt_layer)
        .with(sentry_layer())
        .with(EnvFilter::new("info"))
        .init();

    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .unwrap();
    let monitor = tokio_metrics::TaskMonitor::new();
    runtime.block_on(async {
        let request = create_symbolication_request().bind_hub(Hub::new_from_top(Hub::current()));
        tokio::spawn(tokio_metrics::TaskMonitor::instrument(&monitor, request))
            .await
            .unwrap()
    });

    let event_id = *event_id.lock().unwrap();
    match event_id {
        Some(id) => eprintln!("sentry {SENTRY_VERSION}: sent event {}", id.simple()),
        None => {
            eprintln!("sentry {SENTRY_VERSION}: no event was captured");
            return ExitCode::FAILURE;
        }
    }

    // Flushes the event to Sentry.
    drop(guard);
    ExitCode::SUCCESS
}

/// Same layers as `sentry_layer` in symbolicator-service/src/logging.rs.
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
