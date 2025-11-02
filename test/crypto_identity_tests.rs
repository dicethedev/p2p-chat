#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_identity_generation() {
        let identity = Identity::generate();
        assert!(!identity.peer_id().is_empty());
        assert_eq!(identity.public_key().len(), 32);
    }

    #[test]
    fn test_sign_and_verify() {
        let identity = Identity::generate();
        let message = b"Hello, world!";
        
        let signature = identity.sign(message);
        assert!(identity.verify(message, &signature).is_ok());
    }

    #[test]
    fn test_invalid_signature() {
        let identity = Identity::generate();
        let message = b"Hello, world!";
        let bad_signature = vec![0u8; 64];
        
        assert!(identity.verify(message, &bad_signature).is_err());
    }

    #[test]
    fn test_peer_id_consistency() {
        let identity1 = Identity::generate();
        let identity2 = Identity::generate();
        
        assert_ne!(identity1.peer_id(), identity2.peer_id());
        
        let derived_id = Identity::peer_id_from_public_key(&identity1.public_key()).unwrap();
        assert_eq!(identity1.peer_id(), derived_id);
    }

    #[test]
    fn test_export_import() {
        let identity1 = Identity::generate();
        let export = identity1.export();
        let identity2 = Identity::import(&export).unwrap();
        
        assert_eq!(identity1.peer_id(), identity2.peer_id());
        assert_eq!(identity1.public_key(), identity2.public_key());
        
        let message = b"test";
        let signature = identity1.sign(message);
        assert!(identity2.verify(message, &signature).is_ok());
    }
}