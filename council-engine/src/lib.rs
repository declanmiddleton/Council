pub mod ipc;

pub use council_core::*;
pub use ipc::*;

use anyhow::Result;
use std::sync::Arc;
use tokio::sync::mpsc;

/// Engine wrapper that provides IPC-safe communication
pub struct EngineHandle {
    engine: Arc<CouncilEngine>,
    event_rx: mpsc::UnboundedReceiver<EventEnvelope>,
}

impl EngineHandle {
    pub fn new(engine: CouncilEngine) -> (Self, mpsc::UnboundedSender<EventEnvelope>) {
        let (event_tx, event_rx) = mpsc::unbounded_channel();
        
        let engine = Arc::new(engine);
        
        // Subscribe to engine events
        let event_tx_clone = event_tx.clone();
        let subscriber = Arc::new(ChannelEventSubscriber { tx: event_tx_clone });
        engine.event_bus().subscribe(subscriber);
        
        (
            Self {
                engine,
                event_rx,
            },
            event_tx,
        )
    }
    
    pub fn engine(&self) -> Arc<CouncilEngine> {
        self.engine.clone()
    }
    
    pub async fn recv_event(&mut self) -> Option<EventEnvelope> {
        self.event_rx.recv().await
    }
    
    pub fn try_recv_event(&mut self) -> Option<EventEnvelope> {
        self.event_rx.try_recv().ok()
    }
}

struct ChannelEventSubscriber {
    tx: mpsc::UnboundedSender<EventEnvelope>,
}

#[async_trait::async_trait]
impl EventSubscriber for ChannelEventSubscriber {
    async fn on_event(&self, event: &EventEnvelope) {
        let _ = self.tx.send(event.clone());
    }
}
