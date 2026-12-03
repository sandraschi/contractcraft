---
created: 2026-12-03T23:46:00+01:00
agent: agy
model: gemini-4
status: done
tags: [contractcraft, rust, handover, craft-biz, portfolio-audit]
pinned_head: 85d19e3
pinned_dirty: 0
---

## What's happening right now
ContractCraft is at v0.2.0 (published on GitHub Releases 2026-11-13) with a 4-crate pure-Rust workspace (`contractcraft-store`, `contractcraft-core`, `contractcraft-mcp`, `contractcraft-app`), 18 MCP tools, versioned templates, enforced status machine, DE/EN clause risk scan, line-level redline with risk delta, SHA-256 + Ed25519 tamper-evident seals, egui desktop workstation + embeddable `contractcraft-app` library for SMBCraft, and Windows packaging (NSIS setup, portable zip, plain binaries, `.mcpb`, SHA256SUMS). README.md and docs/PRD.md are synced to v0.2.0.

## Last concrete action
- Audited `Cargo.toml` (v0.2.0), `docs/TOOLS.md` (18 tools), `CHANGELOG.md`, `docs/PRD.md`, and GitHub release `v0.2.0`.
- Updated `README.md` in commit `85d19e3` (fixed stale 17-tool count to 18, added embeddable `contractcraft-app` lib and shipped release assets).

## Next step
Install Typst on Goliath to add an end-to-end PDF render test, or implement the classic Craft menu bar and side-by-side redline view in `contractcraft-app`.

## Blockers
None.

## Open items from earlier handovers
None (first dated handover in this repository).

## Context the next agent needs
- **Replaces:** Ironclad / PandaDoc / Word template folders / cancellation-deadline spreadsheets for a small Austrian business.
- **Deliberate boundaries (not missing features):** Not legal advice (risk scan only flags clauses for human review); Ed25519 seal is tamper evidence, NOT a legally binding QES / ID Austria / A-Trust e-signature; PDF output is only produced via real Typst CLI (no fake PDFs).
- **Known honest gaps:** No classic File/Edit/View menu bar yet (uses suite frame + Ctrl+K palette); line-level inline redline only (no side-by-side or word-level diff); Typst not installed on Goliath so PDF path is untested end-to-end; seal key is a plain file (Windows Credential Manager planned); no DOCX import or LLM review yet; synthetic data only.
- **Cross-app bus:** Emits `contract.deadline` to `taskcraft` and `contract.executed` to `gaincraft`; consumes `candidate.hired` from `hirecraft` via `contract_drain_inbox`.
