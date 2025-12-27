# SPHERE Core — SFC Collaboration Packet

Maintainer: Adam Kaczorowski (contact@forgedg.tech)

## What SPHERE Core is
A minimal, deterministic verification core for "Decision Proof" artifacts:
- reads a certificate JSON
- reads axioms hash (sha256 string)
- returns VALID/INVALID deterministically

## What this repo explicitly excludes
- execution / enforcement
- command wrappers
- CI kill-switch products
- compliance automation products

## Why it fits SFC
- small scope
- auditable
- reproducible
- AGPL-3.0-only

## Status
- Tagged: v0.1.0
- CI: GitHub Actions (build + test)
- Release: sphere-core-v0.1.0.tar.gz + sha256
