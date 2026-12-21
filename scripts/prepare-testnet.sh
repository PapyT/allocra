#!/bin/sh
set -eu
cd /root/allocra
base=/root/stellar-viability-dec20/cli-linux
lib=$base/compat/usr/lib/x86_64-linux-gnu
mkdir -p .stellar logs/deployment
stellar() { "$lib/ld-linux-x86-64.so.2" --library-path "$lib" "$base/stellar" --config-dir /root/allocra/.stellar "$@"; }
account='GC4ZGLOS44GEN2KS3XMBOP7DMK6VYNKUPBWGXGF53ETQK4D37YSNUVW7'
rpc=https://soroban-testnet.stellar.org
pass='Test SDF Network ; September 2015'
native=CDLZFC3SYJYDZT7K67VZ75HPJVIEUVNIXF47ZG2FB2RMQQVU2HHGCYSC
vault=b20a78e6dcbb19b7829bf0c96533013830d2ee1e6da07b1ee01bc5b08b7f5ae2
router=889138485dc592aed2028e8bab7f8c90f96ffe751a25d3dcb7be7383a7b34e39
echo "$vault  artifacts/vault.wasm" | sha256sum -c
echo "$router  artifacts/router.wasm" | sha256sum -c
case "${1:-}" in
  vault) name=vault; stellar contract upload --wasm artifacts/vault.wasm --optimize=false --source-account "$account" --rpc-url "$rpc" --network-passphrase "$pass" --build-only > logs/deployment/vault.raw.xdr;;
  router) name=router; stellar contract upload --wasm artifacts/router.wasm --optimize=false --source-account "$account" --rpc-url "$rpc" --network-passphrase "$pass" --build-only > logs/deployment/router.raw.xdr;;
  deploy) name=deploy; stellar contract deploy --wasm artifacts/router.wasm --optimize=false --source-account "$account" --rpc-url "$rpc" --network-passphrase "$pass" --build-only -- --asset "$native" --vault_wasm "$vault" > logs/deployment/deploy.raw.xdr;;
  *) echo 'Usage: prepare-testnet.sh vault|router|deploy (sign and submit each step before preparing the next)' >&2; exit 1;;
esac
stellar tx simulate --source-account "$account" --rpc-url "$rpc" --network-passphrase "$pass" "logs/deployment/$name.raw.xdr" > "logs/deployment/$name.unsigned.xdr"
stellar tx decode "logs/deployment/$name.unsigned.xdr" > "logs/deployment/$name.unsigned.json"
stellar tx hash --network-passphrase "$pass" "logs/deployment/$name.unsigned.xdr"
wc -c "logs/deployment/$name.unsigned.xdr"
echo "Prepared only. Verify before signing; no signup, signing or submission performed."
