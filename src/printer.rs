use serde_json::{Map, Value};

const RESET: &str = "\x1b[0m";
const KEY: &str = "\x1b[1;34m"; // bold blue
const STRING: &str = "\x1b[32m"; // green
const NUMBER: &str = "\x1b[33m"; // yellow
const BOOL: &str = "\x1b[35m"; // magenta
const NULL: &str = "\x1b[90m"; // grey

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
            Value::Null => self.paint(NULL, "null"),
            Value::Bool(b) => self.paint(BOOL, if *b { "true" } else { "false" }),
            Value::Number(number) => self.paint(NUMBER, &number.to_string()),
            Value::String(s) => self.paint(STRING, &quote(s)),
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

        let mut entries: Vec<(&String, &Value)> = map.iter().collect();
        if self.opts.sort_keys {
            entries.sort_by(|a, b| a.0.cmp(b.0));
        }

        self.out.push('{');
        for (i, (key, value)) in entries.into_iter().enumerate() {
            if i > 0 {
                self.out.push(',');
            }
            self.newline(depth + 1);
            self.paint(KEY, &quote(key));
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

    fn paint(&mut self, color: &str, text: &str) {
        if self.opts.color {
            self.out.push_str(color);
            self.out.push_str(text);
            self.out.push_str(RESET);
        } else {
            self.out.push_str(text);
        }
    }
}

fn quote(s: &str) -> String {
    serde_json::to_string(s).expect("A &str always serializes ")
}