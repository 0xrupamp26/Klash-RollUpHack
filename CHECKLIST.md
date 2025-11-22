# Klash Contract Deployment Checklist

## Pre-Deployment

### Environment Setup
- [ ] Rust toolchain installed (v1.81+)
- [ ] `cargo-stylus` CLI installed  
- [ ] Docker installed and running
- [ ] Node.js installed (v18+)
- [ ] Git repository initialized

### Accounts & Keys
- [ ] Private key generated and secured
- [ ] Testnet ETH acquired on Arbitrum Sepolia
- [ ] Arbiscan API key obtained (for verification)

### Code Review
- [ ] All Rust modules compile (`cargo check`)
- [ ] All Solidity contracts compile (`npx hardhat compile`)
- [ ] Unit tests pass (Rust: `cargo test`)
- [ ] Integration tests pass (Solidity: `npx hardhat test`)
- [ ] Security review completed
- [ ] Gas optimization verified

## L3 Deployment (OpinionChain - Stylus)

### Pre-Deploy
- [ ] Run `cargo stylus check` successfully
- [ ] WASM binary generated
- [ ] Contract size within limits

### Deploy
- [ ] Deploy to local devnode (testing)
- [ ] Deploy to Arbitrum Sepolia (testnet)
- [ ] Save contract address: `_______________`
- [ ] Verify deployment on L3 explorer
- [ ] Test basic functions (create market, place bet)

### Post-Deploy
- [ ] Initialize contract (`init()`)
- [ ] Set protocol fee if needed
- [ ] Transfer ownership if using multi-sig
- [ ] Document contract address in README

## L2 Deployment (Arbitrum One - Solidity)

### Pre-Deploy
- [ ] Update `.env` with L3 contract address
- [ ] Set fee collector address
- [ ] Configure protocol fee (default: 250 bps = 2.5%)

### Deploy
- [ ] Deploy to Arbitrum Sepolia
- [ ] Save contract address: `_______________`
- [ ] Verify contract on Arbiscan
- [ ] Check constructor arguments

### Post-Deploy
- [ ] Fund contract with test ETH for payouts
- [ ] Test proof submission
- [ ] Test claim functionality
- [ ] Verify fee collection works

## Integration Testing

### Cross-Chain Flow
- [ ] Create market on L3
- [ ] Place bets on L3
- [ ] Update sentiment on L3
- [ ] Resolve market on L3
- [ ] Verify proof hash generated
- [ ] Submit resolution to L2
- [ ] Verify proof on L2
- [ ] Claim winnings on L2
- [ ] Verify fee distribution

### Edge Cases
- [ ] Test double-claim prevention
- [ ] Test invalid proof rejection
- [ ] Test pause/unpause functionality
- [ ] Test ownership transfer
- [ ] Test with zero bets
- [ ] Test with single bet
- [ ] Test with maximum bets

## Documentation

### Code Documentation
- [ ] README.md updated with contract addresses
- [ ] DEPLOYMENT.md reviewed and accurate
- [ ] Inline code comments complete
- [ ] API documentation generated

### User Documentation
- [ ] Usage examples provided
- [ ] Demo video recorded
- [ ] Architecture diagram created
- [ ] Gas cost analysis documented

## Hackathon Submission

### Required Materials
- [ ] GitHub repository public
- [ ] README with clear setup instructions
- [ ] Demo video uploaded
- [ ] Contract addresses documented
- [ ] Explorer links provided
- [ ] License file included (MIT)

### Submission Checklist
- [ ] Project title: "Klash - Real-Time Opinion Markets"
- [ ] Category: Arbitrum Stylus / Orbit L3
- [ ] Team members listed
- [ ] Demo link working
- [ ] Source code accessible
- [ ] Deployment verified

## Security Checklist

### Smart Contract Security
- [ ] No reentrancy vulnerabilities
- [ ] No integer overflow/underflow
- [ ] Access control properly implemented
- [ ] Event emissions complete
- [ ] State transitions validated
- [ ] External calls handled safely

### Operational Security
- [ ] Private keys secured (hardware wallet for mainnet)
- [ ] Multi-sig considered for ownership
- [ ] Emergency pause mechanism tested
- [ ] Upgrade path documented
- [ ] Monitoring alerts configured

## Post-Hackathon

### If Continuing Development
- [ ] Professional audit scheduled
- [ ] Mainnet deployment plan
- [ ] User testing conducted
- [ ] Frontend integration complete
- [ ] Marketing materials prepared

### Maintenance
- [ ] Bug bounty program considered
- [ ] Community Discord/Telegram setup
- [ ] Documentation site launched
- [ ] Analytics dashboard created

---

## Quick Commands Reference

```bash
# Build Rust contracts
cd klash-opinionchain
cargo check
cargo test
cargo stylus check

# Build Solidity contracts
cd klash-l2-settlement
npm install
npx hardhat compile
npx hardhat test

# Deploy L3
cargo stylus deploy --private-key <KEY> --endpoint <RPC>

# Deploy L2
npm run deploy:sepolia

# Run demo
node scripts/demo-flow.js
```

## Contract Addresses

### Testnet (Arbitrum Sepolia)
- **L3 OpinionChain**: `0x_______________`
- **L2 Settlement**: `0x_______________`

### Mainnet (When Ready)
- **L3 OpinionChain**: `0x_______________`
- **L2 Settlement**: `0x_______________`

---

**Last Updated**: 2025-11-22  
**Status**: Ready for Deployment  
**Hackathon**: Arbitrum RollUp Hack'25
