# sha256-fnrir

## NOTE

I removed backends since you can just adjust the opt level for a dep in a
workspace:

```toml
[profile.dev.package]
sha2.opt-level = 3
```
