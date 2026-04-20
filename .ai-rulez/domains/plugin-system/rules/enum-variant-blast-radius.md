---
priority: critical
---

- Adding a variant to a public `#[serde(tag = ...)]` enum is a cross-cutting change. Before implementing, `grep -rn "EnumName::" crates/kreuzberg/src crates/kreuzberg-cli/src` and list every site.
- For `EmbeddingModelType` / `OcrBackendType` / any analogue: audit these sites in the same commit as the variant — `embeddings/mod.rs::resolve_model_info`, `embeddings/mod.rs::embed_texts` dispatch, `embeddings/mod.rs::embed_texts_async` dispatch, `api/handlers.rs` response formatter, `mcp/params.rs` + `mcp/server.rs` resolution, `core/config/extraction/env.rs` env var path, `kreuzberg-cli/src/commands/*.rs` provider arms. Alef-generated per-language bindings inherit from the Rust enum; do not hand-edit them.
- An exhaustive match arm missing the new variant is a compile error, so the compiler catches most of these. A `_` wildcard arm is the exception: if one exists on a type you're extending, audit whether the wildcard still silently handles the new variant correctly. Usually it doesn't.
- When adding validation that must run at multiple entry points (sync API, async API, CLI, MCP, REST, env var), hoist the shared check above the fork so sync and async agree. PR #733's review flagged "config plumbing across every entry point" 5 times; the cause was asymmetric validation paths.
- Every new variant gets a serde round-trip test (`serialize → deserialize → assert equivalence`) plus a deserialization-from-canonical-JSON-shape test. Both live in the enum's module.
