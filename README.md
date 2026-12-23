<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">safetensors-rattle</h1>

<p align="center">
  <strong>A safetensors reader proved to accept exactly the files of a written definition, and to refuse every other byte string without a panic</strong>
  <br />
  With the interface of the Rust crate <a href="https://github.com/safetensors/safetensors"><code>safetensors</code></a>, in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/unsafe-none-brightgreen" alt="unsafe: none" />
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/tested%20against%20safetensors%200.8.0-35%2C000%2B%20cases-blue" alt="tested against safetensors 0.8.0: 35,000+ cases" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <img src="https://img.shields.io/badge/platform-x86--64%20Linux-555555?logo=linux&amp;logoColor=white" alt="platform: x86-64 Linux" />
  <a href="#use-it-with-an-ai-model"><img src="https://img.shields.io/badge/AI%20skill-included-d97757?logo=claude&amp;logoColor=white" alt="AI skill: included" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-a42e2b?logo=gnu&amp;logoColor=white" alt="license: GPL-3.0" /></a>
</p>

<p align="center">
  <a href="#quickstart">Quickstart</a> &middot;
  <a href="#formal-verification">Formal verification</a> &middot;
  <a href="#what-it-took">What it took</a> &middot;
  <a href="#design">Design</a> &middot;
  <a href="#api">API</a> &middot;
  <a href="#tests">Tests</a> &middot;
  <a href="#benchmarks">Benchmarks</a> &middot;
  <a href="#use-it-with-an-ai-model">AI skill</a> &middot;
  <a href="#faq">FAQ</a>
</p>

---

> [!WARNING]
> **This is a research project, and it isn't ready for production.** Rattle is itself a research preview, and
> nobody has audited this code. The interface may change without notice.

> [!IMPORTANT]
> - **Proved:** `read_metadata` and `deserialize` give `Ok` exactly for the files of a written
>   [definition](safetensors/specs/Format.antt), and for every other byte string the error that the definition names,
>   in the order that the crate looks for them, without a panic. Each tensor's `data` is the slice between the
>   offsets that its header names, inside the file, and no two tensors share a byte. `tensors`, `tensor`, `names`,
>   `len`, `is_empty`, `TensorView` with `dtype`, `shape` and `data`, and the sizes of the 22 types, each say what they
>   give. `serialize` gives the definition's file, and reading it back gives the same tensors and the metadata sorted
>   by key, a theorem for tensors with distinct names, none of them `__metadata__`. The [example](example/src/main.rt) uses lemmas of the library to prove that a file it writes
>   reads back with as many tensors, and that a tensor never ends past the data.
> - **Tested and not proved:** that the results are those of the crate 0.8.0, in more than 35,000 cases, most of them
>   valid files broken in one place.
> - **Missing:** reading and writing files on disk, memory maps, Python's slicing (`sliced_data`), and the
>   `View` trait: `serialize` takes `TensorView`s. [The list](#what-is-missing).
> - **Different:** the metadata is a list of pairs in the order of their keys, not a `HashMap`, and the writer writes
>   it in that order. Errors hold less. [What differs](#what-differs).
> - **Limits:** the proofs say nothing about time or memory use. A valid file is only a well-formed one: nothing here
>   says that the model in it is the one that you wanted, or harmless.

A safetensors file holds the tensors of a model: 8 bytes that give the length `n` of a header, `n` bytes of JSON that
give each tensor's type, shape and place, and then the tensors' bytes, one after another. Models are downloaded from
strangers in this format, so the reader is the part that a stranger's bytes reach first. This library has the
reader and the writer of the crate, with its names, and proves that the reader accepts exactly the valid files and
gives each tensor the bytes that its header names.

```rust
use safetensors::{SafeTensors, TensorView};

pub fn first_bytes(file: &[u8]) -> usize {
    match SafeTensors::deserialize(file) {
        Ok(st) => {
            let mut total = 0;
            for name in st.names() {
                if let Ok(view) = st.tensor(name) {
                    total += view.data().len();
                }
            }
            total
        }
        Err(_) => 0,
    }
}
```

## Features

- **A definition of the format** as one function, [`read_metadata`](safetensors/specs/Format.antt), from any bytes to
  a header or an error, that a reader of the format can check against its documentation.
- **A reader** whose result is that function's for every byte string, valid or not.
- **Tensors that stay inside the file**, with lemmas that say so for other crates to use.
- **A writer** whose file is the definition's, in the crate's order and padding, and **a theorem** that reading it back
  gives the same tensors.
- **The JSON header** read by the proved tokens of [serde_json-rattle](https://github.com/jiayaoqijia/serde_json-rattle).

## Quickstart

On x86-64 Linux, with [Bazel](https://bazel.build) (Bazelisk) and, for the tests, Rust:

```bash
# Rattle, at the commit that this repository is proved with
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)

# This repository, beside it
git clone https://github.com/jiayaoqijia/safetensors-rattle.git
cd safetensors-rattle

# Check every proof, and run the example
bazel build //...
bazel run //example

# Write the test cases with the Rust crate, and replay them with the proved program
(cd tests/oracle && cargo run --release -- ../vectors/cases.txt)
bazel run //tests/vector_test -- $PWD/tests/vectors/cases.txt

# The same benchmark here and with the Rust crate
bazel run //bench
(cd bench/rust && cargo run --release)
```

The first build also checks the proofs of Rattle's standard library, which took about half an hour on 8 cores. Those of
this repository take some minutes more. The example prints:

```
file of 171 bytes, 2 tensors read back
weight: F32 [1, 2], 8 bytes, ending at 8
bias: U8 [3], 3 bytes, ending at 11
one byte short: MetadataIncompleteBuffer
```

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "safetensors_rattle")
local_path_override(module_name = "safetensors_rattle", path = "../safetensors-rattle")
```

and depend on the library in your `BUILD.bazel`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "@rattle//library/std",
        "@safetensors_rattle//safetensors",
    ],
)
```

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails. The definition of a valid file
is in [`safetensors/specs/Format.antt`](safetensors/specs/Format.antt). Its top is this:

```
-- A file: the header's length, the header, and the tensors one after the other to the end of the file.
abbrev pub read_metadata : Bytes → Result (ℕ × Metadata) SafeTensorError
read_metadata b =
    elim (frame b) [
      | Err e ↦ Err e
      | Ok n ↦ elim (parse (take n (drop 8 b))) [
          | Err e ↦ Err e
          | Ok md ↦ elim (walk 0 md.tensors) [ | Err e ↦ Err e | Ok end ↦ ends (length b) n end md ]
        ]
    ]
```

`frame` reads the length and checks it against 100,000,000 and the file. `parse` checks that the header is UTF-8, reads
its JSON tokens, and runs them through a machine of a dozen states that knows `__metadata__` and the three fields of a
tensor, skips unknown fields to a depth of 128, and keeps the last of two tensors with one name. `walk` checks, in the
order of the offsets, that each tensor starts where the one before ended and has the length of its type and shape.
`ends` checks that the last one ends at the end of the file. And the reader's contract:

```rust
pub fn read_metadata(buffer: &'data [u8]) -> Result<(usize, Metadata), SafeTensorError>
    ensures { result ≡ specs.read_metadata buffer.now }
```

### What is proved

- `read_metadata` and `deserialize` give the definition's answer for every byte string: `Ok` exactly for the valid
  files, and otherwise its error. Neither panics.
- A `SafeTensors` value holds the proof that its tensors lie one after another from 0 to the end of its data. The
  lemma `walk-inside` gives from it that every tensor lies inside the data and has its size, and `walk-apart` that
  every tensor ends before any later one starts.
- `tensors` gives every tensor in the order of its offsets with the bytes between its offsets, `tensor` the tensor of a
  name or `TensorNotFound`, `names`, `len` and `is_empty` what they say.
- `TensorView::new` gives a view exactly when the data's length is what the type and shape need, and the error
  otherwise. `Dtype::bitsize` and the names of the types are those of the crate.
- **The round trip.** For tensors with distinct names, none called `__metadata__`, that `serialize` writes to a
  file, `read_metadata` of the file gives the same names, types, shapes and bytes, in the order of their offsets, and
  the metadata sorted by key: `round-trip` in [`safetensors/lemmas/RoundTrip.antt`](safetensors/lemmas/RoundTrip.antt).
  Beside it, `names-apart` says that the names of any header that `read_metadata` accepts are distinct.
- `serialize` gives the definition's file: the tensors by type, the widest first, then by name, each right after the
  one before; the header, padded with spaces to a multiple of 8; and `HeaderTooLarge` or the layout's error when one
  applies.
- Every function is `#[total]`, and every program here has no undefined behaviour, whatever its input.

[SOUNDNESS.md](SOUNDNESS.md) says this in full, with what is not proved.

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The definition and the contracts.** A proof shows that the code does what they say, not that they say what you
  want. Compare the definition with the format's documentation.
- **The JSON packages** copied from serde_json-rattle, whose proofs are checked here too.
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the standard
  library, and the model of the processor and of Linux. Rattle's [threat
  model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that
  it has verified. [`tests/vector_test`](tests/vector_test) is such a program.

**The proofs say nothing about time or memory.** Every function of the library is `#[total]`, so each call ends, but
how long it takes and how much memory it uses are not stated. A program can still end because it has no stack or heap
left.

## What it took

Lines of the library, without comments and blank ones:

| Package | Code | Contracts and specification | Proofs |
|:--|--:|--:|--:|
| `safetensors` | 811 | 539 | 273 |

The JSON packages from serde_json-rattle are not counted, nor the lemmas for users in `safetensors/lemmas`, about
2,000 lines more, most of them the round trip. The work was in giving the reader the same structure as the
definition: a token machine whose `step` the specification mirrors, a `BTreeMap` for the names whose result the
specification gives as a fold, and a second one, keyed by the offsets, for the order. With that, most functions proved
by the tactic alone. The hand proofs are the loops over maps, through a function that collects a map's entries, and
the lemmas about `walk`, by induction on the tensors. The round trip took the most: the writer's JSON tokens run
through the reader's machine, numbers spelled and read back, and the two maps of the reader shown to put the
written tensors back in place order, each starting where the last ended.

## Design

- The header's JSON is read once into tokens, by the proved decoder of serde_json-rattle, and the tokens go through a
  machine with one method for each state. The specification has the same machine as functions, so that the proof of
  the code is a step at a time.
- The names are kept in a `BTreeMap`, which keeps the last of two equal names, as the crate's `HashMap` does. A second
  map, whose keys are the offsets in big-endian bytes and the name, sorts the tensors by their offsets, so that the
  order is the same on every run.
- `deserialize` borrows the file. A view's bytes are a slice of it.

## API

| Crate | Here |
|:--|:--|
| `SafeTensors::deserialize`, `read_metadata` | The same |
| `SafeTensors::tensors`, `iter`, `names`, `len`, `is_empty`, `tensor` | The same, but `iter`: `tensors` gives the same in the order of the offsets |
| `Metadata::metadata`, `tensors` | A list of pairs in the order of the keys, and the tensors in the order of their offsets |
| `TensorView::new`, `dtype`, `shape`, `data` | The same |
| `Dtype` and `bitsize` | The same 22 types |
| `serialize(data, data_info)` | Takes a `Vec` of names and `TensorView`s, and the metadata as a list of pairs |
| `SafeTensorError` | The same kinds |

### What is missing

- `serialize_to_file`, `SafeTensors::deserialize` from a file and memory maps.
- `TensorView::sliced_data` and Python's slicing.
- The `View` trait, `Metadata::new`, `info`, `offset_keys` and `data_len`.
- A proof that reading a written file gives back its tensors: the tests check it on every file that they write.

### What differs

- The metadata is a list of pairs in the order of their keys, not a `HashMap`, and `serialize` writes it in that
  order. For one key, the file is the crate's.
- `serialize` writes two tensors with the same name once, the last one.
- A tensor's entry in the header has to be a JSON object with `dtype`, `shape` and `data_offsets`, and its type a JSON
  string. No other form is read.
- Don't name a tensor `__metadata__`: `serialize` writes it, but the reader takes that name for the metadata and refuses
  the file.
- `InvalidHeader` and `InvalidHeaderDeserialization` hold no error of their own, and `InvalidTensorView` no type,
  shape or length.

## Use it with an AI model

[`skills/safetensors-rattle`](skills/safetensors-rattle/SKILL.md) is a skill for Claude Code and other tools that read
[Agent Skills](https://agentskills.io). It tells the model how to add the library to a project, what each function
promises, and how to use the lemmas in a proof. In Claude Code:

```
/plugin marketplace add jiayaoqijia/safetensors-rattle
/plugin install safetensors-rattle@safetensors-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
cp -r skills/safetensors-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Read a safetensors file and prove that the sum of the tensors' lengths is at most the file's length.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`safetensors/src`](safetensors/src) | The code, with its contracts |
| [`safetensors/specs`](safetensors/specs) | The definition of the format |
| [`safetensors/proofs`](safetensors/proofs) | The proofs |
| [`safetensors/lemmas`](safetensors/lemmas) | The lemmas for users |
| `json_text`, `json_number`, `json_codec`, `json_shape`, `serde_json` | The JSON packages, from serde_json-rattle |
| [`example`](example) | A program that writes and reads a file, with proofs that use the lemmas |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that writes test cases with the Rust crate |
| [`tests/vector_test`](tests/vector_test) | The proved program that replays them |
| [`bench`](bench) | The benchmarks, here and in Rust |

## Tests

The proved program goes through more than 35,000 cases, and compares each with what the Rust crate 0.8.0 gives. More
than 32,000 are files to read: valid files that the crate wrote, with tensors of all 22 types, names with escapes and bytes outside ASCII,
and metadata, each broken in one of two dozen ways, such as a flipped bit, a cut, bytes added, a wrong length, a field
twice or missing, a type's name changed, numbers that are negative, fractions or too large, offsets swapped, deep
nesting, bytes that aren't UTF-8, and whitespace. An answer is the error's kind, or the metadata and every tensor's name,
type, shape, offsets and bytes. About 2,800 are tensors to write, whose file must be the crate's byte for byte and must read
back to the same tensors.

There is no CI. Checking the proofs needs a large machine, so each version is built and tested on a Linux machine
before it is pushed.

## Benchmarks

Writing and reading a file of 2,000 `F32` tensors of 16 × 8, about 1.2 MB, as [`bench`](bench/src/main.rs) and
[`bench/rust`](bench/rust/src/main.rs) do it: the best of 31 runs, then the best of three such runs, on a shared
x86-64 Linux machine under load.

| | This library | The Rust crate 0.8.0, LTO |
|:--|--:|--:|
| `serialize` | 4.42 ms | 0.90 ms |
| `deserialize` | 3.28 ms | 1.87 ms |
| `deserialize`, then each tensor by its name | 3.69 ms | 2.05 ms |

The proved reader is about 1.8 times slower. It reads the header into tokens first, and copies each name into the
maps that find repeated names, put the tensors in order and look them up by name. A `SafeTensors` value keeps the
map from each name to its tensor's place, with the proof that the map finds the same tensor as a search of the list.

## FAQ

### Is it ready for production?

No. It is a research project, and nobody has audited it.

### Can I use it from Rust or C?

Not yet. Rattle builds Rattle programs, and the guarantees hold in a program that it has verified.

### How do I prove something about the tensors of a file?

Take the lemmas of [`safetensors/lemmas/Layout.antt`](safetensors/lemmas/Layout.antt) with the invariant that a
`SafeTensors` value holds, as the [example](example/proofs/Lib.antt) does in four lines. For a file that you wrote,
`round-trip` and `round-trip-count` in [`safetensors/lemmas/RoundTrip.antt`](safetensors/lemmas/RoundTrip.antt) say
what reading it gives, as `write_checked` in the example uses.

### Do I have to read the proofs?

No. Read the definition and the contracts of the functions that you call. The proofs are checked by the build.

### What happens if I change the code?

The build checks the proofs again, and fails if one no longer holds.

## Security

Nobody has audited this code. If you think that you have found a security bug, please report it
[privately](https://github.com/jiayaoqijia/safetensors-rattle/security/advisories/new), and not in a public issue.
[SECURITY.md](SECURITY.md) says what counts as one. A contract that is proved but says the wrong thing does.

## Contributing

Issues and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) says what a change needs.

## License and credits

safetensors-rattle is free software under the [GNU General Public License, version 3](LICENSE). You may use, study,
change and share it. If you distribute a program that contains it, that program has to be under a compatible license,
with its source.

The format and the interface follow [`safetensors`](https://github.com/safetensors/safetensors) by Hugging Face, under
the Apache License 2.0. Its authors have no part in this library. The JSON packages come from
[serde_json-rattle](https://github.com/jiayaoqijia/serde_json-rattle). [THIRD_PARTY.md](THIRD_PARTY.md) says what comes
from where, and names related work.

The layout of this page follows [mlkem-native](https://github.com/pq-code-package/mlkem-native) and
[ETH2030](https://github.com/alt-research/eth2030).
