mod cpu;
mod vmem;

use object::{Object, ObjectSection};
use clap::Parser;
use crate::{cpu::Cpu, vmem::{page_4kib_write, page_walk, PageTable, Pte, VirtAddr}};

#[derive(Parser)]
pub struct Args {
    file: String,

    #[clap(short, long)]
    mem_size: Option<usize>,
}

fn main() { 
    let mut level_2_page_table = PageTable::new();
    let mut level_1_page_table = PageTable::new();
    let mut level_0_page_table = PageTable::new();

let vpn2: u64 = 5;
let vpn1: u64 = 3;
let vpn0: u64 = 0;
let offset: u64 = 7;
    let v_addr = (vpn2 << 30) | (vpn1 << 21) | (vpn0 << 12) | offset;

    let v_addr = VirtAddr(v_addr);


    page_4kib_write(v_addr, 0x9000, &mut level_2_page_table, &mut level_1_page_table, &mut level_0_page_table);

    println!("{:X}", page_walk(v_addr, &level_2_page_table, &level_1_page_table, &level_0_page_table));

    panic!();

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

