use std::io::{self, IsTerminal, Write};

fn main() {
    println!("{}", greeting());

    if should_pause() {
        wait_for_enter();
    }
}

fn greeting() -> &'static str {
    "Hello, world!"
}

fn should_pause() -> bool {
    io::stdin().is_terminal() && !std::env::args().any(|argument| argument == "--no-pause")
}

fn wait_for_enter() {
    print!("Press Enter to exit...");
    let _ = io::stdout().flush();

    let mut input = String::new();
    let _ = io::stdin().read_line(&mut input);
}

#[cfg(test)]
mod tests {
    #[test]
    fn hello_world_message_is_correct() {
        assert_eq!(super::greeting(), "Hello, world!");
    }
}
