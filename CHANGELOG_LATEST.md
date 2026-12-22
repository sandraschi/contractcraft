# ContractCraft v0.3.0

**Pre-release**, because the README has no Implemented / Partial / Planned feature matrix yet.

Changes since v0.2.0.

## What is new

- A `contract.requested` event from dealcraft opens one customer contract draft per deal, with value, term and contact filled in.
- Security: `ed25519-dalek` 3, which clears RUSTSEC-2026-0620, and `serde_json` 1.0.157. Existing seals stay valid.
- The last English-only texts follow the language switch.
- Window: eleven skins, and a tabbed Help Center with readable tables and links (craft-biz v0.3.7).
- MIT and Apache-2.0 licence files; the source builds from a fresh clone, without a craft-biz checkout beside it.
- Installer: asks you to close a running app before installing or uninstalling.

## Downloads (Windows x64)

- `contractcraft-0.3.0-setup.exe`: installer for your user account, no admin rights needed.
- `contractcraft-app.exe`: the desktop window.
- `contractcraft.exe`: command line and MCP server.
- `contractcraft-v0.3.0.mcpb`: extension for Claude Desktop.
- `contractcraft-0.3.0-windows-x64-portable.zip`: the same programs in one folder.
- `SHA256SUMS.txt`: checksums.

The files are not code-signed. If Windows SmartScreen warns, choose More info > Run anyway.
