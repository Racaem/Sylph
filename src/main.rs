mod print;
mod _Rules;
mod function;
mod variable;

use std::collections::HashMap;
use std::fs::File;
use std::io::{self, Write};
use std::io::{BufRead, BufReader, BufWriter};
use _Rules::{Hash};
use crate::_Rules::rules;

type Func = fn(regex: regex::Captures, writer:&mut BufWriter<File>) -> io::Result<()>;

fn main() -> io::Result<()> {
    let mut writer = BufWriter::new(File::create("Temp.c")?);
    let mut hash:Hash = HashMap::new();
    rules(&mut hash);

    let file = File::open("6.syl")?;
    let reader = BufReader::new(file);
    let mut code;
    let mut keyword;

    writeln!(writer,"#include <stdio.h>\n");
    for line in reader.lines() {
        code = line?;
        keyword = code.split_whitespace().next();
        match keyword {
            Some(word) => {
                if let Some((regex,handler)) = hash.get(word) {
                    if let Some(cap) = regex.captures(&code) {
                        handler(cap,&mut writer);
                    }
                }
            }
            None => {}
        }
    }
    Ok(())
}