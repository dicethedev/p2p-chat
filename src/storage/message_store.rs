use uuid::Uuid;
use std::collections::{HashMap, VecDeque};
use tokio::time::{Instant, Duration};
use serde::{Deserialize, Serialize};
use anyhow::Result;
use crate::message::Message;

/// Message store for deduplication and history
pub struct MessageStore {
    /// Messages we've seen (for deduplication)
    seen: HashMap<Uuid, Instant>,
    /// Message history
    history: VecDeque<StoredMessage>,
    /// Max age for seen messages
    max_age: Duration,
    /// Max history size
    max_history: usize,
    /// Persistent storage
    db: Option<sled::Db>,
}

 #[allow(dead_code)]
#[derive(Debug)]
pub struct MessageStoreStats {
    pub seen_count: usize,
    pub history_count: usize,
    
    pub has_persistence: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StoredMessage {
    pub id: Uuid,
    pub sender: String,
    pub content: String,
    pub timestamp: chrono::DateTime<chrono::Utc>,
}

impl MessageStore {
    /// Create a new message store
    pub fn new(max_age: Duration, max_history: usize) -> Self {
        Self {
            seen: HashMap::new(),
            history: VecDeque::new(),
            max_age,
            max_history,
            db: None,
        }
    }

    /// Create a message store with persistence
    pub fn with_persistence(max_age: Duration, max_history: usize, db_path: &str) -> Result<Self> {
        let db = sled::open(db_path)?;
        let mut store = Self {
            seen: HashMap::new(),
            history: VecDeque::new(),
            max_age,
            max_history,
            db: Some(db),
        };
        
        // Load history from disk
        store.load_history()?;
        
        Ok(store)
    }

    /// Check if we've seen this message
    pub fn has_seen(&self, id: &Uuid) -> bool {
        self.seen.contains_key(id)
    }

    /// Mark a message as seen
    pub fn mark_seen(&mut self, id: Uuid) {
        self.seen.insert(id, Instant::now());
    }

    /// Store a message in history
    pub fn store_message(&mut self, message: &Message) -> Result<()> {
        if let Message::Chat { id, sender, content, timestamp, .. } = message {
            let stored = StoredMessage {
                id: *id,
                sender: sender.clone(),
                content: content.clone(),
                timestamp: *timestamp,
            };
            
            // Add to memory
            self.history.push_back(stored.clone());
            
            // Trim if too large
            if self.history.len() > self.max_history {
                self.history.pop_front();
            }
            
            // Persist to disk if enabled
            if let Some(db) = &self.db {
                let key = id.as_bytes();
                let value = serde_json::to_vec(&stored)?;
                db.insert(key, value)?;
                db.flush()?;
            }
        }
        
        Ok(())
    }

    /// Get recent message history
    pub fn get_history(&self, limit: usize) -> Vec<&StoredMessage> {
        self.history.iter().rev().take(limit).collect()
    }

     #[allow(dead_code)]
    /// Get all messages
    pub fn get_all_messages(&self) -> Vec<&StoredMessage> {
        self.history.iter().collect()
    }

    /// Clean up old messages from seen cache
    pub fn cleanup_old(&mut self) {
        let now = Instant::now();
        self.seen.retain(|_, timestamp| {
            now.duration_since(*timestamp) < self.max_age
        });
    }

    /// Load history from persistent storage
    fn load_history(&mut self) -> Result<()> {
        if let Some(db) = &self.db {
            for item in db.iter() {
                let (_, value) = item?;
                if let Ok(stored) = serde_json::from_slice::<StoredMessage>(&value) {
                    self.history.push_back(stored);
                }
            }
            
            // Sort by timestamp
            let mut messages: Vec<_> = self.history.drain(..).collect();
            messages.sort_by_key(|m| m.timestamp);
            self.history.extend(messages);
            
            // Trim to max size
            while self.history.len() > self.max_history {
                self.history.pop_front();
            }
        }
        
        Ok(())
    }

     #[allow(dead_code)]
    /// Clear all history
    pub fn clear_history(&mut self) -> Result<()> {
        self.history.clear();
        
        if let Some(db) = &self.db {
            db.clear()?;
            db.flush()?;
        }
        
        Ok(())
    }

    /// Get statistics
    pub fn stats(&self) -> MessageStoreStats {
        MessageStoreStats {
            seen_count: self.seen.len(),
            history_count: self.history.len(),
            has_persistence: self.db.is_some(),
        }
    }
}
