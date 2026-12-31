# ContractCraft v0.3.2

**Pre-release**, because the README has no Implemented / Partial / Planned feature matrix yet.

## New in 0.3.2

- Fixed: Copy and paste work with other programs, and web links open in the browser. Before, neither did. Languages such as Japanese and Chinese show up properly.

## New in 0.3.1

- Fixed: The programs start on a Windows without the Visual C++ runtime. Before, they needed `VCRUNTIME140.dll` and did not start on a fresh Windows.
- Fixed: No black console window beside the app, and none flashes up when it makes a PDF.
- Shared window library updated to craft-biz v0.3.13: clickable groups in the side bar, warning and error text that is readable on every skin, and AI keys kept in the system credential store instead of a plain text file.

## New in 0.3.0

- A `contract.requested` event from dealcraft opens one customer contract draft per deal, with value, term and contact filled in.
- Security: `ed25519-dalek` 3, which clears RUSTSEC-2026-0620, and `serde_json` 1.0.157. Existing seals stay valid.
- The last English-only texts follow the language switch.
- Window: eleven skins, and a tabbed Help Center with readable tables and links (craft-biz v0.3.7).
- MIT and Apache-2.0 licence files; the source builds from a fresh clone, without a craft-biz checkout beside it.
- Installer: asks you to close a running app before installing or uninstalling.

## Downloads (Windows x64)

- `contractcraft-0.3.2-setup.exe`: installer for your user account, no admin rights needed.
- `contractcraft-app.exe`: the desktop window.
- `contractcraft.exe`: command line and MCP server.
- `contractcraft-v0.3.2.mcpb`: extension for Claude Desktop.
- `contractcraft-0.3.2-windows-x64-portable.zip`: the same programs in one folder.
- `SHA256SUMS.txt`: checksums.

The files are not code-signed. If Windows SmartScreen warns, choose More info > Run anyway.
