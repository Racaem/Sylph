use std::fs::File;
use std::io::{self,BufWriter,Write};

pub fn variable(cap:regex::Captures, writer:&mut BufWriter<File>) -> io::Result<()> {
    writeln!(writer,"{} {} = {}",&cap[2],&cap[1],&cap[3])
}