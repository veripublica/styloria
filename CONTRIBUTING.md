# Contributing

Contributions are welcome. `styloria` is licensed under **AGPL-3.0-only**
([`LICENSE`](./LICENSE)), and so is everything contributed to it: by opening a
pull request you agree that your contribution is licensed under AGPL-3.0-only,
and you confirm that you have the right to license it that way. You keep the
copyright in your work. There is no contributor agreement to sign.

## The most useful contribution

A stylesheet that `styloria` gets wrong: a wrong token, a parse that differs
from the CSS specifications, a serialization that does not round-trip, or a
panic. Please [open an issue](https://github.com/veripublica/styloria/issues)
with the smallest CSS that shows it, the output, and what you expected.

## Before a pull request

- For anything larger than a small fix, open an issue first, so we can agree on
  the approach before you spend time on it.
- **The specification decides.** A change in behaviour cites the clause it
  rests on. Where a browser or another tool disagrees with the spec, the spec
  wins.
- styloria has no dependencies, and a pull request should not add one.
- The commands under "Build and test" in [`AGENTS.md`](./AGENTS.md) must pass.

Report security problems as [`SECURITY.md`](./SECURITY.md) says, not in a
public issue.

Questions: baris@kayadelen.com
