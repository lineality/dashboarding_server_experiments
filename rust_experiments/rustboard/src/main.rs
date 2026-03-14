use axum::{Json, Router, response::Html, routing::get};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

// ── Row shape matching CSV ──────────────────────────────
#[derive(Debug, Deserialize, Serialize, Clone)]
struct MetricRow {
    timestamp: String,
    cpu_usage: f64,
    memory_mb: f64,
    requests_per_sec: f64,
    error_rate: f64,
}

// ── Shared app state ────────────────────────────────────
struct AppState {
    metrics: Vec<MetricRow>,
}

// ── Load CSV at startup ─────────────────────────────────
fn load_csv(path: &str) -> Vec<MetricRow> {
    let mut reader = csv::Reader::from_path(path).expect("Could not open CSV file");

    reader
        .deserialize()
        .map(|row| row.expect("Could not parse row"))
        .collect()
}

// ── JSON endpoint ───────────────────────────────────────
async fn data_endpoint(state: axum::extract::State<Arc<AppState>>) -> Json<Vec<MetricRow>> {
    Json(state.metrics.clone())
}

// ── Dashboard HTML ──────────────────────────────────────
async fn dashboard() -> Html<&'static str> {
    Html(
        r#"
<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8">
    <title>CSV Dashboard</title>
    <script src="https://cdn.plot.ly/plotly-2.27.0.min.js"></script>
    <style>
        * { margin: 0; padding: 0; box-sizing: border-box; }
        body { background: #0f172a; color: #e2e8f0; font-family: system-ui; }
        h1 { text-align: center; padding: 1rem; font-size: 1.4rem; }
        .grid { display: grid; grid-template-columns: 1fr 1fr; gap: 12px; padding: 12px; }
        .chart { background: #1e293b; border-radius: 8px; padding: 8px; }
    </style>
</head>
<body>
    <h1>System Metrics Dashboard</h1>
    <div class="grid">
        <div class="chart" id="cpu"></div>
        <div class="chart" id="memory"></div>
        <div class="chart" id="requests"></div>
        <div class="chart" id="errors"></div>
    </div>

    <script>
        const layout = (title) => ({
            title: { text: title, font: { color: '#e2e8f0', size: 14 } },
            paper_bgcolor: '#1e293b',
            plot_bgcolor: '#1e293b',
            font: { color: '#94a3b8' },
            xaxis: { gridcolor: '#334155' },
            yaxis: { gridcolor: '#334155' },
            margin: { t: 40, r: 20, b: 40, l: 50 },
        });

        fetch('/api/data')
            .then(r => r.json())
            .then(rows => {
                const ts = rows.map(r => r.timestamp);

                Plotly.newPlot('cpu', [{
                    x: ts, y: rows.map(r => r.cpu_usage),
                    type: 'scatter', mode: 'lines+markers',
                    line: { color: '#38bdf8' }
                }], layout('CPU Usage (%)'));

                Plotly.newPlot('memory', [{
                    x: ts, y: rows.map(r => r.memory_mb),
                    type: 'bar',
                    marker: { color: '#a78bfa' }
                }], layout('Memory (MB)'));

                Plotly.newPlot('requests', [{
                    x: ts, y: rows.map(r => r.requests_per_sec),
                    type: 'scatter', fill: 'tozeroy',
                    line: { color: '#34d399' }
                }], layout('Requests/sec'));

                Plotly.newPlot('errors', [{
                    x: ts, y: rows.map(r => r.error_rate),
                    type: 'scatter', mode: 'lines+markers',
                    line: { color: '#f87171' }
                }], layout('Error Rate'));
            });
    </script>
</body>
</html>
    "#,
    )
}

// ── Main ────────────────────────────────────────────────
#[tokio::main]
async fn main() {
    let metrics = load_csv("data/metrics.csv");
    println!("Loaded {} rows from CSV", metrics.len());

    let state = Arc::new(AppState { metrics });

    let app = Router::new()
        .route("/", get(dashboard))
        .route("/api/data", get(data_endpoint))
        .with_state(state);

    let addr = "0.0.0.0:3000";
    println!("Dashboard running at http://localhost:3000");

    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
