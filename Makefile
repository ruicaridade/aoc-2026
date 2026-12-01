# Usage: make <target> [DAY=n]   (DAY defaults to today's date)
DAY ?= $(shell date +%-d)
DIR := $(shell printf 'day%02d' $$(echo '$(DAY)' | sed 's/^0*//') 2>/dev/null)

.PHONY: help new run test test-all

help:
	@echo "make new      [DAY=n]  scaffold $(DIR)/ from .template/"
	@echo "make run      [DAY=n]  solve $(DIR) with its input.txt"
	@echo "make test     [DAY=n]  run $(DIR) example tests"
	@echo "make test-all          run every day's tests"

new:
	@echo '$(DAY)' | grep -qE '^[0-9]+$$' || { echo "DAY must be a number" >&2; exit 1; }
	@test ! -e $(DIR) || { echo "$(DIR) already exists" >&2; exit 1; }
	@cp -r .template $(DIR)
	@touch $(DIR)/input.txt $(DIR)/example.txt
	@echo "created $(DIR) — paste your input into $(DIR)/input.txt and the example into $(DIR)/example.txt"

run:
	@go run ./$(DIR)

test:
	@go test -v ./$(DIR)

test-all:
	@go test ./...
