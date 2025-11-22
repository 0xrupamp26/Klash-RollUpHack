use stylus_sdk::alloy_sol_types::sol;

sol! {
    /// Emitted when a new market is created
    event MarketCreated(
        uint256 indexed market_id,
        address indexed creator,
        string title,
        uint256 close_time,
        uint8 outcome_count
    );

    /// Emitted when a market is closed to new bets
    event MarketClosed(
        uint256 indexed market_id,
        uint256 closed_at
    );

    /// Emitted when a bet is placed
    event BetPlaced(
        uint256 indexed market_id,
        address indexed user,
        uint8 outcome,
        uint256 amount,
        uint256 timestamp
    );

    /// Emitted when outcome pool is updated
    event PoolUpdated(
        uint256 indexed market_id,
        uint8 outcome,
        uint256 new_total
    );

    /// Emitted when sentiment score is updated
    event SentimentUpdated(
        uint256 indexed market_id,
        uint256 score,
        uint256 timestamp
    );

    /// Emitted when a market is resolved
    event MarketResolved(
        uint256 indexed market_id,
        uint8 winning_outcome,
        uint256 total_pool,
        bytes32 proof_hash,
        uint256 resolved_at
    );

    /// Emitted when protocol fee is updated
    event ProtocolFeeUpdated(
        uint256 old_fee,
        uint256 new_fee
    );
}
