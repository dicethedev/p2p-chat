///# Key management

use ed25519_dalek::{Signer, Verifier, SigningKey, VerifyingKey, Signature};
use anyhow::{Result, Context};
use rand::rngs::OsRng;
use serde::{Deserialize, Serialize};

/// Cryptographic identity for a peer
#[derive(Clone)]
pub struct Identity {
    signing_key: SigningKey,
    verifying_key: VerifyingKey,
    peer_id: String,
}

impl Identity {
    /// Generate a new random identity
    pub fn generate() -> Self {
        let mut csprng = OsRng;
        let signing_key = SigningKey::generate(&mut csprng);
        let verifying_key = signing_key.verifying_key();
        let peer_id = Self::key_to_peer_id(&verifying_key);
        
        Self {
            signing_key,
            verifying_key,
            peer_id,
        }
    }

    #[allow(dead_code)]
    /// Create identity from existing keys (for testing)
    pub fn from_signing_key(signing_key: SigningKey) -> Self {
        let verifying_key = signing_key.verifying_key();
        let peer_id = Self::key_to_peer_id(&verifying_key);
        
        Self {
            signing_key,
            verifying_key,
            peer_id,
        }
    }

    /// Get the peer ID (derived from public key)
    pub fn peer_id(&self) -> &str {
        &self.peer_id
    }

    /// Get the public key
    pub fn public_key(&self) -> Vec<u8> {
        self.verifying_key.to_bytes().to_vec()
    }

    /// Sign a message
    pub fn sign(&self, message: &[u8]) -> Vec<u8> {
        let signature = self.signing_key.sign(message);
        signature.to_bytes().to_vec()
    }

    /// Verify a signature
    pub fn verify(&self, message: &[u8], signature: &[u8]) -> Result<()> {
        self.verify_with_key(&self.verifying_key, message, signature)
    }

    /// Verify a signature with a specific public key
    pub fn verify_with_key(&self, public_key: &VerifyingKey, message: &[u8], signature: &[u8]) -> Result<()> {
        let signature = Signature::from_slice(signature)
            .context("Invalid signature format")?;
        
        public_key
            .verify(message, &signature)
            .context("Signature verification failed")
    }

     #[allow(dead_code)]
    /// Verify a signature with raw public key bytes
    pub fn verify_with_key_bytes(&self, public_key_bytes: &[u8], message: &[u8], signature: &[u8]) -> Result<()> {
        let public_key = VerifyingKey::from_bytes(
            public_key_bytes.try_into()
                .map_err(|_| anyhow::anyhow!("Invalid public key length"))?
        ).context("Invalid public key")?;
        
        self.verify_with_key(&public_key, message, signature)
    }

    /// Convert public key to peer ID (hash of public key)
    fn key_to_peer_id(verifying_key: &VerifyingKey) -> String {
        let hash = blake3::hash(&verifying_key.to_bytes());
        hex::encode(&hash.as_bytes()[0..16])
    }

     #[allow(dead_code)]
    /// Get peer ID from public key bytes
    pub fn peer_id_from_public_key(public_key: &[u8]) -> Result<String> {
        let verifying_key = VerifyingKey::from_bytes(
            public_key.try_into()
                .map_err(|_| anyhow::anyhow!("Invalid public key length"))?
        ).context("Invalid public key")?;
        
        Ok(Self::key_to_peer_id(&verifying_key))
    }

     #[allow(dead_code)]
    /// Export identity for persistence
    pub fn export(&self) -> IdentityExport {
        IdentityExport {
            signing_key: self.signing_key.to_bytes().to_vec(),
            peer_id: self.peer_id.clone(),
        }
    }

     #[allow(dead_code)]
    /// Import identity from export
    pub fn import(export: &IdentityExport) -> Result<Self> {
        let signing_key = SigningKey::from_bytes(
            export.signing_key.as_slice().try_into()
                .map_err(|_| anyhow::anyhow!("Invalid signing key length"))?
        );
        
        Ok(Self::from_signing_key(signing_key))
    }
}

/// Serializable identity export
#[derive(Serialize, Deserialize)]
pub struct IdentityExport {
    signing_key: Vec<u8>,
    peer_id: String,
}