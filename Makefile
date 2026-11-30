.PHONY: install uninstall

# Installs kh into ~/.cargo/bin (make sure it is on your PATH).
install:
	cargo install --path . --locked

uninstall:
	cargo uninstall khipu
