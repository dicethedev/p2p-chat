#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_message_serialization() {
        let msg = Message::chat("Blessing".to_string(), "blessing-123".to_string(), "Hello!".to_string());
        let bytes = msg.to_bytes().unwrap();
        let decoded = Message::from_bytes(&bytes).unwrap();
        
        match decoded {
            Message::Chat { sender, content, .. } => {
                assert_eq!(sender, "Blessing");
                assert_eq!(content, "Hello!");
            }
            _ => panic!("Wrong message type"),
        }
    }

    #[test]
    fn test_ttl_decrement() {
        let msg = Message::chat("Blessing".to_string(), "blessing-123".to_string(), "Test".to_string());
        let msg2 = msg.decrement_ttl().unwrap();
        assert_eq!(msg.ttl(), Some(5));
        assert_eq!(msg2.ttl(), Some(4));
    }

    #[test]
    fn test_ttl_expiry() {
        let mut msg = Message::Chat {
            id: Uuid::new_v4(),
            sender: "Blessing".to_string(),
            sender_id: "blessing-123".to_string(),
            content: "Test".to_string(),
            timestamp: Utc::now(),
            ttl: 1,
            signature: None,
        };
        
        msg = msg.decrement_ttl().unwrap();
        assert_eq!(msg.ttl(), Some(0));
        
        let result = msg.decrement_ttl();
        assert!(result.is_none());
    }
}