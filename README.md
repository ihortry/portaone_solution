## Run
docker build -t portaone .

docker run portaone

## Without Docker
Requires Rust: 
cargo run --release

## With another file
Replace `other.txt` with the name of your file.

With Docker:
docker run -v "$(pwd)/other.txt:/app/input.txt" portaone

Without Docker:
cargo run --release -- other.txt

## Improvement
not to check all pieces to find next. we can try to group pieces in advance.

## Run time

The program doesn't print anything until it finds the answer, so give it a few seconds.

On my MacBook Air:
- `docker run portaone`: ~12 s
- `cargo run --release`: ~10 s
