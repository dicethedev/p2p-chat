
use crate::storage::MessageStore;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_deduplication() {
        let mut store = MessageStore::new(Duration::from_secs(300), 100);
        let id = Uuid::new_v4();
        
        assert!(!store.has_seen(&id));
        store.mark_seen(id);
        assert!(store.has_seen(&id));
    }

    #[test]
    fn test_history_limit() {
        let mut store = MessageStore::new(Duration::from_secs(300), 5);
        
        for i in 0..10 {
            let msg = Message::chat(
                format!("User{}", i),
                format!("user-{}", i),
                format!("Message {}", i)
            );
            store.store_message(&msg).unwrap();
        }
        
        assert_eq!(store.history.len(), 5);
    }

    #[test]
    fn test_cleanup() {
        let mut store = MessageStore::new(Duration::from_millis(10), 100);
        let id = Uuid::new_v4();
        
        store.mark_seen(id);
        assert!(store.has_seen(&id));
        
        std::thread::sleep(std::time::Duration::from_millis(20));
        store.cleanup_old();
        
        assert!(!store.has_seen(&id));
    }
}