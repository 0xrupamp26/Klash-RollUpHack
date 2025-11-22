// Storage helper functions and utilities
// This module provides convenience functions for accessing storage

use stylus_sdk::alloy_primitives::U256;

/// Convert i64 to I256-like representation using U256
pub fn i64_to_u256(value: i64) -> U256 {
    if value >= 0 {
        U256::from(value as u64)
    } else {
        // For negative numbers, we use two's complement representation
        // This is a simplified version - in production you'd want proper I256 type
        U256::from(0) // Placeholder - would need proper signed int handling
    }
}

/// Convert U256 to i64 (with bounds checking)
pub fn u256_to_i64(value: U256) -> i64 {
    // Simplified conversion - assumes value fits in i64
    let as_u64 = value.try_into().unwrap_or(0u64);
    as_u64 as i64
}

/// Calculate percentage with basis points
pub fn calculate_fee(amount: U256, fee_bps: U256) -> U256 {
    // fee_bps is in basis points (1 bps = 0.01%)
    // Formula: (amount * fee_bps) / 10000
    amount.saturating_mul(fee_bps) / U256::from(10000)
}

/// Calculate payout share for a winner
pub fn calculate_share(
    bet_amount: U256,
    outcome_pool: U256,
    total_pool: U256,
) -> U256 {
    if outcome_pool.is_zero() {
        return U256::ZERO;
    }
    
    // Winner gets: (bet_amount / outcome_pool) * total_pool
    // This gives proportional share of the total pool
    bet_amount.saturating_mul(total_pool) / outcome_pool
}
