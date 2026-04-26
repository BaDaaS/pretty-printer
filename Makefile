CARGO ?= cargo

.PHONY: help
help: ## Ask for help!
	@grep -E '^[a-zA-Z0-9_-]+:.*?## .*$$' $(MAKEFILE_LIST) | sort | \
		awk 'BEGIN {FS = ":.*?## "}; \
		{printf "\033[36m%-30s\033[0m %s\n", $$1, $$2}'

.PHONY: build
build: ## Build all course crates
	$(CARGO) build --workspace --all-targets

.PHONY: build-release
build-release: ## Build all course crates in release mode
	$(CARGO) build --workspace --release --all-targets

.PHONY: check
check: ## Type-check all course crates
	$(CARGO) check --workspace --all-targets

.PHONY: check-format
check-format: ## Verify rustfmt formatting
	$(CARGO) fmt --all -- --check

.PHONY: format
format: ## Run rustfmt across the workspace
	$(CARGO) fmt --all

.PHONY: lint
lint: ## Run clippy with warnings denied
	$(CARGO) clippy --workspace --all-targets -- -D warnings

.PHONY: test
test: ## Run all tests
	$(CARGO) test --workspace --all-targets

.PHONY: clean
clean: ## Remove build artifacts
	$(CARGO) clean

.PHONY: setup
setup: ## Bootstrap the toolchain
	rustup toolchain install stable
	rustup component add rustfmt clippy

.PHONY: inject-snippets
inject-snippets: ## Inject .rs anchored code into READMEs
	.github/scripts/inject-snippets.sh

.PHONY: check-snippets
check-snippets: ## Verify READMEs match anchored .rs sources
	.github/scripts/inject-snippets.sh --check

.PHONY: setup-hooks
setup-hooks: ## Configure git to use project hooks
	git config core.hooksPath .github/hooks

.PHONY: lint-shell
lint-shell: ## Lint shell scripts using shellcheck
	shellcheck .github/scripts/*.sh .github/hooks/*

.PHONY: ci
ci: check-format lint check test check-snippets ## Run the full CI pipeline locally
