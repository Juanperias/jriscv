#!/bin/sh

riscv64-elf-as main.S -o main.elf
riscv64-elf-ld main.elf -o main
cargo r
