use std::fs;

fn main() {
    println!("Rust Unikernel with Persistent Filesystem Test");
    
    // Test path in the mounted volume
    let test_file = "/data/counter.txt";
    
    // Try to read existing counter
    let counter = match fs::read_to_string(test_file) {
        Ok(content) => {
            let count: u32 = content.trim().parse().unwrap_or(0);
            println!("✓ Read existing counter: {}", count);
            count + 1
        }
        Err(e) => {
            println!("ℹ No existing counter found ({}), starting from 0", e);
            0
        }
    };
    
    // Write updated counter
    match fs::write(test_file, counter.to_string()) {
        Ok(_) => println!("✓ Wrote new counter value: {}", counter),
        Err(e) => println!("✗ Failed to write counter: {}", e),
    }
    
    // Test reading another file
    match fs::read_to_string("/data/test.txt") {
        Ok(content) => println!("✓ Read test.txt: {}", content.trim()),
        Err(e) => println!("ℹ Could not read test.txt: {}", e),
    }
    
    println!("Bye from Rust unikernel 🦀!");
}
