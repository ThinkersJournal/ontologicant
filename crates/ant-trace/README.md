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

- `Verdict::new(value)`, `.because(reason)`, `.map(f)`, `.and_then(f)` (reasons accumulate in order).
- `Reason::new(rule, note)` has no range; `Reason::at(rule, range, note)` takes anything that converts into a `ByteRange`.
- `ByteRange::new(start, end)` is half-open and fails with `InvalidRange` when `start > end`.
- `rule` is a stable id a caller may match on; `note` is human text and may change.

`Reason` and `Verdict` were copied from `semanticant-core` (`reason.rs`, semanticant main 4bcb9c9d680c; same licence, credit kept); `ByteRange` replaces
that crate's `Span`. A type is added here only when two field libraries use it (`docs/ANT-TRACE-DESIGN-NOTE.md` in the OntologicAnt repository).

Licensed under either of Apache-2.0 or MIT, at your option.
