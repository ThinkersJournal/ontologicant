# ant-trace

The reason trace shared by the Ant field projects (OntologicAnt, EpistemologicAnt, SemanticAnt): a `Verdict<T>` is a value together with the
`Reason`s that produced it, and a `Reason` can point at a `ByteRange` of the original text.

```rust
use ant_trace::{ByteRange, Reason, Verdict};

let verdict = Verdict::new(true)
    .because(Reason::new("demo.rule", "no span"))
    .because(Reason::at("demo.span", ByteRange::new(0, 5).unwrap(), "the first five bytes"));

assert!(verdict.value);
for reason in &verdict.reasons {
    println!("[{}] {}", reason.rule, reason.note);
}
```

- `Verdict<T>` has public fields `value: T` and `reasons: Vec<Reason>`. `Verdict::new(value)` starts with no reasons; `.because(reason)` appends one.
- `.map(f)` consumes the verdict and takes `FnOnce(T) -> U`; `.and_then(f)` takes `FnOnce(T) -> Verdict<U>` and appends the returned verdict's reasons after the existing ones. Neither adds or removes a reason itself, so reasons stay in the order they were added.
- `Reason::new(rule: &'static str, note: impl Into<String>)` has no range. `Reason::at(rule, range, note)` takes `impl Into<ByteRange>`: a `ByteRange` (build it with `ByteRange::new(..)?`), not a std `Range<usize>` or a tuple. A downstream crate may add its own `From<..> for ByteRange`.
- `ByteRange::new(start, end) -> Result<ByteRange, InvalidRange>` is half-open and fails when `start > end`; `.start()` and `.end()` read it back. `ByteRange` is `Debug + Copy + Eq + Hash + Ord`; `InvalidRange` is `Debug + Display + Error` (its message for `new(5, 2)` is `invalid byte range 5..2: start is after end`) and is only ever returned by `ByteRange::new` or by the `TryFrom<(usize, usize)>` that calls it (match it with `Err(_)`). `TryFrom<(usize, usize)>` also works.
- `Reason` has three public fields: `rule: &'static str` (a stable id a caller may match on), `span: Option<ByteRange>` (`None` for `Reason::new`) and `note: String` (human text that may change). `Reason` and `Verdict` derive `Debug` and `Clone`, and `PartialEq` (`Reason` also `Eq`).
- A `ByteRange` need not lie inside any particular text, and an empty range such as `ByteRange::new(3, 3)` is valid.

`Reason` and `Verdict` were copied from `semanticant-core` (`reason.rs`, semanticant main 4bcb9c9d680c; same licence, credit kept); `ByteRange` replaces
that crate's `Span`. A type is added here only when two field libraries use it (`docs/ANT-TRACE-DESIGN-NOTE.md` in the OntologicAnt repository).

Who uses it: the next semanticant release (0.2.0, not released yet) is meant to re-export it; nothing re-exports it today. No other crate in the OntologicAnt workspace depends on `ant-trace` yet; they pick it up through semanticant once they move to that release.

Not published yet: crates.io had no crate of this name when last read (2026-12-24). Until it is, depend on it by path from a checkout of `https://github.com/ThinkersJournal/ontologicant`: the crate is the directory `crates/ant-trace` of that checkout, its version is the workspace version (0.1.0) and it needs Rust 1.88 or newer. In your `Cargo.toml`, with the checkout at `<checkout>`:

```toml
[dependencies]
ant-trace = { path = "<checkout>/crates/ant-trace" }
```

The design note is `docs/ANT-TRACE-DESIGN-NOTE.md` in that checkout.

Licensed under either of Apache-2.0 or MIT, at your option.
