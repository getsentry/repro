//! A Rust service in the middle of a distributed trace: it receives a request with a
//! `sentry-trace` header, and calls another service while handling it. Setup follows the
//! `sentry-opentelemetry` docs; the header handling is the usual OpenTelemetry middleware code.
//!
//! Expected: the outgoing `sentry-trace` header carries the incoming trace ID, so the downstream
//! service joins the same trace.
//! Actual: the outgoing header carries a new trace ID, so the trace breaks after this service.

use std::sync::{Arc, Mutex};

use opentelemetry::global;
use opentelemetry::trace::{SpanKind, TraceContextExt as _, Tracer as _};
use opentelemetry::Context;
use opentelemetry_http::{HeaderExtractor, HeaderInjector};
use opentelemetry_sdk::trace::SdkTracerProvider;
use sentry::integrations::opentelemetry::{SentryPropagator, SentrySpanProcessor};
use sentry::protocol::EnvelopeItem;

/// Keeps envelopes in memory instead of sending them.
#[derive(Default)]
struct Captured(Mutex<Vec<sentry::Envelope>>);

impl sentry::Transport for Captured {
    fn send_envelope(&self, envelope: sentry::Envelope) {
        self.0.lock().unwrap().push(envelope);
    }
}

fn main() {
    let captured = Arc::new(Captured::default());
    let transport = captured.clone();
    let _guard = sentry::init(
        sentry::ClientOptions::new()
            .dsn("https://public@example.com/1")
            .traces_sample_rate(1.0)
            .transport(move |_: &sentry::ClientOptions| {
                transport.clone() as Arc<dyn sentry::Transport>
            }),
    );
    global::set_text_map_propagator(SentryPropagator::new());
    let provider = SdkTracerProvider::builder()
        .with_span_processor(SentrySpanProcessor::new())
        .build();
    global::set_tracer_provider(provider.clone());

    // The request this service receives from an upstream service.
    let incoming_trace_id = "4bf92f3577b34da6a3ce929d0e0e4736";
    let mut incoming = http::HeaderMap::new();
    incoming.insert(
        "sentry-trace",
        format!("{incoming_trace_id}-00f067aa0ba902b7-1")
            .parse()
            .unwrap(),
    );

    // Server middleware: continue the incoming trace.
    let parent = global::get_text_map_propagator(|p| p.extract(&HeaderExtractor(&incoming)));
    let tracer = global::tracer("service");
    let server_span = tracer
        .span_builder("GET /checkout")
        .with_kind(SpanKind::Server)
        .start_with_context(&tracer, &parent);
    let server_cx = parent.with_span(server_span);

    // Handler: call the next service, propagating the trace on the outgoing request.
    let mut outgoing = http::HeaderMap::new();
    {
        let _server = server_cx.clone().attach();
        let client_span = tracer
            .span_builder("GET http://inventory/items")
            .with_kind(SpanKind::Client)
            .start(&tracer);
        let client_cx = Context::current_with_span(client_span);
        global::get_text_map_propagator(|p| {
            p.inject_context(&client_cx, &mut HeaderInjector(&mut outgoing))
        });
        client_cx.span().end();
    }
    server_cx.span().end();

    let transaction_trace_id = captured
        .0
        .lock()
        .unwrap()
        .iter()
        .flat_map(|envelope| envelope.items())
        .find_map(|item| match item {
            EnvelopeItem::Transaction(t) => match t.contexts.get("trace") {
                Some(sentry::protocol::Context::Trace(trace)) => Some(trace.trace_id.to_string()),
                _ => None,
            },
            _ => None,
        })
        .expect("no transaction was captured");
    let outgoing_header = outgoing["sentry-trace"].to_str().unwrap().to_owned();
    let outgoing_trace_id = outgoing_header.split('-').next().unwrap();

    println!("incoming sentry-trace trace ID: {incoming_trace_id}");
    println!("Sentry transaction trace ID:    {transaction_trace_id}");
    println!("outgoing sentry-trace header:   {outgoing_header}");

    if outgoing_trace_id != incoming_trace_id {
        println!(
            "BUG: the outgoing header starts a new trace instead of continuing {incoming_trace_id}"
        );
        std::process::exit(1);
    }
    println!("OK: the outgoing header continues the incoming trace");
}
