use std::fs::File;
use std::io::{self,Write};
use std::io::BufWriter;

pub fn handle_print(cap:regex::Captures, writer:&mut BufWriter<File>) -> io::Result<()> {
    writeln!(writer,"printf({});",&cap[1])
}