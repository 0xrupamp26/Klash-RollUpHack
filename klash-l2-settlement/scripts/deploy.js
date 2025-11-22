const hre = require("hardhat");

async function main() {
    console.log("Deploying KlashSettlement contract to Arbitrum...");

    // Get deployer account
    const [deployer] = await hre.ethers.getSigners();
    console.log("Deploying with account:", deployer.address);
    console.log("Account balance:", (await deployer.getBalance()).toString());

    // Deploy parameters
    const opinionChainL3 = process.env.L3_CONTRACT_ADDRESS || "0x0000000000000000000000000000000000000000";
    const feeCollector = process.env.FEE_COLLECTOR || deployer.address;
    const protocolFeeBps = 250; // 2.5%

    console.log("\nDeployment parameters:");
    console.log("- L3 OpinionChain:", opinionChainL3);
    console.log("- Fee Collector:", feeCollector);
    console.log("- Protocol Fee:", protocolFeeBps, "bps (2.5%)");

    // Deploy contract
    const KlashSettlement = await hre.ethers.getContractFactory("KlashSettlement");
    const settlement = await KlashSettlement.deploy(
        opinionChainL3,
        feeCollector,
        protocolFeeBps
    );

    await settlement.deployed();

    console.log("\n✅ KlashSettlement deployed to:", settlement.address);
    console.log("\nContract details:");
    console.log("- Network:", hre.network.name);
    console.log("- Chain ID:", hre.network.config.chainId);
    console.log("- Transaction hash:", settlement.deployTransaction.hash);

    // Wait for a few confirmations
    console.log("\nWaiting for confirmations...");
    await settlement.deployTransaction.wait(5);

    // Verify contract on Arbiscan
    if (hre.network.name !== "hardhat" && hre.network.name !== "localhost") {
        console.log("\nVerifying contract on Arbiscan...");
        try {
            await hre.run("verify:verify", {
                address: settlement.address,
                constructorArguments: [opinionChainL3, feeCollector, protocolFeeBps],
            });
            console.log("✅ Contract verified!");
        } catch (error) {
            console.log("❌ Verification failed:", error.message);
        }
    }

    // Save deployment info
    const deploymentInfo = {
        network: hre.network.name,
        chainId: hre.network.config.chainId,
        contract: "KlashSettlement",
        address: settlement.address,
        deployer: deployer.address,
        opinionChainL3,
        feeCollector,
        protocolFeeBps,
        deployedAt: new Date().toISOString(),
        transactionHash: settlement.deployTransaction.hash,
    };

    console.log("\n📝 Deployment Info:");
    console.log(JSON.stringify(deploymentInfo, null, 2));

    // Save to file
    const fs = require("fs");
    const path = require("path");
    const deploymentsDir = path.join(__dirname, "..", "deployments");

    if (!fs.existsSync(deploymentsDir)) {
        fs.mkdirSync(deploymentsDir);
    }

    const filename = `${hre.network.name}-${Date.now()}.json`;
    fs.writeFileSync(
        path.join(deploymentsDir, filename),
        JSON.stringify(deploymentInfo, null, 2)
    );

    console.log(`\n✅ Deployment info saved to: deployments/${filename}`);
}

main()
    .then(() => process.exit(0))
    .catch((error) => {
        console.error(error);
        process.exit(1);
    });
