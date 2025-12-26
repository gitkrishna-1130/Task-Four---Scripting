use chrono::Local;

fn main() {
    let name = "Krishna Prasad"; 
    let now = Local::now();
    let formatted_time = now.format("%H:%M:%S").to_string();

    println!("Hello {}, right now the time is {}", name, formatted_time);
}
