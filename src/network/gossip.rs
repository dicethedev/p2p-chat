use rand::seq::SliceRandom;
use crate::message::Message;
use crate::storage::MessageStore;

/// Gossip protocol for message propagation
pub struct GossipProtocol {
    /// Number of peers to forward each message to
    fanout: usize,
    /// Message store for deduplication
    store: MessageStore,
}

#[derive(Debug)]
pub struct GossipStats {
    pub fanout: usize,
    pub seen_messages: usize,
    pub stored_messages: usize,
}


impl GossipProtocol {
    /// Create a new gossip protocol
    pub fn new(fanout: usize, store: MessageStore) -> Self {
        Self { fanout, store }
    }

    /// Check if we should propagate this message
    /// Returns None if we shouldn't, Some(message) with decremented TTL if we should
    pub fn should_propagate(&mut self, message: &Message) -> Option<Message> {
        // Check deduplication
        if let Some(id) = message.id() {
            if self.store.has_seen(&id) {
                return None;
            }
            self.store.mark_seen(id);
        }

        // Check TTL and decrement
        message.decrement_ttl()
    }

    /// Select random peers for gossip (excluding sender)
    pub fn select_peers(&self, all_peers: &[String], exclude: Option<&str>) -> Vec<String> {
        let mut rng = rand::thread_rng();
        
        let filtered: Vec<_> = all_peers
            .iter()
            .filter(|p| Some(p.as_str()) != exclude)
            .collect();
        
        filtered
            .choose_multiple(&mut rng, self.fanout.min(filtered.len()))
            .map(|s| (*s).clone())
            .collect()
    }

    /// Store a message in history
    pub fn store_message(&mut self, message: &Message) -> anyhow::Result<()> {
        self.store.store_message(message)
    }

    /// Get message history
    pub fn get_history(&self, limit: usize) -> Vec<&crate::storage::StoredMessage> {
        self.store.get_history(limit)
    }

    /// Clean up old seen messages
    pub fn cleanup(&mut self) {
        self.store.cleanup_old();
    }

    /// Get gossip statistics
    pub fn stats(&self) -> GossipStats {
        let store_stats = self.store.stats();
        GossipStats {
            fanout: self.fanout,
            seen_messages: store_stats.seen_count,
            stored_messages: store_stats.history_count,
        }
    }

    /// Get reference to message store
    pub fn message_store(&self) -> &MessageStore {
        &self.store
    }

    /// Get mutable reference to message store
    pub fn message_store_mut(&mut self) -> &mut MessageStore {
        &mut self.store
    }
}