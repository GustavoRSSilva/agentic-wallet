#!/usr/bin/env bash
set -euo pipefail

# Deploy (or fetch) an EIP-4337 SimpleAccount via a SimpleAccountFactory.
#
# Required env vars:
#   RPC_URL                 JSON-RPC endpoint
#   FACTORY_ADDRESS         SimpleAccountFactory contract address
#   OWNER_ADDRESS           EOA/address that will own the smart account
#   DEPLOYER_PRIVATE_KEY    Private key used to send the deployment tx
#
# Optional env vars:
#   SALT                    uint256 salt (default: current unix timestamp)
#   GAS_LIMIT               gas limit override for createAccount (default: 500000)
#
# Requires: cast (Foundry)

if ! command -v cast >/dev/null 2>&1; then
  echo "Error: cast is not installed. Install Foundry first: https://book.getfoundry.sh/getting-started/installation" >&2
  exit 1
fi

: "${RPC_URL:?RPC_URL is required}"
: "${FACTORY_ADDRESS:?FACTORY_ADDRESS is required}"
: "${OWNER_ADDRESS:?OWNER_ADDRESS is required}"
: "${DEPLOYER_PRIVATE_KEY:?DEPLOYER_PRIVATE_KEY is required}"

SALT="${SALT:-$(date +%s)}"
GAS_LIMIT="${GAS_LIMIT:-500000}"

echo "Using parameters:"
echo "  FACTORY_ADDRESS: ${FACTORY_ADDRESS}"
echo "  OWNER_ADDRESS:   ${OWNER_ADDRESS}"
echo "  SALT:            ${SALT}"

# Common SimpleAccountFactory ABI methods:
#   getAddress(address owner,uint256 salt) view returns (address)
#   createAccount(address owner,uint256 salt) returns (address)

PREDICTED_ADDRESS=$(cast call \
  "$FACTORY_ADDRESS" \
  "getAddress(address,uint256)(address)" \
  "$OWNER_ADDRESS" \
  "$SALT" \
  --rpc-url "$RPC_URL")

echo "Predicted smart account address: $PREDICTED_ADDRESS"

CODE_AT_ADDRESS=$(cast code "$PREDICTED_ADDRESS" --rpc-url "$RPC_URL")
if [[ "$CODE_AT_ADDRESS" != "0x" ]]; then
  echo "Smart account already deployed at: $PREDICTED_ADDRESS"
  exit 0
fi

echo "Deploying smart account via factory..."
TX_HASH=$(cast send \
  "$FACTORY_ADDRESS" \
  "createAccount(address,uint256)(address)" \
  "$OWNER_ADDRESS" \
  "$SALT" \
  --private-key "$DEPLOYER_PRIVATE_KEY" \
  --rpc-url "$RPC_URL" \
  --gas-limit "$GAS_LIMIT" \
  --json | sed -n 's/.*"transactionHash":"\([^"]*\)".*/\1/p')

if [[ -z "$TX_HASH" ]]; then
  echo "Deployment tx submitted. Could not parse transaction hash from output." >&2
  exit 1
fi

echo "Deployment tx hash: $TX_HASH"

echo "Waiting for confirmation..."
cast receipt "$TX_HASH" --rpc-url "$RPC_URL" >/dev/null

echo "Smart account deployed at: $PREDICTED_ADDRESS"
echo "Done."
