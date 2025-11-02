
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_add_peer() {
        let mut discovery = Discovery::new(vec![]);
        
        let peer_info = PeerInfo {
            peer_id: "peer1".to_string(),
            address: "127.0.0.1:8080".to_string(),
            public_key: vec![1, 2, 3],
            last_seen: chrono::Utc::now(),
        };
        
        discovery.add_peer(peer_info);
        assert_eq!(discovery.get_known_peers().len(), 1);
    }

    #[test]
    fn test_peer_filtering() {
        let mut discovery = Discovery::new(vec![]);
        
        let peer_info = PeerInfo {
            peer_id: "peer1".to_string(),
            address: "127.0.0.1:8080".to_string(),
            public_key: vec![1, 2, 3],
            last_seen: chrono::Utc::now(),
        };
        
        discovery.add_peer(peer_info);
        
        let peers = discovery.get_peers_for_connection(&[]);
        assert_eq!(peers.len(), 1);
        
        let peers = discovery.get_peers_for_connection(&["127.0.0.1:8080".to_string()]);
        assert_eq!(peers.len(), 0);
    }
}