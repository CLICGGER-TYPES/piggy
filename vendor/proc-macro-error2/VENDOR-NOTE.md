Upstream: https://crates.io/crates/proc-macro-error2/2.0.1
Archive SHA-256 (Cargo.lock checksum): 11ec05c52be0a07b08061f7dd003e7d7092e0472bc731b4af7bb1ef876109802

Local change: make the existing `proc_macro` extern crate public so the crate's
public re-export compiles without a future-incompatibility warning. All other
runtime source is copied from the upstream 2.0.1 registry package. The manifest
keeps upstream package metadata, runtime dependencies, features, and lint policy;
unavailable test targets and development dependencies are omitted.
