use crate::{KlashOpinionChain, events::*, types::*};
use stylus_sdk::{
    alloy_primitives::{Address, U256},
    block, msg, evm,
};

/// Create a new prediction market
pub fn create_market(
    contract: &mut KlashOpinionChain,
    title: String,
    description: String,
    outcomes: Vec<String>,
    close_time: U256,
) -> Result<U256, Vec<u8>> {
    // Validate inputs
    if title.is_empty() || description.is_empty() {
        return Err(b"Invalid title or description".to_vec());
    }
    
    if outcomes.len() < 2 || outcomes.len() > 10 {
        return Err(b"Must have 2-10 outcomes".to_vec());
    }
    
    let current_time = U256::from(block::timestamp());
    if close_time <= current_time {
        return Err(b"Close time must be in future".to_vec());
    }
    
    // Increment market counter
    let market_id = contract.market_counter.get() + U256::from(1);
    contract.market_counter.set(market_id);
    
    // Create market
    let mut market = contract.markets.setter(market_id);
    market.id.set(market_id);
    market.title.set_str(&title);
    market.description.set_str(&description);
    market.creator.set(msg::sender());
    market.created_at.set(current_time);
    market.close_time.set(close_time);
    market.status.set(MarketStatus::Open as u8);
    market.outcome_count.set(outcomes.len() as u8);
    market.total_pool.set(U256::ZERO);
    
    // Initialize outcome pools to zero
    for i in 0..outcomes.len() {
        contract.outcome_pools
            .setter(market_id)
            .setter(i as u8)
            .set(U256::ZERO);
    }
    
    // Emit event
    evm::log(MarketCreated {
        market_id,
        creator: msg::sender(),
        title,
        close_time,
        outcome_count: outcomes.len() as u8,
    });
    
    Ok(market_id)
}

/// Close a market to new bets (owner or creator only)
pub fn close_market(
    contract: &mut KlashOpinionChain,
    market_id: U256,
) -> Result<(), Vec<u8>> {
    let market = contract.markets.getter(market_id);
    let market_status = market.status.get();
    
    if market_status != (MarketStatus::Open as u8) {
        return Err(b"Market not open".to_vec());
    }
    
    let caller = msg::sender();
    let owner = contract.owner.get();
    let creator = market.creator.get();
    
    if caller != owner && caller != creator {
        return Err(b"Not authorized".to_vec());
    }
    
    // Update status
    contract.markets.setter(market_id).status.set(MarketStatus::Closed as u8);
    
    // Emit event
    evm::log(MarketClosed {
        market_id,
        closed_at: U256::from(block::timestamp()),
    });
    
    Ok(())
}

/// Get market details
pub fn get_market(
    contract: &KlashOpinionChain,
    market_id: U256,
) -> Result<Market, Vec<u8>> {
    let market = contract.markets.getter(market_id);
    
    // Check if market exists
    if market.id.get().is_zero() {
        return Err(b"Market does not exist".to_vec());
    }
    
    Ok(market)
}

/// Check if market is open for betting
pub fn is_market_open(contract: &KlashOpinionChain, market_id: U256) -> bool {
    let market = contract.markets.getter(market_id);
    let status = market.status.get();
    let close_time = market.close_time.get();
    let current_time = U256::from(block::timestamp());
    
    status == (MarketStatus::Open as u8) && current_time < close_time
}
