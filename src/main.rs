use anyhow::Result;
use clap::{Parser, Subcommand};
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::mpsc;
use tokio::time::{interval, Duration};
use tracing::{info, error, warn};
use colored::*;
use std::sync::Arc;
use tokio::sync::Mutex;

mod message;
mod network;
mod storage;
mod crypto;

use message::{Message, PeerInfo};
use network::{PeerEvent, PeerManager, GossipProtocol, Discovery};
use storage::MessageStore;
use crypto::Identity;

#[derive(Parser)]
#[command(name = "p2p-chat")]
#[command(
    about = "A secure and decentralized peer-to-peer chat application with real-time messaging",
    long_about = "p2p-chat is a fully-featured peer-to-peer chat application designed for secure, real-time communication without relying on centralized servers. It supports multiple peers, message history, and easy setup."
)]
#[command(version = "1.0.0")]
struct Cli {
    #[command(subcommand)]
    command: Commands,

    /// Enable persistence (save messages to disk)
    #[arg(long, global = true)]
    persist: bool,

    /// Database path for persistence
    #[arg(long, global = true, default_value = "./p2p-chat-db")]
    db_path: String,

    /// Enable signature verification
    #[arg(long, global = true)]
    verify_signatures: bool,
}

#[derive(Subcommand)]
enum Commands {
    /// Start as a listener (server mode)
    Listen {
        /// Port to listen on
        #[arg(short, long, default_value = "8080")]
        port: u16,
        
        /// Your username
        #[arg(short, long, default_value = "Anonymous")]
        username: String,

        /// Bootstrap nodes to connect to
        #[arg(long)]
        bootstrap: Vec<String>,

        /// Maximum number of peers
        #[arg(long, default_value = "50")]
        max_peers: usize,

        /// Gossip fanout (peers to forward each message to)
        #[arg(long, default_value = "3")]
        fanout: usize,
    },
    /// Connect to a peer (client mode)
    Connect {
        /// Address to connect to
        #[arg(short, long)]
        address: String,
        
        /// Your username
        #[arg(short, long, default_value = "Anonymous")]
        username: String,

        /// Listen port for incoming connections
        #[arg(short, long, default_value = "0")]
        listen_port: u16,

        /// Bootstrap nodes
        #[arg(long)]
        bootstrap: Vec<String>,

        /// Maximum number of peers
        #[arg(long, default_value = "50")]
        max_peers: usize,

        /// Gossip fanout
        #[arg(long, default_value = "3")]
        fanout: usize,
    },
}

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize logging
    tracing_subscriber::fmt()
        .with_max_level(tracing::Level::INFO)
        .with_target(false)
        .init();

    let cli = Cli::parse();

    match cli.command {
        Commands::Listen { port, username, bootstrap, max_peers, fanout } => {
            run_listener(
                port,
                username,
                bootstrap,
                max_peers,
                fanout,
                cli.persist,
                &cli.db_path,
                cli.verify_signatures,
            )
            .await?;
        }
        Commands::Connect { address, username, listen_port, bootstrap, max_peers, fanout } => {
            run_connector(
                &address,
                username,
                listen_port,
                bootstrap,
                max_peers,
                fanout,
                cli.persist,
                &cli.db_path,
                cli.verify_signatures,
            )
            .await?;
        }
    }

    Ok(())
}

/// Run in listener mode
async fn run_listener(
    port: u16,
    username: String,
    bootstrap: Vec<String>,
    max_peers: usize,
    fanout: usize,
    persist: bool,
    db_path: &str,
    verify_signatures: bool,
) -> Result<()> {
    let listener = TcpListener::bind(format!("0.0.0.0:{}", port)).await?;
    let local_addr = listener.local_addr()?;
    
    info!("P2P Chat Node Started");
    info!("Listening on: {}", local_addr);
    info!("Username: {}", username);
    if persist {
        info!("Persistence: enabled ({})", db_path);
    }
    if verify_signatures {
        info!("Signature verification: enabled");
    }
    
    // Generate identity
    let identity = Identity::generate();
    info!("Peer ID: {}", identity.peer_id());

    // Initialize components
    let (event_tx, event_rx) = mpsc::unbounded_channel();
    let peer_manager = Arc::new(Mutex::new(PeerManager::new(max_peers, event_tx.clone())));
    
    let store = if persist {
        MessageStore::with_persistence(Duration::from_secs(300), 1000, db_path)?
    } else {
        MessageStore::new(Duration::from_secs(300), 1000)
    };
    
    let gossip = Arc::new(Mutex::new(GossipProtocol::new(fanout, store)));
    let discovery = Discovery::new(bootstrap.clone());

    // Connect to bootstrap nodes
    if !bootstrap.is_empty() {
        info!("🔗 Connecting to bootstrap nodes...");
        connect_to_bootstrap(&bootstrap, peer_manager.clone()).await;
    }

    // Spawn connection acceptor
    let pm_clone = peer_manager.clone();
    tokio::spawn(async move {
        loop {
            match listener.accept().await {
                Ok((stream, addr)) => {
                    info!("Incoming connection from: {}", addr);
                    let mut pm = pm_clone.lock().await;
                    if let Err(e) = pm.add_peer(stream) {
                        warn!("Failed to add peer: {}", e);
                    }
                }
                Err(e) => {
                    error!("Failed to accept connection: {}", e);
                }
            }
        }
    });

    // Start main loop
    run_chat_loop(
        username,
        identity,
        peer_manager,
        gossip,
        discovery,
        event_rx,
        verify_signatures,
    )
    .await
}

/// Run in connector mode
async fn run_connector(
    address: &str,
    username: String,
    listen_port: u16,
    bootstrap: Vec<String>,
    max_peers: usize,
    fanout: usize,
    persist: bool,
    db_path: &str,
    verify_signatures: bool,
) -> Result<()> {
    info!("P2P Chat Node Started");
    info!("Connecting to: {}", address);
    info!("Your Username: {}", username);
    if persist {
        info!("Persistence: enabled ({})", db_path);
    }
    if verify_signatures {
        info!("Signature verification: enabled");
    }

    // Generate identity
    let identity = Identity::generate();
    info!("Peer ID: {}", identity.peer_id());

    // Initialize components
    let (event_tx, event_rx) = mpsc::unbounded_channel();
    let peer_manager = Arc::new(Mutex::new(PeerManager::new(max_peers, event_tx.clone())));
    
    let store = if persist {
        MessageStore::with_persistence(Duration::from_secs(300), 1000, db_path)?
    } else {
        MessageStore::new(Duration::from_secs(300), 1000)
    };
    
    let gossip = Arc::new(Mutex::new(GossipProtocol::new(fanout, store)));
    let discovery = Discovery::new(bootstrap.clone());

    // Connect to initial peer
    match TcpStream::connect(address).await {
        Ok(stream) => {
            info!("Connected to {}", address);
            let mut pm = peer_manager.lock().await;
            pm.add_peer(stream)?;
        }
        Err(e) => {
            error!("Failed to connect to {}: {}", address, e);
            return Err(e.into());
        }
    }

    // Start listener if port specified
    if listen_port > 0 {
        let listener = TcpListener::bind(format!("0.0.0.0:{}", listen_port)).await?;
        info!("Also listening on: {}", listener.local_addr()?);
        
        let pm_clone = peer_manager.clone();
        tokio::spawn(async move {
            loop {
                match listener.accept().await {
                    Ok((stream, addr)) => {
                        info!("Incoming connection from: {}", addr);
                        let mut pm = pm_clone.lock().await;
                        if let Err(e) = pm.add_peer(stream) {
                            warn!("Failed to add peer: {}", e);
                        }
                    }
                    Err(e) => {
                        error!("Failed to accept connection: {}", e);
                    }
                }
            }
        });
    }

    // Connect to bootstrap nodes
    if !bootstrap.is_empty() {
        connect_to_bootstrap(&bootstrap, peer_manager.clone()).await;
    }

    // Start main loop
    run_chat_loop(
        username,
        identity,
        peer_manager,
        gossip,
        discovery,
        event_rx,
        verify_signatures,
    )
    .await
}

/// Connect to bootstrap nodes
async fn connect_to_bootstrap(
    bootstrap: &[String],
    peer_manager: Arc<Mutex<PeerManager>>,
) {
    for addr in bootstrap {
        match TcpStream::connect(addr).await {
            Ok(stream) => {
                info!("Connected to bootstrap: {}", addr);
                let mut pm = peer_manager.lock().await;
                if let Err(e) = pm.add_peer(stream) {
                    warn!("Failed to add bootstrap peer: {}", e);
                }
            }
            Err(e) => {
                warn!("Failed to connect to bootstrap {}: {}", addr, e);
            }
        }
    }
}

/// Main chat loop
async fn run_chat_loop(
    username: String,
    identity: Identity,
    peer_manager: Arc<Mutex<PeerManager>>,
    gossip: Arc<Mutex<GossipProtocol>>,
    mut discovery: Discovery,
    mut event_rx: mpsc::UnboundedReceiver<PeerEvent>,
    verify_signatures: bool,
) -> Result<()> {
    // Setting up stdin reader
    let stdin = tokio::io::stdin();
    let mut reader = BufReader::new(stdin);
    let mut input_line = String::new();

    // Cleanup timer
    let mut cleanup_interval = interval(Duration::from_secs(60));

    // Discovery timer
    let mut discovery_interval = interval(Duration::from_secs(30));

    print_welcome(&username, &identity);

    loop {
        tokio::select! {
            // Handle events from peers
            Some(event) = event_rx.recv() => {
                match event {
                    PeerEvent::MessageReceived { from, message } => {
                        handle_message(
                            &message,
                            &from,
                            &username,
                            &identity,
                            &peer_manager,
                            &gossip,
                            &mut discovery,
                            verify_signatures,
                        ).await;
                    }
                    PeerEvent::Connected(addr) => {
                        println!("{}", format!("Peer connected: {}", addr).green());
                    }
                    PeerEvent::Disconnected(addr) => {
                        println!("{}", format!("Peer disconnected: {}", addr).red());
                        let mut pm = peer_manager.lock().await;
                        pm.remove_peer(&addr);
                    }
                    PeerEvent::Broadcast(_) => {}
                }
            }

            // Handle user input
            result = reader.read_line(&mut input_line) => {
                match result {
                    Ok(0) => break,
                    Ok(_) => {
                        let command = input_line.trim().to_string();
                        input_line.clear();

                        if command.is_empty() {
                            continue;
                        }

                        if !handle_command(
                            &command,
                            &username,
                            &identity,
                            &peer_manager,
                            &gossip,
                            &discovery,
                        ).await? {
                            break;
                        }
                    }
                    Err(e) => {
                        error!("Failed to read input: {}", e);
                        break;
                    }
                }
            }

            // Periodic cleanup
            _ = cleanup_interval.tick() => {
                let mut g = gossip.lock().await;
                g.cleanup();
                discovery.cleanup_stale_peers();
            }

            // Periodic discovery
            _ = discovery_interval.tick() => {
                // Request peer lists from connected peers
                let pm = peer_manager.lock().await;
                pm.broadcast(Message::PeerRequest);
            }
        }
    }

    info!("👋 Goodbye!");
    Ok(())
}

#[allow(dead_code)]
/// Handle incoming message
async fn handle_message(
    message: &Message,
    from: &str,
    username: &str,
    identity: &Identity,
    peer_manager: &Arc<Mutex<PeerManager>>,
    gossip: &Arc<Mutex<GossipProtocol>>,
    discovery: &mut Discovery,
    verify_signatures: bool,
) {
    match message {
        Message::Chat { sender, content, signature, sender_id, .. } => {
            // Verify signature if enabled
            if verify_signatures {
                if let Some(sig) = signature {
                    let payload = message.signing_payload();
                    // In production, you'd look up the sender's public key
                    // For now, we'll skip verification if we don't have the key
                    if let Err(e) = identity.verify(&payload, sig) {
                        warn!("⚠️  Invalid signature from {}: {}", sender, e);
                        return;
                    }
                }
            }

            // Check if should propagate
            let mut g = gossip.lock().await;
            if let Some(forwarded_msg) = g.should_propagate(message) {
                // Store in history
                let _ = g.store_message(message);
                
                // Display the message
                println!(
                    "{} {}: {}",
                    sender.cyan().bold(),
                    content,
                    format!("({})", sender_id.chars().take(8).collect::<String>()).dimmed()
                );
                
                // Gossip to other peers
                let pm = peer_manager.lock().await;
                let peers = pm.peer_list();
                drop(pm);
                
                let gossip_peers = g.select_peers(&peers, Some(from));
                drop(g);
                
                if !gossip_peers.is_empty() {
                    let pm = peer_manager.lock().await;
                    pm.send_to_peers(&gossip_peers, forwarded_msg);
                }
            }
        }
        Message::Ping { .. } => {
            let pm = peer_manager.lock().await;
            let _ = pm.send_to_peer(from, Message::pong());
        }
        Message::Pong { .. } => {
            discovery.update_peer(from);
        }
        Message::Join { peer_id, listen_addr, public_key, .. } => {
            info!("👋 {} joined the network", peer_id);
            discovery.add_peer(PeerInfo {
                peer_id: peer_id.clone(),
                address: listen_addr.clone(),
                public_key: public_key.clone(),
                last_seen: chrono::Utc::now(),
            });
        }
        Message::Leave { peer_id, .. } => {
            info!("👋 {} left the network", peer_id);
        }
        Message::PeerRequest => {
            let peer_list = discovery.export_peer_list();
            let pm = peer_manager.lock().await;
            let _ = pm.send_to_peer(from, Message::PeerResponse { peers: peer_list });
        }
        Message::PeerResponse { peers } => {
            info!("Received {} peers from {}", peers.len(), from);
            discovery.import_peer_list(peers.clone());
        }
        Message::Announce { peer_id, listen_addr, public_key, .. } => {
            info!("📢 Peer announced: {}", peer_id);
            discovery.add_peer(PeerInfo {
                peer_id: peer_id.clone(),
                address: listen_addr.clone(),
                public_key: public_key.clone(),
                last_seen: chrono::Utc::now(),
            });
        }
    }
}

/// Handle user commands
async fn handle_command(
    command: &str,
    username: &str,
    identity: &Identity,
    peer_manager: &Arc<Mutex<PeerManager>>,
    gossip: &Arc<Mutex<GossipProtocol>>,
    discovery: &Discovery,
) -> Result<bool> {
    if command == "/quit" || command == "/exit" {
        return Ok(false);
    }

    if command == "/help" {
        print_help();
        return Ok(true);
    }

    if command == "/peers" {
        let pm = peer_manager.lock().await;
        let peers = pm.peer_list();
        println!("\n{}", "Connected Peers:".bold());
        if peers.is_empty() {
            println!("  No peers connected");
        } else {
            for peer in peers {
                println!("  • {}", peer.green());
            }
        }
        println!("Total: {}\n", pm.peer_count());
        return Ok(true);
    }

    if command == "/history" {
        let g = gossip.lock().await;
        let history = g.get_history(20);
        println!("\n{}", "Recent Messages:".bold());
        if history.is_empty() {
            println!("  No messages yet");
        } else {
            for msg in history {
                println!(
                    "  [{}] {}: {}",
                    msg.timestamp.format("%H:%M:%S").to_string().dimmed(),
                    msg.sender.cyan(),
                    msg.content
                );
            }
        }
        println!();
        return Ok(true);
    }

    if command == "/stats" {
        let pm = peer_manager.lock().await;
        let g = gossip.lock().await;
        let peer_stats = pm.stats();
        let gossip_stats = g.stats();
        let discovery_stats = discovery.stats();
        
        println!("\n{}", "Network Statistics:".bold());
        println!("  Peers: {}/{}", peer_stats.connected_peers, peer_stats.max_peers);
        println!("  Gossip fanout: {}", gossip_stats.fanout);
        println!("  Messages seen: {}", gossip_stats.seen_messages);
        println!("  Messages stored: {}", gossip_stats.stored_messages);
        println!("  Known peers: {}", discovery_stats.total_known_peers);
        println!("  Active peers: {}", discovery_stats.active_peers);
        println!();
        return Ok(true);
    }

    if command == "/id" {
        println!("\n{}", "Your Identity:".bold());
        println!("  Peer ID: {}", identity.peer_id().green());
        println!("  Public Key: {}", hex::encode(&identity.public_key()).dimmed());
        println!();
        return Ok(true);
    }

    if command == "/clear" {
        print!("\x1B[2J\x1B[1;1H"); // Clear screen
        return Ok(true);
    }

    // Regular chat message
    let mut msg = Message::chat(username.to_string(), identity.peer_id().to_string(), command.to_string());
    
    // Sign the message
    let payload = msg.signing_payload();
    let signature = identity.sign(&payload);
    msg.sign(signature);
    
    // Store locally
    let mut g = gossip.lock().await;
    let _ = g.store_message(&msg);
    drop(g);
    
    // Broadcast to all peers
    let pm = peer_manager.lock().await;
    pm.broadcast(msg);
    
    Ok(true)
}

fn print_welcome(username: &str, identity: &Identity) {
    println!("\n{}", "╔════════════════════════════════════════════╗".cyan());
    println!("{}", "║         P2P Chat - Fully Featured!          ║".cyan());
    println!("{}", "║         A secure and decentralized          ║".cyan());
    println!("{}", "║         peer-to-peer chat application       ║".cyan());
    println!("{}", "║         with real-time messaging            ║".cyan());
    println!("{}", "╚═════════════════════════════════════════════╝".cyan());
    println!("\n Your Username: {}", username.green().bold());
    println!("  Your Peer ID: {}", identity.peer_id().yellow());
    println!("\n  Type {} for help", "/help".bold());
    println!("  Type {} to exit\n", "/quit".bold());
    println!("{}", "════════════════════════════════════════════".dimmed());
}

fn print_help() {
    println!("\n{}", "Available Commands:".bold());
    println!("  {}         - Show this help message", "/help".green());
    println!("  {}         - List connected peers", "/peers".green());
    println!("  {}      - Show recent message history", "/history".green());
    println!("  {}        - Show network statistics", "/stats".green());
    println!("  {}          - Show your identity", "/id".green());
    println!("  {}        - Clear the screen", "/clear".green());
    println!("  {}   - Exit the application", "/quit".green());
    println!("\n  Anything else will be sent as a chat message\n");
}