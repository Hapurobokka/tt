# Not meant for real use
install:
  cargo build --release
  cp ./target/release/tt-map ~/.local/bin/tt
