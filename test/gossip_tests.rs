
#[cfg(test)]
mod tests {
    use super::*;
    use tokio::time::Duration;

    #[test]
    fn test_deduplication() {
        let store = MessageStore::new(Duration::from_secs(300), 100);
        let mut gossip = GossipProtocol::new(3, store);
        
        let msg = Message::chat("Alice".to_string(), "alice-123".to_string(), "Hello".to_string());
        
        // First time should propagate
        let result1 = gossip.should_propagate(&msg);
        assert!(result1.is_some());
        
        // Second time should not propagate (duplicate)
        let result2 = gossip.should_propagate(&msg);
        assert!(result2.is_none());
    }

    #[test]
    fn test_ttl_enforcement() {
        let store = MessageStore::new(Duration::from_secs(300), 100);
        let mut gossip = GossipProtocol::new(3, store);
        
        let mut msg = Message::chat("Alice".to_string(), "alice-123".to_string(), "Hello".to_string());
        
        // Set TTL to 1
        msg = Message::Chat {
            id: msg.id().unwrap(),
            sender: "Alice".to_string(),
            sender_id: "alice-123".to_string(),
            content: "Hello".to_string(),
            timestamp: chrono::Utc::now(),
            ttl: 1,
            signature: None,
        };
        
        // Should propagate with TTL=0
        let msg2 = gossip.should_propagate(&msg).unwrap();
        assert_eq!(msg2.ttl(), Some(0));
        
        // Create new message with same ID but TTL=0
        let msg3 = msg2;
        
        // Should not propagate (TTL expired)
        let result = gossip.should_propagate(&msg3);
        assert!(result.is_none());
    }

    #[test]
    fn test_peer_selection() {
        let store = MessageStore::new(Duration::from_secs(300), 100);
        let gossip = GossipProtocol::new(3, store);
        
        let peers = vec![
            "peer1".to_string(),
            "peer2".to_string(),
            "peer3".to_string(),
            "peer4".to_string(),
            "peer5".to_string(),
        ];
        
        let selected = gossip.select_peers(&peers, Some("peer1"));
        
        // Should select exactly 3 peers
        assert_eq!(selected.len(), 3);
        
        // Should not include excluded peer
        assert!(!selected.contains(&"peer1".to_string()));
        
        // All selected should be from original list
        for peer in &selected {
            assert!(peers.contains(peer));
        }
    }

    #[test]
    fn test_fanout_limit() {
        let store = MessageStore::new(Duration::from_secs(300), 100);
        let gossip = GossipProtocol::new(10, store);
        
        let peers = vec!["peer1".to_string(), "peer2".to_string()];
        let selected = gossip.select_peers(&peers, None);
        
        // Should not exceed available peers
        assert_eq!(selected.len(), 2);
    }
}