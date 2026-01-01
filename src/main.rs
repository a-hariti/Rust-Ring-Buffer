mod ring_buffer;

use ring_buffer::Ringbuffer;

fn main() {
    let mut rb: Ringbuffer<i32, 10> = Ringbuffer::new();
    println!("{:?}", rb);

    rb.push(1).unwrap();
    match rb.push(2) {
        Ok(_) => println!("Pushed 2"),
        Err(e) => println!("Error pushing 2: {:?}", e),
    };
    println!("{:?}", rb);
    let head = rb.pop();
    println!("{:?}", head);
    println!("{:?}", rb);
    rb.push(3).unwrap();
    println!("{:?}", rb);
}
