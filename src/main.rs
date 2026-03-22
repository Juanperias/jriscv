mod cpu;

use object::{Object, ObjectSection};
use clap::Parser;
use crate::cpu::Cpu;

#[derive(Parser)]
pub struct Args {
    file: String,

    #[clap(short, long)]
    mem_size: Option<usize>,
}

fn main() { 
    let args = Args::parse();
    

    let bin = std::fs::read(args.file).unwrap(); 
    let file = object::File::parse(&*bin).unwrap();
    let section = file.section_by_name(".text").unwrap();
    let data = section.data().unwrap();
 
    let u32_data = data.chunks_exact(4).fold(vec![], |mut acc, val| {
        let v = u32::from_le_bytes(val.try_into().unwrap()); 
        acc.push(v);
        acc
    });
    
    let mut cpu = Cpu::new(u32_data, args.mem_size.unwrap_or(4096));

    cpu.run();

    println!("{:?}", cpu.regs);
}

