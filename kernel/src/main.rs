#![no_std]
#![no_main]
mod framebuffer;

use bootloader_api::{entry_point, BootInfo};
use core::panic::PanicInfo;
use core::fmt::Write;

entry_point!(kernel_main);

fn kernel_main(boot_info: &'static mut BootInfo) -> ! {
    if let Some(fb) = boot_info.framebuffer.take() {
        let mut writer = framebuffer::Writer::new(fb);
        writeln!(writer, "Hello from EgoOS!").unwrap();
        writeln!(writer, "1 + 1 = {}", 1 + 1).unwrap();
    }
    loop {}
}

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {}
}