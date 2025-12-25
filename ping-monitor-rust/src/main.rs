use chrono::Local;
use eframe::egui;
use std::net::IpAddr;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use surge_ping::{Client, Config, PingIdentifier, PingSequence};

const TARGET_IP: &str = "1.1.1.1";
const PING_INTERVAL: Duration = Duration::from_secs(1);

#[derive(Clone, Debug)]
struct PingResult {
    timestamp: String,
    success: bool,
    latency_ms: Option<f64>,
    error: Option<String>,
}

struct PingMonitorApp {
    ping_results: Arc<Mutex<Vec<PingResult>>>,
    is_running: Arc<Mutex<bool>>,
    status_message: String,
}

impl Default for PingMonitorApp {
    fn default() -> Self {
        Self {
            ping_results: Arc::new(Mutex::new(Vec::new())),
            is_running: Arc::new(Mutex::new(false)),
            status_message: "Click 'Start Monitoring' to begin".to_string(),
        }
    }
}

impl PingMonitorApp {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        // Configure egui style for better appearance
        let mut style = (*cc.egui_ctx.style()).clone();
        style.visuals.window_rounding = egui::Rounding::same(10.0);
        cc.egui_ctx.set_style(style);
        
        Self::default()
    }

    fn start_monitoring(&mut self) {
        let mut is_running = self.is_running.lock().unwrap();
        if *is_running {
            return;
        }
        *is_running = true;
        drop(is_running);

        self.status_message = "Monitoring started...".to_string();

        let ping_results = Arc::clone(&self.ping_results);
        let is_running = Arc::clone(&self.is_running);

        // Spawn async task for pinging
        tokio::spawn(async move {
            let target_ip: IpAddr = TARGET_IP.parse().unwrap();
            let config = Config::default();
            let client = Client::new(&config).unwrap();
            let mut pinger = client.pinger(target_ip, PingIdentifier(123)).await;
            let mut sequence = 0u16;

            loop {
                // Check if still running
                {
                    let running = is_running.lock().unwrap();
                    if !*running {
                        break;
                    }
                }

                let timestamp = Local::now().format("%Y-%m-%d %H:%M:%S").to_string();

                match pinger.ping(PingSequence(sequence), &[]).await {
                    Ok((_, duration)) => {
                        let latency_ms = duration.as_secs_f64() * 1000.0;
                        let result = PingResult {
                            timestamp: timestamp.clone(),
                            success: true,
                            latency_ms: Some(latency_ms),
                            error: None,
                        };

                        let mut results = ping_results.lock().unwrap();
                        results.push(result);
                        // Keep only the last 100 results
                        if results.len() > 100 {
                            results.remove(0);
                        }
                    }
                    Err(e) => {
                        let result = PingResult {
                            timestamp: timestamp.clone(),
                            success: false,
                            latency_ms: None,
                            error: Some(format!("{}", e)),
                        };

                        let mut results = ping_results.lock().unwrap();
                        results.push(result);
                        if results.len() > 100 {
                            results.remove(0);
                        }
                    }
                }

                sequence = sequence.wrapping_add(1);
                tokio::time::sleep(PING_INTERVAL).await;
            }
        });
    }

    fn stop_monitoring(&mut self) {
        let mut is_running = self.is_running.lock().unwrap();
        *is_running = false;
        self.status_message = "Monitoring stopped".to_string();
    }
}

impl eframe::App for PingMonitorApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Request repaint to keep UI updated
        ctx.request_repaint();

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("🌐 Network Connectivity Monitor");
            ui.separator();

            ui.horizontal(|ui| {
                ui.label(format!("Target: {}", TARGET_IP));
                ui.separator();
                
                let is_running = *self.is_running.lock().unwrap();
                if is_running {
                    ui.label("🟢 Status: Running");
                } else {
                    ui.label("🔴 Status: Stopped");
                }
            });

            ui.separator();

            // Control buttons
            ui.horizontal(|ui| {
                if ui.button("▶ Start Monitoring").clicked() {
                    self.start_monitoring();
                }

                if ui.button("⏹ Stop Monitoring").clicked() {
                    self.stop_monitoring();
                }

                if ui.button("🗑 Clear Log").clicked() {
                    let mut results = self.ping_results.lock().unwrap();
                    results.clear();
                    self.status_message = "Log cleared".to_string();
                }
            });

            ui.separator();
            ui.label(&self.status_message);
            ui.separator();

            // Statistics section
            let results = self.ping_results.lock().unwrap();
            let total_pings = results.len();
            let successful_pings = results.iter().filter(|r| r.success).count();
            let failed_pings = total_pings - successful_pings;
            let success_rate = if total_pings > 0 {
                (successful_pings as f64 / total_pings as f64) * 100.0
            } else {
                0.0
            };

            let avg_latency = if successful_pings > 0 {
                let sum: f64 = results
                    .iter()
                    .filter_map(|r| r.latency_ms)
                    .sum();
                sum / successful_pings as f64
            } else {
                0.0
            };

            ui.horizontal(|ui| {
                ui.group(|ui| {
                    ui.vertical(|ui| {
                        ui.label("📊 Statistics");
                        ui.label(format!("Total: {}", total_pings));
                        ui.label(format!("✅ Success: {}", successful_pings));
                        ui.label(format!("❌ Failed: {}", failed_pings));
                        ui.label(format!("📈 Success Rate: {:.1}%", success_rate));
                        if successful_pings > 0 {
                            ui.label(format!("⚡ Avg Latency: {:.2} ms", avg_latency));
                        }
                    });
                });
            });

            ui.separator();
            ui.label("📝 Recent Ping Results:");

            // Results table with scrolling
            egui::ScrollArea::vertical()
                .max_height(300.0)
                .show(ui, |ui| {
                    egui::Grid::new("ping_results_grid")
                        .striped(true)
                        .spacing([10.0, 4.0])
                        .show(ui, |ui| {
                            // Header
                            ui.label("Timestamp");
                            ui.label("Status");
                            ui.label("Latency");
                            ui.end_row();

                            // Show results in reverse order (newest first)
                            for result in results.iter().rev() {
                                ui.label(&result.timestamp);
                                
                                if result.success {
                                    ui.colored_label(egui::Color32::GREEN, "✅ Success");
                                    if let Some(latency) = result.latency_ms {
                                        ui.label(format!("{:.2} ms", latency));
                                    }
                                } else {
                                    ui.colored_label(egui::Color32::RED, "❌ Failed");
                                    if let Some(error) = &result.error {
                                        ui.label(error);
                                    }
                                }
                                
                                ui.end_row();
                            }
                        });
                });
        });
    }
}

#[tokio::main]
async fn main() -> Result<(), eframe::Error> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([800.0, 600.0])
            .with_min_inner_size([600.0, 400.0]),
        ..Default::default()
    };

    eframe::run_native(
        "Network Connectivity Monitor",
        options,
        Box::new(|cc| Ok(Box::new(PingMonitorApp::new(cc)))),
    )
}
