use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// All message types in our P2P protocol
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Message {
    /// A chat message from a user
    Chat {
        id: Uuid,
        sender: String,
        sender_id: String,
        content: String,
        timestamp: DateTime<Utc>,
        ttl: u8,
        signature: Option<Vec<u8>>,
    },
    /// Ping to check if peer is alive
    Ping { timestamp: DateTime<Utc> },
    /// Response to a ping
    Pong { timestamp: DateTime<Utc> },
    /// New peer joining the network
    Join {
        peer_id: String,
        listen_addr: String,
        public_key: Vec<u8>,
        timestamp: DateTime<Utc>,
    },
    /// Peer leaving the network
    Leave {
        peer_id: String,
        timestamp: DateTime<Utc>,
    },
    /// Request list of known peers
    PeerRequest,
    /// Response with peer list
    PeerResponse { peers: Vec<PeerInfo> },
    /// Announce yourself to the network
    Announce {
        peer_id: String,
        listen_addr: String,
        public_key: Vec<u8>,
        timestamp: DateTime<Utc>,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PeerInfo {
    pub peer_id: String,
    pub address: String,
    pub public_key: Vec<u8>,
    pub last_seen: DateTime<Utc>,
}

impl Message {
    /// Create a new chat message
    pub fn chat(sender: String, sender_id: String, content: String) -> Self {
        Message::Chat {
            id: Uuid::new_v4(),
            sender,
            sender_id,
            content,
            timestamp: Utc::now(),
            ttl: 5,
            signature: None,
        }
    }

     #[allow(dead_code)]
    /// Create a ping message
    pub fn ping() -> Self {
        Message::Ping {
            timestamp: Utc::now(),
        }
    }

    /// Create a pong message
    pub fn pong() -> Self {
        Message::Pong {
            timestamp: Utc::now(),
        }
    }

     #[allow(dead_code)]
    /// Create a join message
    pub fn join(peer_id: String, listen_addr: String, public_key: Vec<u8>) -> Self {
        Message::Join {
            peer_id,
            listen_addr,
            public_key,
            timestamp: Utc::now(),
        }
    }

     #[allow(dead_code)]
    /// Create a leave message
    pub fn leave(peer_id: String) -> Self {
        Message::Leave {
            peer_id,
            timestamp: Utc::now(),
        }
    }


     #[allow(dead_code)]
    /// Create an announce message
    pub fn announce(peer_id: String, listen_addr: String, public_key: Vec<u8>) -> Self {
        Message::Announce {
            peer_id,
            listen_addr,
            public_key,
            timestamp: Utc::now(),
        }
    }

    /// Get message ID if it has one
    pub fn id(&self) -> Option<Uuid> {
        match self {
            Message::Chat { id, .. } => Some(*id),
            _ => None,
        }
    }

     #[allow(dead_code)]
    /// Get TTL if message has one
    pub fn ttl(&self) -> Option<u8> {
        match self {
            Message::Chat { ttl, .. } => Some(*ttl),
            _ => None,
        }
    }

    /// Decrement TTL (returns new message with decremented TTL)
    pub fn decrement_ttl(&self) -> Option<Self> {
        match self {
            Message::Chat {
                id,
                sender,
                sender_id,
                content,
                timestamp,
                ttl,
                signature,
            } => {
                if *ttl > 0 {
                    Some(Message::Chat {
                        id: *id,
                        sender: sender.clone(),
                        sender_id: sender_id.clone(),
                        content: content.clone(),
                        timestamp: *timestamp,
                        ttl: ttl - 1,
                        signature: signature.clone(),
                    })
                } else {
                    None
                }
            }
            _ => Some(self.clone()),
        }
    }

    /// Sign a message (for chat messages)
    pub fn sign(&mut self, signature: Vec<u8>) {
        if let Message::Chat { signature: sig, .. } = self {
            *sig = Some(signature);
        }
    }

     #[allow(dead_code)]
    /// Get signature if present
    pub fn signature(&self) -> Option<&[u8]> {
        match self {
            Message::Chat { signature, .. } => signature.as_deref(),
            _ => None,
        }
    }

    /// Get signing payload (message without signature)
    pub fn signing_payload(&self) -> Vec<u8> {
        match self {
            Message::Chat {
                id,
                sender,
                sender_id,
                content,
                timestamp,
                ttl,
                ..
            } => {
                let mut payload = Vec::new();
                payload.extend_from_slice(id.as_bytes());
                payload.extend_from_slice(sender.as_bytes());
                payload.extend_from_slice(sender_id.as_bytes());
                payload.extend_from_slice(content.as_bytes());
                payload.extend_from_slice(&timestamp.timestamp().to_le_bytes());
                payload.push(*ttl);
                payload
            }
            _ => Vec::new(),
        }
    }

    /// Serialize message to bytes
      pub fn to_bytes(&self) -> anyhow::Result<Vec<u8>> {
        bincode::serialize(self)
            .map_err(|e| anyhow::anyhow!("Serialization error: {}", e))
    }

    pub fn from_bytes(bytes: &[u8]) -> anyhow::Result<Self> {
        bincode::deserialize(bytes)
            .map_err(|e| anyhow::anyhow!("Deserialization error: {}", e))
    }
}
