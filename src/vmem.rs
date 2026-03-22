// note: this is an implementation not for hardware, it just a software imitation for the emulator
// sv39

pub struct PageTable([Pte; 512]);

impl PageTable {
    pub fn new() -> Self {
        Self([const { Pte(0) }; 512])
    }

    pub fn write_pte(&mut self, num: usize, pte: Pte) {
        *self.get_pte_mut(num).unwrap() = pte;
    } 

    pub fn get_pte(&self, num: usize) -> Option<&Pte> {
        self.0.get(num)
    } 
    pub fn get_pte_mut(&mut self, num: usize) -> Option<&mut Pte> {
        self.0.get_mut(num)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct VirtAddr(pub u64);

impl VirtAddr {
    pub fn get_vpn_0(&self) -> u64 {
        (self.0 >> 30) & 0x1FF
    }
    
    pub fn get_vpn_1(&self) -> u64 {
        (self.0 >> 21) & 0x1FF
    }
    
    pub fn get_vpn_2(&self) -> u64 {
        (self.0 >> 12) & 0x1FF
    }

    pub fn get_page_offset(&self) -> u64 {
        self.0 & 0xFFF 
    }

}

pub struct Pte(pub u64);

impl Pte {
    pub fn get_phys(&self, offset: u64, shift: u64) -> u64 {
        let ppn = (self.0 >> 10) & 0x3F_FFFF_FFFF_FFFF; 

        (ppn << shift) + offset
    }
    
    pub fn is_readeable(&self) -> bool {
        (self.0 & (1 << 1)) != 0
    }
    pub fn is_writable(&self) -> bool {
        (self.0 & (1 << 2)) != 0
    }
    pub fn is_executable(&self) -> bool {
        (self.0 & (1 << 3)) != 0
    }
    pub fn is_valid(&self) -> bool {
        (self.0 & 1) != 0
    }
    pub fn is_leaf(&self) -> bool { (self.0 & 0xE) != 0 }
    pub fn is_user(&self) -> bool {
        // Note: this should always be true, because the emulator does not run an operating system
        // and runs a user-space application so all pages are for user space applications
        (self.0 & (1 << 4)) != 0
    }
}


pub fn page_walk(virt_addr: VirtAddr, level_2: &PageTable, level_1: &PageTable, level_0: &PageTable) -> u64 {
    let pte2 = level_2.get_pte(virt_addr.get_vpn_2() as usize).unwrap();

    if pte2.is_leaf() {
        let mega_offset = virt_addr.0 & 0x3FFF_FFFF; 
        return pte2.get_phys(mega_offset, 30);
    }

    let pte1 = level_1.get_pte(virt_addr.get_vpn_1() as usize).unwrap();

    if pte1.is_leaf() {
        let mega_offset = virt_addr.0 & 0x1F_FFFF;
        return pte1.get_phys(mega_offset, 21);
    }

    let pte0 = level_0.get_pte(virt_addr.get_vpn_0() as usize).unwrap();

    pte0.get_phys(virt_addr.get_page_offset(), 12)
}

const LEVEL_1_ADDR: u64 = 0x3F_FFFF_FFFF_FFFF >> 12;
const LEVEL_0_ADDR: u64 = 0x7F_89FF_FFFF_FFFF >> 12;

pub fn page_4kib_write(virt_addr: VirtAddr, phys_addr: u64, level_2: &mut PageTable, level_1: &mut PageTable, level_0: &mut PageTable) {
    let pte_bits = (LEVEL_1_ADDR << 10) | 0x1;
    

    level_2.write_pte(virt_addr.get_vpn_2() as usize, Pte(pte_bits));
      
    let pte_bits = (LEVEL_0_ADDR << 10) | 0x1;

    level_1.write_pte(virt_addr.get_vpn_1() as usize, Pte(pte_bits));

    let pte_bits = ((phys_addr >> 12) << 10) | 0xF;

    level_0.write_pte(virt_addr.get_vpn_0() as usize, Pte(pte_bits));
}

// TODO: other sizes maps
