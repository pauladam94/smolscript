use compiler::asm::Instr;

#[test]
fn test() {
    let a : Instr = Instr(0b0010111100);
    println!("a = {:b}", a.0);
    println!("a[2:4] = {:b}", a.bits::<1, 7>());
    println!(" = {:b}", !(0 as u32) >> 20);
}