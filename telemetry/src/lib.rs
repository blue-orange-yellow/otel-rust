use opentelemetry::{global, trace::TracerProvider};
use opentelemetry_otlp::{SpanExporter, WithExportConfig};
use opentelemetry_sdk::{Resource, propagation::TraceContextPropagator, trace::SdkTracerProvider};
use tracing_opentelemetry::OpenTelemetryLayer;
use tracing_subscriber::{EnvFilter, fmt, layer::SubscriberExt, util::SubscriberInitExt};

pub fn init_otlp(service_name: String) -> SdkTracerProvider {
    let service_name_resource = Resource::builder().with_service_name(service_name).build();
    let span_exporter = SpanExporter::builder()
        .with_tonic()
        .with_endpoint("http://localhost:4317")
        .build()
        .unwrap();
    let trace_provider = SdkTracerProvider::builder()
        .with_resource(service_name_resource)
        .with_batch_exporter(span_exporter)
        .build();

    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("debug")).add_directive("h2=off".parse().unwrap());

    tracing_subscriber::registry()
        .with(fmt::layer())
        .with(filter)
        .with(OpenTelemetryLayer::new(trace_provider.tracer("otlp-layer")))
        .init();

    global::set_text_map_propagator(TraceContextPropagator::new());
    global::set_tracer_provider(trace_provider.clone());

    trace_provider
}
