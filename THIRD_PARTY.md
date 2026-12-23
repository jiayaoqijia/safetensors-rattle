# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## The Rust crate `safetensors`

[`safetensors`](https://github.com/safetensors/safetensors) 0.8.0 is by Hugging Face and its contributors, under the
[Apache License 2.0](licenses/safetensors/LICENSE). The format, the names of the functions, types, errors and data
types in `safetensors/src`, the order in which the reader looks for errors, and the order in which the writer puts the
tensors are the crate's. The code is new. `tests/oracle` and `bench/rust` depend on the crate, and `cargo` downloads it.
No copy of it is in this repository.

## The JSON packages, from serde_json-rattle

The packages `json_text`, `json_number`, `json_codec`, `json_shape` and `serde_json` are copied without change from
[serde_json-rattle](https://github.com/jiayaoqijia/serde_json-rattle) at commit `69861dc`, under GPL-3.0, by the same
author. They give the header's JSON tokens, with a proof that the tokens are those of the text, the strings decoded,
and that the text is one JSON value. The copied files are each package's `BUILD.bazel`, `src`, `specs` and `proofs`.

## The frame of the repository

The frame of `example`, `tests` and `bench`, and of the pages, follows other ports by the same author, such as
[winnow-rattle](https://github.com/jiayaoqijia/winnow-rattle), under GPL-3.0.

## The random numbers of the tests

`tests/oracle/src/main.rs` has an xorshift generator, by George Marsaglia, and `bench` a linear congruential one with
the constants of Donald Knuth's MMIX. Both are well known and free of terms.

## Needed to build

[Rattle](https://github.com/anthropics/rattle) and its standard library are under the Apache License 2.0. They aren't
part of this repository, but a program that you build contains parts of them.

## Related work

[PraxisGrove/rattle-safetensors](https://github.com/PraxisGrove/rattle-safetensors) is another Rattle library for the
same format, with a writer and a validator. Nothing here comes from it.
