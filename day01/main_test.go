package main

import (
	"os"
	"strings"
	"testing"
)

// Expected answers for the example input.
const (
	wantPart1 = 186276
	wantPart2 = 193050
)

func TestPart1(t *testing.T) {
	if got := part1(readExample(t, "example.txt")); got != wantPart1 {
		t.Errorf("part1() = %d, want %d", got, wantPart1)
	}
}

func TestPart2(t *testing.T) {
	// Part 2 sometimes has its own example: put it in example2.txt.
	if got := part2(readExample(t, "example2.txt", "example.txt")); got != wantPart2 {
		t.Errorf("part2() = %d, want %d", got, wantPart2)
	}
}

// readExample returns the first of the named files that exists and isn't
// empty, and skips the test when none does.
func readExample(t *testing.T, names ...string) string {
	t.Helper()
	for _, name := range names {
		data, err := os.ReadFile(name)
		if err != nil && !os.IsNotExist(err) {
			t.Fatal(err)
		}
		if s := strings.TrimRight(string(data), "\n"); s != "" {
			return s
		}
	}
	t.Skipf("no example yet: paste it into %s", names[len(names)-1])
	return ""
}
