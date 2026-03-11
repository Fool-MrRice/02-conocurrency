use anyhow::{anyhow, Result};
use std::{sync::mpsc, thread};

const NUM_THREADS: usize = 3;

#[allow(dead_code)]
#[derive(Debug)]
struct Msg {
    idx: usize,
    val: usize,
}
fn main() -> Result<()> {
    let (tx, rx) = mpsc::channel();

    // 启动生产者线程producer
    for i in 0..NUM_THREADS {
        let tx = tx.clone();
        thread::spawn(move || producer(i, tx));
    }
    // 释放tx，否则rx会阻塞在recv()
    drop(tx); // 生产者线程结束后，关闭发送端

    // 启动消费者线程consumer
    let consumer = thread::spawn(move || {
        for msg in rx {
            println!("{:?}", msg);
        }
        println!("consumer exit");
        "my secret"
    });
    let secret = consumer
        .join()
        .map_err(|e| anyhow!("Thread join error: {:?}", e))?;
    println!("secret: {:?}", secret);
    Ok(())
}
fn producer(id: usize, tx: mpsc::Sender<Msg>) -> Result<()> {
    loop {
        let val = rand::random::<u32>() as usize;
        tx.send(Msg::new(id, val))?;
        let sleep_time = rand::random::<u8>() as u64 * 10;
        thread::sleep(std::time::Duration::from_millis(sleep_time));
        if val.is_multiple_of(5) {
            println!("producer {} exit", id);
            break Ok(());
        }
    }
}
impl Msg {
    fn new(idx: usize, val: usize) -> Self {
        Self { idx, val }
    }
}
