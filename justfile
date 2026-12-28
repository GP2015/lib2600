build:
    cargo build

build-rel:
    RUSTFLAGS="-C target-cpu=native" cargo build --release

check:
    cargo clippy

clean:
    cargo clean

doc:
    cargo doc

doc-open:
    cargo doc --open

no-std:
    cargo build --release --target=riscv32i-unknown-none-elf

test:
    cargo nextest run

update:
    cargo upgrade -i && cargo update

