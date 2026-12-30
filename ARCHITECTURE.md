# Architecture — Spectral Graph Partitioning & Cheeger Cut Engine

## Pipeline Mapping
1. **Stage 1 — Graph input**
2. **Stage 2 — sparse Laplacian**
3. **Stage 3 — eigensolver adapter**
4. **Stage 4 — partition/cut scorer**

## Module Inventory (46 Source, Test & Benchmark Files)
| File | Pipeline Layer | Lines | Responsibility |
| --- | --- | ---: | --- |
| `src/lib.rs` | Foundation | 33 | Rust crate root exporting foundation, stage micro-engines & novel kernel. |
| `src/errors.rs` | Foundation | 77 | Typed 64-entry domain error catalog. |
| `src/config.rs` | Foundation | 58 | Edition bounds, epsilon floors & calibration presets. |
| `src/types_model.rs` | Foundation | 11 | Canonical DomainRecord & PipelineReport structures. |
| `src/math_primitives.rs` | Foundation | 33 | Neumaier compensated sum, Welford stats, SplitMix64 & jump hash. |
| `src/checksums.rs` | Foundation | 48 | Castagnoli CRC32C table & deterministic chain hash. |
| `src/stage1_schema.rs` | Stage 1: Graph input | 23 | KV record codec & schema verifier. |
| `src/stage1_sanitizer.rs` | Stage 1: Graph input | 29 | ASCII & IEEE-754 finite scrubber. |
| `src/stage1_framer.rs` | Stage 1: Graph input | 21 | Byte-bounded batch framer with backpressure cursor. |
| `src/stage1_dedup.rs` | Stage 1: Graph input | 20 | Dual-generation sliding idempotency filter. |
| `src/stage1_adapter.rs` | Stage 1: Graph input | 15 | Bounded in-memory intake queue adapter. |
| `src/stage1_vectors.rs` | Stage 1: Graph input | 4 | Golden fixture vectors for Spectral Graph Partitioning & Cheeger Cut Engine. |
| `src/stage2_validator.rs` | Stage 2: sparse Laplacian | 14 | Monotonic watermark & precondition verifier. |
| `src/stage2_policy.rs` | Stage 2: sparse Laplacian | 20 | Priority-sorted Deny-Overrides policy engine with TTL expiry. |
| `src/stage2_normalizer.rs` | Stage 2: sparse Laplacian | 8 | Canonical min-max normalizer & BPS converter. |
| `src/stage2_dag.rs` | Stage 2: sparse Laplacian | 28 | Kahn topological DAG acyclicity verifier. |
| `src/stage2_quarantine.rs` | Stage 2: sparse Laplacian | 17 | Bounded Dead-Letter Quarantine Store. |
| `src/stage2_rules_lut.rs` | Stage 2: sparse Laplacian | 1 | Calibrated Stage-2 LUT thresholds. |
| `src/stage3_kernel.rs` | Stage 3: eigensolver adapter | 17 | Primary scientific-compute domain kernel. |
| `src/stage3_novel_engine.rs` | Stage 3: eigensolver adapter | 45 | Novel domain algorithm (ricci-spectral) |
| `src/stage3_state_machine.rs` | Stage 3: eigensolver adapter | 10 | Lifecycle DFA state machine. |
| `src/stage3_scoring.rs` | Stage 3: eigensolver adapter | 6 | Compensated weighted score aggregator. |
| `src/stage3_partitioner.rs` | Stage 3: eigensolver adapter | 4 | Consistent shard partitioner. |
| `src/stage3_journal.rs` | Stage 3: eigensolver adapter | 25 | Tamper-evident hash-chained journal. |
| `src/stage3_window.rs` | Stage 3: eigensolver adapter | 8 | Sliding-window EWMA tracker. |
| `src/stage3_solver_lut.rs` | Stage 3: eigensolver adapter | 1 | Repo calibration constants. |
| `src/stage4_lru_cache.rs` | Stage 4: partition/cut scorer | 14 | Bounded LRU cache tracking hits, misses & evictions. |
| `src/stage4_token_bucket.rs` | Stage 4: partition/cut scorer | 13 | Monotonic-clock Token Bucket limiter. |
| `src/stage4_circuit_breaker.rs` | Stage 4: partition/cut scorer | 15 | CLOSED/OPEN/HALF_OPEN circuit breaker. |
| `src/stage4_exporter.rs` | Stage 4: partition/cut scorer | 2 | Secret-redacting Prometheus exporter. |
| `src/stage4_pro_scheduler.rs` | Stage 5: Telemetry & Operational Runner | 7 | Weighted fair partition scheduler. |
| `src/stage4_telemetry.rs` | Stage 5: Telemetry & Operational Runner | 9 | O(1)-memory fixed-bucket HDR latency histogram. |
| `src/stage4_replay.rs` | Stage 5: Telemetry & Operational Runner | 4 | Canonical checkpoint replay digest. |
| `src/stage3_orchestrator.rs` | Stage 3: eigensolver adapter | 59 | Pure Stage 1->N DAG pipeline orchestrator. |
| `src/main.rs` | Stage 5: Telemetry & Operational Runner | 2 | CLI entrypoint running Stage 1->N + novel kernel. |
| `tests/test_unit_core.rs` | Verification Suite | 8 | Rust suite 1: orchestrator, novel kernel, NaN & cycle checks. |
| `tests/test_domain_novel.rs` | Verification Suite | 8 | Rust suite 2: orchestrator, novel kernel, NaN & cycle checks. |
| `tests/test_boundary_guards.rs` | Verification Suite | 8 | Rust suite 3: orchestrator, novel kernel, NaN & cycle checks. |
| `tests/test_property_invariants.rs` | Verification Suite | 8 | Rust suite 4: orchestrator, novel kernel, NaN & cycle checks. |
| `tests/test_integration_pipeline.rs` | Verification Suite | 8 | Rust suite 5: orchestrator, novel kernel, NaN & cycle checks. |
| `tests/test_adversarial_corruption.rs` | Verification Suite | 8 | Rust suite 6: orchestrator, novel kernel, NaN & cycle checks. |
| `tests/test_concurrency_churn.rs` | Verification Suite | 8 | Rust suite 7: orchestrator, novel kernel, NaN & cycle checks. |
| `tests/test_smoke_cli.rs` | Verification Suite | 8 | Rust suite 8: orchestrator, novel kernel, NaN & cycle checks. |
| `benches/bench_steady_state.rs` | Benchmarks | 2 | Rust steady-state benchmark. |
| `benches/bench_scale_memory.rs` | Benchmarks | 2 | Rust capacity bound check. |
| `examples/quickstart.rs` | Examples | 2 | Minimal Rust quickstart. |
