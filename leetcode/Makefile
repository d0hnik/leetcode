.PHONY: run test check lint fmt clean

run:
	cargo run --bin $(p)

test:
	cargo test $(if $(p),--bin $(p))

check:
	cargo check --all-targets

lint:
	cargo clippy --all-targets

fmt:
	cargo fmt

clean:
	cargo clean