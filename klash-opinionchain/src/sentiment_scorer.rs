use crate::{KlashOpinionChain, events::*, storage};
use stylus_sdk::{
    alloy_primitives::{Address, U256},
    block, msg, evm,
};

/// Update sentiment score for a market (owner only for now, can be extended to oracle)
pub fn update_sentiment(
    contract: &mut KlashOpinionChain,
    market_id: U256,
    score: i64,
) -> Result<(), Vec<u8>> {
    // Only owner or authorized oracle can update sentiment
    let caller = msg::sender();
    let owner = contract.owner.get();
    
    if caller != owner {
        return Err(b"Not authorized to update sentiment".to_vec());
    }
    
    // Validate market exists
    let market = contract.markets.getter(market_id);
    if market.id.get().is_zero() {
        return Err(b"Market does not exist".to_vec());
    }
    
    // Validate score range (-100 to +100 for sentiment)
    if score < -100 || score > 100 {
        return Err(b"Score must be between -100 and +100".to_vec());
    }
    
    // Store sentiment score as U256 (we'll encode the sign in the high bit)
    // For simplicity: store as (score + 200) to avoid negative numbers
    // This maps -100..100 to 100..300
    let encoded_score = U256::from((score + 200) as u64);
    
    contract.sentiment_scores.setter(market_id).set(encoded_score);
    
    // Emit event - for the event we use the actual score value
    // Note: Stylus events use alloy types, we'll emit as int256
    let score_for_event = if score >= 0 {
        U256::from(score as u64)
    } else {
        // For negative, we'd need I256 - for now just emit absolute value
        // In production, use proper I256 type from alloy
        U256::from((-score) as u64)
    };
    
    evm::log(SentimentUpdated {
        market_id,
        score: score_for_event.try_into().unwrap_or_default(),
        timestamp: U256::from(block::timestamp()),
    });
    
    Ok(())
}

/// Get sentiment score for a market
pub fn get_sentiment(
    contract: &KlashOpinionChain,
    market_id: U256,
) -> Result<i64, Vec<u8>> {
    let market = contract.markets.getter(market_id);
    if market.id.get().is_zero() {
        return Err(b"Market does not exist".to_vec());
    }
    
    let encoded_score = contract.sentiment_scores.get(market_id);
    
    // Decode: subtract 200 to get back to -100..100 range
    let score_u64: u64 = encoded_score.try_into().unwrap_or(200);
    let score = (score_u64 as i64) - 200;
    
    Ok(score)
}

/// Batch update sentiments for multiple markets (gas optimization)
pub fn batch_update_sentiments(
    contract: &mut KlashOpinionChain,
    market_ids: Vec<U256>,
    scores: Vec<i64>,
) -> Result<(), Vec<u8>> {
    if market_ids.len() != scores.len() {
        return Err(b"Mismatched array lengths".to_vec());
    }
    
    let caller = msg::sender();
    let owner = contract.owner.get();
    
    if caller != owner {
        return Err(b"Not authorized".to_vec());
    }
    
    for i in 0..market_ids.len() {
        update_sentiment(contract, market_ids[i], scores[i])?;
    }
    
    Ok(())
}
