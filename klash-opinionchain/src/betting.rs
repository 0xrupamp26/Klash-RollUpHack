use crate::{KlashOpinionChain, events::*, types::*, market_factory, storage};
use stylus_sdk::{
    alloy_primitives::{Address, U256},
    block, msg, evm,
};

/// Place a bet on a market outcome
pub fn place_bet(
    contract: &mut KlashOpinionChain,
    market_id: U256,
    outcome: u8,
) -> Result<(), Vec<u8>> {
    let bet_amount = msg::value();
    
    // Validate bet amount
    if bet_amount.is_zero() {
        return Err(b"Bet amount must be > 0".to_vec());
    }
    
    // Check if market is open
    if !market_factory::is_market_open(contract, market_id) {
        return Err(b"Market is not open".to_vec());
    }
    
    // Validate outcome
    let market = contract.markets.getter(market_id);
    let outcome_count = market.outcome_count.get();
    
    if outcome >= outcome_count {
        return Err(b"Invalid outcome".to_vec());
    }
    
    let user = msg::sender();
    let current_time = U256::from(block::timestamp());
    
    // Check if user already has a bet
    let existing_bet = contract.user_bets.getter(market_id).getter(user);
    let existing_amount = existing_bet.amount.get();
    
    if !existing_amount.is_zero() {
        return Err(b"User already has a bet on this market".to_vec());
    }
    
    // Record the bet
    let mut bet = contract.user_bets.setter(market_id).setter(user);
    bet.user.set(user);
    bet.market_id.set(market_id);
    bet.outcome.set(outcome);
    bet.amount.set(bet_amount);
    bet.timestamp.set(current_time);
    bet.claimed.set(false);
    
    // Update outcome pool
    let current_pool = contract.outcome_pools.getter(market_id).get(outcome);
    let new_pool = current_pool + bet_amount;
    contract.outcome_pools.setter(market_id).setter(outcome).set(new_pool);
    
    // Update total pool
    let mut market_setter = contract.markets.setter(market_id);
    let current_total = market_setter.total_pool.get();
    market_setter.total_pool.set(current_total + bet_amount);
    
    // Emit events
    evm::log(BetPlaced {
        market_id,
        user,
        outcome,
        amount: bet_amount,
        timestamp: current_time,
    });
    
    evm::log(PoolUpdated {
        market_id,
        outcome,
        new_total: new_pool,
    });
    
    Ok(())
}

/// Get user's bet for a market
pub fn get_user_bet(
    contract: &KlashOpinionChain,
    market_id: U256,
    user: Address,
) -> Result<Bet, Vec<u8>> {
    let bet = contract.user_bets.getter(market_id).getter(user);
    
    if bet.amount.get().is_zero() {
        return Err(b"No bet found".to_vec());
    }
    
    Ok(bet)
}

/// Get total pool for an outcome
pub fn get_outcome_pool(
    contract: &KlashOpinionChain,
    market_id: U256,
    outcome: u8,
) -> Result<U256, Vec<u8>> {
    let market = contract.markets.getter(market_id);
    
    if market.id.get().is_zero() {
        return Err(b"Market does not exist".to_vec());
    }
    
    if outcome >= market.outcome_count.get() {
        return Err(b"Invalid outcome".to_vec());
    }
    
    Ok(contract.outcome_pools.getter(market_id).get(outcome))
}

/// Get all pools for a market (helper for frontend)
pub fn get_all_pools(
    contract: &KlashOpinionChain,
    market_id: U256,
) -> Result<Vec<U256>, Vec<u8>> {
    let market = contract.markets.getter(market_id);
    let outcome_count = market.outcome_count.get();
    
    let mut pools = Vec::new();
    for i in 0..outcome_count {
        let pool = contract.outcome_pools.getter(market_id).get(i);
        pools.push(pool);
    }
    
    Ok(pools)
}
