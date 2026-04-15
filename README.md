# 🔮 DukunOnline Smart Contract (Soroban)

A fun yet functional **Soroban smart contract** that simulates an online fortune-telling service ("dukun") with a twist — users must pay to get their destiny revealed 🎲💰

---

## 🚀 Features

* 🔍 **Read Fortunes**
  Retrieve all stored fortunes from the blockchain.

* ➕ **Create Fortune (Paid)**
  Users can create custom fortunes by paying a fee.

* 🎲 **Roll Fortune (Gacha - Paid)**
  Generate a random fortune with a randomized luck value.

* ✏️ **Update Fortune**
  Modify an existing fortune message.

* 🗑️ **Delete Fortune**
  Remove a fortune using its unique ID.

---

## 🧠 Data Structure

```rust
pub struct Fortune {
    pub id: u64,
    pub name: String,
    pub message: String,
    pub luck: u32, // 0 - 100
}
```

---

## 💸 Payment Mechanism

This contract integrates a **token-based payment system**:

* `create_fortune` → requires payment (~1 XLM)
* `roll_fortune` → requires payment (~0.5 XLM)

Payments are handled via Soroban token interface:

```rust
token_client.transfer(&user, &env.current_contract_address(), &fee);
```

---

## 🔗 Smart Contract Deployment

The contract has been deployed on Stellar Testnet (Soroban).

* **Network**: Stellar Testnet
* **Contract ID**: `CBJEFWVYOG6QPM6PRK53B5TP3I53KQGLMVN3XUEHZMJKZ5PNCDJYWFH6`
* **Explorer**: https://stellar.expert/explorer/testnet/contract/CBJEFWVYOG6QPM6PRK53B5TP3I53KQGLMVN3XUEHZMJKZ5PNCDJYWFH6

You can use the explorer link to verify and interact with the deployed contract.

---

## 🛠️ Tech Stack

* Rust (`#![no_std]`)
* Soroban SDK
* Stellar Smart Contracts
* Freighter Wallet (for signing transactions)

---

## ⚙️ How to Run

### 1. Build Contract

```bash
cargo build --target wasm32-unknown-unknown --release
```

---

### 2. Deploy Contract

```bash
stellar contract deploy \
  --source-account YOUR_ACCOUNT \
  --rpc-url http://soroban-testnet.stellar.org \
  --network-passphrase "Test SDF Network ; September 2015"
```

---

### 3. Get Native Token Contract Address

```bash
stellar contract id asset --asset native --network testnet
```

---

### 4. Interact via Stellar Lab

#### Example: Create Fortune

* `user` → your wallet address
* `token_address` → native token contract (CC...)
* `name` → your name
* `message` → your custom message

Click **Simulate & Submit** → approve via Freighter 🔐

---

## 📌 Example Flow

1. Create fortune (paid)
2. Retrieve all fortunes
3. Copy `id`
4. Update or delete fortune

---

## ⚠️ Notes

* IDs are generated automatically using PRNG
* Payment is required for certain functions
* Freighter wallet must be connected
* Testnet XLM is required

---

## 🧪 Testing

```bash
cargo test
```

---

## 📷 Demo (Optional)

*Add screenshots or GIFs here*

---

## 🤝 Author

**Rama Aulia Ramadan**

---

## 📜 License

MIT License
