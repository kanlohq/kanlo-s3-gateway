LINUX_GLIBC := 2.35

.PHONY: build-release watch-playground watch-gcp watch-azure

watch-playground:
	KANLO_FORCE_WASM_BUILD=1 cargo-watch -x "run -p kanlo-s3-playground"

watch-gcp:
	cargo-watch -x "run -p kanlo-s3-gcp-gateway"

watch-azure:
	CONFIG_FILE=./config.azure.toml cargo-watch -x "run -p kanlo-s3-azure-gateway"

build-release:
	@echo "Building Linux binaries"
	cargo zigbuild --release \
		--target x86_64-unknown-linux-gnu.$(LINUX_GLIBC) \
		--target aarch64-unknown-linux-gnu.$(LINUX_GLIBC)
	@echo "Building Windows binaries"
	cargo xwin build --release \
		--target x86_64-pc-windows-msvc
	XWIN_CROSS_COMPILER=clang cargo xwin build --release \
		--target aarch64-pc-windows-msvc