use std::rc::Rc;

fn main() {
    let bus = Rc::new(gbemu_async::MemoryBus);
    let mut cpu = gbemu_async::cpu::Cpu::new(bus.clone());

    assert!(cpu.tick().is_ok());
}
