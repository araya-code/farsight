fn main() {
    let mut source = farsight_activity::platform_source();
    for _ in 0..10 {
        println!("{:?}", source.probe());
        std::thread::sleep(std::time::Duration::from_secs(1));
    }
}
