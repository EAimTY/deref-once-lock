# deref-once-lock

[![Version](https://img.shields.io/crates/v/deref-once-lock.svg?style=flat)](https://crates.io/crates/deref-once-lock)
[![Documentation](https://img.shields.io/badge/docs-release-brightgreen.svg?style=flat)](https://docs.rs/deref-once-lock)
[![License](https://img.shields.io/crates/l/deref-once-lock.svg?style=flat)](https://github.com/EAimTY/deref-once-lock/blob/master/LICENSE)

`deref-once-lock` provides [`OnceLock`], a small wrapper around
[`std::sync::OnceLock`] that mirrors the standard API and dereferences to the
initialized value.

Use `get` or `get_or_init` when the cell may still be empty. Dereferencing an
uninitialized cell panics.

```rust
use deref_once_lock::OnceLock;

static CONFIG: OnceLock<String> = OnceLock::new();

CONFIG.set(String::from("ready")).unwrap();

assert_eq!(CONFIG.get(), Some(&String::from("ready")));
assert_eq!(CONFIG.len(), 5);
assert_eq!(CONFIG.as_str(), "ready");
```

[`OnceLock`] adds `Deref` and `DerefMut` on top of the standard cell API, so an
initialized cell can be used like `&T` in method calls and coercions.

```rust
use deref_once_lock::OnceLock;

let mut cell = OnceLock::from(Vec::<u8>::new());
cell.push(1);
cell.push(2);

assert_eq!(&*cell, &[1, 2]);
```

`OnceLock<T>` is `#[repr(transparent)]` over `std::sync::OnceLock<T>`, so it has
the same layout and ABI and is transmute-able in unsafe code.

The API forwards the stable initialization and extraction methods from
`std::sync::OnceLock`, including `set`, `get_or_init`, `take`, and
`into_inner`.

## License

Licensed under either of:

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
- MIT license ([LICENSE-MIT](LICENSE-MIT))

at your option.
