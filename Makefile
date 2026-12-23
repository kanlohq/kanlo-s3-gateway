LINUX_GLIBC := 2.35

.PHONY: build-release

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