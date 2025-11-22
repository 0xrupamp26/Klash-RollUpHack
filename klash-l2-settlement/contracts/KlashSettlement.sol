// SPDX-License-Identifier: MIT
pragma solidity ^0.8.20;

import "@openzeppelin/contracts/access/Ownable.sol";
import "@openzeppelin/contracts/security/ReentrancyGuard.sol";
import "@openzeppelin/contracts/security/Pausable.sol";

/**
 * @title KlashSettlement
 * @notice Settlement contract for Klash opinion markets on Arbitrum One L2
 * @dev Accepts cross-chain proofs from L3 OpinionChain and handles payouts
 */
contract KlashSettlement is Ownable, ReentrancyGuard, Pausable {
    
    // ============ Structs ============
    
    struct Resolution {
        uint256 marketId;
        uint8 winningOutcome;
        uint256 totalPool;
        uint256 winningPool;
        bytes32 proofHash;
        uint256 resolvedAt;
        bool finalized;
    }
    
    struct Claim {
        address user;
        uint256 marketId;
        uint256 amount;
        bool claimed;
    }
    
    // ============ State Variables ============
    
    /// @notice L3 OpinionChain contract address (for verification)
    address public opinionChainL3;
    
    /// @notice Protocol fee in basis points (e.g., 250 = 2.5%)
    uint256 public protocolFeeBps;
    
    /// @notice Fee collector address
    address public feeCollector;
    
    /// @notice Market ID => Resolution data
    mapping(uint256 => Resolution) public resolutions;
    
    /// @notice Market ID => User => Claim data
    mapping(uint256 => mapping(address => Claim)) public claims;
    
    /// @notice Market ID => User => Bet amount
    mapping(uint256 => mapping(address => uint256)) public userBets;
    
    /// @notice Market ID => User => Outcome
    mapping(uint256 => mapping(address => uint8)) public userOutcomes;
    
    /// @notice Total fees collected
    uint256 public totalFeesCollected;
    
    // ============ Events ============
    
    event ResolutionSubmitted(
        uint256 indexed marketId,
        uint8 winningOutcome,
        uint256 totalPool,
        bytes32 proofHash,
        uint256 resolvedAt
    );
    
    event BetRegistered(
        uint256 indexed marketId,
        address indexed user,
        uint8 outcome,
        uint256 amount
    );
    
    event WinningsClaimed(
        uint256 indexed marketId,
        address indexed user,
        uint256 amount,
        uint256 fee
    );
    
    event ProtocolFeeUpdated(uint256 oldFee, uint256 newFee);
    
    event FeeCollectorUpdated(address oldCollector, address newCollector);
    
    event FeesWithdrawn(address indexed collector, uint256 amount);
    
    // ============ Constructor ============
    
    constructor(
        address _opinionChainL3,
        address _feeCollector,
        uint256 _protocolFeeBps
    ) {
        require(_opinionChainL3 != address(0), "Invalid L3 address");
        require(_feeCollector != address(0), "Invalid fee collector");
        require(_protocolFeeBps <= 1000, "Fee too high"); // Max 10%
        
        opinionChainL3 = _opinionChainL3;
        feeCollector = _feeCollector;
        protocolFeeBps = _protocolFeeBps;
    }
    
    // ============ Admin Functions ============
    
    /**
     * @notice Update protocol fee
     * @param _newFeeBps New fee in basis points
     */
    function setProtocolFee(uint256 _newFeeBps) external onlyOwner {
        require(_newFeeBps <= 1000, "Fee too high");
        uint256 oldFee = protocolFeeBps;
        protocolFeeBps = _newFeeBps;
        emit ProtocolFeeUpdated(oldFee, _newFeeBps);
    }
    
    /**
     * @notice Update fee collector address
     * @param _newCollector New fee collector address
     */
    function setFeeCollector(address _newCollector) external onlyOwner {
        require(_newCollector != address(0), "Invalid address");
        address oldCollector = feeCollector;
        feeCollector = _newCollector;
        emit FeeCollectorUpdated(oldCollector, _newCollector);
    }
    
    /**
     * @notice Update L3 OpinionChain address
     * @param _newL3Address New L3 contract address
     */
    function setOpinionChainL3(address _newL3Address) external onlyOwner {
        require(_newL3Address != address(0), "Invalid address");
        opinionChainL3 = _newL3Address;
    }
    
    /**
     * @notice Pause the contract
     */
    function pause() external onlyOwner {
        _pause();
    }
    
    /**
     * @notice Unpause the contract
     */
    function unpause() external onlyOwner {
        _unpause();
    }
    
    // ============ Core Functions ============
    
    /**
     * @notice Register a user's bet from L3 (called by relayer/bridge)
     * @param marketId Market ID
     * @param user User address
     * @param outcome Outcome user bet on
     * @param amount Bet amount
     */
    function registerBet(
        uint256 marketId,
        address user,
        uint8 outcome,
        uint256 amount
    ) external onlyOwner {
        require(user != address(0), "Invalid user");
        require(amount > 0, "Invalid amount");
        require(userBets[marketId][user] == 0, "Bet already registered");
        
        userBets[marketId][user] = amount;
        userOutcomes[marketId][user] = outcome;
        
        emit BetRegistered(marketId, user, outcome, amount);
    }
    
    /**
     * @notice Submit market resolution from L3
     * @param marketId Market ID
     * @param winningOutcome Winning outcome
     * @param totalPool Total pool amount
     * @param winningPool Winning outcome pool
     * @param proofHash Proof hash from L3
     * @param resolvedAt Resolution timestamp
     */
    function submitResolution(
        uint256 marketId,
        uint8 winningOutcome,
        uint256 totalPool,
        uint256 winningPool,
        bytes32 proofHash,
        uint256 resolvedAt
    ) external onlyOwner {
        require(!resolutions[marketId].finalized, "Already resolved");
        require(totalPool > 0, "Invalid pool");
        require(winningPool > 0, "Invalid winning pool");
        require(winningPool <= totalPool, "Invalid pool amounts");
        
        // Verify proof hash
        bytes32 computedHash = keccak256(
            abi.encodePacked(marketId, winningOutcome, totalPool, resolvedAt)
        );
        require(computedHash == proofHash, "Invalid proof");
        
        resolutions[marketId] = Resolution({
            marketId: marketId,
            winningOutcome: winningOutcome,
            totalPool: totalPool,
            winningPool: winningPool,
            proofHash: proofHash,
            resolvedAt: resolvedAt,
            finalized: true
        });
        
        emit ResolutionSubmitted(
            marketId,
            winningOutcome,
            totalPool,
            proofHash,
            resolvedAt
        );
    }
    
    /**
     * @notice Claim winnings for a resolved market
     * @param marketId Market ID to claim from
     */
    function claimWinnings(uint256 marketId) 
        external 
        nonReentrant 
        whenNotPaused 
    {
        address user = msg.sender;
        
        // Check if market is resolved
        Resolution memory resolution = resolutions[marketId];
        require(resolution.finalized, "Market not resolved");
        
        // Check if user has already claimed
        require(!claims[marketId][user].claimed, "Already claimed");
        
        // Check if user has a bet
        uint256 betAmount = userBets[marketId][user];
        require(betAmount > 0, "No bet found");
        
        // Check if user bet on winning outcome
        uint8 userOutcome = userOutcomes[marketId][user];
        require(userOutcome == resolution.winningOutcome, "Not a winner");
        
        // Calculate payout
        uint256 payout = calculatePayout(
            betAmount,
            resolution.winningPool,
            resolution.totalPool
        );
        
        require(payout > 0, "No payout");
        
        // Calculate fee
        uint256 fee = (payout * protocolFeeBps) / 10000;
        uint256 netPayout = payout - fee;
        
        // Mark as claimed
        claims[marketId][user] = Claim({
            user: user,
            marketId: marketId,
            amount: netPayout,
            claimed: true
        });
        
        // Update total fees
        totalFeesCollected += fee;
        
        // Transfer payout
        (bool success, ) = payable(user).call{value: netPayout}("");
        require(success, "Transfer failed");
        
        emit WinningsClaimed(marketId, user, netPayout, fee);
    }
    
    /**
     * @notice Withdraw collected fees
     */
    function withdrawFees() external nonReentrant {
        require(msg.sender == feeCollector, "Not fee collector");
        require(totalFeesCollected > 0, "No fees to withdraw");
        
        uint256 amount = totalFeesCollected;
        totalFeesCollected = 0;
        
        (bool success, ) = payable(feeCollector).call{value: amount}("");
        require(success, "Transfer failed");
        
        emit FeesWithdrawn(feeCollector, amount);
    }
    
    // ============ View Functions ============
    
    /**
     * @notice Calculate payout for a winning bet
     * @param betAmount User's bet amount
     * @param winningPool Total winning pool
     * @param totalPool Total market pool
     * @return Payout amount before fees
     */
    function calculatePayout(
        uint256 betAmount,
        uint256 winningPool,
        uint256 totalPool
    ) public pure returns (uint256) {
        if (winningPool == 0) return 0;
        return (betAmount * totalPool) / winningPool;
    }
    
    /**
     * @notice Get resolution data for a market
     * @param marketId Market ID
     * @return Resolution data
     */
    function getResolution(uint256 marketId) 
        external 
        view 
        returns (Resolution memory) 
    {
        return resolutions[marketId];
    }
    
    /**
     * @notice Check if user has claimed winnings
     * @param marketId Market ID
     * @param user User address
     * @return Whether user has claimed
     */
    function hasClaimed(uint256 marketId, address user) 
        external 
        view 
        returns (bool) 
    {
        return claims[marketId][user].claimed;
    }
    
    /**
     * @notice Get user's bet info
     * @param marketId Market ID
     * @param user User address
     * @return amount Bet amount
     * @return outcome Bet outcome
     */
    function getUserBet(uint256 marketId, address user) 
        external 
        view 
        returns (uint256 amount, uint8 outcome) 
    {
        return (userBets[marketId][user], userOutcomes[marketId][user]);
    }
    
    // ============ Receive Function ============
    
    /// @notice Accept ETH deposits for payouts
    receive() external payable {}
}
