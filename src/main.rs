fn main() {
    println!("{}", greeting());
}

fn greeting() -> &'static str {
    "Hello, world!"
}

#[cfg(test)]
mod tests {
    #[test]
    fn hello_world_message_is_correct() {
        assert_eq!(super::greeting(), "Hello, world!");
    }
}
