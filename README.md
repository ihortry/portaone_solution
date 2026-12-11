## Run
docker build -t portaone .

docker run portaone

## Without Docker
Requires Rust: 
cargo run --release

## Improvement
not to check all pieces to find next. we can try to group pieces in advance.

## Run time

The program doesn't print anything until it finds the answer, so give it a few seconds.

On my MacBook Air:
- `docker run portaone`: ~12 s
- `cargo run --release`: ~10 s
