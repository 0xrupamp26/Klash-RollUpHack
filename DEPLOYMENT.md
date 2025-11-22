# Klash Deployment Guide

Complete deployment instructions for Klash opinion markets on Arbitrum.

## Prerequisites Checklist

- [ ] Rust toolchain installed (v1.81+)
- [ ] `cargo-stylus` CLI installed
- [ ] Docker installed and running
- [ ] Node.js installed (v18+)
- [ ] Testnet ETH on Arbitrum Sepolia
- [ ] Private key ready (funded with testnet ETH)

## Step-by-Step Deployment

### 1. Setup Environment

```bash
# Clone repository
git clone https://github.com/0xrupamp26/Klash-MVP
cd Klash

# Install Rust dependencies
cd klash-opinionchain
cargo build

# Install Node dependencies
cd ../klash-l2-settlement
npm install
```

### 2. Configure Environment Variables

```bash
cd klash-l2-settlement
cp .env.example .env
```

Edit `.env`:
```env
PRIVATE_KEY=your_private_key_without_0x_prefix
ARBITRUM_SEPOLIA_RPC=https://sepolia-rollup.arbitrum.io/rpc
ARBISCAN_API_KEY=your_arbiscan_api_key
```

### 3. Deploy L3 Stylus Contract (OpinionChain)

#### Option A: Local Orbit Devnode

```bash
# Start local Arbitrum devnode (requires Docker)
# Follow: https://docs.arbitrum.io/run-arbitrum-node/run-local-dev-node

cd klash-opinionchain

# Deploy to local node
cargo stylus deploy \
  --private-key <YOUR_PRIVATE_KEY> \
  --endpoint http://localhost:8547

# Save the contract address!
export L3_CONTRACT_ADDRESS=<deployed_address>
```

#### Option B: Arbitrum Sepolia Testnet

```bash
cd klash-opinionchain

# Check contract before deployment
cargo stylus check

# Deploy to Sepolia
cargo stylus deploy \
  --private-key <YOUR_PRIVATE_KEY> \
  --endpoint https://sepolia-rollup.arbitrum.io/rpc

# Save the contract address!
export L3_CONTRACT_ADDRESS=<deployed_address>
```

**Expected Output:**
```
✅ Contract deployed successfully!
Address: 0x...
Transaction: 0x...
```

### 4. Deploy L2 Settlement Contract

```bash
cd klash-l2-settlement

# Update .env with L3 contract address
echo "L3_CONTRACT_ADDRESS=$L3_CONTRACT_ADDRESS" >> .env

# Deploy to Arbitrum Sepolia
npm run deploy:sepolia
```

**Expected Output:**
```
Deploying KlashSettlement contract to Arbitrum...
Deploying with account: 0x...
Account balance: 1000000000000000000

Deployment parameters:
- L3 OpinionChain: 0x...
- Fee Collector: 0x...
- Protocol Fee: 250 bps (2.5%)

✅ KlashSettlement deployed to: 0x...
Transaction hash: 0x...

Verifying contract on Arbiscan...
✅ Contract verified!

✅ Deployment info saved to: deployments/arbitrumSepolia-1234567890.json
```

### 5. Verify Deployments

#### L3 Contract Verification

```bash
# Check contract on L3 explorer
# Visit your Orbit L3 block explorer
# Search for: $L3_CONTRACT_ADDRESS
```

#### L2 Contract Verification

```bash
# Visit Arbiscan Sepolia
# https://sepolia.arbiscan.io/address/<L2_CONTRACT_ADDRESS>

# Contract should be automatically verified
# If not, run manual verification:
cd klash-l2-settlement
npx hardhat verify --network arbitrumSepolia <L2_CONTRACT_ADDRESS> \
  "<L3_CONTRACT_ADDRESS>" \
  "<FEE_COLLECTOR_ADDRESS>" \
  "250"
```

### 6. Test Deployment

```bash
# Run demo flow
cd ..
node scripts/demo-flow.js
```

### 7. Update Documentation

Update `README.md` with deployed contract addresses:

```markdown
## Contract Addresses

### Testnet (Arbitrum Sepolia)

| Contract | Address | Explorer |
|----------|---------|----------|
| OpinionChain (L3) | `0x...` | [View](https://sepolia-explorer.arbitrum.io/address/0x...) |
| KlashSettlement (L2) | `0x...` | [View](https://sepolia.arbiscan.io/address/0x...) |
```

## Troubleshooting

### Stylus Deployment Issues

**Error: "Failed to compile to WASM"**
```bash
# Ensure Docker is running
docker ps

# Check Rust version
rustc --version  # Should be 1.81+

# Rebuild
cargo clean
cargo stylus check
```

**Error: "Insufficient funds"**
```bash
# Get testnet ETH from faucet
# Visit: https://faucet.quicknode.com/arbitrum/sepolia
```

### Hardhat Deployment Issues

**Error: "Invalid private key"**
```bash
# Ensure private key in .env has no 0x prefix
# Correct: PRIVATE_KEY=abc123...
# Wrong: PRIVATE_KEY=0xabc123...
```

**Error: "Contract verification failed"**
```bash
# Wait a few minutes and retry
npx hardhat verify --network arbitrumSepolia <ADDRESS> <ARGS>

# Or verify manually on Arbiscan
```

## Post-Deployment Checklist

- [ ] L3 contract deployed and verified
- [ ] L2 contract deployed and verified
- [ ] Contract addresses saved in README
- [ ] Demo script runs successfully
- [ ] All tests passing
- [ ] Documentation updated
- [ ] GitHub repository updated
- [ ] Demo video recorded

## Production Deployment (Mainnet)

⚠️ **For production deployment to Arbitrum One:**

1. Audit contracts thoroughly
2. Use hardware wallet or secure key management
3. Test extensively on testnet first
4. Deploy with multi-sig ownership
5. Set up monitoring and alerts
6. Prepare emergency pause procedures

```bash
# Deploy to Arbitrum One (when ready)
npm run deploy:mainnet
```

## Support

For deployment issues:
- Check [Arbitrum Stylus Docs](https://docs.arbitrum.io/stylus/stylus-gentle-introduction)
- Join [Arbitrum Discord](https://discord.gg/arbitrum)
- Open an issue on GitHub

---

**Next Steps:** After successful deployment, proceed to create demo video and prepare hackathon submission.
