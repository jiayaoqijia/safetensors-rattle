# What the proofs show

Rattle checks a proof about each program that it builds. This page says what the proofs here claim, what they rest on
and what they leave open. Rattle's own [threat
model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
has the details.

## The definition of a file

[`safetensors/specs/Format.antt`](safetensors/specs/Format.antt) defines `read_metadata`, which gives for any bytes
either the header's length and what the header says, or the error that the crate gives. In short, a file is valid
when:

- it has at least 8 bytes, and they give, little-endian, a header length `n` of at most 100,000,000 that fits in the
  rest of the file;
- the header's `n` bytes are UTF-8, and one JSON object with fewer than 128 levels of nesting, whose strings are UTF-8
  after their escapes are decoded, with only spaces, tabs and line breaks between the tokens;
- `__metadata__`, if it is there, is `null` or an object of strings, and is there once;
- every other member is a tensor: an object with exactly one `dtype` of the 22 names, one `shape` of whole numbers and
  one `data_offsets` of two whole numbers below 2^64, in any order and with any other members, which are skipped. For a
  name given twice, the last one counts;
- in the order of their offsets, each tensor starts where the one before ended, from 0, and its two offsets are in
  order; the product of the shape and the type's bits fits in 64 bits, is a whole number of bytes, and is the
  tensor's length;
- the last tensor ends exactly at the end of the file.

## What is proved

**The reader gives what the definition gives, for every byte string.** `SafeTensors::read_metadata(buffer)` returns
exactly `read_metadata buffer.now`: the same `Ok` for every valid file and the same error, in the same order, for every
other. `SafeTensors::deserialize` gives `Ok` exactly when `read_metadata` does, with that metadata and the data that
follows the header, and otherwise the same error. Neither panics.

**Each tensor's data is the slice that its header names.** `tensors` gives every tensor in the order of its offsets,
with its name, type, shape and the bytes between its offsets. `tensor(name)` gives the first tensor of that name, or
`TensorNotFound` when there is none. `names` and `len` give the names and their count in that order, and `is_empty`
whether there are none. A `SafeTensors` value always holds the proof that its tensors lie one after another from 0 to
the end of its data.

**No tensor reaches outside the file, and no two share a byte.** In
[`safetensors/lemmas/Layout.antt`](safetensors/lemmas/Layout.antt), `walk-inside` says that every tensor lies between
the start and the end of the data, and is as long as its type and shape need; `walk-apart` says that every tensor ends
before any later one starts. Other crates may use both, as the [example](example/src/main.rt) does.

**Reading a written file gives back its tensors.** In
[`safetensors/lemmas/RoundTrip.antt`](safetensors/lemmas/RoundTrip.antt), `round-trip` says: if the tensors' names are
distinct, UTF-8 and none is `__metadata__`, their dimensions fit in a `usize`, the metadata's strings are UTF-8, and
`serialize` gives `Ok file`, then `read_metadata file` gives `Ok`, its metadata is the metadata sorted by key, and the
views of its tensors over the data after the header are those written, names, types, shapes and bytes, in another
order (`Perm`). `names-apart` says that every header that `read_metadata` accepts has distinct names.

**`TensorView::new` gives a view exactly when the bytes are as many as the type and shape need**, and otherwise the
error that says why. `dtype`, `shape` and `data` give back what it was made of.

**The writer gives the definition's file.** `serialize` returns exactly `serialize tensors metadata` of the
definition: the tensors in the crate's order, by type with the widest first and then by name, each placed right after
the one before; the header's JSON tokens, padded with spaces to a multiple of 8 bytes; its length; and the tensors'
bytes. It gives `HeaderTooLarge` above 100,000,000 bytes, and the reader's layout error if a view's length doesn't fit
its type and shape.

**Every function of the library is `#[total]`**: each call ends, for every input, and none panics.

**Every program that Bazel builds here has no undefined behaviour, whatever its input.** Those are the ones in
`example`, `tests/vector_test` and `bench`. None reads or writes out of bounds, or uses freed or uninitialised memory.

- The proof covers a program with every crate below it, and with Rattle's standard library.
- It reaches down to the x86-64 executable.
- No crate uses `unsafe` or calls foreign code. None sets `proved = False`, lists modules as `unproved` or adds an
  axiom.

A program of yours that uses the library needs its own build, and gets its own proof.

## What is not proved, or not here

| Question | What there is instead |
|:--|:--|
| Does it behave as the Rust crate does? | The results are the same in more than 35,000 cases. The contracts say nothing of the crate |
| How long does a read take? | Not proved. Each call ends, and the [benchmarks](README.md#benchmarks) measure some |
| How much memory does a read use? | Not proved. It keeps the header's tokens, a copy of the names and the metadata, and borrows the data |
| Is the definition what the format's documentation says? | That is for a reader to judge. It is short, and the tests compare the results |
| Can a program run out of memory or stack? | Nothing. Either one ends the program, and the theorem allows that |

## Where the definition departs from the crate

- **The metadata comes in the order of its keys,** as a list of pairs, and the writer writes it in that order.
- **Two tensors given to the writer with the same name are written once,** the last one.
- **An error holds less.** `InvalidHeader` and `InvalidHeaderDeserialization` hold no error of their own, and
  `InvalidTensorView` no type, shape or length.

## What the proofs rest on

- **The definition and the contracts.** A proof shows that the code does what they say, not that they say what you
  want.
- **The JSON packages** copied from serde_json-rattle, whose proofs are checked here with the rest.
- **AnTT**, which checks the proofs. It is new.
- **Rattle's front end**, which turns the source into the form that the proofs are about. It isn't proved correct, and
  is known to compile some programs wrongly. Such a program still gets its proof, but of something other than what the
  source says. The tests run a program that was proved, so they would show a wrong result.
- **The definitions**: what that form means, the logic, and the contracts of the standard library, among them those of
  slices, `str`, `String`, `Vec`, `BTreeMap` and the checked arithmetic of the integers.
- **The machine model**: an x86-64-v3 processor and Linux, as Rattle describes them.
- **The build**: Rattle's own executable, Bazel and its caches.
