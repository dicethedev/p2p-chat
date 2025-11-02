use tokio::net::TcpStream;
use tokio::sync::mpsc;
use std::collections::HashMap;
use anyhow::Result;
use tracing::{info, error, debug, warn};
use crate::message::Message;
use crate::network::protocol::Protocol;

/// Events that can be sent from peer connections
#[derive(Debug, Clone)]
pub enum PeerEvent {
    /// A message was received from a peer
    MessageReceived {
        from: String,
        message: Message,
    },
    /// A peer connected
    Connected(String),
    /// A peer disconnected
    Disconnected(String),
    /// Request to broadcast a message
    Broadcast(Message),
}

/// Represents a connection to a single peer
pub struct Peer {
    /// Remote peer address
    address: String,
    /// Channel to send events to the application
    event_tx: mpsc::UnboundedSender<PeerEvent>,
    /// Channel to receive messages to send to the peer
    send_rx: mpsc::UnboundedReceiver<Message>,
    /// Protocol handler
    protocol: Protocol,
}

impl Peer {
    /// Create a new peer from a TCP stream
    pub fn new(
        stream: TcpStream,
        event_tx: mpsc::UnboundedSender<PeerEvent>,
    ) -> Result<(Self, mpsc::UnboundedSender<Message>)> {
        let address = stream.peer_addr()?.to_string();
        let protocol = Protocol::new(stream);
        
        // Create a channel for sending messages to this peer
        let (send_tx, send_rx) = mpsc::unbounded_channel();

        let peer = Self {
            address: address.clone(),
            event_tx,
            send_rx,
            protocol,
        };

        info!("New peer connection: {}", address);

        Ok((peer, send_tx))
    }

    /// Run the peer connection loop
    pub async fn run(mut self) {
        // Notify connected
        let _ = self.event_tx.send(PeerEvent::Connected(self.address.clone()));
        
        loop {
            tokio::select! {
                // Handle incoming messages
                result = self.protocol.read_message() => {
                    match result {
                        Ok(message) => {
                            debug!("Received message from {}: {:?}", self.address, message);
                            
                            // Send event to application
                            if let Err(e) = self.event_tx.send(PeerEvent::MessageReceived {
                                from: self.address.clone(),
                                message,
                            }) {
                                error!("Failed to send event to application: {}", e);
                                break;
                            }
                        }
                        Err(e) => {
                            info!("Peer {} disconnected: {}", self.address, e);
                            break;
                        }
                    }
                }

                // Handle outgoing messages
                Some(message) = self.send_rx.recv() => {
                    debug!("Sending message to {}: {:?}", self.address, message);
                    
                    if let Err(e) = self.protocol.write_message(&message).await {
                        error!("Failed to send message to {}: {}", self.address, e);
                        break;
                    }
                }
            }
        }

        info!("Peer connection closed: {}", self.address);
        let _ = self.event_tx.send(PeerEvent::Disconnected(self.address.clone()));
    }

    /// Get the peer's address
    pub fn address(&self) -> &str {
        &self.address
    }
}

/// Manager for multiple peer connections
pub struct PeerManager {
    /// Connected peers
    peers: HashMap<String, mpsc::UnboundedSender<Message>>,
    /// Maximum number of peers
    max_peers: usize,
    /// Event channel to application
    event_tx: mpsc::UnboundedSender<PeerEvent>,
}

impl PeerManager {
    /// Create a new peer manager
    pub fn new(max_peers: usize, event_tx: mpsc::UnboundedSender<PeerEvent>) -> Self {
        Self {
            peers: HashMap::new(),
            max_peers,
            event_tx,
        }
    }

    /// Add a new peer connection
    pub fn add_peer(&mut self, stream: TcpStream) -> Result<()> {
        if self.peers.len() >= self.max_peers {
            anyhow::bail!("Maximum peers reached: {}", self.max_peers);
        }

        let (peer, send_tx) = Peer::new(stream, self.event_tx.clone())?;
        let address = peer.address().to_string();
        
        // Store the sender
        self.peers.insert(address.clone(), send_tx);
        
        // Spawn peer task
        tokio::spawn(async move {
            peer.run().await;
        });

        info!("Added peer: {} (total: {})", address, self.peers.len());
        Ok(())
    }

    /// Remove a peer
    pub fn remove_peer(&mut self, address: &str) {
        if self.peers.remove(address).is_some() {
            info!("Removed peer: {} (total: {})", address, self.peers.len());
        }
    }

    /// Send a message to a specific peer
    pub fn send_to_peer(&self, address: &str, message: Message) -> Result<()> {
        if let Some(sender) = self.peers.get(address) {
            sender.send(message)?;
            Ok(())
        } else {
            anyhow::bail!("Peer not found: {}", address)
        }
    }

    /// Broadcast a message to all peers
    pub fn broadcast(&self, message: Message) {
        for (address, sender) in &self.peers {
            if let Err(e) = sender.send(message.clone()) {
                error!("Failed to broadcast to {}: {}", address, e);
            }
        }
    }

    /// Send a message to specific peers
    pub fn send_to_peers(&self, addresses: &[String], message: Message) {
        for address in addresses {
            if let Some(sender) = self.peers.get(address) {
                if let Err(e) = sender.send(message.clone()) {
                    error!("Failed to send to {}: {}", address, e);
                }
            } else {
                warn!("Peer not found for sending: {}", address);
            }
        }
    }

    /// Get list of connected peer addresses
    pub fn peer_list(&self) -> Vec<String> {
        self.peers.keys().cloned().collect()
    }

    /// Get number of connected peers
    pub fn peer_count(&self) -> usize {
        self.peers.len()
    }

    /// Check if at max capacity
    pub fn is_full(&self) -> bool {
        self.peers.len() >= self.max_peers
    }

    /// Check if a peer is connected
    pub fn has_peer(&self, address: &str) -> bool {
        self.peers.contains_key(address)
    }

    /// Get peer manager statistics
    pub fn stats(&self) -> PeerManagerStats {
        PeerManagerStats {
            connected_peers: self.peers.len(),
            max_peers: self.max_peers,
        }
    }
}

#[derive(Debug)]
pub struct PeerManagerStats {
    pub connected_peers: usize,
    pub max_peers: usize,
}