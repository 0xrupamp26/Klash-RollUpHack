#![cfg_attr(not(feature = "export-abi"), no_main)]
extern crate alloc;

use stylus_sdk::{
    alloy_primitives::{Address, U256},
    prelude::*,
    block, msg,
};

mod types;
mod storage;
mod events;
mod market_factory;
mod betting;
mod sentiment_scorer;
mod resolution;

use types::*;
use storage::*;
use events::*;

sol_storage! {
    #[entrypoint]
    pub struct KlashOpinionChain {
        address owner;
        uint256 market_counter;
        uint256 protocol_fee_bps; // basis points (e.g., 250 = 2.5%)
        
        // Market ID => Market
        mapping(uint256 => Market) markets;
        
        // Market ID => User Address => Bet
        mapping(uint256 => mapping(address => Bet)) user_bets;
        
        // Market ID => Outcome => Total Pool
        mapping(uint256 => mapping(uint8 => uint256)) outcome_pools;
        
        // Market ID => Sentiment Score
        mapping(uint256 => int256) sentiment_scores;
        
        // Market ID => Resolution Data
        mapping(uint256 => Resolution) resolutions;
    }
}

#[external]
impl KlashOpinionChain {
    /// Initialize the contract
    pub fn init(&mut self) -> Result<(), Vec<u8>> {
        let caller = msg::sender();
        self.owner.set(caller);
        self.market_counter.set(U256::from(0));
        self.protocol_fee_bps.set(U256::from(250)); // 2.5% default fee
        Ok(())
    }

    /// Get the owner address
    pub fn get_owner(&self) -> Result<Address, Vec<u8>> {
        Ok(self.owner.get())
    }

    /// Get the current market counter
    pub fn get_market_counter(&self) -> Result<U256, Vec<u8>> {
        Ok(self.market_counter.get())
    }

    /// Get protocol fee in basis points
    pub fn get_protocol_fee(&self) -> Result<U256, Vec<u8>> {
        Ok(self.protocol_fee_bps.get())
    }

    /// Set protocol fee (owner only)
    pub fn set_protocol_fee(&mut self, fee_bps: U256) -> Result<(), Vec<u8>> {
        self.only_owner()?;
        if fee_bps > U256::from(1000) { // Max 10%
            return Err(b"Fee too high".to_vec());
        }
        self.protocol_fee_bps.set(fee_bps);
        Ok(())
    }

    // Market Factory functions
    pub fn create_market(
        &mut self,
        title: String,
        description: String,
        outcomes: Vec<String>,
        close_time: U256,
    ) -> Result<U256, Vec<u8>> {
        market_factory::create_market(self, title, description, outcomes, close_time)
    }

    pub fn close_market(&mut self, market_id: U256) -> Result<(), Vec<u8>> {
        market_factory::close_market(self, market_id)
    }

    pub fn get_market(&self, market_id: U256) -> Result<Market, Vec<u8>> {
        market_factory::get_market(self, market_id)
    }

    // Betting functions
    #[payable]
    pub fn place_bet(&mut self, market_id: U256, outcome: u8) -> Result<(), Vec<u8>> {
        betting::place_bet(self, market_id, outcome)
    }

    pub fn get_user_bet(&self, market_id: U256, user: Address) -> Result<Bet, Vec<u8>> {
        betting::get_user_bet(self, market_id, user)
    }

    pub fn get_outcome_pool(&self, market_id: U256, outcome: u8) -> Result<U256, Vec<u8>> {
        betting::get_outcome_pool(self, market_id, outcome)
    }

    // Sentiment Scorer functions
    pub fn update_sentiment(&mut self, market_id: U256, score: i64) -> Result<(), Vec<u8>> {
        sentiment_scorer::update_sentiment(self, market_id, score)
    }

    pub fn get_sentiment(&self, market_id: U256) -> Result<i64, Vec<u8>> {
        sentiment_scorer::get_sentiment(self, market_id)
    }

    // Resolution functions
    pub fn resolve_market(&mut self, market_id: U256, winning_outcome: u8) -> Result<(), Vec<u8>> {
        resolution::resolve_market(self, market_id, winning_outcome)
    }

    pub fn get_resolution(&self, market_id: U256) -> Result<Resolution, Vec<u8>> {
        resolution::get_resolution(self, market_id)
    }

    pub fn calculate_payout(&self, market_id: U256, user: Address) -> Result<U256, Vec<u8>> {
        resolution::calculate_payout(self, market_id, user)
    }

    // Internal helper
    fn only_owner(&self) -> Result<(), Vec<u8>> {
        if msg::sender() != self.owner.get() {
            return Err(b"Not owner".to_vec());
        }
        Ok(())
    }
}
