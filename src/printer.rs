use serde_json::{Map, Value};

pub struct Options {
    pub indent: usize,
    pub compact: bool,
    pub sort_keys: bool,
    pub color: bool,
}

pub struct Printer<'a> {
    opts: &'a Options,
    out: String,
}

impl<'a> Printer<'a> {
    pub fn new(opts: &'a Options) -> Self {
        Self { opts, out: String::new() }
    }

    pub fn print(mut self, value: &Value) -> String {
        self.write_value(value, 0);
        self.out
    }

    fn write_value(&mut self, value: &Value, depth: usize) {
        match value {
            Value::Null => self.out.push_str("null"),
            Value::Bool(b) => self.out.push_str(if *b { "true" } else { "false" }),
            Value::Number(number) => self.out.push_str(&number.to_string()),
            Value::String(s) => self.out.push_str(&quote(s)),
            Value::Array(values) => self.write_array(values, depth),
            Value::Object(map) => self.write_object(map, depth),
        }
    }

    fn write_array(&mut self, items: &[Value], depth: usize) {
        if items.is_empty() {
            self.out.push_str("[]");
            return;
        }
        self.out.push('[');
        for (i, item) in items.iter().enumerate() {
            if i > 0 {
                self.out.push(',');
            }
            self.newline(depth + 1);
            self.write_value(item, depth + 1);
        }
        self.newline(depth);
        self.out.push(']');
    }

    fn write_object(&mut self, map: &Map<String, Value>, depth: usize) {
        if map.is_empty() {
            self.out.push_str("{}");
            return;
        }
        self.out.push('{');
        for (i, (key, value)) in map.iter().enumerate() {
            if i > 0 {
                self.out.push(',');
            }
            self.newline(depth + 1);
            self.out.push_str(&quote(key));
            self.out.push(':');
            if !self.opts.compact {
                self.out.push(' ');
            }
            self.write_value(value, depth + 1);
        }
        self.newline(depth);
        self.out.push('}');
    }

    fn newline(&mut self, depth: usize) {
        if self.opts.compact {
            return;
        }
        self.out.push('\n');
        self.out.push_str(&" ".repeat(self.opts.indent * depth));
    }
}

fn quote(s: &str) -> String {
    serde_json::to_string(s).expect("A &str always serializes ")
}