# Klash OpinionChain - Stylus Rust Contracts

High-performance opinion market contracts built with Arbitrum Stylus (Rust/Wasm).

## Quick Start

```bash
# Check contract validity
cargo stylus check

# Run tests
cargo test

# Deploy to local devnode
cargo stylus deploy --private-key <KEY> --endpoint http://localhost:8547

# Deploy to Arbitrum Sepolia
cargo stylus deploy --private-key <KEY> --endpoint https://sepolia-rollup.arbitrum.io/rpc
```

## Contract Functions

### MarketFactory
- `create_market(title, description, outcomes, close_time)` - Create new market
- `close_market(market_id)` - Close market to new bets
- `get_market(market_id)` - Get market details

### Betting
- `place_bet(market_id, outcome)` - Place bet (payable)
- `get_user_bet(market_id, user)` - Get user's bet
- `get_outcome_pool(market_id, outcome)` - Get outcome pool

### SentimentScorer
- `update_sentiment(market_id, score)` - Update sentiment (-100 to +100)
- `get_sentiment(market_id)` - Get current sentiment

### Resolution
- `resolve_market(market_id, winning_outcome)` - Resolve market
- `get_resolution(market_id)` - Get resolution data
- `calculate_payout(market_id, user)` - Calculate user payout

## Events

All functions emit Solidity ABI-compatible events for easy indexing:
- `MarketCreated`
- `MarketClosed`
- `BetPlaced`
- `PoolUpdated`
- `SentimentUpdated`
- `MarketResolved`

## Security

- Owner-only critical functions
- Safe math (Rust overflow protection)
- State validation on all operations
- Cryptographic proof generation for L2 verification
