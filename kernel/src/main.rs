#![no_std]
#![no_main]
#![feature(abi_x86_interrupt)]
mod framebuffer;
mod interrupts;
mod shell;

use bootloader_api::{entry_point, BootInfo};
use core::panic::PanicInfo;

entry_point!(kernel_main);

fn kernel_main(boot_info: &'static mut BootInfo) -> ! {
    if let Some(fb) = boot_info.framebuffer.take() {
        framebuffer::init(fb);
    }
    interrupts::init_idt();

    println!("Hello from EgoOS!");
    println!("Type 'help' for commands.");
    print!("> ");

    unsafe { interrupts::PICS.lock().initialize() };
    x86_64::instructions::interrupts::enable();
    loop {
        x86_64::instructions::hlt();
    }
}

#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    println!("KERNEL PANIC: {}", info);
    loop {
        x86_64::instructions::hlt();
    }
}