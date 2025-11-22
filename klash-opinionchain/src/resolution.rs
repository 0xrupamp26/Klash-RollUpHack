use crate::{KlashOpinionChain, events::*, types::*, storage};
use stylus_sdk::{
    alloy_primitives::{Address, U256, B256, keccak256},
    block, msg, evm,
};
use alloc::vec::Vec;

/// Resolve a market with the winning outcome
pub fn resolve_market(
    contract: &mut KlashOpinionChain,
    market_id: U256,
    winning_outcome: u8,
) -> Result<(), Vec<u8>> {
    // Only owner can resolve markets (can be extended to oracle/DAO)
    let caller = msg::sender();
    let owner = contract.owner.get();
    
    if caller != owner {
        return Err(b"Not authorized to resolve".to_vec());
    }
    
    // Get market
    let market = contract.markets.getter(market_id);
    
    if market.id.get().is_zero() {
        return Err(b"Market does not exist".to_vec());
    }
    
    let status = market.status.get();
    if status == (MarketStatus::Resolved as u8) {
        return Err(b"Market already resolved".to_vec());
    }
    
    // Validate winning outcome
    let outcome_count = market.outcome_count.get();
    if winning_outcome >= outcome_count {
        return Err(b"Invalid winning outcome".to_vec());
    }
    
    let current_time = U256::from(block::timestamp());
    let total_pool = market.total_pool.get();
    
    // Generate proof hash for L2 verification
    // Hash: keccak256(market_id, winning_outcome, total_pool, timestamp)
    let mut proof_data = Vec::new();
    proof_data.extend_from_slice(&market_id.to_be_bytes::<32>());
    proof_data.push(winning_outcome);
    proof_data.extend_from_slice(&total_pool.to_be_bytes::<32>());
    proof_data.extend_from_slice(&current_time.to_be_bytes::<32>());
    
    let proof_hash = keccak256(&proof_data);
    
    // Store resolution
    let mut resolution = contract.resolutions.setter(market_id);
    resolution.market_id.set(market_id);
    resolution.winning_outcome.set(winning_outcome);
    resolution.resolved_at.set(current_time);
    resolution.proof_hash.set(proof_hash);
    resolution.finalized.set(true);
    
    // Update market status
    contract.markets.setter(market_id).status.set(MarketStatus::Resolved as u8);
    
    // Emit resolution event with proof
    evm::log(MarketResolved {
        market_id,
        winning_outcome,
        total_pool,
        proof_hash,
        resolved_at: current_time,
    });
    
    Ok(())
}

/// Get resolution data for a market
pub fn get_resolution(
    contract: &KlashOpinionChain,
    market_id: U256,
) -> Result<Resolution, Vec<u8>> {
    let resolution = contract.resolutions.getter(market_id);
    
    if !resolution.finalized.get() {
        return Err(b"Market not resolved".to_vec());
    }
    
    Ok(resolution)
}

/// Calculate payout for a user (doesn't transfer, just calculates)
pub fn calculate_payout(
    contract: &KlashOpinionChain,
    market_id: U256,
    user: Address,
) -> Result<U256, Vec<u8>> {
    // Check if market is resolved
    let resolution = contract.resolutions.getter(market_id);
    if !resolution.finalized.get() {
        return Err(b"Market not resolved".to_vec());
    }
    
    // Get user's bet
    let bet = contract.user_bets.getter(market_id).getter(user);
    let bet_amount = bet.amount.get();
    
    if bet_amount.is_zero() {
        return Err(b"No bet found".to_vec());
    }
    
    // Check if user bet on winning outcome
    let winning_outcome = resolution.winning_outcome.get();
    let user_outcome = bet.outcome.get();
    
    if user_outcome != winning_outcome {
        return Ok(U256::ZERO); // User lost
    }
    
    // Calculate payout
    let market = contract.markets.getter(market_id);
    let total_pool = market.total_pool.get();
    let winning_pool = contract.outcome_pools.getter(market_id).get(winning_outcome);
    
    if winning_pool.is_zero() {
        return Ok(U256::ZERO);
    }
    
    // Calculate user's share: (bet_amount / winning_pool) * total_pool
    let payout = storage::calculate_share(bet_amount, winning_pool, total_pool);
    
    // Subtract protocol fee
    let fee_bps = contract.protocol_fee_bps.get();
    let fee = storage::calculate_fee(payout, fee_bps);
    let net_payout = payout.saturating_sub(fee);
    
    Ok(net_payout)
}

/// Verify proof hash (for L2 contract to call)
pub fn verify_proof(
    market_id: U256,
    winning_outcome: u8,
    total_pool: U256,
    resolved_at: U256,
    provided_hash: B256,
) -> bool {
    let mut proof_data = Vec::new();
    proof_data.extend_from_slice(&market_id.to_be_bytes::<32>());
    proof_data.push(winning_outcome);
    proof_data.extend_from_slice(&total_pool.to_be_bytes::<32>());
    proof_data.extend_from_slice(&resolved_at.to_be_bytes::<32>());
    
    let computed_hash = keccak256(&proof_data);
    
    computed_hash == provided_hash
}

/// Get winning pool and total pool for a market (helper for payout calculations)
pub fn get_payout_info(
    contract: &KlashOpinionChain,
    market_id: U256,
) -> Result<(u8, U256, U256), Vec<u8>> {
    let resolution = contract.resolutions.getter(market_id);
    if !resolution.finalized.get() {
        return Err(b"Market not resolved".to_vec());
    }
    
    let winning_outcome = resolution.winning_outcome.get();
    let market = contract.markets.getter(market_id);
    let total_pool = market.total_pool.get();
    let winning_pool = contract.outcome_pools.getter(market_id).get(winning_outcome);
    
    Ok((winning_outcome, winning_pool, total_pool))
}
