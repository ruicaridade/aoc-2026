# Advent of Code 2026

Solutions in Rust, one binary crate per day in a Cargo workspace.

```sh
make new              # scaffold today's day (e.g. day01/) from .template/
make run              # solve today's day using its input.txt (embedded)
make test             # check today's day against example.txt
make test-all         # all days
```

Pass `DAY=n` to target another day, e.g. `make run DAY=3`.
Put the expected example answers in `WANT_PART1`/`WANT_PART2` in the test module
at the bottom of `src/main.rs`. If part 2 has a different example, put it in
`example2.txt`. Inputs and examples are git-ignored.
