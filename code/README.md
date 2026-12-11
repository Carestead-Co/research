# Research code (Apache-2.0)

The code Carestead's share-alike studies run on. Everything under `code/` is
licensed [Apache-2.0](../LICENSES/Apache-2.0.txt), whatever data it is run
over.

Carestead's own research runs inside its commercial product repository, whose
binaries accept only public domain and CC BY 4.0 data, by design. A study over
a ShareAlike source runs here instead, so nothing it reads or writes passes
through the product. Its outputs go to [`bible/share-alike/`](../bible/share-alike/)
under CC BY-SA 4.0.

## `carestead-research`

| Module | What it is | Where it came from |
|---|---|---|
| `kernel::v1` | Statistics (mean, quantile, Wilson interval, Cohen's kappa, Holm), a deterministic parallel map, and the Markdown report | The product's `research/scripture/src/kernel/v1.rs` at commit `33f04d8d5`, with only the SPDX line changed. A test holds its bytes, and its body's hash to the product's. It is frozen: a change is a `v2`. |
| `tahot` | STEPBible TAHOT Hebrew, one token per morpheme, with every English column dropped | The product's `tokens.rs` and `strongs::row_ref`, less the TAGNT reader |
| `books` | USFM book ids to OSIS codes | The product's `books.rs` |
| `rng` | The seeded SplitMix64 generator the research tracks draw from: `next_u64`, `below` (one draw per call), `advance`, `shuffle` | The product's `flock_core::scripture_connections::eval::Rng`, copied exactly, with its reference-vector tests |
| `pin` | Refuse an input whose sha256 is not the pinned one | New |
| `oracc_look` (binary) | Read-only lookups in the extracted ORACC bundles: a text's lines, words by citation form or guide word, and proper-noun glossary headwords. For private answers; a study reads through `pin` instead | New |

It reads no data by itself: a study fetches each input named in its
manifest and passes the bytes through `pin` first.

## Building

Rust 1.99 or later, and no other tools.

```bash
cd code/carestead-research
cargo test --locked
```

`Cargo.lock` is committed. Every version in it was published at least 7 days
before it was locked.
