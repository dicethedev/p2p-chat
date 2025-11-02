# Quick Reference Card

**P2P Chat - Command Reference**

## Starting Up

### Listen Mode (Server)

```bash
cargo run --release -- listen -p <PORT> -u <USERNAME> [OPTIONS]
```

### Connect Mode (Client)

```bash
cargo run --release -- connect -a <ADDRESS> -u <USERNAME> [OPTIONS]
```

## Common Options

| Option | Short | Description | Default |
|--------|-------|-------------|---------|
| `--port` | `-p` | Listen port | 8080 |
| `--username` | `-u` | Your username | Anonymous |
| `--address` | `-a` | Connect address | - |
| `--bootstrap` | | Bootstrap nodes | None |
| `--max-peers` | | Maximum peers | 50 |
| `--fanout` | | Gossip fanout | 3 |
| `--persist` | | Enable persistence | Off |
| `--db-path` | | Database path | ./p2p-chat-db |
| `--verify-signatures` | | Verify signatures | Off |

## Chat Commands

| Command | Description |
|---------|-------------|
| `/help` | Show help |
| `/peers` | List peers |
| `/history` | Recent messages |
| `/stats` | Network stats |
| `/id` | Your identity |
| `/clear` | Clear screen |
| `/quit` | Exit |

## Quick Examples

### Simple 1-on-1 Chat

```bash
# Peer 1
cargo run --release -- listen -p 8080 -u Blessing

# Peer 2
cargo run --release -- connect -a 127.0.0.1:8080 -u Bob
```

### Network with Bootstrap

```bash
# Bootstrap
cargo run --release -- listen -p 8080 -u Bootstrap

# Peers
cargo run --release -- listen -p 8081 -u Blessing --bootstrap 127.0.0.1:8080
cargo run --release -- listen -p 8082 -u Bob --bootstrap 127.0.0.1:8080
```

### Full Features

```bash
cargo run --release -- listen \
  -p 8080 \
  -u Blessing \
  --persist \
  --verify-signatures \
  --max-peers 100 \
  --fanout 5 \
  --bootstrap other-node:8080
```

## Debugging

### Enable Debug Logs

```bash
RUST_LOG=debug cargo run --release -- listen -p 8080 -u Blessing
```

### Check Stats

Type `/stats` in chat to see:
- Connected peers
- Messages processed
- Network health

## Performance Tuning

| Scenario | Settings |
|----------|----------|
| **Small (2-10)** | `--max-peers 20 --fanout 2` |
| **Medium (10-50)** | `--max-peers 50 --fanout 3` |
| **Large (50-200)** | `--max-peers 200 --fanout 5` |

## Security

Enable signature verification:

```bash
--verify-signatures
```

View your identity:
```bash
/id
```

## Persistence

Enable:
```bash
--persist --db-path ./my-messages
```

Messages saved automatically!

## Troubleshooting

### Port in use

```bash
# Use different port
-p 8081
```

### Connection refused

```bash
# Check listener is running
# Check IP address
# Check firewall
```

### Too many connections

```bash
# Increase limit
--max-peers 200
```

## Support

- **README.md** - Full documentation
- **TUTORIAL.md** - Step-by-step guide
- **FEATURES.md** - Feature reference
- Type `/help` - In-app help

---

**Print this for quick reference!**