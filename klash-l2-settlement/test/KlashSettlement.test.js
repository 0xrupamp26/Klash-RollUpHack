const { expect } = require("chai");
const { ethers } = require("hardhat");

describe("KlashSettlement", function () {
    let settlement;
    let owner;
    let feeCollector;
    let user1;
    let user2;
    let user3;

    const MARKET_ID = 1;
    const WINNING_OUTCOME = 0;
    const TOTAL_POOL = ethers.utils.parseEther("10");
    const WINNING_POOL = ethers.utils.parseEther("4");
    const PROTOCOL_FEE_BPS = 250; // 2.5%

    beforeEach(async function () {
        [owner, feeCollector, user1, user2, user3] = await ethers.getSigners();

        const KlashSettlement = await ethers.getContractFactory("KlashSettlement");
        settlement = await KlashSettlement.deploy(
            owner.address, // L3 address (placeholder)
            feeCollector.address,
            PROTOCOL_FEE_BPS
        );
        await settlement.deployed();
    });

    describe("Deployment", function () {
        it("Should set the correct owner", async function () {
            expect(await settlement.owner()).to.equal(owner.address);
        });

        it("Should set the correct fee collector", async function () {
            expect(await settlement.feeCollector()).to.equal(feeCollector.address);
        });

        it("Should set the correct protocol fee", async function () {
            expect(await settlement.protocolFeeBps()).to.equal(PROTOCOL_FEE_BPS);
        });
    });

    describe("Admin Functions", function () {
        it("Should allow owner to update protocol fee", async function () {
            const newFee = 300;
            await settlement.setProtocolFee(newFee);
            expect(await settlement.protocolFeeBps()).to.equal(newFee);
        });

        it("Should reject protocol fee > 10%", async function () {
            await expect(settlement.setProtocolFee(1001)).to.be.revertedWith(
                "Fee too high"
            );
        });

        it("Should allow owner to update fee collector", async function () {
            await settlement.setFeeCollector(user1.address);
            expect(await settlement.feeCollector()).to.equal(user1.address);
        });

        it("Should allow owner to pause/unpause", async function () {
            await settlement.pause();
            expect(await settlement.paused()).to.be.true;

            await settlement.unpause();
            expect(await settlement.paused()).to.be.false;
        });
    });

    describe("Bet Registration", function () {
        it("Should register a bet", async function () {
            const betAmount = ethers.utils.parseEther("1");
            const outcome = 0;

            await settlement.registerBet(MARKET_ID, user1.address, outcome, betAmount);

            const [amount, userOutcome] = await settlement.getUserBet(
                MARKET_ID,
                user1.address
            );
            expect(amount).to.equal(betAmount);
            expect(userOutcome).to.equal(outcome);
        });

        it("Should emit BetRegistered event", async function () {
            const betAmount = ethers.utils.parseEther("1");
            const outcome = 0;

            await expect(
                settlement.registerBet(MARKET_ID, user1.address, outcome, betAmount)
            )
                .to.emit(settlement, "BetRegistered")
                .withArgs(MARKET_ID, user1.address, outcome, betAmount);
        });

        it("Should reject duplicate bet registration", async function () {
            const betAmount = ethers.utils.parseEther("1");
            const outcome = 0;

            await settlement.registerBet(MARKET_ID, user1.address, outcome, betAmount);

            await expect(
                settlement.registerBet(MARKET_ID, user1.address, outcome, betAmount)
            ).to.be.revertedWith("Bet already registered");
        });
    });

    describe("Resolution Submission", function () {
        it("Should submit a valid resolution", async function () {
            const resolvedAt = Math.floor(Date.now() / 1000);
            const proofHash = ethers.utils.keccak256(
                ethers.utils.defaultAbiCoder.encode(
                    ["uint256", "uint8", "uint256", "uint256"],
                    [MARKET_ID, WINNING_OUTCOME, TOTAL_POOL, resolvedAt]
                )
            );

            await settlement.submitResolution(
                MARKET_ID,
                WINNING_OUTCOME,
                TOTAL_POOL,
                WINNING_POOL,
                proofHash,
                resolvedAt
            );

            const resolution = await settlement.getResolution(MARKET_ID);
            expect(resolution.marketId).to.equal(MARKET_ID);
            expect(resolution.winningOutcome).to.equal(WINNING_OUTCOME);
            expect(resolution.totalPool).to.equal(TOTAL_POOL);
            expect(resolution.finalized).to.be.true;
        });

        it("Should reject invalid proof hash", async function () {
            const resolvedAt = Math.floor(Date.now() / 1000);
            const invalidProofHash = ethers.utils.keccak256(
                ethers.utils.toUtf8Bytes("invalid")
            );

            await expect(
                settlement.submitResolution(
                    MARKET_ID,
                    WINNING_OUTCOME,
                    TOTAL_POOL,
                    WINNING_POOL,
                    invalidProofHash,
                    resolvedAt
                )
            ).to.be.revertedWith("Invalid proof");
        });

        it("Should reject duplicate resolution", async function () {
            const resolvedAt = Math.floor(Date.now() / 1000);
            const proofHash = ethers.utils.keccak256(
                ethers.utils.defaultAbiCoder.encode(
                    ["uint256", "uint8", "uint256", "uint256"],
                    [MARKET_ID, WINNING_OUTCOME, TOTAL_POOL, resolvedAt]
                )
            );

            await settlement.submitResolution(
                MARKET_ID,
                WINNING_OUTCOME,
                TOTAL_POOL,
                WINNING_POOL,
                proofHash,
                resolvedAt
            );

            await expect(
                settlement.submitResolution(
                    MARKET_ID,
                    WINNING_OUTCOME,
                    TOTAL_POOL,
                    WINNING_POOL,
                    proofHash,
                    resolvedAt
                )
            ).to.be.revertedWith("Already resolved");
        });
    });

    describe("Claiming Winnings", function () {
        beforeEach(async function () {
            // Register bets
            await settlement.registerBet(
                MARKET_ID,
                user1.address,
                WINNING_OUTCOME,
                ethers.utils.parseEther("2")
            );
            await settlement.registerBet(
                MARKET_ID,
                user2.address,
                WINNING_OUTCOME,
                ethers.utils.parseEther("2")
            );
            await settlement.registerBet(
                MARKET_ID,
                user3.address,
                1, // Losing outcome
                ethers.utils.parseEther("6")
            );

            // Submit resolution
            const resolvedAt = Math.floor(Date.now() / 1000);
            const proofHash = ethers.utils.keccak256(
                ethers.utils.defaultAbiCoder.encode(
                    ["uint256", "uint8", "uint256", "uint256"],
                    [MARKET_ID, WINNING_OUTCOME, TOTAL_POOL, resolvedAt]
                )
            );

            await settlement.submitResolution(
                MARKET_ID,
                WINNING_OUTCOME,
                TOTAL_POOL,
                WINNING_POOL,
                proofHash,
                resolvedAt
            );

            // Fund contract
            await owner.sendTransaction({
                to: settlement.address,
                value: TOTAL_POOL,
            });
        });

        it("Should allow winner to claim", async function () {
            const balanceBefore = await user1.getBalance();

            const tx = await settlement.connect(user1).claimWinnings(MARKET_ID);
            const receipt = await tx.wait();
            const gasUsed = receipt.gasUsed.mul(receipt.effectiveGasPrice);

            const balanceAfter = await user1.getBalance();

            // User should receive their share minus fees and gas
            expect(balanceAfter).to.be.gt(balanceBefore.sub(gasUsed));
        });

        it("Should emit WinningsClaimed event", async function () {
            await expect(settlement.connect(user1).claimWinnings(MARKET_ID))
                .to.emit(settlement, "WinningsClaimed")
                .withArgs(MARKET_ID, user1.address, ethers.utils.anyValue, ethers.utils.anyValue);
        });

        it("Should reject double claim", async function () {
            await settlement.connect(user1).claimWinnings(MARKET_ID);

            await expect(
                settlement.connect(user1).claimWinnings(MARKET_ID)
            ).to.be.revertedWith("Already claimed");
        });

        it("Should reject claim from loser", async function () {
            await expect(
                settlement.connect(user3).claimWinnings(MARKET_ID)
            ).to.be.revertedWith("Not a winner");
        });

        it("Should accumulate protocol fees", async function () {
            await settlement.connect(user1).claimWinnings(MARKET_ID);
            await settlement.connect(user2).claimWinnings(MARKET_ID);

            const totalFees = await settlement.totalFeesCollected();
            expect(totalFees).to.be.gt(0);
        });
    });

    describe("Fee Withdrawal", function () {
        beforeEach(async function () {
            // Setup and claim to accumulate fees
            await settlement.registerBet(
                MARKET_ID,
                user1.address,
                WINNING_OUTCOME,
                ethers.utils.parseEther("4")
            );

            const resolvedAt = Math.floor(Date.now() / 1000);
            const proofHash = ethers.utils.keccak256(
                ethers.utils.defaultAbiCoder.encode(
                    ["uint256", "uint8", "uint256", "uint256"],
                    [MARKET_ID, WINNING_OUTCOME, TOTAL_POOL, resolvedAt]
                )
            );

            await settlement.submitResolution(
                MARKET_ID,
                WINNING_OUTCOME,
                TOTAL_POOL,
                WINNING_POOL,
                proofHash,
                resolvedAt
            );

            await owner.sendTransaction({
                to: settlement.address,
                value: TOTAL_POOL,
            });

            await settlement.connect(user1).claimWinnings(MARKET_ID);
        });

        it("Should allow fee collector to withdraw fees", async function () {
            const balanceBefore = await feeCollector.getBalance();
            const feesCollected = await settlement.totalFeesCollected();

            const tx = await settlement.connect(feeCollector).withdrawFees();
            const receipt = await tx.wait();
            const gasUsed = receipt.gasUsed.mul(receipt.effectiveGasPrice);

            const balanceAfter = await feeCollector.getBalance();

            expect(balanceAfter).to.equal(
                balanceBefore.add(feesCollected).sub(gasUsed)
            );
        });

        it("Should reset totalFeesCollected after withdrawal", async function () {
            await settlement.connect(feeCollector).withdrawFees();
            expect(await settlement.totalFeesCollected()).to.equal(0);
        });

        it("Should reject withdrawal from non-fee-collector", async function () {
            await expect(
                settlement.connect(user1).withdrawFees()
            ).to.be.revertedWith("Not fee collector");
        });
    });

    describe("Payout Calculation", function () {
        it("Should calculate correct payout", async function () {
            const betAmount = ethers.utils.parseEther("2");
            const winningPool = ethers.utils.parseEther("4");
            const totalPool = ethers.utils.parseEther("10");

            const payout = await settlement.calculatePayout(
                betAmount,
                winningPool,
                totalPool
            );

            // Expected: (2 / 4) * 10 = 5 ETH
            expect(payout).to.equal(ethers.utils.parseEther("5"));
        });

        it("Should return 0 for zero winning pool", async function () {
            const payout = await settlement.calculatePayout(
                ethers.utils.parseEther("1"),
                0,
                ethers.utils.parseEther("10")
            );

            expect(payout).to.equal(0);
        });
    });
});
