use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use anyhow::{Context, Result};
use crate::message::Message;

/// Protocol handler for reading and writing messages over TCP
pub struct Protocol {
    stream: TcpStream,
}

impl Protocol {
    /// Create a new protocol handler from a TCP stream
    pub fn new(stream: TcpStream) -> Self {
        Self { stream }
    }

    /// Read a message from the stream
    /// Frame format: [4-byte length][message payload]
    pub async fn read_message(&mut self) -> Result<Message> {
        // Read the 4-byte length prefix
        let mut length_bytes = [0u8; 4];
        self.stream
            .read_exact(&mut length_bytes)
            .await
            .context("Failed to read message length")?;
        
        let length = u32::from_be_bytes(length_bytes) as usize;
        
        // Sanity check: prevent reading huge messages (max 10MB)
        if length > 10_000_000 {
            anyhow::bail!("Message too large: {} bytes", length);
        }

        if length == 0 {
            anyhow::bail!("Invalid message length: 0");
        }

        // Read the payload
        let mut buffer = vec![0u8; length];
        self.stream
            .read_exact(&mut buffer)
            .await
            .context("Failed to read message payload")?;

        // Deserialize
        Message::from_bytes(&buffer)
    }

    /// Write a message to the stream
    pub async fn write_message(&mut self, message: &Message) -> Result<()> {
        // Serialize the message
        let payload = message.to_bytes()?;
        let length = payload.len() as u32;

        // Write length prefix
        self.stream
            .write_all(&length.to_be_bytes())
            .await
            .context("Failed to write message length")?;

        // Write payload
        self.stream
            .write_all(&payload)
            .await
            .context("Failed to write message payload")?;

        // Ensure data is sent
        self.stream
            .flush()
            .await
            .context("Failed to flush stream")?;

        Ok(())
    }

    /// Get the peer address
    pub fn peer_addr(&self) -> Result<std::net::SocketAddr> {
        self.stream
            .peer_addr()
            .map_err(|e| anyhow::anyhow!("Failed to get peer address: {}", e))
    }

    /// Split the stream into read and write halves
    pub fn into_split(self) -> (tokio::net::tcp::OwnedReadHalf, tokio::net::tcp::OwnedWriteHalf) {
        self.stream.into_split()
    }
}
