use std::cell::RefCell;
use std::collections::HashMap;
use regex::Regex;
use crate::Func;
use crate::function::{end, function, return_, variable};
use crate::print::handle_print;

pub struct LazyRegex {
    pattern: String,
    compiled: RefCell<Option<Regex>>,
}

impl LazyRegex {
    pub fn new(pattern: &str) -> Self {
        Self {
            pattern: pattern.to_string(),
            compiled: RefCell::new(None),
        }
    }

    pub fn captures<'a>(&'a self, text: &'a str) -> Option<regex::Captures<'a>> {
        let mut compiled = self.compiled.borrow_mut();
        if compiled.is_none() {
            *compiled = Some(Regex::new(&self.pattern).unwrap());
        }
        compiled.as_ref().unwrap().captures(text)
    }
}

pub type Hash = HashMap<String,(LazyRegex, Func)>;
pub fn rules(hash:&mut Hash){
    hash.insert("outf".to_string(), (LazyRegex::new(r"^\s*outf(\s+.*)?\s*$"), handle_print));
    hash.insert("def".to_string(),(LazyRegex::new(r"^\s*def\s+(\w+)\s+(.*)\s*->\s*(\w+)\s*$"), function));
    hash.insert("end".to_string(),(LazyRegex::new(r"^\s*end\s*$"), end));
    hash.insert("return".to_string(),(LazyRegex::new(r"^\s*return\s+(.+)\s*$"), return_));
    hash.insert("var".to_string(),(LazyRegex::new(r"^\s*var\s+(\w+):(\w+\*?)\s*=\s*(.+)$"), variable));
}
