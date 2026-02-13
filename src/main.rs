use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tokio::sync::Mutex;
use tracing::{info, error};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VehicleState {
    pub vehicle_id: String,
    pub speed: f64,
    pub fuel_level: f64,
    pub engine_temp: f64,
    pub odometer: f64,
    pub status: VehicleStatus,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum VehicleStatus {
    Idle,
    Running,
    Maintenance,
    Error,
}

impl Default for VehicleState {
    fn default() -> Self {
        Self {
            vehicle_id: String::new(),
            speed: 0.0,
            fuel_level: 100.0,
            engine_temp: 90.0,
            odometer: 0.0,
            status: VehicleStatus::Idle,
        }
    }
}

pub struct DigitalTwin {
    state: VehicleState,
}

impl DigitalTwin {
    pub fn new(vehicle_id: String) -> Self {
        Self {
            state: VehicleState {
                vehicle_id,
                ..Default::default()
            },
        }
    }

    pub fn get_state(&self) -> &VehicleState {
        &self.state
    }

    pub async fn update_state(&mut self, new_state: VehicleState) {
        info!("Updating state for vehicle {}", new_state.vehicle_id);
        self.state = new_state;
    }

    pub async fn simulate_telemetry(&mut self) {
        if self.state.status == VehicleStatus::Running {
            self.state.speed = (self.state.speed + (rand::random::<f64>() - 0.5) * 5.0).clamp(0.0, 120.0);
            self.state.fuel_level = (self.state.fuel_level - 0.01).clamp(0.0, 100.0);
            self.state.engine_temp = (self.state.engine_temp + (rand::random::<f64>() - 0.5) * 2.0).clamp(60.0, 120.0);
            self.state.odometer += self.state.speed / 3600.0;
        }
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt()
        .with_env_filter("info")
        .init();

    let vehicle_id = std::env::var("VEHICLE_ID").unwrap_or_else(|_| "vehicle-001".to_string());
    info!("Starting digital twin for vehicle: {}", vehicle_id);

    let twin = Arc::new(Mutex::new(DigitalTwin::new(vehicle_id.clone())));

    let twin_clone = Arc::clone(&twin);
    tokio::spawn(async move {
        let mut interval = tokio::time::interval(tokio::time::Duration::from_secs(1));
        loop {
            interval.tick().await;
            let mut twin = twin_clone.lock().await;
            if let Err(e) = twin.simulate_telemetry().await {
                error!("Error simulating telemetry: {}", e);
            }
        }
    });

    info!("Digital twin {} running. Press Ctrl+C to stop.", vehicle_id);

    tokio::signal::ctrl_c().await?;

    info!("Shutting down digital twin for vehicle: {}", vehicle_id);
    Ok(())
}
