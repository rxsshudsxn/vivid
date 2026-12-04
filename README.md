<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/vivid/wordmark-dark.svg">
  <img src="assets/vivid/wordmark.svg" width="160" alt="vivid.">
</picture>

# Vivid

**Vector design, without the complexity.** Vivid is a local-first, agent-native vector design application for macOS. Built on the Rust VectorCraft engine, it uses one document and one command implementation for the desktop, CLI and MCP.

## Run on macOS

From the repository root, run the following commands.

```sh
cargo xtask bundle
open dist/Vivid.app
dist/Vivid.app/Contents/MacOS/vivid-cli --version
```

Save new documents as `.vi`. Existing `.vivid` projects still open and save in place. Existing VectorCraft and DrawCraft documents open through the same versioned reader. The [M1 report](docs/vivid/milestones/M1_APPLICATION_IDENTITY.md) covers safe source handling, isolated profiles, local Codex configuration and verification.

- [Product specification](docs/vivid/VIVID_SPEC.md)
- [Brand and artwork](docs/vivid/BRAND.md)
- [Design system](docs/vivid/DESIGN_SYSTEM.md)
- [VectorCraft development reference](docs/development.md)
- [MCP command reference](docs/mcp.md)
- [VectorCraft upstream documentation](https://github.com/storytold/vectorcraft/tree/4fbca02f5bb2101e55c7598124a7d79a9f05ad08)

Vivid retains VectorCraft’s dual MIT or Apache-2.0 licensing, contributor credits, dependency notices and asset attribution. See [NOTICE](NOTICE) and [ASSETS.md](ASSETS.md).
