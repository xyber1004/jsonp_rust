use std::{assert_eq, fs, println};
mod printer;


fn main() -> Result<(), Box<dyn std::error::Error>> {
    let input = fs::read_to_string("sample.json")?;
    let value: serde_json::Value = serde_json::from_str(&input)?;

    let opts = printer::Options { 
        indent: 2,
        compact: false,
        sort_keys: true,
        color: true
    };
    let text = printer::Printer::new(&opts).print(&value);
    println!("{text}");
    

    Ok(())
}
