BINARY_NAME = nyxsh
PREFIX = /usr/local

.PHONY: all build install clean uninstall

all: build

build:
	cargo build --release

install: build
	@echo "Installing $(BINARY_NAME) to $(PREFIX)/bin/..."
	install -Dm755 target/release/$(BINARY_NAME) $(PREFIX)/bin/$(BINARY_NAME)
	@grep -qxF "$(PREFIX)/bin/$(BINARY_NAME)" /etc/shells || echo "$(PREFIX)/bin/$(BINARY_NAME)" >> /etc/shells
	@echo "Installation complete! Run '$(BINARY_NAME)' to start."

uninstall:
	@echo "Removing $(BINARY_NAME) from $(PREFIX)/bin/..."
	rm -f $(PREFIX)/bin/$(BINARY_NAME)
	@sed -i '\|$(PREFIX)/bin/$(BINARY_NAME)|d' /etc/shells
	@echo "Removal complete."

clean:
	cargo clean