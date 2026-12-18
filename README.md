# ![trykklar](https://trykklar.org/media/logo.svg)

[![Crates.io](https://img.shields.io/crates/v/trykklar.svg)](https://crates.io/crates/trykklar)
[![builds.sr.ht status](https://builds.sr.ht/~maunke/trykklar.svg)](https://builds.sr.ht/~maunke/trykklar?)
[![docs](https://docs.rs/trykklar/badge.svg)](https://docs.rs/trykklar)
[![License](https://img.shields.io/crates/l/trykklar)](#license)

`trykklar` (Danish for 'ready-to-print') is a free and open source PDF preflight engine for
packaging artwork.

## Features

- Lenient Content Walker: Fully typed iterator over each content stream operator including graphics
  state handling
- Nested content walking: From Page, FormXObject and TilingPattern
- ISO 32000-1 conform without silent defaults or fallbacks in order to have a high quality fundament
  for a preflight engine; Exact ISO spec citing on all objects to know how ISO 32000-1 related rules
  are implemented.
- Low-level PDF inspection on operator level
- Inventory helpers to get e.g. the painted bbox or painted colorspace of graphics objects
- (Nested) Optional Content book keeping
- Clear mapping between user and physical space via page user unit
- Content stack tracking to know where in a nested content stream an operator is located, e.g. in a
  tiling pattern within a form xobject
- RGBA preview rendering of pages and images (xobject or inline), backed by
  [hayro](//github.com/LaurenzV/hayro)
- Content writer on page, form xobject and tiling pattern objects, allowing to write back the raw
  operator (read from the content walker) or custom operators
- Mutable object abstraction over several preflight relevant objects like Info, FormXObjects,
  OCProperties and many more.
- Runs in the browser, compiles to WebAssembly

## License

Licensed under either of

- Apache License, Version 2.0 [LICENSE-APACHE](LICENSE-APACHE)
- MIT license [LICENSE-MIT](LICENSE-MIT)

at your option.

## Contribution

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in the
work by you, as defined in the Apache-2.0 license, shall be dual licensed as above, without any
additional terms or conditions.
