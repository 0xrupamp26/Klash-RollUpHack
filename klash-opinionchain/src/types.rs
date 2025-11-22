use stylus_sdk::{
    alloy_primitives::{Address, U256},
    stylus_proc::sol_storage,
};

sol_storage! {
    /// Represents a prediction market
    pub struct Market {
        uint256 id;
        string title;
        string description;
        address creator;
        uint256 created_at;
        uint256 close_time;
        uint8 status; // 0: Open, 1: Closed, 2: Resolved
        uint8 outcome_count;
        uint256 total_pool;
    }

    /// Represents a user's bet
    pub struct Bet {
        address user;
        uint256 market_id;
        uint8 outcome;
        uint256 amount;
        uint256 timestamp;
        bool claimed;
    }

    /// Represents market resolution data
    pub struct Resolution {
        uint256 market_id;
        uint8 winning_outcome;
        uint256 resolved_at;
        bytes32 proof_hash; // For L2 verification
        bool finalized;
    }
}

/// Market status enum
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MarketStatus {
    Open = 0,
    Closed = 1,
    Resolved = 2,
}

impl From<u8> for MarketStatus {
    fn from(value: u8) -> Self {
        match value {
            0 => MarketStatus::Open,
            1 => MarketStatus::Closed,
            2 => MarketStatus::Resolved,
            _ => MarketStatus::Open,
        }
    }
}

impl From<MarketStatus> for u8 {
    fn from(status: MarketStatus) -> Self {
        status as u8
    }
}
