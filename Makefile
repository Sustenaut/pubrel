# The shared targets come from pubrules.mk, which pubrules manages: the ones the
# Rust crate standard requires (`make required` lists what CI runs), and
# venv, lock, fmt, test, build and supply-chain. This file adds pubrel's own.
SUPPLY_CHAIN_CRATES := pubrel

include pubrules.mk

.DEFAULT_GOAL := help
export PUBREL_BIN_DIR ?= $(CURDIR)/target/debug
# The released pub the suite drives; override to point elsewhere.
export PUB_BIN_DIR ?= $(dir $(shell command -v pub 2>/dev/null || echo $(HOME)/.cargo/bin/pub))

# Quint runs its searches with TLC, from Apalache's release: the one Quint
# asks for, fetched here so that its hash is checked first.
APALACHE_VERSION := 0.62.4
APALACHE_SHA256 := 8ac8488422c30d552735bae11b92a2d014d8e02e8608702acc08f9a2d8a9abb2
APALACHE := models/.quint/apalache-dist-$(APALACHE_VERSION)

.PHONY: check clean models

check: sync-check fmt-check lint test doc functional publish-check supply-chain-check vet deny ## Everything CI runs

models: $(VENV) models/node_modules/.package-lock.json $(APALACHE)/apalache/lib/apalache.jar ## Search the Quint models in models/ (needs Node and Java)
	cd models && pytest -q $(PYTEST_ARGS)

models/node_modules/.package-lock.json: models/package-lock.json
	cd models && npm ci --ignore-scripts --no-audit --no-fund
	touch $@

$(APALACHE)/apalache/lib/apalache.jar:
	mkdir -p $(APALACHE)
	curl -fsSL --retry 3 -o $(APALACHE).tgz https://github.com/apalache-mc/apalache/releases/download/v$(APALACHE_VERSION)/apalache.tgz
	echo "$(APALACHE_SHA256)  $(APALACHE).tgz" | sha256sum -c -
	tar -xzf $(APALACHE).tgz -C $(APALACHE)
	rm $(APALACHE).tgz

clean: ## Remove build artifacts
	cargo clean
	rm -rf .pytest_cache tests/.pytest_cache models/.pytest_cache models/node_modules models/.quint
