# Threat model and release gates

## Assets and trust

- Vault owner controls their own vault policy, approval and withdrawals.
- Vendor controls invoice publication/revision/cancellation. Amounts and metadata on-chain are public; hash documents off-chain, do not publish personal information.
- Router is an immutable coordinator for one configured canonical asset; no privileged owner or arbitrary transfer path.
- The vault factory pins its uploaded vault code hash. Arbitrary lookalike contracts cannot register themselves.
- Every vault pays the vendor directly and accepts calls only from its immutable router. The router checks the total received.
- Fee-paying relay is not a custodian and does not gain approval privileges.
- Chain execution must be atomic: settlement status, consumed approvals and all payments roll back on failure.

## Boundaries and unresolved risks

- Revocable approvals do not reserve balances. A legitimate owner may withdraw/revoke or change policy; a malicious or insolvent contributor can prevent settlement. The UI must not present approvals as guaranteed payment.
- A vendor can publish distinct references for the same underlying commercial bill. A stable reference + wallet prevents replay only within this router and reference; off-chain reconciliation and invoice identity verification are required.
- One vendor/category per vault; single asset per router; 2-5 vaults per invoice. Do not claim arbitrary scale or multi-currency settlement.
- Vault owners must verify the exact invoice details before authorizing an opaque commitment. The UI must render full chain-verified allocation and exact commitment, and guard against stale quotes/versions.
- Hash commits the document bytes provided, not their authenticity.
- Persistent data and contract/code storage require TTL monitoring and restoration over time. Verify lifecycle on public testnet, implement maintenance and recovery procedure before real balances.
- A compromised wallet can authorize legitimate control actions. Use secure signing and independent keys (including hardware wallet where practical); no production secrets in application.
- Test only an official standard Stellar asset contract for the intended network. Custom or nonstandard token behavior is out of scope.
- Resource estimates from host tests are not public network acceptance or fee estimates. Confirm public testnet simulation and compare fees, limits and ledger inclusion with actual transactions.
- Independent audit pending. Review auth trees, factory provenance, contract lifecycle/archive/restore, integer and version edges, event indexing, contract identity, client signing UX and rollback before mainnet.

## Release gates

1. Reproducible optimized WASM; adversarial host tests.
2. Permanent signing wallet approved by user; independent treasury/vendor keys for demonstrations; no disposable deployment signer.
3. Verified public testnet 3-vault settlement; rejected missing approval and insufficient balance; replay rejected. Capture transaction IDs, ledger, exact before/after balances.
4. Frontend roles, error states, real wallet experience and independently reproducible demo.
5. Market interview evidence, competitor comparison, independent review, clean submission docs.
6. Mainnet only after explicit approval and reviewed security, recovery and funding plan.
