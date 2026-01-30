use std::fs::File;
use std::io::{self,Write};
use std::io::BufWriter;

pub fn function(cap:regex::Captures, writer:&mut BufWriter<File>) -> io::Result<()>  {
    writeln!(writer,"{} {}({}){{",&cap[3],&cap[1],&cap[2])
}

pub fn end(cap:regex::Captures, writer:&mut BufWriter<File>) -> io::Result<()>  {
    writeln!(writer,"}}")
}

pub fn return_(cap:regex::Captures, writer:&mut BufWriter<File>) -> io::Result<()> {
    writeln!(writer,"return {};",&cap[1])
}

pub fn variable(cap:regex::Captures, writer:&mut BufWriter<File>) -> io::Result<()> {
    writeln!(writer,"{} {} = {};",&cap[2],&cap[1],&cap[3])
}