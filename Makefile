# Makefile for Chauffage Collectif Rust

.PHONY: help build-release build-native run-release run-native clean test check fmt lint

# Default target
help:
	@echo "Chauffage Collectif - Build & Run Commands"
	@echo ""
	@echo "Build targets:"
	@echo "  make build         - Build release (portable, no native CPU opts)"
	@echo "  make build-native  - Build release with native CPU optimizations"
	@echo ""
	@echo "Run targets:"
	@echo "  make run           - Run with default settings (portable)"
	@echo "  make run-native    - Run with native CPU optimizations"
	@echo ""
	@echo "Other targets:"
	@echo "  make clean         - Clean build artifacts"
	@echo "  make test          - Run tests"


#################
# Build targets #
#################
# Portable release build (for distribution)
build-release:
	cargo build --release

# Native-optimized release build (for local max performance)
build-native:
	RUSTFLAGS="-C target-cpu=native -C target-feature=+avx2,+fma" cargo build --profile release-native


###############
# Run targets #
###############
# Run with default settings (portable)
run-release: build-release
	./launch.sh --release

# Run with native optimizations
run-native: build-native
	./launch.sh --native

#################
# Other targets #
#################
# Clean build artifacts
clean:
	cargo clean

# Run tests
test:
	cargo test

# Check code without building
check:
	cargo check

# Format code
fmt:
	cargo fmt

# Lint code
lint:
	cargo clippy -- -D warnings
