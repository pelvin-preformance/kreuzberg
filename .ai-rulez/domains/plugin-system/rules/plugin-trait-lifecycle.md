---
priority: high
---

- A plugin trait's docstring must state the call-ordering contract explicitly, not leave it to the reader. Include: which method the registry calls first at registration time (usually `initialize()`), which methods may be called concurrent with `shutdown()`, what state each method can assume about prior calls.
- When a trait exposes a state-reporting method like `dimensions()` alongside a lazy `initialize()`, the registry must call `initialize()` first and cache the reported state afterwards. Otherwise lazy-loading backends can't report accurate state. `EmbeddingBackendRegistry::register` is the canonical example.
- Cache state-reporting values at registration, not on every dispatch. Dispatch-time calls to `backend.dimensions()` let a misbehaving backend drift past shape validation silently. The registry must expose a `get_with_<state>()` accessor so dispatchers can read the registration-time value.
- Panic handling: the trait doc must say "never panic; return `Result`." Dispatchers should NOT wrap calls in `catch_unwind`. The contract + Rust's `async_trait` semantics cover it. `UnwindSafe` bounds only help for closures inside `catch_unwind`; they don't help async futures without `futures::FutureExt::catch_unwind`, and adding that dependency for a defensive net against a contract violation is rarely worth it.
- `shutdown()` semantics: document whether it may be called while an `embed()` / `process()` call is in flight from a different thread. The `EmbeddingBackend` trait permits this (in-flight calls hold an `Arc<dyn Trait>` past registry removal); other plugin traits may choose a stricter contract — make it explicit.
