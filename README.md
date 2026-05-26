# SendAgad 🇵🇭

> **Agad** — Tagalog for *immediately*. Because Rodel's family shouldn't wait 3 days for grocery money.

SendAgad is a Stellar-powered OFW remittance dApp that lets Filipino overseas workers send money home in under 5 seconds for less than ₱1 in fees — directly to GCash, no pawnshop required.

---

## The Problem

Every month, 1.96 million OFWs in the Middle East and Southeast Asia send money home through Western Union, Palawan Express, or remittance agents. The real cost:

- ₱900+ in fees per transfer
- 1–3 business days waiting time
- Zero tracking if something goes wrong
- Marites still has to physically travel to a pawnshop to collect

That's ₱10,800 lost per year — roughly one full month of salary — just to move money.

---

## The Solution

SendAgad replaces the entire remittance pipeline with a Stellar-based escrow flow:

```
Rodel (Riyadh) → DEX swap → USDC → Soroban Escrow → Coins.ph anchor → GCash (Marites)
```

| | Traditional | SendAgad |
|---|---|---|
| Fee | ₱900 | < ₱1 |
| Speed | 1–3 days | 5 seconds |
| Tracking | None | On-chain |
| Pickup | Pawnshop | GCash |

---

## How It Works

1. **Rodel opens the app** and enters the peso amount + Marites' GCash number
2. **App converts** his input to USDC via Stellar's built-in DEX
3. **Soroban escrow contract locks** the USDC for 60 seconds
4. **Coins.ph anchor confirms** the GCash off-ramp credit
5. **Contract releases** USDC to Marites automatically
6. **If anchor fails** → contract auto-refunds Rodel after timeout. No funds lost.

---

## Stellar Features Used

| Feature | Why |
|---|---|
| USDC transfers | Stable value delivery, no FX slippage |
| Built-in DEX | Converts SAR → USDC in the same transaction |
| Trustlines | Marites' wallet explicitly accepts USDC before receiving |
| Soroban smart contracts | Escrow logic — locks, releases, and refunds on-chain |

---

## Smart Contract

**Contract ID (testnet):**
```
CA32422YACAGAFJZXMAATV733N5IQTGTS55QVE6G7P5D57KFHVPJAO5B
```

**Alternative Contract ID:**
```
CBLU4IUASQ4WUMOXBFLZRSBBLILGOH33GS4LUPKFBCCCMJCDQNMF7G2M
```

**WASM Hash:**
```
f2bcd72b83451449410c494fabcb9dea4b2ef656994508aa3e3e2abb60435749
```

**Created:** 2026-05-26 03:54:54 UTC

**View on Stellar Expert:**
[CA32...AO5B on Stellar Expert (testnet)](https://stellar.expert/explorer/testnet/contract/CA32422YACAGAFJZXMAATV733N5IQTGTS55QVE6G7P5D57KFHVPJAO5B)

---

## ✅ Proof of Deployment

The contract is live on Stellar testnet. Verified on Stellar Expert:

![SendAgad contract deployed on Stellar testnet](./proof-of-deployment.png)

> Contract `CA32...AO5B` created by `GDND...XQAK` on 2026-05-26 03:54:54 UTC — WASM hash `f2bcd72b...60435749` — 5 exported functions: `lock`, `release`, `refund`, `get_escrow`, `_`

---

**Exported functions:**

| Function | Description |
|---|---|
| `lock(sender, recipient, token, amount, timeout_secs)` | Lock USDC into escrow |
| `release(caller)` | Release funds to recipient after anchor confirms |
| `refund()` | Return funds to sender after timeout |
| `get_escrow()` | Read current escrow state |

---

## Project Structure

```
send_agad/
├── src/
│   ├── lib.rs        # Soroban smart contract
│   └── test.rs       # 5 unit tests
├── Cargo.toml        # soroban-sdk 22.0.0
└── README.md
```

---

## Running the Tests

```bash
# Install Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
rustup target add wasm32-unknown-unknown

# Run tests
cd send_agad
cargo test
```

Expected output:
```
test test_lock_and_release              ... ok
test test_refund_after_timeout          ... ok
test test_refund_before_timeout_panics  ... ok
test test_double_release_panics         ... ok
test test_zero_amount_rejected          ... ok

test result: ok. 5 passed; 0 failed
```

---

## Building & Deploying

```bash
# Build WASM
stellar contract build --manifest-path contracts/notes/Cargo.toml

# Upload to testnet
stellar contract upload \
  --wasm /app/target/wasm32v1-none/release/send_agad.wasm \
  --source mykey \
  --network testnet

# Deploy
stellar contract deploy \
  --wasm /app/target/wasm32v1-none/release/send_agad.wasm \
  --source mykey \
  --network testnet \
  --alias send-agad
```

---

## Invoking the Contract

```bash
# Lock 15 USDC into escrow
stellar contract invoke \
  --id CCSOSV6TAMEHLSB2UPDNYXJ7VB3XQJVSZPS5PVAWXYOHMM6D7KZDCSEL \
  --source mykey \
  --network testnet \
  -- lock \
  --sender <SENDER_ADDRESS> \
  --recipient <RECIPIENT_ADDRESS> \
  --token <USDC_TOKEN_ADDRESS> \
  --amount 150000000 \
  --timeout_secs 60

# Release (anchor confirms GCash credit)
stellar contract invoke \
  --id CCSOSV6TAMEHLSB2UPDNYXJ7VB3XQJVSZPS5PVAWXYOHMM6D7KZDCSEL \
  --source mykey \
  --network testnet \
  -- release \
  --caller <CALLER_ADDRESS>

# Refund (after timeout, if anchor failed)
stellar contract invoke \
  --id CCSOSV6TAMEHLSB2UPDNYXJ7VB3XQJVSZPS5PVAWXYOHMM6D7KZDCSEL \
  --source mykey \
  --network testnet \
  -- refund
```

---

## Target Users

**Senders** — OFWs in Riyadh, Dubai, and Doha earning ₱25,000–₱45,000/month, paid in cash, no local bank account, basic Android phone with prepaid data.

**Recipients** — Wives, mothers, and siblings in Visayas and Mindanao, GCash-active but bank-excluded, living transfer-to-transfer.

---

## Why Stellar

No other network combines sub-cent fees, 5-second finality, native USDC support, a built-in DEX, and an existing Philippines on-ramp through Coins.ph. SendAgad doesn't work without all five — Stellar is the only chain where this is possible today.

---

## Built With

- [Stellar](https://stellar.org) — payments network
- [Soroban](https://soroban.stellar.org) — smart contract platform
- [Soroban Studio](https://soroban.stellar.org/docs) — development environment
- [Coins.ph](https://coins.ph) — Philippines SEP-24 anchor
- [GCash](https://gcash.com) — last-mile delivery

---

*Built for the Stellar Bootcamp — Philippines 🇵🇭*


## Contract Details

- Contract Address: CBLU4IUASQ4WUMOXBFLZRSBBLILGOH33GS4LUPKFBCCCMJCDQNMF7G2M

  <img width="1920" height="949" alt="image" src="https://github.com/user-attachments/assets/1ce1a29d-12ef-45e1-bed5-7a7665d65b42" />
