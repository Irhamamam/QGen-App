# Stellar Question Generator DApp

**Stellar Question Generator DApp** - Blockchain-Based Automatic Quiz Generator System

---

## Project Description

Stellar Question Generator DApp is a decentralized smart contract application built on the Stellar blockchain using Soroban SDK. The application automatically generates simple math questions and stores them directly on-chain.

This project demonstrates how blockchain technology can be used in educational systems, especially for quiz generation, training modules, and decentralized learning applications.

Each generated question contains:
- Unique question ID
- Question text
- Correct answer

All generated data is stored securely inside the Soroban smart contract storage.

---

## Project Vision

Our vision is to build decentralized educational tools powered by blockchain technology by:

- **Decentralizing Learning Systems**  
  Removing dependency on centralized educational platforms

- **Transparent Question Generation**  
  Ensuring every generated question is verifiable and immutable

- **Educational Innovation**  
  Combining blockchain and learning technology into one ecosystem

- **Accessible Learning**  
  Creating lightweight educational applications that anyone can use globally

- **Smart Contract Education**  
  Helping developers learn Soroban SDK through practical educational projects

---

## Key Features

### 1. Automatic Question Generation

- Generate random math questions automatically
- Uses blockchain-based pseudo-random generation
- Each question has a unique ID

### 2. On-Chain Storage

- Questions are stored directly on the Stellar blockchain
- Persistent and transparent storage system
- Easy retrieval anytime

### 3. Retrieve All Questions

- Fetch all generated questions in a single function call
- Structured format for frontend integration

### 4. Delete Questions

- Remove questions using their unique ID
- Efficient storage management

### 5. Soroban Smart Contract Powered

- Built using Soroban SDK
- Fast and low-cost transactions on Stellar
- Simple and scalable smart contract architecture

---

## Smart Contract Functions

### `generate_question()`

Generate a new random math question and store it on-chain.

### `get_questions()`

Retrieve all stored questions.

### `delete_question(id: u64)`

Delete a question by its unique ID.

---

## Example Question Structure

```rust
pub struct Question {
    pub id: u64,
    pub question: String,
    pub answer: u32,
}
```

---

## Future Scope

### Short-Term Enhancements

1. Difficulty Levels
   - Easy
   - Medium
   - Hard

2. Multiple Operations
   - Addition
   - Subtraction
   - Multiplication
   - Division

3. Timer System
   - Speed-based quiz challenges

4. Score Tracking
   - Store player scores on-chain

---

### Medium-Term Development

5. Multiplayer Quiz Battle
   - Real-time competition between players

6. NFT Certificates
   - Reward users with blockchain certificates

7. Leaderboard System
   - Global ranking system

8. Teacher Dashboard
   - Generate worksheets automatically

---

### Long-Term Vision

9. AI-Generated Questions
   - Dynamic question generation using AI

10. Decentralized Learning Platform
   - Full educational ecosystem on Stellar

11. Cross-Chain Educational Data
   - Interoperability with other blockchains

12. Mobile Learning App
   - Android and iOS integration

---

## Technical Requirements

- Rust Programming Language
- Soroban SDK
- Stellar Blockchain
- Cargo

---

## Getting Started

### Build Contract

```bash
stellar contract build
```

### Run Tests

```bash
cargo test
```

### Deploy Contract

```bash
stellar contract deploy
```

---

## Technologies Used

- Rust
- Soroban SDK
- Stellar Blockchain

---

## Educational Purpose

This project is designed for:
- Learning Soroban smart contracts
- Blockchain education
- Decentralized application development
- Educational DApp experimentation

---

## Author

Developed as a simple educational blockchain project using Soroban Smart Contracts.

---

# Stellar Question Generator DApp

**Generating Educational Content On-Chain**

Smart Contract ID : CCNZXJW4IYV7JYJKABDIDIJL64CBYCTAJWFZBT7FHIQITKHUTTRFAFTK