pub fn redact_sensitive(input: &str) -> String { input.replace("sk_live_", "[REDACTED]").replace("AKIA", "[REDACTED]") }
pub fn format_prometheus_gauge(metric: &str, value: f64) -> String { format!("# TYPE {} gauge\n{} {:.6}\n", metric, metric, value) }
