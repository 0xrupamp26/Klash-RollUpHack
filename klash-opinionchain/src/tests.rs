#[cfg(test)]
mod tests {
    use super::*;
    use stylus_sdk::alloy_primitives::{Address, U256};

    // Note: These are simplified tests. Full Stylus testing requires
    // the stylus-sdk test framework and proper setup.

    #[test]
    fn test_market_status_conversion() {
        assert_eq!(MarketStatus::from(0), MarketStatus::Open);
        assert_eq!(MarketStatus::from(1), MarketStatus::Closed);
        assert_eq!(MarketStatus::from(2), MarketStatus::Resolved);
        
        assert_eq!(u8::from(MarketStatus::Open), 0);
        assert_eq!(u8::from(MarketStatus::Closed), 1);
        assert_eq!(u8::from(MarketStatus::Resolved), 2);
    }

    #[test]
    fn test_calculate_fee() {
        use crate::storage::calculate_fee;
        
        let amount = U256::from(10000);
        let fee_bps = U256::from(250); // 2.5%
        
        let fee = calculate_fee(amount, fee_bps);
        assert_eq!(fee, U256::from(250)); // 2.5% of 10000 = 250
    }

    #[test]
    fn test_calculate_share() {
        use crate::storage::calculate_share;
        
        let bet_amount = U256::from(2000);
        let outcome_pool = U256::from(4000);
        let total_pool = U256::from(10000);
        
        let share = calculate_share(bet_amount, outcome_pool, total_pool);
        // (2000 / 4000) * 10000 = 5000
        assert_eq!(share, U256::from(5000));
    }

    #[test]
    fn test_calculate_share_zero_pool() {
        use crate::storage::calculate_share;
        
        let bet_amount = U256::from(1000);
        let outcome_pool = U256::ZERO;
        let total_pool = U256::from(10000);
        
        let share = calculate_share(bet_amount, outcome_pool, total_pool);
        assert_eq!(share, U256::ZERO);
    }
}
