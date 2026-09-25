# KFI — Kustodial Filesystem Integrity

> Local-first filesystem integrity and recovery system focused on security, recoverability, and user-controlled data protection.

![Status](https://img.shields.io/badge/status-active%20development-orange)
![Version](https://img.shields.io/badge/version-0.0.1-blue)
![License](https://img.shields.io/badge/license-Apache%202.0-green)
![Rust](https://img.shields.io/badge/rust-stable-informational)

---

# Overview

KFI (Kustodial Filesystem Integrity) is a local-first filesystem tracking and recovery system designed to protect sensitive data while keeping it recoverable.

KFI combines file tracking and versioned saves with additional security and integrity mechanisms, including:

* File and filesystem integrity verification
* Configurable hashing algorithms
* Encryption support
* Protected and recoverable saves
* Vault-based data organization
* Integrity and blockchain verification
* Compression
* Branching and save management
* Local-only execution
* Multi-threaded and lightweight operation

KFI is designed around the principle that sensitive filesystem data should remain under the user's direct control while still providing mechanisms for recovery, auditing, and verification.

---

# Goals

## Primary Objectives

* Track files and make previous states recoverable
* Prioritize safety and data integrity
* Remain lightweight and multi-threaded
* Provide a familiar version-control-style workflow
* Operate entirely locally
* Allow users to configure their own protection mechanisms
* Protect sensitive data without sacrificing recoverability

## Non-Goals

KFI is not intended to:

* Depend on cloud infrastructure
* Require a remote server
* Custody user data externally
* Make decisions about where user data should be stored
* Replace the user's control over protected files

---

# Target Users

* Security and filesystem enthusiasts
* Developers
* Software and infrastructure engineers
* Medical professionals handling sensitive local data
* General users who want stronger local data protection

---

# Current Development Roadmap

| Version | Milestone | Status |
| ------- | --------- | ------ |
| v0.0.x | Core architecture and command system | Active development |
| v0.1 | Initial usable release | Planned |
| Future | Additional integrity and security capabilities | Planned |

---

# Core Features

## Vault Management

KFI organizes protected filesystem data through local Vaults.

Available operations include:

* Initialize a Vault
* Open an existing Vault
* Clone a Vault
* Destroy a Vault
* Configure the Vault's location and protection methods

Vault initialization currently supports selecting a hashing algorithm and encryption method.

## File Tracking

KFI provides file tracking functionality for managing changes before creating a save.

* Add files
* Add all files
* Remove tracked files
* Check workspace status
* Compare files and saves

## Saves

KFI uses audited saves to preserve recoverable filesystem states.

* Create saves
* Restore previous saves
* Discard unaudited saves
* View save history
* Inspect individual saves
* Create signed saves
* Allow empty saves when explicitly requested

The current command model distinguishes audited saves from unaudited saves and provides dedicated restore, discard, log, and inspection operations.

## Security

KFI provides configurable protection mechanisms for Vaults and saved data.

Supported encryption methods currently include:

* AES
* ChaCha20
* ChaCha20-Poly1305
* AES-GCM

Supported hashing methods currently include:

* BLAKE3
* Kaurea
* SHA-3

These options are represented directly in the current KFI command model. 

## Integrity Verification

KFI provides verification mechanisms for protected data.

* Verify Vault integrity
* Verify save integrity
* Verify blockchain health
* Inspect protected objects
* Detect integrity-related issues

## Encryption

Encryption can be applied to Vaults, saves, or selected contents.

Additional security can also be enabled for particularly sensitive files, with Argon2-based protection available for special files such as password or environment files.

## Compression

KFI supports compression of individual saves or entire Vaults.

## Branching

KFI supports independent branches for filesystem states.

Available operations include:

* Create branches
* Delete branches
* Switch active branches
* Fuse branches
* Control branch fusion behavior

## Export

Protected Vaults can be exported as archives, including an optional extreme-safety mode.

---

# Command Overview

The current command interface is organized into several areas:

| Category | Commands |
| -------- | -------- |
| Vault Management | `init`, `open`, `clone`, `destroy` |
| File Tracking | `add`, `remove`, `status`, `diff` |
| Saves | `save`, `restore`, `discard`, `log`, `inspect` |
| Safety | `encrypt`, `compact`, `verify`, `export` |
| Branching | `branch`, `switch`, `fuse` |

These commands correspond to the current `Commands` model.

---

# Tech Stack

## Language

* Rust

## Interface

* Custom CLI / command interface

## Backend

* Local KFI binary/application

## Database

* Sled

## Serialization

* Serde

## Parallelism

* Rayon

## Security

* Configurable hashing algorithms
* Configurable encryption methods
* Argon2 for additional protection of selected sensitive files

---

# Architecture

```text
┌─────────────────────────────┐
│      CLI / Command Line     │
└──────────────┬──────────────┘
               │
               ▼
┌─────────────────────────────┐
│       KFI Local Binary      │
└──────────────┬──────────────┘
               │
               ▼
┌─────────────────────────────┐
│           Parser            │
└──────────────┬──────────────┘
               │
               ▼
┌─────────────────────────────┐
│      Command Execution      │
└──────────────┬──────────────┘
               │
               ▼
┌─────────────────────────────┐
│     KFI Execution Core      │
│                             │
│ Tracking / Saves / Vaults   │
│ Security / Verification    │
│ Branching / Recovery       │
└──────────────┬──────────────┘
               │
               ▼
┌─────────────────────────────┐
│       Local Storage         │
│            Sled             │
└──────────────┬──────────────┘
               │
               ▼
┌─────────────────────────────┐
│   Success / Error Message   │
└─────────────────────────────┘
```

---

# Installation

## Requirements

| Component | Requirement |
| --------- | ----------- |
| Rust | Stable toolchain |
| Storage | Depends on protected data |
| Operating System | Local filesystem supported by Rust |

---

# Quick Start

## Build

```bash
cargo build
```

## Run

```bash
cargo run
```

---

# Configuration

KFI itself does not require environment variables.

Configuration is primarily associated with generated `.vault` directories.

## `.vault`

Vault directories contain the local configuration and protected data associated with a KFI Vault.

Users can configure:

* Safety methods
* Vault-related settings
* Referenced filesystem location
* Protection mechanisms

The exact internal structure is subject to change during development.

---

# Usage

KFI follows a local command-driven workflow.

A typical workflow consists of:

```text
Initialize Vault
      │
      ▼
Track Files
      │
      ▼
Create Save
      │
      ▼
Verify / Protect
      │
      ▼
Continue Working
      │
      ▼
Create Additional Saves
      │
      ▼
Restore / Inspect / Compare
```

## Example

```bash
kfi init my-vault ./data
```

```bash
kfi add --all
```

```bash
kfi save "Initial protected save"
```

```bash
kfi status
```

```bash
kfi log
```

```bash
kfi verify
```

Command syntax is subject to change while KFI is in pre-release development.

---

# Safety and Integrity

KFI is designed around local data protection and recoverability.

The system provides configurable mechanisms for:

* Hash-based integrity verification
* Encryption
* Additional protection for sensitive files
* Save verification
* Vault verification
* Protected exports
* Local-only data handling
* Recovery from previous saved states

KFI's current security model includes explicit encryption and hashing configuration during Vault initialization.

---

# Limitations

This section will be expanded as the project approaches the `0.1` release.

---

# Contributing

Contributions are currently focused on:

* Rust development
* Core filesystem functionality
* Security mechanisms
* Performance improvements
* Testing
* CLI development
* Documentation

All contributions should remain within the Rust ecosystem and follow the project's existing architecture and conventions.

---

# Screenshots

Screenshots will be added starting with the `0.1` release.

---

# Disclaimer

KFI is software for local filesystem tracking, integrity verification, protection, and recovery.

Users remain responsible for:

* Their files and data
* Their encryption keys and credentials
* Their configured security methods
* Maintaining appropriate backups
* Understanding the protection mechanisms they enable

KFI should not be considered a replacement for independent backup strategies.

---

# License

Apache License 2.0

---

# Maintainer

* THI100
