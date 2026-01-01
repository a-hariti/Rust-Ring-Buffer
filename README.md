# Rust Ring Buffer

A simple, fixed-size ring buffer (circular buffer) implementation in Rust.

## Features

- **Generic**: Works with any type `T`.
- **Const Generics**: Specify buffer size `N` at compile time.
- **Safe**: Checks for full buffer on push and empty buffer on pop.
- **Minimal**: No external dependencies.

## Usage

Currently not published, just copy the `src/lib.rs` into your project.

```rust
use ring_buffer::Ringbuffer;

fn main() {
    // Create a ring buffer of size 3 that holds u8
    let mut buffer: Ringbuffer<u8, 3> = Ringbuffer::new();

    // Push items
    buffer.push(1).unwrap();
    buffer.push(2).unwrap();
    buffer.push(3).unwrap();

    // Buffer is now full
    assert!(buffer.is_full());
    assert_eq!(buffer.push(4), Err(ring_buffer::BufferError::Full));

    // Pop items (FIFO)
    assert_eq!(buffer.pop(), Some(1));
    assert_eq!(buffer.pop(), Some(2));
    
    // Buffer is not full anymore
    assert!(!buffer.is_full());
}
```

## Running Tests

To run the unit tests:

```bash
cargo test
```

## License

This project is licensed under the MIT License.
