# Advent of Code 2026

Solutions in Go, one `package main` per day.

```sh
make new              # scaffold today's day (e.g. day01/) from .template/
make run              # solve today's day using its input.txt (embedded)
make test             # check today's day against example.txt
make test-all         # all days
```

Pass `DAY=n` to target another day, e.g. `make run DAY=3`.
Put the expected example answers in `wantPart1`/`wantPart2` at the top of `main_test.go`. If part 2 has a different
example, put it in `example2.txt`. Inputs and examples are git-ignored.
