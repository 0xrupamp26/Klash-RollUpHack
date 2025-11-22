const hre = require("hardhat");
const ethers = hre.ethers;

/**
 * Complete demo flow for Klash opinion markets
 * Shows: Create market → Place bets → Resolve → Submit to L2 → Claim winnings
 */
async function main() {
    console.log("🎮 Klash Opinion Market Demo\n");
    console.log("=".repeat(60));

    // Get signers
    const [owner, user1, user2, user3] = await ethers.getSigners();

    console.log("\n👥 Participants:");
    console.log(`Owner: ${owner.address}`);
    console.log(`User1: ${user1.address}`);
    console.log(`User2: ${user2.address}`);
    console.log(`User3: ${user3.address}`);

    // Contract addresses (update after deployment)
    const L3_CONTRACT = process.env.L3_CONTRACT_ADDRESS;
    const L2_CONTRACT = process.env.L2_CONTRACT_ADDRESS;

    if (!L2_CONTRACT) {
        console.log("\n⚠️  L2_CONTRACT_ADDRESS not set in .env");
        console.log("This demo will show the flow without actual contract calls\n");
    }

    // Demo parameters
    const MARKET_ID = 1;
    const MARKET_TITLE = "Will ETH reach $5000 by end of 2025?";
    const OUTCOMES = ["Yes", "No"];
    const CLOSE_TIME = Math.floor(Date.now() / 1000) + 86400 * 30; // 30 days

    console.log("\n" + "=".repeat(60));
    console.log("📊 STEP 1: Create Market on L3 OpinionChain");
    console.log("=".repeat(60));
    console.log(`Title: ${MARKET_TITLE}`);
    console.log(`Outcomes: ${OUTCOMES.join(", ")}`);
    console.log(`Close Time: ${new Date(CLOSE_TIME * 1000).toISOString()}`);

    // Simulated L3 transaction
    console.log("\n✅ Market created!");
    console.log(`Market ID: ${MARKET_ID}`);
    console.log(`Event: MarketCreated(${MARKET_ID}, "${MARKET_TITLE}")`);

    console.log("\n" + "=".repeat(60));
    console.log("💰 STEP 2: Users Place Bets on L3");
    console.log("=".repeat(60));

    const bets = [
        { user: "User1", address: user1.address, outcome: 0, amount: "2.0" },
        { user: "User2", address: user2.address, outcome: 0, amount: "2.0" },
        { user: "User3", address: user3.address, outcome: 1, amount: "6.0" },
    ];

    let totalPool = ethers.BigNumber.from(0);
    const pools = { 0: ethers.BigNumber.from(0), 1: ethers.BigNumber.from(0) };

    for (const bet of bets) {
        const amount = ethers.utils.parseEther(bet.amount);
        totalPool = totalPool.add(amount);
        pools[bet.outcome] = pools[bet.outcome].add(amount);

        console.log(`\n${bet.user} bets ${bet.amount} ETH on "${OUTCOMES[bet.outcome]}"`);
        console.log(`  Transaction: place_bet(${MARKET_ID}, ${bet.outcome})`);
        console.log(`  Event: BetPlaced(${MARKET_ID}, ${bet.address}, ${bet.outcome}, ${bet.amount} ETH)`);
    }

    console.log(`\n📈 Pool Status:`);
    console.log(`  Yes Pool: ${ethers.utils.formatEther(pools[0])} ETH`);
    console.log(`  No Pool: ${ethers.utils.formatEther(pools[1])} ETH`);
    console.log(`  Total Pool: ${ethers.utils.formatEther(totalPool)} ETH`);

    console.log("\n" + "=".repeat(60));
    console.log("📡 STEP 3: Update Sentiment Score (Off-chain Oracle)");
    console.log("=".repeat(60));

    const sentimentScore = 75; // Bullish sentiment
    console.log(`Sentiment Score: ${sentimentScore}/100 (Bullish)`);
    console.log(`Event: SentimentUpdated(${MARKET_ID}, ${sentimentScore})`);

    console.log("\n" + "=".repeat(60));
    console.log("🏁 STEP 4: Resolve Market on L3");
    console.log("=".repeat(60));

    const winningOutcome = 0; // "Yes" wins
    const resolvedAt = Math.floor(Date.now() / 1000);

    console.log(`Winning Outcome: "${OUTCOMES[winningOutcome]}"`);
    console.log(`Resolved At: ${new Date(resolvedAt * 1000).toISOString()}`);

    // Generate proof hash
    const proofHash = ethers.utils.keccak256(
        ethers.utils.defaultAbiCoder.encode(
            ["uint256", "uint8", "uint256", "uint256"],
            [MARKET_ID, winningOutcome, totalPool, resolvedAt]
        )
    );

    console.log(`\n🔐 Proof Hash: ${proofHash}`);
    console.log(`Event: MarketResolved(${MARKET_ID}, ${winningOutcome}, ${ethers.utils.formatEther(totalPool)} ETH, ${proofHash})`);

    console.log("\n" + "=".repeat(60));
    console.log("🌉 STEP 5: Submit Resolution to L2 Settlement Contract");
    console.log("=".repeat(60));

    if (L2_CONTRACT) {
        try {
            const settlement = await ethers.getContractAt("KlashSettlement", L2_CONTRACT);

            // Register bets on L2
            console.log("\nRegistering bets on L2...");
            for (const bet of bets) {
                const tx = await settlement.registerBet(
                    MARKET_ID,
                    bet.address,
                    bet.outcome,
                    ethers.utils.parseEther(bet.amount)
                );
                await tx.wait();
                console.log(`  ✅ Registered ${bet.user}'s bet`);
            }

            // Submit resolution
            console.log("\nSubmitting resolution proof...");
            const tx = await settlement.submitResolution(
                MARKET_ID,
                winningOutcome,
                totalPool,
                pools[winningOutcome],
                proofHash,
                resolvedAt
            );
            const receipt = await tx.wait();
            console.log(`  ✅ Resolution submitted: ${receipt.transactionHash}`);

            // Fund contract for payouts
            console.log("\nFunding settlement contract...");
            const fundTx = await owner.sendTransaction({
                to: L2_CONTRACT,
                value: totalPool,
            });
            await fundTx.wait();
            console.log(`  ✅ Funded with ${ethers.utils.formatEther(totalPool)} ETH`);

        } catch (error) {
            console.log(`  ❌ Error: ${error.message}`);
        }
    } else {
        console.log("\nSimulated L2 submission:");
        console.log(`  submitResolution(${MARKET_ID}, ${winningOutcome}, ...)`);
        console.log(`  Event: ResolutionSubmitted(${MARKET_ID}, ${winningOutcome}, ${proofHash})`);
    }

    console.log("\n" + "=".repeat(60));
    console.log("💸 STEP 6: Winners Claim Payouts on L2");
    console.log("=".repeat(60));

    const winners = bets.filter(b => b.outcome === winningOutcome);
    const winningPool = pools[winningOutcome];

    console.log(`\nWinners (bet on "${OUTCOMES[winningOutcome]}"):`);

    for (const winner of winners) {
        const betAmount = ethers.utils.parseEther(winner.amount);
        const payout = betAmount.mul(totalPool).div(winningPool);
        const fee = payout.mul(250).div(10000); // 2.5% fee
        const netPayout = payout.sub(fee);

        console.log(`\n${winner.user}:`);
        console.log(`  Bet: ${winner.amount} ETH`);
        console.log(`  Gross Payout: ${ethers.utils.formatEther(payout)} ETH`);
        console.log(`  Protocol Fee: ${ethers.utils.formatEther(fee)} ETH`);
        console.log(`  Net Payout: ${ethers.utils.formatEther(netPayout)} ETH`);
        console.log(`  ROI: ${((netPayout.sub(betAmount).mul(100).div(betAmount)).toNumber())}%`);

        if (L2_CONTRACT) {
            try {
                const settlement = await ethers.getContractAt("KlashSettlement", L2_CONTRACT);
                const signer = winner.user === "User1" ? user1 : user2;

                const claimTx = await settlement.connect(signer).claimWinnings(MARKET_ID);
                const receipt = await claimTx.wait();
                console.log(`  ✅ Claimed: ${receipt.transactionHash}`);
            } catch (error) {
                console.log(`  ❌ Claim error: ${error.message}`);
            }
        } else {
            console.log(`  📝 claimWinnings(${MARKET_ID})`);
        }
    }

    console.log(`\n❌ Loser (User3 bet on "${OUTCOMES[1]}"):`);
    console.log(`  Lost: 6.0 ETH`);
    console.log(`  Cannot claim (bet on losing outcome)`);

    console.log("\n" + "=".repeat(60));
    console.log("📊 FINAL SUMMARY");
    console.log("=".repeat(60));

    console.log(`\nMarket: ${MARKET_TITLE}`);
    console.log(`Result: "${OUTCOMES[winningOutcome]}" won`);
    console.log(`Total Pool: ${ethers.utils.formatEther(totalPool)} ETH`);
    console.log(`Winners: ${winners.length}`);
    console.log(`Protocol Fees Collected: ~${ethers.utils.formatEther(totalPool.mul(250).div(10000))} ETH`);

    console.log("\n✅ Demo Complete!\n");

    if (!L2_CONTRACT) {
        console.log("💡 To run with actual contracts:");
        console.log("   1. Deploy L3 Stylus contract");
        console.log("   2. Deploy L2 Settlement contract");
        console.log("   3. Set L2_CONTRACT_ADDRESS in .env");
        console.log("   4. Run: node scripts/demo-flow.js\n");
    }
}

main()
    .then(() => process.exit(0))
    .catch((error) => {
        console.error(error);
        process.exit(1);
    });
