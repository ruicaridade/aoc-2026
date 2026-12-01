package main

import (
	"cmp"
	_ "embed"
	"fmt"
	"maps"
	"slices"
	"strconv"
	"strings"
)

//go:embed input.txt
var input string

func sortedIds(input string) []int {
	lines := strings.Split(input, "\n")

	seen := map[string]int{}
	for _, line := range lines {
		seen[line] += 1
	}

	keys := slices.Collect(maps.Keys(seen))
	slices.SortFunc(keys, func(a, b string) int {
		return cmp.Compare(seen[b], seen[a])
	})

	var ids []int = make([]int, len(keys))
	for i, key := range keys {
		key, err := strconv.Atoi(key)
		if err != nil {
			panic(err)
		}

		ids[i] = key
	}

	return ids
}

func part1(input string) int {
	ids := sortedIds(input)

	result := 0
	for i := range 3 {
		if result == 0 {
			result = ids[i]
		} else {
			result *= ids[i]
		}
	}

	return result
}

func part2(input string) int {
	ids := sortedIds(input)
	length := len(ids)

	result := 0
	for i := range 3 {
		if result == 0 {
			result = ids[length-i-1]
		} else {
			result *= ids[length-i-1]
		}
	}

	return result
}

func main() {
	input := strings.TrimRight(input, "\n")
	fmt.Println("Part 1:", part1(input))
	fmt.Println("Part 2:", part2(input))
}
