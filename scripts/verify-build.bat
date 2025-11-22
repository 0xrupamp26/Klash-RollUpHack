@echo off
REM Klash Build Verification Script for Windows
REM Checks that all contracts compile successfully

echo.
echo ============================================
echo    Klash Build Verification (Windows)
echo ============================================
echo.

REM Check Rust installation
echo [1/6] Checking Rust installation...
where cargo >nul 2>nul
if %ERRORLEVEL% NEQ 0 (
    echo [ERROR] Rust not installed
    echo Install from: https://rustup.rs/
    exit /b 1
)
cargo --version
echo [OK] Rust installed
echo.

REM Check WASM target
echo [2/6] Checking WASM target...
rustup target list | findstr /C:"wasm32-unknown-unknown (installed)" >nul
if %ERRORLEVEL% NEQ 0 (
    echo [WARN] WASM target not installed. Installing...
    rustup target add wasm32-unknown-unknown
)
echo [OK] WASM target available
echo.

REM Check cargo-stylus
echo [3/6] Checking cargo-stylus...
where cargo-stylus >nul 2>nul
if %ERRORLEVEL% NEQ 0 (
    echo [WARN] cargo-stylus not installed. Installing...
    cargo install cargo-stylus
)
echo [OK] cargo-stylus installed
echo.

REM Build Stylus contracts
echo [4/6] Building Stylus contracts (L3)...
cd klash-opinionchain

echo   - Running cargo check...
cargo check
if %ERRORLEVEL% NEQ 0 (
    echo [ERROR] Cargo check failed
    exit /b 1
)
echo [OK] Cargo check passed

echo   - Building release...
cargo build --release --target wasm32-unknown-unknown
if %ERRORLEVEL% NEQ 0 (
    echo [ERROR] Build failed
    exit /b 1
)
echo [OK] Build successful
echo.

cd ..

REM Check Node.js
echo [5/6] Checking Node.js installation...
where node >nul 2>nul
if %ERRORLEVEL% NEQ 0 (
    echo [ERROR] Node.js not installed
    echo Install from: https://nodejs.org/
    exit /b 1
)
node --version
echo [OK] Node.js installed
echo.

REM Build Solidity contracts
echo [6/6] Building Solidity contracts (L2)...
cd klash-l2-settlement

if not exist "node_modules" (
    echo   - Installing dependencies...
    call npm install
)

echo   - Compiling contracts...
call npx hardhat compile
if %ERRORLEVEL% NEQ 0 (
    echo [ERROR] Solidity compilation failed
    exit /b 1
)
echo [OK] Solidity compilation successful
echo.

cd ..

REM Summary
echo.
echo ============================================
echo    ALL BUILDS SUCCESSFUL!
echo ============================================
echo.
echo Build Summary:
echo   [OK] Stylus Rust contracts compiled
echo   [OK] WASM target generated
echo   [OK] Solidity contracts compiled
echo.
echo Next Steps:
echo   1. Run tests: cd klash-opinionchain ^&^& cargo test
echo   2. Run Solidity tests: cd klash-l2-settlement ^&^& npx hardhat test
echo   3. Deploy L3: cargo stylus deploy --private-key ^<KEY^> --endpoint ^<RPC^>
echo   4. Deploy L2: npm run deploy:sepolia
echo.

pause
