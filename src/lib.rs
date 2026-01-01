/// Errors that can occur when operating on the Ringbuffer.
#[derive(Debug, PartialEq)]
pub enum BufferError {
    /// Returned when attempting to push to a full buffer.
    Full,
}

/// A fixed-size ring buffer (circular buffer) implementation.
///
/// # Examples
///
/// ```
/// use ring_buffer::Ringbuffer;
///
/// let mut buffer: Ringbuffer<u8, 3> = Ringbuffer::new();
/// buffer.push(1).unwrap();
/// buffer.push(2).unwrap();
/// assert_eq!(buffer.pop(), Some(1));
/// ```
#[derive(Debug)]
pub struct Ringbuffer<T, const N: usize> {
    head: usize,
    tail: usize,
    count: usize,
    buffer: [Option<T>; N],
}

impl<T, const N: usize> Default for Ringbuffer<T, N> {
    fn default() -> Self {
        Self {
            head: 0,
            tail: 0,
            count: 0,
            buffer: [const { None }; N],
        }
    }
}

impl<T, const N: usize> Ringbuffer<T, N> {
    /// Creates a new, empty `Ringbuffer`.
    pub fn new() -> Self {
        Self::default()
    }

    /// Returns `true` if the buffer is full.
    pub fn is_full(&self) -> bool {
        self.count == N
    }

    /// Returns `true` if the buffer is empty.
    pub fn is_empty(&self) -> bool {
        self.count == 0
    }

    /// Pushes an item into the buffer.
    ///
    /// Returns [`Err(BufferError::Full)`](BufferError::Full) if the buffer is full.
    pub fn push(&mut self, item: T) -> Result<(), BufferError> {
        if self.is_full() {
            return Err(BufferError::Full);
        }
        self.buffer[self.head] = Some(item);
        self.head = (self.head + 1) % N;
        self.count += 1;
        Ok(())
    }

    /// Removes and returns the oldest item from the buffer.
    ///
    /// Returns `None` if the buffer is empty.
    pub fn pop(&mut self) -> Option<T> {
        if self.is_empty() {
            return None;
        }
        let item = self.buffer[self.tail].take();
        self.tail = (self.tail + 1) % N;
        self.count -= 1;

        item
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn init() {
        let new_buffer: Ringbuffer<u8, 5> = Ringbuffer::new();
        assert_eq!(new_buffer.is_empty(), true);
        assert_eq!(new_buffer.is_full(), false);
    }

    #[test]
    fn pop_empty() {
        let mut buffer: Ringbuffer<u8, 5> = Ringbuffer::new();
        assert_eq!(buffer.pop(), None);
    }

    #[test]
    fn push_one() {
        let mut buffer: Ringbuffer<u8, 5> = Ringbuffer::new();
        assert_eq!(buffer.push(1), Ok(()));
        assert_eq!(buffer.is_empty(), false);
        assert_eq!(buffer.is_full(), false);
    }

    #[test]
    fn full_error() {
        let mut buffer: Ringbuffer<u8, 2> = Ringbuffer::new();
        buffer.push(1).unwrap();
        buffer.push(2).unwrap();
        assert_eq!(buffer.push(3), Err(BufferError::Full));
    }

    #[test]
    fn full_is_not_empty() {
        let mut buffer: Ringbuffer<u8, 2> = Ringbuffer::new();
        buffer.push(1).unwrap();
        buffer.push(2).unwrap();
        assert_eq!(buffer.is_empty(), false);
        assert_eq!(buffer.is_full(), true);
    }

    #[test]
    fn fifo_order() {
        let mut buffer: Ringbuffer<u8, 5> = Ringbuffer::new();
        buffer.push(1).unwrap();
        buffer.push(2).unwrap();
        buffer.push(3).unwrap();
        assert_eq!(buffer.pop(), Some(1));
        assert_eq!(buffer.pop(), Some(2));
        assert_eq!(buffer.pop(), Some(3));
        assert_eq!(buffer.pop(), None);
    }

    #[test]
    fn wrap_around() {
        let mut buffer: Ringbuffer<u8, 3> = Ringbuffer::new();
        buffer.push(1).unwrap();
        buffer.push(2).unwrap();
        buffer.push(3).unwrap();
        assert_eq!(buffer.pop(), Some(1));
        // head moves to 0
        assert_eq!(buffer.push(4), Ok(()));
        assert_eq!(buffer.pop(), Some(2));
        assert_eq!(buffer.push(5), Ok(()));
        assert_eq!(buffer.pop(), Some(3));
        assert_eq!(buffer.pop(), Some(4));
        assert_eq!(buffer.pop(), Some(5));
        assert_eq!(buffer.pop(), None);
    }
}
