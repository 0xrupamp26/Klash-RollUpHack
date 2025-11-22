#!/bin/bash

# Klash Build Verification Script
# Checks that all contracts compile successfully

set -e  # Exit on error

echo "🔍 Klash Build Verification"
echo "=============================="
echo ""

# Colors for output
GREEN='\033[0;32m'
RED='\033[0;31m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

# Check Rust installation
echo "📦 Checking Rust installation..."
if ! command -v cargo &> /dev/null; then
    echo -e "${RED}❌ Rust not installed${NC}"
    echo "Install from: https://rustup.rs/"
    exit 1
fi
echo -e "${GREEN}✅ Rust installed: $(rustc --version)${NC}"

# Check WASM target
echo ""
echo "📦 Checking WASM target..."
if ! rustup target list | grep -q "wasm32-unknown-unknown (installed)"; then
    echo -e "${YELLOW}⚠️  WASM target not installed. Installing...${NC}"
    rustup target add wasm32-unknown-unknown
fi
echo -e "${GREEN}✅ WASM target available${NC}"

# Check cargo-stylus
echo ""
echo "📦 Checking cargo-stylus..."
if ! command -v cargo-stylus &> /dev/null; then
    echo -e "${YELLOW}⚠️  cargo-stylus not installed. Installing...${NC}"
    cargo install cargo-stylus
fi
echo -e "${GREEN}✅ cargo-stylus installed${NC}"

# Build Stylus contracts
echo ""
echo "🔨 Building Stylus contracts (L3)..."
cd klash-opinionchain

echo "  → Running cargo check..."
if cargo check 2>&1 | tee /tmp/cargo-check.log; then
    echo -e "${GREEN}✅ Cargo check passed${NC}"
else
    echo -e "${RED}❌ Cargo check failed${NC}"
    cat /tmp/cargo-check.log
    exit 1
fi

echo "  → Building release..."
if cargo build --release --target wasm32-unknown-unknown 2>&1 | tee /tmp/cargo-build.log; then
    echo -e "${GREEN}✅ Build successful${NC}"
else
    echo -e "${RED}❌ Build failed${NC}"
    cat /tmp/cargo-build.log
    exit 1
fi

# Check if Docker is running for stylus check
echo ""
echo "🐳 Checking Docker..."
if ! docker ps &> /dev/null; then
    echo -e "${YELLOW}⚠️  Docker not running. Skipping cargo stylus check${NC}"
    echo "   Start Docker to run: cargo stylus check"
else
    echo -e "${GREEN}✅ Docker running${NC}"
    echo "  → Running cargo stylus check..."
    if cargo stylus check 2>&1 | tee /tmp/stylus-check.log; then
        echo -e "${GREEN}✅ Stylus check passed - contract is deployable!${NC}"
    else
        echo -e "${RED}❌ Stylus check failed${NC}"
        cat /tmp/stylus-check.log
        exit 1
    fi
fi

cd ..

# Check Node.js installation
echo ""
echo "📦 Checking Node.js installation..."
if ! command -v node &> /dev/null; then
    echo -e "${RED}❌ Node.js not installed${NC}"
    echo "Install from: https://nodejs.org/"
    exit 1
fi
echo -e "${GREEN}✅ Node.js installed: $(node --version)${NC}"

# Build Solidity contracts
echo ""
echo "🔨 Building Solidity contracts (L2)..."
cd klash-l2-settlement

if [ ! -d "node_modules" ]; then
    echo "  → Installing dependencies..."
    npm install --silent
fi

echo "  → Compiling contracts..."
if npx hardhat compile 2>&1 | tee /tmp/hardhat-compile.log; then
    echo -e "${GREEN}✅ Solidity compilation successful${NC}"
else
    echo -e "${RED}❌ Solidity compilation failed${NC}"
    cat /tmp/hardhat-compile.log
    exit 1
fi

cd ..

# Summary
echo ""
echo "=============================="
echo -e "${GREEN}✅ ALL BUILDS SUCCESSFUL!${NC}"
echo "=============================="
echo ""
echo "📊 Build Summary:"
echo "  ✅ Stylus Rust contracts compiled"
echo "  ✅ WASM target generated"
echo "  ✅ Solidity contracts compiled"
echo ""
echo "🚀 Next Steps:"
echo "  1. Run tests: cd klash-opinionchain && cargo test"
echo "  2. Run Solidity tests: cd klash-l2-settlement && npx hardhat test"
echo "  3. Deploy L3: cargo stylus deploy --private-key <KEY> --endpoint <RPC>"
echo "  4. Deploy L2: npm run deploy:sepolia"
echo ""
