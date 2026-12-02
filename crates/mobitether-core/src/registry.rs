use std::collections::HashMap;
use std::sync::Arc;

use mobitether_domain::{Device, TimelineEvent};
use tokio::sync::{broadcast, RwLock};

/// Thread-safe registry of discovered local & BYOI remote devices plus a unified event bus.
#[derive(Clone)]
pub struct CoreOrchestrator {
    devices: Arc<RwLock<HashMap<String, Device>>>,
    event_tx: broadcast::Sender<TimelineEvent>,
}

impl CoreOrchestrator {
    pub fn new(event_buffer_size: usize) -> Self {
        let (event_tx, _) = broadcast::channel(event_buffer_size.max(64));
        Self {
            devices: Arc::new(RwLock::new(HashMap::new())),
            event_tx,
        }
    }

    pub async fn upsert_device(&self, device: Device) {
        let mut guard = self.devices.write().await;
        guard.insert(device.id.clone(), device);
    }

    pub async fn list_devices(&self) -> Vec<Device> {
        let guard = self.devices.read().await;
        guard.values().cloned().collect()
    }

    pub fn publish_event(&self, event: TimelineEvent) -> usize {
        self.event_tx.send(event).unwrap_or(0)
    }

    pub fn subscribe_events(&self) -> broadcast::Receiver<TimelineEvent> {
        self.event_tx.subscribe()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::capability::evaluate_capability_matrix;
    use mobitether_domain::{DeviceKind, HostOs, Platform, TransportKind};

    #[tokio::test]
    async fn orchestrator_stores_and_lists_devices() {
        let orchestrator = CoreOrchestrator::new(128);
        let device = Device {
            id: "emulator-5554".to_string(),
            name: "Pixel 8 API 35".to_string(),
            platform: Platform::Android,
            kind: DeviceKind::Emulator,
            os_version: Some("15".to_string()),
            transport: TransportKind::LocalVirtual,
            online: true,
            capabilities: evaluate_capability_matrix(
                HostOs::Linux,
                Platform::Android,
                DeviceKind::Emulator,
                false,
                None,
            ),
        };
        orchestrator.upsert_device(device).await;
        let list = orchestrator.list_devices().await;
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].id, "emulator-5554");
    }
}
