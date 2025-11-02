use std::collections::HashMap;
use tokio::net::TcpStream;
use tokio::time::{Duration, Instant};
use anyhow::Result;
use tracing::{info, warn};
use crate::message::PeerInfo;

/// Peer discovery manager
pub struct Discovery {
    /// Bootstrap node addresses
    bootstrap_nodes: Vec<String>,
    /// Known peers with last seen time
    known_peers: HashMap<String, PeerMetadata>,
    /// Maximum age before peer is considered stale
    max_peer_age: Duration,
}

#[derive(Debug)]
pub struct DiscoveryStats {
    pub total_known_peers: usize,
    pub active_peers: usize,
     #[allow(dead_code)]
    pub bootstrap_nodes: usize,
}


#[derive(Clone)]
pub struct PeerMetadata {
    pub address: String,
    pub peer_id: String,
    pub public_key: Vec<u8>,
    pub last_seen: Instant,
     #[allow(dead_code)]
    pub connection_attempts: u32,
     #[allow(dead_code)]
    pub last_connection_attempt: Option<Instant>,
}

impl Discovery {
    /// Create a new discovery manager
    pub fn new(bootstrap_nodes: Vec<String>) -> Self {
        Self {
            bootstrap_nodes,
            known_peers: HashMap::new(),
            max_peer_age: Duration::from_secs(3600), // 1 hour
        }
    }

     #[allow(dead_code)]
    /// Get bootstrap nodes
    pub fn bootstrap_nodes(&self) -> &[String] {
        &self.bootstrap_nodes
    }

    /// Add a peer to known peers
    pub fn add_peer(&mut self, peer_info: PeerInfo) {
        let metadata = PeerMetadata {
            address: peer_info.address.clone(),
            peer_id: peer_info.peer_id.clone(),
            public_key: peer_info.public_key.clone(),
            last_seen: Instant::now(),
            connection_attempts: 0,
            last_connection_attempt: None,
        };
        
        self.known_peers.insert(metadata.address.clone(), metadata);
        info!("Added peer to discovery: {} ({})", peer_info.peer_id, peer_info.address);
    }

    /// Update peer's last seen time
    pub fn update_peer(&mut self, address: &str) {
        if let Some(metadata) = self.known_peers.get_mut(address) {
            metadata.last_seen = Instant::now();
        }
    }

     #[allow(dead_code)]
    /// Record connection attempt
    pub fn record_connection_attempt(&mut self, address: &str) {
        if let Some(metadata) = self.known_peers.get_mut(address) {
            metadata.connection_attempts += 1;
            metadata.last_connection_attempt = Some(Instant::now());
        }
    }

     #[allow(dead_code)]
    /// Get all known peer addresses
    pub fn get_known_peers(&self) -> Vec<String> {
        self.known_peers.keys().cloned().collect()
    }

     #[allow(dead_code)]
    /// Get peer info
    pub fn get_peer_info(&self, address: &str) -> Option<&PeerMetadata> {
        self.known_peers.get(address)
    }

     #[allow(dead_code)]
    /// Get peers for connection (excludes recently attempted)
    pub fn get_peers_for_connection(&self, exclude: &[String]) -> Vec<String> {
        let now = Instant::now();
        let exclude_set: std::collections::HashSet<_> = exclude.iter().cloned().collect();
        
        self.known_peers
            .values()
            .filter(|metadata| {
                // Not in exclude list
                !exclude_set.contains(&metadata.address) &&
                // Not too many failed attempts
                metadata.connection_attempts < 5 &&
                // Not attempted too recently (backoff)
                metadata.last_connection_attempt
                    .map(|last| now.duration_since(last) > Duration::from_secs(30))
                    .unwrap_or(true) &&
                // Not too stale
                now.duration_since(metadata.last_seen) < self.max_peer_age
            })
            .map(|metadata| metadata.address.clone())
            .collect()
    }

    /// Clean up stale peers
    pub fn cleanup_stale_peers(&mut self) {
        let now = Instant::now();
        self.known_peers.retain(|_, metadata| {
            let age = now.duration_since(metadata.last_seen);
            if age >= self.max_peer_age {
                warn!("Removing stale peer: {} ({})", metadata.peer_id, metadata.address);
                false
            } else {
                true
            }
        });
    }

     #[allow(dead_code)]
    /// Attempt to connect to a peer
    pub async fn try_connect(&self, address: &str) -> Result<TcpStream> {
        info!("Attempting to connect to peer: {}", address);
        let stream = TcpStream::connect(address).await?;
        info!("Successfully connected to peer: {}", address);
        Ok(stream)
    }

    /// Get discovery statistics
    pub fn stats(&self) -> DiscoveryStats {
        let active_peers = self.known_peers.values()
            .filter(|m| {
                let age = Instant::now().duration_since(m.last_seen);
                age < Duration::from_secs(300) // Active if seen in last 5 minutes
            })
            .count();
        
        DiscoveryStats {
            total_known_peers: self.known_peers.len(),
            active_peers,
            bootstrap_nodes: self.bootstrap_nodes.len(),
        }
    }

    /// Export peer list for sharing
    pub fn export_peer_list(&self) -> Vec<PeerInfo> {
        let now = Instant::now();
        self.known_peers
            .values()
            .filter(|metadata| {
                // Only export recently seen peers
                now.duration_since(metadata.last_seen) < Duration::from_secs(600)
            })
            .map(|metadata| PeerInfo {
                peer_id: metadata.peer_id.clone(),
                address: metadata.address.clone(),
                public_key: metadata.public_key.clone(),
                last_seen: chrono::Utc::now(),
            })
            .collect()
    }

    /// Import peer list from another peer
    pub fn import_peer_list(&mut self, peers: Vec<PeerInfo>) {
        for peer_info in peers {
            // Don't overwrite existing peers with older data
            if !self.known_peers.contains_key(&peer_info.address) {
                self.add_peer(peer_info);
            }
        }
    }
}
