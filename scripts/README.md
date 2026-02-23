# Scripts

## Deploy Smart Account

This script deploys (or reuses) an EIP-4337 `SimpleAccount` using a `SimpleAccountFactory` with methods:
- `getAddress(address owner, uint256 salt) -> address`
- `createAccount(address owner, uint256 salt) -> address`

### Requirements
- Foundry installed (`cast` command available)
- RPC endpoint with funded deployer wallet

### Setup
```bash
cp scripts/deploy_smart_account.env.example .env
# Fill .env with your values
source .env
```

### Run
```bash
./scripts/deploy_smart_account.sh
```

The script will:
1. Compute the predicted smart account address.
2. Check if code already exists at that address.
3. Call `createAccount` only if not already deployed.
4. Wait for the deployment transaction receipt.
