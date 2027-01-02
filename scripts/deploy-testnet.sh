#!/usr/bin/env bash
# Build Cascade and deploy it to testnet with native XLM as the settlement token.
#
# Usage: scripts/deploy-testnet.sh
#
# Settings (environment variables):
#   STELLAR_NETWORK   must be "testnet" (the default); anything else is refused
#   CASCADE_DEPLOYER  name of the stellar CLI identity to use (default: cascade-deployer)
#   CASCADE_TOKEN     SEP-41 token contract id (default: native XLM asset contract)
#
# The identity is created and funded by Friendbot if it does not exist. Its key stays in
# the stellar CLI key store; this script never prints it or writes it to the repository.
set -euo pipefail

if [ $# -gt 0 ]; then
  case "$1" in
    -h | --help) sed -n '2,12p' "${BASH_SOURCE[0]}"; exit 0 ;;
    *) echo "unknown argument: $1" >&2; exit 2 ;;
  esac
fi

network="${STELLAR_NETWORK:-testnet}"
if [ "$network" != "testnet" ]; then
  echo "refusing network '$network': Cascade is unaudited, this script only deploys to testnet" >&2
  exit 1
fi

command -v stellar >/dev/null || { echo "stellar-cli 30 or later is required" >&2; exit 1; }
major="$(stellar --version | sed -nE 's/^stellar(-cli)? ([0-9]+)\..*/\2/p' | head -n 1)"
if [ -z "$major" ] || [ "$major" -lt 30 ]; then
  echo "stellar-cli 30 or later is required (soroban-sdk 30), found: $(stellar --version | head -n 1)" >&2
  exit 1
fi

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"
deployer="${CASCADE_DEPLOYER:-cascade-deployer}"

echo "1/4 building" >&2
stellar contract build >&2
wasm="${CARGO_TARGET_DIR:-$root/target}/wasm32v1-none/release/cascade_contract.wasm"
[ -f "$wasm" ] || { echo "missing $wasm" >&2; exit 1; }

echo "2/4 preparing identity $deployer" >&2
if ! stellar keys address "$deployer" >/dev/null 2>&1; then
  stellar keys generate "$deployer" --network "$network" --fund >&2
fi

token="${CASCADE_TOKEN:-$(stellar contract id asset --asset native --network "$network")}"

echo "3/4 deploying with token $token" >&2
contract="$(stellar contract deploy --wasm "$wasm" --source-account "$deployer" --network "$network" -- --token "$token")"
[[ "$contract" =~ ^C[A-Z2-7]{55}$ ]] || { echo "unexpected deploy output: $contract" >&2; exit 1; }

echo "4/4 checking the deployment" >&2
reported="$(stellar contract invoke --id "$contract" --source-account "$deployer" --network "$network" -- token | tr -d '"')"
if [ "$reported" != "$token" ]; then
  echo "deployed contract reports token $reported, expected $token" >&2
  exit 1
fi

echo "CASCADE_CONTRACT_ID=$contract"
echo "CASCADE_TOKEN=$token"
