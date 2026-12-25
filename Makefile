# Shortcuts for the everyday commands, from the root of the repository. `make` alone lists them.

# The Blood installer puts the compiler here, which is not always on the PATH.
export PATH := $(HOME)/.blood/bin:$(PATH)

WGPU := blood/render/vendor/wgpu/include/webgpu/wgpu.h
SECONDS ?= 20

# Shared between checks, builds and tests, so that none starts during a benchmark: see tools/bench.sh.
TURN := $(if $(shell command -v flock),flock -o -s "$${XDG_RUNTIME_DIR:-/tmp}/offscroll-bench.lock")

.DEFAULT_GOAL := help
.PHONY: help setup build run check test verify bench release-preview release clean

help: ## List the commands
	@awk -F ':.*## ' '/^[a-z-]+:.*## / { printf "  %-16s %s\n", $$1, $$2 }' $(MAKEFILE_LIST)

setup: ## Download the dependencies and enable the git hooks, once per clone
	cd blood && tools/fetch_wgpu.sh
	cd blood && blood pkg fetch
	git config core.hooksPath .githooks

# Runs the setup by itself on a fresh clone.
$(WGPU):
	$(MAKE) setup

build: | $(WGPU) ## Build the game into blood/out/game
	cd blood && $(TURN) blood build game.main -o out/game

run: build ## Build and play, options in ARGS="--windowed --match zibel,ghanta:cpu7"
	cd blood && out/game $(ARGS)

check: | $(WGPU) ## Typecheck and lint
	cd blood && $(TURN) blood check
	cd blood && $(TURN) blood lint

test: | $(WGPU) ## Run the tests, of one package with PKG=sim, more options in ARGS="-k ledge"
	cd blood && $(TURN) blood test $(PKG) --release --timeout 400 $(ARGS)

verify: check test ## Everything to run before a commit

bench: build ## Measure frame times, with 1% lows, for SECONDS=20, once the machine is quiet
	tools/bench.sh --bench $(SECONDS)

release-preview: ## Show the next version and its notes, change nothing
	tools/release.sh --dry-run

release: ## Check, update the changelog, commit and tag, push nothing
	tools/release.sh

clean: ## Delete the built executables
	rm -rf blood/out
