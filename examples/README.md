# Examples

Each crate that has a program to show keeps it in its own `examples/` folder, so cargo runs it with
`cargo run -p <crate> --example <name>`. The crates are on crates.io (0.1.1), but run these from a checkout of this repository (`git clone https://github.com/ThinkersJournal/ontologicant`), where the example files are.

| Crate | Example | What it shows |
|---|---|---|
| `ontologicant-core` | `ids` | Ids print as `e3` and `r7` and parse back; `x3` does not parse; a source records where an assertion came from. |
| `ontologicant-graph` | `text_form` | Build a two-entity graph, print its text form, read it back and get the same text. |
| `ontologicant-identity` | `merge_undo` | Two aliases propose a merge; apply it, undo it with a reason; the log only grows. |
| `ontologicant-constraints` | `disjoint` | A disjointness constraint broken by one entity, printed as `[rule] note` reasons. |
| `ontologicant-alignment` | `equivalent` | Propose, accept and retract a correspondence between two graphs. |
| `ontologicant-pack` | `load_graph` | Build a verified graph pack in memory and load a graph from it. |
| `ontologicant-kinds` | `quickstart` | The root README's first program (see below). |
| `ontologicant-kinds` | `is_a_reason` | An is-a answer, true and false, with its reason text (ids, never labels). |

## Run one

```
cargo run -p ontologicant-graph --example text_form
```

Features: none of the eight examples calls a feature-gated API (`json`, `petgraph`), so the plain command above needs no flag; the checker runs them all with `--all-features`.

## What `.expected` means

Next to seven of the eight examples sits a file with the same name and the ending `.expected`, for example
`crates/ontologicant-graph/examples/text_form.expected`. It holds exactly what the program should print. If your
output differs, either the code changed behaviour or the example did, and one of them is wrong.

`scripts/check-examples.sh` runs every example that has an `.expected` file, strips carriage returns and compares
the output with the file. It checks all of them, prints both texts for each that differs, and exits non-zero at the end if any did. CI runs
it as the step "every example prints what its .expected file says". It lists files with `git ls-files`, so an
untracked file is not run.

The `quickstart` example has no `.expected` file. `scripts/check-example.sh` (singular) compares its output with
the block after "Output of the example:" in the root README instead.

## Adding one

Put `<name>.rs` in the crate's `examples/` folder, run it, save its output as `<name>.expected` beside it, then run
`scripts/check-examples.sh`. Keep it short enough to read in one sitting, and make it print something that would
change if the behaviour it shows broke.
