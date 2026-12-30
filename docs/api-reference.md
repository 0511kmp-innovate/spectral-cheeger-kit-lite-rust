# API Reference

- **Pipeline:** Graph input → sparse Laplacian → eigensolver adapter → partition/cut scorer
- **Verification Strategy:** Known partitions; eigen residuals; cut quality and scaling benchmarks
- Every entrypoint validates finite numbers, bounded lengths, and returns explicit typed errors rather than crashing.
