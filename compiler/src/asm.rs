use alloc::vec::Vec;
use core::ops::Range;

/*
  | 31| 30| 29| 30| 29| 28| 27| 26| 25| 24| 23| 22| 21| 20| 19| 18| 17| 16| 15| 14| 13| 12| 11| 10| 9 | 8 | 7 | 6 | 5 | 4 | 3 | 2 | 1 | 0 |
  |---------------------------------------------------------------------------------------------------------------------------------------|
R |              funct7               |        rs2        |        rs1        |   funct3  |        rd         |         opcode            |
I |                        imm[11:0]                      |        rs1        |   funct3  |        rd         |         opcode            |
S |              imm[11:5]            |        rs2        |        rs1        |   funct3  |     imm[4:0]      |         opcode            |
B |        imm[12 , 10:5]             |        rs2        |        rs1        |   funct3  |   imm[4:1 , 11]   |         opcode            |
U |                                           imm[31:12]                                  |        rd         |         opcode            |
J |                                imm[20 , 10:1 , 11 , 19:12]                            |        rd         |         opcode            |
*/

#[derive(Debug, Clone)]
pub struct ASM {
    program: Vec<Instr>,
}

#[derive(Debug, Clone, Copy)]
pub struct Instr(pub u32);

#[derive(Debug, Clone, Copy)]
pub struct Reg(u8);

#[derive(Debug, Clone, Copy)]
pub struct Funct7(u8);

#[derive(Debug, Clone, Copy)]
pub struct Funct3(u8);

#[derive(Debug, Clone, Copy)]
pub struct Opcode(u8);

pub struct Imm(u32);
pub enum R {
    Add,
    Sub,
    Sll,
    Slt,
    Sltu,
    Xor,
    Srl,
    Sra,
    Or,
    And,
}

impl ASM {
    pub fn new() -> Self {
        Self {
            program: Vec::new(),
        }
    }
}

impl Reg {
    const ZERO: Self = Reg(0);
    const RA: Self = Reg(1);
    const SP: Self = Reg(2);
    const GP: Self = Reg(3);
    const TP: Self = Reg(4);

    const X0: Self = Reg(0);
    const X1: Self = Reg(1);
    const X2: Self = Reg(2);
    const X3: Self = Reg(3);
    const X4: Self = Reg(4);
    const X5: Self = Reg(5);
    const X6: Self = Reg(6);
    const X7: Self = Reg(7);
    const X8: Self = Reg(8);
    const X9: Self = Reg(9);
    const X10: Self = Reg(10);
    const X11: Self = Reg(11);
    const X12: Self = Reg(12);
    const X13: Self = Reg(13);
    const X14: Self = Reg(14);
    const X15: Self = Reg(15);
    const X16: Self = Reg(16);
    const X17: Self = Reg(17);
    const X18: Self = Reg(18);
    const X19: Self = Reg(19);
    const X20: Self = Reg(20);
    const X21: Self = Reg(21);
    const X22: Self = Reg(22);
    const X23: Self = Reg(23);
    const X24: Self = Reg(24);
    const X25: Self = Reg(25);
    const X26: Self = Reg(26);
    const X27: Self = Reg(27);
    const X28: Self = Reg(28);
    const X29: Self = Reg(29);
    const X30: Self = Reg(30);
    const X31: Self = Reg(31);
}

impl Opcode {
    pub const R: Self = Opcode(0x33);
    pub const I: Self = Opcode(0x13);
    pub const LOAD: Self = Opcode(0x03);
    pub const S: Self = Opcode(0x23);
    pub const B: Self = Opcode(0x63);
    pub const LUI: Self = Opcode(0x37);
    pub const AUIPC: Self = Opcode(0x17);
    pub const JAL: Self = Opcode(0x6F);
    pub const JALR: Self = Opcode(0x67);
}

pub fn r_type(
    funct7: Funct7,
    rs2: Reg,
    rs1: Reg,
    funct3: Funct3,
    rd: Reg,
    opcode: Opcode,
) -> Instr {
    Instr(
        (funct7.0 as u32) << 26
            | (rs2.0 as u32) << 21
            | (rs1.0 as u32) << 16
            | (funct3.0 as u32) << 13
            | (rd.0 as u32) << 7
            | opcode.0 as u32,
    )
}

// pub const fn r_type(f7: Funct7, rs2: Reg, rs1: Reg, f3: Funct3, rd: Reg, op: Opcode) -> Instr {
//     Instr(
//         (f7.0 as u32) << 25
//             | (rs2.0 as u32 & 31) << 20
//             | (rs1.0 as u32 & 31) << 15
//             | (f3.0 as u32) << 12
//             | (rd.0 as u32 & 31) << 7
//             | op.0 as u32,
//     )
// }

// pub const fn i_type(imm: Imm, rs1: Reg, f3: Funct3, rd: Reg, op: Opcode) -> Instr {
//     let v = imm.0 as u32;
//     r_type(Funct7((v >> 5) as u8 & 0x7F), Reg(v as u8), rs1, f3, rd, op)
// }

// pub const fn s_type(imm: Imm, rs2: Reg, rs1: Reg, f3: Funct3, op: Opcode) -> Instr {
//     let v = imm.0 as u32;
//     r_type(Funct7((v >> 5) as u8 & 0x7F), rs2, rs1, f3, Reg(v as u8), op)
// }

// pub const fn b_type(imm: Imm, rs2: Reg, rs1: Reg, f3: Funct3, op: Opcode) -> Instr {
//     let v = imm.0;
//     s_type(Imm((v & !0x801) | ((v >> 11) & 1) | ((v >> 1) & 0x800)), rs2, rs1, f3, op)
// }

// pub const fn u_type(imm: Imm, rd: Reg, op: Opcode) -> Instr {
//     Instr((imm.0 as u32 & !0xFFF) | (rd.0 as u32 & 31) << 7 | op.0 as u32)
// }

// pub const fn j_type(imm: Imm, rd: Reg, op: Opcode) -> Instr {
//     let v = imm.0 as u32;
//     let bits = (v & 0x10_0000) << 11 | (v & 0x7FE) << 20 | (v & 0x800) << 9 | (v & 0xF_F000);
//     u_type(Imm(bits as i32), rd, op)
// }

pub const FUNCT7_RANGE: Range<u8> = 26..32;
pub const RS2_RANGE: Range<u8> = 21..26;
pub const RS1_RANGE: Range<u8> = 16..21;
pub const FUNCT3_RANGE: Range<u8> = 13..16;
pub const RD_RANGE: Range<u8> = 7..13;
pub const OPCODE_RANGE: Range<u8> = 0..7;
pub const IMM_I_RANGE: Range<u8> = 21..32;

impl Instr {
    pub const fn bits<const B: u8, const E: u8>(&self) -> u8 {
        ((self.0 >> B) & (!0 >> (32 - E + B))) as u8
    }
    pub const fn funct7(&self) -> Funct7 {
        Funct7(self.bits::<25, 32>())
    }
    pub const fn rs2(&self) -> Reg {
        Reg(self.bits::<20, 25>())
    }
    pub const fn rs1(&self) -> Reg {
        Reg(self.bits::<15, 20>())
    }
    pub const fn funct3(&self) -> Funct3 {
        Funct3(self.bits::<12, 15>())
    }
    pub const fn rd(&self) -> Reg {
        Reg(self.bits::<7, 12>())
    }
    pub const fn opcode(&self) -> Opcode {
        Opcode(self.bits::<0, 6>())
    }
}
