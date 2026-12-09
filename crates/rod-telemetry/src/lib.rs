use std::fmt;

use tracing::{Event, Subscriber, level_filters::LevelFilter};
use tracing_subscriber::{
    EnvFilter,
    fmt::{FmtContext, FormatEvent, FormatFields, format::Writer},
    registry::LookupSpan,
};

pub fn init(service_name: &str) {
    let filter = EnvFilter::builder()
        .with_default_directive(LevelFilter::INFO.into())
        .from_env_lossy();
    let builder = tracing_subscriber::fmt().with_env_filter(filter);

    if std::env::var("LOG_FORMAT").as_deref() == Ok("json") {
        let inner = tracing_subscriber::fmt::format()
            .json()
            .with_span_list(false);
        builder
            .event_format(WithService::json(service_name, inner))
            .init();
    } else {
        let inner = tracing_subscriber::fmt::format();
        builder
            .event_format(WithService::text(service_name, inner))
            .init();
    }
}

struct WithService<F> {
    prefix: String,
    json: bool,
    inner: F,
}

impl<F> WithService<F> {
    fn json(name: &str, inner: F) -> Self {
        Self {
            prefix: format!("{{\"service\":{name:?},"),
            json: true,
            inner,
        }
    }

    fn text(name: &str, inner: F) -> Self {
        Self {
            prefix: format!("[{name}] "),
            json: false,
            inner,
        }
    }
}

impl<S, N, F> FormatEvent<S, N> for WithService<F>
where
    S: Subscriber + for<'a> LookupSpan<'a>,
    N: for<'a> FormatFields<'a> + 'static,
    F: FormatEvent<S, N>,
{
    fn format_event(
        &self,
        ctx: &FmtContext<'_, S, N>,
        mut writer: Writer<'_>,
        event: &Event<'_>,
    ) -> fmt::Result {
        let mut line = String::new();
        self.inner
            .format_event(ctx, Writer::new(&mut line), event)?;
        match line.strip_prefix('{').filter(|_| self.json) {
            Some(rest) => write!(writer, "{}{rest}", self.prefix),
            None => write!(writer, "{}{line}", self.prefix),
        }
    }
}
