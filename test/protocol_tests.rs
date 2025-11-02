use crate::protocol::Protocol;
use crate::message::Message;

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::net::TcpListener;

    #[tokio::test]
    async fn test_protocol_read_write() {
        // Setup a simple server
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();

        // Spawn server task
        tokio::spawn(async move {
            let (stream, _) = listener.accept().await.unwrap();
            let mut protocol = Protocol::new(stream);
            
            // Read a message
            let msg = protocol.read_message().await.unwrap();
            
            // Echo it back
            protocol.write_message(&msg).await.unwrap();
        });

        // Client connects and sends a message
        let stream = TcpStream::connect(addr).await.unwrap();
        let mut protocol = Protocol::new(stream);

        let sent_msg = Message::chat(
            "TestUser".to_string(),
            "test-id".to_string(),
            "Hello!".to_string()
        );
        protocol.write_message(&sent_msg).await.unwrap();

        let received_msg = protocol.read_message().await.unwrap();
        
        match received_msg {
            Message::Chat { sender, content, .. } => {
                assert_eq!(sender, "TestUser");
                assert_eq!(content, "Hello!");
            }
            _ => panic!("Wrong message type"),
        }
    }
}